mod filters;
mod monitors;
mod motion;
mod oscillators;
mod paths;
mod rack;
mod settings;
pub(super) use motion::MotionTrace;
mod unison;
use super::{
    events::{destination, Drag},
    *,
};
use pleasant_ui::{
    bezier::CubicBezier, draw::KnobLayout, theme::rgb, with_alpha as tint, BG, GOLD, LINE, MUTED,
    PANEL, TEXT,
};
pub(super) use rack::RackMotion;

pub(super) const AQUA: Ink = rgb(95, 221, 200);
pub(super) const IRIS: Ink = rgb(176, 159, 255);
const APRICOT: Ink = rgb(249, 178, 112);
const SKY: Ink = rgb(110, 189, 252);
pub(super) const ROSE: Ink = rgb(247, 137, 167);
const LIME: Ink = rgb(185, 218, 129);
pub(super) const SCENE: [Ink; SLOTS.len()] = [AQUA, APRICOT, SKY, ROSE];
pub(super) const SOURCE: [Ink; SOURCES.len()] = [
    AQUA,
    IRIS,
    SKY,
    APRICOT,
    ROSE,
    rgb(104, 213, 250),
    rgb(240, 147, 209),
    LIME,
    GOLD,
    AQUA,
    APRICOT,
    IRIS,
    ROSE,
    LIME,
    SKY,
    AQUA,
    IRIS,
    APRICOT,
    ROSE,
    LIME,
    SKY,
    GOLD,
    ROSE,
    IRIS,
    AQUA,
    rgb(90, 232, 168),
    rgb(255, 164, 92),
];
const STAGE: [Ink; 5] = [AQUA, IRIS, GOLD, APRICOT, SKY];

pub(super) fn color(i: usize) -> Ink {
    if let Some((j, _)) = engine_control(i) {
        return [AQUA, IRIS, LIME][j];
    }
    if let Some(j) = (0..3).find(|&j| {
        LOWER[j].contains(&i)
            || UPPER[j].contains(&i)
            || VARIATION[j].contains(&i)
            || i == DRIFT_MIX + j
    }) {
        return [AQUA, IRIS, LIME][j];
    }
    match i {
        CHAIN_ORDER | BLEND_X | BLEND_Y => GOLD,
        CUT3.. => LIME,
        238..=248 => unison::color(i),
        154..=160 => APRICOT,
        161..=167 => SKY,
        PATHS.. => [AQUA, IRIS, LIME, GOLD, ROSE][(i - TONE) / 14 % 5],
        AUDIO.. => SOURCE[i - AUDIO],
        CROSS.. => [AQUA, IRIS, LIME][(i - CROSS) / 4],
        0..=4 | 17..=18 => AQUA,
        5..=9 | 19..=20 => IRIS,
        CUTOFF..=MODE | TRACK | MODEL | WET | SEND..=85 => APRICOT,
        CUT2..=MODE2 | 74 | 76 | 78..=80 | 86.. => SKY,
        ATTACK..=RELEASE => SKY,
        DRIVE_A..=30 => STAGE[(i - DRIVE_A) / 2],
        42..=48 | 59..=63 => LIME,
        49..=53 => AQUA,
        54..=58 => IRIS,
        64..=69 => ROSE,
        32..=35 => SOURCE[5],
        36..=39 => SOURCE[6],
        40 => LIME,
        _ => GOLD,
    }
}

pub(super) fn button(d: &mut Draw, r: Rect, text: &str, c: Ink, on: bool) {
    let hover = d.is_hovered(r);
    let (x, y, w, h) = r;
    d.rect(
        x,
        y,
        w,
        h,
        if on { tint(c, 0.17) } else { tint(LINE, 0.72) },
    );
    if on || hover {
        d.outline(r, tint(c, if hover { 0.85 } else { 0.55 }));
    }
    d.with_label_font(|d| {
        d.text_centered(
            x + w / 2.,
            y + h / 2. + 4.,
            text,
            12.,
            if on { c } else { TEXT },
        )
    });
}

pub(super) fn chevron(d: &mut Draw, r: Rect, c: Ink) {
    let x = r.0 + r.2 - 10.;
    let y = r.1 + r.3 * 0.5;
    d.poly(&[(x - 2., y - 4.), (x + 2., y), (x - 2., y + 4.)], c, 1.45);
}

pub(super) fn quiet(d: &mut Draw, r: Rect, text: &str, c: Ink, on: bool) {
    let hover = d.is_hovered(r);
    if on || hover {
        d.panel_fill(r, tint(c, if on { 0.19 } else { 0.10 }));
    }
    d.with_label_font(|d| {
        d.text_centered(
            r.0 + r.2 * 0.5,
            r.1 + r.3 * 0.5 + 4.,
            text,
            12.,
            if on || hover { c } else { MUTED },
        )
    });
}

pub(super) fn bar(d: &mut Draw, r: Rect, name: &str, value: &str, n: f32, c: Ink) {
    let (x, y, w, h) = r;
    d.with_label_font(|d| d.text(x + 2., y + 15., name, 12., TEXT));
    d.text_right(x + w - 2., y + 15., value, 12., c);
    d.rect(x + 3., y + h - 10., w - 6., 3., LINE);
    d.rect(x + 3., y + h - 10., (w - 6.) * n, 3., c);
    d.circle(
        x + 3. + (w - 6.) * n,
        y + h - 8.5,
        if d.is_hovered(r) { 5. } else { 3.6 },
        c,
        true,
    );
}

