mod filters;
mod fx_tab;
pub(super) mod galaxy;
pub(super) use galaxy::GalaxyState;
mod inputs;
mod monitors;
mod motion;
mod orbit;
pub(super) use orbit::Invader;
mod oscillators;
mod paths;
mod rack;
mod scene_swap;
pub(super) use scene_swap::{SceneRowSnapshot, SceneSwap};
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

fn draw_star_icon(d: &mut Draw, cx: f32, cy: f32, outer_r: f32, filled: bool, ink: Ink) {
    let inner_r = outer_r * 0.46;
    let points: [(f32, f32); 10] = std::array::from_fn(|i| {
        let angle = i as f32 * std::f32::consts::TAU / 10.;
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        (cx + r * angle.sin(), cy - r * angle.cos())
    });
    if filled {
        d.fill_rounded_poly(&points, 0.5, ink);
    } else {
        d.stroke_rounded_poly(&points, 0.5, ink, 1.25);
    }
}

// Return the right edge available for the preset name and tags.
fn damage_marker(
    d: &mut Draw,
    row: Rect,
    star: Rect,
    browser: &library::Browser,
    entry: &library::PresetEntry,
) -> f32 {
    let Some(r) = damage_rect(row, star) else {
        return star.0;
    };
    let marked = browser.is_damaged(entry);
    let hover = d.is_hovered(r);
    let (x, y) = (r.0 + r.2 * 0.5, r.1 + r.3 * 0.5);
    let red = if d.light { rgb(196, 32, 42) } else { rgb(255, 84, 88) };
    d.with_raw_colors(|d| {
        if hover {
            d.circle(x, y, 11., tint(red, 0.18), true);
        }
        if marked {
            d.circle(x, y, 8.5, red, true);
        }
        let ink = if marked {
            rgb(255, 255, 255)
        } else {
            tint(red, if hover { 1. } else { 0.72 })
        };
        d.rounded_rect(x - 1.1, y - 5.5, 2.2, 7., 1., ink);
        d.circle(x, y + 4.2, 1.25, ink, true);
    });
    r.0
}

pub(super) fn pressure_label<'a>(d: &Draw, name: &'a str, width: f32, size: f32) -> &'a str {
    if name == SOURCES[PRESSURE] && d.text_width(name, size) > width {
        SHORT[PRESSURE]
    } else {
        name
    }
}

pub(super) const AQUA: Ink = rgb(255, 226, 84);
pub(super) const IRIS: Ink = rgb(255, 138, 65);
const APRICOT: Ink = rgb(249, 178, 112);
const SKY: Ink = rgb(110, 189, 252);
pub(super) const ROSE: Ink = rgb(247, 137, 167);
pub(super) const LIME: Ink = rgb(242, 211, 117);
pub(super) const SCENE: [Ink; SLOTS.len()] = [GOLD, rgb(47, 211, 124), APRICOT, SKY, ROSE];
pub(super) const LFO_COLORS: [Ink; 4] = [AQUA, IRIS, SKY, ROSE];
pub(super) const SOURCE: [Ink; SOURCES.len()] = [
    LFO_COLORS[0],
    LFO_COLORS[1],
    LFO_COLORS[0], // Env 1
    APRICOT,
    ROSE,
    LFO_COLORS[1], // Env 2
    LFO_COLORS[2], // Env 3
    LIME,
    GOLD,
    LFO_COLORS[0], // Macro 1
    LFO_COLORS[1],
    LFO_COLORS[2],
    LFO_COLORS[3],
    LIME,
    SKY,
    LFO_COLORS[2],
    LFO_COLORS[3],
    LFO_COLORS[0], // Env 5
    LFO_COLORS[1],
    LFO_COLORS[2],
    LFO_COLORS[3],
    GOLD,
    ROSE,
    AQUA,
    rgb(255, 164, 92),
    LFO_COLORS[3], // Env 4
    AQUA,          // Pitch wheel
    SKY,           // Glide velocity
    AQUA,          // Chord size
    IRIS,          // Chord span
    APRICOT,       // Gain reduction
    AQUA,          // Orbit speed
    APRICOT,       // Orbit accel
    SKY,           // Orbit dir X
    IRIS,          // Orbit dir Y
    ROSE,          // Orbit curve
    GOLD,          // Orbit prox
];
const STAGE: [Ink; 5] = [AQUA, IRIS, GOLD, APRICOT, SKY];

fn selection_outline(ink: Ink) -> Ink {
    tint(ink, 0.5)
}

pub(super) fn color(i: usize) -> Ink {
    if let Some((slot, _)) = eq_parameter(i) {
        return match slot {
            EqBus::PreFx => LIME,
            EqBus::PostFx => SKY,
            EqBus::DelayPre => SKY,
            EqBus::ReverbPre => APRICOT,
        };
    }
    if let Some(row) = env_index(i) {
        return SOURCE[AMP_SOURCES[row]];
    }
    if let Some((j, _)) = engine_control(i) {
        return LFO_COLORS[j];
    }
    if let Some(j) = (0..3).find(|&j| {
        [WAVE_X[j], WAVE_Y[j], OSC_TRACK[j], OSC_SYMMETRY[j]].contains(&i)
            || LOWER[j].contains(&i)
            || UPPER[j].contains(&i)
            || VARIATION[j].contains(&i)
    }) {
        return LFO_COLORS[j];
    }
    if let Some(j) = FILTER_MODE_Y
        .iter()
        .position(|&k| k == i)
        .or_else(|| FILTER_SPREAD.iter().position(|&k| k == i))
    {
        return [APRICOT, SKY, LIME][j];
    }
    match i {
        AUX | NOISE_PM..NOISE_END => LFO_COLORS[3],
        CHAIN_ORDER | BLEND_X | BLEND_Y => GOLD,
        CUT3.. => LIME,
        238..=248 => unison::color(i),
        154..=160 => APRICOT,
        161..=167 => SKY,
        MATH..ORBIT => SOURCE[9 + (i - MATH) / 7],
        PATHS.. => [AQUA, IRIS, LIME, GOLD, ROSE][(i - TONE) / 14 % 5],
        AUDIO.. => SOURCE[i - AUDIO],
        SYNC_DEPTH.. => LFO_COLORS[(i - SYNC_DEPTH) % 3],
        INPUT_BASE.. => AQUA,
        0..=4 | 17..=18 => AQUA,
        5..=9 | 19..=20 => IRIS,
        CUTOFF..=MODE | TRACK | WET | SEND..=85 => APRICOT,
        CUT2..=MODE2 | 74 | 78 | 86.. => SKY,
        DRIVE_A..=26 => STAGE[(i - DRIVE_A) / 2],
        42..=48 | 59..=63 => LFO_COLORS[2],
        49..=53 => AQUA,
        54..=58 => IRIS,
        64..=69 => ROSE,
        40 => LIME,
        _ => GOLD,
    }
}

