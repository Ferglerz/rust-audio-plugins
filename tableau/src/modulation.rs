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

    pub fn audible(self, patch: &Patch, bypass: [bool; 4]) -> bool {
        let active = |key| patch.knobs[key] != 0. || patch.depth.iter().any(|d| d[key] != 0.);
        [POS_A + 4, POS_B + 4, POS_C + 4, AUX]
            .into_iter()
            .enumerate()
            .any(|(j, level)| {
                !bypass[j]
                    && self.includes(j)
                    && (active(level) || (j < 3 && (active(LOWER[j][0]) || active(UPPER[j][0]))))
                    && FILTER_SENDS.iter().any(|send| active(send + j))
            })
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
    #[serde(default)]
    pub filters: [bool; FILTERS],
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
    pub body_topology: crate::studio::BodyTopology,
    #[serde(default)]
    pub input: crate::input::InputDesign,
    pub eco: bool,
    #[serde(default)]
    pub filter_post_drive: [bool; FILTERS],
    pub midi: [u8; 4 + SLOTS.len()],
    pub pad: crate::studio::Pad,
    pub responses: crate::studio::Responses,
    pub lfos: [Lfo; 2],
    pub curves: Curves,
    pub modifiers: Modifiers,
    pub scene_via: SceneAssignments,
    pub order: crate::effects::Order,
    #[serde(default)]
    pub chorus_mode: crate::effects::ChorusMode,
    pub scene: SceneAssignments,
    #[serde(default)]
    pub prob_excite: crate::prob_excite::Config,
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
    last_knob: u32,
    last_rate: f32,
}
impl Random {
    fn next(&mut self) -> f32 {
        self.state = self.state.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.state >> 8) as f32 / 16777216.
    }
    fn seed(seed: u32) -> Self {
        let mut r = Self {
            state: seed,
            last_knob: u32::MAX,
            ..Self::default()
        };
        r.from = r.next();
        r.to = r.next();
        r
    }
    #[inline]
    fn advance(&mut self, delta: f32) {
        self.phase += delta;
        if self.phase >= 1. {
            self.phase -= 1.;
            self.from = self.to;
            self.to = self.next();
        }
    }
    #[inline]
    fn advance_knob(&mut self, dt: f32, knob: f32) {
        let bits = knob.to_bits();
        if self.last_knob != bits {
            self.last_knob = bits;
            self.last_rate = rate(knob);
        }
        self.advance(dt * self.last_rate);
    }
}

pub const LUT_LEN: usize = 512;

#[inline(always)]
pub fn keytrack_mult(note: u8) -> f32 {
    static MULT: std::sync::OnceLock<[f32; 128]> = std::sync::OnceLock::new();
    let table = MULT.get_or_init(|| std::array::from_fn(|n| ((n as f32 - 60.) / 12.).exp2()));
    table[note.min(127) as usize]
}

#[inline]
fn lfo_same(a: &Lfo, b: &Lfo) -> bool {
    if a.custom != b.custom
        || a.division != b.division
        || a.mode != b.mode
        || a.keytrack != b.keytrack
        || a.stereo != b.stereo
    {
        return false;
    }
    if !a.custom {
        return true;
    }
    a.count == b.count && a.nodes() == b.nodes()
}

#[derive(Clone, Copy)]
pub struct LfoCache {
    pub lfo: Lfo,
    valid: bool,
    pub gen: u32,
    lut: [f32; LUT_LEN + 1],
}

impl Default for LfoCache {
    fn default() -> Self {
        Self {
            lfo: Lfo::default(),
            valid: false,
            gen: 0,
            lut: [0.; LUT_LEN + 1],
        }
    }
}

impl LfoCache {
    pub fn sync(&mut self, lfo: &Lfo) -> bool {
        if self.valid && lfo_same(&self.lfo, lfo) {
            return false;
        }
        self.lfo = *lfo;
        self.valid = true;
        self.gen = self.gen.wrapping_add(1);
        if lfo.custom {
            for (i, dst) in self.lut.iter_mut().enumerate() {
                *dst = lfo.sample(i as f32 / LUT_LEN as f32, 0.);
            }
        }
        true
    }

