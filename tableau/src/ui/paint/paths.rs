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
fn socket(source: usize, filter: usize, t: f32) -> (f32, f32) {
    let a = path_preview(source);
    let b = path_filter(filter);
    let y = mid_y(a) + (filter as f32 - 1.) * 6.;
    let dest_y = mid_y(b) + (source as f32 - 1.5) * 5.5;
    (
        right(a) + (DRIVE_PANEL.0 - right(a)) * t,
        y + (dest_y - y) * t * t * (3. - 2. * t),
    )
}

fn send_at(x: f32, y: f32, k: &[f32; N]) -> Option<usize> {
    let left = right(path_preview(0));
    let t = (x - left) / (DRIVE_PANEL.0 - left);
    if !(0. ..=1.).contains(&t) {
        return None;
    }
    let mut nearest = None;
    let mut best = 5.;
    for j in 0..FILTERS {
        for source in 0..4 {
            let key = FILTER_SENDS[j] + source;
            let distance = (socket(source, j, t).1 - y).abs();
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

pub(super) fn filter_name(j: usize, k: &[f32; N]) -> String {
    let [a, b] = core_axes(j);
    let weights = core_weights(k[a], k[b]);
    if let Some(n) = weights.iter().position(|v| *v > 0.999) {
        let id = core_corners(j)[n];
        readout(id, k[id])
    } else {
        "Core mix".into()
    }
}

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
        for j in (0..3).rev() {
            upstream[j] = hovered_filter == Some(j)
                || (j < 2 && chain.links[j] > SILENT && upstream[j + 1]);
        }
        let mut active = [false; 3];
        let mut traced = [false; 3];
        let mut source_traced = selected;
        let mut edges = [[false; 4]; 3];
        for j in 0..FILTERS {
            for i in 0..4 {
                let key = FILTER_SENDS[j] + i;
                let on = k[key] > SILENT;
                active[j] |= on && enabled[i];
                edges[j][i] = hovered_send == Some(key)
                    || on && (selected[i] || upstream[j] || downstream && enabled[i]);
                source_traced[i] |= edges[j][i];
                traced[j] |= edges[j][i];
            }
            traced[j] |= hovered_filter == Some(j);
            if j > 0 && chain.links[j - 1] > SILENT {
                active[j] |= active[j - 1];
                traced[j] |= traced[j - 1];
            }
        }
        Self {
            active,
            traced,
            sources: source_traced,
            edges,
        }
    }

    // The pre-filter Body receives the sum of the input buses and returns to Filter 1.
    fn return_body(&mut self, chain: Chain, active: bool, focus: bool) {
        self.active[0] |= active;
        self.traced[0] |= focus;
        for j in 1..FILTERS {
            if chain.links[j - 1] > SILENT {
                self.active[j] |= self.active[j - 1];
                self.traced[j] |= self.traced[j - 1];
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
        bypass: [bool; FILTERS],
        hovered_send: Option<usize>,
        hovered_source: Option<usize>,
        hovered_filter: Option<usize>,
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
        let mix_hover = d.is_hovered(PATH_MIX_NODE);
        let mut inline_pill: Option<(usize, usize, usize)> = None;

        for j in 0..FILTERS {
            let r = path_filter(j);
            let c = color(FILTER_KEYS[j]);
            for i in 0..4 {
                let key = FILTER_SENDS[j] + i;
                let is_target = hovered_send == Some(key);
                let related = hovered_source == Some(i) || hovered_filter == Some(j);
                let focus = edges[j][i];
                if k[key] <= SILENT && !is_target && !related {
                    continue;
                }
                let points: [_; 25] = std::array::from_fn(|n| socket(i, j, n as f32 / 24.));
                let gain = if enabled[i] { k[key] } else { 0. };
                wire(d, &points, inks[i], gain, focus);
                if k[key] > SILENT || focus {
                    d.circle(DRIVE_PANEL.0 - 2., points[24].1, 2.2, inks[i], true);
                }
                if is_target {
                    inline_pill = Some((i, j, key));
                }
            }
            wire(
                d,
                &[(right(DRIVE_PANEL), mid_y(r)), (r.0, mid_y(r))],
                c,
                if active[j] { 1. } else { 0. },
                traced[j],
            );
            if j < 2 && chain.links[j] > SILENT {
                let x = r.0 + r.2 * 0.5;
                let y0 = r.1 + r.3;
                let y1 = path_filter(j + 1).1;
                wire(d, &[(x, y0), (x, y1)], GOLD, chain.links[j], traced[j]);
                d.poly(
                    &[(x - 3.5, y1 - 5.5), (x, y1 - 1.), (x + 3.5, y1 - 5.5)],
                    GOLD,
                    1.5,
                );
                let badge = (x + 7., (y0 + y1) * 0.5 - 7.5, 32., 15.);
                d.panel_fill(badge, tint(BG, 0.90));
                d.text_centered(
                    badge.0 + badge.2 * 0.5,
                    badge.1 + 11.,
                    &format!("{:.0}%", chain.links[j] * 100.),
                    9.5,
                    GOLD,
                );
            }
            let gain = if active[j] { outputs[j] } else { 0. };
            let focus = (traced[j] && outputs[j] > SILENT) || mix_hover;
            mix |= gain > SILENT;
            mix_focus |= focus;
            if gain > SILENT || focus {
                let x0 = right(r);
                let y0 = mid_y(r);
                let x1 = PATH_MIX_NODE.0;
                let y1 = mid_y(PATH_MIX_NODE);
                let curve: [_; 17] = std::array::from_fn(|n| {
                    let t = n as f32 / 16.;
                    let u = 1. - t;
                    let cx0 = x0 + 6.;
                    let cx1 = x1 - 6.;
                    let px = u * u * u * x0
                        + 3. * u * u * t * cx0
                        + 3. * u * t * t * cx1
                        + t * t * t * x1;
                    let py = u * u * u * y0
                        + 3. * u * u * t * y0
                        + 3. * u * t * t * y1
                        + t * t * t * y1;
                    (px, py)
                });
                wire(d, &curve, c, gain, focus);
            }
            let name = if bypass[j] {
                "Bypassed".into()
            } else if d.is_hovered(r) {
                filter_name(j, k)
            } else if !active[j] {
                "No input".into()
            } else if outputs[j] <= SILENT && (j == 2 || chain.links[j] <= SILENT) {
                "Muted".into()
            } else if k[FILTER_MIX[j]] <= SILENT {
                "Dry".into()
            } else {
                filter_name(j, k)
            };
            let label = format!("F{}   {name}", j + 1);
            node(
                d,
                r,
                &label,
                if active[j] || traced[j] { c } else { MUTED },
                traced[j],
            );
        }

        // Draw inline wire readout pill near the hovered send wire midpoint
        if let Some((i, j, key)) = inline_pill {
            let name = ["A", "B", "C", "Feed"][i];
            let label = format!("{name} → F{} · {:.0}%", j + 1, k[key] * 100.);
            let left = right(path_preview(0));
            let t = d
                .hover
                .filter(|&(hx, _)| hx >= left && hx <= DRIVE_PANEL.0)
                .map_or(0.5, |(hx, _)| ((hx - left) / (DRIVE_PANEL.0 - left)).clamp(0.15, 0.85));
            let (mx, my) = socket(i, j, t);
            let pw = d.text_width(&label, 10.5) + 14.;
            let pr = (
                (mx - pw * 0.5).clamp(left + 2., DRIVE_PANEL.0 - pw - 2.),
                (my - 22.).clamp(122., 368.),
                pw,
                18.,
            );
            d.panel(pr, tint(BG, 0.94), tint(inks[i], 0.85));
            d.text_centered(pr.0 + pr.2 * 0.5, pr.1 + 12.5, &label, 10.5, inks[i]);
        }

        (mix, mix_focus)
    }
}

impl Surface {
    pub(in crate::ui) fn signal_hit(&self, x: f32, y: f32) -> Option<Hit> {
        if !point_in_rect(x, y, PATH_DIAGRAM) {
            return None;
        }
        let over = |r| point_in_rect(x, y, r);
        for (r, hit) in [
            (PATH_MAIN, Hit::Page(Page::Motion(MAIN_MOD))),
            (PATH_AUX, Hit::Page(Page::Motion(AUX_MOD))),
            (PATH_DIRECT, Hit::Reveal(Value::Knob(IN_THRU_LEVEL))),
            (feed_level(), Hit::Value(Value::Knob(AUX))),
            (path_preview(3), Hit::Reveal(Value::Knob(AUX))),
            (PATH_MIX_NODE, Hit::Reveal(Value::Knob(BLEND_X))),
            (PATH_PRE_EQ, Hit::FlowEqFocus(EqBus::PreFx)),
            (PATH_FX, Hit::Page(Page::Effects)),
            (PATH_POST_EQ, Hit::FlowEqFocus(EqBus::PostFx)),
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
        if x < right(path_preview(0)) || x > right(path_filter(0)) {
            return None;
        }
        for j in 0..FILTERS {
            if over(path_filter(j)) {
                return Some(Hit::Reveal(Value::Knob(FILTER_KEYS[j])));
            }
        }
        let frame = *self.monitor.frame.read();
        let k = if frame.voices == 0 {
            self.display_patch(&frame).knobs
        } else {
            frame.values
        };
        send_at(x, y, &k).map(|key| Hit::Reveal(Value::Knob(key)))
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
        let hovered_send = d.hover.and_then(|(x, y)| send_at(x, y, k));
        let direct = d.is_hovered(PATH_DIRECT);
        let hovered_bus = [PATH_MAIN, PATH_AUX]
            .into_iter()
            .position(|r| d.is_hovered(r));
        let hovered_source = (0..4).find(|&i| d.is_hovered(path_preview(i)));
        let hovered_filter = (0..3).find(|&j| d.is_hovered(path_filter(j)));
        let downstream = [PATH_MIX_NODE, body, PATH_PRE_EQ, PATH_FX, PATH_POST_EQ, PATH_OUT]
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
        enabled[3] = !design.bypass.noise
            && levels[3] > SILENT
            && (feed.is_noise() || (0..2).any(|i| feed_uses[i] && unmuted[i]));
        selected[3] = hovered_source == Some(3) || hovered_bus.is_some_and(|i| feed_uses[i]);

        // Stage column headers
        let serial_active = chain.links[0] > SILENT || chain.links[1] > SILENT;
        let topo = if !serial_active {
            "FILTERS · PARALLEL"
        } else if chain.links[0] > 0.98 && chain.links[1] > 0.98 {
            "FILTERS · SERIAL"
        } else {
            "FILTERS · MIXED"
        };
        self.title(d, 28., 114., "SOURCES", 10., MUTED);
        self.title(d, DRIVE_PANEL.0, 114., "PRE-DRIVE", 10., MUTED);
        self.title(
            d,
            path_filter(0).0,
            114.,
            topo,
            10.,
            if serial_active { GOLD } else { MUTED },
        );
        self.title(d, BODY_LINK.0, 114., "STAGE & OUTPUT", 10., MUTED);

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
        let body_on = !design.bypass.resonance && k[BODY] > SILENT;
        let external =
            body_on && k[BODY_EXT_EXCITE] > SILENT && exciter.is_some_and(|i| unmuted[i]);
        let excite_focus =
            exciter.is_some_and(|i| d.is_hovered(PATH_EXCITE) || hovered_bus == Some(i));
        let body_input = external || body_on && sends.active.contains(&true);
        let body_focus = excite_focus || body_on && sends.traced.contains(&true);
        if place == BodyPlace::PreFilters {
            sends.return_body(chain, body_input, body_focus);
        }
        // Clean Pre-drive card (no interior pass-through lines over dial/triangle)
        let pre_on = k[MIX] > 0.005;
        d.panel(
            DRIVE_PANEL,
            tint(BG, if pre_on { 0.95 } else { 0.72 }),
            if pre_on { tint(GOLD, 0.65) } else { LINE },
        );
        for j in 0..FILTERS {
            let ry = mid_y(path_filter(j));
            let c = color(FILTER_KEYS[j]);
            let on = sends.active[j];
            let dot = tint(if on { c } else { LINE }, if on { 0.90 } else { 0.40 });
            d.circle(DRIVE_PANEL.0, ry, 2.6, dot, true);
            d.circle(right(DRIVE_PANEL), ry, 2.6, dot, true);
        }
        self.title(
            d,
            DRIVE_PANEL.0 + 9.,
            DRIVE_PANEL.1 + 16.,
            "Pre-drive",
            11.,
            if pre_on { TEXT } else { MUTED },
        );
        let badge = (right(DRIVE_PANEL) - 49., DRIVE_PANEL.1 + 6., 42., 15.);
        let badge_ink = if pre_on { GOLD } else { MUTED };
        d.panel_fill(badge, tint(badge_ink, 0.16));
        d.with_label_font(|d| {
            d.text_centered(
                badge.0 + badge.2 * 0.5,
                badge.1 + 11.,
                if pre_on { "Active" } else { "Bypass" },
                9.5,
                badge_ink,
            )
        });

        let (mix, traced_mix) = sends.draw(
            d,
            chain,
            k,
            enabled,
            inks,
            design.bypass.filters,
            hovered_send,
            hovered_source,
            hovered_filter,
        );

        // Summing junction node (Σ) between Filters and Resonance/Effects
        let hov_mix = d.is_hovered(PATH_MIX_NODE);
        let mcx = PATH_MIX_NODE.0 + PATH_MIX_NODE.2 * 0.5;
        let mcy = mid_y(PATH_MIX_NODE);
        d.circle(
            mcx,
            mcy,
            9.,
            if hov_mix { tint(GOLD, 0.28) } else { tint(BG, 0.95) },
            true,
        );
        d.circle(
            mcx,
            mcy,
            9.,
            tint(if hov_mix { GOLD } else if mix { SKY } else { LINE }, 0.85),
            false,
        );
        self.title(
            d,
            mcx - 3.5,
            mcy + 4.,
            "Σ",
            11.,
            if hov_mix { GOLD } else if mix { TEXT } else { MUTED },
        );
        let voice = match place {
            BodyPlace::PostFilters => mix || external,
            BodyPlace::PreFilters => mix,
            BodyPlace::Parallel => mix || body_input,
        };
        let voice: f32 = if voice { 1. } else { 0. };
        let mix_focus = downstream || traced_mix || body_focus;
        for i in 0..4 {
            let label = if i == 3 {
                if feed.is_noise() {
                    format!("Feed   {} Noise", feed.short())
                } else {
                    format!("Feed   {}", feed.short())
                }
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
                let link = (r.0, r.1, 88., r.3);
                node(d, link, &label, c, source_traced[i]);
                let dimmed = d.dimmed;
                d.dimmed |= design.bypass.noise;
                self.knob_state(AUX)
                    .draw(d, |d| self.audio_bar(d, p, feed_level(), AUX, "", feed_ink));
                d.dimmed = dimmed;
                continue;
            }
            node_frame(d, r, c, source_traced[i]);
            osc_wave(d, r, f, i, c, !library.bypass[i]);
            d.with_label_font(|d| {
                let name = d.fit_text(&label, r.2 - 64., 11.5);
                d.text(r.0 + 10., r.1 + 18., &name, 11.5, c);
            });
            d.text_right(right(r) - 19., r.1 + 18., &level, 10.5, c);
        }

        let y = mid_y(PATH_FX);
        if place != BodyPlace::PostFilters {
            // Both alternative placements take their input from the sum
            // of all three filter inputs. Pre-filters returns cleanly to Filter 1.
            let end = mid_y(body);
            let tap_x = right(DRIVE_PANEL) + 10.;
            wire(
                d,
                &[
                    (tap_x, mid_y(path_filter(0))),
                    (tap_x, 384.),
                    (body.0 - 12., 384.),
                    (body.0 - 12., end),
                    (body.0, end),
                ],
                GOLD,
                if body_input { k[BODY] } else { 0. },
                body_focus || d.is_hovered(body),
            );
            if place == BodyPlace::PreFilters {
                let filter = path_filter(0);
                let ret_y = mid_y(filter) + 8.;
                wire(
                    d,
                    &[
                        (body.0 + 16., body.1),
                        (body.0 + 16., 316.),
                        (384., 316.),
                        (384., ret_y),
                        (filter.0, ret_y),
                    ],
                    GOLD,
                    if body_input { k[BODY] } else { 0. },
                    body_focus || d.is_hovered(body),
                );
                d.circle(
                    filter.0 - 1.,
                    ret_y,
                    2.5,
                    tint(GOLD, if body_on { 0.95 } else { 0.25 }),
                    true,
                );
            } else {
                wire(
                    d,
                    &[(right(body), end), (624., end), (624., y)],
                    GOLD,
                    if body_input { k[BODY] } else { 0. },
                    body_focus || d.is_hovered(body),
                );
            }
            wire(
                d,
                &[(right(PATH_MIX_NODE), y), (PATH_PRE_EQ.0, y)],
                SKY,
                voice,
                mix_focus,
            );
        } else {
            wire(
                d,
                &[(right(PATH_MIX_NODE), y), (body.0, y)],
                SKY,
                if mix { 1. } else { 0. },
                mix_focus,
            );
            wire(
                d,
                &[(right(body), y), (PATH_PRE_EQ.0, y)],
                SKY,
                voice,
                mix_focus,
            );
        }

        // Two-line Resonance node card (placement + mix inside box)
        let body_ink = if body_on { GOLD } else { MUTED };
        node_frame(d, body, body_ink, mix_focus);
        let place_short = match place {
            BodyPlace::PostFilters => "Post",
            BodyPlace::PreFilters => "Pre",
            BodyPlace::Parallel => "Par",
        };
        let body_sub = if body_on {
            format!("{place_short} · {:.0}%", k[BODY] * 100.)
        } else {
            format!("{place_short} · Off")
        };
        d.with_label_font(|d| {
            d.text_centered(body.0 + body.2 * 0.5 - 4., body.1 + 18., "Resonance", 11.5, body_ink);
        });
        d.text_centered(
            body.0 + body.2 * 0.5 - 4.,
            body.1 + 34.,
            &body_sub,
            10.,
            if body_on { TEXT } else { MUTED },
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
            let ex_x = PATH_EXCITE.0 + PATH_EXCITE.2 * 0.5;
            d.line(
                ex_x,
                PATH_EXCITE.1 + PATH_EXCITE.3,
                ex_x,
                body.1,
                tint(c, if external || excite_focus { 0.55 } else { 0.22 }),
                1.2,
            );
        }

        let gain = k[IN_THRU_LEVEL];
        let focus = direct
            || hovered_bus == Some(0)
            || gain > SILENT
                && (d.is_hovered(PATH_PRE_EQ)
                    || d.is_hovered(PATH_FX)
                    || d.is_hovered(PATH_POST_EQ)
                    || d.is_hovered(PATH_OUT));
        let direct_gain = if unmuted[0] { gain } else { 0. };
        if direct_gain > SILENT || focus {
            let top = mid_y(PATH_DIRECT);
            let pre_x = PATH_PRE_EQ.0 + PATH_PRE_EQ.2 * 0.5;
            wire(
                d,
                &[(right(PATH_MAIN), top), (PATH_DIRECT.0, top)],
                main,
                direct_gain,
                focus,
            );
            wire(
                d,
                &[(right(PATH_DIRECT), top), (pre_x, top), (pre_x, PATH_PRE_EQ.1)],
                main,
                direct_gain,
                focus,
            );
        }

        // Subtle external input indicators into live oscillators
        for i in 0..3 {
            if library.engines[i].live() {
                let bus_idx = usize::from(library.input_bus[i] != 0);
                let src_r = if bus_idx == 0 { PATH_MAIN } else { PATH_AUX };
                let b_ink = if bus_idx == 0 { main } else { aux };
                let pr = path_preview(i);
                d.poly(
                    &[
                        (src_r.0 + 14., src_r.1 + src_r.3),
                        (22., src_r.1 + src_r.3 + 8.),
                        (22., mid_y(pr)),
                        (pr.0, mid_y(pr)),
                    ],
                    tint(b_ink, if unmuted[bus_idx] { 0.55 } else { 0.22 }),
                    1.2,
                );
            }
        }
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
        let bus_gain = voice.max(direct_gain);
        let fx_focus = mix_focus || focus;
        let pre_eq_on = k[BUS_EQ_PRE + crate::effects::POWER] > SILENT && k[BUS_EQ_PRE + 5] > SILENT;
        let post_eq_on =
            k[BUS_EQ_POST + crate::effects::POWER] > SILENT && k[BUS_EQ_POST + 5] > SILENT;
        wire(
            d,
            &[(right(PATH_PRE_EQ), y), (PATH_FX.0, y)],
            LIME,
            bus_gain,
            fx_focus,
        );
        wire(
            d,
            &[(right(PATH_FX), y), (PATH_POST_EQ.0, y)],
            AQUA,
            bus_gain,
            fx_focus,
        );
        wire(
            d,
            &[(right(PATH_POST_EQ), y), (PATH_OUT.0, y)],
            SKY,
            bus_gain,
            fx_focus,
        );
        node(
            d,
            PATH_PRE_EQ,
            "Pre EQ",
            if pre_eq_on { LIME } else { MUTED },
            fx_focus || d.is_hovered(FLOW_EQ_CARD[0]),
        );
        node(d, PATH_FX, "FX", AQUA, fx_focus);
        node(
            d,
            PATH_POST_EQ,
            "Post EQ",
            if post_eq_on { SKY } else { MUTED },
            fx_focus || d.is_hovered(FLOW_EQ_CARD[1]),
        );
        node(d, PATH_OUT, "Out", TEXT, fx_focus);
        for (start, end, ink) in [
            (right(BODY_LINK), PATH_PRE_EQ.0, SKY),
            (right(PATH_PRE_EQ), PATH_FX.0, LIME),
            (right(PATH_FX), PATH_POST_EQ.0, AQUA),
            (right(PATH_POST_EQ), PATH_OUT.0, SKY),
        ] {
            let mid = (start + end) * 0.5;
            d.poly(
                &[(mid - 2., y - 3.), (mid + 1., y), (mid - 2., y + 3.)],
                ink,
                1.5,
            );
        }
    }

    fn draw_flow_eq_card(
        &self,
        d: &mut Draw,
        p: &Patch,
        f: &Frame,
        slot: usize,
        bus: EqBus,
        title: &str,
        accent: Ink,
    ) {
        let card = FLOW_EQ_CARD[slot];
        let base = eq_base(bus);
        let key_pow = base + crate::effects::POWER;
        let power = f.values[key_pow];
        let enabled = power > SILENT;
        let wet = enabled && f.values[base + 5] > SILENT;
        d.panel_fill(card, PANEL);

        let r = flow_eq_power(slot);
        let source = self.source();
        let c = if enabled { accent } else { TEXT };
        let ring = source.map_or(if enabled || d.is_hovered(r) { c } else { MUTED }, |s| SOURCE[s]);
        if let Some(s) = source {
            d.outline_rounded(r.0 + 0.5, r.1 + 0.5, r.2 - 1., r.3 - 1., 4., SOURCE[s], 1.2);
            d.text_centered(
                r.0 + r.2 * 0.5,
                r.1 + r.3 * 0.5 + 3.5,
                &format!("{:+.0}", 100. * p.depth[s][key_pow]),
                10.,
                SOURCE[s],
            );
        } else {
            if d.is_hovered(r) {
                d.outline(r, tint(ring, 0.72));
            }
            let pcx = r.0 + r.2 * 0.5;
            let pcy = r.1 + r.3 * 0.5;
            d.circle(pcx, pcy, 8., tint(ring, 0.12 + 0.12 * power), true);
            let arc: [_; 25] = std::array::from_fn(|i| {
                let a = std::f32::consts::TAU * (0.84 + 0.82 * i as f32 / 24.);
                (pcx + a.cos() * 5.6, pcy + a.sin() * 5.6)
            });
            d.poly(&arc, ring, 1.5);
            d.line(pcx, pcy - 7., pcx, pcy, ring, 1.6);
            if let Some(s) = p.depth.iter().position(|row| row[key_pow].abs() > 1e-5) {
                d.circle(pcx + 8., pcy - 7., 1.8, SOURCE[s], true);
            }
        }
        self.title(
            d,
            card.0 + 40.,
            card.1 + 24.,
            title,
            13.5,
            if enabled { TEXT } else { MUTED },
        );
        let status = if !enabled {
            "Bypassed"
        } else if !wet {
            "Dry"
        } else {
            "Active"
        };
        d.text_right(
            card.0 + card.2 - 12.,
            card.1 + 23.,
            status,
            11.,
            if wet { accent } else { MUTED },
        );

        let dimmed = d.dimmed;
        d.dimmed = dimmed || !enabled;
        let graph = flow_eq_graph(slot);
        if d.dimmed {
            self.draw_eq_graph(d, f, bus, None, graph, accent, true);
        } else {
            self.knob_state(base)
                .draw(d, |d| self.draw_eq_graph(d, f, bus, None, graph, accent, true));
        }
        d.dimmed = dimmed;
    }

    pub(super) fn paths(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let library = self.controls.view_library();
        d.panel_fill(PATH_DIAGRAM, PANEL);
        self.signal(d, p, f, &library);
        self.draw_flow_eq_card(d, p, f, 0, EqBus::PreFx, "Pre-FX EQ", LIME);
        self.draw_flow_eq_card(d, p, f, 1, EqBus::PostFx, "Post-FX EQ", SKY);
    }

    pub(super) fn noise(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let ink = LFO_COLORS[3];
        let design = self.controls.view_design();
        let source = design.input.aux_send;
        self.title(d, 286., 106., "Noise", 16., ink);
        let source_label = if source.is_noise() {
            format!("{} Noise", source.label())
        } else {
            source.label().to_owned()
        };
        choices::select(d, NOISE_SOURCE, &source_label, ink, false);
        button(d, NOISE_MATRIX, "Osc Modulation   ›", TEXT, false);
        let (x, y, w, h) = NOISE_PREVIEW;
        if source.is_noise() {
            // Stable gridless preview of the noise generator directly on PANEL.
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
                    mid - (h * 0.45) * (v * 1.5).clamp(-1., 1.),
                )
            });
            d.line(x, mid, x + w, mid, LINE, 1.);
            d.area(&wave, mid, tint(ink, 0.12));
            d.poly(&wave, ink, 1.35);
        } else {
            for bus in 0..2 {
                if source != AuxSendSource::Both
                    && source != [AuxSendSource::Main, AuxSendSource::Aux][bus]
                {
                    continue;
                }
                let cy = y + if source == AuxSendSource::Both {
                    36. + 92. * bus as f32
                } else {
                    82.
                };
                let c = SOURCE[MAIN_MOD + bus];
                self.title(d, x, cy, ["Main In", "Aux In"][bus], 13., c);
                d.text_right(x + w, cy, self.bus_status(f, bus), 12., TEXT);
                for (channel, peak) in f.input_peaks[bus].into_iter().enumerate() {
                    inputs::meter(d, x, cy + 14. + channel as f32 * 14., w, peak, c);
                }
            }
        }
        d.line(286., 374., 850., 374., LINE, 1.);
        d.line(440., 392., 440., 616., LINE, 1.);
        self.title(d, 458., 396., "Filter sends", 13., TEXT);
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
    }

    pub(super) fn osc_modulation(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let library = self.controls.view_library();
        let k = &f.values;
        let dimmed = d.dimmed;
        let top = OSC_DETAIL.1;
        let header_y = 348.;
        let design = self.controls.view_design();
        let feed = design.input.aux_send;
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
        let bypass = design.bypass.sources(library.bypass);
        let mod_off = dimmed || design.bypass.osc_mod;
        d.dimmed = mod_off;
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
                d.dimmed |= bypass[source];
                d.text_centered(r.0 + r.2 * 0.5, header_y, names[source], 11., c);
                d.dimmed = mod_off;
            }
        }
        for (x, label, always_lit) in [
            (311., "To", true),
            (404., "Sync source", false),
            (510., "Sync", false),
            (619., "Drive", true),
            (768., "Curve", true),
        ] {
            d.dimmed = dimmed || (design.bypass.osc_mod && !always_lit);
            d.with_label_font(|d| d.text_centered(x, 118., label, 12., TEXT));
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
            d.dimmed = mod_off || bypass[i];
            if i == 3 {
                node(d, noise_link(), feed.short(), c, false);
                continue;
            }
            let label = format!("Osc {}", OSC_NAMES[i]);
            self.title(d, 289., y + 5., &label, 13., c);
            d.dimmed = dimmed || bypass[i];
            let ry = osc_mod_row_y(i);
            self.title(d, 289., ry + 29., &label, 13., c);
            d.dimmed = dimmed;
        }
        let active = self.active_adjustment();
        path_controls(|key, r| {
            let owner = match key {
                175..=177 => key - 175,
                _ => key - SYNC_DEPTH,
            };
            d.dimmed = mod_off || bypass[owner];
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
        d.dimmed = mod_off;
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
                d.dimmed = mod_off || bypass[to] || bypass[from];
                self.path_amount(d, p, f, active, key, r, LFO_COLORS[from]);
                d.dimmed = mod_off;
            }
        }
        d.dimmed = dimmed;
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
                    targets(&ui, osc_mod_drive(row), Hit::Value(Value::Knob(DRIVES[row])));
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
        targets(&ui, PATH_PRE_EQ, Hit::FlowEqFocus(EqBus::PreFx));
        targets(&ui, PATH_FX, Hit::Page(Page::Effects));
        targets(&ui, PATH_POST_EQ, Hit::FlowEqFocus(EqBus::PostFx));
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
        k[SERIES] = 1.;
        k[FILTER_SENDS[0] + 3] = 0.8;
        k[FILTER_SENDS[2] + 1] = 1.;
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
        // The feed is configured at F1 but silent, and only F3 has audio.
        // Hovering F2 should still reveal its incoming F1 → F2 link.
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
    fn filter_nodes_mix_node_and_all_twelve_sends_reveal_by_identity() {
        let ui = surface(Page::Paths);
        targets(&ui, PATH_MIX_NODE, Hit::Reveal(Value::Knob(BLEND_X)));
        for j in 0..FILTERS {
            targets(
                &ui,
                path_filter(j),
                Hit::Reveal(Value::Knob(FILTER_KEYS[j])),
            );
            for i in 0..4 {
                let (x, y) = socket(i, j, 0.975);
                assert_eq!(
                    ui.hit_at(x, y),
                    Some(Hit::Reveal(Value::Knob(FILTER_SENDS[j] + i)))
                );
            }
        }
    }
}
