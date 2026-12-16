import argparse
import hashlib
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import soundfile as sf
import torch

from vocal import train, evaluate
from vocal.stage import stage, listening_results
from vocal.pilot import timing_pass


class TrainingTests(unittest.TestCase):
    def test_resume_and_nonrelease(self):
        with tempfile.TemporaryDirectory() as d, patch.object(train, "export_onnx", return_value={}):
            root = Path(d)
            args = argparse.Namespace(output=root / "split", smoke=True, root=None,
                                      variant="room", steps=1, save_every=1, batch=2,
                                      seconds=0.1, seed=18, device="cpu", resume=False, fp32=True)
            train.train(args)
            args.steps, args.resume = 2, True
            train.train(args)
            before = torch.load(args.output / "latest.pt", weights_only=True)
            winner = torch.load(args.output / "best.pt", weights_only=True)
            model = train.VocalNet(args.variant).eval()
            model.load_state_dict(winner["weights"])
            tracks, _ = sf.read(args.output / "speech.wav", dtype="float32")
            with torch.no_grad():
                natural = train.render(model, torch.from_numpy(tracks[:, 0].copy())[None])
                torch.testing.assert_close(natural[0], torch.from_numpy(tracks[:, 1]))
            with self.assertRaisesRegex(ValueError, "Procedural"):
                stage(args.output, None, None, None, None)
            args.seed += 1
            with self.assertRaisesRegex(ValueError, "differ"):
                train.train(args)
            args.seed -= 1
            args.output, args.resume = root / "continuous", False
            train.train(args)
            after = torch.load(args.output / "latest.pt", weights_only=True)
            self.assertEqual(before["history"], after["history"])
            for k, v in before["weights"].items():
                torch.testing.assert_close(v, after["weights"][k], atol=0, rtol=0)

    def test_evidence(self):
        runs = [dict(calls=384, misses=0, fallbacks=0, max_abs_error=0) for _ in range(2)]
        timing = dict(release_build=True, latency=2880, channels=2, sample_rate=48000, frames=128, runs=runs)
        self.assertTrue(timing_pass(timing))
        runs[1]["fallbacks"] = 1
        self.assertFalse(timing_pass(timing))
        key = {f"{n}-{kind}-measured-{target}-100": {"A": "live", "B": target}
               for kind in ("speech", "singing") for n in range(3) for target in ("dry", "natural")}
        votes = dict.fromkeys(key, "B")
        self.assertEqual(listening_results(key, votes)["singing"]["wins"], 6)
        with self.assertRaises(ValueError):
            listening_results(key, dict.fromkeys(key, "tie"))
        with self.assertRaises(ValueError):
            listening_results(key, {})

    def test_staging_binds_model_data_and_blind_ballot(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            out = folder / "stage"
            model = folder / "candidate.onnx"
            model.write_bytes(b"fixture")
            digest = hashlib.sha256(model.read_bytes()).hexdigest()
            cfg = dict(smoke=False, recipe=train.recipe_hash(), fingerprint="corpus")
            sources = dict(fingerprint="corpus", archive_sha256={},
                           approvals=[dict(credit="test source", url="https://example.org/")])
            train.write_json(folder / "candidate.json", dict(
                status="experimental", step=1, config=cfg, export=dict(sha256=digest), sources=sources))
            run = dict(calls=384, misses=0, fallbacks=0, max_abs_error=0)
            train.write_json(folder / "candidate.timing.json", dict(
                model_sha256=digest, release_build=True, latency=2880, channels=2, sample_rate=48000,
                frames=128, runs=[run, run]))
            groups = {f"{kind}/{target}/{guard}": {"pass": True}
                      for kind in ("speech", "singing") for target in ("natural", "dry")
                      for guard in (0, 100)}
            report = dict(smoke=False, model_sha256=digest, fingerprint="corpus", count=30,
                          seconds=2, objective_pass=True, comparisons=groups)
            key = {f"{n}-{kind}-measured-{target}-100": {"A": "live", "B": target}
                   for kind in ("speech", "singing") for n in range(3) for target in ("dry", "natural")}
            votes = folder / "votes.json"
            ballot = evaluate.ballot(report, key)
            report["ballot_id"] = ballot["id"]
            ballot["votes"] = dict.fromkeys(key, "B")
            train.write_json(votes, ballot)
            train.write_json(folder / "report.json", report)
            train.write_json(folder / "key.json", key)
            with patch.object(train.rights, "verify", return_value=sources):
                model.write_bytes(b"stale")
                with self.assertRaisesRegex(ValueError, "another model"):
                    stage(folder, folder, folder, votes, out)
                model.write_bytes(b"fixture")
                train.write_json(votes, dict(ballot, id="old"))
                with self.assertRaisesRegex(ValueError, "ballot"):
                    stage(folder, folder, folder, votes, out)
                train.write_json(votes, ballot)
                stage(folder, folder, folder, votes, out)
            self.assertEqual((out / "vocal.onnx").read_bytes(), model.read_bytes())
            self.assertIn("MIT License", (out / "LICENSE.txt").read_text())
            self.assertIn("test source", (out / "ATTRIBUTION.txt").read_text())
