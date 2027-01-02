//! Interactive 3-band EQ graph shared by Flow bus EQs (Pre-FX / Post-FX)
//! and Delay / Reverb Pre-filter EQ detail views.
use super::*;
use crate::effects::{eq_scale, EqResponse, POWER};
use paint::{AQUA, IRIS, SOURCE};
use pleasant_ui::{
    graph::{AxisMapping, LogFrequencyAxis, Viewport},
    with_alpha as tint, BG, LINE, MUTED, PANEL,
};

const AXIS: LogFrequencyAxis = LogFrequencyAxis {
    minimum_hz: 20.,
    maximum_hz: 20000.,
};

pub(super) fn bell(slot: EqBus) -> usize {
    eq_base(slot) + 2
}

pub(super) fn graph_rect(slot: EqBus) -> Rect {
    match slot {
        EqBus::PreFx => flow_eq_graph(0),
        EqBus::PostFx => flow_eq_graph(1),
        EqBus::DelayPre | EqBus::ReverbPre => EQ_GRAPH,
    }
}

pub(super) fn point(slot: EqBus, key: usize, k: &[f32; N], graph: Rect) -> (f32, f32) {
    let base = eq_base(slot);
    let hz = if key == base {
        140.
    } else if key == base + 4 {
        5700.
    } else {
        eq_scale(1, k[base + 1]) as f64
    };
    Viewport::from_tuple(graph).from_normalized(
        AXIS.value_to_position(hz) as f32,
        0.5 + (k[key] - 0.5) * 30. / 36.,
    )
}

#[derive(Clone, Copy)]
pub(super) struct DragPoint {
    slot: EqBus,
    key: usize,
    graph: Rect,
    origin: (f32, f32),
    initial: [f32; 2],
    moved: [bool; 2],
}
impl DragPoint {
    pub fn new(ui: &Surface, slot: EqBus, key: usize, graph: Rect, x: f32, y: f32) -> Self {
        let k = ui.sound().knobs;
        let base = eq_base(slot);
        Self {
            slot,
            key,
            graph,
            origin: (x, y),
            initial: [k[key], k[base + 1]],
            moved: [false; 2],
        }
    }
    pub fn update(&mut self, ui: &Surface, cx: &mut EventContext, x: f32, y: f32, fine: bool) {
        let amount = if fine { 0.15 } else { 1. };
        let base = eq_base(self.slot);
        let delta = [
            (self.origin.1 - y) * 36. / (30. * self.graph.3),
            (x - self.origin.0) * 1000f32.ln() / (self.graph.2 * 200f32.ln()),
        ];
        for (i, k) in [self.key, base + 1].into_iter().enumerate() {
            if i == 1 && self.key != bell(self.slot) {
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
        let base = eq_base(self.slot);
        for (i, k) in [self.key, base + 1].into_iter().enumerate() {
            if self.moved[i] {
                Value::Knob(k).end(ui, cx);
            }
        }
    }
}

impl Surface {
    pub(super) fn eq_point_in(&self, slot: EqBus, graph: Rect, x: f32, y: f32) -> Option<usize> {
        if !point_in_rect(x, y, graph) {
            return None;
        }
        Self::nearest_handle(slot, graph, x, y, &self.sound().knobs)
    }
    fn nearest_handle(
        slot: EqBus,
        graph: Rect,
        x: f32,
        y: f32,
        k: &[f32; N],
    ) -> Option<usize> {
        let base = eq_base(slot);
        // Handles can be closer than one hit radius when the bell crosses
        // either shelf. Let the closest handle own the drag.
        [base + 2, base, base + 4]
            .into_iter()
            .map(|key| {
                let (px, py) = point(slot, key, k, graph);
                (key, (x - px).hypot(y - py))
            })
            .filter(|&(_, distance)| distance < 12.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(key, _)| key)
    }
    #[expect(clippy::too_many_arguments)]
    pub(super) fn draw_eq_graph(
        &self,
        d: &mut Draw,
        f: &Frame,
        slot: EqBus,
        panel: Option<Rect>,
        graph: Rect,
        accent: Ink,
        compact: bool,
    ) {
        let base = eq_base(slot);
        let enabled = f.values[base + POWER] > 0.001;
        let c = if enabled { accent } else { MUTED };
        if let Some(panel) = panel {
            d.panel_fill(panel, PANEL);
        }
        let g = Viewport::from_tuple(graph);
        let (x, y, w, h) = graph;
        d.rect(x, y, w, h, BG);
        let db_lines: &[i32] = if compact {
            &[-12, 0, 12]
        } else {
            &[-18, -12, -6, 0, 6, 12, 18]
        };
        for &db in db_lines {
            let (_, py) = g.from_normalized(0., 0.5 + db as f32 / 36.);
            d.line(x, py, x + w, py, if db == 0 { MUTED } else { LINE }, 1.);
            if compact {
                d.text_right(
                    x - 5.,
                    py + 3.5,
                    &if db == 0 { "0".into() } else { format!("{db:+}") },
                    9.5,
                    MUTED,
                );
            } else {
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
        }
        let hz_lines: &[(f64, &str)] = if compact {
            &[
                (50., "50"),
                (200., "200"),
                (1000., "1k"),
                (5000., "5k"),
                (16000., "16k"),
            ]
        } else {
            &[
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
            ]
        };
        for &(hz, label) in hz_lines {
            let (px, _) = g.from_normalized(AXIS.value_to_position(hz) as f32, 0.);
            d.line(px, y, px, y + h, LINE, 1.);
            if compact {
                d.text_centered(px, y + h + 11., label, 9.5, MUTED);
            } else {
                d.text_centered(px, y + h + 21., label, 11., MUTED);
            }
        }
        if !compact && (f.voices > 0 || f.effects.tail) {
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
        let row = &f.values[base..];
        let response = EqResponse::new(row, f.rate);
        let curve: [_; 257] = std::array::from_fn(|i| {
            let t = i as f32 / 256.;
            let mag = response.magnitude(
                AXIS.position_to_value(t as f64) as f32,
                row[5] * if enabled { row[POWER] } else { 1. },
            );
            g.from_normalized(t, (0.5 + 20. * mag.max(1e-5).log10() / 36.).clamp(0., 1.))
        });
        d.area(&curve, y + h / 2., tint(c, 0.10));
        d.poly(&curve, c, if compact { 1.75 } else { 2. });
        let manual = self.sound();
        let hover = d
            .hover
            .and_then(|(px, py)| Self::nearest_handle(slot, graph, px, py, &manual.knobs));
        let (r_base, r_hover, r_inner) = if compact {
            (6.2, 8.0, 2.7)
        } else {
            (8.0, 10.0, 3.5)
        };
        for (i, key) in [base, base + 2, base + 4].into_iter().enumerate() {
            let ink = self
                .source()
                .map_or([IRIS, AQUA, paint::ROSE][i], |s| SOURCE[s]);
            let (px, py) = point(slot, key, &manual.knobs, graph);
            let (lx, ly) = point(slot, key, &f.values, graph);
            if (px - lx).hypot(py - ly) > 2. {
                d.line(px, py, lx, ly, tint(ink, 0.55), 1.);
                d.circle(lx, ly, if compact { 3. } else { 4. }, ink, true);
            }
            d.circle(
                px,
                py,
                if hover == Some(key) { r_hover } else { r_base },
                ink,
                true,
            );
            d.circle(px, py, r_inner, BG, true);
        }
    }
}
