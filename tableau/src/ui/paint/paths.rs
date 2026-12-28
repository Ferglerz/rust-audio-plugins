//! Audio paths on Flow and the modulation matrix in the oscillator editor.
use super::*;
use crate::filters::Chain;
use crate::input::{AuxSendSource, BodyExciteSource};
use crate::studio::{modulator, BodyPlace};

const SILENT: f32 = 0.001;

fn mid_y(r: Rect) -> f32 {
    r.1 + r.3 * 0.5
}

fn right(r: Rect) -> f32 {
    r.0 + r.2
}

fn node_frame(d: &mut Draw, r: Rect, c: Ink, focus: bool) {
    let hover = d.is_hovered(r);
    d.panel(
        r,
        tint(
            c,
            if hover {
                0.25
            } else if focus {
                0.14
            } else {
                0.055
            },
        ),
        tint(
            c,
            if hover {
                1.
            } else if focus {
                0.82
            } else {
                0.37
            },
        ),
    );
    chevron(d, r, c);
}

fn node(d: &mut Draw, r: Rect, label: &str, c: Ink, focus: bool) {
    node_frame(d, r, c, focus);
    d.with_label_font(|d| {
        let text = d.fit_text(label, r.2 - 21., 12.);
        d.text_centered(r.0 + r.2 * 0.5 - 5., mid_y(r) + 4., &text, 12., c)
    });
}

fn wire(d: &mut Draw, points: &[(f32, f32)], ink: Ink, gain: f32, focus: bool) {
    let weight = gain.clamp(0., 1.);
    let opacity = if focus {
        0.94
    } else if gain > SILENT {
        0.42 + 0.42 * weight
    } else {
        0.11
    };
    d.poly(
        points,
        tint(ink, opacity),
        1. + 1.5 * weight + if focus { 0.65 } else { 0. },
    );
}

// A constant horizontal speed gives both painting and hit testing the same
// curve. Separate the four send sockets on each filter for precise selection.
fn socket(source: usize, rank: usize, t: f32) -> (f32, f32) {
    let a = path_preview(source);
    let b = path_filter(rank);
    let y = mid_y(a) + (rank as f32 - 1.) * 6.;
    let dest_y = mid_y(b) + (source as f32 - 1.5) * 7.;
    (
        right(a) + (DRIVE_PANEL.0 - right(a)) * t,
        y + (dest_y - y) * t * t * (3. - 2. * t),
    )
}

fn send_at(x: f32, y: f32, chain: Chain, k: &[f32; N]) -> Option<usize> {
    let left = right(path_preview(0));
    let t = (x - left) / (DRIVE_PANEL.0 - left);
    if !(0. ..=1.).contains(&t) {
        return None;
    }
    let mut nearest = None;
    let mut best = 5.;
    for (rank, j) in chain.order.into_iter().enumerate() {
        for source in 0..4 {
            let key = FILTER_SENDS[j] + source;
            let distance = (socket(source, rank, t).1 - y).abs();
            // At crossings prefer the enabled connection.
            let score = distance + if k[key] <= SILENT { 1. } else { 0. };
            if score < best {
                best = score;
                nearest = Some(key);
            }
        }
    }
    nearest
}

fn osc_wave(d: &mut Draw, r: Rect, f: &Frame, osc: usize, ink: Ink, enabled: bool) {
    use crate::engine::OSC_HISTORY;
    let mid = r.1 + 37.;
    let x = r.0 + 10.;
    let width = r.2 - 30.;
    d.poly(&[(x, mid), (x + width, mid)], tint(ink, 0.26), 1.);
    if !enabled || f.voices == 0 {
        return;
    }
    // Trigger on a rising zero crossing so sustained notes stay readable.
    let span = ((f.rate * 0.006) as usize).clamp(1, OSC_HISTORY * 3 / 4);
    let latest = OSC_HISTORY - span - 1;
    let sample = |n| f.osc_history.sample(n, osc);
    let start = (1..=latest)
        .rev()
        .find(|&n| sample(n - 1) <= 0. && sample(n) > 0.)
        .unwrap_or(latest);
    let mut wave: [_; 129] = std::array::from_fn(|i| {
        (x + width * i as f32 / 128., sample(start + span * i / 128))
    });
    let peak = wave.iter().fold(0_f32, |p, &(_, y)| p.max(y.abs()));
    if peak < 0.00001 {
        return;
    }
    let scale = 12. / peak.max(0.035);
    for (_, y) in &mut wave {
        *y = mid - *y * scale;
    }
    d.area(&wave, mid, tint(ink, 0.12));
    d.poly(&wave, ink, 1.25);
}

const ROUTE_HEADERS: [&str; 8] = [
    "Filter routing", "Osc A", "Osc B", "Osc C", "Feed", "Wet", "To next", "To mix",
];

fn routing_cell(rank: usize, col: usize) -> Rect {
    let y = PATH_ROUTING.1 + 46. + 61. * rank as f32;
    match col {
        0 => (28., y, 158., 54.),
        1..=4 => (190. + (col - 1) as f32 * 88., y, 88., 54.),
        _ => (574. + (col - 5) as f32 * 96., y, 96., 54.),
    }
}

// Only the serial links are indexed by position. Sends and cutoffs move
// with the filter, and all three output gains lead to the same blend pad.
fn routing_at(chain: Chain, x: f32, y: f32) -> Option<(usize, usize)> {
    if !point_in_rect(x, y, PATH_ROUTING) {
        return None;
    }
    for (rank, j) in chain.order.into_iter().enumerate() {
        if let Some(col) = (0..ROUTE_HEADERS.len()).find(|&i| point_in_rect(x, y, routing_cell(rank, i))) {
            let key = match col {
                0 => FILTER_KEYS[j],
                1..=4 => FILTER_SENDS[j] + col - 1,
                5 => FILTER_MIX[j],
                6 => *[SERIES, PATHS].get(rank)?,
                _ => BLEND_X,
            };
            return Some((rank, key));
        }
    }
    None
}

