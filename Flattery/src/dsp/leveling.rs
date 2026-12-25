use crate::dsp::constants::MAX_BINS;
use pleasant_dsp::units::db_to_linear;

#[inline]
fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn pow_to_db(power: f64) -> f64 {
    10.0 * power.max(1e-18).log10()
}

/// Zero-allocation constant-Q perceptual spectral leveler with mono-safe M/S Space.
pub struct SpectralLeveler {
    grid_key: Option<(usize, u64)>,
    local_lo: Vec<usize>,
    local_hi: Vec<usize>,
    wide_lo: Vec<usize>,
    wide_hi: Vec<usize>,
    smooth_lo: Vec<usize>,
    smooth_hi: Vec<usize>,
    space_weight: Vec<f64>,
    log2_ratio_1k: Vec<f64>,
    prefix_tot: Vec<f64>,
    prefix_m: Vec<f64>,
    prefix_s: Vec<f64>,
    prefix_gm: Vec<f64>,
    prefix_gs: Vec<f64>,
    smoothed_m_db: Vec<f64>,
    smoothed_s_db: Vec<f64>,
    scratch_m_db: Vec<f64>,
    scratch_s_db: Vec<f64>,
    pub final_avg_db: Vec<f64>,
    pub gain_m_lin: Vec<f64>,
    pub gain_s_lin: Vec<f64>,
    slow_broadband_pow: f64,
    transient_env: f64,
    is_silent_state: bool,
}

impl Default for SpectralLeveler {
    fn default() -> Self {
        Self::new()
    }
}

impl SpectralLeveler {
    pub fn new() -> Self {
        Self {
            grid_key: None,
            local_lo: vec![1; MAX_BINS],
            local_hi: vec![1; MAX_BINS],
            wide_lo: vec![1; MAX_BINS],
            wide_hi: vec![1; MAX_BINS],
            smooth_lo: vec![1; MAX_BINS],
            smooth_hi: vec![1; MAX_BINS],
            space_weight: vec![0.0; MAX_BINS],
            log2_ratio_1k: vec![0.0; MAX_BINS],
            prefix_tot: vec![0.0; MAX_BINS + 1],
            prefix_m: vec![0.0; MAX_BINS + 1],
            prefix_s: vec![0.0; MAX_BINS + 1],
            prefix_gm: vec![0.0; MAX_BINS + 1],
            prefix_gs: vec![0.0; MAX_BINS + 1],
            smoothed_m_db: vec![0.0; MAX_BINS],
            smoothed_s_db: vec![0.0; MAX_BINS],
            scratch_m_db: vec![0.0; MAX_BINS],
            scratch_s_db: vec![0.0; MAX_BINS],
            final_avg_db: vec![0.0; MAX_BINS],
            gain_m_lin: vec![1.0; MAX_BINS],
            gain_s_lin: vec![1.0; MAX_BINS],
            slow_broadband_pow: 0.0,
            transient_env: 0.0,
            is_silent_state: true,
        }
    }

    pub fn reset(&mut self) {
        self.smoothed_m_db.fill(0.0);
        self.smoothed_s_db.fill(0.0);
        self.scratch_m_db.fill(0.0);
        self.scratch_s_db.fill(0.0);
        self.final_avg_db.fill(0.0);
        self.gain_m_lin.fill(1.0);
        self.gain_s_lin.fill(1.0);
        self.slow_broadband_pow = 0.0;
        self.transient_env = 0.0;
        self.is_silent_state = true;
    }

