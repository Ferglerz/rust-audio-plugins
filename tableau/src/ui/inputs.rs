//! Both bus editors share one input page. Links are resolved against the
//! current patch and insert order, never against the last painted row.
use super::*;
use crate::input::*;

pub(super) struct Destination {
    pub name: String,
    pub state: String,
    pub control: bool,
    pub silent: bool,
    pub hit: Hit,
}

impl InputControl {
    pub(super) fn menu(self, input: &InputDesign) -> Option<(&'static [&'static str], usize)> {
        Some(match self {
            Self::Channel(b) => (&ChannelMode::LABELS, input.buses[b].channel as usize),
            Self::Feature(b) => (&FeatureMode::LABELS, input.buses[b].feature as usize),
            Self::GateSource => (&["Main In", "Aux In"], input.gate_source as usize),
            Self::AuxSend => (&AuxSendSource::LABELS, input.aux_send as usize),
            Self::BodyExcite => (&BodyExciteSource::LABELS, input.body_excite as usize),
            Self::ScSource => (&ScSource::LABELS, input.sc_source as usize),
            Self::VocRouting => (&VocoderRouting::LABELS, input.vocoder_routing as usize),
            Self::SpectralMode => (&SpectralMode::LABELS, input.spectral_mode as usize),
            Self::SpectralSource => (&["Aux In", "Main In"], input.spectral_source as usize),
            _ => return None,
        })
    }

    pub(super) fn anchor(self, ui: &Surface, x: f32, y: f32) -> Option<Rect> {
        let row_top = || {
            let layout = ui.rack_layout();
            let scroll = layout.clamp_scroll(ui.rack_scroll);
            let slot = layout.slot_at(scroll, x, y)?;
            Some(layout.row_rect(slot, scroll).1)
        };
        Some(match self {
            Self::Channel(b) => audio_bus_channel(b),
            Self::Feature(b) => audio_bus_feature(b),
            Self::GateSource => AUDIO_GATE_SRC_BTN,
            Self::AuxSend if matches!(ui.page, Page::Noise(_)) => NOISE_SOURCE,
            Self::AuxSend => AUDIO_AUX_SEND_BTN,
            Self::BodyExcite => AUDIO_BODY_EXCITE_BTN,
            Self::VocRouting => VOC_ROUTING_BTN,
            Self::ScSource | Self::SpectralMode => rack_mode_chip_in(row_top()?),
            Self::SpectralSource => rack_source_in(row_top()?),
            _ => return None,
        })
    }

    pub(super) fn choose(self, input: &mut InputDesign, n: usize) {
        match self {
            Self::Channel(b) => input.buses[b].channel = ChannelMode::ALL[n],
            Self::Feature(b) => input.buses[b].feature = FeatureMode::ALL[n],
            Self::GateSource => input.gate_source = n as u8,
            Self::AuxSend => input.aux_send = AuxSendSource::ALL[n],
            Self::BodyExcite => input.body_excite = BodyExciteSource::ALL[n],
            Self::ScSource => input.sc_source = ScSource::ALL[n],
            Self::VocRouting => input.vocoder_routing = VocoderRouting::ALL[n],
            Self::SpectralMode => input.spectral_mode = SpectralMode::ALL[n],
            Self::SpectralSource => input.spectral_source = n as u8,
            _ => unreachable!("only selectors open a menu"),
        }
    }

    pub(super) fn help(self) -> &'static str {
        match self {
            Self::Channel(_) => "Choose stereo, a mono sum, one channel or swapped channels before analysis and capture.",
            Self::Feature(_) => "Choose the analysis feature (Envelope, Transient, Brightness, Pitch, Width) extracted from this bus to drive Main/Aux mod routes. Drag the dotted handle or the matching source in the left rail to a destination.",
            Self::StereoEnv(_) => "Track left and right envelopes independently for stereo modulation.",
            Self::FreezeRing(_) => "Preview up to two seconds of this bus. Choose an oscillator and Sample or Table before applying.",
            Self::Trigger(0) => "MIDI notes start voices. The direct Main send works with no notes.",
            Self::Trigger(1) => "Hold keeps a voice open without MIDI. Choose Live In or Live Cloud on an oscillator to play the bus.",
            Self::Trigger(_) => "Audio gate starts a voice when the selected input crosses the threshold. Choose a live oscillator to play that input.",
            Self::GateSource => "Choose the input whose level opens the gate. Each live oscillator selects its own input.",
            Self::GatePitch => "Follow the detected pitch of the gate input while the gate is open.",
            Self::AuxSend => "Feed white, pink or brown noise, or either or both audio inputs, through the fourth envelope and three filter sends.",
            Self::BodyExcite => "Choose the input that excites Resonance. Set the amount here and the resonator mix in Resonance.",
            Self::ScSource => "Choose the signal that drives the compressor’s gain reduction. Self uses the rack signal.",
            Self::ScListen => "Hold to hear the compressor detector. Release to return to the rack output.",
            Self::VocRouting => "Choose the carrier and modulator. Synth includes the direct Main send and earlier effects.",
            Self::VocStereo => "Process the vocoder’s left and right channels separately.",
            Self::SpectralMode => "Carve, imprint, cross or bloom the rack spectrum with the selected input.",
            Self::SpectralSource => "Choose the external spectrum used by the Spectral insert.",
        }
    }
}

