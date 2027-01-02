//! Floating controls for the live Orbit page. The editor preview uses the same layout.
use super::super::*;
use super::{planet, Camera3D, GalaxyRenderInput, GalaxyState, Projected};
use crate::biosphere::Biosphere;
use std::f32::consts::TAU;

const CX: f32 = ORBIT_CX;
const TRANSPORT_Y: f32 = 608.;

#[derive(Default)]
pub(in crate::ui) struct Targets {
    bodies: Vec<(usize, f32, f32, f32)>,
    controls: Vec<(Rect, Hit)>,
}
impl Targets {
    pub(super) fn body(&mut self, i: usize, p: Projected, radius: f32) {
        self.bodies.push((i, p.sx, p.sy, radius.max(17.)));
    }
    pub(in crate::ui) fn hit(&self, x: f32, y: f32, labels: bool) -> Option<Hit> {
        if let Some(&(slot, ..)) = self
            .bodies
            .iter()
            .rev()
            .find(|&&(_, px, py, r)| (px - x).hypot(py - y) <= r)
        {
            return Some(Hit::Solo(slot));
        }
        if labels {
            return self
                .controls
                .iter()
                .find(|(r, _)| point_in_rect(x, y, *r))
                .map(|(_, hit)| *hit);
        }
        None
    }
}

pub(in crate::ui) struct Hud {
    pub panels: OrbitPanels,
    pub cue: usize,
    pub adjusting: Option<usize>,
}

pub(super) fn ink(d: &Draw, color: Ink) -> Ink {
    if d.light {
        super::darken(color, 0.53)
    } else {
        super::brighten(color, 0.18)
    }
}

fn caption(d: &mut Draw, x: f32, y: f32, label: &str, size: f32, color: Ink) {
    d.with_label_font(|d| d.text_middle(x, y, label, size, color));
}

fn notch(d: &mut Draw, x: f32, y: f32, color: Ink) {
    d.poly(
        &[(x - 3.6, y - 1.5), (x, y + 1.8), (x + 3.6, y - 1.5)],
        color,
        1.5,
    );
}

// Feather the contrast locally so bright nebulae can pass behind text.
pub(super) fn shade(d: &mut Draw, x: f32, y: f32, w: f32, h: f32) {
    let c = if d.light {
        rgb(252, 253, 255)
    } else {
        rgb(4, 9, 20)
    };
    super::gas_plume(d, x, y, w, h, 0., tint(c, 0.54), tint(c, 0.26));
}

fn gauge(d: &mut Draw, x: f32, y: f32, r: f32, v: f32, color: Ink) {
    let point = |t: f32| {
        let (s, c) = ((0.375 + 0.75 * t) * TAU).sin_cos();
        (x + r * c, y + r * s)
    };
    let track: [_; 49] = std::array::from_fn(|j| point(j as f32 / 48.));
    let filled: [_; 49] = std::array::from_fn(|j| point(j as f32 / 48. * v));
    d.poly(&track, tint(color, 0.44), 1.6);
    d.poly(&filled, color, 2.5);
    let (px, py) = point(v);
    d.soft_circle(px, py, 6., tint(color, 0.55));
    d.circle(px, py, 2.3, color, true);
}

// Only the vertical displacement and opacity persist. Horizontal placement is
// relative to the star, independent of camera yaw, depth order and hover.
#[derive(Clone, Copy, Default)]
pub(super) struct Caption {
    dy: f32,
    opacity: f32,
    last: Option<f32>,
}

impl Caption {
    fn update(&mut self, time: f32, target: Option<f32>, visibility: f32) {
        let dt = self.last.replace(time).map_or(1., |t| (time - t).max(0.));
        let ease = 1. - (-dt / 0.055).exp();
        if let Some(dy) = target {
            self.dy += (dy - self.dy) * if self.opacity < 0.01 { 1. } else { ease };
        }
        let goal = if target.is_some() { visibility } else { 0. };
        self.opacity += (goal - self.opacity) * ease;
    }
}

// Find the closest clear baseline. Keep the previous direction on near-ties
// so two labels passing each other don't repeatedly exchange places.
fn fit_caption(x: f32, y: f32, w: f32, previous: f32, taken: &[Rect]) -> Option<f32> {
    let mut above = y;
    let mut below = y;
    for _ in 0..=taken.len() {
        let old = (above, below);
        for &(l, t, width, height) in taken {
            if x >= l + width + 6. || x + w + 6. <= l {
                continue;
            }
            let (min, max) = (t - 14., t + height + 14.);
            if above > min && above < max {
                above = min;
            }
            if below > min && below < max {
                below = max;
            }
        }
        if old == (above, below) {
            break;
        }
    }
    [above - y, below - y].into_iter()
        .filter(|dy| dy.abs() <= 38.)
        .min_by(|a, b| {
            let cost = |dy: f32| dy.abs() + if dy * previous < 0. { 10. } else { 0. };
            cost(*a).total_cmp(&cost(*b))
        })
}

