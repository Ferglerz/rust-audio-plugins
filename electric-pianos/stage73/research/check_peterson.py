"""Sweep the factory Peterson audio-path trace with ngspice.

Usage: python3 check_peterson.py OUTPUT_DIRECTORY
"""

import argparse
import csv
from itertools import repeat
from pathlib import Path
import subprocess
import tempfile
import wave

import numpy as np


def audition(output, responses, paths):
    import soundfile as sf

    takes = []
    for path in paths:
        samples, rate = sf.read(path)
        if rate != 48000 or samples.ndim != 1 or len(samples) < rate // 2:
            raise ValueError(f"Expected a mono 48 kHz harp take in {path}")
        fft_size = 1 << (2 * len(samples)).bit_length()
        bins = np.fft.rfftfreq(fft_size, 1 / rate)
        takes.append((bins, np.fft.rfft(samples, n=fft_size), len(samples)))

    sections = []
    for response in responses.values():
        hz, real, imag = response.T
        notes = []
        for bins, source, length in takes:
            transfer = np.interp(bins, hz, real, left=0.) + 1j * np.interp(bins, hz, imag, left=0.)
            notes.append(np.fft.irfft(source * transfer)[:length])
        body = np.concatenate([note[7200:19200] for note in notes])
        gain = .10 / np.sqrt(np.mean(body**2))
        for note in notes:
            sections.extend([gain * note, np.zeros(9600)])
        sections.append(np.zeros(14400))
    audio = np.concatenate(sections)
    peak = np.max(abs(audio))
    export_gain = min(1., .95 / peak)
    with wave.open(str(output / "peterson-eq-audition.wav"), "wb") as wav:
        wav.setparams((1, 2, 48000, 0, "NONE", "not compressed"))
        wav.writeframes(np.rint(audio * (export_gain * 32767)).astype("<i2").tobytes())


def check_probe(probe, directory, output, settings, responses):
    import soundfile as sf

    maximum = 0.
    unwarped_maximum = 0.
    max_phase = 0.
    max_discrete_phase = 0.
    with (output / "peterson-dsp-error.csv").open("w", newline="") as sink:
        writer = csv.writer(sink)
        writer.writerow(["setting", "host_hz", "hz", "spice_db", "dsp_db", "error_db",
                         "discrete_reference_db", "discrete_error_db",
                         "phase_error_deg", "discrete_phase_error_deg"])
        for setting, (bass, treble, volume) in settings.items():
            hz, real, imag = responses[setting].T
            spice_db = 20 * np.log10(np.hypot(real, imag))
            take = directory / "impulse.wav"
            for rate in (44100, 48000, 96000):
                subprocess.run([str(probe), "peterson", str(take), str(rate),
                                str(volume), str(bass), str(treble)], check=True)
                impulse, fs = sf.read(take)
                assert fs == 4 * rate
                bins = np.fft.rfftfreq(len(impulse), 1 / fs)
                audio_band = (bins >= 40) & (bins <= 10000)
                dsp = np.fft.rfft(impulse)[audio_band]
                dsp_db = 20 * np.log10(abs(dsp))
                bins = bins[audio_band]
                expected = np.interp(bins, hz, spice_db)
                error = dsp_db - expected
                analog_response = np.interp(bins, hz, real) + 1j * np.interp(bins, hz, imag)
                phase_error = np.angle(dsp / analog_response, deg=True)
                # Each harp sample is held across three trapezoidal steps.
                # Reading the middle step gives a centered three-tap hold.
                # Sum its three spectral images using the complex analog AC trace.
                fine_rate = 3 * fs
                reference = np.zeros(len(bins), dtype=complex)
                for image_hz in (bins - fs, bins, bins + fs):
                    angle = 2 * np.pi * image_hz / fine_rate
                    analog = fine_rate / np.pi * np.tan(angle / 2)
                    response = (np.interp(abs(analog), hz, real)
                                + 1j * np.sign(analog) * np.interp(abs(analog), hz, imag))
                    reference += response * (1 + 2 * np.cos(angle)) / 3
                reference_db = 20 * np.log10(abs(reference))
                discrete_error = dsp_db - reference_db
                discrete_phase_error = np.angle(dsp / reference, deg=True)
                if not np.all(np.isfinite(dsp_db)):
                    raise AssertionError(f"Invalid impulse response for {setting} at {rate} Hz")
                maximum = max(maximum, float(np.max(abs(discrete_error))))
                unwarped_maximum = max(unwarped_maximum, float(np.max(abs(error))))
                max_phase = max(max_phase, float(np.max(abs(phase_error))))
                max_discrete_phase = max(max_discrete_phase, float(np.max(abs(discrete_phase_error))))
                writer.writerows(zip(repeat(setting), repeat(rate), bins, expected, dsp_db,
                                     error, reference_db, discrete_error, phase_error,
                                     discrete_phase_error))
    print(f"Peterson DSP maximum deviation: {unwarped_maximum:.3f} dB at equal frequencies, "
          f"{maximum:.3f} dB with the discrete sampling response included")
    print(f"Maximum phase error: {max_phase:.3f} degrees at equal frequencies, "
          f"{max_discrete_phase:.3f} degrees with sampling included")
    if unwarped_maximum > .10 or maximum > .01 or max_phase > .5 or max_discrete_phase > .05:
        raise AssertionError("Peterson DSP exceeds the analog or discrete response tolerance")


