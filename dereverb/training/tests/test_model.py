"""Run with python -m unittest discover -s tests from dereverb/training."""

import hashlib
import math
import tempfile
import unittest
from pathlib import Path

import numpy as np
import torch

from vocal.export import export_onnx
from vocal.loss import _analysis, _reference, _synthesis, render, vocal_loss
from vocal.model import BINS, HOP, RATE, VocalNet


class ModelTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.threads = torch.get_num_threads()
        torch.set_num_threads(1)

    @classmethod
    def tearDownClass(cls):
        torch.set_num_threads(cls.threads)

    def setUp(self):
        torch.manual_seed(310)

    def test_normalizer_tracks_first_sound_and_continues_across_chunks(self):
        power = torch.rand(2, 5000, dtype=torch.float64)
        power[0, :2039] = 0
        power[1, :2050] = 0
        power[:, 2300:4801] = 0
        result = _reference(power)
        for batch in range(2):
            reference = 0
            expected = []
            for value in power[batch].tolist():
                rate = 1 - math.exp(-HOP / RATE) if reference else 1
                reference += rate * (value - reference)
                expected.append(math.sqrt(reference) / 0.1)
            np.testing.assert_allclose(result[batch].numpy(), expected, rtol=1e-11)

    def test_stft_round_trip_and_gain_equivariance(self):
        wave = torch.randn(3, 3721) * 0.1
        wave[0] = 0
        wave[1, :795] = 0
        spec, scale, window = _analysis(wave)
        spectra = spec[:, :-1, None]
        recovered = _synthesis(spectra, scale[:, :-1], window, wave.size(1))
        torch.testing.assert_close(recovered[:, 0], wave, atol=3e-7, rtol=1e-6)
        model = VocalNet()
        expected = render(model, wave, 0.7)
        torch.testing.assert_close(render(model, wave * 0.001, 0.7) * 1000, expected)
        self.assertFalse(expected[0].count_nonzero())

    def test_recurrent_state_and_lookahead(self):
        inputs = torch.randn(2, 15, BINS, 2)
        inputs[:, :, (0, -1), 1] = 0
        for variant in ("mask", "corr", "room"):
            with self.subTest(variant=variant), torch.no_grad():
                model = VocalNet(variant).eval()
                whole, final, labels = model(inputs)
                self.assertFalse(whole[:, 0].count_nonzero())
                self.assertFalse(whole[..., (0, -1), 1].count_nonzero())
                state = None
                outputs, predictions = [], []
                for part in inputs.split([3, 1, 5, 6], 1):
                    out, state, room = model(part, state)
                    outputs.append(out)
                    predictions.append(room)
                torch.testing.assert_close(torch.cat(outputs, 1), whole)
                torch.testing.assert_close(torch.cat(predictions, 1), labels)
                torch.testing.assert_close(state, final)
                changed = inputs.clone()
                changed[0, 7:] *= 100
                other, _, _ = model(changed)
                torch.testing.assert_close(other[0, :7], whole[0, :7])
                torch.testing.assert_close(other[1], whole[1])

    def test_midpoint_adjusts_early_residual_only(self):
        model = VocalNet().eval()
        wave = torch.randn(1, 5777)
        natural = render(model, wave, 0.0)
        dry = render(model, wave, 1.0)
        self.assertGreater((dry - natural).abs().max(), 1e-4)
        torch.testing.assert_close(render(model, wave, 0.5), (natural + dry) / 2)

    def test_gradients_include_both_heads_and_room_conditioning(self):
        wave = torch.randn(3, 4823) * 0.1
        wave[0] = 0
        natural, dry = wave.clone(), wave.clone()
        natural[2, -700:] = 0
        dry[2, -1400:] = 0
        labels = torch.tensor([[0., 0.], [float("nan"), float("nan")], [0.43, -2.]])
        for variant in ("mask", "corr", "room"):
            with self.subTest(variant=variant):
                model = VocalNet(variant)
                loss = vocal_loss(model, wave, natural, dry, labels)
                self.assertTrue(loss.isfinite())
                loss.backward()
                for name, param in model.named_parameters():
                    self.assertIsNotNone(param.grad, name)
                    self.assertTrue(param.grad.isfinite().all(), name)
                changes = model.decode[-1].weight.grad.reshape(2, -1).abs().sum(1)
                self.assertTrue((changes > 0).all())
                if variant == "room":
                    self.assertGreater(model.room_readout.weight.grad.abs().sum(), 0)

    def test_cpu_onnx_streaming_and_rust_fixtures(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "vocal.onnx"
            model = VocalNet()
            report = export_onnx(model, path)
            self.assertTrue(model.training)
            self.assertEqual(report["sha256"], hashlib.sha256(path.read_bytes()).hexdigest())
            self.assertEqual(report["state_size"], model.state_size)
            self.assertEqual(path.with_suffix(".parity.f32").stat().st_size,
                             report["frames"] * BINS * 6 * 4)
            wave = np.fromfile(path.with_suffix(".wave.f32"), "<f4").reshape(-1, 3)
            self.assertGreater(len(wave), HOP * 10)
            self.assertTrue(np.isfinite(wave).all())
            self.assertGreater(np.max(np.abs(wave[:, 1] - wave[:, 2])), 1e-5)