    #[inline(always)]
    pub fn sample(&self, t: f32, shape: f32) -> f32 {
        if !self.lfo.custom {
            return waves::lfo(t, shape);
        }
        let p = t.clamp(0., 1.) * LUT_LEN as f32;
        let i = (p as usize).min(LUT_LEN - 1);
        let a = self.lut[i];
        a + (p - i as f32) * (self.lut[i + 1] - a)
    }

    #[inline(always)]
    pub fn value(&self, phase: f32, shape: f32, right: bool) -> f32 {
        let p = if right && self.lfo.stereo > 0 {
            (phase + self.lfo.stereo as f32 / 8.).fract()
        } else {
            phase
        };
        self.sample(p, shape)
    }

    #[inline(always)]
    pub fn hz_with_base(&self, base: f32, note: u8) -> f32 {
        if self.lfo.keytrack {
            (base * keytrack_mult(note)).min(500.)
        } else {
            base
        }
    }
}

#[derive(Clone, Copy)]
pub struct GenCache {
    mode: u8,
    sync: bool,
    points: [u8; 17],
    formula_hash: u64,
    formula_len: usize,
    valid: bool,
    pub use_lut: bool,
    pub gen: u32,
    lut: [f32; LUT_LEN + 1],
}

impl Default for GenCache {
    fn default() -> Self {
        Self {
            mode: 0,
            sync: false,
            points: [0; 17],
            formula_hash: 0,
            formula_len: 0,
            valid: false,
            use_lut: false,
            gen: 0,
            lut: [0.; LUT_LEN + 1],
        }
    }
}

impl GenCache {
    pub fn sync(&mut self, g: &crate::studio::Generator) -> bool {
        let hash = g.formula.hash();
        let len = g.formula.op_len();
        if self.valid
            && self.mode == g.mode
            && self.sync == g.sync
            && self.points == g.points
            && self.formula_hash == hash
            && self.formula_len == len
        {
            return false;
        }
        self.mode = g.mode;
        self.sync = g.sync;
        self.points = g.points;
        self.formula_hash = hash;
        self.formula_len = len;
        self.valid = true;
        self.gen = self.gen.wrapping_add(1);
        if g.mode == 5 && g.formula.is_phase_only() && !g.formula.is_constant() {
            let zero = [0.; SOURCES.len()];
            for (i, dst) in self.lut.iter_mut().enumerate() {
                let t = i as f32 / LUT_LEN as f32;
                *dst = g.formula.evaluate(t, g.sample(t), &zero);
            }
            self.use_lut = true;
        } else {
            self.use_lut = false;
        }
        true
    }

    #[inline(always)]
    pub fn sample_lut(&self, t: f32) -> f32 {
        let p = t.clamp(0., 1.) * LUT_LEN as f32;
        let i = (p as usize).min(LUT_LEN - 1);
        let a = self.lut[i];
        a + (p - i as f32) * (self.lut[i + 1] - a)
    }
}

#[derive(Clone, Copy)]
pub struct GestureCache {
    mode: crate::studio::ExpressionMode,
    spec: crate::studio::GestureSpec,
    formula_hash: u64,
    formula_len: usize,
    valid: bool,
    pub exp: f32,
    pub tilt_amt: f32,
    pub slide_amt: f32,
    pub use_lut: bool,
    pub gen: u32,
    lut: [f32; LUT_LEN + 1],
}

impl Default for GestureCache {
    fn default() -> Self {
        Self {
            mode: crate::studio::ExpressionMode::Direct,
            spec: crate::studio::GestureSpec::default(),
            formula_hash: 0,
            formula_len: 0,
            valid: false,
            exp: 1.,
            tilt_amt: 0.,
            slide_amt: 0.,
            use_lut: false,
            gen: 0,
            lut: [0.; LUT_LEN + 1],
        }
    }
}

