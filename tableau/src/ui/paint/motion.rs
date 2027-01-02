use super::*;

// A short history of the visible source, sampled only while its editor is open.
#[derive(Default)]
pub(in crate::ui) struct MotionTrace {
    source: Option<usize>,
    values: std::collections::VecDeque<f32>,
}

impl Surface {
    fn source_level(&self, f: &Frame, s: usize) -> f32 {
        if matches!(s, CHORD_SIZE | CHORD_SPAN | GAIN_REDUCTION) {
            f.shared[s]
        } else if (ORBIT_SPEED..=ORBIT_PROXIMITY).contains(&s) {
            if f.voices == 0 {
                f.shared[s]
            } else {
                f.sources[s]
            }
        } else if s == PITCH_WHEEL && f.voices == 0 {
            2. * f.wheels[0] - 1.
        } else if f.voices == 0 {
            0.
        } else if self.global(s) {
            f.shared[s]
        } else {
            f.sources[s]
        }
    }

    fn draw_expanded_header(&self, d: &mut Draw, row_y: f32, s: usize, level: f32) {
        let c = SOURCE[s];
        let handle = motion_source_handle(row_y);
        if d.is_hovered(handle) || self.source() == Some(s) {
            d.panel_fill(handle, tint(c, 0.10));
        }
        d.rect(28., row_y + 13., 3., 16., c);
        self.title(d, 38., row_y + 27., SOURCES[s], 15., c);
        d.text_right(216., row_y + 26., &format!("{:.1}%", level * 100.), 12.5, c);
    }

    fn draw_collapsed_frame(
        &self,
        d: &mut Draw,
        r: Rect,
        title: &str,
        subtitle: &str,
        sub_ink: Ink,
        ink: Ink,
    ) {
        let y = r.1;
        let hover = d.is_hovered(r);
        d.panel_fill(r, PANEL);
        if hover {
            d.panel_fill(r, tint(ink, 0.08));
            d.outline(r, tint(ink, 0.45));
        }
        d.rect(24., y + 12., 3., r.3 - 24., ink);
        self.title(d, 33., y + r.3 * 0.5 - 2., title, 13.5, TEXT);
        let sub = d.fit_text(subtitle, 96., 11.);
        d.text(33., y + r.3 * 0.5 + 15., &sub, 11., sub_ink);
        quiet(d, motion_expand_btn(r), "Expand ›", ink, hover);
    }

