//! One complex transform carries both real input channels. Keep their powers
//! separate so a wide or polarity-inverted source still produces pitch evidence.
use crate::params::Focus;
use rustfft::{num_complex::Complex32, Fft, FftPlanner};
use std::{f32::consts::TAU, sync::Arc};

pub const PEAKS: usize = 6;
const CANDIDATES: usize = 16;

fn saliency_weight(hz: f32, focus: Focus) -> f32 {
    let (min_hz, max_hz) = focus.pitch_bounds();
    match focus {
        Focus::Lead => {
            if hz < 200. {
                let t = ((hz - min_hz) / (200. - min_hz)).clamp(0., 1.);
                0.45 + 0.55 * t * t * (3. - 2. * t)
            } else if hz > 2600. {
                let t = ((hz - 2600.) / (max_hz - 2600.)).clamp(0., 1.);
                1. - 0.55 * t * t * (3. - 2. * t)
            } else {
                1.
            }
        }
        Focus::Poly => {
            if hz < 110. {
                let t = ((hz - min_hz) / (110. - min_hz)).clamp(0., 1.);
                0.72 + 0.28 * t * t * (3. - 2. * t)
            } else if hz > 4200. {
                let t = ((hz - 4200.) / (max_hz - 4200.)).clamp(0., 1.);
                1. - 0.28 * t * t * (3. - 2. * t)
            } else {
                1.
            }
        }
        Focus::Full => 1.,
    }
}

fn local_valley_power(power: &[f32], i: usize, focus: Focus) -> f32 {
    let mut ring = [0.0_f32; 6];
    let mut count = 0usize;
    for offset in [-5isize, -4, -3, 3, 4, 5] {
        let idx = i as isize + offset;
        if idx >= 1 && (idx as usize) < power.len() {
            ring[count] = power[idx as usize];
            count += 1;
        }
    }
    if count == 0 {
        return 0.;
    }
    for a in 1..count {
        let value = ring[a];
        let mut b = a;
        while b > 0 && ring[b - 1] > value {
            ring[b] = ring[b - 1];
            b -= 1;
        }
        ring[b] = value;
    }
    // In Poly/Full modes, close-voiced chords place adjacent fundamentals only 2-4 FFT bins
    // away, so use the lower quartile instead of the median to measure the true spectral floor.
    let pick = match focus {
        Focus::Lead => count / 2,
        Focus::Poly | Focus::Full => (count / 4).min(count - 1),
    };
    ring[pick]
}

#[derive(Clone, Copy, Default)]
pub struct Peak {
    pub hz: f32,
    pub level: f32,
    pub channel: usize,
}

pub struct Analyzer {
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    work: Vec<Complex32>,
    scratch: Vec<Complex32>,
    power: Vec<f32>,
    right: Vec<bool>,
    audio: Vec<[f32; 2]>,
    write: usize,
    countdown: usize,
    pub hop: usize,
    pub rate: f32,
}

impl Analyzer {
    pub fn new(rate: f32) -> Self {
        let size = 1 << (rate * 0.046).log2().round().clamp(9., 15.) as usize;
        let fft = FftPlanner::new().plan_fft_forward(size);
        let hop = size / 4;
        Self {
            scratch: vec![Complex32::default(); fft.get_inplace_scratch_len()],
            fft,
            window: (0..size)
                .map(|i| 0.5 - 0.5 * (TAU * i as f32 / size as f32).cos())
                .collect(),
            work: vec![Complex32::default(); size],
            power: vec![0.; size / 2],
            right: vec![false; size / 2],
            audio: vec![[0.; 2]; size],
            write: 0,
            countdown: hop,
            hop,
            rate,
        }
    }

    pub fn reset(&mut self) {
        self.audio.fill([0.; 2]);
        self.write = 0;
        self.countdown = self.hop;
    }

    pub fn push(&mut self, input: [f32; 2]) -> bool {
        self.audio[self.write] = input;
        self.write = (self.write + 1) & (self.audio.len() - 1);
        self.countdown -= 1;
        if self.countdown == 0 {
            self.countdown = self.hop;
            true
        } else {
            false
        }
    }

