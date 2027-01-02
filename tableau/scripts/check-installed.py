"""Verify the installed Tableau CLAP and optionally record its direct output."""
import argparse
from array import array
from copy import deepcopy
import hashlib
import json
import statistics
import math
import re
from pathlib import Path
import sys
import wave

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
from pleasant_clap import Harness, block, midi, samples, state_value

BINARY = Path.home() / "Library/Audio/Plug-Ins/CLAP/Tableau.clap/Contents/MacOS/Tableau"
RATE = 48000


def channels():
    """Map DSP indices used by the test patches to the grouped automation layout."""
    source = (Path(__file__).resolve().parents[1] / "src/patch.rs").read_text()
    body = source.split("pub const DESTINATIONS:", 1)[1].split("= [", 1)[1].split("];", 1)[0]
    # Keep symbolic destinations intact, including array indices and offsets.
    entries = [part.strip() for part in re.sub(r"//.*", "", body).split(",") if part.strip()]
    layout = [int(key) if key.isdecimal() else key for key in entries]
    assert len(layout) == len(set(layout)) == 528
    return {index: n for n, index in enumerate(layout)}


CHANNEL = channels()


def knob(state, index, value):
    state_value(state, f"t47_v_{CHANNEL[index]+1}", value)


def depth(state, source, index, amount):
    state_value(state, f"t47_d_{source+1}_{CHANNEL[index]+1}", amount)


def routed_patch(initial):
    routed = deepcopy(initial)
    state_value(routed, "t47_md_4", 1.0)   # LFO 1 to scene 4
    state_value(routed, "t47_md_28", 0.65)   # Env 2 to scene 3
    state_value(routed, "t47_mn_28", True)
    return routed


def check_envelope_link(h):
    """Exercise CC1 across one held note and compare against static endpoints."""
    state = h.save_state()
    assert state["version"] == "0.48.0"
    assert "t48_scenes" in state["fields"] and "t48_modulators" in state["fields"]
    for start in (13, 32, 36, 276):
        for stage, value in enumerate((0., 0., 0.18, 0.25)):
            knob(state, start + stage, value)
    for key, value in [("LINK_ADSR", 0.), ("LINK_ADSR + 1", 0.),
                       ("LINK_ADSR + 2", 0.85), ("LINK_ADSR + 3", 0.25)]:
        knob(state, key, value)
    # Isolate the blend from the factory wheel-to-cutoff assignment.
    depth(state, 4, 10, 0.)
    knob(state, "AMP_LINK", 0.)
    depth(state, 4, "AMP_LINK", 1.)

    def phrase(patch, positions):
        h.load_state(patch)
        levels = []
        for i, position in enumerate(positions):
            events = [midi(0, 0xB0, 1, position)]
            if i == 0:
                events.append(midi(1, 0x90, 60, 110))
            samples = []
            for step in range(16):
                _, data, _ = block(h, 512, events=events if step == 0 else [], synth=True)
                assert all(map(math.isfinite, data[0]))
                if step >= 8:
                    samples.extend(data[0])
            levels.append(math.sqrt(statistics.mean(x*x for x in samples)))
        return levels

    sweep = [0, 64, 127, 0]
    levels = phrase(state, sweep)
    saved = h.save_state()
    assert levels == phrase(saved, sweep)
    assert levels[0] < levels[1] < levels[2] and levels[3] < levels[1], levels
    for value in (0., 1.):
        static = deepcopy(saved)
        knob(static, "AMP_LINK", value)
        depth(static, 4, "AMP_LINK", 0.)
        assert phrase(static, [0]) == phrase(saved, [int(value * 127)])
    print("Verified amp envelope endpoints, CC1 sweep, return and state reload.")


