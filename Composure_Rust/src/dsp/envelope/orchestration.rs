//! Envelope orchestration ported from `Envelope/04_envelope_orchestration.jsfx-inc`.

use super::super::constants::EPS;
use super::super::dsp_utils::flush_denormal;
use super::attack::{
    calculate_curve_shaped_attack_coeff, update_attack_coefficients, AttackCoeffs,
};
use super::hold::HoldState;
use super::release::ReleaseCoeffs;
use super::utils::{apply_envelope_smoothing, apply_linear_envelope_smoothing};

fn smooth_envelope_pair(
    coef: f64,
    current: &mut f64,
    current_before: &mut f64,
    target: f64,
    target_before: f64,
) {
    *current = apply_envelope_smoothing(coef, *current, target);
    *current_before = apply_envelope_smoothing(coef, *current_before, target_before);
}

#[cfg(test)]
mod input_rate_tests {
    use super::*;

    #[test]
    fn attack_tracks_small_same_direction_changes() {
        let params = EnvelopeParams {
            attack_curve: 0.5,
            ..EnvelopeParams::default()
        };
        for sign in [-1.0, 1.0] {
            let mut engine = EnvelopeEngine::new();
            engine.sync_coefficients(&params, 48_000.0);
            engine.global_smoothed_gain_db = sign * 6.0;
            engine.global_smoothed_gain_db_before_strength = sign * 12.0;
            for _ in 0..32 {
                let target = sign * 6.05;
                let previous = engine.global_smoothed_gain_db;
                let previous_before_strength = engine.global_smoothed_gain_db_before_strength;
                let coefficient = engine.attack_coeff_for_sample(target);
                let actual = engine.process_envelope_following(target, -20.0, 0.5, 0.0);
                assert_eq!(
                    actual,
                    apply_envelope_smoothing(coefficient, previous, target)
                );
                assert_eq!(
                    engine.global_smoothed_gain_db_before_strength,
                    apply_envelope_smoothing(coefficient, previous_before_strength, target * 2.0)
                );
            }
        }
    }

    #[test]
    fn disabling_activity_metering_preserves_envelope_samples() {
        for dependence in [25.0, 100.0] {
            let params = EnvelopeParams {
                input_dependence: dependence,
                gr_dependence: 25.0,
                input_rate_amount: 1.0,
                ..EnvelopeParams::default()
            };
            let mut metered = EnvelopeEngine::new();
            let mut unmetered = EnvelopeEngine::new();
            unmetered.set_activity_metering(false);
            for engine in [&mut metered, &mut unmetered] {
                engine.sync_coefficients(&params, 48_000.0);
                engine.global_smoothed_gain_db = -3.0;
                engine.global_smoothed_gain_db_before_strength = -3.0;
                engine.prev_detector_db = 0.0;
            }
            let expected = metered.process_envelope_following(0.0, -10.0, 1.0, 0.0);
            let actual = unmetered.process_envelope_following(0.0, -10.0, 1.0, 0.0);
            assert_eq!(actual, expected);
            assert_eq!(
                unmetered.global_smoothed_gain_db_before_strength,
                metered.global_smoothed_gain_db_before_strength
            );
            assert_ne!(metered.input_rate_activity, 0.0);
            assert_ne!(metered.input_dependence_activity, 0.0);
            assert_ne!(metered.gr_dependence_activity, 0.0);
            assert!(metered.release_stage_activity > 0.0);
            assert_eq!(unmetered.input_rate_activity, 0.0);
            assert_eq!(unmetered.input_dependence_activity, 0.0);
            assert_eq!(unmetered.gr_dependence_activity, 0.0);
            assert_eq!(unmetered.attack_stage_activity, 0.0);
            assert_eq!(unmetered.hold_stage_activity, 0.0);
            assert_eq!(unmetered.release_stage_activity, 0.0);
        }
    }

