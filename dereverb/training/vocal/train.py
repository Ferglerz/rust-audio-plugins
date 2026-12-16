"""Reproducible training, resumable at validation checkpoints. No network I/O."""
from __future__ import annotations

import argparse
import hashlib
import json
import math
from pathlib import Path
import shutil

import numpy as np
import soundfile as sf
import torch

from . import rights
from .data import VocalDataset
from .export import export_onnx
from .loss import render, vocal_loss
from .model import RATE, VocalNet


def recipe_hash():
    files = ("data.py", "loss.py", "model.py", "rights.py", "train.py")
    return hashlib.sha256(b"".join(Path(__file__).with_name(f).read_bytes()
                                   for f in files)).hexdigest()


def write_json(path, value):
    temporary = path.with_name(path.name + ".tmp")
    temporary.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")
    temporary.replace(path)


def _save(path, state):
    tmp = path.with_suffix(".tmp")
    torch.save(state, tmp)
    tmp.replace(path)


def _batch(dataset, first, count, device):
    items = [dataset[i] for i in range(first, first + count)]
    return tuple(torch.from_numpy(np.stack([item[key] for item in items])).to(device)
                 for key in ("mixture", "natural", "dry", "room"))


@torch.no_grad()
def validate(model, dataset, device):
    model.eval()
    losses = []
    for index in range(8):  # skip the two effect stress tests during selection
        x, natural, dry, room = _batch(dataset, index, 1, device)
        loss = vocal_loss(model, x, natural, dry, room)
        losses.append(loss.item())
    model.train()
    if not all(map(math.isfinite, losses)):
        raise ValueError("Nonfinite validation loss")
    return {"speech": float(np.mean(losses[::2])), "singing": float(np.mean(losses[1::2]))}


@torch.no_grad()
def audition(model, dataset, device, output):
    # Render the same checkpoint as candidate.onnx with a common gain.
    model.eval()
    for index, name in ((2, "speech"), (3, "singing")):
        x, natural, dry, _ = _batch(dataset, index, 1, device)
        tracks = [x, render(model, x), render(model, x, 1.), natural, dry]
        samples = torch.stack(tracks, dim=-1)[0].cpu().numpy()
        sf.write(output / f"{name}.wav", samples, RATE, subtype="FLOAT")


def _backward(model, data, start, size, micro, device, scaler, amp):
    total = 0.
    for offset in range(0, size, micro):
        n = min(micro, size - offset)
        batch = _batch(data, start + offset, n, device)
        with torch.autocast(device.type, enabled=amp, dtype=torch.float16):
            loss = vocal_loss(model, *batch) * (n / size)
        if not torch.isfinite(loss):
            raise ValueError(f"Nonfinite training loss at example {start+offset}")
        scaler.scale(loss).backward()
        total += loss.item()
    return total


