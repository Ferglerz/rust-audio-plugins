//! Frame an isolated scene without mutating the performance pad or the user's camera.
use super::*;
#[cfg(all(test, target_os = "macos"))]
use crate::ui::layout::{LEFT, WIDE_ORBIT};
#[cfg(all(test, target_os = "macos"))]
use study::{View, END, SKY_TIME};

#[derive(Default)]
pub(super) struct Flight {
    slot: Option<usize>,
    amount: f32,
    last: Option<Instant>,
}

impl Flight {
    pub(super) fn frame(&mut self, requested: Option<usize>, now: Instant) -> Option<(usize, f32)> {
        let dt = self.last.replace(now).map_or(0., |t| {
            now.saturating_duration_since(t).as_secs_f32().min(0.08)
        });
        if self.slot.is_none() {
            self.slot = requested;
        }
        if self.slot != requested {
            let rate = if requested.is_some() { 4. } else { 1.9 };
            self.amount = (self.amount - rate * dt).max(0.);
            if self.amount == 0. {
                self.slot = requested;
            }
        } else if requested.is_some() {
            self.amount = (self.amount + dt * 1.9).min(1.);
        }
        self.slot.map(|slot| (slot, self.amount))
    }
}

// A custom arrangement may put two bodies at one point or behind the camera.
// During solo ease toward a regular ring with the chosen azimuth in front.
// The actual node positions stay available for the exact reverse trip.
pub(super) fn frame(pad: &mut Pad, base: Camera3D, slot: usize, t: f32, _time: f32) -> Camera3D {
    let [u, v] = pad.nodes[slot];
    let heading = (u - 0.5).atan2(v - 0.5);
    let push = smoothstep(0.18, 1., t);
    let angle = TAU / SLOTS.len() as f32;
    for (i, node) in pad.nodes.iter_mut().enumerate() {
        let (s, c) = (heading - (i as f32 - slot as f32) * angle).sin_cos();
        for (coord, target) in node.iter_mut().zip([0.5 + 0.42 * s, 0.5 + 0.42 * c]) {
            *coord += (target - *coord) * push;
        }
    }
    let yaw = base.yaw + wrap_angle(heading - base.yaw) * smoothstep(0., 0.96, t);
    let pitch = base.pitch + (MIN_PITCH - base.pitch) * smoothstep(0., 1., t);
    let (sp, cp) = pitch.sin_cos();
    let (sy, cy) = yaw.sin_cos();
    let distance = CAM_DIST - 0.88;
    let down = 0.036;
    let forward = 0.84 - distance * cp - down * sp;
    // Anchor the camera to the planet's resting height so its subtle vertical bob
    // remains visible instead of being cancelled by camera tracking.
    let y = planet_elevation(slot, true, 0., 0.);
    let dest = [sy * forward, y - distance * sp + down * cp, cy * forward];
    Camera3D {
        yaw,
        pitch,
        zoom: base.zoom + (DEFAULT_ZOOM + 0.08 - base.zoom) * push,
        pan: std::array::from_fn(|i| base.pan[i] + (dest[i] - base.pan[i]) * push),
    }
}

fn projected_scale(p: Projected, active: bool, focus: f32) -> f32 {
    let scale = p.scale / 210.;
    let normal = scale.clamp(0.55, 1.55);
    if active {
        // Ease out of the normal map's icon-size limit as we approach.
        normal + (scale * 1.21 - normal) * focus
    } else {
        normal * (1. - 0.09 * focus)
    }
}

#[cfg(all(test, target_os = "macos"))]
fn fraction(step: u8) -> f32 {
    step as f32 / END as f32
}

