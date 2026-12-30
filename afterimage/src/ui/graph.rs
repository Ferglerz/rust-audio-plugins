use super::*;
use crate::{
    analysis::{BANDS, HIGH_HZ, LOW_HZ},
    engine::{Activity, Trace},
    memory::nearby,
};
use nih_plug_vizia::vizia::vg::{
    imgref::ImgRef, rgb::RGBA8, Color, ImageFlags, ImageId, Paint, Path,
};
use pleasant_ui::graph::{AxisMapping, LogFrequencyAxis};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct SoloMask(pub u8);

impl SoloMask {
    pub const WASH: u8 = 1 << 0;
    pub const BLOOM: u8 = 1 << 1;
    pub const MEMORY: u8 = 1 << 2;
    pub const GRAINS: u8 = 1 << 3;
    pub const INPUT: u8 = 1 << 4;

    /// Map a control slot index to the graph visual layer it generates.
    /// Clear (index 1) damps ringing pitches rather than generating a distinct layer.
    pub const fn for_knob(index: usize) -> Option<u8> {
        match index {
            0 => Some(Self::WASH),
            2 => Some(Self::BLOOM),
            3 => Some(Self::MEMORY),
            4 => Some(Self::GRAINS),
            5 => Some(Self::INPUT),
            _ => None,
        }
    }

    pub const fn any(self) -> bool {
        self.0 != 0
    }

    pub const fn has(self, bit: u8) -> bool {
        (self.0 & bit) != 0
    }

    pub fn toggle(&mut self, bit: u8) {
        self.0 ^= bit;
    }
}

pub(super) struct VisualState {
    pub bloom: f32,
    pub motion: f32,
    pub clear: f32,
    pub phase: f32,
    pub activity: Activity,
    pub link_full: bool,
    pub solo: SoloMask,
}

fn with_layer_focus(d: &mut Draw, active: bool, any_solo: bool, draw: impl FnOnce(&mut Draw)) {
    if !any_solo || active {
        draw(d);
        return;
    }
    let prev_dim = d.dimmed;
    let prev_alpha = d.alpha_mul;
    d.dimmed = true;
    d.alpha_mul *= 0.22;
    draw(d);
    d.dimmed = prev_dim;
    d.alpha_mul = prev_alpha;
}

pub(super) fn colors(light: bool) -> [Color; 3] {
    if light {
        [rgb(44, 144, 136), rgb(137, 104, 214), rgb(202, 127, 76)]
    } else {
        [rgb(143, 234, 217), rgb(162, 153, 244), rgb(255, 215, 174)]
    }
}
pub(super) fn bloom_color(light: bool) -> Color {
    if light {
        rgb(52, 128, 42)
    } else {
        rgb(174, 240, 142)
    }
}
pub(super) fn incoming_color(light: bool) -> Color {
    if light {
        rgb(166, 47, 115)
    } else {
        rgb(253, 158, 212)
    }
}
const AXIS: LogFrequencyAxis = LogFrequencyAxis {
    minimum_hz: LOW_HZ as f64,
    maximum_hz: HIGH_HZ as f64,
};
const LEFT: f32 = 53.;
const RIGHT: f32 = 796.;
pub(super) const FIELD: Rect = (17., 86., 790., 334.);
const TOP: f32 = FIELD.1 + 14.;
const BOTTOM: f32 = FIELD.1 + FIELD.3 - 27.;
const DY: f32 = (BOTTOM - TOP) / ROWS as f32;
pub(super) fn x_pos(hz: f32) -> f32 {
    LEFT + (RIGHT - LEFT) * AXIS.value_to_position(hz as f64) as f32
}
pub(super) fn high_zone_rect() -> Rect {
    let x10k = x_pos(10_000.);
    (x10k, TOP, RIGHT - x10k, BOTTOM - TOP)
}

fn note_name(hz: f32, buf: &mut [u8; 8]) -> &str {
    if !(20.0..=16_000.0).contains(&hz) || !hz.is_finite() {
        return "—";
    }
    const NAMES: [&[u8]; 12] = [
        b"C", b"C#", b"D", b"D#", b"E", b"F", b"F#", b"G", b"G#", b"A", b"A#", b"B",
    ];
    let midi = (69.0 + 12.0 * (hz / 440.0).log2()).round() as i32;
    let pitch = midi.rem_euclid(12) as usize;
    let octave = midi.div_euclid(12) - 1;
    let name = NAMES[pitch];
    let mut len = 0;
    for &b in name {
        buf[len] = b;
        len += 1;
    }
    if octave < 0 {
        buf[len] = b'-';
        len += 1;
    }
    let oct = octave.unsigned_abs().min(9) as u8;
    buf[len] = b'0' + oct;
    len += 1;
    std::str::from_utf8(&buf[..len]).unwrap_or("—")
}

