use super::*;
use crate::input::{FeatureMode, ThruMode};
use crate::ui::tracks::{self, Track};

pub(super) fn meter(d: &mut Draw, x: f32, y: f32, w: f32, peak: f32, c: Ink) {
    let n = (1. + peak.max(0.0001).log10() / 3.).clamp(0., 1.);
    if n > 0. {
        d.rounded_rect(x, y, w * n, 5., 2., if peak > 1. { ROSE } else { c });
    }
}

impl Surface {
    pub(super) fn audio_bar(
        &self,
        d: &mut Draw,
        p: &Patch,
        r: Rect,
        key: usize,
        label: &str,
        ink: Ink,
    ) {
        let (x, y, w, h) = r;
        let hover = d.is_hovered(r);
        let edit = self.source();
        let (n, text, c, bipolar) = if let Some(s) = edit {
            let depth = p.depth[s][key];
            (
                0.5 + depth * 0.5,
                format!("{:+.0}%", depth * 100.),
                SOURCE[s],
                true,
            )
        } else {
            let v = p.knobs[key];
            let value = if key == IN_THRU_LEVEL && v == 0. {
                "Off".into()
            } else if is_send(key) {
                format!("{:.0}%", v * 100.)
            } else {
                readout(key, v)
            };
            (v, value, ink, matches!(key, IN_MAIN_GAIN | IN_AUX_GAIN))
        };
        if hover {
            d.rounded_rect(x, y, w, h, 5., tint(c, 0.08));
        }
        if edit.is_some() {
            d.outline_rounded(
                x + 0.5,
                y + 0.5,
                w - 1.,
                h - 1.,
                4.5,
                tint(c, if hover { 0.85 } else { 0.45 }),
                1.,
            );
        }
        if self.page.inputs() {
            let active = hover || edit.is_some();
            d.with_label_font(|d| {
                d.text(
                    x + 4.,
                    y + 14.,
                    label,
                    12.,
                    if hover { TEXT } else { MUTED },
                )
            });
            d.text_right(
                x + w - 4.,
                y + 14.,
                &text,
                12.,
                if active { c } else { TEXT },
            );
            let track = (x + 5., y + h - 10., w - 10.);
            let centered = bipolar || matches!(key, IN_MAIN_WIDTH | IN_AUX_WIDTH);
            slider_fill(d, track, 3., if centered { 0.5 } else { 0. }, n, c);
            d.circle(track.0 + track.2 * n.clamp(0., 1.), track.1, 4.5, c, true);
            return;
        }
        let track_kind = match key {
            IN_MAIN_GAIN | IN_AUX_GAIN => Track::Level,
            IN_MAIN_WIDTH | IN_AUX_WIDTH => Track::Stereo,
            AUDIO_EXT_MAIN | AUDIO_EXT_AUX => Track::Rate,
            IN_GATE_THRESH => Track::TransientSpike,
            BODY_EXT_EXCITE => Track::StrikeImpulse,
            _ => Track::Mix,
        };
        let tx = x + 6.;
        let tw = (w - 12.).max(16.);
        let start_x = tx + if bipolar { tw * 0.5 } else { 0. };
        let end_x = tx + tw * n.clamp(0., 1.);
        if h >= 36. {
            // Sculptural card cell styled like expanded Flanger controls.
            d.with_label_font(|d| {
                d.text(
                    x + 4.,
                    y + 12.,
                    label,
                    11.,
                    if hover { TEXT } else { MUTED },
                )
            });
            d.text_right(x + w - 4., y + 12., &text, 11., c);
            let cy = y + h - 10.;
            tracks::draw(d, track_kind, (tx, cy, tw), start_x, end_x, c);
            if edit.is_some() {
                let mid = tx + tw * 0.5;
                d.line(mid, cy - 6., mid, cy + 6., tint(c, 0.45), 1.);
            }
        } else {
            // Compact horizontal sculptural track strip.
            d.with_label_font(|d| {
                d.text(
                    x + 4.,
                    y + 11.,
                    label,
                    10.5,
                    if hover { TEXT } else { MUTED },
                )
            });
            d.text_right(x + w - 4., y + 11., &text, 10.5, c);
            let cy = y + h - 7.;
            tracks::draw(d, track_kind, (tx, cy, tw), start_x, end_x, c);
        }
    }

