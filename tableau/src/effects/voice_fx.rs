//! Four voice-coupled FX bus processors and their zero-alloc telemetry / coupling snapshots:
//! - Pad Halo: real-time stereo allpass phase diffusion + harmonic tilt
//! - Vintage: warm console/tape saturation + wow/flutter + HF age rolloff
//! - Sympathy: stereo soundboard/bridge FDN bloom + sympathetic bus energy tap
//! - Sustainer: 2-band overtone emphasis + AGC bloom tracker
//!
//! All delay storage is pre-allocated in `new(sr)`. Zero heap allocations in `tick`.

use super::{follow, pole, Line, Pair, Params};
use std::f32::consts::TAU;

pub const HALO_BIT: u8 = 1 << 0;
pub const VINTAGE_BIT: u8 = 1 << 1;
pub const SYMPATHY_BIT: u8 = 1 << 2;
pub const SUSTAINER_BIT: u8 = 1 << 3;

#[inline]
fn clean(x: f32) -> f32 {
    if x.is_finite() && x.abs() >= 1e-20 {
        x
    } else {
        0.
    }
}

/// Compact UI display telemetry riding inside `effects::Display` -> `Frame.effects`.
#[derive(Clone, Copy, Default, Debug)]
pub struct FxCouplingDisplay {
    pub halo_amount: f32,
    pub halo_phase: f32,
    pub vintage_amount: f32,
    pub vintage_drift: f32,
    pub sympathy_amount: f32,
    pub sympathy_pulse: f32,
    pub sustainer_amount: f32,
    pub sustainer_bloom: f32,
}

/// Zero-alloc bus -> voice coupling snapshot built once per control block (`CONTROL = 32`).
#[derive(Clone, Copy, Default, Debug)]
pub struct VoiceCoupling {
    pub active_mask: u8,
    // Pad Halo
    pub halo_wet: f32,
    pub halo_phase_spread: f32,
    pub halo_detune_cents: f32,
    pub halo_tilt: f32,
    // Vintage
    pub vintage_wet: f32,
    pub vintage_drift: f32,
    pub vintage_tolerance: f32,
    pub vintage_env_var: f32,
    pub vintage_phase_loose: f32,
    // Sympathy
    pub sympathy_wet: f32,
    pub sympathy_consonance: f32,
    pub sympathy_couple: f32,
    pub sympathy_excite: [f32; 2],
    // Sustainer
    pub sustainer_wet: f32,
    pub sustainer_env: f32,
    pub sustainer_overtone: f32,
    pub sustainer_fm: f32,
    pub sustainer_drive: f32,
    pub sustainer_bow: f32,
}

/// Pad Halo: 4-stage stereo modulated Schroeder allpass diffuser + harmonic tilt.
/// Params: [Bandwidth, Spread, Diffusion, Tilt (-1..1), Stereo, Mix, Power].
pub(super) struct PadHalo {
    lines: [[Line<1>; 4]; 2],
    tilt_lp: Pair,
    phase: f32,
    base_ms: [[f32; 4]; 2],
}

impl PadHalo {
    pub(super) fn new(sr: f32) -> Self {
        let base_ms = [
            [5.3, 11.7, 19.3, 31.1],
            [6.1, 13.1, 22.7, 34.9],
        ];
        let lines = std::array::from_fn(|ch| {
            std::array::from_fn(|s| Line::new(sr * (base_ms[ch][s] + 4.5) * 0.001))
        });
        Self {
            lines,
            tilt_lp: [0.; 2],
            phase: 0.,
            base_ms,
        }
    }

    pub(super) fn reset(&mut self) {
        for ch in &mut self.lines {
            for line in ch {
                line.reset();
            }
        }
        self.tilt_lp = [0.; 2];
        self.phase = 0.;
    }

    pub(super) fn phase(&self) -> f32 {
        self.phase
    }

