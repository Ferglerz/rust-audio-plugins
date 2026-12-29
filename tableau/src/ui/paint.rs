mod filters;
mod fx_tab;
mod inputs;
mod monitors;
mod motion;
mod orbit;
mod oscillators;
mod paths;
mod rack;
mod settings;
pub(super) use motion::MotionTrace;
mod unison;
use super::{
    events::{destination, Drag},
    *,
};
use pleasant_ui::{
    bezier::CubicBezier, draw::KnobLayout, theme::rgb, with_alpha as tint, BG, GOLD, LINE, MUTED,
    PANEL, TEXT,
};
pub(super) use rack::RackMotion;

pub(super) fn pressure_label<'a>(d: &Draw, name: &'a str, width: f32, size: f32) -> &'a str {
    if name == SOURCES[PRESSURE] && d.text_width(name, size) > width {
        SHORT[PRESSURE]
    } else {
        name
    }
}

pub(super) const AQUA: Ink = rgb(255, 226, 84);
pub(super) const IRIS: Ink = rgb(255, 138, 65);
const APRICOT: Ink = rgb(249, 178, 112);
const SKY: Ink = rgb(110, 189, 252);
pub(super) const ROSE: Ink = rgb(247, 137, 167);
pub(super) const LIME: Ink = rgb(242, 211, 117);
pub(super) const SCENE: [Ink; SLOTS.len()] = [GOLD, rgb(47, 211, 124), APRICOT, SKY, ROSE];
pub(super) const LFO_COLORS: [Ink; 4] = [AQUA, IRIS, SKY, ROSE];
pub(super) const SOURCE: [Ink; SOURCES.len()] = [
    LFO_COLORS[0],
    LFO_COLORS[1],
    LFO_COLORS[0], // Env 1
    APRICOT,
    ROSE,
    LFO_COLORS[1], // Env 2
    LFO_COLORS[2], // Env 3
    LIME,
    GOLD,
    LFO_COLORS[0], // Macro 1
    LFO_COLORS[1],
    LFO_COLORS[2],
    LFO_COLORS[3],
    LIME,
    SKY,
    LFO_COLORS[2],
    LFO_COLORS[3],
    LFO_COLORS[0], // Env 5
    LFO_COLORS[1],
    LFO_COLORS[2],
    LFO_COLORS[3],
    GOLD,
    ROSE,
    AQUA,
    rgb(255, 164, 92),
    LFO_COLORS[3], // Env 4
    AQUA,          // Pitch wheel
    SKY,           // Glide velocity
    AQUA,          // Chord size
    IRIS,          // Chord span
    APRICOT,       // Gain reduction
];
const STAGE: [Ink; 5] = [AQUA, IRIS, GOLD, APRICOT, SKY];

pub(super) fn color(i: usize) -> Ink {
    if let Some(row) = env_index(i) {
        return SOURCE[AMP_SOURCES[row]];
    }
    if let Some((j, _)) = engine_control(i) {
        return LFO_COLORS[j];
    }
    if let Some(j) = (0..3).find(|&j| {
        [WAVE_X[j], WAVE_Y[j], OSC_TRACK[j], OSC_SYMMETRY[j]].contains(&i)
            || LOWER[j].contains(&i)
            || UPPER[j].contains(&i)
            || VARIATION[j].contains(&i)
    }) {
        return LFO_COLORS[j];
    }
    if let Some(j) = FILTER_MODE_Y
        .iter()
        .position(|&k| k == i)
        .or_else(|| FILTER_SPREAD.iter().position(|&k| k == i))
    {
        return [APRICOT, SKY, LIME][j];
    }
    match i {
        AUX | NOISE_PM..NOISE_END => LFO_COLORS[3],
        CHAIN_ORDER | BLEND_X | BLEND_Y => GOLD,
        CUT3.. => LIME,
        238..=248 => unison::color(i),
        154..=160 => APRICOT,
        161..=167 => SKY,
        MATH..ORBIT => SOURCE[9 + (i - MATH) / 7],
        PATHS.. => [AQUA, IRIS, LIME, GOLD, ROSE][(i - TONE) / 14 % 5],
        AUDIO.. => SOURCE[i - AUDIO],
        SYNC_DEPTH.. => LFO_COLORS[(i - SYNC_DEPTH) % 3],
        INPUT_BASE.. => AQUA,
        0..=4 | 17..=18 => AQUA,
        5..=9 | 19..=20 => IRIS,
        CUTOFF..=MODE | TRACK | WET | SEND..=85 => APRICOT,
        CUT2..=MODE2 | 74 | 78 | 86.. => SKY,
        DRIVE_A..=26 => STAGE[(i - DRIVE_A) / 2],
        42..=48 | 59..=63 => LFO_COLORS[2],
        49..=53 => AQUA,
        54..=58 => IRIS,
        64..=69 => ROSE,
        40 => LIME,
        _ => GOLD,
    }
}

pub(super) fn button(d: &mut Draw, r: Rect, text: &str, c: Ink, on: bool) {
    button_sized(d, r, text, c, on, 12.);
}

pub(super) fn button_sized(d: &mut Draw, r: Rect, text: &str, c: Ink, on: bool, size: f32) {
    let hover = d.is_hovered(r);
    let (x, y, w, h) = r;
    d.rect(
        x,
        y,
        w,
        h,
        if on { tint(c, 0.17) } else { tint(LINE, 0.72) },
    );
    if on || hover {
        d.outline(r, tint(c, if hover { 0.85 } else { 0.55 }));
    }
    d.with_label_font(|d| {
        d.text_centered(
            x + w / 2.,
            y + h / 2. + size / 3.,
            text,
            size,
            if on { c } else { TEXT },
        )
    });
}

pub(super) fn chevron(d: &mut Draw, r: Rect, c: Ink) {
    let x = r.0 + r.2 - 10.;
    let y = r.1 + r.3 * 0.5;
    d.poly(&[(x - 2., y - 4.), (x + 2., y), (x - 2., y + 4.)], c, 1.45);
}

pub(super) fn quiet(d: &mut Draw, r: Rect, text: &str, c: Ink, on: bool) {
    let hover = d.is_hovered(r);
    if on || hover {
        d.panel_fill(r, tint(c, if on { 0.19 } else { 0.10 }));
    }
    d.with_label_font(|d| {
        d.text_centered(
            r.0 + r.2 * 0.5,
            r.1 + r.3 * 0.5 + 4.,
            text,
            12.,
            if on || hover { c } else { MUTED },
        )
    });
}

pub(super) fn bar(d: &mut Draw, r: Rect, name: &str, value: &str, n: f32, c: Ink) {
    bar_from(d, r, name, value, 0., n, c);
}

fn bar_from(d: &mut Draw, r: Rect, name: &str, value: &str, start: f32, n: f32, c: Ink) {
    let (x, y, w, h) = r;
    d.with_label_font(|d| d.text(x + 2., y + 15., name, 12., TEXT));
    d.text_right(x + w - 2., y + 15., value, 12., c);
    slider_fill(d, (x + 3., y + h - 8.5, w - 6.), 7.2, start, n, c);
}

pub(super) fn slider_fill(
    d: &mut Draw,
    (x, cy, w): (f32, f32, f32),
    height: f32,
    start: f32,
    end: f32,
    ink: Ink,
) {
    let y = cy - height * 0.5;
    let a = start.clamp(0., 1.);
    let b = end.clamp(0., 1.);
    d.square_rect(x, y, w, height, LINE);
    if a != b {
        d.square_rect(x + w * a.min(b), y, w * (b - a).abs(), height, ink);
    }
}

pub(super) fn osc_caption(d: &mut Draw, r: Rect, label: &str, value: &str, ink: Ink) {
    let label_width = d.with_label_font(|d| d.text_width(label, 12.));
    let value_width = d.text_width(value, 11.5);
    let gap = 5.;
    // A signed two-digit pitch can be wider than the default readout.
    let scale = ((r.2 - 2.) / (label_width + gap + value_width)).min(1.);
    let x = r.0 + (r.2 - scale * (label_width + gap + value_width)) * 0.5;
    let y = r.1 + r.3 - 10.;
    d.with_label_font(|d| d.text(x, y, label, 12. * scale, TEXT));
    d.text(x + (label_width + gap) * scale, y, value, 11.5 * scale, ink);
}

pub(super) fn osc_knob_dots(d: &mut Draw, p: &Patch, key: usize, mut r: Rect, cy: f32) {
    // Leave the modulation arc clear even with the live input toolbar above it.
    r.1 = (r.1 + 6.).min(cy - 27.);
    oscillators::route_dots(d, p, key, r, "", 11.5, 0.);
}

pub(super) fn oscillators_route_dots(
    d: &mut Draw,
    p: &Patch,
    key: usize,
    r: Rect,
    label: &str,
    size: f32,
    reserved: f32,
) {
    oscillators::route_dots(d, p, key, r, label, size, reserved);
}

