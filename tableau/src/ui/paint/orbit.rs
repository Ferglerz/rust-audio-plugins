use super::{orbit_screen, rgb, tint, Draw, Ink, Rect, ROSE, SLOTS};
use std::time::Instant;

const INVADER_FRAMES: [[u16; 8]; 2] = [
    // Classic 11x8 Space Invader: arms down
    [
        0b00100000100,
        0b00010001000,
        0b00111111100,
        0b01101110110,
        0b11111111111,
        0b10111111101,
        0b10100000101,
        0b00011011000,
    ],
    // Classic 11x8 Space Invader: arms up
    [
        0b00100000100,
        0b10010001001,
        0b10111111101,
        0b11101110111,
        0b11111111111,
        0b01111111110,
        0b00100000100,
        0b01000000010,
    ],
];

const INVADER_INK: Ink = rgb(104, 255, 168);
const INVADER_FLASH: Ink = rgb(255, 244, 184);
const SPARKS: usize = 14;
const TRAIL_LEN: usize = 8;
const EXPLODE_DURATION: f32 = 0.95;

#[derive(Clone, Copy)]
enum InvaderPhase {
    Idle {
        next_spawn: f32,
    },
    Flying {
        pos: [f32; 2],
        vel: [f32; 2],
        dir: f32,
        elapsed: f32,
        trail: [[f32; 2]; TRAIL_LEN],
        trail_len: usize,
        trail_timer: f32,
    },
    Exploding {
        pos: [f32; 2],
        elapsed: f32,
        sparks: [[f32; 2]; SPARKS],
    },
}

pub(crate) struct Invader {
    phase: InvaderPhase,
    rng: u64,
    last_step: Option<Instant>,
    last_idle: Option<Instant>,
}

impl Default for Invader {
    fn default() -> Self {
        let mut seed = 0x51a7_c0de_f00d_beef_u64;
        let now = Instant::now();
        let ptr = &now as *const Instant as u64;
        seed ^= ptr.wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let mut s = Self {
            phase: InvaderPhase::Idle { next_spawn: 420. },
            rng: seed.max(1),
            last_step: None,
            last_idle: None,
        };
        let delay = s.rare_delay();
        s.phase = InvaderPhase::Idle { next_spawn: delay };
        s
    }
}

