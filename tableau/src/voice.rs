use crate::{assets::OscRate, filters};
use crate::{
    modulation::{AmpRouting, Extra, Settings},
    patch::*,
    waves::{shape, Symmetry, Tables, Wave},
};
use std::f32::consts::FRAC_PI_2;
// Preview and playback use the same oscillator functions. Evaluate the
// wavetable (including scene interpolation on a voice) only for Table.
#[inline]
pub(crate) fn engine_sample(
    engine: crate::assets::Kind,
    p: f32,
    j: usize,
    k: &[f32; N],
    table: impl FnOnce() -> f32,
) -> f32 {
    use crate::assets::Kind;
    use std::f32::consts::TAU;
    let a = p * TAU;
    let position = k[POSITIONS[j]];
    match engine {
        Kind::Basic => {
            // One phase even under sync and PM. Skip inactive rows so a
            // pure saw or pulse doesn't need a sine evaluation.
            let x = k[WAVE_X[j]];
            let y = k[WAVE_Y[j]];
            let mut out = 0.;
            if y < 1. {
                let triangle = 1. - 4. * (p - 0.5).abs();
                out = (1. - y) * ((1. - x) * a.sin() + x * triangle);
            }
            if y > 0. {
                let saw = 2. * p - 1.;
                let pulse = if p < 0.1 + 0.8 * position { 1. } else { -1. };
                out += y * ((1. - x) * saw + x * pulse);
            }
            out
        }
        Kind::Noise => ((p * 12345.).sin() * 314.15).fract(),
        _ => table(),
    }
}

const BLOCK: usize = crate::engine::CONTROL * crate::engine::OVERSAMPLE;

#[derive(Default, Clone, Copy)]
pub struct Channel {
    pub bend: f32,
    pub wheel: f32,
    pub pressure: f32,
    pub slide: f32,
    pub pedal: bool,
}

#[derive(Clone, Copy, Default)]
pub struct GestureState {
    pub key_x: f32,
    pub dz: f32,
    pub glide_velocity: f32,
    pub prev_pressure: f32,
    pub gate: f32,
    pub energy: f32,
    pub touch_amp: f32,
    pub tail_silent: f32,
}

impl GestureState {
    #[inline]
    fn follow(&mut self, scaled: f32) {
        let level = scaled.abs().min(1.);
        self.energy = if level > self.energy {
            self.energy + 0.12 * (level - self.energy)
        } else {
            self.energy * 0.9985
        };
    }
}

#[derive(Default, Clone, Copy)]
enum Stage {
    #[default]
    Attack,
    Decay,
    Release,
}

#[derive(Clone, Copy, Default)]
struct Lane {
    synced: f32,
    phase: f32,
    step: f32,
    gain: [f32; 2],
}
#[derive(Clone, Copy, Default)]
struct Tap {
    sample: f32,
    wrapped: bool,
    overshoot: f32,
}
#[derive(Clone, Copy, Default)]
struct ModInput {
    master: Tap,
    sync: f32,
    phase: f32,
    fm: f32,
    ring: f32,
    tapped: bool,
}
impl ModInput {
    #[inline]
    fn matrix(&mut self, k: &[f32; N], to: usize, previous: &[Tap; 4], bypass: [bool; 4]) -> f32 {
        let mix = k[MATRIX_MIX];
        let mut depth = 0.;
        for (from, tap) in previous.iter().enumerate() {
            if bypass[from] {
                continue;
            }
            let pm = k[matrix_key(0, to, from)];
            let fm = k[matrix_key(1, to, from)];
            let ring = k[matrix_key(2, to, from)];
            let x = tap.sample * mix;
            self.phase += x * pm * pm;
            self.fm += 4. * x * fm * fm;
            self.ring *= 1. + mix * ring * (tap.sample - 1.);
            depth += pm + fm;
        }
        mix * depth
    }
}

// Noise has no repeating waveform. Phase shifts its read position and FM
// changes its playback speed. Two overlapping read heads allow either
// direction without a discontinuity when the short history wraps.
#[derive(Clone, Copy)]
struct FeedModulation {
    source: Option<crate::input::AuxSendSource>,
    history: [[f32; 2]; 64],
    write: usize,
    offset: f32,
}

impl Default for FeedModulation {
    fn default() -> Self {
        Self {
            source: None,
            history: [[0.; 2]; 64],
            write: 0,
            offset: 0.,
        }
    }
}