#[cfg(all(test, target_os = "macos"))]
pub(super) fn targets(pad: &Pad, view: View, weights: [f32; SLOTS.len()]) -> serde_json::Value {
    let mut pose = *pad;
    let cam = if let View::Solo(slot, step) = view {
        frame(
            &mut pose,
            Camera3D::default(),
            slot,
            fraction(step),
            SKY_TIME,
        )
    } else {
        Camera3D::default()
    };
    let points: [_; SLOTS.len()] = std::array::from_fn(|i| {
        let p = cam
            .project_orbit(
                WIDE_ORBIT,
                pose.nodes[i],
                planet_elevation(i, true, weights[i], SKY_TIME),
            )
            .unwrap();
        let radius = match view {
            View::Solo(slot, _) if i == slot => 72,
            View::Solo(..) => 30,
            View::Halo => 18,
            _ => 23,
        };
        let scale = match view {
            View::Solo(slot, step) => projected_scale(p, i == slot, smoothstep(0., 0.9, fraction(step))),
            _ => (p.scale / 210.).clamp(0.55, 1.55),
        };
        [
            p.sx + LEFT,
            p.sy,
            radius as f32,
            planet::radius(scale, weights[i]),
        ]
    });
    serde_json::json!(points)
}

pub(super) fn draw(
    d: &mut Draw,
    base: Camera3D,
    input: &GalaxyRenderInput<'_>,
    slot: usize,
    t: f32,
    state: &mut GalaxyState,
) {
    let mut pose = input.pad;
    let cam = &frame(&mut pose, base, slot, t, input.time);
    let bounds = input.bounds;
    let pad = &pose;
    let light = d.light;
    let alpha = d.alpha_mul;
    let focus = smoothstep(0., 0.9, t);
    let energy = input.frame.peak[0].max(input.frame.peak[1]).clamp(0., 1.);
    // Keep the plane as a depth cue and fade out the inactive motion path.
    d.alpha_mul = alpha * (1. - focus * 0.53);
    draw_spacetime_grid(
        d,
        bounds,
        cam,
        pad,
        input.bank,
        &input.gravity,
        &input.amounts,
        light,
    );
    d.alpha_mul = alpha * (1. - smoothstep(0., 0.54, t));
    if d.alpha_mul > 0. {
        draw_3d_audio_ring(d, bounds, cam, input.scope_wave, input.scope_opacity, light);
        draw_3d_orbit_path(
            d,
            bounds,
            cam,
            pad,
            input.bank,
            &input.gravity,
            &input.amounts,
            light,
        );
    }
    let mut planets: Vec<_> = pad
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(i, &uv)| {
            let enabled = i == slot || !pad.disabled[i];
            let point =
                cam.project_orbit(bounds, uv, planet_elevation(i, enabled, 0., input.time))?;
            Some((i, point))
        })
        .collect();
    planets.sort_by(|a, b| b.1.cz.total_cmp(&a.1.cz));
    for &(i, p) in &planets {
        let active = i == slot;
        let hovered_other = !active && input.hovered_planet == Some(i) && input.bank.slots[i].is_some();
        let scale = projected_scale(p, active, focus);
        d.alpha_mul = if active || hovered_other {
            alpha
        } else {
            alpha * (1. - focus * 0.44)
        };
        if input.bank.slots[i].is_some() {
            state.targets.body(i, p, planet::radius(scale, 0.) + 5.);
        }
        draw_3d_planet(
            d,
            bounds,
            cam,
            i,
            pad.nodes[i],
            input.bank.slots[i].is_some(),
            active || !pad.disabled[i],
            0.,
            pad,
            input.bank,
            &input.gravity,
            &input.amounts,
            false,
            energy,
            input.time,
            light,
            Some(scale),
            state.skins[i],
        );
        // Make selectable background planets unmistakably clickable with a yellow
        // selection border highlight on hover, and flash it briefly during selection flight.
        if hovered_other {
            let r = planet::radius(scale, 0.) + 5.5;
            let ring_col = if light { darken(GOLD, 0.25) } else { GOLD };
            raw_radial_glow(
                d,
                p.sx,
                p.sy,
                r * 1.65,
                tint(ring_col, if light { 0.18 } else { 0.28 }),
                tint(ring_col, 0.04),
            );
            raw_circle(d, p.sx, p.sy, r, tint(ring_col, 0.92), false, 1.9);
        }
        // Brief yellow selection border highlight during the turn into solo, fading before name appears.
        if active && t < 0.86 {
            let r = planet::radius(scale, 0.) + 10.;
            let c = if light { darken(GOLD, 0.28) } else { GOLD };
            let fade = 1. - smoothstep(0.58, 0.86, t);
            raw_circle(d, p.sx, p.sy, r - 2.5, tint(c, 0.45 * fade), false, 1.35);
            for q in 0..4 {
                let arc: [_; 12] = std::array::from_fn(|k| {
                    let a = (q as f32 + 0.5) * FRAC_PI_2 + (k as f32 - 5.5) * 0.054;
                    (p.sx + a.cos() * r, p.sy + a.sin() * r)
                });
                raw_poly(d, &arc, tint(c, 0.92 * fade), 1.85);
            }
        }
    }

    let old = d.font;
    d.font = input.bold_font.or(old);
    d.alpha_mul = alpha * smoothstep(0.68, 1., t);
    for &(i, p) in &planets {
        let Some(scene) = &input.bank.slots[i] else {
            continue;
        };
        let ink = workspace::ink(d, SCENE[i]);
        let (x, y) = (p.sx, p.sy);
        let name = d
            .fit_text(
                &scene.name,
                if i == slot { 405. } else { 144. },
                if i == slot { 30. } else { 15. },
            )
            .into_owned();
        if i == slot {
            workspace::shade(d, x, y + 136., 162., 76.);
            let w = d.text_width(&name, 30.);
            d.with_raw_colors(|d| {
                d.text_middle(x - w * 0.5, y + 128., &name, 30., ink);
            });
            let solo = "SOLO";
            let sw = d.text_width(solo, 14.);
            d.text_middle(x - sw * 0.5, y + 159., solo, 14., AQUA);
            for side in [-1., 1.] {
                d.line(
                    x + side * (sw * 0.5 + 10.),
                    y + 159.,
                    x + side * 63.,
                    y + 159.,
                    tint(AQUA, 0.64),
                    1.,
                );
            }
        } else {
            let hovered_other = input.hovered_planet == Some(i);
            let label_ink = if hovered_other {
                if light { darken(GOLD, 0.25) } else { GOLD }
            } else {
                ink
            };
            let w = d.text_width(&name, 15.);
            workspace::shade(d, x, y - 61., w + 36., 34.);
            d.with_raw_colors(|d| {
                d.line(
                    x,
                    y - 30.,
                    x,
                    y - 46.,
                    tint(label_ink, if hovered_other { 0.95 } else { 0.68 }),
                    if hovered_other { 1.4 } else { 1. },
                );
                d.text_middle(x - w * 0.5, y - 61., &name, 15., label_ink);
            });
        }
    }
    d.font = old;
    d.alpha_mul = alpha;
}

