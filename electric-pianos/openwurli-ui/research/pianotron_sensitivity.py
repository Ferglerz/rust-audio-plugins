"""Sweep Pianotron voicing against the existing owner harmonic measurements.

Run with the same Pedalboard environment as model_similarity.py:
    python3 pianotron_sensitivity.py PLUGIN.vst3 OWNER_HARMONICS.csv OUTPUT_DIRECTORY
"""

import argparse
import csv
from hashlib import sha256
import json
from pathlib import Path

import numpy as np

from model_similarity import Audit, START, VELOCITIES, harmonics, messages, window


def run(bundle, reference, output, native_host):
    with reference.open(newline="") as source:
        owner = {int(row["midi"]): float(row["owner_dBc"]) for row in csv.DictReader(source)
                 if row["instrument"] == "selmer" and row["harmonic"] == "2"}
    if not owner:
        raise ValueError("No Selmer H2 measurements in the input CSV")

    output.mkdir(parents=True, exist_ok=True)
    model = "Selmer Pianotron"
    audit = Audit(bundle, output, native_host)
    audit.configure(model, "dry")
    parameters = audit.live_parameters()
    tone = "Pianotron Tone"
    distance = "Pianotron Pickup Distance"
    stock_distance = parameters[distance].raw_value
    stock_tone = parameters[tone].raw_value
    if abs(stock_distance - .15 / 1.15) > 1e-6 or stock_tone != .5:
        raise RuntimeError("Unexpected stock Pianotron pickup distance or tone")
    duration = START + .32
    host_checks = []
    provenance = {
        "bundle": str(bundle),
        "binary_sha256": sha256((bundle / "Contents/MacOS/Electric Pianos").read_bytes()).hexdigest(),
        "reference_sha256": sha256(reference.read_bytes()).hexdigest(),
        "native_host": str(native_host) if native_host else None,
        "pedalboard_checks": host_checks,
        "base_parameters": audit.snapshot(parameters),
    }
    with (output / "pianotron-sweep.csv").open("w", newline="") as sink:
        writer = csv.writer(sink)
        writer.writerow(["midi", "velocity", "tone_raw", "pickup_offset_mm", "pickup_raw",
                         "owner_H2_dBc", "model_H2_dBc", "difference_dB"])
        for offset in (-.15, 0., .25, .50, .75, 1.):
            for setting in np.linspace(0., 1., 9):
                parameters = audit.live_parameters()
                values = {tone: setting, distance: (offset + .15) / 1.15}
                for key, value in values.items():
                    parameters[key].raw_value = value
                    if abs(parameters[key].raw_value - value) > 1e-6:
                        raise RuntimeError(f"Pedalboard rejected {key}={value}")
                    if audit.native and abs(audit.native.set(audit.native_ids[key], value) - value) > 1e-6:
                        raise RuntimeError(f"Direct host rejected {key}={value}")
                if audit.native and (offset, setting) in ((-.15, 0.), (0., .5), (1., 1.)):
                    events = messages(60, 80)
                    direct = audit.render(model, "dry", events, duration)
                    hosted = audit.render(model, "dry", events, duration, pedalboard_only=True)
                    delta = float(np.max(abs(direct - hosted)))
                    if delta > 1e-7:
                        raise RuntimeError(f"Direct host and Pedalboard differ by {delta}")
                    host_checks.append({"pickup_offset_mm": offset, "tone_raw": setting,
                                        "max_sample_difference": delta})
                for note, measured in owner.items():
                    for velocity in VELOCITIES:
                        audio = audit.render(model, "dry", messages(note, velocity), duration)
                        body = window(audio, START + .13, START + .29)
                        h2 = harmonics(body, note)[0]
                        difference = max(-40., h2) - max(-40., measured)
                        writer.writerow([note, velocity, setting, offset, values[distance],
                                         measured, round(h2, 3), round(difference, 3)])
            sink.flush()
    (output / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", type=Path)
    parser.add_argument("reference", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--native-host", type=Path, help="Optional VST3 host built by model_similarity.py")
    args = parser.parse_args()
    run(args.bundle.resolve(), args.reference, args.output,
        args.native_host.resolve() if args.native_host else None)