fn filter_name(j: usize, k: &[f32; N]) -> String {
    let [a, b] = core_axes(j);
    let weights = core_weights(k[a], k[b]);
    if k[FILTER_TONES[j] + 1] == 0. {
        MODEL_NAMES[(k[FILTER_MODELS[j]] * 3.).round() as usize].to_owned()
    } else if let Some(n) = weights.iter().position(|v| *v > 0.999) {
        let id = core_corners(j)[n];
        readout(id, k[id])
    } else {
        "Core mix".into()
    }
}

// Trace by filter position, looking up each send by filter identity. Keeping
// these two index spaces separate matters when the chain is reordered.
struct SendTrace {
    active: [bool; 3],
    traced: [bool; 3],
    sources: [bool; 4],
    edges: [[bool; 4]; 3],
}

impl SendTrace {
    fn new(
        chain: Chain,
        k: &[f32; N],
        enabled: [bool; 4],
        selected: [bool; 4],
        hovered_filter: Option<usize>,
        hovered_send: Option<usize>,
        downstream: bool,
    ) -> Self {
        // Propagate backwards through serial links to highlight all the
        // sources reaching a hovered filter, then forwards to the mix.
        let mut upstream = [false; 3];
        for rank in (0..3).rev() {
            upstream[rank] = hovered_filter == Some(rank)
                || (rank < 2 && chain.links[rank] > SILENT && upstream[rank + 1]);
        }
        let mut active = [false; 3];
        let mut traced = [false; 3];
        let mut source_traced = selected;
        let mut edges = [[false; 4]; 3];
        for (rank, j) in chain.order.into_iter().enumerate() {
            for i in 0..4 {
                let key = FILTER_SENDS[j] + i;
                let on = k[key] > SILENT;
                active[rank] |= on && enabled[i];
                edges[rank][i] = hovered_send == Some(key)
                    || on && (selected[i] || upstream[rank] || downstream && enabled[i]);
                source_traced[i] |= edges[rank][i];
                traced[rank] |= edges[rank][i];
            }
            traced[rank] |= hovered_filter == Some(rank);
            if rank > 0 && chain.links[rank - 1] > SILENT {
                active[rank] |= active[rank - 1];
                traced[rank] |= traced[rank - 1];
            }
        }
        Self {
            active,
            traced,
            sources: source_traced,
            edges,
        }
    }

    // The pre-filter Body receives the sum of the input buses. Its
    // contribution returns to filter 1 even when the chain is reordered.
    fn return_body(&mut self, chain: Chain, active: bool, focus: bool) {
        for (rank, id) in chain.order.into_iter().enumerate() {
            if id == 0 {
                self.active[rank] |= active;
                self.traced[rank] |= focus;
            } else if rank > 0 && chain.links[rank - 1] > SILENT {
                self.active[rank] |= self.active[rank - 1];
                self.traced[rank] |= self.traced[rank - 1];
            }
        }
    }

    fn routing(&self, d: &mut Draw, chain: Chain, k: &[f32; N], enabled: [bool; 4], inks: [Ink; 4]) {
        let top = PATH_ROUTING.1 + 28.;
        d.with_label_font(|d| {
            d.text(38., top, ROUTE_HEADERS[0], 14., TEXT);
            for (col, name) in ROUTE_HEADERS.iter().enumerate().skip(1) {
                let (x, _, w, _) = routing_cell(0, col);
                let ink = inks.get(col - 1).copied().unwrap_or(MUTED);
                d.text_centered(x + w * 0.5, top, name, 13., ink);
            }
        });
        let outputs = chain.output_gains();
        for (rank, j) in chain.order.into_iter().enumerate() {
            let key = FILTER_KEYS[j];
            let ink = color(key);
            let first = routing_cell(rank, 0);
            let (x, y, _, h) = first;
            let row = (x, y, 834., h);
            let focus = self.traced[rank] || d.is_hovered(row);
            let bg = if focus { tint(ink, 0.09) } else { BG };
            let (feed, _, w, _) = routing_cell(rank, 4);
            let output = routing_cell(rank, 5).0 - 10.;
            d.panel_fill((x, y, feed + w + 10. - x, h), bg);
            d.panel_fill((output, y, x + row.2 - output, h), bg);
            if d.is_hovered(first) {
                d.panel_fill(first, tint(ink, 0.14));
            }
            d.with_label_font(|d| {
                let label = format!("F{}   {}", j + 1, filter_name(j, k));
                let label = d.fit_text(&label, first.2 - 18., 13.);
                d.text(x + 10., y + 22., &label, 13., ink);
            });
            d.text(x + 10., y + 40., &readout(key, k[key]), 12., MUTED);
            for col in 1..ROUTE_HEADERS.len() {
                let r = routing_cell(rank, col);
                let cx = r.0 + r.2 * 0.5;
                let (value, c, active) = match col {
                    1..=4 => (k[FILTER_SENDS[j] + col - 1], inks[col - 1], enabled[col - 1]),
                    5 => (k[FILTER_MIX[j]], ink, self.active[rank]),
                    6 if rank < 2 => (chain.links[rank], GOLD, self.active[rank]),
                    6 => {
                        d.text_centered(cx, y + 29., "—", 12., MUTED);
                        continue;
                    }
                    _ => (outputs[j], ink, self.active[rank]),
                };
                let hover = d.is_hovered(r);
                if hover {
                    d.panel_fill(r, tint(c, 0.14));
                }
                let lit = hover || active && value > SILENT;
                let color = if lit { c } else { MUTED };
                d.text_centered(cx, y + 25., &format!("{:.0}%", 100. * value), 13., color);
                slider_fill(d, (cx - 32., y + 37., 64.), 3., 0., value, color);
            }
        }
    }

