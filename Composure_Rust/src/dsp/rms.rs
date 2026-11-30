//! RMS detector ported from `09_audio_processing_chain.jsfx-inc`.

use super::constants::{MAX_DETECTOR_DB, MAX_DETECTOR_LINEAR, MIN_DETECTOR_LEVEL};
use super::core_math::linear_to_db;
use super::dsp_utils::flush_denormal;
use super::envelope::rms_params::{smooth_rms_coefficient, update_rms_coefficient};

fn normalization_decay_coefficient(srate: f64) -> f64 {
    // Preserve the original ~208 ms time constant at 48 kHz at every sample rate.
    0.9999_f64.powf(48000.0 / srate)
}

#[derive(Debug, Clone, Copy)]
struct AdaptiveState {
    maximum: f64,
    peak: f64,
}

impl Default for AdaptiveState {
    fn default() -> Self {
        Self {
            maximum: 0.5,
            peak: 0.0,
        }
    }
}

impl AdaptiveState {
    fn normalize(&mut self, level: f64, peak: f64, decay: f64, smoothing: f64) -> f64 {
        self.maximum = if level > self.maximum {
            level
        } else {
            self.maximum * decay
        };
        self.peak = self.peak * smoothing + peak * (1.0 - smoothing);
        level / (self.maximum + 1e-30) * self.peak
    }
}

fn approach(value: f64, target: bool, step: f64) -> f64 {
    if target {
        (value + step).min(1.0)
    } else {
        (value - step).max(0.0)
    }
}

#[derive(Debug, Clone)]
pub struct RmsDetector {
    smoothed_squared: f64,
    smoothing_coeff: f64,
    smoothing_one_minus: f64,
    target_coeff: f64,
    target_one_minus: f64,
    peak_adaptive: AdaptiveState,
    rms_adaptive: AdaptiveState,
    rms_mix: f64,
    adaptive_mix: f64,
    fade_step: f64,
    started: bool,
    normalization_decay_coeff: f64,
    norm_peak_fallback_coeff: f64,
    rms_size_ms: f64,
    srate: f64,
}

impl RmsDetector {
    pub fn new(srate: f64) -> Self {
        let (target_coeff, target_one_minus) = update_rms_coefficient(0.0, srate);
        Self {
            smoothed_squared: 0.0,
            smoothing_coeff: target_coeff,
            smoothing_one_minus: target_one_minus,
            target_coeff,
            target_one_minus,
            peak_adaptive: AdaptiveState::default(),
            rms_adaptive: AdaptiveState::default(),
            rms_mix: 0.0,
            adaptive_mix: 0.0,
            fade_step: 1.0 / (srate * 0.010).round().max(1.0),
            started: false,
            normalization_decay_coeff: normalization_decay_coefficient(srate),
            norm_peak_fallback_coeff: (-1.0 / (0.02 * srate)).exp(),
            rms_size_ms: 0.0,
            srate,
        }
    }

    pub fn set_sample_rate(&mut self, srate: f64) {
        self.srate = srate;
        self.fade_step = 1.0 / (srate * 0.010).round().max(1.0);
        self.normalization_decay_coeff = normalization_decay_coefficient(srate);
        self.norm_peak_fallback_coeff = (-1.0 / (0.02 * srate)).exp();
        self.update_rms_targets(self.rms_size_ms);
    }

    pub fn update_rms_targets(&mut self, rms_size_ms: f64) {
        self.rms_size_ms = rms_size_ms;
        // Keep the outgoing RMS window running until a fade to Peak completes.
        if rms_size_ms <= 0.0 {
            return;
        }
        let (target_coeff, target_one_minus) = update_rms_coefficient(rms_size_ms, self.srate);
        self.target_coeff = target_coeff;
        self.target_one_minus = target_one_minus;
        if self.smoothing_coeff == 0.0 || (self.started && self.rms_mix == 0.0) {
            self.smoothing_coeff = target_coeff;
            self.smoothing_one_minus = target_one_minus;
        }
    }

    pub fn smooth_coefficients(&mut self) {
        if self.coefficients_converged() {
            return;
        }
        let (coeff, one_minus) =
            smooth_rms_coefficient(self.smoothing_coeff, self.target_coeff, self.srate);
        self.smoothing_coeff = coeff;
        self.smoothing_one_minus = one_minus;
    }

    pub fn coefficients_converged(&self) -> bool {
        self.smoothing_coeff == self.target_coeff
    }

    pub fn detect_level(
        &mut self,
        detect_l: f64,
        detect_r: f64,
        rms_normalization: bool,
    ) -> (f64, f64) {
        let peak = detect_l.abs().max(detect_r.abs());
        let power = 0.5 * (detect_l * detect_l + detect_r * detect_r);
        let use_rms = self.rms_size_ms > 0.0;
        if self.started {
            if use_rms && self.rms_mix == 0.0 {
                self.smoothed_squared = power;
                self.rms_adaptive = self.peak_adaptive;
            }
            self.rms_mix = approach(self.rms_mix, use_rms, self.fade_step);
            self.adaptive_mix = approach(self.adaptive_mix, rms_normalization, self.fade_step);
        } else {
            self.rms_mix = f64::from(use_rms);
            self.adaptive_mix = f64::from(rms_normalization);
            self.started = true;
        }

        // Each side of the crossfade has its own live normalization history.
        let peak_normalized = self.peak_adaptive.normalize(
            peak,
            peak,
            self.normalization_decay_coeff,
            self.norm_peak_fallback_coeff,
        );
        let peak_out = peak + self.adaptive_mix * (peak_normalized - peak);
        let detector_level = if self.rms_mix == 0.0 {
            peak_out
        } else {
            self.smoothed_squared =
                self.smoothed_squared * self.smoothing_coeff + power * self.smoothing_one_minus;
            let rms = self.smoothed_squared.sqrt();
            let normalized = self.rms_adaptive.normalize(
                rms,
                peak,
                self.normalization_decay_coeff,
                self.smoothing_coeff,
            );
            let rms_out = rms + self.adaptive_mix * (normalized - rms);
            if self.rms_mix == 1.0 {
                rms_out
            } else {
                peak_out + self.rms_mix * (rms_out - peak_out)
            }
        };

        let detector_level = detector_level.min(MAX_DETECTOR_LINEAR);
        let detector_level_db = linear_to_db(detector_level.max(MIN_DETECTOR_LEVEL))
            .clamp(super::constants::MIN_DETECTOR_DB_FLOOR, MAX_DETECTOR_DB);

        (detector_level, detector_level_db)
    }

