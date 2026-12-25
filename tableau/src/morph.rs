//! Performance routing lives outside the sound captured in a scene. Render
//! only from fixed-size copies so voices never access the editor's bank.
use crate::{
    modulation::{Extra, Settings},
    patch::*,
    voice::Envelope,
};

pub type Weights = [f32; STORED_SLOTS];
pub type Sources = [f32; SOURCES.len()];
pub const CONNECTIONS: usize = STORED_SLOTS * SOURCES.len();

pub const fn connection(source: usize, slot: usize) -> usize {
    source * STORED_SLOTS + slot
}
pub const fn pair(k: usize) -> (usize, usize) {
    (k / STORED_SLOTS, k % STORED_SLOTS)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Route {
    pub depth: f32,
    pub bipolar: bool,
    pub per_note: bool,
    pub bypass: bool,
}

impl Route {
    pub fn active(self) -> bool {
        self.depth != 0. && !self.bypass
    }

    pub(crate) fn offset(
        self,
        s: usize,
        value: f32,
        map: u8,
        response: &crate::studio::Responses,
    ) -> f32 {
        if !self.active() {
            return 0.;
        }
        let x = match (is_lfo(s), self.bipolar) {
            (true, false) => (value + 1.) * 0.5,
            (false, true) => value * 2. - 1.,
            _ => value,
        };
        self.depth * response.map(map, x)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Preview {
    Sound(usize, usize, Option<f32>),
    Scene(usize, usize, Option<f32>),
}

pub const SOUND_DROP: f32 = 0.2;

impl Patch {
    // Audition and commit use the same depth. A source dropped on the
    // upper limit of a pad must have room to move into the shape.
    pub fn drop_depth(&self, key: usize) -> f32 {
        let pad_axis = matches!(
            key,
            22 | 24 | 26 | 28 | 30 | 48 | 80 | CURVE3 | CURVE3_Y | BLEND_X | BLEND_Y
        ) || (CURVE_Y..CORE_PAD).contains(&key)
            || core_axis_filter(key).is_some();
        if pad_axis && self.knobs[key] > 1. - SOUND_DROP {
            -SOUND_DROP
        } else {
            SOUND_DROP
        }
    }

    pub fn idle_blend(&self, j: usize) -> Option<usize> {
        let blend = FILTER_TONES[j] + 1;
        (self.knobs[blend] == 0. && self.depth.iter().all(|row| row[blend] == 0.)).then_some(blend)
    }

    pub fn preview_depth(&self, source: usize, key: usize) -> f32 {
        let depth = self.depth[source][key];
        if depth.abs() < 1e-5 {
            self.drop_depth(key)
        } else {
            depth
        }
    }

    pub fn preview_route(&mut self, source: usize, key: usize, amount: Option<f32>) {
        let depth = amount.unwrap_or_else(|| self.preview_depth(source, key));
        if depth.abs() >= 1e-5 && self.depth[source][key].abs() < 1e-5 {
            if let Some(blend) = core_axis_filter(key).and_then(|j| self.idle_blend(j)) {
                self.knobs[blend] = 1.;
            }
        }
        self.depth[source][key] = depth;
    }
}

pub fn scene_drop(manual: f32) -> f32 {
    if manual > 0.5 {
        -manual
    } else {
        1. - manual
    }
}

impl Default for Mixer {
    fn default() -> Self {
        Self {
            responses: Default::default(),
            routes: [Route::default(); CONNECTIONS],
            manual: Weights::default(),
            enabled: [false; 6],
            destinations: vec![Patch::default(); SLOTS.len()].into_boxed_slice(),
            active: false,
            poly: false,
            via: Default::default(),
            active_sources: [0; 6],
            maps: [[0; 6]; SOURCES.len()],
        }
    }
}
pub struct Mixer {
    pub responses: crate::studio::Responses,
    active_sources: [u32; 6],
    pub via: [[u8; 6]; SOURCES.len()],
    pub maps: [[u8; 6]; SOURCES.len()],
    pub routes: [Route; CONNECTIONS],
    pub manual: Weights,
    pub enabled: [bool; STORED_SLOTS],
    pub destinations: Box<[Patch]>,
    pub active: bool,
    pub poly: bool,
}

impl Mixer {
    // Keep the destination storage allocated through audio-thread resets.
    pub fn clear(&mut self) {
        self.routes.fill(Route::default());
        self.active_sources.fill(0);
        self.manual.fill(0.);
        self.enabled.fill(false);
        self.active = false;
        self.poly = false;
        self.maps.fill([0; 6]);
        self.via.fill([0; 6]);
        self.responses = Default::default();
    }
    pub fn update(&mut self, bank: &Bank, manual: Weights, routes: [Route; CONNECTIONS]) {
        self.routes = routes;
        self.active_sources.fill(0);
        self.manual = manual;
        self.manual[SLOTS.len()..].fill(0.);
        self.active = false;
        self.poly = false;
        for (i, slot) in bank.slots.iter().enumerate() {
            self.enabled[i] = slot.is_some();
            if slot.is_none() {
                continue;
            }
            for s in 0..SOURCES.len() {
                let r = routes[connection(s, i)];
                if r.active() {
                    self.active_sources[i] |= 1 << s;
                    self.active = true;
                    self.poly |= r.per_note;
                }
            }
        }
        if self.active {
            for (i, target) in self.destinations.iter_mut().enumerate() {
                bank.overlay_into(i, &bank.base, target);
            }
        }
    }

    #[cfg(test)]
    pub fn weights(&self, shared: Sources, voice: Option<Sources>) -> Weights {
        self.mix_feeds((&shared).into(), voice.as_ref().map(Into::into))
    }
    pub fn mix_feeds(
        &self,
        shared: crate::timing::Feed<'_>,
        voice: Option<crate::timing::Feed<'_>>,
    ) -> Weights {
        std::array::from_fn(|i| {
            if !self.enabled[i] {
                return 0.;
            }
            let mut weight = self.manual[i];
            // Walk only connected sources in the original summation order.
            let mut mask = self.active_sources[i];
            while mask != 0 {
                let s = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let map = &self.maps[s];
                let r = self.routes[connection(s, i)];
                if r.per_note {
                    if let Some(local) = voice {
                        weight += r.offset(s, local.at(s, N + i), map[i], &self.responses)
                            * crate::modulation::via(self.via[s][i], local.raw);
                    }
                } else {
                    weight += r.offset(s, shared.at(s, N + i), map[i], &self.responses)
                        * crate::modulation::via(self.via[s][i], shared.raw);
                }
            }
            weight.clamp(0., 1.)
        })
    }

    pub fn blend(&self, cue: &Patch, weights: Weights) -> Patch {
        if !self.active {
            return *cue;
        }
        cue.blend(weights, |i| self.destinations[i])
    }

    pub fn blend_into(
        &self,
        cue: &Patch,
        weights: Weights,
        out_knobs: &mut [f32; N],
        out_depth: &mut [[f32; N]; SOURCES.len()],
    ) {
        out_knobs.copy_from_slice(&cue.knobs);
        for (dst, src) in out_depth.iter_mut().zip(&cue.depth) {
            dst.copy_from_slice(src);
        }
        if !self.active {
            return;
        }
        blend_steps(weights, |i, ratio| {
            let target = &self.destinations[i];
            if let Some(t) = ratio {
                for (v, x) in out_knobs.iter_mut().zip(&target.knobs) {
                    *v += t * (*x - *v);
                }
                for (row, dest) in out_depth.iter_mut().zip(&target.depth) {
                    for (v, x) in row.iter_mut().zip(dest) {
                        *v += t * (*x - *v);
                    }
                }
            } else {
                out_knobs.copy_from_slice(&target.knobs);
                for (dst, src) in out_depth.iter_mut().zip(&target.depth) {
                    dst.copy_from_slice(src);
                }
            }
        });
        for v in out_knobs.iter_mut() {
            *v = v.clamp(0., 1.);
        }
        for row in out_depth.iter_mut() {
            for v in row.iter_mut() {
                *v = v.clamp(-1., 1.);
            }
        }
    }

    pub fn mix_into_patch(&self, cue: &Patch, weights: Weights, out: &mut Patch) {
        self.blend_into(cue, weights, &mut out.knobs, &mut out.depth);
    }
}

/// The shared gate follows the chord, not the most recently stolen voice.
/// Only the previous control tick supplies feedback into the drivers.
#[derive(Clone, Copy)]
pub struct Shared {
    pub processor: crate::studio::Processor,
    pub timing: crate::timing::State,
    pub orbit: f32,
    pub note: u8,
    pub seed: u32,
    pub extra: Extra,
    pub phase: [f32; 2],
    pub envelope: Envelope,
    pub velocity: f32,
    pub wheel: f32,
    pub sources: Sources,
    pub weights: Weights,
    pub sound: Patch,
    pub drivers: [f32; N],
    pub gate: bool,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            processor: Default::default(),
            timing: Default::default(),
            orbit: 0.,
            phase: [0.; 2],
            envelope: Envelope::default(),
            velocity: 0.,
            wheel: 0.,
            sources: Sources::default(),
            weights: Weights::default(),
            sound: Patch::default(),
            drivers: [0.; N],
            gate: false,
            note: 60,
            seed: 0,
            extra: Extra::default(),
        }
    }
}
impl Shared {
    pub fn clear(&mut self) {
        self.processor = Default::default();
        self.timing = Default::default();
        self.orbit = 0.;
        self.phase = [0.; 2];
        self.envelope = Envelope::default();
        self.velocity = 0.;
        self.wheel = 0.;
        self.sources = Sources::default();
        self.weights = Weights::default();
        self.sound.knobs.fill(0.);
        for row in &mut self.sound.depth {
            row.fill(0.);
        }
        self.drivers.fill(0.);
        self.gate = false;
        self.note = 60;
        self.seed = 0;
        self.extra = Extra::default();
    }

    pub fn prepare(
        &mut self,
        cue: &Patch,
        routing: (&Mixer, &SoundRoutes),
        gate: bool,
        dt: f32,
        settings: &Settings,
        right: bool,
        input_mod: [f32; 2],
    ) {
        let (mixer, routes) = routing;
        if gate && !self.gate {
            self.envelope = Envelope::default();
            let previous = self.extra;
            self.extra = Extra::start(self.seed);
            self.extra.sync_free(&previous, settings);
            for (phase, lfo) in self.phase.iter_mut().zip(&settings.design.lfos) {
                if lfo.mode != 1 {
                    *phase = 0.;
                }
            }
            self.drivers = cue.knobs;
        } else if !gate && self.gate {
            self.envelope.release();
            self.extra.release();
        }
        self.gate = gate;
        let k = &self.drivers;
        self.sources[..5].copy_from_slice(&[
            settings.design.lfos[0].value(self.phase[0], k[RATE_1 + 1], right),
            settings.design.lfos[1].value(self.phase[1], k[RATE_2 + 1], right),
            self.envelope.level,
            self.velocity,
            self.wheel,
        ]);
        self.extra.write(&mut self.sources, settings.macros);
        self.sources[KEY_SOURCE] = ((self.note as f32 - 21.) / 87.).clamp(0., 1.);
        self.sources[STRIKE_SOURCE] = if gate { self.velocity } else { 0. };
        self.sources[MAIN_MOD..=AUX_MOD].copy_from_slice(&input_mod);
        self.processor.process(k, &mut self.sources, dt, right);
        let ctx = crate::formula::Context {
            key: self.sources[KEY_SOURCE],
            dz: self.sources[STRIKE_SOURCE],
            gate: if gate { 1. } else { 0. },
            env: self.envelope.level,
        };
        self.processor
            .generate_with(settings, &mut self.sources, ctx, dt, gate);
        self.processor
            .evaluate_gestures(settings, &mut self.sources, ctx, dt);
        self.timing
            .advance(&settings.design.timing, &self.sources, dt);
        let feed = self.timing.feed(&self.sources);
        self.weights = mixer.mix_feeds(feed, None);
        self.orbit = settings.design.pad.advance(self.orbit, dt, k, settings.bpm);
        settings
            .design
            .pad
            .apply(&mut self.weights, mixer.enabled, k, self.orbit, self.note);
        routes.mix_into(&mut self.sound, mixer, cue, self.weights);
        // A sound route such as Wheel -> LFO rate also drives the shared
        // LFO. Sample the scene sources once, then advance the next tick.
        self.drivers = routes.apply_shared(&self.sound, feed, &settings.design);
        self.extra.advance(dt, &self.drivers, settings, self.note);
        for (i, phase) in self.phase.iter_mut().enumerate() {
            let lfo = &settings.design.lfos[i];
            lfo.advance(
                phase,
                dt * lfo.hz(self.drivers[RATE_1 + 2 * i], settings.bpm, self.note),
            );
        }
        if gate || self.envelope.level > 0. {
            let k = &self.drivers;
            let speed = [ATTACK, DECAY, RELEASE].map(|i| dt / seconds(k[i]));
            self.envelope.advance(speed, k[SUSTAIN]);
        }
    }
}

// Most patches use only a few of the 6,762 possible sound routes. During
// configuration collect the union of both fade endpoints and all scenes.
// The full path remains available for dense patches and temporary previews.
const SPARSE_LIMIT: usize = 96;
pub struct SoundRoutes {
    changes: [usize; N],
    count: usize,
    pairs: [(usize, usize); SPARSE_LIMIT],
    len: usize,
}
impl Default for SoundRoutes {
    fn default() -> Self {
        Self {
            changes: [0; N],
            count: 0,
            pairs: [(0, 0); SPARSE_LIMIT],
            len: 0,
        }
    }
}
impl SoundRoutes {
    pub fn collect(&mut self, mixer: &Mixer, from: &Patch, to: &Patch) {
        self.len = 0;
        // Every voice uses the same set of potentially changing controls.
        self.count = 0;
        if mixer.active {
            for i in 0..N {
                if from.knobs[i] != to.knobs[i]
                    || mixer
                        .destinations
                        .iter()
                        .any(|p| p.knobs[i] != from.knobs[i])
                {
                    self.changes[self.count] = i;
                    self.count += 1;
                }
            }
        }
        // Accumulate one row at a time in contiguous passes. This avoids
        // jumping between six large patches for every empty route.
        for s in 0..SOURCES.len() {
            let mut used = [false; N];
            let mut include = |row: &[f32; N]| {
                for (set, &v) in used.iter_mut().zip(row) {
                    *set |= v != 0.;
                }
            };
            include(&from.depth[s]);
            include(&to.depth[s]);
            if mixer.active {
                for scene in &*mixer.destinations {
                    include(&scene.depth[s]);
                }
            }
            for (i, present) in used.into_iter().enumerate() {
                if present {
                    self.pairs[self.len] = (s, i);
                    self.len += 1;
                    if self.len == SPARSE_LIMIT {
                        return;
                    }
                }
            }
        }
    }
    pub fn mix_into(&self, out: &mut Patch, mixer: &Mixer, cue: &Patch, weights: Weights) {
        if self.len == SPARSE_LIMIT {
            *out = mixer.blend(cue, weights);
            return;
        }
        *out = *cue;
        if !mixer.active {
            return;
        }
        let pairs = &self.pairs[..self.len];
        blend_steps(weights, |index, amount| {
            let p = &mixer.destinations[index];
            if let Some(t) = amount {
                for (v, x) in out.knobs.iter_mut().zip(&p.knobs) {
                    *v += t * (*x - *v);
                }
                for &(s, i) in pairs {
                    let v = &mut out.depth[s][i];
                    *v += t * (p.depth[s][i] - *v);
                }
            } else {
                *out = *p;
            }
        });
        for v in &mut out.knobs {
            *v = v.clamp(0., 1.);
        }
        for &(s, i) in pairs {
            out.depth[s][i] = out.depth[s][i].clamp(-1., 1.);
        }
    }
    // All voices can reuse the same route list when a scene morph is
    // shared. Their LFO, velocity and envelope values are still independent.
    pub fn apply_shared(
        &self,
        p: &Patch,
        sources: crate::timing::Feed<'_>,
        design: &crate::modulation::Design,
    ) -> [f32; N] {
        if self.len == SPARSE_LIMIT {
            return design.modulate(p, sources);
        }
        let mut values = p.knobs;
        for &(s, i) in &self.pairs[..self.len] {
            let depth = p.depth[s][i];
            if depth != 0. {
                values[i] += design.contribution(s, i, sources, depth);
            }
        }
        for &(_, i) in &self.pairs[..self.len] {
            values[i] = values[i].clamp(0., 1.);
        }
        values
    }

    pub fn target(
        &self,
        mixer: &Mixer,
        cue: &Patch,
        weights: Weights,
        sources: crate::timing::Feed<'_>,
        design: &crate::modulation::Design,
    ) -> [f32; N] {
        if self.len == SPARSE_LIMIT {
            return design.modulate(&mixer.blend(cue, weights), sources);
        }
        let pairs = &self.pairs[..self.len];
        let mut values = cue.knobs;
        let mut depths = [0.; SPARSE_LIMIT];
        for (v, &(s, i)) in depths.iter_mut().zip(pairs) {
            *v = cue.depth[s][i];
        }
        blend_steps(weights, |index, amount| {
            let target = &mixer.destinations[index];
            if let Some(t) = amount {
                if self.count < 96 {
                    for &i in &self.changes[..self.count] {
                        values[i] += t * (target.knobs[i] - values[i]);
                    }
                } else {
                    for (v, end) in values.iter_mut().zip(&target.knobs) {
                        *v += t * (*end - *v);
                    }
                }
                for (v, &(s, i)) in depths.iter_mut().zip(pairs) {
                    *v += t * (target.depth[s][i] - *v);
                }
            } else {
                values = target.knobs;
                for (v, &(s, i)) in depths.iter_mut().zip(pairs) {
                    *v = target.depth[s][i];
                }
            }
        });
        for (depth, &(s, i)) in depths.iter().zip(pairs) {
            values[i] += design.contribution(s, i, sources, depth.clamp(-1., 1.));
        }
        for &(_, i) in pairs {
            values[i] = values[i].clamp(0., 1.);
        }
        values
    }
}