// Fade at the projected rim, including oblique and zoomed camera views.
fn rim_visibility(cam: &Camera3D, bounds: Rect, x: f32, y: f32) -> f32 {
    cam.unproject_ecliptic(bounds, x, y).map_or(1., |uv| {
        let radius = (uv[0] - 0.5).hypot(uv[1] - 0.5) * 2.;
        super::smoothstep(super::ORBIT_RADIUS - 0.07, super::ORBIT_RADIUS + 0.14, radius)
    })
}

pub(super) fn labels(
    d: &mut Draw,
    bounds: Rect,
    cam: &Camera3D,
    state: &mut GalaxyState,
    projected: &[(usize, Projected)],
    input: &GalaxyRenderInput<'_>,
) {
    let neighbors = &state.neighbors;
    let targets = &mut state.targets;
    let panels = input.hud.panels;
    let halo = false;
    #[cfg(all(test, target_os = "macos"))]
    let halo = input.study.map_or(halo, |v| v == super::study::View::Halo);
    // Keep the comparison viewer's experimental arcs out of the live editor.
    #[cfg(not(all(test, target_os = "macos")))]
    let study_arc = false;
    #[cfg(all(test, target_os = "macos"))]
    let study_arc = input.study.is_some() && !halo;
    #[cfg(all(test, target_os = "macos"))]
    let radius = 11.;
    let labels_per_side = 2;
    #[cfg(all(test, target_os = "macos"))]
    let (radius, labels_per_side) = if input.study.is_some() {
        (
            super::study::setting("TABLEAU_ORBIT_RADIUS", 11, 8, 14) as f32,
            super::study::setting("TABLEAU_ORBIT_STARS", 2, 0, 6),
        )
    } else {
        (radius, labels_per_side)
    };
    let mut occupied = Vec::with_capacity(28);
    if let Some(axes) = input.axes_rects {
        occupied.extend(axes);
    }
    if panels.presets {
        occupied.push(ORBIT_PRESET_DRAWER);
    }
    let slots: &[_] = if input.browsing {
        if neighbors.is_empty() && !panels.presets && !panels.clear {
            d.text_centered(bounds.0 + bounds.2 * 0.5, 360., "No presets in this galaxy", 15., TEXT);
        }
        &[]
    } else {
        if panels.motion {
            occupied.push(ORBIT_MOTION);
        }
        if !panels.clear {
            occupied.push(ORBIT_VIEW_HUD);
            occupied.push(ORBIT_TRANSPORT);
            occupied.push(ORBIT_LIVE_BUTTON);
            occupied.push(ORBIT_CLEAR_SKY_BTN);
        }
        &input.bank.slots
    };
    for (i, scene) in slots.iter().enumerate() {
        if scene.is_none() {
            continue;
        }
        let amount = input.amounts[i];
        let height = super::planet_elevation(i, !input.pad.disabled[i], amount, input.time);
        if let Some(p) = cam.project_orbit(bounds, input.pad.nodes[i], height) {
            let r = planet::radius((p.scale / 210.).clamp(0.55, 1.55), amount);
            targets.body(i, p, r + 4.);
            occupied.push((p.sx - r - 7., p.sy - r - 7., 2. * r + 14., 2. * r + 14.));
        }
    }
    if panels.clear {
        return;
    }
    let old = d.font;
    d.font = input.bold_font.or(old);
    for (i, slot) in slots.iter().enumerate() {
        let Some(scene) = slot else { continue };
        let amount = input.amounts[i];
        let height = super::planet_elevation(i, !input.pad.disabled[i], amount, input.time);
        let Some(p) = cam.project_orbit(bounds, input.pad.nodes[i], height) else {
            continue;
        };
        let (x, y) = (p.sx, p.sy);
        let focus = input.hud.adjusting == Some(i);
        let cued = input.hud.cue == FIRST + i;
        let size = if focus || cued { 18. } else { 16. };
        let name = d.fit_text(&scene.name, 158., size).into_owned();
        let w = d.text_width(&name, size);
        let color = ink(
            d,
            if input.pad.disabled[i] {
                MUTED
            } else {
                SCENE[i]
            },
        );
        let gap = if study_arc { 32. } else { 0. };
        let width = w + gap;
        let side = if x < CX - 1. { -1. } else { 1. };
        let outward = if side > 0. { x + 72. } else { x - 72. - width };
        let inward = if side > 0. { x - 72. - width } else { x + 72. };
        let dy = if y < 392. { -38. } else { 33. };
        let above = x - width * 0.5;
        let mut choices = [
            (outward, y + dy),
            (outward, y - dy),
            (above, y - 61.),
            (above, y + 61.),
            (inward, y + dy),
            (inward, y - dy),
        ];
        if i == 0 {
            choices.swap(0, 2);
        }
        let left_limit = if panels.presets {
            ORBIT_PRESET_DRAWER.0 + ORBIT_PRESET_DRAWER.2 + 14.
        } else {
            bounds.0 + 15.
        };
        let right_limit = if panels.motion {
            ORBIT_MOTION.0 - 16.
        } else {
            bounds.0 + bounds.2 - 15.
        };
        let mut place = None;
        // Try the natural side first. In tight clusters search up and down
        // before dropping a label on top of another scene's controls.
        'search: for shift in [
            0., -46., 46., -92., 92., -138., 138., -184., 184., -230., 230.,
        ] {
            for (candidate, cy) in choices {
                let left = candidate.clamp(left_limit, right_limit - width);
                let ly = cy + shift;
                let zone = (
                    left - 7.,
                    ly - 18.,
                    width + 16.,
                    if focus { 61. } else { 36. },
                );
                if ly < 132.
                    || zone.1 + zone.3 > 569.
                    || occupied.iter().any(|&(a, b, w, h)| {
                        zone.0 < a + w
                            && zone.0 + zone.2 > a
                            && zone.1 < b + h
                            && zone.1 + zone.3 > b
                    })
                {
                    continue;
                }
                place = Some((left, ly, zone));
                break 'search;
            }
        }
        let Some((left, label_y, zone)) = place else {
            continue;
        };
        occupied.push(zone);
        let right = left + width;
        let name_x = if side > 0. { left + gap } else { left };
        targets.controls.push((
            (name_x - 4., label_y - 17., w + 9., 34.),
            Hit::Cue(FIRST + i),
        ));
        shade(d, left + width * 0.5, label_y, w * 0.7 + 41., 34.);
        d.with_raw_colors(|d| {
            let tx = x.clamp(left - 10., right + 10.);
            let ty = if x > left && x < right {
                label_y + (y - label_y).signum() * 19.
            } else {
                label_y
            };
            let length = (tx - x).hypot(ty - y).max(1.);
            let start = if halo { 30. } else { 20. };
            if length > start {
                d.line(
                    x + (tx - x) * start / length,
                    y + (ty - y) * start / length,
                    tx,
                    ty,
                    tint(color, 0.70),
                    1.1,
                );
            }
            #[cfg(all(test, target_os = "macos"))]
            if halo {
                gauge(d, x, y, 25., amount, color);
            } else if study_arc {
                let knob = if side > 0. { left + 11. } else { right - 11. };
                gauge(d, knob, label_y, if focus { 14. } else { radius }, amount, color);
                d.circle(knob, label_y, 2., tint(color, 0.92), true);
            }
            d.text_middle(name_x, label_y, &name, size, color);
            if cued {
                d.line(name_x, label_y + 14., name_x + w, label_y + 14., color, 2.);
            }
            if focus {
                d.font = old;
                d.text_middle(name_x, label_y + 22., &format!("{:.0}%", amount * 100.), 14., color);
                d.font = input.bold_font.or(old);
            }
        });
    }
    d.font = old;
    let cap_per_side: Option<usize> = {
        #[cfg(all(test, target_os = "macos"))]
        {
            input.study.map(|_| labels_per_side as usize)
        }
        #[cfg(not(all(test, target_os = "macos")))]
        {
            let _ = labels_per_side;
            None
        }
    };
    // Reserve cores and earlier captions in stable preset order. The orbit and
    // its controls attenuate names instead of pushing them across the sky.
    let mut taken = Vec::with_capacity(projected.len() * 2);
    taken.extend(projected.iter().map(|(_, p)| (p.sx - 5., p.sy - 5., 10., 10.)));
    let mut stars = projected.to_vec();
    stars.sort_unstable_by_key(|&(i, _)| i);
    let mut shown = [0usize, 0usize];
    let left_edge = if panels.presets {
        ORBIT_PRESET_DRAWER.0 + ORBIT_PRESET_DRAWER.2 + 10.
    } else {
        bounds.0 + 10.
    };
    let right_edge = if panels.motion && !input.browsing {
        ORBIT_MOTION.0 - 10.
    } else {
        bounds.0 + bounds.2 - 10.
    };
    let bottom = if input.browsing { 636. } else { 562. };
    let font_size = if input.browsing { 14. } else { 12. };
    let alpha = d.alpha_mul;
    for (i, p) in stars {
        let star = &neighbors[i];
        let hover = input.neighbor_strength(i);
        let side = usize::from(star.world_pos[0] >= 0.);
        if hover < 1. && cap_per_side.is_some_and(|cap| shown[side] >= cap) {
            continue;
        }
        let name = d.with_label_font(|d| d.fit_text(&star.name, 170., font_size));
        let w = d.with_label_font(|d| d.text_width(&name, font_size));
        let x = if side == 1 { p.sx + 15. } else { p.sx - w - 15. };
        let motion = &mut state.captions[i];
        let dy = fit_caption(x, p.sy, w, motion.dy, &taken);
        let y = p.sy + dy.unwrap_or(motion.dy);
        let edge = (x - left_edge).min(right_edge - x - w)
            .min(y.min(p.sy) - 124.).min(bottom - y.max(p.sy));
        let mut visibility = super::smoothstep(0., 24., edge);
        if !input.browsing {
            for (sx, sy) in [(p.sx, p.sy), (x, y), (x + w * 0.5, y), (x + w, y)] {
                visibility = visibility.min(rim_visibility(cam, bounds, sx, sy));
            }
        }
        for &(l, t, width, height) in &occupied {
            let gap = (x - l - width).max(l - x - w)
                .max(y - 8. - t - height).max(t - y - 8.);
            visibility = visibility.min(super::smoothstep(0., 14., gap));
        }
        motion.update(input.time, dy, visibility);
        let y = p.sy + motion.dy;
        if motion.opacity < 0.01 || edge <= -4. {
            continue;
        }
        taken.push((x, y - 8., w, 16.));
        if input.browsing && motion.opacity >= 0.5 {
            targets.controls.push(((x - 3., y - 11., w + 6., 22.), Hit::GalaxyPreset(i)));
        }
        d.alpha_mul = alpha * motion.opacity;
        shade(d, x + w / 2., y, w * 0.75 + 12., 20.);
        let hot = if d.light {
            super::darken(star.color, 0.30)
        } else {
            super::brighten(star.color, 0.35)
        };
        let base = if input.browsing { TEXT } else { tint(TEXT, 0.76) };
        caption(d, x, y, &name, font_size, super::mix_ink(base, hot, hover));
        shown[side] += 1;
    }
    d.alpha_mul = alpha;
}

