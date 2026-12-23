use super::*;
use crate::effects::*;
use std::f32::consts::TAU;

const COLORS: [Ink; UNITS] = [AQUA, IRIS, ROSE, SKY, APRICOT, LIME, GOLD];

#[derive(Clone, Copy)]
pub(in crate::ui) struct RackMotion {
    y: [f32; UNITS],
    time: std::time::Instant,
}

impl Surface {
    pub(super) fn effects(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let design = self.controls.view_design();
        let mut order = design.order;
        // Dim only the painted effect. Bypassed inserts remain fully editable.
        let dimmed = d.dimmed;
        let bypassed = |u| dimmed || f.values[effect(u) + POWER] <= 0.001;
        d.dimmed = bypassed(EQ);
        button(
            d,
            EQ_TOGGLE,
            if self.eq_expanded {
                "Collapse EQ"
            } else {
                "Expand EQ"
            },
            COLORS[EQ],
            self.eq_expanded,
        );
        d.dimmed = dimmed;
        let mut dragged = None;
        let mut pointer_y = 0.;
        if let Some(Drag::Insert(from, grab)) = self.drag {
            if let Some((x, y)) = self.hover {
                let to = insert_slot(x, y).unwrap_or(from);
                dragged = Some(order.ids()[from]);
                pointer_y = (y - grab).clamp(insert_row(0).1, insert_row(UNITS - 1).1);
                order.move_to(from, to);
                d.dimmed = bypassed(order.ids()[to]);
                d.panel_fill(insert_row(to), tint(COLORS[order.ids()[to]], 0.065));
                d.dimmed = dimmed;
            }
        }
        let now = std::time::Instant::now();
        let mut motion = self.rack_motion.get().unwrap_or_else(|| {
            let mut y = [0.; UNITS];
            for (i, id) in design.order.ids().into_iter().enumerate() {
                y[id] = insert_row(i).1;
            }
            RackMotion { y, time: now }
        });
        let amount = 1. - (-24. * (now - motion.time).as_secs_f32().min(0.05)).exp();
        motion.time = now;
        let mut moving = false;
        for (slot, u) in order.ids().into_iter().enumerate() {
            let target = insert_row(slot).1;
            let dy = target - motion.y[u];
            if dragged == Some(u) {
                motion.y[u] = pointer_y;
            } else if dy.abs() < 0.3 {
                motion.y[u] = target;
            } else {
                motion.y[u] += dy * amount;
                moving = true;
            }
            // Compact signal path follows the proposed order during a drag.
            d.dimmed = bypassed(u);
            let chip = chain_item(slot);
            let x = chip.0;
            let c = if f.values[effect(u) + POWER] * f.values[effect(u) + 5] > 1e-6 {
                COLORS[u]
            } else {
                MUTED
            };
            if dragged == Some(u) || self.eq_expanded && u == EQ {
                d.panel_fill(chip, tint(c, 0.18));
            } else if dragged.is_none() && d.is_hovered(chip) {
                d.panel_fill(chip, PANEL);
                d.outline(chip, c);
            }
            d.with_label_font(|d| d.text_centered(x + 42., 83., TITLES[u], 11., c));
            if slot + 1 < UNITS {
                d.poly(
                    &[(x + 86., 76.), (x + 89., 79.), (x + 86., 82.)],
                    MUTED,
                    1.2,
                );
            }
        }
        d.dimmed = dimmed;
        if moving {
            self.animating.set(true);
        }
        self.rack_motion
            .set((moving || dragged.is_some()).then_some(motion));
        let (origin, hover) = (d.oy, d.hover);
        if dragged.is_some() || moving {
            d.hover = None;
        }
        // Keep the chain stationary. Only the insert area fades in when the
        // graph expands or closes, with all controls live from the first frame.
        let alpha = d.alpha_mul;
        if let Some(start) = self.eq_transition {
            let t = start.elapsed().as_secs_f32() / 0.14;
            if t < 1. {
                d.alpha_mul *= 1. - 0.7 * (1. - t).powi(2);
                self.animating.set(true);
            }
        }
        if self.eq_expanded {
            d.dimmed = bypassed(EQ);
            if d.dimmed {
                self.eq_graph(d, f);
            } else {
                self.knob_state(effect(EQ)).draw(d, |d| self.eq_graph(d, f));
            }
        }
        // Paint the lifted card last. Its grab point stays under the cursor
        // while the other modules ease into the available slots.
        let ids = order.ids();
        for slot in (0..UNITS)
            .filter(|&i| Some(ids[i]) != dragged)
            .chain((0..UNITS).filter(|&i| Some(ids[i]) == dragged))
        {
            let u = ids[slot];
            if self.eq_expanded && u != EQ {
                continue;
            }
            // The graph replaces the other cards. The original EQ controls
            // sit directly below it, independent of processing order.
            let slot = if self.eq_expanded { EQ_ROW } else { slot };
            let row = insert_row(slot);
            let lifted = dragged == Some(u);
            if !self.eq_expanded {
                d.oy = origin + (motion.y[u] - row.1) * d.s;
            }
            let (_, top, _, h) = row;
            let y = top + 7.;
            let base = effect(u);
            d.dimmed = bypassed(u);
            let power = f.values[base + POWER];
            let wet = power * f.values[base + 5] > 1e-6;
            let c = if d.dimmed { TEXT } else { COLORS[u] };
            let ink = if power > 0.001 || d.is_hovered(insert_control(slot, POWER)) {
                c
            } else {
                TEXT
            };
            if lifted {
                for (offset, opacity) in [(7., 0.10), (4., 0.16), (2., 0.21)] {
                    d.panel_fill(
                        (row.0 + 1., top + offset, row.2 - 2., h),
                        tint(rgb(0, 0, 0), opacity),
                    );
                }
            }
            if lifted {
                d.panel_fill(row, PANEL);
                d.panel_fill(row, tint(c, 0.105));
                d.rect(row.0 + 2., top + 10., 2.5, h - 20., c);
            } else {
                d.panel(row, PANEL, LINE);
            }
            if !lifted {
                d.rect(
                    17.,
                    top + 6.,
                    2.5,
                    h - 12.,
                    tint(c, if power > 0.001 { 1. } else { 0.4 }),
                );
            }
            if !self.eq_expanded {
                grip(
                    d,
                    26.,
                    y + 25.,
                    if lifted || d.is_hovered((16., top, 270., h)) {
                        c
                    } else {
                        MUTED
                    },
                );
            }
            let r = insert_control(slot, POWER);
            let key = base + POWER;
            let source = self.source();
            let ring = source.map_or(ink, |s| SOURCE[s]);
            if source.is_some() || d.is_hovered(r) {
                d.outline(r, tint(ring, 0.68));
            }
            if let Some(s) = source {
                d.text_centered(
                    56.,
                    y + 33.,
                    &format!("{:+.0}", 100. * p.depth[s][key]),
                    11.,
                    ring,
                );
            } else {
                let cy = y + 29.;
                d.circle(56., cy, 10., tint(ink, 0.12 + 0.11 * power), true);
                let arc: [_; 25] = std::array::from_fn(|i| {
                    let a = TAU * (0.84 + 0.82 * i as f32 / 24.);
                    (56. + a.cos() * 7., cy + a.sin() * 7.)
                });
                d.poly(&arc, ink, 1.6);
                d.line(56., cy - 9., 56., cy, ink, 1.8);
                if let Some(s) = p.depth.iter().position(|r| r[key].abs() > 1e-5) {
                    d.circle(66., cy - 11., 2., SOURCE[s], true);
                }
            }
            self.title(
                d,
                76.,
                y + 34.,
                TITLES[u],
                13.,
                if wet || d.dimmed { TEXT } else { MUTED },
            );
            if self.eq_expanded {
                self.title(d, EQ_MODEL.0 + 10., y + 34., "Pleasant EQ", 12., IRIS);
            } else {
                let preview = insert_preview(slot);
                display(
                    d,
                    preview,
                    u,
                    f,
                    if d.dimmed {
                        MUTED
                    } else if wet {
                        c
                    } else {
                        tint(c, 0.54)
                    },
                );
                if u == EQ {
                    chevron(d, (140., y + 8., 28., 42.), ink);
                    if d.is_hovered(eq_link(slot)) {
                        d.outline(preview, c);
                    }
                }
            }
            for (i, name) in LABELS[u].iter().enumerate() {
                let key = base + i;
                let r = insert_control(slot, i);
                let (x, y, w, h) = r;
                let n = p.knobs[key];
                let (value, pos, col) = if let Some(s) = source {
                    let depth = p.depth[s][key];
                    d.outline(r, tint(SOURCE[s], if d.is_hovered(r) { 0.9 } else { 0.42 }));
                    (
                        format!("{:+.0}%", depth * 100.),
                        0.5 + depth * 0.5,
                        SOURCE[s],
                    )
                } else {
                    (
                        crate::effects::readout(key, n),
                        n,
                        if wet || i == 5 || d.is_hovered(r) {
                            c
                        } else {
                            tint(c, if d.dimmed { 0.82 } else { 0.68 })
                        },
                    )
                };
                let center = x + w * 0.5;
                if d.is_hovered(r) {
                    d.panel_fill(r, tint(col, 0.09));
                }
                let text = if d.is_hovered(r) {
                    c
                } else if d.dimmed || wet || i == 5 {
                    TEXT
                } else {
                    MUTED
                };
                d.with_label_font(|d| d.text_centered(center, y + 14., name, 11.5, text));
                d.text_centered(center, y + h - 6., &value, 11., col);
                let left = x + 6.;
                let span = w - 12.;
                let start = if source.is_some() || bipolar(key) {
                    center
                } else {
                    left
                };
                let end = left + span * pos;
                let cy = y + 26.;
                track(d, TRACKS[u][i], (left, cy, span), start, end, col);
                if source.is_none() {
                    if (f.values[key] - n).abs() > 0.002 {
                        let px = left + span * f.values[key];
                        d.line(px, cy - 5., px, cy + 5., TEXT, 1.7);
                    }
                    let mut dot = left;
                    for (s, &accent) in SOURCE.iter().enumerate() {
                        if p.depth[s][key].abs() > 1e-5 {
                            d.circle(dot, cy + 7., 1.6, accent, true);
                            dot += span / SOURCE.len() as f32;
                        }
                    }
                }
            }
        }
        d.dimmed = dimmed;
        d.oy = origin;
        d.hover = hover;
        d.alpha_mul = alpha;
    }
}

