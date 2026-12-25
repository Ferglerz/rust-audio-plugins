//! Inline visual controls. Geometry is shared by painting and pointer input.
//! The normal Value path still owns modulation, undo and automation.
use super::paint::{AQUA, IRIS, SOURCE};
use super::*;
use pleasant_ui::{with_alpha as tint, BG, LINE, MUTED, TEXT};

#[derive(Clone, Copy)]
pub(super) struct Field {
    key: usize,
    r: Rect,
}
impl Field {
    pub fn new(key: usize, r: Rect) -> Option<Self> {
        matches!(
            key,
            3 | 8 | 45 | 51 | 56 | 61 | 169 | 216 | 372 | 397 | PLAYBACK..=251
        )
        .then_some(Self { key, r })
    }
    pub fn find(page: Page, engines: [Kind; 3], key: usize) -> Option<Self> {
        let mut found = None;
        knobs_for(page, engines, |i, r, _| {
            if key == i && r.3 > 36. {
                found = Self::new(key, r)
            }
        });
        found
    }
    fn center(self) -> (f32, f32, f32) {
        (
            self.r.0 + self.r.2 * 0.5,
            self.r.1 + 45.,
            (self.r.2 * 0.5 - 9.).min(55.),
        )
    }
    pub fn value(self, x: f32) -> f32 {
        let (cx, _, w) = self.center();
        let q = ((x - cx) / w).clamp(-1., 1.);
        match self.key {
            PLAYBACK..=251 => {
                if q < 0. {
                    0.
                } else {
                    1.
                }
            }
            51 | 56 | 61 | 169 | 216 | 372 | 397 => (q.abs() / 0.8).min(1.),
            _ => {
                if q.abs() < 0.055 {
                    0.5
                } else {
                    (q + 1.) * 0.5
                }
            }
        }
    }
    pub fn draw(self, d: &mut Draw, label: &str, p: &Patch, f: &Frame, c: Ink, ui: &Surface) {
        let (cx, cy, w) = self.center();
        let n = p.knobs[self.key];
        let live = if f.voices > 0 { f.values[self.key] } else { n };
        d.with_label_font(|d| d.text_centered(cx, self.r.1 + 14., label, 12., TEXT));
        let rect = (cx - w - 3., cy - 21., w * 2. + 6., 43.);
        d.panel(
            rect,
            tint(BG, 0.59),
            if d.is_hovered(self.r) {
                tint(c, 0.68)
            } else {
                LINE
            },
        );
        match self.key {
            PLAYBACK..=251 => {
                for j in 0..2 {
                    let x = cx + (j as f32 - 0.5) * w;
                    let on = (n >= 0.5) == (j == 1);
                    if on {
                        d.panel_fill((x - w * 0.49, cy - 17., w * 0.98, 35.), tint(c, 0.17));
                    }
                    let ink = if on { c } else { MUTED };
                    if j == 0 {
                        d.poly(
                            &[
                                (x - 6., cy - 8.),
                                (x + 6., cy),
                                (x - 6., cy + 8.),
                                (x - 6., cy - 8.),
                            ],
                            ink,
                            1.8,
                        );
                    } else {
                        let ring: [_; 28] = std::array::from_fn(|i| {
                            let t = 0.18 + i as f32 * 0.2;
                            (x + 9. * t.cos(), cy + 9. * t.sin())
                        });
                        d.poly(&ring, ink, 1.7);
                        let (a, b) = ring[27];
                        d.poly(&[(a - 5., b - 1.), (a, b), (a, b - 5.)], ink, 1.7);
                    }
                }
            }
            51 | 56 | 61 | 169 | 216 | 372 | 397 => {
                let radius = 11.;
                for (dir, col, name) in [(-1., AQUA, "L"), (1., IRIS, "R")] {
                    let x = cx + dir * w * 0.8 * n;
                    d.circle(x, cy, radius, tint(col, 0.14), true);
                    d.circle(x, cy, radius, tint(col, 0.85), false);
                    d.text_centered(cx + dir * (w * 0.8 * n).max(5.), cy + 3.6, name, 10., col);
                    if (n - live).abs() > 0.004 {
                        d.circle(cx + dir * w * 0.8 * live, cy - 14., 2., TEXT, true);
                    }
                }
            }
            _ => {
                // The projection and the mouse mapping share a linear X axis.
                let at = |t: f32, scale: f32| {
                    let a = t.clamp(0., 1.) * 2. - 1.;
                    (
                        cx + a * w * scale,
                        cy + 12. - scale * 27. * (1. - 0.9 * a * a).sqrt(),
                    )
                };
                for radius in [0.5, 1.] {
                    let arc: [_; 41] = std::array::from_fn(|i| at(i as f32 / 40., radius));
                    d.poly(&arc, if radius == 1. { MUTED } else { LINE }, 1.);
                }
                d.line(cx, cy - 16., cx, cy + 12., LINE, 1.);
                for (j, side) in ["L", "R"].into_iter().enumerate() {
                    d.text_centered(
                        cx + (2. * j as f32 - 1.) * (w - 6.),
                        cy + 16.,
                        side,
                        9.,
                        MUTED,
                    );
                }
                if let Some(j) = POSITIONS.iter().position(|pos| *pos + 3 == self.key) {
                    let count = ui.effective_voices(j, &f.values);
                    if count > 1 {
                        for lane in 0..count {
                            let shift =
                                (lane as f32 / (count - 1) as f32 - 0.5) * f.values[stack(j) + 2];
                            let (x, y) = at(live + shift, 0.84);
                            d.line(cx, cy + 12., x, y, tint(c, 0.38), 1.);
                            d.circle(x, y, 1.7, c, true);
                        }
                    }
                }
                let (x, y) = at(n, 1.);
                d.line(cx, cy + 12., x, y, c, 1.8);
                d.soft_circle(x, y, 10., tint(c, 0.55));
                d.circle(x, y, 3.8, c, true);
                if (n - live).abs() > 0.004 {
                    let (x, y) = at(live, 1.);
                    d.circle(x, y, 2.6, TEXT, true);
                }
            }
        }
        let value = readout(self.key, n);
        d.text_centered(cx, self.r.1 + 82., &value, 11.5, c);
        let mut x = cx - w;
        for (s, col) in SOURCE.iter().enumerate() {
            if p.depth[s][self.key].abs() > 1e-5 {
                d.circle(x, cy + 25., 1.45, *col, true);
                x += 3.;
            }
        }
    }
}