fn labeled_dial(
    d: &mut Draw,
    layout: &KnobLayout,
    label: &str,
    value: &str,
    origin: f32,
    n: f32,
    ink: Ink,
) {
    d.with_label_font(|d| {
        d.text_centered(layout.cx, layout.label_y, label, layout.label_size, TEXT)
    });
    plots::dial(d, (layout.cx, layout.cy), layout.radius, origin, n, ink);
    d.text_centered(
        layout.cx,
        layout.value_y,
        value,
        layout.value_size,
        if d.light { TEXT } else { ink },
    );
}

// The inner dial follows the signed assignment. The outer arc still shows
// where the modulation takes the parameter relative to its manual value.
fn depth_knob(d: &mut Draw, layout: &KnobLayout, label: &str, s: usize, depth: f32, hover: bool) {
    let empty = depth.abs() < 1e-5;
    let ink = if empty && !hover { MUTED } else { SOURCE[s] };
    let value = if empty && !hover {
        String::new()
    } else if empty {
        "0%".into()
    } else if depth.abs() > 0.999 {
        format!("{:+.0}%", depth * 100.)
    } else {
        format!("{:+.1}%", depth * 100.)
    };
    labeled_dial(d, layout, label, &value, 0.5, 0.5 + 0.5 * depth, ink);
}

fn envelope_link(d: &mut Draw, r: Rect, linked: bool) {
    let (cx, cy) = (r.0 + r.2 * 0.5, r.1 + r.3 * 0.5);
    let ink = if linked || d.is_hovered(r) {
        SKY
    } else {
        MUTED
    };
    if linked || d.is_hovered(r) {
        d.panel_fill(r, tint(SKY, if linked { 0.17 } else { 0.08 }));
    }
    // Two opposing open links, rotated together about the button centre.
    let scale = std::f32::consts::FRAC_1_SQRT_2;
    let point = |u: f32, v: f32| (cx + (u + v) * scale, cy + (v - u) * scale);
    for side in [-1., 1.] {
        let gap = if linked { 0.5 } else { 2.5 };
        let mut half = [point(side * gap, -3.); 13];
        for (i, p) in half[1..12].iter_mut().enumerate() {
            let angle = (i as f32 / 10. - 0.5) * std::f32::consts::PI;
            *p = point(side * (5.5 + 3. * angle.cos()), 3. * angle.sin());
        }
        half[12] = point(side * gap, 3.);
        d.poly(&half, ink, 1.65);
    }
    if linked {
        d.poly(&[point(-4., 0.), point(4., 0.)], ink, 1.65);
    }
}

fn random_group(d: &mut Draw) {
    let (x, y, ..) = RANDOM_PANEL;
    d.panel_fill(RANDOM_PANEL, tint(TEXT, 0.065));
    let (cx, cy) = (x + 13., y + 13.);
    d.outline_rounded(cx - 6.5, cy - 6.5, 13., 13., 3., TEXT, 1.3);
    for (dx, dy) in [(-3., -3.), (3., -3.), (0., 0.), (-3., 3.), (3., 3.)] {
        d.circle(cx + dx, cy + dy, 1.1, TEXT, true);
    }
    d.with_label_font(|d| d.text(x + 25., cy + 4., "Random", 12.5, TEXT));
}

fn eco_leaf(d: &mut Draw, on: bool) {
    let green = rgb(47, 211, 124);
    button(d, ECO, "", green, on);
    let ink = if on || d.is_hovered(ECO) { green } else { TEXT };
    let (x, y, w, h) = ECO;
    let point = |u, v| (x + w / 2. + u, y + h / 2. + v);
    let base = point(-5., 5.);
    let tip = point(7., -8.);
    let upper = CubicBezier([base, point(-11., -6.), point(1., -3.), tip]);
    let lower = CubicBezier([tip, point(8., 3.), point(3., 9.), base]);
    let leaf: [_; 25] = std::array::from_fn(|i| {
        if i <= 12 {
            upper.point(i as f32 / 12.)
        } else {
            lower.point((i - 12) as f32 / 12.)
        }
    });
    if on {
        d.fill_poly(&leaf, ink);
    }
    d.poly(&leaf, ink, 1.5);
    d.poly(&[point(-8., 8.), base], ink, 1.6);
    let vein = CubicBezier([base, point(-3., 2.), point(1., 1.), point(4., -3.)]);
    d.stroke_cubic(vein, if on { PANEL } else { ink }, 1.5, false);
}

fn grip(d: &mut Draw, x: f32, y: f32, c: Ink) {
    for j in 0..3 {
        for i in 0..2 {
            d.circle(x + i as f32 * 4., y + j as f32 * 4., 1.1, c, true);
        }
    }
}

impl Surface {
    pub(super) fn title(&self, d: &mut Draw, x: f32, y: f32, label: &str, size: f32, color: Ink) {
        let prev = d.font;
        d.font = self.bold.get();
        d.text(x, y, label, size, color);
        d.font = prev;
    }
    pub(super) fn source(&self) -> Option<usize> {
        if let Some(Drag::Route(s)) = self.drag {
            Some(s)
        } else {
            self.selected
        }
    }

    fn header(&self, d: &mut Draw, p: &Patch, f: &Frame, appearance: &str) {
        if self.page == Page::Library || d.is_hovered(PRESET) {
            d.panel_fill(PRESET, PANEL);
        }
        d.offset_x = -LEFT;
        plots::logo(d);
        self.title(d, 58., 28., "TABLEAU", 19., TEXT);
        {
            let setup = self.controls.setup.read();
            d.with_label_font(|d| {
                let preset = d.fit_text(&setup.name, 132., 13.);
                d.text(59., 45., &preset, 13., AQUA);
            });
        }
        d.poly(&[(195., 39.), (199., 43.), (203., 39.)], AQUA, 1.5);
        d.offset_x = 0.;
        for (i, (page, name)) in TABS.into_iter().enumerate() {
            let r = tab(i);
            let on = self.page.section_index() == Some(i);
            let mid = r.0 + r.2 * 0.5;
            if d.is_hovered(r) {
                d.panel_fill(r, PANEL);
            }
            if page == Page::Effects {
                self.effects_tab(d, r, f, name, on);
                continue;
            }
            let font = d.font;
            d.font = self.bold.get();
            let cy = r.1 + r.3 * 0.5;
            d.text_middle(
                mid - 0.5 * d.text_width(name, 14.),
                cy,
                name,
                14.,
                if on { AQUA } else { TEXT },
            );
            d.font = font;
            if on {
                d.rounded_rect(mid - 14., cy + 11., 28., 2., 1., AQUA);
            }
        }
        self.inputs_shortcut(d, f);
        if let Some(s) = self.source() {
            let name = match s {
                GLIDE_VELOCITY => "Glide",
                GAIN_REDUCTION => "Gain red",
                _ => SOURCES[s],
            };
            button(d, ROUTING, &format!("{name}   ×"), SOURCE[s], true);
            for (ch, &peak) in f.peak.iter().enumerate() {
                inputs::meter(
                    d,
                    ROUTING.0 + 2.,
                    46. + ch as f32 * 7.,
                    ROUTING.2 - 4.,
                    peak,
                    AQUA,
                );
            }
        } else {
            d.text_right(768., 34., &format!("{:02}", f.voices), 12., MUTED);
            for (i, peak) in f.peak.iter().enumerate() {
                let y = 21. + 9. * i as f32;
                let n = (1. + peak.max(0.0001).log10() / 2.4).clamp(0., 1.);
                for j in 0..23 {
                    let c = if j < 18 {
                        AQUA
                    } else if j < 21 {
                        GOLD
                    } else {
                        ROSE
                    };
                    d.rounded_rect(
                        777. + j as f32 * 2.8,
                        y,
                        2.,
                        5.,
                        1.,
                        if (j as f32) < n * 23. { c } else { LINE },
                    );
                }
            }
        }
        if let Some(s) = self.source() {
            let amount = p.depth[s][OUT];
            bar(
                d,
                OUTPUT,
                "Output depth",
                &format!("{:+.0}%", 100. * amount),
                0.5 + amount * 0.5,
                SOURCE[s],
            );
        } else {
            bar(
                d,
                OUTPUT,
                "Output",
                &readout(OUT, p.knobs[OUT]),
                p.knobs[OUT],
                GOLD,
            );
        }
        d.appearance_button(THEME, appearance);
    }

