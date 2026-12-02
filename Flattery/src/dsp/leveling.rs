use crate::dsp::constants::MAX_DISPLAY_BINS;
use pleasant_dsp::units::linear_to_db;

const MAX_NEIGHBOR_RADIUS: usize = 12;

pub struct LevelingProcessor {
    median_buf: Vec<f64>,
    pub smoothed_gain_db_l: Vec<f64>,
    pub smoothed_gain_db_r: Vec<f64>,
}

impl Default for LevelingProcessor {
    fn default() -> Self {
        Self::new()
    }
}

impl LevelingProcessor {
    pub fn new() -> Self {
        Self {
            median_buf: Vec::with_capacity(32),
            smoothed_gain_db_l: vec![0.0; MAX_DISPLAY_BINS],
            smoothed_gain_db_r: vec![0.0; MAX_DISPLAY_BINS],
        }
    }

    pub fn reset(&mut self) {
        self.smoothed_gain_db_l.fill(0.0);
        self.smoothed_gain_db_r.fill(0.0);
    }

    fn median(median_buf: &mut [f64]) -> f64 {
        let len = median_buf.len();
        if len == 0 {
            return 0.0;
        }
        // A midpoint in decibels is the geometric mean in amplitude.
        let (lower, upper, _) = median_buf.select_nth_unstable_by(len / 2, f64::total_cmp);
        let low = lower.iter().copied().fold(1e-9, f64::max);
        (low * upper.max(1e-9)).sqrt()
    }

    fn collect_neighbor_median_target(
        median_buf: &mut Vec<f64>,
        magnitude: &[f64],
        bin: usize,
        radius: usize,
    ) -> f64 {
        let n = magnitude.len();
        let r = radius.clamp(1, MAX_NEIGHBOR_RADIUS);
        median_buf.clear();

        for d in -(r as isize)..=(r as isize) {
            if d != 0 {
                let idx = (bin as isize + d).clamp(0, n as isize - 1) as usize;
                median_buf.push(magnitude[idx]);
            }
        }
        Self::median(median_buf)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn process(
        &mut self,
        mag_l: &[f64],
        mag_r: &[f64],
        pos_bin_count: usize,
        radii: &[usize],
        contrast_ratios: &[f64],
        overall_ratio: f64,
        stereo_link_pct: f64,
        max_change_db: f64,
        min_operate_lin: f64,
        max_operate_lin: f64,
        attack_ms: f64,
        release_ms: f64,
        frame_dt: f64,
    ) {
        let pos_bin_count = pos_bin_count
            .min(MAX_DISPLAY_BINS)
            .min(mag_l.len())
            .min(mag_r.len())
            .min(radii.len())
            .min(contrast_ratios.len());
        let max_change_db = max_change_db.max(0.0);
        let link_factor = (stereo_link_pct * 0.01).clamp(0.0, 1.0);
        let att_coeff = (-frame_dt / (attack_ms * 0.001).max(1e-6)).exp();
        let rel_coeff = (-frame_dt / (release_ms * 0.001).max(1e-6)).exp();

        for k in 0..pos_bin_count {
            let ml = mag_l[k];
            let mr = mag_r[k];
            let m_avg = 0.5 * (ml + mr);

            let active_l = ml >= min_operate_lin && ml <= max_operate_lin;
            let active_r = mr >= min_operate_lin && mr <= max_operate_lin;
            let active_avg = m_avg >= min_operate_lin && m_avg <= max_operate_lin;

            let linked = active_avg && link_factor > 0.0;
            let mut target = |mag: &[f64], active: bool| {
                if linked || (active && link_factor < 1.0) {
                    Self::collect_neighbor_median_target(&mut self.median_buf, mag, k, radii[k])
                } else {
                    0.0
                }
            };
            let target_l = target(mag_l, active_l);
            let target_r = target(mag_r, active_r);

            let mut delta_l = if active_l && link_factor < 1.0 {
                linear_to_db(target_l / (ml + 1e-9))
            } else {
                0.0
            };
            let mut delta_r = if active_r && link_factor < 1.0 {
                linear_to_db(target_r / (mr + 1e-9))
            } else {
                0.0
            };

            // Linked delta
            let target_link = 0.5 * (target_l + target_r);
            let mut delta_link = if linked {
                linear_to_db(target_link / (m_avg + 1e-9))
            } else {
                0.0
            };

            // 0.5 dB deadzone threshold
            if delta_l.abs() < 0.5 {
                delta_l = 0.0;
            }
            if delta_r.abs() < 0.5 {
                delta_r = 0.0;
            }
            if delta_link.abs() < 0.5 {
                delta_link = 0.0;
            }

            // Stereo link blend
            let eff_delta_l = delta_l * (1.0 - link_factor) + delta_link * link_factor;
            let eff_delta_r = delta_r * (1.0 - link_factor) + delta_link * link_factor;

            // delta points toward the neighbors. A ratio of one leaves the bin alone,
            // one half closes half the gap, and two doubles it.
            let scale = 1.0 - overall_ratio * contrast_ratios[k];
            let target_gain_l = (eff_delta_l * scale).clamp(-max_change_db, max_change_db);
            let target_gain_r = (eff_delta_r * scale).clamp(-max_change_db, max_change_db);

            // Smooth gains
            let c_l = if target_gain_l.abs() > self.smoothed_gain_db_l[k].abs()
                || target_gain_l * self.smoothed_gain_db_l[k] < 0.0
            {
                att_coeff
            } else {
                rel_coeff
            };
            let c_r = if target_gain_r.abs() > self.smoothed_gain_db_r[k].abs()
                || target_gain_r * self.smoothed_gain_db_r[k] < 0.0
            {
                att_coeff
            } else {
                rel_coeff
            };

            self.smoothed_gain_db_l[k] +=
                (target_gain_l - self.smoothed_gain_db_l[k]) * (1.0 - c_l);
            self.smoothed_gain_db_r[k] +=
                (target_gain_r - self.smoothed_gain_db_r[k]) * (1.0 - c_r);
        }
    }
}
