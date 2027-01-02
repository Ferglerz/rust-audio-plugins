//! Native rendering and colour families for generated planets.
use super::*;
#[cfg(all(test, target_os = "macos"))]
use crate::biosphere::{self, automatic};
use crate::biosphere::{Biosphere, Traits};
use nih_plug_vizia::vizia::vg::ImageId;
#[cfg(all(test, target_os = "macos"))]
use nih_plug_vizia::vizia::vg::{imgref::Img, ImageFlags};
#[cfg(all(test, target_os = "macos"))]
use pleasant_ui::preview::OffscreenGl;
#[cfg(all(test, target_os = "macos"))]
use std::io::Write;

pub(super) struct Palette {
    pub name: &'static str,
    pub(super) colors: [u32; 5],
}

pub(super) const PALETTES: [Palette; 6] = [
    Palette {
        name: "Dune",
        colors: [0x502622, 0x97462b, 0xd78643, 0xf6c778, 0xffefcc],
    },
    Palette {
        name: "Glacier",
        colors: [0x163361, 0x276699, 0x81cae1, 0xdaf7fa, 0xffffff],
    },
    Palette {
        name: "Lagoon",
        colors: [0x061d54, 0x065798, 0x13c5c9, 0x97d9ad, 0xffe8ae],
    },
    Palette {
        name: "Canopy",
        colors: [0x033642, 0x19767a, 0x458457, 0xa9d768, 0xfbe6a2],
    },
    Palette {
        name: "Caldera",
        colors: [0x25172b, 0x4e293c, 0x9c3543, 0xff6226, 0xffd878],
    },
    Palette {
        name: "Aurora",
        colors: [0x27124e, 0x493188, 0x9150b6, 0xfc8da4, 0xffdfb6],
    },
];

#[derive(Clone, Copy)]
pub(super) struct Skin {
    pub(super) overview: ImageId,
    pub(super) close: ImageId,
    pub(super) traits: Traits,
    pub(super) family: Biosphere,
    pub(super) weather: Option<ImageId>,
}

#[cfg(all(test, target_os = "macos"))]
struct World {
    name: String,
    preset: String,
    traits: Traits,
}

#[cfg(all(test, target_os = "macos"))]
impl World {
    fn from_program(p: &program::Program, slot: usize) -> Self {
        let scene = p.bank.slots[slot].as_ref().unwrap();
        Self {
            name: scene.name.clone(),
            preset: p.setup.name.clone(),
            traits: biosphere::for_scene(scene, slot, &p.design, &p.library),
        }
    }
    fn metadata(&self) -> serde_json::Value {
        let t = self.traits;
        serde_json::json!({
            "name":self.name,"preset":self.preset,
            "seed":format!("{:016X}",t.seed), "auto":automatic(t) as usize,
            "volatility":t.volatility, "texture":t.texture, "moisture":t.moisture,
            "warmth":t.warmth, "brightness":t.brightness, "relief":t.relief
        })
    }
}