// Batch short segments by brightness. Even a dense chord uses a bounded
// number of canvas strokes regardless of the number of visible audio frames.
const SHADES: usize = 12;
struct Layer {
    paths: [Path; SHADES],
}
impl Default for Layer {
    fn default() -> Self {
        Self {
            paths: std::array::from_fn(|_| Path::new()),
        }
    }
}
impl Layer {
    fn segment(&mut self, d: &Draw, xy: (f32, f32, f32, f32), level: f32, fade: f32) {
        if level < 0.00012 {
            return;
        }
        let power = ((level.log10() + 4.) / 3.4).clamp(0., 1.) * fade;
        let shade = (power * SHADES as f32).round() as usize;
        if shade == 0 {
            return;
        }
        let p = &mut self.paths[(shade - 1).min(SHADES - 1)];
        p.move_to(d.ox + xy.0 * d.s, d.oy + xy.1 * d.s);
        p.line_to(d.ox + xy.2 * d.s, d.oy + xy.3 * d.s);
    }
    fn stroke(&self, d: &mut Draw, color: Color, width: f32, alpha: f32) {
        for (i, path) in self.paths.iter().enumerate() {
            let a = alpha * (i + 1) as f32 / SHADES as f32;
            let mut paint = Paint::color(d.raw_color(with_alpha(color, a)));
            paint.set_line_width(width * d.s);
            d.c.stroke_path(path, &paint);
        }
    }
}
pub(super) fn wash_color(light: bool) -> Color {
    if light {
        rgb(90, 114, 178)
    } else {
        rgb(117, 176, 239)
    }
}

/// A single bilinearly filtered texture keeps the field soft at every editor scale.
pub(super) struct Wash {
    traces: [Layer; 8],
    transform: Option<(f32, f32, f32)>,
    fade: [f32; ROWS],
    pixels: Vec<RGBA8>,
    texture: Option<ImageId>,
}
impl Default for Wash {
    fn default() -> Self {
        Self {
            traces: Default::default(),
            transform: None,
            fade: std::array::from_fn(|age| 1. - 0.92 * (age as f32 / ROWS as f32).powf(1.4)),
            pixels: vec![RGBA8::default(); BANDS * ROWS],
            texture: None,
        }
    }
}
impl Wash {
    fn draw(
        &mut self,
        d: &mut Draw,
        rows: &VecDeque<Frame>,
        changed: bool,
        bloom: f32,
        solo: SoloMask,
    ) {
        if changed || self.texture.is_none() {
            self.pixels.fill(RGBA8::default());
            for (age, frame) in rows.iter().rev().enumerate() {
                let y = ROWS - 1 - age;
                let fade = 1. - 0.82 * age as f32 / ROWS as f32;
                for (pixel, &level) in self.pixels[y * BANDS..(y + 1) * BANDS]
                    .iter_mut()
                    .zip(&frame.wet.0)
                {
                    *pixel = RGBA8::new(255, 255, 255, (level as f32 * fade).round() as u8);
                }
            }
            let src = ImgRef::new(self.pixels.as_slice(), BANDS, ROWS);
            if let Some(id) = self.texture {
                if d.c.update_image(id, src, 0, 0).is_err() {
                    return;
                }
            } else {
                self.texture = d.c.create_image(src, ImageFlags::empty()).ok();
            }
        }
        if let Some(id) = self.texture {
            let (x, y, w, h) = (
                d.ox + LEFT * d.s,
                d.oy + TOP * d.s,
                (RIGHT - LEFT) * d.s,
                (BOTTOM - TOP) * d.s,
            );
            let mut field = Path::new();
            field.rect(x, y, w, h);
            let any_solo = solo.any();
            let wash_boost = if any_solo && solo.has(SoloMask::WASH) {
                1.24
            } else {
                1.0
            };
            with_layer_focus(d, solo.has(SoloMask::WASH), any_solo, |d| {
                let base_alpha = ((0.37 + 0.14 * bloom) * wash_boost).min(0.72);
                let tint = d.raw_color(with_alpha(wash_color(d.light), base_alpha));
                d.c.fill_path(&field, &Paint::image_tint(id, x, y, w, h, 0., tint));
            });
            // Optical bloom halation pass on the reverb wash when Bloom rises.
            if bloom > 0.02 {
                with_layer_focus(d, solo.has(SoloMask::BLOOM), any_solo, |d| {
                    let lift = 7.0 * bloom * d.s;
                    let spread = 12.0 * bloom * d.s;
                    let bloom_alpha = bloom * if d.light { 0.24 } else { 0.38 };
                    let bloom_tint = d.raw_color(with_alpha(bloom_color(d.light), bloom_alpha));
                    d.c.fill_path(
                        &field,
                        &Paint::image_tint(
                            id,
                            x - spread * 0.5,
                            y - lift,
                            w + spread,
                            h + lift * 1.4,
                            0.,
                            bloom_tint,
                        ),
                    );
                });
            }
        }
    }
}

