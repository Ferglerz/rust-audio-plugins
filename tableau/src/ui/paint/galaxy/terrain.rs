//! Terrain is sampled on the unit sphere, with common low frequencies at every zoom.
//! The palette only enters after the geography, turbulence and illumination are known.
use super::{hash_unit, smoothstep};
use crate::biosphere::Traits;
use nih_plug_vizia::vizia::vg::rgb::RGB8;
type Color = [f32; 3];

fn mix(a: Color, b: Color, k: f32) -> Color {
    let t = k.clamp(0., 1.);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

fn scale(c: Color, k: f32) -> Color {
    c.map(|v| v * k)
}

fn unpack(c: u32) -> Color {
    [(c >> 16) as f32, ((c >> 8) & 255) as f32, (c & 255) as f32]
}

// Coherent noise with a per-sound lattice. Keep the same cells under palette changes.
fn noise([x, y, z]: Color, seed: u64) -> f32 {
    let base = (x.floor() as i64 + y.floor() as i64 * 1151 + z.floor() as i64 * 1332973) as u64;
    let f = |v: f32| {
        let t = v - v.floor();
        t * t * (3. - 2. * t)
    };
    let (a, b, c) = (f(x), f(y), f(z));
    let lerp = |x: f32, y: f32, t: f32| x + t * (y - x);
    let cell = |i: u64| hash_unit(seed, base.wrapping_add(i));
    let row = |i| lerp(cell(i), cell(i + 1), a);
    let plane = |i| lerp(row(i), row(i + 1151), b);
    lerp(plane(0), plane(1332973), c) * 2. - 1.
}

fn field(mut p: Color, seed: u64, octaves: usize, falloff: f32) -> f32 {
    let (mut sum, mut weight) = (0., 1.);
    for _ in 0..octaves {
        sum += noise(p, seed) * weight;
        let [x, y, z] = p;
        p = [
            1.61 * y + 1.23 * z + 8.54,
            1.23 * y - 1.61 * z - 2.3,
            x * 2.026 + 13.4,
        ];
        weight *= falloff;
    }
    sum
}

#[derive(Clone, Copy, Default)]
struct Sample {
    height: f32,
    latitude: f32,
    clouds: f32,
    dust: f32,
    light: f32,
    rim: f32,
    sheen: f32,
}

fn vortices(t: Traits, mut cloud_x: f32, mut cloud_y: f32) -> (f32, f32) {
    let s = t.seed;
    for i in 0..(1 + (t.volatility * 4.).round() as u64) {
        let cx = hash_unit(s, i * 2 + 19) * 1.4 - 0.7;
        let cy = hash_unit(s, i * 2 + 20) * 1.12 - 0.56;
        let (dx, dy) = (cloud_x - cx, cloud_y - cy);
        let twist = t.volatility * 6.7 * (-(dx * dx + dy * dy) * 14.).exp();
        let (a, b) = twist.sin_cos();
        cloud_x = cx + dx * b - dy * a;
        cloud_y = cy + dx * a + dy * b;
    }
    (cloud_x, cloud_y)
}

// Oversampling the map is intentional. Omit the fine erosion, ripples and thin
// weather bands altogether below a diameter of 48 pixels.
fn geography(t: Traits, small: bool, x: f32, y: f32, z: f32) -> Sample {
    let s = t.seed;
    let n = if small { 3 } else { 7 };
    let tilt = (hash_unit(s, 11) - 0.5) * 0.88;
    let (sn, cs) = tilt.sin_cos();
    let [u, v, w] = [cs * x + sn * y, cs * y - sn * x, z];
    let p = [u, v, w];
    let warp = field(scale(p, 1.97), s ^ 123, n.min(4), 0.48);
    let warp_y = field(scale(p, 2.4), s ^ 513, n.min(4), 0.51);
    let world = [
        u + 0.19 * warp,
        v + 0.21 * warp_y,
        w + 0.13 * (warp_y - warp),
    ];
    let rough = 0.42 + t.texture * 0.21;
    let continent = field(scale(world, 2.18 + 0.78 * t.relief), s, n, rough);
    let spine = 1. - field(scale(world, 5.6), s ^ 74, n, 0.54).abs();
    let height = 0.51 + 0.26 * continent + (spine - 0.61) * 0.16 * t.relief;
    let dust = if small {
        0.
    } else {
        field(scale(p, 73.), s ^ 415, 3, 0.56)
    };
    // A planetary jet pushed sideways by the aggregate routed movement.
    let (cloud_x, cloud_y) = vortices(
        t,
        u + (v * 12. + 1.8 * warp_y).sin() * (0.02 + t.volatility * 0.12),
        v + warp * 0.074,
    );

    let air = field(
        [cloud_x * 4.3, cloud_y * (5.6 + 8.6 * t.volatility), w * 4.],
        s ^ 708,
        n,
        0.57,
    );
    let clouds = smoothstep(
        0.76 - 0.38 * t.moisture - 0.42 * t.volatility,
        1.24 - 0.30 * t.moisture,
        air,
    );
    let light = -0.56 * x - 0.51 * y + 0.65 * z;
    let rim = (1. - z).powi(4);
    let sheen = (-0.31 * x - 0.28 * y + 0.906 * z).max(0.).powi(45);
    Sample {
        height,
        latitude: v.abs(),
        clouds,
        dust,
        light,
        rim,
        sheen,
    }
}

fn shade(s: Sample, slope: f32, t: Traits, index: usize) -> RGB8 {
    let [a, b, c, d, e] = super::planet::PALETTES[index].colors.map(unpack);
    let h = s.height + s.dust * 0.028 * t.texture;
    let pole = smoothstep(0.58 + 0.17 * t.warmth, 1., s.latitude + (h - 0.5) * 0.36);
    let sea = 0.28 + 0.34 * t.moisture;
    let ground = |level: f32| smoothstep(level - 0.025, level + 0.025, h);
    let (albedo, wet, emission) = match index {
        0 => {
            let rock = mix(a, b, h * 2.);
            let sand = mix(c, d, (h * 19. + s.latitude * 27.).sin() * 0.22 + h);
            let desert = mix(rock, sand, smoothstep(0.25, 0.53, h));
            (mix(desert, e, smoothstep(0.7, 0.89, h) * 0.78), 0., 0.)
        }
        1 => {
            let crevasse = mix(a, b, h * 2.8);
            let shelf = mix(c, d, (h - 0.26) * 2.6);
            let ice = mix(crevasse, shelf, smoothstep(0.25, 0.46, h + pole * 0.13));
            (mix(ice, e, smoothstep(0.5, 0.75, h) + pole), 0.25, 0.)
        }
        2 | 3 => {
            let shore = if index == 2 { sea + 0.12 } else { sea - 0.04 };
            let water = mix(a, b, smoothstep(shore - 0.35, shore, h));
            let forest = mix(c, d, (h - shore) * 3.8);
            let land = mix(forest, e, smoothstep(shore + 0.25, shore + 0.41, h));
            let coast = mix(water, c, smoothstep(shore - 0.055, shore, h));
            let earth = mix(coast, land, ground(shore));
            (mix(earth, [229., 246., 250.], pole), 1. - ground(shore), 0.)
        }
        4 => {
            let lava = (1. - smoothstep(0.0, 0.046, (h - 0.42).abs())) * (1. - s.latitude * 0.35);
            let basalt = mix(a, b, h);
            let ore = mix(basalt, c, smoothstep(0.35, 0.65, h) * 0.73);
            (mix(ore, d, lava), 0., lava * lava)
        }
        _ => {
            let band = 0.5 + 0.5 * (h * 8. + s.latitude * 13. + s.clouds * 2.).sin();
            let crystal = mix(mix(a, b, h * 2.), c, ground(0.48));
            let glow = smoothstep(0.56, 0.89, h + band * 0.16);
            (
                mix(
                    mix(crystal, d, glow),
                    e,
                    smoothstep(0.84, 1., h + 0.04 * band),
                ),
                0.,
                0.,
            )
        }
    };
    let bump = slope * t.relief * (1. - 0.87 * wet);
    let day = smoothstep(-0.25, 0.79, s.light);
    let strength = (0.09 + day * (0.63 + 0.48 * t.brightness + 0.15 * s.light))
        * (1. + bump + s.dust * 0.093 * t.texture).max(0.);
    let mut surface = scale(albedo, strength);
    if emission > 0. {
        surface = mix(surface, e, emission);
    }
    let highlight = s.sheen * (0.08 + 0.67 * wet);
    surface = mix(surface, [255., 254., 244.], highlight);
    // Volatile patches develop more vortices and thicker bright cloud fronts.
    let cloud_color = mix(e, [255., 255., 255.], 0.64);
    let cloud_coverage = s.clouds
        * (0.30 + 0.40 * t.moisture + 0.31 * t.volatility)
        * if index == 0 { 0.65 } else { 1. };
    let result = mix(
        surface,
        scale(cloud_color, 0.14 + 0.88 * day),
        cloud_coverage,
    );
    let atmosphere = mix(c, [237., 248., 255.], day * 0.68);
    let haze = s.rim * (0.19 + 0.56 * day + 0.2 * t.volatility);
    let rgb = mix(result, atmosphere, haze);
    // Compress extreme highlights so relief remains visible in snow and sand.
    let [r, g, b] = rgb.map(|v| {
        let highlight = (v - 190.).max(0.);
        (v.min(190.) + 65. * (1. - (-highlight / 65.).exp())) as u8
    });
    RGB8::new(r, g, b)
}

// Share the expensive height and cloud fields between all six palette proofs.
pub(super) fn sphere(t: Traits, size: usize, colors: &[usize]) -> Vec<Vec<RGB8>> {
    let small = size <= 48;
    let mut grid = vec![Sample::default(); size * size];
    for (i, cell) in grid.iter_mut().enumerate() {
        let unit = |n| (n as f32 + 0.5) * 2. / size as f32 - 1.;
        let x = unit(i % size);
        let y = unit(i / size);
        let r2 = x * x + y * y;
        if r2 < 1. {
            *cell = geography(t, small, x, y, (1. - r2).sqrt());
        }
    }
    let mut out = vec![vec![RGB8::new(0, 0, 0); grid.len()]; colors.len()];
    for (i, &s) in grid.iter().enumerate() {
        let (x, y) = (i % size, i / size);
        // Central differences approximate grazing relief without affecting sea.
        let slope = if small || x == 0 || x + 1 == size || y == 0 || y + 1 == size {
            0.
        } else {
            let dx = grid[i + 1].height - grid[i - 1].height;
            let dy = grid[i + size].height - grid[i - size].height;
            (3.8 * (dx + dy)).clamp(-0.53, 0.48)
        };
        if s.rim == 0. && s.height == 0. {
            continue;
        }
        for (dest, &idx) in out.iter_mut().zip(colors) {
            dest[i] = shade(s, slope, t, idx);
        }
    }
    out
}

// A second layer of fine, illuminated vapour. Generate the motion on the
// sphere, before projecting it. Never displace the surface features or labels.
// Phase is periodic, so the designer can play the sequence in a seamless loop.
pub(super) fn weather(t: Traits, size: usize, frames: usize) -> Vec<u8> {
    let mut out = vec![0; size * size * frames];
    let (sn, cs) = ((hash_unit(t.seed, 11) - 0.5) * 0.88).sin_cos();
    let wind = 0.065 + t.volatility * 0.34;
    for y in 0..size {
        for x in 0..size {
            let u = (x as f32 + 0.5) * 2. / size as f32 - 1.;
            let v = (y as f32 + 0.5) * 2. / size as f32 - 1.;
            let r2 = u * u + v * v;
            if r2 >= 1. {
                continue;
            }
            let z = (1. - r2).sqrt();
            let light = smoothstep(-0.35, 0.65, -0.56 * u - 0.51 * v + 0.65 * z);
            let a = cs * u + sn * v;
            let b = cs * v - sn * u;
            let (cx, cy) = vortices(t, a, b);
            let layer = 1.9 * noise([a * 3., b * 3., z * 3.], t.seed ^ 7599);
            let drift = b * 9.0 + layer;
            let opacity = (0.18 + 0.56 * t.volatility + 0.20 * t.moisture)
                * (0.18 + 0.82 * light)
                * smoothstep(0., 0.34, z);
            for k in 0..frames {
                let phase = k as f32 / frames as f32 * std::f32::consts::TAU;
                let (s, c) = (phase + drift).sin_cos();
                let p = [
                    cx * 4.3 + wind * c,
                    cy * (5.6 + 8.6 * t.volatility) + wind * s,
                    z * 4. + wind * s,
                ];
                let mist = field(p, t.seed ^ 708, 4, 0.54);
                let band = smoothstep(0.48 - 0.38 * t.moisture, 1.18, mist);
                out[(y * frames + k) * size + x] = (255. * band * opacity) as u8;
            }
        }
    }
    out
}

#[test]
fn planet_surface_palette_and_weather_are_repeatable() {
    let t = Traits {
        seed: 19,
        moisture: 0.6,
        volatility: 0.8,
        warmth: 0.4,
        texture: 0.6,
        relief: 0.7,
        brightness: 0.55,
    };
    let images = sphere(t, 48, &[0, 1, 4]);
    assert_eq!(images[1], sphere(t, 48, &[1])[0]);
    assert_ne!(images[0], images[1]);
    assert_ne!(images[0], sphere(Traits { seed: 25, ..t }, 48, &[0])[0]);
    let storm = weather(t, 32, 8);
    assert_eq!(storm, weather(t, 32, 8));
    let calm = weather(
        Traits {
            volatility: 0.,
            ..t
        },
        32,
        8,
    );
    let movement = |a: &[u8]| {
        a.chunks_exact(256)
            .map(|row| {
                row[..32]
                    .iter()
                    .zip(&row[128..160])
                    .map(|(a, b)| a.abs_diff(*b) as u32)
                    .sum::<u32>()
            })
            .sum::<u32>()
    };
    assert!(movement(&storm) > movement(&calm));
}
