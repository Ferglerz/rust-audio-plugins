mod graph;
#[cfg(all(test, target_os = "macos"))]
mod preview;

use crate::{
    engine::{Frame, History, ROWS},
    params::AfterimageParams,
};
use nih_plug::prelude::*;
use nih_plug_vizia::{
    create_vizia_editor,
    vizia::prelude::*,
    widgets::util::ModifiersExt,
    ViziaTheming,
};
use pleasant_ui::{
    draw::{EditorViewport, KnobLayout},
    param, point_in_rect, start_frame_timer,
    theme::rgb,
    with_alpha, Draw, UiFonts, GOLD, LINE, MUTED, PANEL,
};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    sync::Arc,
};

pub const SIZE: (f32, f32) = (824., 584.);
type Rect = (f32, f32, f32, f32);
const THEME: Rect = (SIZE.0 - 20. - 72., 22., 72., 26.);
const COLORS: [nih_plug_vizia::vizia::vg::Color; 6] = [
    rgb(156, 184, 242),
    rgb(230, 164, 178),
    rgb(168, 204, 140),
    rgb(246, 202, 164),
    rgb(185, 161, 232),
    rgb(131, 211, 196),
];
const HELP: [&str; 6] = [
    "Decay sets the tail length. Low frequencies fade faster than highs.",
    "Clear turns down a pitch that rings too long, so chords replace the drone. It returns after falling quiet.",
    "Pink ticks show incoming pitches, even at 0%. Green traces show Bloom sounding in this reverb.",
    "Melody repeats 300 Hz to 2 kHz. A lit streak in the plot holds the note and can copy it.",
    "Motion widens the stereo bounce and varies individual notes on later replies.",
    "Mix blends the immediate input with the reverb. Use 100% on a send.",
];
fn control(i: usize) -> Rect {
    let span = (SIZE.0 - 40.) / HELP.len() as f32;
    (20. + i as f32 * span, 431., span - 8., 110.)
}

pleasant_ui::appearance_store!("Afterimage");

