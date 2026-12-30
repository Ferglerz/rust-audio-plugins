//! Probabilistic performance excitation engine.
//!
//! Schedules stochastic or rhythmically quantized re-excitations across held
//! notes using chord size, chord span, velocity, pressure, and slide.
//! Zero allocations during audio processing.

use serde::{Deserialize, Serialize};

/// Which synthesis stage an internal re-excitation targets.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Target {
    /// Re-trigger envelopes, strike the physical resonator, and spawn grain bursts.
    #[default]
    All,
    /// Soft-retrigger active voice envelopes.
    Envelopes,
    /// Inject a mallet/impact impulse into the physical resonator body.
    Resonator,
    /// Trigger an immediate stochastic grain burst in active granular streams.
    Grains,
}

#[allow(dead_code)]
impl Target {
    pub const ALL: [Self; 4] = [Self::All, Self::Envelopes, Self::Resonator, Self::Grains];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Envelopes => "Envelopes",
            Self::Resonator => "Resonator",
            Self::Grains => "Grains",
        }
    }

    pub fn includes_envelopes(self) -> bool {
        matches!(self, Self::All | Self::Envelopes)
    }

    pub fn includes_resonator(self) -> bool {
        matches!(self, Self::All | Self::Resonator)
    }

    pub fn includes_grains(self) -> bool {
        matches!(self, Self::All | Self::Grains)
    }
}

/// Patch-level configuration for probabilistic re-excitation.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub enabled: bool,
    pub target: Target,
    /// Base trigger rate in Hz before pressure, chord, and quantization adjustments.
    pub rate_hz: f32,
    /// Probability (0..=1) that a scheduled interval emits an excitation.
    pub probability: f32,
    /// Timing regularity (0 = exponential/rain-like, 1 = strictly regular clock).
    pub regularity: f32,
    /// How strongly held-note pressure accelerates rate and lifts probability (0..=1).
    pub pressure_drive: f32,
    /// Bias toward harder-struck notes for selection and impact strength (0..=1).
    pub velocity_weight: f32,
    /// How strongly chord size and span adapt rate, probability, and note weighting (0..=1).
    pub chord_scale: f32,
    /// Maximum rhythmic BPM-grid quantization amount controlled by Slide (0..=1).
    pub slide_quantize: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: false,
            target: Target::All,
            rate_hz: 3.5,
            probability: 0.65,
            regularity: 0.25,
            pressure_drive: 0.75,
            velocity_weight: 0.65,
            chord_scale: 0.55,
            slide_quantize: 0.5,
        }
    }
}

impl Config {
    #[cfg(test)]
    /// Preset-like rain configuration: irregular impacts that accelerate with pressure.
    pub fn rain() -> Self {
        Self {
            enabled: true,
            target: Target::All,
            rate_hz: 4.0,
            probability: 0.78,
            regularity: 0.18,
            pressure_drive: 0.9,
            velocity_weight: 0.7,
            chord_scale: 0.6,
            slide_quantize: 0.35,
        }
    }

    pub fn sanitized(self) -> Self {
        let clamp = |v: f32, lo: f32, hi: f32, fallback: f32| {
            if v.is_finite() {
                v.clamp(lo, hi)
            } else {
                fallback
            }
        };
        Self {
            enabled: self.enabled,
            target: self.target,
            rate_hz: clamp(self.rate_hz, 0.25, 32.0, 3.5),
            probability: clamp(self.probability, 0.0, 1.0, 0.65),
            regularity: clamp(self.regularity, 0.0, 1.0, 0.25),
            pressure_drive: clamp(self.pressure_drive, 0.0, 1.0, 0.75),
            velocity_weight: clamp(self.velocity_weight, 0.0, 1.0, 0.65),
            chord_scale: clamp(self.chord_scale, 0.0, 1.0, 0.55),
            slide_quantize: clamp(self.slide_quantize, 0.0, 1.0, 0.5),
        }
    }
}

/// Snapshot of a held, active voice eligible for re-excitation.
#[derive(Debug, Clone, Copy, Default)]
pub struct Candidate {
    pub voice_index: usize,
    pub note: u8,
    pub velocity: f32,
    pub pressure: f32,
    pub slide: f32,
}

/// Single emitted re-excitation event.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Excitation {
    pub voice_index: usize,
    pub strength: f32,
    pub target: Target,
}

/// Musical subdivision multipliers relative to quarter-note rate (BPM / 60).
const GRID_SUBDIVISIONS: [f32; 9] = [0.5, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0];

