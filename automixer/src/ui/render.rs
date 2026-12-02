//! Canvas painting and tooltip copy for the Automixer editor.
use super::{layout::*, *};
use pleasant_ui::theme::RADII;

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

    fn paint_bypass(d: &mut Draw, rect: Rect, pressed: bool) {
        let hovered = d.is_hovered(rect);
        let color = if pressed {
            GOLD
        } else if hovered {
            TEXT
        } else {
            MUTED
        };
        if pressed || hovered {
            d.button_surface(rect, GOLD, pressed as u8 as f32, hovered as u8 as f32, 0.0);
        }
        d.power_icon(rect.0 + rect.2 * 0.5, rect.1 + rect.3 * 0.5, color);
    }

    fn paint_page_button(d: &mut Draw, rect: Rect, forward: bool, enabled: bool) {
        let x = rect.0 + rect.2 * 0.5;
        let y = rect.1 + rect.3 * 0.5 - 1.0;
        let direction = if forward { 1.0 } else { -1.0 };
        if enabled {
            d.button_surface(rect, TEXT, 0.0, d.is_hovered(rect) as u8 as f32, 0.0);
        }
        d.poly(
            &[
                (x - 2.0 * direction, y - 5.0),
                (x + 3.0 * direction, y),
                (x - 2.0 * direction, y + 5.0),
            ],
            if enabled { TEXT } else { MUTED },
            1.5,
        );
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
        d.editor_header(SIZE.0, HEADER_H, "AUTOMIXER", 32.0, false);
        d.appearance_button(THEME, prefs().label());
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
        self.paint_status(
            d,
            monitor.chorus,
            registered,
            monitor.voice_active,
            monitor.members,
        );
        self.paint_module(d, GAIN_MODULE, "GAIN", self.gain_bypassed(), |view, d| {
            view.paint_control(d, Control::Strength, Self::strength_rect(), "STRENGTH");
        });
        let requested = self.params.requested_group();
        let membership = self.params.membership.load();
        let active = membership.as_ref().map(|member| &member.name);
        let pending = active.is_some_and(|active| active.key != requested.key);
        let color = if pending { GOLD } else { TEXT };
        if let Some(active) = active.filter(|_| pending) {
            d.button(LINK_GROUP, "", true, color);
            d.text(
                LINK_GROUP.0 + 9.0,
                LINK_GROUP.1 + 14.0,
                &format!("LINK GROUP  {}", active.label),
                10.0,
                TEXT,
            );
            d.text(
                LINK_GROUP.0 + 9.0,
                LINK_GROUP.1 + 29.0,
                &format!("PENDING  {}", requested.label),
                10.0,
                GOLD,
            );
        } else {
            d.button(
                LINK_GROUP,
                &format!("LINK GROUP  {}", requested.label),
                true,
                color,
            );
        }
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
            d.button(SPECTRAL_AUDITION, audition_label, audition, TEAL);
        }
        let now = self.network.now_ms();
        let conflicts = self.network.conflict_mask();
        let spectral = self.spectral();
        let strips = self.page_strips();
        let mut bypass_buttons = [None; PER_PAGE];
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
            let updated = slot.updated_ms.load(Ordering::Relaxed);
            let fresh = updated != 0 && now.saturating_sub(updated) < 750;
            d.panel(r, PANEL, if self.selected == mic { GOLD } else { LINE });
            let layout = StripLayout::new(r, local);
            let name = self.display_name(mic, labels.name.as_deref());
            let center = r.0 + r.2 * 0.5;
            d.text_centered(
                center,
                layout.mic_label.1 + 12.0,
                &format!("{} {:02}", if local { "THIS MIC" } else { "MIC" }, mic + 1),
                9.0,
                if local { TEAL } else { MUTED },
            );
            let lines = name_lines(&name);
            let name_y = if lines[1].is_empty() {
                layout.name.1 + 22.0
            } else {
                layout.name.1 + 14.0
            };
            d.text_centered(center, name_y, &lines[0], 13.0, TEXT);
            if !lines[1].is_empty() {
                d.text_centered(center, layout.name.1 + 30.0, &lines[1], 13.0, TEXT);
            }
            let state = slot.state.load(Ordering::Relaxed);
            let has_meter = fresh && state != network::WAITING;
            let meta = if host_bypassed {
                Some(("HOST BYPASS", GOLD))
            } else if conflicts & (1 << mic) != 0 {
                Some(("ID CONFLICT", GOLD))
            } else if strip_bypassed {
                Some(("BYPASSED", GOLD))
            } else if !has_meter {
                Some(("NO METER DATA", MUTED))
            } else {
                None
            };
            if let Some((text, color)) = meta {
                d.text_centered(center, layout.meta.1 + 12.0, text, 10.0, color);
            } else if let Some(input) = &labels.input {
                d.text_centered(
                    center,
                    layout.meta.1 + 12.0,
                    &format!("INPUT {:02}", input.first_channel + 1),
                    10.0,
                    MUTED,
                );
            }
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
                self.paint_control(d, Control::SpectralBlend(mic), layout.eq_blend, "EQ BLEND");
            });
            if spectral {
                self.paint_spectrum(d, slot, layout.spectrum(), has_meter);
            }
            let meters = layout.meter_rect(spectral);
            let bar_top = meters.1 + 16.0;
            let bar_bottom = meters.1 + meters.3 - 16.0;
            let bar_h = (bar_bottom - bar_top).max(24.0);
            for (column, label, value, normalized, color) in [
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
                let x = r.0 + 22.0 + column as f32 * 40.0;
                let height = normalized * bar_h;
                d.text_centered(x, meters.1 + 10.0, label, 9.0, MUTED);
                d.rect(x - 6.0, bar_top, 12.0, bar_h, LINE);
                if height > 0.0 {
                    let top = if column == 2 {
                        bar_top
                    } else {
                        bar_top + bar_h - height
                    };
                    d.rect(x - 6.0, top, 12.0, height, color);
                }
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
            let voice = p.mics[mic].is_voice();
            if voice && p.assist.value() > 0.0 && !strip_bypassed && !host_bypassed {
                let speech = if !has_meter || !slot.vad_ready.load(Ordering::Relaxed) {
                    "SPEECH WAIT".into()
                } else {
                    format!(
                        "SPEECH {:3.0}%",
                        slot.speech.load(Ordering::Relaxed) * 100.0
                    )
                };
                d.text_middle(
                    layout.speech.0,
                    layout.speech.1 + layout.speech.3 * 0.5,
                    &speech,
                    10.0,
                    TEAL,
                );
            }
            d.button(
                layout.group,
                match p.mics[mic].group.value() {
                    MicGroup::Voice => "VOICE",
                    MicGroup::Other => "OTHER",
                    MicGroup::Drums => "DRUMS",
                },
                true,
                if voice { TEAL } else { GOLD },
            );
            if params.is_some() {
                bypass_buttons[column] = Some(BypassButton {
                    slot: slot_index,
                    owner,
                    rect: layout.bypass,
                });
            }
            let mapping = &p.mics[mic];
            let midi_label = if mapping.midi_channel.value() == 0 {
                "MIDI OFF ▾".to_string()
            } else {
                format!(
                    "CH {} · CC {} ▾",
                    mapping.midi_channel.value(),
                    mapping.midi_cc.value()
                )
            };
            d.button(layout.midi, &midi_label, true, MUTED);
            Self::paint_bypass(d, layout.bypass, strip_bypassed);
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
            d.text(50.0, self.strips_top() + 40.0, "NO INSTANCES", 14.0, MUTED);
        }
        let labels = self
            .network
            .slots
            .iter()
            .find(|slot| {
                slot.owner.load(Ordering::Acquire) != 0
                    && slot.mic.load(Ordering::Acquire) == self.selected
            })
            .map(|slot| {
                slot.labels
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clone()
            })
            .unwrap_or_default();
        let name = self.display_name(self.selected, labels.name.as_deref());
        d.text(
            32.0,
            776.0,
            &format!(
                "SELECTED  {:02}  {}",
                self.selected + 1,
                name.chars().take(48).collect::<String>()
            ),
            12.0,
            GOLD,
        );
        if self.setup_open {
            let setup_bypassed = if self.spectral_setup {
                !self.spectral()
            } else {
                self.gain_bypassed()
            };
            d.scissor(SETUP_TRAY.0, SETUP_TRAY.1, SETUP_TRAY.2, SETUP_TRAY.3);
            d.offset_x = SETUP_TRAY.2
                * (1.0
                    - pleasant_ui::page_slide::position(
                        0.0,
                        1.0,
                        self.tray_started.elapsed().as_secs_f32(),
                    ));
            d.panel_fill(SETUP_TRAY, PANEL);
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
                self.paint_control(d, id, Self::setup_control_rect(index), label);
            }
            d.dimmed = saved_dim;
            if setup_bypassed {
                d.rounded_rect(
                    SETUP_TRAY.0,
                    SETUP_TRAY.1,
                    SETUP_TRAY.2,
                    SETUP_TRAY.3,
                    RADII.panel,
                    with_alpha(BG, 0.45),
                );
            }
            d.offset_x = 0.0;
            d.reset_scissor();
        }
        let warning = if self.local_slot.is_none() {
            Some("CAPACITY REACHED · 64 INSTANCES MAXIMUM")
        } else if conflicts != 0 {
            Some("MIC ID CONFLICT · DUPLICATE IDS EXCLUDED FROM MIX")
        } else {
            None
        };
        if let Some(warning) = warning {
            d.text(32.0, 906.0, warning, 11.0, GOLD);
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
        self.paint_menu(d);
        if let Some(edit) = &self.edit {
            d.value_edit(edit, GOLD);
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
            self.paint_cog(d, Self::module_cog(rect), cog_open);
        });
        let power = Self::module_power(rect);
        d.bypass_button(power, bypassed, TEAL, d.is_hovered(power), 0.0);
        d.with_label_font(|d| d.text(rect.0 + 48.0, rect.1 + 32.0, title, 16.0, TEXT));
    }

    fn paint_cog(&self, d: &mut Draw, rect: Rect, open: bool) {
        d.button_surface(
            rect,
            TEAL,
            open as u8 as f32,
            d.is_hovered(rect) as u8 as f32,
            0.0,
        );
        if open {
            d.text_centered(
                rect.0 + rect.2 * 0.5,
                rect.1 + rect.3 * 0.5 + 4.0,
                "×",
                18.0,
                TEAL,
            );
        } else {
            d.cog_icon(rect.0 + rect.2 * 0.5, rect.1 + rect.3 * 0.5, MUTED);
        }
    }

    fn paint_spectrum(&self, d: &mut Draw, slot: &network::Slot, bounds: Rect, has_meter: bool) {
        let snapshot = has_meter.then(|| slot.spectrum.read_cut()).flatten();
        let (left, top, width, height) = bounds;
        d.outline(bounds, LINE);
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
        d.poly(&points, GOLD, 1.5);
        d.text(
            left + 5.0,
            top + height - 5.0,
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
    ) {
        let rect = self.status_rect();
        let gain_live = !self.gain_bypassed() && self.network.params.strength.value() > 0.0;
        let spectral = self.spectral();
        let (title, color) = if members == 0 {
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
        d.text(rect.0, rect.1 + 16.0, &title, 13.0, color);
        d.text(
            rect.0,
            rect.1 + 34.0,
            &format!("{registered} LINKED · {members} IN MIX · {active} VOICE ACTIVE"),
            11.0,
            MUTED,
        );
    }

    fn paint_menu(&self, d: &mut Draw) {
        let Some(menu) = &self.menu else {
            return;
        };
        let Some(body) = self.menu_body() else {
            return;
        };
        d.rect(body.0, body.1, body.2, body.3, PANEL);
        d.outline(body, LINE);
        d.text(body.0 + 12.0, body.1 + 18.0, "CHANNEL", 10.0, MUTED);
        d.text(body.0 + 136.0, body.1 + 18.0, "WEIGHT CC", 10.0, MUTED);
        let mic = &self.network.params.mics[menu.mic];
        for row in 0..CHANNELS {
            for column in 0..2 {
                let index = if column == 0 { row } else { menu.scroll + row };
                let current = if column == 0 {
                    mic.midi_channel.value()
                } else {
                    mic.midi_cc.value()
                };
                let item = Self::menu_row(body, column, row);
                if d.hover.is_some_and(|point| inside(point, item)) || index == current {
                    d.rect(item.0, item.1, item.2, item.3, LINE);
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
        } else if let Control::SpectralBlend(mic) = id {
            format!("{:.0}%", self.network.params.mics[mic].eq_blend.value())
        } else {
            self.parameter(id).text(
                normalized,
                !matches!(id, Control::Weight(_) | Control::SpectralWeight(_)),
            )
        };
        if matches!(id, Control::Weight(_) | Control::SpectralWeight(_)) {
            let layout = KnobLayout::new(rect);
            d.knob_with_layout_bipolar(&layout, label, &value, normalized, GOLD, false);
            if self
                .hover
                .is_some_and(|p| inside(p, Self::value_rect(id, rect)))
            {
                d.value_underline(Self::value_rect(id, rect), layout.value_y, GOLD);
            }
            return;
        }
        if matches!(id, Control::SpectralBlend(_)) {
            d.control_bipolar(rect, "", "", normalized, GOLD);
            d.text_centered(rect.0 + rect.2 * 0.5, rect.1 + 11.0, label, 8.0, MUTED);
            d.text_centered(rect.0 + rect.2 * 0.5, rect.1 + 25.0, &value, 11.0, TEXT);
        } else {
            d.control(
                rect,
                label,
                &value,
                normalized,
                if id == Control::Strength { GOLD } else { TEAL },
            );
        }
        if self
            .hover
            .is_some_and(|p| inside(p, Self::value_rect(id, rect)))
        {
            d.value_underline(
                Self::value_rect(id, rect),
                rect.1 + if rect.2 < 125.0 { 26.0 } else { 18.0 },
                GOLD,
            );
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
        if self.menu.is_some() {
            return "Choose channel and weight CC here. Off disables weight cues. Scroll for more CCs; click outside to close. CC values: 0 = -12 dB, 64 = neutral, 127 = +12 dB.";
        }
        let Some(point) = self.hover else {
            return "Controls are shared across linked instances. Drag to adjust; click values to type; double-click to reset.";
        };
        if inside(point, LINK_GROUP) {
            return "Edit this microphone’s link group. A pending change applies when the host next activates or reinitializes this plugin.";
        }
        if self.spectral() && inside(point, SPECTRAL_AUDITION) {
            return "Compare ducking and EQ with latency-matched dry audio across this group. Broadband gain sharing continues.";
        }
        if self.spectral()
            && self
                .page_strips()
                .iter()
                .any(|(_, rect)| inside(point, StripLayout::new(rect, false).spectrum()))
        {
            return "Reduction: 40 Hz–20 kHz left to right. Gold: spectral cut only, 0 dB at the top to 24 dB at the bottom, before EQ Blend.";
        }
        if inside(point, Self::module_power(GAIN_MODULE)) {
            return "Bypass gain sharing for every linked track. Broadband gain fades to unity. Spectral ducking and EQ stay independent. Click again to resume.";
        }
        if inside(point, Self::module_power(SPECTRAL_MODULE)) {
            return "Bypass spectral ducking and EQ for every linked track. Restores zero latency; switch while stopped. Gain sharing stays active. Click again to resume.";
        }
        for (_, rect) in self.page_strips().iter() {
            let layout = StripLayout::new(rect, false);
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
            return "Cycle Voice / Other / Drums. Voice shares separately with chorus and voice assist. Other and Drums share one pool; drums respond faster. All types interact when Spectral is on.";
        }
        if inside(point, THEME) {
            return "Cycle Dark, Light, and Auto appearance.";
        }
        if self.page_count_now() > 1 && (inside(point, PAGE_PREV) || inside(point, PAGE_NEXT)) {
            return "Browse the linked microphone strips.";
        }
        if inside(point, Self::module_cog(SPECTRAL_MODULE)) {
            return "Open spectral frequency range, attack, release and smoothing settings. Gain sharing stays active.";
        }
        if inside(point, Self::module_cog(GAIN_MODULE)) {
            return "Open gain-sharing chorus and activity detection settings. These also apply when spectral processing is on.";
        }
        if inside(point, self.status_rect()) && self.spectral() {
            if self.network.params.spectral_low.value() > self.network.params.spectral_high.value()
            {
                return "Low is above High: no spectral cuts or EQ are applied. Correct the range in spectral settings. Gain sharing continues; FFT delay remains.";
            }
            return "Gain sharing and spectral processing run together. SPECTRAL ONLY means gain sharing is bypassed or Strength is zero. IN MIX includes silent tracks; VOICE ACTIVE drives chorus.";
        }
        if inside(point, self.status_rect()) {
            return "LINKED includes idle instances. VOICE ACTIVE counts microphones above threshold, not distinct speakers. Bleed can trigger chorus.";
        }
        if self.speech_at(point) {
            return "Speech confidence for this Voice microphone. Voice Assist lowers its activity threshold by up to 6 dB. WAIT means the detector has no result yet.";
        }
        if self.midi_at(point).is_some() {
            return "MIDI weight assignment for this track. Open to choose both channel and CC; Off disables MIDI cues.";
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
        if self.spectral() {
            "IN / OUT: RMS dBFS. GR: broadband gain-sharing reduction. The gold graph and its peak show spectral ducking before EQ. LINKED includes idle tracks."
        } else {
            "IN / OUT: RMS dBFS. GR: applied reduction, shown on a fixed 0–24 dB scale. Voice shares separately; Other and Drums share together. Spectral is bypassed."
        }
    }
}