    fn draw(
        &self,
        d: &mut Draw,
        chain: Chain,
        k: &[f32; N],
        enabled: [bool; 4],
        inks: [Ink; 4],
        hovered_send: Option<usize>,
    ) -> (bool, bool) {
        let Self {
            active,
            traced,
            edges,
            ..
        } = self;
        let outputs = chain.output_gains();
        let mut mix = false;
        let mut mix_focus = false;
        for (rank, j) in chain.order.into_iter().enumerate() {
            let r = path_filter(rank);
            let c = color(FILTER_KEYS[j]);
            for i in 0..4 {
                let key = FILTER_SENDS[j] + i;
                let focus = edges[rank][i];
                let points: [_; 25] = std::array::from_fn(|n| socket(i, rank, n as f32 / 24.));
                let gain = if enabled[i] { k[key] } else { 0. };
                wire(d, &points, inks[i], gain, focus);
                if k[key] > SILENT || focus {
                    d.circle(DRIVE_PANEL.0 - 2., points[24].1, 2., inks[i], true);
                }
                if hovered_send == Some(key) {
                    let name = ["A", "B", "C", "Feed"][i];
                    let label = format!("{name} → F{}   {:.0}%", j + 1, k[key] * 100.);
                    d.text_centered(783., mid_y(PATH_SERIAL), &label, 11., inks[i]);
                }
            }
            wire(
                d,
                &[(right(DRIVE_PANEL), mid_y(r)), (r.0, mid_y(r))],
                c,
                if active[rank] { 1. } else { 0. },
                traced[rank],
            );
            if rank < 2 && chain.links[rank] > SILENT {
                let x = r.0 + r.2 * 0.5;
                let y = path_filter(rank + 1).1;
                wire(
                    d,
                    &[(x, r.1 + r.3), (x, y)],
                    GOLD,
                    chain.links[rank],
                    traced[rank],
                );
                d.poly(
                    &[(x - 3., y - 5.), (x, y - 1.), (x + 3., y - 5.)],
                    GOLD,
                    1.4,
                );
            }
            let gain = if active[rank] { outputs[j] } else { 0. };
            let focus = traced[rank] && outputs[j] > SILENT;
            mix |= gain > SILENT;
            mix_focus |= focus;
            wire(
                d,
                &[
                    (right(r), mid_y(r)),
                    (571., mid_y(r)),
                    (588., mid_y(PATH_FX)),
                    (597., mid_y(PATH_FX)),
                ],
                c,
                gain,
                focus,
            );
            let name = if d.is_hovered(r) {
                filter_name(j, k)
            } else if !active[rank] {
                "No input".into()
            } else if outputs[j] <= SILENT && (rank == 2 || chain.links[rank] <= SILENT) {
                "Muted".into()
            } else {
                filter_name(j, k)
            };
            let label = format!("F{}   {name}", j + 1);
            node(
                d,
                r,
                &label,
                if active[rank] || traced[rank] {
                    c
                } else {
                    MUTED
                },
                traced[rank],
            );
        }
        let serial = if chain.links.iter().any(|&link| link > SILENT) {
            readout(CHAIN_ORDER, k[CHAIN_ORDER])
        } else {
            "Parallel".into()
        };
        node(d, PATH_SERIAL, &serial, GOLD, false);
        (mix, mix_focus)
    }
}

impl Surface {
    pub(in crate::ui) fn signal_hit(&self, x: f32, y: f32) -> Option<Hit> {
        let over = |r| point_in_rect(x, y, r);
        for (r, hit) in [
            (PATH_MAIN, Hit::Page(Page::Motion(MAIN_MOD))),
            (PATH_AUX, Hit::Page(Page::Motion(AUX_MOD))),
            (PATH_DIRECT, Hit::Reveal(Value::Knob(IN_THRU_LEVEL))),
            (feed_level(), Hit::Value(Value::Knob(AUX))),
            (path_preview(3), Hit::Reveal(Value::Knob(AUX))),
            (PATH_SERIAL, Hit::Reveal(Value::Knob(CHAIN_ORDER))),
            (PATH_FX, Hit::Page(Page::Effects)),
            (PATH_OUT, Hit::Reveal(Value::Knob(OUT))),
        ] {
            if over(r) {
                return Some(hit);
            }
        }
        let design = self.controls.view_design();
        if over(path_body(design.body_place)) {
            return Some(Hit::Reveal(Value::Knob(BODY)));
        }
        if over(PATH_EXCITE) && design.input.body_excite != BodyExciteSource::Internal {
            return Some(Hit::Reveal(Value::Knob(BODY_EXT_EXCITE)));
        }
        if !over(PATH_ROUTING) && (x < right(path_preview(0)) || x > right(path_filter(0))) {
            return None;
        }
        let frame = *self.monitor.frame.read();
        let k = if frame.voices == 0 {
            self.display_patch(&frame).knobs
        } else {
            frame.values
        };
        let chain = Chain::new(&k);
        if over(PATH_ROUTING) {
            return routing_at(chain, x, y).map(|(_, key)| Hit::Reveal(Value::Knob(key)));
        }
        for (rank, j) in chain.order.into_iter().enumerate() {
            if over(path_filter(rank)) {
                return Some(Hit::Reveal(Value::Knob(FILTER_KEYS[j])));
            }
        }
        send_at(x, y, chain, &k).map(|key| Hit::Reveal(Value::Knob(key)))
    }