    #[inline]
    pub(super) fn tick(&mut self, x: Pair, p: Params, sr: f32) -> Pair {
        let bw = p[0].clamp(0., 1.);
        let spread = p[1].clamp(0., 1.);
        let diff = (0.18 + 0.56 * p[2].clamp(0., 1.)).min(0.74);
        let tilt = p[3].clamp(-1., 1.);
        let stereo = p[4].clamp(0., 1.);

        let rate_hz = 0.14 + 0.55 * bw;
        let mod_ms = (0.25 + 2.4 * bw) * (0.3 + 0.7 * spread);
        let lp_a = pole(1200., sr);

        let mut diffused = [0.; 2];
        for ch in 0..2 {
            let mut v = clean(x[ch]);
            for stage in 0..4 {
                let lfo_phase =
                    self.phase + ch as f32 * 0.25 * stereo + stage as f32 * 0.193;
                let d_ms = (self.base_ms[ch][stage] * (0.45 + 0.55 * spread)
                    + mod_ms * crate::studio::sin_turns(lfo_phase))
                    .max(0.4);
                let d_samp = d_ms * sr * 0.001;
                let delayed = self.lines[ch][stage].read(d_samp, 0);
                let u = clean(v + delayed * diff);
                self.lines[ch][stage].push([u.clamp(-6., 6.)]);
                v = clean(delayed - u * diff);
            }
            diffused[ch] = v;
        }

        // Cross-blend L/R decorrelation and apply gentle harmonic tilt shelf.
        let mid = 0.5 * (diffused[0] + diffused[1]);
        let side = 0.5 * (diffused[0] - diffused[1]);
        let side_gain = 0.35 + 1.05 * stereo;
        let mut out = [mid + side * side_gain, mid - side * side_gain];
        for ch in 0..2 {
            let lo = follow(&mut self.tilt_lp[ch], out[ch], lp_a);
            let hi = out[ch] - lo;
            let tilted = lo * (1. - 0.35 * tilt) + hi * (1. + 0.55 * tilt);
            out[ch] = clean(tilted).clamp(-6., 6.);
        }

        self.phase = (self.phase + rate_hz / sr).fract();
        out
    }
}

/// Vintage: warm tape/console saturation, dual-rate wow & flutter, HF air rolloff,
/// plus slow deterministic thermal drift signal for UI & voice coupling.
/// Params: [Drift, Tolerance, Warmth, Flutter, Age, Mix, Power].
pub(super) struct Vintage {
    line: Line<2>,
    lp: Pair,
    dc_prev: Pair,
    dc_y: Pair,
    wow_phase: f32,
    flutter_phase: f32,
    thermal_phase: f32,
    drift_out: f32,
}

impl Vintage {
    pub(super) fn new(sr: f32) -> Self {
        Self {
            line: Line::new(sr * 0.014),
            lp: [0.; 2],
            dc_prev: [0.; 2],
            dc_y: [0.; 2],
            wow_phase: 0.,
            flutter_phase: 0.31,
            thermal_phase: 0.17,
            drift_out: 0.,
        }
    }

    pub(super) fn reset(&mut self) {
        self.line.reset();
        self.lp = [0.; 2];
        self.dc_prev = [0.; 2];
        self.dc_y = [0.; 2];
        self.wow_phase = 0.;
        self.flutter_phase = 0.31;
        self.thermal_phase = 0.17;
        self.drift_out = 0.;
    }

    pub(super) fn drift_signal(&self) -> f32 {
        self.drift_out
    }

