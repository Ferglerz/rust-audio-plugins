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
        matches!(key, 3 | 8 | 45 | PLAYBACK..=251).then_some(Self { key, r })
    }
    pub fn find(page: Page, engines: [Kind; 3], key: usize) -> Option<Self> {
        let mut found = None;
        knobs_for(page, engines, |i, r, _| {
            if key == i && matches!(i, 3 | 8 | 45 | PLAYBACK..=251) {
                found = Self::new(key, r)
            }
        });
        found
    }
    fn is_osc_pan(self) -> bool {
        POSITIONS.iter().any(|pos| *pos + 3 == self.key)
    }
    fn center(self) -> (f32, f32, f32) {
        (
            self.r.0 + self.r.2 * 0.5,
            if self.is_osc_pan() {
                osc_control_y(self.r)
            } else {
                self.r.1 + 45.
            },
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
        let paired = self.is_osc_pan();
        let n = p.knobs[self.key];
        let live = if f.voices > 0 { f.values[self.key] } else { n };
        if !paired {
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
        }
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
                let outer = if d.is_hovered(self.r) { c } else { MUTED };
                for radius in [0.5, 1.] {
                    let arc: [_; 41] = std::array::from_fn(|i| at(i as f32 / 40., radius));
                    d.poly(&arc, if radius == 1. { outer } else { LINE }, 1.);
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
        if paired {
            paint::osc_caption(d, self.r, label, &value, c);
            paint::osc_knob_dots(d, p, self.key, self.r, cy);
            return;
        }
        d.text_centered(cx, self.r.1 + 82., &value, 11.5, c);
        let dimmed = d.dimmed;
        d.dimmed = false;
        let mut x = cx - w;
        for (s, col) in SOURCE.iter().enumerate() {
            if p.depth[s][self.key].abs() > 1e-5 {
                d.circle(x, cy + 25., 1.45, *col, true);
                x += 3.;
            }
        }
        d.dimmed = dimmed;
    }
}
