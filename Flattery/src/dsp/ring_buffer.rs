use crate::dsp::constants::{DELAY_CAPACITY, MAX_FFT_SIZE};

const _: () = assert!(DELAY_CAPACITY.is_power_of_two());
const _: () = assert!(MAX_FFT_SIZE.is_power_of_two());
const _: () = assert!(DELAY_CAPACITY >= MAX_FFT_SIZE + crate::dsp::constants::MAX_LOOKAHEAD);

pub struct DelayLine {
    buffer: Vec<f64>,
    write_pos: usize,
    delay: Option<usize>,
    previous: usize,
    fade: usize,
}

impl Default for DelayLine {
    fn default() -> Self {
        Self::new()
    }
}

impl DelayLine {
    pub fn new() -> Self {
        Self {
            buffer: vec![0.0; DELAY_CAPACITY],
            write_pos: 0,
            delay: None,
            previous: 0,
            fade: 0,
        }
    }

    pub fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.write_pos = 0;
        self.delay = None;
        self.fade = 0;
    }

    #[inline]
    pub fn write_and_read(&mut self, sample: f64, delay: usize) -> f64 {
        let mask = DELAY_CAPACITY - 1;
        self.buffer[self.write_pos] = sample;
        let delay_clamped = delay.min(mask);
        let read_pos = (self.write_pos + DELAY_CAPACITY - delay_clamped) & mask;
        const FADE: usize = 128;
        if let Some(old) = self.delay.replace(delay_clamped) {
            if old != delay_clamped {
                self.previous = old;
                self.fade = FADE;
            }
        }
        let mut output = self.buffer[read_pos];
        if self.fade != 0 {
            let old = (self.write_pos + DELAY_CAPACITY - self.previous) & mask;
            output += (self.buffer[old] - output) * (self.fade as f64 / FADE as f64);
            self.fade -= 1;
        }
        self.write_pos = (self.write_pos + 1) & mask;
        output
    }

    /// Writes `sample` and reads two taps: `tap_a` (with crossfade on delay changes)
    /// and `tap_b` (unsmoothed reference tap, e.g. for auto-gain RMS tracking).
    #[inline]
    pub fn write_and_read_dual(&mut self, sample: f64, tap_a: usize, tap_b: usize) -> (f64, f64) {
        let mask = DELAY_CAPACITY - 1;
        let write_pos = self.write_pos;
        let out_a = self.write_and_read(sample, tap_a);
        let b_clamped = tap_b.min(mask);
        let read_b = (write_pos + DELAY_CAPACITY - b_clamped) & mask;
        (out_a, self.buffer[read_b])
    }
}

pub struct AnalysisRing {
    buffer: Vec<f64>,
    write_pos: usize,
}

impl Default for AnalysisRing {
    fn default() -> Self {
        Self::new()
    }
}

impl AnalysisRing {
    pub fn new() -> Self {
        Self {
            buffer: vec![0.0; MAX_FFT_SIZE],
            write_pos: 0,
        }
    }

    pub fn reset(&mut self) {
        self.buffer.fill(0.0);
        self.write_pos = 0;
    }

    #[inline]
    pub fn push(&mut self, sample: f64) {
        self.buffer[self.write_pos] = sample;
        self.write_pos = (self.write_pos + 1) & (MAX_FFT_SIZE - 1);
    }

    /// Read `fft_size` oldest samples in chronological order starting at `(write_pos + capacity - fft_size) % capacity`.
    pub fn read_window(&self, fft_size: usize, out: &mut [f64]) {
        let n = fft_size.min(MAX_FFT_SIZE);
        let start = (self.write_pos + MAX_FFT_SIZE - n) & (MAX_FFT_SIZE - 1);
        let count = n.min(out.len());
        let first = count.min(MAX_FFT_SIZE - start);
        out[..first].copy_from_slice(&self.buffer[start..start + first]);
        out[first..count].copy_from_slice(&self.buffer[..count - first]);
    }
}
