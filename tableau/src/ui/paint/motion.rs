use super::*;

// A short history of the visible source, sampled only while its editor is open.
#[derive(Default)]
pub(in crate::ui) struct MotionTrace {
    source: Option<usize>,
    values: std::collections::VecDeque<f32>,
}
impl Surface {
    pub(super) fn motion(&self, d: &mut Draw, p: &Patch, f: &Frame, s: usize) {
        d.panel(MOTION_PANEL, PANEL, LINE);
        let c = SOURCE[s];
        let level = if f.voices == 0 {
            0.
        } else if self.global(s) {
            f.shared[s]
        } else {
            f.sources[s]
        };
        if self.expression.is_none() {
            grip(d, 35., 94., c);
            self.title(d, 52., 100., SOURCES[s], 17., c);
            d.text_right(253., 99., &format!("{:.1}%", level * 100.), 13., c);
        }
        match s {
            0 | 1 => self.classic_lfo(d, p, f, s),
            15..=20 => self.curves(d, f, s - 13),
            2 | 5 | 6 => plots::env_graph(d, AUX_PLOT, f, env_start(s), s, c, self.global(s)),
            11 | 12 => self.generator_graph(d, f, s - 11),
            23 | 24 => self.gesture_graph(d, f, s - 23),
            MAIN_MOD | AUX_MOD => self.audio_input_panel(d, p, f),
            _ => {
                let graph = match s {
                    9 | 10 => (36., 128., 818., 332.),
                    7 | 8 => GENERATOR_GRAPH,
                    _ => (36., 128., 818., 500.),
                };
                plots::grid(d, graph, 16);
                let (x, y, w, h) = graph;
                let mut trace = self.motion_trace.borrow_mut();
                if trace.source != Some(s) {
                    trace.source = Some(s);
                    trace.values.clear();
                    trace.values.resize(256, level);
                }
                trace.values.pop_front();
                trace.values.push_back(level);
                let points: [_; 256] = std::array::from_fn(|i| {
                    let v = trace.values[i];
                    let n = if matches!(s, 7..=10) {
                        0.5 + v * 0.5
                    } else {
                        v
                    };
                    (x + w * i as f32 / 255., y + h * (1. - n.clamp(0., 1.)))
                });
                plots::glow(d, &points, c);
                d.circle(points[255].0, points[255].1, 4., c, true);
                if matches!(s, 7 | 8) {
                    let key = RANDOM + s - 7;
                    if let Some(src) = self.source() {
                        let amount = p.depth[src][key];
                        bar(
                            d,
                            MOTION_AMOUNT,
                            "Rate",
                            &format!("{:+.0}%", amount * 100.),
                            0.5 + amount * 0.5,
                            SOURCE[src],
                        );
                    } else {
                        bar(
                            d,
                            MOTION_AMOUNT,
                            "Rate",
                            &readout(key, p.knobs[key]),
                            p.knobs[key],
                            c,
                        );
                    }
                }
            }
        }
        if (9..=12).contains(&s) {
            let n = self.controls.macros[s - 9].amount.value();
            let generator = (s >= 11).then(|| self.controls.view_design().generators[s - 11]);
            let (label, text) = if let Some(g) = generator.filter(|g| g.mode != 0) {
                ("Speed", availability::macro_rate(g.sync, n))
            } else {
                ("Amount", format!("{:.0}%", 100. * n))
            };
            bar(d, macro_amount(s), label, &text, n, c);
        }
    }

