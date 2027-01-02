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
        if key == AMP_LINK {
            return if self.knobs[key] > 0.5 { -self.knobs[key] } else { 1. - self.knobs[key] };
        }
        let pad_axis = matches!(
            key,
            22 | 24 | 26 | 48 | BLEND_X | BLEND_Y | MODE | MODE2 | MODE3
        ) || FILTER_MODE_Y.contains(&key)
            || (CURVE_Y..CORE_PAD).contains(&key)
            || core_axis_filter(key).is_some();
        if pad_axis && self.knobs[key] > 1. - SOUND_DROP {
            -SOUND_DROP
        } else {
            SOUND_DROP
        }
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
            gen: 1,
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
    pub gen: u64,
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
        self.gen = self.gen.wrapping_add(1);
    }

    pub fn demand_mask(&self) -> u64 {
        let mut mask = 0u64;
        for (i, &bits) in self.active_sources.iter().enumerate() {
            let mut m = bits;
            mask |= m;
            while m != 0 {
                let s = m.trailing_zeros() as usize;
                m &= m - 1;
                let code = self.via[s][i];
                if code & crate::modulation::MUTE == 0 {
                    if let Some(v) = code.checked_sub(1).filter(|&v| (v as usize) < SOURCES.len()) {
                        mask |= 1u64 << v;
                    }
                }
            }
        }
        mask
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
        self.gen = self.gen.wrapping_add(1);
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
    pub orbit_glide: crate::studio::OrbitGlide,
    pub orbit_motion: crate::studio::OrbitMotion,
    pub note: u8,
    pub seed: u32,
    pub extra: Extra,
    pub phase: [f32; 2],
    pub last_phase: [f32; 2],
    pub last_shape: [f32; 2],
    lfo_hz_key: [[u32; 3]; 2],
    lfo_hz_base: [f32; 2],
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
            orbit_glide: Default::default(),
            orbit_motion: Default::default(),
            phase: [0.; 2],
            last_phase: [f32::NAN; 2],
            last_shape: [f32::NAN; 2],
            lfo_hz_key: [[u32::MAX; 3]; 2],
            lfo_hz_base: [0.; 2],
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
        self.orbit_glide.reset();
        self.orbit_motion.reset();
        self.phase = [0.; 2];
        self.last_phase = [f32::NAN; 2];
        self.last_shape = [f32::NAN; 2];
        self.lfo_hz_key = [[u32::MAX; 3]; 2];
        self.lfo_hz_base = [0.; 2];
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

    #[allow(clippy::too_many_arguments)]
    pub fn prepare(
        &mut self,
        cue: &Patch,
        routing: (&Mixer, &SoundRoutes),
        cache: &crate::modulation::ModCache,
        gate: bool,
        dt: f32,
        fade_s: f32,
        orbit_manual: Option<[f32; 2]>,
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
        self.last_phase = self.phase;
        self.last_shape = [k[RATE_1 + 1], k[RATE_2 + 1]];
        self.sources[..5].copy_from_slice(&[
            cache.lfos[0].value(self.phase[0], k[RATE_1 + 1], right),
            cache.lfos[1].value(self.phase[1], k[RATE_2 + 1], right),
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
        let orbit_k = if self.orbit_glide.position().is_none() {
            &cue.knobs
        } else {
            k
        };
        self.orbit = settings
            .design
            .pad
            .advance(self.orbit, dt, orbit_k, settings.bpm);
        let orbit_xy = if mixer.orbit {
            let glide_xy = self.orbit_glide.step_orbit(
                &settings.design.pad,
                orbit_k,
                self.orbit,
                self.note,
                orbit_manual,
                dt,
                fade_s,
            );
            let [jx, jy] =
                crate::studio::Pad::jitter_offset(self.orbit, self.note, orbit_k[209]);
            let xy = [glide_xy[0] + jx, glide_xy[1] + jy];
            self.orbit_motion
                .step(xy, dt, &settings.design.pad, mixer.enabled);
            Some(xy)
        } else {
            self.orbit_glide.reset();
            self.orbit_motion.reset();
            None
        };
        self.orbit_motion.write(&mut self.sources);
        self.processor
            .process_cached(k, &mut self.sources, dt, right, u64::MAX);
        let ctx = crate::formula::Context {
            key: self.sources[KEY_SOURCE],
            dz: self.sources[STRIKE_SOURCE],
            gate: if gate { 1. } else { 0. },
            env: self.envelopes[0].level,
        };
        self.processor
            .generate_cached(settings, cache, &mut self.sources, ctx, dt, gate, None, u64::MAX);
        self.processor
            .evaluate_gestures_cached(settings, cache, &mut self.sources, ctx, dt, u64::MAX);
        self.timing
            .advance(&settings.design.timing, &self.sources, dt);
        let feed = self.timing.feed(&self.sources);
        let mut weights = mixer.mix_feeds(mixer.manual, feed, None);
        if let Some(xy) = orbit_xy {
            settings
                .design
                .pad
                .apply_xy(&mut weights, mixer.enabled, xy);
        }
        self.weights = weights;
        self.uses_manual_mix = !mixer.active;
        if mixer.active {
            self.mix.mix(routes, mixer, cue, self.weights);
        }
        // A sound route such as Wheel -> LFO rate also drives the shared
        // LFO. Sample the scene sources once, then advance the next tick.
        self.drivers = routes.apply_shared(self.sound(cue), feed, &settings.design);
        self.extra
            .advance_cached(dt, &self.drivers, settings, cache, None, u64::MAX, self.note);
        for (i, phase) in self.phase.iter_mut().enumerate() {
            let lfo = &settings.design.lfos[i];
            let rate_knob = self.drivers[RATE_1 + 2 * i];
            let hz_key = [
                rate_knob.to_bits(),
                settings.bpm.to_bits(),
                lfo.division as u32,
            ];
            if self.lfo_hz_key[i] != hz_key {
                self.lfo_hz_key[i] = hz_key;
                self.lfo_hz_base[i] = if lfo.division == 0 {
                    rate(rate_knob)
                } else {
                    settings.bpm / 60. * 2f32.powi(4 - lfo.division.min(8) as i32)
                };
            }
            let hz = cache.lfos[i].hz_with_base(self.lfo_hz_base[i], self.note);
            lfo.advance(phase, dt * hz);
        }
        let k = &self.drivers;
        let speeds = crate::voice::contour_speeds(k, dt);
        for (i, envelope) in self.envelopes.iter_mut().enumerate() {
            if i != 0 || gate || envelope.level > 0. {
                envelope.advance(i, &speeds, k, dt);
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
pub const SLOW_CACHE_LIMIT: usize = 64;

fn is_structural_dest(i: usize) -> bool {
    (NETWORK..=MATRIX_MIX).contains(&i)
        || (NOISE_PM..NOISE_END).contains(&i)
        || i == AUX
        || i == BODY
        || (175..178).contains(&i)
        || (238..244).contains(&i)
        || (246..248).contains(&i)
        || FILTER_SPREAD.contains(&i)
        || LOWER.iter().chain(&UPPER).any(|keys| keys[0] == i)
        || VARIATION[1..].iter().any(|keys| keys[..6].contains(&i))
}

fn is_eco_dest(i: usize) -> bool {
    i == 236
        || (0..3).any(|j| i == stack(j) || i == grain(j) + 3)
}

fn is_adsr_dest(i: usize) -> bool {
    CONTOURS.iter().any(|&a| i == a || i == a + 1 || i == a + 3)
}

fn is_osc_dest(osc: usize, i: usize) -> bool {
    let pos = POSITIONS[osc];
    let u = stack(osc);
    i == pos
        || i == pos + 1
        || i == pos + 3
        || i == pos + 4
        || i == OSC_SYMMETRY[osc]
        || i == OSC_TRACK[osc]
        || (u..=u + 4).contains(&i)
        || LOWER[osc].contains(&i)
        || UPPER[osc].contains(&i)
}

pub struct SoundRoutes {
    changes: [usize; N],
    count: usize,
    pairs: Box<[(usize, usize)]>,
    varying: Box<[usize]>,
    varying_len: usize,
    targets: [Box<[f32]>; SLOTS.len()],
    len: usize,
    pub gen: u64,
    pub active_dests: [usize; N],
    pub active_dest_len: usize,
    pub dest_slot: [u16; N],
    fast_targets_buf: [usize; crate::audio_rate::TARGET_COUNT],
    fast_target_len: usize,
    pub has_structural_dest: bool,
    pub has_eco_dest: bool,
    pub has_audio_rate_dest: bool,
    pub has_adsr_dest: bool,
    pub has_osc_dest: [bool; 3],
    pub slow_pairs: Box<[(usize, usize, u16)]>,
    pub slow_len: usize,
    pub slow_dest_slots: [u16; SLOW_CACHE_LIMIT],
    pub slow_dest_len: usize,
    pub slow_dep_mask: u64,
    pub fast_pairs: Box<[(usize, usize, u16)]>,
    pub fast_len: usize,
    pub partition_gen: u64,
    partition_route_gen: u64,
    partition_design_gen: u64,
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
            gen: 1,
            active_dests: [0; N],
            active_dest_len: 0,
            dest_slot: [u16::MAX; N],
            fast_targets_buf: [0; crate::audio_rate::TARGET_COUNT],
            fast_target_len: 0,
            has_structural_dest: false,
            has_eco_dest: false,
            has_audio_rate_dest: false,
            has_adsr_dest: false,
            has_osc_dest: [false; 3],
            slow_pairs: vec![(0, 0, 0); SPARSE_LIMIT].into_boxed_slice(),
            slow_len: 0,
            slow_dest_slots: [0; SLOW_CACHE_LIMIT],
            slow_dest_len: 0,
            slow_dep_mask: 0,
            fast_pairs: vec![(0, 0, 0); SPARSE_LIMIT].into_boxed_slice(),
            fast_len: 0,
            partition_gen: 1,
            partition_route_gen: u64::MAX,
            partition_design_gen: u64::MAX,
        }
    }
}
impl SoundRoutes {
    #[inline]
    pub fn is_dense(&self) -> bool {
        self.len == SPARSE_LIMIT
    }
    #[inline]
    pub fn pairs(&self) -> &[(usize, usize)] {
        &self.pairs[..self.len]
    }
    #[inline]
    pub fn active_dests(&self) -> &[usize] {
        &self.active_dests[..self.active_dest_len]
    }
    #[inline]
    pub fn fast_targets(&self) -> &[usize] {
        &self.fast_targets_buf[..self.fast_target_len]
    }
    #[inline]
    pub fn touches_key(&self, key: usize) -> bool {
        self.is_dense() || self.dest_slot[key] != u16::MAX
    }

    pub fn demand_mask(&self, design: &crate::modulation::Design) -> u64 {
        if self.is_dense() {
            return u64::MAX;
        }
        let mut mask = 0u64;
        for &(s, i) in &self.pairs[..self.len] {
            mask |= 1u64 << s;
            let code = design.modifiers.get(s, i);
            if code & crate::modulation::MUTE == 0 {
                if let Some(v) = code.checked_sub(1).filter(|&v| (v as usize) < SOURCES.len()) {
                    mask |= 1u64 << v;
                }
            }
        }
        mask
    }

    pub fn collect(&mut self, mixer: &Mixer, from: &Patch, to: &Patch) {
        self.gen = self.gen.wrapping_add(1);
        self.len = 0;
        self.varying_len = 0;
        self.active_dest_len = 0;
        self.dest_slot.fill(u16::MAX);
        self.fast_target_len = 0;
        self.has_structural_dest = false;
        self.has_eco_dest = false;
        self.has_audio_rate_dest = false;
        self.has_adsr_dest = false;
        self.has_osc_dest = [false; 3];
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
                    self.register_dest(i);
                }
            }
        }
        let mut fast_seen = [false; N];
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
            let is_fast_src = matches!(s, 0 | 1 | MAIN_MOD | AUX_MOD);
            for (i, present) in used.into_iter().enumerate() {
                if present {
                    self.register_dest(i);
                    if is_fast_src && !fast_seen[i] && crate::audio_rate::supports(i) {
                        fast_seen[i] = true;
                        self.fast_targets_buf[self.fast_target_len] = i;
                        self.fast_target_len += 1;
                    }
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

    #[inline]
    fn register_dest(&mut self, i: usize) {
        if self.dest_slot[i] == u16::MAX {
            let slot = self.active_dest_len as u16;
            self.dest_slot[i] = slot;
            self.active_dests[self.active_dest_len] = i;
            self.active_dest_len += 1;
            self.has_structural_dest |= is_structural_dest(i);
            self.has_eco_dest |= is_eco_dest(i);
            self.has_audio_rate_dest |=
                matches!(i, AUDIO | AUDIO_EXT_MAIN | AUDIO_EXT_AUX) || i == AUDIO + 1;
            self.has_adsr_dest |= is_adsr_dest(i);
            for osc in 0..3 {
                self.has_osc_dest[osc] |= is_osc_dest(osc, i);
            }
        }
    }

    pub fn sync_partition(
        &mut self,
        design: &crate::modulation::Design,
        base_knobs: &[f32; N],
        design_gen: u64,
    ) {
        if self.partition_route_gen == self.gen && self.partition_design_gen == design_gen {
            return;
        }
        self.partition_route_gen = self.gen;
        self.partition_design_gen = design_gen;
        self.partition_gen = self.partition_gen.wrapping_add(1);
        self.slow_len = 0;
        self.slow_dest_len = 0;
        self.slow_dep_mask = 0;
        self.fast_len = 0;
        if self.is_dense() {
            return;
        }
        // Sources that stay constant across most control ticks.
        let mut slow_sources: u64 = (1u64 << VELOCITY)
            | (1u64 << MOD_WHEEL)
            | (1u64 << PRESSURE)
            | (1u64 << SLIDE)
            | (1u64 << KEY_SOURCE)
            | (1u64 << PITCH_WHEEL)
            | (1u64 << CHORD_SIZE)
            | (1u64 << CHORD_SPAN);
        for j in 0..2 {
            let op_key = MATH + j * 7;
            if crate::studio::pick(base_knobs[op_key], crate::studio::OPS.len()) == 0
                && !self.touches_key(op_key)
            {
                slow_sources |= 1u64 << (9 + j);
            }
            if design.generators[j].mode == 0 {
                slow_sources |= 1u64 << (11 + j);
            }
        }
        // Build quick lookup for varying depths.
        let mut varying_flag = [false; SPARSE_LIMIT];
        let mut v_idx = 0usize;
        let varying = &self.varying[..self.varying_len];
        let mut slot_to_slow = [u16::MAX; N];
        for (p_idx, &(s, i)) in self.pairs[..self.len].iter().enumerate() {
            let flat = s * N + i;
            while v_idx < varying.len() && varying[v_idx] < flat {
                v_idx += 1;
            }
            if v_idx < varying.len() && varying[v_idx] == flat {
                varying_flag[p_idx] = true;
            }
        }
        for (p_idx, &(s, i)) in self.pairs[..self.len].iter().enumerate() {
            let slot = self.dest_slot[i];
            let code = design.modifiers.get(s, i);
            let via_src = if code & crate::modulation::MUTE == 0 {
                code.checked_sub(1).filter(|&v| (v as usize) < SOURCES.len())
            } else {
                None
            };
            let is_slow = !varying_flag[p_idx]
                && (slow_sources & (1u64 << s) != 0)
                && via_src.is_none_or(|v| slow_sources & (1u64 << v) != 0)
                && design.timing.get(crate::timing::id(s, i)).is_none();
            if is_slow {
                let slow_slot = if slot_to_slow[slot as usize] != u16::MAX {
                    Some(slot_to_slow[slot as usize])
                } else if self.slow_dest_len < SLOW_CACHE_LIMIT {
                    let sl = self.slow_dest_len as u16;
                    slot_to_slow[slot as usize] = sl;
                    self.slow_dest_slots[self.slow_dest_len] = slot;
                    self.slow_dest_len += 1;
                    Some(sl)
                } else {
                    None
                };
                if let Some(sl) = slow_slot {
                    self.slow_pairs[self.slow_len] = (s, i, sl);
                    self.slow_len += 1;
                    self.slow_dep_mask |= 1u64 << s;
                    if let Some(v) = via_src {
                        self.slow_dep_mask |= 1u64 << v;
                    }
                    continue;
                }
            }
            self.fast_pairs[self.fast_len] = (s, i, slot);
            self.fast_len += 1;
        }
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub fn apply_active(
        &self,
        p: &Patch,
        feed: crate::timing::Feed<'_>,
        design: &crate::modulation::Design,
        direct: bool,
        slow_bits: &mut [u32; SOURCES.len()],
        slow_deltas: &mut [f32; SLOW_CACHE_LIMIT],
        slow_gen: &mut u64,
        out: &mut [f32],
    ) {
        debug_assert!(out.len() >= self.active_dest_len);
        for (dst, &i) in out[..self.active_dest_len].iter_mut().zip(&self.active_dests[..self.active_dest_len]) {
            *dst = p.knobs[i];
        }
        if self.slow_len != 0 {
            let mut m = self.slow_dep_mask;
            let mut dirty = *slow_gen != self.partition_gen;
            while m != 0 {
                let s = m.trailing_zeros() as usize;
                m &= m - 1;
                let bits = feed.raw[s].to_bits();
                if slow_bits[s] != bits {
                    slow_bits[s] = bits;
                    dirty = true;
                }
            }
            if dirty {
                slow_deltas[..self.slow_dest_len].fill(0.);
                if direct {
                    for &(s, i, sl) in &self.slow_pairs[..self.slow_len] {
                        let depth = p.depth[s][i];
                        if depth != 0. {
                            slow_deltas[sl as usize] += feed.raw[s] * depth;
                        }
                    }
                } else {
                    for &(s, i, sl) in &self.slow_pairs[..self.slow_len] {
                        let depth = p.depth[s][i];
                        if depth != 0. {
                            slow_deltas[sl as usize] += design.contribution(s, i, feed, depth, 0.);
                        }
                    }
                }
                *slow_gen = self.partition_gen;
            }
            for (&delta, &slot) in slow_deltas[..self.slow_dest_len]
                .iter()
                .zip(&self.slow_dest_slots[..self.slow_dest_len])
            {
                out[slot as usize] += delta;
            }
        }
        if direct {
            for &(s, i, slot) in &self.fast_pairs[..self.fast_len] {
                let depth = p.depth[s][i];
                if depth != 0. {
                    out[slot as usize] += feed.raw[s] * depth;
                }
            }
        } else {
            for &(s, i, slot) in &self.fast_pairs[..self.fast_len] {
                let depth = p.depth[s][i];
                if depth != 0. {
                    let v = &mut out[slot as usize];
                    *v += design.contribution(s, i, feed, depth, *v);
                }
            }
        }
        for v in &mut out[..self.active_dest_len] {
            *v = v.clamp(0., 1.);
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
