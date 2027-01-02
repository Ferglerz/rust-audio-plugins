//! Canvas painting and tooltip copy for the Automixer editor.
use super::{layout::*, *};
use nih_plug_vizia::vizia::vg::{Color, LineCap, Paint, Path};
use pleasant_ui::theme::{RADII, SCRIM};

impl AutomixerView {
    pub(super) fn display_name(&self, mic: usize, host_name: Option<&str>) -> String {
        let fallback = format!("MIC {:02}", mic + 1);
        let alias = self.network.params.mics[mic]
            .name
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if alias.is_empty() || *alias == fallback {
            host_name.map(str::to_owned).unwrap_or(fallback)
        } else {
            alias.clone()
        }
    }

    fn paint_strip_bypass(d: &mut Draw, rect: Rect, pressed: bool) {
        let hovered = d.is_hovered(rect);
        let color = if pressed {
            GOLD
        } else if hovered {
            TEXT
        } else {
            MUTED
        };
        if pressed || hovered {
            d.rounded_rect(
                rect.0,
                rect.1,
                rect.2,
                rect.3,
                RADII.control,
                with_alpha(if pressed { GOLD } else { TEXT }, if pressed { 0.14 } else { 0.08 }),
            );
            d.outline_rounded(
                rect.0,
                rect.1,
                rect.2,
                rect.3,
                RADII.control,
                if pressed {
                    with_alpha(GOLD, 0.75)
                } else {
                    with_alpha(LINE, 0.9)
                },
                1.0,
            );
        }
        d.power_icon(rect.0 + rect.2 * 0.5, rect.1 + rect.3 * 0.5, color);
    }

    fn paint_page_button(d: &mut Draw, rect: Rect, forward: bool, enabled: bool) {
        let x = rect.0 + rect.2 * 0.5;
        let y = rect.1 + rect.3 * 0.5;
        let direction = if forward { 1.0 } else { -1.0 };
        if enabled {
            d.button_surface(rect, TEXT, 0.0, d.is_hovered(rect) as u8 as f32, 0.0);
        }
        d.poly(
            &[
                (x - 2.0 * direction, y - 4.5),
                (x + 2.5 * direction, y),
                (x - 2.0 * direction, y + 4.5),
            ],
            if enabled { TEXT } else { MUTED },
            1.5,
        );
    }

    /// Curved bottom accent that follows the button's rounded corners and wisps away upward.
    fn paint_curved_underline(d: &mut Draw, r: Rect, radius: f32, color: Color, hover: bool) {
        let rad = radius.min(r.2 * 0.25).min(r.3 * 0.5);
        let inset = 0.85;
        let base_w = if hover { 1.85 } else { 1.6 };
        let bottom = r.1 + r.3 - inset;
        let left_arc_x = r.0 + rad;
        let right_arc_x = r.0 + r.2 - rad;
        let arc_cy = r.1 + r.3 - rad;
        let corner_r = (rad - inset).max(1.0);
        let rise = 5.0;

        // Straight bottom segment between the two corner tangents.
        d.line(left_arc_x, bottom, right_arc_x, bottom, color, base_w);

        // Tapered corner arcs curving upward and wisping away smoothly.
        const STEPS: usize = 12;
        for side in [-1.0_f32, 1.0_f32] {
            let cx = if side < 0.0 { left_arc_x } else { right_arc_x };
            let mut prev = (cx, bottom);
            for step in 1..=STEPS {
                let t = step as f32 / STEPS as f32;
                let curr = if t <= 0.65 {
                    let arc_t = t / 0.65;
                    let angle = arc_t * std::f32::consts::FRAC_PI_2;
                    (
                        cx + side * corner_r * angle.sin(),
                        arc_cy + corner_r * angle.cos(),
                    )
                } else {
                    let tail_t = (t - 0.65) / 0.35;
                    (cx + side * corner_r, arc_cy - rise * tail_t)
                };
                let fade = (1.0 - t).powf(1.65);
                let width = base_w * (1.0 - 0.75 * t);
                let seg_color = with_alpha(color, color.a * fade);
                let mut path = Path::new();
                path.move_to(d.ox + (prev.0 + d.offset_x) * d.s, d.oy + prev.1 * d.s);
                path.line_to(d.ox + (curr.0 + d.offset_x) * d.s, d.oy + curr.1 * d.s);
                let mut paint = Paint::color(d.color(seg_color));
                paint.set_line_width(width * d.s);
                paint.set_line_cap(LineCap::Round);
                d.c.stroke_path(&path, &paint);
                prev = curr;
            }
        }
    }

    /// Clean vector edit-pencil icon for renamable fields.
    fn paint_pencil_icon(d: &mut Draw, cx: f32, cy: f32, scale: f32, color: Color) {
        let px = |x: f32| d.ox + (cx + x * scale + d.offset_x) * d.s;
        let py = |y: f32| d.oy + (cy + y * scale) * d.s;
        let mut path = Path::new();
        // Angled pencil body pointing down-left.
        path.move_to(px(-4.5), py(4.5));
        path.line_to(px(-3.6), py(1.3));
        path.line_to(px(2.4), py(-4.7));
        path.line_to(px(4.7), py(-2.4));
        path.line_to(px(-1.3), py(3.6));
        path.close();
        // Ferrule divider near eraser end.
        path.move_to(px(0.9), py(-3.2));
        path.line_to(px(3.2), py(-0.9));
        let mut paint = Paint::color(d.color(color));
        paint.set_line_width((1.2 * scale.max(0.85)) * d.s);
        paint.set_line_cap(LineCap::Round);
        d.c.stroke_path(&path, &paint);
    }

    fn paint_chevron(d: &mut Draw, cx: f32, cy: f32, up: bool, color: Color) {
        let dir = if up { -1.0 } else { 1.0 };
        d.poly(
            &[
                (cx - 3.0, cy - 1.5 * dir),
                (cx, cy + 1.8 * dir),
                (cx + 3.0, cy - 1.5 * dir),
            ],
            color,
            1.4,
        );
    }