    fn transfer_curve(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let (x, y, w, h) = TRANSFER;
        let hover = d
            .hover
            .filter(|&(a, b)| point_in_rect(a, b, TRANSFER))
            .map(|(a, _)| knot(a));
        let source = self.source();
        let ink = source.map_or(color(SHAPE), |s| SOURCE[s]);
        d.panel(SHAPER_PANEL, PANEL, LINE);
        self.title(d, x, y - 24., "Waveshaper", 15., ink);
        let status = if let Some(key) = hover {
            let label = source.map_or_else(
                || readout(key, p.knobs[key]),
                |s| format!("{:+.1}%", 100. * p.depth[s][key]),
            );
            format!("{}  {label}", NAMES[key])
        } else if source.is_some() {
            "Point depths".into()
        } else if p.knobs[effect(crate::effects::SHAPER) + crate::effects::POWER] == 0. {
            "Bypassed".into()
        } else {
            "Stereo insert".into()
        };
        d.text_right(357., y - 24., &status, 11.5, MUTED);
        for (i, name) in SHAPE_PRESETS.into_iter().enumerate() {
            let active = shape_points(i)
                .iter()
                .enumerate()
                .all(|(j, n)| (p.knobs[SHAPE + j] - n).abs() < 1e-5);
            button(d, shape_preset(i), name, ROSE, active);
        }
        plots::grid(d, TRANSFER, 8);
        d.line(x, y + h, x + w, y, tint(MUTED, 0.4), 1.);
        d.line(x, y + h * 0.5, x + w, y + h * 0.5, LINE, 1.5);
        d.line(x + w * 0.5, y, x + w * 0.5, y + h, LINE, 1.5);
        let points = |keys: &[f32; N]| {
            std::array::from_fn::<_, 9, _>(|n| {
                (x + w * n as f32 / 8., y + h * (1. - keys[SHAPE + n]))
            })
        };
        let curve = points(&p.knobs);
        if f.voices > 0 && source.is_none() {
            d.poly(&points(&f.values), tint(TEXT, 0.52), 1.4);
        }
        d.poly(&curve, if source.is_some() { LINE } else { ink }, 1.7);
        for (i, (px, py)) in curve.into_iter().enumerate() {
            let key = SHAPE + i;
            let hot = hover == Some(key);
            if let Some(s) = source {
                let amount = p.depth[s][key];
                let end = y + h * 0.5 * (1. - amount);
                d.line(px, y + h * 0.5, px, end, ink, 3.);
                d.circle(px, end, if hot { 5. } else { 3.5 }, ink, true);
            } else {
                d.circle(
                    px,
                    py,
                    if hot { 5. } else { 3.5 },
                    if hot { TEXT } else { ink },
                    true,
                );
                if let Some(s) = p.depth.iter().position(|r| r[key].abs() > 1e-5) {
                    d.circle(px, y + h + 6., 1.9, SOURCE[s], true);
                }
            }
        }
    }

    pub(super) fn global(&self, s: usize) -> bool {
        (0..SLOTS.len()).any(|i| {
            let r = self.route(s, i);
            r.active() && !r.per_note
        })
    }

    fn rail(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let (x, y, w, h) = MOD_STRIP;
        // Use the oscillator tab contour for the inside corner above the keys.
        let right = WHEEL_PANEL.0 + WHEEL_PANEL.2;
        let bottom = WHEEL_PANEL.1 + WHEEL_PANEL.3;
        d.fill_rounded_poly(
            &[
                (x, y),
                (x + w, y),
                (x + w, y + h),
                (right, y + h),
                (right, bottom),
                (x, bottom),
            ],
            pleasant_ui::theme::RADII.panel,
            PANEL,
        );
        let library = self.page == Page::Library;
        let transition = self.slide.and_then(|(from, start)| {
            let t = start.elapsed().as_secs_f32();
            ((from == Page::Library) != library && t < pleasant_ui::page_slide::DURATION)
                .then_some(t)
        });
        if let Some(t) = transition {
            let hover = d.hover.take();
            self.modulator_rail(d, p, f);
            d.scissor(x, y, w, h);
            d.offset_x = if library {
                pleasant_ui::page_slide::position(-w, 0., t)
            } else {
                pleasant_ui::page_slide::position(0., -w, t)
            };
            d.panel_fill(MOD_STRIP, PANEL);
            self.library_filters(d);
            d.offset_x = 0.;
            d.reset_scissor();
            d.hover = hover;
        } else if library {
            self.library_filters(d);
        } else {
            self.modulator_rail(d, p, f);
        }
    }

    fn modulator_rail(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let (x, y, w, h) = MOD_STRIP;
        let open = self.inspector.open;
        quiet(d, rail_tab(false), "Modulators", AQUA, !open);
        quiet(d, rail_tab(true), "Inspector", AQUA, open);
        let slide = self
            .inspector
            .slide
            .map(|t| t.elapsed().as_secs_f32())
            .filter(|&t| t < pleasant_ui::page_slide::DURATION);
        if let Some(t) = slide {
            self.animating.set(true);
            let hover = d.hover.take();
            d.scissor(x, y + 37., w, h - 37.);
            self.sources(d, p, f);
            d.offset_x = if open {
                pleasant_ui::page_slide::position(w, 0., t)
            } else {
                pleasant_ui::page_slide::position(0., w, t)
            };
            d.rect(x, y + 37., w, h - 37., PANEL);
            d.line(x, y + 37., x, y + h, LINE, 1.);
            self.draw_inspector(d, f);
            d.offset_x = 0.;
            d.reset_scissor();
            d.hover = hover;
        } else if open {
            self.draw_inspector(d, f);
        } else {
            self.sources(d, p, f);
        }
    }

    fn source_assigned(&self, p: &Patch, s: usize) -> bool {
        p.depth[s]
            .iter()
            .enumerate()
            .any(|(i, v)| !retired(i) && v.abs() > 1e-5)
            || (0..SLOTS.len()).any(|i| self.route(s, i).depth != 0.)
    }

    fn sources(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let design = self.controls.view_design();
        let linked = !design.split_envelopes;
        let top = ENV_OPEN.1 - 1.;
        if linked {
            let (_, last, _, height) = env_strip(3);
            d.panel_fill(
                (SOURCE_X + 3., top, SOURCE_WIDTH - 6., last + height - top),
                tint(SKY, 0.06),
            );
        }
        d.line(SOURCE_X, 104., SOURCE_X, 642., LINE, 1.);
        random_group(d);
        let divider = source(VELOCITY).1 - 3.;
        d.line(MOD_STRIP.0 + 10., divider, SOURCE_X - 10., divider, LINE, 1.);
        let dividers = [top, source(KEY_SOURCE).1 - 7.];
        for &y in &dividers[usize::from(linked)..] {
            d.line(
                SOURCE_X + 12.,
                y,
                MOD_STRIP.0 + MOD_STRIP.2 - 12.,
                y,
                LINE,
                1.,
            );
        }
        for (r, page, label) in ROUTE_LINKS {
            button(d, r, label, AQUA, self.page == page);
        }
        envelope_link(d, ENV_LINK, linked);
        let header = if d.is_hovered(ENV_OPEN) { SKY } else { TEXT };
        let label = if linked { "Amp Env 1–4" } else { "Env 1–4" };
        d.with_label_font(|d| d.text(ENV_OPEN.0 + 9., ENV_OPEN.1 + 17., label, 13., header));
        chevron(d, ENV_OPEN, SKY);
        for (s, &c) in SOURCE.iter().enumerate() {
            if matches!(s, MOD_WHEEL | PITCH_WHEEL | CHORD_SIZE | CHORD_SPAN) {
                continue;
            }
            let r = source(s);
            let (x, y, w, h) = r;
            let link = source_link(s);
            let hover = d.is_hovered(r) && !link.is_some_and(|a| d.is_hovered(a));
            let on = self.source() == Some(s) || self.page == Page::Motion(s);
            let assigned = self.source_assigned(p, s);
            if on || hover {
                d.panel_fill(r, tint(c, if on { 0.15 } else { 0.075 }));
            }
            let envelope = AMP_SOURCES.iter().position(|&id| id == s);
            let manual = (9..=12).contains(&s);
            let numbered = manual || is_lfo(s) || envelope.is_some() || matches!(s, 17..=20);
            let ink = if on || hover || numbered {
                c
            } else if assigned {
                TEXT
            } else {
                MUTED
            };
            if let Some(row) = envelope {
                let label = amp_label(row, design.amp_routing.targets[row]);
                d.with_label_font(|d| d.text(x + 10., y + h * 0.5 + 4., label, 13., ink));
                let stages = env_stages(row, &p.knobs);
                plots::env_preview(d, stages, p.knobs[ADSR[row] + 2], ink);
                continue;
            }
            let name = match s {
                7 => "Hold",
                21 => "Key",
                22 => "Strike",
                MAIN_MOD => "Main",
                AUX_MOD => "Aux",
                GAIN_REDUCTION => "Gain red",
                GLIDE_VELOCITY => "Glide",
                _ => SOURCES[s],
            };
            let meter_below = matches!(
                s,
                MAIN_MOD | AUX_MOD | GAIN_REDUCTION | VELOCITY | PRESSURE | SLIDE | GLIDE_VELOCITY
            );
            let cy = y + if matches!(s, 7 | 8) {
                10.
            } else if meter_below {
                h * 0.5 - 2.
            } else {
                h * 0.5
            };
            if assigned {
                d.circle(x + 4., cy, 2., c, true);
            }
            d.with_label_font(|d| {
                let size = if s == PRESSURE { 12. } else { 13. };
                let available = w - if link.is_some() { 32. } else { 14. };
                let name = pressure_label(d, name, available, size);
                d.text(x + 10., cy + 4., name, size, ink);
            });
            if let Some(r) = link {
                chevron(
                    d,
                    r,
                    if d.is_hovered(r) {
                        c
                    } else {
                        tint(MUTED, 0.74)
                    },
                );
            }
            let w = w - if link.is_some() { 18. } else { 0. };
            let global = self.global(s);
            if is_lfo(s) {
                let lfo = if s < 2 {
                    &design.lfos[s]
                } else {
                    &design.curves.shapes[s - 15]
                };
                plots::low_freq(
                    d,
                    s,
                    (MOD_PREVIEW_X, y + 2., MOD_PREVIEW_WIDTH, h - 4.),
                    f,
                    if on || hover || assigned {
                        c
                    } else {
                        tint(c, 0.65)
                    },
                    global,
                    lfo,
                );
                continue;
            }
            let live = if matches!(s, MAIN_MOD | AUX_MOD | GAIN_REDUCTION) {
                f.shared[s]
            } else if f.voices == 0 {
                0.
            } else if global {
                f.shared[s]
            } else {
                f.sources[s]
            };
            if matches!(s, 7 | 8) {
                let k = RANDOM + s - 7;
                let (left, top, width, _) = motion_bar(k);
                let (zero, value, label, ink) = if let Some(src) = self.source() {
                    let n = p.depth[src][k];
                    (
                        0.5,
                        0.5 + n * 0.5,
                        format!("{:+.0}%", 100. * n),
                        SOURCE[src],
                    )
                } else {
                    (
                        0.,
                        p.knobs[k],
                        readout(k, p.knobs[k]),
                        if hover { c } else { MUTED },
                    )
                };
                d.text_centered(left + width * 0.5, top + 9., &label, 11.5, ink);
                slider_fill(d, (left, top + 15., width), 5., zero, value, ink);
                d.circle(
                    x + w - 9.,
                    cy,
                    2.5,
                    tint(c, 0.25 + 0.75 * live.clamp(0., 1.)),
                    true,
                );
                continue;
            }
            if manual {
                let j = s - 9;
                let r = macro_dial(j);
                let center = (r.0 + r.2 * 0.5, r.1 + 18.);
                let n = self.controls.macros[j].amount.value();
                let value = if j >= 2 && design.generators[j - 2].mode != 0 {
                    availability::macro_rate(design.generators[j - 2].sync, n)
                } else {
                    format!("{:.0}%", n * 100.)
                };
                if d.is_hovered(r) {
                    d.soft_circle(center.0, center.1, 22., tint(c, 0.27));
                }
                plots::amount_dial(d, center, 14., n, c);
                if f.voices > 0 && (live - n).abs() > 0.002 {
                    plots::range(d, center, 17.5, n, live, TEXT);
                }
                d.text_centered(center.0, r.1 + r.3 - 3., &value, 11., c);
                continue;
            }
            let n = live;
            let (left, width, cy) = if meter_below {
                (x + 10., w - 14., y + h - 3.)
            } else {
                (MOD_PREVIEW_X, MOD_PREVIEW_WIDTH, cy)
            };
            if bipolar_source(s) {
                slider_fill(d, (left, cy, width), 3., 0.5, 0.5 + 0.5 * n, c);
                d.square_rect(left + 0.5 * width - 0.5, cy - 2.5, 1., 5., MUTED);
            } else {
                d.rounded_rect(left, cy - 1.5, width, 3., 1.5, LINE);
                if n > 0. {
                    d.rounded_rect(left, cy - 1.5, width * n, 3., 1.5, c);
                }
            }
        }
    }