    /// Recomputes constant-Q bin ranges in-place (zero allocations).
    pub fn prepare_grid(&mut self, fft_size: usize, sample_rate: f64) {
        let key = (fft_size, sample_rate.to_bits());
        if self.grid_key == Some(key) {
            return;
        }
        self.grid_key = Some(key);

        let bin_count = (fft_size / 2 + 1).min(MAX_BINS);
        let max_bin = bin_count.saturating_sub(1).max(1);
        let bin_hz = sample_rate / fft_size.max(1) as f64;
        let sqrt2 = std::f64::consts::SQRT_2;
        let smooth_ratio = 2.0_f64.powf(1.0 / 12.0);
        let space_lo = 120.0_f64.log2();
        let space_hi = 260.0_f64.log2();

        self.local_lo[0] = 1;
        self.local_hi[0] = 1;
        self.wide_lo[0] = 1;
        self.wide_hi[0] = 1;
        self.smooth_lo[0] = 0;
        self.smooth_hi[0] = 0;
        self.space_weight[0] = 0.0;
        self.log2_ratio_1k[0] = (10.0_f64 / 1000.0).log2();

        for k in 1..bin_count {
            let freq = k as f64 * bin_hz;

            let (llo, lhi) = octave_range(k, freq, sqrt2, bin_hz, max_bin, 3);
            self.local_lo[k] = llo;
            self.local_hi[k] = lhi;

            let (wlo, whi) = octave_range(k, freq, 4.0, bin_hz, max_bin, 7);
            self.wide_lo[k] = wlo;
            self.wide_hi[k] = whi;

            let slo = ((freq / smooth_ratio) / bin_hz).floor() as usize;
            let shi = ((freq * smooth_ratio) / bin_hz).ceil() as usize;
            self.smooth_lo[k] = slo.clamp(1, k);
            self.smooth_hi[k] = shi.clamp(k, max_bin);

            self.space_weight[k] = smoothstep(space_lo, space_hi, freq.max(1.0).log2());
            self.log2_ratio_1k[k] = (freq.max(10.0) / 1000.0).log2();
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn process(
        &mut self,
        mag_in: &[f64],
        mag_m: &[f64],
        mag_s: &[f64],
        bin_count: usize,
        curve_offsets: &[f64],
        curve_all_zero: bool,
        overall_amount: f64,
        space: f64,
        speed: f64,
        tilt_db_per_oct: f64,
        frame_dt: f64,
    ) {
        let bin_count = bin_count
            .min(MAX_BINS)
            .min(mag_in.len())
            .min(mag_m.len())
            .min(mag_s.len())
            .min(curve_offsets.len());
        if bin_count < 2 {
            return;
        }

        let overall_amount = overall_amount.clamp(-1.0, 1.0);
        let space = space.clamp(0.0, 1.0);
        let speed = speed.clamp(0.0, 1.0);

        let unity_requested = overall_amount.abs() < 1e-6 && space < 1e-6 && curve_all_zero;
        if unity_requested && self.is_silent_state {
            self.gain_m_lin[..bin_count].fill(1.0);
            self.gain_s_lin[..bin_count].fill(1.0);
            self.final_avg_db[..bin_count].fill(0.0);
            return;
        }

        // Prefix sums over tilt-compensated power for bins 1..bin_count
        self.prefix_tot[0] = 0.0;
        self.prefix_tot[1] = 0.0;
        self.prefix_m[0] = 0.0;
        self.prefix_m[1] = 0.0;
        self.prefix_s[0] = 0.0;
        self.prefix_s[1] = 0.0;

        let mut total_pow = 0.0_f64;
        for k in 1..bin_count {
            let tilt_db = tilt_db_per_oct * self.log2_ratio_1k[k];
            let tilt_pow = 10.0_f64.powf(-tilt_db * 0.1);
            let raw_tot = mag_in[k] * mag_in[k];
            total_pow += raw_tot;
            let p_tot = raw_tot * tilt_pow;
            let p_m = mag_m[k] * mag_m[k] * tilt_pow;
            let p_s = mag_s[k] * mag_s[k] * tilt_pow;
            self.prefix_tot[k + 1] = self.prefix_tot[k] + p_tot;
            self.prefix_m[k + 1] = self.prefix_m[k] + p_m;
            self.prefix_s[k + 1] = self.prefix_s[k] + p_s;
        }

        // Fast broadband onset detection relaxes flattening on percussive transients
        let slow_c = (-frame_dt / 0.045).exp();
        self.slow_broadband_pow =
            slow_c * self.slow_broadband_pow + (1.0 - slow_c) * total_pow;
        let flux_db = pow_to_db((total_pow + 1e-18) / self.slow_broadband_pow.max(1e-18));
        let onset = smoothstep(3.0, 10.0, flux_db);
        let trans_rel = (-frame_dt / 0.025).exp();
        self.transient_env = if onset > self.transient_env {
            onset
        } else {
            self.transient_env * trans_rel + onset * (1.0 - trans_rel)
        };
        let transient_relax = 1.0 - 0.65 * self.transient_env;

        let attack_ms = 25.0 * (1.0_f64 / 25.0).powf(speed);
        let release_ms = 220.0 * (25.0_f64 / 220.0).powf(speed);
        let att_coeff = (-frame_dt / (attack_ms * 0.001).max(1e-6)).exp();
        let rel_coeff = (-frame_dt / (release_ms * 0.001).max(1e-6)).exp();

        // Keep DC untouched
        self.smoothed_m_db[0] = 0.0;
        self.smoothed_s_db[0] = 0.0;

        let mut max_abs_smoothed = 0.0_f64;

        for k in 1..bin_count {
            let (target_m_db, target_s_db) = if unity_requested {
                (0.0, 0.0)
            } else {
                let llo = self.local_lo[k];
                let lhi = self.local_hi[k];
                let wlo = self.wide_lo[k];
                let whi = self.wide_hi[k];
                let l_inv = 1.0 / (lhi - llo + 1) as f64;
                let w_inv = 1.0 / (whi - wlo + 1) as f64;

                let p_tot = self.prefix_tot[k + 1] - self.prefix_tot[k];
                let ref_tot = 0.75 * (self.prefix_tot[lhi + 1] - self.prefix_tot[llo]) * l_inv
                    + 0.25 * (self.prefix_tot[whi + 1] - self.prefix_tot[wlo]) * w_inv;
                let dev_db = pow_to_db((p_tot + 1e-18) / (ref_tot + 1e-18));

                let bin_db = pow_to_db(mag_in[k] * mag_in[k]);
                let abs_w = smoothstep(-78.0, -54.0, bin_db);
                let valley_w = smoothstep(-18.0, -3.0, dev_db);

                let c = (overall_amount + curve_offsets[k]).clamp(-1.0, 1.0);
                let base_db = if c < 0.0 {
                    let depth = -c * transient_relax;
                    let raw = if dev_db > 0.0 {
                        -(depth * dev_db * 0.85).min(18.0)
                    } else {
                        (depth * (-dev_db) * 0.35 * valley_w).min(6.0)
                    };
                    raw * abs_w
                } else if c > 0.0 {
                    let amp = c;
                    let raw = if dev_db > 0.0 {
                        12.0 * (amp * dev_db * 0.6 / 12.0).tanh()
                    } else {
                        -12.0 * (amp * (-dev_db) * 0.45 * valley_w / 12.0).tanh()
                    };
                    raw * abs_w
                } else {
                    0.0
                };

                let s_w = space * self.space_weight[k];
                let (mid_cut, side_lift) = if s_w > 1e-6 {
                    let p_m = self.prefix_m[k + 1] - self.prefix_m[k];
                    let ref_m = 0.75 * (self.prefix_m[lhi + 1] - self.prefix_m[llo]) * l_inv
                        + 0.25 * (self.prefix_m[whi + 1] - self.prefix_m[wlo]) * w_inv;
                    let dev_m_db = pow_to_db((p_m + 1e-18) / (ref_m + 1e-18));
                    let abs_m = smoothstep(-78.0, -54.0, pow_to_db(mag_m[k] * mag_m[k]));
                    let m_cut = -(s_w * dev_m_db.max(0.0) * 0.45).min(6.0) * abs_m;

                    let p_s = self.prefix_s[k + 1] - self.prefix_s[k];
                    let ref_s = 0.75 * (self.prefix_s[lhi + 1] - self.prefix_s[llo]) * l_inv
                        + 0.25 * (self.prefix_s[whi + 1] - self.prefix_s[wlo]) * w_inv;
                    let dev_s_db = pow_to_db((p_s + 1e-18) / (ref_s + 1e-18));
                    let abs_s = smoothstep(-78.0, -54.0, pow_to_db(mag_s[k] * mag_s[k]));
                    let side_ratio_db = pow_to_db((p_s + 1e-18) / (p_tot + 1e-18));
                    let side_presence = smoothstep(-40.0, -18.0, side_ratio_db);
                    let s_lift = s_w * 3.5 * abs_s * side_presence
                        - (s_w * dev_s_db.max(0.0) * 0.25).min(4.0) * abs_s;
                    (m_cut, s_lift)
                } else {
                    (0.0, 0.0)
                };

                (
                    (base_db + mid_cut).clamp(-18.0, 12.0),
                    (base_db + side_lift).clamp(-18.0, 12.0),
                )
            };

            let prev_m = self.smoothed_m_db[k];
            let coeff_m = if target_m_db.abs() > prev_m.abs() || target_m_db * prev_m < 0.0 {
                att_coeff
            } else {
                rel_coeff
            };
            let next_m = prev_m + (target_m_db - prev_m) * (1.0 - coeff_m);
            self.smoothed_m_db[k] = next_m;

            let prev_s = self.smoothed_s_db[k];
            let coeff_s = if target_s_db.abs() > prev_s.abs() || target_s_db * prev_s < 0.0 {
                att_coeff
            } else {
                rel_coeff
            };
            let next_s = prev_s + (target_s_db - prev_s) * (1.0 - coeff_s);
            self.smoothed_s_db[k] = next_s;

            max_abs_smoothed = max_abs_smoothed.max(next_m.abs()).max(next_s.abs());
        }

        if unity_requested && max_abs_smoothed < 1e-7 {
            self.reset();
            return;
        }
        self.is_silent_state = false;

        // 1-pass prefix-sum frequency smoothing in log-frequency (±1/12 octave)
        self.smooth_pass_from_smoothed(bin_count);

        self.gain_m_lin[0] = 1.0;
        self.gain_s_lin[0] = 1.0;
        self.final_avg_db[0] = 0.0;
        for k in 1..bin_count {
            let gm = self.scratch_m_db[k];
            let gs = self.scratch_s_db[k];
            self.final_avg_db[k] = 0.5 * (gm + gs);
            self.gain_m_lin[k] = db_to_linear(gm);
            self.gain_s_lin[k] = db_to_linear(gs);
        }
    }

    fn smooth_pass_from_smoothed(&mut self, bin_count: usize) {
        self.prefix_gm[0] = 0.0;
        self.prefix_gm[1] = 0.0;
        self.prefix_gs[0] = 0.0;
        self.prefix_gs[1] = 0.0;
        for k in 1..bin_count {
            self.prefix_gm[k + 1] = self.prefix_gm[k] + self.smoothed_m_db[k];
            self.prefix_gs[k + 1] = self.prefix_gs[k] + self.smoothed_s_db[k];
        }
        self.scratch_m_db[0] = 0.0;
        self.scratch_s_db[0] = 0.0;
        for k in 1..bin_count {
            let lo = self.smooth_lo[k];
            let hi = self.smooth_hi[k];
            let inv = 1.0 / (hi - lo + 1) as f64;
            self.scratch_m_db[k] = (self.prefix_gm[hi + 1] - self.prefix_gm[lo]) * inv;
            self.scratch_s_db[k] = (self.prefix_gs[hi + 1] - self.prefix_gs[lo]) * inv;
        }
    }
}

fn octave_range(
    k: usize,
    freq: f64,
    ratio: f64,
    bin_hz: f64,
    max_bin: usize,
    min_span: usize,
) -> (usize, usize) {
    let mut lo = ((freq / ratio) / bin_hz).floor() as usize;
    let mut hi = ((freq * ratio) / bin_hz).ceil() as usize;
    lo = lo.clamp(1, k.max(1));
    hi = hi.clamp(k.max(1), max_bin);
    if hi - lo + 1 < min_span {
        let half = min_span / 2;
        lo = k.saturating_sub(half).max(1);
        hi = (lo + min_span - 1).min(max_bin);
        if hi - lo + 1 < min_span {
            lo = hi.saturating_sub(min_span - 1).max(1);
        }
    }
    (lo, hi)
}
