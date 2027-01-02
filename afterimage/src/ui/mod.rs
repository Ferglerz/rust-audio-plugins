mod graph;
#[cfg(all(test, target_os = "macos"))]
mod preview;

use crate::{
    engine::{Activity, Frame, History, ROWS},
    params::{AfterimageParams, Focus},
};
use graph::SoloMask;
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
    theme::{rgb, RADII},
    with_alpha, Draw, UiFonts, BG, GOLD, LINE, MUTED, PANEL, TEXT,
};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    sync::Arc,
};

pub const SIZE: (f32, f32) = (824., 584.);
type Rect = (f32, f32, f32, f32);
const WINDOW_BUTTONS: (Rect, Rect) =
    pleasant_ui::layout::window_buttons(SIZE.0 - 20., 22., 72., 26.);
const THEME: Rect = WINDOW_BUTTONS.0;
const FULLSCREEN: Rect = WINDOW_BUTTONS.1;
const FOCUS_PILL: Rect = (502., 22., 180., 26.);
const FOCUS_COLORS: [nih_plug_vizia::vizia::vg::Color; 3] = [
    rgb(246, 202, 164),
    rgb(185, 161, 232),
    rgb(131, 211, 196),
];
const COLORS: [nih_plug_vizia::vizia::vg::Color; 6] = [
    rgb(156, 184, 242),
    rgb(230, 164, 178),
    rgb(168, 204, 140),
    rgb(246, 202, 164),
    rgb(185, 161, 232),
    rgb(131, 211, 196),
];
const HELP: [&str; 6] = [
    "Decay sets the tail length. Low frequencies fade faster than highs. Click S to solo Wash on the graph.",
    "Clear damps ringing pitches so new chords replace the drone, recovering once the ring falls quiet.",
    "Bloom adds local octave/harmonic shimmer on a solo instance and brings in pitches from linked peers. Click S to solo Bloom.",
    "Melody repeats tracked phrases; lit streaks hold the note and can copy it. Click S to solo Memory on the graph.",
    "Motion widens the stereo bounce and varies replies. Click S to solo Grains on the graph.",
    "Mix blends live input with the reverb (100% on a send). Click S to solo Input traces on the graph.",
];
const SOLO_HELP: [&str; 6] = [
    "Solo Wash: highlight the wet reverb haze on the graph and dim all other layers.",
    "",
    "Solo Bloom: highlight Bloom aura, harmonic shimmer, and linked pitch ticks on the graph.",
    "Solo Memory: highlight remembered pitch ribbons, hold bars, and copy diamonds on the graph.",
    "Solo Grains: highlight grain strokes and attack cross-ticks on the graph.",
    "Solo Input: highlight live dry input pitch hairlines on the graph.",
];
const FOCUS_HELP: [&str; 3] = [
    "Focus Lead: vocal/lead tracking (125 Hz-5.5 kHz) with overtone folding and kick/percussion rejection.",
    "Focus Poly: chord-friendly tracking (75 Hz-7.2 kHz) that balances multi-note voicings and octaves.",
    "Focus Full: full-range open tracking (45 Hz-12 kHz) with natural harmonics for lush ambient clouds.",
];
fn control(i: usize) -> Rect {
    let span = (SIZE.0 - 40.) / HELP.len() as f32;
    (20. + i as f32 * span, 431., span - 8., 110.)
}
fn solo_rect(i: usize) -> Option<Rect> {
    SoloMask::for_knob(i)?;
    let r = control(i);
    Some((r.0 + r.2 - 23., r.1 + 6., 18., 18.))
}
fn focus_segment(i: usize) -> Rect {
    let w = (FOCUS_PILL.2 - 4.) / 3.;
    (FOCUS_PILL.0 + 2. + i as f32 * w, FOCUS_PILL.1 + 2., w, FOCUS_PILL.3 - 4.)
}

pleasant_ui::appearance_store!("Afterimage");