// The GL context owns these images until the study ends. Never generate
// pixels in the frame loop. Each palette reuses one underlying topography.
#[cfg(all(test, target_os = "macos"))]
pub(super) fn prepare(
    gl: &mut OffscreenGl,
    dir: &std::path::Path,
    export: bool,
) -> ([Skin; SLOTS.len()], serde_json::Value) {
    let initial = program::Program::shipped(0);
    let mut worlds: Vec<_> = (0..SLOTS.len())
        .map(|i| World::from_program(&initial, i))
        .collect();
    for (name, slot) in [
        ("Sand harp", 0),
        ("Frost canopy", 2),
        ("Tidal air", 1),
        ("Granular halo", 0),
        ("Bit crush storm", 3),
    ] {
        let i = SHIPPED.iter().position(|p| p.name == name).unwrap();
        worlds.push(World::from_program(&program::Program::shipped(i), slot));
    }
    let palettes = PALETTES
        .iter()
        .map(|p| serde_json::json!({"name":p.name,"colors":p.colors.map(|c|format!("#{c:06x}"))}))
        .collect::<Vec<_>>();
    let metadata = serde_json::json!({"palettes":palettes,"scenes":worlds.iter().map(World::metadata).collect::<Vec<_>>()});
    if export {
        let mut weather =
            std::io::BufWriter::new(std::fs::File::create(dir.join("weather.pgm")).unwrap());
        let size = 192;
        let count = 20;
        writeln!(weather, "P5\n{} {}\n255", size * count, size * worlds.len()).unwrap();
        for world in &worlds {
            weather
                .write_all(&terrain::weather(world.traits, size, count))
                .unwrap();
        }
        weather.flush().unwrap();
    }
    let mut make = |size: usize, file: &str| {
        let mut textures = Vec::new();
        let mut sheet = export.then(|| {
            let mut out = std::io::BufWriter::new(std::fs::File::create(dir.join(file)).unwrap());
            writeln!(
                out,
                "P6\n{} {}\n255",
                size * PALETTES.len(),
                size * worlds.len()
            )
            .unwrap();
            out
        });
        for (i, w) in worlds.iter().enumerate() {
            if !export && i >= SLOTS.len() {
                break;
            }
            let auto = automatic(w.traits) as usize;
            let choices = if export {
                (0..PALETTES.len()).collect()
            } else {
                vec![auto]
            };
            let tiles = terrain::sphere(w.traits, size, &choices);
            if i < SLOTS.len() {
                let pixels = &tiles[if export { auto } else { 0 }];
                let image = gl
                    .canvas_mut()
                    .create_image(
                        Img::new(pixels.as_slice(), size, size),
                        ImageFlags::GENERATE_MIPMAPS,
                    )
                    .unwrap();
                textures.push(image);
            }
            if let Some(out) = sheet.as_mut() {
                for y in 0..size {
                    for tile in &tiles {
                        for p in &tile[y * size..(y + 1) * size] {
                            out.write_all(&[p.r, p.g, p.b]).unwrap();
                        }
                    }
                }
            }
        }
        if let Some(mut writer) = sheet {
            writer.flush().unwrap();
        }
        textures
    };
    let small = make(48, "worlds-map.ppm");
    let full = make(384, "worlds.ppm");
    let skins = std::array::from_fn(|i| Skin {
        overview: small[i],
        close: full[i],
        traits: worlds[i].traits,
        family: automatic(worlds[i].traits),
        weather: None,
    });
    (skins, metadata)
}

pub(super) fn radius(scale: f32, amount: f32) -> f32 {
    // Keep the mid-distance size stable. The renderer, labels and hit
    // targets all use this same radius as a planet approaches the camera.
    let near = smoothstep(1., 2.7, scale);
    let far = 1. - smoothstep(0.55, 1., scale);
    (13. + 5.8 * amount) * scale * (1. + 0.18 * near - 0.055 * far)
}

pub(super) fn draw(
    d: &mut Draw,
    skin: Skin,
    p: Projected,
    scale: f32,
    amount: f32,
    audio_energy: f32,
    light: bool,
    time: f32,
) {
    let t = skin.traits;
    let r = radius(scale, amount);
    let pal = PALETTES[skin.family as usize].colors;
    let unpack_ink = |c: u32| rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
    let tint_color = unpack_ink(pal[2]);
    let hi_color = unpack_ink(pal[3]);
    let bright_color = unpack_ink(pal[4]);
    let intensity = (0.48 * t.volatility + 0.30 * t.texture + 0.22 * t.relief).clamp(0., 1.);
    let pulse = 1. + 0.06 * (time * (1.2 + 2.4 * t.volatility) + hash_unit(t.seed, 3) * TAU).sin()
        + 0.14 * audio_energy;
    let glow = (if light { 0.22 } else { 0.48 }) * (0.90 + 0.32 * intensity) * pulse;
    raw_radial_glow(
        d,
        p.sx,
        p.sy,
        r * (2.15 + 1.05 * t.volatility + 0.35 * audio_energy),
        tint(tint_color, glow.min(0.82)),
        tint(hi_color, (glow * 0.26).min(0.32)),
    );
    let has_ring = hash_unit(t.seed, 56) < 0.2 + 0.60 * t.texture;
    let tilt = (hash_unit(t.seed, 11) - 0.5) * 0.88;
    let rx = r * (1.6 + 0.47 * t.relief);
    let ry = rx * 0.31;

    // Back half of planetary ring and orbiting biosphere bodies behind the planet.
    if has_ring {
        draw_planet_ring_half(d, p.sx, p.sy, rx, ry, tilt, tint_color, true, light);
    }
    draw_biosphere_orbiters(
        d,
        p.sx,
        p.sy,
        r,
        t,
        skin.family,
        tint_color,
        hi_color,
        bright_color,
        tilt,
        time,
        audio_energy,
        light,
        true,
    );

    let (x, y) = screen_xy(d, p.sx, p.sy);
    let sr = r * d.s;
    let mut path = Path::new();
    path.circle(x, y, sr);
    let image = if r <= 24. { skin.overview } else { skin.close };
    d.c.fill_path(
        &path,
        &Paint::image(image, x - sr, y - sr, sr * 2., sr * 2., 0., d.alpha_mul),
    );

    // Animated surface clouds, jet streams, and biosphere atmosphere clipped to the sphere.
    if let Some(wind) = skin.weather.filter(|_| r > 15.) {
        let count = super::surfaces::FRAMES as f32;
        let speed = 0.065 + 0.52 * t.volatility + 0.10 * t.moisture;
        let phase = (time * speed).fract() * count;
        let mix = phase.fract();
        // Two neighbouring tiles of the periodic cloud sheet, clipped to the sphere.
        for (frame, alpha) in [
            (phase.floor(), 1. - mix),
            ((phase.floor() + 1.) % count, mix),
        ] {
            let paint = Paint::image(
                wind,
                x - sr - 2. * sr * frame,
                y - sr,
                2. * sr * count,
                2. * sr,
                0.,
                d.alpha_mul * alpha,
            );
            d.c.fill_path(&path, &paint);
        }
    }
    draw_surface_motion(
        d,
        p.sx,
        p.sy,
        r,
        t,
        skin.family,
        tint_color,
        hi_color,
        bright_color,
        tilt,
        time,
        audio_energy,
        light,
    );

    // Front half of planetary ring and orbiting biosphere bodies passing in front of the sphere.
    if has_ring {
        draw_planet_ring_half(d, p.sx, p.sy, rx, ry, tilt, tint_color, false, light);
    }
    draw_biosphere_orbiters(
        d,
        p.sx,
        p.sy,
        r,
        t,
        skin.family,
        tint_color,
        hi_color,
        bright_color,
        tilt,
        time,
        audio_energy,
        light,
        false,
    );
}

