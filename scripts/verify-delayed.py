"""Installed CLAP regressions for bypass, latency, and pending output."""
from math import sin, pi, isfinite
from pathlib import Path
from pleasant_clap import Harness, block, samples, state_value, midi


def check(name, plugin_id, changes, offset, synth=False):
    path = Path.home() / "Library/Audio/Plug-Ins/CLAP" / (name + ".clap") / "Contents/MacOS" / name
    h = Harness(path, plugin_id.encode())
    try:
        state = h.save_state()
        for key, value in changes.items():
            state_value(state, key, value)
        h.load_state(state)
        output = []
        for i in range(42):
            notes = [midi(16, 0x90, 36, 120)] if synth and i == 0 else []
            _, audio, _ = block(h, stimulus=.25 if i == 0 else 0, synth=synth, events=notes)
            if i == 0:
                assert samples(h, "tail") >= offset, name
                if not synth:
                    assert samples(h, "latency") == offset, name
            output.extend(audio[0])
        if not synth:
            _, audio, _ = block(h, signal=[float("nan"), float("inf"), -float("inf")] + [0.] * 125)
            assert all(isfinite(value) for channel in audio for value in channel)
            for _ in range(offset//128 + 4):
                _, audio, _ = block(h, signal=[.1] * 128)
                assert all(isfinite(value) for channel in audio for value in channel)
            assert max(map(abs, audio[0])) > 0, "failed to recover after invalid input"
        if synth:
            # With the pack installed, the acoustic kick can precede the sine.
            assert any(output[16+offset:]), name
        else:
            peak = max(range(len(output)), key=lambda i: abs(output[i]))
            assert peak == 16 + offset, (name, peak)
    finally:
        h.close()


def flattery(bypass):
    h = Harness(Path.home() / "Library/Audio/Plug-Ins/CLAP/Flattery.clap/Contents/MacOS/Flattery",
                b"com.fergler.flattery")
    try:
        state = h.save_state()
        state_value(state, "contrast_db", 12.)
        h.load_state(state)
        peaks = []
        for i in range(164):
            events = [h.parameter("Bypass", int(i == 64))] if bypass and i in (64, 144) else []
            signal = [.25*sin(2*pi*(h.time+j)*451/48000) for j in range(128)] if i < 64 else None
            _, audio, _ = block(h, events=events, signal=signal)
            peaks.append(max(map(abs, audio[0])))
        assert max(peaks[:64]) > .01
        return max(peaks[144:])
    finally:
        h.close()


if __name__ == "__main__":
    check("Composure", "com.fergler.composure", dict(lookahead_ms=10.), 480)
    check("Automixer", "com.fergler.automixer", dict(sbypass=False), 2048)
    check("SoundChef Drums", "com.soundchef.drums", dict(sub_offset=25.), 1200, True)
    reference, resumed = flattery(False), flattery(True)
    assert resumed < reference + 1e-4, (reference, resumed)
    print("Flattery reference and resumed peaks", reference, resumed)