    #[test]
    fn input_rate_activity_only_reports_applied_release_modulation() {
        let mut engine = EnvelopeEngine::new();
        let params = EnvelopeParams {
            input_rate_amount: 1.0,
            ..EnvelopeParams::default()
        };
        engine.sync_coefficients(&params, 48000.0);
        engine.global_smoothed_gain_db = -6.0;
        engine.global_smoothed_gain_db_before_strength = -6.0;
        engine.prev_detector_db = -19.9;
        engine.process_envelope_following(0.0, -20.0, 1.0, 0.0);
        assert!(engine.input_rate_activity > 0.0);
        engine.process_envelope_following(-12.0, -20.1, 1.0, 0.0);
        assert_eq!(engine.input_rate_activity, 0.0);
        engine.reset();
        assert_eq!(engine.input_rate_activity, 0.0);
    }
    #[test]
    fn source_rings_report_speed_changes_only_during_release() {
        for (input, gr) in [(100.0, 0.0), (0.0, 100.0), (50.0, 50.0)] {
            let mut engine = EnvelopeEngine::new();
            let params = EnvelopeParams {
                input_dependence: input,
                gr_dependence: gr,
                ..EnvelopeParams::default()
            };
            engine.sync_coefficients(&params, 48000.0);
            engine.global_smoothed_gain_db = -3.0;
            engine.global_smoothed_gain_db_before_strength = -3.0;
            engine.process_envelope_following(0.0, -10.0, 1.0, 0.0);
            assert_eq!(engine.input_dependence_activity != 0.0, input != 0.0);
            assert_eq!(engine.gr_dependence_activity != 0.0, gr != 0.0);
            assert!(engine.global_smoothed_gain_db > -3.0);
            engine.process_envelope_following(-12.0, -10.0, 1.0, 0.0);
            assert_eq!(engine.input_dependence_activity, 0.0);
            assert_eq!(engine.gr_dependence_activity, 0.0);
        }
    }

    #[test]
    fn detector_rate_speed_influence_is_consistent_across_sample_rates() {
        let mut values = Vec::new();
        for srate in [44100.0, 48000.0, 96000.0, 192000.0] {
            let mut engine = EnvelopeEngine::new();
            engine.sync_coefficients(
                &EnvelopeParams {
                    input_rate_amount: 1.0,
                    ..EnvelopeParams::default()
                },
                srate,
            );
            engine.global_smoothed_gain_db = -6.0;
            engine.global_smoothed_gain_db_before_strength = -6.0;
            engine.prev_detector_db = -20.0 + 0.01 * 48000.0 / srate;
            engine.process_envelope_following(0.0, -20.0, 1.0, 0.0);
            values.push(engine.input_rate_activity);
        }
        for value in &values {
            // Finite per-sample coefficients introduce a small discretization error.
            assert!(
                ((*value - values[1]).exp2() - 1.0).abs() < 0.001,
                "speed octaves: {values:?}"
            );
        }
    }

    #[test]
    fn stage_activity_tracks_attack_hold_release_and_idle_transitions() {
        let mut engine = EnvelopeEngine::new();
        let params = EnvelopeParams {
            attack: 2000.0,
            hold_ms: 4.0,
            release_ms: 200.0,
            ..EnvelopeParams::default()
        };
        engine.sync_coefficients(&params, 1000.0);

        // Idle before any gain reduction.
        engine.process_envelope_following(0.0, -20.0, 1.0, 4.0);
        assert_eq!(engine.attack_stage_activity, 0.0);
        assert_eq!(engine.hold_stage_activity, 0.0);
        assert_eq!(engine.release_stage_activity, 0.0);

        // Attack stage: target jumps to -6 dB.
        engine.process_envelope_following(-6.0, -10.0, 1.0, 4.0);
        assert!(engine.attack_stage_activity > 0.9);
        assert_eq!(engine.hold_stage_activity, 0.0);
        assert_eq!(engine.release_stage_activity, 0.0);

        // Settle at peak GR so attack completes.
        for _ in 0..80 {
            engine.process_envelope_following(-6.0, -10.0, 1.0, 4.0);
        }
        assert_eq!(engine.attack_stage_activity, 0.0);
        assert_eq!(engine.hold_stage_activity, 0.0);
        assert_eq!(engine.release_stage_activity, 0.0);

        // Input drops to 0 dB target: hold timer runs for 4 samples.
        for _ in 0..4 {
            engine.process_envelope_following(0.0, -40.0, 1.0, 4.0);
            assert_eq!(engine.attack_stage_activity, 0.0);
            assert!(engine.hold_stage_activity > 0.9);
            assert_eq!(engine.release_stage_activity, 0.0);
        }

        // Next sample exits hold into release.
        engine.process_envelope_following(0.0, -40.0, 1.0, 4.0);
        assert_eq!(engine.attack_stage_activity, 0.0);
        assert_eq!(engine.hold_stage_activity, 0.0);
        assert!(engine.release_stage_activity > 0.9);

        // Release settles back to idle.
        for _ in 0..400 {
            engine.process_envelope_following(0.0, -40.0, 1.0, 4.0);
        }
        assert_eq!(engine.attack_stage_activity, 0.0);
        assert_eq!(engine.hold_stage_activity, 0.0);
        assert_eq!(engine.release_stage_activity, 0.0);

        // Reset clears all stage activities.
        engine.process_envelope_following(-6.0, -10.0, 1.0, 4.0);
        assert!(engine.attack_stage_activity > 0.0);
        engine.reset();
        assert_eq!(engine.attack_stage_activity, 0.0);
        assert_eq!(engine.hold_stage_activity, 0.0);
        assert_eq!(engine.release_stage_activity, 0.0);
    }
}

