//! Shared sculptural inline parameter tracks used across Effects, Oscillators,
//! Sub & Drift, Resonance, and Filters. Every track preserves uniform horizontal
//! drag geometry, live modulation indicators, and route dots.
use super::*;
use pleasant_ui::{with_alpha as tint, BG, LINE, MUTED, TEXT};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Track {
    // Effects rack & shared
    Rate,
    Depth,
    Time,
    Stereo,
    Phase,
    PingPong,
    Feedback,
    Mix,
    Frequency,
    Level,
    Q,
    Attack,
    Decay,
    Ratio,
    CutLow,
    CutHigh,
    // Oscillators, Sampler, Granular, Noise
    PitchRuler,
    ShiftRuler { upper: bool },
    KeyTrack,
    WaveMorph,
    VoicesFan { count: usize },
    DetuneFan,
    DriftDiverge,
    ScatterDots,
    FreePhase,
    CloudMorph,
    GrainSize,
    GrainDensity,
    ReverseSplit,
    GrainWindow,
    FreezeLock,
    PlaybackToggle,
    // Additive & Resynthesis (non-stick spectral)
    PartialsHorizon,
    StretchAccordion,
    OddBiasWave,
    RollOffDynamic,
    FadeRibbons,
    InharmonicBeat,
    SpectralTilt,
    ScanRate,
    BlurPeaks,
    HarmonicsSkyline,
    TransientSpike,
    FormantShift,
    // Upgraded Noise oscillator engine
    NoiseColorTilt,
    NoiseDensity,
    // Resonance
    StrikeImpulse,
    MalletHardness,
    BowFriction,
    StiffnessWispBlock,
    PickupNode,
    // Filters & Bus
    ShaperCurve { shape: usize },
    SerialArrow,
    CrossfeedX,
}

