use super::*;
use crate::{filters, waves};
use pleasant_ui::{with_alpha as tint, BG, LINE, PANEL, TEXT};
use std::f32::consts::{FRAC_PI_2, TAU};

pub(super) fn grid(d: &mut Draw, r: Rect, columns: usize) {
    let (x, y, w, h) = r;
    d.rect(x, y, w, h, BG);
    for i in 1..columns {
        let cx = x + w * i as f32 / columns as f32;
        d.line(cx, y + 1., cx, y + h - 1., tint(LINE, 0.58), 0.8);
    }
    for i in 1..4 {
        let cy = y + h * i as f32 / 4.;
        d.line(x + 1., cy, x + w - 1., cy, tint(LINE, 0.55), 0.8);
    }
}

pub(super) fn glow(d: &mut Draw, points: &[(f32, f32)], c: Ink) {
    d.poly(points, tint(c, 0.1), 5.);
    d.poly(points, c, 1.8);
}

fn bead(d: &mut Draw, x: f32, y: f32, c: Ink) {
    d.soft_circle(x, y, 11., tint(c, 0.6));
    d.circle(x, y, 4., c, true);
    d.circle(x, y, 1.8, TEXT, true);
}

pub fn logo(d: &mut Draw) {
    for j in 0..4 {
        let row: [_; 36] = std::array::from_fn(|i| {
            let t = i as f32 / 35.;
            (
                21. + 32. * t,
                21. + 4.5 * j as f32 - 6. * (TAU * t + 0.46 * j as f32).sin(),
            )
        });
        d.poly_gradient_span(&row, 21., 53., super::paint::AQUA, super::paint::IRIS, 2.2);
    }
}

pub fn response(d: &mut Draw, frame: &Frame, c: Ink, j: usize, expanded: usize) {
    let (x, y, w, h) = filter_plot(j, expanded);
    let k = &frame.values;
    let rate = frame.rate * 2.;
    let section = filters::Section::new(k, j, frame.note, rate);
    let points: [_; 161] = std::array::from_fn(|i| {
        let t = i as f32 / 160.;
        let mag = section.magnitude(cutoff(t), rate, k, j);
        let n = (0.65 + 0.36 * mag.max(0.001).log10()).clamp(0., 1.);
        (x + 2. + (w - 4.) * t, y + h - 4. - (h - 9.) * n)
    });
    // Float cleanly on PANEL without a black grid backdrop.
    d.area_gradient_span(&points, y + h - 2., x, x + w, tint(c, 0.16), tint(c, 0.04));
    glow(d, &points, c);
    let px = x + w * filters::tracked(k, j, frame.note).clamp(0., 1.);
    let py = y + h * (1. - k[FILTER_KEYS[j] + 1]);
    d.line(px, y, px, y + h, tint(c, 0.35), 1.);
    if j == expanded {
        bead(d, px, py, c);
    } else {
        d.circle(px, py, 2.8, c, true);
    }
}

pub(super) fn envelope_nodes(k: &[f32; N], start: usize, r: Rect) -> [(f32, f32); 3] {
    let (x, y, w, h) = r;
    let span = |key: usize| 0.05 + 0.24 * k[key];
    let a = span(start);
    let b = a + span(start + 1);
    let release = 1. - span(start + 3);
    let point = |t: f32, n: f32| (x + 6. + t * (w - 12.), y + h - 6. - n * (h - 13.));
    [
        point(a, 1.),
        point(b, k[start + 2]),
        point(release, k[start + 2]),
    ]
}

fn decay_level(sustain: f32, t: f32) -> f32 {
    sustain + (1. - sustain) * (-5. * t).exp()
}

pub(super) fn env_preview(d: &mut Draw, stages: [Rect; 4], sustain: f32, c: Ink) {
    let [(x, y, _, h), (peak, _, decay, _), _, (release, _, tail, _)] = stages;
    let bottom = y + h - 4.;
    let height = h - 8.;
    let held = bottom - height * sustain;
    let mut points = [(x, bottom); 20];
    for (i, point) in points[1..17].iter_mut().enumerate() {
        let t = i as f32 / 16.;
        *point = (peak + decay * t, bottom - height * decay_level(sustain, t));
    }
    points[17] = (peak + decay, held);
    points[18] = (release, held);
    points[19] = (release + tail, bottom);
    d.area(&points, bottom, tint(c, 0.14));
    d.poly(&points, c, 1.45);
}