fn paint_bloom_atmosphere(
    d: &mut Draw,
    rows: &VecDeque<Frame>,
    visual: &VisualState,
    x10k: f32,
) {
    let bloom = visual.bloom.clamp(0., 1.);
    if bloom <= 0.005 {
        return;
    }
    let energy = visual
        .activity
        .wet
        .max(visual.activity.tail * 0.8)
        .max(visual.activity.bloom);
    let drive = bloom * (0.36 + 0.64 * energy);
    let breath = 0.5 + 0.5 * visual.phase.sin();
    let drift = (visual.phase * 0.55).cos();

    // Centroid follows active pitches/bloom voices so the aura breathes with the music.
    let mut cx_sum = 0.0_f32;
    let mut weight_sum = 0.0_f32;
    if let Some(latest) = rows.back() {
        for t in latest.tracks.iter().filter(|t| t.hz > 0.) {
            let w = t.level + t.memory * 0.6;
            if w > 0.0002 {
                cx_sum += x_pos(t.hz).min(x10k - 20.) * w;
                weight_sum += w;
            }
        }
        for b in latest.bloom.iter().filter(|b| b.hz > 0. && b.level > 0.0002) {
            let w = b.level * 2.5;
            cx_sum += x_pos(b.hz).min(x10k - 20.) * w;
            weight_sum += w;
        }
    }
    let focus_x = if weight_sum > 0.0002 {
        (cx_sum / weight_sum).clamp(LEFT + 70., x10k - 50.)
    } else {
        x_pos(540.) + drift * 26. * bloom
    };

    let green = bloom_color(d.light);
    let [live, remembered, _] = colors(d.light);
    let theme_scale = if d.light { 0.58 } else { 1.0 };

    // Primary emerald-sage bloom aura rising from the active frequency region.
    let main_r = (150. + 255. * bloom) * (0.95 + 0.07 * breath);
    d.with_raw_colors(|d| {
        d.soft_circle(
            focus_x,
            BOTTOM - 38. - 18. * bloom,
            main_r,
            with_alpha(green, (0.07 + 0.24 * drive) * theme_scale),
        );
        // Secondary aurora cyan-violet counter-wash drifting through the upper tail.
        let aux_x = (LEFT + (x10k - LEFT) * (0.48 + 0.14 * drift)).clamp(LEFT + 80., x10k - 60.);
        let aux_y = TOP + (BOTTOM - TOP) * (0.42 - 0.08 * breath);
        d.soft_circle(
            aux_x,
            aux_y,
            145. + 175. * bloom,
            with_alpha(live, (0.04 + 0.14 * drive) * theme_scale),
        );
        d.soft_circle(
            (focus_x + aux_x) * 0.5,
            BOTTOM - 115. * bloom,
            115. + 135. * bloom,
            with_alpha(remembered, (0.03 + 0.10 * drive) * theme_scale),
        );
    });

    // Luminous bottom horizon caustic ribbon where fresh audio enters the bloom field.
    let ribbon_h = (28. + 78. * bloom) * d.s;
    let x0 = d.ox + FIELD.0 * d.s;
    let w = FIELD.2 * d.s;
    let y_bot = d.oy + BOTTOM * d.s;
    let y_top = y_bot - ribbon_h;
    let mut ribbon = Path::new();
    ribbon.rect(x0, y_top, w, ribbon_h);
    let col_bot = d.raw_color(with_alpha(green, (0.06 + 0.22 * drive) * theme_scale));
    let col_top = d.raw_color(with_alpha(green, 0.0));
    let paint = Paint::linear_gradient(x0, y_bot, x0, y_top, col_bot, col_top);
    d.c.fill_path(&ribbon, &paint);
}