fn lerp_ink(a: Ink, b: Ink, t: f32) -> Ink {
    let t = t.clamp(0., 1.);
    Ink {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

fn draw_solar_icon(d: &mut Draw, cx: f32, cy: f32, ink: Ink) {
    // Tilted orbital ellipse + orbiting planet + central star
    let mut ring = [(0., 0.); 25];
    let tilt = -0.35_f32;
    let (st, ct) = tilt.sin_cos();
    for (i, pt) in ring.iter_mut().enumerate() {
        let a = (i as f32 / 24.) * std::f32::consts::TAU;
        let ex = a.cos() * 7.2;
        let ey = a.sin() * 3.1;
        *pt = (cx + ex * ct - ey * st, cy + ex * st + ey * ct);
    }
    d.poly(&ring, tint(ink, 0.78), 1.15);
    d.circle(cx, cy, 2.3, ink, true);
    let px = cx + 6.4 * ct - 1.1 * st;
    let py = cy + 6.4 * st + 1.1 * ct;
    d.circle(px, py, 1.5, ink, true);
}

fn draw_galaxy_icon(d: &mut Draw, cx: f32, cy: f32, ink: Ink) {
    // Twin logarithmic spiral arms + luminous galactic core
    for arm in 0..2 {
        let base = arm as f32 * std::f32::consts::PI;
        let mut pts = [(0., 0.); 14];
        for (i, pt) in pts.iter_mut().enumerate() {
            let t = i as f32 / 13.;
            let r = 1.4 + t * 6.0;
            let a = base + t * 2.55;
            *pt = (cx + a.cos() * r, cy + a.sin() * r * 0.74);
        }
        d.poly(&pts, tint(ink, 0.85), 1.2);
    }
    d.circle(cx, cy, 1.8, ink, true);
}

fn draw_clear_sky_icon(d: &mut Draw, cx: f32, cy: f32, any_open: bool, ink: Ink) {
    // Framing reticle corners: outward when panels open (clear sky), inward when hidden (restore)
    for sx in [-1., 1.] {
        for sy in [-1., 1.] {
            if any_open {
                let bx = cx + sx * 5.2;
                let by = cy + sy * 4.5;
                d.poly(
                    &[(bx - sx * 3., by), (bx, by), (bx, by - sy * 2.8)],
                    ink,
                    1.25,
                );
            } else {
                let bx = cx + sx * 2.0;
                let by = cy + sy * 1.8;
                d.poly(
                    &[(bx + sx * 3.2, by), (bx, by), (bx, by + sy * 2.8)],
                    ink,
                    1.25,
                );
            }
        }
    }
}

/// Spectral Jump Speed color: warm yellow at normal speeds, vibrant blue at Lightspeed,
/// curving through luminous aqua/cyan in between so it never passes through neutral gray.
pub(super) fn jump_speed_color(fade: f32, light: bool) -> Ink {
    let speed = (1. - fade).clamp(0., 1.);
    let lightspeed = fade_ms(fade) < 0.5;
    let normal_yellow = if light {
        rgb(198, 146, 24)
    } else {
        GOLD
    };
    let mid_cyan = if light {
        rgb(24, 158, 174)
    } else {
        rgb(96, 236, 214)
    };
    let lightspeed_blue = if light {
        rgb(32, 118, 224)
    } else {
        rgb(86, 178, 255)
    };
    if lightspeed {
        lightspeed_blue
    } else if speed <= 0.45 {
        normal_yellow
    } else if speed <= 0.78 {
        lerp_ink(normal_yellow, mid_cyan, (speed - 0.45) / 0.33)
    } else {
        lerp_ink(mid_cyan, lightspeed_blue, ((speed - 0.78) / 0.22).clamp(0., 1.))
    }
}

/// Space-themed Jump Speed dial with reversed direction:
/// leftmost = 4.00 s slow drift, clockwise = faster, final stop = Lightspeed (instant).
fn jump_speed_dial(d: &mut Draw, r: Rect, fade: f32) {
    use std::f32::consts::FRAC_PI_2;
    let (x, y, w, h) = r;
    let hover = d.is_hovered(r);
    let speed = (1. - fade).clamp(0., 1.);
    let lightspeed = fade_ms(fade) < 0.5;
    let warp_blue = if d.light {
        rgb(32, 118, 224)
    } else {
        rgb(86, 178, 255)
    };
    let accent = jump_speed_color(fade, d.light);

    if hover {
        d.rounded_rect(x, y, w, h, 6., tint(accent, 0.08));
    }

    let radius = (h * 0.5 - 5.).clamp(12., 17.);
    let cx = x + radius + 6.;
    let cy = y + h * 0.5 + 0.5;

    // Luminous aura at Lightspeed or on hover
    if lightspeed {
        d.soft_circle(
            cx,
            cy,
            radius + 8.,
            tint(warp_blue, if d.light { 0.24 } else { 0.36 }),
        );
    } else if hover {
        d.soft_circle(cx, cy, radius + 5., tint(accent, 0.22));
    }

    // Dial housing cap
    let cap = pleasant_ui::theme::KNOB_CAP;
    d.circle(cx, cy, radius - 2.5, cap, true);
    d.circle(
        cx,
        cy,
        radius - 2.5,
        if lightspeed {
            tint(warp_blue, 0.45)
        } else {
            tint(SKY, if d.light { 0.20 } else { 0.18 })
        },
        false,
    );

    // Subtle rim ticks around the 270° sweep; final stop (1.0) gets a glowing Lightspeed diamond
    for i in 0..=8 {
        let t = i as f32 / 8.;
        let (sa, ca) = ((1.5 + 3. * t) * FRAC_PI_2).sin_cos();
        let inner = radius + 1.2;
        let outer = radius
            + if i == 8 {
                4.2
            } else if i == 0 || i == 4 {
                3.2
            } else {
                2.3
            };
        let col = if i == 8 {
            if lightspeed {
                warp_blue
            } else {
                tint(warp_blue, 0.72)
            }
        } else if t <= speed + 0.01 {
            tint(accent, 0.62)
        } else {
            tint(MUTED, 0.42)
        };
        d.line(
            cx + ca * inner,
            cy + sa * inner,
            cx + ca * outer,
            cy + sa * outer,
            col,
            if i == 8 { 1.6 } else { 1.0 },
        );
    }

    // Track arc + active speed arc (leftmost 4.00 s -> clockwise -> rightmost Lightspeed)
    plots::range(d, (cx, cy), radius, 0., 1., tint(LINE, 0.95));
    if speed > 0.002 {
        plots::dial(d, (cx, cy), radius, 0., speed, accent);
    }

    // Last-stop Lightspeed jewel dot at 4:30
    let (ls_s, ls_c) = (4.5 * FRAC_PI_2).sin_cos();
    d.circle(
        cx + ls_c * (radius + 4.4),
        cy + ls_s * (radius + 4.4),
        if lightspeed { 2.1 } else { 1.4 },
        if lightspeed {
            warp_blue
        } else {
            tint(warp_blue, 0.68)
        },
        true,
    );

    // Crisp radial pointer needle
    let (sy, sx) = ((1.5 + 3. * speed) * FRAC_PI_2).sin_cos();
    d.line(
        cx + sx * 2.5,
        cy + sy * 2.5,
        cx + sx * (radius - 2.2),
        cy + sy * (radius - 2.2),
        if lightspeed {
            rgb(235, 250, 255)
        } else {
            accent
        },
        2.0,
    );
    d.circle(cx, cy, 2.2, accent, true);

    // Text column on the right of the dial
    let tx = cx + radius + 11.;
    let avail = (x + w - tx - 8.).max(40.);
    let label_y = y + h * 0.5 - 3.5;
    let value_y = y + h * 0.5 + 11.5;
    d.with_label_font(|d| {
        d.text(tx, label_y, "Jump Speed", 11.5, MUTED);
    });
    let readout = fade_label(fade);
    let fitted = d.fit_text(&readout, avail, 12.).into_owned();
    let val_col = if lightspeed { warp_blue } else { accent };
    d.text(tx, value_y, &fitted, 12., val_col);

    // Tiny subtle warp-streak chevrons when engaged at Lightspeed
    if lightspeed && x + w - (tx + d.text_width(&fitted, 12.)) >= 18. {
        let wx = x + w - 12.;
        let wy = value_y - 4.;
        for dx in [-4.5, 0.] {
            d.poly(
                &[(wx + dx - 2.5, wy - 3.), (wx + dx + 1., wy), (wx + dx - 2.5, wy + 3.)],
                tint(val_col, 0.85),
                1.2,
            );
        }
    }
}

fn lock_button(d: &mut Draw, r: Rect, locked: bool) {
    let (x, y, w, h) = r;
    let hover = d.is_hovered(r);
    let accent = if locked { GOLD } else { MUTED };
    if locked || hover {
        d.rounded_rect(x, y, w, h, 5., tint(accent, if locked { 0.18 } else { 0.10 }));
        d.outline_rounded(
            x + 0.5,
            y + 0.5,
            w - 1.,
            h - 1.,
            4.5,
            tint(accent, if hover { 0.90 } else { 0.65 }),
            1.,
        );
    } else {
        d.rounded_rect(x, y, w, h, 5., tint(PANEL, 0.72));
        d.outline_rounded(x + 0.5, y + 0.5, w - 1., h - 1., 4.5, LINE, 1.);
    }
    let cx = x + w * 0.5;
    let cy = y + h * 0.5 + 1.5;
    let ink = if locked {
        GOLD
    } else if hover {
        TEXT
    } else {
        MUTED
    };
    // Padlock body
    d.rounded_rect(cx - 4.5, cy - 1., 9., 7., 1.8, if locked { ink } else { tint(ink, 0.25) });
    d.outline_rounded(cx - 4.5, cy - 1., 9., 7., 1.8, ink, 1.2);
    // Shackle (closed when locked, lifted slightly open when unlocked)
    let lift = if locked { 0. } else { -1.6 };
    let pts: [(f32, f32); 7] = std::array::from_fn(|i| {
        let a = std::f32::consts::PI * (1. + i as f32 / 6.);
        let sx = cx + a.cos() * 3.1 + if !locked && i >= 5 { 1.1 } else { 0. };
        let sy = cy - 1.2 + lift + a.sin() * 3.8;
        (sx, sy)
    });
    d.poly(&pts, ink, 1.3);
}

fn chip_pill(d: &mut Draw, r: Rect, label: &str, c: Ink, on: bool) {
    let (x, y, w, h) = r;
    let hover = d.is_hovered(r);
    let rad = (h * 0.5).min(12.);
    d.rounded_rect(
        x,
        y,
        w,
        h,
        rad,
        if on {
            tint(c, 0.22)
        } else if hover {
            tint(c, 0.11)
        } else {
            tint(BG, 0.55)
        },
    );
    d.outline_rounded(
        x + 0.5,
        y + 0.5,
        w - 1.,
        h - 1.,
        rad - 0.5,
        if on || hover {
            tint(c, if hover { 0.9 } else { 0.65 })
        } else {
            LINE
        },
        1.,
    );
    d.with_label_font(|d| {
        let fitted = d.fit_text(label, (w - 10.).max(8.), 10.5);
        d.text_centered(
            x + w * 0.5,
            y + h * 0.5 + 3.5,
            &fitted,
            10.5,
            if on || hover { TEXT } else { MUTED },
        );
    });
}

/// Fades a panel's background decoration from solid `PANEL` (`glass = 0`) into a
/// translucent frosted glass surface (`glass = 1`) floating atop the galaxy.
pub(super) fn glass_panel(d: &mut Draw, r: Rect, glass: f32) {
    let g = glass.clamp(0., 1.);
    if g <= 1e-4 {
        d.panel_fill(r, PANEL);
        return;
    }
    use nih_plug_vizia::vizia::vg::{Paint, Path};
    let (x, y, w, h) = r;
    let sx = d.ox + (x + d.offset_x) * d.s;
    let sy = d.oy + y * d.s;
    let sw = w * d.s;
    let sh = h * d.s;
    let rad = pleasant_ui::theme::RADII.panel * d.s;
    let mut path = Path::new();
    path.rounded_rect(sx, sy, sw, sh, rad);

    let solid = d.color(PANEL);
    let (target_top, target_bot) = if d.light {
        (
            d.raw_color(tint(rgb(252, 253, 255), 0.60)),
            d.raw_color(tint(rgb(236, 240, 248), 0.46)),
        )
    } else {
        (
            d.raw_color(tint(rgb(18, 24, 38), 0.50)),
            d.raw_color(tint(rgb(10, 14, 24), 0.38)),
        )
    };
    let body = Paint::linear_gradient(
        sx,
        sy,
        sx,
        sy + sh,
        lerp_ink(solid, target_top, g),
        lerp_ink(solid, target_bot, g),
    );
    d.c.fill_path(&path, &body);

    // Soft top-left specular sheen across the glass surface.
    let sheen_hi = if d.light {
        d.raw_color(tint(rgb(255, 255, 255), 0.32 * g))
    } else {
        d.raw_color(tint(rgb(215, 236, 255), 0.085 * g))
    };
    let sheen = Paint::linear_gradient(
        sx,
        sy,
        sx + sw * 0.55,
        sy + sh * 0.46,
        sheen_hi,
        tint(sheen_hi, 0.),
    );
    d.c.fill_path(&path, &sheen);

    if !d.light {
        // Whisper of cool cosmic reflection along the lower-right glass edge.
        let glow = d.raw_color(tint(SKY, 0.04 * g));
        let lower = Paint::linear_gradient(
            sx + sw,
            sy + sh,
            sx + sw * 0.35,
            sy + sh * 0.62,
            glow,
            tint(glow, 0.),
        );
        d.c.fill_path(&path, &lower);
    }

    // Crisp translucent glass rim border, brighter along the top bevel.
    let mut rim_paint = if d.light {
        Paint::linear_gradient(
            sx,
            sy,
            sx,
            sy + sh,
            d.raw_color(tint(rgb(255, 255, 255), 0.78 * g)),
            d.raw_color(tint(rgb(125, 142, 172), 0.24 * g)),
        )
    } else {
        Paint::linear_gradient_stops(
            sx,
            sy,
            sx,
            sy + sh,
            [
                (0., d.raw_color(tint(rgb(212, 234, 255), 0.24 * g))),
                (0.35, d.raw_color(tint(SKY, 0.11 * g))),
                (1., d.raw_color(tint(rgb(165, 195, 235), 0.07 * g))),
            ],
        )
    };
    rim_paint.set_line_width(d.s);
    d.c.stroke_path(&path, &rim_paint);

    // Subtle top inner specular highlight hairline.
    let mut top_line = Path::new();
    top_line.move_to(sx + rad, sy + d.s);
    top_line.line_to(sx + sw - rad, sy + d.s);
    let hl_mid = if d.light {
        d.raw_color(tint(rgb(255, 255, 255), 0.55 * g))
    } else {
        d.raw_color(tint(rgb(225, 242, 255), 0.16 * g))
    };
    let mut hl_paint = Paint::linear_gradient_stops(
        sx + rad,
        sy + d.s,
        sx + sw - rad,
        sy + d.s,
        [
            (0., tint(hl_mid, 0.)),
            (0.5, hl_mid),
            (1., tint(hl_mid, 0.)),
        ],
    );
    hl_paint.set_line_width(d.s);
    d.c.stroke_path(&top_line, &hl_paint);
}

pub(super) fn button(d: &mut Draw, r: Rect, text: &str, c: Ink, on: bool) {
    button_sized(d, r, text, c, on, 12.);
}

pub(super) fn button_sized(d: &mut Draw, r: Rect, text: &str, c: Ink, on: bool, size: f32) {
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
            y + h / 2. + size / 3.,
            text,
            size,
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
    bar_from(d, r, name, value, 0., n, c);
}

fn bar_from(d: &mut Draw, r: Rect, name: &str, value: &str, start: f32, n: f32, c: Ink) {
    let (x, y, w, h) = r;
    d.with_label_font(|d| d.text(x + 2., y + 15., name, 12., TEXT));
    d.text_right(x + w - 2., y + 15., value, 12., c);
    slider_fill(d, (x + 3., y + h - 8.5, w - 6.), 7.2, start, n, c);
}

pub(super) fn slider_fill(
    d: &mut Draw,
    (x, cy, w): (f32, f32, f32),
    height: f32,
    start: f32,
    end: f32,
    ink: Ink,
) {
    d.square_rect(x, cy - height * 0.5, w, height, LINE);
    meter_fill(d, (x, cy, w), height, start, end, ink);
}

fn meter_fill(
    d: &mut Draw,
    (x, cy, w): (f32, f32, f32),
    height: f32,
    start: f32,
    end: f32,
    ink: Ink,
) {
    let y = cy - height * 0.5;
    let a = start.clamp(0., 1.);
    let b = end.clamp(0., 1.);
    if a != b {
        d.square_rect(x + w * a.min(b), y, w * (b - a).abs(), height, ink);
    }
}

pub(super) fn osc_caption(d: &mut Draw, r: Rect, label: &str, value: &str, ink: Ink) {
    let label_width = d.with_label_font(|d| d.text_width(label, 12.));
    let value_width = d.text_width(value, 11.5);
    let gap = 5.;
    // A signed two-digit pitch can be wider than the default readout.
    let scale = ((r.2 - 2.) / (label_width + gap + value_width)).min(1.);
    let x = r.0 + (r.2 - scale * (label_width + gap + value_width)) * 0.5;
    let y = r.1 + r.3 - 10.;
    d.with_label_font(|d| d.text(x, y, label, 12. * scale, TEXT));
    d.text(x + (label_width + gap) * scale, y, value, 11.5 * scale, ink);
}

pub(super) fn osc_knob_dots(d: &mut Draw, p: &Patch, key: usize, mut r: Rect, cy: f32) {
    // Leave the modulation arc clear even with the live input toolbar above it.
    r.1 = (r.1 + 6.).min(cy - 27.);
    oscillators::route_dots(d, p, key, r, "", 11.5, 0.);
}

pub(super) fn oscillators_route_dots(
    d: &mut Draw,
    p: &Patch,
    key: usize,
    r: Rect,
    label: &str,
    size: f32,
    reserved: f32,
) {
    oscillators::route_dots(d, p, key, r, label, size, reserved);
}

fn labeled_dial(
    d: &mut Draw,
    layout: &KnobLayout,
    label: &str,
    value: &str,
    origin: f32,
    n: f32,
    ink: Ink,
) {
    d.with_label_font(|d| {
        d.text_centered(layout.cx, layout.label_y, label, layout.label_size, TEXT)
    });
    plots::dial(d, (layout.cx, layout.cy), layout.radius, origin, n, ink);
    d.text_centered(
        layout.cx,
        layout.value_y,
        value,
        layout.value_size,
        if d.light { TEXT } else { ink },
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
    labeled_dial(d, layout, label, &value, 0.5, 0.5 + 0.5 * depth, ink);
}

fn envelope_link(d: &mut Draw, r: Rect, amount: f32) {
    let linked = amount > 0.;
    let (cx, cy) = (r.0 + r.2 * 0.5, r.1 + r.3 * 0.5);
    let ink = if linked || d.is_hovered(r) {
        SKY
    } else {
        MUTED
    };
    if linked || d.is_hovered(r) {
        d.panel_fill(r, tint(SKY, 0.08 + amount * 0.09));
    }
    // Two opposing open links, rotated together about the button centre.
    let scale = std::f32::consts::FRAC_1_SQRT_2;
    let point = |u: f32, v: f32| (cx + (u + v) * scale, cy + (v - u) * scale);
    for side in [-1., 1.] {
        let gap = 2.5 - 2. * amount;
        let mut half = [point(side * gap, -3.); 13];
        for (i, p) in half[1..12].iter_mut().enumerate() {
            let angle = (i as f32 / 10. - 0.5) * std::f32::consts::PI;
            *p = point(side * (5.5 + 3. * angle.cos()), 3. * angle.sin());
        }
        half[12] = point(side * gap, 3.);
        d.poly(&half, ink, 1.65);
    }
    if linked {
        d.poly(&[point(-4., 0.), point(4., 0.)], tint(ink, amount), 1.65);
    }
}

fn random_dice(d: &mut Draw, cx: f32, cy: f32, ink: Ink) {
    d.outline_rounded(cx - 5.5, cy - 5.5, 11., 11., 2.5, ink, 1.2);
    for (dx, dy) in [(-2.5, -2.5), (2.5, -2.5), (0., 0.), (-2.5, 2.5), (2.5, 2.5)] {
        d.circle(cx + dx, cy + dy, 0.95, ink, true);
    }
}

fn eco_leaf(d: &mut Draw, on: bool) {
    let green = rgb(47, 211, 124);
    button(d, ECO, "", green, on);
    let ink = if on || d.is_hovered(ECO) { green } else { TEXT };
    let (x, y, w, h) = ECO;
    let point = |u, v| (x + w / 2. + u, y + h / 2. + v);
    let base = point(-5., 5.);
    let tip = point(7., -8.);
    let upper = CubicBezier([base, point(-11., -6.), point(1., -3.), tip]);
    let lower = CubicBezier([tip, point(8., 3.), point(3., 9.), base]);
    let leaf: [_; 25] = std::array::from_fn(|i| {
        if i <= 12 {
            upper.point(i as f32 / 12.)
        } else {
            lower.point((i - 12) as f32 / 12.)
        }
    });
    if on {
        d.fill_poly(&leaf, ink);
    }
    d.poly(&leaf, ink, 1.5);
    d.poly(&[point(-8., 8.), base], ink, 1.6);
    let vein = CubicBezier([base, point(-3., 2.), point(1., 1.), point(4., -3.)]);
    d.stroke_cubic(vein, if on { PANEL } else { ink }, 1.5, false);
}

fn grip(d: &mut Draw, x: f32, y: f32, c: Ink) {
    for j in 0..3 {
        for i in 0..2 {
            d.circle(x + i as f32 * 4., y + j as f32 * 4., 1.1, c, true);
        }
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
        let preset_open = self.page == Page::Library
            || (self.orbit_expanded && self.orbit_panels.presets);
        let preset_hover = d.is_hovered(PRESET);
        if preset_open || preset_hover {
            d.panel_fill(PRESET, PANEL);
        }
        d.offset_x = -LEFT;
        plots::logo(d);
        self.title(d, 58., 28., "TABLEAU", 19., TEXT);
        // Distinct clickable preset pill under the title so opening the browser is unmistakable.
        let chip = (55., 31.5, 152., 20.);
        d.rounded_rect(
            chip.0,
            chip.1,
            chip.2,
            chip.3,
            5.,
            tint(
                AQUA,
                if preset_open {
                    0.18
                } else if preset_hover {
                    0.14
                } else {
                    0.075
                },
            ),
        );
        d.outline_rounded(
            chip.0 + 0.5,
            chip.1 + 0.5,
            chip.2 - 1.,
            chip.3 - 1.,
            4.5,
            tint(
                AQUA,
                if preset_open || preset_hover {
                    0.68
                } else {
                    0.30
                },
            ),
            1.,
        );
        {
            let setup = self.controls.setup.read();
            d.with_label_font(|d| {
                let preset = d.fit_text(&setup.name, 124., 12.5);
                d.text(62., 45., &preset, 12.5, AQUA);
            });
        }
        let cy = 41.5;
        if preset_open {
            d.poly(&[(194., cy + 2.), (198., cy - 2.), (202., cy + 2.)], AQUA, 1.5);
        } else {
            d.poly(&[(194., cy - 2.), (198., cy + 2.), (202., cy - 2.)], AQUA, 1.5);
        }
        d.offset_x = 0.;
        let tabs = TABS.into_iter().map(|(page, name)| (Some(page), name));
        for (i, (page, name)) in tabs.chain([(None, "Inputs")]).enumerate() {
            let r = tab(i);
            let on = if page.is_some() {
                self.page.section_index() == Some(i)
            } else {
                self.page.inputs()
            };
            let mid = r.0 + r.2 * 0.5;
            if d.is_hovered(r) {
                d.panel_fill(r, PANEL);
            }
            if page == Some(Page::Effects) {
                self.effects_tab(d, r, f, name, on);
                continue;
            }
            let font = d.font;
            d.font = self.bold.get();
            let cy = r.1 + r.3 * 0.5;
            d.text_middle(
                mid - 0.5 * d.text_width(name, 14.),
                cy,
                name,
                14.,
                if on { AQUA } else { TEXT },
            );
            d.font = font;
            if on {
                d.rounded_rect(mid - 14., cy + 11., 28., 2., 1., AQUA);
            }
        }
        if let Some(s) = self.source() {
            let name = match s {
                GLIDE_VELOCITY => "Glide",
                GAIN_REDUCTION => "Gain red",
                _ => SOURCES[s],
            };
            let pulse = 0.5 + 0.5 * (self.started.elapsed().as_secs_f32() * 3.8).sin();
            button(d, ROUTING, &format!("{name}   ×"), SOURCE[s], true);
            d.outline_rounded(
                ROUTING.0 - 1.,
                ROUTING.1 - 1.,
                ROUTING.2 + 2.,
                ROUTING.3 + 2.,
                5.5,
                tint(SOURCE[s], 0.35 + 0.55 * pulse),
                1.4 + 0.8 * pulse,
            );
        } else {
            let (x, y, w, h) = OUTPUT_SCOPE;
            let cy = y + h * 0.5;
            d.rounded_rect(x, y, w, h, 7., tint(PANEL, 0.64));
            d.line(x + 6., cy, x + w - 6., cy, tint(AQUA, 0.36), 1.);
            for i in 1..8 {
                let tx = x + 6. + (w - 12.) * i as f32 / 8.;
                let tick = if i == 4 { 11. } else { 3. };
                d.line(tx, cy - tick, tx, cy + tick, tint(MUTED, 0.32), 1.);
            }
            self.stereo_wave(d, (x + 5., y + 2., w - 10., h - 4.), 0.94);
        }
        let (x, y, w, h) = OUTPUT;
        let center = (x + w - 22., y + h * 0.5);
        let (label, text, value, ink) = if let Some(s) = self.source() {
            let depth = p.depth[s][OUT];
            ("Out depth", format!("{:+.0}%", 100. * depth), 0.5 + depth * 0.5, SOURCE[s])
        } else {
            ("Output", readout(OUT, p.knobs[OUT]), p.knobs[OUT], GOLD)
        };
        if d.is_hovered(OUTPUT) {
            d.rounded_rect(x, y, w, h, 7., tint(ink, 0.10));
        }
        d.with_label_font(|d| d.text_centered(x + 36., y + 17., label, 13., TEXT));
        d.text_centered(x + 36., y + 34., &text, 12., ink);
        if self.source().is_some() {
            plots::dial(d, center, 17., 0.5, value, ink);
            d.circle(center.0, center.1 - 12., 1.5, ink, true);
        } else {
            plots::amount_dial(d, center, 17., value, ink);
        }
        d.appearance_button(THEME, appearance);
        d.fullscreen_button(FULLSCREEN, &self.controls.editor);
    }

    fn transfer_curve(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let (x, y, w, h) = TRANSFER;
        let hover = d
            .hover
            .filter(|&(a, b)| point_in_rect(a, b, TRANSFER))
            .map(|(a, _)| knot(a));
        let source = self.source();
        let ink = source.map_or(color(SHAPE), |s| SOURCE[s]);
        d.panel(SHAPER_PANEL, PANEL, LINE);
        self.title(d, x, y - 24., "Waveshaper", 15., ink);
        let status = if let Some(key) = hover {
            let label = source.map_or_else(
                || readout(key, p.knobs[key]),
                |s| format!("{:+.1}%", 100. * p.depth[s][key]),
            );
            format!("{}  {label}", NAMES[key])
        } else if source.is_some() {
            "Point depths".into()
        } else if p.knobs[effect(crate::effects::SHAPER) + crate::effects::POWER] == 0. {
            String::new()
        } else {
            "Stereo insert".into()
        };
        d.text_right(357., y - 24., &status, 11.5, MUTED);
        for (i, name) in SHAPE_PRESETS.into_iter().enumerate() {
            let active = shape_points(i)
                .iter()
                .enumerate()
                .all(|(j, n)| (p.knobs[SHAPE + j] - n).abs() < 1e-5);
            button(d, shape_preset(i), name, ROSE, active);
        }
        plots::grid(d, TRANSFER, 8);
        d.line(x, y + h, x + w, y, tint(MUTED, 0.4), 1.);
        d.line(x, y + h * 0.5, x + w, y + h * 0.5, LINE, 1.5);
        d.line(x + w * 0.5, y, x + w * 0.5, y + h, LINE, 1.5);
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
        // Use the oscillator tab contour for the inside corner above the keys.
        let right = WHEEL_PANEL.0 + WHEEL_PANEL.2;
        let bottom = WHEEL_PANEL.1 + WHEEL_PANEL.3;
        d.fill_rounded_poly(
            &[
                (x, y),
                (x + w, y),
                (x + w, y + h),
                (right, y + h),
                (right, bottom),
                (x, bottom),
            ],
            pleasant_ui::theme::RADII.panel,
            PANEL,
        );
        let library = self.page == Page::Library;
        let transition = self.slide.and_then(|(from, start)| {
            let t = start.elapsed().as_secs_f32();
            ((from == Page::Library) != library && t < pleasant_ui::page_slide::DURATION)
                .then_some(t)
        });
        if let Some(t) = transition {
            let hover = d.hover.take();
            self.modulator_rail(d, p, f);
            d.scissor(x, y, w, h);
            d.offset_x = if library {
                pleasant_ui::page_slide::position(-w, 0., t)
            } else {
                pleasant_ui::page_slide::position(0., -w, t)
            };
            d.panel_fill(MOD_STRIP, PANEL);
            self.library_filters(d);
            d.offset_x = 0.;
            d.reset_scissor();
            d.hover = hover;
        } else if library {
            self.library_filters(d);
        } else {
            self.modulator_rail(d, p, f);
        }
    }

    fn modulator_rail(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let (x, y, w, h) = MOD_STRIP;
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

    fn source_assigned(&self, p: &Patch, s: usize) -> bool {
        p.depth[s]
            .iter()
            .enumerate()
            .any(|(i, v)| !retired(i) && v.abs() > 1e-5)
            || (0..SLOTS.len()).any(|i| self.route(s, i).depth != 0.)
    }

    fn draw_envelope_link(&self, d: &mut Draw, r: Rect, p: &Patch, f: &Frame) {
        let (x, y, w, h) = r;
        let level = f.values[AMP_LINK];
        envelope_link(d, r, level);
        let source = self.source().or_else(|| p.depth.iter().position(|row| row[AMP_LINK].abs() > 1e-5));
        if let Some(s) = source {
            let base = p.knobs[AMP_LINK];
            let end = (base + p.depth[s][AMP_LINK]).clamp(0., 1.);
            let pos = |n: f32| x + 3. + (w - 6.) * n;
            d.line(pos(base), y + h - 2., pos(end), y + h - 2., SOURCE[s], 2.);
            d.circle(pos(level), y + h - 2., 1.8, TEXT, true);
            if self.source().is_some() {
                d.outline_rounded(x, y, w, h, 5., tint(SOURCE[s], 0.8), 1.);
            }
        }
    }

    fn draw_group_header(&self, d: &mut Draw, group: ModGroup, p: &Patch, f: &Frame) {
        let r = group.header_rect();
        let active_source = match self.page {
            Page::Motion(s) if ModGroup::for_source(s) == Some(group) => Some(s),
            _ => None,
        };
        let active = active_source.is_some();
        let hover = d.is_hovered(r);
        let accent = active_source.map_or(
            match group {
                ModGroup::AmpEnvs => SKY,
                ModGroup::Random => LIME,
                ModGroup::Expression => APRICOT,
                _ => AQUA,
            },
            |s| SOURCE[s],
        );
        let text_ink = if active || hover { accent } else { TEXT };
        let cy = r.1 + r.3 * 0.5;
        if group == ModGroup::AmpEnvs {
            self.draw_envelope_link(d, ENV_LINK, p, f);
            d.with_label_font(|d| d.text(r.0 + 6., cy + 4., "Amp envelopes", 12., text_ink));
            let link = f.values[AMP_LINK];
            if (link > 0. && link < 1.)
                || d.is_hovered(ENV_LINK)
                || (active && d.is_hovered(ENV_PAGE_LINK))
            {
                d.text_right(r.0 + r.2 - 6., cy + 4., &format!("{:.0}%", link * 100.), 11., SKY);
            }
        } else if group == ModGroup::Random {
            random_dice(d, r.0 + 8., cy, text_ink);
            d.with_label_font(|d| d.text(r.0 + 20., cy + 4., group.title(), 12., text_ink));
        } else {
            let label = match group {
                ModGroup::Lfos => "LFOs",
                ModGroup::ModEnvs => "Envelopes",
                _ => group.title(),
            };
            d.with_label_font(|d| d.text(r.0 + 4., cy + 4., label, 12., text_ink));
        }
        if hover && group != ModGroup::AmpEnvs {
            chevron(d, r, accent);
        }
    }

    // Assignment dots mark explicit routes. Brightness also counts indirect
    // uses (Via, math, formulas, audio-rate routes and active amp gates).
    pub(super) fn rail_usage(&self, p: &Patch, design: &crate::modulation::Design) -> (u64, u64) {
        let mut assigned = 0;
        let mut used = 0;
        for (s, row) in p.depth.iter().enumerate() {
            let mut route = |code: u8| {
                assigned |= 1u64 << s;
                if code & crate::modulation::MUTE == 0 {
                    used |= 1u64 << s;
                    if (1..=SOURCES.len() as u8).contains(&code) {
                        used |= 1u64 << (code - 1);
                    }
                }
            };
            for (i, &amount) in row.iter().enumerate() {
                if amount.abs() > 1e-5 && !retired(i) {
                    route(design.modifiers.get(s, i));
                }
            }
            for slot in 0..SLOTS.len() {
                let r = self.route(s, slot);
                if r.depth != 0. {
                    route(if r.bypass { crate::modulation::MUTE } else { design.scene_via[s][slot] });
                }
            }
        }
        if self.controls.setup.read().amp_mode != crate::performance::AmpMode::Touch {
            let bypass = design.bypass.sources(self.controls.library.read().bypass);
            for (s, target) in AMP_SOURCES.into_iter().zip(design.amp_routing.targets) {
                if target.audible(p, bypass) {
                    used |= 1u64 << s;
                }
            }
        }
        let used = crate::modulation::ModCache::source_dependencies(design, &p.knobs, used, |key| {
            p.depth.iter().any(|row| row[key].abs() > 1e-5)
        });
        (assigned, used)
    }

    fn sources(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let design = self.controls.view_design();
        let linked = editing_linked(&p.knobs);
        if linked {
            let top = ENV_LINK.1 - 1.;
            let (_, last, _, height) = source(AMP_SOURCES[3]);
            d.panel_fill(
                (RAIL_IN_X - 3., top, RAIL_IN_W + 6., last + height - top + 2.),
                tint(SKY, 0.06),
            );
        }
        for (i, &y) in RAIL_DIVIDERS.iter().enumerate() {
            if linked && matches!(i, 1 | 2) {
                continue;
            }
            d.line(
                MOD_STRIP.0 + 10.,
                y,
                MOD_STRIP.0 + MOD_STRIP.2 - 10.,
                y,
                LINE,
                1.,
            );
        }
        for group in ModGroup::ALL {
            self.draw_group_header(d, group, p, f);
        }
        for (r, page, label) in ROUTE_LINKS {
            button(d, r, label, AQUA, self.page == page);
        }
        let (routes, used) = self.rail_usage(p, &design);
        for (s, &c) in SOURCE.iter().enumerate() {
            if matches!(
                s,
                MOD_WHEEL | PITCH_WHEEL | CHORD_SIZE | CHORD_SPAN | ORBIT_SPEED..=ORBIT_PROXIMITY
            ) {
                continue;
            }
            let r = source(s);
            let (x, y, w, h) = r;
            let manual = (9..=12).contains(&s);
            let random = matches!(s, 7 | 8);
            let hover = d.is_hovered(r)
                && !(manual && d.is_hovered(macro_dial(s - 9)))
                && !(random && d.is_hovered(motion_bar(RANDOM + s - 7)));
            let mod_active = self.source() == Some(s);
            let on = mod_active || self.page == Page::Motion(s);
            let assigned = routes & (1 << s) != 0;
            if mod_active {
                let pulse = 0.5 + 0.5 * (self.started.elapsed().as_secs_f32() * 3.8).sin();
                d.panel_fill(r, tint(c, 0.14 + 0.16 * pulse));
                d.outline_rounded(
                    x - 1.,
                    y - 1.,
                    w + 2.,
                    h + 2.,
                    6.,
                    tint(c, 0.16 + 0.24 * pulse),
                    3.2 + 1.4 * pulse,
                );
                d.outline_rounded(
                    x + 0.5,
                    y + 0.5,
                    w - 1.,
                    h - 1.,
                    5.,
                    tint(c, 0.56 + 0.42 * pulse),
                    1.3 + 0.6 * pulse,
                );
            } else if on || hover {
                d.panel_fill(r, tint(c, if on { 0.15 } else { 0.075 }));
            }
            let envelope = AMP_SOURCES.iter().position(|&id| id == s);
            let mod_env = (17..=20).contains(&s);
            let numbered = manual || is_lfo(s) || envelope.is_some() || mod_env;
            let idle = numbered && !on && !d.is_hovered(r) && used & (1 << s) == 0;
            let ink = if idle {
                MUTED
            } else if on || hover || numbered {
                c
            } else if assigned {
                TEXT
            } else {
                MUTED
            };
            if manual {
                let j = s - 9;
                let dr = macro_dial(j);
                let cx = x + w * 0.5;
                let num = ["1", "2", "3", "4"][j];
                d.with_label_font(|d| d.text_centered(cx, y + 12., num, 11.5, ink));
                if assigned {
                    d.circle(cx - 10., y + 8., 1.8, c, true);
                }
                let center = (dr.0 + dr.2 * 0.5, dr.1 + 16.);
                let n = self.controls.macros[j].amount.value();
                let value = if j >= 2 && design.generators[j - 2].mode != 0 {
                    availability::macro_rate(design.generators[j - 2].sync, n)
                } else {
                    format!("{:.0}%", n * 100.)
                };
                if d.is_hovered(dr) {
                    d.soft_circle(center.0, center.1, 20., tint(c, 0.27));
                }
                plots::amount_dial(d, center, 13., n, if idle { tint(c, 0.75) } else { c });
                let global = self.global(s);
                let live = if f.voices == 0 {
                    0.
                } else if global {
                    f.shared[s]
                } else {
                    f.sources[s]
                };
                if f.voices > 0 && (live - n).abs() > 0.002 {
                    plots::range(d, center, 16.5, n, live, TEXT);
                }
                d.text_centered(center.0, dr.1 + dr.3 - 3., &value, 10.5, ink);
                continue;
            }
            let curve_ink = if idle { tint(c, 0.72) } else { c };
            if let Some(row) = envelope {
                let cy = y + h * 0.5;
                if assigned {
                    d.circle(x + 4., cy, 1.8, c, true);
                }
                let label = amp_label(row, design.amp_routing.targets[row]);
                d.with_label_font(|d| d.text(x + 9., cy + 4., label, 11.5, ink));
                let stages = env_stages(row, &p.knobs);
                plots::env_preview(d, stages, p.knobs[env_edit_key(&p.knobs, ADSR[row]) + 2], curve_ink);
                continue;
            }
            if is_lfo(s) {
                let cy = y + h * 0.5;
                if assigned {
                    d.circle(x + 4., cy, 1.8, c, true);
                }
                d.with_label_font(|d| d.text(x + 9., cy + 4., SOURCES[s], 11.5, ink));
                let lfo = if s < 2 {
                    &design.lfos[s]
                } else {
                    &design.curves.shapes[s - 15]
                };
                plots::low_freq(
                    d,
                    s,
                    rail_preview(r),
                    f,
                    curve_ink,
                    self.global(s),
                    lfo,
                );
                continue;
            }
            if mod_env {
                let cy = y + h * 0.5;
                if assigned {
                    d.circle(x + 4., cy, 1.8, c, true);
                }
                d.with_label_font(|d| d.text(x + 9., cy + 4., SOURCES[s], 11.5, ink));
                let lfo = &design.curves.shapes[s - 15];
                plots::curve_env_preview(
                    d,
                    s,
                    rail_preview(r),
                    f,
                    curve_ink,
                    self.global(s),
                    lfo,
                );
                continue;
            }
            let global = self.global(s);
            let live = if matches!(s, MAIN_MOD | AUX_MOD | GAIN_REDUCTION) {
                f.shared[s]
            } else if f.voices == 0 {
                0.
            } else if global {
                f.shared[s]
            } else {
                f.sources[s]
            };
            if random {
                let k = RANDOM + s - 7;
                let (left, top, width, bh) = motion_bar(k);
                let name = if s == 7 { "Hold" } else { "Smooth" };
                if assigned {
                    d.circle(x + 3.5, y + 8.5, 1.8, c, true);
                }
                d.with_label_font(|d| d.text(x + 8., y + 12., name, 11.5, ink));
                let (zero, value, label, bar_ink) = if let Some(src) = self.source() {
                    let n = p.depth[src][k];
                    (
                        0.5,
                        0.5 + n * 0.5,
                        format!("{:+.0}%", 100. * n),
                        SOURCE[src],
                    )
                } else {
                    (
                        0.,
                        p.knobs[k],
                        readout(k, p.knobs[k]),
                        if hover || d.is_hovered(motion_bar(k)) {
                            c
                        } else {
                            MUTED
                        },
                    )
                };
                d.text_right(x + w - 10., y + 12., &label, 10., bar_ink);
                d.circle(
                    x + w - 4.,
                    y + 8.5,
                    2.2,
                    tint(c, 0.25 + 0.75 * (0.5 + 0.5 * live).clamp(0., 1.)),
                    true,
                );
                slider_fill(d, (left, top + bh * 0.5, width), 5., zero, value, bar_ink);
                continue;
            }
            let input_feature_name = |bus: usize, prefix: &str| {
                let feat = match design.input.buses[bus].feature {
                    crate::input::FeatureMode::Envelope => "Env",
                    crate::input::FeatureMode::Transient => "Trans",
                    crate::input::FeatureMode::Brightness => "Bright",
                    crate::input::FeatureMode::Pitch => "Pitch",
                    crate::input::FeatureMode::Width => "Width",
                };
                format!("{prefix} {feat}")
            };
            let dynamic_name;
            let name = match s {
                KEY_SOURCE => "Key",
                STRIKE_SOURCE => "Strike",
                MAIN_MOD => {
                    dynamic_name = input_feature_name(0, "Main");
                    &dynamic_name
                }
                AUX_MOD => {
                    dynamic_name = input_feature_name(1, "Aux");
                    &dynamic_name
                }
                GAIN_REDUCTION => "Gain red",
                GLIDE_VELOCITY => "Glide",
                _ => SOURCES[s],
            };
            if assigned {
                d.circle(x + 4., y + 8., 1.8, c, true);
            }
            d.with_label_font(|d| {
                let available = w - 12.;
                let label = pressure_label(d, name, available, 11.5);
                let fitted = d.fit_text(label, available, 11.5);
                d.text(x + 9., y + 12., &fitted, 11.5, ink);
            });
            let (left, width, cy) = (x + 8., w - 14., y + h - 3.);
            if bipolar_source(s) {
                meter_fill(d, (left, cy, width), 2.8, 0.5, 0.5 + 0.5 * live, c);
            } else {
                meter_fill(d, (left, cy, width), 2.8, 0., live, c);
            }
        }
    }

    fn knobs(&self, d: &mut Draw, p: &Patch, f: &Frame, page: Page) {
        let drop = destination(self.hovered());
        let bypass = self.controls.library.read().bypass;
        let engines = self.engines();
        let view = self.view_state();
        let dimmed = d.dimmed;
        knobs_for_view(page, engines, view, |key, r, label| {
            let owner = POSITIONS
                .iter()
                .position(|&pos| (pos + 1..=pos + 4).contains(&key));
            let engine = matches!(page, Page::Oscillators(_));
            d.dimmed = dimmed
                || match (owner, page) {
                    (Some(j), _) | (_, Page::Oscillators(j)) => bypass[j],
                    (_, Page::Unison(j)) => bypass[j],
                    (None, Page::OscMod(_)) => {
                        let osc = DRIVES
                            .iter()
                            .position(|&dr| key == dr || key == dr + 1)
                            .unwrap_or(0);
                        bypass[osc]
                    }
                    _ => false,
                };
            let state = self.knob_state(key);
            if let Page::Unison(_) = page {
                if point_in_rect(r.0, r.1, SPREAD_PANEL) {
                    return; // Spread rows draw their own depth and amount bars.
                }
            }
            if matches!(page, Page::Motion(_)) && key == 241 {
                return; // Source envelopes header draws Amp timing spread inline.
            }
            state.draw(d, |d| {
                if let Some(pad) = pads::Pad::triangle(key, r) {
                    self.draw_pad(d, p, f, pad);
                    return;
                }
                if let Some(j) = WAVE_X.iter().position(|&i| key == i) {
                    self.draw_pad(d, p, f, pads::Pad::wave(j));
                    return;
                }
                if STAGES.contains(&key) {
                    self.osc_dial(d, p, f, key, r, label);
                    return;
                }
                if let Some((style, bipolar_track, compact)) =
                    self.track_for_knob(page, engines, key, p, f)
                {
                    if compact {
                        self.draw_compact_track(d, p, f, key, r, label, style, bipolar_track);
                    } else {
                        self.draw_track_cell(d, p, f, key, r, label, style, bipolar_track);
                    }
                    return;
                }
                if OSC_SYMMETRY.contains(&key)
                    || OSC_TRACK.contains(&key)
                    || POSITIONS.contains(&key)
                {
                    self.osc_slider(d, p, f, key, r, label);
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
                let c = color(key);
                let key = env_edit_key(&p.knobs, key);
                let n = p.knobs[key];
                let paired = owner.is_some() && self.source().is_none();
                if paired {
                    layout.cy = osc_control_y(r);
                } else if owner.is_some() {
                    layout.label_y = r.1 + 12.;
                    layout.cy = r.1 + r.3 * 0.5;
                    layout.value_y = r.1 + r.3 - 4.;
                } else if key == AUX && matches!(page, Page::Noise(_)) {
                    layout.radius = 30.;
                    layout.cy = r.1 + r.3 * 0.5 + 2.;
                    layout.label_y = r.1 + 16.;
                    layout.value_y = r.1 + r.3 - 10.;
                }
                if self.source().is_none() && matches!(key, 3 | 8 | 45) {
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
                } else {
                    let origin = if bipolar(key) { 0.5 } else { 0. };
                    if paired {
                        plots::dial(d, (layout.cx, layout.cy), layout.radius, origin, n, c);
                        osc_caption(d, r, label, &display, if d.light { TEXT } else { c });
                    } else {
                        labeled_dial(d, &layout, label, &display, origin, n, c);
                    }
                    if !state.blocked() {
                        draw_knob_coupling(d, f, key, layout.cx, layout.cy, layout.radius, n);
                    }
                }
                // Keep assignment colours and live modulation legible on grey controls.
                d.dimmed = dimmed;
                let mut last = None;
                let mut dot = 0.;
                for (s, &accent) in SOURCE.iter().enumerate() {
                    if editing.is_none() && p.depth[s][key].abs() > 1e-5 {
                        last = Some(s);
                        if !engine {
                            d.circle(
                                center.0 + 28. + (dot / 30.0_f32).floor() * 5.,
                                center.1 - 12. + dot % 30.,
                                2.3,
                                accent,
                                true,
                            );
                        }
                        dot += 6.;
                    }
                }
                if last.is_some() && engine {
                    osc_knob_dots(d, p, key, r, layout.cy);
                }
                if let Some(s) = self.source().or(last) {
                    let depth = p.depth[s][key];
                    if depth.abs() > 1e-5 {
                        let (start, end) = if bipolar_source(s) {
                            (n - depth, n + depth)
                        } else {
                            (n, n + depth)
                        };
                        plots::range(d, center, 22.5, start, end, tint(SOURCE[s], 0.78));
                    }
                    if f.voices > 0 && (last.is_some() || depth.abs() > 1e-5) {
                        plots::range(d, center, 22.5, n, f.values[key], TEXT);
                    }
                }
            });
        });
        d.dimmed = dimmed;
    }

    pub(super) fn active_adjustment(&self) -> Option<Value> {
        match self.drag {
            Some(Drag::Adjust {
                key, started: true, ..
            }) => Some(key),
            None => {
                let (key, when) = self.recent_scroll?;
                if when.elapsed().as_millis() >= 350 {
                    return None;
                }
                self.animating.set(true);
                Some(key)
            }
            _ => None,
        }
    }

    pub(super) fn capture_scene_rows(&self) -> [SceneRowSnapshot; SLOTS.len()] {
        let bank = self.controls.bank.read();
        let frame = *self.monitor.frame.read();
        let p = self.display_patch(&frame);
        let isolated = self.controls.solo_in(&bank);
        let cue = isolated.map_or_else(|| self.cue(), |i| FIRST + i);
        let weights = self.controls.scene_weights(&bank, &p, frame.orbit, frame.note as u8);
        let amounts = self.scene_weights(&bank, &p, &frame);
        let editing = self.source();
        std::array::from_fn(|i| {
            let slot = bank.slots[i].as_ref();
            let occupied = slot.is_some();
            let mut dots = Vec::new();
            let mut shown = None;
            if occupied && isolated.is_none() {
                for (s, &ink) in SOURCE.iter().enumerate() {
                    let route = self.route(s, i);
                    if route.depth == 0. || editing.is_some_and(|e| e != s) {
                        continue;
                    }
                    if editing.is_none() {
                        dots.push((ink, route.bypass));
                    }
                    if route.active() {
                        shown = Some(s);
                    }
                }
            }
            let range = if occupied && isolated.is_none() {
                editing.or(shown).and_then(|s| {
                    let route = self.route(s, i);
                    route.active().then(|| {
                        let low = if route.bipolar {
                            weights[i] - route.depth
                        } else {
                            weights[i]
                        };
                        (low, weights[i] + route.depth, SOURCE[s])
                    })
                })
            } else {
                None
            };
            SceneRowSnapshot {
                occupied,
                name: slot.map_or_else(String::new, |v| v.name.clone()),
                on: cue == i + FIRST && occupied,
                amount: amounts[i],
                solo: isolated == Some(i),
                isolated: isolated.is_some(),
                dots,
                range,
            }
        })
    }

    pub(super) fn start_scene_swap(
        &self,
        mut before: [SceneRowSnapshot; SLOTS.len()],
        incoming_occupied: [bool; SLOTS.len()],
    ) {
        let mut active = self.scene_swap.borrow_mut();
        if let Some(prev) = active.as_ref() {
            let elapsed = prev.elapsed();
            for (i, slot) in before.iter_mut().enumerate() {
                if prev.still_showing_outgoing(i, elapsed) {
                    *slot = prev.outgoing(i).clone();
                }
            }
        }
        let seq = self.scene_swap_seq.get().wrapping_add(1);
        self.scene_swap_seq.set(seq);
        let nanos = self.started.elapsed().as_nanos() as u64;
        let seed = seq.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ nanos;
        *active = SceneSwap::start(before, incoming_occupied, seed);
        if active.is_some() {
            self.animating.set(true);
        }
    }

    fn paint_scene_snapshot(&self, d: &mut Draw, i: usize, snap: &SceneRowSnapshot, fitted_name: &str) {
        let c = SCENE[i];
        let r = row(i);
        let (x, y, _, _) = r;
        let cy = y + r.3 * 0.5;
        if !snap.occupied {
            let px = scene_name(i).0 + 6.;
            d.line(px - 6., cy, px + 6., cy, MUTED, 1.6);
            d.line(px, cy - 6., px, cy + 6., MUTED, 1.6);
            return;
        }
        if snap.on {
            d.panel_fill(r, tint(c, 0.11));
            d.rounded_rect(x + 1., y + 4., 3., 38., 1.5, c);
        }
        let (nx, _, _, _) = scene_name(i);
        let prev = d.font;
        d.font = self.bold.get();
        d.text(nx, cy + 4., fitted_name, 13., c);
        d.font = prev;

        let record = arm(i);
        d.circle(record.0 + record.2 * 0.5, cy, 4., MUTED, false);
        quiet(d, solo(i), "S", GOLD, snap.solo);

        if snap.isolated {
            return;
        }
        let mut dot = 0.;
        for &(ink, bypass) in &snap.dots {
            d.circle(
                nx + 2. + dot,
                cy + 11.,
                1.35,
                if bypass { MUTED } else { ink },
                true,
            );
            dot += 3.5;
        }
        let track = (nx, cy + 16., scene_name(i).2);
        meter_fill(d, track, 2., 0., snap.amount, c);
        if let Some((low, high, ink)) = snap.range {
            meter_fill(d, (nx, cy + 19., track.2), 1.5, low, high, ink);
        }
    }

    #[expect(clippy::too_many_arguments)]
    fn paint_scene_row(
        &self,
        d: &mut Draw,
        i: usize,
        bank: &Bank,
        p: &Patch,
        f: &Frame,
        isolated: Option<usize>,
        cue: usize,
        weights: &crate::morph::Weights,
        amounts: &crate::morph::Weights,
        adjusting: Option<Value>,
        fitted_name: Option<&str>,
    ) {
        let c = SCENE[i];
        let r = row(i);
        let (x, y, _, _) = r;
        let slot = bank.slots[i].as_ref();
        let empty = slot.is_none();
        let armed = self.armed == Some(i);
        let on = cue == i + FIRST && !empty;
        let moving = isolated.is_none() && f.modulating && f.voices > 0;
        let current = amounts[i];
        let cy = y + r.3 * 0.5;
        if empty && !armed {
            let hover = d.is_hovered(r);
            if hover {
                d.panel_fill(r, tint(c, 0.07));
            }
            let ink = if hover { c } else { MUTED };
            let px = scene_name(i).0 + 6.;
            d.line(px - 6., cy, px + 6., cy, ink, 1.6);
            d.line(px, cy - 6., px, cy + 6., ink, 1.6);
            return;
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
        let name = slot.map_or("New", |v| v.name.as_str());
        let (nx, _, width, _) = scene_name(i);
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
            let readout = if let Some(s) = self.source().filter(|_| !empty && isolated.is_none()) {
                let depth = inspector::dragged_depth(self, Value::SceneDepth(s, i))
                    .unwrap_or_else(|| self.route(s, i).depth);
                Some((format!("{:+.1}%", depth * 100.), SOURCE[s]))
            } else if adjusting == Some(Value::Morph(i)) {
                let amount = match self.drag {
                    Some(Drag::Adjust { n, .. }) => n,
                    _ => self.controls.morph[i].amount.value(),
                };
                Some((format!("{:.0}%", amount * 100.), c))
            } else {
                None
            };
            if let Some((value, ink)) = readout {
                let title = d.fit_text(name, width - 62., 13.);
                d.text(nx, cy + 4., &title, 13., c);
                d.text_right(nx + width, cy + 4., &value, 12., ink);
            } else if let Some(title) = fitted_name {
                d.text(nx, cy + 4., title, 13., c);
            } else {
                let title = d.fit_text(name, width, 13.);
                d.text(nx, cy + 4., &title, 13., c);
            }
            d.font = prev;
        }
        if armed {
            let count = bank
                .scene(i)
                .or(self.armed_from.as_deref())
                .map_or(0, |base| p.scene_changes(base));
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
            if hover {
                d.panel_fill(record, tint(ROSE, 0.18));
            }
            d.circle(
                record.0 + record.2 * 0.5,
                cy,
                if hover { 5. } else { 4. },
                if hover { ROSE } else { MUTED },
                hover,
            );
            if self.armed.is_none() {
                quiet(d, solo(i), "S", GOLD, isolated == Some(i));
            }
        }
        if empty {
            return;
        }
        if isolated.is_some() || self.rename.as_ref().is_some_and(|r| r.slot == i) {
            return;
        }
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
                    nx + 2. + dot,
                    cy + 11.,
                    1.35,
                    if r.bypass { MUTED } else { ink },
                    true,
                );
                dot += 3.5;
            }
            if r.active() {
                shown = Some(s);
                poly |= r.per_note;
            }
        }
        if let Some(Drag::Route(s)) = self.drag {
            let preview =
                matches!(self.preview(),Some(Preview::Scene(src,slot,_)) if (src,slot)==(s,i));
            d.outline_rounded(x + 1., y + 1., r.2 - 2., r.3 - 2., 5.,
                tint(SOURCE[s], if preview { 1. } else { 0.32 }), if preview { 2. } else { 1. });
        }
        let track = (nx, cy + 16., width);
        meter_fill(d, track, 2., 0., current, c);
        let range = (nx, cy + 19., width);
        if let Some(s) = editing.or(shown) {
            let r = self.route(s, i);
            if r.active() {
                let low = if r.bipolar {
                    weights[i] - r.depth
                } else {
                    weights[i]
                };
                meter_fill(d, range, 1.5, low, weights[i] + r.depth, SOURCE[s]);
            }
        }
        if moving && shown.is_some() {
            if poly {
                let (lo, hi) = f.dots[..f.voices]
                    .iter()
                    .fold((current, current), |(lo, hi), voice| {
                        (lo.min(voice[i]), hi.max(voice[i]))
                    });
                meter_fill(d, track, 2., lo, hi, tint(c, 0.8));
            }
            meter_fill(d, track, 2., weights[i], current, TEXT);
        }
    }

    fn scenes(&self, d: &mut Draw, p: &Patch, f: &Frame, glass: f32) {
        glass_panel(d, SIDE, glass);
        let bank = self.controls.bank.read();
        let isolated = self.controls.solo_in(&bank);
        let cue = isolated.map_or_else(|| self.cue(), |i| FIRST + i);
        let weights = self.controls.scene_weights(&bank, p, f.orbit, f.note as u8);
        let amounts = self.scene_weights(&bank, p, f);
        let adjusting = self.active_adjustment();
        if let Some(i) = isolated.filter(|_| self.armed.is_none()) {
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
        } else if self.browsing_galaxy() {
            let setup = self.controls.setup.read();
            let galaxy = self.galaxy.borrow();
            let prev = d.font;
            d.font = self.bold.get();
            let name = d.fit_text(&setup.name, 154., 15.);
            d.text(901., 82., &name, 15., AQUA);
            d.font = prev;
            let (label, color) = self.source().map_or_else(
                || (galaxy.patch_bank.as_ref().map_or("Current patch", library::PresetBank::label), MUTED),
                |s| ("DEPTH", SOURCE[s]),
            );
            let origin = d.fit_text(label, 154., 12.);
            d.text(901., 98., &origin, 12., color);
            button(d, CANCEL, "Live", AQUA, cue == LIVE);
        } else {
            self.title(d, 901., 91., "Scenes", 16., TEXT);
            button(d, LIVE_BUTTON, "Live", AQUA, cue == LIVE);
            if let Some(s) = self.source() {
                d.text_right(1127., 90., "DEPTH", 11., SOURCE[s]);
            }
        }
        let swap_elapsed = {
            let mut swap = self.scene_swap.borrow_mut();
            if let Some(active) = swap.as_ref() {
                let elapsed = active.elapsed();
                if active.is_finished_at(elapsed) {
                    *swap = None;
                    None
                } else {
                    self.animating.set(true);
                    Some(elapsed)
                }
            } else {
                None
            }
        };
        let swap_ref = self.scene_swap.borrow();
        for i in 0..SCENE.len() {
            let row_frame = swap_elapsed
                .and_then(|elapsed| swap_ref.as_ref()?.row_frame_at(i, elapsed));
            if let Some(frame) = row_frame {
                let r = row(i);
                d.scissor(SIDE.0 + 2., r.1 - 1., SIDE.2 - 4., r.3 + 2.);
                if let Some(out) = frame.outgoing {
                    if let Some(snap) = swap_ref.as_ref().map(|s| s.outgoing(i)) {
                        let fitted = if snap.occupied {
                            let prev = d.font;
                            d.font = self.bold.get();
                            let text = d.fit_text(&snap.name, scene_name(i).2, 13.).into_owned();
                            d.font = prev;
                            text
                        } else {
                            String::new()
                        };
                        scene_swap::draw_horizontal_blur(d, out, |d| {
                            self.paint_scene_snapshot(d, i, snap, &fitted);
                        });
                    }
                }
                if let Some(inc) = frame.incoming {
                    let fitted = {
                        let prev = d.font;
                        d.font = self.bold.get();
                        let name = bank.slots[i].as_ref().map_or("New", |v| v.name.as_str());
                        let text = d.fit_text(name, scene_name(i).2, 13.).into_owned();
                        d.font = prev;
                        text
                    };
                    scene_swap::draw_horizontal_blur(d, inc, |d| {
                        self.paint_scene_row(
                            d,
                            i,
                            &bank,
                            p,
                            f,
                            isolated,
                            cue,
                            &weights,
                            &amounts,
                            adjusting,
                            Some(&fitted),
                        );
                    });
                }
                d.reset_scissor();
            } else {
                self.paint_scene_row(
                    d, i, &bank, p, f, isolated, cue, &weights, &amounts, adjusting, None,
                );
            }
        }
        self.orbit(d, p, &bank, amounts, f);
        let fade = self.controls.fade.value();
        jump_speed_dial(d, FADE, fade);
    }

    fn orbit_setting(&self, d: &mut Draw, p: &Patch, key: usize, label: &str, c: Ink) {
        self.knob_state(key).draw(d, |d| {
            let r = self.orbit_field(key);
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

    fn orbit_motion_chips(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        const LABELS: [&str; 6] = ["Speed", "Accel", "Dir X", "Dir Y", "Curve", "Prox"];
        for (i, (&s, &label)) in ORBIT_MOTION_SOURCES.iter().zip(&LABELS).enumerate() {
            let r = orbit_motion_chip(i, false);
            let (x, y, w, h) = r;
            let c = SOURCE[s];
            let on = self.source() == Some(s);
            let hover = d.is_hovered(r);
            let assigned = self.source_assigned(p, s);
            let live = if f.voices == 0 {
                f.shared[s]
            } else {
                f.sources[s]
            };
            let pulse = 0.5 + 0.5 * (self.started.elapsed().as_secs_f32() * 3.8).sin();
            d.panel(
                r,
                PANEL,
                if on {
                    tint(c, 0.55 + 0.45 * pulse)
                } else if hover {
                    tint(c, 0.7)
                } else {
                    LINE
                },
            );
            if on {
                d.panel_fill(r, tint(c, 0.14 + 0.15 * pulse));
                d.outline_rounded(
                    x - 0.5,
                    y - 0.5,
                    w + 1.,
                    h + 1.,
                    5.5,
                    tint(c, 0.35 + 0.55 * pulse),
                    1.5 + 0.7 * pulse,
                );
            } else if hover {
                d.panel_fill(r, tint(c, 0.08));
            }
            if assigned {
                d.circle(x + 6., y + 9., 1.8, c, true);
            }
            d.with_label_font(|d| {
                d.text_centered(
                    x + w * 0.5,
                    y + 13.,
                    label,
                    10.5,
                    if on || hover || assigned { c } else { TEXT },
                );
            });
            let (left, bw, cy) = (x + 6., w - 12., y + h - 4.5);
            if bipolar_source(s) {
                slider_fill(
                    d,
                    (left, cy, bw),
                    2.4,
                    0.5,
                    0.5 + 0.5 * live.clamp(-1., 1.),
                    c,
                );
                d.square_rect(left + 0.5 * bw - 0.5, cy - 2., 1., 4., MUTED);
            } else {
                d.rounded_rect(left, cy - 1.2, bw, 2.4, 1.2, LINE);
                let fill = live.clamp(0., 1.);
                if fill > 0. {
                    d.rounded_rect(left, cy - 1.2, bw * fill, 2.4, 1.2, c);
                }
            }
        }
    }

    fn orbit_options(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let c = color(ORBIT);
        let pad = self.controls.design.read().pad;
        let locks = *self.controls.orbit_locks.read();
        let (x, y, w, h) = ORBIT_MENU;
        d.panel_fill((x - 3., y - 2., w + 6., h + 7.), tint(BG, 0.60));
        d.panel(ORBIT_MENU, PANEL, LINE);
        self.title(d, x + 14., y + 30., "Orbit", 15., c);
        lock_button(d, ORBIT_MENU_LATCH_LOCK, locks.mouse_latch);
        lock_button(d, ORBIT_MENU_LOCK, locks.orbit_playback);
        self.state(Hit::OrbitButton(3))
            .draw(d, |d| button(d, panel_button(3), "Reset", ROSE, false));
        for (key, label) in
            ORBIT_OPTIONS
                .into_iter()
                .zip(["Playback", "Speed", "Jitter", "Note offset"])
        {
            self.orbit_setting(d, p, key, label, c);
        }
        self.state(Hit::OrbitButton(7)).draw(d, |d| {
            button(d, panel_button(7), "Per voice", c, pad.per_voice);
        });
        self.state(Hit::OrbitButton(6)).draw(d, |d| {
            button(d, panel_button(8), "Close loop", c, pad.closed);
        });
        self.orbit_motion_chips(d, p, f);
    }

    fn orbit(
        &self,
        d: &mut Draw,
        p: &Patch,
        bank: &Bank,
        amounts: crate::morph::Weights,
        f: &Frame,
    ) {
        let c = color(ORBIT);
        let pad = self.controls.design.read().pad;
        self.title(d, 901., 353., "Orbit", 14., c);
        let recording = matches!(self.drag, Some(Drag::Graph(9)));
        let rec_pulse = 0.55 + 0.45 * (self.started.elapsed().as_secs_f32() * 5.2).sin();
        self.state(Hit::OrbitButton(0)).draw(d, |d| {
            let r = panel_button(0);
            let cx = r.0 + r.2 * 0.5;
            let cy = r.1 + r.3 * 0.5;
            button(d, r, "", ROSE, self.record_path);
            if self.record_path {
                if recording {
                    d.soft_circle(cx, cy, 9.5, tint(ROSE, 0.55));
                } else {
                    d.circle(cx, cy, 7.2, tint(ROSE, 0.45 + 0.5 * rec_pulse), false);
                }
            }
            d.circle(
                cx,
                cy,
                4.2,
                if self.record_path && !recording {
                    tint(ROSE, 0.55 + 0.45 * rec_pulse)
                } else {
                    ROSE
                },
                true,
            );
        });
        self.state(Hit::OrbitButton(1)).draw(d, |d| {
            let r = panel_button(1);
            let x = r.0 + r.2 * 0.5;
            let y = r.1 + r.3 * 0.5;
            let playing = !pad.paused && crate::studio::pick(p.knobs[199], 6) != 0;
            button(d, r, "", c, playing);
            let ink = if playing || d.is_hovered(r) { c } else { TEXT };
            if playing {
                for dx in [-3.5, 1.] {
                    d.rect(x + dx, y - 4.5, 2.5, 9., ink);
                }
            } else {
                d.fill_poly(&[(x - 3., y - 5.), (x + 5., y), (x - 3., y + 5.)], ink);
            }
        });
        self.state(Hit::OrbitButton(6)).draw(d, |d| {
            let r = panel_button(6);
            let cx = r.0 + r.2 * 0.5;
            let cy = r.1 + r.3 * 0.5;
            button(d, r, "", c, pad.closed);
            let ink = if pad.closed || d.is_hovered(r) { c } else { TEXT };
            if pad.closed {
                d.circle(cx, cy, 5.2, ink, false);
                d.circle(cx + 5.2, cy, 1.8, ink, true);
            } else {
                let pts: [_; 13] = std::array::from_fn(|i| {
                    let a = 0.55 + (std::f32::consts::TAU - 1.1) * i as f32 / 12.;
                    (cx + a.cos() * 5.2, cy + a.sin() * 5.2)
                });
                d.poly(&pts, ink, 1.4);
                d.circle(pts[0].0, pts[0].1, 1.5, ink, true);
                d.circle(pts[12].0, pts[12].1, 1.5, ink, true);
            }
        });
        let latch = self.orbit_latch();
        let locks = *self.controls.orbit_locks.read();
        self.state(Hit::OrbitButton(4)).draw(d, |d| {
            let r = panel_button(4);
            button(d, r, "", c, latch);
            d.touch_icon(
                r.0 + r.2 * 0.5,
                r.1 + r.3 * 0.5,
                if latch { c } else { TEXT },
            );
            if locks.mouse_latch {
                d.circle(r.0 + r.2 - 4., r.1 + 4., 2.2, GOLD, true);
            }
        });
        let r = panel_button(2);
        button(d, r, "", c, self.orbit_menu);
        for dx in [-5., 0., 5.] {
            d.circle(
                r.0 + r.2 * 0.5 + dx,
                r.1 + r.3 * 0.5,
                1.5,
                if self.orbit_menu { c } else { TEXT },
                true,
            );
        }
        if locks.orbit_playback {
            d.circle(r.0 + r.2 - 4., r.1 + 4., 2.2, GOLD, true);
        }
        self.orbit_plot(d, p, bank, amounts, f, ORBIT_HIT, ORBIT_GRAPH);
    }

    fn orbit_cockpit(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        #[cfg(all(test, target_os = "macos"))]
        if self.orbit_study == Some(galaxy::study::View::Design) {
            return;
        }
        galaxy::workspace::controls(self, d, p, f);
    }

    fn draw_galaxy_drag_orb(&self, d: &mut Draw) {
        let Some(Drag::GalaxyToKey {
            bank_index,
            start,
            dragged: true,
            ..
        }) = self.drag
        else {
            return;
        };
        let Some((hx, hy)) = self.hover else {
            return;
        };
        let Some(bank) = self.browser.banks.get(bank_index) else {
            return;
        };
        let galaxy_ref = self.galaxy.borrow();
        let Some(prof) = galaxy_ref.galaxy_profile(bank) else {
            return;
        };
        let col = prof.primary_hue;
        let mid = ((start.0 + hx) * 0.5, (start.1 + hy) * 0.5 - 24.);
        let pts = [start, mid, (hx, hy)];
        d.poly(&pts, tint(col, 0.45), 1.6);
        galaxy::draw_procedural_galaxy_orb(
            d,
            hx,
            hy,
            24.,
            prof,
            self.started.elapsed().as_secs_f32(),
            d.light,
            0.95,
            true,
            true,
        );
    }

    #[expect(clippy::too_many_arguments)]
    fn orbit_galaxy_backdrop(
        &self,
        d: &mut Draw,
        p: &Patch,
        bank: &Bank,
        amounts: crate::morph::Weights,
        f: &Frame,
        fraction: f32,
        window: Rect,
        pointer: Option<(f32, f32)>,
    ) {
        let c = color(ORBIT);
        let browsing = self.browsing_galaxy();
        let bounds = self.orbit_panels.sky_bounds(browsing);
        let expanded_visible = fraction > 1e-4;
        let show_axes = expanded_visible
            && self.source().is_some()
            && wide_graph() == self.orbit_graph()
            && !self.orbit_panels.atlas
            && !self.orbit_panels.clear
            && self.controls.solo().is_none();
        let gravity = self.controls.weights();
        let design = self.controls.design.read().pad;
        let live_xy = if f.voices > 0 || f.moving {
            f.orbit_xy
        } else {
            design.xy(&p.knobs, f.orbit, f.note as u8)
        };
        let preset_name = self.controls.setup.read().name.clone();
        let (preset_tags, _) = self.browser.meta_for(&preset_name);
        let orbit_state = self.state(Hit::OrbitPad);
        let (hovered_neighbor, hovered_planet, hovered_atlas) = if expanded_visible {
            self.ensure_galaxy_neighbors();
            let interactive_hover = if orbit_state.blocked() && !browsing { None } else { d.hover };
            let in_open_sky = interactive_hover
                .filter(|&(x, y)| point_in_rect(x, y, bounds))
                .and_then(|(x, y)| Some((x, y, self.hit_at(x, y)?)))
                .filter(|&(_, _, hit)| matches!(hit,
                    Hit::AtlasGalaxy(_) | Hit::Solo(_) | Hit::GalaxyPreset(_)
                        | Hit::OrbitPad | Hit::GalaxySpace
                ));
            if self.orbit_panels.atlas {
                let ha = match in_open_sky {
                    Some((_, _, Hit::AtlasGalaxy(i))) => Some(i),
                    _ => None,
                };
                (None, None, ha)
            } else {
                let hovered_neighbor = match in_open_sky {
                    Some((_, _, Hit::GalaxyPreset(i))) => Some((i, 1.)),
                    Some((x, y, Hit::OrbitPad | Hit::GalaxySpace))
                        if browsing || self.source().is_none() && !self.record_path =>
                    {
                        self.galaxy.borrow().neighbor_hover(bounds, x, y)
                            .filter(|&(_, k)| k < 1.)
                    }
                    _ => None,
                };
                let hovered_planet = if !browsing && hovered_neighbor.is_none() {
                    in_open_sky.and_then(|(hx, hy, _)| {
                        if self.controls.solo().is_some() {
                            match self.galaxy.borrow().targets.hit(hx, hy, false) {
                                Some(Hit::Solo(i)) => Some(i),
                                _ => None,
                            }
                        } else {
                            self.galaxy
                                .borrow()
                                .near_planet_3d(bounds, &design, bank, &gravity, &amounts, hx, hy)
                        }
                    })
                } else {
                    None
                };
                (hovered_neighbor, hovered_planet, None)
            }
        } else {
            (None, None, None)
        };
        let locked = self.orbit_expanded
            && (self.orbit_tracking || matches!(self.drag, Some(Drag::GalaxyCamera { .. })));
        let axes_rects = show_axes.then(|| [self.orbit_field(196), self.orbit_field(197)]);
        let scope = self.scope.borrow();
        let mut galaxy_state = self.galaxy.borrow_mut();
        if galaxy_state.step_camera_anim() {
            self.animating.set(true);
        }
        galaxy_state.update_parallax(window, pointer, locked);
        let mut invader = self.invader.borrow_mut();
        let solo = self.controls.solo_in(bank);
        let render_planets = expanded_visible && !self.orbit_panels.atlas;
        #[cfg(all(test, target_os = "macos"))]
        let render_planets = render_planets && self.orbit_study.is_none();
        // Keep lightweight planet overview skins warm for the small Orbit editor plot too.
        let update_skins = render_planets || (!expanded_visible && !self.orbit_panels.atlas);
        #[cfg(all(test, target_os = "macos"))]
        let update_skins = update_skins && self.orbit_study.is_none();
        if update_skins {
            let active_key = self
                .browser
                .selected
                .as_deref()
                .map(str::to_owned)
                .unwrap_or_else(|| self.controls.setup.read().name.clone());
            let acoustic = self.browser.acoustic_for(&active_key);
            galaxy_state.update_planets(d, bank, &self.controls, solo, acoustic);
        }
        let adjusting = match self.drag {
            Some(Drag::Adjust {
                key: Value::Morph(i) | Value::SceneDepth(_, i),
                ..
            }) => Some(i),
            _ => d
                .hover
                .and_then(|(x, y)| match galaxy_state.targets.hit(x, y, true) {
                    Some(Hit::Cue(c)) if c >= FIRST => Some(c - FIRST),
                    _ => None,
                }),
        };
        #[cfg(all(test, target_os = "macos"))]
        let adjusting = if self.orbit_study == Some(galaxy::study::View::Morph) {
            Some(1)
        } else {
            adjusting
        };
        let record_state = if matches!(self.drag, Some(Drag::Graph(9))) {
            Some(galaxy::RecordVisual::Recording(
                self.record_start.map_or(0., |s| s.elapsed().as_secs_f32()),
            ))
        } else if self.record_path {
            Some(galaxy::RecordVisual::Armed)
        } else {
            None
        };
        let hover_orbit_uv = if matches!(record_state, Some(galaxy::RecordVisual::Armed)) {
            pointer
                .and_then(|(hx, hy)| galaxy_state.active_camera().unproject_ecliptic(bounds, hx, hy))
                .map(|uv| [uv[0].clamp(0., 1.), uv[1].clamp(0., 1.)])
        } else {
            None
        };
        let ghost_orbit_xy = if design.is_path_playing(&p.knobs) && !design.paused {
            let orbit_head = design.xy(&p.knobs, f.orbit, f.note as u8);
            let sep = (orbit_head[0] - live_xy[0]).hypot(orbit_head[1] - live_xy[1]);
            (self.orbit_manual_override || sep > 0.025).then_some(orbit_head)
        } else {
            None
        };
        let render_input = galaxy::GalaxyRenderInput {
            #[cfg(all(test, target_os = "macos"))]
            study: self.orbit_study,
            canvas: window,
            bounds,
            hud: galaxy::workspace::Hud {
                panels: self.orbit_panels,
                cue: self.cue(),
                adjusting,
            },
            solo,
            galaxy_alpha: fraction.clamp(0., 1.),
            browsing: galaxy_state.outside_bank,
            solar_alpha: if browsing { 1. } else { orbit_state.alpha() },
            atlas_mode: self.orbit_panels.atlas,
            active_bank: &self.browser.bank,
            hovered_atlas,
            dragging_bank: match self.drag {
                Some(Drag::GalaxyToKey {
                    bank_index,
                    dragged: true,
                    source: events::GalaxyDragSource::Atlas,
                    ..
                }) => Some(bank_index),
                _ => None,
            },
            patch: p,
            bank,
            pad: design,
            gravity,
            amounts,
            frame: f,
            live_xy,
            time: self.started.elapsed().as_secs_f32(),
            preset_name: &preset_name,
            preset_tags,
            hovered_neighbor,
            hovered_planet,
            axes_rects,
            scope_wave: &scope.wave,
            scope_opacity: scope.opacity,
            bold_font: self.bold.get(),
            record_state,
            hover_orbit_uv,
            ghost_orbit_xy,
        };
        #[cfg(all(test, target_os = "macos"))]
        let render_input = galaxy::study::freeze(render_input);
        galaxy::draw_expanded_galaxy(d, &mut galaxy_state, &mut invader, &render_input, |d| {
            self.effects_backdrop(d, f);
        });
        drop(invader);
        drop(galaxy_state);
        drop(scope);
        if show_axes {
            let prev = d.alpha_mul;
            d.alpha_mul = prev * fraction.clamp(0., 1.);
            self.orbit_setting(d, p, 196, "X", c);
            self.orbit_setting(d, p, 197, "Y", c);
            d.alpha_mul = prev;
        }
    }

    fn orbit_plot(
        &self,
        d: &mut Draw,
        p: &Patch,
        bank: &Bank,
        amounts: crate::morph::Weights,
        f: &Frame,
        bounds: Rect,
        graph: Rect,
    ) {
        let c = color(ORBIT);
        let screen = |v| orbit_screen(graph, v);
        let pad = bounds;
        // Cosmic shorthand backdrop matching the expanded Orbit aesthetic.
        let (sx, sy) = (d.ox + (pad.0 + d.offset_x) * d.s, d.oy + pad.1 * d.s);
        let (sw, sh) = (pad.2 * d.s, pad.3 * d.s);
        let mut bg_path = nih_plug_vizia::vizia::vg::Path::new();
        bg_path.rounded_rect(sx, sy, sw, sh, 6. * d.s);
        let bg_paint = if d.light {
            nih_plug_vizia::vizia::vg::Paint::radial_gradient_stops(
                sx + sw * 0.5,
                sy + sh * 0.5,
                sw * 0.08,
                sw * 0.72,
                [
                    (0., d.raw_color(rgb(236, 240, 248))),
                    (1., d.raw_color(rgb(220, 226, 238))),
                ],
            )
        } else {
            nih_plug_vizia::vizia::vg::Paint::radial_gradient_stops(
                sx + sw * 0.5,
                sy + sh * 0.5,
                sw * 0.06,
                sw * 0.74,
                [
                    (0., d.raw_color(rgb(14, 20, 38))),
                    (0.58, d.raw_color(rgb(8, 12, 24))),
                    (1., d.raw_color(rgb(4, 6, 14))),
                ],
            )
        };
        d.c.fill_path(&bg_path, &bg_paint);
        self.stereo_wave(d, pad, 0.15);
        let show_axes = self.source().is_some() && graph == self.orbit_graph();
        let gravity = self.controls.weights();
        self.state(Hit::OrbitPad).draw(d, |d| {
            let design = self.controls.design.read().pad;
            let (cx, cy) = screen([0.5, 0.5]);
            let nodes = design.nodes.map(screen);
            d.scissor(pad.0, pad.1, pad.2, pad.3);
            // Subtle deep-sky specks and astrolabe ecliptic ring.
            let star_col = if d.light {
                rgb(78, 96, 128)
            } else {
                rgb(168, 204, 246)
            };
            for i in 0..18u32 {
                let fx = ((i.wrapping_mul(73) ^ 19) % 100) as f32 / 100.;
                let fy = ((i.wrapping_mul(41) ^ 53) % 100) as f32 / 100.;
                let sr = if i % 5 == 0 { 1.15 } else { 0.7 };
                d.circle(
                    pad.0 + 8. + fx * (pad.2 - 16.),
                    pad.1 + 8. + fy * (pad.3 - 16.),
                    sr,
                    tint(star_col, if d.light { 0.16 } else { 0.24 }),
                    true,
                );
            }
            let astro_r = graph.2 * 0.48;
            let grid_ink = if d.light {
                rgb(92, 108, 134)
            } else {
                rgb(120, 174, 224)
            };
            d.circle(cx, cy, astro_r, tint(grid_ink, 0.18), false);
            d.circle(cx, cy, astro_r * 0.52, tint(grid_ink, 0.10), false);
            for k in 0..12 {
                let a = (k as f32 / 12.) * std::f32::consts::TAU;
                let major = k % 3 == 0;
                let r0 = astro_r - if major { 4. } else { 2. };
                let r1 = astro_r + if major { 3.5 } else { 2. };
                d.line(
                    cx + a.cos() * r0,
                    cy + a.sin() * r0,
                    cx + a.cos() * r1,
                    cy + a.sin() * r1,
                    tint(grid_ink, if major { 0.34 } else { 0.18 }),
                    1.,
                );
            }
            // Central star beacon (rest origin).
            d.soft_circle(cx, cy, 10., tint(GOLD, if d.light { 0.16 } else { 0.26 }));
            d.circle(cx, cy, 3.6, tint(GOLD, 0.45), false);
            d.circle(cx, cy, 1.7, if d.light { GOLD } else { rgb(255, 248, 224) }, true);

            let field_r = crate::studio::GRAVITY_RADIUS * graph.2;
            for (i, scene) in bank.slots.iter().enumerate() {
                if scene.is_some() && !design.disabled[i] {
                    let (x, y) = nodes[i];
                    let g = gravity[i];
                    let alpha = 0.08 + 0.16 * g + 0.12 * amounts[i];
                    d.circle(x, y, field_r, tint(SCENE[i], alpha), false);
                    if g > 0.01 || amounts[i] > 0.02 {
                        d.soft_circle(
                            x,
                            y,
                            field_r * (0.34 + 0.44 * g.max(amounts[i])),
                            tint(SCENE[i], 0.07 + 0.10 * g.max(amounts[i])),
                        );
                    }
                }
            }
            let segs = design.segment_count();
            if segs > 0 {
                let mut curve = Vec::with_capacity(segs * 8 + 1);
                for seg in 0..segs {
                    for step in 0..8 {
                        let u = step as f32 / 8.;
                        curve.push(screen(design.eval_segment(seg, u)));
                    }
                }
                curve.push(screen(design.eval_segment(segs - 1, 1.)));
                d.poly(&curve, tint(c, 0.24), 4.2);
                d.poly(&curve, tint(c, 0.88), 1.65);
                for v in design.path.iter().take(design.count as usize) {
                    let (x, y) = screen(*v);
                    d.circle(x, y, 1.6, c, true);
                }
            }
            let axes = show_axes.then(|| [self.orbit_field(196), self.orbit_field(197)]);
            let mut labels = orbit::Labels::new(pad, nodes, axes);
            let font = d.font;
            d.font = self.bold.get();
            let size = if bounds == WIDE_ORBIT { 16. } else { 13.5 };
            let galaxy_ref = self.galaxy.borrow();
            for (i, scene) in bank.slots.iter().enumerate() {
                let (x, y) = nodes[i];
                let enabled = scene.is_some() && !design.disabled[i];
                let ink = if enabled { SCENE[i] } else { MUTED };
                let r = if enabled { 5.8 + amounts[i] * 3.8 } else { 4.2 };
                if enabled {
                    d.soft_circle(x, y, r * 2.4, tint(ink, 0.24 + 0.24 * amounts[i]));
                    if let Some((img, _)) = galaxy_ref.planet_overview(i) {
                        let (px, py) = (d.ox + (x + d.offset_x) * d.s, d.oy + y * d.s);
                        let sr = r * d.s;
                        let mut pth = nih_plug_vizia::vizia::vg::Path::new();
                        pth.circle(px, py, sr);
                        d.c.fill_path(
                            &pth,
                            &nih_plug_vizia::vizia::vg::Paint::image(
                                img,
                                px - sr,
                                py - sr,
                                sr * 2.,
                                sr * 2.,
                                0.,
                                d.alpha_mul,
                            ),
                        );
                        d.circle(x, y, r, tint(ink, 0.55), false);
                    } else {
                        d.circle(x, y, r, ink, true);
                        d.circle(x - r * 0.28, y - r * 0.28, r * 0.42, tint(rgb(255, 255, 255), 0.45), true);
                    }
                } else {
                    d.circle(x, y, r, tint(MUTED, 0.16), true);
                    d.circle(x, y, r, tint(MUTED, 0.55), false);
                }
                if let Some(slot) = scene {
                    if let Some(Preview::Scene(s, target, _)) = self.preview() {
                        if target == i {
                            d.circle(x, y, r + 3., SOURCE[s], false);
                        }
                    }
                    let width = d.text_width(&slot.name, size);
                    let (left, top, w, h) = labels.place(i, width, size);
                    if width <= w {
                        d.text_middle(left, top + h * 0.5, &slot.name, size, ink);
                    } else {
                        let name = d.fit_text(&slot.name, w, size);
                        d.text_middle(left, top + h * 0.5, &name, size, ink);
                    }
                }
            }
            drop(galaxy_ref);
            d.font = font;
            if f.voices > 1 && (design.per_voice || p.knobs[201] > 0.) {
                for &vxy in &f.orbit_dots[..f.voices] {
                    let (vx, vy) = screen(vxy);
                    d.soft_circle(vx, vy, 6., tint(c, 0.32));
                    d.circle(vx, vy, 2.8, tint(c, 0.85), true);
                }
            }
            let live_xy = if f.voices > 0 || f.moving {
                f.orbit_xy
            } else {
                design.xy(&p.knobs, f.orbit, f.note as u8)
            };
            if design.is_path_playing(&p.knobs) && !design.paused {
                let orbit_head = design.xy(&p.knobs, f.orbit, f.note as u8);
                let sep = (orbit_head[0] - live_xy[0]).hypot(orbit_head[1] - live_xy[1]);
                if self.orbit_manual_override || sep > 0.025 {
                    let (gx, gy) = screen(orbit_head);
                    let (lx, ly) = screen(live_xy);
                    d.line(lx, ly, gx, gy, tint(c, 0.36), 1.1);
                    d.circle(gx, gy, 5.5, tint(c, 0.68), false);
                    d.circle(gx, gy, 2., tint(c, 0.8), true);
                }
            }
            // Luminous listener probe matching expanded Orbit.
            let (x, y) = screen(live_xy);
            d.soft_circle(x, y, 11., tint(AQUA, if d.light { 0.20 } else { 0.38 }));
            d.circle(x, y, 6.8, tint(TEXT, 0.65), false);
            d.circle(x, y, 3.2, TEXT, true);
            if self.record_path || matches!(self.drag, Some(Drag::Graph(9))) {
                let recording = matches!(self.drag, Some(Drag::Graph(9)));
                let pulse = 0.55 + 0.45 * (self.started.elapsed().as_secs_f32() * 5.2).sin();
                let a = if recording { 0.90 } else { 0.36 + 0.44 * pulse };
                d.outline_rounded(
                    pad.0 + 1.,
                    pad.1 + 1.,
                    pad.2 - 2.,
                    pad.3 - 2.,
                    5.,
                    tint(ROSE, a),
                    1.5,
                );
                let badge = if recording {
                    let secs = self
                        .record_start
                        .map_or(0., |s| s.elapsed().as_secs_f32());
                    format!("REC {secs:.1}s")
                } else {
                    "REC ARM".to_owned()
                };
                let bw = d.text_width(&badge, 10.) + 18.;
                let (bx, by, bh) = (pad.0 + 6., pad.1 + 6., 18.);
                d.rounded_rect(bx, by, bw, bh, 9., tint(BG, 0.88));
                d.outline_rounded(bx, by, bw, bh, 9., tint(ROSE, a), 1.);
                d.circle(
                    bx + 8.,
                    by + bh * 0.5,
                    2.8,
                    tint(ROSE, if recording { 1. } else { 0.35 + 0.65 * pulse }),
                    true,
                );
                d.text_middle(bx + 14., by + bh * 0.5, &badge, 10., ROSE);
                if !recording {
                    if let Some((hx, hy)) = self.hover.filter(|&(hx, hy)| point_in_rect(hx, hy, pad)) {
                        d.circle(hx, hy, 8., tint(ROSE, 0.45 + 0.35 * pulse), false);
                        d.circle(hx, hy, 2., ROSE, true);
                    }
                }
            }
            let active_planets =
                std::array::from_fn(|i| bank.slots[i].is_some() && !design.disabled[i]);
            let mut invader = self.invader.borrow_mut();
            invader.step(&design.nodes, &active_planets);
            invader.draw(d, graph);
            d.reset_scissor();
        });
        if show_axes {
            self.orbit_setting(d, p, 196, "X", c);
            self.orbit_setting(d, p, 197, "Y", c);
        }
    }

    fn cable(&self, d: &mut Draw) {
        let (Some(Drag::Route(s)), Some((x, y))) = (self.drag, self.hover) else {
            return;
        };
        let (sx, sy, w, h) = if let Some(r) = self.input_cable.filter(|_| self.page.inputs()) {
            r
        } else if matches!(s, MOD_WHEEL | PITCH_WHEEL | CHORD_SIZE | CHORD_SPAN) {
            source(s)
        } else if (ORBIT_SPEED..=ORBIT_PROXIMITY).contains(&s) {
            orbit_motion_chip(s - ORBIT_SPEED, !self.compact_orbit())
        } else if self.page == Page::Library {
            PRESET
        } else if self.inspector.open {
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
        // Always originate cleanly from the right edge of the source item.
        let start = (sx + w - 4., sy + h * 0.5);
        let dx = x - start.0;
        let dy = y - start.1;
        let (c1, c2) = if dx >= 0. {
            // Forward S-curve to targets to the right of the source's right edge.
            let bend = if dx < 44. {
                (0.42 * dx.hypot(dy)).clamp(16., 64.)
            } else {
                (0.42 * dx).clamp(32., 185.)
            };
            ((start.0 + bend, start.1), (x - bend, y))
        } else {
            // Cursor is to the left of the source's right edge (e.g. just below & left):
            // exit to the right, arc smoothly around outside the source item, and approach
            // the cursor horizontally from the right with zero self-overlap.
            let out = (24. + (-dx) * 0.14).clamp(24., 66.);
            let clear_y = if dy.abs() < h * 0.65 {
                if dy >= 0. {
                    sy + h + 14.
                } else {
                    sy - 14.
                }
            } else {
                y
            };
            let turn_x = start.0 + out;
            let approach_x = (x + out * 0.55).min(turn_x);
            ((turn_x, start.1), (approach_x, clear_y))
        };
        let curve = CubicBezier([start, c1, c2, (x, y)]);
        d.stroke_cubic(curve, tint(SOURCE[s], 0.2), 7., false);
        d.stroke_cubic(curve, SOURCE[s], 2., false);
        d.circle(x, y, 5., SOURCE[s], true);
    }

    fn pane(&self, d: &mut Draw, p: &Patch, f: &Frame, current: Page) {
        match current {
            Page::Noise(osc) | Page::OscMod(osc) | Page::Resonance(osc) | Page::Unison(osc) | Page::Oscillators(osc) => {
                self.osc_overview(current, d, p, f);
                let dimmed = d.dimmed;
                if let Some(active) = current.detail() {
                    self.accordion(d, p, f, osc, active);
                } else if matches!(current, Page::Noise(_)) {
                    d.dimmed |= self.controls.design.read().bypass.noise;
                    self.noise(d, p, f);
                    self.knobs(d, p, f, current);
                } else if matches!(current, Page::Resonance(_)) {
                    d.dimmed |= self.controls.design.read().bypass.resonance;
                    self.resonance(d, f);
                    self.knobs(d, p, f, current);
                } else {
                    self.osc_modulation(d, p, f);
                    self.knobs(d, p, f, current);
                }
                d.dimmed = dimmed;
                return;
            }
            Page::Filters => self.filters(d, p, f),
            Page::Paths => self.paths(d, p, f),
            Page::Library => {
                self.library_page(d);
                self.settings_panel(d, p, f);
            }
            Page::Effects => self.effects(d, p, f),
            Page::Orbit => return,
            Page::Motion(s) => self.motion(d, p, f, s),
            Page::Active => self.active_routes(d, p),
            Page::Matrix => self.draw_matrix(d, p, f),
        }
        self.knobs(d, p, f, current);
    }
    pub(super) fn paint(
        &self,
        d: &mut Draw,
        p: &Patch,
        f: &Frame,
        appearance: &str,
        window: Rect,
    ) {
        let pointer = d.hover;
        if self.menu.is_some()
            || self.group_menu
            || self.response.is_some()
            || self.capture.is_some()
            || self.browser.tag_editor.is_some()
        {
            d.hover = None;
        }
        let menu_hover = d.hover;
        if self.orbit_menu && d.is_hovered(ORBIT_MENU) {
            d.hover = None;
        }
        let motion = self.slide.and_then(|(from, start)| {
            let elapsed = start.elapsed().as_secs_f32();
            (elapsed < pleasant_ui::page_slide::DURATION).then_some((from, elapsed))
        });
        let _fading = self.scope.borrow_mut().update(&self.monitor, f);
        // The full-window galaxy background animates continuously (glacial elastic parallax,
        // twinkling starfield, and drifting nebulae).
        self.animating.set(true);
        let fraction = self.orbit_fraction();
        {
            let bank = self.controls.bank.read();
            let amounts = self.scene_weights(&bank, p, f);
            self.orbit_galaxy_backdrop(d, p, &bank, amounts, f, fraction, window, pointer);
        }
        self.header(d, p, f, appearance);
        let docked = self.browsing_galaxy() && !self.orbit_panels.clear;
        if fraction < 1. {
            let prev_alpha = d.alpha_mul;
            d.alpha_mul = prev_alpha * (1. - fraction).clamp(0., 1.);
            if let Some((from, elapsed)) = motion {
                let travel = if from.section_index() < self.page.section_index() {
                    874.
                } else {
                    -874.
                };
                let entry = pleasant_ui::page_slide::position(travel, 0., elapsed);
                d.scissor(14., 62., 862., 592.);
                let hover = d.hover.take();
                for (page, offset) in [(from, entry - travel), (self.page, entry)] {
                    d.offset_x = offset;
                    self.pane(d, p, f, page);
                }
                d.offset_x = 0.;
                d.hover = hover;
                d.reset_scissor();
            } else {
                self.pane(d, p, f, self.page);
            }
            self.rail(d, p, f);
            if !docked {
                self.scenes(d, p, f, fraction);
            }
            d.alpha_mul = prev_alpha;
        }
        if docked {
            self.scenes(d, p, f, fraction * 0.65);
        }
        if fraction > 1e-4 {
            let prev_alpha = d.alpha_mul;
            d.alpha_mul = prev_alpha * fraction.clamp(0., 1.);
            self.orbit_cockpit(d, p, f);
            d.alpha_mul = prev_alpha;
        }
        if self.orbit_menu {
            d.hover = menu_hover;
            self.orbit_options(d, p, f);
        }
        if motion.is_none()
            && fraction == 0.
            && self
                .page
                .detail()
                .is_none_or(|part| self.detail_shares(part) == part.shares())
        {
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
        if !self.orbit_expanded {
            self.performance_wheels(d, p, f);
        }
        self.keyboard_with_spectrum(d, p, f.rate);
        self.chord_bracket(d, f.chord);
        self.cable(d);
        self.draw_galaxy_drag_orb(d);
        self.state(Hit::History(false))
            .draw(d, |d| button(d, UNDO, "Undo", AQUA, false));
        self.state(Hit::History(true))
            .draw(d, |d| button(d, REDO, "Redo", IRIS, false));
        eco_leaf(d, self.controls.design.read().eco);
        let (x, y, w, h) = SETTINGS_COG;
        let (cx, cy) = (x + w / 2., y + h / 2.);
        let active = self.page == Page::Library;
        button(d, SETTINGS_COG, "", AQUA, active);
        let ink = if active || d.is_hovered(SETTINGS_COG) {
            AQUA
        } else {
            TEXT
        };
        let teeth: [_; 32] = std::array::from_fn(|i| {
            let angle = i as f32 * std::f32::consts::TAU / 32.;
            let radius = if i % 4 < 2 { 9. } else { 6.5 };
            (cx + radius * angle.cos(), cy + radius * angle.sin())
        });
        d.fill_poly(&teeth, ink);
        d.circle(cx, cy, 3.5, PANEL, true);
        let end = if self.back.is_empty() {
            UNDO.0
        } else {
            button(d, BACK, "‹  Back", AQUA, false);
            BACK.0
        };
        let tooltip = self.tooltip();
        #[cfg(all(test, target_os = "macos"))]
        let tooltip = self.orbit_study.filter(|v| v.is_mockup())
            .map_or(tooltip, |v| v.help().to_owned());
        d.bottom_tooltip(
            (20. - LEFT, 724., end - 25. + LEFT, 40.),
            &tooltip,
            MUTED,
        );
        if let Some(menu) = &self.menu {
            d.hover = pointer;
            menu.draw(d, &p.knobs);
        }
        if let Some(editor) = &self.response {
            d.hover = pointer;
            editor.draw(self, d);
        }
        if let Some(take) = &self.capture {
            d.hover = pointer;
            take.draw(self, d);
        }
        if let Some(editor) = &self.browser.tag_editor {
            d.hover = pointer;
            self.draw_tag_editor(d, editor);
        }
    }
}

impl Surface {
    fn track_for_knob(
        &self,
        page: Page,
        engines: [Kind; 3],
        key: usize,
        p: &Patch,
        f: &Frame,
    ) -> Option<(tracks::Track, bool, bool)> {
        use tracks::Track;
        match page {
            Page::Oscillators(j) => {
                let u = stack(j);
                let kind = engines[j];
                if key == u {
                    return Some((
                        Track::VoicesFan {
                            count: self.effective_voices(j, &f.values),
                        },
                        false,
                        true,
                    ));
                }
                if key == u + 1 {
                    return Some((Track::DetuneFan, false, true));
                }
                if key == u + 2 {
                    return Some((Track::Stereo, false, true));
                }
                if kind == Kind::Table {
                    if key == u + 3 {
                        return Some((Track::HarmonicsSkyline, false, true));
                    }
                    if key == u + 4 {
                        return Some((Track::Phase, false, true));
                    }
                }
                if kind == Kind::Noise {
                    if key == POSITIONS[j] {
                        return Some((Track::NoiseColorTilt, true, false));
                    }
                    if key == u + 3 {
                        return Some((Track::Stereo, false, false));
                    }
                    if key == u + 4 {
                        return Some((Track::NoiseDensity, false, false));
                    }
                }
                if kind == Kind::Dsf {
                    if key == POSITIONS[j] {
                        return Some((Track::SpectralTilt, false, false));
                    }
                    if key == u + 3 {
                        return Some((Track::HarmonicsSkyline, false, false));
                    }
                    if key == u + 4 {
                        return Some((Track::SpectralTilt, false, false));
                    }
                }
                if let Some((owner, n)) = engine_control(key) {
                    if owner == j {
                        return Some(match n {
                            0 | 1 => (Track::Time, false, true),
                            2 => (Track::PlaybackToggle, false, false),
                            3 => (Track::CloudMorph, false, false),
                            4 => (Track::Time, false, false),
                            5 => (Track::GrainSize, false, false),
                            6 => (Track::GrainDensity, false, false),
                            7 => (Track::ScatterDots, false, false),
                            8 => (Track::DetuneFan, false, false),
                            9 => (Track::Stereo, false, false),
                            10 => (Track::ReverseSplit, false, false),
                            11 => (Track::GrainWindow, false, false),
                            12 => (Track::FreezeLock, false, false),
                            13 => (Track::PitchRuler, true, false),
                            14 => (Track::PartialsHorizon, false, false),
                            15 => (Track::StretchAccordion, true, false),
                            16 => (Track::OddBiasWave, false, false),
                            17 => (Track::RollOffDynamic, false, false),
                            18 => (Track::Phase, false, false),
                            19 => (Track::FadeRibbons, false, false),
                            20 => (Track::InharmonicBeat, false, false),
                            21 => (Track::SpectralTilt, true, false),
                            22 => (Track::Time, false, false),
                            23 => (Track::ScanRate, true, false),
                            24 => (Track::BlurPeaks, false, false),
                            25 => (Track::HarmonicsSkyline, false, false),
                            26 => (Track::TransientSpike, false, false),
                            _ => (Track::FormantShift, true, false),
                        });
                    }
                }
                None
            }
            Page::Unison(j) => {
                if key == LOWER[j][1] || key == UPPER[j][1] {
                    return Some((Track::WaveMorph, false, true));
                }
                if key == LOWER[j][2] {
                    return Some((Track::ShiftRuler { upper: false }, false, true));
                }
                if key == UPPER[j][2] {
                    return Some((Track::ShiftRuler { upper: true }, false, true));
                }
                let [depth, scatter, _, phase, _, _, rate] = VARIATION[j];
                if key == depth {
                    return Some((Track::DriftDiverge, false, false));
                }
                if key == rate {
                    return Some((Track::Rate, false, false));
                }
                if key == scatter {
                    return Some((Track::ScatterDots, false, false));
                }
                if key == phase {
                    return Some((Track::FreePhase, false, false));
                }
                None
            }
            Page::Resonance(_) => match key {
                226 => Some((Track::StrikeImpulse, false, false)),
                237 => Some((Track::MalletHardness, false, false)),
                227 => Some((Track::BowFriction, false, false)),
                BODY_FEEDBACK => Some((Track::Feedback, false, false)),
                231 => Some((Track::PitchRuler, true, false)),
                233 => Some((Track::StiffnessWispBlock, false, false)),
                236 => Some((Track::PartialsHorizon, false, false)),
                235 => Some((Track::PickupNode, false, false)),
                228 => Some((Track::Decay, false, false)),
                229 => Some((Track::CutHigh, false, false)),
                BODY_FREQ_DAMP => Some((Track::CutHigh, false, false)),
                BODY_REL_DAMP => Some((Track::Decay, false, false)),
                232 => Some((Track::SpectralTilt, false, false)),
                BODY_B_TUNE => Some((Track::PitchRuler, true, false)),
                BODY_COUPLING => Some((Track::Feedback, false, false)),
                BODY_COUPLING_PRESS => Some((Track::Mix, false, false)),
                224 => Some((Track::Mix, false, false)),
                _ => None,
            },
            Page::Filters => match key {
                k if k == PATHS + 1 => Some((Track::Stereo, false, false)),
                k if k == PATHS + 2 => Some((Track::CrossfeedX, false, false)),
                k if k == PATHS + 3 => Some((
                    Track::ShaperCurve {
                        shape: crate::studio::pick(
                            p.knobs[PATHS + 4],
                            crate::studio::MEMORYLESS_SHAPES,
                        ),
                    },
                    false,
                    false,
                )),
                k if k == PATHS + 5 => Some((Track::CutLow, false, false)),
                _ => None,
            },
            Page::Paths => {
                let (_, col) = eq_parameter(key)?;
                match col {
                    0 => Some((Track::Level, true, false)),
                    1 => Some((Track::Frequency, false, false)),
                    2 => Some((Track::Level, true, false)),
                    3 => Some((Track::Q, false, false)),
                    4 => Some((Track::Level, true, false)),
                    5 => Some((Track::Mix, false, false)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn resonance(&self, d: &mut Draw, f: &Frame) {
        let k = &f.values;
        let c = color(BODY);
        self.title(d, 288., 103., "Resonance", 15., c);
        let design = self.controls.view_design();
        let lib = self.controls.view_library();
        let cue = self.controls.solo().map_or(0, |s| FIRST + s);
        let profile = lib.body_at(cue);
        let has_profile = profile.is_some();
        button(d, BODY_CAPTURE_BTN, "Capture", c, false);
        button(
            d,
            BODY_CLEAR_BTN,
            "Clear",
            if has_profile { c } else { MUTED },
            false,
        );
        let topology = design.body_topology;
        choices::select(
            d,
            BODY_TOPOLOGY,
            topology.label(),
            c,
            topology != crate::studio::BodyTopology::Single,
        );
        let place = design.body_place;
        choices::select(
            d,
            BODY_PLACE,
            place.label(),
            c,
            place != crate::studio::BodyPlace::PostFilters,
        );
        let total_modes = 4 + crate::studio::pick(
            if design.eco {
                k[236].min(0.28)
            } else {
                k[236]
            },
            29,
        );
        let (raw_a, modes_b) = topology.split_budget(total_modes);
        let modes_a = profile.map_or(raw_a, |p| raw_a.min(p.mode_count));
        let count_label = if modes_b == 0 {
            format!("{modes_a} modes")
        } else {
            format!("{modes_a}+{modes_b} modes")
        };
        d.text(372., 103., &count_label, 11.5, c);
        self.knob_state(236).draw(d, |d| {
            let (x, y, w, h) = BODY_GRAPH;
            let base_y = y + h;
            let pad = 12.;
            let span = w - 2. * pad;
            let max_ln = 32f32.ln();
            d.line(x, base_y, x + w, base_y, LINE, 1.);
            for oct in [1f32, 2., 4., 8., 16., 32.] {
                let tx = x + pad + span * (oct.ln() / max_ln);
                d.line(tx, y + 6., tx, base_y, tint(LINE, 0.45), 1.);
            }
            for i in 0..modes_a {
                let m = crate::studio::body_mode_preview_for(k, i, false, profile);
                let pos = (m.ratio.max(0.8).ln() / max_ln).clamp(0., 1.);
                let mx = x + pad + span * pos;
                let amp_h = (m.gain.min(1.25) / 1.25) * (h - 16.);
                let damped_h = (amp_h * (0.2 + 0.8 * m.decay_weight)).max(2.);
                if amp_h > damped_h + 1.5 {
                    d.line(mx, base_y, mx, base_y - amp_h, tint(c, 0.22), 2.5);
                }
                d.line(mx, base_y, mx, base_y - damped_h, tint(c, 0.65), 3.2);
                d.circle(mx, base_y - damped_h, 3.0, c, true);
                let symp_pulse = f.effects.coupling.sympathy_pulse;
                if f.effects.coupling.sympathy_amount > 0.01 && i < 8 {
                    let r_halo = 4.5 + symp_pulse * 5.5;
                    let a = (0.14 + 0.22 * symp_pulse) * f.effects.coupling.sympathy_amount;
                    d.circle(mx, base_y - damped_h, r_halo, tint(c, a.min(0.36)), false);
                }
            }
            if f.effects.coupling.sustainer_amount > 0.01 && f.effects.coupling.sustainer_bloom > 0.02 {
                let bloom = f.effects.coupling.sustainer_bloom * f.effects.coupling.sustainer_amount;
                d.line(
                    x + pad,
                    base_y - 1.5,
                    x + w - pad,
                    base_y - 1.5,
                    tint(GOLD, (0.16 + 0.22 * bloom).min(0.38)),
                    1.6,
                );
            }
            let c_b = rgb(120, 210, 255);
            for i in 0..modes_b {
                let m = crate::studio::body_mode_preview_for(k, i, true, None);
                let pos = (m.ratio.max(0.8).ln() / max_ln).clamp(0., 1.);
                let mx = x + pad + span * pos;
                let amp_h = (m.gain.min(1.25) / 1.25) * (h - 16.);
                let damped_h = (amp_h * (0.2 + 0.8 * m.decay_weight)).max(2.);
                if amp_h > damped_h + 1.5 {
                    d.line(mx, base_y, mx, base_y - amp_h, tint(c_b, 0.18), 2.0);
                }
                d.line(mx, base_y, mx, base_y - damped_h, tint(c_b, 0.55), 2.4);
                d.circle(mx, base_y - damped_h, 2.5, c_b, true);
            }
            if let Some(status) = self.body_status {
                d.text_right(x + w - 8., y + 18., status, 11.5, MUTED);
            } else if let Some(p) = profile {
                let tag = format!("{} · {:.0} Hz", p.name, p.fundamental_hz);
                let fitted = d.fit_text(&tag, 260., 11.5).into_owned();
                d.text_right(x + w - 8., y + 18., &fitted, 11.5, tint(c, 0.85));
            }
        });
        for (band, title) in RESONANCE_BAND_TITLES.into_iter().enumerate() {
            let y = resonance_band_y(band);
            d.line(287., y, 853., y, LINE, 1.);
            d.with_label_font(|d| d.text(287., y + 15., title, 11.5, MUTED));
        }
    }
}

fn is_halo_key(key: usize) -> bool {
    POSITIONS.contains(&key)
        || (0..3).any(|j| {
            let u = stack(j);
            key == u + 1 || key == u + 2 || key == VARIATION[j][1] || key == VARIATION[j][3]
        })
}

fn is_vintage_key(key: usize) -> bool {
    matches!(
        key,
        1 | 6 | 43 | CUTOFF | CUT2 | CUT3 | RES | RES2 | RES3
    ) || ADSR.iter().any(|&a| key == a + 1)
}

fn is_sympathy_key(key: usize) -> bool {
    matches!(
        key,
        BODY | 229 | BODY_FREQ_DAMP | BODY_REL_DAMP | BODY_COUPLING | BODY_COUPLING_PRESS
    )
}

fn is_sustainer_key(key: usize) -> bool {
    DRIVES.contains(&key)
        || FILTER_TONES.iter().any(|&t| key == t + 2)
        || matches!(key, 27 | MIX | 227 | BODY_FEEDBACK)
        || (NETWORK..MATRIX_MIX).contains(&key)
        || (NOISE_FM..NOISE_END).contains(&key)
}

/// Subtle visual coupling overlay on circular dials (alpha 0.12..0.38, strokes <= 1.6 px).
pub(super) fn draw_knob_coupling(
    d: &mut Draw,
    f: &Frame,
    key: usize,
    cx: f32,
    cy: f32,
    radius: f32,
    value: f32,
) {
    let c = f.effects.coupling;
    let center = (cx, cy);
    if c.halo_amount > 0.01 && is_halo_key(key) {
        let amt = c.halo_amount;
        let breath = 0.5 + 0.5 * (c.halo_phase * std::f32::consts::TAU).sin();
        let spread = 0.04 + 0.06 * amt * (0.6 + 0.4 * breath);
        let a = (0.14 + 0.18 * amt * (0.7 + 0.3 * breath)).clamp(0.12, 0.36);
        plots::range(d, center, radius + 3.0, (value - spread).max(0.), value, tint(AQUA, a));
        plots::range(d, center, radius + 3.0, value, (value + spread).min(1.), tint(IRIS, a));
    }
    if c.vintage_amount > 0.01 && is_vintage_key(key) {
        let amt = c.vintage_amount;
        let a = (0.16 + 0.18 * amt).clamp(0.12, 0.36);
        let tol = 0.035 + 0.03 * amt;
        let drift_v = (value + c.vintage_drift * 0.04 * amt).clamp(0., 1.);
        plots::range(
            d,
            center,
            radius + 2.8,
            (value - tol).max(0.),
            (value - tol * 0.7).max(0.),
            tint(APRICOT, a * 0.85),
        );
        plots::range(
            d,
            center,
            radius + 2.8,
            (value + tol * 0.7).min(1.),
            (value + tol).min(1.),
            tint(APRICOT, a * 0.85),
        );
        plots::range(
            d,
            center,
            radius + 2.2,
            value.min(drift_v),
            value.max(drift_v),
            tint(GOLD, a),
        );
    }
    if c.sympathy_amount > 0.01 && is_sympathy_key(key) {
        let amt = c.sympathy_amount;
        let pulse = c.sympathy_pulse;
        let a = (0.13 + 0.22 * pulse * amt).clamp(0.12, 0.36);
        d.circle(cx, cy, radius + 2.8 + 2.8 * pulse, tint(color(BODY), a), false);
    }
    if c.sustainer_amount > 0.01 && is_sustainer_key(key) {
        let amt = c.sustainer_amount;
        let bloom = c.sustainer_bloom;
        let a = (0.14 + 0.22 * bloom * amt).clamp(0.12, 0.38);
        let reach = (0.04 + 0.12 * bloom) * amt;
        plots::range(d, center, radius + 3.2, value, (value + reach).min(1.), tint(GOLD, a));
    }
}

/// Subtle visual coupling overlay on linear track/slider controls (alpha 0.12..0.38, strokes <= 1.6 px).
pub(super) fn draw_track_coupling(
    d: &mut Draw,
    f: &Frame,
    key: usize,
    left: f32,
    cy: f32,
    span: f32,
    value: f32,
) {
    let c = f.effects.coupling;
    let vx = left + span * value.clamp(0., 1.);
    if c.halo_amount > 0.01 && is_halo_key(key) {
        let amt = c.halo_amount;
        let breath = 0.5 + 0.5 * (c.halo_phase * std::f32::consts::TAU).sin();
        let half = (3. + 6. * amt * (0.6 + 0.4 * breath)).min(span * 0.22);
        let a = (0.16 + 0.18 * amt).clamp(0.12, 0.36);
        d.line((vx - half).max(left), cy - 3.5, vx, cy - 3.5, tint(AQUA, a), 1.4);
        d.line(vx, cy + 3.5, (vx + half).min(left + span), cy + 3.5, tint(IRIS, a), 1.4);
    }
    if c.vintage_amount > 0.01 && is_vintage_key(key) {
        let amt = c.vintage_amount;
        let a = (0.16 + 0.18 * amt).clamp(0.12, 0.36);
        let tol = (span * (0.03 + 0.03 * amt)).min(10.);
        for sign in [-1., 1.] {
            let tx = (vx + sign * tol).clamp(left, left + span);
            d.line(tx, cy - 4., tx, cy + 4., tint(APRICOT, a * 0.8), 1.1);
        }
        let dx = (vx + c.vintage_drift * tol * 1.1).clamp(left, left + span);
        d.line(dx, cy - 4.5, dx, cy + 4.5, tint(GOLD, a), 1.4);
    }
    if c.sympathy_amount > 0.01 && is_sympathy_key(key) {
        let amt = c.sympathy_amount;
        let pulse = c.sympathy_pulse;
        let a = (0.14 + 0.20 * pulse * amt).clamp(0.12, 0.34);
        let r = 3.2 + 2.6 * pulse;
        d.circle(vx, cy, r, tint(color(BODY), a), false);
    }
    if c.sustainer_amount > 0.01 && is_sustainer_key(key) {
        let amt = c.sustainer_amount;
        let bloom = c.sustainer_bloom;
        let a = (0.16 + 0.20 * bloom * amt).clamp(0.12, 0.36);
        let end = (vx + span * (0.04 + 0.12 * bloom) * amt).min(left + span);
        d.line(vx, cy, end, cy, tint(GOLD, a), 1.6);
    }
}
