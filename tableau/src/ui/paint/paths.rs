//! Audio connections and the controls that change them share a signal diagram.
use super::*;

const OSC: [Ink; 3] = [AQUA, IRIS, LIME];

use crate::studio::modulator;
fn cable(d: &mut Draw, a: (f32, f32), b: (f32, f32), ink: Ink, gain: f32) {
    let x = (a.0 + b.0) * 0.5;
    d.stroke_cubic(
        CubicBezier([a, (x, a.1), (x, b.1), b]),
        tint(ink, 0.12 + 0.8 * gain),
        1. + gain * 1.5,
        false,
    );
}

impl Surface {
    pub(super) fn paths(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let k = &f.values;
        let library = self.controls.view_library();
        for r in [PATH_SIGNAL, PATH_MATRIX, PATH_AUDIO] {
            d.panel_fill(r, PANEL);
        }
        self.title(d, 30., 89., "Modulator → Carrier", 14., TEXT);
        for (x, label) in [
            (283.5, "FM"),
            (366.5, "Ring"),
            (449.5, "Sync"),
            (527., "Fold"),
        ] {
            d.with_label_font(|d| d.text_centered(x, 89., label, 12., TEXT));
        }
        let chain = crate::filters::Chain::new(k);
        let status = if chain.links.iter().all(|&link| link <= 0.001) {
            "Parallel".into()
        } else {
            readout(CHAIN_ORDER, k[CHAIN_ORDER])
        };
        quiet(d, PATH_SERIAL, &status, GOLD, false);
        chevron(d, PATH_SERIAL, MUTED);

        for (i, c) in OSC.into_iter().enumerate() {
            let r = path_preview(i);
            let (x, y, w, h) = r;
            let input = modulator(i, k[175 + i]);
            let cy = y + h * 0.5;
            choices::select(
                d,
                osc_rate(i),
                &format!(
                    "Rate   {}",
                    crate::assets::OscRate::LABELS[library.rates[i] as usize]
                ),
                c,
                false,
            );
            d.line(151., y + 14., x, y + 14., c, 1.3);
            plots::grid(d, r, 4);
            for osc in [input, i] {
                let kind = library.engines[osc];
                if !kind.cyclic() {
                    self.generator_plot(d, f, &library, osc, kind, r, OSC[osc]);
                    continue;
                }
                let u = stack(osc);
                let wave: [_; 81] = std::array::from_fn(|j| {
                    let t = j as f32 / 80.;
                    let position = k[POSITIONS[osc]];
                    let a = crate::voice::engine_sample(kind as usize, t, position, || {
                        library.preview(osc, position, t, k[u + 3], k[u + 4])
                    });
                    (
                        x + 2. + (w - 4.) * t,
                        cy - (h * 0.5 - 4.) * a.clamp(-1., 1.),
                    )
                });
                d.poly(&wave, if osc == i { c } else { tint(OSC[osc], 0.55) }, 1.2);
            }
            if d.is_hovered(r) {
                d.outline(r, c);
            }
            for (rank, j) in chain.order.into_iter().enumerate() {
                let filter = path_filter(rank);
                cable(
                    d,
                    (545., cy - 7.),
                    (filter.0, filter.1 + filter.3 * (i + 1) as f32 / 4.),
                    c,
                    k[FILTER_SENDS[j] + i],
                );
            }
        }
        let outputs = chain.output_gains();
        let mut connected = FILTER_SENDS.map(|i| k[i..i + 4].iter().any(|&send| send > 0.001));
        for (rank, j) in chain.order.into_iter().enumerate() {
            if rank > 0 && chain.links[rank - 1] > 0. {
                connected[j] |= connected[chain.order[rank - 1]];
            }
            let c = color(FILTER_KEYS[j]);
            let r = path_filter(rank);
            let (x, y, w, h) = r;
            let cy = y + h * 0.5;
            let [a, b] = core_axes(j);
            let weights = core_weights(k[a], k[b]);
            let name = if k[FILTER_TONES[j] + 1] == 0. {
                MODEL_NAMES[(k[FILTER_MODELS[j]] * 3.).round() as usize].to_owned()
            } else if let Some(n) = weights.iter().position(|v| *v > 0.999) {
                let id = core_corners(j)[n];
                readout(id, k[id])
            } else {
                "Core mix".into()
            };
            let amount = k[FILTER_TONES[j] + 4];
            let y_loop = cy + if rank == 0 { -26. } else { 26. };
            d.poly(
                &[
                    (x + w, cy),
                    (x + w + 12., cy),
                    (x + w + 12., y_loop),
                    (x - 12., y_loop),
                    (x - 12., cy),
                    (x, cy),
                ],
                tint(c, 0.16 + 0.8 * amount),
                1. + amount,
            );
            cable(
                d,
                (x + w, cy),
                (780., 151.),
                c,
                if connected[j] { outputs[j] } else { 0. },
            );
            d.panel(
                r,
                tint(c, if d.is_hovered(r) { 0.21 } else { 0.08 }),
                tint(c, 0.55),
            );
            d.with_label_font(|d| {
                d.text_centered(
                    x + w * 0.5 - 6.,
                    cy + 4.,
                    &format!("F{}   {name}", j + 1),
                    12.,
                    c,
                )
            });
            chevron(d, r, c);
        }
        for (rank, serial) in chain.links.into_iter().enumerate() {
            if serial <= 0.001 {
                continue;
            }
            let y1 = path_filter(rank).1 + path_filter(rank).3;
            let y2 = path_filter(rank + 1).1;
            let y = y2 + (y1 - y2) * 0.24;
            d.line(
                677.,
                y1,
                677.,
                y2,
                tint(GOLD, 0.4 + serial * 0.6),
                1. + serial * 1.6,
            );
            d.poly(
                &[(673., y), (677., y2 + (y1 - y2) * 0.12), (681., y)],
                GOLD,
                1.5,
            );
        }
        d.line(820., 167., 820., 177., LINE, 1.5);
        d.line(820., 235., 820., 279., LINE, 1.5);
        d.with_label_font(|d| d.text_centered(820., 252., "Post fold", 12., TEXT));
        quiet(d, BODY_LINK, "Body", GOLD, k[BODY] > 0.);
        chevron(d, BODY_LINK, GOLD);
        self.title(d, 806., 297., "Amp", 12., SKY);
        d.panel_fill(AMP_PANEL, PANEL);
        self.title(d, 29., 547., "Amp envelope", 14., SKY);
        let amp_mode = self.controls.setup.read().amp_mode;
        choices::select(
            d,
            PATH_AMP_MODE,
            amp_mode.label(),
            SKY,
            amp_mode != crate::performance::AmpMode::Envelope,
        );
        d.line(621., 535., 621., 639., LINE, 1.);
        plots::envelope(d, f, SKY);
        path_controls(|key, r| {
            let c = match key {
                181 => AQUA,
                175..=180 => OSC[(key - 175) % 3],
                _ => OSC[(key - CROSS) / 4],
            };
            let (x, y, w, _) = r;
            if self.knob_state(key).blocked() {
                d.text_centered(x + w * 0.5, y + 29., "—", 13., MUTED);
                return;
            }
            let n = p.knobs[key];
            if (175..=177).contains(&key) {
                let i = key - 175;
                if let Some(s) = self.source() {
                    let depth = p.depth[s][key];
                    bar(
                        d,
                        r,
                        OSC_NAMES[i],
                        &format!("{:+.1}%", 100. * depth),
                        0.5 + depth * 0.5,
                        SOURCE[s],
                    );
                } else {
                    let input = modulator(i, k[key]);
                    choices::select(
                        d,
                        r,
                        &format!(
                            "{} → {}",
                            if input == i {
                                "Self"
                            } else {
                                ["Osc A", "Osc B", "Osc C"][input]
                            },
                            OSC_NAMES[i]
                        ),
                        c,
                        k[key] > 0.,
                    );
                }
                return;
            }
            let mut layout = KnobLayout::new(r);
            layout.cy = y + 23.;
            layout.radius = 17.;
            layout.label_y = y;
            layout.value_y = y + 54.;
            layout.value_size = 11.;
            let center = (layout.cx, layout.cy);
            if d.is_hovered(r) {
                d.soft_circle(center.0, center.1, 26., tint(c, 0.3));
            }
            if let Some(s) = self.source() {
                depth_knob(d, &layout, "", s, p.depth[s][key], d.is_hovered(r));
            } else {
                d.knob_with_layout(&layout, "", &readout(key, n), n, c, false);
                if let Some(s) = p.depth.iter().position(|row| row[key].abs() > 1e-5) {
                    d.circle(center.0 + 20., y + 12., 1.9, SOURCE[s], true);
                }
                if (k[key] - n).abs() > 0.001 {
                    plots::range(d, center, 21., k[key], k[key], TEXT);
                }
            }
        });
        self.network_matrix(d, p, f);
        self.title(d, 638., PATH_AUDIO.1 + 20., "Audio rate", 14., TEXT);
        let design = self.controls.view_design();
        for (i, ink) in OSC.into_iter().take(2).enumerate() {
            plots::low_freq(
                d,
                i,
                (640. + i as f32 * 118., PATH_AUDIO.1 + 26., 98., 26.),
                f,
                ink,
                self.global(i),
                &design.lfos[i],
            );
        }
        for (r, key, label, ink) in [
            (PATH_EXT_MAIN, AUDIO_EXT_MAIN, "Ext Main", SOURCE[MAIN_MOD]),
            (PATH_EXT_AUX, AUDIO_EXT_AUX, "Ext Aux", SOURCE[AUX_MOD]),
        ] {
            bar(d, r, label, &readout(key, p.knobs[key]), p.knobs[key], ink);
        }
    }

