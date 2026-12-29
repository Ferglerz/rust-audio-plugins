//! Each voice has two optional fast clocks using LFO 1/2's waveforms.
//! Compile routes at control boundaries, then evaluate just their targets
//! inside the oversampled oscillator loop.
use crate::{
    modulation::{via, Settings},
    patch::*,
};

const FILTER_ROUTES: usize = 7 * FILTERS;
const TARGETS: [usize; FILTER_ROUTES + 44] = [
    CUTOFF,
    RES,
    MODE,
    FILTER_MODE_Y[0],
    FILTER_TONES[0] + 2,
    158,
    160,
    CUT2,
    RES2,
    MODE2,
    FILTER_MODE_Y[1],
    FILTER_TONES[1] + 2,
    165,
    167,
    CUT3,
    RES3,
    MODE3,
    FILTER_MODE_Y[2],
    FILTER_TONES[2] + 2,
    TONE3 + 4,
    TONE3 + 6,
    MATRIX_FM,
    MATRIX_FM + 1,
    MATRIX_FM + 2,
    MATRIX_FM + 3,
    MATRIX_FM + 4,
    MATRIX_FM + 5,
    MATRIX_FM + 6,
    MATRIX_FM + 7,
    MATRIX_FM + 8,
    MATRIX_RING,
    MATRIX_RING + 1,
    MATRIX_RING + 2,
    MATRIX_RING + 3,
    MATRIX_RING + 4,
    MATRIX_RING + 5,
    MATRIX_RING + 6,
    MATRIX_RING + 7,
    MATRIX_RING + 8,
    NOISE_FM,
    NOISE_FM + 1,
    NOISE_FM + 2,
    NOISE_FM + 3,
    NOISE_FM + 4,
    NOISE_FM + 5,
    NOISE_FM + 6,
    NOISE_RING,
    NOISE_RING + 1,
    NOISE_RING + 2,
    NOISE_RING + 3,
    NOISE_RING + 4,
    NOISE_RING + 5,
    NOISE_RING + 6,
    SYNC_DEPTH,
    52,
    53,
    DRIVE_A,
    SYNC_DEPTH + 1,
    57,
    58,
    DRIVE_B,
    SYNC_DEPTH + 2,
    62,
    63,
    DRIVE_C,
];

pub const TARGET_COUNT: usize = FILTER_ROUTES + 44;
pub fn supports(key: usize) -> bool {
    TARGETS.contains(&key)
}

#[derive(Clone, Copy, Default)]
struct Assignment {
    key: usize,
    gain: [f32; 4], // [LFO 1, LFO 2, Ext Main, Ext Aux]
    map: [u8; 4],
    timing: [u8; 2],
    base: f32,
}