// The inner dial follows the signed assignment. The outer arc still shows
// where the modulation takes the parameter relative to its manual value.
fn depth_knob(d: &mut Draw, layout: &KnobLayout, label: &str, s: usize, depth: f32, hover: bool) {
    let empty = depth.abs() < 1e-5;
    let ink = if empty && !hover { MUTED } else { SOURCE[s] };
    let value = if empty && !hover {
        String::new()
    } else if empty {
        "0%".into()
    } else if depth.abs() > 0.999 {
        format!("{:+.0}%", depth * 100.)
    } else {
        format!("{:+.1}%", depth * 100.)
    };
    d.knob_with_layout_bipolar(layout, label, &value, 0.5 + 0.5 * depth, ink, false);
}

fn grip(d: &mut Draw, x: f32, y: f32, c: Ink) {
    for j in 0..3 {
        for i in 0..2 {
            d.circle(x + i as f32 * 4., y + j as f32 * 4., 1.1, c, true);
        }
    }
}

pub(super) fn page_osc(page: Page) -> Option<usize> {
    match page {
        Page::Sources(j) | Page::Unison(j) => Some(j),
        _ => None,
    }
}

impl Surface {
    pub(super) fn title(&self, d: &mut Draw, x: f32, y: f32, label: &str, size: f32, color: Ink) {
        let prev = d.font;
        d.font = self.bold.get();
        d.text(x, y, label, size, color);
        d.font = prev;
    }
    pub(super) fn source(&self) -> Option<usize> {
        if let Some(Drag::Route(s)) = self.drag {
            Some(s)
        } else {
            self.selected
        }
    }

    fn header(&self, d: &mut Draw, p: &Patch, f: &Frame, appearance: &str) {
        if self.page == Page::Library || d.is_hovered(PRESET) {
            d.panel_fill(PRESET, PANEL);
        }
        d.offset_x = -LEFT;
        plots::logo(d);
        self.title(d, 58., 28., "TABLEAU", 19., TEXT);
        {
            let setup = self.controls.setup.read();
            d.with_label_font(|d| {
                let preset = d.fit_text(&setup.name, 99., 11.5);
                d.text(59., 45., &preset, 11.5, AQUA);
            });
        }
        d.poly(&[(157., 39.), (161., 43.), (165., 39.)], AQUA, 1.5);
        d.offset_x = 0.;
        let eco = self.controls.design.read().eco;
        button(d, ECO, if eco { "Eco on" } else { "Eco off" }, LIME, eco);
        for (i, (page, name)) in TABS.into_iter().enumerate() {
            let r = tab(i);
            let on = self.page.section() == page;
            let mid = r.0 + r.2 * 0.5;
            if d.is_hovered(r) {
                d.panel_fill(r, PANEL);
            }
            let font = d.font;
            d.font = self.bold.get();
            d.text_centered(mid, 21., name, 13., if on { AQUA } else { TEXT });
            d.font = font;
            if on {
                d.rounded_rect(mid - 14., 28., 28., 2., 1., AQUA);
            }
        }
        let selected = self.page.position().1;
        for (i, &(_, label)) in self.page.editors().iter().enumerate() {
            let r = editor_tab(self.page, i);
            let ink = if i == selected {
                AQUA
            } else if d.is_hovered(r) {
                TEXT
            } else {
                MUTED
            };
            d.with_label_font(|d| d.text_centered(r.0 + 0.5 * r.2, r.1 + 16., label, 11.5, ink));
        }
        if let Some(s) = self.source() {
            button(d, ROUTING, &format!("{}   ×", SOURCES[s]), SOURCE[s], true);
        } else {
            d.text_right(768., 34., &format!("{:02}", f.voices), 12., MUTED);
            for (i, peak) in f
                .peak
                .iter()
                .enumerate()
                .filter(|_| self.page != Page::Effects)
            {
                let y = 21. + 9. * i as f32;
                let n = (1. + peak.max(0.0001).log10() / 2.4).clamp(0., 1.);
                for j in 0..23 {
                    let c = if j < 18 {
                        AQUA
                    } else if j < 21 {
                        GOLD
                    } else {
                        ROSE
                    };
                    d.rounded_rect(
                        777. + j as f32 * 2.8,
                        y,
                        2.,
                        5.,
                        1.,
                        if (j as f32) < n * 23. { c } else { LINE },
                    );
                }
            }
        }
        if let Some(s) = self.source() {
            let amount = p.depth[s][OUT];
            bar(
                d,
                OUTPUT,
                "Output depth",
                &format!("{:+.0}%", 100. * amount),
                0.5 + amount * 0.5,
                SOURCE[s],
            );
        } else {
            bar(
                d,
                OUTPUT,
                "Output",
                &readout(OUT, p.knobs[OUT]),
                p.knobs[OUT],
                GOLD,
            );
        }
        d.appearance_button(THEME, appearance);
    }