    #[inline]
    pub(super) fn tick(&mut self, x: Pair, p: Params, sr: f32) -> Pair {
        let drift = p[0].clamp(0., 1.);
        let warmth = p[2].clamp(0., 1.);
        let flutter = p[3].clamp(0., 1.);
        let age = p[4].clamp(0., 1.);

        let wow_s = crate::studio::sin_turns(self.wow_phase);
        let flut_s = crate::studio::sin_turns(self.flutter_phase);
        let therm_s = 0.65 * crate::studio::sin_turns(self.thermal_phase)
            + 0.35 * crate::studio::sin_turns(self.thermal_phase * 2.31 + 0.19);
        self.drift_out = (therm_s * (0.35 + 0.65 * drift)).clamp(-1., 1.);

        let base_ms = 2.8;
        let mod_ms = (0.35 * drift + 0.55 * flutter) * wow_s + 0.28 * flutter * flut_s;
        let delay_l = ((base_ms + mod_ms) * sr * 0.001).max(1.);
        let delay_r = ((base_ms + mod_ms * 0.92 + 0.08 * flutter * flut_s) * sr * 0.001).max(1.);

        self.line.push([clean(x[0]), clean(x[1])]);

        let cutoff = (18000. * (1. - 0.78 * age).max(0.18)).clamp(1800., sr * 0.44);
        let lp_a = pole(cutoff, sr);
        let hp_r = (-TAU * 18. / sr.max(1.)).exp().clamp(0.9, 0.9999);
        let drive = 1. + 2.6 * warmth;
        let asym = 0.12 * warmth;
        let zero_sat = (asym).tanh();

        let mut out = [0.; 2];
        for ch in 0..2 {
            let d = if ch == 0 { delay_l } else { delay_r };
            let raw = self.line.read(d, ch);
            // Zero-DC asymmetric tape soft saturation: f(0) == 0 exactly.
            let sat = ((raw * drive + asym).tanh() - zero_sat) / (0.65 + 0.45 * drive);
            let toned = follow(&mut self.lp[ch], sat, lp_a);
            let hp = toned - self.dc_prev[ch] + hp_r * self.dc_y[ch];
            self.dc_prev[ch] = clean(toned);
            self.dc_y[ch] = clean(hp);
            // Gentle HF air presence from warmth blended against age rolloff.
            let air = (sat - toned) * (0.18 * warmth * (1. - 0.7 * age));
            out[ch] = clean(hp + air).clamp(-6., 6.);
        }

        self.wow_phase = (self.wow_phase + 0.58 / sr).fract();
        self.flutter_phase = (self.flutter_phase + 5.7 / sr).fract();
        self.thermal_phase = (self.thermal_phase + 0.11 / sr).fract();
        out
    }
}

/// Sympathy: 4-line stereo soundboard/bridge FDN bloom + bounded bus energy tap
/// fed back to active voices' modal resonators.
/// Params: [Couple, Harmonic, Damp, Feedback, Width, Mix, Power].
pub(super) struct Sympathy {
    lines: [Line<1>; 4],
    damp: [f32; 4],
    dc_prev: Pair,
    dc_y: Pair,
    excite_lp: Pair,
    pulse_env: f32,
    delays_ms: [f32; 4],
}

impl Sympathy {
    pub(super) fn new(sr: f32) -> Self {
        let delays_ms = [13.7, 19.9, 27.1, 35.3];
        let lines = std::array::from_fn(|i| Line::new(sr * (delays_ms[i] + 2.) * 0.001));
        Self {
            lines,
            damp: [0.; 4],
            dc_prev: [0.; 2],
            dc_y: [0.; 2],
            excite_lp: [0.; 2],
            pulse_env: 0.,
            delays_ms,
        }
    }

    pub(super) fn reset(&mut self) {
        for line in &mut self.lines {
            line.reset();
        }
        self.damp = [0.; 4];
        self.dc_prev = [0.; 2];
        self.dc_y = [0.; 2];
        self.excite_lp = [0.; 2];
        self.pulse_env = 0.;
    }

    pub(super) fn bus_excite(&self) -> Pair {
        self.excite_lp
    }

    pub(super) fn pulse(&self) -> f32 {
        self.pulse_env
    }

