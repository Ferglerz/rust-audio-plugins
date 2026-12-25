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
    layout = [int(v) for v in re.findall(r"\d+", re.sub(r"//.*", "", body))]
    assert len(layout) >= 449 and sorted(layout) == list(range(len(layout)))
    return {index: n for n, index in enumerate(layout)}


CHANNEL = channels()


def knob(state, index, value):
    state_value(state, f"t32_v_{CHANNEL[index]+1}", value)


def depth(state, source, index, amount):
    state_value(state, f"t32_d_{source+1}_{CHANNEL[index]+1}", amount)


def routed_patch(initial):
    routed = deepcopy(initial)
    state_value(routed, "t32_md_3", 1.0)   # LFO 1 to C
    state_value(routed, "t32_md_32", 0.65)   # Env 2 to B
    state_value(routed, "t32_mn_32", True)
    return routed


def check(h, engines_only=False):
    assert samples(h, "latency") == 12
    assert len(set(h.ids.values())) == len(h.ids) == h.params.count(h.ptr)
    initial = h.save_state()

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
    design = json.loads(stack["fields"]["t32_modulators"])
    design["offsets"][11][0] = .5
    stack["fields"]["t32_modulators"] = json.dumps(design)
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
        library = json.loads(solo["fields"]["t32_source-library"])
        library["engines"][0] = kind
        solo["fields"]["t32_source-library"] = json.dumps(library)
        knob(solo, 9, 0.)
        knob(solo, 46, 0.)
        knob(solo, 210, float(kind == "Granular"))
        data = chord(solo)
        saved = h.save_state()
        assert json.loads(saved["fields"]["t32_source-library"])["engines"][0] == kind
        assert data != direct and chord(saved) == data, kind
        outputs.add(tuple(data))
    assert len(outputs) == 4
    if engines_only:
        print("Four oscillator engines produced distinct audio and survived state reload.")
        return
    scene = deepcopy(initial)
    state_value(scene, "t32_cue", 3)
    brass = chord(scene)
    assert brass != direct
    via_morph = deepcopy(initial)
    state_value(via_morph, "t32_m_2", 1.0)
    assert brass == chord(via_morph), "full morph must land exactly on the target"

    # The performance matrix survives reload, independently of the scene bank.
    routed = routed_patch(initial)
    motion = chord(routed)
    assert motion != direct
    restored = h.save_state()
    assert restored["fields"]["t32_scenes"] == initial["fields"]["t32_scenes"]
    assert chord(restored) == motion
    state_value(restored, "t32_mb_32", True)
    assert chord(restored) != motion
    state_value(restored, "t32_mb_3", True)
    assert chord(restored) == direct
    stale = deepcopy(routed)
    stale["version"] = "0.31.0"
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
    # Each extended source can drive Tide by itself, including after reload.
    for index in range(8):
        patch = deepcopy(initial)
        key = 33 + 6 * index
        state_value(patch, f"t32_md_{key}", 1.0)
        state_value(patch, f"t32_mn_{key}", True)
        if index >= 4:
            state_value(patch, f"t32_macro_{index-3}", 0.75)
        wet = chord(patch)
        assert wet != direct, key
        assert chord(h.save_state()) == wet, key

    for src in range(15, 21):
        patch = deepcopy(initial)
        key = 3 + 6 * src
        state_value(patch, f"t32_md_{key}", 1.)
        wet = chord(patch)
        assert wet != direct and chord(h.save_state()) == wet
        design = json.loads(patch["fields"]["t32_modulators"])
        design["scene_via"][src][2] = 10  # Macro 1
        patch["fields"]["t32_modulators"] = json.dumps(design)
        assert chord(patch) == direct
        state_value(patch, "t32_macro_1", 1.)
        assert chord(patch) == wet

    # Slew and quantize Env 6 to Tide without changing its source.
    conditioned = deepcopy(initial)
    state_value(conditioned, "t32_md_117", 1.)
    state_value(conditioned, "t32_mn_117", True)
    unfiltered = chord(conditioned)
    design = json.loads(conditioned["fields"]["t32_modulators"])
    design["timing"][0] = dict(key=1+19*(416+6)+416+2, time=6, steps=4)
    conditioned["fields"]["t32_modulators"] = json.dumps(design)
    filtered = chord(conditioned)
    assert filtered != unfiltered and filtered == chord(h.save_state())

    custom = demo_patch(initial)
    state_value(custom, "t32_md_3", 1.0)
    heard = chord(custom)
    assert heard != direct and chord(h.save_state()) == heard
    design = json.loads(custom["fields"]["t32_modulators"])
    design["scene"][0][2] = 1
    custom["fields"]["t32_modulators"] = json.dumps(design)
    assert chord(custom) != heard

    # Reopen an edited slot and verify its name, sound, and inherited controls.
    saved = deepcopy(initial)
    bank = json.loads(saved["fields"]["t32_scenes"])
    bank["slots"][3] = deepcopy(bank["slots"][1])
    bank["slots"][3]["name"] = "Copy"
    saved["fields"]["t32_scenes"] = json.dumps(bank)
    state_value(saved, "t32_cue", 5)
    assert chord(saved) == brass
    reopened = h.save_state()
    assert json.loads(reopened["fields"]["t32_scenes"])["slots"][3]["name"] == "Copy"
    assert chord(reopened) == brass
    bank["base"]["knobs"][CHANNEL[31]] = 0.42
    saved["fields"]["t32_scenes"] = json.dumps(bank)
    quieter = chord(saved)
    assert max(map(abs, quieter)) < max(map(abs, brass)) * 0.4

    # Check spectral endpoints and state recall in isolation.
    spectral = deepcopy(source)
    for i in (4, 9):
        knob(spectral, i, 0.)
    library = json.loads(spectral["fields"]["t32_source-library"])
    results = set()
    for mode in ("Stretch", "Shift", "Smear", "Skew", "Odd", "Comb"):
        library["tables"][2]["transform"] = mode
        spectral["fields"]["t32_source-library"] = json.dumps(library)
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
    for unit in range(7):
        solo = deepcopy(initial)
        first = 90 + 7 * unit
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
    design = json.loads(rack["fields"]["t32_modulators"])
    design["order"].reverse()
    rack["fields"]["t32_modulators"] = json.dumps(design)
    reversed_audio = chord(rack)
    assert normal != reversed_audio and chord(h.save_state()) == reversed_audio

    # Silent B still drives A. Recall each interaction independently.
    carrier = deepcopy(initial)
    knob(carrier, 9,0.)
    knob(carrier, 6,0.36)
    dry = chord(carrier)
    for index in range(140,144):
        mod = deepcopy(carrier)
        knob(mod, index, 0.9)
        changed = chord(mod)
        assert changed != dry and chord(h.save_state()) == changed
    depth(carrier, 0, 140,0.5)
    slow = chord(carrier)
    knob(carrier, 152,0.57)
    fast = chord(carrier)
    assert fast != slow and chord(h.save_state()) == fast
    check_expression(h, initial)
    # The original sound is unchanged until a Studio control is enabled.
    for settings in [
            {295: 0.24}, {304: 0.38}, {313: 0.48}, {154: 0.08333, 155: 1., 158: 0.7}, {154: 5/12, 155: 1.},
            {224: 0.7, 226: 0.4}, {245: 0.3},
            {293: 0.4, 292: 0.75},
            {202: 1., 196: 0.5, 197: 0.08}]:
        modified = deepcopy(initial)
        for key, amount in settings.items():
            knob(modified, key, amount)
        data = chord(modified)
        assert data != direct and data == chord(h.save_state()), settings
    for kind, index in (("Granular", 210), ("Resynthesis", 259)):
        modified = deepcopy(source)
        library = json.loads(modified["fields"]["t32_source-library"])
        library["engines"][0] = kind
        modified["fields"]["t32_source-library"] = json.dumps(library)
        before = chord(modified)
        knob(modified, index, 0.8)
        data = chord(modified)
        assert data != before and data == chord(h.save_state()), index

    # Six-slot banks and secondary instruments in old states must not
    # introduce hidden voices, splits or scene routes.
    legacy = deepcopy(initial)
    bank = json.loads(legacy["fields"]["t32_scenes"])
    assert len(bank["slots"]) == 4
    bank["slots"].extend(bank["slots"][:2])
    legacy["fields"]["t32_scenes"] = json.dumps(bank)
    library = json.loads(legacy["fields"]["t32_source-library"])
    library["layer"] = {"bank": bank}
    legacy["fields"]["t32_source-library"] = json.dumps(library)
    state_value(legacy, "t32_m_5", 1.)
    state_value(legacy, "t32_md_6", 1.)
    for key, amount in [(266, 0.55), (267, 0.45), (273, 0.24), (279, 0.25)]:
        knob(legacy, key, amount)
    assert chord(legacy) == direct
    restored = h.save_state()["fields"]
    assert len(json.loads(restored["t32_scenes"])["slots"]) == 4
    assert "layer" not in json.loads(restored["t32_source-library"])
    check_stereo(h, routed)


