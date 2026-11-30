"""Render the same low keys through two Electric Pianos VST3 bundles at 48 kHz."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import wave

import numpy as np

from model_similarity import Audit, RATE, SETTINGS, messages, rms


def render(bundle, output, tag):
    audit = Audit(bundle.resolve(), output)
    notes = (28, 31, 33, 36, 40, 64)
    results = {}
    for setting, depth in (("stock", None), ("off", 0.), ("half", .5)):
        if depth is not None:
            params = {"Peterson Suitcase": 1., "Vibrato Intensity": depth}
            SETTINGS[setting] = ({era: params for era in ("Early Mark I", "Mid Mark I")}, ())
        for note in notes:
            audio = audit.render("Early Mark I", setting, messages(note, 80), 1.25)
            if setting == "off":
                assert np.max(abs(audio[0] - audio[1])) < 1e-7
            if note == 28 and depth is not None:
                mid = audit.render("Mid Mark I", setting, messages(note, 80), 1.25)
                np.testing.assert_array_equal(mid, audio)
            results[(setting, note)] = audio
    (output / f"{tag}-params.json").write_text(json.dumps(audit.configurations, indent=2))
    exe = bundle / "Contents/MacOS/Electric Pianos"
    print(tag, hashlib.sha256(exe.read_bytes()).hexdigest())
    return results


def compare(old, new, output):
    before, after = [render(bundle, output, tag) for bundle, tag in ((old, "before"), (new, "after"))]
    assert (output / "before-params.json").read_bytes() == (output / "after-params.json").read_bytes()
    with (output / "installed-low-notes.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["setting", "midi", "channel", "body_change_db", "fundamental_change_db"])
        for (setting, note), prev in before.items():
            curr = after[setting, note]
            if setting == "stock":
                np.testing.assert_array_equal(prev, curr)
            # Time-locked strike, same gain throughout. Extract the fundamental
            # with a Hann-weighted complex projection over the settled body.
            start, end = int(.19 * RATE), int(.74 * RATE)
            hz = 440 * 2**((note - 69) / 12)
            n = np.arange(end - start)
            carrier = np.hanning(len(n)) * np.exp(-2j * np.pi * hz * n / RATE)
            for ch in range(2):
                a, b = (x[ch, start:end] for x in (prev, curr))
                writer.writerow([setting, note, ch + 1, 20 * np.log10(rms(b)/rms(a)),
                                 20 * np.log10(abs(b @ carrier)/abs(a @ carrier))])
    ref = np.loadtxt(output / "spice-off-ratio.csv", delimiter=",", skiprows=1)
    with (output / "installed-spice-residual.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["midi", "j1_pin", "rms_residual_relative_to_note_db"])
        for (setting, note), old_take in before.items():
            if setting != "off":
                continue
            size = 1 << (2 * old_take.shape[1]).bit_length()
            hz = np.fft.rfftfreq(size, 1/RATE)
            transfer = np.interp(hz, ref[:,0], ref[:,1]+1j*ref[:,2], left=0.)
            prediction = np.fft.irfft(np.fft.rfft(old_take, n=size) * transfer, n=size)
            error = after[setting,note] - prediction[:, :old_take.shape[1]]
            for ch in range(2):
                residual = 20 * np.log10(rms(error[ch]) / rms(after[setting,note][ch]))
                writer.writerow([note, ch + 2, residual])
                assert residual < -60, (note, ch, residual)
    np.savez(output / "motion-notes.npz",
             **{f"previous_off_{note}": before["off", note][0] for note in (28, 33, 40)},
             **{f"current_half_{note}": after["half", note] for note in (28, 33, 40)})
    # Keep the same audition gain for both builds so the small bass difference survives.
    versions = [np.concatenate([takes["off", 28], takes["half", 28], takes["half", 33]], axis=1)
                for takes in (before, after)]
    samples = np.concatenate([versions[0], np.zeros((2, RATE//2)), versions[1]], axis=1)
    samples *= .85 / np.max(abs(samples))
    with wave.open(str(output / "low-notes-before-after.wav"), "wb") as f:
        f.setparams((2, 2, RATE, 0, "NONE", "not compressed"))
        f.writeframes(np.rint(samples.T * 32767).astype("<i2").tobytes())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("previous_vst3", "current_vst3", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    compare(args.previous_vst3, args.current_vst3, args.output)