    fn paint_group_icon(d: &mut Draw, group: MicGroup, cx: f32, cy: f32, color: Color) {
        match group {
            MicGroup::Voice => {
                // Studio microphone capsule + cradle + stand.
                d.outline_rounded(cx - 2.2, cy - 5.6, 4.4, 6.8, 2.2, color, 1.3);
                let cradle: [(f32, f32); 13] = std::array::from_fn(|i| {
                    let angle = std::f32::consts::PI * i as f32 / 12.0;
                    (cx + 4.0 * angle.cos(), cy - 1.2 + 4.0 * angle.sin())
                });
                d.poly(&cradle, color, 1.25);
                d.line(cx, cy + 2.8, cx, cy + 5.2, color, 1.25);
                d.line(cx - 2.6, cy + 5.2, cx + 2.6, cy + 5.2, color, 1.25);
            }
            MicGroup::Other => {
                // Clean 5-bar symmetrical waveform representing non-voice / non-drum audio.
                for (dx, half_h) in [(-4.4, 1.8), (-2.2, 4.0), (0.0, 5.4), (2.2, 3.4), (4.4, 1.8)] {
                    let x = d.ox + (cx + dx + d.offset_x) * d.s;
                    let mut p = Path::new();
                    p.move_to(x, d.oy + (cy - half_h) * d.s);
                    p.line_to(x, d.oy + (cy + half_h) * d.s);
                    let mut paint = Paint::color(d.color(color));
                    paint.set_line_width(1.45 * d.s);
                    paint.set_line_cap(LineCap::Round);
                    d.c.stroke_path(&p, &paint);
                }
            }
            MicGroup::Drums => {
                // Snare drum body + crossed drumsticks above the drumhead.
                let px = |x: f32| d.ox + (cx + x + d.offset_x) * d.s;
                let py = |y: f32| d.oy + (cy + y) * d.s;
                let mut p = Path::new();
                // Top rim ellipse.
                p.ellipse(px(0.0), py(0.6), 5.0 * d.s, 1.9 * d.s);
                // Cylindrical shell sides and lower rim arc.
                p.move_to(px(-5.0), py(0.6));
                p.line_to(px(-5.0), py(4.1));
                p.bezier_to(px(-5.0), py(6.1), px(5.0), py(6.1), px(5.0), py(4.1));
                p.line_to(px(5.0), py(0.6));
                // Tension lug accent on shell.
                p.move_to(px(-2.2), py(2.3));
                p.line_to(px(-2.2), py(4.8));
                p.move_to(px(2.2), py(2.3));
                p.line_to(px(2.2), py(4.8));
                // Crossed drumsticks.
                p.move_to(px(-4.6), py(-5.0));
                p.line_to(px(1.6), py(-0.2));
                p.move_to(px(4.6), py(-5.0));
                p.line_to(px(-1.6), py(-0.2));
                let mut paint = Paint::color(d.color(color));
                paint.set_line_width(1.2 * d.s);
                paint.set_line_cap(LineCap::Round);
                d.c.stroke_path(&p, &paint);
            }
        }
    }

    fn paint_dropdown_surface(d: &mut Draw, r: Rect, open: bool, accent: Color) {
        let hovered = d.is_hovered(r);
        let fill = if open {
            with_alpha(accent, if d.light { 0.14 } else { 0.13 })
        } else if hovered {
            with_alpha(TEXT, if d.light { 0.08 } else { 0.06 })
        } else {
            with_alpha(LINE, if d.light { 0.45 } else { 0.35 })
        };
        d.rounded_rect(r.0, r.1, r.2, r.3, RADII.control, PANEL);
        d.rounded_rect(r.0, r.1, r.2, r.3, RADII.control, fill);
        let border = if open {
            with_alpha(accent, 0.8)
        } else if hovered {
            with_alpha(accent, 0.5)
        } else {
            LINE
        };
        d.outline_rounded(r.0, r.1, r.2, r.3, RADII.control, border, 1.0);
    }

    fn paint_link_group(&self, d: &mut Draw) {
        let r = LINK_GROUP;
        let requested = self.params.requested_group();
        let membership = self.params.membership.load();
        let active = membership.as_ref().map(|member| &member.name);
        let pending = active.is_some_and(|active| active.key != requested.key);
        let hovered = d.is_hovered(r);
        let accent = if pending {
            GOLD
        } else if hovered {
            TEAL
        } else {
            with_alpha(TEAL, 0.72)
        };

        d.rounded_rect(r.0, r.1, r.2, r.3, RADII.control, BG);
        if hovered {
            d.rounded_rect(
                r.0,
                r.1,
                r.2,
                r.3,
                RADII.control,
                with_alpha(TEXT, if d.light { 0.06 } else { 0.045 }),
            );
        }
        d.outline_rounded(
            r.0,
            r.1,
            r.2,
            r.3,
            RADII.control,
            if hovered {
                with_alpha(if pending { GOLD } else { TEAL }, 0.45)
            } else {
                LINE
            },
            1.0,
        );
        Self::paint_curved_underline(d, r, RADII.control, accent, hovered);

        let pencil_r = (r.0 + r.2 - 28.0, r.1 + 7.0, 22.0, 22.0);
        let text_max_w = r.2 - 36.0;
        if let Some(active) = active.filter(|_| pending) {
            d.with_label_font(|d| {
                d.text(r.0 + 11.0, r.1 + 14.0, "LINK", 9.0, MUTED);
                let act = d.fit_text(&active.label, text_max_w - 48.0, 11.0);
                d.text(r.0 + 54.0, r.1 + 14.0, &act, 11.0, TEXT);
                d.text(r.0 + 11.0, r.1 + 28.0, "PENDING", 9.0, GOLD);
                let req = d.fit_text(&requested.label, text_max_w - 58.0, 11.0);
                d.text(r.0 + 62.0, r.1 + 28.0, &req, 11.0, GOLD);
            });
        } else {
            let cy = r.1 + r.3 * 0.5;
            d.with_label_font(|d| {
                d.text_middle(r.0 + 12.0, cy, "LINK GROUP", 10.0, MUTED);
                let label_w = d.text_width("LINK GROUP", 10.0);
                let value_x = r.0 + 12.0 + label_w + 10.0;
                let value_w = (pencil_r.0 - 6.0 - value_x).max(24.0);
                let value = d.fit_text(&requested.label, value_w, 12.0);
                d.text_middle(value_x, cy, &value, 12.0, TEXT);
            });
        }

        // Edit affordance: subtle at rest, clearly revealed & accented on hover.
        if hovered {
            d.rounded_rect(
                pencil_r.0,
                pencil_r.1,
                pencil_r.2,
                pencil_r.3,
                4.0,
                with_alpha(if pending { GOLD } else { TEAL }, 0.16),
            );
        }
        Self::paint_pencil_icon(
            d,
            pencil_r.0 + pencil_r.2 * 0.5,
            pencil_r.1 + pencil_r.3 * 0.5,
            1.0,
            if hovered {
                if pending { GOLD } else { TEAL }
            } else {
                with_alpha(MUTED, 0.42)
            },
        );
    }