fn paint_bloom_motes(
    d: &mut Draw,
    rows: &VecDeque<Frame>,
    visual: &VisualState,
    x10k: f32,
) {
    let bloom = visual.bloom.clamp(0., 1.);
    if bloom <= 0.03 {
        return;
    }
    let green = bloom_color(d.light);
    let [_, remembered, playing] = colors(d.light);
    let theme_scale = if d.light { 0.62 } else { 1.0 };
    let mut drawn = 0usize;
    // Soft optical halation flares around the freshest tracks, grain attacks, and bloom voices.
    d.with_raw_colors(|d| {
        for (age, row) in rows.iter().rev().take(24).enumerate() {
            if drawn >= 18 {
                break;
            }
            let y = BOTTOM - age as f32 * DY;
            let age_fade = 1. - age as f32 / 24.;
            if age % 5 == 0 {
                for voice in row.bloom.iter().filter(|v| v.hz > 0. && v.level > 0.0005) {
                    if drawn >= 18 {
                        break;
                    }
                    let x = x_pos(voice.hz);
                    if x < x10k {
                        let intensity = (voice.level * 12.).clamp(0., 1.);
                        let radius = (18. + 28. * bloom) * (0.65 + 0.35 * intensity);
                        d.soft_circle(
                            x,
                            y,
                            radius,
                            with_alpha(green, 0.11 * bloom * intensity * age_fade * theme_scale),
                        );
                        drawn += 1;
                    }
                }
            }
            if age % 3 == 0 {
                for e in row.grains.iter().filter(|e| e.attack && e.level > 0.002) {
                    if drawn >= 18 {
                        break;
                    }
                    let x = x_pos(e.hz);
                    if x < x10k {
                        let intensity = (e.level * 5.0).clamp(0., 1.).sqrt();
                        let radius = (11. + 22. * bloom) * intensity;
                        d.soft_circle(
                            x,
                            y,
                            radius,
                            with_alpha(playing, 0.20 * bloom * age_fade * theme_scale),
                        );
                        drawn += 1;
                    }
                }
                if age <= 9 {
                    if let Some(peak_track) = row
                        .tracks
                        .iter()
                        .filter(|t| t.hz > 0. && (t.level > 0.002 || t.memory > 0.002))
                        .max_by(|a, b| (a.level + a.memory).total_cmp(&(b.level + b.memory)))
                    {
                        let x = x_pos(peak_track.hz);
                        if x < x10k && drawn < 18 {
                            let radius = 16. + 24. * bloom;
                            d.soft_circle(
                                x,
                                y,
                                radius,
                                with_alpha(remembered, 0.14 * bloom * age_fade * theme_scale),
                            );
                            d.soft_circle(
                                x,
                                y,
                                radius * 0.55,
                                with_alpha(green, 0.16 * bloom * age_fade * theme_scale),
                            );
                            drawn += 1;
                        }
                    }
                }
            }
        }
    });
}

fn paint_telemetry_well(
    d: &mut Draw,
    rect: Rect,
    accent: Color,
    highlighted: bool,
    dimmed: bool,
) {
    let (x, y, w, h) = rect;
    let well_fill = if d.light {
        with_alpha(rgb(245, 243, 238), if dimmed { 0.56 } else { 0.72 })
    } else {
        with_alpha(rgb(11, 15, 24), if dimmed { 0.44 } else { 0.62 })
    };
    let border_col = if highlighted {
        with_alpha(accent, 0.72)
    } else if d.light {
        with_alpha(rgb(186, 186, 180), 0.75)
    } else {
        with_alpha(rgb(56, 68, 86), 0.58)
    };
    d.with_raw_colors(|d| {
        d.rounded_rect(x, y, w, h, 5.5, well_fill);
        if highlighted {
            d.rounded_rect(x, y, w, h, 5.5, with_alpha(accent, 0.09));
        }
        // Subtle recessed micro-grid hairlines (Tableau Effects display style).
        let grid_col = with_alpha(
            if d.light { rgb(140, 148, 158) } else { rgb(120, 138, 165) },
            if dimmed { 0.05 } else { 0.09 },
        );
        let segs = [
            ((x + 6., y + h * 0.5), (x + w - 6., y + h * 0.5)),
            ((x + w * 0.5, y + 22.), (x + w * 0.5, y + h - 8.)),
        ];
        d.stroke_segments(&segs, grid_col, 0.65);
        // Sculptural top accent hairline inside the recessed well.
        let bar_alpha = if highlighted {
            0.85
        } else if dimmed {
            0.18
        } else {
            0.42
        };
        d.rounded_rect(x + 10., y + 1.5, w - 20., 1.8, 0.9, with_alpha(accent, bar_alpha));
        d.outline_rounded(x, y, w, h, 5.5, border_col, if highlighted { 1.15 } else { 0.85 });
    });
}

