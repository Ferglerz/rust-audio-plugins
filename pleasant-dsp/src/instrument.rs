//! Numerical and scheduling primitives for physical instruments.

use std::{f64::consts::PI, ops::Range};

/// Equal-tempered tuning with A4 at 440 Hz.
pub fn midi_hz(note: u8) -> f64 {
    440. * 2_f64.powf((f64::from(note) - 69.) / 12.)
}

/// One quadrature oscillator step. The increments may include modal decay.
#[inline]
pub fn rotate(sine: f64, cosine: f64, sin_inc: f64, cos_inc: f64) -> (f64, f64) {
    (
        sine * cos_inc + cosine * sin_inc,
        cosine * cos_inc - sine * sin_inc,
    )
}

/// Deliver ordered host events at the start of their sample, including events
/// on the end boundary (which affect the following block).
pub fn render_events<S, E>(
    state: &mut S,
    output: &mut [f32],
    next: impl FnMut() -> Option<E>,
    timestamp: impl Fn(&E) -> u32,
    handle: impl FnMut(&mut S, &E),
    mut render: impl FnMut(&mut S, &mut [f32]),
) {
    render_event_spans(
        state,
        output.len(),
        next,
        timestamp,
        handle,
        |state, span| {
            render(state, &mut output[span]);
        },
    );
}

/// Schedule events independently of channel count, rendering only non-empty
/// spans. Events at the same sample are applied in the order received.
pub fn render_event_spans<S, E>(
    state: &mut S,
    frames: usize,
    mut next: impl FnMut() -> Option<E>,
    timestamp: impl Fn(&E) -> u32,
    mut handle: impl FnMut(&mut S, &E),
    mut render: impl FnMut(&mut S, Range<usize>),
) {
    let mut start = 0;
    while let Some(event) = next() {
        let end = (timestamp(&event) as usize).clamp(start, frames);
        if start < end {
            render(state, start..end);
        }
        handle(state, &event);
        start = end;
    }
    if start < frames {
        render(state, start..frames);
    }
}

/// Blackman-windowed decimator for aligned audio and physical instrument taps.
pub struct Decimator<const C: usize> {
    taps: Vec<f64>,
    history: Vec<[f64; C]>,
    cursor: usize,
}

impl<const C: usize> Decimator<C> {
    pub fn new(substeps: usize, host_rate: f64, latency: usize) -> Self {
        Self::with_cutoff(
            substeps,
            host_rate,
            latency,
            18_500.0_f64.min(0.43 * host_rate),
        )
    }

    pub fn with_cutoff(substeps: usize, host_rate: f64, latency: usize, cutoff_hz: f64) -> Self {
        assert!(substeps > 0 && latency > 0 && host_rate > 0.);
        assert!(cutoff_hz > 0. && cutoff_hz <= 0.5 * host_rate);
        let half = latency * substeps;
        let cutoff = cutoff_hz / (host_rate * substeps as f64);
        let mut taps: Vec<_> = (0..=2 * half)
            .map(|i| {
                let t = i as f64 - half as f64;
                let phi = PI * i as f64 / half as f64;
                let sinc = if i == half {
                    2.0 * cutoff
                } else {
                    (2.0 * PI * cutoff * t).sin() / (PI * t)
                };
                sinc * (0.42 - 0.5 * phi.cos() + 0.08 * (2.0 * phi).cos())
            })
            .collect();
        let sum: f64 = taps.iter().sum();
        for x in &mut taps {
            *x /= sum;
        }
        Self {
            history: vec![[0.0; C]; taps.len()],
            taps,
            cursor: 0,
        }
    }

    pub fn reset(&mut self) {
        self.history.fill([0.; C]);
        self.cursor = 0;
    }

    pub fn push(&mut self, sample: [f64; C]) {
        self.history[self.cursor] = sample;
        self.cursor = (self.cursor + 1) % self.history.len();
    }

    /// Read the first N channels at the current decimation phase.
    pub fn read<const N: usize>(&self) -> [f64; N] {
        assert!(N <= C);
        let mut result = [0.0; N];
        let (older, newer) = self.history.split_at(self.cursor);
        let (first, second) = self.taps.split_at(newer.len());
        for (history, taps) in [(newer, first), (older, second)] {
            for (frame, tap) in history.iter().zip(taps) {
                for i in 0..N {
                    result[i] += frame[i] * tap;
                }
            }
        }
        result
    }
}

impl Decimator<1> {
    /// Read a zero-stuffed mono stream. Phase zero pushes the newest nonzero sample.
    pub fn read_upsampled<const STRIDE: usize>(&self, phase: usize) -> f64 {
        let len = self.taps.len();
        assert!(phase < STRIDE && STRIDE <= len);
        let first = (len - 1 - phase) % STRIDE;
        let mut pos = (self.cursor + first) % len;
        let mut out = 0.;
        for tap in self.taps[first..].iter().step_by(STRIDE) {
            out += self.history[pos][0] * tap;
            pos += STRIDE;
            if pos >= len {
                pos -= len;
            }
        }
        out
    }
}

#[cfg(test)]
mod fir_tests {
    use super::*;

    #[test]
    fn polyphase_upsampling_matches_full_convolution_at_every_ring_position() {
        let mut filter = Decimator::new(4, 48_000., 12);
        for i in 0..389 {
            let phase = i % 4;
            let sample = if phase == 0 {
                (i as f64 * 0.171).sin()
            } else {
                0.0
            };
            filter.push([sample]);
            assert!((filter.read::<1>()[0] - filter.read_upsampled::<4>(phase)).abs() < 1e-14);
        }
        filter.reset();
        assert_eq!(filter.read::<1>(), [0.0]);
    }
}