impl GestureCache {
    pub fn sync(&mut self, g: &crate::studio::GestureGenerator) -> bool {
        let hash = g.formula.hash();
        let len = g.formula.op_len();
        if self.valid
            && self.mode == g.mode
            && self.spec == g.spec
            && self.formula_hash == hash
            && self.formula_len == len
        {
            return false;
        }
        self.mode = g.mode;
        self.spec = g.spec;
        self.formula_hash = hash;
        self.formula_len = len;
        self.valid = true;
        self.gen = self.gen.wrapping_add(1);
        self.exp = (2. * (g.spec.curve.clamp(0., 1.) - 0.5) * 2.).exp2();
        self.tilt_amt = (g.spec.key_tilt - 0.5) * 2.;
        self.slide_amt = (g.spec.slide_mod - 0.5) * 2.;
        if g.mode == crate::studio::ExpressionMode::Formula
            && g.formula.is_phase_only()
            && !g.formula.is_constant()
        {
            let zero = [0.; SOURCES.len()];
            for (i, dst) in self.lut.iter_mut().enumerate() {
                let t = i as f32 / LUT_LEN as f32;
                *dst = g.formula.evaluate(t, 0., &zero);
            }
            self.use_lut = true;
        } else {
            self.use_lut = false;
        }
        true
    }

    #[inline(always)]
    pub fn sample_lut(&self, t: f32) -> f32 {
        let p = t.clamp(0., 1.) * LUT_LEN as f32;
        let i = (p as usize).min(LUT_LEN - 1);
        let a = self.lut[i];
        a + (p - i as f32) * (self.lut[i + 1] - a)
    }

    #[inline]
    pub fn evaluate_shaped(&self, base: f32, key: f32, slide: f32, pressure: f32) -> f32 {
        let shaped = if base == 0. || base == 1. || self.exp == 1. {
            base
        } else {
            base.powf(self.exp)
        };
        let key_scale = if self.tilt_amt >= 0. {
            1. - self.tilt_amt * (1. - key)
        } else {
            1. + self.tilt_amt * key
        };
        let slide_val = if self.slide_amt >= 0. {
            1. - self.slide_amt * (1. - slide)
        } else {
            1. + self.slide_amt * slide
        };
        let out = match self.spec.combine {
            1 => (shaped + 0.5 * (slide * self.slide_amt.max(0.) + key * self.tilt_amt.max(0.)))
                .clamp(0., 1.),
            2 => shaped * if pressure > 0.15 { pressure } else { 0. },
            3 => (1. - shaped) * key_scale,
            _ => shaped * key_scale * slide_val,
        };
        out.clamp(0., 1.)
    }
}

pub struct ModCache {
    pub lfos: [LfoCache; 2],
    pub curves: [LfoCache; 6],
    pub curve_base_hz: [f32; 6],
    pub curve_bounds: [(usize, usize); 4],
    pub generators: [GenCache; 2],
    pub gestures: [GestureCache; EXPRESSION_SOURCES.len()],
    last_rates: [f32; 6],
    last_bpm: f32,
    last_hold: [u8; 4],
    last_loop_from: [u8; 4],
    curves_valid: bool,
    pub dz_decay_dt: u32,
    pub dz_decay: f32,
    pad_speed_key: [u32; 3],
    pad_speed_val: f32,
    pub demand_mask: u64,
    pub direct_routes: bool,
    pub timing_active: bool,
    pub design_gen: u64,
    pub structural_gen: u64,
    last_route_gen: u64,
    last_mixer_gen: u64,
    last_preview: Option<crate::morph::Preview>,
    last_bypass: SectionBypass,
    last_input: crate::input::InputDesign,
    last_engines: [crate::assets::Kind; 3],
    last_amp_mode: crate::performance::AmpMode,
    last_eco: bool,
    last_filter_post_drive: [bool; FILTERS],
    last_timing_key: u16,
    last_math_ops: [u32; 6],
    structural_valid: bool,
}

