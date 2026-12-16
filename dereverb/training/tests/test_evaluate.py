"""Comparison tests with a deterministic stand-in for the external Rust renderer."""

import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import numpy as np
import soundfile as sf

from vocal import evaluate as ev


def _fake_render(folder, candidate):
    for path in folder.glob("*.input.f32"):
        x = np.fromfile(path, dtype="<f4")
        modes = ev.BASELINES + ev.TARGETS if candidate else ev.BASELINES
        for mode in modes:
            for guard in ev.GUARDS:
                y = 0.5 * x if mode in ev.TARGETS else x
                y.tofile(folder / path.name.replace("input", f"{mode}.{guard}"))


class EvaluateTests(unittest.TestCase):
    def test_gain_is_preserved_in_clean_metric_but_not_tail_or_sisdr(self):
        t = np.arange(ev.RATE) / ev.RATE
        dry = np.sin(2 * np.pi * 220 * t)
        dry[len(dry) // 2:] = 0
        active = ev._active(dry)
        x = dry + np.random.default_rng(4).normal(0, 0.002, len(t))
        ref = ev._features(dry, active, True)
        metrics = [ev._metrics(y, dry, ev._features(y, active, True), ref) for y in (x, x / 2)]
        a, b = metrics
        self.assertAlmostEqual(a["gain_db"] - b["gain_db"], 6.0206, places=4)
        for key in ("tail_db", "sisdr_db", "pitch_error_cents", "harmonic_error_db"):
            self.assertAlmostEqual(a[key], b[key], places=4)
        shifted = ev._features(np.sin(2 * np.pi * 233 * t) * active, active, True)
        self.assertGreater(ev._metrics(x, dry, shifted, ref)["pitch_error_cents"], 80)

    def test_baseline_uses_validation_and_room_scores_only(self):
        rows = []
        for mode in ev.BASELINES:
            for split, condition, winner in (("val", "measured", "wpe20"),
                                             ("val", "effect", "dtln"),
                                             ("test", "measured", "live")):
                rows.append(dict(mode=mode, split=split, condition=condition, group="speech/dry/100",
                                 sisdr_db=10 * (mode == winner), tail_db=-30))
        self.assertEqual(ev._freeze(rows), {"speech/dry/100": "wpe20"})

    def test_clean_pitch_and_band_damage_block_otherwise_good_model(self):
        group = "singing/natural/100"
        rows = [dict(group=group, mode="hq", split="test", id="1", condition="measured",
                     sisdr_db=4., tail_db=-32.),
                dict(group=group, mode="natural", split="test", id="1", condition="measured",
                     sisdr_db=5.5, tail_db=-36.),
                dict(group=group, mode="natural", split="test", id="2", condition="clean",
                     gain_db=0., high_band_error_db=0., pitch_error_cents=0., harmonic_error_db=0.)]
        self.assertTrue(ev._compare(rows, {group: "hq"})[group]["pass"])
        for field in ("pitch_error_cents", "high_band_error_db", "harmonic_error_db", "gain_db"):
            rows[-1][field] = 100.
            self.assertFalse(ev._compare(rows, {group: "hq"})[group]["pass"])
            rows[-1][field] = 0.

    @patch.object(ev, "_render", _fake_render)
    def test_baseline_and_smoke_never_authorize_release(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            model = root / "pilot.onnx"
            model.write_bytes(b"stand-in")
            for candidate in (None, model):
                output = root / ("pilot" if candidate else "baseline")
                ev.evaluate(output, smoke=True, count=10, seconds=0.1, model=candidate)
                report = json.loads((output / "report.json").read_text())
                self.assertFalse(report["objective_pass"])
                self.assertEqual(len(report["baselines"]), 12)
                self.assertEqual(len(report["comparisons"]), 12 if candidate else 0)
                self.assertEqual(report["model_sha256"],
                                 hashlib.sha256(b"stand-in").hexdigest() if candidate else None)
                key = json.loads((output / "key.json").read_text())
                self.assertEqual(len(key), 60)
                if candidate:
                    ballot = json.loads((output / "ballot.json").read_text())
                    self.assertEqual(ballot["id"], report["ballot_id"])
                    self.assertEqual(len(ballot["votes"]), 12)
                    self.assertTrue(all(v is None for v in ballot["votes"].values()))
                stem, pair = next(iter(key.items()))
                a, b = [sf.read(output / "listening" / f"{stem}-{letter}.wav")[0] for letter in pair]
                np.testing.assert_allclose(a, b, atol=1e-6)
                with self.assertRaisesRegex(ValueError, "empty output"):
                    ev.evaluate(output, smoke=True)

    def test_reject_partial_or_nonfinite_renders(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "bad.f32"
            np.array([0.1, np.nan], dtype="<f4").tofile(path)
            for size in (2, 3):
                with self.assertRaises(ValueError):
                    ev._read(path, size)