    fn knobs(&self, d: &mut Draw, p: &Patch, f: &Frame, page: Page, overview: bool) {
        let drop = destination(self.hovered());
        let bypass = self.controls.library.read().bypass;
        let engines = self.engines();
        let view = self.view_state();
        let dimmed = d.dimmed;
        knobs_for_view(page, engines, view, |key, r, label| {
            // The overview includes all three strips. Only the lower editor
            // follows the selected oscillator. Shared voice settings stay lit.
            let owner = POSITIONS
                .iter()
                .position(|&pos| (pos + 1..=pos + 4).contains(&key));
            if owner.is_some() != overview {
                return;
            }
            let engine = overview || matches!(page, Page::Oscillators(_));
            d.dimmed = dimmed
                || match (owner, page) {
                    (Some(j), _) | (_, Page::Oscillators(j)) => bypass[j],
                    (_, Page::Unison(j)) => bypass[j],
                    (None, Page::OscMod(_)) => {
                        let osc = DRIVES
                            .iter()
                            .position(|&dr| key == dr || key == dr + 1)
                            .unwrap_or(0);
                        bypass[osc]
                    }
                    _ => false,
                };
            let state = self.knob_state(key);
            if let Page::Unison(_) = page {
                if point_in_rect(r.0, r.1, SPREAD_PANEL) {
                    return; // Spread rows draw their own depth and amount bars.
                }
            }
            if matches!(page, Page::Motion(_)) && key == 241 {
                return; // Source envelopes header draws Amp timing spread inline.
            }
            state.draw(d, |d| {
                if let Some(pad) = pads::Pad::triangle(key, r) {
                    self.draw_pad(d, p, f, pad);
                    return;
                }
                if let Some(j) = WAVE_X.iter().position(|&i| key == i) {
                    self.draw_pad(d, p, f, pads::Pad::wave(j));
                    return;
                }
                if STAGES.contains(&key) {
                    self.osc_dial(d, p, f, key, r, label);
                    return;
                }
                if let Some((style, bipolar_track, compact)) =
                    self.track_for_knob(page, engines, key, p, f)
                {
                    if compact {
                        self.draw_compact_track(d, p, f, key, r, label, style, bipolar_track);
                    } else {
                        self.draw_track_cell(d, p, f, key, r, label, style, bipolar_track);
                    }
                    return;
                }
                if OSC_SYMMETRY.contains(&key)
                    || OSC_TRACK.contains(&key)
                    || POSITIONS.contains(&key)
                {
                    self.osc_slider(d, p, f, key, r, label);
                    return;
                }
                if self.source().is_none() && self.discrete(d, r, key, label, p, f) {
                    return;
                }
                let mut layout = KnobLayout::new(r).with_text_sizes(12., 11.5);
                layout.radius = 18.;
                layout.cy = r.1 + 45.;
                layout.label_y = r.1 + 14.;
                layout.value_y = r.1 + 82.;
                let c = color(key);
                let n = p.knobs[key];
                let paired = overview && self.source().is_none();
                if paired {
                    layout.cy = osc_control_y(r);
                } else if overview {
                    layout.label_y = r.1 + 12.;
                    layout.cy = r.1 + r.3 * 0.5;
                    layout.value_y = r.1 + r.3 - 4.;
                } else if key == AUX && matches!(page, Page::Noise(_)) {
                    layout.radius = 30.;
                    layout.cy = r.1 + r.3 * 0.5 + 2.;
                    layout.label_y = r.1 + 16.;
                    layout.value_y = r.1 + r.3 - 10.;
                }
                if self.source().is_none() && matches!(key, 3 | 8 | 45) {
                    if let Some(field) = fields::Field::new(key, r) {
                        field.draw(d, label, p, f, c, self);
                        return;
                    }
                }
                let center = (layout.cx, layout.cy);
                if d.is_hovered(r) || self.source().is_some() && drop == Some(key) {
                    d.soft_circle(
                        center.0,
                        center.1,
                        33.,
                        tint(self.source().map_or(c, |s| SOURCE[s]), 0.28),
                    );
                }
                if let Some(Drag::Route(s)) = self.drag.filter(|_| !state.blocked()) {
                    d.circle(center.0, center.1, 25., tint(SOURCE[s], 0.46), false);
                }
                let editing = self.source();
                let display = self.display_value(key, n);
                if let Some(s) = editing {
                    depth_knob(d, &layout, label, s, p.depth[s][key], drop == Some(key));
                } else {
                    let origin = if bipolar(key) { 0.5 } else { 0. };
                    if paired {
                        plots::dial(d, (layout.cx, layout.cy), layout.radius, origin, n, c);
                        osc_caption(d, r, label, &display, if d.light { TEXT } else { c });
                    } else {
                        labeled_dial(d, &layout, label, &display, origin, n, c);
                    }
                }
                // Keep assignment colours and live modulation legible on grey controls.
                d.dimmed = dimmed;
                let mut last = None;
                let mut dot = 0.;
                for (s, &accent) in SOURCE.iter().enumerate() {
                    if editing.is_none() && p.depth[s][key].abs() > 1e-5 {
                        last = Some(s);
                        if !engine {
                            d.circle(
                                center.0 + 28. + (dot / 30.0_f32).floor() * 5.,
                                center.1 - 12. + dot % 30.,
                                2.3,
                                accent,
                                true,
                            );
                        }
                        dot += 6.;
                    }
                }
                if last.is_some() && engine {
                    osc_knob_dots(d, p, key, r, layout.cy);
                }
                if let Some(s) = self.source().or(last) {
                    let depth = p.depth[s][key];
                    if depth.abs() > 1e-5 {
                        let (start, end) = if bipolar_source(s) {
                            (n - depth, n + depth)
                        } else {
                            (n, n + depth)
                        };
                        plots::range(d, center, 22.5, start, end, tint(SOURCE[s], 0.78));
                    }
                    if f.voices > 0 && (last.is_some() || depth.abs() > 1e-5) {
                        plots::range(d, center, 22.5, n, f.values[key], TEXT);
                    }
                }
            });
        });
        d.dimmed = dimmed;
    }