    fn signal(&self, d: &mut Draw, p: &Patch, f: &Frame, library: &crate::assets::Library) {
        let k = &f.values;
        let design = self.controls.view_design();
        let chain = Chain::new(k);
        let place = design.body_place;
        let body = path_body(place);
        let bus = [self.bus_status(f, 0), self.bus_status(f, 1)];
        let available = [f.has_main_input, f.has_aux_input];
        let main = SOURCE[MAIN_MOD];
        let aux = SOURCE[AUX_MOD];
        let feed = design.input.aux_send;
        let feed_ink = match feed {
            AuxSendSource::Main => main,
            AuxSendSource::Aux => aux,
            _ => LFO_COLORS[3],
        };
        let inks = [AQUA, IRIS, SKY, feed_ink];
        let mut levels = [0.; 4];
        let unmuted = [
            available[0] && k[IN_MAIN_GAIN] > SILENT,
            available[1] && k[IN_AUX_GAIN] > SILENT,
        ];
        let mut enabled = [false; 4];
        let mut selected = [false; 4];
        let cell = d.hover.and_then(|(x, y)| routing_at(chain, x, y));
        let hovered_send = cell.map(|(_, key)| key).filter(|&key| is_send(key))
            .or_else(|| d.hover.and_then(|(x, y)| send_at(x, y, chain, k)));
        let direct = d.is_hovered(PATH_DIRECT);
        let hovered_bus = [PATH_MAIN, PATH_AUX]
            .into_iter()
            .position(|r| d.is_hovered(r));
        let hovered_source = (0..4).find(|&i| d.is_hovered(path_preview(i)));
        let hovered_filter = cell.filter(|&(_, key)| !is_send(key)).map(|(rank, _)| rank)
            .or_else(|| (0..3).find(|&rank| d.is_hovered(path_filter(rank))));
        let downstream = [body, PATH_FX, PATH_OUT]
            .into_iter()
            .any(|r| d.is_hovered(r));
        for i in 0..3 {
            let input = usize::from(library.input_bus[i] != 0);
            let live = library.engines[i].live();
            levels[i] = k[POSITIONS[i] + 4];
            enabled[i] = !library.bypass[i]
                && ((levels[i] > SILENT && (!live || unmuted[input]))
                    || k[LOWER[i][0]] > SILENT
                    || k[UPPER[i][0]] > SILENT);
            selected[i] = hovered_source == Some(i) || (live && hovered_bus == Some(input));
        }
        levels[3] = k[AUX];
        let feed_uses = [
            matches!(feed, AuxSendSource::Main | AuxSendSource::Both),
            matches!(feed, AuxSendSource::Aux | AuxSendSource::Both),
        ];
        enabled[3] =
            levels[3] > SILENT && (feed.is_noise() || (0..2).any(|i| feed_uses[i] && unmuted[i]));
        selected[3] = hovered_source == Some(3) || hovered_bus.is_some_and(|i| feed_uses[i]);

        let mut sends = SendTrace::new(
            chain,
            k,
            enabled,
            selected,
            hovered_filter,
            hovered_send,
            downstream,
        );
        let source_traced = sends.sources;
        let exciter = match design.input.body_excite {
            BodyExciteSource::Internal => None,
            BodyExciteSource::Main => Some(0),
            BodyExciteSource::Aux => Some(1),
        };
        let body_on = k[BODY] > SILENT;
        let external =
            body_on && k[BODY_EXT_EXCITE] > SILENT && exciter.is_some_and(|i| unmuted[i]);
        let excite_focus =
            exciter.is_some_and(|i| d.is_hovered(PATH_EXCITE) || hovered_bus == Some(i));
        let body_input = external || body_on && sends.active.contains(&true);
        let body_focus = excite_focus || body_on && sends.traced.contains(&true);
        if place == BodyPlace::PreFilters {
            sends.return_body(chain, body_input, body_focus);
        }
        sends.routing(d, chain, k, enabled, inks);
        let (mix, traced_mix) = sends.draw(d, chain, k, enabled, inks, hovered_send);
        let voice = match place {
            BodyPlace::PostFilters => mix || external,
            BodyPlace::PreFilters => mix,
            BodyPlace::Parallel => mix || body_input,
        };
        let voice: f32 = if voice { 1. } else { 0. };
        let mix_focus = downstream || traced_mix || body_focus;
        for i in 0..4 {
            let label = if i == 3 {
                format!("Feed   {}", feed.short())
            } else {
                let engine = library.engines[i];
                let input = if library.input_bus[i] == 0 {
                    "Main"
                } else {
                    "Aux"
                };
                let name = if engine.live() {
                    format!("{input} → {}", engine.label())
                } else {
                    engine.source(i, k).label().into()
                };
                format!("{}   {name}", OSC_NAMES[i])
            };
            let level = if i < 3 && library.bypass[i] {
                "Off".into()
            } else {
                format!("{:.0}%", levels[i] * 100.)
            };
            let r = path_preview(i);
            let c = if enabled[i] || source_traced[i] {
                inks[i]
            } else {
                MUTED
            };
            if i == 3 {
                let link = (r.0, r.1, 92., r.3);
                node(d, link, &label, c, source_traced[i]);
                self.knob_state(AUX)
                    .draw(d, |d| self.audio_bar(d, p, feed_level(), AUX, "", feed_ink));
                continue;
            }
            node_frame(d, r, c, source_traced[i]);
            osc_wave(d, r, f, i, c, !library.bypass[i]);
            d.with_label_font(|d| {
                let name = d.fit_text(&label, r.2 - 64., 12.);
                d.text(r.0 + 10., r.1 + 18., &name, 12., c);
            });
            d.text_right(right(r) - 19., r.1 + 18., &level, 11., c);
        }

        let y = mid_y(PATH_FX);
        if place != BodyPlace::PostFilters {
            // Both alternative placements take their input from the sum
            // of all three filter inputs. Pre returns to filter 1 by ID.
            let end = mid_y(body);
            wire(
                d,
                &[
                    (424., mid_y(path_filter(0))),
                    (424., PATH_SERIAL.1 - 14.),
                    (581., PATH_SERIAL.1 - 14.),
                    (581., end),
                    (body.0, end),
                ],
                GOLD,
                if body_input { k[BODY] } else { 0. },
                body_focus || d.is_hovered(body),
            );
            if place == BodyPlace::PreFilters {
                let rank = chain.order.into_iter().position(|id| id == 0).unwrap();
                let filter = path_filter(rank);
                wire(
                    d,
                    &[
                        (body.0 + 10., body.1),
                        (607., PATH_SERIAL.1 - 22.),
                        (568., PATH_SERIAL.1 - 22.),
                        (568., filter.1 + filter.3 + 4.),
                        (543., filter.1 + filter.3 + 4.),
                        (543., filter.1 + filter.3),
                    ],
                    GOLD,
                    if body_input { k[BODY] } else { 0. },
                    body_focus || d.is_hovered(body),
                );
            } else {
                wire(
                    d,
                    &[(right(body), end), (715., end), (715., y)],
                    GOLD,
                    if body_input { k[BODY] } else { 0. },
                    body_focus || d.is_hovered(body),
                );
            }
            wire(d, &[(597., y), (PATH_FX.0, y)], SKY, voice, mix_focus);
        } else {
            wire(
                d,
                &[(right(body), y), (PATH_FX.0, y)],
                SKY,
                voice,
                mix_focus,
            );
        }
        node(
            d,
            body,
            "Resonance",
            if body_on { GOLD } else { MUTED },
            mix_focus,
        );
        d.with_label_font(|d| {
            d.text_centered(
                body.0 + body.2 * 0.5,
                body.1 - 7.,
                place.label(),
                11.,
                MUTED,
            )
        });
        d.text_centered(
            body.0 + body.2 * 0.5, body.1 + body.3 + 14.,
            &format!("{:.0}% mix", k[BODY] * 100.), 11., if body_on { GOLD } else { MUTED },
        );
        if let Some(i) = exciter {
            let name = ["Main", "Aux"][i];
            let c = [main, aux][i];
            let n = k[BODY_EXT_EXCITE];
            node(
                d,
                PATH_EXCITE,
                &format!("{name}  +{:.0}%", n * 100.),
                if external { c } else { MUTED },
                excite_focus,
            );
        }
        let gain = k[IN_THRU_LEVEL];
        let focus = direct
            || hovered_bus == Some(0)
            || gain > SILENT && (d.is_hovered(PATH_FX) || d.is_hovered(PATH_OUT));
        let direct_gain = if unmuted[0] { gain } else { 0. };
        let top = mid_y(PATH_DIRECT);
        let x = PATH_FX.0 + PATH_FX.2 * 0.5;
        wire(
            d,
            &[(right(PATH_MAIN), top), (PATH_DIRECT.0, top)],
            main,
            direct_gain,
            focus,
        );
        wire(
            d,
            &[(right(PATH_DIRECT), top), (x, top), (x, PATH_FX.1)],
            main,
            direct_gain,
            focus,
        );
        for (i, (r, name, c)) in [(PATH_MAIN, "Main", main), (PATH_AUX, "Aux", aux)]
            .into_iter()
            .enumerate()
        {
            let lit = i == 0 && focus
                || exciter == Some(i) && (excite_focus || body_on && downstream)
                || feed_uses[i] && source_traced[3]
                || (0..3).any(|j| {
                    source_traced[j]
                        && library.engines[j].live()
                        && usize::from(library.input_bus[j] != 0) == i
                });
            node(
                d,
                r,
                &format!(
                    "{name}   {}",
                    if available[i] && !unmuted[i] {
                        "Muted"
                    } else {
                        bus[i]
                    }
                ),
                if unmuted[i] { c } else { MUTED },
                lit,
            );
        }
        node(
            d,
            PATH_DIRECT,
            &format!("Direct   {:.0}%", gain * 100.),
            if gain > SILENT { main } else { MUTED },
            focus,
        );
        let fx_focus = mix_focus || focus;
        wire(
            d,
            &[(right(PATH_FX), y), (PATH_OUT.0, y)],
            AQUA,
            voice.max(direct_gain),
            fx_focus,
        );
        node(d, PATH_FX, "Effects", AQUA, fx_focus);
        node(d, PATH_OUT, "Out", TEXT, fx_focus);
        for (start, end, ink) in [(701., PATH_FX.0, SKY), (right(PATH_FX), PATH_OUT.0, AQUA)] {
            let mid = (start + end) * 0.5;
            d.poly(
                &[(mid - 2., y - 3.), (mid + 1., y), (mid - 2., y + 3.)],
                ink,
                1.5,
            );
        }
    }