fn lock(d: &mut Draw, x: f32, y: f32, on: bool) {
    let c = if on { AQUA } else { tint(TEXT, 0.56) };
    d.outline_rounded(x - 4.5, y - 0.8, 9., 7., 1.6, c, 1.25);
    let lift = if on { 0. } else { 1.9 };
    let shackle: [_; 13] = std::array::from_fn(|i| {
        let (s, co) = (TAU * (0.5 + i as f32 / 24.)).sin_cos();
        (x + co * 3., y - 1. - lift + 4. * s)
    });
    d.poly(&shackle, c, 1.2);
    d.line(x - 3., y - 1. - lift, x - 3., y - 1., c, 1.2);
    if on {
        d.circle(x, y + 2.5, 1.3, c, true);
    }
}

pub(in crate::ui) fn controls(ui: &Surface, d: &mut Draw, p: &Patch, f: &Frame) {
    let panels = ui.orbit_panels;
    let browsing = ui.browsing_galaxy();
    let x = WIDE_ORBIT.0 + 26.;
    let clear = panels.clear_button(browsing);
    let right = clear.0 + clear.2 * 0.5;
    let y = 92.;
    let solo = ui.controls.solo();
    if panels.presets {
        edge_wash(d, true);
    }
    if !browsing && panels.motion && solo.is_none() {
        edge_wash(d, false);
    }
    if browsing || solo.is_none() {
        draw_clear_sky_icon(d, right, y, !panels.clear, TEXT);
    }
    if !panels.clear {
        let dragging_bank_sel = matches!(
            ui.drag,
            Some(Drag::GalaxyToKey {
                dragged: true,
                source: events::GalaxyDragSource::BankSelector,
                ..
            })
        );
        if let Some(bank) = ui.galaxy.borrow().galaxy_profile(&ui.browser.bank) {
            if dragging_bank_sel {
                super::gas_plume(
                    d,
                    x,
                    y,
                    22.,
                    13.,
                    bank.tilt,
                    tint(super::darken(bank.primary_hue, 0.52), 0.30),
                    tint(super::darken(bank.secondary_hue, 0.65), 0.08),
                );
            } else {
                super::draw_procedural_galaxy_orb(
                    d,
                    x,
                    y,
                    18.,
                    bank,
                    ui.started.elapsed().as_secs_f32(),
                    d.light,
                    1.,
                    d.is_hovered(ORBIT_BANK_SELECTOR),
                    false,
                );
            }
        }
        let name =
            d.with_label_font(|d| d.fit_text(ui.browser.bank.label(), 99., 15.).into_owned());
        ui.title(d, x + 25., y + 5., &name, 15., TEXT);
        notch(d, x + 138., y, TEXT);
        let solar = !panels.atlas && !browsing;
        for (offset, label, active) in [(175., "Solar", solar), (260., "Galaxy", !solar)] {
            let at = x + offset;
            let c = if active { AQUA } else { tint(TEXT, 0.78) };
            if label == "Solar" {
                draw_solar_icon(d, at, y, c);
            } else {
                draw_galaxy_icon(d, at, y, c);
            }
            caption(d, at + 15., y, label, 14., c);
            if active {
                d.line(at + 15., y + 14., at + 35., y + 14., c, 1.7);
            }
        }
    }
    if let Some(slot) = solo.filter(|_| !browsing) {
        biospheres(ui, d, slot);
        let x = right - 89.;
        d.line(x - 4., y - 4., x + 4., y + 4., AQUA, 1.7);
        d.line(x - 4., y + 4., x + 4., y - 4., AQUA, 1.7);
        caption(
            d,
            x + 14.,
            y,
            "Exit solo",
            15.,
            if d.is_hovered(ORBIT_EXIT_SOLO) {
                AQUA
            } else {
                TEXT
            },
        );
    } else if !browsing && !panels.clear {
        let live = if ui.cue() == LIVE || d.is_hovered(ORBIT_LIVE_BUTTON) {
            AQUA
        } else {
            tint(TEXT, 0.65)
        };
        d.circle(right - 83., y, 3.4, live, true);
        caption(d, right - 73., y, "Live", 14., live);
        if !panels.atlas {
            transport(ui, d, p, f);
            if panels.motion {
                motion(ui, d, p, f);
            }
        }
    }
    if panels.presets {
        browser(ui, d);
    }
}

