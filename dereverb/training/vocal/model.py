"""Vocal, a streaming two-residual dereverberator trained from scratch.

The correlation front end uses the PHAT-0.5 idea from IF-CorrNet
(Shin et al., 2026, https://arxiv.org/abs/2603.14986). All temporal
layers are unidirectional. One future hop is available to the filters.
"""

import math

import torch
from torch import nn

RATE = 48_000
FFT = 960
HOP = 480
BINS = FFT // 2 + 1
TAPS = 5
TARGET = TAPS - 2
BANDS = 48
GLOBAL = 96
LOCAL = 24
ROOM = 16
HISTORY = (TAPS - 1) * BINS * 2


def _bands():
    # At least one bin per band, progressively wider at higher frequencies.
    edges = [round(i + (BINS - BANDS) * (i / BANDS) ** 2) for i in range(BANDS + 1)]
    pool = torch.zeros(BANDS, BINS)
    index = torch.empty(BINS, dtype=torch.long)
    for i, (left, right) in enumerate(zip(edges, edges[1:])):
        pool[i, left:right] = 1 / (right - left)
        index[left:right] = i
    return pool, index


def _smooth_room(features, previous):
    """Half-second exponential average with a carried, per-stream initial value."""
    # Discounted cumulative sum, in short chunks to bound the reciprocal.
    decay = math.exp(-HOP / (0.5 * RATE))
    if torch.onnx.is_in_onnx_export():
        return previous.unsqueeze(1) * decay + features * (1 - decay)
    result = []
    for chunk in features.split(512, dim=1):
        steps = torch.arange(1, chunk.size(1) + 1, device=chunk.device, dtype=torch.float32)
        powers = torch.exp(steps * math.log(decay)).view(1, -1, 1)
        moving = powers * (previous.unsqueeze(1) + (1 - decay) * (chunk / powers).cumsum(1))
        result.append(moving)
        previous = moving[:, -1]
    return torch.cat(result, dim=1)