    pub(super) fn active_adjustment(&self) -> Option<Value> {
        match self.drag {
            Some(Drag::Adjust {
                key, started: true, ..
            }) => Some(key),
            None => {
                let (key, when) = self.recent_scroll?;
                if when.elapsed().as_millis() >= 350 {
                    return None;
                }
                self.animating.set(true);
                Some(key)
            }
            _ => None,
        }
    }

    fn scenes(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        d.panel_fill(SIDE, PANEL);
        let bank = self.controls.bank.read();
        let isolated = self.controls.solo_in(&bank);
        let cue = isolated.map_or_else(|| self.cue(), |i| FIRST + i);
        let weights = self.controls.scene_weights(&bank, p, f.orbit, f.note as u8);
        let amounts = self.scene_weights(&bank, p, f);
        let adjusting = self.active_adjustment();
        if let Some(i) = isolated.filter(|_| self.armed.is_none()) {
            self.title(
                d,
                901.,
                91.,
                &format!("Editing {}", SLOTS[i]),
                16.,
                SCENE[i],
            );
            button(d, CANCEL, "Exit solo", GOLD, true);
        } else if let Some(i) = self.armed {
            self.title(d, 901., 91., &format!("Armed {}", SLOTS[i]), 15., ROSE);
            if bank.slots[i].is_some() {
                button(
                    d,
                    CLEAR,
                    if self.confirm_clear {
                        "Confirm"
                    } else {
                        "Clear"
                    },
                    ROSE,
                    self.confirm_clear,
                );
            }
            button(d, CANCEL, "Cancel", MUTED, false);
        } else {
            self.title(d, 901., 91., "Scenes", 16., TEXT);
            button(d, LIVE_BUTTON, "Live", AQUA, cue == LIVE);
            if let Some(s) = self.source() {
                d.text_right(1127., 90., "DEPTH", 11., SOURCE[s]);
            }
        }
        for (i, &c) in SCENE.iter().enumerate() {
            let r = row(i);
            let (x, y, _, _) = r;
            let slot = bank.slots[i].as_ref();
            let empty = slot.is_none();
            let armed = self.armed == Some(i);
            let on = cue == i + FIRST && !empty;
            let moving = isolated.is_none() && f.modulating && f.voices > 0;
            let current = amounts[i];
            let cy = y + r.3 * 0.5;
            if empty && !armed {
                let hover = d.is_hovered(r);
                if hover {
                    d.panel_fill(r, tint(c, 0.07));
                }
                let ink = if hover { c } else { MUTED };
                let px = morph(i).0 + 24.;
                d.line(px - 6., cy, px + 6., cy, ink, 1.6);
                d.line(px, cy - 6., px, cy + 6., ink, 1.6);
                continue;
            }
            if on || armed || d.is_hovered(r) {
                d.panel_fill(
                    r,
                    tint(
                        if armed { ROSE } else { c },
                        if on || armed { 0.11 } else { 0.05 },
                    ),
                );
            }
            if on || armed {
                d.rounded_rect(x + 1., y + 4., 3., 38., 1.5, if armed { ROSE } else { c });
            }
            let name = slot.map_or("New", |v| v.name.as_str());
            let (nx, _, width, _) = scene_name(i);
            if let Some(rename) = self.rename.as_ref().filter(|r| r.slot == i) {
                d.panel_fill((nx - 3., cy - 11., width + 6., 22.), tint(BG, 0.72));
                let sel = rename.selection();
                let cursor_px = d.text_width(&rename.text[..rename.cursor], 13.);
                let scroll = (cursor_px - (width - 2.)).max(0.);
                d.scissor(nx - 2., cy - 11., width + 4., 22.);
                if !sel.is_empty() {
                    let x0 = nx - scroll + d.text_width(&rename.text[..sel.start], 13.);
                    let x1 = nx - scroll + d.text_width(&rename.text[..sel.end], 13.);
                    d.rect(x0, cy - 9., (x1 - x0).max(1.), 17., tint(c, 0.30));
                }
                d.text(nx - scroll, cy + 4., &rename.text, 13., TEXT);
                if (rename.blink_start.elapsed().as_secs_f32() % 1.06) < 0.56 {
                    let caret_x = nx - scroll + cursor_px;
                    d.line(caret_x, cy - 9., caret_x, cy + 8., c, 1.5);
                }
                d.reset_scissor();
                d.line(nx - 2., cy + 10., nx + width + 2., cy + 10., c, 1.5);
            } else {
                let prev = d.font;
                d.font = self.bold.get();
                let (title, ink) = match adjusting {
                    Some(Value::Morph(slot)) if slot == i => {
                        let amount = match self.drag {
                            Some(Drag::Adjust { n, .. }) => n,
                            _ => self.controls.morph[i].amount.value(),
                        };
                        (format!("{:.0}%", amount * 100.), c)
                    }
                    Some(key @ Value::SceneDepth(s, slot)) if slot == i => {
                        let depth = inspector::dragged_depth(self, key)
                            .unwrap_or_else(|| self.route(s, i).depth);
                        (format!("{:+.1}%", depth * 100.), SOURCE[s])
                    }
                    _ => (d.fit_text(name, width, 13.).into_owned(), TEXT),
                };
                d.text(nx, cy + 4., &title, 13., ink);
                d.font = prev;
            }
            if armed {
                let save = full_arm(i);
                d.panel_fill(
                    save,
                    tint(ROSE, if d.is_hovered(save) { 0.28 } else { 0.16 }),
                );
                d.with_label_font(|d| {
                    d.text_centered(save.0 + save.2 / 2., cy + 4., "Save", 11., ROSE)
                });
            } else {
                let record = arm(i);
                let hover = d.is_hovered(record);
                if hover {
                    d.panel_fill(record, tint(ROSE, 0.18));
                }
                d.circle(
                    record.0 + record.2 * 0.5,
                    cy,
                    if hover { 5. } else { 4. },
                    ROSE,
                    true,
                );
                if self.armed.is_none() {
                    quiet(d, solo(i), "S", GOLD, isolated == Some(i));
                }
            }
            if empty {
                continue;
            }
            let mr = morph(i);
            let mut knob = KnobLayout::new(mr);
            knob.cx = mr.0 + 24.;
            knob.cy = cy;
            knob.radius = 15.5;
            let center = (knob.cx, knob.cy);
            if isolated.is_some() {
                plots::dial(d, center, knob.radius, 0., current, MUTED);
                for x in [knob.cx - 3., knob.cx + 3.] {
                    d.line(x, knob.cy - 4., x, knob.cy + 4., MUTED, 2.5);
                }
                continue;
            }
            let mut shown = None;
            let mut poly = false;
            let mut dot = 0.;
            let editing = self.source();
            for (s, &ink) in SOURCE.iter().enumerate() {
                let r = self.route(s, i);
                if r.depth == 0. || editing.is_some_and(|e| e != s) {
                    continue;
                }
                if editing.is_none() {
                    d.circle(
                        nx + 2. + dot,
                        cy + 11.,
                        1.35,
                        if r.bypass { MUTED } else { ink },
                        true,
                    );
                    dot += 3.5;
                }
                if r.active() {
                    shown = Some(s);
                    poly |= r.per_note;
                }
            }
            if let Some(Drag::Route(s)) = self.drag {
                let preview =
                    matches!(self.preview(),Some(Preview::Scene(src,slot,_)) if (src,slot)==(s,i));
                d.outline(mr, tint(SOURCE[s], if preview { 1. } else { 0.48 }));
                if preview {
                    d.soft_circle(knob.cx, knob.cy, 30., tint(SOURCE[s], 0.38));
                }
            }
            if let Some(s) = editing {
                let hover = d.is_hovered(mr);
                let depth = self.route(s, i).depth;
                let visible = depth.abs() > 1e-5 || hover;
                let ink = if visible { SOURCE[s] } else { MUTED };
                plots::dial(d, center, knob.radius, 0.5, 0.5 + depth * 0.5, ink);
            } else {
                plots::amount_dial(d, center, knob.radius, current, c);
            }
            if let Some(s) = editing.or(shown) {
                let r = self.route(s, i);
                if r.active() {
                    let low = if r.bipolar {
                        weights[i] - r.depth
                    } else {
                        weights[i]
                    };
                    plots::range(d, center, 20., low, weights[i] + r.depth, SOURCE[s]);
                }
            }
            if moving && shown.is_some() {
                if poly {
                    let (lo, hi) = f.dots[..f.voices]
                        .iter()
                        .fold((current, current), |(lo, hi), voice| {
                            (lo.min(voice[i]), hi.max(voice[i]))
                        });
                    plots::range(d, center, 20., lo, hi, tint(c, 0.8));
                }
                plots::range(d, center, 20., weights[i], current, TEXT);
            }
        }
        self.orbit(d, p, &bank, amounts, f);
        let fade = self.controls.fade.value();
        bar(d, FADE, "Cue fade", &time_label(fade_ms(fade)), fade, GOLD);
    }

