"""Differentiable streaming analysis, delay-compensated synthesis and Vocal losses."""

import math

import torch
from torch.nn import functional as F

from .model import FFT, HOP, RATE


def _reference(power):
    # Match LevelTracker's first nonzero frame and one-second power average.
    # Chunked prefix sums avoid a Python loop over every 10 ms hop.
    rate = HOP / RATE
    first = (power > 0) & ((power > 0).cumsum(1) == 1)
    weighted = torch.where(first, power, power * -math.expm1(-rate))
    previous = torch.zeros_like(power[:, :1])
    blocks = []
    for chunk in weighted.split(2048, 1):
        steps = torch.arange(1, chunk.size(1) + 1, dtype=power.dtype, device=power.device)
        decay = torch.exp(-rate * steps)
        reference = decay * (previous + (chunk / decay).cumsum(1))
        previous = reference[:, -1:]
        blocks.append(reference)
    return torch.cat(blocks, dim=1).sqrt() / 0.1


def _analysis(wave):
    """Include the zero pre-roll, final overlap and one lookahead flush hop."""
    if wave.ndim != 2 or not wave.size(1):
        raise ValueError("Expected a nonempty [batch, samples] waveform")
    device = wave.device
    phase = (torch.arange(FFT, device=device, dtype=torch.float32) + 0.5) * math.pi / FFT
    window = torch.sin(0.5 * math.pi * phase.sin().square())
    padding = (-wave.size(1)) % HOP
    samples = F.pad(wave, (HOP, 2 * HOP + padding)).unfold(1, FFT, HOP)
    # Match Rust's f64 analysis. Apple MPS lacks double precision.
    samples = samples.float() if device.type == "mps" else samples.double()
    restore = _reference(samples.square().mean(-1)).unsqueeze(-1)
    scale = torch.where(restore > 0, restore, torch.ones_like(restore))
    spec = torch.fft.rfft(samples * window / scale, dim=-1)
    return torch.view_as_real(spec).float(), restore.float(), window


def _synthesis(spectra, restore, window, length):
    """[B,T,2,481,2] -> [B,2,N]. Restore the level of the predicted hop."""
    frames = torch.fft.irfft(torch.view_as_complex(spectra.contiguous()), n=FFT, dim=-1)
    frames = frames * window * restore.unsqueeze(-1)
    wave = frames[:, :-1, :, HOP:] + frames[:, 1:, :, :HOP]
    return wave.transpose(1, 2).flatten(2)[..., :length]


def _predict(model, mixture):
    with torch.autocast(device_type=mixture.device.type, enabled=False):
        spec, restore, window = _analysis(mixture)
    state = None
    chunks, labels = [], []
    for chunk in spec.split(512, 1):
        estimates, state, room = model(chunk, state)
        chunks.append(estimates)
        labels.append(room)
    with torch.autocast(device_type=mixture.device.type, enabled=False):
        estimates = torch.cat(chunks, dim=1)[:, 1:].float()
        residuals = _synthesis(estimates, restore[:, :-1], window, mixture.size(1))
    return residuals, torch.cat(labels, dim=1)[:, 1:]


def render(model, mixture, dryness=0.0):
    """Render [B,N] at full strength with fixed dryness in [0,1], no guard."""
    if not 0 <= dryness <= 1:
        raise ValueError("Dryness must be in [0,1]")
    residuals, _ = _predict(model, mixture)
    return mixture - residuals[:, 0] - dryness * residuals[:, 1]


def _spectral_loss(estimate, target):
    spectral = 0.0
    for size in (480, 960, 2880):
        window = torch.hann_window(size, device=estimate.device)
        pair = F.pad(torch.cat((estimate, target)), (size // 2, size // 2))
        frames = pair.unfold(-1, size, size // 2) * window
        y, ref = torch.fft.rfft(frames, norm="ortho").chunk(2)
        a, b = y.abs(), ref.abs()
        # Compare both magnitude and complex spectra. Compression gives quiet
        # consonants enough weight without letting empty bins dominate.
        spectral += (torch.log1p(a) - torch.log1p(b)).abs().mean()
        spectral += ((y - ref).abs() / (1 + b)).mean()

    # At 60 ms resolution follow the movement and level of harmonic peaks,
    # including vibrato. Only the reference decides which bins have salience.
    peaks = F.max_pool1d(b.flatten(0, 1), 5, stride=1, padding=2).reshape_as(b)
    prominent = (b == peaks) & (b > 0.05 * b.amax(-1, keepdim=True))
    error = torch.log1p(a) - torch.log1p(b)
    slopes = error.diff(dim=-2).abs()
    nearby = prominent[..., 1:, :] | prominent[..., :-1, :]
    harmonic = (slopes * nearby).sum() / nearby.sum().clamp_min(1)
    return spectral / 3 + 0.2 * harmonic


def vocal_loss(model, mixture, natural, dry, room):
    """Train paired endpoints and intermediate positions with one model pass.

    Inputs are [B,N] waveforms and [B,2] room labels in seconds and dB.
    Unknown acoustics may use NaNs or a zero reverberation time.
    """
    residuals, predicted_room = _predict(model, mixture)
    with torch.autocast(device_type=mixture.device.type, enabled=False):
        mixture, natural, dry = mixture.float(), natural.float(), dry.float()
        once = mixture - residuals[:, 0]
        twice = once - residuals[:, 1]
        fraction = torch.rand_like(mixture[:, :1]) if model.training else 0.5
        estimate = torch.stack((once, torch.lerp(once, twice, fraction), twice), dim=1)
        target = torch.stack((natural, torch.lerp(natural, dry, fraction), dry), dim=1)
        scale = mixture.square().mean(1, keepdim=True).clamp_min(1e-10).sqrt().unsqueeze(1)
        estimate, target = estimate / scale, target / scale
        error = (estimate - target).abs()
        identity = ((mixture == dry) & (mixture == natural)).all(dim=1)
        waveform = (error.mean((1, 2)) * (1 + identity.float())).mean()

        # Weight low-target portions in which the room remains audible.
        padding = (-mixture.size(1)) % HOP
        energy = F.pad(target, (0, padding)).unfold(-1, HOP, HOP).square().mean(-1)
        source = F.pad(mixture[:, None] / scale, (0, padding))
        observed = source.unfold(-1, HOP, HOP).square().mean(-1)
        tail = (energy < 0.001) & (observed > 2 * energy + 1e-7)
        hop_error = F.pad(error, (0, padding)).unfold(-1, HOP, HOP).mean(-1)
        tail_loss = (hop_error * tail).sum() / tail.sum().clamp_min(1)
        loss = waveform + _spectral_loss(estimate, target) + 0.5 * tail_loss

        # All variants compete on the same validation objective. Auxiliary
        # room regression only supplies gradients to the conditioned model.
        if model.training and model.variant == "room":
            valid = torch.isfinite(room).all(1) & (room[:, 0] > 0)
            label = torch.where(valid[:, None], room.float(), 0.0)
            diff = (predicted_room.float() - label[:, None]) / model.units
            warm = torch.arange(1, diff.size(1) + 1, device=room.device).clamp_max(50) / 50
            weighted = (F.smooth_l1_loss(diff, torch.zeros_like(diff), reduction="none")
                        .mean(-1) * warm).mean(1)
            loss = loss + 0.1 * (weighted * valid).sum() / valid.sum().clamp_min(1)
        return loss
