//! Tone panels with independent gain and frequency gestures. Switched sections
//! only expose a horizontal gesture when EQ override is enabled.
mod response;
#[cfg(test)]
mod tests;
use super::*;
use pleasant_ui::{
    graph::{AxisMapping, LogFrequencyAxis, Viewport, LOG_FREQ_TICKS},
    with_alpha,
};
pub(super) use response::Cache;
use std::sync::atomic::Ordering;

const PLOT: Rect = (58., 294., 282., 76.);
const LABELS: Rect = (30., 270., 320., 21.);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Circuit {
    Grand(GrandModel),
    Jordan,
    Peterson,
    Early,
    Stage,
    Passive,
    Stereo,
    Mk8,
    Vibanet,
    Elepian,
    Valente,
    Pianotron,
    Tabs(ClavinetModel),
    Duo,
    Registers,
}
use Circuit::*;

impl Circuit {
    fn selected(p: &OpenWurliUiParams, instrument: Instrument) -> Option<Self> {
        Some(match instrument {
            Instrument::Piano(PianoType::Grand) => Grand(p.grand_model.value()),
            Instrument::Piano(PianoType::Stage) => match p.stage.era.value() {
                Era::Sparkletop => Jordan,
                _ if p.stage.peterson.value() => Peterson,
                Era::EarlyI => Early,
                _ => Stage,
            },
            Instrument::Clavinet(board) => Tabs(board),
            Instrument::Duo => Duo,
            Instrument::Claviset(pianet_n::claviset::Instrument::Claviset200) => Registers,
            Instrument::Vv64 => Passive,
            Instrument::StereoVibe => Stereo,
            Instrument::Mk8 if p.mk8.fx.page() == 0 => Mk8,
            Instrument::Vibanet => Vibanet,
            Instrument::Elepian => Elepian,
            Instrument::Valente => Valente,
            Instrument::Claviset(pianet_n::claviset::Instrument::Pianotron) => Pianotron,
            _ => return None,
        })
    }
    fn labels(self) -> &'static [&'static str] {
        match self {
            Tabs(_) | Duo => &["Soft", "Medium", "Treble", "Brilliant"],
            Registers => &["Register"],
            Grand(_) | Vibanet => &["Bass", "Mid", "Treble"],
            Mk8 => &["Low", "Mid", "High"],
            Jordan | Peterson | Stereo | Passive => &["Bass", "Treble"],
            Valente => &["Brilliance"],
            Stage => &["Bass boost"],
            _ => &["Tone"],
        }
    }
    fn bands(self) -> impl Iterator<Item = Band> {
        (0..self.labels().len()).map(move |index| Band {
            circuit: self,
            index,
        })
    }
    fn switched(self) -> bool {
        matches!(self, Tabs(_) | Duo | Registers)
    }
    fn span(self) -> Option<f32> {
        match self {
            Mk8 | Vibanet => Some(30.),
            Stereo => Some(24.),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Band {
    circuit: Circuit,
    index: usize,
}

struct Binding {
    ptr: ParamPtr,
    value: f32,
    default: f32,
}
impl Binding {
    fn new(p: &impl Param) -> Self {
        Self {
            ptr: p.as_ptr(),
            value: p.unmodulated_normalized_value(),
            default: p.default_normalized_value(),
        }
    }
}

impl Band {
    fn binding(self, p: &OpenWurliUiParams) -> Option<Binding> {
        let i = self.index;
        let value = match self.circuit {
            Grand(_) => [&p.grand.bass, &p.grand.middle, &p.grand.treble][i],
            Jordan => [&p.stage.jordan_bass, &p.stage.treble][i],
            Peterson => [&p.stage.peterson_bass, &p.stage.peterson_treble][i],
            Early | Stage => &p.stage.bass,
            Passive => [&p.vv64.bass, &p.vv64.treble][i],
            Stereo => [&p.stereovibe.bass, &p.stereovibe.treble][i],
            Mk8 => [&p.mk8.low, &p.mk8.mid, &p.mk8.high][i],
            Vibanet => {
                return Some(Binding::new(
                    [&p.vibanet.low, &p.vibanet.mid, &p.vibanet.high][i],
                ))
            }
            Tabs(_) | Duo | Registers => return None,
            Elepian => &p.elepian.tone,
            Valente => &p.valente.brilliance,
            Pianotron => &p.claviset.tone,
        };
        Some(Binding::new(value))
    }
    // MK8 mid has its own native, continuously variable frequency.
    fn tuning(self, p: &OpenWurliUiParams) -> Option<&crate::eq_tuning::Frequency> {
        let t = &p.eq;
        let bands: &[_] = match self.circuit {
            Grand(GrandModel::Cp80) => &t.cp80.bands,
            Grand(GrandModel::Cp70B) => &t.cp70b.bands,
            Jordan => &t.jordan.bands,
            Peterson => &t.peterson.bands,
            Early => &t.early.bands,
            Stage => &t.stage.bands,
            Passive => &t.vv64.bands,
            Stereo => &t.stereo.bands,
            Mk8 => {
                return match self.index {
                    0 => Some(&t.mk8.bands[0]),
                    2 => Some(&t.mk8.bands[1]),
                    _ => None,
                }
            }
            Vibanet => &t.vibanet.bands,
            Elepian => &t.elepian.bands,
            Valente => &t.valente.bands,
            Pianotron => &t.pianotron.bands,
            Tabs(ClavinetModel::D6) => &t.d6.bands,
            Tabs(ClavinetModel::E7) => &t.e7.bands,
            Duo => &t.duo.bands,
            Registers => return Some(&t.claviset.bands[p.claviset.register.value().to_index()]),
        };
        Some(&bands[self.index])
    }
    fn frequency(self, p: &OpenWurliUiParams) -> Option<&FloatParam> {
        match self.tuning(p) {
            Some(f) => p.eq.enabled.value().then_some(&f.hz),
            None => Some(&p.mk8.frequency),
        }
    }
    pub(super) fn help(self, unlocked: bool) -> &'static str {
        match self.circuit {
            Mk8 if self.index == 1 => "Drag up or down for gain and sideways for 100 Hz–2 kHz. Mid Res sets the width. Double-click to reset both axes.",
            Tabs(_) | Duo => "Drag sideways to tune this active tone tab. Its switch still selects the circuit. Double-click to restore its frequency.",
            Registers => "Drag sideways to tune the selected register network. Double-click to restore its frequency.",
            Vibanet if unlocked => "Drag sideways for frequency and vertically for the five original gain positions. Double-click to reset both.",
            _ if unlocked => "Drag sideways for frequency and vertically for level. Double-click to restore both settings.",
            Mk8 => "Drag vertically for gain. EQ Override unlocks frequency. The curve shows the EQ before the envelope sweep.",
            Vibanet => "Drag vertically through the five original EQ positions in 7.5 dB steps. Double-click to reset.",
            Stereo => "Drag vertically to cut or boost the shelf by up to 12 dB. Double-click to reset.",
            _ => "Drag vertically to adjust the original tone control. The curve shows the change from stock settings. Double-click to reset.",
        }
    }
    pub(super) fn reset(self, cx: &mut EventContext, p: &OpenWurliUiParams) {
        if let Some(b) = self.binding(p) {
            param::set_normalized_once(cx, b.ptr, b.default);
        }
        if let Some(f) = self.frequency(p) {
            param::set_normalized_once(cx, f.as_ptr(), f.default_normalized_value());
        }
    }
    fn label_rect(self) -> Rect {
        let w = LABELS.2 / self.circuit.labels().len() as f32;
        (LABELS.0 + w * self.index as f32, LABELS.1, w, LABELS.3)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Graph {
    circuit: Circuit,
    rate: f64,
    gains: [f32; 3],
    unlocked: bool,
    ratios: [f64; 4],
    anchors: [f64; 4],
    tabs: u8,
    register: usize,
    pickup: Pickup,
    split: hohner_duo::Split,
    volume: f64,
    cable: f64,
    brilliance: u8,
    resonance: f64,
}
impl Graph {
    fn new(circuit: Circuit, p: &OpenWurliUiParams) -> Self {
        let mut gains = [0.; 3];
        let unlocked = p.eq.enabled.value();
        let mut ratios = [1.; 4];
        let mut anchors = [0.; 4];
        for b in circuit.bands() {
            if let Some(binding) = b.binding(p) {
                gains[b.index] = binding.value;
            }
            if let Some(tuning) = b.tuning(p) {
                anchors[b.index] = tuning.stock_hz;
                ratios[b.index] = tuning.ratio(unlocked);
            } else {
                anchors[b.index] = p.mk8.frequency.value().into();
            }
        }
        let volume = match circuit {
            Early | Stage => p.stage_panel_volume.value(),
            Jordan => p.stage.jordan_volume.value(),
            Peterson => p.stage.peterson_volume.value(),
            Passive => p.vv64.volume.value(),
            Elepian => p.elepian.volume.value(),
            Valente => p.valente.volume.value(),
            Tabs(_) => p.volume.value(),
            Duo => p.duo.clavinet_volume.value(),
            _ => 1.,
        };
        Self {
            circuit,
            gains,
            unlocked,
            ratios,
            anchors,
            tabs: match circuit {
                Tabs(_) => p.d6.mask(),
                Duo => p.duo.display_state().tones,
                _ => 15,
            },
            register: if circuit == Registers {
                p.claviset.register.value().to_index()
            } else {
                3
            },
            pickup: match circuit {
                Tabs(_) => p.d6.pickup.value(),
                Duo => p.duo.pickup.value(),
                _ => Pickup::Centre,
            },
            split: if circuit == Duo {
                p.duo.display_state().split
            } else {
                hohner_duo::Split::Preset
            },
            volume: volume.into(),
            rate: p.display_rate.load(Ordering::Relaxed).into(),
            cable: if matches!(circuit, Early | Stage) {
                p.stage_cable.value().into()
            } else {
                0.
            },
            brilliance: if circuit == Grand(GrandModel::Cp80) {
                p.grand.brilliance.value().to_index() as u8
            } else {
                1
            },
            resonance: if circuit == Mk8 {
                p.mk8.resonance.value().into()
            } else {
                0.
            },
        }
    }
    fn reference(mut self) -> Self {
        self.brilliance = 1;
        self.ratios = [1.; 4];
        if self.circuit.switched() {
            self.tabs = 15;
            self.register = 3;
            return self;
        }
        for band in self.circuit.bands() {
            self.gains[band.index] = match self.circuit {
                Early | Stage | Passive | Elepian | Valente => 1.,
                _ => 0.5,
            };
        }
        self
    }
    fn axis(self) -> LogFrequencyAxis {
        LogFrequencyAxis {
            minimum_hz: 20.,
            maximum_hz: (self.rate * 0.49).min(20000.),
        }
    }
    fn hz(self, i: usize) -> f64 {
        self.anchors[i] * self.ratios[i]
    }
    fn movable(self, band: Band) -> bool {
        self.unlocked || (self.circuit == Mk8 && band.index == 1)
    }
    fn enabled(self, b: Band) -> bool {
        !self.circuit.switched() || (self.unlocked && self.tabs & (1 << b.index) != 0)
    }
    fn readout(self, band: Band) -> String {
        let i = band.index;
        let label = self.circuit.labels()[i];
        let hz = self.hz(i);
        if self.circuit == Registers {
            return format!("{}   {hz:.0} Hz", claviset::NAMES[self.register]);
        }
        if self.circuit.switched() {
            return if self.enabled(band) {
                let name = ["Soft", "Med", "Treb", "Brill"][i];
                format!("{name} {hz:.0} Hz")
            } else {
                label.to_owned()
            };
        }
        let n = self.gains[i];
        if let Some(span) = self.circuit.span() {
            let gain = (n - 0.5) * span;
            if self.movable(band) {
                format!("{hz:.0} Hz  {gain:+.1} dB")
            } else {
                format!("{label} {gain:+.1} dB")
            }
        } else {
            if self.unlocked {
                format!("{hz:.0} Hz  {:.0}%", 100. * n)
            } else {
                format!("{label} {:.0}%", 100. * n)
            }
        }
    }
}

struct Plot<'a> {
    graph: Graph,
    curve: &'a [f32; response::N],
    limit: f32,
}
impl<'a> Plot<'a> {
    fn new(graph: Graph, cache: &'a mut Cache) -> Self {
        let curve = cache.response(graph);
        let peak = curve.iter().fold(18f32, |m, db| m.max(db.abs()));
        Self {
            graph,
            curve,
            limit: (peak / 6.).ceil() * 6.,
        }
    }
    fn point(&self, t: f32, db: f32) -> (f32, f32) {
        Viewport::from_tuple(PLOT).from_normalized(t, 0.5 + db / (2. * self.limit))
    }
    fn handle(&self, band: Band) -> (f32, f32) {
        let t = self
            .graph
            .axis()
            .value_to_position(self.graph.hz(band.index)) as f32;
        // The node follows the sum of all bands, even where shelves overlap.
        let pos = t * (response::N - 1) as f32;
        let i = (pos as usize).min(response::N - 2);
        let db = self.curve[i] + (pos - i as f32) * (self.curve[i + 1] - self.curve[i]);
        self.point(t, db)
    }
    fn hit(&self, x: f32, y: f32) -> Option<Band> {
        self.graph
            .circuit
            .bands()
            .find(|b| self.graph.enabled(*b) && point_in_rect(x, y, b.label_rect()))
            .or_else(|| {
                self.graph
                    .circuit
                    .bands()
                    .filter(|b| self.graph.enabled(*b))
                    .map(|b| {
                        let (a, c) = self.handle(b);
                        (b, (x - a).hypot(y - c))
                    })
                    .filter(|(_, r)| *r <= 12.)
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|v| v.0)
            })
    }
    fn paint(&self, d: &mut Draw, active: Option<Band>) {
        let (x, y, w, h) = PLOT;
        d.panel(PLOT, BG, LINE);
        let axis = self.graph.axis();
        for (hz, label) in LOG_FREQ_TICKS {
            if hz > axis.maximum_hz {
                break;
            }
            let (px, _) = self.point(axis.value_to_position(hz) as f32, 0.);
            d.line(px, y, px, y + h, LINE, 1.);
            d.text_centered(px, y + h + 16., label, 10., MUTED);
        }
        for db in [-self.limit * 2. / 3., 0., self.limit * 2. / 3.] {
            let (_, py) = self.point(0., db);
            d.line(x, py, x + w, py, if db == 0. { MUTED } else { LINE }, 1.);
            let label = if db == 0. {
                "0 dB".to_owned()
            } else {
                format!("{db:+.0}")
            };
            d.text_right(x - 5., py + 3., &label, 10., MUTED);
        }
        if self.graph.tabs == 0 {
            d.text_centered(
                LABELS.0 + LABELS.2 / 2.,
                LABELS.1 + 14.,
                "ALL TONE TABS OFF",
                11.,
                MUTED,
            );
            return;
        }
        let curve: [_; response::N] =
            std::array::from_fn(|i| self.point(i as f32 / (response::N - 1) as f32, self.curve[i]));
        d.area(&curve, y + h / 2., with_alpha(TEAL, 0.12));
        d.poly(&curve, TEAL, 1.8);
        if self.graph.circuit.switched() && !self.graph.unlocked {
            let title = if self.graph.circuit == Registers {
                claviset::NAMES[self.graph.register]
            } else {
                "Clavinet tone tabs"
            };
            d.text_centered(LABELS.0 + LABELS.2 / 2., LABELS.1 + 14., title, 11., TEXT);
            return;
        }
        for b in self.graph.circuit.bands() {
            let hot = active == Some(b);
            let (px, py) = self.handle(b);
            let (lx, ly, lw, _) = b.label_rect();
            d.with_label_font(|d| {
                d.text_centered(
                    lx + lw * 0.5,
                    ly + 14.,
                    &self.graph.readout(b),
                    11.,
                    if !self.graph.enabled(b) {
                        MUTED
                    } else if hot {
                        GOLD
                    } else {
                        TEXT
                    },
                )
            });
            if !self.graph.enabled(b) {
                continue;
            }
            let color = if hot || self.graph.movable(b) {
                GOLD
            } else {
                TEAL
            };
            if hot {
                d.circle(px, py, 10., with_alpha(color, 0.24), true);
            }
            d.circle(px, py, 5.5, color, true);
            d.circle(px, py, 2.6, BG, true);
        }
    }
}

impl PianoView {
    pub(super) fn eq_hit(&self, x: f32, y: f32) -> Option<Target> {
        if !point_in_rect(x, y, (25., 268., 329., 122.)) {
            return None;
        }
        let circuit = Circuit::selected(&self.params, self.params.instrument())?;
        let graph = Graph::new(circuit, &self.params);
        Plot::new(graph, &mut self.eq_cache.borrow_mut())
            .hit(x, y)
            .map(Target::Eq)
    }
    pub(super) fn paint_eq(&self, d: &mut Draw, page: Instrument, target: Option<Target>) {
        let Some(circuit) = Circuit::selected(&self.params, page) else {
            return;
        };
        let active = if let Some(Target::Eq(b)) = target {
            Some(b)
        } else {
            None
        };
        let graph = Graph::new(circuit, &self.params);
        Plot::new(graph, &mut self.eq_cache.borrow_mut()).paint(d, active);
    }
}

pub(super) struct Gesture {
    pub(super) band: Band,
    start: (f32, f32),
    value: f32,
    hz: f64,
    bounds: Option<(f64, f64)>,
    register: usize,
    axis: LogFrequencyAxis,
    span: f32,
    touched: [Option<ParamPtr>; 2],
}
impl Gesture {
    pub(super) fn new(view: &PianoView, band: Band, start: (f32, f32)) -> Self {
        let graph = Graph::new(band.circuit, &view.params);
        let mut cache = view.eq_cache.borrow_mut();
        let plot = Plot::new(graph, &mut cache);
        let span = band.circuit.span().map_or(1., |db| 2. * plot.limit / db);
        Self {
            band,
            start,
            value: if band.circuit.switched() {
                0.
            } else {
                graph.gains[band.index]
            },
            hz: graph.hz(band.index),
            register: graph.register,
            bounds: band
                .frequency(&view.params)
                .map(|f| (f.preview_plain(0.).into(), f.preview_plain(1.).into())),
            axis: graph.axis(),
            span,
            touched: [None; 2],
        }
    }
    pub(super) fn valid(&self, p: &OpenWurliUiParams) -> bool {
        Circuit::selected(p, p.instrument()) == Some(self.band.circuit)
            && (self.band.circuit != Registers
                || self.register == p.claviset.register.value().to_index())
            && self.bounds.is_some() == self.band.frequency(p).is_some()
            && (!self.band.circuit.switched()
                || Graph::new(self.band.circuit, p).enabled(self.band))
    }
    fn values(&self, x: f32, y: f32) -> (f32, Option<f32>) {
        let mut value = (self.value + (self.start.1 - y) * self.span / PLOT.3).clamp(0., 1.);
        if self.band.circuit == Vibanet {
            value = (value * 4.).round() / 4.;
        }
        if self.band.circuit.switched() {
            value = self.value;
        }
        let hz = self.bounds.map(|(lo, hi)| {
            let t = self.axis.value_to_position(self.hz) + f64::from((x - self.start.0) / PLOT.2);
            self.axis.position_to_value(t).clamp(lo, hi) as f32
        });
        (value, hz)
    }
    pub(super) fn update(&mut self, cx: &mut EventContext, p: &OpenWurliUiParams, x: f32, y: f32) {
        let (value, hz) = self.values(x, y);
        let mut send = |axis: usize, ptr: ParamPtr, changed: bool, n: f32| {
            if self.touched[axis].is_none() {
                if !changed {
                    return;
                }
                param::begin(cx, ptr);
                self.touched[axis] = Some(ptr);
            }
            param::set_normalized(cx, ptr, n);
        };
        if let Some(gain) = self.band.binding(p) {
            send(0, gain.ptr, value != self.value, value);
        }
        if let (Some(hz), Some(freq)) = (hz, self.band.frequency(p)) {
            send(
                1,
                freq.as_ptr(),
                hz != self.hz as f32,
                freq.preview_normalized(hz),
            );
        }
    }
    pub(super) fn end(mut self, cx: &mut EventContext) {
        param::end_all(cx, &mut self.touched);
    }
}