    pub fn recent(&self, length: usize) -> impl Iterator<Item = [f32; 2]> + '_ {
        let start = (self.audio.len() + self.write - length) & (self.audio.len() - 1);
        self.audio[start..]
            .iter()
            .chain(&self.audio[..start])
            .take(length)
            .copied()
    }

    fn transform(&mut self) {
        let size = self.audio.len();
        for (i, value) in self.work.iter_mut().enumerate() {
            let [l, r] = self.audio[(self.write + i) & (size - 1)];
            *value = Complex32::new(l, r) * self.window[i];
        }
        self.fft
            .process_with_scratch(&mut self.work, &mut self.scratch);
    }
    /// Measure linear amplitude of a narrow spectral component at `hz` from the latest FFT.
    pub fn tone_level(&self, hz: f32) -> f32 {
        let size = self.audio.len();
        if hz <= 0. || hz >= 0.48 * self.rate {
            return 0.;
        }
        let bin = (hz * size as f32 / self.rate).round() as usize;
        if bin < 2 || bin + 1 >= self.power.len() {
            return 0.;
        }
        let lo = bin.saturating_sub(1).max(1);
        let hi = (bin + 1).min(self.power.len() - 1);
        let mut best_i = bin;
        let mut best_p = 0.0_f32;
        for (offset, &p) in self.power[lo..=hi].iter().enumerate() {
            if p > best_p {
                best_p = p;
                best_i = lo + offset;
            }
        }
        let valley = local_valley_power(&self.power, best_i, Focus::Lead);
        if best_p < valley * 6. {
            return 0.;
        }
        best_p.sqrt() * 2. / size as f32
    }

    #[cfg(test)]
    pub fn peaks(&mut self) -> [Peak; PEAKS] {
        self.peaks_with_focus(Focus::Lead)
    }

    pub fn peaks_with_focus(&mut self, focus: Focus) -> [Peak; PEAKS] {
        self.transform();
        let size = self.audio.len();
        let hz_per_bin = self.rate / size as f32;
        let (min_hz, max_hz) = focus.pitch_bounds();
        let min_bin = ((min_hz / hz_per_bin).floor() as usize).max(2);
        let max_bin = ((max_hz / hz_per_bin).ceil() as usize).min(self.power.len() - 2);
        let (mean_mul, max_mul, valley_mul, shoulder_mul) = match focus {
            Focus::Lead => (4.5, 0.014, 18., 4.5),
            Focus::Poly => (2.6, 0.005, 9., 1.8),
            Focus::Full => (1.8, 0.003, 6., 1.5),
        };
        let mut musical_total = 0.;
        let mut musical_count = 0usize;
        let mut musical_max = 0.0_f32;
        for i in 1..self.power.len() {
            let a = self.work[i];
            let b = self.work[size - i].conj();
            let left = (a + b).norm_sqr();
            let right = (a - b).norm_sqr();
            self.right[i] = right > left;
            self.power[i] = left.max(right);
            if i >= min_bin && i <= max_bin {
                musical_total += self.power[i];
                musical_count += 1;
                musical_max = musical_max.max(self.power[i]);
            }
        }
        let musical_mean = if musical_count > 0 {
            musical_total / musical_count as f32
        } else {
            0.
        };
        let floor = (musical_mean * mean_mul)
            .max(musical_max * max_mul)
            .max((size as f32 * 0.00008).powi(2));
        let mut candidates = [(Peak::default(), 0.0_f32); CANDIDATES];
        for i in min_bin..=max_bin {
            let [a, b, c] = [self.power[i - 1], self.power[i], self.power[i + 1]];
            if b < floor || b <= a || b < c {
                continue;
            }
            let valley = local_valley_power(&self.power, i, focus);
            let inner_shoulder = self.power[i - 2].min(self.power[i + 2]);
            if b < valley * valley_mul || b < inner_shoulder * shoulder_mul {
                continue;
            }
            // Parabolic interpolation on log magnitude reduces bin snapping.
            let (a, b_log, c) = (a.max(1e-25).ln(), b.ln(), c.max(1e-25).ln());
            let delta = (0.5 * (a - c) / (a - 2. * b_log + c).min(-1e-8)).clamp(-0.5, 0.5);
            let hz = (i as f32 + delta) * hz_per_bin;
            if !(min_hz..=max_hz).contains(&hz) {
                continue;
            }
            let level = b.sqrt() * 2. / size as f32;
            let score = level * saliency_weight(hz, focus);
            let peak = Peak {
                hz,
                level,
                channel: self.right[i] as usize,
            };
            if let Some(at) = candidates.iter().position(|(_, s)| *s < score) {
                candidates[at..].rotate_right(1);
                candidates[at] = (peak, score);
            }
        }
        // Fold harmonic overtones according to the selected Focus mode and deduplicate near-unison peaks.
        let mut kept = [Peak::default(); PEAKS];
        let mut kept_scores = [0.0_f32; PEAKS];
        let valid = candidates
            .iter()
            .take_while(|(p, _)| p.level > 0.)
            .count();
        for &(cand, score) in &candidates[..valid] {
            let is_overtone = match focus {
                Focus::Full => false,
                Focus::Lead => candidates[..valid].iter().any(|&(low, _)| {
                    if low.hz <= 0. || low.hz >= cand.hz * 0.55 {
                        return false;
                    }
                    let ratio = cand.hz / low.hz;
                    let k = ratio.round();
                    if !(2.0..=6.0).contains(&k) || (ratio - k).abs() > 0.032 * k {
                        return false;
                    }
                    let limit = if k <= 2.5 { 1.15 } else { 0.95 };
                    cand.level <= low.level * limit
                }),
                Focus::Poly => candidates[..valid].iter().any(|&(low, _)| {
                    if low.hz <= 0. || low.hz >= cand.hz * 0.55 {
                        return false;
                    }
                    let ratio = cand.hz / low.hz;
                    let k = ratio.round();
                    // Keep strong octaves (2f) and chord voicings; fold only weak upper harmonics.
                    if !(2.0..=6.0).contains(&k) || (ratio - k).abs() > 0.025 * k {
                        return false;
                    }
                    let limit = if k <= 2.5 { 0.45 } else { 0.50 };
                    cand.level <= low.level * limit
                }),
            };
            if is_overtone {
                continue;
            }
            let duplicate = kept.iter().any(|existing| {
                existing.level > 0.
                    && (existing.hz - cand.hz).abs() <= 4.0_f32.max(cand.hz * 0.035)
            });
            if duplicate {
                continue;
            }
            if let Some(at) = kept_scores.iter().position(|&s| s < score) {
                kept[at..].rotate_right(1);
                kept_scores[at..].rotate_right(1);
                kept[at] = cand;
                kept_scores[at] = score;
            }
        }
        // Order surviving peaks by descending true level so peaks[0].level is always the strongest.
        for a in 1..PEAKS {
            let p = kept[a];
            let mut b = a;
            while b > 0 && kept[b - 1].level < p.level {
                kept[b] = kept[b - 1];
                b -= 1;
            }
            kept[b] = p;
        }
        kept
    }
}