    fn paint_shadow(d: &mut Draw, r: Rect, radius: f32) {
        d.with_raw_colors(|d| {
            d.rounded_rect(
                r.0 - 1.0,
                r.1 + 3.0,
                r.2 + 2.0,
                r.3 + 2.0,
                radius + 1.0,
                with_alpha(SCRIM, if d.light { 0.18 } else { 0.45 }),
            );
        });
    }

    pub(super) fn paint(&self, d: &mut Draw) {
        self.paint_at(d, Instant::now());
    }

    pub(super) fn paint_at(&self, d: &mut Draw, frame_time: Instant) {
        d.hover = if self.drag.is_none() && self.edit.is_none() {
            self.hover
        } else {
            None
        };
        let p = &self.network.params;
        d.editor_header(SIZE.0, HEADER_H, "AUTOMIXER", MARGIN, true);
        d.appearance_button(THEME, prefs().label());
        d.fullscreen_button(FULLSCREEN, &self.params.editor_state);

        let monitor = self.network.monitor(self.network.now_ms());
        let mut slots = [0usize; CAPACITY];
        let registered = Self::collect_slots(&self.network, &mut slots);
        let pages = Self::page_count(registered);
        let page = self.page.min(pages - 1);
        if pages > 1 {
            Self::paint_page_button(d, PAGE_PREV, false, page > 0);
            Self::paint_page_button(d, PAGE_NEXT, true, page + 1 < pages);
            d.text_centered(
                (PAGE_PREV.0 + PAGE_PREV.2 + PAGE_NEXT.0) * 0.5,
                36.0,
                &format!("{} / {pages}", page + 1),
                12.0,
                TEXT,
            );
        }

        let conflicts = self.network.conflict_mask();
        self.paint_status(
            d,
            monitor.chorus,
            registered,
            monitor.voice_active,
            monitor.members,
            conflicts,
        );
        self.paint_link_group(d);

        self.paint_module(d, GAIN_MODULE, "GAIN", self.gain_bypassed(), |view, d| {
            view.paint_control(d, Control::Strength, Self::strength_rect(), "STRENGTH");
        });
        self.paint_module(
            d,
            SPECTRAL_MODULE,
            "SPECTRAL",
            !self.spectral(),
            |view, d| {
                view.paint_control(
                    d,
                    Control::SpectralAmount,
                    Self::spectral_control_rect(0),
                    "DUCK AMOUNT",
                );
                view.paint_control(
                    d,
                    Control::SpectralCut,
                    Self::spectral_control_rect(1),
                    "MAX CUT",
                );
            },
        );
        let audition = self.spectral() && p.spectral_audition.load(Ordering::Relaxed);
        let audition_label = if audition {
            "AUDITION · DRY"
        } else {
            "AUDITION"
        };
        if self.spectral() {
            d.button_tinted(SPECTRAL_AUDITION, audition_label, audition, TEAL);
        }

        let now = self.network.now_ms();
        let spectral = self.spectral();
        let strips = self.page_strips();
        let mut bypass_buttons = [None; PER_PAGE];
        // Suppress hover highlights on strip elements hidden under an open popover or menu.
        let base_hover = d.hover;
        let strip_hover = base_hover.filter(|&pt| {
            !self.setup_contains(pt)
                && !self.active_menu_body().is_some_and(|body| inside(pt, body))
        });
        d.hover = strip_hover;

        for (column, (slot_index, r)) in strips.iter().enumerate() {
            let slot = &self.network.slots[slot_index];
            let owner = slot.owner.load(Ordering::Acquire);
            let params = slot.editor_params(owner);
            let strip_bypassed = params
                .as_ref()
                .is_some_and(|params| params.strip_bypassed());
            let host_bypassed = params.as_ref().is_some_and(|params| params.bypass.value());
            let mic = slot.mic.load(Ordering::Acquire).min(CAPACITY - 1);
            let labels = slot
                .labels
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            let local = Some(slot_index) == self.local_slot;
            let conflicted = conflicts & (1 << mic) != 0;
            let updated = slot.updated_ms.load(Ordering::Relaxed);
            let fresh = updated != 0 && now.saturating_sub(updated) < 750;
            let border = if conflicted {
                GOLD
            } else if local {
                with_alpha(TEAL, 0.72)
            } else {
                LINE
            };
            d.panel(r, PANEL, border);

            let layout = StripLayout::new(r);
            let name = self.display_name(mic, labels.name.as_deref());
            let center = r.0 + r.2 * 0.5;
            d.with_label_font(|d| {
                d.text_middle(
                    layout.mic_label.0,
                    layout.mic_label.1 + layout.mic_label.3 * 0.5,
                    &format!("{} {:02}", if local { "THIS MIC" } else { "MIC" }, mic + 1),
                    9.5,
                    if local { TEAL } else { MUTED },
                );
            });
            if params.is_some() {
                bypass_buttons[column] = Some(BypassButton {
                    slot: slot_index,
                    owner,
                    rect: layout.bypass,
                });
            }
            Self::paint_strip_bypass(d, layout.bypass, strip_bypassed);

            let name_hovered = d.is_hovered(layout.name);
            let lines = name_lines(&name);
            let name_y = if lines[1].is_empty() {
                layout.name.1 + 22.0
            } else {
                layout.name.1 + 14.0
            };
            d.with_label_font(|d| {
                d.text_centered(center, name_y, &lines[0], 13.0, TEXT);
                if !lines[1].is_empty() {
                    d.text_centered(center, layout.name.1 + 30.0, &lines[1], 13.0, TEXT);
                }
            });
            if name_hovered {
                Self::paint_pencil_icon(
                    d,
                    layout.name.0 + layout.name.2 - 8.0,
                    layout.name.1 + 10.0,
                    0.78,
                    with_alpha(TEXT, 0.7),
                );
            }

            let state = slot.state.load(Ordering::Relaxed);
            let has_meter = fresh && state != network::WAITING;
            let meta = if host_bypassed {
                Some(("HOST BYPASS", GOLD))
            } else if conflicted {
                Some(("ID CONFLICT", GOLD))
            } else if strip_bypassed {
                Some(("BYPASSED", GOLD))
            } else if !has_meter {
                Some(("NO METER DATA", MUTED))
            } else {
                None
            };
            if let Some((text, color)) = meta {
                d.text_centered(center, layout.meta.1 + 11.0, text, 9.5, color);
            } else if let Some(input) = &labels.input {
                d.text_centered(
                    center,
                    layout.meta.1 + 11.0,
                    &format!("INPUT {:02}", input.first_channel + 1),
                    9.5,
                    MUTED,
                );
            }

            d.line(
                r.0 + 10.0,
                layout.eq_blend.1 - 5.0,
                r.0 + r.2 - 10.0,
                layout.eq_blend.1 - 5.0,
                with_alpha(LINE, 0.7),
                1.0,
            );

            let input = if has_meter {
                slot.input_db.load(Ordering::Relaxed)
            } else {
                -120.0
            };
            let output = if has_meter {
                slot.output_db.load(Ordering::Relaxed)
            } else {
                -120.0
            };
            let gr = if has_meter {
                slot.reduction_db.load(Ordering::Relaxed)
            } else {
                0.0
            };
            let gr_norm = (gr / 24.0).clamp(0.0, 1.0);
            let spectral_off = !spectral;
            Self::paint_dimmed(d, spectral_off, layout.eq_blend, RADII.control, |d| {
                self.paint_eq_blend(d, mic, layout.eq_blend);
            });
            if spectral {
                self.paint_spectrum(d, slot, layout.spectrum(), has_meter);
            }

            let meters = layout.meter_rect(spectral);
            let bar_top = meters.1 + 16.0;
            let bar_bottom = meters.1 + meters.3 - 16.0;
            let bar_h = (bar_bottom - bar_top).max(24.0);
            for (col_idx, label, value, normalized, color) in [
                (
                    0,
                    "IN",
                    input,
                    ((input + 60.0) / 60.0).clamp(0.0, 1.0),
                    MUTED,
                ),
                (
                    1,
                    "OUT",
                    output,
                    ((output + 60.0) / 60.0).clamp(0.0, 1.0),
                    TEAL,
                ),
                (2, "GR", gr, gr_norm, GOLD),
            ] {
                let x = meters.0 + meters.2 * ((col_idx as f32 + 0.5) / 3.0);
                d.text_centered(x, meters.1 + 10.0, label, 9.0, MUTED);
                d.vertical_meter(
                    (x - 6.0, bar_top, 12.0, bar_h),
                    normalized,
                    col_idx == 2,
                    LINE,
                    color,
                );
                let readout = if has_meter {
                    format!("{:.0}", value.max(-99.0))
                } else {
                    "–".into()
                };
                d.text_centered(
                    x,
                    bar_bottom + 12.0,
                    &readout,
                    10.0,
                    if has_meter { color } else { MUTED },
                );
            }

            let group = p.mics[mic].group.value();
            let voice = group == MicGroup::Voice;
            if voice && p.assist.value() > 0.0 && !strip_bypassed && !host_bypassed {
                let speech = if !has_meter || !slot.vad_ready.load(Ordering::Relaxed) {
                    "SPEECH WAIT".into()
                } else {
                    format!(
                        "SPEECH {:3.0}%",
                        slot.speech.load(Ordering::Relaxed) * 100.0
                    )
                };
                d.text_centered(
                    center,
                    layout.speech.1 + layout.speech.3 * 0.5 + 3.5,
                    &speech,
                    9.5,
                    TEAL,
                );
            }

            // Channel Type icon dropdown trigger.
            let group_open = matches!(self.menu, Some(OpenMenu::Group { mic: m }) if m == mic);
            let group_accent = if voice { TEAL } else { GOLD };
            Self::paint_dropdown_surface(d, layout.group, group_open, group_accent);
            let gcy = layout.group.1 + layout.group.3 * 0.5;
            Self::paint_group_icon(d, group, layout.group.0 + 13.0, gcy, group_accent);
            let group_label = match group {
                MicGroup::Voice => "Voice",
                MicGroup::Other => "Other",
                MicGroup::Drums => "Drums",
            };
            d.with_label_font(|d| {
                d.text_middle(
                    layout.group.0 + 25.0,
                    gcy,
                    group_label,
                    11.5,
                    if group_open { group_accent } else { TEXT },
                );
            });
            Self::paint_chevron(
                d,
                layout.group.0 + layout.group.2 - 10.0,
                gcy,
                group_open,
                if group_open { group_accent } else { MUTED },
            );

            // MIDI channel / CC dropdown trigger.
            let mapping = &p.mics[mic];
            let midi_open = matches!(self.menu, Some(OpenMenu::Midi { mic: m, .. }) if m == mic);
            let midi_active = mapping.midi_channel.value() != 0;
            Self::paint_dropdown_surface(d, layout.midi, midi_open, TEAL);
            let mcy = layout.midi.1 + layout.midi.3 * 0.5;
            let midi_label = if !midi_active {
                "MIDI OFF".to_string()
            } else {
                format!(
                    "CH {} · CC {}",
                    mapping.midi_channel.value(),
                    mapping.midi_cc.value()
                )
            };
            d.text_middle(
                layout.midi.0 + 8.0,
                mcy,
                &midi_label,
                10.0,
                if midi_open {
                    TEAL
                } else if midi_active {
                    TEXT
                } else {
                    MUTED
                },
            );
            Self::paint_chevron(
                d,
                layout.midi.0 + layout.midi.2 - 10.0,
                mcy,
                midi_open,
                if midi_open { TEAL } else { MUTED },
            );

            let gain_off = self.gain_bypassed();
            Self::paint_dimmed(d, gain_off, layout.weight, RADII.control, |d| {
                self.paint_control(d, Control::Weight(mic), layout.weight, "GAIN");
            });
            Self::paint_dimmed(
                d,
                spectral_off,
                layout.spectral_weight,
                RADII.control,
                |d| {
                    self.paint_control(
                        d,
                        Control::SpectralWeight(mic),
                        layout.spectral_weight,
                        "SPECTRAL",
                    );
                },
            );
        }
        self.bypass_buttons.set(bypass_buttons);

        let pull_hint = if spectral {
            self.paint_pulls(d, &strips, now, conflicts, frame_time)
        } else {
            self.pull_motion.set(PullMotion::default());
            None
        };
        if registered == 0 {
            d.text(MARGIN + 16.0, STRIPS_TOP + 36.0, "NO INSTANCES", 14.0, MUTED);
        }

        // Restore full hover for anchored popovers and dropdown menus.
        d.hover = base_hover;
        if self.setup_open {
            self.paint_setup_popover(d);
        }

        d.line(
            TOOLTIP_RECT.0,
            TOOLTIP_RECT.1,
            TOOLTIP_RECT.0 + TOOLTIP_RECT.2,
            TOOLTIP_RECT.1,
            LINE,
            1.0,
        );
        d.bottom_tooltip(
            TOOLTIP_RECT,
            pull_hint.as_deref().unwrap_or_else(|| self.tooltip()),
            MUTED,
        );

        match self.menu {
            Some(OpenMenu::Midi { mic, scroll }) => self.paint_midi_menu(d, mic, scroll),
            Some(OpenMenu::Group { mic }) => self.paint_group_menu(d, mic),
            None => {}
        }
        if let Some(edit) = &self.edit {
            d.value_edit(edit, GOLD);
        }
    }

