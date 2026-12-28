//! Performance routing lives outside the sound captured in a scene. Render
//! only from fixed-size copies so voices never access the editor's bank.
use crate::{
    modulation::{Extra, Settings},
    patch::*,
    voice::Envelope,
};

pub type Weights = [f32; SLOTS.len()];
pub type Sources = [f32; SOURCES.len()];
pub const CONNECTIONS: usize = SLOTS.len() * SOURCES.len();

/// The largest contribution selects structures that cannot be interpolated.
pub fn dominant_cue(cue: usize, weights: Weights) -> usize {
    let mut high = (1. - weights.iter().sum::<f32>()).max(0.);
    let mut chosen = cue;
    for (i, weight) in weights.into_iter().enumerate() {
        if weight > high {
            chosen = FIRST + i;
            high = weight;
        }
    }
    chosen
}

pub const fn connection(source: usize, slot: usize) -> usize {
    source * SLOTS.len() + slot
}
pub const fn pair(k: usize) -> (usize, usize) {
    (k / SLOTS.len(), k % SLOTS.len())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Route {
    pub depth: f32,
    pub bipolar: bool,
    pub per_note: bool,
    pub bypass: bool,
}

impl Route {
    pub fn initial(source: usize) -> Self {
        Self {
            bipolar: matches!(source, PITCH_WHEEL | GLIDE_VELOCITY),
            ..Self::default()
        }
    }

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
        let x = match (bipolar_source(s), self.bipolar) {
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
            enabled: [false; SLOTS.len()],
            destinations: vec![Patch::default(); SLOTS.len()].into_boxed_slice(),
            active: false,
            poly: false,
            orbit: false,
            via: Default::default(),
            active_sources: [0; SLOTS.len()],
            maps: Default::default(),
        }
    }
}
pub struct Mixer {
    pub responses: crate::studio::Responses,
    active_sources: [u64; SLOTS.len()],
    pub via: crate::modulation::SceneAssignments,
    pub maps: crate::modulation::SceneAssignments,
    pub routes: [Route; CONNECTIONS],
    pub manual: Weights,
    pub enabled: [bool; SLOTS.len()],
    pub destinations: Box<[Patch]>,
    pub active: bool,
    pub poly: bool,
    pub orbit: bool,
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
        self.orbit = false;
        self.maps = Default::default();
        self.via = Default::default();
        self.responses = Default::default();
    }
    #[cfg(test)]
    pub fn update(&mut self, bank: &Bank, manual: Weights, routes: [Route; CONNECTIONS]) {
        self.configure(bank, &Patch::default(), false, manual, routes);
    }

    pub fn configure(
        &mut self,
        bank: &Bank,
        live: &Patch,
        orbit: bool,
        manual: Weights,
        routes: [Route; CONNECTIONS],
    ) {
        self.routes = routes;
        self.active_sources.fill(0);
        self.manual = manual;
        self.orbit = orbit;
        self.active = orbit;
        self.poly = orbit;
        for (i, slot) in bank.slots.iter().enumerate() {
            self.enabled[i] = slot.is_some();
            if slot.is_none() {
                self.manual[i] = 0.;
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
                *target = *bank.scene(i).unwrap_or(live);
                target.use_orbit(live);
            }
        }
    }

    #[cfg(test)]
    pub fn weights(&self, shared: Sources, voice: Option<Sources>) -> Weights {
        self.mix_feeds(
            self.manual,
            (&shared).into(),
            voice.as_ref().map(Into::into),
        )
    }
    pub fn mix_feeds(
        &self,
        amounts: Weights,
        shared: crate::timing::Feed<'_>,
        voice: Option<crate::timing::Feed<'_>>,
    ) -> Weights {
        std::array::from_fn(|i| {
            if !self.enabled[i] {
                return 0.;
            }
            let mut weight = amounts[i];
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

    #[cfg(test)]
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
    // Scene envelopes run on the control clock. Voices already advance their
    // own four envelopes at the oversampled rate.
    envelopes: [Envelope; 4],
    pub velocity: f32,
    pub wheel: f32,
    pub sources: Sources,
    pub weights: Weights,
    pub mix: SceneMix,
    uses_manual_mix: bool,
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
            envelopes: [Envelope::default(); 4],
            velocity: 0.,
            wheel: 0.,
            sources: [0.; SOURCES.len()],
            weights: Weights::default(),
            mix: SceneMix::default(),
            uses_manual_mix: false,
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
        self.envelopes = [Envelope::default(); 4];
        self.velocity = 0.;
        self.wheel = 0.;
        self.sources = [0.; SOURCES.len()];
        self.weights = Weights::default();
        self.uses_manual_mix = false;
        self.mix.invalidate();
        self.mix.patch.knobs.fill(0.);
        for row in &mut self.mix.patch.depth {
            row.fill(0.);
        }
        self.drivers.fill(0.);
        self.gate = false;
        self.note = 60;
        self.seed = 0;
        self.extra = Extra::default();
    }

    // Latch the choice at prepare time. Routing can change between control
    // ticks, but the manual fade only advances on the control clock.
    pub fn sound<'a>(&'a self, manual: &'a Patch) -> &'a Patch {
        if self.uses_manual_mix {
            manual
        } else {
            &self.mix.patch
        }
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
            self.envelopes = [Envelope::default(); 4];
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
            for envelope in &mut self.envelopes {
                envelope.release();
            }
            self.extra.release();
        }
        self.gate = gate;
        let k = &self.drivers;
        self.sources[..5].copy_from_slice(&[
            settings.design.lfos[0].value(self.phase[0], k[RATE_1 + 1], right),
            settings.design.lfos[1].value(self.phase[1], k[RATE_2 + 1], right),
            self.envelopes[0].level,
            self.velocity,
            self.wheel,
        ]);
        self.extra.write(&mut self.sources, settings.macros);
        for (&source, env) in AMP_SOURCES[1..].iter().zip(&self.envelopes[1..]) {
            self.sources[source] = env.level;
        }
        self.sources[KEY_SOURCE] = ((self.note as f32 - 21.) / 87.).clamp(0., 1.);
        self.sources[STRIKE_SOURCE] = if gate { self.velocity } else { 0. };
        self.sources[MAIN_MOD..=AUX_MOD].copy_from_slice(&input_mod);
        self.processor.process(k, &mut self.sources, dt, right);
        let ctx = crate::formula::Context {
            key: self.sources[KEY_SOURCE],
            dz: self.sources[STRIKE_SOURCE],
            gate: if gate { 1. } else { 0. },
            env: self.envelopes[0].level,
        };
        self.processor
            .generate_with(settings, &mut self.sources, ctx, dt, gate);
        self.processor
            .evaluate_gestures(settings, &mut self.sources, ctx, dt);
        self.timing
            .advance(&settings.design.timing, &self.sources, dt);
        let feed = self.timing.feed(&self.sources);
        let mut amounts = mixer.manual;
        self.orbit = settings.design.pad.advance(self.orbit, dt, k, settings.bpm);
        if mixer.orbit {
            settings
                .design
                .pad
                .apply(&mut amounts, mixer.enabled, k, self.orbit, self.note);
        }
        self.weights = mixer.mix_feeds(amounts, feed, None);
        self.uses_manual_mix = !mixer.active;
        if mixer.active {
            self.mix.mix(routes, mixer, cue, self.weights);
        }
        // A sound route such as Wheel -> LFO rate also drives the shared
        // LFO. Sample the scene sources once, then advance the next tick.
        self.drivers = routes.apply_shared(self.sound(cue), feed, &settings.design);
        self.extra.advance(dt, &self.drivers, settings, self.note);
        for (i, phase) in self.phase.iter_mut().enumerate() {
            let lfo = &settings.design.lfos[i];
            lfo.advance(
                phase,
                dt * lfo.hz(self.drivers[RATE_1 + 2 * i], settings.bpm, self.note),
            );
        }
        let k = &self.drivers;
        for (i, envelope) in self.envelopes.iter_mut().enumerate() {
            if i != 0 || gate || envelope.level > 0. {
                let a = ADSR[i];
                let speed = [a, a + 1, a + 3].map(|key| dt / seconds(k[key]));
                envelope.advance(speed, k[a + 2]);
            }
        }
    }
}

