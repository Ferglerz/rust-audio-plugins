mod graph;
#[cfg(all(test, target_os = "macos"))]
mod preview;

use crate::{
    engine::{Activity, Frame, History, ROWS},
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
    "Bloom swells the visual atmosphere and brings incoming pitches from linked Afterimage instances into this reverb.",
    "Melody repeats 180 Hz to 2.2 kHz. A lit streak in the plot holds the note and can copy it.",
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
    knob_activity: RefCell<[f32; 6]>,
    phase: Cell<f32>,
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
            knob_activity: RefCell::new([0.; 6]),
            phase: Cell::new(0.),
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
    fn step_activity(&self, act: Activity, norms: [f32; 6], changed: bool) -> ([f32; 6], f32) {
        let targets = [
            (act.tail * (0.25 + 0.75 * norms[0])).clamp(0., 1.),
            act.clear.max(norms[1] * act.tail * 0.20).clamp(0., 1.),
            (norms[2] * (0.34 + 0.66 * act.bloom.max(act.wet).max(act.tail * 0.65)))
                .clamp(0., 1.),
            act.melody.max(norms[3] * act.tail * 0.22).clamp(0., 1.),
            (act.motion * (0.30 + 0.70 * norms[4]) + norms[4] * act.tail * 0.16).clamp(0., 1.),
            (act.wet * norms[5]).clamp(0., 1.),
        ];
        let mut smoothed = self.knob_activity.borrow_mut();
        let coeff = if changed { 0.28 } else { 0.18 };
        for (cur, target) in smoothed.iter_mut().zip(targets) {
            *cur += coeff * (target - *cur);
            if *cur < 0.003 {
                *cur = 0.;
            }
        }
        let step = if changed { 0.095 } else { 0.055 };
        let next_phase = (self.phase.get() + step) % (std::f32::consts::TAU * 16.);
        self.phase.set(next_phase);
        (*smoothed, next_phase)
    }
    fn paint_legend(&self, d: &mut Draw, bloom: f32) {
        let [input, memory, grains] = graph::colors(d.light);
        let wash = graph::wash_color(d.light);
        let bloom_col = graph::bloom_color(d.light);
        let text_col = with_alpha(MUTED, 0.78);
        let cy = 36.;
        // Quiet hairline separates title from the non-interactive informational legend.
        d.line(316., 27., 316., 45., with_alpha(LINE, 0.55), 1.0);
        let mut x = 332.;
        let items: [(usize, &str, nih_plug_vizia::vizia::vg::Color); 5] = [
            (0, "Wash", wash),
            (1, "Input", input),
            (2, "Memory", memory),
            (3, "Grains", grains),
            (4, "Bloom", bloom_col),
        ];
        for (kind, title, colour) in items {
            if kind == 4 && bloom <= 0.01 {
                continue;
            }
            let alpha_mul = if kind == 4 {
                (bloom * 2.5).clamp(0.25, 1.)
            } else {
                1.
            };
            d.with_raw_colors(|d| match kind {
                0 => {
                    // Wash: layered soft haze band.
                    d.line(x, cy, x + 12., cy, with_alpha(colour, 0.24), 5.0);
                    d.line(x + 1., cy, x + 11., cy, with_alpha(colour, 0.65), 1.8);
                }
                1 => {
                    // Input: sharp hairline trace with faint sheen.
                    d.line(x, cy, x + 12., cy, with_alpha(colour, 0.26), 3.0);
                    d.line(x, cy, x + 12., cy, colour, 1.1);
                }
                2 => {
                    // Memory: luminous soft-glow ribbon.
                    d.line(x, cy, x + 12., cy, with_alpha(colour, 0.18), 6.0);
                    d.line(x, cy, x + 12., cy, with_alpha(colour, 0.85), 1.6);
                }
                3 => {
                    // Grains: vertical stroke with horizontal attack cross-tick.
                    let mx = x + 6.;
                    d.line(mx, cy - 5., mx, cy + 5., with_alpha(colour, 0.24), 3.6);
                    d.line(mx, cy - 5., mx, cy + 5., colour, 1.4);
                    d.line(mx - 4., cy - 1., mx + 4., cy - 1., colour, 1.0);
                }
                _ => {
                    // Bloom: soft radial aura + bright core dot.
                    let mx = x + 6.;
                    d.soft_circle(mx, cy, 6.5, with_alpha(colour, 0.45 * alpha_mul));
                    d.circle(mx, cy, 2.2, with_alpha(colour, alpha_mul), true);
                }
            });
            let label_w = d.with_label_font(|d| {
                let col = with_alpha(text_col, text_col.a * alpha_mul);
                d.text_middle(x + 17., cy, title, 10.5, col);
                d.text_width(title, 10.5)
            });
            x += 17. + label_w + 17.;
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn paint_knob_activity(
        &self,
        d: &mut Draw,
        layout: &KnobLayout,
        color: nih_plug_vizia::vizia::vg::Color,
        norm: f32,
        activity: f32,
        phase: f32,
        index: usize,
        bounce_x: f32,
    ) {
        if activity <= 0.015 {
            return;
        }
        let cx = layout.cx;
        let cy = layout.cy;
        let rad = layout.radius;
        let breath = 0.5 + 0.5 * (phase * (1.25 + 0.22 * index as f32) + index as f32 * 1.15).sin();
        let theme_scale = if d.light { 0.82 } else { 1.0 };
        let boost = if index == 2 { 1.25 } else { 1.0 };

        // Soft luminous radial halo breathing behind the knob.
        let halo_r = rad * (1.32 + 0.38 * activity * boost + 0.08 * breath * activity);
        d.soft_circle(
            cx,
            cy,
            halo_r,
            with_alpha(
                color,
                (activity * (0.18 + 0.11 * breath) * boost * theme_scale).min(0.45),
            ),
        );

        // Delicate outer activity ring that pulses softly with DSP energy.
        let ring_r = rad + 3.4 + 1.8 * activity * breath;
        d.circle(
            cx,
            cy,
            ring_r,
            with_alpha(
                color,
                (activity * (0.20 + 0.22 * breath) * boost * theme_scale).min(0.55),
            ),
            false,
        );

        // Bloom knob: subtle expanding harmonic ripple ring as Bloom opens up.
        if index == 2 && norm > 0.02 {
            let ripple = (phase * 0.22).fract();
            let rr = rad + 2.5 + ripple * (8.5 * norm + 2.0);
            let alpha = (1.0 - ripple).powf(1.3) * activity * 0.34 * theme_scale;
            if alpha > 0.01 {
                d.circle(cx, cy, rr, with_alpha(color, alpha), false);
            }
        }

        // Motion knob: subtle stereo-bounce beacon gliding along the upper rim.
        if index == 4 && norm > 0.02 {
            let angle = -std::f32::consts::FRAC_PI_2 + bounce_x.clamp(-1., 1.) * 1.15;
            let orbit_r = rad + 4.8;
            let bx = cx + orbit_r * angle.cos();
            let by = cy + orbit_r * angle.sin();
            d.soft_circle(bx, by, 5.5, with_alpha(color, activity * 0.42 * theme_scale));
            d.circle(bx, by, 1.9, with_alpha(color, (0.45 + 0.55 * activity) * theme_scale), true);
        }
    }
    fn paint(&self, canvas: &mut Canvas, bounds: Rect, light: bool, theme_label: &str) {
        let changed = self.gather();
        let (font, label) = self.fonts.load(canvas);
        let Some(mut draw) = Draw::new_fitted(canvas, light, bounds, SIZE, font) else {
            return;
        };
        let controls = self.params.controls();
        let norms: [f32; 6] = std::array::from_fn(|i| controls[i].modulated_normalized_value());
        let latest_activity = self
            .history
            .borrow()
            .back()
            .map_or(Activity::default(), |frame| frame.activity);
        let (knob_act, phase) = self.step_activity(latest_activity, norms, changed);
        let visual = graph::VisualState {
            bloom: norms[2],
            motion: norms[4],
            clear: norms[1],
            phase,
            activity: latest_activity,
            link_full: self.params.link_full.load(std::sync::atomic::Ordering::Acquire),
        };
        draw.with_readable_style(label, |d| {
            d.hover = pleasant_ui::pointer::idle_hover(self.hover, self.drag.is_some());
            d.square_rect(0., 0., SIZE.0, 70., PANEL);
            d.text(36., 44., "AFTERIMAGE", 24., GOLD);
            self.paint_legend(d, visual.bloom);
            d.appearance_button(THEME, theme_label);
            graph::paint(
                d,
                &self.history.borrow(),
                &mut self.wash.borrow_mut(),
                changed,
                &visual,
            );
            for (i, p) in controls.into_iter().enumerate() {
                let r = control(i);
                if i != 0 {
                    d.line(r.0 - 1., 449., r.0 - 1., 522., with_alpha(LINE, 0.7), 1.);
                }
                let layout = KnobLayout::new(r).with_text_sizes(13., 13.);
                self.paint_knob_activity(
                    d,
                    &layout,
                    COLORS[i],
                    norms[i],
                    knob_act[i],
                    phase,
                    i,
                    latest_activity.bounce_x,
                );
                d.knob_with_layout(&layout, p.name(), &p.to_string(), norms[i], COLORS[i], false);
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
            if point_in_rect(x, y, graph::high_zone_rect()) {
                return "10 kHz-20 kHz readout: Bloom aura & link peers, latched pitch & Clear damping, stereo bounce & active grains.";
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
