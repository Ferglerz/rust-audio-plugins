use crate::dsp::{
    constants::{MAX_BINS, MAX_FFT_SIZE},
    ring_buffer::AnalysisRing,
};
use rustfft::{num_complex::Complex, Fft, FftPlanner};
use std::{f64::consts::TAU, sync::Arc};

type Complex64 = Complex<f64>;

pub const FFT_SIZES: [usize; 3] = [512, 1024, 2048];
pub const DEFAULT_FFT_SIZE: usize = 1024;

struct StftSlot {
    fft_size: usize,
    hop_size: usize,
    fwd: Arc<dyn Fft<f64>>,
    inv: Arc<dyn Fft<f64>>,
    window: Box<[f64]>,
    mag_scale: f64,
}

impl StftSlot {
    fn new(planner: &mut FftPlanner<f64>, fft_size: usize) -> Self {
        let fwd = planner.plan_fft_forward(fft_size);
        let inv = planner.plan_fft_inverse(fft_size);
        // Periodic sqrt-Hann window: at 75% overlap (4x COLA),
        // sum of w[i + m * hop]^2 == 1.0 identically for all i.
        let window: Box<[f64]> = (0..fft_size)
            .map(|i| {
                let hann = 0.25 * (1.0 - (TAU * i as f64 / fft_size as f64).cos());
                hann.max(0.0).sqrt()
            })
            .collect();
        let win_sum: f64 = window.iter().sum();
        let mag_scale = 2.0 / win_sum.max(1e-12);
        Self {
            fft_size,
            hop_size: fft_size / 4,
            fwd,
            inv,
            window,
            mag_scale,
        }
    }
}

/// Zero-allocation 75%-overlap (4x COLA) stereo STFT processor using a single
/// packed complex FFT for both channels in the M/S spectral domain.
pub struct StftProcessor {
    slots: [StftSlot; 3],
    active: usize,
    hop_counter: usize,
    in_ring_l: AnalysisRing,
    in_ring_r: AnalysisRing,
    disp_out_l: AnalysisRing,
    disp_out_r: AnalysisRing,
    out_ring_l: Vec<f64>,
    out_ring_r: Vec<f64>,
    out_read: usize,
    win_l: Vec<f64>,
    win_r: Vec<f64>,
    buf: Vec<Complex64>,
    scratch: Vec<Complex64>,
    pub spec_m: Vec<Complex64>,
    pub spec_s: Vec<Complex64>,
    pub mag_in: Vec<f64>,
    pub mag_m: Vec<f64>,
    pub mag_s: Vec<f64>,
    pub mag_out: Vec<f64>,
    pub mag_post: Vec<f64>,
}

impl Default for StftProcessor {
    fn default() -> Self {
        Self::new(DEFAULT_FFT_SIZE)
    }
}

impl StftProcessor {
    pub fn new(initial_fft_size: usize) -> Self {
        let mut planner = FftPlanner::new();
        let slots = [
            StftSlot::new(&mut planner, FFT_SIZES[0]),
            StftSlot::new(&mut planner, FFT_SIZES[1]),
            StftSlot::new(&mut planner, FFT_SIZES[2]),
        ];
        let scratch_len = slots
            .iter()
            .map(|s| s.fwd.get_inplace_scratch_len().max(s.inv.get_inplace_scratch_len()))
            .max()
            .unwrap_or(0);
        let active = FFT_SIZES
            .iter()
            .position(|&s| s == initial_fft_size)
            .unwrap_or(1);

        Self {
            slots,
            active,
            hop_counter: 0,
            in_ring_l: AnalysisRing::new(),
            in_ring_r: AnalysisRing::new(),
            disp_out_l: AnalysisRing::new(),
            disp_out_r: AnalysisRing::new(),
            out_ring_l: vec![0.0; MAX_FFT_SIZE],
            out_ring_r: vec![0.0; MAX_FFT_SIZE],
            out_read: 0,
            win_l: vec![0.0; MAX_FFT_SIZE],
            win_r: vec![0.0; MAX_FFT_SIZE],
            buf: vec![Complex64::default(); MAX_FFT_SIZE],
            scratch: vec![Complex64::default(); scratch_len],
            spec_m: vec![Complex64::default(); MAX_BINS],
            spec_s: vec![Complex64::default(); MAX_BINS],
            mag_in: vec![0.0; MAX_BINS],
            mag_m: vec![0.0; MAX_BINS],
            mag_s: vec![0.0; MAX_BINS],
            mag_out: vec![0.0; MAX_BINS],
            mag_post: vec![0.0; MAX_BINS],
        }
    }

