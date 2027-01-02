//! Shapers, oscillator and filter pads share the same gesture and split into two
//! independent destinations when dragging a source or editing depths.
use super::*;
use paint::{color, AQUA, IRIS, ROSE, SOURCE};
use pleasant_ui::{with_alpha as tint, BG, LINE, MUTED, TEXT};

#[derive(Clone, Copy)]
pub(super) struct Pad {
    rect: Rect,
    pub keys: [usize; 2],
    filter: Option<usize>,
}

impl Pad {
    pub fn triangle(key: usize, rect: Rect) -> Option<Self> {
        matches!(key, 22 | 24 | 26 | 48).then(|| Self {
            rect,
            keys: [key, curve_y(key - 1)],
            filter: None,
        })
    }
    pub fn response(j: usize) -> Self {
        Self {
            rect: filter_response_pad(j),
            keys: [FILTER_KEYS[j] + 2, FILTER_MODE_Y[j]],
            filter: None,
        }
    }
    fn is_response(self) -> bool {
        FILTER_KEYS.iter().any(|&cut| self.keys[0] == cut + 2)
    }
    pub fn blend() -> Self {
        Self {
            rect: FILTER_BLEND,
            keys: [BLEND_X, BLEND_Y],
            filter: None,
        }
    }
    fn is_blend(self) -> bool {
        self.keys[0] == BLEND_X
    }
    fn core(j: usize, expanded: usize) -> Self {
        Self {
            rect: core_pad(j, expanded),
            keys: core_axes(j),
            filter: Some(j),
        }
    }
    pub fn wave(j: usize) -> Self {
        Self {
            rect: WAVE_PAD,
            keys: [WAVE_X[j], WAVE_Y[j]],
            filter: None,
        }
    }
    fn is_xy(self) -> bool {
        self.filter.is_some() || WAVE_X.contains(&self.keys[0])
    }
    pub fn find(page: Page, engines: [Kind; 3], view: ViewState, key: usize) -> Option<Self> {
        if matches!(page, Page::Filters) {
            if key == BLEND_X {
                return Some(Self::blend());
            }
            if let Some(j) = FILTER_KEYS.iter().position(|&cut| key == cut + 2) {
                return Some(Self::response(j));
            }
            if let Some(j) = (0..FILTERS).find(|&j| core_axes(j)[0] == key) {
                return Some(Self::core(j, view.expanded_filter));
            }
        }
        if let Page::Oscillators(j) = page {
            if engines[j] == Kind::Basic && key == WAVE_X[j] {
                return Some(Self::wave(j));
            }
        }
        let mut pad = Self::triangle(key, (0., 0., 0., 0.))?;
        let mut locate = |i, r, _| {
            if key == i {
                pad.rect = r
            }
        };
        knobs_for_view(page, engines, view, &mut locate);
        (pad.rect.2 > 0.).then_some(pad)
    }
    pub fn axis(self, y: f32) -> usize {
        self.keys[usize::from(y >= self.rect.1 + 0.5 * self.rect.3)]
    }
    pub(super) fn plot(self) -> Rect {
        let (x, y, w, h) = self.rect;
        if self.is_xy() {
            return (x + 7., y + 7., w - 14., h - 14.);
        }
        let (bx, by, bw, bh) = if h <= 60. {
            (x + 43., y + 8., w - 86., h - 14.)
        } else {
            (x + 17., y + 18., w - 34., h - 37.)
        };
        pleasant_ui::triangle_pad::fit_equilateral((bx, by, bw, bh))
    }
    fn point(self, k: &[f32; N]) -> (f32, f32) {
        let [a, b] = self.keys.map(|i| k[i]);
        let (x, y, w, h) = self.plot();
        if self.is_blend() {
            return pleasant_ui::triangle_pad::blend_to_point(self.plot(), a, b);
        }
        let t = if self.is_xy() {
            b
        } else {
            1. - crate::waves::shape_weights(a, b)[1]
        };
        (x + w * a, y + t * h)
    }
    pub fn coordinates(self, px: f32, py: f32) -> [f32; 2] {
        let (x, y, w, h) = self.plot();
        let a = ((px - x) / w).clamp(0., 1.);
        let b = ((py - y) / h).clamp(0., 1.);
        if self.is_xy() {
            return [a, b];
        }
        if self.is_blend() {
            // X runs across the triangle at the current height. Keep the
            // hidden X axis neutral when the two lower vertices coincide.
            return pleasant_ui::triangle_pad::point_to_blend(self.plot(), px, py);
        }
        if py <= y && (px - x - 0.5 * w).abs() < 18. {
            return [0.5, 0.];
        }
        let peak = 2. * a.min(1. - a);
        if peak < 0.0001 {
            return [a, 1.];
        }
        [a, (1. - (1. - b) / peak).clamp(0., 1.)]
    }
    pub fn begin(self, ui: &Surface, cx: &mut EventContext) {
        for key in self.keys {
            Value::Knob(key).start(ui, cx);
        }
    }
    pub fn drag(self, ui: &Surface, cx: &mut EventContext, x: f32, y: f32) {
        for (key, n) in self.keys.into_iter().zip(self.coordinates(x, y)) {
            Value::Knob(key).set(ui, cx, n);
        }
    }
    pub fn end(self, ui: &Surface, cx: &mut EventContext) {
        for key in self.keys {
            Value::Knob(key).end(ui, cx);
        }
    }
}

