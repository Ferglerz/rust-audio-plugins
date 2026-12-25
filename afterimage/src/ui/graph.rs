use super::*;
use crate::{
    analysis::{BANDS, HIGH_HZ, LOW_HZ},
    engine::Trace,
    memory::nearby,
};
use nih_plug_vizia::vizia::vg::{
    imgref::ImgRef, rgb::RGBA8, Color, ImageFlags, ImageId, Paint, Path,
};
use pleasant_ui::graph::{AxisMapping, LogFrequencyAxis};

pub(super) fn colors(light: bool) -> [Color; 3] {
    if light {
        [rgb(44, 144, 136), rgb(137, 104, 214), rgb(202, 127, 76)]
    } else {
        [rgb(143, 234, 217), rgb(162, 153, 244), rgb(255, 215, 174)]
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
fn x_pos(hz: f32) -> f32 {
    LEFT + (RIGHT - LEFT) * AXIS.value_to_position(hz as f64) as f32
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
    fn draw(&mut self, d: &mut Draw, rows: &VecDeque<Frame>, changed: bool) {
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
            let tint = d.raw_color(with_alpha(wash_color(d.light), 0.37));
            d.c.fill_path(&field, &Paint::image_tint(id, x, y, w, h, 0., tint));
        }
    }
}
pub(super) fn paint(d: &mut Draw, rows: &VecDeque<Frame>, wash: &mut Wash, changed: bool) {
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
    wash.draw(d, rows, changed);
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
        let [memory, input, grain, attacks, holds, copies, incoming, bloom] = &mut wash.traces;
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
                bloom.segment(d, (x0, y - DY, x, y), voice.level, fade);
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
    let [memory, input, grain, attacks, holds, copies, incoming, bloom] = &wash.traces;
    let [live, remembered, playing] = colors(d.light);
    memory.stroke(d, remembered, 20., 0.045);
    memory.stroke(d, remembered, 10., 0.12);
    memory.stroke(d, remembered, 4., 0.30);
    memory.stroke(d, remembered, 1.8, 0.76);
    input.stroke(d, live, 3.6, 0.32);
    input.stroke(d, live, 1.1, 1.);
    grain.stroke(d, playing, 6., 0.10);
    grain.stroke(d, playing, 1.7, 0.9);
    attacks.stroke(d, playing, 3., 0.16);
    attacks.stroke(d, playing, 0.95, 1.);
    let pink = if d.light {
        rgb(166, 47, 115)
    } else {
        rgb(253, 158, 212)
    };
    let green = if d.light {
        rgb(63, 118, 25)
    } else {
        rgb(186, 239, 128)
    };
    incoming.stroke(d, pink, 1.3, 1.);
    bloom.stroke(d, green, 2.2, 1.);
    holds.stroke(d, live, 1.6, 1.);
    copies.stroke(d, playing, 1.7, 1.);
}