    fn transfer_curve(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let (x, y, w, h) = TRANSFER;
        let hover = d
            .hover
            .filter(|&(a, b)| point_in_rect(a, b, TRANSFER))
            .map(|(a, _)| knot(a));
        let source = self.source();
        let ink = source.map_or(color(SHAPE), |s| SOURCE[s]);
        if hover.is_none() {
            self.title(
                d,
                x,
                y - 9.,
                if source.is_some() {
                    "Knot depths"
                } else {
                    "Transfer curve"
                },
                13.,
                TEXT,
            );
        }
        if let Some(key) = hover {
            let label = source.map_or_else(
                || readout(key, p.knobs[key]),
                |s| format!("{:+.1}%", 100. * p.depth[s][key]),
            );
            d.text_right(x + w, y - 9., &format!("{}  {label}", NAMES[key]), 11., ink);
        }
        plots::grid(d, TRANSFER, 8);
        let points = |keys: &[f32; N]| {
            std::array::from_fn::<_, 9, _>(|n| {
                (x + w * n as f32 / 8., y + h * (1. - keys[SHAPE + n]))
            })
        };
        let curve = points(&p.knobs);
        if f.voices > 0 && source.is_none() {
            d.poly(&points(&f.values), tint(TEXT, 0.52), 1.4);
        }
        d.poly(&curve, if source.is_some() { LINE } else { ink }, 1.7);
        for (i, (px, py)) in curve.into_iter().enumerate() {
            let key = SHAPE + i;
            let hot = hover == Some(key);
            if let Some(s) = source {
                let amount = p.depth[s][key];
                let end = y + h * 0.5 * (1. - amount);
                d.line(px, y + h * 0.5, px, end, ink, 3.);
                d.circle(px, end, if hot { 5. } else { 3.5 }, ink, true);
            } else {
                d.circle(
                    px,
                    py,
                    if hot { 5. } else { 3.5 },
                    if hot { TEXT } else { ink },
                    true,
                );
                if let Some(s) = p.depth.iter().position(|r| r[key].abs() > 1e-5) {
                    d.circle(px, y + h + 6., 1.9, SOURCE[s], true);
                }
            }
        }
    }

    pub(super) fn global(&self, s: usize) -> bool {
        (0..SLOTS.len()).any(|i| {
            let r = self.route(s, i);
            r.active() && !r.per_note
        })
    }

    fn rail(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let (x, y, w, h) = MOD_STRIP;
        d.panel_fill(MOD_STRIP, PANEL);
        let open = self.inspector.open;
        quiet(d, rail_tab(false), "Modulators", AQUA, !open);
        quiet(d, rail_tab(true), "Inspector", AQUA, open);
        let slide = self
            .inspector
            .slide
            .map(|t| t.elapsed().as_secs_f32())
            .filter(|&t| t < pleasant_ui::page_slide::DURATION);
        if let Some(t) = slide {
            self.animating.set(true);
            let hover = d.hover.take();
            d.scissor(x, y + 37., w, h - 37.);
            self.sources(d, p, f);
            d.offset_x = if open {
                pleasant_ui::page_slide::position(w, 0., t)
            } else {
                pleasant_ui::page_slide::position(0., w, t)
            };
            d.rect(x, y + 37., w, h - 37., PANEL);
            d.line(x, y + 37., x, y + h, LINE, 1.);
            self.draw_inspector(d, f);
            d.offset_x = 0.;
            d.reset_scissor();
            d.hover = hover;
        } else if open {
            self.draw_inspector(d, f);
        } else {
            self.sources(d, p, f);
        }
    }

    fn sources(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let design = self.controls.view_design();
        for y in [201., 303., 381., 439., 497.] {
            d.line(
                MOD_STRIP.0 + 12.,
                y,
                MOD_STRIP.0 + MOD_STRIP.2 - 12.,
                y,
                LINE,
                1.,
            );
        }
        for (s, &c) in SOURCE.iter().enumerate() {
            let r = source(s);
            let (x, y, w, h) = r;
            let link = source_link(s);
            let hover = d.is_hovered(r) && !link.is_some_and(|a| d.is_hovered(a));
            let on = self.source() == Some(s) || self.page == Page::Motion(s);
            let assigned = p.depth[s]
                .iter()
                .enumerate()
                .any(|(i, v)| !retired(i) && v.abs() > 1e-5)
                || (0..SLOTS.len()).any(|i| self.route(s, i).depth != 0.);
            if on || hover {
                d.panel_fill(r, tint(c, if on { 0.15 } else { 0.075 }));
            }
            let ink = if on || hover {
                c
            } else if assigned {
                TEXT
            } else {
                MUTED
            };
            let name = match s {
                2 => "Amp",
                4 => "Wheel",
                7 => "Hold",
                21 => "Key",
                22 => "Strike",
                23 => "Gest 1",
                24 => "Gest 2",
                _ => SOURCES[s],
            };
            let compact_env = matches!(s, 3..=6 | 13 | 14 | 17..=22);
            let cy = y + if matches!(s, 7 | 8) {
                15.
            } else if compact_env {
                10.5
            } else {
                h * 0.5
            };
            if on || hover {
                grip(d, x + 5., cy - 4., c);
            } else if assigned {
                d.circle(x + 7., cy, 2., c, true);
            }
            d.with_label_font(|d| d.text(x + 14., cy + 4., name, 12., ink));
            if let Some(r) = link {
                chevron(
                    d,
                    r,
                    if d.is_hovered(r) {
                        c
                    } else {
                        tint(MUTED, 0.74)
                    },
                );
            }
            let w = w - if link.is_some() { 18. } else { 0. };
            let global = self.global(s);
            if is_lfo(s) {
                let lfo = if s < 2 {
                    &design.lfos[s]
                } else {
                    &design.curves.shapes[s - 15]
                };
                plots::low_freq(
                    d,
                    s,
                    (x + 59., y + 2., w - 65., h - 4.),
                    f,
                    if on || hover || assigned {
                        c
                    } else {
                        tint(c, 0.65)
                    },
                    global,
                    lfo,
                );
                continue;
            }
            let live = if f.voices == 0 {
                0.
            } else if global {
                f.shared[s]
            } else {
                f.sources[s]
            };
            if matches!(s, 7 | 8) {
                let k = RANDOM + s - 7;
                let bar_rect = motion_bar(k);
                if let Some(src) = self.source() {
                    let n = p.depth[src][k];
                    bar(
                        d,
                        bar_rect,
                        "",
                        &format!("{:+.0}%", 100. * n),
                        0.5 + n * 0.5,
                        SOURCE[src],
                    );
                    d.outline(bar_rect, tint(SOURCE[src], 0.5));
                } else {
                    bar(
                        d,
                        bar_rect,
                        "",
                        &readout(k, p.knobs[k]),
                        p.knobs[k],
                        if hover { c } else { MUTED },
                    );
                }
                d.circle(
                    x + w - 9.,
                    cy,
                    2.5,
                    tint(c, 0.25 + 0.75 * live.clamp(0., 1.)),
                    true,
                );
                continue;
            }
            let manual = (9..13).contains(&s);
            let n = if manual {
                self.controls.macros[s - 9].amount.value()
            } else {
                live
            };
            let (left, width, cy) = if compact_env {
                (x + 14., w - 17., y + 21.)
            } else if manual {
                let (l, _, width, _) = macro_bar(s - 9);
                if s >= 11 {
                    let g = design.generators[s - 11];
                    let label = if g.mode == 0 {
                        format!("{:.0}%", n * 100.)
                    } else {
                        availability::macro_rate(g.sync, n)
                    };
                    d.text_centered(l + width / 2., cy - 1., &label, 10., c);
                    (l + 6., width - 12., cy + 7.)
                } else {
                    (l + 6., width - 12., cy)
                }
            } else {
                let offset = if s == 2 { 53. } else { 74. };
                (x + offset, w - offset - 8., cy)
            };
            d.rounded_rect(left, cy - 1.5, width, 3., 1.5, LINE);
            if n > 0. {
                d.rounded_rect(left, cy - 1.5, width * n, 3., 1.5, c);
            }
            if manual {
                d.circle(
                    left + width * n,
                    cy,
                    if hover { 4.5 } else { 3.5 },
                    if hover || on || assigned { c } else { MUTED },
                    true,
                );
                if f.voices > 0 && (live - n).abs() > 0.002 {
                    d.circle(left + width * live.clamp(0., 1.), cy, 2.4, TEXT, true);
                }
            }
        }
    }