def check_stereo(h, routed, pads=False, files=False):
    """Time only the host process call and fingerprint the unquantized stereo output."""
    stress = effect_patch(filter_patch(source_patch(demo_patch(routed))))
    if files:
        library = json.loads(stress["fields"]["t32_source-library"])
        library["engines"][0] = "Granular"
        library["capture"] = True
        other = deepcopy(library["pool"][0])
        other["pcm"].reverse()
        other["name"] = "Reverse strike.wav"
        library["pool"].append(other)
        design = json.loads(stress["fields"]["t32_modulators"])
        snap = dict(tables=library["tables"], lfos=design["lfos"],
                    curves=design["curves"], order=design["order"])
        for cue, sample in [(1, 0), (4, 1)]:
            library["snapshots"][cue-1] = snap
            library["files"][cue][0] = sample
        stress["fields"]["t32_source-library"] = json.dumps(library)
        bank = json.loads(stress["fields"]["t32_scenes"])
        for index, amount in [(210, 1.), (219, 0.9)]:
            knob(stress, index, amount)
            bank["base"]["knobs"][CHANNEL[index]] = amount
        stress["fields"]["t32_scenes"] = json.dumps(bank)
    if pads:
        # Both filter blends at 50%, all four cores sounding in each.
        # Enable the Soft/Fold bridge on all three oscillators too.
        bank = json.loads(stress["fields"]["t32_scenes"])
        for key in (155, 162, 332, 333, 337, 338, 322, 323, 324):
            bank["base"]["knobs"][CHANNEL[key]] = 0.5
            knob(stress, key, 0.5)
        stress["fields"]["t32_scenes"] = json.dumps(bank)
    design = json.loads(stress["fields"]["t32_modulators"])
    design["lfos"][0]["stereo"] = 2
    stress["fields"]["t32_modulators"] = json.dumps(design)
    state_value(stress, "t32_md_32", 0.65)
    state_value(stress, "t32_mn_32", True)
    h.load_state(stress)
    notes = [midi(0, 0x90, key, 80) for key in range(42, 58)]
    durations = []
    cpu = []
    digest = hashlib.sha256()
    for i in range(320):
        events = notes if i == 0 else []
        if i % 32 == 0:
            events.append(h.parameter("Cue", 1 + (i // 32) % 5, 37))
        events.append(h.parameter("Morph 3", (i % 100) / 100, 94))
        _, audio, _ = block(h, events=events, synth=True)
        assert all(math.isfinite(x) and abs(x) <= 1 for channel in audio for x in channel)
        for channel in audio:
            digest.update(array("f", channel))
        durations.append(h.wall_ns * 1e-6)
        cpu.append(h.cpu_ns * 1e-6)
    saved = h.save_state()
    assert saved["params"]["t32_cue"] == {"i32": 5}
    if files:
        library = json.loads(saved["fields"]["t32_source-library"])
        assert library["engines"][0] == "Granular" and len(library["pool"]) == 2
    budget = 1000 * 128 / RATE
    print(f"16 voices, 48 kHz, 128 frames. Budget {budget:.3f} ms.")
    print(f"First 32 calls, wall max {max(durations[:32]):.3f} ms. "
          f"Float32 SHA-256 {digest.hexdigest()}")
    for name, times in [("Wall", durations[32:]), ("Thread CPU", cpu[32:])]:
        print(f"{name} median {statistics.median(times):.3f}, "
              f"p99 {sorted(times)[-3]:.3f}, max {max(times):.3f} ms. "
              f"{sum(t > budget for t in times)} of {len(times)} calls over budget.")


def check_expression(h, initial):
    def render(state, events):
        h.load_state(state)
        samples = []
        for index in range(20):
            strikes = [midi(0, 0x91, 60, 110), midi(8, 0x92, 67, 105)] if index == 0 else []
            _, pair, _ = block(h, 256, events=strikes + (events if index == 1 else []), synth=True)
            samples.extend(pair[0])
        return samples

    direct = render(initial, [])
    for key, event in [(79, midi(12, 0xD1, 110)), (79, midi(12, 0xA1, 60, 110)),
                       (85, midi(12, 0xB1, 74, 90))]:
        state = deepcopy(initial)
        state_value(state, f"t32_md_{key}", 1.)
        state_value(state, f"t32_mn_{key}", True)
        result = render(state, [event])
        assert result != direct and result == render(h.save_state(), [event]), key
    tuned = deepcopy(initial)
    settings = json.loads(tuned["fields"]["t32_performance"])
    settings.update(zone="Lower", range=48)
    tuned["fields"]["t32_performance"] = json.dumps(settings)
    bend = [midi(12, 0xE1, 0, 80)]
    assert render(tuned, bend) != render(initial, bend)
    # Bend before key-up, between notes, then after reusing the same member.
    # Only the releasing note should have three different pitch histories.
    reuse = [*bend, midi(35, 0x81, 60, 0), midi(60, 0xE1, 0, 64),
             midi(85, 0x91, 65, 110), midi(108, 0xE1, 0, 48)]
    tails = {}
    for mode in ("Follow", "OnReuse", "OnRelease"):
        settings["takeover"] = mode
        tuned["fields"]["t32_performance"] = json.dumps(settings)
        tails[mode] = render(tuned, reuse)
        saved = h.save_state()
        assert json.loads(saved["fields"]["t32_performance"])["takeover"] == mode
        assert render(saved, reuse) == tails[mode]
    assert tails["Follow"] != tails["OnReuse"] != tails["OnRelease"]
    assert tails["Follow"] != tails["OnRelease"]
    # Setup requires takeover. A malformed field leaves the previous setup
    # intact on a reused instance, until a complete field is supplied.
    del settings["takeover"]
    tuned["fields"]["t32_performance"] = json.dumps(settings)
    assert render(tuned, reuse) == tails["OnRelease"]
    assert json.loads(h.save_state()["fields"]["t32_performance"])["takeover"] == "OnRelease"
    settings["takeover"] = "Follow"
    tuned["fields"]["t32_performance"] = json.dumps(settings)
    assert render(tuned, reuse) == tails["Follow"]
    settings.update(scale=dict(name="Fifths", degrees=[7., 12.]))
    tuned["fields"]["t32_performance"] = json.dumps(settings)
    a = render(tuned, [])
    assert a != direct and a == render(h.save_state(), [])
    settings.update(mode="Legato", scale=None)
    tuned["fields"]["t32_performance"] = json.dumps(settings)
    short = render(tuned, [])
    knob(tuned, 139, 0.28)
    long = render(tuned, [])
    assert short != direct and short != long and long == render(h.save_state(), [])


def demo_patch(state):
    state = deepcopy(state)
    design = json.loads(state["fields"]["t32_modulators"])
    lfo = design["lfos"][0]
    lfo.update(custom=True, division=6, count=6)
    for i, (x, y, bend) in enumerate([(0, -1, -0.45), (0.125, 1, 0.45),
                                     (0.4, -0.6, -0.45), (0.66, 0.72, 0.45),
                                     (0.79, -0.8, 0), (1, -1, 0)]):
        lfo["points"][i] = dict(x=x, y=y, bend=bend)
    state["fields"]["t32_modulators"] = json.dumps(design)
    return state


def source_patch(state):
    state = deepcopy(state)
    bank = json.loads(state["fields"]["t32_scenes"])
    for key, value in {42: 0.38, 46: 0.36, 47: 0.13, 59: 0.67, 60: 0.16,
                       61: 0.88, 62: 0.32, 63: 0.22}.items():
        knob(state, key, value)
        bank["base"]["knobs"][CHANNEL[key]] = value
    for slot, position, warp in [(2, 0.97, 0.87), (1, 0.13, 0.62)]:
        edits = bank["slots"][slot]["edits"]
        edits["knobs"][CHANNEL[42]] = position
        edits["knobs"][CHANNEL[63]] = warp
    state["fields"]["t32_scenes"] = json.dumps(bank)
    library = json.loads(state["fields"]["t32_source-library"])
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
    state["fields"]["t32_source-library"] = json.dumps(library)
    return state


def filter_patch(state):
    state = deepcopy(state)
    bank = json.loads(state["fields"]["t32_scenes"])
    # Separate the strike and the bright unison layer from A and B.
    for key, value in {70: 0.33, 71: 0.42, 72: 1., 73: 0.35, 74: 0.65,
                       75: 1/3, 78: 0.87, 79: 0.21, 80: 0.35,
                       83: 0.7, 84: 0., 85: 0., 87: 0.3, 88: 0.9, 89: 1.}.items():
        knob(state, key, value)
        bank["base"]["knobs"][CHANNEL[key]] = value
    for slot, edits in [
        (2, {70: 0.62, 71: 0.7, 72: 0., 75: 0., 76: 2/3, 81: 1., 84: 0.6, 88: 0.25}),
        (1, {70: 0.54, 72: 0.12, 76: 1., 79: 0.37, 81: 0.78, 83: 0.1, 87: 0.9}),
    ]:
        for key, value in edits.items():
            bank["slots"][slot]["edits"]["knobs"][CHANNEL[key]] = value
    state["fields"]["t32_scenes"] = json.dumps(bank)
    return state


def effect_patch(state):
    state = deepcopy(state)
    bank = json.loads(state["fields"]["t32_scenes"])
    design = json.loads(state["fields"]["t32_modulators"])
    design["order"] = [0, 1, 2, 5, 3, 4, 6]
    state["fields"]["t32_modulators"] = json.dumps(design)
    # Light stereo movement, dotted eighth echoes at 120 BPM, a diffuse room.
    for key, value in {
            96: 1., 95: 0.22, 102: 0.13, 103: 1., 109: 0.08, 110: 1.,
            111: math.log(37.5, 200), 112: 0.39, 116: 0.18, 117: 1.,
            119: 0.46, 123: 0.16, 124: 1., 125: 0.55, 127: 0.44, 129: 0.57,
            131: 1., 132: 0.61, 133: 0.35, 136: 0.27, 138: 1.}.items():
        knob(state, key, value)
        bank["base"]["knobs"][CHANNEL[key]] = value
    for slot, edits in [
            (2, {91: 0.83, 95: 0.44, 102: 0.35, 116: 0.34, 123: 0.41, 129: 0.65}),
            (1, {95: 0.12, 103: 0., 109: 0.38, 116: 0.08, 123: 0.12, 127: 0.6})]:
        for key, value in edits.items():
            bank["slots"][slot]["edits"]["knobs"][CHANNEL[key]] = value
    bank["slots"][2]["edits"]["depth"][1][CHANNEL[98]] = 0.27
    bank["slots"][1]["edits"]["depth"][5][CHANNEL[127]] = 0.13
    state["fields"]["t32_scenes"] = json.dumps(bank)
    return state


def performance_patch(state):
    state = deepcopy(state)
    setup = json.loads(state["fields"]["t32_performance"])
    setup.update(name="Orbit glass", zone="Lower")
    library = json.loads(state["fields"]["t32_source-library"])
    table = library["tables"][2]
    table.update(name="Opal", transform="Smear")
    for j in range(5):
        table["cycles"][j] = [
            sum(0.34 * (0.57 + 0.43 * math.cos(h * 0.84 + j)) *
                math.sin(math.tau * i * h / 1024 + h*h*0.075 + j*0.21) / h**0.84
                for h in range(1, 33))
            for i in range(1024)]
    state["fields"]["t32_source-library"] = json.dumps(library)
    design = json.loads(state["fields"]["t32_modulators"])
    design["pad"]["path"] = [[0.5 + 0.39*math.cos(math.tau*i/31),
                               0.5 + 0.34*math.sin(2*math.tau*i/31)] for i in range(32)]
    design["pad"]["count"] = 32
    design["scene_via"][0][2] = 18  # LFO 1 to Tide via Env 4
    design["scene_via"][13][0] = 19  # Pressure to Aurora via Env 5
    design["scene_via"][5][1] = 17  # Env 2 to Brass via LFO 4
    design["modifiers"][14][CHANNEL[11]] = 16  # Slide to resonance via LFO 3
    shapes = design["curves"]["shapes"]
    shapes[2].update(mode=1, division=6)
    shapes[1]["points"][1].update(x=0.08, bend=0.95)
    shapes[3]["points"][1].update(x=0.32, y=0.6)
    state["fields"]["t32_modulators"] = json.dumps(design)
    state["fields"]["t32_performance"] = json.dumps(setup)
    state_value(state, "t32_md_79", 0.55)
    bank = json.loads(state["fields"]["t32_scenes"])
    bank["slots"][2]["edits"]["knobs"][CHANNEL[62]] = 0.96
    bank["slots"][1]["edits"]["knobs"][CHANNEL[62]] = 0.04
    # Extend A to four lanes, with cyclic modulation and fast LFO 2 on A FM.
    for key, value in [(139, 0.09), (140, 0.21), (141, 0.13), (143, 0.25),
                       (145, 0.18), (146, 0.29), (148, 0.14), (153, 0.4125),
                       (154, 1/12), (155, 0.43), (156, 0.12), (158, 0.13),
                       (161, 8/12), (162, 0.33), (169, 0.04), (182, 2/12),
                       (183, 0.0), (184, 3/18), (199, 0.2), (200, 0.33), (202, 0.65),
                       (210, 0.42), (211, 0.1), (214, 0.12), (216, 0.46),
                       (224, 0.15), (225, 1/6), (226, 0.4), (236, 0.36),
                       (238, 0.12), (244, 0.15), (252, 0.05), (255, 0.63)]:

        knob(state, key, value)
        bank["base"]["knobs"][CHANNEL[key]] = value
    bank["slots"][2]["edits"]["knobs"][CHANNEL[224]] = 0.52
    bank["slots"][1]["edits"]["knobs"][CHANNEL[210]] = 0.82
    bank["base"]["depth"][9][CHANNEL[224]] = 0.07
    depth(state, 9, 224, 0.07)
    bank["base"]["depth"][1][CHANNEL[140]] = 0.13
    depth(state, 1, 140, 0.13)
    bank["slots"][2]["edits"]["knobs"][CHANNEL[140]] = 0.39
    bank["slots"][1]["edits"]["knobs"][CHANNEL[146]] = 0.74
    bank["base"]["depth"][14][CHANNEL[11]] = 0.42
    depth(state, 14, 11, 0.42)
    state["fields"]["t32_scenes"] = json.dumps(bank)
    return state


def demo(h, path):
    patch = performance_patch(effect_patch(filter_patch(source_patch(demo_patch(h.baseline_state)))))
    h.load_state(patch)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.with_suffix(".sources.json").write_text(json.dumps(patch["fields"]))
    # Play the progression twice. First the whole chord moves towards Tide.
    # Then each note opens from Ember to Brass along its own Env 2 contour.
    controls = {"cue": "Cue", "lfo": "LFO 1 to Morph 3",
                "env": "Env 2 to Morph 2", "poly": "Env 2 to Morph 2 per note"}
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
        if args.stress or args.stress_pads or args.stress_files:
            check_stereo(host, routed_patch(host.save_state()), pads=args.stress_pads, files=args.stress_files)
        else:
            check(host, engines_only=args.engines)
        if args.demo:
            demo(host, args.demo)
    finally:
        host.close()
