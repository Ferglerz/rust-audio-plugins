//! Clean-room STFT spectral bloom processor.
//!
//! Isolates shared spectral energy by multiplying main and external magnitude
//! spectra, accumulates the result into a decaying per-bin memory buffer, and
//! resynthesizes with independent randomized L/R phases for a hovering cloud tail.
use crate::effects::{Pair, Params, BANDS};
use crate::input::InputDesign;
use rustfft::{num_complex::Complex32, Fft, FftPlanner};
use std::f32::consts::TAU;
use std::sync::Arc;

pub(super) const BLOOM_FFT: usize = 2048;
pub(super) const BLOOM_HOP: usize = 512;
const BLOOM_BINS: usize = BLOOM_FFT / 2 + 1;
const OLA_NORM: f32 = 1.0 / (BLOOM_FFT as f32 * 1.5);
const MAG_SCALE: f32 = 4.0 / BLOOM_FFT as f32;
const SHARED_GAIN: f32 = 6.0;
const MEM_CEIL: f32 = 2.0;
const SEED_L: u32 = 0x6D2B_79F5;
const SEED_R: u32 = 0x9E37_79B9;

#[inline]
fn next_phase(state: &mut u32) -> f32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    (x as f32) * (TAU / (u32::MAX as f32))
}

pub(super) struct SpectralBloom {
    fft_fwd: Arc<dyn Fft<f32>>,
    fft_inv: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    main_ring: [Vec<f32>; 2],
    ext_ring: [Vec<f32>; 2],
    out_ring: [Vec<f32>; 2],
    mem: [Vec<f32>; 2],
    smoothed: Vec<f32>,
    fft_main: Vec<Complex32>,
    fft_ext: Vec<Complex32>,
    fft_out: Vec<Complex32>,
    scratch: Vec<Complex32>,
    rng: [u32; 2],
    in_pos: usize,
    out_pos: usize,
    hop_pos: usize,
    pub(super) display_bands: [f32; BANDS],
    band_ranges: [(usize, usize); BANDS],
}

impl SpectralBloom {
    pub(super) fn new(sr: f32) -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft_fwd = planner.plan_fft_forward(BLOOM_FFT);
        let fft_inv = planner.plan_fft_inverse(BLOOM_FFT);
        let scratch_len = fft_fwd
            .get_inplace_scratch_len()
            .max(fft_inv.get_inplace_scratch_len());

        let window: Vec<f32> = (0..BLOOM_FFT)
            .map(|n| 0.5 * (1.0 - (TAU * n as f32 / BLOOM_FFT as f32).cos()))
            .collect();

        let lo = 80.0f32;
        let hi = 12000.0f32.min(sr * 0.45).max(lo * 1.1);
        let ratio = hi / lo;
        let bin_hz = sr / BLOOM_FFT as f32;
        let band_ranges = std::array::from_fn(|b| {
            let t0 = b as f32 / BANDS as f32;
            let t1 = (b + 1) as f32 / BANDS as f32;
            let b0 = ((lo * ratio.powf(t0)) / bin_hz).floor() as usize;
            let b1 = ((lo * ratio.powf(t1)) / bin_hz).ceil() as usize;
            let start = b0.clamp(1, BLOOM_BINS - 2);
            let end = b1.max(start + 1).clamp(start + 1, BLOOM_BINS - 1);
            (start, end)
        });

