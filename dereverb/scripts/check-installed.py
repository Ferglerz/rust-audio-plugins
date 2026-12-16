#!/usr/bin/env python3
"""Minimal offline CLAP host: checks the installed processor, not a DAW session.

No third-party Python packages. Exercises plugin lifecycle, parameter flushing,
variable block sizes, real inference, resampling, and host latency reporting.
"""
import argparse
import ctypes as c
import json
import math
from pathlib import Path
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
from pleasant_clap import (
    P, U, F, Version, Entry, Host, Factory, Plugin, Header as EventHeader,
    ParamEvent as ParamValue, Transport, ParamInfo, Params, InputStream, OutputStream,
    StateExtension as State, InEvents as InputEvents, OutEvents as OutputEvents,
    Audio, Process, Render,
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", nargs="?", type=Path,
                        default=Path.home() / "Library/Audio/Plug-Ins/CLAP/Dereverb.clap")
    parser.add_argument("--vocal-preview", action="store_true")
    args = parser.parse_args()
    bundle = args.bundle
    library = c.CDLL(str(bundle / "Contents/MacOS/Dereverb"))
    entry = Entry.in_dll(library, "clap_entry")
    assert entry.init(str(bundle).encode()), "CLAP entry initialization failed"
    host = Host(Version(1, 2, 0), None, b"Dereverb offline check", b"Fergler", b"", b"1",
                F(P, P, c.c_char_p)(lambda *_: None), *[F(None, P)(lambda *_: None) for _ in range(3)])
    factory_ptr = entry.factory(b"clap.plugin-factory")
    factory = c.cast(factory_ptr, c.POINTER(Factory)).contents
    assert factory.count(factory_ptr) == 1
    plugin_ptr = factory.create(factory_ptr, c.byref(host), b"com.fergler.dereverb")
    assert plugin_ptr, "CLAP factory did not create Dereverb"
    plugin = c.cast(plugin_ptr, c.POINTER(Plugin)).contents
    assert plugin.init(plugin_ptr), "CLAP plugin initialization failed"
    render = c.cast(plugin.extension(plugin_ptr, b"clap.render"), c.POINTER(Render)).contents
    assert render.set(plugin_ptr, 1), "host could not request offline processing"
    params = c.cast(plugin.extension(plugin_ptr, b"clap.params"), c.POINTER(Params)).contents
    parameters = {}
    for index in range(params.count(plugin_ptr)):
        parameter = ParamInfo()
        assert params.info(plugin_ptr, index, c.byref(parameter))
        parameters[parameter.name] = parameter
    info = parameters[b"Strength"]
    # NIH-plug exposes continuous CLAP values normalized to 0..1; text is percent.
    assert info.name == b"Strength" and (info.minimum, info.maximum, info.default) == (0, 1, 1)
    guard = parameters[b"Transient Guard"]
    assert (guard.minimum, guard.maximum, guard.default) == (0, 1, 1)
    assert not guard.flags & 1, "Transient Guard must be continuous"
    quality = parameters[b"Quality"]
    assert quality.name == b"Quality" and (quality.minimum, quality.maximum, quality.default) == (0, 1, 0)
    assert not quality.flags & (1 << 5), "Quality must not be automatable"
    engine = parameters[b"Engine"]
    assert (engine.minimum, engine.maximum, engine.default) == (0, 3 if args.vocal_preview else 2, 0)
    assert (b"Dryness" in parameters) == args.vocal_preview
    if args.vocal_preview:
        dryness = parameters[b"Dryness"]
        assert (dryness.minimum, dryness.maximum, dryness.default) == (0, 1, 0)
        assert dryness.flags & (1 << 5) and not dryness.flags & 1, "Dryness must be continuous and automatable"
    assert not engine.flags & (1 << 5), "Engine must not be automatable"
    no_events = InputEvents(None, F(U, P)(lambda _: 0), F(P, P, U)(lambda *_: None))
    out_events = OutputEvents(None, F(c.c_bool, P, P)(lambda *_: True))
    event = ParamValue(EventHeader(c.sizeof(ParamValue), 0, 0, 5, 0), info.id, info.cookie, -1, -1, -1, -1, 0.0)
    change = InputEvents(None, F(U, P)(lambda _: 1), F(P, P, U)(lambda *_: c.addressof(event)))
    params.flush(plugin_ptr, c.byref(change), c.byref(out_events))
    latency_ptr = plugin.extension(plugin_ptr, b"clap.latency")
    latency_fn = c.cast(latency_ptr, c.POINTER(F(U, P))).contents
    sources = [(c.c_float * 512)() for _ in range(2)]
    destinations = [(c.c_float * 512)() for _ in range(2)]
    source_ptrs = (c.POINTER(c.c_float) * 2)(*sources)
    destination_ptrs = (c.POINTER(c.c_float) * 2)(*destinations)
    inputs, outputs = Audio(source_ptrs, None, 2, 0, 0), Audio(destination_ptrs, None, 2, 0, 0)
    block = Process(0, 0, None, c.pointer(inputs), c.pointer(outputs), 1, 1, c.pointer(no_events), c.pointer(out_events))
    transport = Transport()
    transport.header = EventHeader(c.sizeof(Transport), 0, 0, 9, 0)
    transport.flags = 1 << 4  # Playing throughout every mode change.
    block.transport = c.addressof(transport)
    for rate in [44100, 48000, 96000, 192000]:
        assert plugin.activate(plugin_ptr, rate, 1, 512), f"activation failed at {rate}"
        assert plugin.start(plugin_ptr)
        latency = latency_fn(plugin_ptr)
        base = 2880
        expected = base if rate == 48000 else math.ceil(64 + (base + 64) * rate / 48000) + math.ceil(rate / 48000) + 2
        assert latency == expected, (rate, latency, expected)
        wet_levels = []
        steady_time = 0
        paths = [
            (0, 0, "Live"), (0, 1, "High Quality"), (1, 0, "NARA-WPE 10 ms"),
            (1, 1, "NARA-WPE 20 ms"), (2, 1, "DTLN Denoise"),
        ]
        if args.vocal_preview:
            paths += [(3, 1, "Vocal Natural"), (3, 1, "Vocal Dry")]
        for algorithm, mode, name in paths:
            event.id, event.cookie, event.value = engine.id, engine.cookie, algorithm
            params.flush(plugin_ptr, c.byref(change), c.byref(out_events))
            event.id, event.cookie, event.value = quality.id, quality.cookie, mode
            params.flush(plugin_ptr, c.byref(change), c.byref(out_events))
            if algorithm == 3:
                event.id, event.cookie = dryness.id, dryness.cookie
                event.value = float(name == "Vocal Dry")
                params.flush(plugin_ptr, c.byref(change), c.byref(out_events))
                vocal_wet = []
            event.id, event.cookie = info.id, info.cookie
            position, calls = 0, 0
            squared_error, squared_signal, wet_energy, processing_time = 0.0, 0.0, 0.0, 0.0
            for amount in [100.0, 0.0]:
                event.value = amount / 100.0
                params.flush(plugin_ptr, c.byref(change), c.byref(out_events))
                # Render the newly selected wet mode during playback without a reset.
                if amount == 0:
                    plugin.reset(plugin_ptr)
                position = 0
                total = rate // 2 + latency
                while position < total:
                    count = min([1, 17, 128, 257, 511][calls % 5], total - position)
                    for i in range(count):
                        value = 0.3 * math.sin(math.tau * 997 * (position + i) / rate)
                        sources[0][i] = sources[1][i] = value
                    block.frames, block.steady = count, steady_time
                    start = time.perf_counter()
                    assert plugin.process(plugin_ptr, c.byref(block)) != 0, "CLAP_PROCESS_ERROR"
                    processing_time += time.perf_counter() - start
                    for i in range(count):
                        value = destinations[0][i]
                        assert math.isfinite(value) and abs(value) < 1.0
                        assert abs(value - destinations[1][i]) < 1e-5, "stereo channels diverged"
                        if position + i > latency + max(512, rate // 100):
                            original = 0.3 * math.sin(math.tau * 997 * (position + i - latency) / rate)
                            if amount == 0:
                                squared_error += (value - original) ** 2
                                squared_signal += original ** 2
                            else:
                                wet_energy += value ** 2
                                if algorithm == 3 and position + i > latency + rate // 4:
                                    vocal_wet.append(value)
                    position += count
                    steady_time += count
                    calls += 1
            assert latency_fn(plugin_ptr) == latency, "latency changed during playback"
            if algorithm == 3:
                # Vocal may leave a clean tone close to unity. Compare the two
                # settled endpoints to detect missing weights or a disconnected slider.
                if name == "Vocal Natural":
                    natural = vocal_wet
                else:
                    assert max(abs(a-b) for a, b in zip(natural, vocal_wet)) > 1e-5, "Vocal endpoints identical"
            else:
                assert wet_energy < squared_signal * 0.95, "Strength did not engage the selected engine"
            wet_levels.append(10 * math.log10(max(wet_energy / squared_signal, 1e-30)))
            error = math.sqrt(squared_error / squared_signal)
            assert error < 0.001, f"{rate} Hz reconstruction error: {error}"
            print(f"{name} {rate} Hz: latency {latency} samples ({latency * 1000 / rate:.2f} ms), aligned error {error:.2g}, processing RTF {processing_time / (2 * total / rate):.3f}")
            if rate == 48000:
                # Exercise the new curve through the installed host parameter API.
                event.value = 1
                params.flush(plugin_ptr, c.byref(change), c.byref(out_events))
                weights = [parameters[b"Weight: " + label] for label in
                           [b"quietest", b"quiet", b"middle", b"loud", b"loudest"]]
                for parameter in weights:
                    event.id, event.cookie, event.value = parameter.id, parameter.cookie, 0
                    params.flush(plugin_ptr, c.byref(change), c.byref(out_events))
                plugin.reset(plugin_ptr)
                worst = 0.0
                for position in range(0, 12000, 480):
                    for i in range(480):
                        sources[0][i] = sources[1][i] = 0.3 * math.sin(math.tau * 997 * (position + i) / rate)
                    block.frames, block.steady = 480, steady_time
                    assert plugin.process(plugin_ptr, c.byref(block)) != 0
                    steady_time += 480
                    for i in range(480):
                        original = 0.0 if position + i < latency else 0.3 * math.sin(math.tau * 997 * (position + i - latency) / rate)
                        worst = max(worst, abs(destinations[0][i] - original))
                assert worst < 3e-6, f"{name}: zero curve did not produce aligned dry audio: {worst}"
                for parameter in weights:
                    event.id, event.cookie, event.value = parameter.id, parameter.cookie, 1
                    params.flush(plugin_ptr, c.byref(change), c.byref(out_events))
        assert len({round(level, 1) for level in wet_levels[:4]}) == 4, (rate, wet_levels)
        plugin.stop(plugin_ptr)
        plugin.deactivate(plugin_ptr)
    curve_values = {b"Engine": 2, b"Transient Guard": 0.37, b"Level reference": 1, b"Weight: quietest": 0.05,
                    b"Weight: quiet": 0.2, b"Weight: middle": 0.4,
                    b"Weight: loud": 0.8, b"Weight: loudest": 1.0}
    if args.vocal_preview:
        curve_values.update({b"Engine": 3, b"Dryness": 0.61})
    for name, value in curve_values.items():
        parameter = parameters[name]
        event.id, event.cookie, event.value = parameter.id, parameter.cookie, value
        params.flush(plugin_ptr, c.byref(change), c.byref(out_events))
    state = c.cast(plugin.extension(plugin_ptr, b"clap.state"), c.POINTER(State)).contents
    saved = bytearray()
    def write(_, data, length):
        saved.extend(c.string_at(data, length))
        return length
    writer = OutputStream(None, F(c.c_int64, P, P, c.c_uint64)(write))
    assert state.save(plugin_ptr, c.byref(writer))
    for name in curve_values:
        parameter = parameters[name]
        event.id, event.cookie, event.value = parameter.id, parameter.cookie, 0
        params.flush(plugin_ptr, c.byref(change), c.byref(out_events))
    event.id, event.cookie, event.value = quality.id, quality.cookie, 0
    params.flush(plugin_ptr, c.byref(change), c.byref(out_events))
    offset = 0
    def read(_, data, length):
        nonlocal offset
        part = bytes(saved[offset:offset + length])
        c.memmove(data, part, len(part))
        offset += len(part)
        return len(part)
    reader = InputStream(None, F(c.c_int64, P, P, c.c_uint64)(read))
    assert state.load(plugin_ptr, c.byref(reader))
    restored = c.c_double()
    get_value = F(c.c_bool, P, U, c.POINTER(c.c_double))(params.value)
    assert get_value(plugin_ptr, quality.id, c.byref(restored)) and restored.value == 1, "Quality preset state did not restore"
    for name, expected in curve_values.items():
        assert get_value(plugin_ptr, parameters[name].id, c.byref(restored))
        assert abs(restored.value - expected) < 1e-6, f"{name!r}: curve preset state did not restore"
    # NIH-plug accepts plain JSON even when it saves compressed state.
    for old, expected in [(True, 1.0), (False, 0.0)]:
        legacy = {"params": {"transient_guard": {"bool": old}}, "fields": {}}
        payload = json.dumps(legacy).encode()
        saved[:] = len(payload).to_bytes(8, "little") + payload
        offset = 0
        assert state.load(plugin_ptr, c.byref(reader))
        assert get_value(plugin_ptr, guard.id, c.byref(restored)) and restored.value == expected, (
            f"Legacy Transient Guard {old} did not restore as {expected}"
        )
    plugin.destroy(plugin_ptr)
    entry.deinit()
    print("Installed CLAP offline mode switching, fixed latency, preset restore (including legacy Transient Guard), variable blocks, DPDFNet, NARA-WPE, and DTLN verified.")


if __name__ == "__main__":
    main()
