//! Graph chrome — Canvas-drawn point count, axis labels, and range selector popup.

use std::sync::atomic::Ordering;
use std::sync::Arc;

use nih_plug_vizia::vizia::prelude::*;

use crate::dsp::constants::MAX_POINTS;
use crate::params::ComposureParams;

use super::display::UiDisplay;
use super::graph_display;
use super::graph_pages::AXIS_W;

const RANGE_MENU_W: f32 = 76.0;
const RANGE_MENU_H: f32 = 216.0;
// Vizia's Popup adds 4px of translation; retain a 4px visible gap above the button.
const RANGE_MENU_TOP: f32 = -RANGE_MENU_H - 8.0;

pub fn build<P, D>(cx: &mut Context, _params: P, _display: D)
where
    P: Lens<Target = Arc<ComposureParams>> + Clone + 'static,
    D: Lens<Target = Arc<UiDisplay>> + Clone + 'static,
{
    let chrome_w = AXIS_W + super::appearance::graph_size();
    let chrome_h = 12.0 + super::appearance::graph_size();
    GraphChromeView
        .build(cx, |_| {})
        .hoverable(false)
        .position_type(PositionType::SelfDirected)
        .left(Pixels(0.0))
        .top(Pixels(0.0))
        .width(Pixels(chrome_w))
        .height(Pixels(chrome_h));

    build_range_selector(cx);
}

struct GraphChromeView;

impl View for GraphChromeView {
    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let params = super::EditorData::params.get(cx);
        let display = super::EditorData::display.get(cx);
        let graph_size = super::appearance::graph_size();
        let chrome_w = AXIS_W + graph_size;
        let mut d = super::appearance::painter(cx, canvas, chrome_w);

        let _v = display.graph_points_version.load(Ordering::Relaxed);
        let interior = display.graph_interior_points.load(Ordering::Relaxed);
        let point_text = format!("{interior}/{}", MAX_POINTS - 2);
        d.text(
            AXIS_W + graph_size - 64.0,
            12.0 + graph_size - 24.0,
            &point_text,
            13.0,
            pleasant_ui::MUTED,
        );

        let range = graph_range_db(&params);
        let labels = graph_display::axis_label_db_values(range);
        let op_min = -range;
        let last = labels.len();
        for (idx, &db) in labels.iter().enumerate() {
            if idx + 1 == last {
                continue;
            }
            let y = 12.0 + graph_display::axis_label_y(db as f64, op_min, range, graph_size) + 4.0;
            d.text_right(AXIS_W - 7.1, y, &db.to_string(), 13.0, pleasant_ui::MUTED);
        }
    }
}

fn graph_range_db(p: &ComposureParams) -> f64 {
    p.graph_range_mode.value().range_db()
}

fn range_button_y(p: &ComposureParams) -> f32 {
    12.0 + graph_display::axis_label_y(
        -graph_range_db(p),
        -graph_range_db(p),
        graph_range_db(p),
        super::appearance::PLEASANT_GRAPH_SIZE,
    ) - 10.0
}

struct RangeButton;
impl View for RangeButton {
    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|e, meta| {
            if matches!(e, WindowEvent::MouseDown(MouseButton::Left)) {
                cx.emit(PopupEvent::Switch);
                meta.consume();
            }
            if matches!(e, WindowEvent::MouseMove(_, _) | WindowEvent::MouseLeave) {
                cx.needs_redraw();
            }
        });
    }
    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let range = graph_range_db(&super::EditorData::params.get(cx));
        let mut d = super::appearance::painter(cx, canvas, AXIS_W);
        let highlighted = d.hover.is_some() || PopupData::is_open.get(cx);
        let tint = if highlighted {
            pleasant_ui::TEAL
        } else {
            pleasant_ui::TEXT
        };
        let radius = pleasant_ui::theme::RADII.control;
        d.rounded_rect(1.0, 0.0, AXIS_W - 2.0, 20.0, radius, pleasant_ui::PANEL);
        d.rounded_rect(
            1.0,
            0.0,
            AXIS_W - 2.0,
            20.0,
            radius,
            nih_plug_vizia::vizia::vg::Color {
                a: if highlighted { 0.14 } else { 0.045 },
                ..tint
            },
        );
        d.outline_rounded(
            1.0,
            0.0,
            AXIS_W - 2.0,
            20.0,
            radius,
            if highlighted {
                pleasant_ui::TEAL
            } else {
                pleasant_ui::LINE
            },
            1.0,
        );
        d.text_centered(
            AXIS_W * 0.5,
            14.0,
            &format!("-{}", range as i32),
            13.0,
            if highlighted {
                pleasant_ui::TEXT
            } else {
                pleasant_ui::MUTED
            },
        );
    }
}

