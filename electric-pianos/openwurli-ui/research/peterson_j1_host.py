"""Compare two Electric Pianos VST3 builds using the same notes, phrases and controls.

Run once with the previous bundle and 'before', then with the corrected bundle and
'after', passing the same output directory. Requires Pedalboard, Mido and NumPy.
"""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import sys
import wave

from mido import Message
import numpy as np

from model_similarity import Audit, RATE, SETTINGS, STAGE, digest, phrase, rms
sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "stage73/research"))
from peterson_optics import cycle_shape


ERAS = ("Early Mark I", "Mid Mark I")
DEPTHS = (0, .25, .5, .75, 1)


def capture(bundle, out, tag):
    audit = Audit(bundle, out)
    rows = {}
    for depth in DEPTHS:
        setting = f"depth-{depth}"
        controls = {"Peterson Suitcase": 1., "Vibrato Speed": (5. - 1.92) / (7.23 - 1.92),
                    "Vibrato Intensity": depth}
        SETTINGS[setting] = ({era: controls for era in ERAS}, ERAS)
        takes = [audit.render(era, setting, phrase(), 2.25) for era in ERAS]
        assert np.array_equal(*takes)
        if depth == 0:
            # The two loaded J1 followers round independently in the audio solver.
            np.testing.assert_allclose(*takes[0], atol=1e-7, rtol=0)
        note = [Message("note_on", note=64, velocity=80, time=.04)]
        held = audit.render(ERAS[0], setting, note, 1.6)
        np.save(out / f"{tag}-held-{depth}.npy", held)
        if depth == .5:
            np.save(out / f"{tag}-half-phrase.npy", takes[0])
        rows[setting] = {"sha256": digest(takes[0]), "peak": float(np.max(abs(takes[0]))),
                         "same_eras": True}
    for era in STAGE:
        rows[era] = digest(audit.render(era, "stock", phrase(), 2.25))
    binary = bundle / "Contents/MacOS/Electric Pianos"
    receipt = {"binary": hashlib.sha256(binary.read_bytes()).hexdigest(),
               "params": audit.configurations, "results": rows}
    (out / f"{tag}-host.json").write_text(json.dumps(receipt, indent=2))


def envelope(signal):
    # Five steady pan cycles. Dividing by the same dry strike removes the
    # moving amplitude of the harp and preserves the gain of each channel.
    body = signal[..., RATE // 2:3 * RATE // 2].astype(float)
    return np.sqrt(np.mean(body.reshape(*body.shape[:-1], -1, RATE // 1000)**2, axis=-1))


def write_ab(path, clips, body):
    matched = [clip * (.075 / rms(clip[:, body])) for clip in clips]
    for clip in matched:
        clip[:, -RATE // 50:] *= np.linspace(1., 0., RATE // 50)
    audio = np.concatenate([matched[0], np.zeros((2, RATE // 3)), matched[1]], axis=1)
    audio *= min(1., .95 / np.max(abs(audio)))
    with wave.open(str(path), "wb") as f:
        f.setparams((2, 2, RATE, 0, "NONE", "not compressed"))
        f.writeframes(np.rint(audio.T * 32767).astype("<i2").tobytes())


def compare(out, reference_pan):
    receipts = [json.loads((out / f"{tag}-host.json").read_text()) for tag in ("before", "after")]
    assert receipts[0]["params"] == receipts[1]["params"]
    before, after = (r["results"] for r in receipts)
    for era in STAGE:
        assert before[era] == after[era], era
    assert before["depth-0"]["sha256"] == after["depth-0"]["sha256"]
    assert before["depth-0.5"]["sha256"] != after["depth-0.5"]["sha256"]

    expected = [7.241, 7.241, 2.462]  # Reference for the original J1 experiment.
    if reference_pan:
        with reference_pan.open() as f:
            ref = next(r for r in csv.DictReader(f) if float(r["intensity"]) == .5)
        expected = [float(ref[k]) for k in ("pin2_depth_db", "pin3_depth_db", "mono_ripple_db")]
    with (out / "installed-depth.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["build", "intensity", "left_depth_db", "right_depth_db", "mono_ripple_db",
                         "left_rise20_80_ms", "left_fall80_20_ms", "right_rise20_80_ms", "right_fall80_20_ms"])
        for tag in ("before", "after"):
            dry = envelope(np.load(out / f"{tag}-held-0.npy")[0])
            assert dry.min() > 0
            for depth in DEPTHS:
                held = np.load(out / f"{tag}-held-{depth}.npy")
                gains = envelope(np.vstack([held, held.mean(axis=0)])) / dry
                swing = 20 * np.log10(gains.max(axis=1) / gains.min(axis=1))
                edges = []
                if depth == .5:
                    for gain in gains[:2]:
                        # Fold five cycles after dividing out the dry E4 envelope.
                        cycle = np.median(gain.reshape(5, 200), axis=0)
                        peak = np.argmax(cycle)
                        _, rise, fall = cycle_shape(np.tile(cycle, 3)[peak:peak + 201])
                        edges.extend([rise * 200, fall * 200])
                writer.writerow([tag, depth, *swing, *edges])
                if tag == "after" and depth == .5:
                    np.testing.assert_allclose(swing, expected, atol=.10, rtol=0)

    clips = [np.load(out / f"{tag}-half-phrase.npy") for tag in ("before", "after")]
    write_ab(out / "half-depth-before-after.wav", clips, slice(round(.04 * RATE), round(1.75 * RATE)))
    held = [np.load(out / f"{tag}-held-0.5.npy") for tag in ("before", "after")]
    write_ab(out / "held-E4-before-after.wav", held, slice(RATE // 2, 3 * RATE // 2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("build", choices=("before", "after"))
    parser.add_argument("--reference-pan", type=Path, help="current check_peterson_j1.py j1-pan.csv")
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    capture(args.bundle, args.output, args.build)
    if args.build == "after":
        compare(args.output, args.reference_pan)