        Self {
            fft_fwd,
            fft_inv,
            window,
            main_ring: [vec![0.0; BLOOM_FFT], vec![0.0; BLOOM_FFT]],
            ext_ring: [vec![0.0; BLOOM_FFT], vec![0.0; BLOOM_FFT]],
            out_ring: [vec![0.0; BLOOM_FFT], vec![0.0; BLOOM_FFT]],
            mem: [vec![0.0; BLOOM_BINS], vec![0.0; BLOOM_BINS]],
            smoothed: vec![0.0; BLOOM_BINS],
            fft_main: vec![Complex32::default(); BLOOM_FFT],
            fft_ext: vec![Complex32::default(); BLOOM_FFT],
            fft_out: vec![Complex32::default(); BLOOM_FFT],
            scratch: vec![Complex32::default(); scratch_len],
            rng: [SEED_L, SEED_R],
            in_pos: 0,
            out_pos: 0,
            hop_pos: 0,
            display_bands: [0.0; BANDS],
            band_ranges,
        }
    }

    pub(super) fn reset(&mut self) {
        for ch in 0..2 {
            self.main_ring[ch].fill(0.0);
            self.ext_ring[ch].fill(0.0);
            self.out_ring[ch].fill(0.0);
            self.mem[ch].fill(0.0);
        }
        self.smoothed.fill(0.0);
        self.fft_main.fill(Complex32::default());
        self.fft_ext.fill(Complex32::default());
        self.fft_out.fill(Complex32::default());
        self.rng = [SEED_L, SEED_R];
        self.in_pos = 0;
        self.out_pos = 0;
        self.hop_pos = 0;
        self.display_bands = [0.0; BANDS];
    }

    #[inline]
    pub(super) fn tick(
        &mut self,
        x: Pair,
        main_in: Pair,
        aux_in: Pair,
        p: Params,
        input: &InputDesign,
    ) -> Pair {
        let ext = if input.spectral_source == 0 {
            aux_in
        } else {
            main_in
        };

        let in_pos = self.in_pos;
        let out_pos = self.out_pos;
        let mut bloom = [0.0; 2];

        let mut clean_x = [0.0; 2];
        for ch in 0..2 {
            let mx = if x[ch].is_finite() { x[ch] } else { 0.0 };
            let ex = if ext[ch].is_finite() { ext[ch] } else { 0.0 };
            clean_x[ch] = mx;
            self.main_ring[ch][in_pos] = mx;
            self.ext_ring[ch][in_pos] = ex;
            let b = self.out_ring[ch][out_pos];
            bloom[ch] = if b.is_finite() { b } else { 0.0 };
            self.out_ring[ch][out_pos] = 0.0;
        }

        self.in_pos = (in_pos + 1) & (BLOOM_FFT - 1);
        self.out_pos = (out_pos + 1) & (BLOOM_FFT - 1);
        self.hop_pos += 1;

        if self.hop_pos >= BLOOM_HOP {
            self.hop_pos = 0;
            self.process_frame(p);
        }

        let amount = p[0];
        std::array::from_fn(|ch| {
            let v = clean_x[ch] + amount * (bloom[ch] - clean_x[ch]);
            if v.is_finite() {
                v.clamp(-6.0, 6.0)
            } else {
                0.0
            }
        })
    }

    fn process_frame(&mut self, p: Params) {
        let tilt = p[1];
        let atk_hop = 1.0 - (1.0 - p[2].clamp(0.0, 0.9999)).powf(BLOOM_HOP as f32 * 0.5);
        let decay_hop = (1.0 - p[3].clamp(0.0, 0.9999)).powf(BLOOM_HOP as f32 * 0.2);
        let smooth = p[4].clamp(0.0, 1.0);
        let in_pos = self.in_pos;
        let out_pos = self.out_pos;
        let inv_last_bin = 1.0 / (BLOOM_BINS - 1) as f32;

        for ch in 0..2 {
            for i in 0..BLOOM_FFT {
                let idx = (in_pos + i) % BLOOM_FFT;
                let w = self.window[i];
                self.fft_main[i] = Complex32::new(self.main_ring[ch][idx] * w, 0.0);
                self.fft_ext[i] = Complex32::new(self.ext_ring[ch][idx] * w, 0.0);
            }

            self.fft_fwd
                .process_with_scratch(&mut self.fft_main, &mut self.scratch);
            self.fft_fwd
                .process_with_scratch(&mut self.fft_ext, &mut self.scratch);

            let mem = &mut self.mem[ch];
            mem[0] = 0.0;
            mem[BLOOM_BINS - 1] = 0.0;
            for k in 1..BLOOM_BINS - 1 {
                let m_main = self.fft_main[k].norm() * MAG_SCALE;
                let m_ext = self.fft_ext[k].norm() * MAG_SCALE;
                let pos = 2.0 * (k as f32 * inv_last_bin) - 1.0;
                let weight = (1.0 + tilt * pos * 0.7).clamp(0.1, 2.0);
                let raw_shared = m_main * m_ext * SHARED_GAIN * weight;
                let shared = if raw_shared.is_finite() {
                    raw_shared.clamp(0.0, MEM_CEIL)
                } else {
                    0.0
                };

                let decayed = mem[k] * decay_hop;
                let raw_next = decayed + (shared - decayed * 0.35).max(0.0) * atk_hop;
                let next = if raw_next.is_finite() {
                    raw_next.clamp(0.0, MEM_CEIL)
                } else {
                    0.0
                };
                mem[k] = if next < 1e-6 { 0.0 } else { next };
            }

            self.smoothed[0] = 0.0;
            self.smoothed[BLOOM_BINS - 1] = 0.0;
            if smooth > 0.0 {
                for k in 1..BLOOM_BINS - 1 {
                    let avg = 0.5 * (mem[k - 1] + mem[k + 1]);
                    self.smoothed[k] = mem[k] + smooth * (avg - mem[k]);
                }
            } else {
                self.smoothed.copy_from_slice(mem);
            }

            self.fft_out[0] = Complex32::default();
            self.fft_out[BLOOM_BINS - 1] = Complex32::default();
            let rng = &mut self.rng[ch];
            for k in 1..BLOOM_BINS - 1 {
                let mag = self.smoothed[k];
                if mag <= 1e-6 {
                    self.fft_out[k] = Complex32::default();
                    self.fft_out[BLOOM_FFT - k] = Complex32::default();
                } else {
                    let phase = next_phase(rng);
                    let bin = Complex32::from_polar(mag * (BLOOM_FFT as f32), phase);
                    self.fft_out[k] = bin;
                    self.fft_out[BLOOM_FFT - k] = bin.conj();
                }
            }

            self.fft_inv
                .process_with_scratch(&mut self.fft_out, &mut self.scratch);

            for i in 0..BLOOM_FFT {
                let idx = (out_pos + i) % BLOOM_FFT;
                self.out_ring[ch][idx] += self.fft_out[i].re * self.window[i] * OLA_NORM;
            }
        }

        for b in 0..BANDS {
            let (start, end) = self.band_ranges[b];
            let mut sum = 0.0;
            for k in start..end {
                sum += 0.5 * (self.mem[0][k] + self.mem[1][k]);
            }
            let avg = sum / (end - start).max(1) as f32;
            self.display_bands[b] = (avg * 1.5).clamp(0.0, 1.0);
        }
    }
}
