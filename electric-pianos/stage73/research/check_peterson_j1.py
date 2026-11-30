"""Check factory figure 11-8 through both J1 signal pins (requires ngspice and NumPy)."""
import argparse
import csv
from pathlib import Path
import subprocess
import tempfile

import numpy as np


HERE = Path(__file__).resolve().parent
# Same assumed reverse-log travel and ORP61 endpoints as the live model.
BRIGHT, DARK = 2_000, 2_000_000


def simulate(directory, circuit, controls, analysis):
    deck = directory / "j1.cir"
    deck.write_text(circuit + controls + "\n.control\nset wr_singlescale\n" +
                    analysis + "\nquit\n.endc\n.end\n")
    result = subprocess.run(["ngspice", "-b", deck.name], cwd=directory,
                            text=True, capture_output=True, check=True)
    if "Error" in result.stderr or "aborted" in result.stderr:
        raise RuntimeError(result.stderr)
    data = np.loadtxt(directory / "trace.txt")
    if not np.isfinite(data).all():
        raise ValueError("Non-finite J1 trace")
    return data


def panel(depth, loads, *, shunt=None):
    resistance = 50_000 * (1-depth)**2 if shunt is None else shunt
    return (f"Xout optical supply pin2 pin3 gl gr peterson_j1 rint={resistance}\n"
            f"Rmodule1 pin2 0 {loads[0]}\nRmodule2 pin3 0 {loads[1]}\n")


def ac(directory, circuit, output):
    measures = "real(v(optical)) imag(v(optical)) real(v(pin2)) imag(v(pin2)) real(v(pin3)) imag(v(pin3))"
    analysis = "ac dec 100 20 20000\nwrdata trace.txt " + measures
    with (output / "j1-ac.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["depth", "load2_ohm", "load3_ohm", "cell2_ohm", "cell3_ohm", "hz",
                         "optical_db", "pin2_db", "pin3_db", "pin2_phase_deg", "pin3_phase_deg"])
        # 10k is the module's input pot. Also check a 1M line input and
        # asymmetric terminations to detect a duplicated or swapped channel.
        for depth in (0., .5, 1.):
            for loads in ((10000, 10000), (1000000, 1000000), (10000, 4700)):
                for r2, r3 in ((BRIGHT, BRIGHT), (BRIGHT, DARK), (DARK, BRIGHT)):
                    control = panel(depth, loads) + f"Vgl gl 0 {1/r2}\nVgr gr 0 {1/r3}\n"
                    data = simulate(directory, circuit, control, analysis)
                    hz = data[:, 0]
                    ports = data[:, 1::2] + 1j * data[:, 2::2]
                    if len(hz) != 301 or hz[-1] < 19999:
                        raise ValueError("Incomplete J1 AC sweep")
                    db = 20 * np.log10(abs(ports))
                    phase = np.angle(ports[:, 1:], deg=True)
                    writer.writerows((depth, *loads, r2, r3, freq, *levels, *angles)
                                     for freq, levels, angles in zip(hz, db, phase))
                    if loads[0] == loads[1]:
                        if r2 == r3:
                            np.testing.assert_allclose(ports[:, 1], ports[:, 2], rtol=2e-6)
                        elif r2 == BRIGHT:
                            assert db[170, 1] > db[170, 2]
                            bright_left = ports[:, 1:].copy()
                        else:
                            np.testing.assert_allclose(ports[:, [2, 1]], bright_left, rtol=2e-6)
                    elif r2 == r3:
                        # At 20 Hz the 5 uF output caps give the more heavily
                        # loaded pin more attenuation and phase lead.
                        assert db[0, 1] > db[0, 2] + .4
                        assert np.angle(ports[0, 2] / ports[0, 1], deg=True) > 8


def optical_drive(bright=BRIGHT, dark=DARK, thermal=(.050, .024), photo=(.006, .016), period_ms=200):
    # Continuous-time counterpart of the provisional filament / photoresponse.
    # Test the traced electrical paths with the SAME light drive in both models.
    branches = (f"Vdrive1 drive1 0 pulse(0 1 0 1u 1u {period_ms/2-.001:g}m {period_ms}m)\n"
                "Bdrive2 drive2 0 V={1-v(drive1)}\n")
    for n, gate in ((1, "gl"), (2, "gr")):
        branches += f"""
Bheat{n} 0 temp{n} I={{(v(drive{n})-v(temp{n}))/(v(drive{n})>v(temp{n}) ? {thermal[0]} : {thermal[1]})}}
Cthermal{n} temp{n} 0 1
Blight{n} light{n} 0 V={{v(temp{n})^3}}
Bphoto{n} 0 cell{n} I={{(v(light{n})-v(cell{n}))/(v(light{n})>v(cell{n}) ? {photo[0]} : {photo[1]})}}
Cphoto{n} cell{n} 0 1
Bg{n} {gate} 0 V={{1/{dark}+v(cell{n})*(1/{bright}-1/{dark})}}
"""
    return branches


def j1_envelopes(directory, circuit, controls, period_ms=200):
    """Return 1 ms RMS bins over two settled cycles, at both pins and in mono."""
    source = "Vpickup emf 0 DC 0 AC 1"
    assert circuit.count(source) == 1
    circuit = circuit.replace(source, "Vpickup emf 0 SIN(0 1m 1k)")
    end = .802 + 2 * period_ms / 1000
    data = simulate(directory, circuit, controls, f"tran 10u {end:g} .79 10u\nwrdata trace.txt v(pin2) v(pin3)")
    times = .8 + np.arange(2 * period_ms * 48) / 48000
    if data[0, 0] > times[0] or data[-1, 0] < times[-1]:
        raise ValueError("Incomplete J1 transient")
    left, right = [np.interp(times, data[:, 0], ch) for ch in data[:, 1:].T]
    signals = np.array([left, right, (left + right) / 2])
    return np.sqrt(np.mean(signals.reshape(3, -1, 48)**2, axis=2))


def transient(directory, circuit, output):
    with (output / "j1-pan.csv").open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["intensity", "pin2_depth_db", "pin3_depth_db", "mono_ripple_db"])
        for depth in (0., .25, .5, .75, 1.):
            # The wrapper treats zero intensity as S1 off, modelled with equal lit cells.
            drive = optical_drive() if depth else f"Vgl gl 0 {1/BRIGHT}\nVgr gr 0 {1/BRIGHT}\n"
            envelopes = j1_envelopes(directory, circuit, panel(depth, (10000, 10000)) + drive)
            swing = 20 * np.log10(envelopes.max(axis=1) / envelopes.min(axis=1))
            assert abs(swing[0] - swing[1]) < .02
            if depth == .5:
                assert 6 < swing[0] < 8
            writer.writerow([depth, *swing])
            print(f"{depth:.0%}: J1-2 {swing[0]:.3f} dB, J1-3 {swing[1]:.3f} dB, mono {swing[2]:.3f} dB")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    out = parser.parse_args().output
    out.mkdir(parents=True, exist_ok=True)
    preamp = (HERE / "peterson_audio.cir").read_text().rsplit(".end", 1)[0]
    board = preamp + (HERE / "peterson_j1.inc").read_text()
    with tempfile.TemporaryDirectory() as folder:
        ac(Path(folder), board, out)
        transient(Path(folder), board, out)