impl Default for ModCache {
    fn default() -> Self {
        Self {
            lfos: Default::default(),
            curves: Default::default(),
            curve_base_hz: [0.; 6],
            curve_bounds: [(0, 0); 4],
            generators: Default::default(),
            gestures: Default::default(),
            last_rates: [f32::NAN; 6],
            last_bpm: f32::NAN,
            last_hold: [u8::MAX; 4],
            last_loop_from: [u8::MAX; 4],
            curves_valid: false,
            dz_decay_dt: u32::MAX,
            dz_decay: 1.,
            pad_speed_key: [u32::MAX; 3],
            pad_speed_val: 0.,
            demand_mask: u64::MAX,
            direct_routes: false,
            timing_active: false,
            design_gen: 1,
            structural_gen: 1,
            last_route_gen: u64::MAX,
            last_mixer_gen: u64::MAX,
            last_preview: None,
            last_bypass: SectionBypass::default(),
            last_input: crate::input::InputDesign::default(),
            last_engines: Default::default(),
            last_amp_mode: crate::performance::AmpMode::Envelope,
            last_eco: false,
            last_filter_post_drive: [false; FILTERS],
            last_timing_key: u16::MAX,
            last_math_ops: [u32::MAX; 6],
            structural_valid: false,
        }
    }
}

impl ModCache {
    #[inline]
    pub fn invalidate_structural(&mut self) {
        self.structural_valid = false;
    }
    #[inline(always)]
    pub fn curve_hz(&self, j: usize, note: u8) -> f32 {
        self.curves[j].hz_with_base(self.curve_base_hz[j], note)
    }

    #[inline(always)]
    pub fn dz_decay(&mut self, dt: f32) -> f32 {
        let bits = dt.to_bits();
        if self.dz_decay_dt != bits {
            self.dz_decay_dt = bits;
            self.dz_decay = (-dt / 0.06).exp();
        }
        self.dz_decay
    }

    #[inline(always)]
    pub fn pad_speed(&mut self, n: f32, mode: f32, bpm: f32) -> f32 {
        let key = [n.to_bits(), mode.to_bits(), bpm.to_bits()];
        if self.pad_speed_key != key {
            self.pad_speed_key = key;
            self.pad_speed_val = crate::studio::pad_speed(n, mode, bpm);
        }
        self.pad_speed_val
    }

    pub fn sync(
        &mut self,
        settings: &Settings,
        routes: &crate::morph::SoundRoutes,
        mixer: &crate::morph::Mixer,
        base_knobs: &[f32; N],
        preview: Option<crate::morph::Preview>,
    ) {
        let d = &settings.design;
        let mut dirty = false;
        for j in 0..2 {
            dirty |= self.lfos[j].sync(&d.lfos[j]);
            dirty |= self.generators[j].sync(&d.generators[j]);
        }
        let mut curves_dirty = false;
        for j in 0..6 {
            curves_dirty |= self.curves[j].sync(&d.curves.shapes[j]);
        }
        if !self.curves_valid
            || curves_dirty
            || self.last_rates != d.curves.rates
            || self.last_bpm.to_bits() != settings.bpm.to_bits()
            || self.last_hold != d.curves.hold
            || self.last_loop_from != d.curves.loop_from
        {
            self.last_rates = d.curves.rates;
            self.last_bpm = settings.bpm;
            self.last_hold = d.curves.hold;
            self.last_loop_from = d.curves.loop_from;
            self.curves_valid = true;
            for j in 0..6 {
                let l = &d.curves.shapes[j];
                self.curve_base_hz[j] = if l.division == 0 {
                    rate(d.curves.rates[j])
                } else {
                    settings.bpm / 60. * 2f32.powi(4 - l.division.min(8) as i32)
                };
            }
            for j in 0..4 {
                self.curve_bounds[j] = d.curves.bounds(j + 2);
            }
            dirty = true;
        }
        for j in 0..EXPRESSION_SOURCES.len() {
            dirty |= self.gestures[j].sync(&d.gestures[j]);
        }
        let math_ops = [
            base_knobs[MATH].to_bits(),
            base_knobs[MATH + 1].to_bits(),
            base_knobs[MATH + 2].to_bits(),
            base_knobs[MATH + 7].to_bits(),
            base_knobs[MATH + 8].to_bits(),
            base_knobs[MATH + 9].to_bits(),
        ];
        let timing_key = d.timing.0[0].key;
        self.timing_active = timing_key != 0;
        if !self.structural_valid
            || self.last_bypass != d.bypass
            || self.last_input != d.input
            || self.last_engines != settings.engines
            || self.last_amp_mode != settings.amp_mode
            || self.last_eco != d.eco
            || self.last_filter_post_drive != d.filter_post_drive
        {
            self.last_bypass = d.bypass;
            self.last_input = d.input;
            self.last_engines = settings.engines;
            self.last_amp_mode = settings.amp_mode;
            self.last_eco = d.eco;
            self.last_filter_post_drive = d.filter_post_drive;
            self.structural_valid = true;
            self.structural_gen = self.structural_gen.wrapping_add(1);
            dirty = true;
        }
        if dirty
            || self.last_route_gen != routes.gen
            || self.last_mixer_gen != mixer.gen
            || self.last_preview != preview
            || self.last_timing_key != timing_key
            || self.last_math_ops != math_ops
        {
            self.last_route_gen = routes.gen;
            self.last_mixer_gen = mixer.gen;
            self.last_preview = preview;
            self.last_timing_key = timing_key;
            self.last_math_ops = math_ops;
            self.design_gen = self.design_gen.wrapping_add(1);
            self.direct_routes = routes.direct(d);
            self.demand_mask = Self::compute_demand(d, routes, mixer, base_knobs, preview);
        }
    }

