"""Measure Peterson J1 sensitivity and optionally trace Avion's hardware photograph.

See eras.md for the original image and the limits of the comparison.
"""
import argparse
import csv
from pathlib import Path
import tempfile

import numpy as np

from check_peterson_j1 import HERE, j1_envelopes, optical_drive, panel


def crossing(samples, level):
    """Fractional index of first upward crossing in an edge that starts low."""
    i = np.flatnonzero(samples >= level)[0]
    return i - 1 + (level - samples[i - 1]) / (samples[i] - samples[i - 1])


def normalized_cycle(envelope):
    """Peak-to-peak cycle. Remove exponential note decay using the adjacent peaks."""
    position = np.linspace(0, 1, len(envelope))
    peak_reference = np.exp(np.interp(position, [0, 1], np.log(envelope[[0, -1]])))
    relative = envelope / peak_reference
    floor = relative.min()
    return 1 / floor, (relative - floor) / (1 - floor)


def cycle_shape(envelope):
    ratio, excursion = normalized_cycle(envelope)
    trough = np.argmin(excursion)
    # Starting each search at the trough also works with slightly noisy image edges.
    rising = excursion[trough:]
    falling_reversed = excursion[:trough + 1][::-1]
    spans = [(crossing(samples, .8) - crossing(samples, .2)) / (len(envelope) - 1)
             for samples in (rising, falling_reversed)]
    return ratio, spans[0], spans[1]


def aligned_cycle(envelope):
    """Compare shapes on equal phase bins, aligned at the rising 50% crossing."""
    _, excursion = normalized_cycle(envelope)
    trough = np.argmin(excursion)
    origin = trough + crossing(excursion[trough:], .5)
    period = len(excursion) - 1
    phase = (np.arange(200) * period / 200 + origin) % period
    return np.interp(phase, np.arange(len(excursion)), excursion)


def circuit_cases(out):
    front = (HERE / "peterson_audio.cir").read_text().rsplit(".end", 1)[0]
    circuit = front + (HERE / "peterson_j1.inc").read_text()
    # Each alternative varies one assumption at a time.
    cases = [(f"shunt-{r}", r, {}) for r in (5000, 7500, 10000, 12500, 15000, 25000)]
    cases.extend([
        ("dark-200M", 12500, {"dark": 200e6}),
        ("lit-5k", 12500, {"bright": 5000}),
        ("double-lamp-times", 12500, {"thermal": (.028, .048)}),
        ("double-cell-times", 12500, {"photo": (.012, .032)}),
        ("rate-2Hz", 12500, {"period_ms": 500}),
        ("rate-7.14Hz", 12500, {"period_ms": 140}),
    ])
    with tempfile.TemporaryDirectory() as temp, (out / "half-sensitivity.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["case", "r1a_ohm", "period_ms", "pin2_depth_db", "pin3_depth_db", "mono_ripple_db",
                         "pin2_rise20_80_fraction", "pin2_fall80_20_fraction"])
        for label, shunt, params in cases:
            # Reproduce the initial sensitivity audit with its original lamp model.
            drive = panel(.5, (10000, 10000), shunt=shunt) + optical_drive(**{"thermal": (.014, .024), **params})
            period = params.get("period_ms", 200)
            env = j1_envelopes(Path(temp), circuit, drive, period)
            db = 20 * np.log10(env.max(axis=1) / env.min(axis=1))
            peak = np.argmax(env[0, :period])
            _, rise, fall = cycle_shape(env[0, peak:peak + period + 1])
            if label == "shunt-12500":
                np.testing.assert_allclose(db, [7.241, 7.241, 2.462], atol=.01, rtol=0)
            writer.writerow([label, shunt, period, *db, rise, fall])


def photograph(path, out):
    from PIL import Image

    with Image.open(path) as photo:
        red = np.asarray(photo.convert("RGB"))[:, :, 0]
    height, width = red.shape
    # Peak search windows in the original photograph, in units of 1/1100 image width.
    # The screen is photographed obliquely, so locate peaks on each track separately.
    tracks = [("upper", .14, .38, [270, 380, 485, 590, 695, 800, 906]),
              ("lower", .65, .95, [320, 423, 524, 622, 719, 815, 910])]
    reference = {}
    with (out / "photo-envelope.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["track", "threshold", "cycle", "display_height_ratio", "db_if_linear",
                         "rise20_80_fraction", "fall80_20_fraction"])
        for track, top, bottom, centers in tracks:
            for threshold in (140, 150, 160, 170):
                cycles = []
                mask = red[round(top * height):round(bottom * height)] > threshold
                extent = len(mask) - mask.argmax(axis=0) - mask[::-1].argmax(axis=0)
                extent[~mask.any(axis=0)] = 0
                env = np.median(np.stack([np.roll(extent, i) for i in range(-3, 4)]), axis=0)
                peaks = []
                for center in centers:
                    a, b = [round(x * width / 1100) for x in (center - 24, center + 24)]
                    peaks.append(a + np.argmax(env[a:b]))
                for cycle, (a, b) in enumerate(zip(peaks, peaks[1:]), 1):
                    ratio, rise, fall = cycle_shape(env[a:b + 1])
                    writer.writerow([track, threshold, cycle, ratio, 20 * np.log10(ratio), rise, fall])
                    if threshold == 150:
                        cycles.append(aligned_cycle(env[a:b + 1]))
                if cycles:
                    reference[track] = np.median(cycles, axis=0)
    return reference


def opening_cases(out, reference):
    front = (HERE / "peterson_audio.cir").read_text().rsplit(".end", 1)[0]
    circuit = front + (HERE / "peterson_j1.inc").read_text()
    # Sweep one opening constant at a time. Keep the two closing constants,
    # cell endpoints, R1A and both output loads fixed.
    candidates = [(heat, 6) for heat in (14, 24, 32, 40, 44, 46, 48, 50, 52, 56, 64)]
    candidates.extend((14, photo) for photo in (16, 32, 64, 80, 96))
    curves = dict(reference)
    with tempfile.TemporaryDirectory() as temp, (out / "opening-sweep.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["lamp_rise_ms", "cell_rise_ms", "pin2_db", "pin3_db", "mono_db",
                         "rise20_80_pct", "fall80_20_pct", *[f"{track}_shape_rmse" for track in reference]])
        for heat, photo in candidates:
            drive = optical_drive(thermal=(heat / 1000, .024), photo=(photo / 1000, .016))
            env = j1_envelopes(Path(temp), circuit, panel(.5, (10000, 10000)) + drive)
            swing = 20 * np.log10(env.max(axis=1) / env.min(axis=1))
            peak = np.argmax(env[0, :200])
            cycle = env[0, peak:peak + 201]
            _, rise, fall = cycle_shape(cycle)
            shape = aligned_cycle(cycle)
            curves[f"lamp{heat}_cell{photo}"] = shape
            errors = [np.sqrt(np.mean((shape - trace)**2)) for trace in reference.values()]
            writer.writerow([heat, photo, *swing, rise * 100, fall * 100, *errors])
    with (out / "opening-envelopes.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["cycle_fraction_from_rising_midpoint", *curves])
        writer.writerows(zip(np.arange(200) / 200, *curves.values()))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--avion-photo", type=Path)
    parser.add_argument("--opening-trial", action="store_true", help="compare slower opening times at 5 Hz")
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    reference = photograph(args.avion_photo, args.output) if args.avion_photo else {}
    if args.opening_trial:
        opening_cases(args.output, reference)
    else:
        circuit_cases(args.output)
