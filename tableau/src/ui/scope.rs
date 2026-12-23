use rustfft::{num_complex::Complex32, Fft, FftPlanner};
use std::{f32::consts::TAU, sync::Arc};
// The low A needs several cycles in the window to place its peak reliably.
pub const SIZE: usize = 8192;

// Copy the ring under a short read guard. All analysis runs on the UI side.
#[derive(Clone)]
pub struct Trace {
    samples: Box<[[f32; 2]]>,
    head: usize,
}
impl Default for Trace {
    fn default() -> Self {
        Self {
            samples: vec![[0.; 2]; SIZE].into_boxed_slice(),
            head: 0,
        }
    }
}
impl Trace {
    pub fn clear(&mut self) {
        self.samples.fill([0.; 2]);
        self.head = 0;
    }
    pub fn push(&mut self, pair: [f32; 2]) {
        self.samples[self.head] = pair;
        self.head = (self.head + 1) % SIZE;
    }
    fn get(&self, i: usize) -> [f32; 2] {
        self.samples[(self.head + i) % SIZE]
    }
    pub fn wave(&self, rate: f32) -> [[f32; 2]; 360] {
        let len = ((rate * 0.014) as usize).clamp(100, 1024);
        let start = (SIZE - 2048..SIZE - len)
            .rev()
            .find(|&i| self.get(i - 1)[0] <= 0. && self.get(i)[0] > 0.)
            .unwrap_or(SIZE - len);
        std::array::from_fn(|i| self.get(start + i * len / 360))
    }
}
pub struct Analyzer {
    pub trace: Trace,
    pub levels: Vec<f32>,
    pub wave: [[f32; 2]; 360],
    pub opacity: f32,
    last_signal: Option<std::time::Instant>,
    window: Vec<f32>,
    fft: Arc<dyn Fft<f32>>,
    bins: Vec<Complex32>,
    scratch: Vec<Complex32>,
}
impl Default for Analyzer {
    fn default() -> Self {
        let fft = FftPlanner::<f32>::new().plan_fft_forward(SIZE);
        let scratch = vec![Complex32::default(); fft.get_inplace_scratch_len()];
        Self {
            trace: Trace::default(),
            levels: vec![-100.; SIZE / 2],
            wave: [[0.; 2]; 360],
            opacity: 0.,
            last_signal: None,
            window: (0..SIZE)
                .map(|i| 0.5 - 0.5 * (TAU * i as f32 / SIZE as f32).cos())
                .collect(),
            fft,
            bins: vec![Complex32::default(); SIZE],
            scratch,
        }
    }
}
impl Analyzer {
    pub fn update(&mut self, monitor: &super::Monitor, frame: &super::Frame) -> bool {
        if frame.voices == 0 && !frame.effects.tail && frame.peak == [0.; 2] {
            self.opacity = self
                .last_signal
                .map_or(0., |at| (1. - at.elapsed().as_secs_f32() / 0.16).max(0.));
            return self.opacity > 0.;
        }
        {
            let ring = monitor.trace.read();
            self.trace.samples.copy_from_slice(&ring.samples);
            self.trace.head = ring.head;
        }
        self.last_signal = Some(std::time::Instant::now());
        self.opacity = 1.;
        self.wave = self.trace.wave(frame.rate);
        self.analyze();
        false
    }
    pub fn analyze(&mut self) {
        // Pack L and R as a complex signal. Mirrored bin powers give the
        // stereo RMS even for perfectly out-of-phase material.
        for (i, b) in self.bins.iter_mut().enumerate() {
            let [l, r] = self.trace.get(i);
            *b = Complex32::new(l, r) * self.window[i];
        }
        self.fft
            .process_with_scratch(&mut self.bins, &mut self.scratch);
        for (i, level) in self.levels.iter_mut().enumerate() {
            let power = 0.25 * (self.bins[i].norm_sqr() + self.bins[(SIZE - i) % SIZE].norm_sqr());
            *level = (20. * (power.sqrt() * 4. / SIZE as f32).max(1e-5).log10()).clamp(-100., 0.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn silent_output_expires_without_erasing_fading_traces() {
        let monitor = crate::ui::Monitor::default();
        let mut analysis = Analyzer::default();
        let mut frame = crate::ui::Frame::default();
        assert!(!analysis.update(&monitor, &frame));
        assert_eq!(analysis.opacity, 0.);
        frame.voices = 1;
        monitor.trace.write().push([0.8, -0.8]);
        assert!(!analysis.update(&monitor, &frame));
        assert_eq!(analysis.opacity, 1.);
        frame.voices = 0;
        analysis.last_signal =
            Some(std::time::Instant::now() - std::time::Duration::from_millis(70));
        assert!(analysis.update(&monitor, &frame));
        assert!((0. ..1.).contains(&analysis.opacity));
        analysis.last_signal = Some(std::time::Instant::now() - std::time::Duration::from_secs(1));
        assert!(!analysis.update(&monitor, &frame));
        assert_eq!(analysis.opacity, 0.);
    }
}