use super::EnvelopeParams;

const MIN_SPEED_RATIO: f64 = 0.03125;
const MAX_SPEED_RATIO: f64 = 8.0;
const STAGE_ACTIVE_EPS_DB: f64 = 0.01;
const STAGE_ACTIVE_FULL_DB: f64 = 0.25;

#[derive(Debug, Clone, Copy)]
struct ReleaseRuntimeCache {
    exponential_mix: f64,
}

impl ReleaseRuntimeCache {
    fn from_params(p: &EnvelopeParams) -> Self {
        let t = ((p.input_dependence + p.gr_dependence - 25.0) / 50.0).clamp(0.0, 1.0);
        Self {
            exponential_mix: t * t * (3.0 - 2.0 * t),
        }
    }
}

pub struct EnvelopeEngine {
    pub global_smoothed_gain_db: f64,
    pub global_smoothed_gain_db_before_strength: f64,
    pub prev_detector_db: f64,
    /// Signed live rate modulation: positive speeds release up, negative slows it.
    detector_rate_scale: f64,
    activity_metering: bool,
    pub input_rate_activity: f64,
    pub input_dependence_activity: f64,
    pub gr_dependence_activity: f64,
    pub release_speed_activity: f64,
    pub attack_stage_activity: f64,
    pub hold_stage_activity: f64,
    pub release_stage_activity: f64,
    attack: AttackCoeffs,
    hold: HoldState,
    release: ReleaseCoeffs,
    params: EnvelopeParams,
    current_detector_level_db: f64,
    release_cache: ReleaseRuntimeCache,
    target_attack: AttackCoeffs,
    target_release: ReleaseCoeffs,
}

impl Default for EnvelopeEngine {
    fn default() -> Self {
        let default_attack = update_attack_coefficients(1000.0, 48000.0);
        let mut default_release = ReleaseCoeffs::default();
        default_release.update_release_coefficient(100.0, 48000.0);
        Self {
            global_smoothed_gain_db: 0.0,
            global_smoothed_gain_db_before_strength: 0.0,
            prev_detector_db: -20.0,
            detector_rate_scale: 1.0,
            activity_metering: true,
            input_rate_activity: 0.0,
            input_dependence_activity: 0.0,
            gr_dependence_activity: 0.0,
            release_speed_activity: 0.0,
            attack_stage_activity: 0.0,
            hold_stage_activity: 0.0,
            release_stage_activity: 0.0,
            attack: default_attack,
            hold: HoldState::default(),
            release: default_release,
            params: EnvelopeParams::default(),
            current_detector_level_db: -20.0,
            release_cache: ReleaseRuntimeCache::from_params(&EnvelopeParams::default()),
            target_attack: default_attack,
            target_release: default_release,
        }
    }
}

impl EnvelopeEngine {
    pub fn new() -> Self {
        Self::default()
    }