fn paint_high_zone_telemetry(d: &mut Draw, visual: &VisualState, x10k: f32) {
    let cell_w = RIGHT - x10k;
    let cell_h = (BOTTOM - TOP) / 3.;
    let cx = x10k + cell_w * 0.5;
    let bloom = visual.bloom.clamp(0., 1.);
    let act = visual.activity;
    let solo = visual.solo;
    let any_solo = solo.any();

    let green = bloom_color(d.light);
    let pink = incoming_color(d.light);
    let [live, remembered, playing] = colors(d.light);
    let clear_accent = d.color(COLORS[1]);
    let motion_col = if d.light {
        rgb(122, 92, 194)
    } else {
        COLORS[4]
    };
    let heading_color = with_alpha(MUTED, 0.82);
    let quiet_muted = d.color(with_alpha(MUTED, 0.72));
    let faint_muted = d.color(with_alpha(MUTED, 0.48));
    let breath = 0.5 + 0.5 * visual.phase.sin();
    let pad_x = 4.0;
    let pad_y = 3.5;

    // --- Square 1 (4s..6s): BLOOM aura, shimmer & link status ---
    let y0 = TOP;
    let well0 = (x10k + pad_x, y0 + pad_y, cell_w - pad_x * 2., cell_h - pad_y * 2.);
    let bloom_hl = any_solo && solo.has(SoloMask::BLOOM);
    let bloom_dim = any_solo && !solo.has(SoloMask::BLOOM);
    paint_telemetry_well(d, well0, green, bloom_hl, bloom_dim);
    let prev_alpha = d.alpha_mul;
    if bloom_dim {
        d.alpha_mul *= 0.48;
    }
    d.with_label_font(|d| d.text_centered(cx, y0 + 18., "BLOOM", 9.0, heading_color));
    let orb_y = y0 + 45.;
    let energy = act.wet.max(act.tail * 0.75).max(act.bloom);
    let bloom_drive = bloom * (0.42 + 0.58 * energy);
    d.with_raw_colors(|d| {
        if bloom > 0.01 {
            let glow_r = 12. + 13. * bloom * (0.9 + 0.14 * breath);
            d.soft_circle(
                cx,
                orb_y,
                glow_r,
                with_alpha(green, (0.20 + 0.44 * bloom_drive).min(0.68)),
            );
            d.circle(
                cx,
                orb_y,
                11.5 + 3.5 * bloom * breath,
                with_alpha(green, 0.16 + 0.24 * bloom_drive),
                false,
            );
            d.circle(
                cx,
                orb_y,
                7.2 + 3.0 * bloom,
                with_alpha(green, 0.34 + 0.40 * bloom_drive),
                false,
            );
            d.circle(
                cx,
                orb_y,
                2.5 + 2.4 * bloom,
                with_alpha(green, 0.80 + 0.20 * bloom_drive),
                true,
            );
        } else {
            d.circle(cx, orb_y, 7.8, faint_muted, false);
            d.circle(cx, orb_y, 2.1, quiet_muted, true);
        }
    });
    let mut pct_buf = [0u8; 8];
    let pct_str = format_u32_suffix((bloom * 100.).round() as u32, b"%", &mut pct_buf);
    let pct_col = if bloom > 0.01 { green } else { quiet_muted };
    d.with_raw_colors(|d| d.text_centered(cx, y0 + 71., pct_str, 10.5, pct_col));

    let mut link_buf = [0u8; 12];
    let (link_text, link_col) = if visual.link_full {
        ("LINK FULL", pink)
    } else if act.linked_peers > 0 {
        (
            format_prefix_u32(b"LINK ", act.linked_peers as u32, &mut link_buf),
            pink,
        )
    } else if bloom > 0.01 {
        ("SHIMMER", green)
    } else {
        ("SOLO", quiet_muted)
    };
    d.with_raw_colors(|d| {
        d.with_label_font(|d| d.text_centered(cx, y0 + 85., link_text, 8.8, link_col));
    });
    d.alpha_mul = prev_alpha;

    // --- Square 2 (2s..4s): PITCH latch & Clear damping ---
    let y1 = TOP + cell_h;
    let well1 = (x10k + pad_x, y1 + pad_y, cell_w - pad_x * 2., cell_h - pad_y * 2.);
    let pitch_hl = any_solo && (solo.has(SoloMask::MEMORY) || solo.has(SoloMask::INPUT));
    let pitch_dim = any_solo && !pitch_hl;
    paint_telemetry_well(d, well1, remembered, pitch_hl, pitch_dim);
    if pitch_dim {
        d.alpha_mul *= 0.48;
    }
    d.with_label_font(|d| d.text_centered(cx, y1 + 18., "PITCH", 9.0, heading_color));
    let mut note_buf = [0u8; 8];
    let label = note_name(act.dominant_hz, &mut note_buf);
    let note_col = if act.dominant_hz > 0. {
        live
    } else {
        faint_muted
    };
    d.with_raw_colors(|d| d.text_centered(cx, y1 + 44., label, 15.0, note_col));

    let mut lock_buf = [0u8; 12];
    let (lock_str, lock_col) = if act.active_tracks > 0 {
        (
            format_u32_suffix(act.active_tracks as u32, b" LOCK", &mut lock_buf),
            remembered,
        )
    } else {
        ("IDLE", quiet_muted)
    };
    d.with_raw_colors(|d| {
        d.with_label_font(|d| d.text_centered(cx, y1 + 61., lock_str, 8.8, lock_col));
    });

    // Recessed Clear damping meter bar (illuminates when Clear is set or damping).
    let bar_w = cell_w - 28.;
    let bar_x = cx - bar_w * 0.5;
    let bar_y = y1 + 74.;
    let clear_fill = act.clear.clamp(0., 1.);
    d.rounded_rect(bar_x, bar_y - 2., bar_w, 4., 2., with_alpha(MUTED, 0.20));
    if clear_fill > 0.01 || visual.clear > 0.01 {
        let fill_w = (bar_w * clear_fill.max(visual.clear * 0.16)).clamp(4., bar_w);
        d.with_raw_colors(|d| {
            d.rounded_rect(
                bar_x,
                bar_y - 2.,
                fill_w,
                4.,
                2.,
                with_alpha(clear_accent, 0.52 + 0.48 * clear_fill),
            );
        });
    }
    let clear_label_col = if clear_fill > 0.05 {
        clear_accent
    } else if visual.clear > 0.01 {
        quiet_muted
    } else {
        faint_muted
    };
    d.with_raw_colors(|d| {
        d.with_label_font(|d| d.text_centered(cx, y1 + 88., "CLEAR", 8.5, clear_label_col));
    });
    d.alpha_mul = prev_alpha;

    // --- Square 3 (now..2s): SPACE stereo bounce orbit & grain count ---
    let y2 = TOP + cell_h * 2.;
    let well2 = (x10k + pad_x, y2 + pad_y, cell_w - pad_x * 2., cell_h - pad_y * 2.);
    let space_hl = any_solo && (solo.has(SoloMask::GRAINS) || solo.has(SoloMask::WASH));
    let space_dim = any_solo && !space_hl;
    paint_telemetry_well(d, well2, motion_col, space_hl, space_dim);
    if space_dim {
        d.alpha_mul *= 0.48;
    }
    d.with_label_font(|d| d.text_centered(cx, y2 + 18., "SPACE", 9.0, heading_color));
    let radar_y = y2 + 48.;
    let radar_r = 16.0;
    d.circle(cx, radar_y, radar_r, with_alpha(MUTED, 0.30), false);
    d.circle(cx, radar_y, radar_r * 0.52, with_alpha(MUTED, 0.14), false);
    d.line(
        cx - radar_r + 3.,
        radar_y,
        cx + radar_r - 3.,
        radar_y,
        with_alpha(MUTED, 0.16),
        0.7,
    );
    d.line(
        cx,
        radar_y - radar_r + 3.,
        cx,
        radar_y + radar_r - 3.,
        with_alpha(MUTED, 0.16),
        0.7,
    );
    let spread = 0.35 + 0.65 * visual.motion;
    let bx = cx + act.bounce_x.clamp(-1., 1.) * (radar_r - 3.0) * spread;
    let by = radar_y + act.bounce_y.clamp(-1., 1.) * (radar_r - 3.0) * spread;
    d.with_raw_colors(|d| {
        d.line(cx, radar_y, bx, by, with_alpha(motion_col, 0.38), 1.1);
        d.soft_circle(
            bx,
            by,
            6.5 + 4.5 * visual.motion,
            with_alpha(motion_col, 0.26 + 0.34 * act.motion.max(visual.motion * 0.4)),
        );
        d.circle(bx, by, 2.6, with_alpha(motion_col, 0.94), true);
    });

    let mut grn_buf = [0u8; 12];
    let (grn_str, grn_col) = if act.active_grains > 0 {
        (
            format_u32_suffix(act.active_grains as u32, b" GRN", &mut grn_buf),
            playing,
        )
    } else {
        ("STILL", quiet_muted)
    };
    d.with_raw_colors(|d| {
        d.with_label_font(|d| d.text_centered(cx, y2 + 83., grn_str, 9.2, grn_col));
    });
    d.alpha_mul = prev_alpha;
}