#[expect(clippy::too_many_arguments)]
fn draw_surface_motion(
    d: &mut Draw,
    cx: f32,
    cy: f32,
    r: f32,
    t: Traits,
    family: Biosphere,
    tint_color: Ink,
    hi_color: Ink,
    bright_color: Ink,
    tilt: f32,
    time: f32,
    audio_energy: f32,
    light: bool,
) {
    if r < 10. {
        return;
    }
    let (st, ct) = (tilt * 0.65).sin_cos();
    let speed = 0.28 + 1.35 * t.volatility + 0.35 * t.moisture;
    let band_count = if r > 42. { 4 } else { 2 };
    let base_alpha = (0.11 + 0.24 * t.volatility + 0.14 * t.moisture + 0.10 * audio_energy)
        * if light { 0.58 } else { 1. };

    d.c.save();
    if !light {
        d.c.global_composite_operation(CompositeOperation::Lighter);
    }

    // Drifting atmospheric cloud/jet-stream bands gliding across the lit hemisphere.
    for b in 0..band_count {
        let seed_b = hash_unit(t.seed, 90 + b as u64);
        let lat = (seed_b - 0.5) * 1.25;
        let max_half = (1. - lat * lat).max(0.08).sqrt() * r * 0.90;
        if max_half < 3. {
            continue;
        }
        let drift = (time * speed * (0.45 + 0.55 * seed_b) + seed_b * TAU).rem_euclid(TAU);
        let center_u = (drift / TAU) * 2. - 1.;
        let arc_half = (0.28 + 0.26 * t.moisture + 0.18 * t.volatility).min(0.68);
        let u0 = (center_u - arc_half).max(-0.92);
        let u1 = (center_u + arc_half).min(0.92);
        if u1 - u0 < 0.12 {
            continue;
        }
        let mut pts = [(0., 0.); 11];
        for (k, pt) in pts.iter_mut().enumerate() {
            let frac = k as f32 / 10.;
            let u = u0 + (u1 - u0) * frac;
            let wave = (u * 3.8 + time * speed * 0.7 + b as f32).sin()
                * r
                * (0.025 + 0.045 * t.volatility);
            let lx = u * max_half;
            let ly = lat * r * 0.86 + wave + (1. - u * u) * r * 0.07;
            *pt = (cx + lx * ct - ly * st, cy + lx * st + ly * ct);
        }
        let edge_fade = (1. - center_u.abs()).clamp(0., 1.).sqrt();
        let col = match family {
            Biosphere::Caldera => mix_ink(hi_color, bright_color, 0.55),
            Biosphere::Aurora => mix_ink(tint_color, bright_color, 0.45),
            _ => mix_ink(bright_color, rgb(255, 255, 255), 0.42),
        };
        let w = (1.0 + r * (0.020 + 0.026 * t.volatility)).clamp(0.85, 4.2);
        raw_poly(d, &pts, tint(col, base_alpha * edge_fade), w);
    }

    // Subtle breathing atmospheric Fresnel crescent along the lit upper-left horizon.
    let rim_pulse = 0.72 + 0.28 * (time * (0.9 + 1.8 * t.volatility)).sin() + 0.24 * audio_energy;
    let mut rim = [(0., 0.); 17];
    for (k, pt) in rim.iter_mut().enumerate() {
        let a = -PI * 0.96 + (k as f32 / 16.) * (PI * 0.76);
        *pt = (cx + a.cos() * (r - 0.6), cy + a.sin() * (r - 0.6));
    }
    let rim_col = match family {
        Biosphere::Caldera => hi_color,
        Biosphere::Aurora => bright_color,
        _ => mix_ink(tint_color, rgb(240, 250, 255), 0.58),
    };
    raw_poly(
        d,
        &rim,
        tint(
            rim_col,
            ((0.20 + 0.28 * t.volatility + 0.14 * t.brightness) * rim_pulse * if light { 0.55 } else { 1. })
                .min(0.85),
        ),
        (1.2 + r * 0.022).clamp(1.0, 3.0),
    );
    d.c.restore();
}