fn biospheres(ui: &Surface, d: &mut Draw, slot: usize) {
    let bank = ui.controls.bank.read();
    let Some(scene) = &bank.slots[slot] else {
        return;
    };
    let selected = scene.biosphere.unwrap_or_else(|| {
        crate::biosphere::automatic(crate::biosphere::for_scene(
            scene,
            slot,
            &ui.controls.design.read(),
            &ui.controls.library.read(),
        ))
    });
    let swatches = |d: &mut Draw, family: Biosphere, x: f32, y: f32, r: f32| {
        d.with_raw_colors(|d| {
            for (i, c) in planet::PALETTES[family as usize].colors.iter().enumerate() {
                d.circle(
                    x + i as f32 * (2. * r + 3.),
                    y,
                    r,
                    rgb((c >> 16) as u8, (c >> 8) as u8, *c as u8),
                    true,
                );
                d.circle(x + i as f32 * (2. * r + 3.), y, r, tint(MUTED, 0.32), false);
            }
        });
    };
    swatches(d, selected, 845., 92., 4.);
    caption(
        d,
        904.,
        92.,
        "Biosphere",
        15.,
        if ui.orbit_panels.biospheres {
            AQUA
        } else {
            TEXT
        },
    );
    notch(d, 989., 92., TEXT);
    if !ui.orbit_panels.biospheres {
        return;
    }
    for (i, family) in Biosphere::ALL.into_iter().enumerate() {
        let rect = biosphere_choice(i);
        let (x, y) = (rect.0 + rect.2 * 0.5, rect.1 + 17.);
        let on = family == selected;
        let hovered = d.is_hovered(rect);
        let color = if on {
            AQUA
        } else if hovered {
            TEXT
        } else {
            tint(TEXT, 0.8)
        };
        shade(d, x, y + 14., 105., 55.);
        let radius = if hovered { 10. } else { 9. };
        swatches(d, family, x - 2. * (2. * radius + 3.), y, radius);
        let name = planet::PALETTES[i].name;
        let w = d.with_label_font(|d| d.text_width(name, 15.));
        caption(d, x - w * 0.5, y + 28., name, 15., color);
        if on {
            d.line(x - 13., y + 43., x + 13., y + 43., color, 2.);
        }
    }
}