struct AfterimageView {
    params: Arc<AfterimageParams>,
    shared: Arc<History>,
    history: RefCell<VecDeque<Frame>>,
    wash: RefCell<graph::Wash>,
    knob_activity: RefCell<[f32; 6]>,
    phase: Cell<f32>,
    solo: Cell<SoloMask>,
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
            solo: Cell::new(SoloMask::default()),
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
    fn paint_header_ambience(&self, d: &mut Draw, bloom: f32, act: Activity, phase: f32) {
        let energy = act.wet.max(act.tail * 0.65).max(act.bloom);
        let breath = 0.5 + 0.5 * phase.sin();
        let theme_scale = if d.light { 0.55 } else { 1.0 };
        d.scissor(0., 0., SIZE.0, 70.);
        d.with_raw_colors(|d| {
            // Subtle sculptural gold glow beneath the title reacting to wet reverb energy.
            if energy > 0.01 {
                let gold = if d.light { rgb(214, 148, 22) } else { GOLD };
                d.soft_circle(
                    118.,
                    52.,
                    88. + 32. * energy,
                    with_alpha(gold, (0.04 + 0.09 * energy) * theme_scale),
                );
            }
            // Optical bloom wash gently grazing the header as Bloom opens up (Tableau FX feel).
            if bloom > 0.02 {
                let green = graph::bloom_color(d.light);
                let drive = bloom * (0.40 + 0.60 * energy);
                d.soft_circle(
                    360. + 24. * (phase * 0.4).cos(),
                    66.,
                    135. + 95. * bloom * (0.94 + 0.06 * breath),
                    with_alpha(green, (0.05 + 0.14 * drive) * theme_scale),
                );
            }
        });
        d.reset_scissor();
        // Delicate header bottom accent separator.
        d.line(0., 69.5, SIZE.0, 69.5, with_alpha(LINE, 0.72), 1.0);
    }

    fn paint_focus_selector(&self, d: &mut Draw, active: Focus) {
        let cy = FOCUS_PILL.1 + FOCUS_PILL.3 * 0.5;
        d.with_label_font(|d| {
            d.text_right(
                FOCUS_PILL.0 - 10.,
                cy + 3.5,
                "FOCUS",
                10.0,
                with_alpha(MUTED, 0.80),
            );
        });
        // Recessed sculptural pill well.
        d.rounded_rect(
            FOCUS_PILL.0,
            FOCUS_PILL.1,
            FOCUS_PILL.2,
            FOCUS_PILL.3,
            RADII.control + 1.,
            with_alpha(BG, if d.light { 0.85 } else { 0.72 }),
        );
        d.outline_rounded(
            FOCUS_PILL.0,
            FOCUS_PILL.1,
            FOCUS_PILL.2,
            FOCUS_PILL.3,
            RADII.control + 1.,
            with_alpha(LINE, 0.90),
            1.0,
        );
        for (i, mode) in Focus::ALL.into_iter().enumerate() {
            let seg = focus_segment(i);
            let is_active = mode == active;
            let hovered = d.is_hovered(seg);
            let accent = FOCUS_COLORS[i];
            if is_active {
                d.rounded_rect(
                    seg.0,
                    seg.1,
                    seg.2,
                    seg.3,
                    RADII.control - 1.,
                    with_alpha(accent, if d.light { 0.22 } else { 0.16 }),
                );
                d.rounded_rect(
                    seg.0 + 7.,
                    seg.1 + seg.3 - 2.2,
                    seg.2 - 14.,
                    2.0,
                    1.0,
                    accent,
                );
            } else if hovered {
                d.rounded_rect(
                    seg.0,
                    seg.1,
                    seg.2,
                    seg.3,
                    RADII.control - 1.,
                    with_alpha(accent, 0.08),
                );
            }
            let text_col = if is_active {
                if d.light { TEXT } else { accent }
            } else if hovered {
                TEXT
            } else {
                MUTED
            };
            d.with_label_font(|d| {
                d.text_centered(
                    seg.0 + seg.2 * 0.5,
                    seg.1 + seg.3 * 0.5 + 3.8,
                    mode.label(),
                    11.5,
                    text_col,
                );
            });
        }
    }

    fn paint_control_cell(
        &self,
        d: &mut Draw,
        r: Rect,
        color: nih_plug_vizia::vizia::vg::Color,
        activity: f32,
        soloed: bool,
        knob_hovered: bool,
    ) {
        // Borderless sculptural tactile cell (Tableau Effects rack aesthetic).
        d.panel_fill(r, PANEL);
        if soloed {
            d.panel_fill(r, with_alpha(color, if d.light { 0.13 } else { 0.09 }));
        } else if knob_hovered {
            d.panel_fill(r, with_alpha(color, if d.light { 0.09 } else { 0.06 }));
        }
        // Subtle recessed top edge sheen.
        d.line(
            r.0 + 8.,
            r.1 + 1.,
            r.0 + r.2 - 8.,
            r.1 + 1.,
            with_alpha(TEXT, if d.light { 0.25 } else { 0.05 }),
            1.0,
        );
        // Sculptural bottom activity bar glowing with live DSP energy or solo lock.
        let bar_alpha = if soloed {
            0.88
        } else {
            (0.16 + 0.58 * activity + if knob_hovered { 0.20 } else { 0.0 }).min(0.85)
        };
        let bar_w = if soloed {
            r.2 - 18.
        } else {
            ((r.2 - 28.) * (0.28 + 0.72 * activity)).max(16.)
        };
        let bar_x = r.0 + (r.2 - bar_w) * 0.5;
        d.rounded_rect(
            bar_x,
            r.1 + r.3 - 3.2,
            bar_w,
            2.2,
            1.1,
            with_alpha(color, bar_alpha),
        );
        if soloed {
            d.outline_rounded(
                r.0 + 0.5,
                r.1 + 0.5,
                r.2 - 1.,
                r.3 - 1.,
                RADII.panel,
                with_alpha(color, 0.62),
                1.15,
            );
        }
    }

