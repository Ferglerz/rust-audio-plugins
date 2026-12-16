"""Validate and export the fixed-shape, single-hop Vocal CPU graph."""

import copy
import hashlib
import io
from pathlib import Path

import numpy as np
import torch
from torch import nn

from .loss import render
from .model import BINS, FFT, HOP, RATE


class _Hop(nn.Module):
    def __init__(self, model):
        super().__init__()
        self.model = model

    def forward(self, spec, state_in):
        estimates, state_out, _ = self.model(spec, state_in.unsqueeze(0))
        return estimates[:, 0], state_out[0]


def _vectors():
    # Real-valued DC and Nyquist. Include first sound, decay, silent history,
    # and a second onset so a missing state connection cannot pass by accident.
    rng = torch.Generator(device="cpu").manual_seed(481)
    spec = torch.randn(1, 32, BINS, 2, generator=rng)
    spec[:, :2] = 0
    spec[:, 12:18] *= torch.logspace(0, -4, 6).reshape(1, 6, 1, 1)
    spec[:, 18:24] = 0
    spec[:, :, (0, -1), 1] = 0
    return spec


def _wave_vectors(net):
    # Non-hop-sized input, initial silence, voiced harmonics and a breath-like
    # burst. The reference columns already have the plugin delay removed.
    t = torch.arange(12671, dtype=torch.float32) / RATE
    phase = torch.pi * 2 * (177 * t + 240 * t.square())
    envelope = ((t - 0.034) / 0.006).clamp(0, 1) * ((0.207 - t) / 0.06).clamp(0, 1)
    voice = (phase.sin() + 0.28 * (phase * 3).sin() + 0.1 * (phase * 9).sin()) * 0.22
    noise = torch.randn(t.shape, generator=torch.Generator().manual_seed(67))
    x = (envelope * (voice + noise * 0.06 * torch.exp(-((t - 0.101) / 0.008).square())))[None]
    vectors = torch.stack((x, render(net, x, 0.0), render(net, x, 1.0)), dim=-1)[0]
    if not torch.isfinite(vectors).all():
        raise ValueError("Nonfinite Vocal waveform during export")
    return vectors.numpy().astype("<f4").tobytes()


@torch.no_grad()
def export_onnx(model, path):
    """Write an ONNX graph and little-endian float32 Rust parity fixtures.

    Compare the *sequence* implementation against recursive one-frame ONNX
    execution. Spectral rows hold 962 input floats then 1924 predictions.
    Waveform rows hold the input and both fully processed endpoint samples.
    This function validates numerical parity, not eligibility for distribution.
    """
    import onnx
    import onnxruntime as ort

    net = copy.deepcopy(model).float().cpu().eval()
    hop = _Hop(net).eval()
    inputs = _vectors()
    initial = torch.zeros(net.state_size)
    buf = io.BytesIO()
    torch.onnx.export(
        hop, (inputs[:, :1], initial), buf, input_names=["spec", "state_in"],
        output_names=["estimates", "state_out"], opset_version=17, dynamo=False,
    )
    graph = onnx.load_model_from_string(buf.getvalue())
    onnx.helper.set_model_props(graph, {
        "variant": net.variant, "state_size": str(net.state_size), "sample_rate": str(RATE),
        "fft": str(FFT), "hop": str(HOP), "delay_frames": "1", "residuals": "late,early",
    })
    onnx.checker.check_model(graph, full_check=True)
    payload = graph.SerializeToString()
    options = ort.SessionOptions()
    options.intra_op_num_threads = 1
    options.inter_op_num_threads = 1
    runtime = ort.InferenceSession(payload, options, providers=["CPUExecutionProvider"])
    expected, last_state, _ = net(inputs)
    actual = []
    state = initial.numpy()
    for i in range(inputs.size(1)):
        out, state = runtime.run(
            ["estimates", "state_out"], {"spec": inputs[:, i:i + 1].numpy(), "state_in": state}
        )
        actual.append(out)
    actual = np.stack(actual, axis=1)
    expected = expected.numpy()
    last_state = last_state.numpy()[0]
    for observed, reference in ((actual, expected), (state, last_state)):
        if not (np.isfinite(observed).all() and np.isfinite(reference).all()):
            raise ValueError("Nonfinite Vocal model or state during export")
        np.testing.assert_allclose(observed, reference, rtol=1e-4, atol=1e-4)

    frames = inputs.size(1)
    fixture = np.concatenate((inputs.numpy().reshape(frames, -1), expected.reshape(frames, -1)), 1)
    waveform = _wave_vectors(net)
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.with_suffix(".parity.f32").write_bytes(fixture.astype("<f4").tobytes())
    path.with_suffix(".wave.f32").write_bytes(waveform)
    path.write_bytes(payload)
    return {
        "sha256": hashlib.sha256(payload).hexdigest(), "frames": frames,
        "state_size": net.state_size, "variant": net.variant,
        "max_estimate_error": float(np.abs(expected - actual).max()),
        "max_state_error": float(np.abs(last_state - state).max()),
    }