    fn paint_setup_popover(&self, d: &mut Draw) {
        let spectral = self.spectral_setup;
        let pop = Self::setup_popover_rect(spectral);
        let setup_bypassed = if spectral {
            !self.spectral()
        } else {
            self.gain_bypassed()
        };
        let accent = if spectral { TEAL } else { GOLD };

        Self::paint_shadow(d, pop, RADII.panel);
        d.panel(pop, PANEL, with_alpha(accent, 0.55));

        // Upward pointer notch aligned with the parent module's gear button.
        let module = if spectral {
            SPECTRAL_MODULE
        } else {
            GAIN_MODULE
        };
        let cog = Self::module_cog(module);
        let cx = cog.0 + cog.2 * 0.5;
        d.fill_poly(
            &[
                (cx - 7.0, pop.1 + 1.0),
                (cx, pop.1 - 5.5),
                (cx + 7.0, pop.1 + 1.0),
            ],
            PANEL,
        );
        d.poly(
            &[
                (cx - 7.0, pop.1 + 0.5),
                (cx, pop.1 - 5.5),
                (cx + 7.0, pop.1 + 0.5),
            ],
            with_alpha(accent, 0.55),
            1.0,
        );

        d.with_label_font(|d| {
            d.text_middle(
                pop.0 + 16.0,
                pop.1 + 18.0,
                if spectral {
                    "SPECTRAL SETTINGS"
                } else {
                    "GAIN SETTINGS"
                },
                10.5,
                accent,
            );
        });
        let close = Self::setup_close_rect(spectral);
        let close_hover = d.is_hovered(close);
        if close_hover {
            d.rounded_rect(
                close.0,
                close.1,
                close.2,
                close.3,
                RADII.control,
                with_alpha(TEXT, 0.08),
            );
        }
        d.close_icon(
            close.0 + close.2 * 0.5,
            close.1 + close.3 * 0.5,
            if close_hover { TEXT } else { MUTED },
        );

        let saved_dim = d.dimmed;
        d.dimmed = saved_dim || setup_bypassed;
        for (index, &id) in self.setup().iter().enumerate() {
            let label = match id {
                Control::Voices => "CHORUS ABOVE",
                Control::Threshold => "THRESHOLD",
                Control::Hold => "HOLD",
                Control::Fade => "FADE",
                Control::Assist => "VOICE ASSIST",
                Control::Low => "LOW FREQ",
                Control::High => "HIGH FREQ",
                Control::Attack => "ATTACK",
                Control::Release => "RELEASE",
                _ => "SMOOTHING",
            };
            self.paint_control(d, id, Self::setup_control_rect(spectral, index), label);
        }
        d.dimmed = saved_dim;
        if setup_bypassed {
            d.rounded_rect(
                pop.0,
                pop.1 + 32.0,
                pop.2,
                pop.3 - 32.0,
                RADII.panel,
                with_alpha(BG, 0.45),
            );
        }
    }

