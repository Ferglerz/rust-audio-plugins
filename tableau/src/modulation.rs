//! Fixed-size curve data is copied from the editor at block boundaries.
use crate::{patch::*, waves};
use serde::{Deserialize, Serialize};

pub const MAX_POINTS: usize = 16;
pub const DIVISIONS: [&str; 9] = [
    "Hz", "1/32", "1/16", "1/8", "1/4", "1/2", "1 bar", "2 bars", "4 bars",
];
pub const MODES: [&str; 3] = ["Retrig", "Free", "Once"];
pub const MAPS: [&str; 5] = ["Linear", "Ease in", "Ease out", "S curve", "Steps"];

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub bend: f32,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Lfo {
    pub points: [Point; MAX_POINTS],
    pub count: usize,
    pub custom: bool,
    pub division: usize,
    pub mode: usize,
    pub keytrack: bool,
    pub stereo: usize,
}

impl Default for Lfo {
    fn default() -> Self {
        let mut points = [Point::default(); MAX_POINTS];
        for (i, (x, y, bend)) in [
            (0., 0., -0.45),
            (0.25, 1., 0.45),
            (0.5, 0., -0.45),
            (0.75, -1., 0.45),
            (1., 0., 0.),
        ]
        .into_iter()
        .enumerate()
        {
            points[i] = Point { x, y, bend };
        }
        Self {
            points,
            count: 5,
            custom: false,
            division: 0,
            mode: 0,
            keytrack: false,
            stereo: 0,
        }
    }
}
impl Lfo {
    pub fn nodes(&self) -> &[Point] {
        &self.points[..self.count.clamp(2, MAX_POINTS)]
    }
    pub fn insert(&mut self, x: f32, y: f32) -> Option<usize> {
        let i = self.nodes().partition_point(|p| p.x < x);
        if self.count >= MAX_POINTS
            || i == 0
            || i >= self.count
            || x - self.points[i - 1].x < 0.01
            || self.points[i].x - x < 0.01
        {
            return None;
        }
        self.points.copy_within(i..self.count, i + 1);
        self.points[i] = Point {
            x,
            y: y.clamp(-1., 1.),
            bend: 0.,
        };
        self.count += 1;
        self.custom = true;
        Some(i)
    }
    pub fn remove(&mut self, i: usize) {
        if i > 0 && i + 1 < self.nodes().len() && self.count <= MAX_POINTS {
            self.points.copy_within(i + 1..self.count, i);
            self.count -= 1;
        }
    }
    pub fn move_point(&mut self, i: usize, x: f32, y: f32) {
        if i >= self.nodes().len() {
            return;
        }
        if i > 0 && i + 1 < self.nodes().len() {
            let lo = self.points[i - 1].x + 0.01;
            let hi = self.points[i + 1].x - 0.01;
            self.points[i].x = x.max(lo).min(hi);
        }
        self.points[i].y = y.clamp(-1., 1.);
        self.custom = true;
    }
    pub fn sample(&self, t: f32, shape: f32) -> f32 {
        if !self.custom {
            return waves::lfo(t, shape);
        }
        let nodes = self.nodes();
        let i = nodes
            .partition_point(|p| p.x <= t)
            .clamp(1, nodes.len() - 1);
        let (a, b) = (nodes[i - 1], nodes[i]);
        let u = ((t - a.x) / (b.x - a.x).max(0.0001)).clamp(0., 1.);
        let v = u - a.bend.clamp(-1., 1.) * u * (1. - u);
        (a.y + (b.y - a.y) * v).clamp(-1., 1.)
    }
    pub fn hz(&self, n: f32, bpm: f32, note: u8) -> f32 {
        let base = if self.division == 0 {
            rate(n)
        } else {
            bpm / 60. * 2f32.powi(4 - self.division.min(8) as i32)
        };
        if self.keytrack {
            (base * ((note as f32 - 60.) / 12.).exp2()).min(500.)
        } else {
            base
        }
    }
    pub fn advance(&self, phase: &mut f32, cycles: f32) {
        *phase = if self.mode == 2 {
            (*phase + cycles).min(1.)
        } else {
            (*phase + cycles).fract()
        };
    }
    pub fn value(&self, phase: f32, shape: f32, right: bool) -> f32 {
        let p = if right && self.stereo > 0 {
            (phase + self.stereo as f32 / 8.).fract()
        } else {
            phase
        };
        self.sample(p, shape)
    }
}

