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
    params::FlatteryParams,
    presets::PRESETS,
    strength::{
        next_node_id, norm_to_q, q_to_norm, BandShape, StrengthNode, AMOUNT_RANGE_PCT,
        DEFAULT_NODE_Q,
    },
    ui::graph::{
        GraphLayout, EDGE_PAD, GRAPH_H, GRAPH_W, GRAPH_X, GRAPH_Y, METER_W, METER_X, SIDE_X,
        WINDOW_H, WINDOW_W,
    },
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
    draw::{dropdown_menu_hit, Draw, KnobLayout, READABLE_LABEL_SIZE},
    load_font_once, start_frame_timer, UiFonts,
    theme::{COLORS, GOLD, LINE, MUTED, PANEL, TEAL, TEXT},
    value_edit::{parse_number_with_units, slider_value_rect, ValueEdit},
    FRAME_INTERVAL,
};
use std::{
    cell::{Cell, RefCell},
    sync::{atomic::Ordering, Arc},
};

pleasant_ui::appearance_store!("Flattery");

const HEADER_HEIGHT: f32 = 70.0;
const PRESET_BUTTON: (f32, f32, f32, f32) = (196.0, 22.0, 176.0, 26.0);
const WINDOW_BUTTONS: (pleasant_ui::layout::Rect, pleasant_ui::layout::Rect) =
    pleasant_ui::layout::window_buttons(WINDOW_W - EDGE_PAD, 22., 72., 26.);
const THEME_BUTTON: pleasant_ui::layout::Rect = WINDOW_BUTTONS.0;
const FULLSCREEN: pleasant_ui::layout::Rect = WINDOW_BUTTONS.1;
const BYPASS_BUTTON: (f32, f32, f32, f32) = (THEME_BUTTON.0 - 82.0, 22.0, 72.0, 26.0);
const DELTA_BUTTON: (f32, f32, f32, f32) = (THEME_BUTTON.0 - 156.0, 22.0, 64.0, 26.0);
const AUTO_GAIN_BUTTON: (f32, f32, f32, f32) = (THEME_BUTTON.0 - 252.0, 22.0, 86.0, 26.0);
const QUALITY_BUTTON: (f32, f32, f32, f32) = (THEME_BUTTON.0 - 346.0, 22.0, 84.0, 26.0);
const KNOB_SIZE: f32 = 104.0;
const SIDE_BTN_H: f32 = 28.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SliderId {
    Amount,
    Drive,
    Color,
    Space,
    Speed,
    Tilt,
    Ceiling,
    Mix,
    NodeFreq,
    NodeAmount,
    NodeQ,
}

const KNOBS: &[SliderId] = &[
    SliderId::Amount,
    SliderId::Drive,
    SliderId::Color,
    SliderId::Space,
    SliderId::Speed,
    SliderId::Tilt,
    SliderId::Ceiling,
    SliderId::Mix,
];

const NODE_SLIDERS: &[SliderId] = &[SliderId::NodeFreq, SliderId::NodeAmount, SliderId::NodeQ];

#[derive(Clone, Copy, PartialEq, Debug)]
enum DragState {
    Value {
        id: SliderId,
        start_x: f32,
        start_y: f32,
        start_norm: f32,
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
    fonts: UiFonts,
    bold_font: Cell<Option<FontId>>,
    display: RefCell<probe::DisplayFrame>,
    drag: Option<DragState>,
    responses: RefCell<graph::CurveCache>,
    selected: Option<u64>,
    last_graph_press: Option<u64>,
    hover: Option<(f32, f32)>,
    edit: Option<ValueEdit<SliderId>>,
    value_press: Option<pleasant_ui::pointer::ValuePress<SliderId>>,
    preset_menu_open: bool,
    active_preset: Option<usize>,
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