fn transport(ui: &Surface, d: &mut Draw, p: &Patch, f: &Frame) {
    let y = TRANSPORT_Y;
    let pad = ui.controls.design.read().pad;
    let locks = *ui.controls.orbit_locks.read();
    let phase = f.orbit;
    let rec = ui.record_path;
    let c = if rec {
        ROSE
    } else if ui.state(Hit::OrbitButton(1)).blocked() {
        MUTED
    } else {
        AQUA
    };
    shade(d, CX, y, 435., 75.);
    let latch = if ui.orbit_latch() { AQUA } else { TEXT };
    d.touch_icon(CX - 247., y, latch);
    caption(d, CX - 232., y, "Latch", 14., latch);
    lock(d, CX - 180., y, locks.mouse_latch);
    let fade = ui.controls.fade.value();
    let jump_col = jump_speed_color(fade, d.light);
    gauge(d, CX - 150., y, 11., 1. - fade, jump_col);
    caption(d, CX - 130., y - 9., "Jump Speed", 12., tint(TEXT, 0.74));
    d.text_middle(CX - 130., y + 9., &fade_label(fade), 13., jump_col);
    // The centre button has a low-contrast timing scale and a
    // brighter cycle hand. Record has its own target on the right.
    d.soft_circle(CX, y, 43., tint(c, 0.16));
    d.circle(CX, y, 23., tint(c, 0.27), false);
    let on_ring = |t: f32, r: f32| {
        let (s, co) = (t * TAU).sin_cos();
        (CX + s * r, y - co * r)
    };
    for i in 0..32 {
        let a = on_ring(i as f32 / 32., 26.);
        let b = on_ring(i as f32 / 32., if i % 8 == 0 { 31. } else { 28. });
        d.line(
            a.0,
            a.1,
            b.0,
            b.1,
            tint(c, if i % 8 == 0 { 0.82 } else { 0.35 }),
            1.,
        );
    }
    let points: [_; 81] = std::array::from_fn(|i| on_ring(phase * i as f32 / 80., 23.));
    d.poly(&points, c, 2.4);
    d.circle(points[80].0, points[80].1, 2.8, c, true);
    if pad.is_path_playing(&p.knobs) && !pad.paused && !rec {
        for dx in [-5., 1.5] {
            d.rounded_rect(CX + dx, y - 6.5, 3.5, 13., 1., c);
        }
    } else {
        d.fill_rounded_poly(
            &[(CX - 5., y - 8.), (CX + 8., y), (CX - 5., y + 8.)],
            1.2,
            c,
        );
    }
    d.circle(CX + 54., y, 9., tint(ROSE, 0.6), false);
    if rec {
        d.rounded_rect(CX + 49.5, y - 4.5, 9., 9., 1.5, ROSE);
    } else {
        d.circle(CX + 54., y, 5., ROSE, true);
    }
    for (key, x, arrow) in [(199, CX + 78., CX + 148.), (200, CX + 163., CX + 223.)] {
        ui.knob_state(key).draw(d, |d| {
            if let Some(s) = ui.source() {
                let depth = p.depth[s][key];
                let sc = SOURCE[s];
                d.text_middle(x, y - 4., &format!("{:+.0}%", 100. * depth), 13., sc);
                let sx = x;
                let sw = if key == 199 { 64. } else { 58. };
                let sy = y + 10.;
                d.line(sx, sy, sx + sw, sy, tint(sc, 0.25), 2.);
                d.line(
                    sx + sw * 0.5,
                    sy,
                    sx + sw * (0.5 + 0.5 * depth),
                    sy,
                    sc,
                    2.2,
                );
                d.circle(sx + sw * (0.5 + 0.5 * depth), sy, 2.3, sc, true);
            } else if key == 200 && ui.free_orbit() {
                let value = ui.display_value(key, p.knobs[key]);
                let n = p.knobs[key].clamp(0., 1.);
                let hov = d.is_hovered(DOCK_SPEED_SEL);
                let sc = if hov { AQUA } else { SKY };
                caption(d, x, y - 5., &value, 13., if hov { AQUA } else { TEXT });
                // Tiny draggable micro-slider styled like Expression controls.
                let sx = x;
                let sw = 58.;
                let sy = y + 10.;
                d.line(sx, sy, sx + sw, sy, tint(TEXT, 0.26), 2.);
                d.line(sx, sy, sx + sw * n, sy, sc, 2.2);
                d.soft_circle(sx + sw * n, sy, 5., tint(sc, 0.45));
                d.circle(sx + sw * n, sy, 2.4, sc, true);
            } else {
                let value = ui.display_value(key, p.knobs[key]);
                caption(d, x, y, &value, if key == 199 { 14. } else { 13. }, TEXT);
                if key == 199 || !ui.free_orbit() {
                    notch(d, arrow, y, TEXT);
                }
            }
        });
    }
    lock(d, CX + 247., y, locks.orbit_playback);
    let more = if ui.orbit_panels.motion { AQUA } else { TEXT };
    for i in [-1., 0., 1.] {
        d.circle(CX + 278. + i * 6., y, 1.6, more, true);
    }
}