// Match the parameter order in effects::LABELS. Moving an insert never
// changes its controls, and related parameters share the same visual scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Track {
    Rate,
    Depth,
    Time,
    Stereo,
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
}
const TRACKS: [[Track; 6]; UNITS] = {
    use Track::*;
    [
        [Rate, Depth, Time, Stereo, Feedback, Mix],
        [Rate, Depth, Frequency, Stereo, Feedback, Mix],
        [Rate, Depth, Time, Stereo, Feedback, Mix],
        [Time, Feedback, Stereo, CutLow, CutHigh, Mix],
        [Depth, Decay, CutHigh, Stereo, Time, Mix],
        [Level, Frequency, Level, Q, Level, Mix],
        [Level, Ratio, Attack, Decay, Level, Mix],
    ]
};

fn track(d: &mut Draw, style: Track, (x, y, w): (f32, f32, f32), start: f32, end: f32, c: Ink) {
    use Track::*;
    let range = start.min(end)..=start.max(end);
    let ink = |px| if range.contains(&px) { c } else { LINE };
    let at = |t: f32| x + w * t;
    // Use the same horizontal position for dragging, automation and modulation.
    // The contours describe the scale, while the solid handle marks the value.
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
            let draw = |d: &mut Draw, a: f32, b: f32, color: Ink| {
                let pts: [_; 49] = std::array::from_fn(|i| {
                    let px = a + (b - a) * (i as f32 / 48.);
                    (px, y - 4.5 * curve((px - x) / w))
                });
                d.poly(&pts, color, 1.65);
            };
            draw(d, x, x + w, LINE);
            if start != end {
                draw(d, start, end, c);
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
        Stereo => {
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
            let width = if style == Mix { 3.5 } else { 1.8 };
            d.line(x, y, x + w, y, LINE, width);
            d.line(start, y, end, y, c, width);
            if style == Level {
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
                d.circle(end, y, if style == Mix { 4. } else { 3.1 }, c, true);
            }
        }
    }
}