    fn orbit_setting(&self, d: &mut Draw, p: &Patch, key: usize, label: &str, c: Ink) {
        self.knob_state(key).draw(d, |d| {
            let r = self.orbit_field(key);
            let (x, y, w, h) = r;
            let (v, value, ink) = if let Some(s) = self.source() {
                let n = p.depth[s][key];
                (0.5 + 0.5 * n, format!("{:+.0}%", n * 100.), SOURCE[s])
            } else {
                let n = p.knobs[key];
                let text = if matches!(key, 199 | 200) {
                    self.display_value(key, n)
                } else {
                    format!("{:.0}%", n * 100.)
                };
                (n, text, c)
            };
            if matches!(key, 196 | 197) {
                let hover = d.is_hovered(r);
                d.panel(r, PANEL, ink);
                d.panel_fill(r, tint(ink, if hover { 0.28 } else { 0.10 }));
                d.text(x + 7., y + h * 0.5 + 4., label, 13., TEXT);
                d.text_right(x + w - 6., y + h * 0.5 + 4., &value, 12., ink);
            } else if self.source().is_none() && (key == 199 || key == 200 && !self.free_orbit()) {
                choices::select(d, r, &format!("{label}  {value}"), ink, false);
            } else {
                bar(d, r, label, &value, v, ink);
            }
        });
    }

    fn orbit_options(&self, d: &mut Draw, p: &Patch) {
        let c = color(ORBIT);
        let pad = self.controls.design.read().pad;
        let (x, y, w, h) = ORBIT_MENU;
        d.panel_fill((x - 3., y - 2., w + 6., h + 7.), tint(BG, 0.60));
        d.panel(ORBIT_MENU, PANEL, LINE);
        self.title(d, x + 14., y + 30., "Orbit", 15., c);
        self.state(Hit::OrbitButton(3))
            .draw(d, |d| button(d, panel_button(3), "Reset", ROSE, false));
        for (key, label) in
            ORBIT_OPTIONS
                .into_iter()
                .zip(["Playback", "Speed", "Jitter", "Note offset"])
        {
            self.orbit_setting(d, p, key, label, c);
        }
        self.state(Hit::OrbitButton(7)).draw(d, |d| {
            button(d, panel_button(7), "Per voice", c, pad.per_voice);
        });
        self.state(Hit::OrbitButton(6)).draw(d, |d| {
            button(d, panel_button(8), "Close loop", c, pad.closed);
        });
    }

    fn orbit(
        &self,
        d: &mut Draw,
        p: &Patch,
        bank: &Bank,
        amounts: crate::morph::Weights,
        f: &Frame,
    ) {
        let c = color(ORBIT);
        let pad = self.controls.design.read().pad;
        self.title(d, 901., 353., "Orbit", 14., c);
        self.state(Hit::OrbitButton(0)).draw(d, |d| {
            let r = panel_button(0);
            button(d, r, "", ROSE, self.record_path);
            d.circle(r.0 + r.2 * 0.5, r.1 + r.3 * 0.5, 4.5, ROSE, true);
        });
        self.state(Hit::OrbitButton(1)).draw(d, |d| {
            let r = panel_button(1);
            let x = r.0 + r.2 * 0.5;
            let y = r.1 + r.3 * 0.5;
            let playing = !pad.paused && crate::studio::pick(p.knobs[199], 6) != 0;
            button(d, r, "", c, playing);
            let ink = if playing || d.is_hovered(r) { c } else { TEXT };
            if playing {
                for dx in [-3.5, 1.] {
                    d.rect(x + dx, y - 4.5, 2.5, 9., ink);
                }
            } else {
                d.fill_poly(&[(x - 3., y - 5.), (x + 5., y), (x - 3., y + 5.)], ink);
            }
        });
        self.state(Hit::OrbitButton(6)).draw(d, |d| {
            let r = panel_button(6);
            let cx = r.0 + r.2 * 0.5;
            let cy = r.1 + r.3 * 0.5;
            button(d, r, "", c, pad.closed);
            let ink = if pad.closed || d.is_hovered(r) { c } else { TEXT };
            if pad.closed {
                d.circle(cx, cy, 5.2, ink, false);
                d.circle(cx + 5.2, cy, 1.8, ink, true);
            } else {
                let pts: [_; 13] = std::array::from_fn(|i| {
                    let a = 0.55 + (std::f32::consts::TAU - 1.1) * i as f32 / 12.;
                    (cx + a.cos() * 5.2, cy + a.sin() * 5.2)
                });
                d.poly(&pts, ink, 1.4);
                d.circle(pts[0].0, pts[0].1, 1.5, ink, true);
                d.circle(pts[12].0, pts[12].1, 1.5, ink, true);
            }
        });
        self.state(Hit::OrbitButton(4)).draw(d, |d| {
            let r = panel_button(4);
            button(d, r, "", c, self.orbit_latch);
            d.touch_icon(
                r.0 + r.2 * 0.5,
                r.1 + r.3 * 0.5,
                if self.orbit_latch { c } else { TEXT },
            );
        });
        let r = panel_button(5);
        button(d, r, "", c, self.orbit_expanded);
        for i in [-1., 1.] {
            for j in [-1., 1.] {
                let x = r.0 + r.2 * 0.5 + i * if self.orbit_expanded { 2. } else { 6. };
                let y = r.1 + r.3 * 0.5 + j * if self.orbit_expanded { 2. } else { 6. };
                let len = if self.orbit_expanded { 4.5 } else { -4.5 };
                d.poly(
                    &[(x + i * len, y), (x, y), (x, y + j * len)],
                    if self.orbit_expanded { c } else { TEXT },
                    1.5,
                );
            }
        }
        if self.orbit_expanded {
            for (key, label) in
                ORBIT_OPTIONS
                    .into_iter()
                    .zip(["Playback", "Speed", "Jitter", "Note offset"])
            {
                self.orbit_setting(d, p, key, label, c);
            }
            self.state(Hit::OrbitButton(7)).draw(d, |d| {
                button(d, WIDE_PER_VOICE, "Per voice", c, pad.per_voice);
            });
            self.state(Hit::OrbitButton(6)).draw(d, |d| {
                button(d, WIDE_CLOSE_LOOP, "Close loop", c, pad.closed);
            });
            self.state(Hit::OrbitButton(3))
                .draw(d, |d| button(d, WIDE_RESET, "Reset", ROSE, false));
            return;
        }
        let r = panel_button(2);
        button(d, r, "", c, self.orbit_menu);
        for dx in [-5., 0., 5.] {
            d.circle(
                r.0 + r.2 * 0.5 + dx,
                r.1 + r.3 * 0.5,
                1.5,
                if self.orbit_menu { c } else { TEXT },
                true,
            );
        }
        self.orbit_plot(d, p, bank, amounts, f, ORBIT_HIT, ORBIT_GRAPH);
    }