    fn knobs(&self, d: &mut Draw, p: &Patch, f: &Frame, page: Page) {
        let drop = destination(self.hovered());
        knobs_for(page, self.engines(), |key, r, label| {
            let state = self.knob_state(key);
            if let Page::Unison(j) = page {
                if key == stack(j) {
                    self.voices(d, j, p, r);
                    return;
                }
            }
            state.draw(d, |d| {
                if let Some(pad) = pads::Pad::triangle(key, r) {
                    self.draw_pad(d, p, f, pad);
                    return;
                }
                if STAGES.contains(&key) {
                    self.drive_field(d, p, f, key, r, label);
                    return;
                }
                if page == Page::Oscillators && r.3 <= 36. {
                    self.osc_field(d, p, f, key, r, label);
                    return;
                }
                if self.source().is_none() && self.discrete(d, r, key, label, p, f) {
                    return;
                }
                let mut layout = KnobLayout::new(r).with_text_sizes(12., 11.5);
                layout.radius = 18.;
                layout.cy = r.1 + 45.;
                layout.label_y = r.1 + 14.;
                layout.value_y = r.1 + 82.;
                if matches!(page, Page::Unison(_)) && r.3 == 50. {
                    return;
                }
                let c = color(key);
                let n = p.knobs[key];
                if self.source().is_none() {
                    if matches!(key, 1 | 2 | 6 | 7 | 43 | 44) {
                        fields::tuning(d, key, r, label, p, f, c);
                        return;
                    }
                    if let Some(field) = fields::Field::new(key, r) {
                        field.draw(d, label, p, f, c, self);
                        return;
                    }
                }
                let center = (layout.cx, layout.cy);
                if d.is_hovered(r) || self.source().is_some() && drop == Some(key) {
                    d.soft_circle(
                        center.0,
                        center.1,
                        33.,
                        tint(self.source().map_or(c, |s| SOURCE[s]), 0.28),
                    );
                }
                if let Some(Drag::Route(s)) = self.drag.filter(|_| !state.blocked()) {
                    d.circle(center.0, center.1, 25., tint(SOURCE[s], 0.46), false);
                }
                let editing = self.source();
                let display = self.display_value(key, n);
                if let Some(s) = editing {
                    depth_knob(d, &layout, label, s, p.depth[s][key], drop == Some(key));
                } else if bipolar(key) {
                    d.knob_with_layout_bipolar(&layout, label, &display, n, c, false);
                } else {
                    d.knob_with_layout(&layout, label, &display, n, c, false);
                }
                let mut last = None;
                let mut dot = 0.;
                for (s, &accent) in SOURCE.iter().enumerate() {
                    if editing.is_none() && p.depth[s][key].abs() > 1e-5 {
                        last = Some(s);
                        d.circle(
                            center.0 + 28. + (dot / 30.0_f32).floor() * 5.,
                            center.1 - 12. + dot % 30.,
                            2.3,
                            accent,
                            true,
                        );
                        dot += 6.;
                    }
                }
                if let Some(s) = self.source().or(last) {
                    let depth = p.depth[s][key];
                    if depth.abs() > 1e-5 {
                        let (start, end) = if is_lfo(s) {
                            (n - depth, n + depth)
                        } else {
                            (n, n + depth)
                        };
                        plots::range(d, center, 22.5, start, end, tint(SOURCE[s], 0.78));
                    }
                    if f.voices > 0 && (last.is_some() || depth.abs() > 1e-5) {
                        plots::range(d, center, 22.5, f.values[key], f.values[key], TEXT);
                    }
                }
            });
        });
    }