    pub(super) fn paths(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let library = self.controls.view_library();
        d.panel_fill(PATH_DIAGRAM, PANEL);
        d.panel_fill(PATH_ROUTING, PANEL);
        d.panel(DRIVE_PANEL, BG, LINE);
        self.signal(d, p, f, &library);
    }

    pub(super) fn noise(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let ink = LFO_COLORS[3];
        let source = self.controls.view_design().input.aux_send;
        self.title(d, 286., 106., "Noise", 16., ink);
        choices::select(d, NOISE_SOURCE, source.label(), ink, false);
        let preview = (286., 139., 249., 166.);
        let (x, y, w, h) = preview;
        if source.is_noise() {
            // A stable preview of the same generator, independent of audio state.
            let mut noise = crate::input::FeedNoise::default();
            noise.prepare(source, f.rate.max(8000.) * 2.);
            let mut seed = 0x516ab89;
            for _ in 0..512 {
                noise.tick(&mut seed);
            }
            let mid = y + h * 0.5;
            let wave: [_; 509] = std::array::from_fn(|i| {
                let v = noise.tick(&mut seed);
                (
                    x + 1. + i as f32 * (w - 2.) / 508.,
                    mid - (h * 0.48) * (v * 1.5).clamp(-1., 1.),
                )
            });
            plots::grid(d, preview, 8);
            d.area(&wave, mid, tint(ink, 0.12));
            d.poly(&wave, ink, 1.25);
        } else {
            for bus in 0..2 {
                if source != AuxSendSource::Both
                    && source != [AuxSendSource::Main, AuxSendSource::Aux][bus]
                {
                    continue;
                }
                let cy = y + if source == AuxSendSource::Both {
                    26. + 77. * bus as f32
                } else {
                    64.
                };
                let c = SOURCE[MAIN_MOD + bus];
                self.title(d, x, cy, ["Main In", "Aux In"][bus], 13., c);
                d.text_right(x + w, cy, self.bus_status(f, bus), 12., TEXT);
                for (channel, peak) in f.input_peaks[bus].into_iter().enumerate() {
                    inputs::meter(d, x, cy + 12. + channel as f32 * 12., w, peak, c);
                }
            }
        }
        d.line(552., 85., 552., 307., LINE, 1.);
        self.audio_bar(d, p, NOISE_LEVEL, AUX, "Level", ink);
        self.title(d, 573., 154., "Filter sends", 13., TEXT);
        for (j, key) in FILTER_SENDS.into_iter().enumerate() {
            self.audio_bar(
                d,
                p,
                noise_send(j),
                key + 3,
                ["Filter 1", "Filter 2", "Filter 3"][j],
                color(FILTER_KEYS[j]),
            );
        }
        d.line(286., 327., 854., 327., LINE, 1.);
        self.title(d, 286., 364., "Noise modulation", 14., TEXT);
        button(d, NOISE_MATRIX, "Osc Modulation   ›", TEXT, false);
        let active = self.active_adjustment();
        let bypass = self.controls.view_library().bypass;
        let dimmed = d.dimmed;
        let engines = self.engines();
        for (mode, name) in ["Phase", "FM", "Ring"].into_iter().enumerate() {
            let left = noise_cell(matrix_key(mode, 0, 3)).0;
            let y = noise_cell(matrix_key(mode, 0, 3)).1;
            if mode > 0 {
                d.line(286., y - 13., 854., y - 13., LINE, 1.);
            }
            self.title(d, 287., y + 27., name, 14., TEXT);
            if mode == 0 {
                for (a, b, caption) in [
                    (left, left + 183., "To"),
                    (left + 210., left + 454., "From"),
                ] {
                    let m = (a + b) / 2.;
                    d.with_label_font(|d| d.text_centered(m, 401., caption, 12., MUTED));
                    d.line(a + 4., 397., m - 25., 397., LINE, 1.);
                    d.line(m + 25., 397., b - 4., 397., LINE, 1.);
                }
                d.line(left + 196., 386., left + 196., 626., LINE, 1.);
            }
            for (col, label) in ["A", "B", "C", "A", "B", "C", "Self"]
                .into_iter()
                .enumerate()
            {
                let (to, from) = if col < 3 { (col, 3) } else { (3, col - 3) };
                let key = matrix_key(mode, to, from);
                let r = noise_cell(key);
                let cx = r.0 + r.2 * 0.5;
                let index = to.min(from);
                d.dimmed = dimmed || (index < 3 && bypass[index]);
                if mode == 0 {
                    d.with_label_font(|d| d.text_centered(cx, 427., label, 12., LFO_COLORS[index]));
                }
                if path_enabled(engines, key) {
                    self.path_amount(d, p, f, active, key, r, LFO_COLORS[index]);
                } else {
                    d.text_centered(cx, mid_y(r) + 4., "—", 13., MUTED);
                }
            }
            d.dimmed = dimmed;
        }
    }