    fn audio_input_panel(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let input = self.controls.view_design().input;
        let names = ["Main In (Ch 1/2)", "Aux In (Ch 3/4)"];
        let connected = [f.has_main_input, f.has_aux_input];
        let gain_keys = [IN_MAIN_GAIN, IN_AUX_GAIN];
        let width_keys = [IN_MAIN_WIDTH, IN_AUX_WIDTH];
        for bus in 0..2 {
            let card = AUDIO_BUS_CARD[bus];
            let ink = SOURCE[MAIN_MOD + bus];
            d.panel(card, BG, LINE);
            self.title(d, card.0 + 18., card.1 + 30., names[bus], 14., ink);
            let status = if connected[bus] { "Connected" } else { "No bus" };
            d.text_right(
                card.0 + card.2 - 18.,
                card.1 + 30.,
                status,
                11.,
                if connected[bus] { AQUA } else { MUTED },
            );
            // Stereo peak meters
            for ch in 0..2 {
                let my = card.1 + 48. + ch as f32 * 14.;
                let mw = card.2 - 64.;
                let peak = f.input_peaks[bus][ch].clamp(0., 1.);
                d.text(card.0 + 18., my + 9., if ch == 0 { "L" } else { "R" }, 10., MUTED);
                d.rect(card.0 + 36., my + 2., mw, 7., PANEL);
                d.rect(card.0 + 36., my + 2., mw * peak, 7., if peak > 0.92 { ROSE } else { ink });
            }
            let gk = gain_keys[bus];
            let wk = width_keys[bus];
            bar(d, audio_bus_gain(bus), "Gain", &readout(gk, p.knobs[gk]), p.knobs[gk], ink);
            bar(d, audio_bus_width(bus), "Width", &readout(wk, p.knobs[wk]), p.knobs[wk], ink);
            let cfg = &input.buses[bus];
            choices::select(d, audio_bus_channel(bus), cfg.channel.label(), ink, false);
            choices::select(d, audio_bus_feature(bus), cfg.feature.label(), ink, true);
            button(d, audio_bus_stereo(bus), "Stereo env", ink, cfg.stereo_env);
            button(d, audio_bus_freeze(bus), "Capture", ink, false);
            // Live pitch / analyzer readout
            let pitch_txt = if f.input_pitch_conf[bus] > 0.45 {
                let hz = 440. * ((f.input_midi[bus] - 69.) / 12.).exp2();
                format!("Pitch  MIDI {:.0}  ({hz:.0} Hz)", f.input_midi[bus])
            } else {
                format!("Env  {:.0}%", f.shared[MAIN_MOD + bus] * 100.)
            };
            d.text(card.0 + 18., card.1 + 266., &pitch_txt, 12., TEXT);
        }
        // Global Thru / Audio Gate / Filter Aux / Body Excite strip
        d.panel(AUDIO_GLOBAL_STRIP, BG, LINE);
        choices::select(d, AUDIO_THRU_BTN, input.thru.label(), AQUA, input.thru != crate::input::ThruMode::Midi);
        choices::select(
            d,
            AUDIO_GATE_SRC_BTN,
            if input.gate_source == 0 { "Gate: Main" } else { "Gate: Aux" },
            AQUA,
            false,
        );
        button(d, AUDIO_GATE_PITCH_BTN, "Pitch track", AQUA, input.gate_pitch);
        bar(
            d,
            AUDIO_THRU_BAR,
            "Thru level",
            &readout(IN_THRU_LEVEL, p.knobs[IN_THRU_LEVEL]),
            p.knobs[IN_THRU_LEVEL],
            AQUA,
        );
        bar(
            d,
            AUDIO_GATE_BAR,
            "Gate thresh",
            &readout(IN_GATE_THRESH, p.knobs[IN_GATE_THRESH]),
            p.knobs[IN_GATE_THRESH],
            AQUA,
        );
        choices::select(d, AUDIO_AUX_SEND_BTN, &format!("Aux: {}", input.aux_send.label()), IRIS, input.aux_send != crate::input::AuxSendSource::Noise);
        choices::select(d, AUDIO_BODY_EXCITE_BTN, &format!("Body: {}", input.body_excite.label()), GOLD, input.body_excite != crate::input::BodyExciteSource::Internal);
        bar(
            d,
            AUDIO_BODY_EXCITE_BAR,
            "Body ext",
            &readout(BODY_EXT_EXCITE, p.knobs[BODY_EXT_EXCITE]),
            p.knobs[BODY_EXT_EXCITE],
            GOLD,
        );
    }