/// Draw a track graphic inside `(x, cy, w)` from `start` to `end` in pixel X coordinates
/// (or using `v = ((end - x) / w).clamp(0., 1.)` for shape-morphing tracks).
pub(super) fn draw(
    d: &mut Draw,
    style: Track,
    (x, y, w): (f32, f32, f32),
    start: f32,
    end: f32,
    c: Ink,
) {
    use Track::*;
    let range = start.min(end)..=start.max(end);
    let ink = |px: f32| if range.contains(&px) { c } else { LINE };
    let at = |t: f32| x + w * t.clamp(0., 1.);
    let v = ((end - x) / w.max(1.)).clamp(0., 1.);
    let mid = at(0.5);

    match style {
        Rate | Attack | Decay | Ratio | Q | CutLow | CutHigh => {
            let curve = |t: f32| match style {
                Rate => (TAU * (t + 3. * t * t)).sin(),
                Attack => 2. * (1. - (-4. * t).exp()) - 1.,
                Decay => 2. * (-4. * t).exp() - 1.,
                Ratio => 3. * t.min(0.5) + 0.65 * (t - 0.5).max(0.) - 1.,
                Q => 2. * (-35. * (t - 0.5).powi(2)).exp() - 1.,
                CutLow => 1.5 * (t * 4.).min(1.) - 1.,
                CutHigh => 1.5 * ((1. - t) * 4.).min(1.) - 1.,
                _ => unreachable!(),
            };
            let stroke = |d: &mut Draw, a: f32, b: f32, color: Ink| {
                let pts: [_; 49] = std::array::from_fn(|i| {
                    let px = a + (b - a) * (i as f32 / 48.);
                    (px, y - 4.5 * curve((px - x) / w))
                });
                d.poly(&pts, color, 1.65);
            };
            stroke(d, x, x + w, LINE);
            if start != end {
                stroke(d, start, end, c);
            }
            d.line(end, y - 6., end, y + 6., c, 2.4);
        }
        Depth | Feedback => {
            for i in 0..16 {
                let t = i as f32 / 15.;
                let px = at(t);
                let amplitude = if style == Depth { t } else { (1. - t).powi(2) };
                let half = 1. + 4.5 * amplitude;
                d.line(px, y - half, px, y + half, ink(px), 2.);
            }
            d.line(end, y - 6., end, y + 6., c, 2.6);
        }
        PingPong => {
            for sign in [-1., 1.] {
                d.line(x, y, x + w, y + 5. * sign, LINE, 1.4);
                d.line(
                    start,
                    y + 5. * sign * (start - x) / w,
                    end,
                    y + 5. * sign * (end - x) / w,
                    c,
                    1.5,
                );
            }
            d.line(end, y - 6., end, y + 6., c, 2.4);
        }
        Stereo => {
            let spread = (w * 0.28).min(10.) * v;
            for sign in [-1., 1.] {
                let cx = mid + sign * spread;
                d.circle(cx, y, 6.8, tint(c, 0.19), true);
                d.circle(cx, y, 6.8, c, false);
            }
        }
        Phase => {
            let offset = 0.5 * v;
            for (shift, color) in [(0., LINE), (offset, c)] {
                let wave: [_; 49] = std::array::from_fn(|i| {
                    let t = i as f32 / 48.;
                    (at(t), y - 5.5 * (TAU * (t + shift)).sin())
                });
                d.poly(&wave, color, 1.5);
            }
            d.circle(at(1. - offset), y, 2.2, c, true);
        }
        Time | Frequency | Level | Mix => {
            if matches!(style, Time | Frequency) {
                for i in 0..=12 {
                    let t = i as f32 / 12.;
                    let px = at(if style == Time {
                        t
                    } else {
                        (1. + 9. * t).log10()
                    });
                    let half = if i % 3 == 0 { 4.5 } else { 2.5 };
                    d.line(px, y - half, px, y + half, ink(px), 1.2);
                }
            } else if style == Level {
                d.line(start, y - 5., start, y + 5., MUTED, 1.2);
            }
            if style == Level {
                d.line(x, y, x + w, y, LINE, 1.8);
                d.line(start, y, end, y, c, 1.8);
                d.poly(
                    &[
                        (end - 4., y),
                        (end, y - 4.),
                        (end + 4., y),
                        (end, y + 4.),
                        (end - 4., y),
                    ],
                    c,
                    1.8,
                );
            } else {
                paint::slider_fill(
                    d,
                    (x, y, w),
                    if style == Mix { 8. } else { 6.2 },
                    (start - x) / w,
                    (end - x) / w,
                    c,
                );
            }
        }
        PitchRuler => {
            for i in 0..=8 {
                let t = i as f32 / 8.;
                let px = at(t);
                let half = if i % 2 == 0 { 5.0 } else { 2.5 };
                let (lo, hi) = (mid.min(end), mid.max(end));
                let lit = px >= lo - 0.5 && px <= hi + 0.5 && (v - 0.5).abs() > 0.005;
                d.line(px, y - half, px, y + half, if lit { c } else { LINE }, 1.25);
            }
            d.line(x, y, x + w, y, LINE, 1.5);
            if (v - 0.5).abs() > 0.005 {
                d.line(mid, y, end, y, c, 2.8);
            }
            d.line(mid, y - 5.5, mid, y + 5.5, MUTED, 1.3);
            d.line(end, y - 6., end, y + 6., c, 2.4);
        }
        ShiftRuler { upper } => {
            for i in 0..=8 {
                let t = i as f32 / 8.;
                let px = at(t);
                let half = if i % 4 == 0 { 5.0 } else { 2.4 };
                let (lo, hi) = if upper { (x, end) } else { (at(1. - v), x + w) };
                let lit = px >= lo - 0.5 && px <= hi + 0.5 && v > 0.005;
                d.line(px, y - half, px, y + half, if lit { c } else { LINE }, 1.2);
            }
            let (a, b, handle) = if upper {
                (x, end, end)
            } else {
                (at(1. - v), x + w, at(1. - v))
            };
            d.line(x, y, x + w, y, LINE, 1.5);
            if v > 0.005 {
                d.line(a, y, b, y, c, 2.5);
            }
            d.line(handle, y - 5.5, handle, y + 5.5, c, 2.3);
        }
        KeyTrack => {
            let base_y = y + 5.0;
            d.line(x, base_y, x + w, base_y, LINE, 1.3);
            for i in 0..=6 {
                let px = at(i as f32 / 6.);
                d.line(px, base_y - 2., px, base_y + 2., MUTED, 1.0);
            }
            let top_y = base_y - 10.5 * v;
            d.fill_poly(&[(x, base_y), (x + w, base_y), (x + w, top_y)], tint(c, 0.16));
            d.line(x, base_y, x + w, top_y, c, 1.8);
            d.circle(x + w, top_y, 2.6, c, true);
        }
        WaveMorph => {
            let pts: [_; 65] = std::array::from_fn(|i| {
                let t = i as f32 / 64.;
                let seg = t * 4.;
                let local = seg.fract();
                let amp = match (seg as usize).min(3) {
                    0 => (TAU * local).sin(),
                    1 => 1. - 4. * (local - 0.5).abs(),
                    2 => 2. * local - 1.,
                    _ => {
                        if local < 0.5 {
                            1.
                        } else {
                            -1.
                        }
                    }
                };
                (at(t), y - 5.2 * amp)
            });
            d.poly(&pts, LINE, 1.3);
            let lit_end = ((v * 64.).round() as usize).clamp(1, 64);
            d.poly(&pts[..=lit_end], c, 1.75);
            d.line(end, y - 6.5, end, y + 6.5, c, 2.4);
        }
        VoicesFan { count } => {
            let n = count.clamp(1, 16);
            for i in 0..16 {
                let t = i as f32 / 15.;
                let px = at(t);
                let active = i < n;
                let dist = ((i as f32 - (n as f32 - 1.) * 0.5).abs() / 8.).min(1.);
                let half = if active { 5.8 - 2.2 * dist } else { 2.5 };
                d.line(
                    px,
                    y - half,
                    px,
                    y + half,
                    if active { c } else { LINE },
                    if active { 2.1 } else { 1.3 },
                );
            }
        }
        DetuneFan => {
            for sign in [-1., -0.45, 0., 0.45, 1.] {
                d.line(x, y, x + w, y + 5.5 * sign, LINE, 1.15);
                d.line(x, y, end, y + 5.5 * sign * v, c, 1.5);
            }
            d.line(end, y - 6., end, y + 6., c, 2.4);
        }
        DriftDiverge => {
            d.line(x, y, x + w, y, tint(LINE, 0.65), 1.0);
            let tracks: [(f32, f32, f32); 3] = [
                (-1.0, 1.45, 0.3),
                (0.0, 2.20, 1.8),
                (1.0, 1.25, 2.9),
            ];
            for &(dir, freq, phase) in &tracks {
                let full: [_; 41] = std::array::from_fn(|i| {
                    let t = i as f32 / 40.;
                    let spread = dir * 9.0 * t.powf(0.8);
                    let wobble = 2.0 * t * (TAU * freq * t + phase).sin();
                    (at(t), y + spread + wobble)
                });
                d.poly(&full, tint(LINE, 0.75), 1.0);
                let active: [_; 41] = std::array::from_fn(|i| {
                    let t = i as f32 / 40.;
                    let spread = dir * (1.0 + 8.4 * v) * t.powf(0.8);
                    let wobble = (0.35 + 2.7 * v) * t * (TAU * freq * t + phase).sin();
                    (at(t), y + spread + wobble)
                });
                let col = if dir == 0.0 { c } else { tint(c, 0.85) };
                d.poly(&active, col, if dir == 0.0 { 1.75 } else { 1.45 });
                d.circle(active[40].0, active[40].1, 2.0, col, true);
            }
            d.circle(x, y, 2.5, c, true);
        }
        ScatterDots => {
            d.line(x, y, x + w, y, LINE, 1.2);
            let offsets = [-0.85, 0.42, -0.35, 0.92, -0.68, 0.25, -0.95, 0.74, -0.18, 0.58];
            for (i, &o) in offsets.iter().enumerate() {
                let t = (i as f32 + 0.5) / offsets.len() as f32;
                let px = at(t);
                let py = y + o * 5.8 * v;
                let col = if t <= v { c } else { LINE };
                d.line(px, y, px, py, tint(col, 0.5), 1.0);
                d.circle(px, py, 1.9, col, true);
            }
            d.line(end, y - 6., end, y + 6., c, 2.3);
        }
        FreePhase => {
            for lane in 0..3 {
                let shift = lane as f32 * 0.28 * v;
                let col = if lane == 0 { c } else { tint(c, 0.55) };
                let pts: [_; 37] = std::array::from_fn(|i| {
                    let t = i as f32 / 36.;
                    (at(t), y - 4.8 * (TAU * (t + shift)).sin())
                });
                d.poly(&pts, col, 1.35);
            }
            d.line(end, y - 6., end, y + 6., c, 2.3);
        }
        CloudMorph => {
            let pts: [_; 25] = std::array::from_fn(|i| {
                let t = i as f32 / 24. * 0.55;
                (at(t), y - 4.8 * (TAU * t * 3.5).sin())
            });
            d.poly(&pts, if v < 0.05 { c } else { tint(c, 0.5) }, 1.5);
            let grains = [
                (0.55, -2.5),
                (0.62, 3.2),
                (0.68, -4.2),
                (0.74, 1.0),
                (0.80, -3.5),
                (0.85, 4.0),
                (0.91, -1.5),
                (0.96, 2.8),
            ];
            for &(gx, gy) in &grains {
                let lit = gx <= v + 0.05 && v > 0.02;
                d.circle(at(gx), y + gy, 1.9, if lit { c } else { LINE }, true);
            }
            d.line(end, y - 6.5, end, y + 6.5, c, 2.5);
        }
        GrainSize => {
            let base = y + 5.0;
            d.line(x, base, x + w, base, LINE, 1.2);
            let half_w = (0.12 + 0.36 * v) * w;
            let pts: [_; 33] = std::array::from_fn(|i| {
                let t = i as f32 / 32.;
                let px = mid - half_w + 2. * half_w * t;
                let amp = (PI * t).sin();
                (px, base - 10. * amp * amp)
            });
            d.area(&pts, base, tint(c, 0.18));
            d.poly(&pts, c, 1.7);
            d.line(mid - half_w, base - 2., mid - half_w, base + 2., c, 1.8);
            d.line(mid + half_w, base - 2., mid + half_w, base + 2., c, 1.8);
        }
        GrainDensity => {
            let base = y + 5.0;
            d.line(x, base, x + w, base, LINE, 1.2);
            let count = (1 + (v * 5.).round() as usize).min(6);
            for g in 0..count {
                let start_t = g as f32 / 6. * 0.62;
                let span_t = 0.38;
                let pts: [_; 17] = std::array::from_fn(|i| {
                    let t = i as f32 / 16.;
                    (at(start_t + span_t * t), base - 9.5 * (PI * t).sin())
                });
                d.poly(&pts, tint(c, 0.55 + 0.45 * (g as f32 / count as f32)), 1.45);
            }
        }
        ReverseSplit => {
            d.line(x, y, x + w, y, LINE, 1.2);
            let split = at(1. - v);
            for i in 0..4 {
                let px = at(0.12 + i as f32 * 0.25);
                if px < split {
                    d.poly(&[(px - 3., y - 4.), (px + 2., y), (px - 3., y + 4.)], tint(TEXT, 0.55), 1.5);
                } else {
                    d.poly(&[(px + 3., y - 4.), (px - 2., y), (px + 3., y + 4.)], c, 1.7);
                }
            }
            d.line(split, y - 6., split, y + 6., c, 2.3);
        }
        GrainWindow => {
            let base = y + 5.0;
            d.line(x, base, x + w, base, LINE, 1.2);
            let pts: [_; 33] = std::array::from_fn(|i| {
                let t = i as f32 / 32.;
                let s = (PI * t).sin();
                let amp = s * (1. - v + v * s);
                (at(t), base - 10. * amp)
            });
            d.area(&pts, base, tint(c, 0.16));
            d.poly(&pts, c, 1.75);
        }
        FreezeLock => {
            d.line(x, y, x + w, y, LINE, 1.4);
            d.line(x, y, end, y, c, 2.0);
            for i in 0..3 {
                let px = at(0.15 + i as f32 * 0.22);
                let alpha = (1. - v * 0.7).max(0.2);
                d.poly(&[(px - 2.5, y - 3.5), (px + 1.5, y), (px - 2.5, y + 3.5)], tint(c, alpha), 1.4);
            }
            d.line(end - 2., y - 5.5, end - 2., y + 5.5, c, 2.0);
            d.line(end + 2., y - 5.5, end + 2., y + 5.5, c, 2.0);
        }
        PlaybackToggle => {
            let hw = w * 0.5;
            for j in 0..2 {
                let cx = x + (j as f32 + 0.5) * hw;
                let on = (v >= 0.5) == (j == 1);
                if on {
                    d.panel_fill((x + j as f32 * hw, y - 9., hw, 18.), tint(c, 0.18));
                    d.outline((x + j as f32 * hw, y - 9., hw, 18.), tint(c, 0.6));
                }
                let col = if on { c } else { MUTED };
                if j == 0 {
                    d.poly(
                        &[
                            (cx - 4., y - 5.),
                            (cx + 5., y),
                            (cx - 4., y + 5.),
                            (cx - 4., y - 5.),
                        ],
                        col,
                        1.6,
                    );
                } else {
                    let ring: [_; 22] = std::array::from_fn(|i| {
                        let a = 0.25 + i as f32 * 0.24;
                        (cx + 5.5 * a.cos(), y + 5.5 * a.sin())
                    });
                    d.poly(&ring, col, 1.5);
                }
            }
        }
        PartialsHorizon => {
            let base = y + 5.5;
            let steps = 12;
            let mut full = [(0., 0.); 24];
            for i in 0..steps {
                let t0 = i as f32 / steps as f32;
                let t1 = (i + 1) as f32 / steps as f32;
                let amp = 10.5 / (1. + 0.35 * i as f32);
                full[2 * i] = (at(t0), base - amp);
                full[2 * i + 1] = (at(t1), base - amp);
            }
            d.poly(&full, LINE, 1.3);
            let cut = ((v * steps as f32).round() as usize).clamp(1, steps) * 2;
            d.area(&full[..cut], base, tint(c, 0.22));
            d.poly(&full[..cut], c, 1.75);
            let tip = full[cut - 1];
            d.line(tip.0, base + 1., tip.0, tip.1 - 1., c, 2.0);
        }
        StretchAccordion => {
            d.line(x, y, x + w, y, tint(LINE, 0.7), 1.0);
            let cycles = 1.6 + 3.6 * (1. - v);
            let pts: [_; 57] = std::array::from_fn(|i| {
                let t = i as f32 / 56.;
                let env = (PI * t).sin().powf(0.35);
                (at(t), y - 5.4 * env * (TAU * t * cycles).sin())
            });
            d.poly(&pts, c, 1.7);
            d.line(mid, y - 5.5, mid, y + 5.5, tint(MUTED, 0.45), 1.0);
            d.circle(end, y, 2.6, c, true);
        }
        OddBiasWave => {
            d.line(x, y, x + w, y, tint(LINE, 0.65), 1.0);
            let pts: [_; 57] = std::array::from_fn(|i| {
                let t = i as f32 / 56.;
                let saw = 1. - 2. * t;
                let sq = ((TAU * t).sin()
                    + (TAU * 3. * t).sin() / 3.
                    + (TAU * 5. * t).sin() / 5.
                    + (TAU * 7. * t).sin() / 7.)
                    * 1.08;
                let wave = saw + v * (sq - saw);
                (at(t), y - 7.0 * wave.clamp(-1., 1.))
            });
            d.area(&pts, y, tint(c, 0.16));
            d.poly(&pts, c, 1.8);
        }
        RollOffDynamic => {
            let base = y + 6.5;
            let height = 13.5;
            d.line(x, base, x + w, base, tint(LINE, 0.65), 1.0);
            d.line(x, base - height, x + w, base - height, tint(LINE, 0.45), 1.0);
            let knee = (1.0 - 0.88 * v).max(0.10);
            let slope = 1.2 + 5.5 * v;
            let pts: [_; 49] = std::array::from_fn(|i| {
                let t = i as f32 / 48.;
                let amp = (1. / (1. + (t / knee).powf(slope))).clamp(0., 1.);
                (at(t), base - height * amp)
            });
            d.area(&pts, base, tint(c, 0.22));
            d.poly(&pts, c, 1.9);
            let kp = (knee * 0.92).clamp(0.06, 0.96);
            let kamp = (1. / (1. + (kp / knee).powf(slope))).clamp(0., 1.);
            d.circle(at(kp), base - height * kamp, 2.7, c, true);
        }
        FadeRibbons => {
            let base = y + 5.5;
            let fund: [_; 33] = std::array::from_fn(|i| {
                let t = i as f32 / 32.;
                (at(t), base - 9.5 * (1. - 0.18 * t))
            });
            let upper: [_; 33] = std::array::from_fn(|i| {
                let t = i as f32 / 32.;
                let drop = (-t * (0.3 + 4.0 * v)).exp();
                (at(t), base - 9.5 * drop)
            });
            d.poly(&fund, tint(LINE, 0.9), 1.25);
            d.area(&upper, base, tint(c, 0.18));
            d.poly(&upper, c, 1.75);
            d.circle(upper[32].0, upper[32].1, 2.4, c, true);
        }
        InharmonicBeat => {
            d.line(x, y, x + w, y, tint(LINE, 0.65), 1.0);
            let pts: [_; 65] = std::array::from_fn(|i| {
                let t = i as f32 / 64.;
                let carrier = (TAU * (2.5 + 1.5 * v) * t).sin();
                let mod_env = (1. - 0.85 * v) + 0.85 * v * (TAU * (1.0 + 2.7 * v) * t).cos();
                (at(t), y - 5.4 * carrier * mod_env)
            });
            d.poly(&pts, c, 1.65);
        }
        SpectralTilt => {
            d.line(x, y, x + w, y, LINE, 1.1);
            let tilt = (v - 0.5) * 10.5;
            d.line(x, y + tilt, x + w, y - tilt, c, 1.85);
            d.circle(mid, y, 2.2, MUTED, true);
            d.circle(x + w, y - tilt, 2.5, c, true);
        }
        ScanRate => {
            d.line(x, y, x + w, y, LINE, 1.6);
            d.line(mid, y - 5.5, mid, y + 5.5, MUTED, 1.3);
            if (v - 0.5).abs() > 0.01 {
                d.line(mid, y, end, y, c, 2.8);
                let dir = if v > 0.5 { 1. } else { -1. };
                d.poly(&[(end - 4. * dir, y - 4.), (end, y), (end - 4. * dir, y + 4.)], c, 1.8);
            } else {
                d.circle(mid, y, 3.0, c, true);
            }
        }
        BlurPeaks => {
            let base = y + 5.5;
            let sigma = 0.025 + 0.14 * v;
            let pts: [_; 49] = std::array::from_fn(|i| {
                let t = i as f32 / 48.;
                let mut sum = 0.;
                for &(pos, amp) in &[(0.22, 1.0), (0.52, 0.85), (0.78, 0.7)] {
                    sum += amp * (-((t - pos) / sigma).powi(2)).exp();
                }
                (at(t), base - sum.min(1.1) * 9.5)
            });
            d.area(&pts, base, tint(c, 0.16));
            d.poly(&pts, c, 1.7);
        }
        HarmonicsSkyline => {
            let base = y + 5.5;
            let peaks = [
                (0.10, 1.0),
                (0.24, 0.82),
                (0.40, 0.74),
                (0.56, 0.58),
                (0.72, 0.45),
                (0.88, 0.34),
            ];
            let eval = |t: f32| {
                let mut s = 0f32;
                for &(p, a) in &peaks {
                    s = s.max(a * (-((t - p) / 0.055).powi(2)).exp());
                }
                base - s * 10.2
            };
            let full: [_; 49] = std::array::from_fn(|i| (at(i as f32 / 48.), eval(i as f32 / 48.)));
            d.poly(&full, LINE, 1.3);
            let cut = ((v * 48.).round() as usize).clamp(1, 48);
            d.area(&full[..=cut], base, tint(c, 0.22));
            d.poly(&full[..=cut], c, 1.75);
            d.line(end, y - 5.5, end, y + 5.5, c, 2.1);
        }
        TransientSpike => {
            let base = y + 5.5;
            let pts: [_; 37] = std::array::from_fn(|i| {
                let t = i as f32 / 36.;
                let floor = 2.5;
                let spike = 8.0 * v * (-((t - 0.18) / 0.055).powi(2)).exp();
                (at(t), base - floor - spike)
            });
            d.area(&pts, base, tint(c, 0.15));
            d.poly(&pts, c, 1.7);
        }
        FormantShift => {
            let base = y + 5.5;
            let shift = (v - 0.5) * 0.42;
            let pts: [_; 49] = std::array::from_fn(|i| {
                let t = i as f32 / 48.;
                let p1 = (0.35 + shift).clamp(0.1, 0.9);
                let p2 = (0.65 + shift).clamp(0.1, 0.9);
                let amp = (-((t - p1) / 0.11).powi(2)).exp() + 0.75 * (-((t - p2) / 0.13).powi(2)).exp();
                (at(t), base - amp.min(1.1) * 9.0)
            });
            d.area(&pts, base, tint(c, 0.16));
            d.poly(&pts, c, 1.7);
            d.line(mid, y - 5.5, mid, y + 5.5, tint(MUTED, 0.45), 1.0);
        }
        NoiseColorTilt => {
            let base = y + 6.0;
            let pts: [_; 41] = std::array::from_fn(|i| {
                let t = i as f32 / 40.;
                let tilt = (1. - v) * 0.85;
                let amp = (1. - tilt * t) * (0.85 + 0.15 * (i as f32 * 5.7).sin());
                (at(t), base - 11. * amp.clamp(0.1, 1.0))
            });
            d.area(&pts, base, tint(c, 0.18));
            d.poly(&pts, c, 1.7);
            let idx = (v * 40.).round() as usize;
            d.circle(end, pts[idx].1, 2.6, c, true);
        }
        NoiseDensity => {
            d.line(x, y, x + w, y, tint(LINE, 0.7), 1.0);
            let count = (4 + (v * 20.).round() as usize).min(24);
            for i in 0..count {
                let t = (i as f32 * 0.618034).fract().clamp(0.03, 0.97);
                let dy = (i as f32 * 3.17).sin() * (2.2 + 3.6 * v);
                let px = at(t);
                d.circle(
                    px,
                    y + dy,
                    1.2 + 0.6 * v,
                    if t <= v + 0.1 { c } else { tint(c, 0.5) },
                    true,
                );
            }
            d.line(end, y - 5.5, end, y + 5.5, c, 2.2);
        }
        StrikeImpulse => {
            let base = y + 5.5;
            d.line(x, base, x + w, base, LINE, 1.2);
            let peak = 2. + 9.5 * v;
            let pts = [
                (x, base),
                (at(0.12), base),
                (at(0.18), base - peak),
                (at(0.28), base),
                (x + w, base),
            ];
            d.poly(&pts, c, 1.8);
            d.circle(at(0.18), base - peak, 2.3, c, true);
        }
        MalletHardness => {
            let base = y + 5.5;
            d.line(x, base, x + w, base, LINE, 1.2);
            let width = 0.04 + 0.24 * v;
            let pts: [_; 41] = std::array::from_fn(|i| {
                let t = i as f32 / 40.;
                let amp = (-((t - 0.5) / width).powi(2)).exp();
                (at(t), base - 10. * amp)
            });
            d.area(&pts, base, tint(c, 0.16));
            d.poly(&pts, c, 1.75);
        }
        BowFriction => {
            let pts: [_; 41] = std::array::from_fn(|i| {
                let t = i as f32 / 40.;
                let saw = 2. * (t * 4.).fract() - 1.;
                (at(t), y - 5.2 * v.max(0.12) * saw)
            });
            d.poly(&pts, if v > 0.01 { c } else { LINE }, 1.6);
            d.line(end, y - 6., end, y + 6., c, 2.3);
        }
        StiffnessWispBlock => {
            d.line(x, y, x + w, y, tint(LINE, 0.55), 1.0);
            let flex = (1. - v).powf(1.4);
            let half_h = 0.6 + 5.2 * v * v;
            let span_frac = 0.45 + 0.55 * v;
            let bx0 = mid - w * 0.48 * span_frac;
            let bx1 = mid + w * 0.48 * span_frac;
            if v < 0.28 {
                let pts: [_; 41] = std::array::from_fn(|i| {
                    let t = i as f32 / 40.;
                    let sway = (5.2 * flex) * (TAU * 1.6 * t).sin() * (PI * t).sin();
                    (at(t), y + sway)
                });
                let ghost: [_; 41] = std::array::from_fn(|i| {
                    let t = i as f32 / 40.;
                    let sway = (6.4 * flex) * (TAU * 1.6 * t + 0.4).sin() * (PI * t).sin();
                    (at(t), y + sway)
                });
                d.poly(&ghost, tint(c, 0.30), 1.0);
                d.poly(&pts, c, 1.3 + 1.5 * v);
            } else {
                let mut upper = [(0., 0.); 33];
                let mut lower = [(0., 0.); 33];
                for i in 0..33 {
                    let t = i as f32 / 32.;
                    let px = bx0 + (bx1 - bx0) * t;
                    let bend = 4.6 * flex * (PI * t).sin() * (TAU * t).sin();
                    let taper = 1. - flex * 0.65 * (2. * t - 1.).powi(2);
                    let hh = half_h * taper;
                    upper[i] = (px, y + bend - hh);
                    lower[32 - i] = (px, y + bend + hh);
                }
                let mut poly = [(0., 0.); 66];
                poly[..33].copy_from_slice(&upper);
                poly[33..].copy_from_slice(&lower);
                d.fill_poly(&poly, tint(c, 0.16 + 0.34 * v));
                d.poly(&upper, c, 1.4 + 0.7 * v);
                d.poly(&lower, c, 1.4 + 0.7 * v);
                d.line(upper[0].0, upper[0].1, lower[32].0, lower[32].1, c, 1.4 + 0.8 * v);
                d.line(upper[32].0, upper[32].1, lower[0].0, lower[0].1, c, 1.4 + 0.8 * v);
                if v > 0.65 {
                    let alpha = ((v - 0.65) / 0.35) * 0.45;
                    for k in 1..4 {
                        let px = bx0 + (bx1 - bx0) * (k as f32 / 4.);
                        d.line(px, y - half_h + 1.5, px, y + half_h - 1.5, tint(c, alpha), 1.1);
                    }
                }
            }
        }
        PickupNode => {
            let upper: [_; 33] = std::array::from_fn(|i| {
                let t = i as f32 / 32.;
                (at(t), y - 4.8 * (PI * t).sin())
            });
            let lower: [_; 33] = std::array::from_fn(|i| {
                let t = i as f32 / 32.;
                (at(t), y + 4.8 * (PI * t).sin())
            });
            d.poly(&upper, tint(c, 0.55), 1.3);
            d.poly(&lower, tint(c, 0.55), 1.3);
            d.line(x, y, x + w, y, LINE, 1.0);
            d.line(end, y - 6., end, y + 6., c, 1.8);
            d.circle(end, y, 3.2, c, true);
        }
        ShaperCurve { shape } => {
            let k = Patch::default().knobs;
            d.line(x, y, x + w, y, LINE, 1.0);
            d.line(mid, y - 5.5, mid, y + 5.5, LINE, 1.0);
            let pts: [_; 41] = std::array::from_fn(|i| {
                let t = i as f32 / 40.;
                let inp = 2. * t - 1.;
                let out = crate::studio::distort_choice(&k, inp * 0.35, v, shape) / 0.35;
                (at(t), y - 5.5 * out.clamp(-1., 1.))
            });
            d.poly(&pts, if v > 0.005 { c } else { tint(c, 0.5) }, 1.7);
            d.line(end, y - 6., end, y + 6., c, 2.3);
        }
        SerialArrow => {
            let col = if v > 0.005 { c } else { LINE };
            d.line(x, y, x + w, y, LINE, 1.4);
            if v > 0.005 {
                d.line(x, y, end, y, col, 2.4);
            }
            let tip = end.max(x + 8.).min(x + w - 2.);
            d.poly(&[(tip - 5., y - 4.), (tip, y), (tip - 5., y + 4.)], col, 1.8);
        }
        CrossfeedX => {
            let top = y - 4.5;
            let bot = y + 4.5;
            d.line(x, top, x + w, top, LINE, 1.3);
            d.line(x, bot, x + w, bot, LINE, 1.3);
            let xcol = if v > 0.005 { c } else { tint(LINE, 0.8) };
            d.line(x + 6., top, x + w - 6., bot, xcol, 1.2 + 1.2 * v);
            d.line(x + 6., bot, x + w - 6., top, xcol, 1.2 + 1.2 * v);
            d.line(end, y - 6., end, y + 6., c, 2.3);
        }
    }
}