    fn scenes(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        d.panel_fill(SIDE, PANEL);
        let bank = self.controls.bank.read();
        let isolated = self.controls.solo_in(&bank);
        let cue = isolated.map_or_else(|| self.cue(), |i| FIRST + i);
        let weights = self.controls.weights();
        if let Some(i) = isolated {
            self.title(
                d,
                901.,
                91.,
                &format!("Editing {}", SLOTS[i]),
                16.,
                SCENE[i],
            );
            button(d, CANCEL, "Exit solo", GOLD, true);
        } else if let Some(i) = self.armed {
            self.title(d, 901., 91., &format!("Armed {}", SLOTS[i]), 15., ROSE);
            if bank.slots[i].is_some() {
                button(
                    d,
                    CLEAR,
                    if self.confirm_clear {
                        "Confirm"
                    } else {
                        "Clear"
                    },
                    ROSE,
                    self.confirm_clear,
                );
            }
            button(d, CANCEL, "Cancel", MUTED, false);
        } else {
            self.title(d, 901., 91., "Scenes", 16., TEXT);
            button(
                d,
                CAPTURE,
                "Capture timbre",
                AQUA,
                self.controls.library.read().capture,
            );
            if let Some(s) = self.source() {
                d.text_right(1127., 90., "DEPTH", 11., SOURCE[s]);
            } else {
                d.text_right(1127., 90., "MORPH", 11., MUTED);
            }
        }
        button(d, LIVE_BUTTON, "Live", AQUA, cue == LIVE);
        button(d, BASE_BUTTON, "Base", GOLD, cue == BASE);
        button(d, SET_BASE, "Set base", GOLD, false);
        for (i, &c) in SCENE.iter().enumerate() {
            let r = row(i);
            let (x, y, w, _) = r;
            let slot = bank.slots[i].as_ref();
            let empty = slot.is_none();
            let armed = self.armed == Some(i);
            let on = cue == i + FIRST && !empty;
            let moving = isolated.is_none() && f.modulating && f.voices > 0;
            let current = if moving { f.weights[i] } else { weights[i] };
            let cy = y + r.3 * 0.5;
            if empty && !armed {
                let hover = d.is_hovered(r);
                if hover {
                    d.panel_fill(r, tint(c, 0.07));
                }
                let ink = if hover { c } else { MUTED };
                d.circle(x + 10., cy, 4., ink, false);
                let px = x + w - 29.;
                d.line(px - 6., cy, px + 6., cy, ink, 1.6);
                d.line(px, cy - 6., px, cy + 6., ink, 1.6);
                continue;
            }
            if on || armed || d.is_hovered(r) {
                d.panel_fill(
                    r,
                    tint(
                        if armed { ROSE } else { c },
                        if on || armed { 0.11 } else { 0.05 },
                    ),
                );
            }
            if on || armed {
                d.rounded_rect(x + 1., y + 4., 3., 38., 1.5, if armed { ROSE } else { c });
            }
            d.circle(x + 10., cy, 4., c, true);
            let name = slot.map_or("New", |v| v.name.as_str());
            let nx = x + 20.;
            let width = arm(i).0 - nx - 4.;
            if let Some(rename) = self.rename.as_ref().filter(|r| r.slot == i) {
                d.panel_fill((nx - 3., cy - 11., width + 6., 22.), tint(BG, 0.72));
                let sel = rename.selection();
                let cursor_px = d.text_width(&rename.text[..rename.cursor], 13.);
                let scroll = (cursor_px - (width - 2.)).max(0.);
                d.scissor(nx - 2., cy - 11., width + 4., 22.);
                if !sel.is_empty() {
                    let x0 = nx - scroll + d.text_width(&rename.text[..sel.start], 13.);
                    let x1 = nx - scroll + d.text_width(&rename.text[..sel.end], 13.);
                    d.rect(x0, cy - 9., (x1 - x0).max(1.), 17., tint(c, 0.30));
                }
                d.text(nx - scroll, cy + 4., &rename.text, 13., TEXT);
                if (rename.blink_start.elapsed().as_secs_f32() % 1.06) < 0.56 {
                    let caret_x = nx - scroll + cursor_px;
                    d.line(caret_x, cy - 9., caret_x, cy + 8., c, 1.5);
                }
                d.reset_scissor();
                d.line(nx - 2., cy + 10., nx + width + 2., cy + 10., c, 1.5);
            } else {
                let prev = d.font;
                d.font = self.bold.get();
                let title = d.fit_text(name, width, 13.).into_owned();
                d.text(nx, cy + 4., &title, 13., TEXT);
                d.font = prev;
            }
            if armed {
                let count = self.controls.sound(&bank, cue).changes(&bank.base).count();
                let save = full_arm(i);
                d.panel_fill(
                    save,
                    tint(ROSE, if d.is_hovered(save) { 0.28 } else { 0.16 }),
                );
                d.with_label_font(|d| {
                    d.text_centered(
                        save.0 + save.2 / 2.,
                        cy + 4.,
                        &format!("Save {count}"),
                        11.,
                        ROSE,
                    )
                });
            } else {
                let record = arm(i);
                let hover = d.is_hovered(record);
                d.panel_fill(record, if hover { tint(ROSE, 0.18) } else { LINE });
                d.circle(
                    record.0 + record.2 * 0.5,
                    cy,
                    4.5,
                    if hover { ROSE } else { MUTED },
                    true,
                );
                if self.armed.is_none() {
                    d.panel_fill(solo(i), LINE);
                    quiet(d, solo(i), "S", GOLD, isolated == Some(i));
                }
            }
            if empty {
                continue;
            }
            let mr = morph(i);
            if isolated.is_some() {
                d.text_right(mr.0 + mr.2 - 10., cy + 4., "Paused", 11.5, MUTED);
                continue;
            }
            let mut knob = KnobLayout::new(mr);
            knob.cx = x + w - 29.;
            knob.cy = cy;
            knob.radius = 15.5;
            let center = (knob.cx, knob.cy);
            let mut shown = None;
            let mut poly = false;
            let mut dot = 0.;
            let editing = self.source();
            for (s, &ink) in SOURCE.iter().enumerate() {
                let r = self.route(s, i);
                if r.depth == 0. || editing.is_some_and(|e| e != s) {
                    continue;
                }
                if editing.is_none() {
                    d.circle(
                        knob.cx + 22. + (dot / 35.0_f32).floor() * 4.,
                        knob.cy - 15. + dot % 35.,
                        2.,
                        if r.bypass { MUTED } else { ink },
                        true,
                    );
                    dot += 5.;
                }
                if r.active() {
                    shown = Some(s);
                    poly |= r.per_note;
                }
            }
            if let Some(Drag::Route(s)) = self.drag {
                let preview =
                    matches!(self.preview(),Some(Preview::Scene(src,slot,_)) if (src,slot)==(s,i));
                d.outline(mr, tint(SOURCE[s], if preview { 1. } else { 0.48 }));
                if preview {
                    d.soft_circle(knob.cx, knob.cy, 30., tint(SOURCE[s], 0.38));
                }
            }
            if let Some(s) = editing {
                let hover = d.is_hovered(mr);
                let depth = self.route(s, i).depth;
                let visible = depth.abs() > 1e-5 || hover;
                let ink = if visible { SOURCE[s] } else { MUTED };
                d.knob_with_layout_bipolar(&knob, "", "", 0.5 + depth * 0.5, ink, false);
                if visible {
                    let pct = if depth.abs() < 0.1 && depth != 0. {
                        format!("{:+.1}%", 100. * depth)
                    } else {
                        format!("{:+.0}%", 100. * depth)
                    };
                    d.text_right(knob.cx - 25., cy + 4., &pct, 11., ink);
                }
            } else {
                let pct = format!("{:.0}%", current * 100.);
                d.text_right(
                    knob.cx - 25.,
                    cy + 4.,
                    &pct,
                    11.5,
                    if isolated.is_some() { MUTED } else { TEXT },
                );
                d.knob_with_layout(
                    &knob,
                    "",
                    "",
                    weights[i],
                    if isolated.is_some() { MUTED } else { c },
                    isolated.is_some(),
                );
                if isolated.is_some() {
                    for x in [knob.cx - 3., knob.cx + 3.] {
                        d.line(x, knob.cy - 4., x, knob.cy + 4., MUTED, 2.5);
                    }
                }
            }
            if isolated.is_none() || editing.is_some() {
                if let Some(s) = editing.or(shown) {
                    let r = self.route(s, i);
                    if r.active() {
                        let low = if r.bipolar {
                            weights[i] - r.depth
                        } else {
                            weights[i]
                        };
                        plots::range(d, center, 20., low, weights[i] + r.depth, SOURCE[s]);
                    }
                }
                if moving && shown.is_some() {
                    if poly {
                        for dot in &f.dots[..f.voices] {
                            plots::range(d, center, 20., dot[i], dot[i], tint(c, 0.8));
                        }
                    }
                    plots::range(d, center, 20., current, current, TEXT);
                }
            }
        }
        self.orbit(d, p, f, &bank);
        let fade = self.controls.fade.value();
        bar(d, FADE, "Cue fade", &time_label(fade_ms(fade)), fade, GOLD);
    }