    fn generator_graph(&self, d: &mut Draw, f: &Frame, j: usize) {
        let design = self.controls.view_design();
        let c = SOURCE[j + 11];
        plots::grid(d, GENERATOR_GRAPH, 16);
        let (x, y, w, h) = GENERATOR_GRAPH;
        let at = |t: f32, n: f32| (x + t * w, y + (1. - n.clamp(0., 1.)) * h);
        if let Some((j, text)) = &self.expression {
            let ok = crate::formula::Formula::compile(text).is_ok();
            let prefix = if *j < 2 {
                format!("M{}", j + 3)
            } else {
                format!("G{}", j - 1)
            };
            button(
                d,
                (30., 76., 828., 30.),
                &format!("{prefix}   ƒ   {}▏", text),
                if ok { c } else { ROSE },
                true,
            );
            for (ci, chip_label) in FORMULA_CHIPS.iter().enumerate() {
                quiet(d, formula_chip(ci), chip_label, c, false);
            }
        }
        let g = &design.generators[j];
        if self.expression.is_none() {
            let label = if g.formula.text().is_empty() {
                "Edit formula"
            } else {
                g.formula.text()
            };
            let label = d.fit_text(label, gen_button(4).2 - 20., 13.).into_owned();
            button(d, gen_button(4), &label, c, g.mode == 5);
            choices::select(
                d,
                gen_button(2),
                crate::studio::GENERATOR_MODES[g.mode.min(5) as usize],
                c,
                g.mode != 0,
            );
            self.state(Hit::Generator(3)).draw(d, |d| {
                button(
                    d,
                    gen_button(3),
                    if g.sync { "Sync" } else { "Hz" },
                    c,
                    g.sync,
                );
            });
        }
        let draft = self
            .expression
            .as_ref()
            .and_then(|(_, s)| crate::formula::Formula::compile(s).ok());
        if g.mode == 5 || draft.is_some() {
            let formula = draft.as_ref().unwrap_or(&g.formula);
            let src = if f.voices > 0 { &f.sources } else { &f.shared };
            let preview: [_; 513] = std::array::from_fn(|i| {
                let t = i as f32 / 512.;
                at(t, formula.evaluate(t, g.sample(t), src))
            });
            plots::glow(d, &preview, SOURCE[3]);
        }
        let pts: [_; 129] = std::array::from_fn(|i| {
            let t = i as f32 / 128.;
            at(t, g.sample(t))
        });
        plots::glow(d, &pts, c);
        for &(x, y) in pts.iter().step_by(8) {
            d.circle(x, y, 3., TEXT, true);
        }
    }
    fn gesture_graph(&self, d: &mut Draw, f: &Frame, j: usize) {
        let design = self.controls.view_design();
        let g = &design.gestures[j];
        let c = SOURCE[GESTURE_1 + j];
        let level = if f.voices == 0 {
            0.
        } else if self.global(GESTURE_1 + j) {
            f.shared[GESTURE_1 + j]
        } else {
            f.sources[GESTURE_1 + j]
        };
        if let Some((idx, text)) = &self.expression {
            if *idx == 2 + j {
                let ok = crate::formula::Formula::compile(text).is_ok();
                button(
                    d,
                    (30., 76., 828., 30.),
                    &format!("G{}   ƒ   {}▏", j + 1, text),
                    if ok { c } else { ROSE },
                    true,
                );
                for (ci, chip_label) in FORMULA_CHIPS.iter().enumerate() {
                    quiet(d, formula_chip(ci), chip_label, c, false);
                }
            }
        } else {
            button(
                d,
                GESTURE_MODE_BTN,
                if g.formula_mode { "Formula" } else { "Gesture" },
                c,
                g.formula_mode,
            );
            choices::select(
                d,
                GESTURE_RECIPE_BTN,
                crate::studio::GESTURE_RECIPES
                    [g.recipe as usize % crate::studio::GESTURE_RECIPES.len()],
                c,
                false,
            );
            let expr = if g.formula_mode {
                g.formula.text().to_string()
            } else {
                g.spec.to_formula_string()
            };
            let label = d
                .fit_text(&expr, GESTURE_FORMULA_BTN.2 - 18., 12.)
                .into_owned();
            button(d, GESTURE_FORMULA_BTN, &label, c, g.formula_mode);
        }
        plots::grid(d, GESTURE_GRAPH, 16);
        let (x, y, w, h) = GESTURE_GRAPH;
        let mut trace = self.motion_trace.borrow_mut();
        if trace.source != Some(GESTURE_1 + j) {
            trace.source = Some(GESTURE_1 + j);
            trace.values.clear();
            trace.values.resize(256, level);
        }
        trace.values.pop_front();
        trace.values.push_back(level);
        let points: [_; 256] = std::array::from_fn(|i| {
            let v = trace.values[i].clamp(0., 1.);
            (x + w * i as f32 / 255., y + h * (1. - v))
        });
        plots::glow(d, &points, c);
        d.circle(points[255].0, points[255].1, 4., c, true);

        let driver = crate::studio::GESTURE_DRIVERS
            [g.spec.driver as usize % crate::studio::GESTURE_DRIVERS.len()];
        let combine = crate::studio::GESTURE_COMBINES
            [g.spec.combine as usize % crate::studio::GESTURE_COMBINES.len()];
        let rise_ms = crate::timing::TIMES[g.spec.rise as usize % crate::timing::TIMES.len()];
        let persist_ms = crate::timing::TIMES[g.spec.persist as usize % crate::timing::TIMES.len()];
        let rise_label = if rise_ms == 0 {
            "Rise  Off".into()
        } else {
            format!("Rise  {rise_ms} ms")
        };
        let persist_label = if persist_ms == 0 {
            "Persist  Off".into()
        } else {
            format!("Persist  {persist_ms} ms")
        };
        choices::select(d, GESTURE_DRIVER_BTN, driver, c, false);
        choices::select(d, GESTURE_COMBINE_BTN, combine, c, false);
        choices::select(d, GESTURE_RISE_BTN, &rise_label, c, rise_ms > 0);
        choices::select(d, GESTURE_PERSIST_BTN, &persist_label, c, persist_ms > 0);
        bar(
            d,
            GESTURE_BAR_0,
            "Curve",
            &format!("{:.0}%", g.spec.curve * 100.),
            g.spec.curve,
            c,
        );
        bar(
            d,
            GESTURE_BAR_1,
            "Key (X) tilt",
            &format!("{:+.0}%", (g.spec.key_tilt - 0.5) * 200.),
            g.spec.key_tilt,
            c,
        );
        bar(
            d,
            GESTURE_BAR_2,
            "Slide (Y)",
            &format!("{:+.0}%", (g.spec.slide_mod - 0.5) * 200.),
            g.spec.slide_mod,
            c,
        );
    }
    fn classic_lfo(&self, d: &mut Draw, p: &Patch, f: &Frame, j: usize) {
        let design = self.controls.view_design();
        let lfo = &design.lfos[j];
        let c = SOURCE[j];
        for (option, r) in lfo_buttons(j) {
            let stereo = format!("R  {}°", lfo.stereo.min(4) * 45);
            let (label, on) = match option {
                LfoButton::Custom => (if lfo.custom { "Custom" } else { "Classic" }, lfo.custom),
                LfoButton::Division => (DIVISIONS[lfo.division.min(8)], lfo.division != 0),
                LfoButton::Mode => (MODES[lfo.mode.min(2)], lfo.mode != 0),
                LfoButton::Key => ("Key", lfo.keytrack),
                LfoButton::Stereo => (stereo.as_str(), lfo.stereo != 0),
                LfoButton::Reset => ("Reset", false),
            };
            if matches!(
                option,
                LfoButton::Division | LfoButton::Stereo | LfoButton::Mode
            ) {
                choices::select(d, r, label, c, on)
            } else {
                button(d, r, label, c, on);
            }
        }
        plots::editor(d, j, lfo, f, self.global(j), c);
        for (key, name) in [(RATE_1 + j * 2, "Rate"), (RATE_1 + j * 2 + 1, "Shape")] {
            let r = motion_bar(key);
            self.knob_state(key).draw(d, |d| {
                let muted = if key % 2 == 1 {
                    lfo.division != 0
                } else {
                    lfo.custom
                };
                let ink = if muted { MUTED } else { c };
                if let Some(s) = self.source() {
                    let n = p.depth[s][key];
                    bar(
                        d,
                        r,
                        name,
                        &format!("{:+.0}%", 100. * n),
                        0.5 + n * 0.5,
                        SOURCE[s],
                    );
                    d.outline(r, tint(SOURCE[s], 0.5));
                } else {
                    let text = if muted {
                        if key % 2 == 1 {
                            DIVISIONS[lfo.division.min(8)]
                        } else {
                            "Custom"
                        }
                    } else {
                        &readout(key, p.knobs[key])
                    };
                    bar(d, r, name, text, p.knobs[key], ink);
                }
            });
        }
    }
}