pub const BANDS: usize = 72;
pub const LOW_HZ: f32 = 40.;
pub const HIGH_HZ: f32 = 20000.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WetBands(pub [u8; BANDS]);
impl Default for WetBands {
    fn default() -> Self {
        Self([0; BANDS])
    }
}

pub struct WetSpectrum {
    analyzer: Analyzer,
    edges: [f32; BANDS + 1],
    scale: f32,
}
impl WetSpectrum {
    pub fn new(rate: f32) -> Self {
        let analyzer = Analyzer::new(rate);
        let size = analyzer.audio.len() as f32;
        // Edges are in bin coordinates, including partial bins at low frequencies.
        let edges = std::array::from_fn(|i| {
            (LOW_HZ * (HIGH_HZ / LOW_HZ).powf(i as f32 / BANDS as f32) * size / rate + 0.5)
                .min(size / 2.)
        });
        Self {
            analyzer,
            edges,
            scale: 1. / (0.75 * size * size),
        }
    }
    pub fn reset(&mut self) {
        self.analyzer.reset();
    }
    pub fn push(&mut self, input: [f32; 2]) {
        self.analyzer.push(input);
    }
    pub fn frame(&mut self) -> WetBands {
        self.analyzer.transform();
        let fft = &self.analyzer.work;
        let size = fft.len();
        WetBands(std::array::from_fn(|i| {
            let lo = self.edges[i];
            let hi = self.edges[i + 1];
            let mut sum = 0.;
            for k in (lo.floor() as usize).max(1)..hi.ceil() as usize {
                let width = hi.min((k + 1) as f32) - lo.max(k as f32);
                // Conjugate bin pair represents the sum of both channel powers.
                sum += width * (fft[k].norm_sqr() + fft[size - k].norm_sqr());
            }
            let db = 10. * (sum * self.scale).max(1e-12).log10();
            ((db + 88.) * (255. / 80.)).clamp(0., 255.).round() as u8
        }))
    }
}