    fn compute_demand(
        d: &Design,
        routes: &crate::morph::SoundRoutes,
        mixer: &crate::morph::Mixer,
        base_knobs: &[f32; N],
        preview: Option<crate::morph::Preview>,
    ) -> u64 {
        if routes.is_dense() {
            return u64::MAX;
        }
        let mut mask = routes.demand_mask(d) | mixer.demand_mask();
        match preview {
            Some(crate::morph::Preview::Sound(s, k, _)) => {
                mask |= 1u64 << s;
                let code = d.modifiers.get(s, k);
                if code & MUTE == 0 {
                    if let Some(v) = code.checked_sub(1).filter(|&v| (v as usize) < SOURCES.len()) {
                        mask |= 1u64 << v;
                    }
                }
            }
            Some(crate::morph::Preview::Scene(s, slot, _)) => {
                mask |= 1u64 << s;
                let code = d.scene_via[s][slot];
                if code & MUTE == 0 {
                    if let Some(v) = code.checked_sub(1).filter(|&v| (v as usize) < SOURCES.len()) {
                        mask |= 1u64 << v;
                    }
                }
            }
            None => {}
        }
        Self::source_dependencies(d, base_knobs, mask, |key| routes.touches_key(key))
    }

    pub(crate) fn source_dependencies(
        d: &Design,
        base_knobs: &[f32; N],
        mut mask: u64,
        touches: impl Fn(usize) -> bool,
    ) -> u64 {
        if base_knobs[AUDIO] > 0.0001 || touches(AUDIO) {
            mask |= 1u64 << 0;
        }
        if base_knobs[AUDIO + 1] > 0.0001 || touches(AUDIO + 1) {
            mask |= 1u64 << 1;
        }
        if base_knobs[AUDIO_EXT_MAIN] > 0.0001 || touches(AUDIO_EXT_MAIN) {
            mask |= 1u64 << MAIN_MOD;
        }
        if base_knobs[AUDIO_EXT_AUX] > 0.0001 || touches(AUDIO_EXT_AUX) {
            mask |= 1u64 << AUX_MOD;
        }
        // Transitive closure across Math, Formula generators, and Gesture generators.
        for _ in 0..4 {
            let prev = mask;
            for j in 0..2 {
                if mask & (1u64 << (9 + j)) != 0 {
                    let base = MATH + j * 7;
                    let op_active = crate::studio::pick(base_knobs[base], crate::studio::OPS.len()) != 0
                        || touches(base);
                    if op_active {
                        if touches(base + 1) || touches(base + 2) {
                            return u64::MAX;
                        }
                        let a = crate::studio::pick(base_knobs[base + 1], SOURCES.len());
                        let b = crate::studio::pick(base_knobs[base + 2], SOURCES.len());
                        mask |= (1u64 << a) | (1u64 << b);
                    }
                }
                if mask & (1u64 << (11 + j)) != 0 {
                    let g = &d.generators[j];
                    if g.mode == 5 {
                        mask |= g.formula.source_mask();
                    }
                }
            }
            for (j, &src_id) in EXPRESSION_SOURCES.iter().enumerate() {
                if mask & (1u64 << src_id) != 0 {
                    let g = &d.gestures[j];
                    match g.mode {
                        crate::studio::ExpressionMode::Direct => {}
                        crate::studio::ExpressionMode::Formula => {
                            mask |= g.formula.source_mask();
                            if g.formula.uses_phase() && d.generators[0].mode != 0 {
                                mask |= 1u64 << 11;
                            }
                        }
                        crate::studio::ExpressionMode::Shaped => {
                            mask |= 1u64 << SLIDE;
                            if g.spec.combine == 2 {
                                mask |= 1u64 << PRESSURE;
                            }
                            let drv = match g.spec.driver {
                                0 => PRESSURE,
                                1 => STRIKE_SOURCE,
                                2 => SLIDE,
                                3 => KEY_SOURCE,
                                4 => VELOCITY,
                                5 => 2,
                                6 => 0,
                                _ => 2,
                            };
                            mask |= 1u64 << drv;
                        }
                    }
                }
            }
            if mask == prev {
                break;
            }
        }
        mask
    }
}