    fn paint_solo_badge(
        &self,
        d: &mut Draw,
        rect: Rect,
        color: nih_plug_vizia::vizia::vg::Color,
        active: bool,
    ) {
        let hovered = d.is_hovered(rect);
        let cx = rect.0 + rect.2 * 0.5;
        let cy = rect.1 + rect.3 * 0.5;
        if active {
            d.soft_circle(cx, cy, 13.5, with_alpha(color, if d.light { 0.24 } else { 0.34 }));
            d.rounded_rect(
                rect.0,
                rect.1,
                rect.2,
                rect.3,
                4.5,
                with_alpha(color, if d.light { 0.26 } else { 0.28 }),
            );
            d.outline_rounded(rect.0, rect.1, rect.2, rect.3, 4.5, color, 1.25);
        } else {
            let fill = if hovered {
                with_alpha(color, 0.16)
            } else {
                with_alpha(BG, if d.light { 0.62 } else { 0.58 })
            };
            let stroke = if hovered {
                with_alpha(color, 0.72)
            } else {
                with_alpha(LINE, 0.95)
            };
            d.rounded_rect(rect.0, rect.1, rect.2, rect.3, 4.5, fill);
            d.outline_rounded(rect.0, rect.1, rect.2, rect.3, 4.5, stroke, 0.9);
        }
        let ink = if active {
            if d.light { TEXT } else { color }
        } else if hovered {
            color
        } else {
            with_alpha(MUTED, 0.88)
        };
        d.with_label_font(|d| {
            d.text_centered(cx, cy + 3.6, "S", 10.0, ink);
        });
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
        let solo = self.solo.get();
        let focus = self.params.focus.value();
        let visual = graph::VisualState {
            bloom: norms[2],
            motion: norms[4],
            clear: norms[1],
            phase,
            activity: latest_activity,
            link_full: self.params.link_full.load(std::sync::atomic::Ordering::Acquire),
            solo,
        };
        draw.with_readable_style(label, |d| {
            d.hover = pleasant_ui::pointer::idle_hover(self.hover, self.drag.is_some());
            d.square_rect(0., 0., SIZE.0, 70., PANEL);
            self.paint_header_ambience(d, visual.bloom, latest_activity, phase);
            d.text(36., 44., "AFTERIMAGE", 24., GOLD);
            self.paint_focus_selector(d, focus);
            d.appearance_button(THEME, theme_label);
            d.fullscreen_button(FULLSCREEN, &self.params.editor);
            graph::paint(
                d,
                &self.history.borrow(),
                &mut self.wash.borrow_mut(),
                changed,
                &visual,
            );
            for (i, p) in controls.into_iter().enumerate() {
                let r = control(i);
                let badge = solo_rect(i);
                let soloed = SoloMask::for_knob(i).is_some_and(|bit| solo.has(bit));
                let over_badge = badge.is_some_and(|b| d.is_hovered(b));
                let knob_hovered = d.is_hovered(r) && !over_badge;
                self.paint_control_cell(d, r, COLORS[i], knob_act[i], soloed, knob_hovered);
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
                if let Some(b) = badge {
                    self.paint_solo_badge(d, b, COLORS[i], soloed);
                }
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
            for (i, help) in SOLO_HELP.iter().enumerate() {
                if let Some(b) = solo_rect(i) {
                    if point_in_rect(x, y, b) {
                        return help;
                    }
                }
            }
            if let Some(i) = (0..HELP.len()).find(|&i| point_in_rect(x, y, control(i))) {
                return HELP[i];
            }
            if let Some(i) = (0..Focus::ALL.len()).find(|&i| point_in_rect(x, y, focus_segment(i))) {
                return FOCUS_HELP[i];
            }
            if point_in_rect(x, y, FOCUS_PILL) {
                return "Input Focus chooses how pitches are tracked: Lead (vocal), Poly (chords), or Full (ambient).";
            }
            if point_in_rect(x, y, FULLSCREEN) {
                return pleasant_ui::editor::FULLSCREEN_HELP;
            }
            if point_in_rect(x, y, THEME) {
                return "Cycle dark, light, and system appearance.";
            }
            if point_in_rect(x, y, graph::high_zone_rect()) {
                return "10 kHz-20 kHz readout: Bloom shimmer & peers, latched pitch & Clear damping, stereo bounce & active grains.";
            }
            if point_in_rect(x, y, graph::FIELD) {
                return "Click S on any generating knob to solo its graph layer. Focus switches Lead, Poly, and Full pitch tracking.";
            }
        }
        if self.solo.get().any() {
            return "Graph solo active: non-soloed layers are dimmed. Click an active S button again or press Esc to show all layers.";
        }
        if self.params.link_full.load(std::sync::atomic::Ordering::Acquire) {
            return "Pitch sharing unavailable. All eight links are in use.";
        }
        "Use S badges to solo individual graph layers. Focus switches Lead, Poly, and Full pitch tracking."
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
            let over_solo = (0..HELP.len()).find(|&i| {
                solo_rect(i).is_some_and(|b| point_in_rect(x, y, b))
            });
            let over_focus =
                (0..Focus::ALL.len()).find(|&i| point_in_rect(x, y, focus_segment(i)));
            let over = if over_solo.is_some() {
                None
            } else {
                (0..HELP.len()).find(|&i| point_in_rect(x, y, control(i)))
            };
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
                WindowEvent::MouseDown(MouseButton::Left) if point_in_rect(x, y, FULLSCREEN) => {
                    self.params.editor.toggle_fullscreen();
                }
                WindowEvent::MouseDown(MouseButton::Left) if point_in_rect(x, y, THEME) => {
                    prefs().toggle();
                }
                WindowEvent::MouseDown(MouseButton::Left) if over_focus.is_some() => {
                    if let Some(i) = over_focus {
                        let mode = Focus::ALL[i];
                        param::set_normalized_once(
                            cx,
                            self.params.focus.as_ptr(),
                            self.params.focus.preview_normalized(mode),
                        );
                    }
                }
                WindowEvent::MouseDown(MouseButton::Left) if over_solo.is_some() => {
                    if let Some(i) = over_solo {
                        if let Some(bit) = SoloMask::for_knob(i) {
                            let mut next = self.solo.get();
                            next.toggle(bit);
                            self.solo.set(next);
                        }
                    }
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
                WindowEvent::MouseUp(MouseButton::Left) => self.end_drag(cx),
                WindowEvent::KeyDown(Code::Escape, _) => {
                    if self.drag.is_some() {
                        self.end_drag(cx);
                    } else if self.solo.get().any() {
                        self.solo.set(SoloMask::default());
                    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_badges_map_only_generating_knobs_and_fit_cleanly_in_cells() {
        assert_eq!(SoloMask::for_knob(0), Some(SoloMask::WASH));
        assert_eq!(SoloMask::for_knob(1), None); // Clear damps rather than drawing its own layer
        assert_eq!(SoloMask::for_knob(2), Some(SoloMask::BLOOM));
        assert_eq!(SoloMask::for_knob(3), Some(SoloMask::MEMORY));
        assert_eq!(SoloMask::for_knob(4), Some(SoloMask::GRAINS));
        assert_eq!(SoloMask::for_knob(5), Some(SoloMask::INPUT));

        let mut mask = SoloMask::default();
        assert!(!mask.any());
        mask.toggle(SoloMask::BLOOM);
        assert!(mask.any() && mask.has(SoloMask::BLOOM) && !mask.has(SoloMask::GRAINS));
        mask.toggle(SoloMask::GRAINS);
        assert!(mask.has(SoloMask::BLOOM) && mask.has(SoloMask::GRAINS));
        mask.toggle(SoloMask::BLOOM);
        assert!(!mask.has(SoloMask::BLOOM) && mask.has(SoloMask::GRAINS));
        mask.toggle(SoloMask::GRAINS);
        assert!(!mask.any());

        for i in 0..6 {
            let cell = control(i);
            let layout = KnobLayout::new(cell).with_text_sizes(13., 13.);
            if let Some(badge) = solo_rect(i) {
                assert!(badge.0 >= cell.0 && badge.0 + badge.2 <= cell.0 + cell.2);
                assert!(badge.1 >= cell.1 && badge.1 + badge.3 <= cell.1 + cell.3);
                let bcx = badge.0 + badge.2 * 0.5;
                let bcy = badge.1 + badge.3 * 0.5;
                let dist = (bcx - layout.cx).hypot(bcy - layout.cy);
                assert!(dist > layout.radius + 14., "badge too close to knob {i}");
            }
        }

        // Focus segments stay inside FOCUS_PILL and clear of THEME button.
        assert!(FOCUS_PILL.0 + FOCUS_PILL.2 + 8. <= THEME.0);
        for i in 0..Focus::ALL.len() {
            let seg = focus_segment(i);
            assert!(seg.0 >= FOCUS_PILL.0 && seg.0 + seg.2 <= FOCUS_PILL.0 + FOCUS_PILL.2);
            assert!(seg.1 >= FOCUS_PILL.1 && seg.1 + seg.3 <= FOCUS_PILL.1 + FOCUS_PILL.3);
        }
    }
}
