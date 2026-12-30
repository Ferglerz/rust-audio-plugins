//! Dual stereo audio input front-end: conditioning, 2s stereo ring buffers,
//! lazy 2x half-band upsampling, sample-counted analyzers (envelope, transient,
//! brightness, width, YIN pitch), and zero-allocation live capture export.
use crate::{
    engine::{CONTROL, OVERSAMPLE},
    patch::*,
};
use serde::{Deserialize, Serialize};
use std::{
    f32::consts::TAU,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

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
    VoiceThru,
    AudioGate,
}
impl ThruMode {
    pub const TRIGGERS: [Self; 3] = [Self::Midi, Self::VoiceThru, Self::AudioGate];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum AuxSendSource {
    #[default]
    White,
    Pink,
    Brown,
    Main,
    Aux,
    Both,
}
impl AuxSendSource {
    pub fn is_noise(self) -> bool {
        matches!(self, Self::White | Self::Pink | Self::Brown)
    }

    pub fn short(self) -> &'static str {
        if self == Self::Both {
            "Both"
        } else {
            self.label()
        }
    }

    pub const ALL: [Self; 6] = [
        Self::White,
        Self::Pink,
        Self::Brown,
        Self::Main,
        Self::Aux,
        Self::Both,
    ];
    pub const LABELS: [&'static str; 6] = [
        "White", "Pink", "Brown", "Main In", "Aux In", "Main + Aux",
    ];
    pub fn label(self) -> &'static str {
        Self::LABELS[self as usize]
    }
}

// One mono noise generator per voice. Both stereo channels see the same
// sample, independent of note number and oscillator phase.
#[derive(Default, Clone, Copy)]
pub(crate) struct FeedNoise {
    source: AuxSendSource,
    rate: f32,
    gain: f32,
    dc: f32,
    highpass: f32,
    brown: f32,
    lowpass: f32,
    pink: [f32; 7],
    shelves: [(f32, f32); 7],
}

impl FeedNoise {
    pub fn prepare(&mut self, source: AuxSendSource, rate: f32) {
        if self.source == source && self.rate == rate {
            return;
        }
        *self = Self {
            source,
            rate,
            ..Self::default()
        };
        // Approximate equal 60 Hz–15 kHz RMS. Keep the noise density at
        // the 48 kHz host reference as the oversampled voice rate changes.
        self.gain = 0.5 * (rate / 96000.).sqrt() * match source {
            AuxSendSource::Pink => 18.,
            AuxSendSource::Brown => 22.,
            _ => 1.,
        };
        let pole = |hz: f32| (-TAU * hz / rate).exp();
        self.highpass = 1. - pole(24.);
        self.lowpass = 1. - pole(48.);
        if source == AuxSendSource::Pink {
            // Six dB per two octaves. Each matched-z shelf puts its
            // zero one octave above its pole, starting at 12 Hz.
            let mut hz = 12.;
            for coeff in &mut self.shelves {
                let r = pole(hz);
                *coeff = (1. - r, r / (1. + r));
                hz *= 4.;
            }
        }
    }

    #[inline]
    pub fn tick(&mut self, seed: &mut u32) -> f32 {
        let mut x = 2. * crate::studio::random(seed) - 1. - self.dc;
        self.dc += self.highpass * x;
        match self.source {
            AuxSendSource::Pink => {
                for (state, &(a, b)) in self.pink.iter_mut().zip(&self.shelves) {
                    let delta = x - *state;
                    *state += a * delta;
                    x -= b * delta;
                }
            }
            AuxSendSource::Brown => {
                // A leaky integrator cannot wander indefinitely.
                self.brown += self.lowpass * (x - self.brown);
                x = self.brown;
            }
            _ => {}
        }
        x * self.gain
    }
}

/// Stereo color noise oscillator (White / Pink / Brown / Crackle) with tilt EQ,
/// stereo decorrelation width, and density / crackle rate shaping.
#[derive(Default, Clone, Copy)]
pub(crate) struct OscNoise {
    color: crate::assets::NoiseColor,
    rate: f32,
    channels: [FeedNoise; 2],
    tilt_lp: [f32; 2],
    tilt_coeff: f32,
    crackle: [f32; 2],
    held: [f32; 2],
    seeds: [u32; 2],
}