    pub(super) fn osc_modulation(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let library = self.controls.view_library();
        let k = &f.values;
        let dimmed = d.dimmed;
        let top = OSC_DETAIL.1;
        let header_y = 348.;
        let feed = self.controls.view_design().input.aux_send;
        let names = [
            "A",
            "B",
            "C",
            if feed.is_noise() {
                "Noise"
            } else {
                feed.short()
            },
        ];
        let bypass = |i: usize| i < 3 && library.bypass[i];
        self.title(d, 287., top + 37., "Osc Modulation", 14., TEXT);
        d.line(286., 290., 857., 290., LINE, 1.);
        for (group, name) in ["Phase", "FM", "Ring"].into_iter().enumerate() {
            let left = MATRIX_LEFT + group as f32 * MATRIX_WIDTH;
            d.line(left, 302., left, 614., LINE, 1.);
            d.with_label_font(|d| {
                d.text_centered(left + MATRIX_WIDTH * 0.5, 319., name, 14., TEXT)
            });
            for (source, c) in LFO_COLORS.into_iter().enumerate() {
                let r = network_cell(matrix_key(group, 0, source));
                d.dimmed |= bypass(source);
                d.text_centered(r.0 + r.2 * 0.5, header_y, names[source], 11., c);
                d.dimmed = dimmed;
            }
        }
        for (x, label) in [
            (311., "To"),
            (427., "Rate"),
            (558., "Sync source"),
            (692., "Sync"),
            (794., "Fold"),
        ] {
            d.with_label_font(|d| d.text_centered(x, 133., label, 12., TEXT));
        }
        d.with_label_font(|d| d.text_centered(325., header_y, "To", 12., TEXT));
        for (i, c) in LFO_COLORS.into_iter().enumerate() {
            let y = path_y(i) + 23.;
            if i > 0 {
                d.line(
                    286.,
                    y - MOD_ROW_HEIGHT * 0.5,
                    856.,
                    y - MOD_ROW_HEIGHT * 0.5,
                    LINE,
                    1.,
                );
            }
            if i == 3 {
                node(d, noise_link(), feed.short(), c, false);
                continue;
            }
            d.dimmed |= library.bypass[i];
            let label = format!("Osc {}", OSC_NAMES[i]);
            self.title(d, 289., y + 5., &label, 13., c);
            let r = osc_rate(i);
            self.title(d, 289., mid_y(r) + 4., &label, 13., c);
            choices::select(
                d,
                r,
                crate::assets::OscRate::LABELS[library.rates[i] as usize],
                c,
                false,
            );
            d.dimmed = dimmed;
        }
        let active = self.active_adjustment();
        path_controls(|key, r| {
            let owner = match key {
                175..=180 => (key - 175) % 3,
                _ => key - SYNC_DEPTH,
            };
            d.dimmed = dimmed || library.bypass[owner];
            let c = LFO_COLORS[owner];
            let (x, _, w, _) = r;
            if self.knob_state(key).blocked() {
                d.text_centered(x + w * 0.5, mid_y(r) + 4., "—", 13., MUTED);
                return;
            }
            if (175..=177).contains(&key) {
                let i = key - 175;
                if self.source().is_some() {
                    self.path_amount(d, p, f, active, key, r, c);
                } else {
                    let input = modulator(i, k[key]);
                    let name = if input == i {
                        "Self"
                    } else {
                        ["Osc A", "Osc B", "Osc C"][input]
                    };
                    choices::select(d, r, name, c, k[key] > 0.);
                }
                return;
            }
            self.path_amount(d, p, f, active, key, r, c);
        });
        d.dimmed = dimmed;
        let engines = self.engines();
        for key in matrix_controls() {
            let r = network_cell(key);
            if !path_enabled(engines, key) {
                d.text_centered(r.0 + r.2 * 0.5, mid_y(r) + 4., "—", 13., MUTED);
                continue;
            }
            if key == MATRIX_MIX {
                d.with_label_font(|d| d.text(r.0 + 14., mid_y(r) + 4., "Matrix mix", 12., TEXT));
                self.path_amount(d, p, f, active, key, r, IRIS);
            } else if let Some((_, to, from)) = matrix_address(key) {
                d.dimmed = dimmed || bypass(to) || bypass(from);
                self.path_amount(d, p, f, active, key, r, LFO_COLORS[from]);
                d.dimmed = dimmed;
            }
        }
    }