    #[inline]
    pub fn fft_size(&self) -> usize {
        self.slots[self.active].fft_size
    }

    #[inline]
    pub fn hop_size(&self) -> usize {
        self.slots[self.active].hop_size
    }

    #[inline]
    pub fn bin_count(&self) -> usize {
        self.fft_size() / 2 + 1
    }

    #[inline]
    pub fn latency(&self) -> usize {
        self.fft_size()
    }

    pub fn set_fft_size(&mut self, fft_size: usize) -> bool {
        let Some(idx) = FFT_SIZES.iter().position(|&s| s == fft_size) else {
            return false;
        };
        if idx == self.active {
            return false;
        }
        self.active = idx;
        self.reset();
        true
    }

    pub fn reset(&mut self) {
        self.hop_counter = 0;
        self.in_ring_l.reset();
        self.in_ring_r.reset();
        self.disp_out_l.reset();
        self.disp_out_r.reset();
        self.out_ring_l.fill(0.0);
        self.out_ring_r.fill(0.0);
        self.out_read = 0;
        self.spec_m.fill(Complex64::default());
        self.spec_s.fill(Complex64::default());
        self.mag_in.fill(0.0);
        self.mag_m.fill(0.0);
        self.mag_s.fill(0.0);
        self.mag_out.fill(0.0);
        self.mag_post.fill(0.0);
    }

    #[inline]
    pub fn push_display_output(&mut self, l: f64, r: f64) {
        self.disp_out_l.push(l);
        self.disp_out_r.push(r);
    }

    /// Display-only forward FFT of the final post-Drive/post-Limiter output so
    /// generated harmonics appear live on the output trace without touching audio.
    pub fn analyze_display_output(&mut self) {
        let slot = &self.slots[self.active];
        let n = slot.fft_size;
        let half = n / 2;
        let mag_scale = slot.mag_scale;

        self.disp_out_l.read_window(n, &mut self.win_l[..n]);
        self.disp_out_r.read_window(n, &mut self.win_r[..n]);
        for i in 0..n {
            let w = slot.window[i];
            self.buf[i] = Complex64::new(self.win_l[i] * w, self.win_r[i] * w);
        }
        slot.fwd
            .process_with_scratch(&mut self.buf[..n], &mut self.scratch);

        let inv_sqrt2 = std::f64::consts::FRAC_1_SQRT_2;
        let l0 = self.buf[0].re.abs();
        let r0 = self.buf[0].im.abs();
        self.mag_post[0] = (l0 * l0 + r0 * r0).sqrt() * inv_sqrt2 * mag_scale;

        let l_nyq = self.buf[half].re.abs();
        let r_nyq = self.buf[half].im.abs();
        self.mag_post[half] = (l_nyq * l_nyq + r_nyq * r_nyq).sqrt() * inv_sqrt2 * mag_scale;

        for k in 1..half {
            let a = self.buf[k];
            let b = self.buf[n - k].conj();
            let l_k = (a + b) * 0.5;
            let diff = (a - b) * 0.5;
            let r_k = Complex64::new(diff.im, -diff.re);
            let rms = ((l_k.norm_sqr() + r_k.norm_sqr()) * 0.5).sqrt();
            self.mag_post[k] = rms * mag_scale;
        }
    }

    /// Reads the next overlap-added output pair, pushes the new input pair, and
    /// returns `true` when a new STFT frame is ready to analyze and synthesize.
    #[inline]
    pub fn tick_io(&mut self, in_l: f64, in_r: f64) -> (f64, f64, bool) {
        let mask = MAX_FFT_SIZE - 1;
        let out_l = self.out_ring_l[self.out_read];
        let out_r = self.out_ring_r[self.out_read];
        self.out_ring_l[self.out_read] = 0.0;
        self.out_ring_r[self.out_read] = 0.0;
        self.out_read = (self.out_read + 1) & mask;

        self.in_ring_l.push(in_l);
        self.in_ring_r.push(in_r);

        self.hop_counter += 1;
        let hop = self.slots[self.active].hop_size;
        if self.hop_counter >= hop {
            self.hop_counter = 0;
            (out_l, out_r, true)
        } else {
            (out_l, out_r, false)
        }
    }