fn browser(ui: &Surface, d: &mut Draw) {
    let b = &ui.browser;
    let x = ORBIT_PRESET_DRAWER.0 + 10.;
    // Standard left-side collapse chevron button in the drawer header.
    let col_r = ORBIT_PRESET_COLLAPSE;
    let col_hov = d.is_hovered(col_r);
    if col_hov {
        d.rounded_rect(col_r.0, col_r.1 + 3., col_r.2, col_r.3 - 6., 6., tint(AQUA, 0.16));
    }
    let ccx = col_r.0 + col_r.2 * 0.5;
    let ccy = col_r.1 + col_r.3 * 0.5;
    let col_ink = if col_hov { AQUA } else { tint(TEXT, 0.78) };
    d.poly(
        &[(ccx + 3., ccy - 5.), (ccx - 2.5, ccy), (ccx + 3., ccy + 5.)],
        col_ink,
        1.7,
    );
    let sx = ORBIT_SEARCH_BOX.0;
    d.circle(sx + 6., 139., 5.3, TEXT, false);
    d.line(sx + 10., 143., sx + 15., 148., TEXT, 1.4);
    let query = if b.searching {
        format!("{}│", b.query)
    } else if b.query.is_empty() {
        "Search presets".to_owned()
    } else {
        b.query.clone()
    };
    d.with_label_font(|d| {
        let text = d.fit_text(&query, 112., 14.);
        d.text_middle(
            sx + 22.,
            140.,
            &text,
            14.,
            if b.searching { AQUA } else { TEXT },
        );
    });
    if !b.query.is_empty() {
        quiet(d, ORBIT_SEARCH_CLEAR, "×", TEXT, false);
    }
    caption(
        d,
        x + 190.,
        140.,
        if b.sort_by_brightness {
            "Dark ↑"
        } else {
            "A–Z"
        },
        13.,
        TEXT,
    );
    notch(d, x + 248., 140., TEXT);
    d.line(x, 158., x + 252., 158., tint(TEXT, 0.25), 1.);
    let all = b.load_parts == LOAD_ALL;
    let parts = if all {
        "Full patch".to_string()
    } else {
        format!("{}/{} parts", b.load_parts.count_ones(), LOAD_PARTS.len())
    };
    caption(d, x, 177., &parts, 13., if all { SKY } else { GOLD });
    notch(d, x + 85., 177., SKY);
    draw_star_icon(d, x + 149., 177., 7., b.fav_only, GOLD);
    caption(
        d,
        x + 162.,
        177.,
        "Favourites",
        13.,
        if b.fav_only { GOLD } else { TEXT },
    );
    let setup = ui.controls.setup.read();
    let lp = ui.orbit_panels.load_parts;
    if lp {
        for (i, &part) in LOAD_PARTS.iter().enumerate() {
            let on = (b.load_parts & (1 << i)) != 0;
            chip_pill(d, orbit_load_part_chip(i), part, AQUA, on);
        }
        chip_pill(d, ORBIT_LOAD_ALL, "All", AQUA, b.load_parts == LOAD_ALL);
        chip_pill(
            d,
            ORBIT_KEEP_TAILS,
            "Keep patch tails",
            AQUA,
            *ui.controls.keep_patch_tails.read(),
        );
        let mode_override = *ui.controls.mode_override.read();
        let voicing_labels = ["Saved", "Poly", "Mono", "Legato"];
        caption(
            d,
            x,
            ORBIT_VOICING[0].0.1 + ORBIT_VOICING[0].0.3 * 0.5,
            "Voicing",
            11.5,
            tint(TEXT, 0.76),
        );
        for (i, &(r, mode)) in ORBIT_VOICING.iter().enumerate() {
            chip_pill(d, r, voicing_labels[i], SKY, mode_override == mode);
        }
    }

    let rows = orbit_preset_rows(lp);
    scroll::List::OrbitPresets(lp).draw(d, b.first, b.entries.len(), rows);
    for i in 0..rows {
        let n = b.first + i;
        let Some(entry) = b.entries.get(n) else {
            continue;
        };
        let r = orbit_preset_row(i, lp);
        let active = b.selected.as_deref().unwrap_or(&setup.name) == entry.key;
        let hover = d.is_hovered(r);
        if active || hover {
            d.rounded_rect(
                r.0,
                r.1,
                r.2,
                r.3,
                6.,
                tint(AQUA, if active { 0.16 } else { 0.08 }),
            );
        }

        let fav_r = orbit_preset_fav(i, lp);
        let actions = damage_marker(d, r, fav_r, b, entry);
        let name_max = (actions - (r.0 + 10.) - 4.).max(40.);
        d.with_label_font(|d| {
            let fitted = d.fit_text(&entry.name, name_max, 13.);
            d.text_middle(
                r.0 + 10.,
                r.1 + r.3 * 0.5,
                &fitted,
                13.,
                if active { TEXT } else { tint(TEXT, 0.92) },
            );
        });
        let fav_hover = d.is_hovered(fav_r);
        if fav_hover {
            d.rounded_rect(fav_r.0, fav_r.1, fav_r.2, fav_r.3, 5., tint(GOLD, 0.14));
        }
        let star_ink = if entry.fav || fav_hover {
            GOLD
        } else {
            tint(TEXT, 0.42)
        };
        draw_star_icon(
            d,
            fav_r.0 + fav_r.2 * 0.5,
            fav_r.1 + fav_r.3 * 0.5,
            5.6,
            entry.fav,
            star_ink,
        );
    }
    if b.entries.is_empty() {
        d.text_centered(
            ORBIT_PRESET_DRAWER.0 + ORBIT_PRESET_DRAWER.2 * 0.5,
            380.,
            if b.bank == library::PresetBank::Recents {
                "No recent presets yet"
            } else {
                "No matching presets"
            },
            12.,
            MUTED,
        );
    }
    if let Some(name) = &b.naming {
        let edit = format!("{name}│");
        let text = d.fit_text(&edit, ORBIT_NAME_BOX.2 - 5., 13.);
        d.text_middle(x, 607., &text, 13., TEXT);
    } else {
        caption(
            d,
            x,
            607.,
            &format!("{} patches", b.entries.len()),
            12.,
            tint(TEXT, 0.74),
        );
        caption(d, x + 126., 607., "Save", 13., AQUA);
    }
    caption(
        d,
        x + 186.,
        607.,
        if b.naming.is_some() {
            "Confirm"
        } else {
            "Save as"
        },
        13.,
        TEXT,
    );
    if let Some(msg) = b.status {
        caption(d, x, 633., msg, 11., AQUA);
    }
}

