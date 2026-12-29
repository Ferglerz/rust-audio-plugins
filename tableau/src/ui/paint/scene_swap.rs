use super::*;
use std::time::Instant;

/// Distance each row travels to clear the side panel cleanly.
const TRAVEL: f32 = 258.;
/// Fraction of a row's duration spent whipping the outgoing row out to the right.
const OUT_END: f32 = 0.56;
/// Fraction of a row's duration when the incoming row starts entering from the left.
const IN_START: f32 = 0.24;
/// Peak half-width of the directional horizontal motion blur in logical pixels.
const MAX_BLUR_RADIUS: f32 = 13.;
/// Maximum horizontal spacing between consecutive blur taps in logical pixels.
const BLUR_TAP_STEP: f32 = 1.65;
const MAX_HALF_TAPS: i32 = 8;

#[derive(Clone, Debug)]
pub(crate) struct SceneRowSnapshot {
    pub occupied: bool,
    pub name: String,
    pub on: bool,
    pub amount: f32,
    pub solo: bool,
    pub isolated: bool,
    pub dots: Vec<(Ink, bool)>,
    pub range: Option<(f32, f32, Ink)>,
}

#[derive(Clone, Copy, Debug)]
struct RowSchedule {
    active: bool,
    delay: f32,
    duration: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LayerState {
    pub offset_x: f32,
    pub alpha: f32,
    pub blur: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RowFrame {
    pub outgoing: Option<LayerState>,
    pub incoming: Option<LayerState>,
}

pub(crate) struct SceneSwap {
    started: Instant,
    rows: [RowSchedule; SLOTS.len()],
    outgoing: [SceneRowSnapshot; SLOTS.len()],
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn next_unit(state: &mut u64) -> f32 {
    // Upper 24 bits map evenly onto [0.0, 1.0).
    ((splitmix64(state) >> 40) as f32) / ((1u32 << 24) as f32)
}

impl SceneSwap {
    pub(crate) fn start(
        outgoing: [SceneRowSnapshot; SLOTS.len()],
        incoming_occupied: [bool; SLOTS.len()],
        seed: u64,
    ) -> Option<Self> {
        Self::with_start(outgoing, incoming_occupied, seed, Instant::now())
    }

    pub(crate) fn with_start(
        outgoing: [SceneRowSnapshot; SLOTS.len()],
        incoming_occupied: [bool; SLOTS.len()],
        mut seed: u64,
        started: Instant,
    ) -> Option<Self> {
        let mut rows = [RowSchedule {
            active: false,
            delay: 0.,
            duration: 0.19,
        }; SLOTS.len()];
        let mut min_delay = f32::INFINITY;
        let mut any_active = false;

        for i in 0..SLOTS.len() {
            let active = outgoing[i].occupied || incoming_occupied[i];
            if !active {
                continue;
            }
            any_active = true;
            // Quick top-to-bottom stagger with slight random order jitter and speed variance.
            let delay = i as f32 * 0.017 + next_unit(&mut seed) * 0.032;
            let duration = 0.175 + next_unit(&mut seed) * 0.055;
            min_delay = min_delay.min(delay);
            rows[i] = RowSchedule {
                active: true,
                delay,
                duration,
            };
        }

        if !any_active {
            return None;
        }

        // Shift active rows so the earliest row begins moving immediately on frame 0.
        for row in &mut rows {
            if row.active {
                row.delay = (row.delay - min_delay).max(0.);
            }
        }

        Some(Self {
            started,
            rows,
            outgoing,
        })
    }

    pub(crate) fn elapsed(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }

    pub(crate) fn is_finished_at(&self, elapsed: f32) -> bool {
        self.rows
            .iter()
            .all(|row| !row.active || elapsed >= row.delay + row.duration)
    }

    pub(crate) fn outgoing(&self, slot: usize) -> &SceneRowSnapshot {
        &self.outgoing[slot]
    }

    /// True if slot `i` has not yet swapped away its previous outgoing visual.
    pub(crate) fn still_showing_outgoing(&self, slot: usize, elapsed: f32) -> bool {
        let row = self.rows[slot];
        if !row.active {
            return false;
        }
        let u = (elapsed - row.delay) / row.duration;
        u < 0.35
    }

    pub(crate) fn row_frame_at(&self, slot: usize, elapsed: f32) -> Option<RowFrame> {
        let row = self.rows[slot];
        if !row.active {
            return None;
        }
        if elapsed <= row.delay {
            return Some(RowFrame {
                outgoing: Some(LayerState {
                    offset_x: 0.,
                    alpha: 1.,
                    blur: 0.,
                }),
                incoming: None,
            });
        }
        let u = (elapsed - row.delay) / row.duration;
        if u >= 1. {
            return None;
        }

        let outgoing = (u < OUT_END).then(|| {
            let t = (u / OUT_END).clamp(0., 1.);
            let progress = t.powf(2.2);
            LayerState {
                offset_x: TRAVEL * progress,
                alpha: (1. - t.powf(1.8)).clamp(0., 1.),
                blur: t.powf(1.15).clamp(0., 1.),
            }
        });

        let incoming = (u > IN_START).then(|| {
            let t = ((u - IN_START) / (1. - IN_START)).clamp(0., 1.);
            let inv = 1. - t;
            LayerState {
                offset_x: -TRAVEL * inv.powi(3),
                alpha: (t * 3.2).clamp(0., 1.),
                blur: inv.powi(2).clamp(0., 1.),
            }
        });

        Some(RowFrame { outgoing, incoming })
    }
}

/// Draw a row with directional horizontal motion blur aligned to rightward (+X) motion.
pub(crate) fn draw_horizontal_blur(
    d: &mut Draw,
    layer: LayerState,
    mut paint_row: impl FnMut(&mut Draw),
) {
    if layer.alpha <= 0.004 {
        return;
    }
    let prev_offset = d.offset_x;
    let prev_alpha = d.alpha_mul;
    let prev_hover = d.hover.take();

    let radius = MAX_BLUR_RADIUS * layer.blur.clamp(0., 1.);
    if radius < 0.35 {
        d.offset_x = prev_offset + layer.offset_x;
        d.alpha_mul = prev_alpha * layer.alpha;
        paint_row(d);
    } else {
        let half = (radius / BLUR_TAP_STEP)
            .ceil()
            .clamp(1., MAX_HALF_TAPS as f32) as i32;
        let inv_half = 1. / half as f32;
        let mut weights = [0.0f32; (MAX_HALF_TAPS * 2 + 1) as usize];
        let mut weight_sum = 0.0f32;
        for k in -half..=half {
            let s = k as f32 * inv_half;
            let w = (-2.4 * s * s).exp();
            weights[(k + half) as usize] = w;
            weight_sum += w;
        }
        let inv_sum = if weight_sum > 0. { 1. / weight_sum } else { 1. };
        let mix = ((radius - 0.35) / 1.8).clamp(0., 1.);
        let gain = 1. + 0.2 * mix;

        // Draw outer smear taps first, core tap last, trailing slightly behind rightward motion.
        for dist in (0..=half).rev() {
            let ks: &[i32] = if dist == 0 { &[0] } else { &[-dist, dist] };
            for &k in ks {
                let s = k as f32 * inv_half;
                let dx = if s < 0. {
                    s * 1.25 * radius
                } else {
                    s * 0.55 * radius
                };
                let w = weights[(k + half) as usize] * inv_sum;
                let tap_alpha = if k == 0 {
                    ((1. - mix) + w * mix * gain).min(1.)
                } else {
                    (w * mix * gain).min(1.)
                };
                let alpha = layer.alpha * tap_alpha;
                if alpha <= 0.004 {
                    continue;
                }
                d.offset_x = prev_offset + layer.offset_x + dx;
                d.alpha_mul = prev_alpha * alpha;
                paint_row(d);
            }
        }
    }

    d.offset_x = prev_offset;
    d.alpha_mul = prev_alpha;
    d.hover = prev_hover;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(name: &str, occupied: bool) -> SceneRowSnapshot {
        SceneRowSnapshot {
            occupied,
            name: name.into(),
            on: false,
            amount: 0.25,
            solo: false,
            isolated: false,
            dots: Vec::new(),
            range: None,
        }
    }

    fn all_occupied() -> [SceneRowSnapshot; SLOTS.len()] {
        [
            snapshot("Adobe", true),
            snapshot("Sunbaked", true),
            snapshot("Dusty", true),
            snapshot("Courtyard", true),
            snapshot("Dry", true),
        ]
    }

    #[test]
    fn stagger_starts_immediately_varies_by_seed_and_finishes_quickly() {
        let a = SceneSwap::start(all_occupied(), [true; SLOTS.len()], 1).unwrap();
        let b = SceneSwap::start(all_occupied(), [true; SLOTS.len()], 2).unwrap();

        let min_delay_a = a.rows.iter().map(|r| r.delay).fold(f32::INFINITY, f32::min);
        assert_eq!(min_delay_a, 0.);
        assert!(a.rows.iter().any(|r| r.delay > 0.02));
        assert!(
            a.rows
                .iter()
                .zip(b.rows.iter())
                .any(|(x, y)| (x.delay - y.delay).abs() > 1e-4
                    || (x.duration - y.duration).abs() > 1e-4)
        );
        let max_end = a
            .rows
            .iter()
            .map(|r| r.delay + r.duration)
            .fold(0.0f32, f32::max);
        assert!(max_end > 0.17 && max_end < 0.35, "max_end={max_end}");
        assert!(!a.is_finished_at(0.1));
        assert!(a.is_finished_at(max_end + 0.001));
    }

    #[test]
    fn outgoing_exits_right_and_incoming_enters_from_left_with_blur() {
        let swap = SceneSwap::start(all_occupied(), [true; SLOTS.len()], 7).unwrap();
        let delayed = swap
            .rows
            .iter()
            .position(|r| r.delay > 0.005)
            .expect("at least one staggered row");
        let row = swap.rows[delayed];

        // Before delay: outgoing stays crisp at rest.
        let before = swap.row_frame_at(delayed, row.delay * 0.5).unwrap();
        assert_eq!(
            before.outgoing,
            Some(LayerState {
                offset_x: 0.,
                alpha: 1.,
                blur: 0.
            })
        );
        assert_eq!(before.incoming, None);

        // Mid-exit: outgoing moves right (+X) with horizontal blur.
        let mid_out = swap
            .row_frame_at(delayed, row.delay + row.duration * 0.35)
            .unwrap();
        let out = mid_out.outgoing.unwrap();
        assert!(out.offset_x > 10. && out.blur > 0.3 && out.alpha < 1.);

        // Mid-crossover: outgoing right of incoming without colliding.
        let cross = swap
            .row_frame_at(delayed, row.delay + row.duration * 0.40)
            .unwrap();
        let c_out = cross.outgoing.unwrap();
        let c_in = cross.incoming.unwrap();
        assert!(c_out.offset_x > 0. && c_in.offset_x < 0.);
        assert!(c_in.offset_x + 236. < c_out.offset_x);

        // Late entry: incoming approaches 0 from the left and sharpens.
        let near_end = swap
            .row_frame_at(delayed, row.delay + row.duration * 0.90)
            .unwrap();
        assert!(near_end.outgoing.is_none());
        let inc = near_end.incoming.unwrap();
        assert!(inc.offset_x < 0. && inc.offset_x > -5.);
        assert!(inc.blur < 0.05 && inc.alpha == 1.);

        // After duration: animation yields to normal static row.
        assert!(swap
            .row_frame_at(delayed, row.delay + row.duration + 0.001)
            .is_none());
    }

    #[test]
    fn skips_animation_when_all_slots_are_empty_in_both_presets() {
        let empty = std::array::from_fn(|_| snapshot("", false));
        assert!(SceneSwap::start(empty, [false; SLOTS.len()], 3).is_none());
    }
}