impl Surface {
    /// Draw a centered sculptural track cell (label top, track middle, value bottom)
    /// supporting hover highlight, modulation-depth editing, live modulation tick, and route dots.
    pub(super) fn draw_track_cell(
        &self,
        d: &mut Draw,
        p: &Patch,
        f: &Frame,
        key: usize,
        r: Rect,
        label: &str,
        style: Track,
        bipolar_track: bool,
    ) {
        let (x, y, w, h) = r;
        let cx = x + w * 0.5;
        let source = self.source();
        let n = p.knobs[key];
        let (ink, text, pos) = if let Some(s) = source {
            let depth = p.depth[s][key];
            (
                paint::SOURCE[s],
                format!("{:+.0}%", depth * 100.),
                0.5 + 0.5 * depth,
            )
        } else {
            (paint::color(key), self.display_value(key, n), n)
        };
        let hover = d.is_hovered(r);
        if hover {
            d.panel_fill(r, tint(ink, 0.09));
        }
        if source.is_some() || matches!(self.drag, Some(events::Drag::Route(_))) {
            d.outline(r, tint(ink, if hover { 0.85 } else { 0.35 }));
        }
        d.with_label_font(|d| d.text_centered(cx, y + 13., label, 12., if hover { ink } else { TEXT }));
        let left = x + 7.;
        let span = (w - 14.).max(14.);
        let cy = y + h * 0.5 + 1.5;
        let start = if source.is_some() || bipolar_track {
            left + span * 0.5
        } else {
            left
        };
        let end = left + span * pos;
        if source.is_some() {
            // Depth editing uses clean bipolar bar around center so sign is unmistakable.
            paint::slider_fill(d, (left, cy, span), 5.5, 0.5, pos, ink);
            d.line(left + span * 0.5, cy - 5.5, left + span * 0.5, cy + 5.5, MUTED, 1.0);
        } else {
            draw(d, style, (left, cy, span), start, end, ink);
            if !self.knob_state(key).blocked() {
                super::paint::draw_track_coupling(d, f, key, left, cy, span, n);
            }
            let live = f.values[key];
            if (live - n).abs() > 0.002 {
                let lx = left + span * live.clamp(0., 1.);
                d.line(lx, cy - 5., lx, cy + 5., TEXT, 1.7);
            }
            let dimmed = d.dimmed;
            d.dimmed = false;
            let mut dot = left;
            for (s, &accent) in paint::SOURCE.iter().enumerate() {
                if p.depth[s][key].abs() > 1e-5 {
                    d.circle(dot, cy + 8., 1.6, accent, true);
                    dot += span / paint::SOURCE.len() as f32;
                }
            }
            d.dimmed = dimmed;
        }
        d.text_centered(cx, y + h - 4., &text, 11.5, ink);
    }

