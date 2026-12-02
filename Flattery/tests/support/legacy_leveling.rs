// Reference implementation of the signed-contrast algorithm before median optimization.
use flattery::dsp::constants::MAX_DISPLAY_BINS;
use pleasant_dsp::units::{db_to_linear, linear_to_db};

const MAX_NEIGHBOR_RADIUS: usize = 12;

pub struct LevelingProcessor {
    median_buf: Vec<f64>,
    magnitude_db_l: Vec<f64>,
    magnitude_db_r: Vec<f64>,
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
            // The public process method permits magnitude slices longer than the
            // processed range. Preserve its upper-edge neighbors as well.
            magnitude_db_l: vec![0.0; MAX_DISPLAY_BINS + MAX_NEIGHBOR_RADIUS],
            magnitude_db_r: vec![0.0; MAX_DISPLAY_BINS + MAX_NEIGHBOR_RADIUS],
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
        median_buf.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        // Each radius supplies an even number of neighbors in dB.
        0.5 * (median_buf[len / 2 - 1] + median_buf[len / 2])
    }

    fn collect_neighbor_median_target(
        median_buf: &mut Vec<f64>,
        magnitude_db: &[f64],
        bin: usize,
        radius: usize,
    ) -> f64 {
        let n = magnitude_db.len();
        let r = radius.clamp(1, MAX_NEIGHBOR_RADIUS);
        median_buf.clear();

        for d in -(r as isize)..=(r as isize) {
            if d != 0 {
                let idx = (bin as isize + d).clamp(0, n as isize - 1) as usize;
                median_buf.push(magnitude_db[idx]);
            }
        }
        let med_db = Self::median(median_buf);
        db_to_linear(med_db)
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
        let pos_bin_count = pos_bin_count.min(MAX_DISPLAY_BINS);
        let needed_l = mag_l.len().min(pos_bin_count + MAX_NEIGHBOR_RADIUS);
        let needed_r = mag_r.len().min(pos_bin_count + MAX_NEIGHBOR_RADIUS);
        for (db, &mag) in self.magnitude_db_l[..needed_l].iter_mut().zip(mag_l) {
            *db = linear_to_db(mag);
        }
        for (db, &mag) in self.magnitude_db_r[..needed_r].iter_mut().zip(mag_r) {
            *db = linear_to_db(mag);
        }
        let magnitude_db_l = &self.magnitude_db_l[..needed_l];
        let magnitude_db_r = &self.magnitude_db_r[..needed_r];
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

            let target_l = Self::collect_neighbor_median_target(
                &mut self.median_buf,
                magnitude_db_l,
                k,
                radii[k],
            );
            let target_r = Self::collect_neighbor_median_target(
                &mut self.median_buf,
                magnitude_db_r,
                k,
                radii[k],
            );

            let mut delta_l = if active_l {
                linear_to_db(target_l / (ml + 1e-9))
            } else {
                0.0
            };
            let mut delta_r = if active_r {
                linear_to_db(target_r / (mr + 1e-9))
            } else {
                0.0
            };

            // Linked delta
            let target_link = 0.5 * (target_l + target_r);
            let mut delta_link = if active_avg {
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