impl Surface {
    pub(super) fn trigger_status(&self, f: &Frame) -> &'static str {
        match self.controls.design.read().input.thru {
            ThruMode::VoiceThru => "Held",
            ThruMode::AudioGate if f.gate_open => "Gate open",
            ThruMode::AudioGate => "Gate closed",
            _ if f.voices > 0 => "MIDI",
            _ => "Waiting for MIDI",
        }
    }

    pub(super) fn bus_status(&self, f: &Frame, bus: usize) -> &'static str {
        if ![f.has_main_input, f.has_aux_input][bus] {
            "No bus"
        } else if f.input_peaks[bus].iter().any(|&v| v > 1e-5) {
            "Signal"
        } else {
            "Silent"
        }
    }

    pub(super) fn destinations(&self, p: &Patch, f: &Frame, bus: usize) -> Vec<Destination> {
        let mut links = Vec::new();
        let design = self.controls.view_design();
        let input = design.input;
        let source = MAIN_MOD + bus;
        let trigger = self.trigger_status(f);
        let activity = self.bus_status(f, bus);
        let status = |level: f32, voice: bool| {
            if level <= 0. {
                "Level 0%".into()
            } else if activity != "Signal" {
                activity.into()
            } else if voice && f.voices == 0 {
                trigger.into()
            } else {
                format!("{:.0}%", 100. * level)
            }
        };
        let mut audio = |name: String, state: String, hit| {
            let silent = matches!(state.as_str(), "Silent" | "No bus" | "Level 0%" | "Off");
            links.push(Destination {
                name,
                state,
                control: false,
                silent,
                hit,
            });
        };
        let lib = self.controls.library.read();
        for (j, &kind) in lib.engines.iter().enumerate() {
            if kind.live() && usize::from(lib.input_bus[j] != 0) == bus {
                audio(
                    format!("Osc {} · {}", OSC_NAMES[j], kind.label()),
                    status(p.knobs[POSITIONS[j] + 4], true),
                    Hit::Oscillator(j),
                );
            }
        }
        drop(lib);
        if bus == 0 && p.knobs[IN_THRU_LEVEL] > 0. {
            audio(
                "Direct · Effects".into(),
                status(p.knobs[IN_THRU_LEVEL], false),
                Hit::Reveal(Value::Knob(IN_THRU_LEVEL)),
            );
        }
        if input.aux_send == [AuxSendSource::Main, AuxSendSource::Aux][bus]
            || input.aux_send == AuxSendSource::Both
        {
            let state = if p.knobs[AUX] > 0. && FILTER_SENDS.iter().all(|&k| p.knobs[k + 3] == 0.) {
                "No sends".into()
            } else {
                status(p.knobs[AUX], true)
            };
            audio("Filter feed".into(), state, Hit::Reveal(Value::Knob(AUX)));
        }
        if input.body_excite == [BodyExciteSource::Main, BodyExciteSource::Aux][bus] {
            let state = if p.knobs[BODY] == 0. {
                "Resonance off".into()
            } else {
                status(p.knobs[BODY_EXT_EXCITE], true)
            };
            audio(
                "Resonance · Exciter".into(),
                state,
                Hit::Reveal(Value::Knob(BODY)),
            );
        }
        for (slot, unit) in design.order.ids().into_iter().enumerate() {
            use crate::effects::{POWER, SC_COMP, SPECTRAL, VOCODER};
            let name = match unit {
                SC_COMP
                    if input.sc_source == [ScSource::Main, ScSource::Aux][bus]
                        || input.sc_source == ScSource::Both =>
                {
                    "SC Comp · Detector"
                }
                VOCODER => match input.vocoder_routing.sources(2, 0, 1) {
                    [c, _] if c == bus => "Vocoder · Carrier",
                    [_, m] if m == bus => "Vocoder · Modulator",
                    _ => continue,
                },
                SPECTRAL if usize::from(input.spectral_source == 0) == bus => "Spectral · Source",
                _ => continue,
            };
            let k = effect(unit);
            let configured = match unit {
                SC_COMP => input.sc_source != ScSource::default(),
                VOCODER => {
                    input.vocoder_routing != VocoderRouting::default()
                        || input.vocoder_stereo != InputDesign::default().vocoder_stereo
                }
                SPECTRAL => {
                    input.spectral_source != 0 || input.spectral_mode != SpectralMode::default()
                }
                _ => false,
            };
            if p.knobs[k + POWER] > 0. || configured {
                let state = if p.knobs[k + POWER] == 0. {
                    "Bypassed"
                } else if p.knobs[k + 5] == 0. {
                    "Mix 0%"
                } else {
                    activity
                };
                audio(name.into(), state.into(), Hit::RackSlot(slot));
            }
        }
        if input.thru == ThruMode::AudioGate && input.gate_source as usize == bus {
            links.push(Destination {
                name: "Voice trigger".into(),
                state: trigger.into(),
                control: true,
                silent: activity != "Signal",
                hit: Hit::Reveal(Value::Knob(IN_GATE_THRESH)),
            });
        }
        for (i, &depth) in p.depth[source].iter().enumerate() {
            if depth.abs() < 1e-5 || retired(i) {
                continue;
            }
            let muted = design.modifiers.get(source, i) & crate::modulation::MUTE != 0;
            let mode = if muted {
                "Muted"
            } else if p.knobs[AUDIO_EXT_MAIN + bus] > 0.0001 && crate::audio_rate::supports(i) {
                "Audio rate"
            } else {
                input.buses[bus].feature.label()
            };
            let bus_idle = !muted && activity != "Signal";
            let state = if bus_idle {
                format!("{mode} {:+.0}% · {activity}", 100. * depth)
            } else {
                format!("{mode} {:+.0}%", 100. * depth)
            };
            links.push(Destination {
                name: self.destination_name(i).into(),
                state,
                control: true,
                silent: muted || bus_idle,
                hit: Hit::Reveal(Value::Depth(source, i)),
            });
        }
        for (i, name) in SLOTS.iter().enumerate() {
            let route = self.route(source, i);
            if route.depth != 0. {
                let muted = route.bypass;
                let mode = if muted {
                    "Muted"
                } else {
                    input.buses[bus].feature.label()
                };
                let bus_idle = !muted && activity != "Signal";
                let state = if bus_idle {
                    format!("{mode} {:+.0}% · {activity}", 100. * route.depth)
                } else {
                    format!("{mode} {:+.0}%", 100. * route.depth)
                };
                links.push(Destination {
                    name: format!("Scene {name}"),
                    state,
                    control: true,
                    silent: muted || bus_idle,
                    hit: Hit::Reveal(Value::SceneDepth(source, i)),
                });
            }
        }
        links
    }

    pub(super) fn audio_input_hit(&self, x: f32, y: f32) -> Option<Hit> {
        let over = |r| point_in_rect(x, y, r);
        let action = |a| Hit::InputAction(a);
        let knob = |k| Hit::Value(Value::Knob(k));
        for (bus, card) in AUDIO_BUS_CARD.into_iter().enumerate() {
            if !over(card) {
                continue;
            }
            for (r, h) in [
                (audio_bus_gain(bus), knob(IN_MAIN_GAIN + 2 * bus)),
                (audio_bus_width(bus), knob(IN_MAIN_WIDTH + 2 * bus)),
                (audio_bus_channel(bus), action(InputControl::Channel(bus))),
                (audio_bus_freeze(bus), action(InputControl::FreezeRing(bus))),
            ] {
                if over(r) {
                    return Some(h);
                }
            }
            if over(audio_disclosure(bus)) || self.input_pages[bus].is_some() {
                let f = *self.monitor.frame.read();
                let links = self.destinations(&self.display_patch(&f), &f, bus);
                if !links.is_empty() {
                    if let Some(page) = self.input_pages[bus] {
                        let last = (links.len() - 1) / AUDIO_ROWS;
                        let page = page.min(last);
                        if last > 0 {
                            if over(audio_page(bus, false)) {
                                return (page > 0).then_some(Hit::InputLinks(bus, false));
                            }
                            if over(audio_page(bus, true)) {
                                return (page < last).then_some(Hit::InputLinks(bus, true));
                            }
                        }
                        if !over(audio_disclosure(bus)) {
                            return links.chunks(AUDIO_ROWS).nth(page)?.iter().enumerate()
                                .find(|(i, _)| over(audio_destination(bus, *i)))
                                .map(|(_, link)| link.hit);
                        }
                    }
                    return Some(Hit::InputDestinations(bus));
                }
            }
            return [
                (audio_bus_rate(bus), knob(AUDIO_EXT_MAIN + bus)),
                (audio_bus_handle(bus), Hit::Source(MAIN_MOD + bus)),
                (audio_bus_feature(bus), action(InputControl::Feature(bus))),
                (audio_bus_stereo(bus), action(InputControl::StereoEnv(bus))),
            ]
            .into_iter()
            .find(|(r, _)| over(*r))
            .map(|(_, h)| h);
        }
        for i in 0..3 {
            if over(audio_trigger(i)) {
                return Some(action(InputControl::Trigger(i)));
            }
        }
        if self.controls.design.read().input.thru == ThruMode::AudioGate {
            if over(AUDIO_GATE_SRC_BTN) {
                return Some(action(InputControl::GateSource));
            }
            if over(AUDIO_GATE_PITCH_BTN) {
                return Some(action(InputControl::GatePitch));
            }
            if over(AUDIO_GATE_BAR) {
                return Some(knob(IN_GATE_THRESH));
            }
        }
        [
            (AUDIO_FLOW, Hit::Page(Page::Paths)),
            (AUDIO_THRU_BAR, knob(IN_THRU_LEVEL)),
            (AUDIO_AUX_SEND_BTN, action(InputControl::AuxSend)),
            (AUDIO_FEED_BAR, knob(AUX)),
            (AUDIO_BODY_EXCITE_BTN, action(InputControl::BodyExcite)),
            (AUDIO_BODY_EXCITE_BAR, knob(BODY_EXT_EXCITE)),
            (AUDIO_FEED_LINK, Hit::Reveal(Value::Knob(AUX))),
            (AUDIO_BODY_LINK, Hit::Reveal(Value::Knob(BODY))),
        ]
        .into_iter()
        .find(|(r, _)| over(*r))
        .map(|(_, h)| h)
    }
}