// A scene mix contains only the unmodulated sound. Voices with identical
// weights can share that work, but each still applies its own source values.
// One buffer per shared side and one for consecutive per-note evaluations.
#[derive(Clone, Copy)]
pub struct SceneMix {
    patch: Patch,
    initialized: bool,
    weights: Option<Weights>,
    scratch: [f32; N + SPARSE_LIMIT],
}

impl Default for SceneMix {
    fn default() -> Self {
        Self {
            patch: Patch::default(),
            initialized: false,
            weights: None,
            scratch: [0.; N + SPARSE_LIMIT],
        }
    }
}

impl SceneMix {
    // Recollecting routes can remove depths. Seed the full patch once,
    // then only rewrite the knobs and depths that can change.
    pub fn invalidate(&mut self) {
        self.initialized = false;
        self.cue_changed();
    }

    pub fn cue_changed(&mut self) {
        self.weights = None;
    }

    pub fn mix(
        &mut self,
        routes: &SoundRoutes,
        mixer: &Mixer,
        cue: &Patch,
        weights: Weights,
    ) -> &Patch {
        if self.weights != Some(weights) {
            if !mixer.active || routes.len == SPARSE_LIMIT {
                mixer.mix_into_patch(cue, weights, &mut self.patch);
            } else {
                if !self.initialized {
                    self.patch = *cue;
                }
                routes.mix_sparse(&mut self.patch, cue, weights, &mut self.scratch);
            }
            self.initialized = true;
            self.weights = Some(weights);
        }
        &self.patch
    }
}