    fn network_matrix(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        self.title(d, 30., PATH_MATRIX.1 + 34., "Matrix", 14., TEXT);
        for (j, label) in ["Phase", "FM", "Ring"].into_iter().enumerate() {
            quiet(d, network_tab(j), label, IRIS, j == self.network);
        }
        for (i, c) in OSC.into_iter().enumerate() {
            let r = network_cell(NETWORK + i);
            d.text_centered(
                r.0 + r.2 * 0.5,
                r.1 - 6.,
                &format!("From {}", OSC_NAMES[i]),
                11.,
                c,
            );
            self.title(
                d,
                31.,
                network_cell(NETWORK + 3 * i).1 + 21.,
                &format!("To Osc {}", OSC_NAMES[i]),
                12.,
                c,
            );
        }
        let engines = self.engines();
        let start = NETWORK + 9 * self.network;
        for key in (start..start + 9).chain([MATRIX_MIX]) {
            let r = network_cell(key);
            if !path_enabled(engines, key) {
                d.text_centered(r.0 + r.2 * 0.5, r.1 + 18., "—", 13., MUTED);
                continue;
            }
            let label = if key == MATRIX_MIX { "Matrix mix" } else { "" };
            let c = if key == MATRIX_MIX {
                IRIS
            } else {
                OSC[(key - NETWORK) % 3]
            };
            if let Some(s) = self.source() {
                let amount = p.depth[s][key];
                bar(
                    d,
                    r,
                    label,
                    &format!("{:+.1}%", amount * 100.),
                    0.5 + amount * 0.5,
                    SOURCE[s],
                );
            } else {
                let amount = p.knobs[key];
                let live = f.values[key];
                bar(d, r, label, &format!("{:.1}%", amount * 100.), amount, c);
                if f.voices > 0 && (live - amount).abs() > 0.002 {
                    d.circle(
                        r.0 + 3. + (r.2 - 6.) * live,
                        r.1 + r.3 - 8.5,
                        2.,
                        TEXT,
                        true,
                    );
                }
            }
        }
    }
}