struct AfterimageView {
    params: Arc<AfterimageParams>,
    shared: Arc<History>,
    history: RefCell<VecDeque<Frame>>,
    wash: RefCell<graph::Wash>,
    fonts: UiFonts,
    hover: Option<(f32, f32)>,
    drag: Option<(usize, f32, f32)>,
}
impl AfterimageView {
    fn new(params: Arc<AfterimageParams>, shared: Arc<History>) -> Self {
        Self {
            params,
            shared,
            wash: Default::default(),
            history: RefCell::new(VecDeque::with_capacity(ROWS)),
            fonts: UiFonts::default(),
            hover: None,
            drag: None,
        }
    }
    fn gather(&self) -> bool {
        let mut changed = false;
        let mut rows = self.history.borrow_mut();
        for _ in 0..ROWS {
            let Some(frame) = self.shared.pop() else {
                break;
            };
            if rows
                .back()
                .is_some_and(|last| frame.number != last.number + 1)
            {
                rows.clear();
            }
            if rows.len() == ROWS {
                rows.pop_front();
            }
            rows.push_back(frame);
            changed = true;
        }
        changed
    }
    fn paint(&self, canvas: &mut Canvas, bounds: Rect, light: bool, theme_label: &str) {
        let changed = self.gather();
        let (font, label) = self.fonts.load(canvas);
        let Some(mut draw) = Draw::new_fitted(canvas, light, bounds, SIZE, font) else {
            return;
        };
        draw.with_readable_style(label, |d| {
            d.hover = pleasant_ui::pointer::idle_hover(self.hover, self.drag.is_some());
            d.square_rect(0., 0., SIZE.0, 70., PANEL);
            d.text(36., 44., "AFTERIMAGE", 24., GOLD);
            let [input, memory, grains] = graph::colors(d.light);
            let palette = [graph::wash_color(d.light), input, memory, grains];
            for ((x, title), colour) in [
                (347., "Wash"),
                (434., "Input"),
                (519., "Memory"),
                (625., "Grains"),
            ]
            .into_iter()
            .zip(palette)
            {
                d.with_raw_colors(|d| d.line(x, 35., x + 14., 35., colour, 2.));
                d.with_label_font(|d| d.text(x + 20., 39., title, 12., MUTED));
            }
            d.appearance_button(THEME, theme_label);
            graph::paint(
                d,
                &self.history.borrow(),
                &mut self.wash.borrow_mut(),
                changed,
            );
            for (i, p) in self.params.controls().into_iter().enumerate() {
                let r = control(i);
                if i != 0 {
                    d.line(r.0 - 1., 449., r.0 - 1., 522., with_alpha(LINE, 0.7), 1.);
                }
                d.knob_with_layout(
                    &KnobLayout::new(r).with_text_sizes(13., 13.),
                    p.name(),
                    &p.to_string(),
                    p.modulated_normalized_value(),
                    COLORS[i],
                    false,
                );
            }
            d.line(24., 547., 800., 547., LINE, 1.);
            d.bottom_tooltip(
                (24., 544., SIZE.0 - 48., pleasant_ui::draw::TOOLTIP_HEIGHT),
                self.tooltip(),
                MUTED,
            );
        });
    }
    fn tooltip(&self) -> &'static str {
        if let Some((i, _, _)) = self.drag {
            return HELP[i];
        }
        if let Some((x, y)) = self.hover {
            if let Some(i) = (0..HELP.len()).find(|&i| point_in_rect(x, y, control(i))) {
                return HELP[i];
            }
            if point_in_rect(x, y, THEME) {
                return "Cycle dark, light, and system appearance.";
            }
            if point_in_rect(x, y, graph::FIELD) {
                return "Pink tick: incoming pitch. Green line: local Bloom. Twin bars: hold. Diamond: long copy. Cross-stroke: grain attack.";
            }
        }
        if self.params.link_full.load(std::sync::atomic::Ordering::Acquire) {
            return "Pitch sharing unavailable. All eight links are in use.";
        }
        "The soft field shows the wet reverb. Bright strokes mark the grains sounding in it."
    }
    fn end_drag(&mut self, cx: &mut EventContext) {
        if let Some((i, _, _)) = self.drag.take() {
            param::end(cx, self.params.controls()[i].as_ptr());
            cx.release();
        }
    }
}
impl View for AfterimageView {
    fn element(&self) -> Option<&'static str> {
        Some("afterimage-view")
    }
    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let b = cx.bounds();
        self.paint(
            canvas,
            (b.x, b.y, b.w, b.h),
            prefs().light(),
            prefs().label(),
        );
    }
    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|window: &WindowEvent, meta| {
            let b = cx.bounds();
            let Some(view) = EditorViewport::fit((b.x, b.y, b.w, b.h), SIZE) else {
                return;
            };
            let (x, y) = view.to_local(cx.mouse().cursorx, cx.mouse().cursory);
            let over = (0..HELP.len()).find(|&i| point_in_rect(x, y, control(i)));
            let controls = self.params.controls();
            match *window {
                WindowEvent::MouseMove(_, _) => {
                    self.hover = Some((x, y));
                    if let Some((i, last, base)) = self.drag {
                        let scale = if cx.modifiers().shift() {
                            0.0006
                        } else {
                            0.006
                        };
                        let v = (base + (last - y) * scale).clamp(0., 1.);
                        param::set_normalized(cx, controls[i].as_ptr(), v);
                        self.drag = Some((i, y, v));
                    }
                }
                WindowEvent::MouseDown(MouseButton::Left) if point_in_rect(x, y, THEME) => {
                    prefs().toggle();
                }
                WindowEvent::MouseDown(MouseButton::Left) if over.is_some() => {
                    let Some(i) = over else {
                        return;
                    };
                    cx.focus();
                    cx.capture();
                    param::begin(cx, controls[i].as_ptr());
                    self.drag = Some((i, y, controls[i].unmodulated_normalized_value()));
                }
                WindowEvent::MouseDoubleClick(MouseButton::Left) if over.is_some() => {
                    let Some(i) = over else {
                        return;
                    };
                    let p = controls[i];
                    let (ptr, v) = (p.as_ptr(), p.default_normalized_value());
                    self.end_drag(cx);
                    param::set_normalized_once(cx, ptr, v);
                }
                WindowEvent::MouseScroll(_, dy) if over.is_some() && self.drag.is_none() => {
                    let Some(i) = over else {
                        return;
                    };
                    let p = controls[i];
                    let scale = if cx.modifiers().shift() { 0.001 } else { 0.01 };
                    param::set_normalized_once(
                        cx,
                        p.as_ptr(),
                        p.unmodulated_normalized_value() + dy * scale,
                    );
                }
                WindowEvent::FocusOut => {
                    self.end_drag(cx);
                    self.hover = None;
                }
                WindowEvent::MouseUp(MouseButton::Left) | WindowEvent::KeyDown(Code::Escape, _) => {
                    self.end_drag(cx)
                }
                WindowEvent::MouseLeave => self.hover = None,
                _ => return,
            }
            nih_plug_vizia::consume_window_event(cx, window, meta);
            cx.needs_redraw();
        });
    }
}
pub fn create(params: Arc<AfterimageParams>, shared: Arc<History>) -> Option<Box<dyn Editor>> {
    create_vizia_editor(params.editor.clone(), ViziaTheming::Custom, move |cx, _| {
        let watch = param::ParameterWatch::new(params.clone());
        let shared_timer = shared.clone();
        let last_light = Cell::new(prefs().light());
        AfterimageView::new(params.clone(), shared.clone())
            .build(cx, |cx| {
                start_frame_timer(cx, pleasant_ui::FRAME_INTERVAL * 2, move |cx| {
                    let light = prefs().light();
                    let theme_changed = last_light.replace(light) != light;
                    if watch.changed() || !shared_timer.is_empty() || theme_changed {
                        cx.needs_redraw();
                    }
                });
            })
            .width(Stretch(1.))
            .height(Stretch(1.));
    })
}