    fn orbit_setting(&self, d: &mut Draw, p: &Patch, key: usize, label: &str, c: Ink) {
        self.knob_state(key).draw(d, |d| {
            let r = orbit_control(key);
            let (x, y, w, h) = r;
            let (v, value, ink) = if let Some(s) = self.source() {
                let n = p.depth[s][key];
                (0.5 + 0.5 * n, format!("{:+.0}%", n * 100.), SOURCE[s])
            } else {
                let n = p.knobs[key];
                let text = if matches!(key, 199 | 200) {
                    self.display_value(key, n)
                } else {
                    format!("{:.0}%", n * 100.)
                };
                (n, text, c)
            };
            if matches!(key, 196 | 197) {
                let hover = d.is_hovered(r);
                d.panel(r, PANEL, ink);
                d.panel_fill(r, tint(ink, if hover { 0.28 } else { 0.10 }));
                d.text(x + 7., y + h * 0.5 + 4., label, 13., TEXT);
                d.text_right(x + w - 6., y + h * 0.5 + 4., &value, 12., ink);
            } else if self.source().is_none() && (key == 199 || key == 200 && !self.free_orbit()) {
                choices::select(d, r, &format!("{label}  {value}"), ink, false);
            } else {
                bar(d, r, label, &value, v, ink);
            }
        });
    }

    fn orbit_options(&self, d: &mut Draw, p: &Patch) {
        let c = color(ORBIT);
        let (x, y, w, h) = ORBIT_MENU;
        d.panel_fill((x - 3., y - 2., w + 6., h + 7.), tint(BG, 0.60));
        d.panel(ORBIT_MENU, PANEL, LINE);
        self.title(d, x + 14., y + 30., "Orbit", 15., c);
        self.state(Hit::OrbitButton(3))
            .draw(d, |d| button(d, panel_button(3), "Reset", ROSE, false));
        for (key, label) in ORBIT_OPTIONS.into_iter().zip([
            "Playback",
            "Speed",
            "Influence",
            "Jitter",
            "Note offset",
        ]) {
            self.orbit_setting(d, p, key, label, c);
        }
        d.line(x + 14., y + 188., x + w - 14., y + 188., LINE, 1.);
        self.title(d, x + 14., y + 209., "Scene radius", 13., c);
        let bank = self.controls.bank.read();
        for (i, slot) in bank.slots.iter().enumerate() {
            let name = slot.as_ref().map_or("Empty", |s| s.name.as_str());
            let label = d.with_label_font(|d| d.fit_text(name, 79., 12.).into_owned());
            self.orbit_setting(d, p, 203 + i, &label, SCENE[i]);
        }
    }