// Pitch and Fine share a display, with one parameter per half. The normal
// vertical drag, wheel and reset gestures stay on their original targets.
fn tuning_label(value: &str, width: f32) -> &str {
    if width < 66. {
        value.split_whitespace().next().unwrap_or(value)
    } else {
        value
    }
}

pub(super) fn tuning(d: &mut Draw, key: usize, r: Rect, label: &str, p: &Patch, f: &Frame, c: Ink) {
    let (x, y, w, _) = r;
    let coarse = matches!(key, 1 | 6 | 43);
    let mid = x + w * 0.5;
    if coarse {
        d.panel((x + 4., y + 23., w * 2. - 8., 44.), tint(BG, 0.60), LINE);
        d.line(x + w, y + 31., x + w, y + 59., LINE, 1.);
    }
    let hover = d.is_hovered(r);
    if hover {
        d.panel_fill((x + 5., y + 24., w - 10., 42.), tint(c, 0.11));
        for dir in [-1., 1.] {
            let v = y + 45. + dir * 13.;
            d.poly(
                &[(mid - 4., v), (mid, v + dir * 2.5), (mid + 4., v)],
                c,
                1.4,
            );
        }
    }
    let n = p.knobs[key];
    d.with_label_font(|d| d.text_centered(mid, y + 14., label, 12., TEXT));
    let value = readout(key, n);
    d.text_centered(
        mid,
        y + 50.,
        tuning_label(&value, w),
        if w < 66. { 11.5 } else { 13. },
        c,
    );
    let routes = SOURCE
        .iter()
        .enumerate()
        .filter(|&(s, _)| p.depth[s][key].abs() > 1e-5);
    let count = routes.clone().count();
    let step = ((w - 12.) / count.max(1) as f32).min(3.5);
    for (j, (_, &ink)) in routes.enumerate() {
        d.circle(
            x + 6. + j as f32 * step,
            y + 74.,
            (step * 0.5).min(1.7),
            ink,
            true,
        );
    }
    if f.voices > 0 && (n - f.values[key]).abs() > 0.001 {
        d.text_centered(
            mid,
            y + 86.,
            tuning_label(&readout(key, f.values[key]), w),
            10.5,
            MUTED,
        );
    }
}
