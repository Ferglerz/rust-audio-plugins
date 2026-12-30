//! Per-note playback. File handles stay in Library. Each source keeps up to eight
//! independent synthesis histories (live, reference and six captured timbres).
use crate::{
    assets::{Kind, Library},
    patch::*,
    studio::{Cloud, Partials, Scan},
};

#[derive(Clone, Copy, Default)]
struct Stream {
    cloud: Cloud,
    scan: Scan,
    identity: usize,
    active: bool,
    gain: f32,
    step: f32,
    cue: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Generator {
    streams: [Stream; crate::patch::CUES],
    partials: Partials,
    live_cloud: Cloud,
    indices: [usize; crate::patch::CUES],
    len: usize,
    refresh: bool,
    started: bool,
    kind: Kind,
    elapsed: f64,
    cloud_time: f64,
    scan_time: f64,
    base_seed: u32,
    slot: usize,
    pub position: f32,
}
impl Generator {
    pub fn seed(&mut self, base: u32, slot: usize) {
        self.base_seed = base;
        self.slot = slot;
        let voice_salt = crate::studio::mix_seed(base, slot as u32 + 1);
        self.live_cloud.seed(voice_salt);
        for (i, s) in self.streams.iter_mut().enumerate() {
            s.cloud
                .seed(crate::studio::mix_seed(voice_salt, (i + 1) as u32 * 31));
        }
    }
    #[allow(dead_code)]
    pub fn set_live_options(
        &mut self,
        octave_scatter: f32,
        timing_scatter: f32,
        feedback: f32,
        feedback_cutoff: f32,
    ) {
        self.live_cloud
            .set_live_options(octave_scatter, timing_scatter, feedback, feedback_cutoff);
    }
    #[allow(dead_code)]
    pub fn live_cloud_mut(&mut self) -> &mut Cloud {
        &mut self.live_cloud
    }
    pub fn refresh(&mut self) {
        self.refresh = true
    }
    /// Force an immediate grain burst across active granular streams.
    pub fn trigger_burst(&mut self) {
        self.live_cloud.trigger_burst();
        for &idx in &self.indices[..self.len] {
            self.streams[idx].cloud.trigger_burst();
        }
    }
    fn gains(&mut self, j: usize, lib: &Library, levels: [f32; crate::patch::CUES]) {
        let mut target = [0.; crate::patch::CUES];
        for (cue, level) in levels.into_iter().enumerate() {
            if level <= 0. {
                continue;
            }
            let Some(c) = lib.clip_at(j, cue) else {
                continue;
            };
            let id = std::ptr::from_ref(c) as usize;
            // Equal handles must have one cursor, even if two scenes contribute.
            let canonical = (0..cue)
                .find(|&i| {
                    lib.clip_at(j, i)
                        .is_some_and(|other| std::ptr::eq(c, other))
                })
                .unwrap_or(cue);
            let stream = &mut self.streams[canonical];
            if stream.identity != id {
                let mut cloud = Cloud::default();
                let voice_salt = crate::studio::mix_seed(self.base_seed, self.slot as u32 + 1);
                cloud.seed(crate::studio::mix_seed(voice_salt, (canonical + 1) as u32 * 31));
                *stream = Stream {
                    cloud,
                    identity: id,
                    cue: canonical,
                    ..Default::default()
                }
            }
            target[canonical] += level;
        }
        self.len = 0;
        for (i, (s, w)) in self.streams.iter_mut().zip(target).enumerate() {
            if !self.started {
                s.gain = w
            }
            if w == 0. && s.gain.abs() < 0.000001 {
                s.gain = 0.;
                s.active = false;
                continue;
            }
            s.step = (w - s.gain) * lib.rates[j].scale()
                / (crate::engine::CONTROL * crate::engine::OVERSAMPLE) as f32;
            self.indices[self.len] = i;
            self.len += 1;
        }
        self.started = true;
        self.refresh = false;
    }
    #[inline]
    pub fn tick_live<const SIDE: usize>(
        &mut self,
        j: usize,
        k: &[f32; N],
        ring: &crate::input::RingBuffer,
        hz: f32,
        rate: f32,
        eco: bool,
    ) -> [f32; 2] {
        let ratio = hz / 261.6256;
        let out = self
            .live_cloud
            .tick_live::<SIDE>(&k[grain(j)..], ring, rate, ratio, eco);
        self.position = k[grain(j) + 1];
        out
    }
    #[inline]
    pub fn tick<const SIDE: usize>(
        &mut self,
        j: usize,
        lib: &Library,
        k: &[f32; N],
        hz: f32,
        rate: f32,
        levels: [f32; crate::patch::CUES],
    ) -> [f32; 2] {
        self.render::<SIDE, 1>(j, lib, k, hz, rate, levels)[0]
    }
    // Work one audible file at a time. At coupled or event boundaries this
    // same renderer runs with a single sample to preserve the control clock.
    pub fn render<const SIDE: usize, const FRAMES: usize>(
        &mut self,
        j: usize,
        lib: &Library,
        k: &[f32; N],
        hz: f32,
        rate: f32,
        levels: [f32; crate::patch::CUES],
    ) -> [[f32; 2]; FRAMES] {
        let kind = lib.engines[j];
        if self.kind != kind {
            // Switching between Sample and Granular retains the playhead.
            if !(self.kind.player() && kind.player()) {
                let base_seed = self.base_seed;
                let slot = self.slot;
                *self = Self::default();
                self.seed(base_seed, slot);
            }
            self.kind = kind;
            self.refresh = true;
        }
        if kind == Kind::Additive {
            return std::array::from_fn(|_| [self.partials.tick(&k[additive(j)..], hz, rate); 2]);
        }
        if self.refresh {
            self.gains(j, lib, levels)
        }
        let mut output = [[0.; 2]; FRAMES];
        let ratio = hz / 261.6256;
        let g = &k[grain(j)..];
        let r = &k[scan(j)..];
        let mut loudest = 0.;
        for &idx in &self.indices[..self.len] {
            let stream = &mut self.streams[idx];
            let Some(c) = lib.clip_at(j, stream.cue) else {
                continue;
            };

            let frames = c.pcm.len();
            if frames < 2 {
                continue;
            }
            let native = c.rate as f64;
            let mut elapsed = self.elapsed;
            let mut scan_time = self.scan_time;
            let start = (k[trim(j)] as f64 * (frames - 2) as f64) as usize;
            let end = ((k[trim(j) + 1] as f64 * frames as f64) as usize).clamp(start + 2, frames);
            let n = end - start;
            if !stream.active {
                if kind == Kind::Resynthesis {
                    stream.scan = Scan::default();
                } else if g[0] > 0. {
                    stream
                        .cloud
                        .seek((self.cloud_time * native / n as f64).fract() as f32)
                }
            }
            let mut pos = 0.;
            let mut weight = 0.;
            for pair in &mut output {
                weight = stream.gain;
                stream.gain += stream.step;
                let mut y = [0.; 2];
                pos = if kind == Kind::Resynthesis {
                    let pos =
                        (r[1] as f64 + scan_time * native / frames as f64).rem_euclid(1.) as f32;
                    scan_time += (r[2] as f64 - 0.5) * 4. / rate as f64;
                    y = [stream.scan.tick(r, c, hz, rate, pos); 2];
                    pos
                } else {
                    let looped = k[PLAYBACK + j] >= 0.5;
                    let cursor = elapsed * native;
                    elapsed += ratio as f64 / rate as f64;
                    let offset = if looped {
                        cursor.rem_euclid(n as f64)
                    } else {
                        cursor.min(n as f64)
                    };
                    if g[0] < 1. && offset < n as f64 {
                        let a = start + offset as usize;
                        let b = if a + 1 < end {
                            a + 1
                        } else if looped {
                            start
                        } else {
                            a
                        };
                        y = std::array::from_fn(|ch| {
                            let v = c.pcm[a][ch] as f32;
                            (v + (c.pcm[b][ch] as f32 - v) * offset.fract() as f32) / 32768.
                        });
                    }
                    if g[0] > 0. {
                        let cloud = stream.cloud.tick::<SIDE>(g, c, rate, ratio, (start, n));
                        for ch in 0..2 {
                            y[ch] += g[0] * (cloud[ch] - y[ch]);
                        }
                    }
                    (start as f32 + offset as f32) / frames as f32
                };
                for ch in 0..2 {
                    pair[ch] += weight * y[ch]
                }
            }
            stream.active = true;
            if weight > loudest {
                self.position = pos;
                loudest = weight
            }
        }
        for _ in 0..FRAMES {
            self.elapsed += ratio as f64 / rate as f64;
            self.cloud_time += (1. - g[9]) as f64 / rate as f64;
            self.scan_time += (r[2] as f64 - 0.5) * 4. / rate as f64;
        }
        output
    }
}