#[expect(clippy::too_many_arguments)]
fn draw_biosphere_orbiters(
    d: &mut Draw,
    cx: f32,
    cy: f32,
    r: f32,
    t: Traits,
    family: Biosphere,
    tint_color: Ink,
    hi_color: Ink,
    bright_color: Ink,
    tilt: f32,
    time: f32,
    audio_energy: f32,
    light: bool,
    back_pass: bool,
) {
    if r < 11. {
        return;
    }
    let intensity = (0.50 * t.volatility + 0.30 * t.texture + 0.20 * t.relief).clamp(0., 1.);
    let detail_scale = ((r - 11.) / 36.).clamp(0.25, 1.45);

    // 1. Orbiting rocks / asteroid debris belt (more numerous & lively on intense/textured presets).
    let rock_count = if r > 28. {
        (5 + (intensity * 13.).round() as usize).min(18)
    } else if intensity > 0.32 {
        (3 + (intensity * 5.).round() as usize).min(8)
    } else {
        0
    };
    if rock_count > 0 {
        let belt_tilt = tilt + (hash_unit(t.seed, 201) - 0.5) * 0.42;
        let (st, ct) = belt_tilt.sin_cos();
        let rock_col = mix_ink(
            tint_color,
            if light { rgb(62, 68, 84) } else { rgb(224, 218, 208) },
            0.46,
        );
        for k in 0..rock_count {
            let ks = k as u64;
            let orbit_r = r * (1.30 + 0.58 * hash_unit(t.seed, 220 + ks));
            let ecc = 0.24 + 0.16 * hash_unit(t.seed, 260 + ks);
            let spd = (0.28 + 0.72 * t.volatility + 0.22 * hash_unit(t.seed, 300 + ks))
                * if k % 3 == 0 { -1. } else { 1. };
            let ang = hash_unit(t.seed, 340 + ks) * TAU + time * spd;
            let (sa, ca) = ang.sin_cos();
            let is_back = sa < 0.;
            if is_back != back_pass {
                continue;
            }
            let ex = ca * orbit_r;
            let ey = sa * orbit_r * ecc;
            let px = cx + ex * ct - ey * st;
            let py = cy + ex * st + ey * ct;
            let sz = (0.95 + 1.35 * hash_unit(t.seed, 380 + ks)) * detail_scale.clamp(0.65, 1.35);
            let depth_a = if is_back { 0.46 } else { 0.86 };
            raw_circle(d, px, py, sz, tint(rock_col, depth_a), true, 1.);
            if !is_back && sz > 1.3 {
                raw_circle(
                    d,
                    px - sz * 0.28,
                    py - sz * 0.28,
                    sz * 0.45,
                    tint(bright_color, 0.72),
                    true,
                    1.,
                );
            }
        }
    }

    // 2. Tiny moons (1–2 shaded satellites on wider inclined orbits).
    let moon_count = if r > 32. {
        if t.relief > 0.46 || t.moisture > 0.52 || intensity > 0.48 {
            2
        } else {
            1
        }
    } else if intensity > 0.42 || hash_unit(t.seed, 411) > 0.45 {
        1
    } else {
        0
    };
    for m in 0..moon_count {
        let ms = m as u64;
        let m_tilt = tilt + if m == 0 { 0.34 } else { -0.48 };
        let (st, ct) = m_tilt.sin_cos();
        let orbit_rx = r * (1.55 + m as f32 * 0.44 + 0.16 * t.relief);
        let orbit_ry = orbit_rx * (0.28 + 0.14 * m as f32);
        let spd = (0.22 + 0.45 * t.volatility) * if m == 0 { 1. } else { -0.74 };
        let ang = hash_unit(t.seed, 430 + ms) * TAU + time * spd;
        let (sa, ca) = ang.sin_cos();
        let is_back = sa < 0.;
        if is_back != back_pass {
            continue;
        }
        let ex = ca * orbit_rx;
        let ey = sa * orbit_ry;
        let px = cx + ex * ct - ey * st;
        let py = cy + ex * st + ey * ct;
        let mr = (r * (0.085 - m as f32 * 0.018)).clamp(1.8, 7.2);
        let moon_col = if m == 0 { hi_color } else { bright_color };
        let alpha = if is_back { 0.58 } else { 0.96 };
        // Faint orbital arc whisper on close-up views.
        if r > 36. && !is_back {
            let mut wake = [(0., 0.); 7];
            for (w, pt) in wake.iter_mut().enumerate() {
                let a = ang - (w as f32 * 0.09) * spd.signum();
                let wx = a.cos() * orbit_rx;
                let wy = a.sin() * orbit_ry;
                *pt = (cx + wx * ct - wy * st, cy + wx * st + wy * ct);
            }
            raw_poly(d, &wake, tint(moon_col, 0.22), 0.9);
        }
        raw_circle(
            d,
            px,
            py,
            mr,
            tint(darken(moon_col, if light { 0.15 } else { 0.52 }), alpha),
            true,
            1.,
        );
        raw_circle(
            d,
            px - mr * 0.26,
            py - mr * 0.26,
            mr * 0.68,
            tint(brighten(moon_col, 0.38), alpha),
            true,
            1.,
        );
    }

    // 3. Fast orbiting satellites / energy probes (visibly signal modulation intensity!).
    let sat_count = if intensity > 0.62 {
        3
    } else if intensity > 0.34 || r > 36. {
        2
    } else if intensity > 0.15 {
        1
    } else {
        0
    };
    if sat_count > 0 {
        d.c.save();
        if !light {
            d.c.global_composite_operation(CompositeOperation::Lighter);
        }
        let sat_col = match family {
            Biosphere::Caldera => rgb(255, 196, 108),
            Biosphere::Aurora => rgb(186, 244, 255),
            _ => brighten(hi_color, 0.48),
        };
        for s in 0..sat_count {
            let ss = s as u64;
            let s_tilt = tilt + (hash_unit(t.seed, 510 + ss) - 0.5) * 1.45;
            let (st, ct) = s_tilt.sin_cos();
            let orbit_rx = r * (1.22 + 0.24 * s as f32 + 0.18 * t.volatility);
            let orbit_ry = orbit_rx * (0.26 + 0.22 * hash_unit(t.seed, 530 + ss));
            let spd = (0.65 + 1.45 * t.volatility + 0.25 * audio_energy)
                * if s % 2 == 0 { 1. } else { -1.18 };
            let ang = hash_unit(t.seed, 550 + ss) * TAU + time * spd;
            let (sa, ca) = ang.sin_cos();
            let is_back = sa < 0.;
            if is_back != back_pass {
                continue;
            }
            let ex = ca * orbit_rx;
            let ey = sa * orbit_ry;
            let px = cx + ex * ct - ey * st;
            let py = cy + ex * st + ey * ct;
            let a_mul = if is_back { 0.42 } else { 0.92 };
            let trail_span = 0.22 + 0.28 * t.volatility;
            let mut trail = [(0., 0.); 8];
            for (k, pt) in trail.iter_mut().enumerate() {
                let a = ang - (k as f32 / 7.) * trail_span * spd.signum();
                let wx = a.cos() * orbit_rx;
                let wy = a.sin() * orbit_ry;
                *pt = (cx + wx * ct - wy * st, cy + wx * st + wy * ct);
            }
            raw_poly(
                d,
                &trail,
                tint(sat_col, (0.24 + 0.34 * intensity) * a_mul),
                1.1 * detail_scale.clamp(0.7, 1.25),
            );
            let sr = (1.35 + 0.85 * intensity) * detail_scale.clamp(0.75, 1.3);
            raw_radial_glow(
                d,
                px,
                py,
                sr * 3.8,
                tint(sat_col, 0.48 * a_mul),
                tint(tint_color, 0.12 * a_mul),
            );
            raw_circle(
                d,
                px,
                py,
                sr,
                tint(if light { sat_col } else { rgb(255, 254, 244) }, a_mul),
                true,
                1.,
            );
        }
        d.c.restore();
    }
}