    fn paint_dimmed(
        d: &mut Draw,
        bypassed: bool,
        rect: Rect,
        radius: f32,
        draw: impl FnOnce(&mut Draw),
    ) {
        let saved = d.dimmed;
        d.dimmed = saved || bypassed;
        draw(d);
        d.dimmed = saved;
        if bypassed {
            d.rounded_rect(rect.0, rect.1, rect.2, rect.3, radius, with_alpha(BG, 0.45));
        }
    }

    fn paint_module(
        &self,
        d: &mut Draw,
        rect: Rect,
        title: &str,
        bypassed: bool,
        draw_body: impl FnOnce(&Self, &mut Draw),
    ) {
        d.panel(rect, PANEL, LINE);
        let spectral_module = rect == SPECTRAL_MODULE;
        let cog_open = self.setup_open && self.spectral_setup == spectral_module;
        Self::paint_dimmed(d, bypassed, rect, RADII.panel, |d| {
            draw_body(self, d);
            self.paint_cog(
                d,
                Self::module_cog(rect),
                cog_open,
                if spectral_module { TEAL } else { GOLD },
            );
        });
        let power = Self::module_power(rect);
        d.bypass_button(power, bypassed, TEAL, d.is_hovered(power), 0.0);
        d.with_label_font(|d| d.text(rect.0 + 48.0, rect.1 + 30.0, title, 16.0, TEXT));
    }

    fn paint_cog(&self, d: &mut Draw, rect: Rect, open: bool, accent: Color) {
        let hovered = d.is_hovered(rect);
        d.button_surface(rect, accent, open as u8 as f32, hovered as u8 as f32, 0.0);
        let cx = rect.0 + rect.2 * 0.5;
        let cy = rect.1 + rect.3 * 0.5;
        if open {
            d.close_icon(cx, cy, accent);
        } else {
            d.cog_icon(cx, cy, if hovered { TEXT } else { MUTED });
        }
    }