impl FeedModulation {
    #[inline]
    fn tick(&mut self, raw: [f32; 2], input: ModInput, depth: f32) -> [f32; 2] {
        self.write = (self.write + 1) & 63;
        self.history[self.write] = raw;
        if depth <= 0. {
            self.offset = 0.;
            return raw;
        }
        let phase = (self.offset + 8. * input.phase).rem_euclid(32.);
        self.offset = (self.offset + input.fm).rem_euclid(32.);
        let n = phase as usize;
        let frac = phase - n as f32;
        let fade = phase / 32.;
        let wet = (depth * 8.).min(1.);
        std::array::from_fn(|ch| {
            let read = |head: usize| {
                let i = (self.write + head + n) & 63;
                let a = self.history[i][ch];
                a + frac * (self.history[(i + 1) & 63][ch] - a)
            };
            let shifted = (1. - fade) * read(32) + fade * read(0);
            raw[ch] + wet * (shifted - raw[ch])
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Oscillator {
    wave: Wave,
    symmetry: Symmetry,
    companions: [crate::unison::Companion; 2],
    noise: crate::input::OscNoise,
    lanes: [Lane; 16],
    count: usize,
    varying: bool,
    last_tune: [f32; 3],
    last_pan: [f32; 3],
    last_wave_key: [u32; 3],
    highest: f32,
    held_sample: Option<[f32; 2]>,
    pending_sync: Option<f32>,
    pending_wrap: Option<f32>,
}
// The third specialization produces both channels from one oscillator pass.
pub const BOTH: usize = 2;

pub enum PrepareInput<'a> {
    Full(&'a [f32; N], &'a [u16; N]),
    Active(&'a [usize], &'a [f32]),
}

#[derive(Clone, Copy)]
pub struct VoiceCache {
    pub slow_bits: [u32; SOURCES.len()],
    pub slow_deltas: [f32; crate::morph::SLOW_CACHE_LIMIT],
    pub slow_gen: u64,
    pub base_gen: u64,
    pub base_settled: bool,
    pub structural_gen: u64,
    pub has_drift: bool,
    pub lfo_hz_key: [[u32; 3]; 2],
    pub lfo_hz_base: [f32; 2],
    pub lfo_val_key: [[u32; 3]; 2],
    pub lfo_val_cached: [f32; 2],
    pub last_hz_key: [u32; 2],
    pub last_out_knob: u32,
    pub last_effective_bits: u32,
    pub last_bend_bits: u32,
    pub was_fast: bool,
}

impl Default for VoiceCache {
    fn default() -> Self {
        Self {
            slow_bits: [u32::MAX; SOURCES.len()],
            slow_deltas: [0.; crate::morph::SLOW_CACHE_LIMIT],
            slow_gen: 0,
            base_gen: 0,
            base_settled: false,
            structural_gen: 0,
            has_drift: true,
            lfo_hz_key: [[u32::MAX; 3]; 2],
            lfo_hz_base: [0.; 2],
            lfo_val_key: [[u32::MAX; 3]; 2],
            lfo_val_cached: [0.; 2],
            last_hz_key: [u32::MAX; 2],
            last_out_knob: u32::MAX,
            last_effective_bits: u32::MAX,
            last_bend_bits: u32::MAX,
            was_fast: false,
        }
    }
}

#[inline]
fn channels<const SIDE: usize>() -> std::ops::Range<usize> {
    if SIDE == BOTH {
        0..2
    } else {
        SIDE..SIDE + 1
    }
}

impl Lane {
    #[inline]
    fn add<const SIDE: usize>(&self, mix: &mut [f32; 2], y: f32) {
        if SIDE == BOTH {
            for (x, gain) in mix.iter_mut().zip(self.gain) {
                *x += y * gain;
            }
        } else {
            mix[SIDE] += y * self.gain[SIDE];
        }
    }
}
impl Oscillator {
    fn prepare(
        &mut self,
        osc: usize,
        note: f32,
        k: &[f32; N],
        rate: f32,
        settings: &Settings,
        response: crate::unison::Response,
    ) {
        let cyclic = settings.engines[osc].cyclic();
        self.symmetry = if settings.engines[osc].supports_symmetry() {
            Symmetry::new(k[OSC_SYMMETRY[osc]])
        } else {
            Symmetry::default()
        };
        let pos = POSITIONS[osc];
        let u = stack(osc);
        // The input note includes bend, tuning and glide in semitones from
        // A4. At zero tracking only the oscillator's own tuning remains.
        let track = k[OSC_TRACK[osc]];
        let root = if settings.engines[osc].native_c4() {
            -9.
        } else {
            0.
        };
        let tracked = note * track + root * (1. - track);
        let semis = tracked + pitch(k[pos + 1]);
        for (i, v) in self.companions.iter_mut().enumerate() {
            v.prepare(osc, i == 1, semis, k, rate, response.poly);
        }
        let count = if cyclic { voice_count(osc, k) } else { 1 };
        let previous_count = self.count;
        let first = previous_count == 0;
        self.count = count;
        let tune = [semis, k[u + 1], rate];
        let pan_set = [k[pos + 3], k[u + 2], k[pos + 4]];
        let refresh = self.varying || response.active();
        self.varying = response.active();
        let tune_change = refresh || count != previous_count || self.last_tune != tune;
        let pan_change = refresh || count != previous_count || self.last_pan != pan_set;
        // The shorter half-cycle reads the table faster. Select mip levels
        // for the peak speed, including the existing phase warp.
        let speed = self.symmetry.peak_rate() * (1. + k[u + 4] * 0.95);
        if !tune_change && !pan_change {
            let wave_key = [
                k[pos].to_bits(),
                (self.highest * speed).to_bits(),
                rate.to_bits(),
            ];
            if self.last_wave_key != wave_key {
                self.last_wave_key = wave_key;
                self.wave = Wave::new(0, k[pos], self.highest * speed, rate * 0.5);
            }
            return;
        }
        self.last_tune = tune;
        self.last_pan = pan_set;
        let vol = k[pos + 4] / (count as f32).sqrt();
        let uniform_pan = pan_change && (count == 1 || (k[u + 2] == 0. && !refresh));
        let uniform_lr = if uniform_pan && vol != 0. {
            let pan = (k[pos + 3] + response.poly[1]).clamp(0., 1.);
            let (r, l) = (pan * FRAC_PI_2).sin_cos();
            [l, r]
        } else {
            [0.; 2]
        };
        let mut highest = 0f32;
        for (j, lane) in self.lanes[..count].iter_mut().enumerate() {
            let side = if count == 1 {
                0.
            } else {
                2. * j as f32 / (count - 1) as f32 - 1.
            };
            let mix = if count > 1 { 0.5 } else { 0. };
            let [pitch, pan_offset, level] = response.lane(&settings.design.offsets, osc, j, mix);
            if tune_change {
                let hz = (440. * ((semis + pitch + side * k[u + 1] * 0.5) / 12.).exp2())
                    .min(0.225 * rate);
                highest = highest.max(hz);
                lane.step = hz / rate;
            }
            if first || (j >= 4 && j >= previous_count) {
                lane.phase = (j as f32 * 0.177).fract();
                lane.synced = lane.phase;
            }
            if pan_change {
                let gain = vol * (1. + level);
                if gain == 0. {
                    lane.gain = [0.; 2];
                } else if uniform_pan {
                    lane.gain = [uniform_lr[0] * gain, uniform_lr[1] * gain];
                } else {
                    let pan = (k[pos + 3] + pan_offset + 0.5 * side * k[u + 2]).clamp(0., 1.);
                    let (r, l) = (pan * FRAC_PI_2).sin_cos();
                    lane.gain = [l * gain, r * gain];
                }
            }
        }
        if tune_change {
            self.highest = highest;
        }
        self.last_wave_key = [
            k[pos].to_bits(),
            (self.highest * speed).to_bits(),
            rate.to_bits(),
        ];
        self.wave = Wave::new(0, k[pos], self.highest * speed, rate * 0.5);
    }
    // Independent oscillators can accumulate one lane at a time, keeping
    // their table selection, gains and shaper settings fixed for the block.
    fn accumulate<const SIDE: usize, const LEN: usize>(
        &mut self,
        osc: usize,
        k: &[f32; N],
        tables: &Tables,
        library: &crate::assets::Library,
        mix: &mut [[f32; LEN]; 2],
        extra_drive: f32,
    ) {
        let (tables, bank) = library.table(tables, osc);
        let wave = self.wave.in_bank(bank, tables);
        let spectral = k[stack(osc) + 3];
        let warp = k[stack(osc) + 4];
        let drive = (k[DRIVES[osc]] + extra_drive).min(1.);
        let curve = k[DRIVES[osc] + 1];
        for lane in &mut self.lanes[..self.count] {
            let mut phase = lane.phase;
            let mut samples = [0.; LEN];
            for x in &mut samples {
                *x = self.symmetry.phase(phase);
                phase += lane.step;
                if phase >= 1. {
                    phase -= 1.;
                }
            }
            lane.phase = phase;
            lane.synced = phase;
            if (SIDE == BOTH && lane.gain == [0.; 2]) || (SIDE != BOTH && lane.gain[SIDE] == 0.) {
                continue;
            }
            // Keep fixed-size, branch-free interpolation and shaping loops
            // separate so the compiler can vectorize the nonlinear stage.
            if spectral > 0. {
                for x in &mut samples {
                    *x = wave.warped(tables, *x, spectral, warp);
                }
            } else {
                for x in &mut samples {
                    *x = wave.warped(tables, *x, 0., warp);
                }
            }
            for (i, x) in samples.into_iter().enumerate() {
                let y = shape(x, drive, curve, k[CURVE_Y + osc]);
                if SIDE == BOTH {
                    mix[0][i] += y * lane.gain[0];
                    mix[1][i] += y * lane.gain[1];
                } else {
                    mix[SIDE][i] += y * lane.gain[SIDE];
                }
            }
        }
    }

    #[inline(always)]
    fn render<const SIDE: usize, const STUDIO: bool>(
        &mut self,
        osc: usize,
        k: &[f32; N],
        banks: (
            &Tables,
            &crate::assets::Library,
            usize,
            &crate::morph::Weights,
        ),
        mix: &mut [f32; 2],
        input: ModInput,
        extra_drive: f32,
    ) -> Tap {
        let ModInput { master, tapped, .. } = input;
        let (table, bank) = if STUDIO {
            banks.1.table_at(banks.0, osc, banks.2)
        } else {
            banks.1.table(banks.0, osc)
        };
        let wave = self.wave.in_bank(bank, table);
        let scale = banks.1.rates[osc].scale();
        let engine = banks.1.engines[osc];
        let lane0_step = self.lanes[0].step;
        let sample = |p: f32| {
            let p = if STUDIO && input.phase != 0. {
                let shifted = p + input.phase;
                shifted - shifted.floor()
            } else {
                p
            };
            let p = self.symmetry.phase(p);
            if engine == crate::assets::Kind::Dsf {
                use std::f32::consts::{PI, TAU};
                let u = stack(osc);
                let norm_f = (lane0_step * scale * self.symmetry.peak_rate()).clamp(1e-5, 0.48);
                let nyq = (1.0 - norm_f * 3.5).clamp(0.08, 0.90);
                let a = (k[POSITIONS[osc]] * 0.90).min(nyq);
                let ratio = 1. + 3. * k[u + 3];
                let theta = p * TAU;
                let beta = theta * ratio + k[u + 4] * PI;
                let denom = (1. + a * a - 2. * a * beta.cos()).max(0.06);
                let raw = (theta.sin() - a * (theta - beta).sin()) / denom;
                return (raw * (1. - a * a).sqrt()).clamp(-1., 1.);
            }
            engine_sample(engine, p, osc, k, || {
                let u = stack(osc);
                let mut y = wave.warped(table, p, k[u + 3], k[u + 4]);
                if STUDIO {
                    blend_steps(*banks.3, |i, amount| {
                        let (to, b) = banks.1.table_at(banks.0, osc, FIRST + i);
                        let end = self.wave.in_bank(b, to).warped(to, p, k[u + 3], k[u + 4]);
                        y += amount.unwrap_or(1.) * (end - y);
                    });
                }
                y
            })
        };
        let shape_lane = |y| {
            shape(
                y,
                (k[DRIVES[osc]] + extra_drive).min(1.),
                k[DRIVES[osc] + 1],
                k[CURVE_Y + osc],
            )
        };

        let sync = input.sync;
        // Keep the original oscillator loop for independent voices.
        if !tapped && sync == 0. {
            for lane in &mut self.lanes[..self.count] {
                let phase = lane.phase;
                lane.phase += lane.step * scale;
                if lane.phase >= 1. {
                    lane.phase -= 1.;
                }
                lane.synced = lane.phase;
                if lane.gain == [0.; 2] {
                    continue;
                }
                let y = shape_lane(sample(phase));
                lane.add::<SIDE>(mix, y);
            }
            return Tap::default();
        }
        let fm = 1. + input.fm;
        let ring = input.ring;
        let mut tap = Tap::default();
        for (j, lane) in self.lanes[..self.count].iter_mut().enumerate() {
            let phase = lane.phase;
            let step = (lane.step * scale * fm).clamp(-0.45, 0.45);
            let next = phase + step;
            let wrap = next >= 1. || next < 0.;
            lane.phase = if wrap { next - next.floor() } else { next };
            if lane.gain == [0.; 2] && !(j == 0 && tapped) {
                continue;
            }
            let mut dry = sample(phase);
            if sync > 0. {
                // Preserve the fraction of the master cycle past the reset.
                if master.wrapped {
                    lane.synced = (master.overshoot * step).rem_euclid(1.);
                }
                let wet = sample(lane.synced);
                dry += sync * (wet - dry);
                lane.synced = (lane.synced + step).rem_euclid(1.);
            } else {
                lane.synced = lane.phase;
            }
            // Tap before ring multiplication so a fully wet cycle cannot
            // collapse into a permanently silent feedback loop.
            let y = shape_lane(dry);
            if j == 0 && tapped {
                tap.sample = y.clamp(-1., 1.);
                tap.wrapped = wrap;
                if wrap {
                    tap.overshoot = if step > 0. {
                        (next - 1.) / step
                    } else {
                        next / step
                    };
                }
            }
            lane.add::<SIDE>(mix, y * ring);
        }
        tap
    }
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            processor: Default::default(),
            timing: Default::default(),
            orbit: 0.,
            orbit_glide: Default::default(),
            orbit_motion: Default::default(),
            active: false,
            held: false,
            note: 0,
            channel: 0,
            id: None,
            age: 0,
            member: None,
            pressure: None,
            slide: None,
            tuning: 0.,
            played: 0.,
            from: 0.,
            progress: 1.,
            effective: 60.,
            envelopes: [Envelope::default(); 4],
            amp_gate: 0.,
            weights: Default::default(),
            lfo: [0.; 2],
            sources: [0.; SOURCES.len()],
            values: [0.; N],
            velocity: 0.,
            speed: [[0.; 3]; CONTOURS.len()],
            envelope_times: [[-1.; 3]; CONTOURS.len()],
            taps: Default::default(),
            fast: Default::default(),
            oscillators: Default::default(),
            generators: Default::default(),
            files: [0.; crate::patch::CUES],
            card: 0,
            cue: LIVE,
            studio: false,
            network: false,
            noise_network: false,
            feed_mod: Default::default(),
            free_phase: 0.,
            drift: Default::default(),
            seed: 1,
            feed_noise: Default::default(),
            hz: 440.,
            rate: 96000.,
            output: 0.,
            rack: filters::Rack::default(),
            pending_strike: 0.,
            excite_gain: 1.,
            excite_target: 1.,
            vintage_walk: 0.,
            vintage_seed: 0,
            coupling_applied: false,
            coupling: Default::default(),
            extra: Extra::default(),
            gesture: GestureState::default(),
        }
    }
}
#[derive(Clone, Copy)]
pub struct Voice {
    pub processor: crate::studio::Processor,
    pub timing: crate::timing::State,
    pub gesture: GestureState,
    pub orbit: f32,
    pub orbit_glide: crate::studio::OrbitGlide,
    pub orbit_motion: crate::studio::OrbitMotion,
    pub extra: Extra,
    pub active: bool,
    pub held: bool,
    pub note: u8,
    pub channel: u8,
    pub id: Option<i32>,
    pub age: u64,
    pub member: Option<Channel>,
    pub pressure: Option<f32>,
    pub slide: Option<f32>,
    pub tuning: f32,
    pub played: f32,
    pub effective: f32,
    from: f32,
    progress: f32,
    pub(crate) envelopes: [Envelope; 4],
    pub(crate) amp_gate: f32,
    pub weights: crate::morph::Weights,
    pub lfo: [f32; 2],
    pub sources: [f32; SOURCES.len()],
    pub values: [f32; N],
    velocity: f32,
    speed: [[f32; 3]; CONTOURS.len()],
    envelope_times: [[f32; 3]; CONTOURS.len()],
    taps: [Tap; 4],
    pub fast: crate::audio_rate::Fast,
    oscillators: [Oscillator; 3],
    pub generators: [crate::generators::Generator; 3],
    pub files: [f32; crate::patch::CUES],
    pub card: usize,
    pub cue: usize,
    studio: bool,
    network: bool,
    noise_network: bool,
    feed_mod: FeedModulation,
    pub free_phase: f32,
    drift: crate::unison::Variation,
    seed: u32,
    feed_noise: crate::input::FeedNoise,
    hz: f32,
    rate: f32,
    output: f32,
    pub pending_strike: f32,
    pub excite_gain: f32,
    pub excite_target: f32,
    vintage_walk: f32,
    vintage_seed: u32,
    coupling_applied: bool,
    coupling: crate::effects::VoiceCoupling,
    pub rack: filters::Rack,
}

impl Voice {
    pub fn start(note: u8, velocity: f32, channel: u8, id: Option<i32>, age: u64) -> Self {
        let mut generators = [crate::generators::Generator::default(); 3];
        for (index, g) in generators.iter_mut().enumerate() {
            g.seed(age as u32, index);
        }
        Self {
            active: true,
            played: note as f32,
            effective: note as f32,
            seed: age as u32,
            extra: Extra::start(age as u32),
            generators,
            held: true,
            note,
            velocity,
            channel,
            id,
            age,
            ..Self::default()
        }
    }