    fn update_target_coefficients(&mut self, p: &EnvelopeParams, srate: f64) {
        self.detector_rate_scale = srate / 48000.0;
        self.target_attack = update_attack_coefficients(p.attack, srate);
        let mut r = ReleaseCoeffs::default();
        r.update_release_coefficient(p.release_ms, srate);
        self.target_release = r;
    }

    pub fn sync_coefficients(&mut self, p: &EnvelopeParams, srate: f64) {
        self.params = *p;
        self.release_cache = ReleaseRuntimeCache::from_params(p);
        self.update_target_coefficients(p, srate);

        self.attack = self.target_attack;
        self.release = self.target_release;

        self.hold.update_hold_samples(p.hold_ms, srate);
    }

    pub fn set_target_coefficients(&mut self, p: &EnvelopeParams, srate: f64) {
        self.update_target_coefficients(p, srate);
    }

    pub fn update_runtime_params(&mut self, p: &EnvelopeParams, srate: f64, om: f64) {
        self.params = *p;
        self.release_cache = ReleaseRuntimeCache::from_params(p);
        self.hold.update_hold_samples(p.hold_ms, srate);
        self.attack = self.attack.lerp(self.target_attack, om);
        self.release = self.release.lerp(self.target_release, om);
    }

    pub(crate) fn set_activity_metering(&mut self, enabled: bool) {
        self.activity_metering = enabled;
    }

    pub(crate) fn activity_metering(&self) -> bool {
        self.activity_metering
    }

    pub(crate) fn has_pending_hold(&self) -> bool {
        self.hold.is_pending()
    }

    pub fn determine_attack_or_release(&self, target_gr_abs: f64, current_gr_abs: f64) -> bool {
        target_gr_abs > current_gr_abs
    }

    fn is_attacking(&self, target_gr_db: f64) -> bool {
        let current_gr_db = self.global_smoothed_gain_db;
        let current_gr_abs = current_gr_db.abs();
        let target_gr_abs = target_gr_db.abs();
        if current_gr_db != 0.0
            && current_gr_db.is_sign_negative() != target_gr_db.is_sign_negative()
        {
            let hysteresis_threshold = (current_gr_abs * 0.1).max(0.2);
            target_gr_abs > current_gr_abs + hysteresis_threshold
        } else {
            self.determine_attack_or_release(target_gr_abs, current_gr_abs)
        }
    }

    fn attack_coeff_for_sample(&self, target_gr_db: f64) -> f64 {
        if self.params.attack_curve.abs() >= EPS {
            calculate_curve_shaped_attack_coeff(
                &self.attack,
                self.global_smoothed_gain_db,
                target_gr_db,
                self.params.attack_curve,
            )
        } else {
            self.attack.attack_coeff
        }
    }