#[cfg(all(test, target_os = "macos"))]
impl Flight {
    pub(super) fn at_rest(&self, slot: Option<usize>) -> bool {
        self.slot == slot && (slot.is_none() || self.amount == 1.)
    }
}

#[test]
fn orbit_solo_frames_even_coincident_nodes_and_restores_the_camera() {
    use crate::ui::layout::WIDE_ORBIT;
    let base = Camera3D {
        yaw: 2.5,
        pitch: 0.83,
        zoom: 1.49,
        pan: [0.04, 0., 0.],
    };
    for slot in 0..SLOTS.len() {
        let mut pad = Pad::default();
        pad.nodes.fill([0.5, 0.5]);
        let initial = frame(&mut pad, base, slot, 0., 0.);
        assert_eq!(
            (initial.pitch, initial.yaw, initial.zoom, initial.pan),
            (base.pitch, base.yaw, base.zoom, base.pan)
        );
        let end = frame(&mut pad, base, slot, 1., 0.);
        let body = |i| {
            end.project_orbit(WIDE_ORBIT, pad.nodes[i], planet_elevation(i, true, 0., 0.))
                .unwrap()
        };
        let focused = body(slot);
        assert!((focused.sx - WIDE_ORBIT.0 - WIDE_ORBIT.2 / 2.).abs() < 0.01);
        assert!((focused.sy - 428.).abs() < 1.);
        for i in 0..SLOTS.len() {
            let p = body(i);
            assert!(pleasant_ui::point_in_rect(p.sx, p.sy, WIDE_ORBIT));
            if i != slot {
                assert!(focused.scale > p.scale * 1.4);
            }
        }
    }
}