    #[inline]
    pub(super) fn tick(&mut self, x: Pair, p: Params, sr: f32) -> Pair {
        let couple = p[0].clamp(0., 1.);
        let harmonic = p[1].clamp(0., 1.);
        let damp_k = p[2].clamp(0., 1.);
        let fb = (0.28 + 0.58 * p[3].clamp(0., 1.)).min(0.86);
        let width = p[4].clamp(0., 1.);

        let damp_hz = (9000. * (1. - 0.82 * damp_k).max(0.12)).clamp(500., sr * 0.42);
        let damp_a = pole(damp_hz, sr);
        let excite_a = pole(1800., sr);
        let hp_r = (-TAU * 22. / sr.max(1.)).exp().clamp(0.9, 0.9999);
        let env_atk = pole(28., sr);
        let env_rel = pole(5., sr);

        let in_l = clean(x[0]);
        let in_r = clean(x[1]);
        let in_m = 0.5 * (in_l + in_r);

        // Read 4 prime soundboard delay lines; Harmonic pulls lengths toward harmonic ratios.
        let mut r = [0.; 4];
        for i in 0..4 {
            let harm_ms = 14.0 * [1.0, 1.5, 2.0, 2.5][i];
            let ms = self.delays_ms[i] + harmonic * (harm_ms - self.delays_ms[i]);
            let raw = self.lines[i].read((ms * sr * 0.001).max(2.), 0);
            r[i] = clean(follow(&mut self.damp[i], raw, damp_a));
        }

        // Orthogonal 4x4 Hadamard feedback matrix (norm = 0.5, strictly passive for fb < 1).
        let h0 = 0.5 * (r[0] + r[1] + r[2] + r[3]);
        let h1 = 0.5 * (r[0] - r[1] + r[2] - r[3]);
        let h2 = 0.5 * (r[0] + r[1] - r[2] - r[3]);
        let h3 = 0.5 * (r[0] - r[1] - r[2] + r[3]);
        let h = [h0, h1, h2, h3];
        let inject = [in_l, in_r, in_m, -in_m * 0.7];
        for i in 0..4 {
            let drive = (inject[i] * (0.45 + 0.35 * couple) + h[i] * fb).tanh();
            self.lines[i].push([clean(drive)]);
        }

        let wet_l = 0.78 * (r[0] + r[2]);
        let wet_r = 0.78 * (r[1] + r[3]);
        let mid = 0.5 * (wet_l + wet_r);
        let side = 0.5 * (wet_l - wet_r) * (0.2 + 1.2 * width);
        let raw_out = [mid + side, mid - side];

        let mut out = [0.; 2];
        for ch in 0..2 {
            let hp = raw_out[ch] - self.dc_prev[ch] + hp_r * self.dc_y[ch];
            self.dc_prev[ch] = clean(raw_out[ch]);
            self.dc_y[ch] = clean(hp);
            out[ch] = clean(hp).clamp(-6., 6.);

            // Bounded, DC-blocked, lowpassed energy tap for active voices' modal resonators.
            let fb_tap = follow(&mut self.excite_lp[ch], (out[ch] * 0.85).tanh(), excite_a);
            self.excite_lp[ch] = clean(fb_tap).clamp(-1., 1.);
        }

        let peak = out[0].abs().max(out[1].abs()).min(1.5);
        let a = if peak > self.pulse_env { env_atk } else { env_rel };
        self.pulse_env = clean(self.pulse_env + a * (peak - self.pulse_env)).clamp(0., 1.);

        out
    }
}

/// Sustainer: acoustic / EBow feedback bus with 2-band overtone emphasis and AGC tracker.
/// Params: [Drive, Harmonic, Bloom, Threshold, Tone, Mix, Power].
pub(super) struct Sustainer {
    split_lp: Pair,
    tone_lp: Pair,
    dc_prev: Pair,
    dc_y: Pair,
    env: f32,
    overtone: f32,
    bloom: f32,
}

impl Sustainer {
    pub(super) fn new(_sr: f32) -> Self {
        Self {
            split_lp: [0.; 2],
            tone_lp: [0.; 2],
            dc_prev: [0.; 2],
            dc_y: [0.; 2],
            env: 0.,
            overtone: 0.,
            bloom: 0.,
        }
    }

    pub(super) fn reset(&mut self) {
        self.split_lp = [0.; 2];
        self.tone_lp = [0.; 2];
        self.dc_prev = [0.; 2];
        self.dc_y = [0.; 2];
        self.env = 0.;
        self.overtone = 0.;
        self.bloom = 0.;
    }

    pub(super) fn env(&self) -> f32 {
        self.env
    }

    pub(super) fn overtone(&self) -> f32 {
        self.overtone
    }

    pub(super) fn bloom(&self) -> f32 {
        self.bloom
    }