def check(h, engines_only=False):
    assert samples(h, "latency") == 12
    assert len(set(h.ids.values())) == len(h.ids) == h.params.count(h.ptr)
    initial = h.save_state()
    assert json.loads(initial["fields"]["t47_keep-patch-tails"]) is True

    def chord(state):
        h.load_state(state)
        data = []
        for step in range(32):
            strikes = [midi(33, 0x90, k, 90) for k in (48, 55, 63)] if step == 0 else []
            _, audio, _ = block(h, 512, events=strikes, synth=True)
            data.extend(audio[0])
        assert not any(data[:33])
        assert all(map(math.isfinite, data)) and max(map(abs, data)) > 0.005
        return data

    direct = chord(initial)
    probe = deepcopy(initial)
    depth(probe, 3, 31, -0.4)
    design = json.loads(probe["fields"]["t48_modulators"])
    assert [g["mode"] for g in design["gestures"]] == ["Direct"] * 3
    velocity = design["gestures"][2]
    velocity["formula"] = "1-v"
    renders = []
    for mode in ("Direct", "Shaped", "Formula"):
        velocity["mode"] = mode
        probe["fields"]["t48_modulators"] = json.dumps(design)
        result = chord(probe)
        assert result == chord(h.save_state()), mode
        renders.append(result)
    assert renders[0] != renders[2] and renders[0] != direct
    print("Verified Velocity modes and state reload.")
    for source in (28, 29, 30):
        probe = deepcopy(initial)
        if source == 30:
            for key, value in [(132, 0.12), (133, 0.7), (137, 0.5), (138, 1.)]:
                knob(probe, key, value)
        reference = chord(probe)
        depth(probe, source, 31, -0.4)
        changed = chord(probe)
        assert changed != reference and chord(h.save_state()) == changed
    print("Verified chord size, chord span and compressor gain reduction through state reload.")
    # Exercise the new controls via the installed host parameter map.
    basic = deepcopy(initial)
    library = json.loads(basic["fields"]["t47_source-library"])
    library["engines"][0] = "Basic"
    basic["fields"]["t47_source-library"] = json.dumps(library)
    for key in (9, 46):
        knob(basic, key, 0.)
    for key in ("OSC_TRACK[0]", "OSC_TRACK[1]", "OSC_TRACK[2]"):
        assert initial["params"][f"t47_v_{CHANNEL[key]+1}"] == {"f32": 1.0}
    def compare(patches):
        fingerprints = set()
        for patch in patches:
            data = chord(patch)
            assert data == chord(h.save_state())
            fingerprints.add(tuple(data))
        assert len(fingerprints) == len(patches)
    for key in ("OSC_SYMMETRY[0]", "OSC_SYMMETRY[1]", "OSC_SYMMETRY[2]"):
        assert initial["params"][f"t47_v_{CHANNEL[key]+1}"] == {"f32": 0.5}
    # Check both directions against the same audible carrier without modulation.
    for level, keys in [(0., ("NOISE_PM", "NOISE_FM", "NOISE_RING")),
                        (0.6, ("NOISE_PM + 3", "NOISE_FM + 3", "NOISE_RING + 3"))]:
        carrier = deepcopy(initial)
        knob(carrier, 221, level)
        knob(carrier, 85, 1.)
        if level:
            for key in (4, 9, 46):
                knob(carrier, key, 0.)
        patches = [carrier]
        for key in keys:
            probe = deepcopy(carrier)
            knob(probe, key, 0.68)
            patches.append(probe)
        compare(patches)
    print("Verified bidirectional noise modulation and state reload.")
    for osc, key in enumerate((244, 245, 519)):
        dry = deepcopy(initial)
        for j, level in enumerate((4, 9, 46)):
            knob(dry, level, 0.55 if j == osc else 0.)
        wet = deepcopy(dry)
        knob(wet, key, 0.45)
        compare([dry, wet])
        other = deepcopy(dry)
        knob(other, (245, 519, 244)[osc], 0.45)
        assert chord(dry) == chord(other), osc
    print("Verified independent oscillator warmth and state reload.")
    skew = []
    for amount in (0.15, 0.5, 0.85):
        patch = deepcopy(basic)
        knob(patch, "OSC_SYMMETRY[0]", amount)
        skew.append(patch)
    compare(skew)

    def phrase(state):
        h.load_state(state)
        events = {0: (0x90, 60), 6: (0x90, 72), 10: (0x90, 65),
                  20: (0x80, 72), 25: (0x80, 65), 30: (0x80, 60)}
        data = []
        for step in range(36):
            strikes = [midi(17, *events[step], 90)] if step in events else []
            _, audio, _ = block(h, 512, events=strikes, synth=True)
            data.extend(audio[0])
        assert all(map(math.isfinite, data)) and max(map(abs, data)) > 0.005
        return tuple(data)

    performance = json.loads(initial["fields"]["t47_performance"])
    assert performance["priority"] == "Last" and performance["glide_mode"] == "Time"
    assert performance["retrigger"] == ["Follow"] * 4
    assert performance["glide_curve"] == "Linear"
    assert json.loads(initial["fields"]["t47_voicing"]) is None
    curves = set()
    for curve in ("Linear", "EaseIn", "EaseOut", "SCurve", "Steps"):
        patch = deepcopy(basic)
        knob(patch, 139, 0.25)
        setup = dict(performance, mode="Poly", glide_curve=curve)
        patch["fields"]["t47_performance"] = json.dumps(setup)
        patch["fields"]["t47_voicing"] = json.dumps("Legato")
        audio = phrase(patch)
        saved = h.save_state()
        assert json.loads(saved["fields"]["t47_voicing"]) == "Legato"
        assert json.loads(saved["fields"]["t47_performance"]) == setup
        assert phrase(saved) == audio
        curves.add(audio)
        # Removing the override must immediately restore the underlying patch.
        patch["fields"]["t47_voicing"] = json.dumps(None)
        assert phrase(patch) != audio
        patch["fields"]["t47_performance"] = json.dumps(dict(setup, mode="Legato"))
        assert phrase(patch) == audio
    assert len(curves) == 5
    print("Verified all five glide curves and the separate voicing override through state reload.")
    signatures = set()
    for priority, glide, retrigger in [
            ("Last", "Time", "Follow"), ("High", "Time", "Follow"),
            ("Low", "Time", "Follow"), ("Last", "Rate", "Follow"),
            ("Last", "Time", "Always")]:
        patch = deepcopy(basic)
        knob(patch, 139, 0.16)
        knob(patch, "LINK_ADSR", 0.35)
        setup = dict(performance, mode="Legato", priority=priority, glide_mode=glide,
                     retrigger=[retrigger, "Hold", "Follow", "Always"])
        patch["fields"]["t47_performance"] = json.dumps(setup)
        data = phrase(patch)
        saved = h.save_state()
        assert json.loads(saved["fields"]["t47_performance"]) == setup
        assert phrase(saved) == data
        signatures.add(data)
        if priority == "Last" and retrigger == "Follow":
            routed = deepcopy(patch)
            depth(routed, 27, 31, -0.35)  # Glide velocity to Output
            moving = phrase(routed)
            assert moving[:6 * 512] == data[:6 * 512] and moving != data
            assert phrase(h.save_state()) == moving
            knob(patch, 139, 0.)
            knob(routed, 139, 0.)
            assert phrase(routed) == phrase(patch)
    assert len(signatures) == 5
    print("Verified symmetry, mono priority, glide velocity and retrigger through state reload.")
    shapes = []
    for x, y, tracking in [(0,0,1), (1,0,1), (0,1,1), (1,1,1),
                           (0.35,0.75,1), (0.35,0.75,0.5), (0.35,0.75,0)]:
        shape = deepcopy(basic)
        for key, value in [("WAVE_X[0]", x), ("WAVE_Y[0]", y), ("OSC_TRACK[0]", tracking)]:
            knob(shape, key, float(value))
        shapes.append(shape)
    compare(shapes)
    # Compare the six classic cores through the same corner of filter 1.
    classic = []
    for core in range(16, 22):
        patch = deepcopy(basic)
        for key, value in [(10, 0.57), (11, 0.62), (154, core / 21), (155, 1.), (332, 0.), (333, 0.)]:
            knob(patch, key, value)
        classic.append(patch)
    compare(classic)
    print("Six classic filter cores produced distinct audio and survived state reload.")
    for key, values, common in [(479, (0., 0.5, 1.), {484: 0.62, 485: 1.}),
                                (157, (0., 0.9, 1.), {156: 0.7})]:
        patches = []
        for v in values:
            patch = deepcopy(basic)
            for control, value in {**common, key: v}.items():
                knob(patch, control, value)
            patches.append(patch)
        compare(patches)
    noise = []
    for colour in ("White", "Pink", "Brown"):
        patch = deepcopy(basic)
        knob(patch, 4, 0.)
        knob(patch, 221, 0.7)
        design = json.loads(patch["fields"]["t48_modulators"])
        design["input"]["aux_send"] = colour
        patch["fields"]["t48_modulators"] = json.dumps(design)
        noise.append(patch)
    compare(noise)
    print("Verified waveform mixing, tracking, J Chorus modes, drive types and Feed colours.")
    # A stack must react to both voice patterns, with state restored exactly.
    stack = deepcopy(initial)
    for key, amount in [(49, 1.), (238, .35), (240, .45), (246, .4), (446, 0.)]:
        knob(stack, key, amount)
    poly = chord(stack)
    knob(stack, 446, 1.)
    lanes = chord(stack)
    knob(stack, 446, .5)
    mixed = chord(stack)
    assert len({tuple(poly), tuple(lanes), tuple(mixed)}) == 3
    design = json.loads(stack["fields"]["t48_modulators"])
    design["offsets"][11][0] = .5
    stack["fields"]["t48_modulators"] = json.dumps(design)
    edited = chord(stack)
    assert edited != mixed and chord(h.save_state()) == edited
    for key in (222, 417, 420, 423, 426, 429):
        layer = deepcopy(initial)
        knob(layer, 46, .4)
        dry = chord(layer)
        knob(layer, key, .5)
        wet = chord(layer)
        assert wet != dry and chord(h.save_state()) == wet, key
    source = source_patch(initial)
    outputs = set()
    for kind in ("Sample", "Granular", "Resynthesis", "Additive"):
        solo = deepcopy(source)
        library = json.loads(solo["fields"]["t47_source-library"])
        library["engines"][0] = kind
        solo["fields"]["t47_source-library"] = json.dumps(library)
        knob(solo, 9, 0.)
        knob(solo, 46, 0.)
        knob(solo, 210, float(kind == "Granular"))
        data = chord(solo)
        saved = h.save_state()
        assert json.loads(saved["fields"]["t47_source-library"])["engines"][0] == kind
        assert data != direct and chord(saved) == data, kind
        outputs.add(tuple(data))
    assert len(outputs) == 4
    if engines_only:
        print("Four oscillator engines produced distinct audio and survived state reload.")
        return
    scene = deepcopy(initial)
    state_value(scene, "t47_cue", 3)
    tine = chord(scene)
    assert tine != direct
    via_morph = deepcopy(initial)
    state_value(via_morph, "t47_m_3", 1.0)
    assert tine == chord(via_morph), "full morph must land exactly on the target"

    # The performance matrix survives reload, independently of the scene bank.
    routed = routed_patch(initial)
    motion = chord(routed)
    assert motion != direct
    restored = h.save_state()
    assert restored["fields"]["t48_scenes"] == initial["fields"]["t48_scenes"]
    assert chord(restored) == motion
    state_value(restored, "t47_mb_28", True)
    assert chord(restored) != motion
    state_value(restored, "t47_mb_4", True)
    assert chord(restored) == direct
    stale = deepcopy(routed)
    stale["version"] = "0.44.0"
    assert chord(stale) == direct
    assert h.save_state()["params"] == initial["params"]

    # Each new pad coordinate is addressable and reaches the audio path.
    triangle = deepcopy(initial)
    knob(triangle, 21, 0.62)
    knob(triangle, 22, 0.5)
    clip = chord(triangle)
    knob(triangle, 322, 1.)
    bridge = chord(triangle)
    assert clip != bridge and chord(h.save_state()) == bridge
    # This short render covers the positive half-cycle. Test the upper
    # boundary, then use a negative depth to move back into the triangle.
    depth(triangle, 0, 322, 0.7)
    assert chord(triangle) == bridge
    depth(triangle, 0, 322, -0.7)
    swept = chord(triangle)
    assert swept != bridge and chord(h.save_state()) == swept

    cores = deepcopy(initial)
    knob(cores, 155, 1.)
    knob(cores, 332, 0.5)
    sweep = chord(cores)
    knob(cores, 333, 0.5)
    center = chord(cores)
    assert sweep != center and chord(h.save_state()) == center

    equalized = deepcopy(initial)
    knob(equalized, 125, 0.7)
    knob(equalized, 131, 1.)
    wet = chord(equalized)
    assert wet != direct and chord(h.save_state()) == wet
    # Each extended source can drive Ripple by itself, including after reload.
    for index in range(8):
        patch = deepcopy(initial)
        key = 29 + 5 * index
        state_value(patch, f"t47_md_{key}", 1.0)
        state_value(patch, f"t47_mn_{key}", True)
        if index >= 4:
            state_value(patch, f"t47_macro_{index-3}", 0.75)
        wet = chord(patch)
        assert wet != direct, key
        assert chord(h.save_state()) == wet, key

    for src in range(15, 21):
        patch = deepcopy(initial)
        key = 4 + 5 * src
        state_value(patch, f"t47_md_{key}", 1.)
        wet = chord(patch)
        assert wet != direct and chord(h.save_state()) == wet
        design = json.loads(patch["fields"]["t48_modulators"])
        design["scene_via"][src][3] = 10  # Macro 1
        patch["fields"]["t48_modulators"] = json.dumps(design)
        assert chord(patch) == direct
        state_value(patch, "t47_macro_1", 1.)
        assert chord(patch) == wet

    # Slew and quantize Env 7 to Ripple without changing its source.
    conditioned = deepcopy(initial)
    state_value(conditioned, "t47_md_99", 1.)
    state_value(conditioned, "t47_mn_99", True)
    unfiltered = chord(conditioned)
    design = json.loads(conditioned["fields"]["t48_modulators"])
    design["timing"][0] = dict(key=1+19*(len(CHANNEL)+5)+len(CHANNEL)+3, time=6, steps=4)
    conditioned["fields"]["t48_modulators"] = json.dumps(design)
    filtered = chord(conditioned)
    assert filtered != unfiltered and filtered == chord(h.save_state())

    custom = demo_patch(initial)
    state_value(custom, "t47_md_4", 1.0)
    heard = chord(custom)
    assert heard != direct and chord(h.save_state()) == heard
    design = json.loads(custom["fields"]["t48_modulators"])
    design["scene"][0][3] = 1
    custom["fields"]["t48_modulators"] = json.dumps(design)
    assert chord(custom) != heard

    # Reopen an edited slot and verify its name, sound, and inherited controls.
    saved = deepcopy(initial)
    bank = json.loads(saved["fields"]["t48_scenes"])
    bank["slots"][4] = deepcopy(bank["slots"][2])
    bank["slots"][4]["name"] = "Copy"
    saved["fields"]["t48_scenes"] = json.dumps(bank)
    state_value(saved, "t47_cue", 5)
    assert chord(saved) == tine
    reopened = h.save_state()
    assert json.loads(reopened["fields"]["t48_scenes"])["slots"][4]["name"] == "Copy"
    assert chord(reopened) == tine
    bank["slots"][4]["sound"]["knobs"][CHANNEL[31]] = 0.42
    saved["fields"]["t48_scenes"] = json.dumps(bank)
    quieter = chord(saved)
    assert max(map(abs, quieter)) < max(map(abs, tine)) * 0.4

    # Check spectral endpoints and state recall in isolation.
    spectral = deepcopy(source)
    for i in (4, 9):
        knob(spectral, i, 0.)
    library = json.loads(spectral["fields"]["t47_source-library"])
    results = set()
    for mode in ("Stretch", "Shift", "Smear", "Skew", "Odd", "Comb"):
        library["tables"][2]["transform"] = mode
        spectral["fields"]["t47_source-library"] = json.dumps(library)
        knob(spectral, 62, 1.)
        wet = chord(spectral)
        assert wet == chord(h.save_state()), mode
        results.add(tuple(wet))
        knob(spectral, 62, 0.)
        if mode == "Stretch":
            clean = chord(spectral)
        else:
            assert chord(spectral) == clean, mode
    assert len(results) == 6

    # Compare dry, parallel, serial and modulated paths on the installed binary.
    filtered = filter_patch(source)
    parallel = chord(filtered)
    assert parallel != chord(source)
    knob(filtered, 81, 1.)
    serial = chord(filtered)
    assert serial != parallel and chord(h.save_state()) == serial
    depth(filtered, 0, 70, 0.43)
    swept = chord(filtered)
    assert swept != serial and chord(h.save_state()) == swept
    # Solo each insert and confirm that its route survives the host round trip.
    for unit in (*range(7), 11):
        solo = deepcopy(initial)
        first = 479 if unit == 11 else 90 + 7 * unit
        knob(solo, first + 6, 1.)
        if unit == 5:
            knob(solo, first, 0.83)
        if unit == 3:
            knob(solo, first, 0.4)
        wet = chord(solo)
        assert wet != direct, unit
        depth(solo, 0, first + 5, -0.18)
        moved = chord(solo)
        assert moved != wet and chord(h.save_state()) == moved, unit

    rack = effect_patch(filter_patch(source_patch(initial)))
    normal = chord(rack)
    design = json.loads(rack["fields"]["t48_modulators"])
    design["order"].reverse()
    rack["fields"]["t48_modulators"] = json.dumps(design)
    reversed_audio = chord(rack)
    assert normal != reversed_audio and chord(h.save_state()) == reversed_audio

    # Silent B still drives A. Recall each interaction independently.
    carrier = deepcopy(initial)
    knob(carrier, 9,0.)
    knob(carrier, 6,0.36)
    dry = chord(carrier)
    for index in (304, 313, 146, 149):
        mod = deepcopy(carrier)
        knob(mod, index, 0.9)
        changed = chord(mod)
        assert changed != dry and chord(h.save_state()) == changed
    depth(carrier, 0, 304,0.5)
    slow = chord(carrier)
    knob(carrier, 152,0.57)
    fast = chord(carrier)
    assert fast != slow and chord(h.save_state()) == fast
    check_expression(h, initial)
    # The original sound is unchanged until a Studio control is enabled.
    for settings in [
            {295: 0.24}, {304: 0.38}, {313: 0.48}, {154: 1/21, 155: 1., 158: 0.7}, {154: 6/21, 155: 1.},
            {224: 0.7, 226: 0.4},
            {196: 0.89944, 197: 0.37021}]:
        modified = deepcopy(initial)
        for key, amount in settings.items():
            knob(modified, key, amount)
        data = chord(modified)
        assert data != direct and data == chord(h.save_state()), settings
    for kind, index in (("Granular", 210), ("Resynthesis", 259)):
        modified = deepcopy(source)
        library = json.loads(modified["fields"]["t47_source-library"])
        library["engines"][0] = kind
        modified["fields"]["t47_source-library"] = json.dumps(library)
        before = chord(modified)
        knob(modified, index, 0.8)
        data = chord(modified)
        assert data != before and data == chord(h.save_state()), index

    bank = json.loads(initial["fields"]["t48_scenes"])
    assert len(bank["slots"]) == 5
    assert all(len(scene["sound"]["knobs"]) == len(CHANNEL) for scene in bank["slots"])
    assert "base" not in bank
    assert len(json.loads(initial["fields"]["t47_source-library"])["snapshots"]) == 5
    check_stereo(h, routed)