    pub(super) fn audio_input_panel(&self, d: &mut Draw, p: &Patch, f: &Frame, focus: usize) {
        let input = self.controls.view_design().input;
        d.panel_fill(AUDIO_TRIGGER_ROW, PANEL);
        self.title(d, 34., 99., "Voice trigger", 13., TEXT);
        for (i, label) in ["MIDI", "Hold", "Audio gate"].iter().enumerate() {
            button(
                d,
                audio_trigger(i),
                label,
                AQUA,
                input.thru == ThruMode::TRIGGERS[i],
            );
        }
        let status = self.trigger_status(f);
        if input.thru == ThruMode::AudioGate {
            let b = usize::from(input.gate_source != 0);
            choices::select(
                d,
                AUDIO_GATE_SRC_BTN,
                ["Main In", "Aux In"][b],
                SOURCE[MAIN_MOD + b],
                false,
            );
            button(
                d,
                AUDIO_GATE_PITCH_BTN,
                "Pitch track",
                AQUA,
                input.gate_pitch,
            );
            self.audio_bar(d, p, AUDIO_GATE_BAR, IN_GATE_THRESH, "Threshold", AQUA);
            d.with_label_font(|d| {
                d.text_right(
                    782.,
                    98.,
                    status,
                    11.5,
                    if f.gate_open { AQUA } else { MUTED },
                )
            });
        } else {
            d.with_label_font(|d| {
                d.text(
                    368.,
                    98.,
                    status,
                    12.,
                    if f.voices > 0 { AQUA } else { MUTED },
                )
            });
        }
        quiet(d, AUDIO_FLOW, "Flow  ›", AQUA, false);

        for (b, card) in AUDIO_BUS_CARD.into_iter().enumerate() {
            let (x, y, w, _) = card;
            let bus = input.buses[b];
            let s = MAIN_MOD + b;
            let c = SOURCE[s];
            let status = self.bus_status(f, b);
            let signal = status == "Signal";
            d.panel_fill(card, PANEL);
            self.title(d, x + 18., y + 29., ["Main In", "Aux In"][b], 16., c);
            if b == 1 {
                d.with_label_font(|d| d.text(x + 85., y + 28., "Sidechain", 12., MUTED));
            }
            if signal {
                let peak = f.input_peaks[b][0].max(f.input_peaks[b][1]);
                let db = format!("{:+.1} dB", 20. * peak.log10());
                d.text_right(
                    x + w - 18.,
                    y + 28.,
                    &db,
                    12.,
                    if peak > 1. { ROSE } else { c },
                );
            } else {
                d.with_label_font(|d| d.text_right(x + w - 18., y + 28., status, 12., MUTED));
            }
            for (ch, label) in ["L", "R"].iter().enumerate() {
                let cy = y + 49. + ch as f32 * 15.;
                d.text(x + 18., cy + 4., label, 10.5, MUTED);
                d.rounded_rect(x + 36., cy - 2.5, w - 54., 5., 2., LINE);
                meter(d, x + 36., cy - 2.5, w - 54., f.input_peaks[b][ch], c);
            }
            self.audio_bar(d, p, audio_bus_gain(b), IN_MAIN_GAIN + 2 * b, "Gain", c);
            self.audio_bar(d, p, audio_bus_width(b), IN_MAIN_WIDTH + 2 * b, "Width", c);
            choices::select(d, audio_bus_channel(b), bus.channel.label(), c, false);
            let time = f.input_seconds[b];
            let label = if time > 0. {
                format!("Capture  {time:.1} s")
            } else {
                "Capture".into()
            };
            button(d, audio_bus_freeze(b), &label, c, false);
            for y in [311., 443.] {
                d.line(x + 18., y, x + w - 18., y, LINE, 1.);
            }
            let links = self.destinations(p, f, b);
            self.input_destinations(d, &links, b);
            if self.input_pages[b].is_some() && !links.is_empty() {
                continue;
            }

            let handle = audio_bus_handle(b);
            let active = self.source() == Some(s);
            if d.is_hovered(handle) || active || b == focus {
                d.panel_fill(
                    handle,
                    tint(
                        c,
                        if active || d.is_hovered(handle) {
                            0.22
                        } else {
                            0.09
                        },
                    ),
                );
            }
            for dx in [-3., 3.] {
                for dy in [-6., 0., 6.] {
                    d.circle(handle.0 + 16. + dx, handle.1 + 17. + dy, 1.65, c, true);
                }
            }
            choices::select(d, audio_bus_feature(b), bus.feature.label(), c, false);
            let value = if status == "No bus" {
                "Idle".into()
            } else if bus.feature == FeatureMode::Pitch {
                if f.input_pitch_conf[b] > 0.5 && signal {
                    format!("MIDI {:.1}", f.input_midi[b])
                } else {
                    "No pitch".into()
                }
            } else {
                format!("{:.0}%", f.shared[s] * 100.)
            };
            d.text_right(
                x + 294.,
                handle.1 + 21.,
                &value,
                12.,
                if signal { c } else { MUTED },
            );
            button(d, audio_bus_stereo(b), "Stereo env", c, bus.stereo_env);
            self.audio_bar(d, p, audio_bus_rate(b), AUDIO_EXT_MAIN + b, "Audio rate", c);
        }

        d.panel_fill(AUDIO_SENDS, PANEL);
        for x in [312., 585.] {
            d.line(x, 528., x, 634., LINE, 1.);
        }
        self.title(d, 34., 538., "Direct", 13., TEXT);
        d.with_label_font(|d| d.text(34., 573., "Main In  →  Effects  →  Out", 13., MUTED));
        self.audio_bar(
            d,
            p,
            AUDIO_THRU_BAR,
            IN_THRU_LEVEL,
            "Send level",
            SOURCE[MAIN_MOD],
        );
        for (r, label, c) in [
            (AUDIO_FEED_LINK, "Noise  ›", LFO_COLORS[3]),
            (AUDIO_BODY_LINK, "Resonance  ›", GOLD),
        ] {
            let hover = d.is_hovered(r);
            if hover {
                d.panel_fill(r, tint(c, 0.10));
            }
            self.title(d, r.0 + 6., 538., label, 13., if hover { c } else { TEXT });
        }
        let aux_send_label = if input.aux_send.is_noise() {
            format!("{} Noise", input.aux_send.label())
        } else {
            input.aux_send.label().to_owned()
        };
        choices::select(d, AUDIO_AUX_SEND_BTN, &aux_send_label, LFO_COLORS[3], false);
        self.audio_bar(d, p, AUDIO_FEED_BAR, AUX, "Level", LFO_COLORS[3]);
        choices::select(
            d,
            AUDIO_BODY_EXCITE_BTN,
            input.body_excite.label(),
            GOLD,
            false,
        );
        self.audio_bar(
            d,
            p,
            AUDIO_BODY_EXCITE_BAR,
            BODY_EXT_EXCITE,
            "Exciter",
            GOLD,
        );
    }