    #[inline]
    pub(super) fn tick(&mut self, x: Pair, p: Params, sr: f32) -> Pair {
        let drive = p[0].clamp(0., 1.);
        let harmonic = p[1].clamp(0., 1.);
        let bloom_k = p[2].clamp(0., 1.);
        let thresh = (0.04 + 0.55 * p[3].clamp(0., 1.)).clamp(0.04, 0.6);
        let tone = p[4].clamp(0., 1.);

        let split_a = pole(820., sr);
        let tone_hz = (900. * 14f32.powf(tone)).clamp(900., sr * 0.43);
        let tone_a = pole(tone_hz, sr);
        let hp_r = (-TAU * 24. / sr.max(1.)).exp().clamp(0.9, 0.9999);
        let atk = pole(22., sr);
        let rel = pole(2.2 + 4. * (1. - bloom_k), sr);

        let mut lo_e = 0.;
        let mut hi_e = 0.;
        let mut out = [0.; 2];
        // AGC gain ceiling keeps output strictly bounded.
        let agc = (thresh / (self.env + thresh)).clamp(0.25, 2.2);
        let pre_gain = (1. + 3.2 * drive) * agc;

        for ch in 0..2 {
            let s = clean(x[ch]);
            let lo = follow(&mut self.split_lp[ch], s, split_a);
            let hi = s - lo;
            lo_e += lo.abs();
            hi_e += hi.abs();

            // Even + odd harmonic emphasis (EBow-style overtone sing), zero at s == 0.
            let excited = s + harmonic * 1.45 * hi;
            let shaped = (excited * pre_gain).tanh();
            let over = (2. * shaped * shaped * shaped.signum() * harmonic * 0.35).tanh();
            let mixed = (shaped + over) * (0.72 / (1. + 0.25 * drive));
            let toned = follow(&mut self.tone_lp[ch], mixed, tone_a);
            let hp = toned - self.dc_prev[ch] + hp_r * self.dc_y[ch];
            self.dc_prev[ch] = clean(toned);
            self.dc_y[ch] = clean(hp);
            out[ch] = clean(hp).clamp(-6., 6.);
        }

        let level = (0.5 * (lo_e + hi_e)).min(2.);
        let a = if level > self.env { atk } else { rel };
        self.env = clean(self.env + a * (level - self.env)).clamp(0., 1.5);

        let target_ot = if level > 1e-4 {
            (hi_e / (lo_e + hi_e + 1e-5)).clamp(0., 1.)
        } else {
            0.
        };
        self.overtone = clean(self.overtone + pole(12., sr) * (target_ot - self.overtone)).clamp(0., 1.);

        // Bloom rises smoothly when input crosses threshold and scales by bloom + AGC headroom.
        let gate = (self.env / (self.env + thresh * 0.5)).clamp(0., 1.);
        let target_bloom = (gate * (0.35 + 0.65 * bloom_k) * (0.4 + 0.6 * drive)).clamp(0., 1.);
        let ba = if target_bloom > self.bloom {
            pole(3.5 + 8. * (1. - bloom_k), sr)
        } else {
            pole(1.8 + 4. * (1. - bloom_k), sr)
        };
        self.bloom = clean(self.bloom + ba * (target_bloom - self.bloom)).clamp(0., 1.);

        out
    }
}

#[cfg(test)]
mod tests {
    use crate::assets::Library;
    use crate::effects::{PAD_HALO, POWER, SUSTAINER, SYMPATHY, VINTAGE};
    use crate::engine::{Engine, CONTROL};
    use crate::patch::{effect, Patch, BODY, BODY_FEEDBACK, CUTOFF, OUT, POS_A, POS_B, RES, SUSTAIN};

    const SR: f32 = 48_000.;

    fn render_engine(patch: Patch, notes: &[u8], seconds: f32) -> Vec<[f32; 2]> {
        let frames = (SR * seconds) as usize;
        let mut engine = Engine::new(SR);
        let lib = Library::default();
        engine.target(patch, 0, 0.0);
        for &n in notes {
            engine.note_on(0, n, 0.85, None);
        }
        let release_at = (frames as f32 * 0.78) as usize;
        let mut released = false;
        let mut out = Vec::with_capacity(frames);
        let mut buf = [[0.0f32; 2]; CONTROL];
        let mut pos = 0;
        while pos < frames {
            if !released && pos >= release_at {
                for &n in notes {
                    engine.note_off(0, n, None, false);
                }
                released = true;
            }
            let n = (frames - pos).min(CONTROL).min(engine.remaining());
            engine.render_chunk(&lib, &mut buf[..n]);
            out.extend_from_slice(&buf[..n]);
            pos += n;
        }
        out
    }