fn format_u32_suffix<'a>(value: u32, suffix: &[u8], buf: &'a mut [u8]) -> &'a str {
    let mut tmp = [0u8; 10];
    let mut n = value;
    let mut digits = 0usize;
    loop {
        tmp[digits] = b'0' + (n % 10) as u8;
        digits += 1;
        n /= 10;
        if n == 0 || digits == tmp.len() {
            break;
        }
    }
    let mut len = 0usize;
    for i in (0..digits).rev() {
        if len < buf.len() {
            buf[len] = tmp[i];
            len += 1;
        }
    }
    for &b in suffix {
        if len < buf.len() {
            buf[len] = b;
            len += 1;
        }
    }
    std::str::from_utf8(&buf[..len]).unwrap_or("")
}

fn format_prefix_u32<'a>(prefix: &[u8], value: u32, buf: &'a mut [u8]) -> &'a str {
    let mut len = 0usize;
    for &b in prefix {
        if len < buf.len() {
            buf[len] = b;
            len += 1;
        }
    }
    let mut tmp = [0u8; 10];
    let mut n = value;
    let mut digits = 0usize;
    loop {
        tmp[digits] = b'0' + (n % 10) as u8;
        digits += 1;
        n /= 10;
        if n == 0 || digits == tmp.len() {
            break;
        }
    }
    for i in (0..digits).rev() {
        if len < buf.len() {
            buf[len] = tmp[i];
            len += 1;
        }
    }
    std::str::from_utf8(&buf[..len]).unwrap_or("")
}

