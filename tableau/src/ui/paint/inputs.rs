use super::*;
use crate::input::{FeatureMode, ThruMode};

pub(super) fn meter(d: &mut Draw, x: f32, y: f32, w: f32, peak: f32, c: Ink) {
    let n = (1. + peak.max(0.0001).log10() / 3.).clamp(0., 1.);
    d.rounded_rect(x, y, w, 5., 2., LINE);
    if n > 0. {
        d.rounded_rect(x, y, w * n, 5., 2., if peak > 1. { ROSE } else { c });
    }
}

impl Surface {
    pub(super) fn inputs_shortcut(&self, d: &mut Draw, f: &Frame) {
        let (x, y, _, _) = INPUTS;
        let on = self.page.inputs() || d.is_hovered(INPUTS);
        if on {
            d.panel_fill(INPUTS, tint(AQUA, 0.12));
        }
        self.title(
            d,
            x + 9.,
            y + 25.,
            "Inputs",
            14.,
            if on { AQUA } else { TEXT },
        );
        for (b, label) in ["M", "A"].iter().enumerate() {
            let cy = y + 13. + b as f32 * 14.;
            let c = SOURCE[MAIN_MOD + b];
            let peak = f.input_peaks[b][0].max(f.input_peaks[b][1]);
            d.text(x + 59., cy + 3., label, 10., c);
            if [f.has_main_input, f.has_aux_input][b] {
                meter(d, x + 71., cy - 3., 35., peak, c);
            } else {
                d.text_centered(x + 88., cy + 2., "—", 11., MUTED);
            }
        }
    }

