use super::*;
use crate::effects::*;
use std::f32::consts::TAU;

const COLORS: [Ink; UNITS] = [
    AQUA,
    IRIS,
    ROSE,
    SKY,
    APRICOT,
    LIME,
    GOLD,
    rgb(255, 130, 96),
    AQUA,
    IRIS,
    ROSE,
    rgb(122, 204, 255),
];

#[derive(Clone, Copy)]
pub(in crate::ui) struct RackMotion {
    y: [f32; UNITS],
    time: std::time::Instant,
}

impl RackMotion {
    fn new(order: Order, time: std::time::Instant) -> Self {
        let mut y = [0.; UNITS];
        for (slot, u) in order.ids().into_iter().enumerate() {
            y[u] = insert_row(slot).1;
        }
        Self { y, time }
    }

    // Animation is tracked in chain coordinates. Only the displacement from
    // the target travels with a row when it is painted in the viewport.
    fn offset(&self, u: usize, slot: usize) -> f32 {
        self.y[u] - insert_row(slot).1
    }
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
            if self.eq_expanded { "Close EQ" } else { "EQ" },
            COLORS[EQ],
            self.eq_expanded,
        );
        d.dimmed = bypassed(VOCODER);
        button(
            d,
            VOC_TOGGLE,
            if self.vocoder_expanded {
                "Close Voc"
            } else {
                "Vocoder"
            },
            COLORS[VOCODER],
            self.vocoder_expanded,
        );
        d.dimmed = dimmed;
        let mut dragged = None;
        let mut pointer_y = 0.;
        let first = self.rack_first.min(UNITS.saturating_sub(RACK_VISIBLE));
        if let Some(Drag::Insert(from, grab)) = self.drag {
            if let Some((x, y)) = self.hover {
                let to = insert_slot(first, x, y).unwrap_or(from);
                dragged = Some(order.ids()[from]);
                pointer_y = (y - grab).clamp(insert_row(0).1, insert_row(RACK_VISIBLE - 1).1)
                    + (insert_row(first).1 - insert_row(0).1);
                order.move_to(from, to);
                d.dimmed = bypassed(order.ids()[to]);
                d.panel_fill(insert_row(to - first), tint(COLORS[order.ids()[to]], 0.065));
                d.dimmed = dimmed;
            }
        }
        let now = std::time::Instant::now();
        let mut motion = self
            .rack_motion
            .get()
            .unwrap_or_else(|| RackMotion::new(design.order, now));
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
        } else if self.vocoder_expanded {
            self.vocoder_graph(d, f, &design.input, design.eco);
        } else if self.shaper_expanded {
            self.transfer_curve(d, p, f);
        } else {
            scroll::List::Rack.draw(d, self.rack_first, UNITS, RACK_VISIBLE);
        }
        // Paint the lifted card last. Its grab point stays under the cursor
        // while the other modules ease into the available slots.
        let ids = order.ids();
        let expanded = self.rack_expanded();
        let visible_range = if expanded {
            0..UNITS
        } else {
            first..(first + RACK_VISIBLE).min(UNITS)
        };
        for slot in visible_range
            .clone()
            .filter(|&i| Some(ids[i]) != dragged)
            .chain(visible_range.filter(|&i| Some(ids[i]) == dragged))
        {
            let u = ids[slot];
            if self.shaper_expanded && u != SHAPER {
                continue;
            }
            if self.eq_expanded && u != EQ {
                continue;
            }
            if self.vocoder_expanded && u != VOCODER {
                continue;
            }
            // The graph replaces the other cards. The original controls
            // sit directly below it, independent of processing order.
            let vis_slot = if expanded { EQ_ROW } else { slot - first };
            let row = insert_row(vis_slot);
            let lifted = dragged == Some(u);
            if !expanded {
                d.oy = origin + motion.offset(u, slot) * d.s;
            }
            let (_, top, _, h) = row;
            let y = top + 7.;
            let base = effect(u);
            d.dimmed = bypassed(u);
            let power = f.values[base + POWER];
            let wet = power * f.values[base + 5] > 1e-6;
            let c = if d.dimmed { TEXT } else { COLORS[u] };
            let ink = if power > 0.001 || d.is_hovered(insert_control(vis_slot, POWER)) {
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
            d.panel_fill(row, PANEL);
            if lifted {
                d.panel_fill(row, tint(c, 0.105));
            }
            if !expanded {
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
            let slot = vis_slot;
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
            let has_routing = matches!(u, SC_COMP | SPECTRAL);
            self.title(
                d,
                76.,
                y + if has_routing { 17. } else { 34. },
                TITLES[u],
                // Reserve space for the disclosure chevron on the longest title.
                if u == SHAPER && !expanded { 13. } else { 14. },
                if wet || d.dimmed { TEXT } else { MUTED },
            );
            if self.eq_expanded {
                self.title(d, EQ_MODEL.0 + 10., y + 34., "Pleasant EQ", 12., IRIS);
            } else {
                let preview = if has_routing {
                    (173., top + 7., 101., 24.)
                } else {
                    insert_preview(slot)
                };
                display(
                    d,
                    preview,
                    u,
                    f,
                    &design.input,
                    if d.dimmed {
                        MUTED
                    } else if wet {
                        c
                    } else {
                        tint(c, 0.54)
                    },
                );
                if !expanded && matches!(u, EQ | VOCODER | SHAPER) {
                    chevron(d, (146., y + 8., 28., 42.), ink);
                    if d.is_hovered(eq_link(slot)) {
                        d.outline(preview, c);
                    }
                }
                if has_routing {
                    let previous = d.dimmed;
                    d.dimmed = dimmed;
                    choices::select(
                        d,
                        rack_mode_chip(slot),
                        if u == SC_COMP {
                            design.input.sc_source.label()
                        } else {
                            design.input.spectral_mode.label()
                        },
                        COLORS[u],
                        false,
                    );
                    if u == SC_COMP {
                        let listening = matches!(self.drag, Some(Drag::ScListen));
                        button(
                            d,
                            rack_listen(slot),
                            if listening { "Listening" } else { "Listen" },
                            GOLD,
                            listening,
                        );
                    } else {
                        let aux = design.input.spectral_source == 0;
                        choices::select(
                            d,
                            rack_source(slot),
                            if aux { "Aux In" } else { "Main In" },
                            SOURCE[if aux { AUX_MOD } else { MAIN_MOD }],
                            true,
                        );
                    }
                    d.dimmed = previous;
                }
            }
            let divider = insert_control(slot, 5).0 - 9.;
            d.line(divider, y + 6., divider, y + 52., LINE, 1.);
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
                d.with_label_font(|d| d.text_centered(center, y + 14., name, 12.5, text));
                if key == J_MODE && source.is_none() {
                    let manual = crate::studio::pick(n, J_MODES.len());
                    let live = crate::studio::pick(f.values[key], J_MODES.len());
                    let label = if manual != live {
                        format!("{value} → {}", J_MODES[live])
                    } else {
                        value
                    };
                    choices::select(d, (x, y + 19., w, 26.), &label, col, manual != live);
                    for (s, &accent) in SOURCE.iter().enumerate() {
                        if p.depth[s][key].abs() > 1e-5 {
                            d.circle(
                                x + 5. + s as f32 * (w - 10.) / SOURCE.len() as f32,
                                y + h - 3.,
                                1.5,
                                accent,
                                true,
                            );
                        }
                    }
                    continue;
                }
                d.text_centered(center, y + h - 6., &value, 12., col);
                let left = x + 6.;
                let span = w - 12.;
                let start = if source.is_some()
                    || bipolar(key)
                    || matches!((u, i), (VOCODER, 0) | (SPECTRAL, 1) | (SHAPER, 1 | 4))
                {
                    center
                } else {
                    left
                };
                let end = left + span * pos;
                let cy = y + 26.;
                let style = TRACKS[u][i];
                let animated = matches!(style, Track::Stereo | Track::Phase);
                let live = source.is_none() && (f.values[key] - n).abs() > 0.002;
                let position = if animated && live && f.voices > 0 && !d.is_hovered(r) {
                    left + span * f.values[key]
                } else {
                    end
                };
                track(d, style, (left, cy, span), start, position, col);
                if source.is_none() {
                    if live && !animated {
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
}
const TRACKS: [[Track; 6]; UNITS] = {
    use Track::*;
    [
        [Rate, Depth, Time, Stereo, Feedback, Mix],
        [Rate, Depth, Frequency, Phase, Feedback, Mix],
        [Rate, Depth, Time, Phase, Feedback, Mix],
        [Time, Feedback, PingPong, CutLow, CutHigh, Mix],
        [Depth, Decay, CutHigh, Stereo, Time, Mix],
        [Level, Frequency, Level, Q, Level, Mix],
        [Level, Ratio, Attack, Decay, Level, Mix],
        [Level, Ratio, Attack, Decay, Frequency, Mix],
        [Frequency, Attack, Decay, Depth, Depth, Mix],
        [Depth, Level, Attack, Decay, Depth, Mix],
        [Level, Level, Depth, Depth, Level, Mix],
        [Level, Rate, Depth, Stereo, Level, Mix],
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
            let spread = 10. * ((end - x) / w).clamp(0., 1.);
            for sign in [-1., 1.] {
                let cx = at(0.5) + sign * spread;
                d.circle(cx, y, 7., tint(c, 0.19), true);
                d.circle(cx, y, 7., c, false);
            }
        }
        Phase => {
            let offset = 0.5 * (end - x) / w;
            for (shift, ink) in [(0., LINE), (offset, c)] {
                let wave: [_; 49] = std::array::from_fn(|i| {
                    let t = i as f32 / 48.;
                    (at(t), y - 5.5 * (TAU * (t + shift)).sin())
                });
                d.poly(&wave, ink, 1.5);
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
                slider_fill(
                    d,
                    (x, y, w),
                    if style == Mix { 8. } else { 6.2 },
                    (start - x) / w,
                    (end - x) / w,
                    c,
                );
            }
        }
    }
}

fn missing_bus(u: usize, f: &Frame, input: &crate::input::InputDesign) -> Option<&'static str> {
    use crate::input::ScSource;
    let main = (!f.has_main_input).then_some("No Main In");
    let aux = (!f.has_aux_input).then_some("No Aux In");
    match u {
        SC_COMP => match input.sc_source {
            ScSource::Main => main,
            ScSource::Aux => aux,
            ScSource::Both if main.is_some() && aux.is_some() => Some("No buses"),
            _ => None,
        },
        VOCODER => match input.vocoder_routing.sources(None, main, aux) {
            [Some(_), Some(_)] => Some("No buses"),
            [carrier, modulator] => carrier.or(modulator),
        },
        SPECTRAL if input.spectral_source == 0 => aux,
        SPECTRAL => main,
        _ => None,
    }
}

fn display(d: &mut Draw, r: Rect, u: usize, f: &Frame, input: &crate::input::InputDesign, c: Ink) {
    let (x, y, w, h) = r;
    let k = &f.values[effect(u)..];
    let mid = y + h / 2.;
    if let Some(status) = missing_bus(u, f, input) {
        d.panel_fill(r, BG);
        d.with_label_font(|d| d.text_centered(x + 0.5 * w, mid + 4., status, 11., MUTED));
        return;
    }
    plots::grid(d, r, 4);
    match u {
        SHAPER => {
            let points: [_; 9] = std::array::from_fn(|i| {
                (
                    x + i as f32 * w / 8.,
                    y + 3. + (h - 6.) * (1. - f.values[SHAPE + i]),
                )
            });
            d.poly(&points, c, 1.6);
        }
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
        J_CHORUS => {
            let mode = scale(u, 0, k[0]) as usize;
            let depth = scale(u, 2, k[2]);
            // Compress the time scale of the fast shared sweep so the two
            // individual delay paths remain legible in the small preview.
            let cycles = [1., 1.68, 3.][mode];
            for side in [1, 0] {
                let points: [_; 81] = std::array::from_fn(|i| {
                    let t = i as f32 / 80.;
                    let delays = j_sweep(mode, f.effects.j_phase + cycles * t, depth);
                    let avg = 0.5 * (delays[0] + delays[1]);
                    let v = avg + k[3] * (delays[side] - avg);
                    let span = if mode == 2 { 1. } else { 7.5 };
                    (x + 3. + (w - 6.) * t, mid - v * h / span)
                });
                d.poly(&points, tint(c, if side == 0 { 1. } else { 0.5 }), 1.55);
                d.circle(points[0].0, points[0].1, 2., c, true);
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
        COMP | SC_COMP => {
            let reduction = if u == SC_COMP {
                let key = (w - 6.) * f.effects.sc_key.clamp(0., 1.);
                if key >= 0.5 {
                    d.rect(x + 3., y + h - 5., key, 3., AQUA);
                }
                f.effects.sc_reduction
            } else {
                f.effects.reduction
            };
            let width = (w - 6.) * (reduction / 24.).min(1.);
            if width >= 0.5 {
                d.rect(x + 3., y + 2., width, 3., ROSE);
            }
            let th = k[0];
            let top = th + (1. - th) / 20f32.powf(k[1]);
            let point =
                |t: f32, level: f32| (x + 3. + t * (w - 6.), y + h - 6. - level * (h - 12.));
            d.poly(&[point(0., 0.), point(th, th), point(1., top)], c, 1.4);
        }
        VOCODER | SPECTRAL => {
            let (bands, color) = if u == VOCODER {
                (&f.effects.vocoder_bands, c)
            } else {
                (&f.effects.spectral_bands, tint(c, 0.8))
            };
            let bw = (w - 6.) / BANDS as f32;
            for (b, value) in bands.iter().enumerate() {
                let bh = (h - 6.) * value.clamp(0., 1.);
                if bh >= 0.5 {
                    let top = if u == VOCODER {
                        y + h - 3. - bh
                    } else {
                        y + 3.
                    };
                    d.rect(x + 3. + b as f32 * bw, top, (bw - 1.).max(1.), bh, color);
                }
            }
        }
        _ => unreachable!(),
    }
}

impl Surface {
    fn vocoder_graph(&self, d: &mut Draw, f: &Frame, input: &crate::input::InputDesign, eco: bool) {
        d.panel((16., 104., 840., 466.), PANEL, LINE);
        let c = COLORS[VOCODER];
        choices::select(d, VOC_ROUTING_BTN, input.vocoder_routing.label(), c, true);
        button(
            d,
            VOC_STEREO_BTN,
            if input.vocoder_stereo {
                "Stereo mod"
            } else {
                "Mono mod"
            },
            c,
            input.vocoder_stereo,
        );
        let peak = |[l, r]: [f32; 2]| l.max(r);
        // With no active insert the rack is skipped, so its input and
        // output are identical. External meters remain live in bypass.
        let synth = if f.effects.tail {
            f.effects.vocoder_input
        } else {
            peak(f.peak)
        };
        let sources = input.vocoder_routing.sources(
            (
                "Synth",
                SKY,
                if synth > 1e-5 { "Signal" } else { "Silent" },
                synth,
            ),
            (
                "Main In",
                SOURCE[MAIN_MOD],
                self.bus_status(f, 0),
                peak(f.input_peaks[0]),
            ),
            (
                "Aux In",
                SOURCE[AUX_MOD],
                self.bus_status(f, 1),
                peak(f.input_peaks[1]),
            ),
        );
        for (i, (name, ink, status, level)) in sources.into_iter().enumerate() {
            let x = 338. + i as f32 * 256.;
            let role = ["Carrier", "Modulator"][i];
            self.title(d, x, 130., role, 12., TEXT);
            d.with_label_font(|d| d.text(x + 78., 130., name, 12., ink));
            d.rect(x, 141., 244., 7., BG);
            if status == "Signal" {
                let db = 20. * level.log10();
                d.text_right(x + 244., 130., &format!("{db:.1} dBFS"), 11., TEXT);
                d.rect(x, 141., 244. * (1. + db / 100.).clamp(0., 1.), 7., ink);
            } else {
                d.text_right(x + 244., 130., status, 11., MUTED);
            }
        }
        let (x, y, w, h) = (34., 166., 804., 362.);
        plots::grid(d, (x, y, w, h), 12);
        let bands = if eco { 12 } else { BANDS };
        let bw = w / bands as f32;
        for b in 0..bands {
            let index = b * BANDS / bands;
            let live = f.effects.vocoder_bands[index].clamp(0., 1.);
            let frz = f.effects.vocoder_frozen[index].clamp(0., 1.);
            let bx = x + b as f32 * bw + 2.;
            let bar_w = (bw - 4.).max(2.);
            let lh = h * live;
            if lh >= 0.5 {
                d.rect(bx, y + h - lh, bar_w, lh, tint(c, 0.72));
            }
            if h * frz >= 0.5 {
                let fy = y + h - h * frz;
                d.line(bx, fy, bx + bar_w, fy, GOLD, 2.);
            }
        }
        d.rect(x, 544., 12., 8., c);
        d.line(x + 135., 548., x + 149., 548., GOLD, 2.);
        d.with_label_font(|d| {
            d.text(x + 20., 552., "Live envelope", 11.5, TEXT);
            d.text(x + 157., 552., "Frozen envelope", 11.5, TEXT);
        });
        let status = if f.values[effect(VOCODER) + POWER] <= 0.001 {
            "Bypassed".into()
        } else if f.values[effect(VOCODER) + 5] <= 0.001 {
            "Mix 0%".into()
        } else {
            format!("{bands} bands")
        };
        d.text_right(x + w, 552., &status, 11.5, MUTED);
    }
}

#[cfg(test)]
#[path = "rack_tests.rs"]
mod tests;