impl OscNoise {
    pub fn prepare(&mut self, color: crate::assets::NoiseColor, rate: f32, seed: u32) {
        if self.seeds == [0, 0] {
            let base = seed.wrapping_mul(1664525).wrapping_add(1013904223) | 1;
            self.seeds = [base, base.wrapping_mul(2246822519).wrapping_add(3266489917) | 1];
        }
        if self.color == color && self.rate == rate {
            return;
        }
        self.color = color;
        self.rate = rate;
        let feed_src = match color {
            crate::assets::NoiseColor::Pink => AuxSendSource::Pink,
            crate::assets::NoiseColor::Brown => AuxSendSource::Brown,
            _ => AuxSendSource::White,
        };
        for ch in &mut self.channels {
            ch.prepare(feed_src, rate);
        }
        self.tilt_coeff = 1. - (-TAU * 1200. / rate.max(1000.)).exp();
    }

    #[inline]
    pub fn tick(&mut self, tilt: f32, width: f32, density: f32, fm: f32) -> [f32; 2] {
        use crate::assets::NoiseColor;
        let rate_scale = (1. + fm).clamp(0.1, 4.);
        let mut out = [0.; 2];
        for ch in 0..2 {
            let seed = &mut self.seeds[ch];
            let raw = match self.color {
                NoiseColor::Crackle => {
                    let prob = (0.0008 + 0.055 * (1. - density).powi(2)) * rate_scale;
                    if crate::studio::random(seed) < prob {
                        let amp = 0.5 + 0.5 * crate::studio::random(seed);
                        self.crackle[ch] = if crate::studio::random(seed) < 0.5 { amp } else { -amp };
                    }
                    self.crackle[ch] *= 0.86;
                    self.crackle[ch]
                }
                _ => {
                    if density > 0.001 {
                        // Sample-and-hold stepping / thinning as density rises.
                        let step_prob = (1. - density * 0.96).powi(2) * rate_scale;
                        if crate::studio::random(seed) < step_prob {
                            self.held[ch] = self.channels[ch].tick(seed);
                        }
                        self.held[ch]
                    } else {
                        self.channels[ch].tick(seed)
                    }
                }
            };
            // One-pole tilt shelf centered at 0.5 (-1 dark .. +1 bright).
            self.tilt_lp[ch] += self.tilt_coeff * (raw - self.tilt_lp[ch]);
            let t = 2. * tilt - 1.;
            out[ch] = if t < 0. {
                raw + (-t) * (self.tilt_lp[ch] * 1.45 - raw)
            } else {
                raw + t * ((raw - self.tilt_lp[ch]) * 1.35 - raw)
            };
        }
        // Width 0 = mono (L copied to R), 1 = full decorrelated stereo.
        [out[0], out[0] + width * (out[1] - out[0])]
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
    pub const LABELS: [&'static str; 3] = ["Internal", "Main In", "Aux In"];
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
    pub const LABELS: [&'static str; 4] = ["Aux In", "Main In", "Self", "Main + Aux"];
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
        "Synth by Aux In",
        "Synth by Main In",
        "Main In by Synth",
        "Main In by Aux In",
    ];
    /// Carrier first, then modulator. Share the exact routing with the meters.
    pub fn sources<T>(self, synth: T, main: T, aux: T) -> [T; 2] {
        match self {
            Self::SynthByAux => [synth, aux],
            Self::SynthByMain => [synth, main],
            Self::MainBySynth => [main, synth],
            Self::MainByAux => [main, aux],
        }
    }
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
    Bloom,
}
impl SpectralMode {
    pub const ALL: [Self; 4] = [Self::Carve, Self::Imprint, Self::Cross, Self::Bloom];
    pub const LABELS: [&'static str; 4] = ["Carve", "Imprint", "Cross", "Bloom"];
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
    // Retain the legacy preset field. Audition is a momentary editor
    // gesture and must never engage when a patch is loaded.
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
            aux_send: AuxSendSource::White,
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

/// A bus-private view of the live ring. Each atomic word holds a sample number
/// and both PCM channels. An editor that falls behind the writer can detect an
/// overwrite without ever blocking audio or mixing samples from different takes.
pub struct CaptureHistory {
    pub rate: u32,
    capacity: usize,
    samples: Box<[AtomicU64]>,
    end: AtomicU64,
    reset: AtomicU64,
}

impl CaptureHistory {
    fn new(rate: f32, capacity: usize) -> Self {
        // Leave headroom for the writer while the editor reads a full two seconds.
        let size = (capacity + 4096).next_power_of_two();
        Self {
            rate: rate.round() as u32,
            capacity,
            samples: (0..size).map(|_| AtomicU64::new(0)).collect(),
            end: AtomicU64::new(0),
            reset: AtomicU64::new(0),
        }
    }

    #[inline]
    fn sample(&self, index: u64) -> &AtomicU64 {
        &self.samples[index as usize & (self.samples.len() - 1)]
    }

    #[inline]
    fn write(&self, index: u64, pair: [f32; 2]) -> bool {
        let [l, r] = pair.map(|v| (v * 32768.).round() as i16 as u16 as u64);
        self.sample(index)
            .store((index << 32) | (r << 16) | l, Ordering::Relaxed);
        self.end.store(index + 1, Ordering::Release);
        l | r != 0
    }

    fn read(&self, index: u64) -> Option<[i16; 2]> {
        let word = self.sample(index).load(Ordering::Relaxed);
        (word >> 32 == index as u32 as u64).then_some([word as i16, (word >> 16) as i16])
    }

    pub fn seconds(&self) -> f32 {
        let end = self.end.load(Ordering::Acquire);
        let reset = self.reset.load(Ordering::Acquire);
        end.saturating_sub(reset).min(self.capacity as u64) as f32 / self.rate as f32
    }

    /// Only the editor allocates and copies the take, at the instant of Capture.
    pub fn snapshot(&self) -> Result<Vec<[i16; 2]>, &'static str> {
        if !(8000..=192000).contains(&self.rate) {
            return Err("Capture requires 8–192 kHz");
        }
        let end = self.end.load(Ordering::Acquire);
        let reset = self.reset.load(Ordering::Acquire);
        let start = end.saturating_sub(self.capacity as u64).max(reset);
        if end.saturating_sub(start) < 2 {
            return Err("No audio buffered");
        }
        let pcm: Vec<_> = (start..end)
            .map(|index| self.read(index).ok_or("Buffer changed · capture again"))
            .collect::<Result<_, _>>()?;
        if self.reset.load(Ordering::Acquire) != reset {
            return Err("Buffer reset · capture again");
        }
        if pcm.iter().all(|pair| *pair == [0; 2]) {
            return Err("Silent input");
        }
        Ok(pcm)
    }

    /// Draw the full time axis, leaving unfilled history empty at the left.
    pub fn waveform(&self, width: usize, mut draw: impl FnMut(usize, [f32; 2])) {
        let end = self.end.load(Ordering::Acquire);
        let reset = self.reset.load(Ordering::Acquire);
        let back = |x: usize| end.saturating_sub(((width - x) * self.capacity / width) as u64);
        for x in 0..width {
            let low = back(x).max(reset);
            let high = back(x + 1);
            let mut peaks = [0u16; 2];
            for index in low..high {
                if let Some(pair) = self.read(index) {
                    for ch in 0..2 {
                        peaks[ch] = peaks[ch].max(pair[ch].unsigned_abs());
                    }
                }
            }
            draw(x, peaks.map(|peak| peak as f32 / 32768.));
        }
    }
}

/// Pre-allocated stereo circular buffer for live granular playback and capture.
pub struct RingBuffer {
    data: Vec<[f32; 2]>,
    snapshot: Vec<[f32; 2]>,
    snapshot_head: usize,
    snapshot_valid: usize,
    snapshot_frozen: bool,
    pub history: Arc<CaptureHistory>,
    written: u64,
    recent: usize,
    head: usize,
    valid: usize,
    pub frozen: bool,
}
impl RingBuffer {
    pub fn new(rate: f32) -> Self {
        let cap = ((rate * RING_SECONDS).round() as usize).clamp(8192, 384_000);
        Self {
            data: vec![[0.; 2]; cap],
            snapshot: vec![[0.; 2]; cap],
            snapshot_head: 0,
            snapshot_valid: 0,
            snapshot_frozen: false,
            history: Arc::new(CaptureHistory::new(rate, cap)),
            written: 0,
            recent: 0,
            head: 0,
            valid: 0,
            frozen: false,
        }
    }
    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.data.len()
    }
    pub fn valid(&self) -> usize {
        self.valid
    }
    pub fn seconds(&self) -> f32 {
        self.valid as f32 / self.history.rate as f32
    }
    pub fn has_signal(&self) -> bool {
        self.recent > 0
    }
    pub fn is_snapshot_frozen(&self) -> bool {
        self.snapshot_frozen
    }
    pub fn snapshot_valid(&self) -> usize {
        self.snapshot_valid
    }
    /// Latch a true snapshot copy of the current ring buffer while live recording continues.
    pub fn capture_snapshot(&mut self) {
        let cap = self.data.len();
        if cap == 0 {
            return;
        }
        if self.valid >= cap {
            self.snapshot.copy_from_slice(&self.data);
        } else if self.valid > 0 {
            if self.head >= self.valid {
                let start = self.head - self.valid;
                self.snapshot[start..self.head].copy_from_slice(&self.data[start..self.head]);
            } else {
                self.snapshot[..self.head].copy_from_slice(&self.data[..self.head]);
                let tail = self.valid - self.head;
                let start = cap - tail;
                self.snapshot[start..cap].copy_from_slice(&self.data[start..cap]);
            }
        }
        self.snapshot_head = self.head;
        self.snapshot_valid = self.valid;
        self.snapshot_frozen = true;
    }
    pub fn release_snapshot(&mut self) {
        self.snapshot_frozen = false;
    }
    /// Latch snapshot on rising edge (`false -> true`), release on falling edge.
    pub fn set_snapshot_freeze(&mut self, freeze: bool) {
        if freeze && !self.snapshot_frozen {
            self.capture_snapshot();
        } else if !freeze && self.snapshot_frozen {
            self.release_snapshot();
        }
    }
    pub fn reset(&mut self) {
        self.history.reset.store(self.written, Ordering::Release);
        self.recent = 0;
        self.data.fill([0.; 2]);
        self.snapshot.fill([0.; 2]);
        self.snapshot_head = 0;
        self.snapshot_valid = 0;
        self.snapshot_frozen = false;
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
        self.recent = if self.history.write(self.written, pair) {
            self.data.len()
        } else {
            self.recent.saturating_sub(1)
        };
        self.written += 1;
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
    /// Wrap-safe linear read `delay_samples` behind the latched snapshot head.
    /// Falls back to live `read_back` when no snapshot is frozen.
    #[inline]
    pub fn read_snapshot(&self, delay_samples: f32) -> [f32; 2] {
        if !self.snapshot_frozen || self.snapshot_valid < 2 || self.snapshot.len() < 2 {
            return self.read_back(delay_samples);
        }
        let cap = self.snapshot.len();
        let max_d = (self.snapshot_valid - 1) as f32;
        let d = delay_samples.clamp(1., max_d);
        let n = d as usize;
        let frac = d - n as f32;
        let i0 = (self.snapshot_head + cap - n) % cap;
        let i1 = if i0 == 0 { cap - 1 } else { i0 - 1 };
        let a = self.snapshot[i0];
        let b = self.snapshot[i1];
        [a[0] + (b[0] - a[0]) * frac, a[1] + (b[1] - a[1]) * frac]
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
    envelope_settings: [f32; 3],
    envelope_coeffs: [f32; 3],
    transient_coeffs: [f32; 4],
    split_coeff: f32,
    tilt_coeff: f32,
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
            envelope_settings: [f32::NAN; 3],
            envelope_coeffs: [0.; 3],
            transient_coeffs: [2., 40., 35., 180.].map(|ms| 1. - (-1000. / (rate * ms)).exp()),
            split_coeff: 1. - (-TAU * 1500f32.min(rate * 0.45) / rate).exp(),
            tilt_coeff: 1. - (-1000. / (rate * 25.)).exp(),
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
    fn prepare(&mut self, cfg: &BusConfig) {
        let settings = [cfg.hpf_hz, cfg.attack_ms, cfg.release_ms];
        if self.envelope_settings == settings {
            return;
        }
        self.envelope_settings = settings;
        let sr = self.rate;
        self.envelope_coeffs = [
            1. - (-TAU * cfg.hpf_hz.clamp(15., 2000.).min(sr * 0.45) / sr).exp(),
            1. - (-1000. / (sr * cfg.attack_ms.max(0.5))).exp(),
            1. - (-1000. / (sr * cfg.release_ms.max(5.))).exp(),
        ];
    }
    #[inline]
    fn tick(&mut self, x: [f32; 2], need_pitch: bool) {
        let [hpf, atk, rel] = self.envelope_coeffs;
        let mut filt = [0.; 2];
        for ch in 0..2 {
            self.hpf_z[ch] += hpf * (x[ch] - self.hpf_z[ch]);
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
        let [f_atk, f_rel, s_atk, s_rel] = self.transient_coeffs;
        self.fast_env += (if abs_m > self.fast_env { f_atk } else { f_rel }) * (abs_m - self.fast_env);
        self.slow_env += (if abs_m > self.slow_env { s_atk } else { s_rel }) * (abs_m - self.slow_env);
        self.transient = ((self.fast_env - self.slow_env) * 4.).clamp(0., 1.);
        // Brightness: 1-pole split at 1.5 kHz
        self.lp_state += self.split_coeff * (mono - self.lp_state);
        let hp = mono - self.lp_state;
        let tilt_c = self.tilt_coeff;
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
            while best_lag < max_lag && self.yin_diff[best_lag + 1] < self.yin_diff[best_lag] {
                best_lag += 1;
            }
        }
        if best_lag == 0 {
            self.confidence *= 0.85;
            return;
        }
        // Parabolic refinement around best_lag
        let mut lag = best_lag as f32;
        if best_lag > 1 && best_lag < max_lag {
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
    /// Advance input conditioning, live ring buffers, lazy 2x upsamplers, and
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
        if u.has(InputUsage::MAIN_ANL) {
            self.analyzers[0].prepare(&design.buses[0]);
        }
        if u.has(InputUsage::AUX_ANL) {
            self.analyzers[1].prepare(&design.buses[1]);
        }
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
            // Capture is available directly from either input, even before a
            // live oscillator is selected or a note is held.
            if self.has_main {
                self.rings[0].push(m);
            }
            if self.has_aux {
                self.rings[1].push(a);
            }
            if u.has(InputUsage::MAIN_UP) {
                self.main_2x[i] = self.up[0].tick(m);
            }
            if u.has(InputUsage::AUX_UP) {
                self.aux_2x[i] = self.up[1].tick(a);
            }
            if u.has(InputUsage::MAIN_ANL) {
                self.analyzers[0].tick(m, need_pitch_m);
            }
            if u.has(InputUsage::AUX_ANL) {
                self.analyzers[1].tick(a, need_pitch_a);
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
    fn feed_noise_octave_slopes_and_band_levels_follow_host_rate() {
        use rustfft::{num_complex::Complex32, FftPlanner};
        const LEN: usize = 1 << 16;
        let fft = FftPlanner::<f32>::new().plan_fft_forward(LEN);
        for rate in [88200., 96000., 192000.] {
            for (source, expected) in [
                (AuxSendSource::White, 0.),
                (AuxSendSource::Pink, -3.),
                (AuxSendSource::Brown, -6.),
            ] {
                let mut noise = FeedNoise::default();
                let mut seed = 42;
                let mut block = vec![Complex32::default(); LEN];
                pleasant_test::assert_no_allocations_or_frees(|| {
                    noise.prepare(source, rate);
                    for v in &mut block {
                        v.re = noise.tick(&mut seed);
                    }
                });
                fft.process(&mut block);
                let band = |low: f32, high: f32| {
                    let index = |hz: f32| (hz * LEN as f32 / rate).round() as usize;
                    block[index(low)..index(high)]
                        .iter()
                        .map(|v| v.norm_sqr())
                        .sum::<f32>()
                };
                // Compare mean spectral densities four octaves apart.
                let slope = 2.5 * (band(4800., 9600.) / (16. * band(300., 600.))).log10();
                assert!((slope - expected).abs() < 0.6, "{source:?} {rate} {slope}");
                let rms = (2. * band(60., 15000.)).sqrt() / LEN as f32;
                assert!((0.13..0.20).contains(&rms), "{source:?} {rate} {rms}");
            }
        }
    }

    #[test]
    fn feed_noise_and_stereo_inputs_use_only_the_selected_buses() {
        use crate::{assets::Library, engine::Engine};
        let library = Library::default();
        let mut engine = Engine::new(48000.);
        for (index, source) in AuxSendSource::ALL.into_iter().enumerate() {
            engine.reset();
            engine.set_io_caps(!source.is_noise(), !source.is_noise());
            engine.settings.design.input.aux_send = source;
            let mut p = Patch::default();
            p.depth.fill([0.; N]);
            for j in 0..FILTERS {
                p.knobs[POSITIONS[j] + 4] = 0.;
                p.knobs[FILTER_SENDS[j] + 3] = if index % FILTERS == j { 1. } else { 0. };
                p.knobs[FILTER_MIX[j]] = 0.;
            }
            p.knobs[AUX] = 0.5;
            p.knobs[MIX] = 0.;
            p.knobs[ATTACK] = 0.;
            link_adsr(&mut p.knobs);
            engine.target(p, LIVE, 0.);
            engine.note_on(1, 60, 1., None);
            let mut peaks = [0f32; 2];
            engine.render_with_inputs(
                &library,
                0..1024,
                |i, _| {
                    let v = 0.3 * (0.03 * i as f32).sin();
                    ([v, 0.], [0., v])
                },
                |_, pair| {
                    for ch in 0..2 {
                        peaks[ch] = peaks[ch].max(pair[ch].abs());
                    }
                },
            );
            let usage = engine.input.usage;
            for (ch, bit) in [InputUsage::MAIN_UP, InputUsage::AUX_UP].into_iter().enumerate() {
                let bus = [AuxSendSource::Main, AuxSendSource::Aux][ch];
                let external = source == bus || source == AuxSendSource::Both;
                assert_eq!(usage.has(bit), external, "{source:?}");
                assert_eq!(peaks[ch] > 0.001, external || source.is_noise(), "{source:?}");
            }
        }
    }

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
        let dst = ring.history.snapshot().unwrap();
        assert_eq!(dst.len(), 200);
        assert!(dst[199][0] > dst[190][0]);
        ring.reset();
        assert!(ring.history.snapshot().is_err());
        for _ in 0..ring.len() {
            ring.push([0., 0.]);
        }
        assert!(ring.history.snapshot().is_err());
        ring.push([-0.5, 0.25]);
        let dst = ring.history.snapshot().unwrap();
        assert_eq!(dst.len(), ring.len());
        assert_eq!(dst[ring.len() - 1], [-16384, 8192]);
        assert_eq!(ring.seconds(), RING_SECONDS);
        for _ in 1..ring.len() {
            ring.push([0.; 2]);
        }
        assert!(ring.has_signal());
        ring.push([0.; 2]);
        assert!(!ring.has_signal());
    }

    #[test]
    fn capture_is_available_on_both_buses_without_an_oscillator() {
        let mut input = InputBus::new(48000.);
        input.has_main = true;
        input.has_aux = true;
        let mut k = Patch::default().knobs;
        k[IN_MAIN_GAIN] = 0.5;
        k[IN_AUX_GAIN] = 0.5;
        let design = InputDesign::default();
        pleasant_test::assert_no_allocations_or_frees(|| {
            for _ in 0..4096 / CONTROL {
                input.process_chunk(&[[0.25; 2]; CONTROL], &[[-0.5; 2]; CONTROL], &k, &design);
            }
        });
        for (bus, sample) in [(0, 8192), (1, -16384)] {
            let pcm = input.rings[bus].history.snapshot().unwrap();
            assert_eq!(pcm.len(), 4096);
            assert!(pcm.iter().all(|pair| *pair == [sample; 2]));
        }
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
        anl.prepare(&cfg_env);
        for i in 0..8000 {
            let x = (TAU * 440. * i as f32 / sr).sin() * 0.6;
            anl.tick([x, x], true);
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
        low.prepare(&cfg_br);
        high.prepare(&cfg_br);
        for i in 0..8000 {
            low.tick([(TAU * 150. * i as f32 / sr).sin() * 0.5; 2], false);
            high.tick([(TAU * 6000. * i as f32 / sr).sin() * 0.5; 2], false);
        }
        assert!(high.value(&cfg_br, false) > low.value(&cfg_br, false) + 0.3);
    }

    #[test]
    fn analyzer_settings_update_without_resetting_history() {
        let mut analyzer = BusAnalyzer::new(48000.);
        let mut cfg = BusConfig::default();
        let mut low = 0.;
        let mut level = 0.;
        for i in 0..512 {
            match i {
                53 => cfg.hpf_hz = 140.,
                113 => cfg.attack_ms = 0.75,
                221 => cfg.release_ms = 10.,
                _ => (),
            }
            analyzer.prepare(&cfg);
            let x = if i < 221 { (i as f32 * 0.17).sin() } else { 0. };
            analyzer.tick([x; 2], false);
            low += (1. - (-TAU * cfg.hpf_hz / 48000.).exp()) * (x - low);
            let amplitude = (x - low).abs();
            let ms = if amplitude > level { cfg.attack_ms } else { cfg.release_ms };
            level += (1. - (-1000. / (48000. * ms)).exp()) * (amplitude - level);
            assert_eq!(analyzer.env, [level; 2]);
        }
    }

    #[test]
    fn input_bus_is_zero_alloc_and_reset_deterministic() {
        let sr = 48000.;
        let mut bus = InputBus::new(sr);
        bus.has_main = true;
        bus.has_aux = true;
        bus.usage = InputUsage(
            InputUsage::MAIN_UP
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
