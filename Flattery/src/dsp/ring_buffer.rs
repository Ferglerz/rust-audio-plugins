use crate::dsp::constants::MAX_FFT_SIZE;

const _: () = assert!(MAX_FFT_SIZE.is_power_of_two());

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
            buffer: vec![0.0; MAX_FFT_SIZE],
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

    pub fn write_and_read(&mut self, sample: f64, delay: usize) -> f64 {
        self.buffer[self.write_pos] = sample;
        let delay_clamped = delay.min(MAX_FFT_SIZE - 1);
        let read_pos = (self.write_pos + MAX_FFT_SIZE - delay_clamped) & (MAX_FFT_SIZE - 1);
        const FADE: usize = 128;
        if let Some(old) = self.delay.replace(delay_clamped) {
            if old != delay_clamped {
                self.previous = old;
                self.fade = FADE;
            }
        }
        let mut output = self.buffer[read_pos];
        if self.fade != 0 {
            let old = (self.write_pos + MAX_FFT_SIZE - self.previous) & (MAX_FFT_SIZE - 1);
            output += (self.buffer[old] - output) * (self.fade as f64 / FADE as f64);
            self.fade -= 1;
        }
        self.write_pos = (self.write_pos + 1) & (MAX_FFT_SIZE - 1);
        output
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

    pub fn push(&mut self, sample: f64) {
        self.buffer[self.write_pos] = sample;
        self.write_pos = (self.write_pos + 1) & (MAX_FFT_SIZE - 1);
    }

    /// Read `fft_size` oldest samples in chronological order starting at `(write_pos + capacity - fft_size) % capacity`
    pub fn read_window(&self, fft_size: usize, out: &mut [f64]) {
        let n = fft_size.min(MAX_FFT_SIZE);
        let start = (self.write_pos + MAX_FFT_SIZE - n) & (MAX_FFT_SIZE - 1);
        let count = n.min(out.len());
        let first = count.min(MAX_FFT_SIZE - start);
        out[..first].copy_from_slice(&self.buffer[start..start + first]);
        out[first..count].copy_from_slice(&self.buffer[..count - first]);
    }
}