    fn rms_diff(a: &[[f32; 2]], b: &[[f32; 2]]) -> f32 {
        let sq: f64 = a
            .iter()
            .zip(b)
            .map(|(x, y)| {
                let d0 = (x[0] - y[0]) as f64;
                let d1 = (x[1] - y[1]) as f64;
                d0 * d0 + d1 * d1
            })
            .sum();
        (sq / (2 * a.len().max(1)) as f64).sqrt() as f32
    }

    fn base_patch() -> Patch {
        let mut p = Patch::default();
        p.knobs[OUT] = 0.65;
        p.knobs[POS_A] = 0.35;
        p.knobs[POS_B] = 0.55;
        p.knobs[POS_B + 4] = 0.45;
        p.knobs[CUTOFF] = 0.62;
        p.knobs[RES] = 0.25;
        p.knobs[SUSTAIN] = 0.72;
        p
    }

    #[test]
    fn voice_coupled_fx_all_four_produce_audible_coupling_and_stay_bounded() {
        let notes = [48, 55, 60, 64]; // C3 G3 C4 E4
        let dry_p = base_patch();
        let dry = render_engine(dry_p, &notes, 0.8);

        for (unit, params, need_body) in [
            (PAD_HALO, [0.75, 0.80, 0.85, 0.60, 1.0, 0.75], false),
            (VINTAGE, [0.85, 0.90, 0.70, 0.55, 0.50, 0.75], false),
            (SYMPATHY, [0.85, 0.65, 0.25, 0.75, 0.90, 0.75], true),
            (SUSTAINER, [0.85, 0.75, 0.85, 0.25, 0.70, 0.75], true),
        ] {
            let mut p = base_patch();
            if need_body {
                p.knobs[BODY] = 0.55;
                p.knobs[226] = 0.6;
            }
            let base = if need_body {
                render_engine(p, &notes, 0.8)
            } else {
                dry.clone()
            };
            let idx = effect(unit);
            for (c, &v) in params.iter().enumerate() {
                p.knobs[idx + c] = v;
            }
            p.knobs[idx + POWER] = 1.0;
            let wet = render_engine(p, &notes, 0.8);
            assert!(
                wet.iter().all(|s| s[0].is_finite() && s[1].is_finite() && s[0].abs() <= 1.05 && s[1].abs() <= 1.05),
                "unit {unit} produced non-finite or unbounded output"
            );
            let diff = rms_diff(&base, &wet);
            assert!(diff > 0.01, "unit {unit} diff too small: {diff}");
        }
    }

    #[test]
    fn voice_coupled_fx_extreme_closed_loop_feedback_stays_finite_and_bounded() {
        let mut p = base_patch();
        p.knobs[BODY] = 1.0;
        p.knobs[226] = 1.0;
        p.knobs[227] = 0.9;
        p.knobs[228] = 1.0;
        p.knobs[BODY_FEEDBACK] = 1.0;
        for u in [PAD_HALO, VINTAGE, SYMPATHY, SUSTAINER] {
            let b = effect(u);
            for c in 0..6 {
                p.knobs[b + c] = 1.0;
            }
            p.knobs[b + POWER] = 1.0;
        }
        let out = render_engine(p, &[48, 55, 60, 67], 1.5);
        let mut peak = 0.0f32;
        for &[l, r] in &out {
            assert!(l.is_finite() && r.is_finite());
            peak = peak.max(l.abs()).max(r.abs());
        }
        assert!(peak <= 1.05, "closed-loop feedback escaped ceiling: peak={peak}");
        assert!(peak > 0.05, "expected audible sustained signal, got peak={peak}");
    }

