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

    fn generator_graph(&self, d: &mut Draw, f: &Frame, j: usize) {
        let design = self.controls.view_design();
        let c = SOURCE[j + 11];
        plots::grid(d, GENERATOR_GRAPH, 16);
        let (x, y, w, h) = GENERATOR_GRAPH;
        let at = |t: f32, n: f32| (x + t * w, y + (1. - n.clamp(0., 1.)) * h);
        if let Some((j, text)) = &self.expression {
            let ok = crate::formula::Formula::compile(text).is_ok();
            button(
                d,
                (30., 76., 828., 30.),
                &format!("M{}   ƒ   {}▏", j + 3, text),
                if ok { c } else { ROSE },
                true,
            );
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