def run(output, harp_taps, probe):
    circuit, end = Path(__file__).with_name("peterson_audio.cir").read_text().rsplit(".end", 1)
    if end.strip():
        raise ValueError("Expected .end at the end of the circuit")
    settings = {
        "center": (0.5, 0.5, 1.),
        "bass-min": (0., 0.5, 1.),
        "bass-max": (1., 0.5, 1.),
        "treble-min": (0.5, 0., 1.),
        "treble-max": (0.5, 1., 1.),
        "volume-half": (0.5, 0.5, 0.5),
    }
    if probe:
        settings.update({
            "volume-min": (0.5, 0.5, 0.),
            "mixed": (0.25, 0.75, 0.2),
            "full-boost": (1., 1., 1.),
        })
    output.mkdir(parents=True, exist_ok=True)
    responses = {}
    with tempfile.TemporaryDirectory() as folder, (output / "peterson-audio.csv").open("w", newline="") as sink:
        directory = Path(folder)
        deck = directory / "sweep.cir"
        table = directory / "sweep.txt"
        writer = csv.writer(sink)
        writer.writerow(["setting", "bass", "treble", "volume", "hz", "gain_db"])
        for setting, (bass, treble, volume) in settings.items():
            high_hz = 2_000_000 if probe else 20_000
            deck.write_text(circuit + f"""
.param bass={bass} treble={treble} volume={volume}
.control
set wr_singlescale
ac dec 400 20 {high_hz}
wrdata sweep.txt real(v(optical)) imag(v(optical))
quit
.endc
.end
""")
            subprocess.run(["ngspice", "-b", deck.name], cwd=directory,
                           stdout=subprocess.DEVNULL, check=True)
            response = np.loadtxt(table)
            points = 2001 if probe else 1201
            if response.shape != (points, 3) or not np.isfinite(response).all():
                raise ValueError(f"Invalid ngspice trace for {setting}")
            responses[setting] = response
            gain = 20 * np.log10(np.hypot(response[:, 1], response[:, 2]))
            writer.writerows((setting, bass, treble, volume, hz, db)
                             for hz, db in zip(response[:, 0], gain))
            print(setting, np.round(np.interp([80, 1000, 5000], response[:, 0], gain), 2))
        if probe:
            check_probe(probe.resolve(), directory, output, settings, responses)
    if harp_taps:
        audition(output, {k: responses[k] for k in tuple(settings)[:5]}, harp_taps)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--harp-taps", nargs="+", type=Path, help="Mono 48 kHz WAV files")
    parser.add_argument("--probe", type=Path, help="Built Stage 73 probe executable")
    args = parser.parse_args()
    run(args.output, args.harp_taps, args.probe)
