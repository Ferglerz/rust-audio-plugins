"""Run the Rust release-mode benchmark with an exported model or new random graph."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from .evaluate import WORKSPACE


def timing_pass(report):
    runs = report["runs"]
    return (report["release_build"] is True and report["latency"] == 2880
            and report["sample_rate"] == 48000 and report["channels"] == 2
            and report["frames"] == 128 and len(runs) == 2
            and all(r["calls"] == 384 and r["fallbacks"] == r["misses"] == 0
                    and 0 <= r["max_abs_error"] < 1e-5 for r in runs))


def measure(model):
    model = Path(model).resolve()
    with tempfile.TemporaryDirectory() as temp:
        snapshot = Path(temp) / "pilot.onnx"
        for suffix in (".onnx", ".wave.f32", ".parity.f32"):
            shutil.copyfile(model.with_suffix(suffix), snapshot.with_suffix(suffix))
        digest = hashlib.sha256(snapshot.read_bytes()).hexdigest()
        subprocess.run(["cargo", "test", "--release", "-p", "dereverb", "--lib",
                        "vocal::tests::vocal_pilot", "--quiet", "--", "--ignored"],
                       cwd=WORKSPACE, env=dict(os.environ, VOCAL_MODEL=str(snapshot)), check=True)
        report = json.loads(snapshot.with_suffix(".timing.json").read_text())
    report.update(model_sha256=digest, timing_pass=timing_pass(report))
    model.with_suffix(".timing.json").write_text(json.dumps(report, indent=2, allow_nan=False) + "\n")
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--model", type=Path, help="Candidate ONNX with adjacent parity fixtures")
    group.add_argument("--untrained", type=Path, help="New directory for a random graph")
    parser.add_argument("--variant", choices=("room", "corr", "mask"), default="room")
    args = parser.parse_args()
    if args.untrained:
        import torch
        from .model import VocalNet
        from .export import export_onnx

        torch.manual_seed(73)
        torch.set_num_threads(2)
        args.untrained.mkdir(parents=True)
        args.model = args.untrained / "untrained.onnx"
        export_onnx(VocalNet(args.variant), args.model)
    report = measure(args.model)
    print(json.dumps(report, indent=2))
    if not report["timing_pass"]:
        raise SystemExit("Playback deadline or worker fallback gate failed")


if __name__ == "__main__":
    main()
