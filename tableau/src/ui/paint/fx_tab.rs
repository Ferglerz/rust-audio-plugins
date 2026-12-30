use super::*;
use crate::effects::*;
use nih_plug_vizia::vizia::vg::{CompositeOperation, Paint, Path};
use std::f32::consts::{PI, TAU};

const LABEL_SIZE: f32 = 14.;
const ACTIVE_EPS: f32 = 1e-4;

/// Effective wet weight (`power * mix`) for an insert unit on the visual preview.
/// EQ is intentionally skipped.
pub(super) fn effect_wet(f: &Frame, unit: usize) -> f32 {
    if unit == EQ || unit >= UNITS {
        return 0.;
    }
    let base = effect(unit);
    (f.values[base + POWER] * f.values[base + 5]).clamp(0., 1.)
}

/// Combined non-EQ wet activity across all inserts.
#[cfg(test)]
pub(super) fn total_preview_wet(f: &Frame) -> f32 {
    (0..UNITS).map(|u| effect_wet(f, u)).sum()
}

/// Perceptual audio envelope mapping raw peaks into `[0, 1]` so quiet tails glow
/// smoothly while attacks and echo taps pulse visibly.
fn audio_env(raw: f32) -> f32 {
    let x = raw.abs().clamp(0., 2.5);
    if x <= 1e-5 {
        0.
    } else {
        (x / 1.15).powf(0.45).clamp(0., 1.)
    }
}