struct RangeMenu {
    param: nih_plug_vizia::widgets::param_base::ParamWidgetBase,
}
impl View for RangeMenu {
    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        use nih_plug::prelude::Enum;
        event.map(|e, meta| {
            if matches!(e, WindowEvent::MouseDown(MouseButton::Left)) {
                let row =
                    ((cx.mouse().cursory - cx.bounds().y) / (18.0 * cx.scale_factor())) as usize;
                if let Some(mode) = crate::params::GraphRangeMode::ALL.get(row) {
                    self.param.begin_set_parameter(cx);
                    self.param.set_normalized_value(
                        cx,
                        self.param.preview_normalized(mode.to_index() as f32),
                    );
                    self.param.end_set_parameter(cx);
                    cx.emit(PopupEvent::Close);
                }
                meta.consume();
            }
        });
    }
    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let range = graph_range_db(&super::EditorData::params.get(cx));
        let mut d = super::appearance::painter(cx, canvas, RANGE_MENU_W);
        d.rect(0.0, 0.0, RANGE_MENU_W, RANGE_MENU_H, pleasant_ui::PANEL);
        d.outline((0.0, 0.0, RANGE_MENU_W, RANGE_MENU_H), pleasant_ui::LINE);
        for (i, mode) in crate::params::GraphRangeMode::ALL.iter().enumerate() {
            let y = i as f32 * 18.0;
            if range == mode.range_db() {
                d.rect(1.0, y, RANGE_MENU_W - 2.0, 18.0, pleasant_ui::LINE);
            }
            d.text(
                10.0,
                y + 13.0,
                &format!("-{} dB", mode.range_db() as i32),
                11.0,
                pleasant_ui::TEXT,
            );
        }
    }
}

fn build_range_selector(cx: &mut Context) {
    RangeButton
        .build(cx, |cx| {
            PopupData::default().build(cx);
            Popup::new(cx, PopupData::is_open, true, |cx| {
                RangeMenu {
                    param: nih_plug_vizia::widgets::param_base::ParamWidgetBase::new(
                        cx,
                        super::EditorData::params,
                        |p| &p.graph_range_mode,
                    ),
                }
                .build(cx, |_| {})
                .width(Pixels(RANGE_MENU_W))
                .height(Pixels(RANGE_MENU_H));
            })
            .on_blur(|cx| cx.emit(PopupEvent::Close))
            .left(Pixels(0.0))
            .top(Pixels(RANGE_MENU_TOP))
            .width(Pixels(RANGE_MENU_W))
            .height(Pixels(RANGE_MENU_H));
        })
        .z_index(20)
        .position_type(PositionType::SelfDirected)
        .left(Pixels(0.0))
        .top(super::EditorData::params.map(|p| Pixels(range_button_y(p))))
        .width(Pixels(AXIS_W))
        .height(Pixels(20.0));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn range_menu_stays_anchored_above_the_bottom_marker() {
        let params = ComposureParams::default();
        let button_y = range_button_y(&params);
        assert!(button_y + RANGE_MENU_TOP > 12.0);
        assert_eq!(RANGE_MENU_TOP + RANGE_MENU_H + 4.0, -4.0);
    }
}
