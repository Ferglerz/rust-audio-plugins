//! Small vector previews for menus where the shape is part of the choice.
use super::*;
use crate::assets::Source;
use std::f32::consts::TAU;

fn trace(d: &mut Draw, x: f32, y: f32, ink: Ink, mut f: impl FnMut(f32) -> f32) {
    let points: [_; 33] = std::array::from_fn(|i| {
        let t = i as f32 / 32.;
        (x + 22. * t, y - 6. * f(t).clamp(-1., 1.))
    });
    d.poly(&points, ink, 1.5);
}

pub(super) fn engine(d: &mut Draw, x: f32, y: f32, ink: Ink, kind: Source) {
    let wave = |t: f32| (t * TAU).sin();
    let path = |d: &mut Draw, pts: &[(f32, f32)]| {
        let mut line = [(0., 0.); 8];
        for (p, &(a, b)) in line.iter_mut().zip(pts) {
            *p = (x + a, y + b);
        }
        d.poly(&line[..pts.len()], ink, 1.5);
    };
    match kind {
        Source::Table => {
            for offset in [-4., 0., 4.] {
                trace(d, x, y + offset, ink, |t| wave(t) * 0.48)
            }
        }
        Source::Basic => {
            d.rect(x + 3., y - 7., 15., 14., pleasant_ui::with_alpha(ink, 0.2));
            d.line(x + 3., y - 1., x + 18., y - 1., ink, 1.);
            d.line(x + 13., y - 7., x + 13., y + 7., ink, 1.);
            d.circle(x + 13., y - 1., 2.5, ink, true);
        }
        Source::Sine => trace(d, x, y, ink, wave),
        Source::Saw => path(d, &[(0., 6.), (11., -6.), (11., 6.), (22., -6.)]),
        Source::Pulse => path(
            d,
            &[
                (0., 5.),
                (3., 5.),
                (3., -5.),
                (12., -5.),
                (12., 5.),
                (22., 5.),
            ],
        ),
        Source::Triangle => path(d, &[(0., 1.), (5., -6.), (16., 6.), (22., -1.)]),
        Source::Noise => {
            let points = [
                0., -4., 2., -1., 6., -5., 0., -6., 3., -3., 5., -2., 1., -5., 2.,
            ];
            let line = std::array::from_fn::<_, 15, _>(|i| (x + 1.55 * i as f32, y + points[i]));
            d.poly(&line, ink, 1.35);
        }
        Source::Organ => {
            for (i, h) in [7., 11., 15., 11., 7.].into_iter().enumerate() {
                d.rounded_rect(x + 1. + i as f32 * 4.5, y + 7. - h, 2.8, h, 1., ink);
            }
        }
        Source::Fm => trace(d, x, y, ink, |t| (TAU * t + 1.5 * wave(t * 2.)).sin()),
        Source::Sample => {
            for (i, h) in [2., 4., 7., 4., 6., 3., 4., 2., 3., 1.5, 1.]
                .into_iter()
                .enumerate()
            {
                let u = x + 1. + i as f32 * 2.;
                d.line(u, y - h, u, y + h, ink, 1.35);
            }
        }
        Source::Granular => {
            for (a, b) in [
                (1., 0.),
                (5., -4.),
                (6., 4.),
                (10., 0.),
                (13., -6.),
                (16., 3.),
                (21., -2.),
                (20., 6.),
            ] {
                d.circle(x + a, y + b, 1.55, ink, true);
            }
        }
        Source::Additive => {
            for (i, h) in [14., 6., 11., 4., 7., 3.].into_iter().enumerate() {
                let u = x + 1. + i as f32 * 4.;
                d.line(u, y + 7., u, y + 7. - h, ink, 2.);
            }
        }
        Source::Resynthesis => {
            path(d, &[(0., 3.), (5., -5.), (12., 0.), (16., -4.), (22., 2.)]);
            path(d, &[(0., 7.), (5., 1.), (12., 6.), (16., 2.), (22., 7.)]);
            d.line(x + 10., y - 8., x + 10., y + 8., ink, 1.5);
        }
        Source::Dsf => {
            for (i, h) in [14., 10., 7., 4.5, 2.5].into_iter().enumerate() {
                let u = x + 2. + i as f32 * 4.5;
                d.line(u, y + 7., u, y + 7. - h, ink, 1.8);
            }
            path(d, &[(2., -7.), (11., 0.), (20., 4.5)]);
        }
        Source::LiveIn => {
            path(d, &[(0., 0.), (5., 0.), (7., -6.), (10., 6.), (13., -3.), (16., 0.), (22., 0.)]);
            d.circle(19., -5., 2., ink, true);
        }
        Source::LiveCloud => {
            for (a, b) in [(2., 1.), (6., -5.), (10., 3.), (14., -3.), (18., 4.), (20., -5.)] {
                d.circle(x + a, y + b, 1.7, ink, true);
            }
            d.line(x, y + 6., x + 22., y + 6., ink, 1.2);
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Icons {
    Engine,
    Response,
    Shaper,
}
impl Icons {
    pub fn for_hit(hit: Hit) -> Option<Self> {
        match hit {
            Hit::Engine(_) => Some(Self::Engine),
            Hit::Response(_) | Hit::GlideCurve => Some(Self::Response),
            Hit::Value(Value::Knob(157 | 164 | 172 | 351)) => Some(Self::Shaper),
            _ => None,
        }
    }
    pub fn draw(self, d: &mut Draw, at: (f32, f32), ink: Ink, i: usize, k: &[f32; N]) {
        let (x, y) = at;
        match self {
            Self::Engine => engine(d, x, y, ink, Source::ALL[i]),
            Self::Response if i == MAPS.len() => {
                let points = [
                    (x, y + 6.),
                    (x + 7., y - 3.),
                    (x + 14., y + 2.),
                    (x + 22., y - 6.),
                ];
                d.poly(&points, ink, 1.3);
                for (a, b) in points {
                    d.circle(a, b, 1.8, ink, true);
                }
            }
            Self::Response => trace(d, x, y, ink, |t| {
                2. * crate::modulation::remap(i as u8, t) - 1.
            }),
            Self::Shaper if i >= crate::studio::MEMORYLESS_SHAPES => {
                // Plot a square-wave response for the two stateful stages.
                let mut drive = crate::filters::InputDrive::default();
                drive.prepare(i, 1., 96000.);
                trace(d, x, y, ink, |t| {
                    let input = if (0.2..0.7).contains(&t) { 0.08 } else { -0.08 };
                    let mut output = 0.;
                    for _ in 0..12 {
                        output = drive.tick(k, input, 1., 0);
                    }
                    output
                });
            }
            Self::Shaper => trace(d, x, y, ink, |t| {
                let extent = match i {
                    3 | 6 => 4.,
                    7 => 0.45,
                    8 => 1.,
                    _ => 1.8,
                };
                let input = (2. * t - 1.) * extent / 13.;
                let output = crate::studio::distort_choice(k, input, 1., i);
                if i == 7 {
                    output * 2.
                } else {
                    output
                }
            }),
        }
    }
}