    fn orbit_plot(
        &self,
        d: &mut Draw,
        p: &Patch,
        bank: &Bank,
        amounts: crate::morph::Weights,
        f: &Frame,
        bounds: Rect,
        graph: Rect,
    ) {
        let c = color(ORBIT);
        let screen = |v| orbit_screen(graph, v);
        if bounds == WIDE_ORBIT {
            d.square_rect(bounds.0, bounds.1, bounds.2, bounds.3, BG);
        }
        let pad = if bounds == WIDE_ORBIT {
            wide_pad()
        } else {
            bounds
        };
        d.panel_fill(pad, BG);
        self.orbit_wave(d, pad);
        let show_axes = self.source().is_some() && graph == self.orbit_graph();
        let gravity = self.controls.weights();
        self.state(Hit::OrbitPad).draw(d, |d| {
            let design = self.controls.design.read().pad;
            let (cx, cy) = screen([0.5, 0.5]);
            let nodes = design.nodes.map(screen);
            d.scissor(pad.0, pad.1, pad.2, pad.3);
            // Subtle rest-origin marker and radial 2D gravity wells around each planet.
            d.line(cx - 7., cy, cx + 7., cy, tint(MUTED, 0.32), 1.);
            d.line(cx, cy - 7., cx, cy + 7., tint(MUTED, 0.32), 1.);
            d.circle(cx, cy, 4., MUTED, false);
            let field_r = crate::studio::GRAVITY_RADIUS * graph.2;
            for (i, scene) in bank.slots.iter().enumerate() {
                if scene.is_some() && !design.disabled[i] {
                    let (x, y) = nodes[i];
                    let g = gravity[i];
                    let alpha = 0.09 + 0.16 * g + 0.12 * amounts[i];
                    d.circle(x, y, field_r, tint(SCENE[i], alpha), false);
                    if g > 0.01 {
                        d.circle(x, y, field_r * (0.35 + 0.65 * g), tint(SCENE[i], 0.05 + 0.08 * g), true);
                    }
                }
            }
            let segs = design.segment_count();
            if segs > 0 {
                let mut curve = Vec::with_capacity(segs * 8 + 1);
                for seg in 0..segs {
                    for step in 0..8 {
                        let u = step as f32 / 8.;
                        curve.push(screen(design.eval_segment(seg, u)));
                    }
                }
                curve.push(screen(design.eval_segment(segs - 1, 1.)));
                d.poly(&curve, tint(c, 0.78), 1.6);
                for v in design.path.iter().take(design.count as usize) {
                    let (x, y) = screen(*v);
                    d.circle(x, y, 1.8, c, true);
                }
            }
            let axes = show_axes.then(|| [self.orbit_field(196), self.orbit_field(197)]);
            let mut labels = orbit::Labels::new(pad, nodes, axes);
            let font = d.font;
            d.font = self.bold.get();
            let size = if bounds == WIDE_ORBIT { 16. } else { 14. };
            for (i, scene) in bank.slots.iter().enumerate() {
                let (x, y) = nodes[i];
                let enabled = scene.is_some() && !design.disabled[i];
                let ink = if enabled { SCENE[i] } else { MUTED };
                d.circle(x, y, 8. + amounts[i] * 7., tint(ink, 0.22), true);
                d.circle(x, y, 4., ink, enabled);
                if let Some(slot) = scene {
                    let width = d.text_width(&slot.name, size);
                    let (left, top, w, h) = labels.place(i, width, size);
                    if width <= w {
                        d.text_middle(left, top + h * 0.5, &slot.name, size, ink);
                    } else {
                        let name = d.fit_text(&slot.name, w, size);
                        d.text_middle(left, top + h * 0.5, &name, size, ink);
                    }
                }
            }
            d.font = font;
            if f.voices > 1 && (design.per_voice || p.knobs[201] > 0.) {
                for &vxy in &f.orbit_dots[..f.voices] {
                    let (vx, vy) = screen(vxy);
                    d.circle(vx, vy, 3.2, tint(c, 0.65), true);
                }
            }
            let live_xy = if f.voices > 0 || f.moving {
                f.orbit_xy
            } else {
                design.xy(&p.knobs, f.orbit, f.note as u8)
            };
            let (x, y) = screen(live_xy);
            d.circle(x, y, 7., tint(TEXT, 0.6), false);
            d.circle(x, y, 3.5, TEXT, true);
            d.reset_scissor();
        });
        if show_axes {
            self.orbit_setting(d, p, 196, "X", c);
            self.orbit_setting(d, p, 197, "Y", c);
        }
    }

    fn cable(&self, d: &mut Draw) {
        let (Some(Drag::Route(s)), Some((x, y))) = (self.drag, self.hover) else {
            return;
        };
        let (sx, sy, w, h) = if matches!(s, MOD_WHEEL | PITCH_WHEEL | CHORD_SIZE | CHORD_SPAN) {
            source(s)
        } else if self.page == Page::Library {
            PRESET
        } else if self.inspector.open {
            rail_tab(false)
        } else {
            source(s)
        };
        // Snap the cable to the edge so the signed depth stays readable.
        let (x, y) = if let Some(Preview::Sound(_, i @ (196 | 197), _)) = self.preview() {
            let r = orbit_control(i);
            (r.0, r.1 + r.3 * 0.5)
        } else {
            (x, y)
        };
        let reach = if x > sx { 1. } else { -1. };
        let start = (if reach > 0. { sx + w - 5. } else { sx + 5. }, sy + h / 2.);
        let bend = reach * (0.4 * (x - start.0).abs()).clamp(40., 190.);
        let curve = CubicBezier([start, (start.0 + bend, start.1), (x - bend, y), (x, y)]);
        d.stroke_cubic(curve, tint(SOURCE[s], 0.2), 7., false);
        d.stroke_cubic(curve, SOURCE[s], 2., false);
        d.circle(x, y, 5., SOURCE[s], true);
    }

    fn pane(&self, d: &mut Draw, p: &Patch, f: &Frame, current: Page) {
        match current {
            Page::Noise(osc) | Page::OscMod(osc) | Page::Resonance(osc) | Page::Unison(osc) | Page::Oscillators(osc) => {
                self.osc_overview(current, d, p, f);
                self.knobs(d, p, f, current, true);
                let dimmed = d.dimmed;
                if let Some(active) = current.detail() {
                    self.accordion(d, p, f, osc, active);
                } else if matches!(current, Page::Noise(_)) {
                    d.dimmed |= self.controls.design.read().bypass.noise;
                    self.noise(d, p, f);
                    self.knobs(d, p, f, current, false);
                } else if matches!(current, Page::Resonance(_)) {
                    d.dimmed |= self.controls.design.read().bypass.resonance;
                    self.resonance(d, f);
                    self.knobs(d, p, f, current, false);
                } else {
                    self.osc_modulation(d, p, f);
                    self.knobs(d, p, f, current, false);
                }
                d.dimmed = dimmed;
                return;
            }
            Page::Filters => self.filters(d, p, f),
            Page::Paths => self.paths(d, p, f),
            Page::Library => {
                self.library_page(d);
                self.settings_panel(d, p, f);
            }
            Page::Effects => self.effects(d, p, f),
            Page::Motion(s) => self.motion(d, p, f, s),
            Page::Active => self.active_routes(d, p),
            Page::Matrix => self.draw_matrix(d, p, f),
        }
        self.knobs(d, p, f, current, false);
    }
    pub(super) fn paint(&self, d: &mut Draw, p: &Patch, f: &Frame, appearance: &str) {
        let pointer = d.hover;
        if self.menu.is_some()
            || self.group_menu
            || self.response.is_some()
            || self.capture.is_some()
            || self.browser.tag_editor.is_some()
        {
            d.hover = None;
        }
        let menu_hover = d.hover;
        if self.orbit_menu && d.is_hovered(ORBIT_MENU) {
            d.hover = None;
        }
        self.effects_backdrop(d, f);
        self.header(d, p, f, appearance);
        let motion = self.slide.and_then(|(from, start)| {
            let elapsed = start.elapsed().as_secs_f32();
            (elapsed < pleasant_ui::page_slide::DURATION).then_some((from, elapsed))
        });
        let fading = self.scope.borrow_mut().update(&self.monitor, f);
        self.animating
            .set(motion.is_some() || fading || self.rename.is_some());
        let fraction = self.orbit_fraction();
        if fraction < 1. {
            if let Some((from, elapsed)) = motion {
                let travel = if from.section_index() < self.page.section_index() {
                    874.
                } else {
                    -874.
                };
                let entry = pleasant_ui::page_slide::position(travel, 0., elapsed);
                d.scissor(14., 62., 862., 592.);
                let hover = d.hover.take();
                for (page, offset) in [(from, entry - travel), (self.page, entry)] {
                    d.offset_x = offset;
                    self.pane(d, p, f, page);
                }
                d.offset_x = 0.;
                d.hover = hover;
                d.reset_scissor();
            } else {
                self.pane(d, p, f, self.page);
            }
            self.rail(d, p, f);
        }
        if fraction != self.orbit_expanded as u8 as f32 {
            self.animating.set(true);
        }
        if fraction > 0. {
            let (x, y, w, h) = WIDE_ORBIT;
            let bank = self.controls.bank.read();
            let amounts = self.scene_weights(&bank, p, f);
            d.scissor(x, y, w, h);
            d.offset_x = w * (1. - fraction);
            self.orbit_plot(d, p, &bank, amounts, f, WIDE_ORBIT, wide_graph());
            d.offset_x = 0.;
            d.reset_scissor();
        }
        self.scenes(d, p, f);
        if self.orbit_menu {
            d.hover = menu_hover;
            self.orbit_options(d, p);
        }
        if motion.is_none()
            && fraction == 0.
            && self
                .page
                .detail()
                .is_none_or(|part| self.detail_shares(part) == part.shares())
        {
            self.draw_highlight(d);
        }
        if self.group_menu {
            d.hover = pointer;
            d.panel(GROUP_LIST, PANEL, LINE);
            for (i, &(_, label)) in GROUPS.iter().enumerate() {
                let r = group_tab(i);
                let on = self.matrix.first() >= SLOTS.len() && i == self.matrix.group();
                if on || d.is_hovered(r) {
                    d.panel_fill(r, tint(SKY, if on { 0.17 } else { 0.08 }));
                }
                d.with_label_font(|d| {
                    d.text(
                        r.0 + 12.,
                        r.1 + r.3 * 0.5 + 4.,
                        label,
                        12.,
                        if on { SKY } else { TEXT },
                    )
                });
            }
            d.hover = None;
        }
        if let Some(Drag::Route(s)) = self.drag {
            d.outline(OUTPUT, tint(SOURCE[s], 0.48));
        }
        self.performance_wheels(d, p, f);
        self.keyboard_with_spectrum(d, p, f.rate);
        self.chord_bracket(d, f.chord);
        self.cable(d);
        self.state(Hit::History(false))
            .draw(d, |d| button(d, UNDO, "Undo", AQUA, false));
        self.state(Hit::History(true))
            .draw(d, |d| button(d, REDO, "Redo", IRIS, false));
        eco_leaf(d, self.controls.design.read().eco);
        let (x, y, w, h) = SETTINGS_COG;
        let (cx, cy) = (x + w / 2., y + h / 2.);
        let active = self.page == Page::Library;
        button(d, SETTINGS_COG, "", AQUA, active);
        let ink = if active || d.is_hovered(SETTINGS_COG) {
            AQUA
        } else {
            TEXT
        };
        let teeth: [_; 32] = std::array::from_fn(|i| {
            let angle = i as f32 * std::f32::consts::TAU / 32.;
            let radius = if i % 4 < 2 { 9. } else { 6.5 };
            (cx + radius * angle.cos(), cy + radius * angle.sin())
        });
        d.fill_poly(&teeth, ink);
        d.circle(cx, cy, 3.5, PANEL, true);
        let end = if self.back.is_empty() {
            UNDO.0
        } else {
            button(d, BACK, "‹  Back", AQUA, false);
            BACK.0
        };
        d.bottom_tooltip(
            (20. - LEFT, 724., end - 25. + LEFT, 40.),
            &self.tooltip(),
            MUTED,
        );
        if let Some(menu) = &self.menu {
            d.hover = pointer;
            menu.draw(d, &p.knobs);
        }
        if let Some(editor) = &self.response {
            d.hover = pointer;
            editor.draw(self, d);
        }
        if let Some(take) = &self.capture {
            d.hover = pointer;
            take.draw(self, d);
        }
        if let Some(editor) = &self.browser.tag_editor {
            d.hover = pointer;
            self.draw_tag_editor(d, editor);
        }
    }
}