pub fn remap(mode: u8, x: f32) -> f32 {
    let a = x.abs().min(1.);
    let v = match mode {
        1 => a * a,
        2 => a * (2. - a),
        3 => a * a * (3. - 2. * a),
        4 => (a * 4.).round() * 0.25,
        _ => return x,
    };
    v.copysign(x)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
// Discriminants are the four destination bits in A, B, C, Feed order.
// Serde stores the named selection, including the single-source choices.
#[repr(u8)]
pub enum AmpTarget {
    Off, OscA, OscB, OscAB,
    OscC, OscAC, OscBC, OscABC,
    Feed, OscAFeed, OscBFeed, OscABFeed,
    OscCFeed, OscACFeed, OscBCFeed, OscABCFeed,
}

impl AmpTarget {
    pub const ALL: [Self; 4] = [Self::OscA, Self::OscB, Self::OscC, Self::Feed];

    pub fn includes(self, source: usize) -> bool {
        self as u8 & (1 << source) != 0
    }

    pub fn toggle(&mut self, source: usize) {
        use AmpTarget::*;
        const SETS: [AmpTarget; 16] = [
            Off, OscA, OscB, OscAB, OscC, OscAC, OscBC, OscABC,
            Feed, OscAFeed, OscBFeed, OscABFeed, OscCFeed, OscACFeed, OscBCFeed, OscABCFeed,
        ];
        *self = SETS[*self as usize ^ (1 << source)];
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AmpOp {
    Add,
    Multiply,
}

impl AmpOp {
    pub const ALL: [Self; 2] = [Self::Add, Self::Multiply];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AmpRouting {
    pub targets: [AmpTarget; 4],
    pub ops: [AmpOp; 4],
}

impl Default for AmpRouting {
    fn default() -> Self {
        Self {
            targets: AmpTarget::ALL,
            ops: [AmpOp::Add; 4],
        }
    }
}

impl AmpRouting {
    // Combine the contours before applying velocity or touch, once per source.
    // A product on its own starts at unity, even if every contour is Multiply.
    pub fn levels(self, envelopes: [f32; 4], gate: f32) -> [f32; 4] {
        if self.targets == AmpTarget::ALL {
            return envelopes;
        }
        let mut sums = [0.; 4];
        let mut products = [1.; 4];
        let mut has_add = [false; 4];
        let mut assigned = [false; 4];
        for (row, value) in envelopes.into_iter().enumerate() {
            let mut bits = self.targets[row] as u8;
            while bits != 0 {
                let i = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                assigned[i] = true;
                match self.ops[row] {
                    AmpOp::Add => {
                        sums[i] += value;
                        has_add[i] = true;
                    }
                    AmpOp::Multiply => products[i] *= value,
                }
            }
        }
        std::array::from_fn(|i| {
            if !assigned[i] {
                return gate;
            }
            let base = if has_add[i] { sums[i] } else { 1. };
            (base * products[i]).min(1.)
        })
    }
}

/// Shared by all scenes. An empty set leaves every section in circuit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SectionBypass {
    pub noise: bool,
    pub osc_mod: bool,
    pub resonance: bool,
}

impl SectionBypass {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn sources(self, [a, b, c]: [bool; 3]) -> [bool; 4] {
        [a, b, c, self.noise]
    }
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Design {
    pub amp_routing: AmpRouting,
    #[serde(default, skip_serializing_if = "SectionBypass::is_empty")]
    pub bypass: SectionBypass,
    #[serde(default)]
    pub offsets: crate::unison::Offsets,
    maps: Modifiers,
    pub timing: crate::timing::Timing,
    pub generators: [crate::studio::Generator; 2],
    pub gestures: [crate::studio::GestureGenerator; EXPRESSION_SOURCES.len()],
    #[serde(default)]
    pub body_place: crate::studio::BodyPlace,
    #[serde(default)]
    pub input: crate::input::InputDesign,
    pub eco: bool,
    #[serde(default)]
    pub filter_post_drive: [bool; FILTERS],
    pub split_envelopes: bool,
    pub midi: [u8; 4 + SLOTS.len()],
    pub pad: crate::studio::Pad,
    pub responses: crate::studio::Responses,
    pub lfos: [Lfo; 2],
    pub curves: Curves,
    pub modifiers: Modifiers,
    pub scene_via: SceneAssignments,
    pub order: crate::effects::Order,
    pub scene: SceneAssignments,
}
// Serde and Default only implement arrays up to 32 elements.
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SceneAssignments(
    #[serde(serialize_with = "save_assignments", deserialize_with = "load_assignments")]
    [[u8; SLOTS.len()]; SOURCES.len()],
);

impl Default for SceneAssignments {
    fn default() -> Self {
        Self([[0; SLOTS.len()]; SOURCES.len()])
    }
}

impl std::ops::Index<usize> for SceneAssignments {
    type Output = [u8; SLOTS.len()];
    fn index(&self, source: usize) -> &Self::Output {
        &self.0[source]
    }
}

impl std::ops::IndexMut<usize> for SceneAssignments {
    fn index_mut(&mut self, source: usize) -> &mut Self::Output {
        &mut self.0[source]
    }
}

impl Design {
    pub fn curve_mut(&mut self, j: usize) -> &mut Lfo {
        if j < 2 {
            &mut self.lfos[j]
        } else {
            &mut self.curves.shapes[j - 2]
        }
    }
    #[inline]
    pub fn contribution(
        &self,
        s: usize,
        i: usize,
        src: crate::timing::Feed<'_>,
        depth: f32,
        base: f32,
    ) -> f32 {
        let code = self.modifiers.get(s, i);
        let x = src.at(s, i);
        let map = self.map(s, i);
        let amount = if map == 0 && code == 0 {
            x * depth
        } else {
            self.responses.map(map, x) * depth * via(code, src.raw)
        };
        // Direct feedback into Mix or Power must neither latch a bypassed
        // compressor on nor switch its own detector off and restart it.
        const COMP_MIX: usize = effect(crate::effects::COMP) + 5;
        const COMP_POWER: usize = effect(crate::effects::COMP) + crate::effects::POWER;
        if s == GAIN_REDUCTION && matches!(i, COMP_MIX | COMP_POWER) {
            let limit = base.clamp(0., 1.) * 0.95;
            amount.clamp(-limit, limit)
        } else {
            amount
        }
    }

    pub fn map(&self, s: usize, i: usize) -> u8 {
        self.maps.get(s, i)
    }
    pub fn map_mut(&mut self, s: usize, i: usize, scene: bool) -> &mut u8 {
        if scene {
            &mut self.scene[s][i]
        } else {
            self.maps.get_mut(s, i)
        }
    }
    #[cfg(test)]
    pub fn cycle(&mut self, s: usize, i: usize, scene: bool) {
        let m = self.map_mut(s, i, scene);
        *m = if *m >= 5 {
            0
        } else {
            ((*m as usize + 1) % MAPS.len()) as u8
        };
    }
    pub fn custom(&mut self, s: usize, i: usize, scene: bool) -> Option<usize> {
        let id = *self.map_mut(s, i, scene);
        if (5..37).contains(&id) {
            return Some((id - 5) as usize);
        }
        let mut used = [false; 32];
        for j in 0..SOURCES.len() {
            for key in DESTINATIONS.into_iter().chain(N..N + SLOTS.len()) {
                let v = if key < N {
                    self.map(j, key)
                } else {
                    self.scene[j][key - N]
                };
                if (5..37).contains(&v) {
                    used[(v - 5) as usize] = true;
                }
            }
        }
        let index = used.iter().position(|x| !*x)?;
        self.responses.0[index] =
            std::array::from_fn(|j| (255. * remap(id, j as f32 / 16.)).round() as u8);
        *self.map_mut(s, i, scene) = 5 + index as u8;
        Some(index)
    }
    pub fn modulate(&self, p: &Patch, sources: crate::timing::Feed<'_>) -> [f32; N] {
        let mut values = p.knobs;
        for (s, row) in p.depth.iter().enumerate() {
            for (i, (v, d)) in values.iter_mut().zip(row).enumerate() {
                if *d != 0. {
                    *v += self.contribution(s, i, sources, *d, *v);
                }
            }
        }
        values.map(|v| v.clamp(0., 1.))
    }
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub glide_mode: crate::performance::GlideMode,
    pub glide_curve: crate::performance::GlideCurve,
    pub engines: [crate::assets::Kind; 3],
    pub design: Design,
    pub bpm: f32,
    pub macros: [f32; 4],
    pub amp_mode: crate::performance::AmpMode,
    pub touch_persist: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            glide_mode: crate::performance::GlideMode::Time,
            glide_curve: Default::default(),
            engines: Default::default(),
            design: Design::default(),
            bpm: 120.,
            macros: [0.; 4],
            amp_mode: crate::performance::AmpMode::Envelope,
            touch_persist: 6,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Random {
    state: u32,
    phase: f32,
    from: f32,
    to: f32,
}
impl Random {
    fn next(&mut self) -> f32 {
        self.state = self.state.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.state >> 8) as f32 / 16777216.
    }
    fn seed(seed: u32) -> Self {
        let mut r = Self {
            state: seed,
            ..Self::default()
        };
        r.from = r.next();
        r.to = r.next();
        r
    }
    fn advance(&mut self, delta: f32) {
        self.phase += delta;
        if self.phase >= 1. {
            self.phase -= 1.;
            self.from = self.to;
            self.to = self.next();
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Extra {
    random: [Random; 2],
    pub phases: [f32; 6],
    levels: [f32; 6],
    release_from: [f32; 4],
    released: bool,
    started: bool,
}
impl Extra {
    pub fn sync_free(&mut self, shared: &Self, settings: &Settings) {
        for i in 0..2 {
            if settings.design.curves.shapes[i].mode == 1 {
                self.phases[i] = shared.phases[i];
                self.levels[i] = shared.levels[i];
            }
        }
    }
    pub fn start(seed: u32) -> Self {
        let seed = seed.wrapping_mul(0x9e3779b9);
        Self {
            started: true,
            random: [Random::seed(seed), Random::seed(seed ^ 0xa7cc3de1)],
            ..Self::default()
        }
    }
    pub fn release(&mut self) {
        if !self.released {
            self.release_from.copy_from_slice(&self.levels[2..]);
            self.released = true;
        }
    }
    pub fn write(&self, out: &mut [f32; SOURCES.len()], macros: [f32; 4]) {
        out[15..21].copy_from_slice(&self.levels);
        out[7] = self.random[0].from;
        let r = self.random[1];
        out[8] = r.from + (r.to - r.from) * remap(3, r.phase);
        out[9..13].copy_from_slice(&macros);
    }
    pub fn advance(&mut self, dt: f32, k: &[f32; N], settings: &Settings, note: u8) {
        let curves = &settings.design.curves;
        for (j, l) in curves.shapes.iter().enumerate() {
            let phase = &mut self.phases[j];
            let step = dt * l.hz(curves.rates[j], settings.bpm, note);
            if j < 2 {
                l.advance(phase, step);
                self.levels[j] = l.sample(*phase, 0.);
            } else if self.started {
                let nodes = l.nodes();
                let (start_idx, hold_idx) = curves.bounds(j);
                let hold = nodes[hold_idx];
                if l.mode == 2 {
                    *phase = (*phase + step).min(1.);
                } else if self.released {
                    if *phase < hold.x {
                        *phase = hold.x;
                    }
                    *phase = (*phase + step).min(1.);
                    let u = ((*phase - hold.x) / (1. - hold.x).max(0.0001)).clamp(0., 1.);
                    let t = u - hold.bend.clamp(-1., 1.) * u * (1. - u);
                    self.levels[j] = if hold_idx + 2 == nodes.len() {
                        self.release_from[j - 2] * (1. - t)
                    } else {
                        // Start the drawn release at the actual key-up level, even mid-loop.
                        let next = nodes[hold_idx + 1];
                        if *phase < next.x {
                            let v =
                                ((*phase - hold.x) / (next.x - hold.x).max(0.0001)).clamp(0., 1.);
                            let from = self.release_from[j - 2];
                            from + ((next.y + 1.) * 0.5 - from)
                                * (v - hold.bend.clamp(-1., 1.) * v * (1. - v))
                        } else {
                            (l.sample(*phase, 0.) + 1.) * 0.5
                        }
                    };
                    continue;
                } else if l.mode == 1 && nodes.len() > 3 && *phase + step >= hold.x {
                    let start = nodes[start_idx].x;
                    *phase = start + (*phase + step - start) % (hold.x - start).max(0.0001);
                } else {
                    *phase = (*phase + step).min(hold.x);
                }
                self.levels[j] = (l.sample(*phase, 0.) + 1.) * 0.5;
            }
        }
        for (j, random) in self.random.iter_mut().enumerate() {
            random.advance(dt * rate(k[RANDOM + j]));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Curves {
    pub shapes: [Lfo; 6],
    pub rates: [f32; 6],
    pub hold: [u8; 4],
    pub loop_from: [u8; 4],
}
impl Curves {
    pub fn bounds(&self, j: usize) -> (usize, usize) {
        let last = self.shapes[j].nodes().len() - 2;
        let hold = match self.hold[j - 2] {
            0 => last,
            n => (n as usize).min(last),
        };
        let start = match self.loop_from[j - 2] {
            0 => 1,
            n => n as usize - 1,
        };
        (start.min(hold.saturating_sub(1)), hold)
    }
}
impl Default for Curves {
    fn default() -> Self {
        let mut shapes = [Lfo {
            custom: true,
            ..Default::default()
        }; 6];
        for l in &mut shapes[2..] {
            for (p, (x, y)) in l.points.iter_mut().zip([
                (0., -1.),
                (0.12, 1.),
                (0.38, -0.35),
                (0.68, 0.35),
                (1., -1.),
            ]) {
                p.x = x;
                p.y = y;
            }
        }
        Self {
            shapes,
            rates: [0.48, 0.6, 0.46, 0.37, 0.55, 0.29],
            hold: [0; 4],
            loop_from: [0; 4],
        }
    }
}

// Zero means full depth. Secondary sources are one-based and the upper bit mutes.
pub const MUTE: u8 = 128;
#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Modifiers(
    #[serde(serialize_with = "save_assignments", deserialize_with = "load_assignments")]
    [[u8; DESTINATIONS.len()]; SOURCES.len()],
);
impl Default for Modifiers {
    fn default() -> Self {
        Self([[0; DESTINATIONS.len()]; SOURCES.len()])
    }
}
fn save_assignments<S: serde::Serializer, const WIDTH: usize>(
    v: &[[u8; WIDTH]; SOURCES.len()],
    s: S,
) -> Result<S::Ok, S::Error> {
    s.collect_seq(v.iter().map(|row| row.as_slice()))
}
fn load_assignments<'de, D: serde::Deserializer<'de>, const WIDTH: usize>(
    d: D,
) -> Result<[[u8; WIDTH]; SOURCES.len()], D::Error> {
    let rows = Vec::<Vec<u8>>::deserialize(d)?;
    if rows.len() != SOURCES.len() || rows.iter().any(|r| r.len() != WIDTH) {
        return Err(serde::de::Error::custom("Invalid assignment matrix"));
    }
    let mut out = [[0; WIDTH]; SOURCES.len()];
    for (r, x) in out.iter_mut().zip(rows) {
        r.copy_from_slice(&x);
    }
    Ok(out)
}
impl Modifiers {
    pub fn get(&self, s: usize, i: usize) -> u8 {
        self.0[s][CHANNEL[i]]
    }
    pub fn get_mut(&mut self, s: usize, i: usize) -> &mut u8 {
        &mut self.0[s][CHANNEL[i]]
    }
}
pub fn via(code: u8, sources: &[f32; SOURCES.len()]) -> f32 {
    if code & MUTE != 0 {
        return 0.;
    }
    let Some(s) = code.checked_sub(1).map(usize::from) else {
        return 1.;
    };
    let Some(&x) = sources.get(s) else { return 1. };
    if bipolar_source(s) {
        (1. + x) * 0.5
    } else {
        x
    }
}