class VocalNet(nn.Module):
    """Input [B,T,481,2], state [B,state_size] with zero initial contents.

    Each output [B,T,2,481,2] contains the late and early complex residuals
    for the PREVIOUS input frame, in its normalized units. Subtract late and
    dryness * early from that input. The auxiliary prediction is [T60 s, DRR dB].
    """

    def __init__(self, variant="room"):
        super().__init__()
        if variant not in ("mask", "corr", "room"):
            raise ValueError(f"Unknown Vocal variant {variant!r}")
        self.variant = variant
        room_dim = ROOM if variant == "room" else 0
        self.state_size = HISTORY + GLOBAL + BANDS * LOCAL + room_dim
        pool, bands = _bands()
        self.register_buffer("pool", pool)
        self.register_buffer("band_ids", bands)
        pairs = torch.triu_indices(TAPS, TAPS, 1)
        self.register_buffer("left", pairs[0])
        self.register_buffer("right", pairs[1])
        imag = torch.ones(BINS)
        imag[0] = imag[-1] = 0
        self.register_buffer("imag", imag)

        # Share the fine-frequency encoder and decoder over all individual bins.
        # The recurrent stage runs on 48 bands, retaining a full-resolution skip.
        features = TAPS if variant == "mask" else TAPS * TAPS
        self.encode = nn.Sequential(nn.Linear(features, 16), nn.SiLU())
        self.reduce = nn.Linear(16, 4)
        self.fullband = nn.GRU(BANDS * 4, GLOBAL, batch_first=True)
        if room_dim:
            self.room_encode = nn.Linear(GLOBAL, ROOM)
            self.room_readout = nn.Linear(ROOM, 2)
            self.register_buffer("units", torch.tensor([1.0, 20.0]))
        self.context = nn.Linear(GLOBAL + room_dim, BANDS * 12)
        self.subband = nn.GRU(16 + 12, LOCAL, batch_first=True)
        self.expand = nn.Linear(LOCAL, 16)
        outputs = 2 if variant == "mask" else TAPS * 2 * 2
        self.decode = nn.Sequential(nn.Linear(32, 24), nn.SiLU(), nn.Linear(24, outputs))
        # Start near transparent while allowing gradients into both recurrent layers.
        nn.init.normal_(self.decode[-1].weight, std=0.01)
        nn.init.constant_(self.decode[-1].bias, -3.0 if variant == "mask" else 0.0)

    def _features(self, frames, magnitude):
        diagonal = torch.log1p(magnitude)
        if self.variant == "mask":
            return diagonal
        # x_i conj(x_j) / sqrt(|x_i| |x_j|). Use the upper triangle only,
        # since the omitted half is its conjugate transpose.
        scaled = frames * magnitude.rsqrt().unsqueeze(-1)
        a, b = scaled.index_select(-2, self.left), scaled.index_select(-2, self.right)
        real = a[..., 0] * b[..., 0] + a[..., 1] * b[..., 1]
        imag = a[..., 1] * b[..., 0] - a[..., 0] * b[..., 1]
        # Smooth, signed compression also has a finite slope at silence.
        return torch.cat((diagonal, real / (1 + real.abs()).sqrt(),
                          imag / (1 + imag.abs()).sqrt()), dim=-1)

    def _filter(self, frames, magnitude, coefficients):
        b, t = frames.shape[:2]
        if self.variant == "mask":
            direct = frames[..., TARGET, :]
            masks = coefficients.sigmoid()
            late = direct * masks[..., :1]
            early = (direct - late) * masks[..., 1:]
            return torch.stack((late, early), dim=2)

        weights = coefficients.reshape(b, t, BINS, 2, TAPS, 2).tanh()
        # Suppress stale taps as the corresponding target bin decays. A silent
        # target must remain silent even if the neighbouring frames are loud.
        current = frames[..., TARGET, :].square().sum(-1, keepdim=True)
        cap = (current + 1e-12).sqrt() - 1e-6
        scale = (cap / magnitude).clamp(0.0, 1.0)
        real = (frames[..., 0] * scale).unsqueeze(-2)
        imag = (frames[..., 1] * scale).unsqueeze(-2)
        out_re = (weights[..., 0] * real - weights[..., 1] * imag).sum(-1)
        out_im = (weights[..., 1] * real + weights[..., 0] * imag).sum(-1)
        return torch.stack((out_re.transpose(2, 3), out_im.transpose(2, 3) * self.imag), -1)

    def forward(self, spec, state_in=None):
        batch, length = spec.shape[:2]
        if state_in is None:
            state_in = spec.new_zeros(batch, self.state_size)
        history = state_in[:, :HISTORY].reshape(batch, TAPS - 1, BINS, 2)
        hidden = state_in[:, HISTORY:HISTORY + GLOBAL].unsqueeze(0).contiguous()
        offset = HISTORY + GLOBAL
        bands = state_in[:, offset:offset + BANDS * LOCAL].reshape(1, batch * BANDS, LOCAL)
        sequence = torch.cat((history, spec), dim=1)
        frames = torch.stack([sequence[:, i:i + length] for i in range(TAPS)], dim=-2)
        magnitude = (frames.square().sum(-1) + 1e-12).sqrt()
        fine = self.encode(self._features(frames, magnitude))
        pooled = self.pool @ fine
        summary = self.reduce(pooled).flatten(2)
        context, full_state = self.fullband(summary, hidden)

        if self.variant == "room":
            proposed = self.room_encode(context).float().tanh()
            room = _smooth_room(proposed, state_in[:, -ROOM:])
            context = torch.cat((context, room), dim=-1)
            predictions = self.room_readout(room).float() * self.units
        else:
            predictions = spec.new_zeros(batch, length, 2)
        guidance = self.context(context).reshape(batch, length, BANDS, 12)
        inputs = torch.cat((pooled, guidance), dim=-1).transpose(1, 2)
        compressed, band_state = self.subband(
            inputs.reshape(batch * BANDS, length, 28), bands.contiguous()
        )
        encoded = self.expand(compressed).reshape(batch, BANDS, length, 16).transpose(1, 2)
        coeff = self.decode(torch.cat((fine, encoded.index_select(2, self.band_ids)), -1))
        estimates = self._filter(frames, magnitude, coeff.float())
        parts = [sequence[:, -(TAPS - 1):].flatten(1), full_state[0].float(),
                 band_state.reshape(batch, BANDS * LOCAL).float()]
        if self.variant == "room":
            parts.append(room[:, -1])
        return estimates, torch.cat(parts, dim=1), predictions