impl Surface {
    fn track_for_knob(
        &self,
        page: Page,
        engines: [Kind; 3],
        key: usize,
        p: &Patch,
        f: &Frame,
    ) -> Option<(tracks::Track, bool, bool)> {
        use tracks::Track;
        match page {
            Page::Oscillators(j) => {
                let u = stack(j);
                let kind = engines[j];
                if key == u {
                    return Some((
                        Track::VoicesFan {
                            count: self.effective_voices(j, &f.values),
                        },
                        false,
                        true,
                    ));
                }
                if key == u + 1 {
                    return Some((Track::DetuneFan, false, true));
                }
                if key == u + 2 {
                    return Some((Track::Stereo, false, true));
                }
                if kind == Kind::Table {
                    if key == u + 3 {
                        return Some((Track::HarmonicsSkyline, false, true));
                    }
                    if key == u + 4 {
                        return Some((Track::Phase, false, true));
                    }
                }
                if kind == Kind::Noise {
                    if key == POSITIONS[j] {
                        return Some((Track::NoiseColorTilt, true, false));
                    }
                    if key == u + 3 {
                        return Some((Track::Stereo, false, false));
                    }
                    if key == u + 4 {
                        return Some((Track::NoiseDensity, false, false));
                    }
                }
                if kind == Kind::Dsf {
                    if key == POSITIONS[j] {
                        return Some((Track::SpectralTilt, false, false));
                    }
                    if key == u + 3 {
                        return Some((Track::HarmonicsSkyline, false, false));
                    }
                    if key == u + 4 {
                        return Some((Track::SpectralTilt, false, false));
                    }
                }
                if let Some((owner, n)) = engine_control(key) {
                    if owner == j {
                        return Some(match n {
                            0 | 1 => (Track::Time, false, true),
                            2 => (Track::PlaybackToggle, false, false),
                            3 => (Track::CloudMorph, false, false),
                            4 => (Track::Time, false, false),
                            5 => (Track::GrainSize, false, false),
                            6 => (Track::GrainDensity, false, false),
                            7 => (Track::ScatterDots, false, false),
                            8 => (Track::DetuneFan, false, false),
                            9 => (Track::Stereo, false, false),
                            10 => (Track::ReverseSplit, false, false),
                            11 => (Track::GrainWindow, false, false),
                            12 => (Track::FreezeLock, false, false),
                            13 => (Track::PitchRuler, true, false),
                            14 => (Track::PartialsHorizon, false, false),
                            15 => (Track::StretchAccordion, true, false),
                            16 => (Track::OddBiasWave, false, false),
                            17 => (Track::RollOffDynamic, false, false),
                            18 => (Track::Phase, false, false),
                            19 => (Track::FadeRibbons, false, false),
                            20 => (Track::InharmonicBeat, false, false),
                            21 => (Track::SpectralTilt, true, false),
                            22 => (Track::Time, false, false),
                            23 => (Track::ScanRate, true, false),
                            24 => (Track::BlurPeaks, false, false),
                            25 => (Track::HarmonicsSkyline, false, false),
                            26 => (Track::TransientSpike, false, false),
                            _ => (Track::FormantShift, true, false),
                        });
                    }
                }
                None
            }
            Page::Unison(j) => {
                if key == LOWER[j][1] || key == UPPER[j][1] {
                    return Some((Track::WaveMorph, false, true));
                }
                if key == LOWER[j][2] {
                    return Some((Track::ShiftRuler { upper: false }, false, true));
                }
                if key == UPPER[j][2] {
                    return Some((Track::ShiftRuler { upper: true }, false, true));
                }
                let [depth, scatter, _, phase, _, _, rate] = VARIATION[j];
                if key == depth {
                    return Some((Track::DriftDiverge, false, false));
                }
                if key == rate {
                    return Some((Track::Rate, false, false));
                }
                if key == scatter {
                    return Some((Track::ScatterDots, false, false));
                }
                if key == phase {
                    return Some((Track::FreePhase, false, false));
                }
                None
            }
            Page::Resonance(_) => match key {
                226 => Some((Track::StrikeImpulse, false, false)),
                237 => Some((Track::MalletHardness, false, false)),
                227 => Some((Track::BowFriction, false, false)),
                231 => Some((Track::PitchRuler, true, false)),
                233 => Some((Track::StiffnessWispBlock, false, false)),
                236 => Some((Track::PartialsHorizon, false, false)),
                235 => Some((Track::PickupNode, false, false)),
                228 => Some((Track::Decay, false, false)),
                229 => Some((Track::CutHigh, false, false)),
                232 => Some((Track::SpectralTilt, false, false)),
                224 => Some((Track::Mix, false, false)),
                _ => None,
            },
            Page::Filters => match key {
                k if k == PATHS + 1 => Some((Track::Stereo, false, false)),
                k if k == PATHS + 2 => Some((Track::CrossfeedX, false, false)),
                k if k == PATHS + 3 => Some((
                    Track::ShaperCurve {
                        shape: crate::studio::pick(
                            p.knobs[PATHS + 4],
                            crate::studio::MEMORYLESS_SHAPES,
                        ),
                    },
                    false,
                    false,
                )),
                k if k == PATHS + 5 => Some((Track::CutLow, false, false)),
                _ => None,
            },
            _ => None,
        }
    }

    fn resonance(&self, d: &mut Draw, f: &Frame) {
        let k = &f.values;
        let c = color(BODY);
        self.title(d, 288., 103., "Resonance", 15., c);
        let place = self.controls.view_design().body_place;
        choices::select(
            d,
            BODY_PLACE,
            place.label(),
            c,
            place != crate::studio::BodyPlace::PostFilters,
        );
        let n = 4 + crate::studio::pick(
            if self.controls.design.read().eco {
                k[236].min(0.28)
            } else {
                k[236]
            },
            29,
        );
        d.text(404., 103., &format!("{n} modes"), 13., c);
        self.knob_state(236).draw(d, |d| {
            let (x, y, w, h) = BODY_GRAPH;
            d.line(x, y + h, x + w, y + h, LINE, 1.);
            for i in 0..n {
                let x = x + w * (i as f32 + 0.5) / n as f32;
                let level = (h - 14.) / (1. + k[229] * i as f32 * 0.65);
                d.line(x, y + h, x, y + h - level, tint(c, 0.55), 4.);
                d.circle(x, y + h - level, 3.5, c, true);
            }
        });
        for (band, title) in RESONANCE_BAND_TITLES.into_iter().enumerate() {
            let y = resonance_band_y(band);
            d.line(287., y, 853., y, LINE, 1.);
            d.with_label_font(|d| d.text(287., y + 15., title, 11.5, MUTED));
        }
    }
}