    /// Performs forward packed stereo FFT and populates M/S complex spectra and magnitudes.
    pub fn analyze_frame(&mut self) {
        let slot = &self.slots[self.active];
        let n = slot.fft_size;
        let half = n / 2;
        let mag_scale = slot.mag_scale;

        self.in_ring_l.read_window(n, &mut self.win_l[..n]);
        self.in_ring_r.read_window(n, &mut self.win_r[..n]);

        for i in 0..n {
            let w = slot.window[i];
            self.buf[i] = Complex64::new(self.win_l[i] * w, self.win_r[i] * w);
        }

        slot.fwd
            .process_with_scratch(&mut self.buf[..n], &mut self.scratch);

        // Unpack DC and Nyquist
        let l0 = Complex64::new(self.buf[0].re, 0.0);
        let r0 = Complex64::new(self.buf[0].im, 0.0);
        let m0 = (l0 + r0) * 0.5;
        let s0 = (l0 - r0) * 0.5;
        self.spec_m[0] = m0;
        self.spec_s[0] = s0;
        let mm0 = m0.norm() * mag_scale;
        let ms0 = s0.norm() * mag_scale;
        self.mag_m[0] = mm0;
        self.mag_s[0] = ms0;
        self.mag_in[0] = (mm0 * mm0 + ms0 * ms0).sqrt();

        let l_nyq = Complex64::new(self.buf[half].re, 0.0);
        let r_nyq = Complex64::new(self.buf[half].im, 0.0);
        let m_nyq = (l_nyq + r_nyq) * 0.5;
        let s_nyq = (l_nyq - r_nyq) * 0.5;
        self.spec_m[half] = m_nyq;
        self.spec_s[half] = s_nyq;
        let mm_nyq = m_nyq.norm() * mag_scale;
        let ms_nyq = s_nyq.norm() * mag_scale;
        self.mag_m[half] = mm_nyq;
        self.mag_s[half] = ms_nyq;
        self.mag_in[half] = (mm_nyq * mm_nyq + ms_nyq * ms_nyq).sqrt();

        // Unpack interior bins 1..half
        for k in 1..half {
            let a = self.buf[k];
            let b = self.buf[n - k].conj();
            let l_k = (a + b) * 0.5;
            let diff = (a - b) * 0.5;
            let r_k = Complex64::new(diff.im, -diff.re);
            let m_k = (l_k + r_k) * 0.5;
            let s_k = (l_k - r_k) * 0.5;
            self.spec_m[k] = m_k;
            self.spec_s[k] = s_k;
            let mm = m_k.norm() * mag_scale;
            let ms = s_k.norm() * mag_scale;
            self.mag_m[k] = mm;
            self.mag_s[k] = ms;
            self.mag_in[k] = (mm * mm + ms * ms).sqrt();
        }
    }

    /// Applies per-bin linear M/S gains, records post-processing spectrum magnitudes,
    /// runs the inverse packed FFT, and overlap-adds into the output ring.
    pub fn synthesize_frame(&mut self, gain_m: &[f64], gain_s: &[f64]) {
        let slot = &self.slots[self.active];
        let n = slot.fft_size;
        let half = n / 2;
        let mag_scale = slot.mag_scale;

        // DC
        let m0 = self.spec_m[0] * gain_m[0];
        let s0 = self.spec_s[0] * gain_s[0];
        let l0 = m0 + s0;
        let r0 = m0 - s0;
        self.mag_out[0] = (m0.norm_sqr() + s0.norm_sqr()).sqrt() * mag_scale;
        self.buf[0] = Complex64::new(l0.re, r0.re);

        // Nyquist
        let m_nyq = self.spec_m[half] * gain_m[half];
        let s_nyq = self.spec_s[half] * gain_s[half];
        let l_nyq = m_nyq + s_nyq;
        let r_nyq = m_nyq - s_nyq;
        self.mag_out[half] = (m_nyq.norm_sqr() + s_nyq.norm_sqr()).sqrt() * mag_scale;
        self.buf[half] = Complex64::new(l_nyq.re, r_nyq.re);

        // Interior bins 1..half
        for k in 1..half {
            let m_k = self.spec_m[k] * gain_m[k];
            let s_k = self.spec_s[k] * gain_s[k];
            let l_k = m_k + s_k;
            let r_k = m_k - s_k;
            self.mag_out[k] = (m_k.norm_sqr() + s_k.norm_sqr()).sqrt() * mag_scale;
            let i_r = Complex64::new(-r_k.im, r_k.re);
            self.buf[k] = l_k + i_r;
            self.buf[n - k] = l_k.conj() - i_r.conj();
        }

        slot.inv
            .process_with_scratch(&mut self.buf[..n], &mut self.scratch);

        let scale = 1.0 / n as f64;
        let mask = MAX_FFT_SIZE - 1;
        let base = self.out_read;
        for i in 0..n {
            let w = slot.window[i] * scale;
            let idx = (base + i) & mask;
            self.out_ring_l[idx] += self.buf[i].re * w;
            self.out_ring_r[idx] += self.buf[i].im * w;
        }
    }
}