impl Invader {
    fn next_u32(&mut self) -> u32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x.max(1);
        (x >> 32) as u32
    }

    fn unit(&mut self) -> f32 {
        self.next_u32() as f32 / u32::MAX as f32
    }

    // Truly rare automatic appearance: roughly every 5–11 minutes of open UI.
    fn rare_delay(&mut self) -> f32 {
        300. + self.unit() * 360.
    }

    pub fn is_active(&self) -> bool {
        !matches!(self.phase, InvaderPhase::Idle { .. })
    }

    /// Launch a Space Invader run immediately (used by Ctrl+Option+Cmd and rare timer).
    pub fn trigger(&mut self) {
        let from_left = (self.next_u32() & 1) == 0;
        let dir = if from_left { 1. } else { -1. };
        let start_x = if from_left { -0.05 } else { 1.05 };
        let start_y = 0.22 + self.unit() * 0.56;
        let pos = [start_x, start_y];
        self.phase = InvaderPhase::Flying {
            pos,
            vel: [dir * 0.25, 0.],
            dir,
            elapsed: 0.,
            trail: [pos; TRAIL_LEN],
            trail_len: 1,
            trail_timer: 0.,
        };
        self.last_step = Some(Instant::now());
    }

    /// Advance the rare idle countdown from the frame timer.
    pub fn tick_idle(&mut self) -> bool {
        let now = Instant::now();
        let dt = self
            .last_idle
            .replace(now)
            .map_or(0., |prev| now.duration_since(prev).as_secs_f32().min(0.25));
        if let InvaderPhase::Idle { next_spawn } = &mut self.phase {
            *next_spawn -= dt;
            if *next_spawn <= 0. {
                self.trigger();
                return true;
            }
        }
        false
    }

    pub fn step(&mut self, nodes: &[[f32; 2]; SLOTS.len()], active: &[bool; SLOTS.len()]) {
        if !self.is_active() {
            self.last_step = None;
            return;
        }
        let now = Instant::now();
        let dt = self
            .last_step
            .replace(now)
            .map_or(0., |prev| now.duration_since(prev).as_secs_f32().min(0.05));
        if dt <= 0. {
            return;
        }
        self.step_dt(nodes, active, dt);
    }

    pub fn step_dt(
        &mut self,
        nodes: &[[f32; 2]; SLOTS.len()],
        active: &[bool; SLOTS.len()],
        dt: f32,
    ) {
        match self.phase {
            InvaderPhase::Idle { .. } => {}
            InvaderPhase::Flying {
                mut pos,
                mut vel,
                dir,
                mut elapsed,
                mut trail,
                mut trail_len,
                mut trail_timer,
            } => {
                elapsed += dt;
                // Check for direct collision with any active planet.
                for (i, &is_active) in active.iter().enumerate() {
                    if !is_active {
                        continue;
                    }
                    let dist = (pos[0] - nodes[i][0]).hypot(pos[1] - nodes[i][1]);
                    if dist < 0.056 {
                        let mut sparks = [[0.; 2]; SPARKS];
                        for (k, spark) in sparks.iter_mut().enumerate() {
                            let angle = (k as f32 / SPARKS as f32) * std::f32::consts::TAU
                                + (self.unit() - 0.5) * 0.35;
                            let spd = 0.14 + self.unit() * 0.30;
                            *spark = [angle.cos() * spd, angle.sin() * spd];
                        }
                        self.phase = InvaderPhase::Exploding {
                            pos,
                            elapsed: 0.,
                            sparks,
                        };
                        return;
                    }
                }

                // Steering: cruise toward the opposite side while actively dodging planets.
                let mut ax = (dir * 0.25 - vel[0]) * 2.2;
                let mut ay = -vel[1] * 1.4;
                const DODGE_RADIUS: f32 = 0.24;
                for (i, &is_active) in active.iter().enumerate() {
                    if !is_active {
                        continue;
                    }
                    let dx = pos[0] - nodes[i][0];
                    let dy = pos[1] - nodes[i][1];
                    let dist = dx.hypot(dy).max(1e-4);
                    if dist < DODGE_RADIUS {
                        let urgency = ((DODGE_RADIUS - dist) / DODGE_RADIUS).powi(2);
                        let push = 1.9 * urgency;
                        ax += (dx / dist) * push * 0.45;
                        // If a planet is nearly dead ahead, commit vertically toward open space.
                        let vert_sign = if dy.abs() < 0.035 {
                            if pos[1] > 0.5 { -1. } else { 1. }
                        } else {
                            dy / dist
                        };
                        ay += vert_sign * push * 1.35;
                    }
                }
                // Soft vertical boundaries keep the invader on-screen while dodging.
                if pos[1] < 0.10 {
                    ay += (0.10 - pos[1]) * 14.;
                } else if pos[1] > 0.90 {
                    ay -= (pos[1] - 0.90) * 14.;
                }

                // Cap agility so fast-swinging planets or tight pinches can still destroy it.
                let acc_mag = ax.hypot(ay);
                if acc_mag > 1.75 {
                    let s = 1.75 / acc_mag;
                    ax *= s;
                    ay *= s;
                }
                vel[0] += ax * dt;
                vel[1] += ay * dt;
                let fwd = (vel[0] * dir).clamp(0.11, 0.36);
                vel[0] = fwd * dir;
                vel[1] = vel[1].clamp(-0.36, 0.36);
                pos[0] += vel[0] * dt;
                pos[1] = (pos[1] + vel[1] * dt).clamp(0.03, 0.97);

                trail_timer += dt;
                if trail_timer >= 0.055 {
                    trail_timer = 0.;
                    if trail_len < TRAIL_LEN {
                        trail[trail_len] = pos;
                        trail_len += 1;
                    } else {
                        trail.copy_within(1..TRAIL_LEN, 0);
                        trail[TRAIL_LEN - 1] = pos;
                    }
                }

                if (dir > 0. && pos[0] > 1.07) || (dir < 0. && pos[0] < -0.07) {
                    let delay = self.rare_delay();
                    self.phase = InvaderPhase::Idle { next_spawn: delay };
                } else {
                    self.phase = InvaderPhase::Flying {
                        pos,
                        vel,
                        dir,
                        elapsed,
                        trail,
                        trail_len,
                        trail_timer,
                    };
                }
            }
            InvaderPhase::Exploding {
                pos,
                mut elapsed,
                sparks,
            } => {
                elapsed += dt;
                if elapsed >= EXPLODE_DURATION {
                    let delay = self.rare_delay();
                    self.phase = InvaderPhase::Idle { next_spawn: delay };
                } else {
                    self.phase = InvaderPhase::Exploding {
                        pos,
                        elapsed,
                        sparks,
                    };
                }
            }
        }
    }

    pub fn position(&self) -> Option<[f32; 2]> {
        match self.phase {
            InvaderPhase::Idle { .. } => None,
            InvaderPhase::Flying { pos, .. } | InvaderPhase::Exploding { pos, .. } => Some(pos),
        }
    }

    pub fn draw(&self, d: &mut Draw, graph: Rect) {
        let scale = (graph.2 / 212.).max(0.5);
        self.draw_projected(d, |pt| {
            let (x, y) = orbit_screen(graph, pt);
            (x, y, scale)
        });
    }

    pub fn draw_projected(
        &self,
        d: &mut Draw,
        project: impl Fn([f32; 2]) -> (f32, f32, f32),
    ) {
        match self.phase {
            InvaderPhase::Idle { .. } => {}
            InvaderPhase::Flying {
                pos,
                elapsed,
                trail,
                trail_len,
                ..
            } => {
                for (i, &pt) in trail[..trail_len].iter().enumerate() {
                    let t = (i + 1) as f32 / trail_len.max(1) as f32;
                    let (tx, ty, sc) = project(pt);
                    if sc <= 0.01 {
                        continue;
                    }
                    let px = (1.45 * sc).max(1.1);
                    d.rect(
                        tx - px * 0.6,
                        ty - px * 0.6,
                        px * 1.2,
                        px * 1.2,
                        tint(INVADER_INK, 0.24 * t * t),
                    );
                }
                let (cx, cy, sc) = project(pos);
                if sc <= 0.01 {
                    return;
                }
                let px = (1.45 * sc).max(1.2);
                let frame = ((elapsed / 0.18) as usize) & 1;
                let w = 11. * px;
                let h = 8. * px;
                let ox = cx - w * 0.5;
                let oy = cy - h * 0.5;
                d.circle(cx, cy, w * 0.62, tint(INVADER_INK, 0.14), true);
                for (row, &bits) in INVADER_FRAMES[frame].iter().enumerate() {
                    for col in 0..11 {
                        if (bits & (1 << (10 - col))) != 0 {
                            d.rect(
                                ox + col as f32 * px,
                                oy + row as f32 * px,
                                px + 0.15,
                                px + 0.15,
                                INVADER_INK,
                            );
                        }
                    }
                }
            }
            InvaderPhase::Exploding {
                pos,
                elapsed,
                sparks,
            } => {
                let t = (elapsed / EXPLODE_DURATION).clamp(0., 1.);
                let (cx, cy, sc) = project(pos);
                if sc <= 0.01 {
                    return;
                }
                let px = (1.45 * sc).max(1.2);
                if t < 0.26 {
                    let ft = t / 0.26;
                    d.circle(
                        cx,
                        cy,
                        px * (2.5 + 9.5 * ft),
                        tint(INVADER_FLASH, 0.85 * (1. - ft)),
                        false,
                    );
                    d.circle(
                        cx,
                        cy,
                        px * (3.5 * (1. - ft)),
                        tint(INVADER_FLASH, 0.7 * (1. - ft)),
                        true,
                    );
                }
                let drag = 1. - 0.55 * t;
                let fade = (1. - t).powi(2);
                for (k, &v) in sparks.iter().enumerate() {
                    let spark_uv = [
                        pos[0] + v[0] * elapsed * drag,
                        pos[1] + v[1] * elapsed * drag,
                    ];
                    let (sx, sy, ssc) = project(spark_uv);
                    if ssc <= 0.01 {
                        continue;
                    }
                    let size = (1.45 * ssc).max(1.0) * (1.35 - 0.45 * t);
                    let ink = if k % 3 == 0 {
                        INVADER_FLASH
                    } else if k % 3 == 1 {
                        ROSE
                    } else {
                        INVADER_INK
                    };
                    d.rect(sx - size * 0.5, sy - size * 0.5, size, size, tint(ink, fade));
                }
            }
        }
    }
}

