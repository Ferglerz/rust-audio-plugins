use super::*;
use crate::{filters, waves};
use pleasant_ui::{with_alpha as tint, BG, LINE, MUTED, PANEL, TEXT};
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

pub fn response(d: &mut Draw, frame: &Frame, c: Ink, j: usize) {
    let r = filter_plot(j);
    let (x, y, w, h) = r;
    grid(d, r, 8);
    let k = &frame.values;
    let rate = frame.rate * 2.;
    let section = filters::Section::new(k, j, frame.note, rate);
    let points: [_; 161] = std::array::from_fn(|i| {
        let t = i as f32 / 160.;
        let mag = section.magnitude(cutoff(t), rate);
        let n = (0.65 + 0.36 * mag.max(0.001).log10()).clamp(0., 1.);
        (x + 2. + (w - 4.) * t, y + h - 4. - (h - 9.) * n)
    });
    d.area_gradient_span(&points, y + h - 2., x, x + w, tint(c, 0.16), tint(c, 0.045));
    glow(d, &points, c);
    let px = x + w * filters::tracked(k, j, frame.note).clamp(0., 1.);
    let py = y + h * (1. - k[FILTER_KEYS[j] + 1]);
    d.line(px, y, px, y + h, tint(c, 0.42), 1.);
    bead(d, px, py, c);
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
pub fn envelope(d: &mut Draw, frame: &Frame, c: Ink) {
    env_graph(d, ENV_PLOT, frame, ATTACK, 2, c, false);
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
            k[start + 2] + (1. - k[start + 2]) * (-5. * (t - a) / (b - a)).exp()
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

pub fn shaper(d: &mut Draw, r: Rect, k: usize, frame: &Frame, c: Ink) {
    let (x, y, w, h) = r;
    grid(d, r, 8);
    let dry = [(x + 4., y + h - 5.), (x + w - 4., y + 5.)];
    d.line(x + w / 2., y + 1., x + w / 2., y + h - 1., LINE, 1.);
    d.line(x + 1., y + h / 2., x + w - 1., y + h / 2., LINE, 1.);
    d.poly(&dry, tint(MUTED, 0.32), 1.);
    let points: [_; 241] = std::array::from_fn(|i| {
        let t = i as f32 / 240.;
        let amp = waves::shape(
            t * 2. - 1.,
            frame.values[k],
            frame.values[k + 1],
            frame.values[curve_y(k)],
        );
        (x + 4. + t * (w - 8.), y + h / 2. - amp * (h / 2. - 5.))
    });
    d.area(&points, y + h / 2., tint(c, 0.09));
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

pub fn range(d: &mut Draw, center: (f32, f32), radius: f32, start: f32, end: f32, c: Ink) {
    let points: [_; 23] = std::array::from_fn(|i| {
        let n = start + (end - start) * i as f32 / 22.;
        let (s, co) = ((1.5 + 3. * n.clamp(0., 1.)) * FRAC_PI_2).sin_cos();
        (center.0 + co * radius, center.1 + s * radius)
    });
    if start != end {
        d.poly(&points, c, 1.8);
    }
    let (x, y) = points[22];
    d.circle(x, y, 2.5, c, true);
    d.circle(x, y, 0.85, PANEL, true);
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