    fn paint_eq_blend(&self, d: &mut Draw, mic: usize, rect: Rect) {
        let id = Control::SpectralBlend(mic);
        let normalized = self.normalized(id);
        let value = format!("{:.0}%", self.network.params.mics[mic].eq_blend.value());
        d.rounded_rect(
            rect.0,
            rect.1,
            rect.2,
            rect.3,
            RADII.control,
            with_alpha(PANEL, 225.0 / 255.0),
        );
        d.outline_rounded(
            rect.0,
            rect.1,
            rect.2,
            rect.3,
            RADII.control,
            Color {
                r: (LINE.r + GOLD.r * 0.25).min(1.0),
                g: (LINE.g + GOLD.g * 0.25).min(1.0),
                b: (LINE.b + GOLD.b * 0.25).min(1.0),
                a: 1.0,
            },
            1.0,
        );
        d.with_label_font(|d| {
            d.text(rect.0 + 7.0, rect.1 + 15.0, "EQ BLEND", 8.5, MUTED);
        });
        d.text_right(rect.0 + rect.2 - 7.0, rect.1 + 15.0, &value, 10.0, TEXT);

        let bx = rect.0 + 7.0;
        let bw = rect.2 - 14.0;
        let by = rect.1 + 26.0;
        let bh = 13.0;
        d.rounded_rect(bx, by, bw, bh, 2.0, LINE);
        let n = normalized.clamp(0.0, 1.0);
        let center = bx + bw * 0.5;
        let pos = bx + bw * n;
        if (n - 0.5).abs() > 0.002 {
            let (fx, fw) = if n >= 0.5 {
                (center, pos - center)
            } else {
                (pos, center - pos)
            };
            d.rounded_rect(fx, by, fw.max(1.5), bh, 2.0, GOLD);
        }
        d.rect(center - 0.5, by, 1.0, bh, MUTED);

        let val_rect = Self::value_rect(id, rect);
        if d.is_hovered(val_rect) {
            d.value_underline(val_rect, rect.1 + 15.0, GOLD);
        }
    }

    fn paint_spectrum(&self, d: &mut Draw, slot: &network::Slot, bounds: Rect, has_meter: bool) {
        let snapshot = has_meter.then(|| slot.spectrum.read_cut()).flatten();
        let (left, top, width, height) = bounds;
        d.rounded_rect(left, top, width, height, RADII.control, BG);
        for frac in [0.25_f32, 0.5, 0.75] {
            let y = top + height * frac;
            d.line(
                left + 2.0,
                y,
                left + width - 2.0,
                y,
                with_alpha(LINE, 0.55),
                0.8,
            );
        }
        d.outline_rounded(left, top, width, height, RADII.control, LINE, 1.0);
        let Some((cut, peak)) = snapshot else {
            d.text_centered(
                left + width * 0.5,
                top + height * 0.5 + 3.0,
                "NO CUT DATA",
                9.0,
                MUTED,
            );
            return;
        };
        let points: [(f32, f32); crate::spectral::BANDS] =
            std::array::from_fn(|i| pulls::cut_point(bounds, i, cut[i]));
        // Soft downward fill from 0 dB top baseline to the gold spectral cut curve.
        let mut fill_pts = Vec::with_capacity(crate::spectral::BANDS + 2);
        fill_pts.push((points[0].0, top + 1.0));
        fill_pts.extend_from_slice(&points);
        fill_pts.push((points[crate::spectral::BANDS - 1].0, top + 1.0));
        d.fill_poly(&fill_pts, with_alpha(GOLD, 0.14));
        d.poly(&points, GOLD, 1.5);
        d.text(
            left + 6.0,
            top + height - 6.0,
            &format!("CUT {:.1} dB", peak.abs()),
            9.0,
            GOLD,
        );
    }

    fn paint_status(
        &self,
        d: &mut Draw,
        chorus: f32,
        registered: usize,
        active: usize,
        members: usize,
        conflicts: u64,
    ) {
        let rect = STATUS;
        let gain_live = !self.gain_bypassed() && self.network.params.strength.value() > 0.0;
        let spectral = self.spectral();
        let (title, color) = if self.local_slot.is_none() {
            ("CAPACITY REACHED · 64 MAX".to_string(), GOLD)
        } else if conflicts != 0 {
            ("MIC ID CONFLICT · CHECK IDS".to_string(), GOLD)
        } else if members == 0 {
            ("NO MICS IN MIX".to_string(), GOLD)
        } else if spectral
            && self.network.params.spectral_low.value() > self.network.params.spectral_high.value()
        {
            ("LOW > HIGH · CHECK RANGE".to_string(), GOLD)
        } else if chorus > 0.001 && gain_live {
            (
                format!(
                    "CHORUS {:3.0}%{}",
                    chorus * 100.0,
                    if spectral { " + SPECTRAL" } else { "" }
                ),
                TEAL,
            )
        } else if !gain_live && !spectral {
            ("AUTOMIX OFF".to_string(), GOLD)
        } else if !gain_live {
            ("SPECTRAL ONLY".to_string(), GOLD)
        } else if spectral {
            ("GAIN + SPECTRAL".to_string(), TEAL)
        } else {
            ("GAIN SHARING".to_string(), TEAL)
        };
        d.text(rect.0, rect.1 + 15.0, &title, 12.5, color);
        d.text(
            rect.0,
            rect.1 + 33.0,
            &format!("{registered} LINKED · {members} IN MIX · {active} VOICE ACTIVE"),
            10.5,
            MUTED,
        );
    }