    pub fn retarget(&mut self, key: crate::performance::Key, age: u64, from: f32) {
        self.from = from;
        self.played = from;
        self.progress = 0.;
        self.gesture.glide_velocity = 0.;
        self.note = key.note;
        self.id = key.id;
        self.channel = key.channel;
        self.held = true;
        self.age = age;
        self.velocity = key.velocity;
        self.member = None;
        self.pressure = None;
        self.slide = None;
        self.tuning = 0.;
    }
    // Decide each amplitude gate independently of linked ADSR parameters.
    // Keep the full contour state for a held attack or decay on either side.
    pub(crate) fn overlap_envelopes(&self, p: &crate::performance::Performance) -> [Envelope; 4] {
        use crate::performance::{Mode, Retrigger};
        std::array::from_fn(|j| match p.retrigger[j] {
            Retrigger::Hold => self.envelopes[j],
            Retrigger::Follow if p.mode == Mode::Legato => self.envelopes[j],
            _ => Envelope::default(),
        })
    }
    pub fn release(&mut self) {
        for env in &mut self.envelopes {
            env.release();
        }
        self.extra.release();
    }
    /// Apply a probabilistic re-excitation to this held voice.
    pub fn excite(&mut self, target: crate::prob_excite::Target, strength: f32) {
        let strength = strength.clamp(0.05, 1.);
        if target.includes_envelopes() {
            for env in &mut self.envelopes {
                env.retrigger_soft(strength);
            }
            self.excite_target = (0.35 + 0.65 * strength).clamp(0.25, 1.);
        }
        if target.includes_resonator() {
            self.pending_strike = self.pending_strike.max(strength);
        }
        if target.includes_grains() {
            for g in &mut self.generators {
                g.trigger_burst();
            }
        }
    }
    pub fn fresh(&self) -> bool {
        self.oscillators[0].count == 0
    }
    pub fn gated(&self) -> bool {
        self.active && !matches!(self.envelopes[0].own.stage, Stage::Release)
    }
    pub fn note_velocity(&self) -> f32 {
        self.velocity
    }
    #[allow(dead_code)]
    pub fn sample_sources(
        &mut self,
        channel: Channel,
        settings: &Settings,
        right: bool,
        input_mod: [f32; 2],
    ) {
        self.sources[..5].copy_from_slice(&[
            settings.design.lfos[0].value(self.lfo[0], self.values[RATE_1 + 1], right),
            settings.design.lfos[1].value(self.lfo[1], self.values[RATE_2 + 1], right),
            self.envelopes[0].level,
            self.velocity,
            channel.wheel,
        ]);
        self.extra.write(&mut self.sources, settings.macros);
        for (s, env) in AMP_SOURCES.into_iter().zip(self.envelopes) {
            self.sources[s] = env.level;
        }
        self.sources[PRESSURE] = self.pressure.unwrap_or(channel.pressure);
        self.sources[SLIDE] = self.slide.unwrap_or(channel.slide);
        self.sources[KEY_SOURCE] = self.gesture.key_x;
        self.sources[STRIKE_SOURCE] = self.gesture.dz;
        self.sources[GLIDE_VELOCITY] = self.gesture.glide_velocity;
        self.sources[MAIN_MOD..=AUX_MOD].copy_from_slice(&input_mod);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn sample_sources_cached(
        &mut self,
        vc: &mut VoiceCache,
        channel: Channel,
        settings: &Settings,
        cache: &crate::modulation::ModCache,
        shared: &crate::morph::Shared,
        right: bool,
        input_mod: [f32; 2],
        mask: u64,
    ) {
        for j in 0..2 {
            if mask & (1u64 << j) == 0 {
                continue;
            }
            let shape = self.values[RATE_1 + 1 + 2 * j];
            let pb = self.lfo[j].to_bits();
            let sb = shape.to_bits();
            if pb == shared.last_phase[j].to_bits()
                && (cache.lfos[j].lfo.custom || sb == shared.last_shape[j].to_bits())
            {
                self.sources[j] = shared.sources[j];
            } else {
                let key = [
                    pb,
                    if cache.lfos[j].lfo.custom { 0 } else { sb },
                    cache.lfos[j].gen,
                ];
                if vc.lfo_val_key[j] == key {
                    self.sources[j] = vc.lfo_val_cached[j];
                } else {
                    let v = cache.lfos[j].value(self.lfo[j], shape, right);
                    vc.lfo_val_key[j] = key;
                    vc.lfo_val_cached[j] = v;
                    self.sources[j] = v;
                }
            }
        }
        self.sources[2] = self.envelopes[0].level;
        self.sources[3] = self.velocity;
        self.sources[4] = channel.wheel;
        self.extra.write(&mut self.sources, settings.macros);
        for (s, env) in AMP_SOURCES.into_iter().zip(self.envelopes) {
            self.sources[s] = env.level;
        }
        self.sources[PRESSURE] = self.pressure.unwrap_or(channel.pressure);
        self.sources[SLIDE] = self.slide.unwrap_or(channel.slide);
        self.sources[KEY_SOURCE] = self.gesture.key_x;
        self.sources[STRIKE_SOURCE] = self.gesture.dz;
        self.sources[GLIDE_VELOCITY] = self.gesture.glide_velocity;
        self.sources[MAIN_MOD..=AUX_MOD].copy_from_slice(&input_mod);
    }

    #[cfg(test)]
    pub fn prepare(
        &mut self,
        target: [f32; N],
        channel: Channel,
        rate_hz: f32,
        stride: usize,
        settings: &Settings,
    ) {
        let mut cache = crate::modulation::ModCache::default();
        let mut vc = VoiceCache::default();
        let routes = crate::morph::SoundRoutes::default();
        let mixer = crate::morph::Mixer::default();
        cache.sync(settings, &routes, &mixer, &target, None);
        self.prepare_cached(
            &mut vc,
            PrepareInput::Full(&target, &[u16::MAX; N]),
            channel,
            rate_hz,
            stride,
            settings,
            &mut cache,
            None,
            u64::MAX,
            0,
            true,
            true,
            [true; 3],
            &crate::effects::VoiceCoupling::default(),
            false,
        );
    }

    #[allow(clippy::too_many_arguments)]
    pub fn prepare_cached(
        &mut self,
        vc: &mut VoiceCache,
        input: PrepareInput<'_>,
        channel: Channel,
        rate_hz: f32,
        stride: usize,
        settings: &Settings,
        cache: &mut crate::modulation::ModCache,
        shared_extra: Option<&Extra>,
        mask: u64,
        base_gen: u64,
        has_structural_dest: bool,
        has_adsr_dest: bool,
        has_osc_dest: [bool; 3],
        coupling: &crate::effects::VoiceCoupling,
        is_right: bool,
    ) {
        let dt = stride as f32 / rate_hz;
        // Feedback routes use the previous control tick, so self-modulation
        // and crossed LFO assignments never require a recursive evaluation.
        let fresh = self.oscillators[0].count == 0;
        let smooth = if fresh { 1. } else { (dt * 800.).min(1.) };
        let mut any_knob_changed = fresh;
        match input {
            PrepareInput::Full(target, dest_slot) => {
                let mut non_active_settled = true;
                for (i, (v, &t)) in self.values.iter_mut().zip(target).enumerate() {
                    let d = t - *v;
                    if d != 0. {
                        if fresh || d.abs() < 1e-7 {
                            *v = t;
                        } else {
                            *v += d * smooth;
                            if dest_slot[i] == u16::MAX {
                                non_active_settled = false;
                            }
                        }
                        any_knob_changed = true;
                    }
                }
                if non_active_settled && base_gen != 0 {
                    vc.base_settled = true;
                    vc.base_gen = base_gen;
                } else {
                    vc.base_settled = false;
                }
            }
            PrepareInput::Active(dests, vals) => {
                for (&i, &t) in dests.iter().zip(vals) {
                    let v = &mut self.values[i];
                    let d = t - *v;
                    if d != 0. {
                        if d.abs() < 1e-7 {
                            *v = t;
                        } else {
                            *v += d * smooth;
                        }
                        any_knob_changed = true;
                    }
                }
            }
        }
        let fast_now = self.fast.running();
        let structural_dirty = fresh
            || vc.structural_gen != cache.structural_gen
            || fast_now
            || vc.was_fast
            || (has_structural_dest && any_knob_changed);
        vc.was_fast = fast_now;
        let rate_changed = self.rate.to_bits() != rate_hz.to_bits();
        if structural_dirty {
            let bypass = settings.design.bypass;
            let matrix = !bypass.osc_mod && self.values[MATRIX_MIX] > 0.;
            self.noise_network = matrix
                && !bypass.noise
                && (self.values[NOISE_PM..NOISE_END] != [0.; 21] || self.fast.drives_noise());
            self.network = self.noise_network
                || matrix
                    && (self.values[NETWORK..MATRIX_MIX] != [0.; 27] || self.fast.drives_matrix());
            let feed = (!bypass.noise && (self.values[AUX] > 0. || self.noise_network))
                .then_some(settings.design.input.aux_send);
            // A core blend only changes the filter recurrence. Independent
            // oscillators can still run a full control interval at a time.
            self.studio = self.network
                || self.fast.filter
                || self.fast.has_ext()
                || feed.is_some()
                || (!bypass.resonance
                    && (self.values[BODY] > 0.
                        || settings.design.input.body_excite
                            != crate::input::BodyExciteSource::Internal))
                || settings
                    .engines
                    .iter()
                    .any(|e| e.live() || *e == crate::assets::Kind::Noise)
                || settings.amp_mode != crate::performance::AmpMode::Envelope
                || (!bypass.osc_mod && self.values[175..178] != [0.; 3])
                || LOWER
                    .iter()
                    .chain(&UPPER)
                    .any(|keys| self.values[keys[0]] > 0.);
            if self.feed_mod.source != feed {
                // Never read samples from a previously selected input bus.
                self.feed_mod = FeedModulation {
                    source: feed,
                    ..Default::default()
                };
                self.taps[3] = Tap::default();
            }
            if let Some(source) = feed {
                self.feed_noise.prepare(source, rate_hz);
            }
            vc.has_drift = !(self.values[238..244] == [0.; 6]
                && self.values[246..248] == [0.; 2]
                && FILTER_SPREAD.iter().all(|&i| self.values[i] == 0.)
                && VARIATION[1..]
                    .iter()
                    .all(|keys| keys[..6].iter().all(|&i| self.values[i] == 0.)));
            vc.structural_gen = cache.structural_gen;
        } else if rate_changed {
            if let Some(source) = self.feed_mod.source {
                self.feed_noise.prepare(source, rate_hz);
            }
        }
        let coupling_active = coupling.active_mask != 0;
        let coupling_dirty = coupling_active || self.coupling_applied;
        self.coupling = *coupling;
        self.coupling_applied = coupling_active;

        let mut color;
        let offset;
        let mut vintage_pitch_st = 0f32;
        let mut vintage_phase_loose = 0f32;
        let mut halo_detune_st = 0f32;
        let mut halo_phase_spread = 0f32;
        let k = if !vc.has_drift && !coupling_active {
            offset = [crate::unison::Response::default(); 3];
            &self.values
        } else {
            color = self.values;
            offset = if vc.has_drift {
                self.drift.apply(
                    &mut color,
                    &settings.design.offsets,
                    self.card,
                    self.age,
                    dt,
                )
            } else {
                [crate::unison::Response::default(); 3]
            };
            if coupling_active {
                use crate::effects::{HALO_BIT, VINTAGE_BIT};
                if coupling.active_mask & VINTAGE_BIT != 0 {
                    let base_seed =
                        self.seed.wrapping_add(if is_right { 0x517c_c1b7 } else { 0x9e37_79b9 });
                    let hash_signed = |salt: u32| -> f32 {
                        let m = crate::studio::mix_seed(base_seed, salt);
                        (m >> 8) as f32 / 8_388_608. - 1.
                    };
                    if self.vintage_seed == 0 {
                        self.vintage_seed = crate::studio::mix_seed(base_seed, 17);
                    }
                    let step = (crate::studio::random(&mut self.vintage_seed) * 2. - 1.)
                        * (dt * 1.8).min(0.15);
                    self.vintage_walk = (self.vintage_walk * (1. - (dt * 0.45).min(0.1)) + step)
                        .clamp(-1., 1.);
                    let w = coupling.vintage_wet;
                    let tol = coupling.vintage_tolerance * w;
                    vintage_pitch_st =
                        (coupling.vintage_drift * w * 0.22 * self.vintage_walk
                            + tol * 0.14 * hash_signed(1))
                        .clamp(-0.45, 0.45);
                    let cut_off = tol * 0.055 * hash_signed(2);
                    let res_off = tol * 0.07 * hash_signed(3);
                    for (cut, res) in [(CUTOFF, RES), (CUT2, RES2), (CUT3, RES3)] {
                        color[cut] = (color[cut] + cut_off).clamp(0., 1.);
                        color[res] = (color[res] + res_off).clamp(0., 1.);
                    }
                    let env_off = coupling.vintage_env_var * w * 0.07 * hash_signed(4);
                    for a in CONTOURS {
                        color[a + 1] = (color[a + 1] + env_off).clamp(0., 1.);
                    }
                    vintage_phase_loose =
                        (coupling.vintage_phase_loose * w * (0.5 + 0.5 * hash_signed(5)))
                            .clamp(0., 1.);
                }
                if coupling.active_mask & HALO_BIT != 0 {
                    let w = coupling.halo_wet;
                    halo_detune_st = (coupling.halo_detune_cents * w * 0.01).clamp(0., 0.28);
                    halo_phase_spread = (coupling.halo_phase_spread * w).clamp(0., 0.5);
                    let detune_nudge = 0.08 * w * (coupling.halo_detune_cents / 24.);
                    let spread_nudge = 0.18 * w * (coupling.halo_phase_spread / 0.5);
                    for j in 0..3 {
                        let u = stack(j);
                        color[u + 1] = (color[u + 1] + detune_nudge).clamp(0., 1.);
                        color[u + 2] = (color[u + 2] + spread_nudge).clamp(0., 1.);
                    }
                }
            }
            &color
        };
        for (i, key) in [RATE_1, RATE_2].into_iter().enumerate() {
            if mask & (1u64 << i) == 0 {
                continue;
            }
            let lfo = &settings.design.lfos[i];
            if lfo.mode == 2 && self.lfo[i] >= 1. {
                continue;
            }
            let rate_knob = k[key];
            let hz_key = [
                rate_knob.to_bits(),
                settings.bpm.to_bits(),
                lfo.division as u32,
            ];
            if vc.lfo_hz_key[i] != hz_key {
                vc.lfo_hz_key[i] = hz_key;
                vc.lfo_hz_base[i] = if lfo.division == 0 {
                    rate(rate_knob)
                } else {
                    settings.bpm / 60. * 2f32.powi(4 - lfo.division.min(8) as i32)
                };
            }
            let hz = cache.lfos[i].hz_with_base(vc.lfo_hz_base[i], self.note);
            lfo.advance(&mut self.lfo[i], dt * hz);
        }
        self.extra
            .advance_cached(dt, k, settings, cache, shared_extra, mask, self.note);
        // Rate is time per octave. Retargeting starts from the in-flight pitch.
        if self.progress < 1. {
            let interval = self.note as f32 - self.from;
            let duration = glide_time(k[GLIDE])
                * match settings.glide_mode {
                    crate::performance::GlideMode::Time => 1.,
                    crate::performance::GlideMode::Rate => interval.abs() / 12.,
                };
            self.progress = if duration <= dt {
                1.
            } else {
                (self.progress + dt / duration).min(1.)
            };
            self.played = if self.progress >= 1. {
                self.gesture.glide_velocity = 0.;
                self.note as f32
            } else {
                // Measure pitch travel before bend and tuning. Stepped glides
                // only produce velocity on ticks where the pitch actually jumps.
                let pitch = self.from + settings.glide_curve.position(self.progress) * interval;
                let (distance, time) =
                    if settings.glide_curve == crate::performance::GlideCurve::Linear {
                        // Exact slope avoids quantising slow slides to the pitch's f32 precision.
                        (interval, duration)
                    } else {
                        (pitch - self.played, dt)
                    };
                self.gesture.glide_velocity = distance / (distance.abs() + 48. * time);
                pitch
            };
        } else {
            self.gesture.glide_velocity = 0.;
            self.played = self.note as f32;
        }
        let bend = channel.bend + self.tuning + (self.played - self.note as f32) + vintage_pitch_st;
        self.effective = self.note as f32 + bend;
        let pressure = self.pressure.unwrap_or(channel.pressure);
        self.gesture.key_x = ((self.effective - 21.) / 87.).clamp(0., 1.);
        let dp = (pressure - self.gesture.prev_pressure).max(0.);
        self.gesture.prev_pressure = pressure;
        let spike = (dp / dt.max(1e-4) * 0.08).clamp(0., 1.);
        let init_strike = if fresh { self.velocity } else { 0. };
        let dz_decay = cache.dz_decay(dt);
        self.gesture.dz = (self.gesture.dz * dz_decay).max(spike).max(init_strike);
        self.gesture.gate = if self.gated() { 1. } else { 0. };
        let rise_ms = 3.0f32;
        let persist_ms = crate::timing::TIMES
            [settings.touch_persist as usize % crate::timing::TIMES.len()]
        .max(1) as f32;
        let t_ms = if pressure >= self.gesture.touch_amp {
            rise_ms
        } else {
            persist_ms
        };
        if (pressure - self.gesture.touch_amp).abs() > 1e-7 {
            self.gesture.touch_amp +=
                (pressure - self.gesture.touch_amp) * (dt / (dt + 0.001 * t_ms));
            self.gesture.touch_amp = self.gesture.touch_amp.clamp(0., 1.);
        } else {
            self.gesture.touch_amp = pressure.clamp(0., 1.);
        }
        if !self.held && self.gesture.touch_amp <= 1e-4 && self.gesture.energy <= 1e-4 {
            self.gesture.tail_silent += dt;
        } else {
            self.gesture.tail_silent = 0.;
        }
        for g in &mut self.generators {
            g.refresh();
        }
        let eff_bits = self.effective.to_bits();
        let bend_bits = bend.to_bits();
        let pitch_changed = eff_bits != vc.last_effective_bits || bend_bits != vc.last_bend_bits;
        let dsp_dirty = any_knob_changed
            || vc.has_drift
            || structural_dirty
            || rate_changed
            || pitch_changed
            || coupling_dirty;
        if !dsp_dirty {
            return;
        }
        vc.last_effective_bits = eff_bits;
        vc.last_bend_bits = bend_bits;
        // Use the smoothed times after per-voice timing offsets. Sustain is
        // read separately on every sample and doesn't affect these speeds.
        if fresh || rate_changed || vc.has_drift || has_adsr_dest || structural_dirty || coupling_dirty {
            for (i, a) in CONTOURS.into_iter().enumerate() {
                let times = [k[a], k[a + 1], k[a + 3]];
                if rate_changed || self.envelope_times[i] != times {
                    self.envelope_times[i] = times;
                    self.speed[i] = times.map(|t| (seconds(t) * rate_hz).recip());
                }
            }
        }
        self.rate = rate_hz;
        let hz_key = [eff_bits, rate_hz.to_bits()];
        if vc.last_hz_key != hz_key {
            vc.last_hz_key = hz_key;
            self.hz = (440. * ((self.effective - 69.) / 12.).exp2()).min(rate_hz * 0.22);
        }
        self.rack.set_bypass(settings.design.bypass.filters);
        self.rack.post_drive = settings.design.filter_post_drive;
        self.rack.extra_drive = if coupling.active_mask & crate::effects::SUSTAINER_BIT != 0 {
            coupling.sustainer_drive.min(0.35)
        } else {
            0.
        };
        self.rack.prepare(k, &self.values, self.effective, rate_hz);
        for (index, osc) in self.oscillators.iter_mut().enumerate() {
            let start = osc.count == 0;
            if start
                || structural_dirty
                || rate_changed
                || pitch_changed
                || vc.has_drift
                || has_osc_dest[index]
                || coupling_dirty
            {
                let halo_osc_st = match index {
                    0 => -0.5 * halo_detune_st,
                    2 => 0.5 * halo_detune_st,
                    _ => 0.,
                } * if is_right { -1. } else { 1. };
                osc.prepare(
                    index,
                    self.note as f32 - 69. + bend + halo_osc_st,
                    k,
                    rate_hz,
                    settings,
                    offset[index],
                );
                let phase = (k[VARIATION[index][3]] + vintage_phase_loose).clamp(0., 1.);
                if start && (phase > 0. || halo_phase_spread > 0.) {
                    let count = osc.lanes.len().max(1) as f32;
                    let side_shift = if is_right { 0.5 * halo_phase_spread } else { 0. };
                    for (li, lane) in osc.lanes.iter_mut().enumerate() {
                        let halo_shift = side_shift + (li as f32 / count) * halo_phase_spread;
                        lane.phase = (lane.phase + self.free_phase * phase + halo_shift).fract();
                        lane.synced = lane.phase;
                    }
                }
            }
        }
        let out_bits = k[OUT].to_bits();
        if vc.last_out_knob != out_bits {
            vc.last_out_knob = out_bits;
            self.output = (db(k[OUT]) / 6.0206).exp2() * (k[OUT] * 50.).min(1.);
        }
    }

    // Independent oscillators can run lane by lane. Coupled oscillators
    // retain their sample order. Both feed the same block filter path.
    #[allow(clippy::too_many_arguments)]
    pub fn render_block<const SIDE: usize, const LEN: usize>(
        &mut self,
        tables: &Tables,
        library: &crate::assets::Library,
        out: &mut [[f32; 2]; LEN],
        mem: &mut [filters::Memory; 2],
        tables_vary: bool,
        settings: &Settings,
        input_slice: &crate::input::InputSlice<'_>,
        traces: &mut [[f32; 3]],
    ) -> bool {
        debug_assert_eq!(traces.len() * crate::engine::OVERSAMPLE, LEN);
        let k = &self.values;
        let coupled = self.studio
            || library.rates != [OscRate::Double; 3]
            || tables_vary
            || ((SIDE == BOTH || LEN != BLOCK)
                && library.engines != [crate::assets::Kind::Table; 3])
            || library
                .engines
                .iter()
                .any(|&kind| kind.cyclic() && kind != crate::assets::Kind::Table)
            || (!settings.design.bypass.osc_mod && k[SYNC_DEPTH..SYNC_DEPTH + 3] != [0.; 3]);
        // Coupled sources use the scalar studio path at the original input
        // offsets. Body placement and audio-rate routes stay sample based.
        if self.fast.running()
            || (coupled && (LEN != BLOCK || !self.studio
                || (!settings.design.bypass.resonance && k[BODY] != 0.)))
            || ((coupled || LEN != BLOCK)
                && settings.amp_mode != crate::performance::AmpMode::Envelope)
        {
            return false;
        }
        // A release ending inside this block needs sample-accurate tail
        // bookkeeping. Fall back before changing any real voice state.
        let mut envelopes = self.envelopes;
        let mut gate = self.amp_gate;
        let step = self.gate_step();
        let mut levels = [0.; LEN];
        let mut weights = [[0.; LEN]; 4];
        for (frame, level) in levels.iter_mut().enumerate() {
            if !advance_envelopes(&mut envelopes, &self.speed, k, self.rate.recip()) {
                return false;
            }
            gate = (gate + step).clamp(0., 1.);
            let (gain, balance) = source_gains(
                envelopes,
                settings.design.amp_routing,
                gate,
                self.velocity * self.excite_gain,
                0.,
            );
            *level = gain;
            for j in 0..4 {
                weights[j][frame] = balance[j];
            }
        }
        self.envelopes = envelopes;
        self.amp_gate = gate;
        let mut buses = [[[0.; LEN]; FILTERS]; 2];
        if coupled {
            for (i, &gain) in levels.iter().enumerate() {
                let frame = i / crate::engine::OVERSAMPLE;
                let sample = self.source_sample::<SIDE, true>(
                    tables,
                    library,
                    settings,
                    input_slice,
                    frame,
                    i % crate::engine::OVERSAMPLE,
                    &mut traces[frame],
                    gain,
                    std::array::from_fn(|j| weights[j][i]),
                );
                for ch in channels::<SIDE>() {
                    for (dst, src) in buses[ch].iter_mut().zip(sample) {
                        dst[i] = src[ch];
                    }
                }
            }
        } else {
            self.taps = [Tap::default(); 4];
            for (j, osc) in self.oscillators.iter_mut().enumerate() {
                if SIDE == BOTH || LEN != BLOCK {
                    // A previous single-rate block may have left a held sample.
                    osc.held_sample = None;
                    osc.pending_wrap = None;
                    osc.pending_sync = None;
                }
                if library.bypass[j] {
                    continue;
                }
                let mut mix = [[0.; LEN]; 2];
                let file = !library.engines[j].cyclic();
                if SIDE == BOTH || !file {
                    osc.accumulate::<SIDE, LEN>(
                        j,
                        k,
                        tables,
                        library,
                        &mut mix,
                        self.coupling.sustainer_drive * 0.65,
                    );
                } else {
                    let drive = DRIVES[j];
                    let gain = osc.lanes[0].gain[SIDE];
                    let samples = self.generators[j].render::<SIDE, LEN>(
                        j,
                        library,
                        k,
                        osc.highest,
                        self.rate,
                        self.files,
                    );
                    for (x, raw) in mix[SIDE].iter_mut().zip(samples) {
                        *x = shape(raw[SIDE], k[drive], k[drive + 1], k[curve_y(drive)]) * gain;
                    }
                }
                for ch in channels::<SIDE>() {
                    let samples = &mut mix[ch];
                    for (sample, weight) in samples.iter_mut().zip(weights[j]) {
                        *sample *= weight;
                    }
                    if self.rack.split || file {
                        for (b, bus) in buses[ch].iter_mut().enumerate() {
                            let gain = k[FILTER_SENDS[b] + j];
                            if gain != 0. {
                                for (dst, &x) in bus.iter_mut().zip(samples.iter()) {
                                    *dst += x * gain;
                                }
                            }
                        }
                    } else {
                        for (dst, &x) in buses[ch][0].iter_mut().zip(samples.iter()) {
                            *dst += x;
                        }
                    }
                }
                for (i, trace) in traces.iter_mut().enumerate() {
                    let frame = i * crate::engine::OVERSAMPLE;
                    let mono = if SIDE == BOTH {
                        mix[0][frame] + mix[1][frame]
                    } else {
                        mix[SIDE][frame]
                    };
                    trace[j] += 0.5 * mono * levels[frame];
                }
            }
        }
        let k = &self.values;
        for ch in channels::<SIDE>() {
            self.rack.process_channel(k, &mut buses[ch], ch, &mut mem[ch]);
        }
        // Preserve the scalar gesture follower for newly blocked spans.
        // Only the original full, independent stereo blocks omit it.
        for (i, pair) in out.iter_mut().enumerate() {
            for ch in channels::<SIDE>() {
                let scaled = buses[ch][0][i] * levels[i];
                if SIDE == BOTH || coupled || LEN != BLOCK {
                    self.gesture.follow(scaled);
                }
                pair[ch] += self.output * scaled;
            }
        }
        true
    }

    // Ramp the pedal-aware gate over one millisecond to avoid clicks.
    fn gate_step(&self) -> f32 {
        (if self.gated() { 1000. } else { -1000. }) / self.rate
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn tick<const SIDE: usize>(
        &mut self,
        tables: &Tables,
        library: &crate::assets::Library,
        settings: &Settings,
        cache: &crate::modulation::ModCache,
        mem: &mut [filters::Memory; 2],
        input_slice: &crate::input::InputSlice<'_>,
        frame: usize,
        sub: usize,
        trace: &mut [f32; 3],
    ) -> [f32; 2] {
        if self.studio
            || self.rack.extra
            || library.snapshots.iter().any(Option::is_some)
            || library.engines != [crate::assets::Kind::Table; 3]
        {
            self.render::<SIDE, true>(
                tables, library, settings, cache, mem, input_slice, frame, sub, trace,
            )
        } else {
            self.render::<SIDE, false>(
                tables, library, settings, cache, mem, input_slice, frame, sub, trace,
            )
        }
    }
    // Network, sync and file sources must see every preceding oscillator
    // tap. They can still feed the downstream filter bank a block at a time.
    #[allow(clippy::too_many_arguments)]
    fn source_sample<const SIDE: usize, const STUDIO: bool>(
        &mut self,
        tables: &Tables,
        library: &crate::assets::Library,
        settings: &Settings,
        input_slice: &crate::input::InputSlice<'_>,
        frame: usize,
        sub: usize,
        trace: &mut [f32; 3],
        gain: f32,
        balance: [f32; 4],
    ) -> [[f32; 2]; FILTERS] {
        let k = &self.values;
        let ext_main = input_slice.main_2x[frame][sub];
        let ext_aux = input_slice.aux_2x[frame][sub];
        let mut buses = [[0.; 2]; FILTERS];
        // One oversampled sample of delay makes cyclic FM deterministic.
        let previous = self.taps;
        let bypass = settings.design.bypass;
        let off = bypass.sources(library.bypass);
        for (index, osc) in self.oscillators.iter_mut().enumerate() {
            if library.bypass[index] {
                self.taps[index] = Tap::default();
                osc.held_sample = None;
                osc.pending_wrap = None;
                osc.pending_sync = None;
                continue;
            }
            let source = if STUDIO {
                crate::studio::modulator(index, k[175 + index])
            } else {
                (index + 1) % 3
            };
            // Ignore the last pre-bypass sync edge as well as the audio.
            let master = if bypass.osc_mod || library.bypass[source] {
                Tap::default()
            } else {
                previous[source]
            };
            let carrier = (index + 2) % 3;
            let tapped = !bypass.osc_mod && (STUDIO && (self.network || k[175..178] != [0.; 3])
                || self.fast.active()
                || k[SYNC_DEPTH + carrier] != 0.);
            let mut input = ModInput {
                master,
                tapped,
                sync: if bypass.osc_mod { 0. } else { k[SYNC_DEPTH + index] },
                ring: 1.,
                ..Default::default()
            };
            if STUDIO && self.network && !bypass.osc_mod {
                input.matrix(k, index, &previous, off);
            }
            if self.coupling.sustainer_fm > 0. && !bypass.osc_mod && !library.bypass[source] {
                input.fm += previous[source].sample * self.coupling.sustainer_fm;
                input.tapped = true;
            }
            // The filter buses and feedback edges run at 2×. Hold a 1×
            // source for two ticks or average two 4× samples after shaping.
            let rate = library.rates[index];
            let file = STUDIO && !library.engines[index].cyclic();
            let held = osc.held_sample.take();
            let pending_wrap = osc.pending_wrap.take();
            let mut pair = [0.; 2];
            let mut tap = Tap::default();
            if let (OscRate::Single, Some(value)) = (rate, held) {
                pair = value;
                tap.sample = previous[index].sample;
                if let Some(over) = pending_wrap {
                    tap.wrapped = true;
                    tap.overshoot = over;
                }
                osc.pending_sync = master.wrapped.then_some(master.overshoot);
            } else {
                let pending = osc.pending_sync.take();
                if rate == OscRate::Single {
                    if master.wrapped {
                        input.master.overshoot *= 0.5;
                    } else if let Some(over) = pending {
                        input.master.wrapped = true;
                        input.master.overshoot = (1. + over) * 0.5;
                    }
                }
                let quad = rate == OscRate::Quad;
                if quad {
                    input.master.overshoot *= 2.;
                }
                for sub in 0..if quad { 2 } else { 1 } {
                    let mut sample = [0.; 2];
                    let t = if file {
                        let kind = library.engines[index];
                        let mut raw = if kind == crate::assets::Kind::LiveIn {
                            if library.input_bus[index] == 0 {
                                ext_main
                            } else {
                                ext_aux
                            }
                        } else if kind == crate::assets::Kind::LiveCloud {
                            let bus = usize::from(library.input_bus[index] != 0);
                            self.generators[index].tick_live::<SIDE>(
                                index,
                                k,
                                &input_slice.rings[bus],
                                osc.highest,
                                self.rate / rate.scale(),
                                settings.design.eco,
                            )
                        } else {
                            self.generators[index].tick::<BOTH>(
                                index,
                                library,
                                k,
                                osc.highest,
                                self.rate / rate.scale(),
                                self.files,
                            )
                        };
                        let drive = DRIVES[index];
                        for v in &mut raw {
                            *v = shape(*v, k[drive], k[drive + 1], k[curve_y(drive)]);
                        }
                        sample =
                            std::array::from_fn(|ch| raw[ch] * osc.lanes[0].gain[ch] * input.ring);
                        Tap {
                            sample: ((raw[0] + raw[1]) * 0.5).clamp(-1., 1.),
                            ..Tap::default()
                        }
                    } else if STUDIO && library.engines[index] == crate::assets::Kind::Noise {
                        let u = stack(index);
                        let noise_rate = self.rate / rate.scale();
                        osc.noise.prepare(
                            library.noise_color[index],
                            noise_rate,
                            self.seed.wrapping_add((index as u32 + 1) * 7919),
                        );
                        let mut raw = osc.noise.tick(
                            k[POSITIONS[index]],
                            k[u + 3],
                            k[u + 4],
                            input.fm,
                        );
                        let drive = DRIVES[index];
                        for v in &mut raw {
                            *v = shape(*v, k[drive], k[drive + 1], k[curve_y(drive)]);
                        }
                        let gain = k[POSITIONS[index] + 4];
                        let (r_pan, l_pan) = (k[POSITIONS[index] + 3] * FRAC_PI_2).sin_cos();
                        sample = [
                            raw[0] * l_pan * gain * input.ring,
                            raw[1] * r_pan * gain * input.ring,
                        ];
                        Tap {
                            sample: ((raw[0] + raw[1]) * 0.5).clamp(-1., 1.),
                            ..Tap::default()
                        }
                    } else {
                        osc.render::<SIDE, STUDIO>(
                            index,
                            k,
                            (tables, library, self.cue, &self.weights),
                            &mut sample,
                            input,
                            self.coupling.sustainer_drive * 0.65,
                        )
                    };
                    input.master.wrapped = false;
                    if !quad {
                        pair = sample;
                        tap = t;
                    } else {
                        for ch in 0..2 {
                            pair[ch] += 0.5 * sample[ch];
                        }
                        tap.sample += 0.5 * t.sample;
                        if t.wrapped {
                            tap.wrapped = true;
                            tap.overshoot = (t.overshoot + (1 - sub) as f32) * 0.5;
                        }
                    }
                }
                if rate == OscRate::Single {
                    osc.held_sample = Some(pair);
                    if tap.wrapped {
                        tap.overshoot *= 2.;
                        if tap.overshoot >= 1. {
                            tap.overshoot -= 1.;
                        } else {
                            osc.pending_wrap = Some(tap.overshoot);
                            tap.wrapped = false;
                        }
                    }
                }
            }
            self.taps[index] = tap;
            // Warm the whole oscillator before its envelope and filter sends.
            // The modulation tap stays independent of the audible level.
            if STUDIO {
                if k[LOWER[index][0]] > 0. || k[UPPER[index][0]] > 0. {
                    for voice in &mut osc.companions {
                        voice.add(&mut pair);
                    }
                }
            }
            let pair = pair.map(|v| v * balance[index]);
            if sub == 0 {
                let mono = match SIDE {
                    0 => pair[0],
                    1 => pair[1],
                    _ => pair[0] + pair[1],
                };
                trace[index] += 0.5 * mono * gain;
            }
            if file || self.rack.split {
                filters::send(&mut buses, pair, k, index);
            } else {
                for ch in 0..2 {
                    buses[0][ch] += pair[ch];
                }
            }
        }
        if STUDIO && !bypass.noise && self.feed_mod.source.is_some() {
            use crate::input::AuxSendSource::*;
            let aux_pair = match input_slice.design.aux_send {
                White | Pink | Brown => [self.feed_noise.tick(&mut self.seed); 2],
                Main => ext_main,
                Aux => ext_aux,
                Both => std::array::from_fn(|ch| 0.5 * (ext_main[ch] + ext_aux[ch])),
            };
            let mut input = ModInput {
                ring: 1.,
                ..Default::default()
            };
            let depth = if self.noise_network && !bypass.osc_mod {
                input.matrix(k, 3, &previous, off)
            } else {
                0.
            };
            let pair = self.feed_mod.tick(aux_pair, input, depth);
            self.taps[3].sample = ((pair[0] + pair[1]) * 0.5).clamp(-1., 1.);
            if k[AUX] > 0. {
                filters::send(
                    &mut buses,
                    pair.map(|v| v * input.ring * k[AUX] * balance[3]),
                    k,
                    3,
                );
            }
        } else {
            self.taps[3] = Tap::default();
        }
        buses
    }

    #[allow(clippy::too_many_arguments)]
    fn render<const SIDE: usize, const STUDIO: bool>(
        &mut self,
        tables: &Tables,
        library: &crate::assets::Library,
        settings: &Settings,
        cache: &crate::modulation::ModCache,
        mem: &mut [filters::Memory; 2],
        input_slice: &crate::input::InputSlice<'_>,
        frame: usize,
        sub: usize,
        trace: &mut [f32; 3],
    ) -> [f32; 2] {
        use crate::performance::AmpMode;
        self.amp_gate = (self.amp_gate + self.gate_step()).clamp(0., 1.);
        let alive = advance_envelopes(&mut self.envelopes, &self.speed, &self.values, self.rate.recip())
            || (self.amp_gate > 0.
                && settings.design.amp_routing.targets != crate::modulation::AmpTarget::ALL);
        let touch_alive =
            self.held || self.gesture.touch_amp > 1e-4 || self.gesture.tail_silent < 0.25;
        let (velocity, touch) = match settings.amp_mode {
            AmpMode::Envelope if alive => (self.velocity, 0.),
            AmpMode::Touch if touch_alive => (0., self.gesture.touch_amp),
            AmpMode::Blend if alive || touch_alive => (self.velocity, self.gesture.touch_amp),
            _ => {
                self.active = false;
                return [0.; 2];
            }
        };
        self.excite_gain += 0.004 * (self.excite_target - self.excite_gain);
        let (gain, balance) = source_gains(
            self.envelopes,
            settings.design.amp_routing,
            self.amp_gate,
            velocity * self.excite_gain,
            touch,
        );
        let ext_main = input_slice.main_2x[frame][sub];
        let ext_aux = input_slice.aux_2x[frame][sub];
        let ext_ch = if SIDE == 1 { 1 } else { 0 };
        self.fast.apply(
            &mut self.values,
            settings,
            cache,
            SIDE == 1,
            ext_main[ext_ch],
            ext_aux[ext_ch],
        );
        let mut buses = self.source_sample::<SIDE, STUDIO>(
            tables,
            library,
            settings,
            input_slice,
            frame,
            sub,
            trace,
            gain,
            balance,
        );
        let released = !self.gated();
        let pending_strike = self.pending_strike;
        self.pending_strike = 0.;
        let k = &self.values;
        if STUDIO && self.fast.filter {
            self.rack.prepare_fast(k);
        }
        // A stereo LFO runs separate voice copies. Only process the channel
        // used by this copy, including its own filter integrators and shapers.
        let mut mix = [0.; 2];
        let mut process = |ch: usize| {
            if pending_strike > 0. {
                mem[ch].body.strike(pending_strike);
            }
            let ext_exciter = match input_slice.design.body_excite {
                crate::input::BodyExciteSource::Internal => 0.,
                crate::input::BodyExciteSource::Main => ext_main[ch],
                crate::input::BodyExciteSource::Aux => ext_aux[ch],
            };
            let body_place = settings.design.body_place;
            let body_topology = settings.design.body_topology;
            let symp_couple = self.coupling.sympathy_couple * self.coupling.sympathy_consonance;
            let pressure = (self.sources[PRESSURE] + symp_couple * 0.35).clamp(0., 1.);
            let pre_body_in = (buses[0][ch] + buses[1][ch] + buses[2][ch]) * 0.5;
            let body_on = STUDIO && !settings.design.bypass.resonance && k[BODY] > 0.;
            if body_on
                && self.coupling.active_mask
                    & (crate::effects::SYMPATHY_BIT | crate::effects::SUSTAINER_BIT)
                    != 0
            {
                let symp_exc = self.coupling.sympathy_excite[ch]
                    * self.coupling.sympathy_couple
                    * (0.35 + 0.65 * self.coupling.sympathy_consonance);
                let decay_boost =
                    0.08 * self.coupling.sympathy_wet * self.coupling.sympathy_consonance;
                mem[ch]
                    .body
                    .set_voice_coupling(symp_exc, self.coupling.sustainer_bow, decay_boost);
            }
            let body_source = library
                .has_body()
                .then_some((library, self.cue, &self.weights));
            if body_on && body_place == crate::studio::BodyPlace::PreFilters {
                let shaped = mem[ch].body.tick_expressive_with_body(
                    k,
                    pre_body_in,
                    ext_exciter,
                    self.hz,
                    self.rate,
                    self.gesture.dz,
                    settings.amp_mode != crate::performance::AmpMode::Envelope,
                    settings.design.eco,
                    released,
                    body_topology,
                    pressure,
                    body_source,
                );
                let delta = shaped - pre_body_in;
                buses[0][ch] += delta;
            }
            let mut post = self.rack.process_sample(k, buses, ch, &mut mem[ch]);
            if body_on {
                post = match body_place {
                    crate::studio::BodyPlace::PostFilters => mem[ch].body.tick_expressive_with_body(
                        k,
                        post,
                        ext_exciter,
                        self.hz,
                        self.rate,
                        self.gesture.dz,
                        settings.amp_mode != crate::performance::AmpMode::Envelope,
                        settings.design.eco,
                        released,
                        body_topology,
                        pressure,
                        body_source,
                    ),
                    crate::studio::BodyPlace::Parallel => {
                        let wet = mem[ch].body.tick_expressive_with_body(
                            k,
                            pre_body_in,
                            ext_exciter,
                            self.hz,
                            self.rate,
                            self.gesture.dz,
                            settings.amp_mode != crate::performance::AmpMode::Envelope,
                            settings.design.eco,
                            released,
                            body_topology,
                            pressure,
                            body_source,
                        );
                        post + k[BODY] * (wet - post)
                    }
                    _ => post,
                };
            }
            let scaled = post * gain;
            self.gesture.follow(scaled);
            mix[ch] = self.output * scaled;
        };
        if SIDE != BOTH {
            process(SIDE);
        } else {
            process(0);
            process(1);
        }
        self.fast.restore(&mut self.values);
        mix
    }
}

/// Both contours keep running, even at a blend endpoint. Each row has its
/// own gate so a legato hold or retrigger also affects its linked contour.
#[derive(Default, Clone, Copy)]
pub struct Envelope {
    pub level: f32,
    own: Contour,
    linked: Contour,
    mix: Option<f32>,
}

impl Envelope {
    pub fn release(&mut self) {
        self.own.release();
        self.linked.release();
    }

    pub fn retrigger_soft(&mut self, strength: f32) {
        self.own.retrigger_soft(strength);
        self.linked.retrigger_soft(strength);
    }

    pub fn advance(
        &mut self,
        row: usize,
        speed: &[[f32; 3]; CONTOURS.len()],
        k: &[f32; N],
        dt: f32,
    ) -> bool {
        let own = self.own.advance(speed[row], k[ADSR[row] + 2]);
        let linked = self.linked.advance(speed[ADSR.len()], k[LINK_ADSR + 2]);
        // Start a new note at the requested blend. Smooth subsequent control
        // ticks at audio rate, including when the two sustains are far apart.
        let target = k[AMP_LINK];
        let mix = self.mix.get_or_insert(target);
        let delta = target - *mix;
        *mix = if delta.abs() < 1e-5 {
            target
        } else {
            *mix + delta * (dt * 500.).min(1.)
        };
        self.level = self.own.level * (1. - *mix) + self.linked.level * *mix;
        (own && *mix < 1.) || (linked && *mix > 0.)
    }
}

#[derive(Default, Clone, Copy)]
struct Contour {
    level: f32,
    stage: Stage,
    release_start: f32,
}

pub(crate) fn contour_speeds(k: &[f32; N], dt: f32) -> [[f32; 3]; CONTOURS.len()] {
    CONTOURS.map(|a| [a, a + 1, a + 3].map(|i| dt / seconds(k[i])))
}

fn advance_envelopes(
    env: &mut [Envelope; 4],
    speed: &[[f32; 3]; CONTOURS.len()],
    k: &[f32; N],
    dt: f32,
) -> bool {
    let mut alive = false;
    for (j, e) in env.iter_mut().enumerate() {
        alive |= e.advance(j, speed, k, dt);
    }
    alive
}

// Factor out the common gain so linked envelopes preserve the drive into
// nonlinear filters and Body. Only relative differences affect source sends.
fn source_gains(
    env: [Envelope; 4],
    routing: AmpRouting,
    gate: f32,
    velocity: f32,
    touch: f32,
) -> (f32, [f32; 4]) {
    let levels = routing
        .levels(env.map(|e| e.level), gate)
        .map(|level| (level * velocity).max(touch));
    let peak = levels.into_iter().fold(0., f32::max);
    (
        peak,
        if peak > 0. {
            levels.map(|x| x / peak)
        } else {
            [0.; 4]
        },
    )
}

impl Contour {
    fn release(&mut self) {
        if !matches!(self.stage, Stage::Release) {
            self.stage = Stage::Release;
            self.release_start = self.level;
        }
    }

    fn retrigger_soft(&mut self, _strength: f32) {
        // Keep current level continuous so re-excitation swells cleanly without a 1-sample step click.
        self.stage = Stage::Attack;
    }

    fn advance(&mut self, speed: [f32; 3], sustain: f32) -> bool {
        match self.stage {
            Stage::Attack => {
                self.level += speed[0];
                if self.level >= 1. {
                    self.level = 1.;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => self.level += (sustain - self.level) * (5. * speed[1]).min(1.),
            Stage::Release => {
                self.level -= self.release_start * speed[2];
                if self.level <= 0.00001 {
                    self.level = 0.;
                    return false;
                }
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn envelope_link_keeps_both_attacks_running_and_smooths_steps() {
        let mut k = Patch::default().knobs;
        k[ATTACK] = 0.;
        k[LINK_ADSR] = 0.7;
        k[SUSTAIN] = 1.;
        let dt = 1. / 48000.;
        let speeds = contour_speeds(&k, dt);
        let mut env = Envelope::default();
        for _ in 0..2400 {
            env.advance(0, &speeds, &k, dt);
        }
        assert_eq!(env.level, 1.);
        assert!(env.linked.level > 0. && env.linked.level < 0.5);
        for target in [1., 0., 0.5] {
            k[AMP_LINK] = target;
            for _ in 0..1536 {
                let previous = env.level;
                env.advance(0, &speeds, &k, dt);
                assert!((env.level - previous).abs() < 0.012);
            }
            let expected = env.own.level * (1. - target) + env.linked.level * target;
            assert!((env.level - expected).abs() < 1e-5);
        }
    }

    #[test]
    fn envelope_speeds_follow_smoothed_times_card_offsets_and_rate() {
        let mut voice = Voice::start(60, 0.8, 0, None, 1);
        let mut settings = Settings::default();
        let mut k = Patch::default().knobs;
        k[crate::unison::SpreadRow::AmpTiming.key()] = 0.6;
        for (rate, offset, attack) in [
            (96000., 0., 0.),
            (96000., 0.5, 0.),
            (96000., 0.5, 0.9),
            (88200., 0.5, 0.9),
            (192000., -0.3, 0.2),
        ] {
            settings.design.offsets.set_row(
                crate::unison::SpreadRow::AmpTiming,
                voice.card,
                offset,
            );
            k[ENV2] = attack;
            voice.prepare(k, Channel::default(), rate, 16, &settings);
            let mut effective = voice.values;
            crate::unison::Variation::default().apply(
                &mut effective,
                &settings.design.offsets,
                voice.card,
                voice.age,
                16. / rate,
            );
            for (i, a) in CONTOURS.into_iter().enumerate() {
                let expected = [a, a + 1, a + 3].map(|j| (seconds(effective[j]) * rate).recip());
                assert_eq!(voice.speed[i], expected);
            }
        }
    }

    #[test]
    fn noise_history_resets_when_switching_external_inputs() {
        use crate::input::AuxSendSource;
        let mut voice = Voice::start(60, 1., 0, None, 0);
        let mut settings = Settings::default();
        let mut k = Patch::default().knobs;
        k[AUX] = 0.6;
        settings.design.input.aux_send = AuxSendSource::Main;
        voice.prepare(k, Channel::default(), 96000., 16, &settings);
        let modulation = ModInput {
            fm: -0.2,
            phase: 0.4,
            ..Default::default()
        };
        for _ in 0..128 {
            voice.feed_mod.tick([0.5, -0.5], modulation, 1.);
        }
        assert_eq!(
            voice.feed_mod.tick([0.5, -0.5], modulation, 1.),
            [0.5, -0.5]
        );
        voice.taps[3].sample = 0.5;
        settings.design.input.aux_send = AuxSendSource::Aux;
        voice.prepare(k, Channel::default(), 96000., 16, &settings);
        assert_eq!(voice.taps[3].sample, 0.);
        for _ in 0..64 {
            assert_eq!(voice.feed_mod.tick([0.; 2], modulation, 1.), [0.; 2]);
        }
    }

    #[test]
    fn basic_wave_corners_and_mix_share_phase_and_pwm() {
        use crate::assets::{Kind, Library, Source};
        let mut library = Library::default();
        let mut k = Patch::default().knobs;
        for j in 0..3 {
            for width in [0., 0.5, 1.] {
                k[POSITIONS[j]] = width;
                for i in 0..127 {
                    let p = i as f32 / 127.;
                    let values = [
                        (p * std::f32::consts::TAU).sin(),
                        1. - 4. * (p - 0.5).abs(),
                        2. * p - 1.,
                        if p < 0.1 + 0.8 * width { 1. } else { -1. },
                    ];
                    for (index, source) in
                        [Source::Sine, Source::Triangle, Source::Saw, Source::Pulse]
                            .into_iter()
                            .enumerate()
                    {
                        library.set_source(&mut k, j, source);
                        assert_eq!(library.engines[j], Kind::Basic);
                        assert_eq!(
                            engine_sample(Kind::Basic, p, j, &k, || unreachable!()),
                            values[index]
                        );
                    }
                    for [x, y] in [[0.5, 0.5], [0.67, 1.], [0.24, 0.81]] {
                        k[WAVE_X[j]] = x;
                        k[WAVE_Y[j]] = y;
                        let expected: f32 = core_weights(x, y)
                            .into_iter()
                            .zip(values)
                            .map(|(a, b)| a * b)
                            .sum();
                        let actual = engine_sample(Kind::Basic, p, j, &k, || unreachable!());
                        assert!((expected - actual).abs() < 1e-6);
                    }
                }
            }
        }
    }

    #[test]
    fn oscillator_symmetry_changes_waveform_without_changing_pitch() {
        use crate::assets::{Kind, Library};
        let mut settings = Settings::default();
        let mut library = Library::default();
        let mut k = Patch::default().knobs;
        let tables = crate::waves::tables();
        let weights = &[0.; SLOTS.len()];
        for j in 0..3 {
            assert_eq!(k[OSC_SYMMETRY[j]], 0.5);
            k[POSITIONS[j] + 4] = 1.;
            k[stack(j)] = 0.;
            for kind in [Kind::Basic, Kind::Table, Kind::Dsf, Kind::Noise] {
                settings.engines[j] = kind;
                library.engines[j] = kind;
                let mut osc = Oscillator::default();
                let mut reference = [0.; BLOCK];
                for n in [0.5, 0., 1.] {
                    k[OSC_SYMMETRY[j]] = n;
                    osc.prepare(j, 0., &k, 96000., &settings, Default::default());
                    let neutral = n == 0.5 || kind == Kind::Noise;
                    assert_eq!(osc.symmetry.phase(0.), 0.);
                    assert_eq!(osc.symmetry.phase(1.), 1.);
                    assert_eq!(osc.symmetry.phase(0.25) == 0.25, neutral);
                    osc.lanes[0].phase = 0.2;
                    let mut fast = osc;
                    let mut accumulated = [[0.; BLOCK]; 2];
                    if kind == Kind::Table {
                        fast.accumulate::<0, BLOCK>(j, &k, tables, &library, &mut accumulated, 0.);
                    }
                    let rendered: [f32; BLOCK] = std::array::from_fn(|_| {
                        let mut mix = [0.; 2];
                        osc.render::<0, false>(
                            j,
                            &k,
                            (tables, &library, LIVE, weights),
                            &mut mix,
                            ModInput::default(),
                            0.,
                        );
                        mix[0]
                    });
                    if kind == Kind::Table {
                        assert_eq!(rendered, accumulated[0]);
                    }
                    if n == 0.5 {
                        reference = rendered;
                    }
                    assert_eq!(rendered == reference, neutral);
                    let lane = osc.lanes[0];
                    assert!((lane.phase - (0.2 + BLOCK as f32 * lane.step).fract()).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn oscillator_tracking_is_independent_of_tuning_and_filter_tracking() {
        let mut settings = Settings::default();
        settings.engines = [crate::assets::Kind::Basic; 3];
        let mut k = Patch::default().knobs;
        let mut osc = Oscillator::default();
        for j in 0..3 {
            assert_eq!(k[OSC_TRACK[j]], 1.);
            k[POSITIONS[j] + 1] = 0.25;
            for tracking in [0., 0.5, 1.] {
                k[OSC_TRACK[j]] = tracking;
                for note in [-12., 0., 12.] {
                    osc.prepare(j, note, &k, 96000., &settings, Default::default());
                    let expected = 220. * (tracking * note / 12.).exp2();
                    assert!((osc.lanes[0].step * 96000. - expected).abs() < 0.001);
                }
            }
        }
    }

    #[test]
    fn oscillator_tracking_at_zero_keeps_audio_sources_at_native_speed() {
        use crate::assets::Kind;
        let mut settings = Settings::default();
        let mut k = Patch::default().knobs;
        let mut osc = Oscillator::default();
        for kind in [Kind::Sample, Kind::Resynthesis, Kind::LiveCloud] {
            settings.engines[0] = kind;
            for semis in [-21., -9., 3.] {
                for tracking in [0., 1.] {
                    k[OSC_TRACK[0]] = tracking;
                    osc.prepare(0, semis, &k, 96000., &settings, Default::default());
                    let ratio = ((semis + 9.) * tracking / 12.).exp2();
                    assert!((osc.highest / 261.6256 - ratio).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn oscillator_rates_advance_at_the_same_pitch() {
        let settings = Settings::default();
        let mut library = crate::assets::Library::default();
        assert_eq!(library.rates, [OscRate::Double; 3]);
        library.rates = OscRate::ALL;
        let mut voice = Voice::start(69, 1., 0, None, 1);
        voice.prepare(
            Patch::default().knobs,
            Channel::default(),
            96000.,
            16,
            &settings,
        );
        let mut mem = Default::default();
        let input_bus = crate::input::InputBus::new(48000.);
        let slice = input_bus.slice();
        let cache = crate::modulation::ModCache::default();
        for tick in 1..=32 {
            let out = voice.tick::<BOTH>(
                crate::waves::tables(),
                &library,
                &settings,
                &cache,
                &mut mem,
                &slice,
                0,
                0,
                &mut [0.; 3],
            );
            assert!(out.iter().all(|x| x.is_finite()));
            for (j, osc) in voice.oscillators.iter().enumerate() {
                let lane = osc.lanes[0];
                let steps = if j == 0 { tick + tick % 2 } else { tick };
                assert!((lane.phase - (steps as f32 * lane.step).fract()).abs() < 1e-5);
            }
        }
    }
    #[test]
    fn unison_drift_blends_card_and_lane_before_tuning_and_panning() {
        use crate::unison::SpreadRow;
        let mut settings = Settings::default();
        let mut p = Patch::default().knobs;
        p[stack(1)] = voice_value(2);
        p[stack(1) + 1] = 0.;
        p[stack(1) + 2] = 0.;
        p[6] = 0.5;
        p[7] = 0.5;
        p[8] = 0.5;
        p[9] = 1.;
        let offsets = &mut settings.design.offsets;
        for row in 0..3 {
            let note_row = SpreadRow::Osc { osc: 1, row, stack: false };
            let stack_row = SpreadRow::Osc { osc: 1, row, stack: true };
            p[note_row.key()] = 1.;
            offsets.set_row(note_row, 2, -1.);
            offsets.set_row(stack_row, 0, 0.);
            offsets.set_row(stack_row, 1, if row == 2 { -1. } else { 1. });
        }
        let mut v = Voice::start(69, 1., 0, None, 1);
        v.card = 2;
        v.prepare(p, Channel::default(), 96000., 16, &settings);
        let b = v.oscillators[1];
        assert_eq!(b.count, 2);
        for (lane, shift, gain) in [(0, -0.5, 0.7), (1, 0.0, 0.4)] {
            let l = b.lanes[lane];
            let expected = 440. * (0.32f32 * shift / 12.).exp2();
            assert!((96000. * l.step - expected).abs() < 0.001);
            assert!((l.gain[1].atan2(l.gain[0]) / FRAC_PI_2 - (0.5 + 0.5 * shift)).abs() < 1e-5);
            assert!((l.gain[0].hypot(l.gain[1]) * 2f32.sqrt() - gain).abs() < 1e-5);
        }
        let mut reference = Voice::start(69, 1., 0, None, 1);
        reference.prepare(
            Patch::default().knobs,
            Channel::default(),
            96000.,
            16,
            &Settings::default(),
        );
        assert_eq!(
            v.oscillators[0].lanes[0].step,
            reference.oscillators[0].lanes[0].step
        );
        p[VARIATION[1][0]] = 1.;
        p[VARIATION[1][2]] = 0.;
        let mut moving = Voice::start(69, 1., 0, None, 1);
        moving.prepare(p, Channel::default(), 96000., 16, &settings);
        let first = moving.oscillators[1].lanes;
        assert_ne!(first[0].step, first[1].step);
        moving.prepare(p, Channel::default(), 96000., 16, &settings);
        assert_ne!(first[0].step, moving.oscillators[1].lanes[0].step);
    }
}