pub fn env_graph(
    d: &mut Draw,
    r: Rect,
    frame: &Frame,
    start: usize,
    source: usize,
    c: Ink,
    global: bool,
) {
    let (x, y, w, h) = r;
    grid(d, r, 8);
    let k = frame.values;
    let span = |key: usize| 0.05 + 0.24 * k[key];
    let a = span(start);
    let b = a + span(start + 1);
    let release = 1. - span(start + 3);
    let env = |t: f32| {
        if t < a {
            t / a
        } else if t < b {
            decay_level(k[start + 2], (t - a) / (b - a))
        } else if t < release {
            k[start + 2]
        } else {
            k[start + 2] * (1. - t) / (1. - release)
        }
    };
    let point = |t: f32| (x + 6. + t * (w - 12.), y + h - 6. - env(t) * (h - 13.));
    let points: [_; 201] = std::array::from_fn(|i| point(i as f32 / 200.));
    d.area(&points, y + h - 4., tint(c, 0.12));
    glow(d, &points, c);
    for (px, py) in envelope_nodes(&k, start, r) {
        let hover = d.is_hovered((px - 9., py - 9., 18., 18.));
        d.circle(px, py, if hover { 6. } else { 4.6 }, BG, true);
        d.circle(px, py, if hover { 4.8 } else { 3.6 }, c, true);
        d.circle(px, py, 1.5, if hover { TEXT } else { BG }, true);
    }
    if frame.voices != 0 {
        let py = y + h
            - 6.
            - (if global {
                frame.shared[source]
            } else {
                frame.sources[source]
            }) * (h - 13.);
        d.line(x + 3., py, x + w - 3., py, tint(c, 0.4), 1.);
        bead(d, x + w - 7., py, c);
    }
}

pub fn shaper(d: &mut Draw, (cx, cy): (f32, f32), radius: f32, k: usize, frame: &Frame, c: Ink) {
    // Inscribe the transfer curve in the dial, including hard clipping at the corners.
    let half = radius * std::f32::consts::FRAC_1_SQRT_2;
    d.line(cx - half, cy, cx + half, cy, LINE, 1.);
    let points: [_; 81] = std::array::from_fn(|i| {
        let t = i as f32 / 80.;
        let amp = waves::shape(
            t * 2. - 1.,
            frame.values[k],
            frame.values[k + 1],
            frame.values[curve_y(k)],
        );
        (cx + (2. * t - 1.) * half, cy - amp * half)
    });
    d.area(&points, cy, tint(c, 0.09));
    glow(d, &points, c);
}

pub fn low_freq(d: &mut Draw, s: usize, r: Rect, frame: &Frame, c: Ink, global: bool, lfo: &Lfo) {
    let (x, y, w, h) = r;
    let shape = if s < 2 {
        frame.values[RATE_1 + 2 * s + 1]
    } else {
        0.
    };
    let point = |t: f32| {
        (
            x + t * w,
            y + h * 0.5 - lfo.sample(t, shape) * (h * 0.5 - 4.),
        )
    };
    let row: [_; 101] = std::array::from_fn(|i| point(i as f32 / 100.));
    d.area(&row, y + h * 0.5, tint(c, 0.09));
    d.poly(&row, c, 1.45);
    if frame.voices != 0 {
        let phase = if s >= 15 {
            frame.extra_phases[usize::from(!global)][s - 15]
        } else if global {
            frame.phase[s]
        } else {
            frame.lfo[s]
        };
        let (px, py) = point(phase);
        d.circle(px, py, 3., c, true);
    }
}

pub fn curve_env_preview(
    d: &mut Draw,
    s: usize,
    r: Rect,
    frame: &Frame,
    c: Ink,
    global: bool,
    lfo: &Lfo,
) {
    let (x, y, w, h) = r;
    let bottom = y + h - 3.;
    let span = (h - 6.).max(2.);
    let point = |t: f32| {
        let n = (0.5 + 0.5 * lfo.sample(t, 0.)).clamp(0., 1.);
        (x + t * w, bottom - n * span)
    };
    let row: [_; 81] = std::array::from_fn(|i| point(i as f32 / 80.));
    d.area(&row, bottom, tint(c, 0.12));
    d.poly(&row, c, 1.4);
    if frame.voices != 0 {
        let phase = frame.extra_phases[usize::from(!global)][s - 15];
        let (px, py) = point(phase);
        d.circle(px, py, 2.8, c, true);
    }
}