fn motion(ui: &Surface, d: &mut Draw, p: &Patch, f: &Frame) {
    let x = 858.;
    let pad = ui.controls.design.read().pad;
    ui.title(d, x, 200., "Orbit path", 16., TEXT);
    caption(d, x + 169., 195., "Reset orbit", 13., ROSE);
    for (i, (key, label)) in [(209, "Jitter"), (201, "Note offset")]
        .into_iter()
        .enumerate()
    {
        let y = 235. + i as f32 * 54.;
        ui.knob_state(key).draw(d, |d| {
            let (start, n, text, c) = if let Some(s) = ui.source() {
                let n = p.depth[s][key];
                (0.5, 0.5 + 0.5 * n, format!("{:+.0}%", 100. * n), SOURCE[s])
            } else {
                let n = p.knobs[key];
                (0., n, format!("{:.0}%", 100. * n), AQUA)
            };
            caption(d, x, y, label, 14., TEXT);
            d.text_right(x + 248., y + 5., &text, 13., c);
            d.line(x, y + 18., x + 248., y + 18., tint(TEXT, 0.24), 2.);
            d.line(x + 248. * start, y + 18., x + 248. * n, y + 18., c, 2.);
            d.circle(x + 248. * n, y + 18., 3.4, c, true);
        });
    }
    for (i, (label, on)) in [("Per voice", pad.per_voice), ("Close loop", pad.closed)]
        .into_iter()
        .enumerate()
    {
        let tx = x + 138. * i as f32;
        let c = if on { AQUA } else { MUTED };
        d.rounded_rect(tx, 332., 23., 13., 6.5, tint(c, 0.3));
        d.circle(tx + if on { 16.5 } else { 6.5 }, 338.5, 4.5, c, true);
        caption(d, tx + 32., 339., label, 13., TEXT);
    }
    ui.title(d, x, 401., "Motion sources", 15., TEXT);
    let labels = ["Speed", "Accel", "Dir X", "Dir Y", "Curve", "Prox"];
    for (i, id) in ORBIT_MOTION_SOURCES.iter().copied().enumerate() {
        let y = 433. + (i / 2) as f32 * 42.;
        let tx = x + (i % 2) as f32 * 138.;
        let is_mod = ui.source() == Some(id);
        let c = if is_mod { AQUA } else { SOURCE[id] };
        if is_mod {
            let pulse = 0.5 + 0.5 * (ui.started.elapsed().as_secs_f32() * 3.8).sin();
            let chip = orbit_motion_chip(i, true);
            d.rounded_rect(chip.0, chip.1, chip.2, chip.3, 6., tint(SOURCE[id], 0.14 + 0.14 * pulse));
            d.outline_rounded(
                chip.0 + 0.5,
                chip.1 + 0.5,
                chip.2 - 1.,
                chip.3 - 1.,
                5.5,
                tint(SOURCE[id], 0.48 + 0.46 * pulse),
                1.3 + 0.6 * pulse,
            );
        }
        let v = if f.voices == 0 {
            f.shared[id]
        } else {
            f.sources[id]
        };
        // The source handle and the live readout share a single baseline.
        for dx in [0., 4.] {
            for dy in [-4., 0., 4.] {
                d.circle(tx + dx, y + dy, 1.1, c, true);
            }
        }
        caption(d, tx + 14., y, labels[i], 13., c);
        d.line(tx + 67., y, tx + 108., y, tint(c, 0.24), 2.);
        let level = if matches!(id, ORBIT_DIR_X | ORBIT_DIR_Y) {
            v * 0.5 + 0.5
        } else {
            v
        };
        d.circle(tx + 67. + 41. * level.clamp(0., 1.), y, 2.4, c, true);
    }
    d.poly(
        &[
            (x + 248., 552.),
            (x + 248., 561.),
            (CX + 296., 561.),
            (CX + 278., 587.),
        ],
        tint(AQUA, 0.45),
        1.,
    );
}