def check_stereo(h, routed, pads=False, files=False):
    """Time only the host process call and fingerprint the unquantized stereo output."""
    stress = effect_patch(filter_patch(source_patch(demo_patch(routed))))
    if files:
        library = json.loads(stress["fields"]["t47_source-library"])
        library["engines"][0] = "Granular"
        other = deepcopy(library["pool"][0])
        other["pcm"].reverse()
        other["name"] = "Reverse strike.wav"
        library["pool"].append(other)
        design = json.loads(stress["fields"]["t48_modulators"])
        snap = dict(tables=library["tables"], lfos=design["lfos"],
                    curves=design["curves"], order=design["order"])
        for cue, sample in [(1, 0), (4, 1)]:
            library["snapshots"][cue-1] = snap
            library["files"][cue][0] = sample
        stress["fields"]["t47_source-library"] = json.dumps(library)
        bank = json.loads(stress["fields"]["t48_scenes"])
        for index, amount in [(210, 1.), (219, 0.9)]:
            knob(stress, index, amount)
            for scene in bank["slots"]:
                scene["sound"]["knobs"][CHANNEL[index]] = amount
        stress["fields"]["t48_scenes"] = json.dumps(bank)
    if pads:
        # Both filter blends at 50%, all four cores sounding in each.
        # Enable the Soft/Fold bridge on all three oscillators too.
        bank = json.loads(stress["fields"]["t48_scenes"])
        for key in (155, 162, 332, 333, 337, 338, 322, 323, 324):
            for scene in bank["slots"]:
                scene["sound"]["knobs"][CHANNEL[key]] = 0.5
            knob(stress, key, 0.5)
        stress["fields"]["t48_scenes"] = json.dumps(bank)
    design = json.loads(stress["fields"]["t48_modulators"])
    design["lfos"][0]["stereo"] = 2
    stress["fields"]["t48_modulators"] = json.dumps(design)
    state_value(stress, "t47_md_28", 0.65)
    state_value(stress, "t47_mn_28", True)
    h.load_state(stress)
    notes = [midi(0, 0x90, key, 80) for key in range(42, 58)]
    durations = []
    cpu = []
    digest = hashlib.sha256()
    for i in range(320):
        events = notes if i == 0 else []
        if i % 32 == 0:
            events.append(h.parameter("Cue", 1 + (i // 32) % 5, 37))
        events.append(h.parameter("Morph 4", (i % 100) / 100, 94))
        _, audio, _ = block(h, events=events, synth=True)
        assert all(math.isfinite(x) and abs(x) <= 1 for channel in audio for x in channel)
        for channel in audio:
            digest.update(array("f", channel))
        durations.append(h.wall_ns * 1e-6)
        cpu.append(h.cpu_ns * 1e-6)
    saved = h.save_state()
    assert saved["params"]["t47_cue"] == {"i32": 5}
    if files:
        library = json.loads(saved["fields"]["t47_source-library"])
        assert library["engines"][0] == "Granular" and len(library["pool"]) == 2
    budget = 1000 * 128 / RATE
    print(f"16 voices, 48 kHz, 128 frames. Budget {budget:.3f} ms.")
    print(f"First 32 calls, wall max {max(durations[:32]):.3f} ms. "
          f"Float32 SHA-256 {digest.hexdigest()}")
    for name, times in [("Wall", durations[32:]), ("Thread CPU", cpu[32:])]:
        print(f"{name} median {statistics.median(times):.3f}, "
              f"p99 {sorted(times)[-3]:.3f}, max {max(times):.3f} ms. "
              f"{sum(t > budget for t in times)} of {len(times)} calls over budget.")


def check_pitch_wheel(h, initial):
    """Compare the same MIDI bend with and without a Pitch wheel to Output route."""
    def energy(state, bend):
        h.load_state(state)
        events = [midi(0, 0x90, 60, 105)]
        if bend is not None:
            events.append(midi(12, 0xE0, 0, bend))
        total = 0.
        for step in range(16):
            _, pair, _ = block(h, 256, events=events if step == 0 else [], synth=True)
            total += sum(sample * sample for sample in pair[0])
        assert 0 < total < float("inf")
        return total

    routed = deepcopy(initial)
    depth(routed, 26, 31, 0.35)
    assert energy(routed, None) == energy(initial, None)
    for bend in (32, 96):
        dry = energy(initial, bend)
        wet = energy(routed, bend)
        assert wet < dry if bend < 64 else wet > dry
        assert energy(h.save_state(), bend) == wet
    print("Verified bipolar pitch wheel modulation and state reload.")


def check_expression(h, initial):
    check_pitch_wheel(h, initial)

    def render(state, events):
        h.load_state(state)
        samples = []
        for index in range(20):
            strikes = [midi(0, 0x91, 60, 110), midi(8, 0x92, 67, 105)] if index == 0 else []
            _, pair, _ = block(h, 256, events=strikes + (events if index == 1 else []), synth=True)
            samples.extend(pair[0])
        return samples

    direct = render(initial, [])
    for key, event in [(67, midi(12, 0xD1, 110)), (67, midi(12, 0xA1, 60, 110)),
                       (72, midi(12, 0xB1, 74, 90))]:
        state = deepcopy(initial)
        state_value(state, f"t47_md_{key}", 1.)
        state_value(state, f"t47_mn_{key}", True)
        result = render(state, [event])
        assert result != direct and result == render(h.save_state(), [event]), key
    tuned = deepcopy(initial)
    settings = json.loads(tuned["fields"]["t47_performance"])
    settings.update(zone="Lower", range=48)
    tuned["fields"]["t47_performance"] = json.dumps(settings)
    bend = [midi(12, 0xE1, 0, 80)]
    unzoned = deepcopy(initial)
    unzoned["fields"]["t47_performance"] = json.dumps(dict(settings, zone="Off"))
    assert render(tuned, bend) != render(unzoned, bend)
    # Bend before key-up, between notes, then after reusing the same member.
    # Only the releasing note should have three different pitch histories.
    reuse = [*bend, midi(35, 0x81, 60, 0), midi(60, 0xE1, 0, 64),
             midi(85, 0x91, 65, 110), midi(108, 0xE1, 0, 48)]
    tails = {}
    for mode in ("Follow", "OnReuse", "OnRelease"):
        settings["takeover"] = mode
        tuned["fields"]["t47_performance"] = json.dumps(settings)
        tails[mode] = render(tuned, reuse)
        saved = h.save_state()
        assert json.loads(saved["fields"]["t47_performance"])["takeover"] == mode
        assert render(saved, reuse) == tails[mode]
    assert tails["Follow"] != tails["OnReuse"] != tails["OnRelease"]
    assert tails["Follow"] != tails["OnRelease"]
    # Setup requires takeover. A malformed field leaves the previous setup
    # intact on a reused instance, until a complete field is supplied.
    del settings["takeover"]
    tuned["fields"]["t47_performance"] = json.dumps(settings)
    assert render(tuned, reuse) == tails["OnRelease"]
    assert json.loads(h.save_state()["fields"]["t47_performance"])["takeover"] == "OnRelease"
    settings["takeover"] = "Follow"
    tuned["fields"]["t47_performance"] = json.dumps(settings)
    assert render(tuned, reuse) == tails["Follow"]
    settings.update(scale=dict(name="Fifths", degrees=[7., 12.]))
    tuned["fields"]["t47_performance"] = json.dumps(settings)
    a = render(tuned, [])
    assert a != direct and a == render(h.save_state(), [])
    settings.update(mode="Legato", scale=None)
    tuned["fields"]["t47_performance"] = json.dumps(settings)
    short = render(tuned, [])
    knob(tuned, 139, 0.28)
    long = render(tuned, [])
    assert short != direct and short != long and long == render(h.save_state(), [])


def demo_patch(state):
    state = deepcopy(state)
    design = json.loads(state["fields"]["t48_modulators"])
    lfo = design["lfos"][0]
    lfo.update(custom=True, division=6, count=6)
    for i, (x, y, bend) in enumerate([(0, -1, -0.45), (0.125, 1, 0.45),
                                     (0.4, -0.6, -0.45), (0.66, 0.72, 0.45),
                                     (0.79, -0.8, 0), (1, -1, 0)]):
        lfo["points"][i] = dict(x=x, y=y, bend=bend)
    state["fields"]["t48_modulators"] = json.dumps(design)
    return state


def source_patch(state):
    state = deepcopy(state)
    bank = json.loads(state["fields"]["t48_scenes"])
    for key, value in {42: 0.38, 46: 0.36, 47: 0.13, 59: 0.67, 60: 0.16,
                       61: 0.88, 62: 0.32, 63: 0.22}.items():
        knob(state, key, value)
        for scene in bank["slots"]:
            scene["sound"]["knobs"][CHANNEL[key]] = value
    for slot, position, warp in [(2, 0.97, 0.87), (1, 0.13, 0.62)]:
        edits = bank["slots"][slot + 1]["sound"]
        edits["knobs"][CHANNEL[42]] = position
        edits["knobs"][CHANNEL[63]] = warp
    state["fields"]["t48_scenes"] = json.dumps(bank)
    library = json.loads(state["fields"]["t47_source-library"])
    # Original struck-tone transient at C4.
    pcm = []
    for i in range(18000):
        t = i / RATE
        a = math.tau * 261.625565 * t
        amp = min(1, t * 1300) * math.exp(-t * 14)
        y = round(amp * (18000 * math.sin(a) + 8500 * math.sin(2.01*a)
                        + 5200 * math.sin(4.07*a) * math.exp(-t*24)))
        pcm.append([y, y])
    library["pool"] = [dict(name="Copper strike.wav", rate=RATE, pcm=pcm)]
    library["files"][0][0] = 0
    cycles = []
    for j in range(5):
        cycles.append([0.58*math.sin(math.tau*i/1024) +
                       0.31*math.sin(math.tau*i/1024*(2+j)) +
                       0.1*math.sin(math.tau*i/1024*(8+j)) for i in range(1024)])
    library["tables"][2] = dict(name="Ribbons", cycles=cycles, transform="Stretch")
    state["fields"]["t47_source-library"] = json.dumps(library)
    return state


def filter_patch(state):
    state = deepcopy(state)
    bank = json.loads(state["fields"]["t48_scenes"])
    # Separate the strike and the bright unison layer from A and B.
    for key, value in {70: 0.33, 71: 0.42, 72: 1., 73: 0.35, 74: 0.65,
                       75: 1/3, 78: 0.87, 79: 0.21, 80: 0.35,
                       83: 0.7, 84: 0., 85: 0., 87: 0.3, 88: 0.9, 89: 1.}.items():
        knob(state, key, value)
        for scene in bank["slots"]:
            scene["sound"]["knobs"][CHANNEL[key]] = value
    for slot, edits in [
        (2, {70: 0.62, 71: 0.7, 72: 0., 75: 0., 76: 2/3, 81: 1., 84: 0.6, 88: 0.25}),
        (1, {70: 0.54, 72: 0.12, 76: 1., 79: 0.37, 81: 0.78, 83: 0.1, 87: 0.9}),
    ]:
        for key, value in edits.items():
            bank["slots"][slot + 1]["sound"]["knobs"][CHANNEL[key]] = value
    state["fields"]["t48_scenes"] = json.dumps(bank)
    return state


def effect_patch(state):
    state = deepcopy(state)
    bank = json.loads(state["fields"]["t48_scenes"])
    design = json.loads(state["fields"]["t48_modulators"])
    design["order"] = [0, 11, 1, 2, 5, 3, 4, 6, 7, 8, 9, 10]
    state["fields"]["t48_modulators"] = json.dumps(design)
    # Light stereo movement, dotted eighth echoes at 120 BPM, a diffuse room.
    for key, value in {
            96: 1., 95: 0.22, 102: 0.13, 103: 1., 109: 0.08, 110: 1.,
            111: math.log(37.5, 200), 112: 0.39, 116: 0.18, 117: 1.,
            119: 0.46, 123: 0.16, 124: 1., 125: 0.55, 127: 0.44, 129: 0.57,
            131: 1., 132: 0.61, 133: 0.35, 136: 0.27, 138: 1.}.items():
        knob(state, key, value)
        for scene in bank["slots"]:
            scene["sound"]["knobs"][CHANNEL[key]] = value
    for slot, edits in [
            (2, {91: 0.83, 95: 0.44, 102: 0.35, 116: 0.34, 123: 0.41, 129: 0.65}),
            (1, {95: 0.12, 103: 0., 109: 0.38, 116: 0.08, 123: 0.12, 127: 0.6})]:
        for key, value in edits.items():
            bank["slots"][slot + 1]["sound"]["knobs"][CHANNEL[key]] = value
    bank["slots"][3]["sound"]["depth"][1][CHANNEL[98]] = 0.27
    bank["slots"][2]["sound"]["depth"][5][CHANNEL[127]] = 0.13
    state["fields"]["t48_scenes"] = json.dumps(bank)
    return state


def performance_patch(state):
    state = deepcopy(state)
    setup = json.loads(state["fields"]["t47_performance"])
    setup.update(name="Orbit glass", zone="Lower")
    library = json.loads(state["fields"]["t47_source-library"])
    table = library["tables"][2]
    table.update(name="Opal", transform="Smear")
    for j in range(5):
        table["cycles"][j] = [
            sum(0.34 * (0.57 + 0.43 * math.cos(h * 0.84 + j)) *
                math.sin(math.tau * i * h / 1024 + h*h*0.075 + j*0.21) / h**0.84
                for h in range(1, 33))
            for i in range(1024)]
    state["fields"]["t47_source-library"] = json.dumps(library)
    design = json.loads(state["fields"]["t48_modulators"])
    design["pad"]["path"] = [[0.5 + 0.39*math.cos(math.tau*i/31),
                               0.5 + 0.34*math.sin(2*math.tau*i/31)] for i in range(32)]
    design["pad"]["count"] = 32
    design["scene_via"][0][3] = 18  # LFO 1 to Ripple via Env 5
    design["scene_via"][13][1] = 19  # Pressure to Air via Env 6
    design["scene_via"][5][2] = 17  # Env 2 to Tine via LFO 4
    design["modifiers"][14][CHANNEL[11]] = 16  # Slide to resonance via LFO 3
    shapes = design["curves"]["shapes"]
    shapes[2].update(mode=1, division=6)
    shapes[1]["points"][1].update(x=0.08, bend=0.95)
    shapes[3]["points"][1].update(x=0.32, y=0.6)
    state["fields"]["t48_modulators"] = json.dumps(design)
    state["fields"]["t47_performance"] = json.dumps(setup)
    state_value(state, "t47_md_67", 0.55)
    bank = json.loads(state["fields"]["t48_scenes"])
    bank["slots"][3]["sound"]["knobs"][CHANNEL[62]] = 0.96
    bank["slots"][2]["sound"]["knobs"][CHANNEL[62]] = 0.04
    source_count = len(bank["slots"][0]["sound"]["depth"])
    # Extend A to four lanes, with cyclic modulation and fast LFO 2 on A FM.
    for key, value in [(139, 0.09), (304, 0.21), (313, 0.13), (149, 0.25),
                       (317, 0.18), (147, 0.29), (309, 0.14), (153, 0.4125),
                       (154, 1/21), (155, 0.43), (156, 0.12), (158, 0.13),
                       (161, 8/21), (162, 0.33), (169, 0.04), (182, 2/12),
                       (183, 0.0), (184, 3 / (source_count - 1)), (199, 0.2), (200, 0.33),
                       (210, 0.42), (211, 0.1), (214, 0.12), (216, 0.46),
                       (224, 0.15), (225, 1/6), (226, 0.4), (236, 0.36),
                       (238, 0.12), (244, 0.15), (252, 0.05), (255, 0.63)]:

        knob(state, key, value)
        for scene in bank["slots"]:
            scene["sound"]["knobs"][CHANNEL[key]] = value
    bank["slots"][3]["sound"]["knobs"][CHANNEL[224]] = 0.52
    bank["slots"][2]["sound"]["knobs"][CHANNEL[210]] = 0.82
    for scene in bank["slots"]:
        scene["sound"]["depth"][9][CHANNEL[224]] = 0.07
    depth(state, 9, 224, 0.07)
    for scene in bank["slots"]:
        scene["sound"]["depth"][1][CHANNEL[304]] = 0.13
    depth(state, 1, 304, 0.13)
    bank["slots"][3]["sound"]["knobs"][CHANNEL[304]] = 0.39
    bank["slots"][2]["sound"]["knobs"][CHANNEL[147]] = 0.74
    for scene in bank["slots"]:
        scene["sound"]["depth"][14][CHANNEL[11]] = 0.42
    depth(state, 14, 11, 0.42)
    state["fields"]["t48_scenes"] = json.dumps(bank)
    return state


def demo(h, path):
    patch = performance_patch(effect_patch(filter_patch(source_patch(demo_patch(h.baseline_state)))))
    h.load_state(patch)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.with_suffix(".sources.json").write_text(json.dumps(patch["fields"]))
    # Play the progression twice. First the whole chord moves towards Ripple.
    # Then each note opens from Strike to Tine along its own Env 2 contour.
    controls = {"cue": "Cue", "lfo": "LFO 1 to Morph 4",
                "env": "Env 2 to Morph 3", "poly": "Env 2 to Morph 3 per note"}
    chords = [(41, 48, 57, 60, 64, 67), (45, 52, 55, 60, 64, 71),
              (38, 45, 53, 60, 62, 65), (43, 50, 57, 59, 62, 67)]
    beat = 24000
    events = {}
    score = []
    frames = 256

    def at(t, event):
        pos = int(t * beat)
        event.header.time = pos % frames
        events.setdefault(pos // frames, []).append(event)
        if event.header.type == 10:
            status, key, velocity = event.data
            if status == 0xD0:
                score.append((pos, "pressure", 0, key))
            elif status == 0xB0:
                score.append((pos, "slide", 0, velocity))
            else:
                score.append((pos, "note", key, velocity))
        else:
            kind = next(k for k, name in controls.items() if event.id == h.ids[name])
            score.append((pos, kind, 0, event.value))

    def play(t, note, length, velocity):
        at(t, midi(0, 0x90, note, velocity))
        at(t + length, midi(0, 0x80, note))

    for t, kind, value in [(0, "lfo", 1), (16, "lfo", 0.5), (16, "poly", 1),
                           (16, "env", 1), (16, "cue", 5)]:
        at(t, h.parameter(controls[kind], value))
    for bar, notes in enumerate(chords * 2):
        start = bar * 4

        for i, note in enumerate(notes[:4]):
            play(start + i * 0.034, note, 3.55 - i * 0.034, 78 - i * 6)
        for offset, index, length, velocity in [(0.5, 4, 0.76, 82), (1.5, 5, 0.38, 73),
                                                (2, 4, 0.82, 76), (3.25, 3, 0.4, 62)]:
            play(start + offset, notes[index] + (12 if index == 3 else 0), length, velocity)

    for i in range(128):
        at(i/4, midi(0, 0xD0, round(100 * math.sin(i * math.pi / 16) ** 2)))
        at(i/4, midi(0, 0xB0, 74, round(55 + 53 * math.sin(i * math.pi / 14))))
    audio = array("h")
    peak = 0
    for index in range(20 * RATE // frames):
        _, output, _ = block(h, frames, events=events.get(index, ()), synth=True)
        for pair in zip(*output):
            for sample in pair:
                peak = max(peak, abs(sample))
                audio.append(round(32767 * sample))
    path.parent.mkdir(parents=True, exist_ok=True)
    # The offscreen editor test replays these events and compares the samples.
    with path.with_suffix(".events").open("w") as score_file:
        for row in sorted(score, key=lambda event: event[0]):
            print(*row, file=score_file)
    with wave.open(str(path), "wb") as f:
        f.setparams((2, 2, RATE, 0, "NONE", ""))
        f.writeframes(audio.tobytes())
    print(f"{path}  {20 * math.log10(peak):.1f} dBFS peak")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--demo", type=Path)
    parser.add_argument("--envelope-link", action="store_true", help="Check amp envelope blending with MIDI CC1")
    parser.add_argument("--engines", action="store_true", help="Check the four new oscillator engines and state reload")
    parser.add_argument("--stress", action="store_true",
                        help="Run only the automated 16-voice stereo benchmark")
    parser.add_argument("--stress-pads", action="store_true",
                        help="Run the stereo benchmark with both four-core pads centred")
    parser.add_argument("--stress-files", action="store_true",
                        help="Benchmark two captured granular files with scene modulation")
    args = parser.parse_args()
    host = Harness(BINARY, b"com.fergler.tableau", RATE)
    try:
        if args.envelope_link:
            check_envelope_link(host)
        elif args.stress or args.stress_pads or args.stress_files:
            check_stereo(host, routed_patch(host.save_state()), pads=args.stress_pads, files=args.stress_files)
        else:
            check(host, engines_only=args.engines)
        if args.demo:
            demo(host, args.demo)
    finally:
        host.close()