pub fn generator_preview(
    d: &mut Draw,
    r: Rect,
    g: &crate::studio::Generator,
    frame: &Frame,
    c: Ink,
) {
    let (x, y, w, h) = r;
    let bottom = y + h - 3.;
    let span = (h - 6.).max(2.);
    let at = |t: f32, n: f32| (x + t * w, bottom - n.clamp(0., 1.) * span);
    if g.mode == 5 {
        let src = if frame.voices > 0 {
            &frame.sources
        } else {
            &frame.shared
        };
        let preview: [_; 81] = std::array::from_fn(|i| {
            let t = i as f32 / 80.;
            at(t, g.formula.evaluate(t, g.sample(t), src))
        });
        d.poly(&preview, super::paint::SOURCE[3], 1.3);
    }
    let pts: [_; 65] = std::array::from_fn(|i| {
        let t = i as f32 / 64.;
        at(t, g.sample(t))
    });
    d.area(&pts, bottom, tint(c, 0.12));
    d.poly(&pts, c, 1.4);
}

pub(super) fn dial(d: &mut Draw, center: (f32, f32), radius: f32, origin: f32, value: f32, c: Ink) {
    d.circle(
        center.0,
        center.1,
        radius - 3.,
        pleasant_ui::theme::KNOB_CAP,
        true,
    );
    arc(d, center, radius, 0., 1., LINE, 3.);
    arc(d, center, radius, origin, value, c, 3.);
}

// Keep macro and scene colours visible even at zero.
pub(super) fn amount_dial(d: &mut Draw, center: (f32, f32), radius: f32, value: f32, c: Ink) {
    dial(d, center, radius, 0., value, c);
    range(d, center, radius, value, 1., tint(c, 0.22));
    let (sy, sx) = ((1.5 + 3. * value) * FRAC_PI_2).sin_cos();
    d.line(
        center.0 + (radius - 7.) * sx,
        center.1 + (radius - 7.) * sy,
        center.0 + radius * sx,
        center.1 + radius * sy,
        c,
        2.,
    );
}

pub fn range(d: &mut Draw, center: (f32, f32), radius: f32, start: f32, end: f32, c: Ink) {
    arc(d, center, radius, start, end, c, 1.8);
}

fn arc(d: &mut Draw, center: (f32, f32), radius: f32, start: f32, end: f32, c: Ink, width: f32) {
    let start = start.clamp(0., 1.);
    let end = end.clamp(0., 1.);
    if start == end {
        return;
    }
    let points: [_; 33] = std::array::from_fn(|i| {
        let n = start + (end - start) * i as f32 / 32.;
        let (s, co) = ((1.5 + 3. * n) * FRAC_PI_2).sin_cos();
        (center.0 + co * radius, center.1 + s * radius)
    });
    d.poly(&points, c, width);
}

pub fn editor(d: &mut Draw, j: usize, lfo: &Lfo, f: &Frame, global: bool, c: Ink) {
    let (x, y, w, h) = curve(j);
    grid(d, (x - 6., y - 6., w + 12., h + 12.), 8);
    let shape = if j < 2 {
        f.values[RATE_1 + 1 + j * 2]
    } else {
        0.
    };
    let pos = |t: f32, n: f32| (x + t * w, y + (1. - n) * h * 0.5);
    let at = |t| pos(t, lfo.sample(t, shape));
    let points: [_; 401] = std::array::from_fn(|i| at(i as f32 / 400.));
    d.area(&points, y + h * 0.5, tint(c, 0.13));
    glow(d, &points, c);
    if lfo.custom {
        for pair in lfo.nodes().windows(2) {
            let (px, py) = at((pair[0].x + pair[1].x) * 0.5);
            d.circle(px, py, 3.2, c, true);
            d.circle(px, py, 2., PANEL, true);
        }
        for p in lfo.nodes() {
            let (px, py) = pos(p.x, p.y);
            d.circle(px, py, 6., BG, true);
            d.circle(px, py, 4.3, c, true);
        }
    }
    if f.voices > 0 {
        let (px, py) = at(if j >= 2 {
            f.extra_phases[usize::from(!global)][j - 2]
        } else if global {
            f.phase[j]
        } else {
            f.lfo[j]
        });
        d.line(px, y - 5., px, y + h + 5., tint(TEXT, 0.55), 1.);
        bead(d, px, py, c);
    }
}
