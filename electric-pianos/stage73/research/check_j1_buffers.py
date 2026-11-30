"""Compare both live J1 pins with the loaded ngspice trace and the previous midband model.

Usage: python3 check_j1_buffers.py PROBE OUTPUT
Requires ngspice, NumPy and SoundFile.
"""
import argparse
import csv
from pathlib import Path
import subprocess
import tempfile

import numpy as np
import soundfile as sf

from check_peterson_j1 import HERE, BRIGHT, DARK, optical_drive, panel, simulate


def midband(cells, pot):
    # Previous build's nodal solve for a unit voltage at the 3.3k node.
    arm, feed = 1 / 47000, 1 / 10000
    load = 1 / 87068.2190145
    cells = 1 / np.array(cells)
    z = 1 / (cells + arm + load)
    mix = pot * (feed + arm * sum(cells*z)) / (1 + pot*(feed + 2*arm - arm*arm*sum(z)))
    return (cells + mix * arm) * z


def response(probe, directory, mode, rate, controls, resistors, hz):
    wav = directory / "impulse.wav"
    subprocess.run([str(probe), mode, str(wav), str(rate), *map(str, controls),
                    *map(str, resistors)], check=True)
    impulse, fs = sf.read(wav, always_2d=True)
    assert fs == 4 * rate and np.isfinite(impulse).all()
    # Zero-padding gives <= 1/8 Hz spacing for both lengths of impulse.
    size = 1 << (8*fs - 1).bit_length()
    bins = np.fft.rfftfreq(size, 1/fs)
    return np.stack([np.interp(hz, bins, np.fft.rfft(ch, n=size)) for ch in impulse.T], axis=1)


def check(probe, out):
    front = (HERE / "peterson_audio.cir").read_text().rsplit(".end", 1)[0]
    circuit = front + (HERE / "peterson_j1.inc").read_text()
    hz = np.r_[440 * 2**((np.arange(28, 53) - 69)/12), 1000., 5000., 10000.]
    mid_off = midband((BRIGHT, BRIGHT), 50000)[0]
    conditions = [(0., BRIGHT, BRIGHT), (.5, BRIGHT, DARK), (.5, DARK, BRIGHT),
                  (1., BRIGHT, DARK), (1., DARK, BRIGHT)]
    # vol, bass, treble. Include a high source impedance at half volume.
    settings = [(1., .5, .5), (.5, .5, .5), (1., 1., 1.)]
    with tempfile.TemporaryDirectory() as folder, (out / "j1-low-keys.csv").open("w", newline="") as f:
        directory = Path(folder)
        writer = csv.writer(f)
        writer.writerow(["volume","bass","treble","rate","intensity","cell2_ohm","cell3_ohm",
                         "j1_pin","hz","spice_db","previous_db","live_db","change_db",
                         "previous_error_db","live_error_db","previous_phase_error_deg","live_phase_error_deg"])
        max_db, max_phase = 0., 0.
        # The previous dry VST3 output can be driven through this complex
        # ratio to predict the new note waveform, including its upper partials.
        sweep = "ac dec 400 .1 30000\nwrdata trace.txt real(v({0})) imag(v({0}))"
        old_ref = simulate(directory, front, "", sweep.format("optical"))
        off = panel(0., (10000,10000)) + f"Vgl gl 0 {1/BRIGHT}\nVgr gr 0 {1/BRIGHT}\n"
        new_ref = simulate(directory, circuit, off, sweep.format("pin2"))
        assert np.array_equal(old_ref[:,0], new_ref[:,0])
        old_voltage = old_ref[:,1] + 1j * old_ref[:,2]
        ratio = (new_ref[:,1] + 1j*new_ref[:,2]) / (old_voltage * .96555815)
        np.savetxt(out / "spice-off-ratio.csv", np.column_stack([old_ref[:,0], ratio.real, ratio.imag]),
                   header="hz,real,imag", comments="", delimiter=",")
        for controls in settings:
            volume, bass, treble = controls
            config = f".param volume={volume} bass={bass} treble={treble}\n"
            for rate in (44100, 48000, 96000):
                old_front = response(probe, directory, "peterson", rate, controls, (), hz)
                for depth, left, right in conditions:
                    pot = 50000 * (1-depth)**2
                    drive = panel(depth, (10000,10000)) + f"Vgl gl 0 {1/left}\nVgr gr 0 {1/right}\n"
                    ref = simulate(directory, circuit, config + drive, "ac dec 400 20 20000\n"
                                   "wrdata trace.txt real(v(pin2)) imag(v(pin2)) real(v(pin3)) imag(v(pin3))")
                    ports = ref[:, 1::2] + 1j*ref[:, 2::2]
                    spice = np.stack([np.interp(hz, ref[:,0], ch) for ch in ports.T], axis=1)
                    # Refer both builds to physical J1 volts using the single
                    # 1 kHz off calibration. There is no per-note gain matching.
                    previous = old_front * midband((left,right),pot) / mid_off * .96555815
                    live = response(probe, directory, "j1", rate, controls, (left,right,pot), hz)
                    db = lambda v: 20*np.log10(np.abs(v))
                    delta, old_error, error = db(live/previous), db(previous/spice), db(live/spice)
                    phase = np.angle(live/spice, deg=True)
                    for ch in range(2):
                        writer.writerows([*controls,rate,depth,left,right,ch+2,freq,*values]
                            for freq,*values in zip(hz, db(spice[:,ch]), db(previous[:,ch]), db(live[:,ch]),
                                                    delta[:,ch], old_error[:,ch], error[:,ch],
                                                    np.angle(previous[:,ch]/spice[:,ch],deg=True), phase[:,ch]))
                    keys = hz < 200
                    max_db = max(max_db, np.max(abs(error[keys])))
                    max_phase = max(max_phase, np.max(abs(phase[keys])))
        print(f"E1–E3, both pins: maximum magnitude error {max_db:.5f} dB, phase {max_phase:.4f} degrees")
        assert max_db < .002 and max_phase < .01