    #[test]
    fn voice_coupled_fx_telemetry_populates_when_active_and_clears_when_off() {
        let mut engine = Engine::new(SR);
        let lib = Library::default();
        let mut p = base_patch();
        p.knobs[BODY] = 0.5;
        p.knobs[226] = 0.6;
        for u in [PAD_HALO, VINTAGE, SYMPATHY, SUSTAINER] {
            let b = effect(u);
            p.knobs[b] = 0.7;
            p.knobs[b + 1] = 0.7;
            p.knobs[b + 2] = 0.7;
            p.knobs[b + 5] = 0.65;
            p.knobs[b + POWER] = 1.0;
        }
        engine.target(p, 0, 0.0);
        engine.note_on(0, 60, 0.85, None);
        engine.note_on(0, 67, 0.85, None);
        let mut buf = [[0.0f32; 2]; CONTROL];
        for _ in 0..400 {
            engine.render_chunk(&lib, &mut buf);
        }
        let mut frame = crate::engine::Frame::default();
        engine.write_frame(&mut frame);
        let c = frame.effects.coupling;
        assert!(c.halo_amount > 0.5);
        assert!(c.vintage_amount > 0.5);
        assert!(c.sympathy_amount > 0.5 && c.sympathy_pulse > 0.01);
        assert!(c.sustainer_amount > 0.5 && c.sustainer_bloom > 0.05);

        engine.reset();
        engine.write_frame(&mut frame);
        let z = frame.effects.coupling;
        assert_eq!(z.halo_amount, 0.);
        assert_eq!(z.vintage_amount, 0.);
        assert_eq!(z.sympathy_amount, 0.);
        assert_eq!(z.sustainer_amount, 0.);
    }

    #[test]
    #[ignore]
    fn voice_coupled_fx_render_examples() {
        let out_dir = std::env::var("TABLEAU_FX_WAV_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir().join("tableau-examples/voice-fx"));
        std::fs::create_dir_all(&out_dir).expect("create wav dir");

        let write_wav = |name: &str, buf: &[[f32; 2]]| {
            let path = out_dir.join(name);
            let spec = hound::WavSpec {
                channels: 2,
                sample_rate: SR as u32,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            };
            let mut w = hound::WavWriter::create(&path, spec).expect("create wav");
            for &[l, r] in buf {
                w.write_sample((l.clamp(-1.0, 1.0) * 32767.0).round() as i16)
                    .unwrap();
                w.write_sample((r.clamp(-1.0, 1.0) * 32767.0).round() as i16)
                    .unwrap();
            }
            w.finalize().unwrap();
            path
        };

        let metrics = |buf: &[[f32; 2]]| {
            let mut peak = 0.0f32;
            let mut sq = 0.0f64;
            let mut lr_diff = 0.0f64;
            for &[l, r] in buf {
                peak = peak.max(l.abs()).max(r.abs());
                sq += 0.5 * (l as f64 * l as f64 + r as f64 * r as f64);
                lr_diff += ((l - r) as f64).powi(2);
            }
            let rms = (sq / buf.len() as f64).sqrt() as f32;
            let width = (lr_diff / buf.len() as f64).sqrt() as f32;
            (peak, rms, width)
        };

        let chord = [48u8, 55, 60, 64, 67];
        let cases: [(&str, usize, [f32; 6], bool); 4] = [
            ("pad_halo", PAD_HALO, [0.78, 0.82, 0.88, 0.62, 1.0, 0.68], false),
            ("vintage", VINTAGE, [0.85, 0.85, 0.72, 0.45, 0.45, 0.72], false),
            ("sympathy", SYMPATHY, [0.85, 0.70, 0.25, 0.78, 0.90, 0.65], true),
            ("sustainer", SUSTAINER, [0.82, 0.76, 0.85, 0.25, 0.72, 0.68], true),
        ];

        for (slug, unit, params, with_body) in cases {
            let mut p = base_patch();
            if with_body {
                p.knobs[BODY] = 0.58;
                p.knobs[226] = 0.65;
                p.knobs[228] = 0.55;
            }
            let before = render_engine(p, &chord, 3.5);
            let b = effect(unit);
            for (c, &v) in params.iter().enumerate() {
                p.knobs[b + c] = v;
            }
            p.knobs[b + POWER] = 1.0;
            let after = render_engine(p, &chord, 3.5);

            let pb = write_wav(&format!("{slug}_before.wav"), &before);
            let pa = write_wav(&format!("{slug}_after.wav"), &after);
            let mb = metrics(&before);
            let ma = metrics(&after);
            let diff = rms_diff(&before, &after);
            println!(
                "{slug}: before(pk={:.4} rms={:.4} w={:.4}) after(pk={:.4} rms={:.4} w={:.4}) diff={:.4} paths=({}, {})",
                mb.0, mb.1, mb.2, ma.0, ma.1, ma.2, diff, pb.display(), pa.display()
            );
        }
    }
}
