//! Direct editing of the same stereo insert used in the reorderable rack.
use super::*;
use crate::effects::{scale, EqResponse, EQ, POWER};
use paint::{AQUA, IRIS, SOURCE};
use pleasant_ui::{
    graph::{AxisMapping, LogFrequencyAxis, Viewport},
    with_alpha as tint, BG, LINE, MUTED, PANEL,
};

const BASS: usize = effect(EQ);
pub(super) const BELL: usize = BASS + 2;
const HIGH: usize = BASS + 4;
const AXIS: LogFrequencyAxis = LogFrequencyAxis {
    minimum_hz: 20.,
    maximum_hz: 20000.,
};
pub(super) fn point(key: usize, k: &[f32; N]) -> (f32, f32) {
    let hz = match key {
        BASS => 140.,
        HIGH => 5700.,
        _ => scale(EQ, 1, k[BASS + 1]) as f64,
    };
    Viewport::from_tuple(EQ_GRAPH).from_normalized(
        AXIS.value_to_position(hz) as f32,
        0.5 + (k[key] - 0.5) * 30. / 36.,
    )
}

#[derive(Clone, Copy)]
pub(super) struct DragPoint {
    key: usize,
    origin: (f32, f32),
    initial: [f32; 2],
    moved: [bool; 2],
}
impl DragPoint {
    pub fn new(ui: &Surface, key: usize, x: f32, y: f32) -> Self {
        let k = ui.sound().knobs;
        Self {
            key,
            origin: (x, y),
            initial: [k[key], k[BASS + 1]],
            moved: [false; 2],
        }
    }
    pub fn update(&mut self, ui: &Surface, cx: &mut EventContext, x: f32, y: f32, fine: bool) {
        let amount = if fine { 0.15 } else { 1. };
        let delta = [
            (self.origin.1 - y) * 36. / (30. * EQ_GRAPH.3),
            (x - self.origin.0) * 1000f32.ln() / (EQ_GRAPH.2 * 200f32.ln()),
        ];
        for (i, k) in [self.key, BASS + 1].into_iter().enumerate() {
            if i == 1 && self.key != BELL {
                break;
            }
            let value = Value::Knob(k);
            if !self.moved[i] {
                if delta[i].abs() < 0.001 {
                    continue;
                }
                self.moved[i] = true;
                value.start(ui, cx);
            }
            value.set(ui, cx, (self.initial[i] + delta[i] * amount).clamp(0., 1.));
        }
    }
    pub fn finish(self, ui: &Surface, cx: &mut EventContext) {
        for (i, k) in [self.key, BASS + 1].into_iter().enumerate() {
            if self.moved[i] {
                Value::Knob(k).end(ui, cx);
            }
        }
    }
}

impl Surface {
    pub(super) fn eq_point(&self, x: f32, y: f32) -> Option<usize> {
        if !point_in_rect(x, y, EQ_GRAPH) {
            return None;
        }
        Self::nearest_handle(x, y, &self.sound().knobs)
    }
    fn nearest_handle(x: f32, y: f32, k: &[f32; N]) -> Option<usize> {
        // Handles can be closer than one hit radius when the bell crosses
        // either shelf. Let the closest handle own the drag.
        [BELL, BASS, HIGH]
            .into_iter()
            .map(|key| {
                let (px, py) = point(key, k);
                (key, (x - px).hypot(y - py))
            })
            .filter(|&(_, distance)| distance < 12.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(key, _)| key)
    }
    pub(super) fn eq_graph(&self, d: &mut Draw, f: &Frame) {
        let enabled = f.values[BASS + POWER] > 0.001;
        let c = if enabled { AQUA } else { MUTED };
        d.panel_fill((16., 104., 858., 466.), PANEL);
        let g = Viewport::from_tuple(EQ_GRAPH);
        let (x, y, w, h) = EQ_GRAPH;
        d.rect(x, y, w, h, BG);
        for db in [-18, -12, -6, 0, 6, 12, 18] {
            let (_, py) = g.from_normalized(0., 0.5 + db as f32 / 36.);
            d.line(x, py, x + w, py, if db == 0 { MUTED } else { LINE }, 1.);
            d.text_right(
                x - 10.,
                py + 4.,
                &if db == 0 {
                    "0 dB".into()
                } else {
                    format!("{db:+}")
                },
                11.,
                MUTED,
            );
        }
        for (hz, label) in [
            (20., "20"),
            (50., "50"),
            (100., "100"),
            (200., "200"),
            (500., "500"),
            (1000., "1k"),
            (2000., "2k"),
            (5000., "5k"),
            (10000., "10k"),
            (20000., "20k"),
        ] {
            let (px, _) = g.from_normalized(AXIS.value_to_position(hz) as f32, 0.);
            d.line(px, y, px, y + h, LINE, 1.);
            d.text_centered(px, y + h + 21., label, 11., MUTED);
        }
        if f.voices > 0 || f.effects.tail {
            let analysis = self.scope.borrow();
            let bins = &analysis.levels;
            let points: [_; 384] = std::array::from_fn(|i| {
                let t = i as f32 / 383.;
                let bin = AXIS.position_to_value(t as f64) as f32 * scope::SIZE as f32 / f.rate;
                let at = |j: usize| bins.get(j).copied().unwrap_or(-100.);
                let j = bin as usize;
                let db = at(j) + (at(j + 1) - at(j)) * bin.fract();
                g.from_normalized(t, (1. + db / 80.).clamp(0., 1.))
            });
            d.area(&points, y + h, tint(IRIS, 0.10));
            d.poly(&points, tint(IRIS, 0.4), 1.);
        }
        let row = &f.values[BASS..];
        let response = EqResponse::new(row, f.rate);
        let curve: [_; 401] = std::array::from_fn(|i| {
            let t = i as f32 / 400.;
            let mag = response.magnitude(
                AXIS.position_to_value(t as f64) as f32,
                row[5] * if enabled { row[POWER] } else { 1. },
            );
            g.from_normalized(t, (0.5 + 20. * mag.max(1e-5).log10() / 36.).clamp(0., 1.))
        });
        d.area(&curve, y + h / 2., tint(c, 0.09));
        d.poly(&curve, c, 2.);
        let manual = self.sound();
        let hover = d
            .hover
            .and_then(|(px, py)| Self::nearest_handle(px, py, &manual.knobs));
        for (i, key) in [BASS, BELL, HIGH].into_iter().enumerate() {
            let ink = self
                .source()
                .map_or([IRIS, AQUA, paint::ROSE][i], |s| SOURCE[s]);
            let (px, py) = point(key, &manual.knobs);
            let (lx, ly) = point(key, &f.values);
            if (px - lx).hypot(py - ly) > 2. {
                d.line(px, py, lx, ly, tint(ink, 0.55), 1.);
                d.circle(lx, ly, 4., ink, true);
            }
            d.circle(px, py, if hover == Some(key) { 10. } else { 8. }, ink, true);
            d.circle(px, py, 3.5, BG, true);
        }
    }
}