fn display(d: &mut Draw, r: Rect, u: usize, f: &Frame, c: Ink) {
    let (x, y, w, h) = r;
    let k = &f.values[effect(u)..];
    let mid = y + h / 2.;
    plots::grid(d, r, 4);
    match u {
        PHASER | FLANGER => {
            // Notch positions sweep logarithmically for the phaser and at
            // equal frequency intervals for the short modulated delay.
            for side in [1., 0.] {
                let lfo = (TAU * (f.effects.phases[u] + side * k[3] * 0.5)).sin();
                let pts: [_; 101] = std::array::from_fn(|i| {
                    let t = i as f32 / 100.;
                    let a = if u == PHASER {
                        let centre = scale(u, 2, k[2]) * (3. * k[1] * lfo).exp2();
                        6. * ((30. * 500f32.powf(t)) / centre).atan()
                    } else {
                        let delay = scale(u, 2, k[2]) * (1. + 0.94 * k[1] * lfo);
                        std::f32::consts::PI * delay * t
                    };
                    (
                        x + 3. + t * (w - 6.),
                        mid + (0.5 - a.cos().abs()) * (h - 10.),
                    )
                });
                d.poly(&pts, tint(c, 1. - side * 0.6), 1.5);
            }
        }
        CHORUS => {
            for side in [1., 0.] {
                let pts: [_; 51] = std::array::from_fn(|i| {
                    let t = i as f32 / 50.;
                    let a = TAU * (t + f.effects.phases[u] + side * k[3] * 0.5);
                    (x + 3. + (w - 6.) * t, mid - a.sin() * k[1] * (h * 0.42))
                });
                d.poly(&pts, tint(c, 1. - side * 0.53), 1.6);
                d.circle(pts[0].0, pts[0].1, 2.2, c, true);
            }
        }
        DELAY => {
            let gap = 5. + k[0] * 20.;
            for i in 0..20 {
                let px = x + 6. + i as f32 * gap;
                if px > x + w - 4. {
                    break;
                }
                let v = (h * 0.41) * (0.93 * k[1]).powi(i);
                let pan = if i % 2 == 0 { k[2] } else { -k[2] };
                d.line(
                    px,
                    mid - v * (1. + pan) * 0.5,
                    px,
                    mid + v * (1. - pan) * 0.5,
                    c,
                    2.6,
                );
            }
        }
        REVERB => {
            for i in 0..45 {
                let t = i as f32 / 45.;
                let px = x + 3. + (w - 6.) * (k[4] * 0.2 + t * (1. - k[4] * 0.2));
                let v = 0.45 * h * (-t * (5. - 4. * k[1])).exp();
                let a = 0.67 + 0.3 * (i as f32 * 4.3).sin();
                d.line(
                    px,
                    mid - v * a,
                    px,
                    mid + v * (1.24 - a),
                    tint(c, 0.88),
                    1.3,
                );
            }
        }
        EQ => {
            let tone = crate::effects::EqResponse::new(k, f.rate);
            let pts: [_; 65] = std::array::from_fn(|i| {
                let t = i as f32 / 64.;
                let gain = tone.magnitude(25. * 720f32.powf(t), k[5]);
                (
                    x + 2. + (w - 4.) * t,
                    mid - 18. * gain.log10().clamp(-1., 1.),
                )
            });
            plots::glow(d, &pts, c);
        }
        COMP => {
            let reduction = f.effects.reduction;
            let threshold = k[0];
            let pts: [_; 33] = std::array::from_fn(|i| {
                let t = i as f32 / 32.;
                let level = t.min(threshold) + (t - threshold).max(0.) / 20f32.powf(k[1]);
                (x + 3. + t * (w - 6.), y + h - 4. - level * (h - 8.))
            });
            d.poly(&pts, c, 1.6);
            d.rect(
                x + 2.,
                y + 2.,
                (w - 4.) * (reduction / 24.).min(1.),
                3.,
                ROSE,
            );
        }
        _ => unreachable!(),
    }
}