#[derive(Clone, Copy)]
pub struct Fast {
    phase: [f32; 2],
    dt: f32,
    filters: [crate::timing::Filter; crate::timing::LIMIT],
    step: [f32; 2],
    last_audio_knob: [u32; 2],
    last_rate: u32,
    ext_depth: [f32; 2],
    len: usize,
    pub filter: bool,
    routes: [Assignment; TARGETS.len()],
}
impl Default for Fast {
    fn default() -> Self {
        Self {
            phase: [0.; 2],
            dt: 0.,
            filters: Default::default(),
            step: [0.; 2],
            last_audio_knob: [u32::MAX; 2],
            last_rate: u32::MAX,
            ext_depth: [0.; 2],
            len: 0,
            filter: false,
            routes: [Assignment::default(); TARGETS.len()],
        }
    }
}
impl Fast {
    pub fn running(&self) -> bool {
        self.step != [0.; 2] || self.ext_depth != [0.; 2]
    }
    pub fn has_ext(&self) -> bool {
        self.ext_depth != [0.; 2]
    }
    pub fn active(&self) -> bool {
        self.len != 0
    }
    pub fn drives_matrix(&self) -> bool {
        self.routes[..self.len]
            .iter()
            .any(|r| (MATRIX_FM..MATRIX_MIX).contains(&r.key))
    }
    pub fn drives_noise(&self) -> bool {
        self.routes[..self.len]
            .iter()
            .any(|r| (NOISE_FM..NOISE_END).contains(&r.key))
    }
    pub fn clear(&mut self) {
        self.len = 0;
        self.filter = false;
        self.step = [0.; 2];
        self.last_audio_knob = [u32::MAX; 2];
        self.last_rate = u32::MAX;
        self.ext_depth = [0.; 2];
        self.phase = [0.; 2];
    }
    pub fn prepare(
        &mut self,
        patch: &Patch,
        sources: crate::timing::Feed<'_>,
        settings: &Settings,
        sound_routes: Option<&crate::morph::SoundRoutes>,
        target: &mut [f32; N],
        rate: f32,
    ) {
        self.len = 0;
        self.filter = false;
        let design = &settings.design;
        self.dt = 1. / rate;
        let rate_bits = rate.to_bits();
        let rate_changed = self.last_rate != rate_bits;
        self.last_rate = rate_bits;
        for j in 0..2 {
            let bits = target[AUDIO + j].to_bits();
            if rate_changed || self.last_audio_knob[j] != bits {
                self.last_audio_knob[j] = bits;
                self.step[j] = audio_hz(target[AUDIO + j]).min(rate * 0.22) / rate;
            }
            if self.step[j] == 0. {
                self.phase[j] = 0.;
            }
        }
        self.ext_depth = [target[AUDIO_EXT_MAIN], target[AUDIO_EXT_AUX]];
        let src_ids = [0usize, 1, MAIN_MOD, AUX_MOD];
        let sparse = sound_routes.filter(|r| !r.is_dense());
        let candidates: &[usize] = match sparse {
            Some(r) => r.fast_targets(),
            None => &TARGETS,
        };
        for &key in candidates {
            let mut route = Assignment {
                key,
                ..Default::default()
            };
            for j in 0..2 {
                if self.step[j] > 0. {
                    route.gain[j] =
                        patch.depth[j][key] * via(design.modifiers.get(j, key), sources.raw);
                    route.map[j] = design.map(j, key);
                    if let Some(i) = design.timing.get(crate::timing::id(j, key)) {
                        route.timing[j] = i as u8 + 1;
                    }
                }
            }
            for j in 0..2 {
                let s = src_ids[2 + j];
                if self.ext_depth[j] > 0.0001 {
                    route.gain[2 + j] = patch.depth[s][key]
                        * self.ext_depth[j]
                        * via(design.modifiers.get(s, key), sources.raw);
                    route.map[2 + j] = design.map(s, key);
                }
            }
            if route.gain == [0.; 4] {
                continue;
            }
            // Rebuild the unmodulated baseline before clamping. Subtracting
            // from an already clipped target would bias full-depth sweeps.
            let mut base = patch.knobs[key];
            if let Some(r) = sparse {
                for &(s, i) in r.pairs() {
                    if i != key {
                        continue;
                    }
                    let replaced = (s < 2 && self.step[s] > 0.)
                        || (s == MAIN_MOD && self.ext_depth[0] > 0.0001)
                        || (s == AUX_MOD && self.ext_depth[1] > 0.0001);
                    let d = patch.depth[s][key];
                    if !replaced && d != 0. {
                        base += design.contribution(s, key, sources, d, base);
                    }
                }
            } else {
                for (s, row) in patch.depth.iter().enumerate() {
                    let replaced = (s < 2 && self.step[s] > 0.)
                        || (s == MAIN_MOD && self.ext_depth[0] > 0.0001)
                        || (s == AUX_MOD && self.ext_depth[1] > 0.0001);
                    if !replaced && row[key] != 0. {
                        base += design.contribution(s, key, sources, row[key], base);
                    }
                }
            }
            target[key] = base.clamp(0., 1.);
            self.filter |= TARGETS[..FILTER_ROUTES].contains(&key);
            self.routes[self.len] = route;
            self.len += 1;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn prepare_active(
        &mut self,
        patch: &Patch,
        sources: crate::timing::Feed<'_>,
        settings: &Settings,
        routes: &crate::morph::SoundRoutes,
        active_targets: &mut [f32],
        rate: f32,
    ) {
        self.len = 0;
        self.filter = false;
        let design = &settings.design;
        self.dt = 1. / rate;
        let rate_bits = rate.to_bits();
        let rate_changed = self.last_rate != rate_bits;
        self.last_rate = rate_bits;
        let read_k = |k: usize, active: &[f32]| -> f32 {
            let slot = routes.dest_slot[k];
            if slot != u16::MAX {
                active[slot as usize]
            } else {
                patch.knobs[k]
            }
        };
        for j in 0..2 {
            let v = read_k(AUDIO + j, active_targets);
            let bits = v.to_bits();
            if rate_changed || self.last_audio_knob[j] != bits {
                self.last_audio_knob[j] = bits;
                self.step[j] = audio_hz(v).min(rate * 0.22) / rate;
            }
            if self.step[j] == 0. {
                self.phase[j] = 0.;
            }
        }
        self.ext_depth = [
            read_k(AUDIO_EXT_MAIN, active_targets),
            read_k(AUDIO_EXT_AUX, active_targets),
        ];
        let src_ids = [0usize, 1, MAIN_MOD, AUX_MOD];
        for &key in routes.fast_targets() {
            let mut route = Assignment {
                key,
                ..Default::default()
            };
            for j in 0..2 {
                if self.step[j] > 0. {
                    route.gain[j] =
                        patch.depth[j][key] * via(design.modifiers.get(j, key), sources.raw);
                    route.map[j] = design.map(j, key);
                    if let Some(i) = design.timing.get(crate::timing::id(j, key)) {
                        route.timing[j] = i as u8 + 1;
                    }
                }
            }
            for j in 0..2 {
                let s = src_ids[2 + j];
                if self.ext_depth[j] > 0.0001 {
                    route.gain[2 + j] = patch.depth[s][key]
                        * self.ext_depth[j]
                        * via(design.modifiers.get(s, key), sources.raw);
                    route.map[2 + j] = design.map(s, key);
                }
            }
            if route.gain == [0.; 4] {
                continue;
            }
            let mut base = patch.knobs[key];
            for &(s, i) in routes.pairs() {
                if i != key {
                    continue;
                }
                let replaced = (s < 2 && self.step[s] > 0.)
                    || (s == MAIN_MOD && self.ext_depth[0] > 0.0001)
                    || (s == AUX_MOD && self.ext_depth[1] > 0.0001);
                let d = patch.depth[s][key];
                if !replaced && d != 0. {
                    base += design.contribution(s, key, sources, d, base);
                }
            }
            let slot = routes.dest_slot[key];
            if slot != u16::MAX {
                active_targets[slot as usize] = base.clamp(0., 1.);
            }
            self.filter |= TARGETS[..FILTER_ROUTES].contains(&key);
            self.routes[self.len] = route;
            self.len += 1;
        }
    }
    #[inline]
    pub fn apply(
        &mut self,
        k: &mut [f32; N],
        settings: &Settings,
        cache: &crate::modulation::ModCache,
        right: bool,
        ext_main: f32,
        ext_aux: f32,
    ) {
        if !self.running() {
            return;
        }
        let mut sample = [0.; 4];
        for (j, x) in sample[..2].iter_mut().enumerate() {
            if self.step[j] > 0. {
                *x = cache.lfos[j].value(self.phase[j], k[RATE_1 + 1 + 2 * j], right);
                self.phase[j] = (self.phase[j] + self.step[j]).fract();
            }
        }
        sample[2] = ext_main;
        sample[3] = ext_aux;
        for route in &mut self.routes[..self.len] {
            route.base = k[route.key];
            let mut v = route.base;
            for (j, &x) in sample.iter().enumerate() {
                if route.gain[j] == 0. {
                    continue;
                }
                let x = if j < 2 {
                    if let Some(idx) = route.timing[j].checked_sub(1) {
                        self.filters[idx as usize].tick(
                            settings.design.timing.0[idx as usize],
                            x,
                            true,
                            self.dt,
                        )
                    } else {
                        x
                    }
                } else {
                    x
                };
                v += settings.design.responses.map(route.map[j], x) * route.gain[j];
            }
            k[route.key] = v.clamp(0., 1.);
        }
    }
    #[inline]
    pub fn restore(&self, k: &mut [f32; N]) {
        for route in &self.routes[..self.len] {
            k[route.key] = route.base;
        }
    }
}