    fn path_amount(
        &self,
        d: &mut Draw,
        p: &Patch,
        f: &Frame,
        active: Option<Value>,
        key: usize,
        r: Rect,
        ink: Ink,
    ) {
        let (x, _, w, h) = r;
        let center = (
            if key == MATRIX_MIX {
                x + w - 26.
            } else {
                x + w * 0.5
            },
            mid_y(r) + 1.,
        );
        let radius = if h < 40. {
            12.
        } else if w < 40. {
            13.
        } else {
            16.
        };
        let base = p.knobs[key];
        let (target, origin, amount, c) = if let Some(s) = self.source() {
            (
                Value::Depth(s, key),
                0.5,
                0.5 + p.depth[s][key] * 0.5,
                SOURCE[s],
            )
        } else {
            (Value::Knob(key), 0., base, ink)
        };
        let editing = active == Some(target);
        if d.is_hovered(r) || editing {
            d.soft_circle(center.0, center.1, radius + 8., tint(c, 0.35));
        }
        plots::dial(d, center, radius, origin, amount, c);
        let source = self
            .source()
            .or_else(|| p.depth.iter().rposition(|row| row[key].abs() > 1e-5));
        if let Some(s) = source {
            let depth = p.depth[s][key];
            let low = if bipolar_source(s) {
                base - depth
            } else {
                base
            };
            plots::range(d, center, radius + 4., low, base + depth, SOURCE[s]);
            if f.voices > 0 && depth.abs() > 1e-5 {
                plots::range(d, center, radius + 4., base, f.values[key], TEXT);
            }
        }
        if editing {
            // Show the manual gesture even while a scene is morphing.
            let n = match self.drag {
                Some(Drag::Adjust { n, .. }) => n,
                _ => target.value(self),
            };
            let value = match target {
                Value::Depth(s, _) => format!(
                    "{} → {}    {:+.1}%",
                    SOURCES[s],
                    NAMES[key],
                    100. * (2. * n - 1.)
                ),
                _ => format!("{}    {}", NAMES[key], readout(key, n)),
            };
            d.text_right(
                right(OSC_DETAIL) - 16.,
                OSC_DETAIL.1 + OSC_DETAIL.3 - 12.,
                &value,
                13.,
                c,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn surface(page: Page) -> Surface {
        let monitor = Arc::<Monitor>::default();
        let keyboard = Rc::new(PlayableKeyboard::new(monitor.keyboard.clone(), || {}));
        let mut ui = Surface::new(Arc::default(), monitor, keyboard);
        ui.page = page;
        ui
    }

    fn targets(ui: &Surface, (x, y, w, h): Rect, expected: Hit) {
        for px in [x + 0.5, x + w * 0.5, x + w - 0.5] {
            for py in [y + 0.5, y + h * 0.5, y + h - 0.5] {
                assert_eq!(ui.hit_at(px, py), Some(expected), "at {px}, {py}");
            }
        }
    }

    #[test]
    fn feed_and_amp_selectors_have_exclusive_edges_and_centres() {
        let mut ui = surface(Page::Noise(0));
        targets(&ui, NOISE_SOURCE, Hit::InputAction(InputControl::AuxSend));
        targets(&ui, NOISE_LEVEL, Hit::Value(Value::Knob(AUX)));
        assert_eq!(ui.locate(AUX), Some((Page::Noise(0), NOISE_LEVEL)));
        targets(&ui, NOISE_MATRIX, Hit::Page(Page::OscMod(0)));
        for (j, send) in FILTER_SENDS.into_iter().enumerate() {
            targets(&ui, noise_send(j), Hit::Value(Value::Knob(send + 3)));
        }
        for key in NOISE_PM..NOISE_END {
            targets(&ui, noise_cell(key), Hit::Value(Value::Knob(key)));
        }
        ui.page = Page::Filters;
        knobs(Page::Filters, |key, r, _| {
            if [PATHS + 1, PATHS + 2].contains(&key) {
                targets(&ui, r, Hit::Value(Value::Knob(key)));
            }
        });
        ui.page = Page::Motion(2);
        targets(&ui, ENV_MODE, Hit::AmpMode);
    }

    #[test]
    fn all_matrix_cells_share_oscillator_rows_and_have_distinct_targets() {
        let ui = surface(Page::OscMod(0));
        path_controls(|key, r| targets(&ui, r, Hit::Value(Value::Knob(key))));
        targets(
            &ui,
            network_cell(MATRIX_MIX),
            Hit::Value(Value::Knob(MATRIX_MIX)),
        );
        targets(&ui, noise_link(), Hit::Page(Page::Noise(0)));
        for mode in 0..3 {
            for row in 0..4 {
                if row < 3 {
                    targets(&ui, osc_rate(row), Hit::OscRate(row));
                }
                for col in 0..4 {
                    let key = matrix_key(mode, row, col);
                    assert_eq!(matrix_address(key), Some((mode, row, col)));
                    let r = network_cell(key);
                    assert_eq!(mid_y(r), path_y(row) + 23.);
                    targets(&ui, r, Hit::Value(Value::Knob(key)));
                }
            }
        }
    }

    #[test]
    fn path_readout_follows_only_the_active_gesture() {
        let mut ui = surface(Page::OscMod(0));
        let mut cx = Context::default();
        let target = Element::new(&mut cx).entity();
        let mut ev = EventContext::new_with_current(&mut cx, target);
        let (x, y, w, h) = network_cell(MATRIX_FM);
        let (x, y) = (x + w / 2., y + h / 2.);
        for src in [None, Some(0)] {
            ui.selected = src;
            let key = src.map_or(Value::Knob(MATRIX_FM), |s| Value::Depth(s, MATRIX_FM));
            ui.input(&mut ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
            assert_eq!(ui.active_adjustment(), None);
            ui.input(&mut ev, &WindowEvent::MouseMove(x, y - 10.), x, y - 10.);
            assert_eq!(ui.active_adjustment(), Some(key));
            ui.input(
                &mut ev,
                &WindowEvent::MouseUp(MouseButton::Left),
                x,
                y - 10.,
            );
            assert_eq!(ui.active_adjustment(), None);
            ui.input(&mut ev, &WindowEvent::MouseScroll(0., 1.), x, y);
            assert_eq!(ui.active_adjustment(), Some(key));
            ui.recent_scroll.as_mut().unwrap().1 -= std::time::Duration::from_secs(1);
            assert_eq!(ui.active_adjustment(), None);
        }
    }

    #[test]
    fn signal_nodes_use_the_painted_placement() {
        let ui = surface(Page::Paths);
        targets(&ui, PATH_MAIN, Hit::Page(Page::Motion(MAIN_MOD)));
        targets(&ui, PATH_AUX, Hit::Page(Page::Motion(AUX_MOD)));
        targets(&ui, PATH_DIRECT, Hit::Reveal(Value::Knob(IN_THRU_LEVEL)));
        targets(&ui, PATH_FX, Hit::Page(Page::Effects));
        targets(&ui, PATH_OUT, Hit::Reveal(Value::Knob(OUT)));
        for i in 0..3 {
            targets(&ui, path_preview(i), Hit::Oscillator(i));
        }
        let (x, y, _, h) = path_preview(3);
        targets(&ui, (x, y, 92., h), Hit::Reveal(Value::Knob(AUX)));
        targets(&ui, feed_level(), Hit::Value(Value::Knob(AUX)));
        for place in BodyPlace::ALL {
            ui.controls.design.write().body_place = place;
            knobs(Page::Paths, |key, r, _| {
                targets(&ui, r, Hit::Value(Value::Knob(key)));
            });
            targets(&ui, path_body(place), Hit::Reveal(Value::Knob(BODY)));
            if place != BodyPlace::PostFilters {
                assert_ne!(
                    ui.hit_at(BODY_LINK.0 + 5., mid_y(BODY_LINK)),
                    Some(Hit::Reveal(Value::Knob(BODY)))
                );
            }
        }
    }

    #[test]
    fn tracing_a_serial_send_stops_at_the_first_disconnected_filter() {
        let mut k = [0.; N];
        k[CHAIN_ORDER] = 1.;
        k[SERIES] = 1.;
        k[FILTER_SENDS[2] + 3] = 0.8;
        k[FILTER_SENDS[0] + 1] = 1.;
        let chain = Chain::new(&k);
        let trace = SendTrace::new(
            chain,
            &k,
            [true, true, true, false],
            [false; 4],
            Some(1),
            None,
            false,
        );
        // The feed is configured at F3 but silent, and only F1 has audio.
        // Hovering F2 should still reveal its incoming F3 → F2 link.
        assert_eq!(trace.active, [false, false, true]);
        assert_eq!(trace.traced, [true, true, false]);
        assert_eq!(trace.sources, [false, false, false, true]);
        let trace = SendTrace::new(
            chain,
            &k,
            [true; 4],
            [false, false, false, true],
            None,
            None,
            false,
        );
        assert_eq!(trace.active, [true; 3]);
        assert_eq!(trace.traced, [true, true, false]);
    }

    #[test]
    fn reordered_filter_nodes_and_all_twelve_sends_reveal_by_identity() {
        let ui = surface(Page::Paths);
        {
            let mut frame = ui.monitor.frame.write();
            frame.voices = 1;
            frame.values[CHAIN_ORDER] = 1.;
        }
        for (rank, id) in [2, 1, 0].into_iter().enumerate() {
            targets(
                &ui,
                path_filter(rank),
                Hit::Reveal(Value::Knob(FILTER_KEYS[id])),
            );
            for (col, key) in [(0, FILTER_KEYS[id]), (5, FILTER_MIX[id]), (7, BLEND_X)] {
                targets(&ui, routing_cell(rank, col), Hit::Reveal(Value::Knob(key)));
            }
            if rank < 2 {
                targets(&ui, routing_cell(rank, 6), Hit::Reveal(Value::Knob([SERIES, PATHS][rank])));
            } else {
                let (x, y, _, _) = routing_cell(rank, 6);
                assert_eq!(ui.hit_at(x + 10., y + 10.), None);
            }
            for i in 0..4 {
                targets(&ui, routing_cell(rank, i + 1), Hit::Reveal(Value::Knob(FILTER_SENDS[id] + i)));
                let (x, y) = socket(i, rank, 0.975);
                assert_eq!(
                    ui.hit_at(x, y),
                    Some(Hit::Reveal(Value::Knob(FILTER_SENDS[id] + i)))
                );
            }
        }
    }
}
