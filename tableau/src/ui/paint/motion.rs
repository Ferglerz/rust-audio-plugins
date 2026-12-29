use super::*;

// A short history of the visible source, sampled only while its editor is open.
#[derive(Default)]
pub(in crate::ui) struct MotionTrace {
    source: Option<usize>,
    values: std::collections::VecDeque<f32>,
}
impl Surface {
    pub(super) fn motion(&self, d: &mut Draw, p: &Patch, f: &Frame, s: usize) {
        if matches!(s, MAIN_MOD | AUX_MOD) {
            self.audio_input_panel(d, p, f, s - MAIN_MOD);
            return;
        }
        d.panel(MOTION_PANEL, PANEL, LINE);
        if AMP_SOURCES.contains(&s) {
            self.title(d, 32., 96., "Source envelopes", 17., TEXT);
            let design = self.controls.design.read();
            let routing = design.amp_routing;
            let sections = design.bypass;
            envelope_link(d, ENV_PAGE_LINK, !design.split_envelopes);
            drop(design);
            self.draw_inline_spread(
                d,
                p,
                f,
                crate::unison::SpreadRow::AmpTiming,
                ENV_SPREAD_SLIDER,
                ENV_SPREAD_GRID,
                "Amp timing",
                AQUA,
            );
            choices::select(
                d,
                ENV_MODE,
                self.controls.setup.read().amp_mode.label(),
                SKY,
                false,
            );
            let retrigger = self.controls.setup.read().retrigger;
            let bypass = sections.sources(self.controls.library.read().bypass);
            let dimmed = d.dimmed;
            for (row, src) in AMP_SOURCES.into_iter().enumerate() {
                let c = SOURCE[src];
                let r = env_handle(row);
                d.line(30., r.1 - 14., 860., r.1 - 14., LINE, 1.);
                if d.is_hovered(r) || self.source() == Some(src) {
                    d.panel_fill(r, tint(c, 0.10));
                }
                self.title(d, r.0 + 9., r.1 + 21., SOURCES[src], 14., c);
                for (i, label) in ["A", "B", "C", "Feed"].into_iter().enumerate() {
                    d.dimmed |= bypass[i];
                    button(d, env_target(row, i), label, c, routing.targets[row].includes(i));
                    d.dimmed = dimmed;
                }
                let op = routing.ops[row] as usize;
                choices::select(d, env_op(row), ENV_OPS[op], c, op != 0);
                d.with_label_font(|d| d.text(r.0 + 9., r.1 + 84., "Retrigger", 12., TEXT));
                let mode = retrigger[row];
                choices::select(
                    d,
                    env_retrigger(row),
                    mode.label(),
                    c,
                    mode != crate::performance::Retrigger::Follow,
                );
                plots::env_graph(d, env_plot(row), f, ADSR[row], src, c, self.global(src));
            }
            return;
        }
        let c = SOURCE[s];
        let level = if matches!(s, CHORD_SIZE | CHORD_SPAN | GAIN_REDUCTION) {
            f.shared[s]
        } else if s == PITCH_WHEEL && f.voices == 0 {
            2. * f.wheels[0] - 1.
        } else if f.voices == 0 {
            0.
        } else if self.global(s) {
            f.shared[s]
        } else {
            f.sources[s]
        };
        if self.expression.is_none() {
            self.title(d, 36., 100., SOURCES[s], 17., c);
            d.text_right(253., 99., &format!("{:.1}%", level * 100.), 13., c);
        }
        match s {
            0 | 1 => self.classic_lfo(d, p, f, s),
            15..=20 => self.curves(d, f, s - 13),
            11 | 12 => self.generator_graph(d, f, s - 11),
            VELOCITY | PRESSURE | SLIDE => {
                let j = EXPRESSION_SOURCES.iter().position(|&id| id == s).unwrap();
                self.gesture_graph(d, level, j);
            }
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
                    let n = if matches!(s, 7..=10) || bipolar_source(s) {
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
    fn gesture_graph(&self, d: &mut Draw, level: f32, j: usize) {
        use crate::studio::{ExpressionMode, GESTURE_RECIPES};
        let design = self.controls.view_design();
        let g = &design.gestures[j];
        let c = SOURCE[EXPRESSION_SOURCES[j]];
        if let Some((idx, text)) = &self.expression {
            if *idx == 2 + j {
                let ok = crate::formula::Formula::compile(text).is_ok();
                button(
                    d,
                    (30., 76., 828., 30.),
                    &format!("{}   ƒ   {}▏", SOURCES[EXPRESSION_SOURCES[j]], text),
                    if ok { c } else { ROSE },
                    true,
                );
                for (ci, chip_label) in FORMULA_CHIPS.iter().enumerate() {
                    quiet(d, formula_chip(ci), chip_label, c, false);
                }
            }
        } else {
            choices::select(d, GESTURE_MODE_BTN, ExpressionMode::LABELS[g.mode as usize], c,
                g.mode != ExpressionMode::Direct);
            match g.mode {
                ExpressionMode::Direct => (),
                ExpressionMode::Shaped => choices::select(
                    d, GESTURE_RECIPE_BTN, GESTURE_RECIPES[g.recipe as usize % GESTURE_RECIPES.len()], c, false,
                ),
                ExpressionMode::Formula => {
                    let label = d.fit_text(g.formula.text(), GESTURE_FORMULA_BTN.2 - 18., 12.).into_owned();
                    button(d, GESTURE_FORMULA_BTN, &label, c, true);
                }
            }
        }
        let mut graph = GESTURE_GRAPH;
        graph.3 = match g.mode {
            ExpressionMode::Direct => 500.,
            ExpressionMode::Formula => GESTURE_RISE_BTN.1 - 16. - graph.1,
            ExpressionMode::Shaped => graph.3,
        };
        if self.expression.is_some() {
            graph.1 += 20.;
            graph.3 -= 20.;
        }
        plots::grid(d, graph, 16);
        let (x, y, w, h) = graph;
        let mut trace = self.motion_trace.borrow_mut();
        if trace.source != Some(EXPRESSION_SOURCES[j]) {
            trace.source = Some(EXPRESSION_SOURCES[j]);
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

        if g.mode == crate::studio::ExpressionMode::Direct {
            return;
        }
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
        choices::select(d, GESTURE_RISE_BTN, &rise_label, c, rise_ms > 0);
        choices::select(d, GESTURE_PERSIST_BTN, &persist_label, c, persist_ms > 0);
        if g.mode != crate::studio::ExpressionMode::Shaped {
            return;
        }
        choices::select(d, GESTURE_DRIVER_BTN, driver, c, false);
        choices::select(d, GESTURE_COMBINE_BTN, combine, c, false);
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
        for (key, name) in [
            (RATE_1 + j * 2, "Rate"),
            (AUDIO + j, "Audio rate"),
            (RATE_1 + j * 2 + 1, "Shape"),
        ] {
            let r = motion_bar(key);
            self.knob_state(key).draw(d, |d| {
                let muted = (key == RATE_1 + j * 2 && lfo.division != 0)
                    || (key == RATE_1 + j * 2 + 1 && lfo.custom);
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