/// Reserve space for the fixed targets, then place names in scene order.
/// The moving cursor and changing halo sizes must not make the names jump.
pub(super) struct Labels {
    pad: Rect,
    nodes: [(f32, f32); SLOTS.len()],
    axes: Option<[Rect; 2]>,
    names: [Rect; SLOTS.len()],
}

impl Labels {
    pub(super) fn new(
        pad: Rect,
        nodes: [(f32, f32); SLOTS.len()],
        axes: Option<[Rect; 2]>,
    ) -> Self {
        Self {
            pad,
            nodes,
            axes,
            names: [(0., 0., 0., 0.); SLOTS.len()],
        }
    }

    pub(super) fn place(&mut self, slot: usize, width: f32, size: f32) -> Rect {
        let (x, y) = self.nodes[slot];
        let (left, top, pw, ph) = self.pad;
        let (cx, cy) = (left + pw / 2., top + ph / 2.);
        let h = size + 2.;
        let mut w = width.ceil().min(pw - 8.);
        let mut best = (f32::INFINITY, (0., 0., w, h));
        loop {
            let right = x + 12.;
            let left_side = x - w - 12.;
            let centered = x - w / 2.;
            let above = y - h - 9.;
            let below = y + 10.;
            let side = y - h / 2.;
            let mut choices = [
                (right, side),
                (left_side, side),
                (centered, above),
                (centered, below),
                (right, above),
                (left_side, above),
                (right, below),
                (left_side, below),
            ];
            if x > cx {
                choices.swap(0, 1);
            }
            // Keep the top and bottom of the default pentagon open to the center.
            if y < cy - ph * 0.3 {
                choices[..3].rotate_right(1);
            } else if y > cy + ph * 0.24 {
                choices[..4].rotate_right(1);
            }
            for (l, t) in choices {
                let r = (
                    l.clamp(left + 4., left + pw - w - 4.),
                    t.clamp(top + 1.5, top + ph - h - 1.5),
                    w,
                    h,
                );
                let overlap = |&(a, b, aw, ah): &Rect| {
                    ((r.0 + w).min(a + aw + 2.) - r.0.max(a - 2.)).max(0.)
                        * ((r.1 + h).min(b + ah + 2.) - r.1.max(b - 2.)).max(0.)
                };
                let mut covered = 0.;
                for &(nx, ny) in self.nodes.iter().chain([(cx, cy)].iter()) {
                    covered += overlap(&(nx - 7., ny - 7., 14., 14.));
                }
                covered += self.names[..slot]
                    .iter()
                    .filter(|r| r.2 > 0.)
                    .map(overlap)
                    .sum::<f32>();
                if let Some(axes) = &self.axes {
                    covered += axes.iter().map(overlap).sum::<f32>();
                }
                if covered == 0. {
                    self.names[slot] = r;
                    return r;
                }
                if covered < best.0 {
                    best = (covered, r);
                }
            }
            // Only shorten after trying the full name on all sides. In a very
            // dense cluster retain the least obstructed placement.
            if w <= 2. * size {
                self.names[slot] = best.1;
                return best.1;
            }
            w = (w - size).max(2. * size);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::layout::{orbit_control, orbit_screen, ORBIT_GRAPH, ORBIT_HIT};

    #[test]
    fn orbit_uses_free_space_for_long_names_and_avoids_the_axes() {
        let nodes = crate::studio::Pad::default()
            .nodes
            .map(|v| orbit_screen(ORBIT_GRAPH, v));
        for axes in [None, Some([orbit_control(196), orbit_control(197)])] {
            let mut labels = Labels::new(ORBIT_HIT, nodes, axes);
            for (i, width) in [73., 66., 70., 78., 42.].into_iter().enumerate() {
                let (x, y, w, h) = labels.place(i, width, 14.);
                assert_eq!(w, width);
                if i == 0 {
                    assert!(y + h < nodes[i].1, "the top name belongs above its node");
                }
                for &(l, t, a, b) in labels.names[..i].iter().chain(axes.iter().flatten()) {
                    assert!(x + w <= l || l + a <= x || y + h <= t || t + b <= y);
                }
            }
        }
    }

    #[test]
    fn orbit_edge_cluster_keeps_labels_inside_the_pad() {
        let nodes = [(0., 0.), (1., 0.), (1., 1.), (0., 1.), (0.1, 0.1)]
            .map(|(x, y)| orbit_screen(ORBIT_GRAPH, [x, y]));
        let mut labels = Labels::new(ORBIT_HIT, nodes, None);
        let (l, t, pw, ph) = ORBIT_HIT;
        for i in 0..nodes.len() {
            let (x, y, w, h) = labels.place(i, 80., 14.);
            assert!(x >= l && x + w <= l + pw && y >= t && y + h <= t + ph);
            for &(a, b, width, height) in &labels.names[..i] {
                assert!(x + w <= a || a + width <= x || y + h <= b || b + height <= y);
            }
        }
    }

    #[test]
    fn invader_triggers_dodges_and_destroys_on_planet_hit() {
        let mut inv = Invader::default();
        assert!(!inv.is_active());
        inv.trigger();
        assert!(inv.is_active());

        // Clear run with no active planets exits cleanly back to Idle.
        let nodes = crate::studio::Pad::default().nodes;
        for _ in 0..400 {
            inv.step_dt(&nodes, &[false; SLOTS.len()], 0.02);
        }
        assert!(!inv.is_active());

        // Direct collision with a planet transitions to Exploding, then Idle.
        inv.trigger();
        let pos = match inv.phase {
            InvaderPhase::Flying { pos, .. } => pos,
            _ => panic!("expected flying after trigger"),
        };
        let mut trap = nodes;
        trap[0] = pos;
        inv.step_dt(&trap, &[true, false, false, false, false], 0.016);
        assert!(matches!(inv.phase, InvaderPhase::Exploding { .. }));
        for _ in 0..80 {
            inv.step_dt(&trap, &[true, false, false, false, false], 0.02);
        }
        assert!(!inv.is_active());
    }
}
