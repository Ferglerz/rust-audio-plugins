"""Index-addressable 48 kHz vocal pairs for both training and held-out renders."""
from __future__ import annotations

import io
import math

import numpy as np
from scipy import signal
import soundfile as sf

from . import rights

RATE = 48000
EARLY = round(0.035 * RATE)
HELD_OUT = ("clean", "measured", "simulated", "measured", "effect")
TRAIN = ("clean", "measured", "simulated", "measured", "simulated")


def _read(root, row):
    x, rate = sf.read(io.BytesIO(rights.read_item(root, row)), dtype="float32")
    if rate != RATE:
        factor = math.gcd(rate, RATE)
        x = signal.resample_poly(x, RATE // factor, rate // factor)
    return x


def _smoke_voice(rng, n, kind):
    """Deliberately simple signals for wiring tests. Never a source of releasable data."""
    t = np.arange(n) / RATE
    vibrato = 2 ** (0.025 * np.sin(2 * np.pi * 5.4 * t))
    if kind == "singing":
        pitch = rng.uniform(170, 550) * vibrato
        envelope = 0.8 + 0.2 * np.sin(2 * np.pi * t)
    else:
        pitch = rng.uniform(90, 190) * (1 + 0.17 * np.sin(2 * np.pi * 2.3 * t))
        envelope = 0.1 + 0.9 * np.sin(2 * np.pi * 2.8 * t) ** 4
    phase = np.cumsum(pitch * (2 * np.pi / RATE))
    voice = sum(np.sin(k * phase) / k for k in range(1, 10))
    fricative = np.diff(rng.standard_normal(n + 1)) * np.cos(2 * np.pi * 4.7 * t) ** 16
    return envelope * (voice + 0.17 * fricative)


def _excerpt(root, row, rng, n):
    x = _read(root, row)
    # Anchor the end to voiced material so the following second measures a decay.
    active = np.flatnonzero(np.abs(x) > np.max(np.abs(x)) * 0.05)
    if not len(active):
        raise ValueError(f"Empty voice {row['origin']}")
    ends = active[active >= n - 1]
    stop = int(rng.choice(ends) if len(ends) else active[-1]) + 1
    return x[max(0, stop - n):stop]


def _room(rng, effect=False):
    """Image-source arrivals and a colored diffuse tail, relative to direct sound."""
    rt = rng.uniform(1.4, 2.2) if effect else rng.uniform(0.18, 1.25)
    drr = rng.uniform(-6, 2) if effect else rng.uniform(-5, 14)
    size = rng.uniform([2.5, 2.5, 2.3], [11, 9, 4.5])
    source, mic = rng.uniform(0.1, 0.9, (2, 3)) * size
    distance = max(0.1, np.linalg.norm(source - mic))
    t = np.arange(round(rt * RATE * 1.1)) / RATE
    predelay = rng.uniform(0.04, 0.09) if effect else rng.uniform(0.012, 0.025)
    # Low frequencies generally persist longer than high ones.
    noise = rng.standard_normal(len(t))
    low = signal.lfilter([0.17], [1, -0.83], noise)
    tail = low * np.exp(-6.91 * t / rt) + (noise - low) * np.exp(-10.5 * t / rt)
    tail *= np.clip((t - predelay) / 0.012, 0, 1)
    tail /= np.sqrt(np.sum(tail ** 2)) + 1e-12
    if not effect:
        for axis in range(3):
            for wall in (0, size[axis]):
                image = source.copy()
                image[axis] = 2 * wall - source[axis]
                reflected = np.linalg.norm(mic - image)
                delay = max(1, round((reflected - distance) * RATE / 343))
                tail[delay] += rng.uniform(0.3, 0.85) * distance / reflected
    tail *= 10 ** (-drr / 20) / np.sqrt(np.sum(tail ** 2))
    tail[0] = 1
    return tail.astype(np.float32), np.array([rt, drr], dtype=np.float32)


def _measured(x):
    # Anchor at the first substantial arrival. Use the strongest local tap for
    # polarity and preserve its neighborhood when defining the direct sound.
    magnitude = np.abs(x)
    start = int(np.argmax(magnitude >= magnitude.max() * 0.25))
    peak = start + int(np.argmax(magnitude[start:start + RATE // 500]))
    h = x[peak:].astype(np.float64)
    direct = np.sum(h[:RATE // 1000] ** 2)
    if direct <= 0 or len(h) < EARLY:
        raise ValueError("No usable direct arrival in measured room")
    h *= np.sign(h[0]) / np.sqrt(direct)
    energy = np.cumsum((h * h)[::-1])[::-1]
    drr = -10 * np.log10(max(energy[RATE // 1000], 1e-8))
    decay = 10 * np.log10(np.maximum(energy / energy[0], 1e-12))
    # T20 extrapolation, with a finite lower bound for short measured decays.
    width = np.count_nonzero((decay <= -5) & (decay > -25))
    rt = np.clip(3 * width / RATE, 0.05, 3)
    return h.astype(np.float32), np.array([rt, np.clip(drr, -30, 30)], np.float32)


def _render(x, ir):
    early = ir[:EARLY].copy()
    # Smooth the boundary at 35 ms without altering the direct arrival.
    early[-96:] *= np.linspace(1, 0, 96)
    # Leave exact zeros before the first source sample and beyond each filter.
    # Even tiny FFT roundoff there would initialize the plug-in's RMS tracker.
    first, last = np.flatnonzero(x)[[0, -1]]
    def convolve(h):
        out = np.zeros_like(x)
        section = signal.fftconvolve(x[first:last + 1], h)[:len(x) - first]
        out[first:first + len(section)] = section
        return out
    return convolve(ir), convolve(early)


class VocalDataset:
    """A pure function of corpus, split, seed, duration and global example index."""

    def __init__(self, root, split, seconds=4, seed=0, smoke=False):
        if split not in rights.SPLITS or not np.isfinite(seconds) or seconds < 0.1 or seed < 0:
            raise ValueError("Use train, val or test, at least 0.1 s and a nonnegative seed")
        self.root, self.split, self.seed, self.smoke = root, split, seed, smoke
        self.n = round(seconds * RATE)
        self.rows = {"speech": [], "singing": [], "rir": []}
        if not smoke:
            rows, self.report = rights.load(root)
            for row in rows:
                if row["split"] == split:
                    self.rows[row["kind"]].append(row)
            # Equal probability per voice or physical room. A dense microphone
            # grid should not dominate the measured-room training examples.
            self.groups = {}
            for kind, items in self.rows.items():
                by_group = {}
                for row in items:
                    by_group.setdefault(row["group"], []).append(row)
                self.groups[kind] = list(by_group.values())

    def _sample(self, kind, rng):
        groups = self.groups[kind]
        group = groups[rng.integers(len(groups))]
        return group[rng.integers(len(group))]

    def __len__(self):
        return 1_000_000 if self.split == "train" else 1000

    def __getitem__(self, index):
        i = int(index)
        if not 0 <= i < len(self):
            raise IndexError(i)
        rng = np.random.default_rng([self.seed, rights.SPLITS.index(self.split), i])
        training = self.split == "train"
        kind = ("speech", "singing")[i % 2]
        condition = (TRAIN if training else HELD_OUT)[(i % 10) // 2]
        if self.smoke and condition == "measured":
            condition = "simulated"
        tail = min(RATE, self.n // 2)
        if training:
            tail = rng.integers(0, tail + 1)
        n = self.n - tail
        if self.smoke:
            clip = _smoke_voice(rng, n, kind)
        else:
            clip = _excerpt(self.root, self._sample(kind, rng), rng, n)
        fade = min(len(clip) // 2, RATE // 200)
        if fade:
            ramp = np.linspace(0, 1, fade)
            clip[:fade] *= ramp
            clip[-fade:] *= ramp[::-1]
        dry = np.zeros(self.n, dtype=np.float32)
        dry[n - len(clip):n] = clip
        if condition == "clean":
            mixture, natural = dry.copy(), dry.copy()
            room = np.zeros(2, np.float32)
        else:
            if condition == "measured":
                ir, room = _measured(_read(self.root, self._sample("rir", rng)))
            else:
                ir, room = _room(rng, effect=condition == "effect")
            mixture, natural = _render(dry, ir)
            if training and condition == "simulated" and rng.random() < 0.25:
                other, _ = _room(rng)
                wet2, early2 = _render(dry, other)
                mix = np.clip(np.linspace(-1, 2, self.n, dtype=np.float32), 0, 1)
                mixture += mix * (wet2 - mixture)
                natural += mix * (early2 - natural)
                room[:] = 0  # No single room label through a move.
            if training and rng.random() < 0.5:
                # Shared background discourages learning a speech-only noise gate.
                noise = rng.standard_normal(self.n, dtype=np.float32)
                noise *= np.sqrt(np.mean(dry ** 2)) * 10 ** (-rng.uniform(20, 45) / 20)
                mixture += noise
                natural += noise
                dry += noise
        peak = max(np.max(np.abs(x)) for x in (mixture, natural, dry))
        if not (np.isfinite(peak) and peak > 0):
            raise ValueError(f"Invalid example {self.split}/{i}")
        gain = np.float32(10 ** (-rng.uniform(1, 20) / 20) / peak)
        return dict(mixture=mixture * gain, natural=natural * gain, dry=dry * gain, room=room,
                    kind=kind, condition=condition,
                    id=f"{'smoke-' if self.smoke else ''}{self.split}-{self.seed}-{self.n}-{i:06d}")
