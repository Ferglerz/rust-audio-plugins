"""Paced callback benchmarks. Run against installed release builds on macOS."""
import argparse
import json
import math
from pathlib import Path
from statistics import mean
import time

from pleasant_clap import Harness, block, midi, samples, state_value

SCENARIOS = {
    "live": ("Dereverb", "dereverb", dict(engine="dpdfnet", quality="live")),
    "hq": ("Dereverb", "dereverb", dict(engine="dpdfnet", quality="hq")),
    "dtln": ("Dereverb", "dereverb", dict(engine="dtln")),
    "wpe": ("Dereverb", "dereverb", dict(engine="nara_wpe")),
    "mix": ("Automixer", "automixer", dict(sbypass=False)),
    "duo": ("Electric Pianos", "openwurli-ui", dict(model_bank="d6", duo_enable=True)),
    "road": ("Electric Pianos", "openwurli-ui", dict(road_enable=True)),
}


def measure(args, case, rate, frames, count, voices):
    name, suffix, settings = SCENARIOS[case]
    path = args.root / (name + ".clap") / "Contents/MacOS" / name
    hosts = []
    try:
        for _ in range(count):
            h = Harness(path, ("com.fergler." + suffix).encode(), rate, frames)
            hosts.append(h)
            state = h.save_state()
            for key, value in settings.items():
                state_value(state, key, value)
            h.load_state(state)
            restored = h.save_state()["params"]
            assert all(restored[k] == state["params"][k] for k in settings)
        notes = [midi(0, 0x90, 60 - voices//2 + i, 110) for i in range(voices)]
        target = "Volume" if voices else "Strength"
        budget = frames * 1e9 / rate
        cpu, wall = [], []
        peak = 0
        latency = samples(hosts[0], "latency") or 0
        aligned_dry = 0
        start = time.perf_counter_ns()
        for i in range(args.blocks + 48):
            signal = [0.15 * math.sin((i*frames + j)*2*math.pi*441/rate) for j in range(frames)]
            total_cpu = total_wall = 0
            for h in hosts:
                events = list(notes) if i == 0 else []
                if args.automation:
                    events.extend(h.parameter(target, 0.3 + 0.5*((i+j)%3)/2, j)
                                  for j in range(0, frames, 8))
                _, output, _ = block(h, frames, events=events, synth=bool(voices), signal=signal)
                total_cpu += h.cpu_ns
                total_wall += h.wall_ns
                assert all(math.isfinite(x) for channel in output for x in channel)
                peak = max(peak, max(map(abs, output[0])))
                if i >= 48 and case == "live":
                    # Detect whole dry blocks even if callback timings look healthy.
                    aligned_dry += all(abs(x - .15*math.sin((i*frames+j-latency)*2*math.pi*441/rate)) < 1e-7
                                       for j, x in enumerate(output[0]))
            if i >= 48:
                cpu.append(total_cpu)
                wall.append(total_wall)
            # Never rush a worker to catch up after a missed deadline.
            start = max(start + budget, time.perf_counter_ns())
            if (remaining := start - time.perf_counter_ns()) > 0:
                time.sleep(remaining / 1e9)
        assert 0 < peak < math.inf, (case, peak)
        row = dict(case=case, rate=rate, frames=frames, instances=count, voices=voices,
                   blocks=args.blocks, automation=args.automation,
                   missed=sum(t > budget for t in wall))
        if case == "live":
            row["aligned_dry_blocks"] = aligned_dry
        for label, values in [("cpu", cpu), ("wall", wall)]:
            for stat, value in [("mean", mean(values)), ("max", max(values)),
                                ("p99", sorted(values)[math.ceil(len(values)*.99)-1])]:
                row[f"{label}_{stat}_ms"] = round(value / 1e6, 5)
        print(json.dumps(row), flush=True)
    finally:
        for host in reversed(hosts):
            host.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path.home()/"Library/Audio/Plug-Ins/CLAP")
    parser.add_argument("--cases", nargs="+", choices=SCENARIOS, default=list(SCENARIOS))
    parser.add_argument("--rates", nargs="+", type=int, default=[44100, 48000, 96000])
    parser.add_argument("--frames", nargs="+", type=int, default=[64, 128, 512])
    parser.add_argument("--blocks", type=int, default=384)
    parser.add_argument("--instances", nargs="+", type=int, default=[1, 4, 8])
    parser.add_argument("--voices", nargs="+", type=int, default=[8, 32])
    parser.add_argument("--automation", action="store_true")
    args = parser.parse_args()
    for case in args.cases:
        for rate in args.rates:
            for size in args.frames:
                for count in args.instances if case == "mix" else [1]:
                    for chord in args.voices if case in ("duo", "road") else [0]:
                        measure(args, case, rate, size, count, chord)