impl Surface {
    pub(super) fn draw_pad(&self, d: &mut Draw, p: &Patch, f: &Frame, pad: Pad) {
        let (l, t, width, height) = pad.rect;
        if let Some(s) = self.source() {
            let h = height * 0.5;
            for (i, key) in pad.keys.into_iter().enumerate() {
                let r = (l + 2., t + h * i as f32 + 1., width - 4., h - 2.);
                let v = p.depth[s][key];
                let c = SOURCE[s];
                d.panel_fill(r, tint(c, if d.is_hovered(r) { 0.22 } else { 0.08 }));
                d.text(r.0 + 7., r.1 + h * 0.5 + 3., ["X", "Y"][i], 12., c);
                d.text_right(
                    l + width - 9.,
                    r.1 + h * 0.5 + 3.,
                    &format!("{:+.1}%", v * 100.),
                    11.,
                    c,
                );
                if h > 26. {
                    d.line(
                        l + width / 2.,
                        r.1 + h - 6.,
                        l + width / 2. + v * (width / 2. - 7.),
                        r.1 + h - 6.,
                        c,
                        2.,
                    );
                }
            }
            return;
        }
        let (x, y, w, h) = pad.plot();
        let manual = if f.moving && self.controls.solo().is_none() {
            pad.point(&self.sound().knobs)
        } else {
            pad.point(&p.knobs)
        };
        let live = pad.point(&f.values);
        let ink = if let Some(j) = pad.filter {
            color(FILTER_KEYS[j])
        } else if pad.is_response() {
            color(pad.keys[0] - 2)
        } else if WAVE_X.contains(&pad.keys[0]) {
            color(pad.keys[0])
        } else {
            color(if pad.is_blend() {
                BLEND_X
            } else {
                pad.keys[0] - 1
            })
        };
        if pad.is_xy() {
            if pad.filter.is_none() {
                d.panel(pad.rect, tint(BG, 0.78), LINE);
                for n in 1..4 {
                    let ratio = n as f32 / 4.;
                    d.line(x + w * ratio, y, x + w * ratio, y + h, LINE, 1.);
                    d.line(x, y + h * ratio, x + w, y + h * ratio, LINE, 1.);
                }
            }
            d.line(live.0, y, live.0, y + h, tint(ink, 0.47), 1.);
            d.line(x, live.1, x + w, live.1, tint(ink, 0.47), 1.);
            for (n, v) in core_weights((live.0 - x) / w, (live.1 - y) / h)
                .into_iter()
                .enumerate()
            {
                d.circle(
                    x + (n % 2) as f32 * w,
                    y + (n / 2) as f32 * h,
                    2. + v * 2.,
                    ink,
                    true,
                );
            }
        } else {
            let tri = [(x, y + h), (x + w / 2., y), (x + w, y + h)];
            let (colors, names, weights) = if pad.is_blend() {
                let [a, b, c] = crate::filters::Chain::new(&f.values).output_gains();
                (
                    [0, 2, 1].map(|j| color(FILTER_KEYS[j])),
                    ["F1", "F3", "F2"],
                    [a, c, b],
                )
            } else if pad.is_response() {
                (
                    [ink, AQUA, ROSE],
                    ["LP", "BP", "HP"],
                    crate::waves::shape_weights(f.values[pad.keys[0]], f.values[pad.keys[1]]),
                )
            } else {
                (
                    [AQUA, IRIS, ROSE],
                    ["Soft", "Clip", "Fold"],
                    crate::waves::shape_weights(f.values[pad.keys[0]], f.values[pad.keys[1]]),
                )
            };
            for (i, &(cx, cy)) in tri.iter().enumerate() {
                let (u, v) = tri[(i + 1) % 3];
                d.fill_poly(&[(cx, cy), (u, v), live], tint(colors[i], 0.105));
                d.line(cx, cy, u, v, tint(ink, 0.62), 1.25);
                d.line(cx, cy, live.0, live.1, tint(colors[i], 0.58), 1.);
                d.circle(cx, cy, 2.5 + 1.5 * weights[i], colors[i], true);
                let (tx, ty) = if height <= 60. {
                    [
                        (l + 19., t + height * 0.5 + 4.),
                        (l + width / 2. + 23., t + 13.),
                        (l + width - 19., t + height * 0.5 + 4.),
                    ][i]
                } else {
                    (cx, if i == 1 { cy - 8. } else { cy + 16. })
                };
                d.with_label_font(|d| d.text_centered(tx, ty, names[i], 11.5, colors[i]));
            }
        }
        if (manual.0 - live.0).hypot(manual.1 - live.1) > 2. {
            d.line(manual.0, manual.1, live.0, live.1, ink, 1.3);
            d.circle(live.0, live.1, 4., ink, true);
        }
        d.circle(
            manual.0,
            manual.1,
            if d.is_hovered(pad.rect) { 7. } else { 5.5 },
            TEXT,
            true,
        );
        d.circle(manual.0, manual.1, 3.2, ink, true);
    }
    pub(super) fn draw_core_pads(&self, d: &mut Draw, f: &Frame) {
        let patch = if self.source().is_some() {
            self.display_patch(f)
        } else {
            self.sound()
        };
        let j = self.expanded_filter;
        let pad = Pad::core(j, j);
        let c = color(FILTER_KEYS[j]);
        self.knob_state(pad.keys[0]).draw(d, |d| {
            self.draw_pad(d, &patch, f, pad);
            let [a, b] = pad.keys;
            let weights = core_weights(f.values[a], f.values[b]);
            for (n, k) in core_corners(j).into_iter().enumerate() {
                let (x, y, w, h) = core_rect(j, n, j);
                let r = (x, y, w, h - 12.);
                let value = readout(k, patch.knobs[k]);
                if let Some(s) = self.source() {
                    paint::button(
                        d,
                        r,
                        &format!("{value} {:+.0}", 100. * patch.depth[s][k]),
                        SOURCE[s],
                        true,
                    );
                } else {
                    choices::select(d, r, &value, c, weights[n] > 0.001);
                }
                let y = y + h - 1.;
                let live = readout(k, f.values[k]);
                let label = if value == live || weights[n] < 0.005 {
                    format!("{:.0}%", 100. * weights[n])
                } else {
                    format!("{live}  {:.0}%", 100. * weights[n])
                };
                d.text_centered(
                    x + w / 2.,
                    y,
                    &label,
                    10.5,
                    if weights[n] > 0.001 { c } else { MUTED },
                );
            }
        });
    }
    pub(super) fn discrete(
        &self,
        d: &mut Draw,
        r: Rect,
        key: usize,
        label: &str,
        p: &Patch,
        f: &Frame,
    ) -> bool {
        if key == 200 && self.free_orbit() {
            return false;
        }
        let Some(names) = crate::studio::choices(key) else {
            return false;
        };
        let c = color(key);
        let manual = crate::studio::pick(p.knobs[key], names.len());
        let live = crate::studio::pick(f.values[key], names.len());
        let (x, y, w, _) = r;
        d.with_label_font(|d| d.text_centered(x + w / 2., y + 14., label, 12., TEXT));
        if key == 172 {
            // Keep long shape names and the modulated readout inside the feedback row.
            choices::select(d, (x, y + 21., w, 26.), names[manual], c, live != manual);
        } else {
            choices::select(d, choice_button(r), names[manual], c, live != manual);
        }
        if live != manual {
            d.text_centered(x + w / 2., y + if key == 172 { r.3 - 4. } else { 82. }, names[live], 11., c);
        }
        true
    }
}
