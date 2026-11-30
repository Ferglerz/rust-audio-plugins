"""Measure the master-linked jack circuits or compare the former separate pots with a digital gain."""
import argparse
import csv
from pathlib import Path

import numpy as np

from model_similarity import Audit, RATE, SETTINGS, digest, messages, phrase, rms


POTS = {"CP-80": "Grand Jack Volume", "CP-70B": "Grand Jack Volume",
        "Clavinet D6": "D6 Panel Volume", "Clavinet E7": "E7 Slider Volume"}


def probe(bundle, output, linked):
    audit = Audit(bundle.resolve(), output)
    positions = ([(v, v) for v in (1., .75, .5, .25, .05)] if linked else
                 [(1., .5), (1., .25), (.75, .5), (.5, .5), (.25, .5)])
    notes = (29, 40, 64, 84)
    rows = []
    tremolo_rows = []
    for model, pot in POTS.items():
        dry = {}
        for tremolo in ([False, True] if model.startswith("CP-") else [False]):
            modes = {}
            for travel, master in positions:
                settings = {"Volume": master}
                if not linked:
                    settings[pot] = travel
                if model.startswith("CP-"):
                    settings.update({"Tremolo [2]": float(tremolo), "Tremolo depth": 1., "Tremolo speed": 1.})
                key = f"jack-{model}-{travel}-{master}-{tremolo}"
                SETTINGS[key] = ({model: settings}, ())
                takes = [audit.render(model, key, messages(n, 80), 1.25) for n in notes]
                takes.append(audit.render(model, key, phrase(), 2.25))
                modes[travel, master] = np.concatenate(takes, axis=1).astype(float)
                if model.startswith("CP-"):
                    # At each pot position, divide a settled E4 by its own dry
                    # strike to isolate the amplitude modulation from harp decay.
                    e4 = takes[notes.index(64)][:, round(.20 * RATE):round(.70 * RATE)]
                    envelope = np.sqrt(np.mean(e4.astype(float).reshape(2, -1, 48)**2, axis=2))
                    if tremolo:
                        gain = envelope / dry[travel, master]
                        low, high = np.quantile(gain, [.01, .99], axis=1)
                        tremolo_rows.append((model, travel, master, *(20 * np.log10(high / low))))
                    else:
                        dry[travel, master] = envelope
                if (travel, master) == positions[0]:
                    assert digest(takes[-1]) == digest(audit.render(model, key, phrase(), 2.25))
            base = modes[positions[0]]
            # Same strikes, same phase, one gain for every note and both channels.
            power = np.sum(base * base)
            for (travel, master), take in modes.items():
                gain = np.sum(base * take) / power
                error = rms(take - gain * base) / rms(take)
                offsets = []
                for i, n in enumerate(notes):
                    a = i * round(1.25 * RATE) + round(.10 * RATE)
                    b = i * round(1.25 * RATE) + round(.70 * RATE)
                    offsets.append(20 * np.log10(rms(take[:, a:b]) / rms(base[:, a:b]) / gain))
                rows.append((model, tremolo, travel, master, 20 * np.log10(gain),
                             20 * np.log10(max(error, 1e-15)), *offsets))
    with (output / "jack-vs-master.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["model", "full_tremolo", "pot", "master", "best_gain_db", "null_relative_db",
                         *[f"midi{n}_body_vs_gain_db" for n in notes]])
        writer.writerows(rows)
    with (output / "grand-tremolo.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["model", "pot", "master", "left_p99_p1_db", "right_p99_p1_db"])
        writer.writerows(tremolo_rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--linked", action="store_true", help="sweep the master on a master-linked build")
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    probe(args.bundle, args.output, args.linked)