    fn paint_group_menu(&self, d: &mut Draw, mic: usize) {
        let Some(body) = self.group_menu_body() else {
            return;
        };
        let current = self.network.params.mics[mic].group.value();
        Self::paint_shadow(d, body, RADII.control);
        d.rounded_rect(body.0, body.1, body.2, body.3, RADII.control, PANEL);
        d.outline_rounded(body.0, body.1, body.2, body.3, RADII.control, LINE, 1.0);
        for (i, group) in GROUP_CHOICES.into_iter().enumerate() {
            let row = Self::group_menu_row(body, i);
            let hovered = d.is_hovered(row);
            let selected = group == current;
            let accent = if group == MicGroup::Voice {
                TEAL
            } else {
                GOLD
            };
            if hovered || selected {
                d.rounded_rect(
                    row.0,
                    row.1,
                    row.2,
                    row.3,
                    RADII.control,
                    if hovered { LINE } else { with_alpha(LINE, 0.55) },
                );
            }
            let cy = row.1 + row.3 * 0.5;
            Self::paint_group_icon(
                d,
                group,
                row.0 + 13.0,
                cy,
                if selected || hovered {
                    accent
                } else {
                    with_alpha(accent, 0.65)
                },
            );
            let label = match group {
                MicGroup::Voice => "Voice",
                MicGroup::Other => "Other",
                MicGroup::Drums => "Drums",
            };
            d.with_label_font(|d| {
                d.text_middle(
                    row.0 + 27.0,
                    cy,
                    label,
                    12.0,
                    if selected { accent } else { TEXT },
                );
            });
            if selected {
                d.circle(row.0 + row.2 - 10.0, cy, 2.5, accent, true);
            }
        }
    }

    fn paint_midi_menu(&self, d: &mut Draw, mic_index: usize, scroll: i32) {
        let Some(body) = self.midi_menu_body() else {
            return;
        };
        Self::paint_shadow(d, body, RADII.control);
        d.rounded_rect(body.0, body.1, body.2, body.3, RADII.control, PANEL);
        d.outline_rounded(body.0, body.1, body.2, body.3, RADII.control, LINE, 1.0);
        d.text(body.0 + 12.0, body.1 + 18.0, "CHANNEL", 10.0, MUTED);
        d.text(body.0 + 136.0, body.1 + 18.0, "WEIGHT CC", 10.0, MUTED);
        let mic = &self.network.params.mics[mic_index];
        for row in 0..CHANNELS {
            for column in 0..2 {
                let index = if column == 0 { row } else { scroll + row };
                let current = if column == 0 {
                    mic.midi_channel.value()
                } else {
                    mic.midi_cc.value()
                };
                let item = Self::menu_row(body, column, row);
                if d.is_hovered(item) || index == current {
                    d.rounded_rect(item.0, item.1, item.2, item.3, 3.0, LINE);
                }
                let label = if column == 0 {
                    channel_label(index)
                } else {
                    format!("CC {index}")
                };
                d.text_middle(
                    item.0 + 10.0,
                    item.1 + item.3 * 0.5,
                    &label,
                    12.0,
                    if index == current { TEAL } else { TEXT },
                );
            }
        }
    }

    fn paint_control(&self, d: &mut Draw, id: Control, rect: Rect, label: &str) {
        let normalized = self.normalized(id);
        let value = if id == Control::Voices && self.network.params.voices.value() == 0 {
            "OFF".to_string()
        } else {
            self.parameter(id).text(
                normalized,
                !matches!(id, Control::Weight(_) | Control::SpectralWeight(_)),
            )
        };
        if matches!(id, Control::Weight(_) | Control::SpectralWeight(_)) {
            let layout = KnobLayout::new(rect);
            d.knob_with_layout_bipolar(&layout, label, &value, normalized, GOLD, false);
            if d.is_hovered(Self::value_rect(id, rect)) {
                d.value_underline(Self::value_rect(id, rect), layout.value_y, GOLD);
            }
            return;
        }
        d.control(
            rect,
            label,
            &value,
            normalized,
            if id == Control::Strength { GOLD } else { TEAL },
        );
        if d.is_hovered(Self::value_rect(id, rect)) {
            d.value_underline(Self::value_rect(id, rect), rect.1 + 18.0, GOLD);
        }
    }