    fn input_destinations(
        &self,
        d: &mut Draw,
        links: &[crate::ui::inputs::Destination],
        bus: usize,
    ) {
        let r = audio_disclosure(bus);
        let (x, y, w, h) = r;
        let c = SOURCE[MAIN_MOD + bus];
        let count = links.len();
        let last = count.saturating_sub(1) / AUDIO_ROWS;
        let page = self.input_pages[bus]
            .filter(|_| count > 0)
            .map(|i| i.min(last));
        let label = match count {
            0 => "No destinations".into(),
            1 => "1 destination".into(),
            _ => format!("{count} destinations"),
        };
        let hover = d.is_hovered(r) && count > 0;
        if hover {
            d.panel_fill(r, tint(c, 0.07));
        }
        let ink = if hover || page.is_some() {
            c
        } else if count == 0 {
            MUTED
        } else {
            TEXT
        };
        let cy = y + h * 0.5;
        d.with_label_font(|d| d.text(x + 6., cy + 4., &label, 12.5, ink));
        if count > 0 {
            let cx = x + w - 13.;
            let dy = if page.is_some() { -2. } else { 2. };
            d.poly(
                &[(cx - 4., cy - dy), (cx, cy + dy), (cx + 4., cy - dy)],
                ink,
                1.5,
            );
        }
        let Some(page) = page else { return };
        if last > 0 {
            d.text_right(
                audio_page(bus, false).0 - 8.,
                cy + 4.,
                &format!("{} / {}", page + 1, last + 1),
                11.,
                MUTED,
            );
            for next in [false, true] {
                let enabled = if next { page < last } else { page > 0 };
                quiet(
                    d,
                    audio_page(bus, next),
                    if next { "›" } else { "‹" },
                    if enabled { c } else { MUTED },
                    false,
                );
            }
        }
        for (i, link) in links
            .chunks(AUDIO_ROWS)
            .nth(page)
            .unwrap()
            .iter()
            .enumerate()
        {
            let r = audio_destination(bus, i);
            let (x, y, w, h) = r;
            if d.is_hovered(r) {
                d.panel_fill(r, tint(c, 0.12));
            }
            let badge_ink = if link.silent { MUTED } else { c };
            if link.control {
                for j in 0..3 {
                    d.rect(x + 8. + j as f32 * 7., y + 14., 4., 2., badge_ink);
                }
            } else {
                d.rect(x + 8., y + 14., 18., 2., badge_ink);
            }
            let available = w - 74. - d.text_width(&link.state, 11.5);
            d.with_label_font(|d| {
                let name = d.fit_text(&link.name, available, 12.5);
                d.text(
                    x + 36.,
                    y + 19.,
                    &name,
                    12.5,
                    if link.silent { MUTED } else { TEXT },
                );
            });
            d.text_right(x + w - 27., y + 19., &link.state, 11.5, badge_ink);
            chevron(
                d,
                (x + w - 21., y, 20., h),
                if d.is_hovered(r) { c } else { MUTED },
            );
        }
    }
}