    fn draw_live_trace(
        &self,
        d: &mut Draw,
        graph: Rect,
        s: usize,
        level: f32,
        c: Ink,
        bipolar: bool,
    ) {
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
            let n = if bipolar { 0.5 + v * 0.5 } else { v };
            (x + w * i as f32 / 255., y + h * (1. - n.clamp(0., 1.)))
        });
        plots::glow(d, &points, c);
        d.circle(points[255].0, points[255].1, 4., c, true);
    }

    pub(super) fn motion(&self, d: &mut Draw, p: &Patch, f: &Frame, s: usize) {
        if matches!(s, MAIN_MOD | AUX_MOD) {
            self.audio_input_panel(d, p, f, s - MAIN_MOD);
            return;
        }
        if AMP_SOURCES.contains(&s) {
            self.amp_envelopes_page(d, p, f);
            return;
        }
        match ModGroup::collapsible_for(s) {
            Some(ModGroup::Macros) => self.macros_page(d, p, f, s - 9),
            Some(ModGroup::Lfos) => {
                let exp = LFO_SOURCES.iter().position(|&id| id == s).unwrap();
                self.lfos_page(d, p, f, exp);
            }
            Some(ModGroup::ModEnvs) => self.mod_envs_page(d, f, s - 17),
            Some(ModGroup::Random) => self.random_page(d, p, f, s - 7),
            Some(ModGroup::Expression) => self.expression_page(d, f, gesture_row_index(s)),
            _ => {
                d.panel(MOTION_PANEL, PANEL, LINE);
                let c = SOURCE[s];
                let level = self.source_level(f, s);
                self.draw_expanded_header(d, MOTION_PANEL.1, s, level);
                self.draw_live_trace(
                    d,
                    (36., 116., 822., 516.),
                    s,
                    level,
                    c,
                    bipolar_source(s),
                );
            }
        }
    }

    fn amp_envelopes_page(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        d.panel(MOTION_PANEL, PANEL, LINE);
        self.title(d, 32., 96., "Source envelopes", 17., TEXT);
        let design = self.controls.design.read();
        let routing = design.amp_routing;
        let sections = design.bypass;
        self.draw_envelope_link(d, ENV_PAGE_LINK, p, f);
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
                button(
                    d,
                    env_target(row, i),
                    label,
                    c,
                    routing.targets[row].includes(i),
                );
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
            let start = env_edit_key(&p.knobs, ADSR[row]);
            plots::env_graph(d, env_plot(row), f, start, src, c, self.global(src));
        }
    }

    fn macros_page(&self, d: &mut Draw, p: &Patch, f: &Frame, exp: usize) {
        let design = self.controls.view_design();
        for (j, &s) in MACRO_SOURCES.iter().enumerate() {
            let r = macro_row(j, exp);
            let c = SOURCE[s];
            let n = self.controls.macros[j].amount.value();
            let level = self.source_level(f, s);
            if j != exp {
                if j < 2 {
                    let base = MATH + j * 7;
                    let op = crate::studio::pick(p.knobs[base], crate::studio::OPS.len());
                    let op_name = crate::studio::OPS[op];
                    self.draw_collapsed_frame(
                        d,
                        r,
                        SOURCES[s],
                        op_name,
                        if op != 0 { c } else { MUTED },
                        c,
                    );
                    let bar_y = r.1 + r.3 * 0.5;
                    slider_fill(d, (140., bar_y, 160.), 5., 0., n, c);
                    if f.voices > 0 {
                        let live_x = 140. + 160. * (0.5 + 0.5 * level).clamp(0., 1.);
                        d.circle(live_x, bar_y, 2.5, TEXT, true);
                    }
                    let mut summary = format!("Amount {:.0}%", n * 100.);
                    if op != 0 {
                        let x_src = crate::studio::pick(p.knobs[base + 1], SOURCES.len());
                        summary.push_str(&format!("  ·  X {}", SOURCES[x_src]));
                        if matches!(op, 1..=4 | 7 | 8) {
                            let y_src = crate::studio::pick(p.knobs[base + 2], SOURCES.len());
                            summary.push_str(&format!("  ·  Y {}", SOURCES[y_src]));
                        }
                    }
                    let fit = d.fit_text(&summary, 434., 11.5);
                    d.text(326., r.1 + r.3 * 0.5 + 4., &fit, 11.5, MUTED);
                } else {
                    let g = &design.generators[j - 2];
                    let mode_label = crate::studio::GENERATOR_MODES[g.mode.min(5) as usize];
                    self.draw_collapsed_frame(
                        d,
                        r,
                        SOURCES[s],
                        mode_label,
                        if g.mode != 0 { c } else { MUTED },
                        c,
                    );
                    plots::generator_preview(d, (140., r.1 + 8., 160., r.3 - 16.), g, f, c);
                    let summary = if g.mode == 0 {
                        format!("Amount {:.0}%", n * 100.)
                    } else if g.mode == 5 && !g.formula.text().is_empty() {
                        format!(
                            "Speed {}  ·  ƒ {}",
                            availability::macro_rate(g.sync, n),
                            g.formula.text()
                        )
                    } else {
                        format!("Speed {}", availability::macro_rate(g.sync, n))
                    };
                    let fit = d.fit_text(&summary, 434., 11.5);
                    d.text(326., r.1 + r.3 * 0.5 + 4., &fit, 11.5, MUTED);
                }
                continue;
            }
            d.panel_fill(r, PANEL);
            let editing_this = matches!(self.expression, Some((idx, _)) if j >= 2 && idx == j - 2);
            if !editing_this {
                self.draw_expanded_header(d, r.1, s, level);
            }
            if j < 2 {
                self.draw_live_trace(d, macro_trace_rect(j), s, level, c, true);
                bar(
                    d,
                    macro_amount(s),
                    "Amount",
                    &format!("{:.0}%", n * 100.),
                    n,
                    c,
                );
            } else {
                self.generator_graph(d, f, j - 2);
                let g = &design.generators[j - 2];
                let (label, text) = if g.mode != 0 {
                    ("Speed", availability::macro_rate(g.sync, n))
                } else {
                    ("Amount", format!("{:.0}%", 100. * n))
                };
                bar(d, macro_amount(s), label, &text, n, c);
            }
        }
    }

    fn lfos_page(&self, d: &mut Draw, p: &Patch, f: &Frame, exp: usize) {
        let design = self.controls.view_design();
        for (row, &s) in LFO_SOURCES.iter().enumerate() {
            let r = lfo_row(row, exp);
            let c = SOURCE[s];
            let level = self.source_level(f, s);
            if row != exp {
                let lfo = if row < 2 {
                    &design.lfos[row]
                } else {
                    &design.curves.shapes[row - 2]
                };
                let mode_name = MODES[lfo.mode.min(2)];
                self.draw_collapsed_frame(
                    d,
                    r,
                    SOURCES[s],
                    mode_name,
                    if lfo.mode != 0 { c } else { MUTED },
                    c,
                );
                plots::low_freq(
                    d,
                    s,
                    (140., r.1 + 8., 160., r.3 - 16.),
                    f,
                    c,
                    self.global(s),
                    lfo,
                );
                let mut parts = Vec::new();
                if row < 2 {
                    let speed = if lfo.division != 0 {
                        DIVISIONS[lfo.division.min(8)].to_owned()
                    } else {
                        readout(RATE_1 + row * 2, p.knobs[RATE_1 + row * 2])
                    };
                    parts.push(speed);
                    let shape = if lfo.custom {
                        "Custom".to_owned()
                    } else {
                        readout(RATE_1 + row * 2 + 1, p.knobs[RATE_1 + row * 2 + 1])
                    };
                    parts.push(shape);
                    if p.knobs[AUDIO + row] > 0.001 {
                        parts.push(format!("Audio {}", readout(AUDIO + row, p.knobs[AUDIO + row])));
                    }
                    if lfo.stereo != 0 {
                        parts.push(format!("R {}°", lfo.stereo.min(4) * 45));
                    }
                    if lfo.keytrack {
                        parts.push("Key".to_owned());
                    }
                } else {
                    let speed = if lfo.division != 0 {
                        DIVISIONS[lfo.division.min(8)].to_owned()
                    } else {
                        format!("{:.2} Hz", rate(design.curves.rates[row - 2]))
                    };
                    parts.push(speed);
                    if lfo.keytrack {
                        parts.push("Key".to_owned());
                    }
                }
                let summary = parts.join("  ·  ");
                let fit = d.fit_text(&summary, 434., 11.5);
                d.text(326., r.1 + r.3 * 0.5 + 4., &fit, 11.5, MUTED);
                continue;
            }
            d.panel_fill(r, PANEL);
            self.draw_expanded_header(d, r.1, s, level);
            if row < 2 {
                self.classic_lfo(d, p, f, row);
            } else {
                self.curves(d, f, row);
            }
        }
    }

    fn mod_envs_page(&self, d: &mut Draw, f: &Frame, exp: usize) {
        let design = self.controls.view_design();
        for (row, &s) in MOD_ENV_SOURCES.iter().enumerate() {
            let r = mod_env_row(row, exp);
            let c = SOURCE[s];
            let j = row + 4;
            let level = self.source_level(f, s);
            if row != exp {
                let lfo = &design.curves.shapes[j - 2];
                let mode_name = ["Sustain", "Loop", "Once"][lfo.mode.min(2)];
                self.draw_collapsed_frame(
                    d,
                    r,
                    SOURCES[s],
                    mode_name,
                    if lfo.mode != 0 { c } else { MUTED },
                    c,
                );
                plots::curve_env_preview(
                    d,
                    s,
                    (140., r.1 + 8., 160., r.3 - 16.),
                    f,
                    c,
                    self.global(s),
                    lfo,
                );
                let mut parts = Vec::new();
                let dur = if lfo.division != 0 {
                    DIVISIONS[lfo.division.min(8)].to_owned()
                } else {
                    time_label(1000. / rate(design.curves.rates[j - 2]))
                };
                parts.push(dur);
                let (start, hold) = design.curves.bounds(j - 2);
                if lfo.mode == 0 {
                    parts.push(format!("Hold {}", hold + 1));
                } else if lfo.mode == 1 {
                    parts.push(format!("Loop {}–{}", start + 1, hold + 1));
                }
                if lfo.keytrack {
                    parts.push("Key".to_owned());
                }
                let summary = parts.join("  ·  ");
                let fit = d.fit_text(&summary, 434., 11.5);
                d.text(326., r.1 + r.3 * 0.5 + 4., &fit, 11.5, MUTED);
                continue;
            }
            d.panel_fill(r, PANEL);
            self.draw_expanded_header(d, r.1, s, level);
            self.curves(d, f, j);
        }
    }

    fn random_page(&self, d: &mut Draw, p: &Patch, f: &Frame, exp: usize) {
        for (row, &s) in RANDOM_SOURCES.iter().enumerate() {
            let r = random_row(row, exp);
            let c = SOURCE[s];
            let key = RANDOM + row;
            let level = self.source_level(f, s);
            if row != exp {
                let rate_text = readout(key, p.knobs[key]);
                self.draw_collapsed_frame(d, r, SOURCES[s], &rate_text, c, c);
                let bar_y = r.1 + r.3 * 0.5;
                meter_fill(d, (160., bar_y, 260.), 5., 0.5, 0.5 + 0.5 * level, c);
                d.square_rect(160. + 130. - 0.5, bar_y - 4., 1., 8., MUTED);
                let summary = if let Some(src) = self.source() {
                    format!("Rate {:+.0}%", p.depth[src][key] * 100.)
                } else {
                    format!("Rate {rate_text}")
                };
                d.text(444., r.1 + r.3 * 0.5 + 4., &summary, 11.5, MUTED);
                continue;
            }
            d.panel_fill(r, PANEL);
            self.draw_expanded_header(d, r.1, s, level);
            self.draw_live_trace(d, random_trace_rect(row), s, level, c, true);
            if let Some(src) = self.source() {
                let amount = p.depth[src][key];
                bar(
                    d,
                    random_page_bar(row),
                    "Rate",
                    &format!("{:+.0}%", amount * 100.),
                    0.5 + amount * 0.5,
                    SOURCE[src],
                );
            } else {
                bar(
                    d,
                    random_page_bar(row),
                    "Rate",
                    &readout(key, p.knobs[key]),
                    p.knobs[key],
                    c,
                );
            }
        }
    }

    fn expression_page(&self, d: &mut Draw, f: &Frame, exp: usize) {
        use crate::studio::{ExpressionMode, GESTURE_DRIVERS, GESTURE_RECIPES};
        let design = self.controls.view_design();
        for (row, &s) in EXPRESSION_ORDER.iter().enumerate() {
            let r = gesture_row(row, exp);
            let c = SOURCE[s];
            let j = EXPRESSION_SOURCES.iter().position(|&id| id == s).unwrap();
            let g = &design.gestures[j];
            let level = self.source_level(f, s);
            if row != exp {
                let mode_name = ExpressionMode::LABELS[g.mode as usize];
                self.draw_collapsed_frame(
                    d,
                    r,
                    SOURCES[s],
                    mode_name,
                    if g.mode != ExpressionMode::Direct {
                        c
                    } else {
                        MUTED
                    },
                    c,
                );
                let bar_y = r.1 + r.3 * 0.5;
                meter_fill(d, (150., bar_y, 140.), 5., 0., level, c);
                let mut parts = Vec::new();
                match g.mode {
                    ExpressionMode::Direct => parts.push(format!("{:.0}%", level * 100.)),
                    ExpressionMode::Shaped => {
                        parts.push(
                            GESTURE_RECIPES[g.recipe as usize % GESTURE_RECIPES.len()].to_owned(),
                        );
                        parts.push(
                            GESTURE_DRIVERS[g.spec.driver as usize % GESTURE_DRIVERS.len()]
                                .to_owned(),
                        );
                    }
                    ExpressionMode::Formula => {
                        parts.push(format!("ƒ {}", g.formula.text()));
                    }
                }
                if g.mode != ExpressionMode::Direct {
                    let rise =
                        crate::timing::TIMES[g.spec.rise as usize % crate::timing::TIMES.len()];
                    let persist = crate::timing::TIMES
                        [g.spec.persist as usize % crate::timing::TIMES.len()];
                    if rise > 0 {
                        parts.push(format!("Rise {rise} ms"));
                    }
                    if persist > 0 {
                        parts.push(format!("Persist {persist} ms"));
                    }
                }
                let summary = parts.join("  ·  ");
                let fit = d.fit_text(&summary, 448., 11.5);
                d.text(312., r.1 + r.3 * 0.5 + 4., &fit, 11.5, MUTED);
                continue;
            }
            d.panel_fill(r, PANEL);
            let editing_this = matches!(self.expression, Some((idx, _)) if idx == 2 + j);
            if !editing_this {
                self.draw_expanded_header(d, r.1, s, level);
            }
            self.gesture_graph(d, level, row, j);
        }
    }

    fn generator_graph(&self, d: &mut Draw, f: &Frame, j: usize) {
        let design = self.controls.view_design();
        let c = SOURCE[j + 11];
        let row_y = macro_row(2 + j, 2 + j).1;
        let editing_this = matches!(self.expression, Some((idx, _)) if idx == j);
        let graph = generator_graph_rect(j, editing_this);
        plots::grid(d, graph, 16);
        let (x, y, w, h) = graph;
        let at = |t: f32, n: f32| (x + t * w, y + (1. - n.clamp(0., 1.)) * h);
        if let Some((idx, text)) = &self.expression {
            if *idx == j {
                let ok = crate::formula::Formula::compile(text).is_ok();
                button(
                    d,
                    (36., row_y + 8., 822., 28.),
                    &format!("M{}   ƒ   {}▏", j + 3, text),
                    if ok { c } else { ROSE },
                    true,
                );
                for (ci, chip_label) in FORMULA_CHIPS.iter().enumerate() {
                    quiet(d, formula_chip(row_y, ci), chip_label, c, false);
                }
            }
        }
        let g = &design.generators[j];
        if !editing_this {
            let label = if g.formula.text().is_empty() {
                "Edit formula"
            } else {
                g.formula.text()
            };
            let btn = gen_button(j, 4);
            let label = d.fit_text(label, btn.2 - 20., 13.).into_owned();
            button(d, btn, &label, c, g.mode == 5);
            choices::select(
                d,
                gen_button(j, 2),
                crate::studio::GENERATOR_MODES[g.mode.min(5) as usize],
                c,
                g.mode != 0,
            );
            self.state(Hit::Generator(3)).draw(d, |d| {
                button(
                    d,
                    gen_button(j, 3),
                    if g.sync { "Sync" } else { "Hz" },
                    c,
                    g.sync,
                );
            });
        }
        let draft = self
            .expression
            .as_ref()
            .filter(|(idx, _)| *idx == j)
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
        for &(px, py) in pts.iter().step_by(8) {
            d.circle(px, py, 3., TEXT, true);
        }
    }

    fn gesture_graph(&self, d: &mut Draw, level: f32, row: usize, j: usize) {
        use crate::studio::{ExpressionMode, GESTURE_RECIPES};
        let design = self.controls.view_design();
        let g = &design.gestures[j];
        let s = EXPRESSION_SOURCES[j];
        let c = SOURCE[s];
        let row_y = gesture_row(row, row).1;
        let editing_this = matches!(self.expression, Some((idx, _)) if idx == 2 + j);
        if let Some((idx, text)) = &self.expression {
            if *idx == 2 + j {
                let ok = crate::formula::Formula::compile(text).is_ok();
                button(
                    d,
                    (36., row_y + 8., 822., 28.),
                    &format!("{}   ƒ   {}▏", SOURCES[s], text),
                    if ok { c } else { ROSE },
                    true,
                );
                for (ci, chip_label) in FORMULA_CHIPS.iter().enumerate() {
                    quiet(d, formula_chip(row_y, ci), chip_label, c, false);
                }
            }
        } else {
            choices::select(
                d,
                gesture_mode_btn(row),
                ExpressionMode::LABELS[g.mode as usize],
                c,
                g.mode != ExpressionMode::Direct,
            );
            match g.mode {
                ExpressionMode::Direct => (),
                ExpressionMode::Shaped => choices::select(
                    d,
                    gesture_recipe_btn(row),
                    GESTURE_RECIPES[g.recipe as usize % GESTURE_RECIPES.len()],
                    c,
                    false,
                ),
                ExpressionMode::Formula => {
                    let btn = gesture_formula_btn(row);
                    let label = d.fit_text(g.formula.text(), btn.2 - 18., 12.).into_owned();
                    button(d, btn, &label, c, true);
                }
            }
        }
        let graph = gesture_graph_rect(row, g.mode, editing_this);
        self.draw_live_trace(d, graph, s, level, c, false);

        if g.mode == ExpressionMode::Direct {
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
        choices::select(d, gesture_rise_btn(row), &rise_label, c, rise_ms > 0);
        choices::select(
            d,
            gesture_persist_btn(row),
            &persist_label,
            c,
            persist_ms > 0,
        );
        if g.mode != ExpressionMode::Shaped {
            return;
        }
        choices::select(d, gesture_driver_btn(row), driver, c, false);
        choices::select(d, gesture_combine_btn(row), combine, c, false);
        bar(
            d,
            gesture_bar(row, 0),
            "Curve",
            &format!("{:.0}%", g.spec.curve * 100.),
            g.spec.curve,
            c,
        );
        bar(
            d,
            gesture_bar(row, 1),
            "Key (X) tilt",
            &format!("{:+.0}%", (g.spec.key_tilt - 0.5) * 200.),
            g.spec.key_tilt,
            c,
        );
        bar(
            d,
            gesture_bar(row, 2),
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