// A soft edge wash supports a temporary list without enclosing the controls.
fn edge_wash(d: &mut Draw, left: bool) {
    let x = if left { -LEFT } else { SIZE.0 - LEFT };
    let c = if d.light {
        rgb(245, 248, 253)
    } else {
        rgb(7, 11, 23)
    };
    for y in [255., 465.] {
        super::gas_plume(d, x, y, 412., 265., 0., tint(c, 0.95), tint(c, 0.69));
    }
}

#[cfg(all(test, target_os = "macos"))]
impl Targets {
    pub(super) fn rect(&self, hit: Hit) -> Option<Rect> {
        if let Hit::Solo(i) = hit {
            return self
                .bodies
                .iter()
                .find(|p| p.0 == i)
                .map(|&(_, x, y, _)| (x, y, 0., 0.));
        }
        self.controls
            .iter()
            .find(|(_, h)| *h == hit)
            .map(|&(r, _)| r)
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caption_uses_nearest_vertical_gap_and_keeps_direction_on_ties() {
        let occupied = [(120., 192., 60., 16.)];
        assert_eq!(fit_caption(20., 200., 50., 0., &occupied), Some(0.));
        assert_eq!(fit_caption(100., 195., 50., 0., &occupied), Some(-17.));
        assert_eq!(fit_caption(100., 205., 50., 0., &occupied), Some(17.));
        assert_eq!(fit_caption(100., 200., 50., 17., &occupied), Some(22.));
        assert_eq!(fit_caption(100., 200., 50., -17., &occupied), Some(-22.));
        let crowded = [(120., 170., 60., 60.)];
        assert_eq!(fit_caption(100., 200., 50., 0., &crowded), None);
    }

    #[test]
    fn caption_fades_at_the_projected_rim_and_when_space_runs_out() {
        for pitch in [0.3, 0.6, 1.1] {
            let cam = Camera3D { pitch, yaw: 0.45, ..Camera3D::default() };
            let visible = |r| {
                let p = cam.project_world(WIDE_ORBIT, [r, 0., 0.]).unwrap();
                rim_visibility(&cam, WIDE_ORBIT, p.sx, p.sy)
            };
            assert_eq!(visible(1.), 0.);
            assert!((0.01..0.99).contains(&visible(super::super::ORBIT_RADIUS)));
            assert_eq!(visible(1.8), 1.);
        }
        let mut motion = Caption::default();
        motion.update(0., Some(0.), 1.);
        motion.update(0.016, None, 1.);
        assert!((0.01..0.99).contains(&motion.opacity));
        motion.update(0.5, None, 1.);
        assert!(motion.opacity < 0.01);
        motion.update(0.516, Some(12.), 1.);
        assert!((0.01..0.99).contains(&motion.opacity));
    }
}
