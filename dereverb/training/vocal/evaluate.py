"""Compare full Rust renders on disjoint validation and test clips."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import secrets
import subprocess
import tempfile

import numpy as np
from scipy import fft
import soundfile as sf

from . import rights
from .data import EARLY, RATE, VocalDataset

WORKSPACE = Path(__file__).resolve().parents[3]
BASELINES = ("live", "hq", "wpe10", "wpe20", "dtln")
TARGETS = ("natural", "mid", "dry")
GUARDS = (0, 100)
ROOMS = ("simulated", "measured")


def _db(power):
    return 10 * np.log10(np.clip(power, 1e-12, 1e12))


def _sisdr(y, ref):
    y = y - y.mean()
    ref = ref - ref.mean()
    projection = ref * (np.sum(y * ref) / max(np.sum(ref ** 2), 1e-30))
    return _db(np.sum(projection ** 2) / max(np.sum((y - projection) ** 2), 1e-30))


def _active(dry):
    # Keep identical 10 ms activity windows for all candidates and references.
    hop = RATE // 100
    frames = np.pad(dry, (0, -len(dry) % hop)).reshape(-1, hop)
    power = np.mean(frames ** 2, axis=1)
    if not power.max() > 0:
        raise ValueError("Empty source clip")
    return np.repeat(power > power.max() * 1e-4, hop)[:len(dry)]


def _pitch(power):
    # Autocorrelation on 60 ms frames, restricted to peaks at 70–1200 Hz.
    # Prefer the shortest strong period, then refine to fractional samples.
    ac = fft.irfft(power, axis=-1)
    ac /= np.maximum(ac[:, :1], 1e-24)
    lo, hi = RATE // 1200, RATE // 70 + 1
    peaks = ac[:, lo:hi]
    maxima = (peaks > ac[:, lo - 1:hi - 1]) & (peaks >= ac[:, lo + 1:hi + 1])
    strong = maxima & (peaks > 0.5) & (peaks >= 0.9 * (peaks * maxima).max(1, keepdims=True))
    lag = lo + strong.argmax(1)
    a, b, c = ac[np.arange(len(ac)), lag[None] + np.array([[-1], [0], [1]])]
    offset = (c - a) / np.maximum(2 * (2 * b - a - c), 1e-12)
    return np.where(strong.any(1), RATE / (lag + np.clip(offset, -0.5, 0.5)), 0.0)


def _features(x, active, singing):
    rms = np.sqrt(np.mean(x[active] ** 2))
    aligned = x / max(rms, 1e-15)
    stop = len(x) - min(RATE, len(x) // 2)
    tail = aligned[stop + EARLY:]
    frames = np.lib.stride_tricks.sliding_window_view(aligned, 2880)[::960]
    power = np.abs(fft.rfft(frames * np.hanning(2880), n=5760)) ** 2
    voiced = frames.var(1) > 1e-3
    high = np.sum(power[voiced, 960:2400]) / max(np.sum(power[voiced]), 1e-24)
    return dict(rms=rms, tail_db=_db(np.mean(tail ** 2)) if rms else 120.,
                high_db=_db(high), power=power if singing else None,
                pitch=_pitch(power) * voiced if singing else None)


def _median(values):
    valid = [v for v in values if v is not None]
    return float(np.median(valid)) if valid else None


def _metrics(y, target, out, ref):
    result = dict(sisdr_db=_sisdr(y, target), tail_db=out["tail_db"],
                  gain_db=2 * _db(out["rms"] / ref["rms"]),
                  high_band_error_db=abs(out["high_db"] - ref["high_db"])
                  if ref["high_db"] > -70 else None,
                  pitch_error_cents=None, harmonic_error_db=None)
    if ref["pitch"] is not None and np.any(ref["pitch"]):
        use = ref["pitch"] > 0
        f0 = ref["pitch"][use]
        ratio = out["pitch"][use] / f0
        # Unvoiced output on a voiced frame incurs a full octave penalty.
        result["pitch_error_cents"] = _median(abs(1200 * np.log2(np.maximum(ratio, 0.5))))
        bins = np.rint(f0[:, None] * np.arange(1, 9) * 5760 / RATE).astype(int)
        rows = np.arange(len(f0))[:, None]
        original = ref["power"][use][rows, bins]
        processed = out["power"][use][rows, bins]
        keep = original > original.max(axis=1, keepdims=True) * 1e-4
        result["harmonic_error_db"] = _median(abs(_db(processed[keep] / original[keep])))
    return result


def _render(folder, model):
    env = dict(os.environ, VOCAL_RENDER=str(folder.resolve()))
    env.pop("VOCAL_MODEL", None)
    if model is not None:
        env["VOCAL_MODEL"] = str(model.resolve())
    subprocess.run(["cargo", "test", "--release", "-p", "dereverb", "--lib",
                    "vocal::tests::render_comparison", "--quiet", "--", "--ignored"],
                   env=env, cwd=WORKSPACE, check=True)


def _read(path, length):
    if path.stat().st_size != 4 * length:
        raise ValueError(f"Invalid render length in {path}")
    data = np.fromfile(path, dtype="<f4").astype(np.float64)
    if not np.isfinite(data).all():
        raise ValueError(f"Nonfinite samples in {path}")
    return data


def _listen(output, stem, active, a, b):
    pair = [a, b]
    if secrets.randbits(1):
        pair.reverse()
    names, audio = zip(*pair)
    matched = np.stack([x / max(np.sqrt(np.mean(x[active] ** 2)), 1e-15) for x in audio])
    matched *= 0.9 / max(np.abs(matched).max(), 1e-15)
    for letter, x in zip("AB", matched):
        sf.write(output / "listening" / f"{stem}-{letter}.wav", x, RATE, subtype="PCM_24")
    return dict(zip("AB", names))


def ballot(report, key):
    """Bind responses to this model, corpus and random A/B assignment."""
    identity = [report["model_sha256"], report["fingerprint"], key]
    digest = hashlib.sha256(json.dumps(identity, sort_keys=True).encode()).hexdigest()
    votes = {}
    for stem in key:
        _, _, condition, target, guard = stem.rsplit("-", 4)
        if condition in ROOMS and target in ("natural", "dry") and guard == "100":
            votes[stem] = None
    return {"id": digest, "votes": votes}


def _score(item, split, folder, model, listen, baselines, key):
    dry = item["dry"].astype(np.float64)
    natural = item["natural"].astype(np.float64)
    targets = {"natural": natural, "mid": 0.5 * (natural + dry), "dry": dry}
    active = _active(dry)
    singing = item["kind"] == "singing"
    modes = BASELINES + TARGETS if model else BASELINES
    references = {t: _features(x, active, singing) for t, x in targets.items()}
    for guard in GUARDS:
        outputs = {m: _read(folder / f"{item['id']}.{m}.{guard}.f32", len(dry)) for m in modes}
        outputs["input"] = item["mixture"].astype(np.float64)
        features = {m: _features(x, active, singing) for m, x in outputs.items()}
        for t, ref in targets.items():
            group = f"{item['kind']}/{t}/{guard}"
            for mode, x in outputs.items():
                if mode not in TARGETS or mode == t:
                    yield dict(split=split, id=item["id"], group=group, mode=mode,
                               condition=item["condition"], **_metrics(x, ref, features[mode], references[t]))
            if listen:
                winner = baselines[group]
                other = t if model else "input"
                stem = f"{item['id']}-{item['kind']}-{item['condition']}-{t}-{guard}"
                key[stem] = _listen(listen, stem, active, (winner, outputs[winner]), (other, outputs[other]))


def _freeze(rows):
    """Select by validation SI-SDR, breaking ties on normalized tail power."""
    choices = {}
    for group in sorted({row["group"] for row in rows}):
        eligible = [r for r in rows if r["group"] == group and r["split"] == "val"
                    and r["condition"] in ROOMS]

        def rank(mode):
            scores = [r for r in eligible if r["mode"] == mode]
            return _median(r["sisdr_db"] for r in scores), -_median(r["tail_db"] for r in scores)

        choices[group] = max(BASELINES, key=rank)
    return choices


def _compare(rows, baselines):
    results = {}
    for group, baseline in baselines.items():
        kind, target, _ = group.split("/")
        test = [r for r in rows if r["split"] == "test" and r["group"] == group]
        selected = {r["id"]: r for r in test if r["mode"] == baseline}
        rooms = [r for r in test if r["mode"] == target and r["condition"] in ROOMS]
        clean = [r for r in test if r["mode"] == target and r["condition"] == "clean"]
        improvement = _median(r["sisdr_db"] - selected[r["id"]]["sisdr_db"] for r in rooms)
        reduction = _median(selected[r["id"]]["tail_db"] - r["tail_db"] for r in rooms)
        gain = _median(abs(r["gain_db"]) for r in clean)
        high = _median(r["high_band_error_db"] for r in clean)
        pitch = _median(r["pitch_error_cents"] for r in clean)
        harmonic = _median(r["harmonic_error_db"] for r in clean)
        ok = (improvement >= 1 and reduction >= 3 and gain < 0.5 and high is not None and high <= 1
              and (kind != "singing" or (pitch is not None and pitch <= 25
                                         and harmonic is not None and harmonic <= 1)))
        results[group] = {"sisdr_improvement_db": improvement, "tail_reduction_db": reduction,
                          "clean_gain_abs_db": gain, "high_band_error_db": high,
                          "pitch_error_cents": pitch, "harmonic_error_db": harmonic, "pass": ok}
    return results


def evaluate(output, root=None, model=None, smoke=False, count=10, seconds=4, seed=0):
    if smoke == (root is not None):
        raise ValueError("Specify exactly one of --root or --smoke")
    if not 10 <= count <= 1000 or count % 10:
        raise ValueError("--count must be a multiple of ten from 10 to 1000 per split")
    output = Path(output).resolve()
    output.mkdir(parents=True, exist_ok=True)
    if any(output.iterdir()):
        raise ValueError("Use an empty output directory for a new comparison")
    fingerprint = None if smoke else rights.verify(root)["fingerprint"]
    model_bytes = Path(model).read_bytes() if model is not None else None
    digest = hashlib.sha256(model_bytes).hexdigest() if model is not None else None
    rows, key, baselines = [], {}, {}
    (output / "listening").mkdir()
    for split in ("val", "test"):
        corpus = VocalDataset(root, split, seconds=seconds, seed=seed, smoke=smoke)
        if not smoke and corpus.report["fingerprint"] != fingerprint:
            raise ValueError("Corpus changed after verification")
        # A fresh directory per block bounds disk usage and excludes stale renders.
        for start in range(0, count, 10):
            with tempfile.TemporaryDirectory(dir=output) as temp:
                folder = Path(temp)
                candidate = None
                if model_bytes is not None:
                    candidate = folder / "candidate.onnx"
                    candidate.write_bytes(model_bytes)
                batch = [corpus[i] for i in range(start, start + 10)]
                for item in batch:
                    item["mixture"].astype("<f4").tofile(folder / f"{item['id']}.input.f32")
                _render(folder, candidate)
                listen = output if split == "test" and start == 0 else None
                for item in batch:
                    rows.extend(_score(item, split, folder, candidate, listen, baselines, key))
        if split == "val":
            baselines = _freeze(rows)
    comparisons = _compare(rows, baselines) if digest else {}
    passed = bool(digest and not smoke and count >= 30 and seconds >= 2 and
                  all(r["pass"] for k, r in comparisons.items() if "/mid/" not in k))
    report = dict(model_sha256=digest, fingerprint=fingerprint, smoke=smoke, count=count,
                  seconds=seconds, seed=seed, sample_rate=RATE, objective_pass=passed,
                  baselines=baselines, comparisons=comparisons, rows=rows)
    if digest:
        template = ballot(report, key)
        report["ballot_id"] = template["id"]
        (output / "ballot.json").write_text(json.dumps(template, indent=2) + "\n")
    (output / "key.json").write_text(json.dumps(key, indent=2))
    (output / "report.json").write_text(json.dumps(report, allow_nan=False, indent=2))
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--model", type=Path)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--root", type=Path)
    source.add_argument("--smoke", action="store_true")
    parser.add_argument("--count", type=int, default=10, help="clips per split, multiple of ten")
    parser.add_argument("--seconds", type=float, default=4)
    parser.add_argument("--seed", type=int, default=0)
    report = evaluate(**vars(parser.parse_args()))
    print(json.dumps({k: v for k, v in report.items() if k != "rows"}, indent=2))


if __name__ == "__main__":
    main()
