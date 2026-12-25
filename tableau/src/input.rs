//! Dual stereo audio input front-end: conditioning, 2s stereo ring buffers,
//! lazy 2x half-band upsampling, sample-counted analyzers (envelope, transient,
//! brightness, width, YIN pitch), and zero-allocation live capture export.
use crate::{
    engine::{CONTROL, OVERSAMPLE},
    patch::*,
};
use serde::{Deserialize, Serialize};
use std::f32::consts::TAU;

pub const RING_SECONDS: f32 = 2.0;
const YIN_WIN: usize = 512;
const YIN_HALF: usize = YIN_WIN / 2;
const YIN_HOP: usize = 128;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ChannelMode {
    #[default]
    Stereo,
    Mono,
    Left,
    Right,
    Swap,
}
impl ChannelMode {
    pub const ALL: [Self; 5] = [
        Self::Stereo,
        Self::Mono,
        Self::Left,
        Self::Right,
        Self::Swap,
    ];
    pub const LABELS: [&'static str; 5] = ["Stereo", "Mono", "Left", "Right", "Swap"];
    pub fn label(self) -> &'static str {
        Self::LABELS[self as usize]
    }
    #[inline]
    pub fn apply(self, [l, r]: [f32; 2]) -> [f32; 2] {
        match self {
            Self::Stereo => [l, r],
            Self::Mono => {
                let m = 0.5 * (l + r);
                [m, m]
            }
            Self::Left => [l, l],
            Self::Right => [r, r],
            Self::Swap => [r, l],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum FeatureMode {
    #[default]
    Envelope,
    Transient,
    Brightness,
    Pitch,
    Width,
}
impl FeatureMode {
    pub const ALL: [Self; 5] = [
        Self::Envelope,
        Self::Transient,
        Self::Brightness,
        Self::Pitch,
        Self::Width,
    ];
    pub const LABELS: [&'static str; 5] = ["Envelope", "Transient", "Brightness", "Pitch", "Width"];
    pub fn label(self) -> &'static str {
        Self::LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ThruMode {
    #[default]
    Midi,
    RackThru,
    VoiceThru,
    AudioGate,
}
impl ThruMode {
    pub const ALL: [Self; 4] = [Self::Midi, Self::RackThru, Self::VoiceThru, Self::AudioGate];
    pub const LABELS: [&'static str; 4] = ["MIDI", "Rack thru", "Voice thru", "Audio gate"];
    pub fn label(self) -> &'static str {
        Self::LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum AuxSendSource {
    #[default]
    Noise,
    Main,
    Aux,
    Both,
}
impl AuxSendSource {
    pub const ALL: [Self; 4] = [Self::Noise, Self::Main, Self::Aux, Self::Both];
    pub const LABELS: [&'static str; 4] = ["Noise", "Main in", "Aux in", "Main + Aux"];
    pub fn label(self) -> &'static str {
        Self::LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum BodyExciteSource {
    #[default]
    Internal,
    Main,
    Aux,
}
impl BodyExciteSource {
    pub const ALL: [Self; 3] = [Self::Internal, Self::Main, Self::Aux];
    pub const LABELS: [&'static str; 3] = ["Internal", "Main in", "Aux in"];
    pub fn label(self) -> &'static str {
        Self::LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum ScSource {
    #[default]
    Aux,
    Main,
    SelfBus,
    Both,
}
impl ScSource {
    pub const ALL: [Self; 4] = [Self::Aux, Self::Main, Self::SelfBus, Self::Both];
    pub const LABELS: [&'static str; 4] = ["Aux in", "Main in", "Self", "Main + Aux"];
    pub fn label(self) -> &'static str {
        Self::LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum VocoderRouting {
    #[default]
    SynthByAux,
    SynthByMain,
    MainBySynth,
    MainByAux,
}
impl VocoderRouting {
    pub const ALL: [Self; 4] = [
        Self::SynthByAux,
        Self::SynthByMain,
        Self::MainBySynth,
        Self::MainByAux,
    ];
    pub const LABELS: [&'static str; 4] = [
        "Synth × Aux",
        "Synth × Main",
        "Main × Synth",
        "Main × Aux",
    ];
    pub fn label(self) -> &'static str {
        Self::LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum SpectralMode {
    #[default]
    Carve,
    Imprint,
    Cross,
}
impl SpectralMode {
    pub const ALL: [Self; 3] = [Self::Carve, Self::Imprint, Self::Cross];
    pub const LABELS: [&'static str; 3] = ["Carve", "Imprint", "Cross"];
    pub fn label(self) -> &'static str {
        Self::LABELS[self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BusConfig {
    pub channel: ChannelMode,
    pub feature: FeatureMode,
    pub stereo_env: bool,
    pub hpf_hz: f32,
    pub attack_ms: f32,
    pub release_ms: f32,
}
impl Default for BusConfig {
    fn default() -> Self {
        Self {
            channel: ChannelMode::Stereo,
            feature: FeatureMode::Envelope,
            stereo_env: false,
            hpf_hz: 20.,
            attack_ms: 8.,
            release_ms: 90.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputDesign {
    pub buses: [BusConfig; 2],
    pub thru: ThruMode,
    pub gate_source: u8,
    pub gate_pitch: bool,
    pub aux_send: AuxSendSource,
    pub body_excite: BodyExciteSource,
    pub sc_source: ScSource,
    pub sc_listen: bool,
    pub vocoder_routing: VocoderRouting,
    pub vocoder_stereo: bool,
    pub spectral_mode: SpectralMode,
    pub spectral_source: u8,
}
impl Default for InputDesign {
    fn default() -> Self {
        Self {
            buses: [BusConfig::default(); 2],
            thru: ThruMode::Midi,
            gate_source: 0,
            gate_pitch: false,
            aux_send: AuxSendSource::Noise,
            body_excite: BodyExciteSource::Internal,
            sc_source: ScSource::Aux,
            sc_listen: false,
            vocoder_routing: VocoderRouting::SynthByAux,
            vocoder_stereo: false,
            spectral_mode: SpectralMode::Carve,
            spectral_source: 0,
        }
    }
}

#[inline]
pub fn gain_from_knob(n: f32) -> f32 {
    if n <= 0.001 {
        0.
    } else {
        let db = (n - 0.5) * 48.;
        (db / 6.0206).exp2()
    }
}

#[inline]
pub fn gate_thresh_lin(n: f32) -> f32 {
    let db = 60. * (n - 1.);
    (db / 6.0206).exp2()
}

/// Bitflags indicating which input paths are actively consumed this control tick.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct InputUsage(pub u8);
impl InputUsage {
    pub const MAIN_RING: u8 = 1 << 0;
    pub const AUX_RING: u8 = 1 << 1;
    pub const MAIN_UP: u8 = 1 << 2;
    pub const AUX_UP: u8 = 1 << 3;
    pub const MAIN_ANL: u8 = 1 << 4;
    pub const AUX_ANL: u8 = 1 << 5;
    #[inline]
    pub fn has(self, flag: u8) -> bool {
        self.0 & flag != 0
    }
    #[inline]
    pub fn set(&mut self, flag: u8) {
        self.0 |= flag;
    }
}

/// Pre-allocated stereo circular buffer for live granular playback and capture.
pub struct RingBuffer {
    data: Vec<[f32; 2]>,
    head: usize,
    valid: usize,
    pub frozen: bool,
}
impl RingBuffer {
    pub fn new(rate: f32) -> Self {
        let cap = ((rate * RING_SECONDS).round() as usize).clamp(8192, 384_000);
        Self {
            data: vec![[0.; 2]; cap],
            head: 0,
            valid: 0,
            frozen: false,
        }
    }
    pub fn len(&self) -> usize {
        self.data.len()
    }
    pub fn reset(&mut self) {
        self.data.fill([0.; 2]);
        self.head = 0;
        self.valid = 0;
        self.frozen = false;
    }
    #[inline]
    pub fn push(&mut self, pair: [f32; 2]) {
        if self.frozen || self.data.is_empty() {
            return;
        }
        self.data[self.head] = pair;
        self.head += 1;
        if self.head == self.data.len() {
            self.head = 0;
        }
        if self.valid < self.data.len() {
            self.valid += 1;
        }
    }
    /// Wrap-safe linear read `delay_samples` behind the write head.
    #[inline]
    pub fn read_back(&self, delay_samples: f32) -> [f32; 2] {
        let cap = self.data.len();
        if self.valid < 2 || cap < 2 {
            return [0.; 2];
        }
        let max_d = (self.valid - 1) as f32;
        let d = delay_samples.clamp(1., max_d);
        let n = d as usize;
        let frac = d - n as f32;
        let i0 = (self.head + cap - n) % cap;
        let i1 = if i0 == 0 { cap - 1 } else { i0 - 1 };
        let a = self.data[i0];
        let b = self.data[i1];
        [a[0] + (b[0] - a[0]) * frac, a[1] + (b[1] - a[1]) * frac]
    }
    /// Zero-allocation copy of the most recent frames into a pre-allocated slice.
    pub fn copy_recent_i16(&self, dst: &mut [[i16; 2]]) -> usize {
        let cap = self.data.len();
        let count = self.valid.min(dst.len()).min(cap);
        if count == 0 {
            return 0;
        }
        let start = (self.head + cap - count) % cap;
        for (i, slot) in dst[..count].iter_mut().enumerate() {
            let idx = (start + i) % cap;
            let [l, r] = self.data[idx];
            *slot = [
                (l.clamp(-1., 1.) * 32767.).round() as i16,
                (r.clamp(-1., 1.) * 32767.).round() as i16,
            ];
        }
        count
    }
}

/// Lightweight 4-tap Catmull-Rom 2x stereo upsampler (zero heap allocations).
#[derive(Clone, Copy, Default)]
pub struct HalfBandUp {
    prev: [[f32; 2]; 4],
}
impl HalfBandUp {
    pub fn reset(&mut self) {
        self.prev = [[0.; 2]; 4];
    }
    #[inline]
    pub fn tick(&mut self, x: [f32; 2]) -> [[f32; 2]; OVERSAMPLE] {
        self.prev[0] = self.prev[1];
        self.prev[1] = self.prev[2];
        self.prev[2] = self.prev[3];
        self.prev[3] = x;
        // Exact center sample p1, interpolated midpoint between p1 and p2
        let p0 = self.prev[0];
        let p1 = self.prev[1];
        let p2 = self.prev[2];
        let p3 = self.prev[3];
        let mid = [
            0.5 * (p1[0] + p2[0]) + 0.0625 * (p1[0] - p0[0] + p2[0] - p3[0]),
            0.5 * (p1[1] + p2[1]) + 0.0625 * (p1[1] - p0[1] + p2[1] - p3[1]),
        ];
        [p1, mid]
    }
}

/// Sample-counted analyzer per stereo input bus.
pub struct BusAnalyzer {
    rate: f32,
    hpf_z: [f32; 2],
    env: [f32; 2],
    fast_env: f32,
    slow_env: f32,
    transient: f32,
    lp_state: f32,
    lp_env: f32,
    hp_env: f32,
    brightness: f32,
    mid_env: f32,
    side_env: f32,
    width: f32,
    mono_ring: [f32; YIN_WIN],
    yin_diff: [f32; YIN_HALF],
    ring_pos: usize,
    since_hop: usize,
    pub detected_midi: f32,
    pub confidence: f32,
    pitch_norm: f32,
}
impl BusAnalyzer {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            hpf_z: [0.; 2],
            env: [0.; 2],
            fast_env: 0.,
            slow_env: 0.,
            transient: 0.,
            lp_state: 0.,
            lp_env: 0.,
            hp_env: 0.,
            brightness: 0.,
            mid_env: 0.,
            side_env: 0.,
            width: 0.,
            mono_ring: [0.; YIN_WIN],
            yin_diff: [0.; YIN_HALF],
            ring_pos: 0,
            since_hop: 0,
            detected_midi: 60.,
            confidence: 0.,
            pitch_norm: 0.5,
        }
    }
    pub fn reset(&mut self) {
        self.hpf_z = [0.; 2];
        self.env = [0.; 2];
        self.fast_env = 0.;
        self.slow_env = 0.;
        self.transient = 0.;
        self.lp_state = 0.;
        self.lp_env = 0.;
        self.hp_env = 0.;
        self.brightness = 0.;
        self.mid_env = 0.;
        self.side_env = 0.;
        self.width = 0.;
        self.mono_ring.fill(0.);
        self.yin_diff.fill(0.);
        self.ring_pos = 0;
        self.since_hop = 0;
        self.detected_midi = 60.;
        self.confidence = 0.;
        self.pitch_norm = 0.5;
    }
    #[inline]
    pub fn tick(&mut self, x: [f32; 2], cfg: &BusConfig, need_pitch: bool) {
        let sr = self.rate;
        let hpf_a = (-TAU * cfg.hpf_hz.clamp(15., 2000.).min(sr * 0.45) / sr).exp();
        let atk = 1. - (-1000. / (sr * cfg.attack_ms.max(0.5))).exp();
        let rel = 1. - (-1000. / (sr * cfg.release_ms.max(5.))).exp();
        let mut filt = [0.; 2];
        for ch in 0..2 {
            self.hpf_z[ch] += (1. - hpf_a) * (x[ch] - self.hpf_z[ch]);
            filt[ch] = x[ch] - self.hpf_z[ch];
            let abs = filt[ch].abs();
            let c = if abs > self.env[ch] { atk } else { rel };
            self.env[ch] += c * (abs - self.env[ch]);
        }
        let mono = 0.5 * (filt[0] + filt[1]);
        let side = 0.5 * (filt[0] - filt[1]);
        let abs_m = mono.abs();
        let abs_s = side.abs();
        // Transient: fast (2ms atk / 40ms rel) minus slow (35ms atk / 180ms rel)
        let f_atk = 1. - (-1000. / (sr * 2.)).exp();
        let f_rel = 1. - (-1000. / (sr * 40.)).exp();
        let s_atk = 1. - (-1000. / (sr * 35.)).exp();
        let s_rel = 1. - (-1000. / (sr * 180.)).exp();
        self.fast_env += (if abs_m > self.fast_env { f_atk } else { f_rel }) * (abs_m - self.fast_env);
        self.slow_env += (if abs_m > self.slow_env { s_atk } else { s_rel }) * (abs_m - self.slow_env);
        self.transient = ((self.fast_env - self.slow_env) * 4.).clamp(0., 1.);
        // Brightness: 1-pole split at 1.5 kHz
        let split_a = 1. - (-TAU * 1500f32.min(sr * 0.45) / sr).exp();
        self.lp_state += split_a * (mono - self.lp_state);
        let hp = mono - self.lp_state;
        let tilt_c = 1. - (-1000. / (sr * 25.)).exp();
        self.lp_env += tilt_c * (self.lp_state.abs() - self.lp_env);
        self.hp_env += tilt_c * (hp.abs() - self.hp_env);
        self.brightness = (self.hp_env / (self.lp_env + self.hp_env + 1e-5)).clamp(0., 1.);
        // Stereo width
        self.mid_env += tilt_c * (abs_m - self.mid_env);
        self.side_env += tilt_c * (abs_s - self.side_env);
        self.width = (self.side_env / (self.mid_env + self.side_env + 1e-5)).clamp(0., 1.);
        // Sample-counted YIN pitch tracker
        if need_pitch {
            self.mono_ring[self.ring_pos] = mono;
            self.ring_pos = (self.ring_pos + 1) % YIN_WIN;
            self.since_hop += 1;
            if self.since_hop >= YIN_HOP {
                self.since_hop = 0;
                self.estimate_pitch();
            }
        }
    }
    fn estimate_pitch(&mut self) {
        let sr = self.rate;
        let min_lag = (sr / 1100.).max(2.) as usize;
        let max_lag = ((sr / 65.).ceil() as usize).min(YIN_HALF - 1);
        if max_lag <= min_lag + 2 {
            self.confidence = 0.;
            return;
        }
        // Quick energy check to avoid tracking silence
        let mut energy = 0.;
        for &s in &self.mono_ring {
            energy += s * s;
        }
        if energy < 1e-4 {
            self.confidence *= 0.8;
            return;
        }
        let mut running = 0.;
        self.yin_diff[0] = 1.;
        let mut best_lag = 0usize;
        let mut best_cmnd = 1.0f32;
        for tau in 1..=max_lag {
            let mut sum = 0.;
            for i in 0..YIN_HALF {
                let a = self.mono_ring[(self.ring_pos + i) % YIN_WIN];
                let b = self.mono_ring[(self.ring_pos + i + tau) % YIN_WIN];
                let d = a - b;
                sum += d * d;
            }
            running += sum;
            let cmnd = if running > 1e-12 {
                sum * tau as f32 / running
            } else {
                1.
            };
            self.yin_diff[tau] = cmnd;
            if tau >= min_lag && best_lag == 0 && cmnd < 0.15 {
                best_lag = tau;
            }
            if tau >= min_lag && cmnd < best_cmnd {
                best_cmnd = cmnd;
                if best_lag == 0 {
                    // Track global minimum as fallback
                }
            }
        }
        if best_lag == 0 && best_cmnd < 0.3 {
            best_lag = (min_lag..=max_lag)
                .min_by(|&a, &b| self.yin_diff[a].total_cmp(&self.yin_diff[b]))
                .unwrap_or(0);
        } else if best_lag > 0 {
            // Walk down to the local minimum of the first threshold-crossing dip.
            while best_lag + 1 <= max_lag && self.yin_diff[best_lag + 1] < self.yin_diff[best_lag] {
                best_lag += 1;
            }
        }
        if best_lag == 0 {
            self.confidence *= 0.85;
            return;
        }
        // Parabolic refinement around best_lag
        let mut lag = best_lag as f32;
        if best_lag > 1 && best_lag + 1 <= max_lag {
            let s0 = self.yin_diff[best_lag - 1];
            let s1 = self.yin_diff[best_lag];
            let s2 = self.yin_diff[best_lag + 1];
            let denom = s0 - 2. * s1 + s2;
            if denom.abs() > 1e-9 {
                lag += (0.5 * (s0 - s2) / denom).clamp(-0.5, 0.5);
            }
        }
        let hz = sr / lag.max(1.);
        let midi = (69. + 12. * (hz / 440.).log2()).clamp(24., 84.);
        let conf = (1. - self.yin_diff[best_lag]).clamp(0., 1.);
        let alpha = if conf > 0.7 { 0.45 } else { 0.2 };
        self.detected_midi += alpha * (midi - self.detected_midi);
        self.pitch_norm = ((self.detected_midi - 24.) / 60.).clamp(0., 1.);
        self.confidence = conf;
    }
    #[inline]
    pub fn value(&self, cfg: &BusConfig, right: bool) -> f32 {
        match cfg.feature {
            FeatureMode::Envelope => {
                if cfg.stereo_env {
                    self.env[usize::from(right)].clamp(0., 1.)
                } else {
                    self.env[0].max(self.env[1]).clamp(0., 1.)
                }
            }
            FeatureMode::Transient => self.transient,
            FeatureMode::Brightness => self.brightness,
            FeatureMode::Pitch => self.pitch_norm,
            FeatureMode::Width => self.width,
        }
    }
}

/// Immutable per-chunk view passed into left and right voice renders.
pub struct InputSlice<'a> {
    pub main_2x: &'a [[[f32; 2]; OVERSAMPLE]; CONTROL],
    pub aux_2x: &'a [[[f32; 2]; OVERSAMPLE]; CONTROL],
    pub rings: &'a [RingBuffer; 2],
    pub design: &'a InputDesign,
}
impl<'a> InputSlice<'a> {
    #[inline]
    pub fn bus_2x(&self, bus: usize, frame: usize, sub: usize) -> [f32; 2] {
        if bus == 0 {
            self.main_2x[frame][sub]
        } else {
            self.aux_2x[frame][sub]
        }
    }
}

pub struct InputBus {
    fall: f32,
    pub rings: [RingBuffer; 2],
    up: [HalfBandUp; 2],
    pub analyzers: [BusAnalyzer; 2],
    pub main_1x: [[f32; 2]; CONTROL],
    pub aux_1x: [[f32; 2]; CONTROL],
    pub main_2x: [[[f32; 2]; OVERSAMPLE]; CONTROL],
    pub aux_2x: [[[f32; 2]; OVERSAMPLE]; CONTROL],
    pub peaks: [[f32; 2]; 2],
    pub mod_left: [f32; 2],
    pub mod_right: [f32; 2],
    pub has_main: bool,
    pub has_aux: bool,
    pub usage: InputUsage,
    pub gate_open: bool,
    gate_hold: usize,
    hold_samples: usize,
    pub design_cache: InputDesign,
}
impl InputBus {
    pub fn new(rate: f32) -> Self {
        Self {
            fall: (-9. / rate).exp(),
            rings: [RingBuffer::new(rate), RingBuffer::new(rate)],
            up: [HalfBandUp::default(); 2],
            analyzers: [BusAnalyzer::new(rate), BusAnalyzer::new(rate)],
            main_1x: [[0.; 2]; CONTROL],
            aux_1x: [[0.; 2]; CONTROL],
            main_2x: [[[0.; 2]; OVERSAMPLE]; CONTROL],
            aux_2x: [[[0.; 2]; OVERSAMPLE]; CONTROL],
            peaks: [[0.; 2]; 2],
            mod_left: [0.; 2],
            mod_right: [0.; 2],
            has_main: false,
            has_aux: false,
            usage: InputUsage::default(),
            gate_open: false,
            gate_hold: 0,
            hold_samples: (rate * 0.05).round() as usize,
            design_cache: InputDesign::default(),
        }
    }
    pub fn reset(&mut self) {
        for r in &mut self.rings {
            r.reset();
        }
        for u in &mut self.up {
            u.reset();
        }
        for a in &mut self.analyzers {
            a.reset();
        }
        self.main_1x = [[0.; 2]; CONTROL];
        self.aux_1x = [[0.; 2]; CONTROL];
        self.main_2x = [[[0.; 2]; OVERSAMPLE]; CONTROL];
        self.aux_2x = [[[0.; 2]; OVERSAMPLE]; CONTROL];
        self.peaks = [[0.; 2]; 2];
        self.mod_left = [0.; 2];
        self.mod_right = [0.; 2];
        self.gate_open = false;
        self.gate_hold = 0;
    }
    #[inline]
    fn condition(raw: [f32; 2], gain: f32, width: f32, mode: ChannelMode) -> [f32; 2] {
        let [l, r] = mode.apply(raw);
        let mid = 0.5 * (l + r);
        let side = 0.5 * (l - r) * (width * 2.);
        [
            ((mid + side) * gain).clamp(-8., 8.),
            ((mid - side) * gain).clamp(-8., 8.),
        ]
    }
    /// Advance input conditioning, lazy ring buffers, lazy 2x upsamplers, and
    /// sample-counted analyzers ONCE per CONTROL chunk (<= 8 samples).
    pub fn process_chunk(
        &mut self,
        main_raw: &[[f32; 2]],
        aux_raw: &[[f32; 2]],
        k: &[f32; N],
        design: &InputDesign,
    ) {
        self.design_cache = *design;
        let len = main_raw.len().min(CONTROL);
        let m_gain = gain_from_knob(k[IN_MAIN_GAIN]);
        let m_width = k[IN_MAIN_WIDTH];
        let a_gain = gain_from_knob(k[IN_AUX_GAIN]);
        let a_width = k[IN_AUX_WIDTH];
        let u = self.usage;
        let need_pitch_m = design.buses[0].feature == FeatureMode::Pitch
            || (design.thru == ThruMode::AudioGate && design.gate_pitch && design.gate_source == 0);
        let need_pitch_a = design.buses[1].feature == FeatureMode::Pitch
            || (design.thru == ThruMode::AudioGate && design.gate_pitch && design.gate_source == 1);
        for i in 0..len {
            let m = if self.has_main {
                Self::condition(main_raw[i], m_gain, m_width, design.buses[0].channel)
            } else {
                [0.; 2]
            };
            let a = if self.has_aux {
                Self::condition(aux_raw[i], a_gain, a_width, design.buses[1].channel)
            } else {
                [0.; 2]
            };
            self.main_1x[i] = m;
            self.aux_1x[i] = a;
            for ch in 0..2 {
                self.peaks[0][ch] = m[ch].abs().max(self.peaks[0][ch] * self.fall);
                self.peaks[1][ch] = a[ch].abs().max(self.peaks[1][ch] * self.fall);
            }
            if u.has(InputUsage::MAIN_RING) {
                self.rings[0].push(m);
            }
            if u.has(InputUsage::AUX_RING) {
                self.rings[1].push(a);
            }
            if u.has(InputUsage::MAIN_UP) {
                self.main_2x[i] = self.up[0].tick(m);
            }
            if u.has(InputUsage::AUX_UP) {
                self.aux_2x[i] = self.up[1].tick(a);
            }
            if u.has(InputUsage::MAIN_ANL) {
                self.analyzers[0].tick(m, &design.buses[0], need_pitch_m);
            }
            if u.has(InputUsage::AUX_ANL) {
                self.analyzers[1].tick(a, &design.buses[1], need_pitch_a);
            }
        }
        self.mod_left = [
            self.analyzers[0].value(&design.buses[0], false),
            self.analyzers[1].value(&design.buses[1], false),
        ];
        self.mod_right = [
            self.analyzers[0].value(&design.buses[0], true),
            self.analyzers[1].value(&design.buses[1], true),
        ];
        // Update AudioGate hysteresis once per chunk
        if design.thru == ThruMode::AudioGate {
            let src = usize::from(design.gate_source != 0);
            let level = self.analyzers[src].env[0].max(self.analyzers[src].env[1]);
            let thresh = gate_thresh_lin(k[IN_GATE_THRESH]);
            if level >= thresh {
                self.gate_open = true;
                self.gate_hold = self.hold_samples;
            } else if level < thresh * 0.5 {
                self.gate_hold = self.gate_hold.saturating_sub(len);
                if self.gate_hold == 0 {
                    self.gate_open = false;
                }
            }
        } else {
            self.gate_open = false;
            self.gate_hold = 0;
        }
    }
    #[inline]
    pub fn slice(&self) -> InputSlice<'_> {
        InputSlice {
            main_2x: &self.main_2x,
            aux_2x: &self.aux_2x,
            rings: &self.rings,
            design: &self.design_cache,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_buffer_wraps_freezes_and_copies_recent() {
        let mut ring = RingBuffer::new(8000.);
        for i in 0..200 {
            let v = i as f32 / 200.;
            ring.push([v, -v]);
        }
        let recent = ring.read_back(1.);
        assert!((recent[0] - 199. / 200.).abs() < 1e-4);
        assert!((recent[1] + 199. / 200.).abs() < 1e-4);
        ring.frozen = true;
        ring.push([0.99, 0.99]);
        let still = ring.read_back(1.);
        assert!((still[0] - recent[0]).abs() < 1e-6);
        let mut dst = vec![[0i16; 2]; 10];
        let n = ring.copy_recent_i16(&mut dst);
        assert_eq!(n, 10);
        assert!(dst[9][0] > dst[0][0]);
    }

    #[test]
    fn upsampler_preserves_dc_and_stays_finite() {
        let mut up = HalfBandUp::default();
        let mut last = [[0.; 2]; 2];
        for _ in 0..16 {
            last = up.tick([0.5, -0.25]);
        }
        for pair in last {
            assert!((pair[0] - 0.5).abs() < 1e-4);
            assert!((pair[1] + 0.25).abs() < 1e-4);
        }
        up.reset();
        assert_eq!(up.tick([0.; 2]), [[0.; 2]; 2]);
    }

    #[test]
    fn analyzers_track_envelope_transient_brightness_and_pitch() {
        let sr = 48000.;
        let cfg_env = BusConfig {
            feature: FeatureMode::Envelope,
            ..Default::default()
        };
        let mut anl = BusAnalyzer::new(sr);
        for i in 0..8000 {
            let x = (TAU * 440. * i as f32 / sr).sin() * 0.6;
            anl.tick([x, x], &cfg_env, true);
        }
        assert!(anl.value(&cfg_env, false) > 0.3);
        assert!(anl.confidence > 0.7, "conf={}", anl.confidence);
        assert!(
            (anl.detected_midi - 69.).abs() < 1.0,
            "midi={}",
            anl.detected_midi
        );
        // Brightness: high sine > low sine
        let mut low = BusAnalyzer::new(sr);
        let mut high = BusAnalyzer::new(sr);
        let cfg_br = BusConfig {
            feature: FeatureMode::Brightness,
            ..Default::default()
        };
        for i in 0..8000 {
            low.tick([(TAU * 150. * i as f32 / sr).sin() * 0.5; 2], &cfg_br, false);
            high.tick([(TAU * 6000. * i as f32 / sr).sin() * 0.5; 2], &cfg_br, false);
        }
        assert!(high.value(&cfg_br, false) > low.value(&cfg_br, false) + 0.3);
    }

    #[test]
    fn input_bus_is_zero_alloc_and_reset_deterministic() {
        let sr = 48000.;
        let mut bus = InputBus::new(sr);
        bus.has_main = true;
        bus.has_aux = true;
        bus.usage = InputUsage(
            InputUsage::MAIN_RING
                | InputUsage::AUX_RING
                | InputUsage::MAIN_UP
                | InputUsage::AUX_UP
                | InputUsage::MAIN_ANL
                | InputUsage::AUX_ANL,
        );
        let k = Patch::default().knobs;
        let design = InputDesign::default();
        let main = [[0.25, -0.1]; CONTROL];
        let aux = [[0.4, 0.3]; CONTROL];
        pleasant_test::assert_no_allocations_or_frees(|| {
            bus.process_chunk(&main, &aux, &k, &design);
        });
        let first_mod = bus.mod_left;
        bus.reset();
        bus.process_chunk(&main, &aux, &k, &design);
        assert_eq!(bus.mod_left, first_mod);
    }
}
