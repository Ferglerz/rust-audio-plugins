//! One complex transform carries both real input channels. Keep their powers
//! separate so a wide or polarity-inverted source still produces pitch evidence.
use rustfft::{num_complex::Complex32, Fft, FftPlanner};
use std::{f32::consts::TAU, sync::Arc};

pub const PEAKS: usize = 6;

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
    pub fn peaks(&mut self) -> [Peak; PEAKS] {
        self.transform();
        let size = self.audio.len();
        let mut total = 0.;
        let mut maximum = 0.0_f32;
        for i in 1..self.power.len() {
            let a = self.work[i];
            let b = self.work[size - i].conj();
            let left = (a + b).norm_sqr();
            let right = (a - b).norm_sqr();
            self.right[i] = right > left;
            self.power[i] = left.max(right);
            total += self.power[i];
            maximum = maximum.max(self.power[i]);
        }
        let hz_per_bin = self.rate / size as f32;
        let floor = (total / self.power.len() as f32 * 14.)
            .max(maximum * 0.0064)
            .max((size as f32 * 0.00008).powi(2));
        let mut result = [Peak::default(); PEAKS];
        for i in 2..self.power.len() - 1 {
            let [a, b, c] = [self.power[i - 1], self.power[i], self.power[i + 1]];
            if b < floor || b <= a || b < c {
                continue;
            }
            // Parabolic interpolation on log magnitude reduces bin snapping.
            let (a, b_log, c) = (a.max(1e-25).ln(), b.ln(), c.max(1e-25).ln());
            let delta = (0.5 * (a - c) / (a - 2. * b_log + c).min(-1e-8)).clamp(-0.5, 0.5);
            let hz = (i as f32 + delta) * hz_per_bin;
            if !(40.0..=18000.).contains(&hz) {
                continue;
            }
            let peak = Peak {
                hz,
                level: b.sqrt() * 2. / size as f32,
                channel: self.right[i] as usize,
            };
            if let Some(at) = result.iter().position(|p| p.level < peak.level) {
                result[at..].rotate_right(1);
                result[at] = peak;
            }
        }
        result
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