#[derive(Clone, Copy)]
pub struct Extra {
    random: [Random; 2],
    pub phases: [f32; 6],
    prev_phases: [f32; 6],
    levels: [f32; 6],
    release_from: [f32; 4],
    cached_gen: [u32; 6],
    cached_phase: [u32; 6],
    released: bool,
    started: bool,
}
impl Default for Extra {
    fn default() -> Self {
        Self {
            random: [Random::default(); 2],
            phases: [0.; 6],
            prev_phases: [f32::NAN; 6],
            levels: [0.; 6],
            release_from: [0.; 4],
            cached_gen: [u32::MAX; 6],
            cached_phase: [u32::MAX; 6],
            released: false,
            started: false,
        }
    }
}
impl Extra {
    pub fn sync_free(&mut self, shared: &Self, settings: &Settings) {
        for i in 0..2 {
            if settings.design.curves.shapes[i].mode == 1 {
                self.phases[i] = shared.phases[i];
                self.levels[i] = shared.levels[i];
                self.cached_gen[i] = shared.cached_gen[i];
                self.cached_phase[i] = shared.cached_phase[i];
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
            self.cached_phase[2..].fill(u32::MAX);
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
    #[allow(dead_code)]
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
            random.advance_knob(dt, k[RANDOM + j]);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn advance_cached(
        &mut self,
        dt: f32,
        k: &[f32; N],
        settings: &Settings,
        cache: &ModCache,
        shared: Option<&Self>,
        mask: u64,
        note: u8,
    ) {
        let curves = &settings.design.curves;
        for (j, l) in curves.shapes.iter().enumerate() {
            if mask & (1u64 << (15 + j)) == 0 {
                continue;
            }
            let c = &cache.curves[j];
            let phase = &mut self.phases[j];
            if j < 2 {
                if l.mode == 1 && !l.keytrack {
                    if let Some(sh) = shared {
                        *phase = sh.phases[j];
                        self.levels[j] = sh.levels[j];
                        self.cached_phase[j] = sh.cached_phase[j];
                        self.cached_gen[j] = sh.cached_gen[j];
                        continue;
                    }
                }
                if l.mode == 2 && *phase >= 1. && self.cached_gen[j] == c.gen {
                    continue;
                }
                let step = dt * cache.curve_hz(j, note);
                l.advance(phase, step);
                let pb = phase.to_bits();
                if pb != self.cached_phase[j] || self.cached_gen[j] != c.gen {
                    self.levels[j] = c.sample(*phase, 0.);
                    self.cached_phase[j] = pb;
                    self.cached_gen[j] = c.gen;
                }
            } else if self.started {
                if !l.keytrack && !self.released {
                    if let Some(sh) = shared {
                        if sh.started
                            && !sh.released
                            && phase.to_bits() == sh.prev_phases[j].to_bits()
                            && sh.cached_gen[j] == c.gen
                        {
                            self.prev_phases[j] = *phase;
                            *phase = sh.phases[j];
                            self.levels[j] = sh.levels[j];
                            self.cached_phase[j] = sh.cached_phase[j];
                            self.cached_gen[j] = sh.cached_gen[j];
                            continue;
                        }
                    }
                }
                self.prev_phases[j] = *phase;
                let nodes = l.nodes();
                let (start_idx, hold_idx) = cache.curve_bounds[j - 2];
                let hold = nodes[hold_idx];
                if l.mode == 2 {
                    if *phase >= 1. && self.cached_gen[j] == c.gen {
                        continue;
                    }
                    let step = dt * cache.curve_hz(j, note);
                    *phase = (*phase + step).min(1.);
                } else if self.released {
                    if *phase >= 1. && self.cached_phase[j] == 1.0f32.to_bits() && self.cached_gen[j] == c.gen {
                        continue;
                    }
                    let step = dt * cache.curve_hz(j, note);
                    if *phase < hold.x {
                        *phase = hold.x;
                    }
                    *phase = (*phase + step).min(1.);
                    let u = ((*phase - hold.x) / (1. - hold.x).max(0.0001)).clamp(0., 1.);
                    let t = u - hold.bend.clamp(-1., 1.) * u * (1. - u);
                    self.levels[j] = if hold_idx + 2 == nodes.len() {
                        self.release_from[j - 2] * (1. - t)
                    } else {
                        let next = nodes[hold_idx + 1];
                        if *phase < next.x {
                            let v =
                                ((*phase - hold.x) / (next.x - hold.x).max(0.0001)).clamp(0., 1.);
                            let from = self.release_from[j - 2];
                            from + ((next.y + 1.) * 0.5 - from)
                                * (v - hold.bend.clamp(-1., 1.) * v * (1. - v))
                        } else {
                            (c.sample(*phase, 0.) + 1.) * 0.5
                        }
                    };
                    self.cached_phase[j] = phase.to_bits();
                    self.cached_gen[j] = c.gen;
                    continue;
                } else if l.mode == 1 && nodes.len() > 3 {
                    let step = dt * cache.curve_hz(j, note);
                    if *phase + step >= hold.x {
                        let start = nodes[start_idx].x;
                        *phase = start + (*phase + step - start) % (hold.x - start).max(0.0001);
                    } else {
                        *phase = (*phase + step).min(hold.x);
                    }
                } else {
                    if *phase >= hold.x
                        && self.cached_phase[j] == hold.x.to_bits()
                        && self.cached_gen[j] == c.gen
                    {
                        continue;
                    }
                    let step = dt * cache.curve_hz(j, note);
                    *phase = (*phase + step).min(hold.x);
                }
                let pb = phase.to_bits();
                if pb != self.cached_phase[j] || self.cached_gen[j] != c.gen {
                    self.levels[j] = (c.sample(*phase, 0.) + 1.) * 0.5;
                    self.cached_phase[j] = pb;
                    self.cached_gen[j] = c.gen;
                }
            }
        }
        for (j, random) in self.random.iter_mut().enumerate() {
            if mask & (1u64 << (7 + j)) != 0 {
                random.advance_knob(dt, k[RANDOM + j]);
            }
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