def moving_notes(out):
    """Replay the source reconstructed from each previous dry note in the complete transient deck."""
    fs = 48000
    front = (HERE / "peterson_audio.cir").read_text().rsplit(".end", 1)[0]
    board = front.replace("Vpickup emf 0 DC 0 AC 1", ".include input.inc") + (HERE / "peterson_j1.inc").read_text()
    with tempfile.TemporaryDirectory() as folder, np.load(out / "motion-notes.npz") as notes, (
        out / "installed-half-spice.csv").open("w", newline="") as f:
        directory = Path(folder)
        writer = csv.writer(f)
        writer.writerow(["midi", "j1_pin", "live_minus_spice_rms_db", "waveform_residual_db"])
        ref = simulate(directory, front, "", "ac dec 400 .1 30000\nwrdata trace.txt real(v(optical)) imag(v(optical))")
        for note in (28, 33, 40):
            dry = notes[f"previous_off_{note}"]
            size = 1 << (2 * len(dry)).bit_length()
            hz = np.fft.rfftfreq(size, 1 / fs)
            spectrum = np.fft.rfft(dry, n=size)
            spectrum[hz < 1] = 0  # DC is blocked at the real preamp
            emf = np.fft.irfft(spectrum / np.interp(hz, ref[:,0], ref[:,1] + 1j*ref[:,2]), n=size)[:len(dry)]
            scale = .001 / max(abs(emf))
            times = np.arange(round(.8*fs)) / fs
            with (directory / "input.inc").open("w") as src:
                src.write("Vpickup emf 0 PWL(\n")
                np.savetxt(src, np.column_stack([times, scale*emf[:len(times)]]), fmt="+ %.10g %.11g")
                src.write("+)\n")
            trace = simulate(directory, board, panel(.5, (10000,10000)) + optical_drive(),
                             "tran 10u .78 .30 10u\nwrdata trace.txt v(pin2) v(pin3)")
            start, end = round(.4*fs), round(.75*fs)
            take = notes[f"current_half_{note}"][:,start:end]
            for ch in range(2):
                predicted = np.interp(np.arange(start,end)/fs, trace[:,0], trace[:,ch+1]) / (scale*.96555815)
                norm = np.linalg.norm
                level = 20*np.log10(norm(take[ch]) / norm(predicted))
                residual = 20*np.log10(norm(take[ch]-predicted) / norm(take[ch]))
                writer.writerow([note, ch+2, level, residual])
                assert abs(level) < .01 and residual < -45, (note, ch, level, residual)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("probe", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--moving-notes", action="store_true", help="Compare the installed host captures with a 5 Hz SPICE replay")
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    if args.moving_notes:
        moving_notes(args.out)
    else:
        check(args.probe.resolve(), args.out)