    fn orbit(&self, d: &mut Draw, p: &Patch, f: &Frame, bank: &Bank) {
        let c = color(ORBIT);
        self.title(d, 901., 353., "Orbit", 14., c);
        self.state(Hit::OrbitButton(0)).draw(d, |d| {
            button(d, panel_button(0), "Record", ROSE, self.record_path);
        });
        self.state(Hit::OrbitButton(1)).draw(d, |d| {
            let r = panel_button(1);
            let x = r.0 + r.2 * 0.5;
            let y = r.1 + r.3 * 0.5;
            let playing = !self.controls.design.read().pad.paused
                && crate::studio::pick(p.knobs[199], 6) != 0;
            button(d, r, "", c, playing);
            let ink = if playing || d.is_hovered(r) { c } else { TEXT };
            if playing {
                for dx in [-4., 1.] {
                    d.rect(x + dx, y - 5., 3., 10., ink);
                }
            } else {
                d.fill_poly(&[(x - 3.5, y - 5.5), (x + 5.5, y), (x - 3.5, y + 5.5)], ink);
            }
        });
        let r = panel_button(2);
        button(d, r, "", c, self.orbit_menu);
        for dx in [-6., 0., 6.] {
            d.circle(
                r.0 + r.2 * 0.5 + dx,
                r.1 + r.3 * 0.5,
                1.6,
                if self.orbit_menu { c } else { TEXT },
                true,
            );
        }
        plots::grid(d, ORBIT_HIT, 8);
        self.orbit_wave(d);
        self.state(Hit::OrbitPad).draw(d, |d| {
            let pad = self.controls.design.read().pad;
            let path: Vec<_> = pad
                .path
                .iter()
                .take(pad.count as usize)
                .map(|v| screen(*v))
                .collect();
            if path.len() > 1 {
                d.poly(&path, tint(c, 0.75), 1.6);
                for &(x, y) in &path {
                    d.circle(x, y, 1.6, c, true);
                }
            }
            for (i, scene) in bank.slots.iter().enumerate() {
                let (x, y) = screen(pad.nodes[i]);
                let enabled = scene.is_some() && !pad.disabled[i];
                let ink = if enabled { SCENE[i] } else { MUTED };
                d.circle(x, y, 8. + f.weights[i] * 7., tint(ink, 0.22), true);
                d.circle(x, y, 4., ink, enabled);
                if let Some(slot) = scene {
                    d.with_label_font(|d| {
                        let name = d.fit_text(&slot.name, 69., 10.5).into_owned();
                        if x < 1015. {
                            d.text(x + 10., y + 3., &name, 10.5, ink);
                        } else {
                            d.text_right(x - 10., y + 3., &name, 10.5, ink);
                        }
                    });
                }
            }
            let (x, y) = screen(pad.pos(&f.values, f.orbit));
            d.circle(x, y, 7., tint(TEXT, 0.6), false);
            d.circle(x, y, 3.5, TEXT, true);
        });
        if self.source().is_some() {
            self.orbit_setting(d, p, 196, "X", c);
            self.orbit_setting(d, p, 197, "Y", c);
        }
        self.orbit_setting(d, p, 202, "Pad mix", c);
    }

    fn cable(&self, d: &mut Draw) {
        let (Some(Drag::Route(s)), Some((x, y))) = (self.drag, self.hover) else {
            return;
        };
        let (sx, sy, w, h) = if self.inspector.open {
            rail_tab(false)
        } else {
            source(s)
        };
        // Snap the cable to the edge so the signed depth stays readable.
        let (x, y) = if let Some(Preview::Sound(_, i @ (196 | 197), _)) = self.preview() {
            let r = orbit_control(i);
            (r.0, r.1 + r.3 * 0.5)
        } else {
            (x, y)
        };
        let reach = if x > sx { 1. } else { -1. };
        let start = (if reach > 0. { sx + w - 5. } else { sx + 5. }, sy + h / 2.);
        let bend = reach * (0.4 * (x - start.0).abs()).clamp(40., 190.);
        let curve = CubicBezier([start, (start.0 + bend, start.1), (x - bend, y), (x, y)]);
        d.stroke_cubic(curve, tint(SOURCE[s], 0.2), 7., false);
        d.stroke_cubic(curve, SOURCE[s], 2., false);
        d.circle(x, y, 5., SOURCE[s], true);
    }