fn mix_ink(a: Ink, b: Ink, t: f32) -> Ink {
    let t = t.clamp(0., 1.);
    Ink {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

/// Deterministic pseudo-random value in `[-1, 1]` from an index and salt.
fn hash_signed(index: usize, salt: f32) -> f32 {
    let x = (index as f32 + 1.) * 12.9898 + salt * 78.233;
    (x.sin() * 43_758.547).fract() * 2. - 1.
}

/// Shared audio-reactive, cross-effect, and synth-wide context computed once per frame.
struct Ambience {
    wet: [f32; UNITS],
    energy: [f32; UNITS],
    /// Per-effect reactive pulse multiplier (~0.45 idle, surging to ~1.55 on loud audio).
    pulse: [f32; UNITS],
    /// Overall audio activity `[0, 1]`.
    sound: f32,
    /// Instantaneous attack surge from Amp Env 1 + output peak.
    attack: f32,
    /// Stereo L/R tilt `[-1, 1]` (audio stereo balance + pitch wheel).
    stereo_tilt: f32,
    /// Active morphed scene color from `f.weights`.
    scene_ink: Ink,
    scene_weight: f32,
    /// Filter openness `[0, 1]` (modulates brightness & warmth).
    cutoff_bright: f32,
    /// Filter resonance peak `[0, 1]` (boosts inner light cores & shimmer).
    res_spark: f32,
    /// Pitch height `[0, 1]` (low bass pulls lower/warmer, high notes lift brighter).
    pitch_lift: f32,
    /// Polyphonic chord richness `[0, 1]`.
    voice_rich: f32,
    /// Orbit pad offset `[-1, 1]` on X and Y.
    orbit_dx: f32,
    orbit_dy: f32,
    /// Continuous LFO / mod-wheel animation energy.
    lfo_a: f32,
    lfo_b: f32,
    mod_wheel: f32,
    /// Cross-effect coupling factors.
    rev_del_synergy: f32,
    phase_hue: f32,
    phase_lfo: f32,
    chorus_split: f32,
    chorus_ink: Ink,
    flanger_comb: f32,
    shaper_heat: f32,
    /// Global dynamics pump (SC Comp ducks everything; Comp tightens spread).
    sc_pump: f32,
    comp_squeeze: f32,
    /// Stacking attenuation & light-mode boost.
    crowd: f32,
    light_boost: f32,
    additive: bool,
}

impl Ambience {
    fn from_frame(f: &Frame, light: bool) -> Option<Self> {
        let mut wet = [0.; UNITS];
        let mut sum_wet = 0.;
        for (u, slot) in wet.iter_mut().enumerate() {
            *slot = effect_wet(f, u);
            sum_wet += *slot;
        }
        if sum_wet <= ACTIVE_EPS {
            return None;
        }

        let peak_l = audio_env(f.peak[0]);
        let peak_r = audio_env(f.peak[1]);
        let master = peak_l.max(peak_r);
        let env_attack = f.sources[2].clamp(0., 1.);
        let mut energy = [0.; UNITS];
        let mut max_fx_e = 0.0f32;
        for u in 0..UNITS {
            energy[u] = audio_env(f.effects.levels[u]);
            max_fx_e = max_fx_e.max(energy[u]);
        }
        let sound = master.max(max_fx_e).clamp(0., 1.);
        let attack = (0.55 * env_attack + 0.45 * master).clamp(0., 1.);
        let pitch_bend = (f.wheels[0] - 0.5) * 2.;
        let stereo_tilt = ((peak_r - peak_l) + 0.35 * pitch_bend).clamp(-1., 1.);
        let mod_wheel = f.wheels[1].clamp(0., 1.);

        // Active scene morph color blend.
        let mut sw = 0.;
        let (mut sr, mut sg, mut sb) = (0., 0., 0.);
        for (c, &w) in SCENE.iter().zip(f.weights.iter()) {
            let w = w.max(0.);
            sr += c.r * w;
            sg += c.g * w;
            sb += c.b * w;
            sw += w;
        }
        let (scene_ink, scene_weight) = if sw > 1e-4 {
            (
                Ink {
                    r: (sr / sw).clamp(0., 1.),
                    g: (sg / sw).clamp(0., 1.),
                    b: (sb / sw).clamp(0., 1.),
                    a: 1.,
                },
                sw.min(1.),
            )
        } else {
            (AQUA, 0.)
        };

        // Filter openness & resonance from Filter 1 + Filter 2.
        let cutoff_bright = (0.55 * f.values[CUTOFF] + 0.45 * f.values[CUT2]).clamp(0., 1.);
        let res_spark = f.values[RES].max(f.values[RES2]).clamp(0., 1.);
        let pitch_lift = ((f.note - 36.) / 48.).clamp(0., 1.);
        let voice_rich = (f.voices as f32 / 6.).clamp(0., 1.);
        let orbit_dx = (f.orbit_xy[0] - 0.5) * 2.;
        let orbit_dy = (f.orbit_xy[1] - 0.5) * 2.;
        let lfo_a = (TAU * f.phase[0]).sin() * 0.5 + f.lfo[0] * 0.5;
        let lfo_b = (TAU * f.phase[1]).sin() * 0.5 + f.lfo[1] * 0.5;

        // Global dynamics influence.
        let comp_gr = (f.effects.reduction / 24.).clamp(0., 1.);
        let sc_gr = (f.effects.sc_reduction / 24.).clamp(0., 1.);
        let comp_squeeze = 1. - 0.22 * wet[COMP] * comp_gr;
        let sc_pump = (1. - 0.58 * wet[SC_COMP] * sc_gr).clamp(0.32, 1.);

        // Per-effect reactive pulse: quiet resting preview (~0.48) when silent,
        // surging strongly when audio & that specific effect's wet signal fire!
        let mut pulse = [0.; UNITS];
        let bright_gain = 0.78 + 0.34 * cutoff_bright + 0.14 * mod_wheel;
        for u in 0..UNITS {
            let fx_e = energy[u].max(sound * 0.68);
            let raw_p = 0.48 + 0.96 * fx_e + 0.32 * attack + 0.18 * voice_rich;
            pulse[u] = (raw_p * bright_gain * sc_pump).clamp(0.30, 1.85);
        }

        // Cross-effect couplings.
        let rev_del_synergy = (wet[REVERB] * wet[DELAY]).sqrt();
        let phaser_k = &f.values[effect(PHASER)..];
        let phase_lfo = (TAU * (f.effects.phases[PHASER] + 0.12 + 0.35 * phaser_k[0])).sin();
        let phase_hue = wet[PHASER] * (0.45 + 0.55 * phaser_k[1]);

        let chr_w = wet[CHORUS];
        let jch_w = wet[J_CHORUS];
        let chorus_split = (chr_w + jch_w).min(1.);
        let chorus_ink = if jch_w > chr_w {
            rack::COLORS[J_CHORUS]
        } else {
            rack::COLORS[CHORUS]
        };

        let flg_k = &f.values[effect(FLANGER)..];
        let flanger_comb = wet[FLANGER] * (0.4 + 0.6 * flg_k[1]);
        let shp_k = &f.values[effect(SHAPER)..];
        let shaper_heat = wet[SHAPER] * (0.4 + 0.6 * shp_k[0]) * (0.65 + 0.55 * energy[SHAPER]);

        let crowd = if sum_wet > 1.35 {
            (1.35 / sum_wet).sqrt()
        } else {
            1.
        };
        let light_boost = if light { 1.18 } else { 1. };

        Some(Self {
            wet,
            energy,
            pulse,
            sound,
            attack,
            stereo_tilt,
            scene_ink,
            scene_weight,
            cutoff_bright,
            res_spark,
            pitch_lift,
            voice_rich,
            orbit_dx,
            orbit_dy,
            lfo_a,
            lfo_b,
            mod_wheel,
            rev_del_synergy,
            phase_hue,
            phase_lfo,
            chorus_split,
            chorus_ink,
            flanger_comb,
            shaper_heat,
            sc_pump,
            comp_squeeze,
            crowd,
            light_boost,
            additive: !light,
        })
    }

    /// Tint any effect color with active scene palette, filter brightness, Phaser sweep,
    /// and Waveshaper overdrive heat so all active elements influence each other cohesively.
    fn harmonize(&self, base: Ink, phase_offset: f32) -> Ink {
        let mut col = if self.scene_weight > 0.05 {
            mix_ink(base, self.scene_ink, 0.24 * self.scene_weight)
        } else {
            base
        };
        if self.phase_hue > 0.02 {
            let sw = 0.5 + 0.5 * (self.phase_lfo * PI + phase_offset).sin();
            let ph_col = mix_ink(rack::COLORS[PHASER], SKY, sw);
            col = mix_ink(col, ph_col, (0.34 * self.phase_hue).min(0.38));
        }
        if self.shaper_heat > 0.02 {
            col = mix_ink(col, rack::COLORS[SHAPER], (0.28 * self.shaper_heat).min(0.32));
        }
        // Closed filter warms/deepens; open filter + high resonance brightens airily.
        if self.cutoff_bright < 0.45 {
            col = mix_ink(col, APRICOT, (0.45 - self.cutoff_bright) * 0.32);
        } else if self.res_spark > 0.25 {
            col = mix_ink(col, TEXT, 0.16 * self.res_spark * self.cutoff_bright);
        }
        col
    }

    /// Scale alpha cleanly for additive (dark) vs watercolor (light) compositing.
    fn alpha(&self, raw: f32, max_dark: f32) -> f32 {
        let mode_scale = if self.additive { 0.88 } else { self.light_boost };
        let cap = if self.additive { max_dark } else { (max_dark * 1.18).min(0.46) };
        (raw * self.crowd * mode_scale).clamp(0., cap)
    }
}

fn soft_blob(d: &mut Draw, cx: f32, cy: f32, rx: f32, ry: f32, angle: f32, color: Ink) {
    if rx <= 0.5 || ry <= 0.5 || color.a <= 1e-4 {
        return;
    }
    let sx = d.ox + (cx + d.offset_x) * d.s;
    let sy = d.oy + cy * d.s;
    let r = rx * d.s;
    let y_scale = (ry / rx).max(0.05);
    let col = d.color(color);
    let mut path = Path::new();
    path.circle(0., 0., r);
    let paint = Paint::radial_gradient(0., 0., 0., r, col, tint(col, 0.));
    d.c.save();
    d.c.translate(sx, sy);
    if angle.abs() > 1e-4 {
        d.c.rotate(angle);
    }
    d.c.scale(1., y_scale);
    d.c.fill_path(&path, &paint);
    d.c.restore();
}

fn soft_ellipse(d: &mut Draw, cx: f32, cy: f32, rx: f32, ry: f32, color: Ink) {
    soft_blob(d, cx, cy, rx, ry, 0., color);
}

#[expect(clippy::too_many_arguments)]
fn light_blob(
    d: &mut Draw,
    cx: f32,
    cy: f32,
    radius: f32,
    seed: f32,
    outer_col: Ink,
    core_col: Ink,
    alpha: f32,
    spark: f32,
) {
    if radius <= 1. || alpha <= 0.006 {
        return;
    }
    let angle = seed * 2.399_963;
    let aspect = 1.2 + 0.58 * (seed * 1.73).sin().abs();
    let rx = radius * aspect;
    let ry = radius / aspect.sqrt();
    soft_blob(d, cx, cy, rx, ry, angle, tint(outer_col, alpha * 0.72));

    let lobe_a = angle + 1.18;
    let off = radius * 0.36;
    soft_blob(
        d,
        cx + lobe_a.cos() * off,
        cy + lobe_a.sin() * off * 0.72,
        radius * 0.86,
        radius * 0.60,
        angle - 0.65,
        tint(outer_col, alpha * 0.56),
    );

    let core_a = (alpha * (0.76 + 0.32 * spark)).min(0.45);
    soft_blob(
        d,
        cx - angle.sin() * radius * 0.14,
        cy + angle.cos() * radius * 0.10,
        radius * (0.40 + 0.12 * spark),
        radius * (0.32 + 0.10 * spark),
        angle * 0.5,
        tint(core_col, core_a),
    );
}

impl Surface {
    /// Expansive, audio-reactive, optically additive ambient FX backdrop spanning
    /// the entire plugin canvas (header + behind all modules, gutters, and bottom strip).
    pub(super) fn effects_backdrop(&self, d: &mut Draw, f: &Frame) {
        let Some(amb) = Ambience::from_frame(f, d.light) else {
            return;
        };
        let fx_tab = tab(3);
        let fx_cx = fx_tab.0 + fx_tab.2 * 0.5;
        let fx_cy = fx_tab.1 + fx_tab.3 * 0.5;

        d.scissor(-LEFT, 0., SIZE.0, SIZE.1);
        d.c.save();
        if amb.additive {
            // In dark mode, overlapping blooms, delay blobs, and phase fields add light optically!
            d.c.global_composite_operation(CompositeOperation::Lighter);
        }

        self.draw_reverb_backdrop(d, f, &amb, fx_cx, fx_cy);
        self.draw_reverb_delay_patches(d, f, &amb, fx_cx);
        self.draw_spectral_backdrop(d, f, &amb, fx_cx, fx_cy);
        self.draw_vocoder_backdrop(d, f, &amb, fx_cy);
        self.draw_chorus_backdrop(d, f, &amb, fx_cx, fx_cy);
        self.draw_j_chorus_backdrop(d, f, &amb, fx_cx, fx_cy);
        self.draw_phaser_backdrop(d, f, &amb, fx_cx, fx_cy);
        self.draw_flanger_backdrop(d, f, &amb, fx_cx, fx_cy);
        self.draw_delay_backdrop(d, f, &amb, fx_cx, fx_cy);
        self.draw_shaper_backdrop(d, f, &amb, fx_cx, fx_cy);
        self.draw_dynamics_backdrop(d, f, &amb, fx_cx, fx_cy);
        self.draw_voice_fx_backdrop(d, f, &amb, fx_cx, fx_cy);

        d.c.restore();
        d.reset_scissor();
    }

    pub(super) fn effects_tab(&self, d: &mut Draw, r: Rect, f: &Frame, name: &str, on: bool) {
        let mid = r.0 + r.2 * 0.5;
        let cy = r.1 + r.3 * 0.5;
        let base_ink = if on { AQUA } else { TEXT };
        let prev_font = d.font;
        d.font = self.bold.get();
        let tw = d.text_width(name, LABEL_SIZE);
        let text_x = mid - 0.5 * tw;

        if let Some(amb) = Ambience::from_frame(f, d.light) {
            self.draw_reverb_button_core(d, f, &amb, name, text_x, mid, cy, tw, base_ink);
            self.draw_delay_button_core(d, f, &amb, mid, cy, tw);
            self.draw_flanger_button_core(d, f, &amb, name, text_x, mid, cy, tw);
            self.draw_phaser_button_core(d, f, &amb, name, text_x, mid, cy, tw);
            self.draw_chorus_button_core(d, f, &amb, name, text_x, mid, cy, tw);
            self.draw_j_chorus_button_core(d, f, &amb, name, text_x, cy);
            self.draw_shaper_button_core(d, f, &amb, name, text_x, mid, cy, tw);
            self.draw_dynamics_button_core(d, f, &amb, mid, cy, tw);

            let sc_duck = if amb.wet[SC_COMP] > ACTIVE_EPS {
                1. - 0.24 * amb.wet[SC_COMP] * (f.effects.sc_reduction / 24.).clamp(0., 1.)
            } else {
                1.
            };
            let main_ink = tint(base_ink, sc_duck);
            d.text_middle(text_x, cy, name, LABEL_SIZE, main_ink);

            if amb.wet[PHASER] > ACTIVE_EPS {
                let k = &f.values[effect(PHASER)..];
                let notch_x = mid + tw * 0.38 * ((k[2] - 0.5) * 0.85 + 0.72 * k[1] * amb.phase_lfo);
                let glint_a = amb.alpha(0.14 * amb.wet[PHASER] * amb.pulse[PHASER], 0.22);
                soft_ellipse(
                    d,
                    notch_x,
                    cy,
                    12. + 4. * amb.sound,
                    8.5 + 2. * amb.attack,
                    tint(
                        mix_ink(rack::COLORS[PHASER], SKY, 0.5 + 0.35 * amb.phase_lfo),
                        glint_a,
                    ),
                );
            }
        } else {
            d.text_middle(text_x, cy, name, LABEL_SIZE, base_ink);
        }

        d.font = prev_font;
        if on {
            d.rounded_rect(mid - 14., cy + 11., 28., 2., 1., AQUA);
        }
    }

    // -------------------------------------------------------------------------
    // Full-canvas backdrop layers (audio-reactive, patchy/pulsy, cross-coupled)
    // -------------------------------------------------------------------------

    fn draw_reverb_backdrop(&self, d: &mut Draw, f: &Frame, amb: &Ambience, fx_cx: f32, fx_cy: f32) {
        let w = amb.wet[REVERB];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(REVERB)..];
        let size = k[0];
        let decay = k[1];
        let damping = k[2];
        let width = k[3];
        let pre_delay = k[4];
        let p = amb.pulse[REVERB];
        let sq = amb.comp_squeeze;

        let warm = amb.harmonize(mix_ink(rack::COLORS[REVERB], GOLD, 0.25 * damping), 0.3);
        let air = amb.harmonize(mix_ink(rack::COLORS[REVERB], SKY, 0.45 * (1. - damping)), 1.9);
        let bloom_ink = mix_ink(air, warm, 0.42 + 0.48 * damping);

        // Orbit & stereo balance subtly steer the room bloom center.
        let cx_shift = amb.orbit_dx * 90. + amb.stereo_tilt * 115.;
        let pitch_y = (1. - amb.pitch_lift) * 65.;

        // Header horizon bloom breathing with live Reverb tail energy.
        let hdr_rx = (170. + 580. * (0.42 * size + 0.58 * width) + 90. * amb.energy[REVERB]) * sq;
        let hdr_ry = (52. + 150. * (0.45 * size + 0.55 * decay) + 40. * amb.attack) * sq;
        let hdr_a = amb.alpha(0.15 * w * p * (0.55 + 0.45 * decay), 0.24);
        soft_ellipse(
            d,
            fx_cx + cx_shift,
            fx_cy + 14. * pre_delay + 0.25 * pitch_y,
            hdr_rx,
            hdr_ry,
            tint(bloom_ink, hdr_a),
        );

        // Patchy, pulsy room pockets scattered around the interface (header edges, vertical
        // module gutters x~10 and x~880, outer side margins, and bottom keyboard strip).
        // Each pocket pulses on its own staggered wave driven by audio energy, LFO, and voices!
        let anchors: [(f32, f32, f32, f32); 7] = [
            (-LEFT + 95., 32., 0.75, 0.0),          // Left header / logo edge
            (SIZE.0 - LEFT - 120., 34., 0.80, 1.1), // Right header / output edge
            (10., 290., 0.90, 2.2),                 // Left-center module gutter
            (880., 340., 0.92, 3.3),                // Center-right module gutter
            (-LEFT + 18., 540., 0.72, 4.4),         // Far left margin
            (SIZE.0 - LEFT - 22., 510., 0.74, 5.2), // Far right margin
            (-LEFT + SIZE.0 * 0.5, SIZE.1 - 52., 1.0, 2.7), // Bottom strip behind keyboard
        ];
        let pocket_count = (4 + (decay * 3. + amb.voice_rich * 2.).round() as usize).min(anchors.len());
        let base_a = 0.13 * w * p * (0.40 + 0.60 * decay);
        for (idx, &(ax, ay, weight, ph)) in anchors.iter().take(pocket_count).enumerate() {
            // Pulsy wave driven by live reverb energy + LFO + chorus/phaser motion.
            let wave = 0.62
                + 0.38
                    * (ph
                        + TAU * (f.phase[0] * 0.8 + f.effects.phases[PHASER] * amb.wet[PHASER])
                        + amb.energy[REVERB] * 2.4
                        + amb.lfo_a * 1.4)
                        .sin();
            let px = ax + cx_shift * 0.45 + hash_signed(idx, 2.1 + width) * (35. + 45. * width);
            let py = ay + amb.orbit_dy * 48. + (pitch_y - 30.) * 0.5;
            let rad = (95. + 145. * size + 55. * amb.energy[REVERB]) * weight * sq;
            let col = if idx % 2 == 0 { air } else { warm };
            let a = amb.alpha(base_a * weight * wave, 0.22);
            soft_blob(
                d,
                px,
                py,
                rad * (1.15 + 0.3 * amb.chorus_split),
                rad * 0.78,
                hash_signed(idx, 6.4) * 0.6,
                tint(col, a),
            );
        }
    }

    /// Dedicated patchy/pulsy synergy layer when BOTH Reverb and Delay are active:
    /// Delay taps ignite glowing, irregular, pulsing light patches scattered around the
    /// header, module seams, and bottom strip — optically additive with both effects!
    fn draw_reverb_delay_patches(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        fx_cx: f32,
    ) {
        let syn = amb.rev_del_synergy;
        if syn <= 0.02 {
            return;
        }
        let dk = &f.values[effect(DELAY)..];
        let rk = &f.values[effect(REVERB)..];
        let time = dk[0];
        let feedback = dk[1];
        let ping_pong = dk[2];
        let rev_size = rk[0];
        let rev_decay = rk[1];
        let rev_width = rk[3];

        // Combined sound-driven pulse: surges hard when delay repeats feed into reverb tail!
        let syn_e = (0.55 * amb.energy[DELAY] + 0.45 * amb.energy[REVERB]).max(amb.sound * 0.7);
        let syn_pulse = (0.42 + 1.15 * syn_e + 0.35 * amb.attack) * amb.sc_pump;

        let patch_count = (6 + ((feedback + rev_decay) * 4.).round() as usize).min(13);
        let base_col = amb.harmonize(mix_ink(rack::COLORS[DELAY], rack::COLORS[REVERB], 0.5), 0.7);
        let hot_col = amb.harmonize(mix_ink(TEXT, rack::COLORS[REVERB], 0.45), 2.1);

        // Scatter patchy pulsing pockets across header, gutters, corners, and bottom strip.
        let zones: [(f32, f32); 13] = [
            (fx_cx - 180., 28.),
            (fx_cx + 210., 30.),
            (10., 145.),
            (880., 165.),
            (-LEFT + 110., 32.),
            (SIZE.0 - LEFT - 140., 34.),
            (10., 455.),
            (880., 480.),
            (fx_cx - 320., SIZE.1 - 46.),
            (fx_cx + 290., SIZE.1 - 44.),
            (-LEFT + 22., 340.),
            (SIZE.0 - LEFT - 22., 320.),
            (fx_cx, SIZE.1 - 38.),
        ];

        for (i, &(zx, zy)) in zones.iter().take(patch_count).enumerate() {
            // Staggered rhythmic pulse per patch: simulates delayed bursts blooming in reverb!
            let tap_phase = i as f32 * (0.72 + 1.3 * time)
                + TAU * (f.phase[0] + f.effects.phases[PHASER] * amb.wet[PHASER]);
            let beat = (0.5 + 0.5 * (tap_phase + syn_e * 3.8 + amb.lfo_b * 1.6).sin()).powf(1.4);
            // At idle, beat still varies organically across patches so the interface feels patchy.
            let patch_gain = (0.28 + 0.72 * beat) * (0.72 + 0.28 * hash_signed(i, 3.1).abs());

            let px = zx
                + hash_signed(i, 1.7 + time * 4.3) * (36. + 64. * (0.4 + 0.6 * rev_width))
                + amb.stereo_tilt * (35. + 55. * ping_pong) * if i % 2 == 0 { 1. } else { -1. }
                + amb.orbit_dx * 42.;
            let py = zy
                + hash_signed(i, 5.2 + rev_decay * 3.1) * if zy < 60. { 14. } else { 52. }
                + amb.orbit_dy * 32.;

            let rad = (34. + 52. * (0.45 * rev_size + 0.55 * time) + 34. * syn_e * beat)
                * if zy > 64. { 1.55 } else { 0.85 }
                * amb.comp_squeeze;
            let a = amb.alpha(0.20 * syn * syn_pulse * patch_gain, 0.28);
            let outer = if i % 2 == 0 {
                mix_ink(base_col, rack::COLORS[DELAY], 0.35)
            } else {
                mix_ink(base_col, rack::COLORS[REVERB], 0.35)
            };
            light_blob(
                d,
                px,
                py,
                rad,
                i as f32 * 2.13 + time * 3.7 + rev_size * 2.1,
                outer,
                hot_col,
                a,
                (amb.res_spark + syn_e * 0.6).min(1.),
            );
        }
    }

    fn draw_delay_backdrop(&self, d: &mut Draw, f: &Frame, amb: &Ambience, fx_cx: f32, fx_cy: f32) {
        let w = amb.wet[DELAY];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(DELAY)..];
        let time = k[0];
        let feedback = k[1];
        let ping_pong = k[2];
        let low_cut = k[3];
        let high_cut = k[4];
        let p = amb.pulse[DELAY];
        let rev_w = amb.wet[REVERB];
        let rev_size = f.values[effect(REVERB)];

        let bright_col = amb.harmonize(mix_ink(rack::COLORS[DELAY], TEXT, 0.24 * high_cut), 0.4);
        let warm_col = amb.harmonize(
            mix_ink(rack::COLORS[DELAY], APRICOT, 0.50 * (1. - high_cut)),
            1.7,
        );
        // Reverb smears and enlarges Delay's light blobs; low_cut trims size.
        let size_scale = (1.18 - 0.38 * low_cut) * (1. + 0.55 * rev_w * (0.35 + 0.65 * rev_size));
        let decay_rate = 0.54 + 0.40 * feedback + 0.04 * rev_w;
        let taps = (5 + (feedback * 11. + amb.voice_rich * 2.).round() as usize).min(16);
        let step_x = (64. + 135. * time) * amb.comp_squeeze;

        for tap in (1..=taps).rev() {
            let t = tap as f32;
            let gain = decay_rate.powi(tap as i32 - 1);
            // Each echo tap pulses dynamically on a travelling wave synced to audio + delay energy!
            let travel = 0.62
                + 0.38
                    * (t * (0.85 + 1.4 * time)
                        - amb.energy[DELAY] * 4.5
                        - TAU * f.phase[0]
                        + amb.lfo_a * 1.8)
                        .cos();
            let alpha = amb.alpha(0.28 * w * p * gain * travel, 0.36);
            if alpha < 0.012 {
                continue;
            }
            let jitter_x = hash_signed(tap, 1.3 + time * 3.7) * (28. + 52. * time);
            let jitter_y = hash_signed(tap, 4.9 + feedback * 2.9);

            let pong_sign = if tap % 2 == 1 { 1. } else { -1. };
            let pong_rank = ((tap + 1) / 2) as f32;
            let mono_x = fx_cx + t * step_x * 0.72 + jitter_x + amb.stereo_tilt * 95.;
            let pong_x = fx_cx
                + pong_sign * (52. + pong_rank * step_x * 0.90)
                + jitter_x * 0.85
                + amb.stereo_tilt * 65. * pong_sign;
            let raw_x = mono_x * (1. - ping_pong) + pong_x * ping_pong + amb.orbit_dx * 65.;

            let min_x = -LEFT + 32.;
            let max_x = SIZE.0 - LEFT - 32.;
            let span_x = max_x - min_x;
            let wrapped = (raw_x - min_x).rem_euclid(span_x * 2.);
            let cx = if wrapped <= span_x {
                min_x + wrapped
            } else {
                max_x - (wrapped - span_x)
            };

            // Keep an expressive cluster across the full header while deeper blobs drift down
            // behind the modules, vertical gutters, and bottom strip.
            let in_header = tap <= 6 || tap % 3 == 1;
            let cy = if in_header {
                (fx_cy + jitter_y * (14. + 12. * ping_pong) - amb.pitch_lift * 6.).clamp(6., 58.)
            } else {
                let depth_frac = ((t - 2.) / (taps as f32 + 1.)).clamp(0., 1.);
                let band_y = 95. + depth_frac * (SIZE.1 - 110.) * (0.55 + 0.45 * feedback);
                (band_y + jitter_y * (48. + 70. * time) + (0.5 - amb.pitch_lift) * 45. + amb.orbit_dy * 38.)
                    .clamp(68., SIZE.1 - 14.)
            };

            let base_r = (24. + 24. * (0.45 + 0.55 * time) + 14. * amb.energy[DELAY] * travel)
                * size_scale
                * (0.70 + 0.42 * (0.5 + 0.5 * hash_signed(tap, 9.1)))
                * (0.56 + 0.44 * gain);
            let radius = if cy > 66. { base_r * 2.25 } else { base_r };

            let tone_t = ((t - 1.) / 9.).clamp(0., 1.);
            let outer = mix_ink(bright_col, warm_col, 0.25 + 0.65 * tone_t);
            let core = mix_ink(TEXT, bright_col, 0.40 + 0.40 * tone_t);
            let spark = (amb.res_spark * 0.65 + amb.energy[DELAY] * 0.55).min(1.);
            light_blob(
                d,
                cx,
                cy,
                radius,
                t * 1.37 + time * 4.1 + ping_pong * 2.3 + amb.lfo_b * 0.4,
                outer,
                core,
                alpha,
                spark,
            );

            // Cross-effect coupling: Chorus / J Chorus splits Delay blobs into stereo twins!
            if amb.chorus_split > 0.08 && tap <= 8 {
                let split = (10. + 22. * amb.chorus_split) * (0.7 + 0.3 * amb.phase_lfo.abs());
                soft_blob(
                    d,
                    cx + pong_sign * split,
                    cy - 3. * pong_sign,
                    radius * 0.68,
                    radius * 0.52,
                    t * 0.7,
                    tint(amb.chorus_ink, alpha * 0.42 * amb.chorus_split),
                );
            }
            // Cross-effect coupling: Flanger adds a tight rose comb halo to near Delay blobs!
            if amb.flanger_comb > 0.08 && tap <= 6 {
                let flg_dx = (5. + 12. * amb.flanger_comb) * (TAU * f.effects.phases[FLANGER]).sin();
                soft_ellipse(
                    d,
                    cx + flg_dx,
                    cy,
                    radius * 0.55,
                    radius * 0.35,
                    tint(rack::COLORS[FLANGER], alpha * 0.38 * amb.flanger_comb),
                );
            }
        }
    }

    fn draw_phaser_backdrop(&self, d: &mut Draw, f: &Frame, amb: &Ambience, fx_cx: f32, fx_cy: f32) {
        let w = amb.wet[PHASER];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(PHASER)..];
        let rate = k[0];
        let sweep = k[1];
        let center = k[2];
        let phase_spread = k[3];
        let resonance = k[4];
        let phase = f.effects.phases[PHASER];
        let p = amb.pulse[PHASER];

        let bands = (3 + (rate * 4. + amb.voice_rich * 1.5).round() as usize).min(7);
        let span = (420. + 520. * (0.35 * rate + 0.65 * sweep)) * amb.comp_squeeze;
        let focus_x = fx_cx + (center - 0.5) * 420. + amb.orbit_dx * 85. + amb.stereo_tilt * 90.;
        let lobe_sep = 28. + 74. * phase_spread + 24. * amb.chorus_split;
        let base_a = amb.alpha(0.14 * w * p * (0.5 + 0.5 * resonance), 0.23);

        for i in 0..bands {
            let u = if bands == 1 {
                0.5
            } else {
                i as f32 / (bands - 1) as f32
            };
            let drift = (TAU * (phase + u * (0.7 + 1.1 * rate))).sin();
            let bx = focus_x + (u - 0.5) * 2. * span + drift * (48. + 95. * sweep);
            let by = fx_cy
                + (0.5 + 0.5 * (TAU * (phase + u * 1.3)).cos()) * (38. + 420. * sweep)
                + (0.5 - amb.pitch_lift) * 35.;
            let rx = 85. + 95. * (1. - 0.35 * rate) + 55. * sweep + 28. * amb.energy[PHASER];
            let ry = 36. + 105. * (0.4 + 0.6 * sweep) + 24. * amb.attack;
            let tilt = 0.28 + 0.35 * phase_spread + 0.25 * amb.stereo_tilt;
            let env = (PI * (0.1 + 0.8 * u)).sin();
            soft_blob(
                d,
                bx - lobe_sep * 0.5,
                by,
                rx,
                ry,
                tilt,
                tint(amb.harmonize(rack::COLORS[PHASER], u * 2.), base_a * env),
            );
            soft_blob(
                d,
                bx + lobe_sep * 0.5,
                by + 12. * phase_spread,
                rx * 0.94,
                ry * 0.94,
                -tilt,
                tint(amb.harmonize(SKY, u * 2. + 1.2), base_a * 0.88 * env),
            );
        }

        // Flowing full-header sinusoidal interference ribbons responding to rate, sweep, resonance & audio!
        let left = -LEFT + 20.;
        let width = SIZE.0 - 40.;
        let cycles = 1.8 + 4.8 * rate + 1.2 * center;
        let amp = (6. + 14. * sweep + 6. * amb.energy[PHASER] + 4. * amb.mod_wheel)
            * (0.5 + 0.5 * resonance);
        for side in 0..2 {
            let shift = TAU * phase + side as f32 * PI * (0.45 + 0.55 * phase_spread);
            let pts: [_; 65] = std::array::from_fn(|i| {
                let u = i as f32 / 64.;
                let x = left + width * u;
                let env = (PI * u).sin();
                let y = fx_cy + (TAU * cycles * u + shift).sin() * amp * env;
                (x, y)
            });
            let col = if side == 0 { rack::COLORS[PHASER] } else { SKY };
            let a = amb.alpha((if side == 0 { 0.14 } else { 0.12 }) * w * p, 0.22);
            d.poly(&pts, tint(col, a), 1.25 + 0.4 * amb.energy[PHASER]);
        }
    }

    fn draw_flanger_backdrop(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        fx_cx: f32,
        fx_cy: f32,
    ) {
        let w = amb.wet[FLANGER];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(FLANGER)..];
        let rate = k[0];
        let excursion = k[1];
        let comb_delay = k[2];
        let phase_spread = k[3];
        let regen = k[4];
        let phase = f.effects.phases[FLANGER];
        let p = amb.pulse[FLANGER];

        let ripples = (4 + (rate * 5. + comb_delay * 3.).round() as usize).min(11);
        let span = (260. + 520. * (0.45 * excursion + 0.55 * rate)) * amb.comp_squeeze;
        let lfo = (TAU * (phase + 0.08)).sin();
        let base_a = amb.alpha(0.13 * w * p * (0.45 + 0.55 * regen.abs()), 0.22);
        for i in 0..ripples {
            let u = (i as f32 + 0.5) / ripples as f32;
            let env = (PI * u).sin();
            let offset = (u - 0.5) * 2. * span + lfo * (45. + 85. * excursion) + amb.stereo_tilt * 70.;
            let cx = fx_cx + offset;
            let cy = fx_cy
                + 10.
                + (u - 0.5).abs() * (140. * excursion)
                + phase_spread * 28. * (i % 2) as f32;
            let col = if i % 2 == 0 {
                amb.harmonize(rack::COLORS[FLANGER], u * 3.)
            } else {
                amb.harmonize(mix_ink(rack::COLORS[FLANGER], SKY, 0.35), u * 3. + 1.)
            };
            soft_blob(
                d,
                cx,
                cy,
                26. + 32. * comb_delay + 12. * amb.energy[FLANGER],
                32. + 84. * excursion + 24. * amb.attack,
                0.32 * if i % 2 == 0 { 1. } else { -1. },
                tint(col, base_a * env),
            );
        }
    }

    fn draw_chorus_backdrop(&self, d: &mut Draw, f: &Frame, amb: &Ambience, fx_cx: f32, fx_cy: f32) {
        let w = amb.wet[CHORUS];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(CHORUS)..];
        let rate = k[0];
        let depth = k[1];
        let tap_delay = k[2];
        let stereo = k[3];
        let feedback = k[4];
        let p_l = f.effects.phases[CHORUS];
        let p_r = p_l + 0.5 * stereo;
        let p = amb.pulse[CHORUS];

        let pairs = (2 + (rate * 2. + feedback * 2.).round() as usize).min(5);
        let max_spread = (150. + 520. * (0.3 * tap_delay + 0.7 * stereo)) * amb.comp_squeeze;
        let a = amb.alpha(0.13 * w * p * (0.5 + 0.5 * depth), 0.21);

        for i in 0..pairs {
            let frac = (i as f32 + 1.) / pairs as f32;
            let orbit = TAU * (p_l + frac * (0.35 + 0.85 * rate));
            let orbit_r = TAU * (p_r + frac * (0.35 + 0.85 * rate));
            let dx = max_spread * frac;
            let drop = (frac * frac) * (65. + 280. * depth);
            let rx = 110. + 130. * (0.4 + 0.6 * depth) + 32. * amb.energy[CHORUS];
            let ry = 42. + 100. * (0.35 + 0.65 * depth) + 22. * amb.attack;
            let fade = 1. - 0.50 * (frac - 1. / pairs as f32).max(0.);

            soft_blob(
                d,
                fx_cx - dx + orbit.cos() * (22. + 42. * depth) + amb.orbit_dx * 50.,
                fx_cy + drop + orbit.sin() * (14. + 30. * depth),
                rx,
                ry,
                -0.18,
                tint(amb.harmonize(rack::COLORS[CHORUS], frac), a * fade),
            );
            soft_blob(
                d,
                fx_cx + dx * 0.88 + orbit_r.cos() * (22. + 42. * depth) + amb.orbit_dx * 50.,
                fx_cy + drop * 0.92 + orbit_r.sin() * (14. + 30. * depth),
                rx,
                ry,
                0.18,
                tint(
                    amb.harmonize(mix_ink(rack::COLORS[CHORUS], SKY, 0.42), frac + 1.4),
                    a * fade * 0.92,
                ),
            );
        }
    }

    fn draw_j_chorus_backdrop(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        fx_cx: f32,
        fx_cy: f32,
    ) {
        let w = amb.wet[J_CHORUS];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(J_CHORUS)..];
        let mode = (scale(J_CHORUS, 0, k[0]) as usize).min(2);
        let rate = k[1];
        let depth = k[2];
        let width = k[3];
        let noise = k[4];
        let delays = j_sweep(mode, f.effects.j_phase, scale(J_CHORUS, 2, depth));
        let mod_l = (delays[0] * 0.25).clamp(-1., 1.);
        let mod_r = (delays[1] * 0.25).clamp(-1., 1.);
        let p = amb.pulse[J_CHORUS];

        let ink = amb.harmonize(rack::COLORS[J_CHORUS], 0.5);
        let mode_gain = [0.78, 1.0, 1.15][mode];
        let span = (170. + 480. * width) * mode_gain * amb.comp_squeeze;
        let a = amb.alpha(0.14 * w * p * mode_gain, 0.22);

        soft_blob(
            d,
            fx_cx - span * (0.72 + 0.16 * mod_l) + amb.orbit_dx * 55.,
            fx_cy + 16. + 130. * depth,
            195. + 225. * width + 36. * amb.energy[J_CHORUS],
            72. + 150. * depth + 24. * amb.attack,
            -0.12 - 0.15 * rate,
            tint(ink, a),
        );
        soft_blob(
            d,
            fx_cx + span * 0.78 * (0.72 + 0.16 * mod_r) + amb.orbit_dx * 55.,
            fx_cy + 16. + 130. * depth,
            195. + 225. * width + 36. * amb.energy[J_CHORUS],
            72. + 150. * depth + 24. * amb.attack,
            0.12 + 0.15 * rate,
            tint(mix_ink(ink, TEXT, 0.18), a * 0.92),
        );
        if mode == 2 {
            let canvas_mid = -LEFT + SIZE.0 * 0.5;
            soft_ellipse(
                d,
                canvas_mid + (mod_l - mod_r) * 120. + amb.stereo_tilt * 80.,
                fx_cy + 4.,
                340. + 300. * width,
                46. + 36. * rate,
                tint(ink, a * 0.62),
            );
        }
        if noise > 0.08 {
            let speck_a = amb.alpha(0.18 * w * noise * (0.6 + 0.6 * amb.sound), 0.24);
            for i in 0..14 {
                let u = 0.5 + 0.5 * hash_signed(i, 7.1 + rate * 2.3 + amb.lfo_a * 0.2);
                let v = 0.5 + 0.5 * hash_signed(i, 3.7 + mode as f32);
                let sx = -LEFT + 40. + u * (SIZE.0 - 80.);
                let sy = 6. + v * 48.;
                soft_ellipse(d, sx, sy, 6. + 8. * v, 3.5 + 4. * u, tint(ink, speck_a));
            }
        }
    }

    fn draw_vocoder_backdrop(&self, d: &mut Draw, f: &Frame, amb: &Ambience, fx_cy: f32) {
        let w = amb.wet[VOCODER];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(VOCODER)..];
        let formant = k[0];
        let live = f.effects.vocoder_bands.iter().copied().fold(0.0f32, f32::max) > 0.02;
        let cols = 16usize;
        let span = SIZE.0 - 120.;
        let x0 = -LEFT + 60.;
        let a = amb.alpha(0.11 * w * amb.pulse[VOCODER], 0.18);
        let ink = amb.harmonize(rack::COLORS[VOCODER], 0.8);
        for i in 0..cols {
            let u = i as f32 / (cols - 1) as f32;
            let level = if live {
                f.effects.vocoder_bands[(i * BANDS / cols).min(BANDS - 1)].clamp(0.12, 1.)
            } else {
                let peak = ((u - (0.2 + 0.6 * formant)) * 4.5).cos().max(0.);
                0.25 + 0.75 * (PI * u).sin() * (0.4 + 0.6 * peak)
            };
            let px = x0 + u * span;
            soft_ellipse(
                d,
                px,
                fx_cy + 12.,
                26.,
                26. + 125. * level,
                tint(ink, a * level),
            );
        }
    }

    fn draw_spectral_backdrop(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        fx_cx: f32,
        fx_cy: f32,
    ) {
        let w = amb.wet[SPECTRAL];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(SPECTRAL)..];
        let tilt = k[1];
        let smooth = k[4];
        let live = f.effects.spectral_bands.iter().copied().fold(0.0f32, f32::max) > 0.02;
        let a = amb.alpha(0.13 * w * amb.pulse[SPECTRAL], 0.20);
        for idx in 0..4 {
            let band = if live {
                f.effects.spectral_bands[idx * 5 + 2].clamp(0.25, 1.)
            } else {
                0.55 + 0.45 * (1. - ((idx as f32 / 3.) - tilt).abs()).clamp(0., 1.)
            };
            let col = amb.harmonize(
                mix_ink(
                    rack::COLORS[SPECTRAL],
                    SKY,
                    (idx as f32 * 0.28 + tilt * 0.35).clamp(0., 1.),
                ),
                idx as f32,
            );
            let y = fx_cy + idx as f32 * (34. + 150. * smooth);
            let x = fx_cx + (idx as f32 - 1.5) * (160. + 90. * tilt) + amb.orbit_dx * 65.;
            soft_blob(
                d,
                x,
                y,
                260. + 240. * (0.5 + 0.5 * smooth),
                24. + 58. * band,
                (idx as f32 - 1.5) * 0.06,
                tint(col, a * band),
            );
        }
    }

    fn draw_shaper_backdrop(&self, d: &mut Draw, f: &Frame, amb: &Ambience, fx_cx: f32, fx_cy: f32) {
        let w = amb.wet[SHAPER];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(SHAPER)..];
        let drive = 0.45 + 0.55 * k[0];
        let asym = (k[2] - 0.5) * 260.;
        let crush = k[3];
        let ink = amb.harmonize(rack::COLORS[SHAPER], 0.2);
        let a = amb.alpha(0.13 * w * drive * amb.pulse[SHAPER], 0.21);
        soft_ellipse(
            d,
            fx_cx + asym + amb.stereo_tilt * 70.,
            fx_cy + 8.,
            240. + 320. * k[0] + 65. * amb.energy[SHAPER],
            52. + 95. * k[0] + 24. * amb.attack,
            tint(ink, a),
        );
        if crush > 0.05 {
            let ca = amb.alpha(0.10 * w * crush * amb.pulse[SHAPER], 0.16);
            let segs = [
                ((-LEFT + 24., 14.), (SIZE.0 - LEFT - 24., 14.)),
                ((-LEFT + 80., 30.), (SIZE.0 - LEFT - 80., 30.)),
                ((-LEFT + 40., 46.), (SIZE.0 - LEFT - 40., 46.)),
            ];
            d.stroke_segments(&segs, tint(ink, ca), 1.0);
        }
    }

    fn draw_dynamics_backdrop(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        fx_cx: f32,
        fx_cy: f32,
    ) {
        let comp_w = amb.wet[COMP];
        if comp_w > ACTIVE_EPS {
            let gr = (f.effects.reduction / 24.).clamp(0., 1.);
            let a = amb.alpha((0.09 + 0.10 * gr) * comp_w, 0.17);
            soft_ellipse(
                d,
                fx_cx,
                fx_cy,
                220. - 55. * gr,
                42. - 8. * gr,
                tint(rack::COLORS[COMP], a),
            );
        }
        let sc_w = amb.wet[SC_COMP];
        if sc_w > ACTIVE_EPS {
            let sc_gr = (f.effects.sc_reduction / 24.).clamp(0., 1.);
            let a = amb.alpha((0.10 + 0.14 * sc_gr) * sc_w * amb.sc_pump, 0.18);
            soft_ellipse(
                d,
                fx_cx,
                fx_cy + 10.,
                260. + 180. * (1. - sc_gr),
                48.,
                tint(rack::COLORS[SC_COMP], a),
            );
        }
    }

    // -------------------------------------------------------------------------
    // Focused Effects-button layers (right behind the "Effects" header label)
    // -------------------------------------------------------------------------

    #[expect(clippy::too_many_arguments)]
    fn draw_reverb_button_core(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        name: &str,
        text_x: f32,
        mid: f32,
        cy: f32,
        tw: f32,
        base_ink: Ink,
    ) {
        let w = amb.wet[REVERB];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(REVERB)..];
        let size = k[0];
        let decay = k[1];
        let damping = k[2];
        let p = amb.pulse[REVERB];
        let bloom_ink = amb.harmonize(
            mix_ink(
                mix_ink(rack::COLORS[REVERB], SKY, 0.28 * (1. - damping)),
                base_ink,
                0.22,
            ),
            0.2,
        );
        let inner_a = amb.alpha(0.14 * w * p, 0.22);
        soft_ellipse(
            d,
            mid,
            cy,
            tw * 0.58 + 8. + 10. * size + 8. * amb.energy[REVERB],
            10. + 4. * decay + 3. * amb.attack,
            tint(mix_ink(bloom_ink, base_ink, 0.4), inner_a),
        );
        let halo_a = amb.alpha(0.065 * w * p * (0.6 + 0.4 * size), 0.12);
        let halo_ink = tint(bloom_ink, halo_a);
        let spread = 1.1 + 1.1 * size + 0.6 * amb.energy[REVERB];
        for (dx, dy) in [
            (-spread, -0.55),
            (spread, -0.55),
            (-spread, 0.55),
            (spread, 0.55),
        ] {
            d.text_middle(text_x + dx, cy + dy, name, LABEL_SIZE, halo_ink);
        }
    }

    fn draw_delay_button_core(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        mid: f32,
        cy: f32,
        tw: f32,
    ) {
        let w = amb.wet[DELAY];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(DELAY)..];
        let time = k[0];
        let ping_pong = k[2];
        let high_cut = k[4];
        let p = amb.pulse[DELAY];
        let ink = amb.harmonize(
            mix_ink(rack::COLORS[DELAY], APRICOT, 0.35 * (1. - high_cut)),
            0.5,
        );
        let core = mix_ink(TEXT, ink, 0.42);
        let a = amb.alpha(0.22 * w * p, 0.32);
        let rev_boost = 1. + 0.45 * amb.rev_del_synergy;
        light_blob(
            d,
            mid + (tw * 0.22 + 8. * time) * (1. - 0.5 * ping_pong),
            cy - 1.5,
            (13. + 6. * time + 4. * amb.energy[DELAY]) * rev_boost,
            2.1 + time * 3.1,
            ink,
            core,
            a,
            amb.res_spark,
        );
        if ping_pong > 0.15 {
            light_blob(
                d,
                mid - (tw * 0.28 + 10. * time) * ping_pong,
                cy + 2.0,
                (10. + 5. * time + 3. * amb.energy[DELAY]) * rev_boost,
                5.4 + ping_pong * 2.7,
                ink,
                core,
                a * 0.78 * ping_pong,
                amb.res_spark,
            );
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn draw_phaser_button_core(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        name: &str,
        text_x: f32,
        mid: f32,
        cy: f32,
        tw: f32,
    ) {
        let w = amb.wet[PHASER];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(PHASER)..];
        let sweep = k[1];
        let center = k[2];
        let phase_spread = k[3];
        let p = amb.pulse[PHASER];

        let shift = (1.2 + 2.2 * sweep + 0.8 * amb.energy[PHASER]) * (0.65 + 0.35 * amb.phase_lfo.abs());
        let tilt_y = 0.45 + 0.75 * phase_spread;
        let ghost_a = amb.alpha(0.24 * w * p, 0.34);
        d.text_middle(
            text_x - shift,
            cy - tilt_y,
            name,
            LABEL_SIZE,
            tint(rack::COLORS[PHASER], ghost_a),
        );
        d.text_middle(
            text_x + shift,
            cy + tilt_y,
            name,
            LABEL_SIZE,
            tint(SKY, ghost_a * 0.92),
        );

        let sweep_x = mid + tw * 0.38 * ((center - 0.5) * 0.85 + 0.7 * sweep * amb.phase_lfo);
        let a = amb.alpha(0.14 * w * p, 0.22);
        soft_ellipse(d, sweep_x, cy, 18., 11., tint(rack::COLORS[PHASER], a));
    }

    #[expect(clippy::too_many_arguments)]
    fn draw_flanger_button_core(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        name: &str,
        text_x: f32,
        mid: f32,
        cy: f32,
        tw: f32,
    ) {
        let w = amb.wet[FLANGER];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(FLANGER)..];
        let rate = k[0];
        let excursion = k[1];
        let comb_delay = k[2];
        let regen = k[4];
        let p = amb.pulse[FLANGER];
        let lfo = (TAU * (f.effects.phases[FLANGER] + 0.08 + 0.28 * rate)).sin();

        let sheen_a = amb.alpha(0.12 * w * p * (0.55 + 0.45 * regen.abs()), 0.20);
        soft_ellipse(
            d,
            mid + lfo * (5. + 7. * excursion),
            cy,
            tw * 0.6 + 8.,
            9.,
            tint(rack::COLORS[FLANGER], sheen_a),
        );

        let step = (1.35 + 1.9 * (0.35 + 0.65 * excursion) * (0.65 + 0.35 * comb_delay))
            * (0.65 + 0.35 * lfo);
        let base_a = amb.alpha(0.25 * w * p, 0.34);
        let regen_decay = 0.45 + 0.38 * regen.abs();
        for tap in [2, 1] {
            let a = base_a * regen_decay.powi(tap - 1);
            let dx = step * tap as f32;
            d.text_middle(
                text_x + dx,
                cy - 0.35 * tap as f32,
                name,
                LABEL_SIZE,
                tint(rack::COLORS[FLANGER], a),
            );
            d.text_middle(
                text_x - dx * 0.72,
                cy + 0.35 * tap as f32,
                name,
                LABEL_SIZE,
                tint(mix_ink(rack::COLORS[FLANGER], SKY, 0.25), a * 0.72),
            );
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn draw_chorus_button_core(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        name: &str,
        text_x: f32,
        mid: f32,
        cy: f32,
        tw: f32,
    ) {
        let w = amb.wet[CHORUS];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(CHORUS)..];
        let rate = k[0];
        let depth = k[1];
        let stereo = k[3];
        let p_l = f.effects.phases[CHORUS] + 0.22 * rate;
        let p_r = p_l + 0.5 * stereo;
        let p = amb.pulse[CHORUS];

        let spread_x = (1.6 + 3.2 * (0.35 + 0.65 * stereo) * (0.55 + 0.45 * depth))
            * (1. + 0.22 * amb.energy[CHORUS]);
        let spread_y = 0.75 + 1.55 * (0.4 + 0.6 * depth);
        let dx_l = -spread_x * (0.72 + 0.28 * (TAU * p_l).cos());
        let dy_l = -spread_y * (0.65 + 0.35 * (TAU * p_l + 0.9).sin());
        let dx_r = spread_x * (0.72 + 0.28 * (TAU * p_r).cos());
        let dy_r = spread_y * (0.65 + 0.35 * (TAU * p_r + 0.9).sin());

        let glow_a = amb.alpha(0.09 * w * p, 0.15);
        let wing = tw * 0.34 + 6. * stereo;
        soft_ellipse(d, mid - wing, cy, 20., 10., tint(rack::COLORS[CHORUS], glow_a));
        soft_ellipse(
            d,
            mid + wing,
            cy,
            20.,
            10.,
            tint(mix_ink(rack::COLORS[CHORUS], SKY, 0.35), glow_a),
        );

        let a = amb.alpha(0.26 * w * p, 0.35);
        d.text_middle(
            text_x + dx_l,
            cy + dy_l,
            name,
            LABEL_SIZE,
            tint(rack::COLORS[CHORUS], a),
        );
        d.text_middle(
            text_x + dx_r,
            cy + dy_r,
            name,
            LABEL_SIZE,
            tint(mix_ink(rack::COLORS[CHORUS], SKY, 0.38), a * 0.92),
        );
    }

    #[expect(clippy::too_many_arguments)]
    fn draw_j_chorus_button_core(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        name: &str,
        text_x: f32,
        cy: f32,
    ) {
        let w = amb.wet[J_CHORUS];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(J_CHORUS)..];
        let mode = (scale(J_CHORUS, 0, k[0]) as usize).min(2);
        let rate = k[1];
        let width = k[3];
        let p = amb.pulse[J_CHORUS];
        let delays = j_sweep(mode, f.effects.j_phase + 0.18 * rate, scale(J_CHORUS, 2, k[2]));
        let mod_l = (delays[0] * 0.25).clamp(-1., 1.);
        let mod_r = (delays[1] * 0.25).clamp(-1., 1.);
        let base_dx =
            (1.8 + 3.2 * width) * [0.75, 1.05, 1.15][mode] * (1. + 0.2 * amb.energy[J_CHORUS]);
        let a = amb.alpha(0.26 * w * p, 0.35);
        let ink = rack::COLORS[J_CHORUS];

        d.text_middle(
            text_x - base_dx * (0.8 + 0.2 * mod_l),
            cy - 0.55 * (0.5 + 0.5 * mod_l),
            name,
            LABEL_SIZE,
            tint(ink, a),
        );
        d.text_middle(
            text_x + base_dx * (0.8 + 0.2 * mod_r),
            cy + 0.55 * (0.5 + 0.5 * mod_r),
            name,
            LABEL_SIZE,
            tint(ink, a * 0.92),
        );
        if mode == 2 {
            let inner = base_dx * 0.48;
            d.text_middle(text_x - inner, cy + 0.6, name, LABEL_SIZE, tint(ink, a * 0.55));
            d.text_middle(text_x + inner, cy - 0.6, name, LABEL_SIZE, tint(ink, a * 0.55));
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn draw_shaper_button_core(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        name: &str,
        text_x: f32,
        mid: f32,
        cy: f32,
        tw: f32,
    ) {
        let w = amb.wet[SHAPER];
        if w <= ACTIVE_EPS {
            return;
        }
        let k = &f.values[effect(SHAPER)..];
        let drive = 0.45 + 0.55 * k[0];
        let bias = (k[1] - 0.5) * 1.4;
        let asym = 0.85 + 0.95 * k[2] + 0.5 * amb.energy[SHAPER];
        let crush = k[3];
        let p = amb.pulse[SHAPER];
        let ink = rack::COLORS[SHAPER];
        let a = amb.alpha(0.24 * w * drive * p, 0.34);
        d.text_middle(text_x + asym, cy - bias, name, LABEL_SIZE, tint(ink, a));
        if crush > 0.05 {
            let ca = amb.alpha(0.17 * w * crush * p, 0.25);
            let span = tw * 0.54;
            let segs = [
                ((mid - span, cy - 4.5), (mid + span * 0.85, cy - 4.5)),
                ((mid - span * 0.8, cy + 0.5), (mid + span, cy + 0.5)),
                ((mid - span * 0.9, cy + 5.0), (mid + span * 0.7, cy + 5.0)),
            ];
            d.stroke_segments(&segs, tint(ink, ca), 1.0);
        }
    }

    /// Ambient backdrop layers for Pad Halo, Vintage, Sympathy, and Sustainer.
    fn draw_voice_fx_backdrop(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        fx_cx: f32,
        fx_cy: f32,
    ) {
        let c = f.effects.coupling;
        if amb.wet[PAD_HALO] > ACTIVE_EPS {
            let w = amb.wet[PAD_HALO];
            let a = amb.alpha((0.08 + 0.10 * amb.pulse[PAD_HALO]) * w, 0.20);
            let drift = (c.halo_phase * TAU).sin() * 28.;
            soft_ellipse(d, fx_cx - 120. + drift, fx_cy + 140., 210., 130., tint(AQUA, a));
            soft_ellipse(d, fx_cx + 120. - drift, fx_cy + 150., 210., 130., tint(IRIS, a));
        }
        if amb.wet[VINTAGE] > ACTIVE_EPS {
            let w = amb.wet[VINTAGE];
            let a = amb.alpha((0.07 + 0.08 * amb.pulse[VINTAGE]) * w, 0.18);
            let col = amb.harmonize(rack::COLORS[VINTAGE], 0.4);
            soft_ellipse(
                d,
                fx_cx + c.vintage_drift * 36.,
                fx_cy + 210.,
                280.,
                170.,
                tint(col, a),
            );
        }
        if amb.wet[SYMPATHY] > ACTIVE_EPS {
            let w = amb.wet[SYMPATHY];
            let a = amb.alpha((0.07 + 0.14 * c.sympathy_pulse) * w, 0.22);
            let col = amb.harmonize(rack::COLORS[SYMPATHY], 0.8);
            let r = 130. + 90. * c.sympathy_pulse;
            soft_ellipse(d, fx_cx, fx_cy + 185., r * 1.4, r, tint(col, a));
        }
        if amb.wet[SUSTAINER] > ACTIVE_EPS {
            let w = amb.wet[SUSTAINER];
            let a = amb.alpha((0.07 + 0.16 * c.sustainer_bloom) * w, 0.24);
            let col = amb.harmonize(rack::COLORS[SUSTAINER], 1.2);
            let r = 120. + 110. * c.sustainer_bloom;
            soft_ellipse(d, fx_cx, fx_cy + 170., r * 1.3, r * 0.9, tint(col, a));
        }
    }

    fn draw_dynamics_button_core(
        &self,
        d: &mut Draw,
        f: &Frame,
        amb: &Ambience,
        mid: f32,
        cy: f32,
        tw: f32,
    ) {
        let comp_w = amb.wet[COMP];
        if comp_w > ACTIVE_EPS {
            let gr = (f.effects.reduction / 24.).clamp(0., 1.);
            let x_off = tw * 0.5 + 7.5 - 2.5 * gr;
            let h = 5.5 - 1.0 * gr;
            let a = amb.alpha((0.24 + 0.28 * gr) * comp_w, 0.45);
            let ink = tint(rack::COLORS[COMP], a);
            for side in [-1., 1.] {
                let x = mid + side * x_off;
                let hook = -side * 2.2;
                d.poly(
                    &[(x + hook, cy - h), (x, cy - h), (x, cy + h), (x + hook, cy + h)],
                    ink,
                    1.2,
                );
            }
        }
        let sc_w = amb.wet[SC_COMP];
        if sc_w > ACTIVE_EPS {
            let sc_gr = (f.effects.sc_reduction / 24.).clamp(0., 1.);
            let x_off = tw * 0.5 + 11.5 - 2.0 * sc_gr;
            let a = amb.alpha((0.24 + 0.34 * sc_gr) * sc_w, 0.48);
            let ink = tint(rack::COLORS[SC_COMP], a);
            for side in [-1., 1.] {
                let x = mid + side * x_off;
                d.poly(
                    &[
                        (x + side * 2.2, cy - 3.),
                        (x, cy),
                        (x + side * 2.2, cy + 3.),
                    ],
                    ink,
                    1.2,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effect_wet_scales_by_power_and_mix_and_skips_eq() {
        let mut f = Frame::default();
        assert_eq!(total_preview_wet(&f), 0.);

        f.values[effect(EQ) + POWER] = 1.;
        f.values[effect(EQ) + 5] = 1.;
        assert_eq!(effect_wet(&f, EQ), 0.);
        assert_eq!(total_preview_wet(&f), 0.);

        f.values[effect(REVERB) + POWER] = 1.;
        f.values[effect(REVERB) + 5] = 0.6;
        assert!((effect_wet(&f, REVERB) - 0.6).abs() < 1e-6);

        f.values[effect(DELAY) + POWER] = 0.;
        f.values[effect(DELAY) + 5] = 0.9;
        assert_eq!(effect_wet(&f, DELAY), 0.);

        f.values[effect(PHASER) + POWER] = 0.5;
        f.values[effect(PHASER) + 5] = 0.8;
        assert!((effect_wet(&f, PHASER) - 0.4).abs() < 1e-6);
        assert!((total_preview_wet(&f) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn ambience_pulses_with_audio_synergy_and_synth_state() {
        let mut quiet = Frame::default();
        quiet.values[effect(REVERB) + POWER] = 1.;
        quiet.values[effect(REVERB) + 5] = 0.7;
        quiet.values[effect(DELAY) + POWER] = 1.;
        quiet.values[effect(DELAY) + 5] = 0.7;
        quiet.values[CUTOFF] = 0.2;
        quiet.values[CUT2] = 0.2;

        let mut loud = quiet;
        loud.peak = [0.75, 0.45];
        loud.effects.levels[REVERB] = 0.6;
        loud.effects.levels[DELAY] = 0.85;
        loud.sources[2] = 0.9;
        loud.voices = 4;
        loud.values[CUTOFF] = 0.9;
        loud.values[CUT2] = 0.9;
        loud.weights = [0., 1., 0., 0., 0.];

        let a_quiet = Ambience::from_frame(&quiet, false).unwrap();
        let a_loud = Ambience::from_frame(&loud, false).unwrap();
        assert!(a_loud.pulse[REVERB] > a_quiet.pulse[REVERB] * 1.8);
        assert!(a_loud.pulse[DELAY] > a_quiet.pulse[DELAY] * 1.8);
        assert!(a_loud.rev_del_synergy > 0.65);
        assert!(a_loud.cutoff_bright > a_quiet.cutoff_bright);
        assert!(a_loud.stereo_tilt < 0.);

        // Sidechain compression ducks the ambient pulse.
        let mut ducked = loud;
        ducked.values[effect(SC_COMP) + POWER] = 1.;
        ducked.values[effect(SC_COMP) + 5] = 1.;
        ducked.effects.sc_reduction = 18.;
        let a_ducked = Ambience::from_frame(&ducked, false).unwrap();
        assert!(a_ducked.sc_pump < 0.7);
        assert!(a_ducked.pulse[REVERB] < a_loud.pulse[REVERB]);
    }
}