    pub(super) fn audio_bar(
        &self,
        d: &mut Draw,
        p: &Patch,
        r: Rect,
        key: usize,
        label: &str,
        ink: Ink,
    ) {
        let (n, text, c) = if let Some(s) = self.source() {
            let depth = p.depth[s][key];
            (
                0.5 + depth * 0.5,
                format!("{:+.0}%", depth * 100.),
                SOURCE[s],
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
            (v, value, ink)
        };
        bar(d, r, label, &text, n, c);
        if self.source().is_some() {
            let mid = r.0 + r.2 * 0.5;
            d.line(mid, r.1 + r.3 - 14., mid, r.1 + r.3 - 4., c, 1.);
        }
    }

    pub(super) fn audio_input_panel(&self, d: &mut Draw, p: &Patch, f: &Frame, focus: usize) {
        let input = self.controls.view_design().input;
        self.title(d, 20., 90., "Inputs", 19., TEXT);
        button(d, AUDIO_FLOW, "Flow   ›", AQUA, false);
        for (b, card) in AUDIO_BUS_CARD.into_iter().enumerate() {
            let (x, y, w, _) = card;
            let bus = input.buses[b];
            let s = MAIN_MOD + b;
            let c = SOURCE[s];
            let status = self.bus_status(f, b);
            let signal = status == "Signal";
            let peak = f.input_peaks[b][0].max(f.input_peaks[b][1]);
            d.panel(card, PANEL, if b == focus { tint(c, 0.72) } else { LINE });
            self.title(
                d,
                x + 16.,
                y + 27.,
                ["Main In", "Aux In · Sidechain"][b],
                15.,
                c,
            );
            d.circle(
                x + w - 161.,
                y + 22.,
                3.,
                if signal { c } else { MUTED },
                true,
            );
            d.with_label_font(|d| {
                d.text(
                    x + w - 151.,
                    y + 26.,
                    status,
                    12.,
                    if signal { TEXT } else { MUTED },
                )
            });
            let db = if signal {
                format!("{:+.1} dB", 20. * peak.log10())
            } else {
                "—".into()
            };
            d.text_right(
                x + w - 16.,
                y + 26.,
                &db,
                12.,
                if peak > 1. { ROSE } else { c },
            );
            for (ch, label) in ["L", "R"].iter().enumerate() {
                let cy = y + 46. + ch as f32 * 16.;
                d.text(x + 17., cy + 4., label, 10., MUTED);
                meter(d, x + 35., cy - 2., w - 51., f.input_peaks[b][ch], c);
            }
            self.audio_bar(d, p, audio_bus_gain(b), IN_MAIN_GAIN + 2 * b, "Gain", c);
            self.audio_bar(d, p, audio_bus_width(b), IN_MAIN_WIDTH + 2 * b, "Width", c);
            self.audio_bar(d, p, audio_bus_rate(b), AUDIO_EXT_MAIN + b, "Audio rate", c);
            choices::select(d, audio_bus_channel(b), bus.channel.label(), c, false);
            button(d, audio_bus_stereo(b), "Stereo env", c, bus.stereo_env);
            let time = f.input_seconds[b];
            let label = if time > 0. {
                format!("Capture audio  {time:.1} s")
            } else {
                "Capture audio".into()
            };
            button(d, audio_bus_freeze(b), &label, c, false);
            let handle = audio_bus_handle(b);
            if d.is_hovered(handle) || self.source() == Some(s) {
                d.panel_fill(handle, tint(c, 0.14));
            }
            self.title(d, x + 17., 291., SOURCES[s], 12., c);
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
            d.text_right(x + w - 16., 291., &value, 13., c);
            self.input_destinations(d, p, f, b);
        }
        d.panel((16., 326., 858., 148.), PANEL, LINE);
        for y in [375., 423.] {
            d.line(32., y, 857., y, LINE, 1.);
        }
        self.title(d, 32., 355., "Voice trigger", 13., TEXT);
        for (i, label) in ["MIDI", "Hold", "Audio gate"].iter().enumerate() {
            button(
                d,
                audio_trigger(i),
                label,
                AQUA,
                input.thru == ThruMode::TRIGGERS[i],
            );
        }
        let gate = input.thru == ThruMode::AudioGate;
        let status = self.trigger_status(f);
        if gate {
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
            d.text_right(727., 88., status, 12., AQUA);
        } else {
            d.text(
                450.,
                355.,
                status,
                12.,
                if f.voices > 0 { AQUA } else { MUTED },
            );
        }
        self.title(d, 32., 404., "Direct", 13., TEXT);
        self.title(
            d,
            149.,
            404.,
            "Main In  →  Effects  →  Out",
            13.,
            SOURCE[MAIN_MOD],
        );
        self.audio_bar(
            d,
            p,
            AUDIO_THRU_BAR,
            IN_THRU_LEVEL,
            "Send level",
            SOURCE[MAIN_MOD],
        );
        quiet(d, AUDIO_FEED_LINK, "Noise  ›", LFO_COLORS[3], false);
        choices::select(
            d,
            AUDIO_AUX_SEND_BTN,
            input.aux_send.label(),
            LFO_COLORS[3],
            false,
        );
        self.audio_bar(d, p, AUDIO_FEED_BAR, AUX, "Level", LFO_COLORS[3]);
        quiet(d, AUDIO_BODY_LINK, "Resonance  ›", GOLD, false);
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

    fn input_destinations(&self, d: &mut Draw, p: &Patch, f: &Frame, bus: usize) {
        let links = self.destinations(p, f, bus);
        let (x, _, w, _) = AUDIO_BUS_CARD[bus];
        let c = SOURCE[MAIN_MOD + bus];
        d.panel((x, 482., w, 170.), PANEL, LINE);
        self.title(
            d,
            x + 16.,
            505.,
            ["Main destinations", "Aux destinations"][bus],
            13.,
            c,
        );
        let last = links.len().saturating_sub(1) / AUDIO_ROWS;
        let page = self.input_pages[bus].min(last);
        if last > 0 {
            d.text_right(
                x + 338.,
                505.,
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
        if links.is_empty() {
            d.with_label_font(|d| d.text(x + 16., 541., "No assignments", 13., MUTED));
        }
        for (i, link) in links
            .iter()
            .skip(page * AUDIO_ROWS)
            .take(AUDIO_ROWS)
            .enumerate()
        {
            let r = audio_destination(bus, i);
            let (x, y, w, _) = r;
            if d.is_hovered(r) {
                d.panel_fill(r, tint(c, 0.12));
            }
            if link.control {
                for j in 0..3 {
                    d.rect(x + 8. + j as f32 * 7., y + 15., 4., 2., c);
                }
            } else {
                d.rect(x + 8., y + 15., 18., 2., c);
            }
            d.with_label_font(|d| {
                let name = d.fit_text(&link.name, 195., 12.5);
                d.text(x + 36., y + 20., &name, 12.5, TEXT);
            });
            d.text_right(x + w - 27., y + 20., &link.state, 11.5, c);
            chevron(
                d,
                (x + w - 21., y, 20., 31.),
                if d.is_hovered(r) { c } else { MUTED },
            );
        }
    }
}