    fn tooltip(&self) -> &'static str {
        if let Some(edit) = &self.edit {
            if edit.invalid {
                return "Invalid value. Enter a number in the control's units; Enter applies, Escape cancels.";
            }
            return match edit.target {
                Target::LinkGroup => "Use the same name on tracks that should link. Blank selects Default. Changes apply when the host next activates or reinitializes this plugin.",
                Target::Name(_) => "Rename this mic (28 characters maximum). Clear the name to follow the host track name. Enter applies; Escape cancels.",
                Target::Parameter(_) => "Type a value in the control's units. Enter applies; Escape cancels.",
            };
        }
        if let Some(menu) = self.menu {
            return match menu {
                OpenMenu::Midi { .. } => "Choose channel and weight CC here. Off disables weight cues. Scroll for more CCs; click outside to close. CC values: 0 = -12 dB, 64 = neutral, 127 = +12 dB.",
                OpenMenu::Group { .. } => "Choose Voice, Other, or Drums. Voice shares separately with chorus and voice assist. Other and Drums share one pool; drums respond faster.",
            };
        }
        let Some(point) = self.hover else {
            return "Controls are shared across linked instances. Drag to adjust; click values to type; double-click to reset.";
        };
        if self.setup_open && inside(point, Self::setup_close_rect(self.spectral_setup)) {
            return "Close settings panel.";
        }
        if inside(point, LINK_GROUP) {
            return "Click to rename this microphone’s link group. A pending change applies when the host next activates or reinitializes this plugin.";
        }
        if self.spectral() && inside(point, SPECTRAL_AUDITION) {
            return "Compare ducking and EQ with latency-matched dry audio across this group. Broadband gain sharing continues.";
        }
        if inside(point, Self::module_power(GAIN_MODULE)) {
            return "Bypass gain sharing for every linked track. Broadband gain fades to unity. Spectral ducking and EQ stay independent. Click again to resume.";
        }
        if inside(point, Self::module_power(SPECTRAL_MODULE)) {
            return "Bypass spectral ducking and EQ for every linked track. Restores zero latency; switch while stopped. Gain sharing stays active. Click again to resume.";
        }
        if inside(point, Self::module_cog(SPECTRAL_MODULE)) {
            return "Open spectral frequency range, attack, release and smoothing settings. Gain sharing stays active.";
        }
        if inside(point, Self::module_cog(GAIN_MODULE)) {
            return "Open gain-sharing chorus and activity detection settings. These also apply when spectral processing is on.";
        }
        if inside(point, FULLSCREEN) {
            return pleasant_ui::editor::FULLSCREEN_HELP;
        }
        if inside(point, THEME) {
            return "Cycle Dark, Light, and Auto appearance.";
        }
        if self.page_count_now() > 1 && (inside(point, PAGE_PREV) || inside(point, PAGE_NEXT)) {
            return "Browse the linked microphone strips.";
        }
        if inside(point, STATUS) {
            if self.local_slot.is_none() {
                return "Capacity reached: 64 linked instances maximum per group.";
            }
            if self.network.conflict_mask() != 0 {
                return "Mic ID conflict: duplicate IDs pass audio at unity and are excluded from sharing. Assign a unique mic ID in each affected instance’s host parameters.";
            }
            if self.spectral() {
                if self.network.params.spectral_low.value()
                    > self.network.params.spectral_high.value()
                {
                    return "Low is above High: no spectral cuts or EQ are applied. Correct the range in spectral settings. Gain sharing continues; FFT delay remains.";
                }
                return "Gain sharing and spectral processing run together. SPECTRAL ONLY means gain sharing is bypassed or Strength is zero. IN MIX includes silent tracks; VOICE ACTIVE drives chorus.";
            }
            return "LINKED includes idle instances. VOICE ACTIVE counts microphones above threshold, not distinct speakers. Bleed can trigger chorus.";
        }
        if let Some((id, _)) = self.placed_control_at(point) {
            if !self.control_enabled(id) {
                return if Self::gain_control(id) {
                    "Gain sharing is bypassed. Click the Gain power button to resume. The saved Strength stays in place."
                } else {
                    "Spectral processing is bypassed. Click the Spectral power button to resume. Enabling it adds 2048 samples of latency; switch while stopped."
                };
            }
            return match id {
                Control::SpectralBlend(_) => "This track’s EQ, above the spectral graph: positive matches tone, negative separates it; zero is neutral. Up to ±6 dB. Independent of weights and Strength. Requires Spectral on.",
                Control::SpectralCut => "Maximum spectral cut in dB. Only higher Spectral Weights create cuts; equal Spectral Weights never duck each other.",
                Control::Low | Control::High => "Frequency range for ducking and EQ Blend. Low above High leaves no affected frequencies. FFT delay remains.",
                Control::Attack => "How quickly spectral cuts engage, in addition to FFT analysis time.",
                Control::Release => "Recovery time for ducking. Also sets EQ response, with a 100 ms minimum; Drums use faster high-band timing.",
                Control::Smooth => "Blend adjacent bands for smoother ducking and EQ Blend curves.",
                Control::SpectralAmount => "Depth of spectral cuts across all tracks. Zero disables ducking after release; EQ Blend remains active and FFT latency remains.",
                Control::SpectralWeight(_) => "Spectral weight knob: higher priorities duck lower ones in overlapping bands. Equal weights add no cuts. Independent of the Gain knob and MIDI. Requires Spectral on.",
                Control::Strength => "Blends gain-sharing reduction from none to the full uncapped share. 0% is unity. 100% applies the whole reduction, including chorus. No separate maximum.",
                Control::Voices => "Chorus opens active Voice mics when their count exceeds this value: 3 means 4 or more. Quiet voices keep their share. Zero disables chorus.",
                Control::Threshold => "Activity threshold before weighting, not a noise gate. Uses 3 dB hysteresis and 20 ms onset confirmation; Drums skip onset confirmation.",
                Control::Hold => "Activity hold plus chorus return hold; the delays add together. Drums use a fixed 20 ms activity hold.",
                Control::Fade => "Fade time for Strength and for voice chorus transitions. Active voice mics open; quiet voice mics keep their share.",
                Control::Assist => "Voice group only. Speech confidence lowers that mic's activity threshold by up to 6 dB. 0% disables it. Other mics use the plain threshold.",
                Control::Weight(_) => "Gain weight knob sets gain-sharing priority, not output volume. MIDI cues control this weight only. Editing replaces the cue; Shift drags finely; double-click resets.",
            };
        }
        if !self.setup_contains(point) {
            if self.spectral()
                && self
                    .page_strips()
                    .iter()
                    .any(|(_, rect)| inside(point, StripLayout::new(rect).spectrum()))
            {
                return "Reduction: 40 Hz–20 kHz left to right. Gold: spectral cut only, 0 dB at the top to 24 dB at the bottom, before EQ Blend.";
            }
            for (_, rect) in self.page_strips().iter() {
                let layout = StripLayout::new(rect);
                if inside(point, layout.name) {
                    return "Double-click to rename this mic. Clear the alias to follow the host track name. Names are saved with the project.";
                }
                if inside(point, layout.meta) {
                    return "INPUT is the hardware channel. NO METER DATA means no recent update. For ID conflicts, assign a unique mic ID through each affected instance’s host parameter controls.";
                }
            }
            if self.bypass_at(point).is_some() && self.spectral() {
                return "Power icon toggles bypass; gold means bypassed. Removes influence and releases cuts and EQ. FFT delay remains. Clear HOST BYPASS in the DAW.";
            }
            if self.bypass_at(point).is_some() {
                return "Power icon toggles strip bypass; gold means bypassed. Fades to unity and leaves sharing and chorus. Clear HOST BYPASS in the DAW to resume.";
            }
            if self.group_at(point).is_some() {
                return "Choose channel type: Voice, Other, or Drums. Voice shares separately with chorus and voice assist. Other and Drums share one pool; drums respond faster.";
            }
            if self.speech_at(point) {
                return "Speech confidence for this Voice microphone. Voice Assist lowers its activity threshold by up to 6 dB. WAIT means the detector has no result yet.";
            }
            if self.midi_at(point).is_some() {
                return "MIDI weight assignment for this track. Open to choose both channel and CC; Off disables MIDI cues.";
            }
        }
        if self.spectral() {
            "IN / OUT: RMS dBFS. GR: broadband gain-sharing reduction. The gold graph and its peak show spectral ducking before EQ. LINKED includes idle tracks."
        } else {
            "IN / OUT: RMS dBFS. GR: applied reduction, shown on a fixed 0–24 dB scale. Voice shares separately; Other and Drums share together. Spectral is bypassed."
        }
    }
}