    fn pane(&self, d: &mut Draw, p: &Patch, f: &Frame, current: Page) {
        match current {
            Page::Paths => self.paths(d, p, f),
            Page::Filters => self.filters(d, p, f),
            Page::Body => self.body(d, f),
            Page::Unison(j) => self.unison(d, p, f, j),
            Page::Sources(osc) => self.source_page(d, osc, p, f),
            Page::Settings => self.settings_page(d, p, f),
            Page::Library => self.library_page(d),
            Page::Effects => self.effects(d, p, f),
            Page::Oscillators => self.oscillators(d, p, f),
            Page::Motion(s) => self.motion(d, p, f, s),
            Page::Active => self.active_routes(d, p),
            Page::Matrix => self.draw_matrix(d, p, f),
        }
        self.knobs(d, p, f, current);
    }
    pub(super) fn paint(&self, d: &mut Draw, p: &Patch, f: &Frame, appearance: &str) {
        let pointer = d.hover;
        if self.menu.is_some() || self.group_menu || self.response.is_some() {
            d.hover = None;
        }
        let menu_hover = d.hover;
        if self.orbit_menu && d.is_hovered(ORBIT_MENU) {
            d.hover = None;
        }
        self.header(d, p, f, appearance);
        let motion = self.slide.and_then(|(from, start)| {
            let elapsed = start.elapsed().as_secs_f32();
            (elapsed < pleasant_ui::page_slide::DURATION).then_some((from, elapsed))
        });
        let fading = self.scope.borrow_mut().update(&self.monitor, f);
        self.animating
            .set(motion.is_some() || fading || self.rename.is_some());
        if let Some((from, elapsed)) = motion {
            let shared_osc = page_osc(from).is_some() && page_osc(self.page).is_some();
            let shared_sources = matches!(
                (from, self.page),
                (Page::Sources(0..=2), Page::Sources(0..=2))
            );
            let travel = if matches!(self.page, Page::Unison(_))
                || from.position() < self.page.position()
                || (from == Page::Oscillators && matches!(self.page, Page::Sources(0..=2)))
                || (shared_sources
                    && matches!((from,self.page), (Page::Sources(a),Page::Sources(b)) if a < b))
            {
                874.
            } else {
                -874.
            };
            let entry = pleasant_ui::page_slide::position(travel, 0., elapsed);
            let top = if shared_osc { 99. } else { 62. };
            d.scissor(14., top, 862., 654. - top);
            let hover = d.hover.take();
            for (page, offset) in [(from, entry - travel), (self.page, entry)] {
                d.offset_x = offset;
                if !shared_osc {
                    if let Some(osc) = page_osc(page) {
                        self.osc_tabs(d, osc);
                    }
                }
                if !shared_sources {
                    if let Page::Sources(osc) = page {
                        self.source_toolbar(d, osc, p);
                    }
                }
                self.pane(d, p, f, page);
            }
            d.offset_x = 0.;
            d.hover = hover;
            d.reset_scissor();
            if shared_osc {
                if let Some(osc) = page_osc(self.page) {
                    self.osc_tabs(d, osc);
                }
            }
            if shared_sources {
                if let Page::Sources(osc) = self.page {
                    self.source_toolbar(d, osc, p);
                }
            }
        } else {
            if let Some(osc) = page_osc(self.page) {
                self.osc_tabs(d, osc);
            }
            if let Page::Sources(osc) = self.page {
                self.source_toolbar(d, osc, p);
            }
            self.pane(d, p, f, self.page);
        }
        self.rail(d, p, f);
        self.scenes(d, p, f);
        if self.orbit_menu {
            d.hover = menu_hover;
            self.orbit_options(d, p);
        }
        if motion.is_none() {
            self.draw_highlight(d);
        }
        if self.group_menu {
            d.hover = pointer;
            d.panel(GROUP_LIST, PANEL, LINE);
            for (i, &(_, label)) in GROUPS.iter().enumerate() {
                let r = group_tab(i);
                let on = self.matrix.first() >= SLOTS.len() && i == self.matrix.group();
                if on || d.is_hovered(r) {
                    d.panel_fill(r, tint(SKY, if on { 0.17 } else { 0.08 }));
                }
                d.with_label_font(|d| {
                    d.text(
                        r.0 + 12.,
                        r.1 + r.3 * 0.5 + 4.,
                        label,
                        12.,
                        if on { SKY } else { TEXT },
                    )
                });
            }
            d.hover = None;
        }
        if let Some(Drag::Route(s)) = self.drag {
            d.outline(OUTPUT, tint(SOURCE[s], 0.48));
        }
        self.keyboard_with_spectrum(d, f.rate);
        self.cable(d);
        self.state(Hit::History(false))
            .draw(d, |d| button(d, UNDO, "Undo", AQUA, false));
        self.state(Hit::History(true))
            .draw(d, |d| button(d, REDO, "Redo", IRIS, false));
        d.bottom_tooltip((20. - LEFT, 724., 980. + LEFT, 40.), &self.tooltip(), MUTED);
        if let Some(menu) = &self.menu {
            d.hover = pointer;
            menu.draw(d, &p.knobs);
        }
        if let Some(editor) = &self.response {
            d.hover = pointer;
            editor.draw(self, d);
        }
    }
}

impl Surface {
    fn body(&self, d: &mut Draw, f: &Frame) {
        for i in 0..2 {
            d.panel_fill(editor_row(i), PANEL);
        }
        d.panel_fill((16., 64., 858., 347.), PANEL);
        let k = &f.values;
        let c = color(BODY);
        quiet(d, BODY_BACK, "‹  Paths", c, false);
        self.title(d, 143., 96., "Body", 15., c);
        let place = self.controls.view_design().body_place;
        choices::select(d, BODY_PLACE, place.label(), c, place != crate::studio::BodyPlace::PostFilters);
        let n = 4 + crate::studio::pick(
            if self.controls.design.read().eco {
                k[236].min(0.28)
            } else {
                k[236]
            },
            29,
        );
        d.text_right(856., 96., &format!("{n} modes"), 13., c);
        self.knob_state(236).draw(d, |d| {
            plots::grid(d, MOTION_GRAPH, 16);
            let (x, y, w, h) = MOTION_GRAPH;
            for i in 0..n {
                let x = x + w * (i as f32 + 0.5) / n as f32;
                let level = (h - 12.) / (1. + k[229] * i as f32 * 0.65);
                d.line(x, y + h, x, y + h - level, tint(c, 0.55), 4.);
                d.circle(x, y + h - level, 3.5, c, true);
            }
        });
    }
}