    pub fn process_single_stage_envelope(
        &mut self,
        target_gr_db: f64,
        target_gr_db_before_strength: f64,
    ) -> f64 {
        let current_gr_abs_before_strength = self.global_smoothed_gain_db_before_strength.abs();
        let is_negative_gr = self.global_smoothed_gain_db < 0.0;
        let is_attack = self.is_attacking(target_gr_db);
        self.input_rate_activity = 0.0;
        self.input_dependence_activity = 0.0;
        self.gr_dependence_activity = 0.0;
        self.release_speed_activity = 0.0;
        self.attack_stage_activity = 0.0;
        self.hold_stage_activity = 0.0;
        self.release_stage_activity = 0.0;

        let hold_active = self.hold.is_holding();
        let error_db = (target_gr_db - self.global_smoothed_gain_db).abs();
        if self.activity_metering && hold_active && target_gr_db.abs() > STAGE_ACTIVE_EPS_DB {
            self.hold_stage_activity = (target_gr_db.abs() / STAGE_ACTIVE_FULL_DB).clamp(0.0, 1.0);
        }

        if is_attack {
            if self.activity_metering && error_db > STAGE_ACTIVE_EPS_DB {
                self.attack_stage_activity = (error_db / STAGE_ACTIVE_FULL_DB).clamp(0.0, 1.0);
            }
            let attack_coef = self.attack_coeff_for_sample(target_gr_db);
            smooth_envelope_pair(
                attack_coef,
                &mut self.global_smoothed_gain_db,
                &mut self.global_smoothed_gain_db_before_strength,
                target_gr_db,
                target_gr_db_before_strength,
            );
        } else {
            if self.activity_metering && !hold_active && error_db > STAGE_ACTIVE_EPS_DB {
                self.release_stage_activity = (error_db / STAGE_ACTIVE_FULL_DB).clamp(0.0, 1.0);
            }
            let (fixed, input_effect, gr_effect, base_rel_coef) = self.release.release_response(
                &self.params,
                self.global_smoothed_gain_db,
                target_gr_db,
                self.current_detector_level_db,
                current_gr_abs_before_strength,
                is_negative_gr,
            );
            let coefficient = self.release.apply_input_rate(
                &self.params,
                base_rel_coef,
                (self.prev_detector_db - self.current_detector_level_db) * self.detector_rate_scale,
            );
            let mix = self.release_cache.exponential_mix;
            let reference_step = 1.0 - self.release.release_coeff;
            let db_per_sample = self.release.linear_release_db_per_sample;
            // Both laws advance from the same envelope value. Meter their actual
            // per-sample movement, including speed limits and the final step.
            let advance = |current: f64, target: f64, c: f64| {
                if mix == 1.0 {
                    return apply_envelope_smoothing(c, current, target);
                }
                let speed = ((1.0 - c) / reference_step).clamp(MIN_SPEED_RATIO, MAX_SPEED_RATIO);
                let linear =
                    apply_linear_envelope_smoothing(db_per_sample * speed, current, target);
                if mix == 0.0 {
                    return linear;
                }
                let exponential = apply_envelope_smoothing(c, current, target);
                linear + (exponential - linear) * mix
            };
            let current = self.global_smoothed_gain_db;
            if self.activity_metering && (current - target_gr_db).abs() > EPS {
                let speed = |c| (advance(current, target_gr_db, c) - current).abs().max(EPS);
                if input_effect != 0.0 || gr_effect != 0.0 || coefficient != base_rel_coef {
                    let fixed_speed = speed(fixed);
                    if input_effect != 0.0 {
                        self.input_dependence_activity =
                            (speed(fixed + input_effect) / fixed_speed).log2();
                    }
                    if gr_effect != 0.0 {
                        self.gr_dependence_activity =
                            (speed(fixed + gr_effect) / fixed_speed).log2();
                    }
                    if coefficient != base_rel_coef {
                        self.input_rate_activity =
                            (speed(coefficient) / speed(base_rel_coef)).log2();
                    }
                    self.release_speed_activity = (speed(coefficient) / fixed_speed).log2();
                }
            }
            self.global_smoothed_gain_db = advance(current, target_gr_db, coefficient);
            self.global_smoothed_gain_db_before_strength = advance(
                self.global_smoothed_gain_db_before_strength,
                target_gr_db_before_strength,
                coefficient,
            );
        }

        self.global_smoothed_gain_db
    }

    pub fn process_envelope_following(
        &mut self,
        mut target_gr_db: f64,
        detector_level_db: f64,
        strength_multiplier: f64,
        hold_ms: f64,
    ) -> f64 {
        target_gr_db = self.hold.process_hold(target_gr_db, hold_ms);
        let target_gr_db_before_strength = if strength_multiplier.abs() > 0.0001 {
            target_gr_db / strength_multiplier
        } else {
            target_gr_db
        };
        self.current_detector_level_db = detector_level_db;
        self.process_single_stage_envelope(target_gr_db, target_gr_db_before_strength)
    }

    pub fn reset(&mut self) {
        self.global_smoothed_gain_db = 0.0;
        self.global_smoothed_gain_db_before_strength = 0.0;
        self.hold.reset();
        self.prev_detector_db = -20.0;
        self.input_rate_activity = 0.0;
        self.input_dependence_activity = 0.0;
        self.gr_dependence_activity = 0.0;
        self.release_speed_activity = 0.0;
        self.attack_stage_activity = 0.0;
        self.hold_stage_activity = 0.0;
        self.release_stage_activity = 0.0;
    }

    pub fn flush_denormals(&mut self) {
        flush_denormal(&mut self.global_smoothed_gain_db);
        flush_denormal(&mut self.global_smoothed_gain_db_before_strength);
    }
}