    pub fn reset(&mut self) {
        self.peak_adaptive = AdaptiveState::default();
        self.rms_adaptive = AdaptiveState::default();
        self.started = false;
        self.smoothed_squared = 0.0;
    }

    pub fn flush_line_state(&mut self) {
        for history in [&mut self.peak_adaptive, &mut self.rms_adaptive] {
            flush_denormal(&mut history.maximum);
            flush_denormal(&mut history.peak);
        }
        flush_denormal(&mut self.smoothed_squared);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peak_mode_tracks_amplitude() {
        let mut det = RmsDetector::new(48000.0);
        let (level, db) = det.detect_level(0.5, 0.5, false);
        assert!((level - 0.5).abs() < 1e-9);
        assert!(db > -10.0);
    }

    #[test]
    fn rms_window_smooths() {
        let mut det = RmsDetector::new(48000.0);
        det.update_rms_targets(0.5);
        det.smoothing_coeff = det.target_coeff;
        det.smoothing_one_minus = det.target_one_minus;
        for _ in 0..50000 {
            det.detect_level(1.0, 1.0, false);
        }
        assert!(det.smoothed_squared > 0.9);
    }

    #[test]
    fn close_rms_window_coefficients_slew_to_the_new_target() {
        let mut det = RmsDetector::new(192000.0);
        det.update_rms_targets(500.0);
        let old_coeff = det.smoothing_coeff;
        det.update_rms_targets(1000.0);
        assert!(!det.coefficients_converged());
        det.smooth_coefficients();
        assert!(old_coeff < det.smoothing_coeff && det.smoothing_coeff < det.target_coeff);
        for _ in 0..4096 {
            det.smooth_coefficients();
        }
        assert!(det.coefficients_converged());
        assert_eq!(det.smoothing_one_minus, det.target_one_minus);
    }

    #[test]
    fn flushing_tiny_rms_states_preserves_detector_history() {
        let mut det = RmsDetector::new(48000.0);
        det.update_rms_targets(100.0);
        for _ in 0..4800 {
            det.detect_level(0.9, 0.7, true);
        }
        let mut reference = det.clone();
        det.flush_line_state();
        assert_eq!(
            det.detect_level(0.0, 0.0, true),
            reference.detect_level(0.0, 0.0, true)
        );

        det.peak_adaptive.maximum = 1e-20;
        det.peak_adaptive.peak = 1e-20;
        det.smoothed_squared = 1e-20;
        det.flush_line_state();
        assert_eq!(det.peak_adaptive.maximum, 0.0);
        assert_eq!(det.peak_adaptive.peak, 0.0);
        assert_eq!(det.smoothed_squared, 0.0);
    }

    #[test]
    fn normalization_max_decay_matches_elapsed_time() {
        let expected = 0.5 * 0.9999_f64.powf(48000.0 * 0.1);
        for srate in [44100.0, 48000.0, 96000.0, 192000.0] {
            let mut det = RmsDetector::new(srate);
            for _ in 0..(srate * 0.1) as usize {
                det.detect_level(0.0, 0.0, true);
            }
            assert!(
                (det.peak_adaptive.maximum - expected).abs() < 1e-10,
                "srate={srate}, rms_max={}, expected={expected}",
                det.peak_adaptive.maximum
            );
        }
    }

    #[test]
    fn normalization_decay_updates_with_sample_rate() {
        let mut det = RmsDetector::new(48000.0);
        det.detect_level(1.0, 1.0, true);
        det.set_sample_rate(96000.0);
        for _ in 0..9600 {
            det.detect_level(0.0, 0.0, true);
        }
        let expected = 0.9999_f64.powf(4800.0);
        assert!((det.peak_adaptive.maximum - expected).abs() < 1e-10);
    }

    #[test]
    fn normalized_detector_matches_elapsed_time() {
        for rms_ms in [0.0, 10.0, 100.0] {
            let mut reference: Option<f64> = None;
            for srate in [44100.0, 48000.0, 96000.0, 192000.0] {
                let mut det = RmsDetector::new(srate);
                det.update_rms_targets(rms_ms);
                let mut level = 0.0;
                for _ in 0..(srate * 0.1) as usize {
                    level = det.detect_level(0.05, 0.05, true).0;
                }
                if let Some(expected) = reference {
                    assert!(
                        (level - expected).abs() < 1e-10,
                        "rms_ms={rms_ms}, srate={srate}, level={level}, expected={expected}"
                    );
                } else {
                    reference = Some(level);
                }
            }
        }
    }
}