fn nearest_grid_hz(target_hz: f32, bpm: f32) -> f32 {
    let beat_hz = (if bpm.is_finite() { bpm } else { 120.0 }).clamp(20.0, 400.0) / 60.0;
    let log_target = target_hz.max(0.1).ln();
    let mut best = beat_hz;
    let mut best_dist = f32::INFINITY;
    for mult in GRID_SUBDIVISIONS {
        let hz = beat_hz * mult;
        let dist = (hz.ln() - log_target).abs();
        if dist < best_dist {
            best_dist = dist;
            best = hz;
        }
    }
    best
}

/// Real-time probabilistic re-excitation scheduler owned by `Engine`.
#[derive(Debug, Clone, Copy)]
pub struct ProbExcite {
    rng: u32,
    countdown: f32,
    last_voice: Option<usize>,
    pub event_count: u64,
    pub last_rate_hz: f32,
    pub last_strength: f32,
}

impl Default for ProbExcite {
    fn default() -> Self {
        Self::seeded(0x5EED_C0DE)
    }
}

impl ProbExcite {
    pub fn seeded(seed: u32) -> Self {
        Self {
            rng: if seed == 0 { 0xA341_316C } else { seed },
            countdown: 0.0,
            last_voice: None,
            event_count: 0,
            last_rate_hz: 0.0,
            last_strength: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.countdown = 0.0;
        self.last_voice = None;
        self.event_count = 0;
        self.last_rate_hz = 0.0;
        self.last_strength = 0.0;
    }

    #[inline]
    fn next_u01(&mut self) -> f32 {
        // Xorshift32 for fast, repeatable, allocation-free randomness.
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 * (1.0 / 16_777_216.0)
    }

    /// Advance by `dt` seconds and optionally emit a re-excitation for one held voice.
    pub fn advance(
        &mut self,
        config: &Config,
        candidates: &[Candidate],
        chord_size: f32,
        chord_span: f32,
        bpm: f32,
        dt: f32,
    ) -> Option<Excitation> {
        if !config.enabled || candidates.is_empty() || dt <= 0.0 || !dt.is_finite() {
            if candidates.is_empty() {
                self.countdown = 0.0;
                self.last_voice = None;
            }
            return None;
        }

        let cfg = config.sanitized();
        let chord_size = chord_size.clamp(0.0, 1.0);
        let chord_span = chord_span.clamp(0.0, 1.0);

        let inv_n = 1.0 / candidates.len() as f32;
        let mut sum_pressure = 0.0;
        let mut max_pressure = 0.0f32;
        let mut sum_slide = 0.0;
        let mut lo_note = u8::MAX;
        let mut hi_note = 0u8;
        for c in candidates {
            let p = c.pressure.clamp(0.0, 1.0);
            sum_pressure += p;
            max_pressure = max_pressure.max(p);
            sum_slide += c.slide.clamp(0.0, 1.0);
            lo_note = lo_note.min(c.note);
            hi_note = hi_note.max(c.note);
        }
        let mean_pressure = 0.55 * (sum_pressure * inv_n) + 0.45 * max_pressure;
        let mean_slide = sum_slide * inv_n;
        let mid_note = 0.5 * (lo_note as f32 + hi_note as f32);

        // Rate accelerates strongly with pressure and adapts gently to chord geometry.
        let pressure_mul = 1.0 + cfg.pressure_drive * mean_pressure * 3.0;
        let chord_factor = (0.4 + 0.6 * chord_size) * (1.0 + 0.35 * chord_span);
        let chord_mul = (1.0 + cfg.chord_scale * (chord_factor - 0.5) * 1.15).max(0.5);
        let free_rate_hz = (cfg.rate_hz * pressure_mul * chord_mul).clamp(0.25, 48.0);

        // Slide smoothly engages rhythmic quantization to musical BPM subdivisions.
        let quant = (cfg.slide_quantize * (0.2 + 0.8 * mean_slide)).clamp(0.0, 1.0);
        let grid_hz = nearest_grid_hz(free_rate_hz, bpm);
        let effective_rate_hz = if quant > 0.001 {
            (free_rate_hz.ln() * (1.0 - quant) + grid_hz.ln() * quant).exp()
        } else {
            free_rate_hz
        };
        self.last_rate_hz = effective_rate_hz;

        // Prime countdown on the first active tick so the first impact doesn't
        // collide on top of the initial note-on transient.
        if self.countdown <= 0.0 {
            self.countdown = self.sample_interval(effective_rate_hz, grid_hz, cfg.regularity, quant);
            return None;
        }

        self.countdown -= dt;
        if self.countdown > 0.0 {
            return None;
        }

        // Schedule next interval immediately (even if probability gate skips this hit).
        let next_dt = self.sample_interval(effective_rate_hz, grid_hz, cfg.regularity, quant);
        self.countdown = (self.countdown + next_dt).max(0.004);

        // Effective probability lifts with pressure and softens slightly for huge chords.
        let press_prob = 0.45 + 0.55 * (1.0 - cfg.pressure_drive + cfg.pressure_drive * mean_pressure);
        let chord_prob = 1.0 - 0.22 * cfg.chord_scale * chord_size;
        let eff_prob = (cfg.probability * press_prob * chord_prob).clamp(0.0, 1.0);
        if self.next_u01() > eff_prob {
            return None;
        }

        let selected = self.pick_candidate(candidates, &cfg, chord_span, mid_note);
        self.last_voice = Some(selected.voice_index);

        let jitter = 0.65 + 0.50 * self.next_u01();
        let vel_scale = (1.0 - cfg.velocity_weight) * 0.8
            + cfg.velocity_weight * (0.25 + 0.75 * selected.velocity.clamp(0.0, 1.0));
        let press_lift = 0.72 + 0.52 * cfg.pressure_drive * selected.pressure.clamp(0.0, 1.0);
        let strength = (jitter * vel_scale * press_lift).clamp(0.08, 1.0);

        self.event_count = self.event_count.wrapping_add(1);
        self.last_strength = strength;
        Some(Excitation {
            voice_index: selected.voice_index,
            strength,
            target: cfg.target,
        })
    }

    fn sample_interval(
        &mut self,
        rate_hz: f32,
        grid_hz: f32,
        regularity: f32,
        quant: f32,
    ) -> f32 {
        let mean_dt = 1.0 / rate_hz.max(0.25);
        let u = self.next_u01().max(1e-5);
        let exp_dt = (-u.ln() * mean_dt).clamp(0.18 * mean_dt, 3.2 * mean_dt);
        let raw_dt = exp_dt * (1.0 - regularity) + mean_dt * regularity;
        if quant > 0.001 {
            let step = 1.0 / grid_hz.max(0.25);
            let snapped = ((raw_dt / step).round().max(1.0)) * step;
            let snap_blend = (quant * regularity.max(0.4)).clamp(0.0, 1.0);
            raw_dt * (1.0 - snap_blend) + snapped * snap_blend
        } else {
            raw_dt
        }
    }

    fn pick_candidate(
        &mut self,
        candidates: &[Candidate],
        cfg: &Config,
        chord_span: f32,
        mid_note: f32,
    ) -> Candidate {
        if candidates.len() == 1 {
            return candidates[0];
        }
        let mut total = 0.0f32;
        let mut weights = [0.0f32; crate::engine::POLYPHONY];
        let count = candidates.len().min(weights.len());
        for i in 0..count {
            let c = candidates[i];
            let vel = (1.0 - cfg.velocity_weight)
                + cfg.velocity_weight * (0.15 + 0.85 * c.velocity.clamp(0.0, 1.0));
            let press = 1.0 + 1.25 * cfg.pressure_drive * c.pressure.clamp(0.0, 1.0);
            let repeat = if self.last_voice == Some(c.voice_index) {
                0.42
            } else {
                1.0
            };
            let span_dist = ((c.note as f32 - mid_note).abs() / 24.0).min(1.0);
            let span_bias = 1.0 + 0.25 * cfg.chord_scale * chord_span * span_dist;
            let w = (vel * press * repeat * span_bias).max(0.01);
            weights[i] = w;
            total += w;
        }
        let mut pick = self.next_u01() * total;
        for i in 0..count {
            pick -= weights[i];
            if pick <= 0.0 {
                return candidates[i];
            }
        }
        candidates[count - 1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chord_candidates(pressure: f32, slide: f32) -> [Candidate; 4] {
        [
            Candidate { voice_index: 0, note: 48, velocity: 0.9, pressure, slide },
            Candidate { voice_index: 1, note: 55, velocity: 0.5, pressure, slide },
            Candidate { voice_index: 2, note: 60, velocity: 0.7, pressure, slide },
            Candidate { voice_index: 3, note: 67, velocity: 0.3, pressure, slide },
        ]
    }

    #[test]
    fn disabled_engine_emits_nothing() {
        let mut engine = ProbExcite::default();
        let cfg = Config::default();
        let cands = chord_candidates(1.0, 0.5);
        for _ in 0..1000 {
            assert!(engine.advance(&cfg, &cands, 0.5, 0.4, 120.0, 0.01).is_none());
        }
        assert_eq!(engine.event_count, 0);
    }

    #[test]
    fn pressure_accelerates_excitation_rate() {
        let cfg = Config::rain();
        let dt = 0.002;
        let run = |pressure: f32| {
            let mut engine = ProbExcite::seeded(42);
            let cands = chord_candidates(pressure, 0.0);
            let mut hits = 0usize;
            for _ in 0..4000 {
                if engine.advance(&cfg, &cands, 0.5, 0.4, 120.0, dt).is_some() {
                    hits += 1;
                }
            }
            hits
        };
        let low = run(0.05);
        let high = run(0.95);
        assert!(high > low * 2, "expected high pressure ({high}) > 2x low pressure ({low})");
    }

    #[test]
    fn slide_quantizes_timing_to_bpm_grid() {
        let cfg = Config {
            enabled: true,
            target: Target::Resonator,
            rate_hz: 4.3,
            probability: 1.0,
            regularity: 1.0,
            pressure_drive: 0.0,
            velocity_weight: 0.5,
            chord_scale: 0.0,
            slide_quantize: 1.0,
        };
        let mut engine = ProbExcite::seeded(7);
        let cands = chord_candidates(0.0, 1.0);
        // At 120 BPM (beat = 2 Hz), nearest subdivision to 4.3 Hz is 4.0 Hz (0.25s).
        let _ = engine.advance(&cfg, &cands, 0.5, 0.4, 120.0, 0.001);
        assert!((engine.last_rate_hz - 4.0).abs() < 1e-3, "got {}", engine.last_rate_hz);
    }

    #[test]
    fn velocity_weighting_favors_harder_struck_notes() {
        let cfg = Config {
            enabled: true,
            target: Target::All,
            rate_hz: 12.0,
            probability: 1.0,
            regularity: 1.0,
            pressure_drive: 0.0,
            velocity_weight: 1.0,
            chord_scale: 0.0,
            slide_quantize: 0.0,
        };
        let mut engine = ProbExcite::seeded(99);
        let cands = chord_candidates(0.0, 0.0);
        let mut counts = [0usize; 4];
        let mut strength_sum = [0.0f32; 4];
        for _ in 0..10_000 {
            if let Some(ev) = engine.advance(&cfg, &cands, 0.5, 0.4, 120.0, 0.01) {
                counts[ev.voice_index] += 1;
                strength_sum[ev.voice_index] += ev.strength;
            }
        }
        assert!(counts[0] > counts[3] * 2, "hard note ({}) should beat soft note ({})", counts[0], counts[3]);
        let avg_hard = strength_sum[0] / counts[0].max(1) as f32;
        let avg_soft = strength_sum[3] / counts[3].max(1) as f32;
        assert!(avg_hard > avg_soft, "avg hard strength {avg_hard} <= soft {avg_soft}");
    }

    #[test]
    fn deterministic_for_same_seed() {
        let cfg = Config::rain();
        let cands = chord_candidates(0.6, 0.3);
        let run = || {
            let mut engine = ProbExcite::seeded(12345);
            (0..500)
                .filter_map(|_| engine.advance(&cfg, &cands, 0.5, 0.4, 120.0, 0.005))
                .collect::<Vec<_>>()
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn engine_renders_static_before_and_excited_after() {
        let sr = 48_000.0;
        let frames = (sr * 5.0) as usize;
        let render_case = |enabled: bool| -> (Vec<[f32; 2]>, u64, u64, u64) {
            let mut engine = crate::engine::Engine::new(sr);
            let lib = crate::assets::Library::default();
            let mut patch = crate::patch::Patch::default();
            patch.knobs[crate::patch::OUT] = 0.65;
            patch.knobs[crate::patch::CUTOFF] = 0.62;
            patch.knobs[crate::patch::RES] = 0.25;
            patch.knobs[crate::patch::ATTACK] = 0.04;
            patch.knobs[crate::patch::DECAY] = 0.42;
            patch.knobs[crate::patch::SUSTAIN] = 0.38;
            patch.knobs[crate::patch::RELEASE] = 0.55;
            // Activate physical resonator body so strikes sing like resonant drops.
            patch.knobs[crate::patch::BODY] = 0.72;
            patch.knobs[225] = 0.5;
            patch.knobs[226] = 0.8;
            patch.knobs[228] = 0.68;
            patch.knobs[229] = 0.55;
            patch.knobs[236] = 0.75;
            patch.knobs[237] = 0.3;
            engine.target(patch, 0, 0.0);
            engine.settings.bpm = 120.0;
            engine.settings.design.prob_excite = if enabled {
                Config::rain()
            } else {
                Config::default()
            };

            let chord = [(48u8, 0.90f32), (55, 0.55), (62, 0.75), (64, 0.45)];
            for (note, vel) in chord {
                engine.note_on(0, note, vel, None);
            }

            let mut samples = Vec::with_capacity(frames);
            let chunk = crate::engine::CONTROL;
            let mut start = 0;
            let mut buf = [[0.0f32; 2]; crate::engine::CONTROL];
            let mut events_early = 0u64;
            let mut events_late = 0u64;
            while start < frames {
                let n = (frames - start).min(chunk).min(engine.remaining());
                let t = start as f32 / frames as f32;
                // Sweep pressure up so rain-like impacts accelerate over time.
                let pressure = (0.05 + 0.90 * t).clamp(0.0, 1.0);
                engine.pressure(0, pressure);
                if start == (sr * 4.4) as usize {
                    for (note, _) in chord {
                        engine.note_off(0, note, None, false);
                    }
                }
                let prev = engine.prob_excite.event_count;
                engine.render_chunk(&lib, &mut buf[..n]);
                let added = engine.prob_excite.event_count - prev;
                let sec = start as f32 / sr;
                if (0.5..2.0).contains(&sec) {
                    events_early += added;
                } else if (2.5..4.0).contains(&sec) {
                    events_late += added;
                }
                samples.extend_from_slice(&buf[..n]);
                start += n;
            }
            (samples, engine.prob_excite.event_count, events_early, events_late)
        };

        let (before, before_events, _, _) = render_case(false);
        let (after, after_events, early_events, late_events) = render_case(true);
        assert_eq!(before_events, 0);
        assert!(after_events >= 10, "expected >= 10 re-excitations, got {after_events}");
        assert!(
            late_events > early_events,
            "expected pressure acceleration: late ({late_events}) > early ({early_events})"
        );

        let stats = |data: &[[f32; 2]]| {
            let mut peak = 0.0f32;
            let mut sum_sq = 0.0f64;
            let win = (sr * 0.05) as usize;
            let sus_start = (sr * 0.6) as usize;
            let sus_end = (sr * 4.3) as usize;
            let mut win_rms = Vec::new();
            for &[l, r] in data {
                peak = peak.max(l.abs()).max(r.abs());
                sum_sq += 0.5 * (l as f64 * l as f64 + r as f64 * r as f64);
            }
            for chunk in data[sus_start..sus_end].chunks(win) {
                let mut w_sq = 0.0f64;
                for &[l, r] in chunk {
                    w_sq += 0.5 * (l as f64 * l as f64 + r as f64 * r as f64);
                }
                win_rms.push((w_sq / chunk.len() as f64).sqrt());
            }
            let rms = (sum_sq / data.len() as f64).sqrt();
            let mean_w = win_rms.iter().sum::<f64>() / win_rms.len() as f64;
            let var_w = win_rms
                .iter()
                .map(|v| (v - mean_w) * (v - mean_w))
                .sum::<f64>()
                / win_rms.len() as f64;
            let to_db = |x: f64| 20.0 * x.max(1e-9).log10();
            (to_db(peak as f64), to_db(rms), var_w.sqrt())
        };

        let (bp, br, bv) = stats(&before);
        let (ap, ar, av) = stats(&after);
        assert!(
            av > bv,
            "expected sustain RMS envelope variation after ({av}) > before ({bv})"
        );

        if std::env::var_os("TABLEAU_WRITE_PROB_EXCITE_WAVS").is_some() {
            let dir = std::path::Path::new(
                "/Users/ferg/.gemini/antigravity/brain/2d64a176-2a86-4b13-a31c-a387c4a323ab/scratch/examples/prob-excite",
            );
            std::fs::create_dir_all(dir).expect("create example dir");
            let spec = hound::WavSpec {
                channels: 2,
                sample_rate: sr as u32,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            };
            let write_wav = |name: &str, data: &[[f32; 2]]| {
                let path = dir.join(name);
                let mut w = hound::WavWriter::create(&path, spec).expect("create wav");
                for &[l, r] in data {
                    let ql = (l.clamp(-1.0, 1.0) * 32767.0) as i16;
                    let qr = (r.clamp(-1.0, 1.0) * 32767.0) as i16;
                    w.write_sample(ql).expect("write L");
                    w.write_sample(qr).expect("write R");
                }
                w.finalize().expect("finalize wav");
            };
            write_wav("before.wav", &before);
            write_wav("after.wav", &after);
            println!(
                "BEFORE: events={before_events} peak={bp:.2} dBFS rms={br:.2} dBFS sus_env_std={bv:.5}\n\
                 AFTER:  events={after_events} (early={early_events}, late={late_events}) peak={ap:.2} dBFS rms={ar:.2} dBFS sus_env_std={av:.5}"
            );
        }
    }
}