def train(args):
    smoke, out = args.smoke, args.output
    device = torch.device(args.device or ("cuda" if torch.cuda.is_available() else "cpu"))
    if device.type == "cpu":
        torch.set_num_threads(min(torch.get_num_threads(), 4))
    if not 1 <= args.steps or not 1 <= args.batch or not 1 <= args.save_every:
        raise ValueError("Steps, effective batch and save interval must be positive")
    if smoke and (args.steps > 32 or args.batch > 4 or args.seconds > 1):
        raise ValueError("Smoke is limited to 32 updates, four examples per update and one second")
    if args.steps * args.batch > 1_000_000:
        raise ValueError("This recipe supports up to one million unique training examples")
    if out.exists() and any(out.iterdir()) and not args.resume:
        raise ValueError("Use a new output directory or --resume")
    out.mkdir(parents=True, exist_ok=True)
    report = None if smoke else rights.verify(args.root)
    fingerprint = report["fingerprint"] if report else None
    config = dict(variant=args.variant, seed=args.seed, seconds=args.seconds, batch=args.batch,
                  smoke=smoke, fingerprint=fingerprint, recipe=recipe_hash())
    # Synthetic pilots are entirely original. A real model's release license
    # and separate data credits are assembled by vocal.stage after review.
    if smoke:
        shutil.copyfile(Path(__file__).resolve().parents[1] / "WEIGHTS-MIT.txt", out / "WEIGHTS-MIT.txt")
    datasets = [VocalDataset(args.root, split, args.seconds, args.seed, smoke)
                for split in ("train", "val")]
    if not smoke and any(d.report["fingerprint"] != fingerprint for d in datasets):
        raise ValueError("Corpus changed since verification")
    torch.manual_seed(args.seed)
    model = VocalNet(args.variant).to(device)
    optimizer = torch.optim.AdamW(model.parameters(), lr=0.001, weight_decay=0.001)
    amp = device.type == "cuda" and not args.fp32
    scaler = torch.amp.GradScaler("cuda", enabled=amp)
    micro = min(args.batch, 2 if device.type == "cpu" else args.batch)
    step, best, history = 0, float("inf"), []
    if args.resume:
        state = torch.load(out / "latest.pt", map_location="cpu", weights_only=True)
        if state["config"] != config:
            raise ValueError("Checkpoint and requested recipe or corpus differ")
        model.load_state_dict(state["weights"])
        optimizer.load_state_dict(state["optimizer"])
        if amp and state["scaler"]:
            scaler.load_state_dict(state["scaler"])
        step, best, history = state["step"], state["best"], state["history"]
        micro = min(micro, state["micro"])
        if step > args.steps:
            raise ValueError("--steps is the total, including completed updates")

    while step < args.steps:
        # Retrying a smaller microbatch preserves the same example sequence.
        optimizer.zero_grad(set_to_none=True)
        torch.manual_seed(args.seed + step + 1)
        try:
            loss = _backward(model, datasets[0], step * args.batch, args.batch, micro,
                             device, scaler, amp)
        except torch.cuda.OutOfMemoryError:
            if device.type != "cuda" or micro == 1:
                raise
            micro = max(1, micro // 2)
            print(f"Reducing CUDA microbatch to {micro}", flush=True)
            continue
        scaler.unscale_(optimizer)
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0, error_if_nonfinite=not amp)
        scale = scaler.get_scale()
        scaler.step(optimizer)
        scaler.update()
        if scaler.get_scale() < scale:
            if scaler.get_scale() < 1e-5:
                raise ValueError("Repeated gradient overflow. Retry with --fp32")
            continue
        step += 1
        if step % args.save_every and step != args.steps:
            continue
        scores = validate(model, datasets[1], device)
        score = sum(scores.values()) / 2
        row = dict(step=step, last_train_loss=loss, validation=scores, score=score)
        print(json.dumps(row), flush=True)
        history.append(row)
        snapshot = dict(config=config, weights=model.state_dict(), step=step, validation=scores)
        if score < best:
            best = score
            _save(out / "best.pt", snapshot)
        _save(out / "latest.pt", dict(**snapshot, optimizer=optimizer.state_dict(),
                                      scaler=scaler.state_dict(), micro=micro, best=best, history=history))
        write_json(out / "metrics.json", dict(config=config, device=str(device), amp=amp,
                                              micro=micro, history=history))

    # Only our own local, matching training run may be resumed or exported here.
    winner = torch.load(out / "best.pt", map_location="cpu", weights_only=True)
    selection = min(history, key=lambda row: row["score"])
    if (winner["config"] != config or winner["step"] != selection["step"]
            or winner["validation"] != selection["validation"]):
        raise ValueError("Best checkpoint does not belong to this recipe")
    if not smoke and rights.verify(args.root)["fingerprint"] != fingerprint:
        raise ValueError("Corpus changed during training")
    model.load_state_dict(winner["weights"])
    audition(model, datasets[1], device, out)
    result = export_onnx(model, out / "candidate.onnx")
    write_json(out / "candidate.json", dict(config=config, export=result, step=winner["step"],
                                             torch=str(torch.__version__), validation=winner["validation"],
                                             status="smoke" if smoke else "experimental",
                                             sources=report))
    return result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    source = p.add_mutually_exclusive_group(required=True)
    source.add_argument("--smoke", action="store_true", help="Tiny procedural run, ineligible for release")
    source.add_argument("--root", type=Path, help="Prepared and reviewed corpus")
    p.add_argument("--output", required=True, type=Path)
    p.add_argument("--variant", choices=("mask", "corr", "room"), default="room")
    p.add_argument("--seed", default=73, type=int)
    p.add_argument("--steps", default=8, type=int, help="Total optimizer updates, including resumed steps")
    p.add_argument("--save-every", type=int, default=4)
    p.add_argument("--batch", type=int, default=2, help="Effective batch, with automatic CUDA accumulation")
    p.add_argument("--seconds", type=float, default=0.4)
    p.add_argument("--device", choices=("cpu", "cuda"))
    p.add_argument("--fp32", action="store_true")
    p.add_argument("--resume", action="store_true")
    print(json.dumps(train(p.parse_args()), indent=2))


if __name__ == "__main__":
    main()