pub(super) fn paint(
    d: &mut Draw,
    rows: &VecDeque<Frame>,
    wash: &mut Wash,
    changed: bool,
    visual: &VisualState,
) {
    let bloom = visual.bloom.clamp(0., 1.);
    let top = d.color(rgb(16, 20, 34));
    let bottom = d.color(rgb(28, 38, 54));
    let mut field = Path::new();
    field.rounded_rect(
        d.ox + FIELD.0 * d.s,
        d.oy + FIELD.1 * d.s,
        FIELD.2 * d.s,
        FIELD.3 * d.s,
        pleasant_ui::theme::RADII.panel * d.s,
    );
    let gradient = Paint::linear_gradient(
        d.ox,
        d.oy + FIELD.1 * d.s,
        d.ox,
        d.oy + (FIELD.1 + FIELD.3) * d.s,
        top,
        bottom,
    );
    d.c.fill_path(&field, &gradient);

    let x10k = x_pos(10_000.);
    let solo = visual.solo;
    let any_solo = solo.any();
    d.scissor(FIELD.0, FIELD.1, FIELD.2, FIELD.3);
    with_layer_focus(d, solo.has(SoloMask::BLOOM), any_solo, |d| {
        paint_bloom_atmosphere(d, rows, visual, x10k);
    });
    wash.draw(d, rows, changed, bloom, solo);

    d.text_right(46., BOTTOM + 19., "Hz", 11., MUTED);
    const FREQ_TICKS: [(f32, &str); 9] = [
        (50., "50"),
        (100., "100"),
        (200., "200"),
        (500., "500"),
        (1000., "1k"),
        (2000., "2k"),
        (5000., "5k"),
        (10000., "10k"),
        (20000., "20k"),
    ];
    const AGE_TICKS: [(f32, &str); 4] = [(0., "now"), (2., "2s"), (4., "4s"), (6., "6s")];
    let mut grid = [((0.0_f32, 0.0_f32), (0.0_f32, 0.0_f32)); 13];
    for (i, &(hz, label)) in FREQ_TICKS.iter().enumerate() {
        let x = x_pos(hz);
        grid[i] = ((x, TOP), (x, BOTTOM));
        d.text_centered(x.min(RIGHT - 8.), BOTTOM + 19., label, 11., MUTED);
    }
    for (i, &(age, label)) in AGE_TICKS.iter().enumerate() {
        let y = BOTTOM - age / 6. * (BOTTOM - TOP);
        d.text_right(46., y + 3., label, 11., MUTED);
        grid[9 + i] = ((LEFT, y), (RIGHT, y));
    }
    d.stroke_segments(&grid, with_alpha(MUTED, 0.12), 0.7);
    let transform = (d.ox, d.oy, d.s);
    if changed || wash.transform != Some(transform) {
        wash.transform = Some(transform);
        wash.traces = Default::default();
        let [memory, input, grain, attacks, holds, copies, incoming, bloom_layer] =
            &mut wash.traces;
        for (age, row) in rows.iter().rev().enumerate() {
            let y = BOTTOM - age as f32 * DY;
            let fade = wash.fade[age];
            let older = rows.len().checked_sub(age + 2).map(|i| &rows[i]);
            let segment = |t: Trace, prev: Option<Trace>| {
                let x = x_pos(t.hz);
                let x0 = prev
                    .filter(|p| nearby(p.hz, t.hz))
                    .map_or(x, |p| x_pos(p.hz));
                (x0, y - DY, x, y)
            };
            for (i, t) in row
                .tracks
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, t)| t.hz > 0.)
            {
                let xy = segment(t, older.map(|p| p.tracks[i]));
                memory.segment(d, xy, t.memory, fade);
                input.segment(d, xy, t.level, fade);
            }
            for (mut bands, is_copy) in [(row.decisions.holds, false), (row.decisions.copies, true)]
            {
                while bands != 0 {
                    let x = x_pos(crate::image::band_hz(bands.trailing_zeros() as usize));
                    bands &= bands - 1;
                    if is_copy {
                        for sign in [-1., 1.] {
                            copies.segment(d, (x, y, x + sign * 3., y - 3.), 1., fade);
                            copies.segment(d, (x + sign * 3., y - 3., x, y - 6.), 1., fade);
                        }
                    } else {
                        for side in [-2., 2.] {
                            holds.segment(d, (x + side, y - 5., x + side, y), 1., fade);
                        }
                    }
                }
            }
            for note in row.incoming.iter().filter(|note| note.level > 0.) {
                let x = x_pos(note.hz);
                incoming.segment(d, (x - 3., y, x - 1., y), note.level, fade);
            }
            for (i, voice) in row
                .bloom
                .iter()
                .enumerate()
                .filter(|(_, voice)| voice.level > 0.)
            {
                let x = x_pos(voice.hz);
                let prev = older
                    .map(|frame| frame.bloom[i])
                    .filter(|prev| prev.level > 0.00012 && nearby(prev.hz, voice.hz));
                let x0 = prev.map_or(x, |prev| x_pos(prev.hz));
                bloom_layer.segment(d, (x0, y - DY, x, y), voice.level, fade);
            }
            for e in row.grains.iter().filter(|e| e.level > 0.) {
                let x = x_pos(e.hz);
                grain.segment(d, (x, y - DY, x, y), e.level, fade);
                if e.attack {
                    let half_width = (1.5 + 8. * e.level.sqrt()).min(7.);
                    attacks.segment(
                        d,
                        (
                            (x - half_width).max(LEFT),
                            y,
                            (x + half_width).min(RIGHT),
                            y,
                        ),
                        e.level,
                        fade,
                    );
                }
            }
        }
    }
    let [memory, input, grain, attacks, holds, copies, incoming, bloom_layer] = &wash.traces;
    let [live, remembered, playing] = colors(d.light);
    let pink = incoming_color(d.light);
    let green = bloom_color(d.light);

    // Optical bloom halation flares and widened luminous trace halos.
    with_layer_focus(d, solo.has(SoloMask::BLOOM), any_solo, |d| {
        paint_bloom_motes(d, rows, visual, x10k);
    });

    // Memory & phrase markers (Melody knob)
    with_layer_focus(d, solo.has(SoloMask::MEMORY), any_solo, |d| {
        if bloom > 0.02 {
            memory.stroke(d, remembered, 26. + 18. * bloom, 0.045 * bloom);
            if !any_solo || solo.has(SoloMask::BLOOM) {
                memory.stroke(d, green, 14. + 10. * bloom, 0.045 * bloom);
            }
        }
        let boost = if any_solo && solo.has(SoloMask::MEMORY) {
            1.15
        } else {
            1.0
        };
        memory.stroke(d, remembered, 20., (0.045 + 0.025 * bloom) * boost);
        memory.stroke(d, remembered, 10., (0.12 + 0.05 * bloom) * boost);
        memory.stroke(d, remembered, 4., (0.30 + 0.08 * bloom) * boost);
        memory.stroke(d, remembered, 1.8, (0.76 * boost).min(1.));
        holds.stroke(d, live, 1.6, 1.);
        copies.stroke(d, playing, 1.7, 1.);
    });

    // Live input traces (Mix knob)
    with_layer_focus(d, solo.has(SoloMask::INPUT), any_solo, |d| {
        let width_boost = if any_solo && solo.has(SoloMask::INPUT) {
            0.45
        } else {
            0.0
        };
        input.stroke(d, live, 3.6 + 2.2 * bloom + width_boost, 0.32 + 0.10 * bloom);
        input.stroke(d, live, 1.1 + width_boost, 1.);
    });

    // Grains & attack cross-strokes (Motion knob)
    with_layer_focus(d, solo.has(SoloMask::GRAINS), any_solo, |d| {
        if bloom > 0.02 {
            grain.stroke(d, playing, 11. + 12. * bloom, 0.085 * bloom);
        }
        let width_boost = if any_solo && solo.has(SoloMask::GRAINS) {
            0.35
        } else {
            0.0
        };
        grain.stroke(d, playing, 6. + 3. * bloom, 0.10 + 0.06 * bloom);
        grain.stroke(d, playing, 1.7 + width_boost, 0.94);
        attacks.stroke(d, playing, 3. + 2. * bloom, 0.16 + 0.10 * bloom);
        attacks.stroke(d, playing, 0.95 + width_boost, 1.);
    });

    // Bloom voices & incoming linked pitch ticks (Bloom knob)
    with_layer_focus(d, solo.has(SoloMask::BLOOM), any_solo, |d| {
        if bloom > 0.02 {
            bloom_layer.stroke(d, green, 16. + 14. * bloom, 0.14 * bloom);
            bloom_layer.stroke(d, green, 6. + 4. * bloom, 0.34 * bloom);
        }
        let width_boost = if any_solo && solo.has(SoloMask::BLOOM) {
            0.5
        } else {
            0.0
        };
        incoming.stroke(d, pink, 1.3 + width_boost, 1.);
        bloom_layer.stroke(d, green, 2.2 + 0.6 * bloom + width_boost, 1.);
    });

    paint_high_zone_telemetry(d, visual, x10k);
    d.reset_scissor();

    // Recessed frame bevel + subtle luminous edge sheen as Bloom rises.
    d.outline_rounded(
        FIELD.0,
        FIELD.1,
        FIELD.2,
        FIELD.3,
        pleasant_ui::theme::RADII.panel,
        with_alpha(LINE, 0.85),
        1.0,
    );
    if bloom > 0.01 && (!any_solo || solo.has(SoloMask::BLOOM)) {
        let energy = visual
            .activity
            .wet
            .max(visual.activity.tail * 0.75)
            .max(visual.activity.bloom);
        let sheen = (0.14 + 0.38 * bloom * (0.4 + 0.6 * energy)) * if d.light { 0.68 } else { 1. };
        d.with_raw_colors(|d| {
            d.outline_rounded(
                FIELD.0,
                FIELD.1,
                FIELD.2,
                FIELD.3,
                pleasant_ui::theme::RADII.panel,
                with_alpha(green, sheen),
                1.05 + 0.55 * bloom,
            );
        });
    }
}