    /// Draw a compact horizontal track row (label left, value right, track below).
    pub(super) fn draw_compact_track(
        &self,
        d: &mut Draw,
        p: &Patch,
        f: &Frame,
        key: usize,
        r: Rect,
        label: &str,
        style: Track,
        bipolar_track: bool,
    ) {
        let (x, y, w, h) = r;
        let source = self.source();
        let n = p.knobs[key];
        let (ink, text, pos) = if let Some(s) = source {
            let depth = p.depth[s][key];
            (
                paint::SOURCE[s],
                format!("{:+.0}%", depth * 100.),
                0.5 + 0.5 * depth,
            )
        } else {
            (paint::color(key), self.display_value(key, n), n)
        };
        let hover = d.is_hovered(r);
        if hover {
            d.panel_fill(r, tint(ink, 0.09));
        }
        if source.is_some() || matches!(self.drag, Some(events::Drag::Route(_))) {
            d.outline(r, tint(ink, if hover { 0.85 } else { 0.35 }));
        }
        let sz = if w < 96. { 10.5 } else { 11.5 };
        d.with_label_font(|d| d.text(x + 2., y + 12., label, sz, if hover { ink } else { TEXT }));
        d.text_right(x + w - 2., y + 12., &text, sz, ink);
        let left = x + 4.;
        let span = (w - 8.).max(14.);
        let cy = y + h - 9.;
        let start = if source.is_some() || bipolar_track {
            left + span * 0.5
        } else {
            left
        };
        let end = left + span * pos;
        if source.is_some() {
            paint::slider_fill(d, (left, cy, span), 5., 0.5, pos, ink);
            d.line(left + span * 0.5, cy - 5., left + span * 0.5, cy + 5., MUTED, 1.0);
        } else {
            draw(d, style, (left, cy, span), start, end, ink);
            if !self.knob_state(key).blocked() {
                super::paint::draw_track_coupling(d, f, key, left, cy, span, n);
            }
            let live = f.values[key];
            if (live - n).abs() > 0.002 {
                let lx = left + span * live.clamp(0., 1.);
                d.circle(lx, cy, 2.2, TEXT, true);
            }
            let reserved = d.text_width(&text, sz) + 4.;
            super::paint::oscillators_route_dots(d, p, key, r, label, sz, reserved);
        }
    }
}

/// Draw a clean Pre/Post segmented pill toggle.
pub(super) fn draw_pre_post_toggle(d: &mut Draw, r: Rect, post: bool, c: Ink) {
    let (x, y, w, h) = r;
    let hw = w * 0.5;
    d.panel_fill(r, tint(BG, 0.72));
    for (i, lbl) in ["Pre", "Post"].into_iter().enumerate() {
        let seg = (x + i as f32 * hw, y, hw, h);
        let on = post == (i == 1);
        if on {
            d.panel_fill(seg, tint(c, 0.20));
            d.outline(seg, tint(c, 0.65));
        }
        d.with_label_font(|d| {
            d.text_centered(
                seg.0 + hw * 0.5,
                y + h * 0.5 + 4.,
                lbl,
                11.,
                if on { c } else { MUTED },
            )
        });
    }
}
