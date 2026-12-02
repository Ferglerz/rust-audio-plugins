use crate::dsp::{
    biquad::{BandState, PeakingFilter},
    constants::{
        MAX_FILTERS, MIN_FILTER_NOTE_SPACING, NOTES_PER_OCTAVE, RATE_OF_CHANGE_THRESHOLD_DB,
    },
};
use pleasant_dsp::units::db_to_linear;

pub struct FilterBank {
    pub filters: Vec<PeakingFilter>,
    states: Vec<BandState>,
    pub q: f64,
    pub all_unity: bool,
    active_start: usize,
    active_end: usize,
}

impl Default for FilterBank {
    fn default() -> Self {
        Self::new()
    }
}

impl FilterBank {
    pub fn new() -> Self {
        Self {
            filters: Vec::with_capacity(MAX_FILTERS),
            states: Vec::with_capacity(MAX_FILTERS),
            q: 10.0,
            all_unity: true,
            active_start: 0,
            active_end: 0,
        }
    }

    pub fn reset(&mut self) {
        for f in &mut self.filters {
            f.reset();
        }
        self.states.fill(BandState::default());
        self.all_unity = true;
    }

    pub fn init_frequencies(&mut self, fft_size: usize, srate: f64) {
        self.filters.clear();
        let pos_bin_count = fft_size / 2;
        let bin_hz = srate / fft_size as f64;
        let min_ratio = 2.0_f64.powf(MIN_FILTER_NOTE_SPACING / NOTES_PER_OCTAVE);
        let mut last_kept_hz = 0.0;

        for i in 0..pos_bin_count {
            let bin_freq = (i as f64 + 0.5) * bin_hz;
            if last_kept_hz <= 0.0 || bin_freq >= last_kept_hz * min_ratio {
                self.filters.push(PeakingFilter::new(bin_freq));
                last_kept_hz = bin_freq;
                if self.filters.len() >= MAX_FILTERS {
                    break;
                }
            }
        }
        self.states.clear();
        self.states
            .resize_with(self.filters.len(), BandState::default);
        self.active_start = 0;
        self.active_end = self.filters.len();
        self.all_unity = true;
    }

    pub(super) fn set_filter_gains_ramped(
        &mut self,
        target_gains: &[f64],
        srate: f64,
        max_change_db: f64,
        ramp_samples: usize,
    ) {
        debug_assert_eq!(self.filters.len(), target_gains.len());
        let mut first_active = self.filters.len();
        let mut end_active = 0;
        let mut all_unity = true;

        let limit = max_change_db.max(0.0);
        for (i, (filter, &target)) in self.filters.iter_mut().zip(target_gains).enumerate() {
            let target = target.clamp(-limit, limit);
            let prev_db = filter.prev_gain_db;
            let delta_db = target - prev_db;
            let scaled_db = if target == 0.0 {
                0.0
            } else if delta_db.abs() > 0.001 {
                prev_db + delta_db * (1.0 - (-delta_db.abs() / RATE_OF_CHANGE_THRESHOLD_DB).exp())
            } else {
                prev_db
            }
            .clamp(-limit, limit);

            if scaled_db != prev_db {
                filter.gain_linear = db_to_linear(scaled_db);
                filter.prev_gain_db = scaled_db;
            }
            if filter.update_coeffs(srate, self.q) {
                self.states[i].set_target(filter.coeffs, ramp_samples);
            }
            if self.states[i].is_active() {
                first_active = first_active.min(i);
                end_active = i + 1;
                all_unity = false;
            }
        }

        self.active_start = first_active.min(end_active);
        self.active_end = end_active;
        self.all_unity = all_unity;
    }

    #[inline(always)]
    pub fn process_mono(&mut self, input: f64) -> f64 {
        if self.all_unity {
            return input;
        }
        let mut sum = 0.0;
        for state in &mut self.states[self.active_start..self.active_end] {
            sum += state.process_diff(input);
        }
        input + sum
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_the_curve_ramps_a_band_all_the_way_to_unity() {
        let mut bank = FilterBank::new();
        bank.init_frequencies(512, 48_000.0);

        let mut targets = vec![0.0; bank.filters.len()];
        targets[3] = 4.0;
        bank.set_filter_gains_ramped(&targets, 48_000.0, 4.0, 0);
        let start = bank.states[3].ramp.current();
        targets[3] = 0.0;
        bank.set_filter_gains_ramped(&targets, 48_000.0, 4.0, 32);
        assert!(!bank.all_unity);
        bank.process_mono(0.5);
        let first = bank.states[3].ramp.current();
        assert!((first.b[0] - (start.b[0] + (1.0 - start.b[0]) / 32.0)).abs() < 1e-12);
        for _ in 1..32 {
            bank.process_mono(0.5);
        }
        assert_eq!(bank.process_mono(0.5), 0.5);
        assert!(!bank.states[3].ramp.is_smoothing());
    }
}
