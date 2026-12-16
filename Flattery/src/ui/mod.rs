mod adapter;
mod controls;
mod edit;
mod events;
pub mod graph;
mod nodes;
#[cfg(all(test, target_os = "macos"))]
mod preview;
mod probe;
mod render;

use crate::{
    dsp::Shared,
    params::{FlatteryParams, ProcessDomain},
    strength::{
        next_node_id, norm_to_q, q_to_norm, BandShape, StrengthNode, CONTRAST_RANGE_DB,
        DEFAULT_NODE_Q,
    },
    ui::graph::{GraphLayout, EDGE_PAD, GRAPH_W, GRAPH_X, GRAPH_Y, SIDE_X, WINDOW_H, WINDOW_W},
};
use nih_plug::prelude::*;
use nih_plug_vizia::widgets::util::ModifiersExt;
use nih_plug_vizia::{
    create_vizia_editor,
    vizia::{
        prelude::*,
        vg::{Color, FontId},
    },
    ViziaTheming,
};
use pleasant_ui::graph::AxisMapping;
use pleasant_ui::{
    draw::{Draw, KnobLayout, READABLE_LABEL_SIZE},
    load_font_once, start_frame_timer,
    theme::{COLORS, GOLD, LINE, MUTED, PANEL, TEAL, TEXT},
    value_edit::{parse_number_with_units, slider_value_rect, ValueEdit},
    FONT_JETBRAINS_MONO, FRAME_INTERVAL,
};
use std::{
    cell::{Cell, RefCell},
    sync::{atomic::Ordering, Arc},
};

pleasant_ui::appearance_store!("Flattery");

const HEADER_HEIGHT: f32 = 70.0;
const THEME_BUTTON: (f32, f32, f32, f32) = (WINDOW_W - EDGE_PAD - 72.0, 22.0, 72.0, 26.0);
const BYPASS_BUTTON: (f32, f32, f32, f32) = (WINDOW_W - EDGE_PAD - 154.0, 22.0, 72.0, 26.0);
const KNOB_SIZE: f32 = 100.0;
const SIDE_BTN_H: f32 = 28.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SliderId {
    Overall,
    MaxChange,
    OutputGain,
    StereoLink,
    Attack,
    Release,
    InputRms,
    NodeFreq,
    NodeGain,
    NodeQ,
    NodeRadius,
}

const KNOBS: &[SliderId] = &[
    SliderId::Overall,
    SliderId::MaxChange,
    SliderId::Attack,
    SliderId::Release,
    SliderId::InputRms,
    SliderId::StereoLink,
    SliderId::OutputGain,
];

const NODE_SLIDERS: &[SliderId] = &[
    SliderId::NodeFreq,
    SliderId::NodeGain,
    SliderId::NodeQ,
    SliderId::NodeRadius,
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum DragState {
    Value {
        id: SliderId,
        start_x: f32,
        start_y: f32,
        start_norm: f32,
    },
    OpMin {
        start_y: f32,
        start_val: f32,
    },
    OpMax {
        start_y: f32,
        start_val: f32,
    },
    Create {
        x: f32,
        y: f32,
    },
    StrengthNode {
        id: u64,
        last_y: f32,
    },
    Slider {
        id: SliderId,
    },
    Knob {
        id: SliderId,
        start_y: f32,
        start_norm: f32,
    },
}

pub struct FlatteryView {
    watch: pleasant_ui::param::ParameterWatch,
    drawn: Cell<u64>,
    params: Arc<FlatteryParams>,
    shared: Arc<Shared>,
    layout: GraphLayout,
    font: Cell<Option<FontId>>,
    label_font: Cell<Option<FontId>>,
    bold_font: Cell<Option<FontId>>,
    display: RefCell<probe::DisplayFrame>,
    drag: Option<DragState>,
    stripes: RefCell<graph::BinStripes>,
    responses: RefCell<graph::CurveCache>,
    selected: Option<u64>,
    last_graph_press: Option<u64>,
    hover: Option<(f32, f32)>,
    edit: Option<ValueEdit<SliderId>>,
    value_press: Option<pleasant_ui::pointer::ValuePress<SliderId>>,
}

pub fn quantize_time_ms(val: f32) -> f32 {
    if val <= 10.0 {
        (val * 10.0).round() / 10.0
    } else if val <= 25.0 {
        val.round()
    } else if val <= 50.0 {
        (val / 5.0).round() * 5.0
    } else if val <= 100.0 {
        (val / 10.0).round() * 10.0
    } else if val <= 200.0 {
        (val / 25.0).round() * 25.0
    } else if val <= 500.0 {
        (val / 50.0).round() * 50.0
    } else {
        (val / 100.0).round() * 100.0
    }
}

impl View for FlatteryView {
    fn element(&self) -> Option<&'static str> {
        Some("flattery-view")
    }

    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        let was_editing = self.edit.is_some();
        self.handle_event(cx, event);
        pleasant_ui::value_edit::sync_text_input(cx, was_editing, self.edit.is_some());
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        self.render(cx, canvas);
    }
}

pub fn create(params: Arc<FlatteryParams>, shared: Arc<Shared>) -> Option<Box<dyn Editor>> {
    adapter::create(params, shared)
}