// Most patches use only a few of the possible sound routes. During
// configuration collect the union of both fade endpoints and all scenes.
// The full path remains available for dense patches and temporary previews.
// A few hundred connected routes still cost much less than evaluating
// every cell for each voice. Keep the bounded list off the audio stack.
const SPARSE_LIMIT: usize = 1024;
// At this many routes a contiguous clamp is cheaper, and it pays to
// check whether voices can use the direct modulation loop.
const INDEX_LIMIT: usize = 96;
pub struct SoundRoutes {
    changes: [usize; N],
    count: usize,
    pairs: Box<[(usize, usize)]>,
    varying: Box<[usize]>,
    varying_len: usize,
    targets: [Box<[f32]>; SLOTS.len()],
    len: usize,
}
impl Default for SoundRoutes {
    fn default() -> Self {
        Self {
            changes: [0; N],
            count: 0,
            pairs: vec![(0, 0); SPARSE_LIMIT].into_boxed_slice(),
            varying: vec![0; SPARSE_LIMIT].into_boxed_slice(),
            varying_len: 0,
            targets: std::array::from_fn(|_| vec![0.; N + SPARSE_LIMIT].into_boxed_slice()),
            len: 0,
        }
    }
}
impl SoundRoutes {
    pub fn collect(&mut self, mixer: &Mixer, from: &Patch, to: &Patch) {
        self.len = 0;
        self.varying_len = 0;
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
                    // An invariant route still contributes to every note,
                    // but its depth is already present in the seeded patch.
                    if from.depth[s][i] != to.depth[s][i]
                        || (mixer.active
                            && mixer
                                .destinations
                                .iter()
                                .any(|p| p.depth[s][i] != from.depth[s][i]))
                    {
                        self.varying[self.varying_len] = s * N + i;
                        self.varying_len += 1;
                    }
                    self.pairs[self.len] = (s, i);
                    self.len += 1;
                    if self.len == SPARSE_LIMIT {
                        return;
                    }
                }
            }
        }
        // Pack the changing knobs and depths together. All voices can
        // interpolate the same contiguous slices in scene order.
        if mixer.active {
            for (packed, target) in self.targets.iter_mut().zip(&*mixer.destinations) {
                Self::gather(
                    target,
                    packed,
                    &self.changes[..self.count],
                    &self.varying[..self.varying_len],
                );
            }
        }
    }

    fn gather(patch: &Patch, packed: &mut [f32], changes: &[usize], varying: &[usize]) {
        let (knobs, depths) = packed.split_at_mut(changes.len());
        for (v, &i) in knobs.iter_mut().zip(changes) {
            *v = patch.knobs[i];
        }
        for (v, &i) in depths.iter_mut().zip(varying) {
            *v = patch.depth.as_flattened()[i];
        }
    }

    fn mix_sparse(&self, out: &mut Patch, cue: &Patch, weights: Weights, scratch: &mut [f32]) {
        let values = &mut scratch[..self.count + self.varying_len];
        Self::gather(
            cue,
            values,
            &self.changes[..self.count],
            &self.varying[..self.varying_len],
        );
        blend_steps(weights, |index, amount| {
            let target = &self.targets[index][..values.len()];
            if let Some(t) = amount {
                for (v, x) in values.iter_mut().zip(target) {
                    *v += t * (*x - *v);
                }
            } else {
                values.copy_from_slice(target);
            }
        });
        let (knobs, depths) = values.split_at(self.count);
        for (&v, &i) in knobs.iter().zip(&self.changes) {
            out.knobs[i] = v.clamp(0., 1.);
        }
        for (&v, &i) in depths.iter().zip(&*self.varying) {
            out.depth.as_flattened_mut()[i] = v.clamp(-1., 1.);
        }
    }

    // Voice timing is refreshed from this design before every modulation
    // pass. Check for the common unconditioned case once per control tick.
    pub fn direct(&self, design: &crate::modulation::Design) -> bool {
        (INDEX_LIMIT..SPARSE_LIMIT).contains(&self.len)
            && design.timing.0[0].key == 0
            && self.pairs[..self.len].iter().all(|&(s, i)| {
                s != GAIN_REDUCTION && design.map(s, i) == 0 && design.modifiers.get(s, i) == 0
            })
    }

    #[inline(always)]
    pub fn apply_direct(&self, p: &Patch, sources: &Sources) -> [f32; N] {
        let mut values = p.knobs;
        for &(s, i) in &self.pairs[..self.len] {
            let depth = p.depth[s][i];
            if depth != 0. {
                values[i] += sources[s] * depth;
            }
        }
        values.map(|v| v.clamp(0., 1.))
    }

    // All voices can reuse the same route list when a scene morph is
    // shared. Their LFO, velocity and envelope values are still independent.
    #[inline(always)]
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
                values[i] += design.contribution(s, i, sources, depth, values[i]);
            }
        }
        if self.len < INDEX_LIMIT {
            for &(_, i) in &self.pairs[..self.len] {
                values[i] = values[i].clamp(0., 1.);
            }
        } else {
            for value in &mut values {
                *value = value.clamp(0., 1.);
            }
        }
        values
    }
}
