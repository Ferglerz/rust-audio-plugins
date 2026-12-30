use crate::{
    analysis::{Analyzer, WetBands, WetSpectrum},
    image::Plot,
    link::{self, Heard},
    memory::{Memory, Track, TRACKS},
    params::Focus,
    phrase::{Bounce, Note, Phrase, Random, Reply, PARTIALS},
    space::Space,
};
use crossbeam_queue::ArrayQueue;
use pleasant_dsp::interpolation::linear_f32;
use std::sync::Arc;

const VOICES: usize = 12;
pub const ROWS: usize = 180;
pub const FRAME_RATE: usize = 30;

#[derive(Clone, Copy, Default)]
pub struct Trace {
    pub hz: f32,
    pub level: f32,
    pub memory: f32,
}
#[derive(Clone, Copy, Default)]
pub struct Emission {
    pub hz: f32,
    pub level: f32,
    pub attack: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Activity {
    pub tail: f32,
    pub clear: f32,
    pub bloom: f32,
    pub melody: f32,
    pub motion: f32,
    pub wet: f32,
    pub bounce_x: f32,
    pub bounce_y: f32,
    pub dominant_hz: f32,
    pub active_tracks: u8,
    pub active_grains: u8,
    pub linked_peers: u8,
}

#[derive(Clone, Copy, Default)]
pub struct Frame {
    pub number: u64,
    pub wet: WetBands,
    pub incoming: [Heard; link::PEAKS],
    pub bloom: [Heard; link::PEAKS],
    pub decisions: crate::phrase::Decisions,
    pub tracks: [Trace; TRACKS],
    pub grains: [Emission; VOICES],
    pub activity: Activity,
}
pub type History = ArrayQueue<Frame>;

#[derive(Clone, Copy)]
pub struct Settings {
    pub decay: f32,
    pub melody: f32,
    pub motion: f32,
    pub clear: f32,
    pub bloom: f32,
    pub mix: f32,
    pub focus: Focus,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            decay: 16.,
            melody: 0.15,
            motion: 0.25,
            clear: 0.,
            bloom: 0.,
            mix: 0.3,
            focus: Focus::Lead,
        }
    }
}

struct Grain {
    audio: Vec<f32>,
    length: usize,
    pos: f32,
    step: f32,
    elapsed: usize,
    duration: usize,
    reply_source_hz: f32,
    tail_level: f32,
    tail_step: f32,
    focus: f32,
    focus_step: f32,
    inverse_attack: f32,
    inverse_release: f32,
    gains: [f32; 2],
    hz: f32,
    meter: f32,
    attack: bool,
}
impl Grain {
    fn new(rate: f32) -> Self {
        Self {
            audio: vec![0.; (rate * crate::phrase::COPY_SECONDS).ceil() as usize + 1],
            length: 0,
            pos: 0.,
            step: 1.,
            inverse_attack: 0.,
            elapsed: 0,
            duration: 0,
            reply_source_hz: 0.,
            tail_level: 1.,
            tail_step: 0.,
            focus: 1.,
            focus_step: 0.,
            inverse_release: 0.,
            gains: [0.; 2],
            hz: 0.,
            meter: 0.,
            attack: false,
        }
    }
    fn cloud(&mut self, track: &Track, age: f32, pan: f32, gain: f32, offset: f32) {
        self.length = track.cloud_clip(&mut self.audio, age, offset);
        self.begin(track.hz, 1., pan, gain, 0.065 + 0.435 * age);
    }
    fn reply(&mut self, note: &Note, multiple: f32, pan: f32, gain: f32, rate: f32, decay: f32) {
        // A periodic table sustains the measured partials without replaying attack transients.
        let period = 256.min(self.audio.len() - 1);
        self.length = period + 1;
        let hz = note.hz * multiple;
        let mut partials = [1.; PARTIALS];
        partials[1..].copy_from_slice(&note.harmonics);
        for (i, level) in partials.iter_mut().enumerate() {
            if hz * (i + 1) as f32 >= 0.48 * rate {
                *level = 0.;
            }
        }
        let power = partials.iter().map(|a| a * a).sum::<f32>().sqrt().max(1.);
        self.audio[..period].fill(0.);
        for (i, amplitude) in partials.into_iter().enumerate().filter(|(_, a)| *a > 0.) {
            let delta = std::f32::consts::TAU * (i + 1) as f32 / period as f32;
            let amplitude = amplitude / power;
            let (sin, cos) = delta.sin_cos();
            let (mut x, mut y) = (1., 0.);
            for sample in &mut self.audio[..period] {
                *sample += y * amplitude;
                (x, y) = (x * cos - y * sin, y * cos + x * sin);
            }
        }
        self.audio[period] = self.audio[0];
        self.begin(note.hz, multiple, pan, gain * note.accent, 0.1);
        self.reply_source_hz = note.hz;
        self.step = period as f32 * hz / rate;
        self.duration = (note.gate as usize).clamp((0.04 * rate) as usize, (decay * rate) as usize);
        let samples = self.duration as f32;
        self.inverse_attack = 1. / (0.018 * rate).min(0.4 * samples).max(1.);
        self.inverse_release = 1. / (0.060 * rate).min(0.6 * samples).max(1.);
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_delay(
        &mut self,
        n: usize,
        note: &Note,
        multiple: f32,
        pan: f32,
        gain: f32,
        rate: f32,
        decay: f32,
    ) {
        let peak = self.audio[..n]
            .iter()
            .fold(0f32, |peak, sample| peak.max(sample.abs()));
        if peak < 1e-5 {
            self.length = 0;
            return;
        }
        let norm = 0.45 / peak;
        for sample in &mut self.audio[..n] {
            *sample *= norm;
        }
        self.audio[n] = self.audio[0];
        self.length = n + 1;
        self.begin(note.hz, multiple, pan, gain * note.accent, 0.18);
        self.reply_source_hz = note.hz;
        self.step = multiple;
        self.duration = (note.gate as usize).clamp((0.08 * rate) as usize, (decay * rate) as usize);
        let samples = self.duration as f32;
        self.inverse_attack = 1. / (0.04 * rate).min(0.3 * samples).max(1.);
        self.inverse_release = 1. / (0.09 * rate).min(0.45 * samples).max(1.);
    }

    fn begin(&mut self, hz: f32, multiple: f32, pan: f32, gain: f32, attack_fraction: f32) {
        self.pos = 0.;
        self.elapsed = 0;
        self.duration = (self.length as f32 / multiple).ceil() as usize;
        self.reply_source_hz = 0.;
        self.tail_level = 1.;
        self.tail_step = 0.;
        self.focus = 1.;
        self.focus_step = 0.;
        self.step = multiple;
        self.inverse_attack = 1. / (self.duration as f32 * attack_fraction).max(1.);
        self.inverse_release = 1. / (self.duration as f32 * (1. - attack_fraction)).max(1.);
        self.hz = hz * multiple;
        self.gains = [
            (0.5 - 0.5 * pan).sqrt() * gain,
            (0.5 + 0.5 * pan).sqrt() * gain,
        ];
        self.meter = 0.;
        self.attack = true;
    }

    // Preserve a short voice that ends and is reused between display frames.
    fn emit(&mut self, row: &mut [Emission; VOICES]) {
        if self.meter < 1e-6 {
            return;
        }
        let matching = row
            .iter()
            .position(|e| (e.hz - self.hz).abs() < self.hz * 0.005);
        if let Some(i) = matching.or_else(|| row.iter().position(|e| e.level == 0.)) {
            row[i].hz = self.hz;
            row[i].level = row[i].level.max(self.meter);
            row[i].attack |= self.attack;
        }
        self.meter = 0.;
        self.attack = false;
    }

    fn add(&mut self, bus: &mut [f32; 2], melody: f32, tone: f32) {
        if self.length == 0 {
            return;
        }
        let end = self.length.saturating_sub(1) as f32;
        if self.reply_source_hz > 0. && self.pos >= end {
            self.pos -= end;
        }
        let index = self.pos as usize;
        if self.elapsed >= self.duration || index + 1 >= self.length {
            self.length = 0;
            return;
        }
        let ramp = (self.elapsed as f32 * self.inverse_attack)
            .min((self.duration - self.elapsed) as f32 * self.inverse_release)
            .min(1.);
        let envelope = ramp * ramp * (3. - 2. * ramp);
        let wave = linear_f32(self.audio[index], self.audio[index + 1], self.pos.fract());
        let gain = if self.reply_source_hz > 0. {
            melody
        } else {
            1.
        };
        let sample = wave * envelope * self.tail_level * self.focus * gain * tone;
        self.tail_level = (self.tail_level + self.tail_step).max(0.);
        if self.tail_level < 1e-7 && self.tail_step < 0. {
            self.length = 0;
        }
        self.focus = (self.focus + self.focus_step).clamp(0., 1.);
        self.elapsed += 1;
        for (out, gain) in bus.iter_mut().zip(self.gains) {
            *out += gain * sample;
        }
        self.meter = self
            .meter
            .max(sample.abs() * self.gains[0].max(self.gains[1]));
        self.pos += self.step;
    }
}

#[derive(Clone, Copy)]
struct BloomVoice {
    hz: f32,
    target_hz: f32,
    re: f32,
    im: f32,
    step_cos: f32,
    step_sin: f32,
    step_hz: f32,
    amp: f32,
    target_amp: f32,
    stereo_quad: f32,
}
impl Default for BloomVoice {
    fn default() -> Self {
        Self {
            hz: 0.,
            target_hz: 0.,
            re: 1.,
            im: 0.,
            step_cos: 1.,
            step_sin: 0.,
            step_hz: -1.,
            amp: 0.,
            target_amp: 0.,
            stereo_quad: 0.,
        }
    }
}

pub struct Engine {
    analyzer: Analyzer,
    wet_meter: WetSpectrum,
    wash_meter: WetSpectrum,
    plot: Plot,
    plot_in: usize,
    metering: bool,
    treble_mix: f32,
    hop_seconds: f32,
    focus_mix: f32,
    wet_low: [f32; 2],
    wet_low_coeff: f32,
    exc_low: [f32; 2],
    exc_low_coeff: f32,
    wet_peak: f32,
    treble_share: f32,
    pub mono_output: bool,
    pub(crate) memory: Memory,
    pub(crate) phrase: Phrase,
    bounce: Bounce,
    rng: Random,
    space: Space,
    // Reverb of the dry input only. The audible wash also carries grains, and
    // a reply would otherwise photograph itself and hold the lane.
    image_space: Space,
    grains: [Grain; VOICES],
    pub rate: f32,
    clock: u64,
    last_peak: Option<u64>,
    cloud_in: usize,
    release: f32,
    history: Arc<History>,
    row_samples: usize,
    row_in: usize,
    row_number: u64,
    emissions: [Emission; VOICES],
    link: Option<link::Ear>,
    bloom: [BloomVoice; crate::analysis::PEAKS],
    incoming: [Heard; link::PEAKS],
    bloom_mix: f32,
}

impl Engine {
    pub fn new(rate: f32, history: Arc<History>) -> Self {
        let rate = if rate.is_finite() && rate >= 1000. {
            rate
        } else {
            44100.
        };
        let analyzer = Analyzer::new(rate);
        let dt = analyzer.hop as f32 / rate;
        let row_samples = (rate / FRAME_RATE as f32).round() as usize;
        Self {
            memory: Memory::new(rate, analyzer.hop),
            hop_seconds: dt,
            focus_mix: (1. - pleasant_dsp::envelope::coefficient(0.08, dt as f64) as f32)
                / analyzer.hop as f32,
            treble_mix: 1. - pleasant_dsp::envelope::coefficient(0.12, dt as f64) as f32,
            metering: true,
            analyzer,
            wet_meter: WetSpectrum::new(rate),
            wash_meter: WetSpectrum::new(rate),
            plot: Plot::new(),
            plot_in: row_samples,
            wet_low: [0.; 2],
            treble_share: 0.5,
            wet_low_coeff: 1. - (-std::f32::consts::TAU * 480. / rate).exp(),
            exc_low: [0.; 2],
            exc_low_coeff: 1. - (-std::f32::consts::TAU * 95. / rate).exp(),
            wet_peak: 0.,
            mono_output: false,
            phrase: Phrase::new(rate),
            bounce: Default::default(),
            rng: Default::default(),
            space: Space::new(rate),
            image_space: Space::new(rate),
            grains: std::array::from_fn(|_| Grain::new(rate)),
            rate,
            clock: 0,
            last_peak: None,
            cloud_in: 0,
            release: 0.,
            history,
            row_samples,
            row_in: row_samples,
            row_number: 0,
            emissions: [Emission::default(); VOICES],
            link: None,
            bloom: [BloomVoice::default(); crate::analysis::PEAKS],
            incoming: [Heard::default(); link::PEAKS],
            bloom_mix: 1. - pleasant_dsp::envelope::coefficient(0.02, 1. / rate as f64) as f32,
        }
    }
    #[cfg(test)]
    pub(crate) fn wash_rows(&self, hz: f32) -> u16 {
        self.plot.own(hz).map(|mark| mark.rows).unwrap_or(0)
    }

    pub fn reconnect(&mut self, previous: Option<&mut Self>) -> bool {
        self.link = previous.and_then(|engine| engine.link.take());
        self.link();
        if let Some(ear) = &mut self.link { ear.reset(); }
        self.link.is_some()
    }

    pub fn link(&mut self) {
        if self.link.is_none() {
            self.link = link::Ear::claim();
        }
    }
    pub fn set_metering(&mut self, open: bool) {
        if open && !self.metering {
            self.phrase.decisions = Default::default();
            self.wet_meter.reset();
            self.row_in = self.row_samples;
            self.row_number += 1;
            while self.history.pop().is_some() {}
            for grain in &mut self.grains {
                grain.meter = 0.;
                grain.attack = false;
            }
            self.emissions.fill(Emission::default());
        }
        self.metering = open;
    }
    pub fn reset(&mut self) {
        if let Some(ear) = &mut self.link { ear.reset(); }
        self.analyzer.reset();
        self.memory.reset();
        self.space.reset();
        self.image_space.reset();
        self.phrase.reset();
        self.wet_meter.reset();
        self.wash_meter.reset();
        self.plot.reset();
        self.plot_in = self.row_samples;
        self.wet_low.fill(0.);
        self.exc_low.fill(0.);
        self.wet_peak = 0.;
        self.treble_share = 0.5;
        self.bounce = Bounce::default();
        self.rng = Random::default();
        self.clock = 0;
        self.last_peak = None;
        self.cloud_in = 0;
        self.release = 0.;
        self.row_number = 0;
        self.emissions.fill(Emission::default());
        self.incoming.fill(Heard::default());
        self.bloom = [BloomVoice::default(); crate::analysis::PEAKS];
        self.row_in = self.row_samples;
        for g in &mut self.grains {
            g.attack = false;
            g.length = 0;
            g.meter = 0.;
        }
        while self.history.pop().is_some() {}
        self.history.force_push(Frame::default());
    }
    fn analyze(&mut self, s: Settings) {
        let peaks = self.analyzer.peaks_with_focus(s.focus);
        let onsets = self.memory.update(&peaks, &self.analyzer, s.focus);
        let dt = self.hop_seconds;
        // Follow the balance either side of the wet shelf. Hold the last
        // voicing through silence while Decay releases the tail.
        let mut high_power = 0.;
        let mut power = 0.;
        for peak in peaks {
            let energy = peak.level * peak.level;
            let hz2 = peak.hz * peak.hz;
            high_power += energy * hz2 / (hz2 + 480. * 480.);
            power += energy;
        }
        if power > 0. {
            self.treble_share += self.treble_mix * (high_power / power - self.treble_share);
        }
        self.phrase.observe(
            self.clock,
            onsets,
            &self.memory,
            &self.analyzer,
            &self.plot,
            s.focus,
        );
        let pitches = self.memory.settled_pitches(peaks[0].level);
        self.space.harmony.observe(pitches, dt);
        self.space.linger.observe(pitches);
        if peaks[0].level > 0. {
            self.last_peak = Some(self.clock);
        }
        self.release = self.last_peak.map_or(0., |sample| {
            let age = (self.clock - sample) as f32 / self.rate;
            if age >= s.decay {
                0.
            } else {
                0.001_f32.powf(age / s.decay)
            }
        });
        // A long reply follows Decay automation between onsets. New input
        // can start fresh voices without swelling an already released one.
        for g in &mut self.grains {
            if g.length > 0 && g.reply_source_hz > 0. {
                let focus = self.memory.reply_focus(g.reply_source_hz);
                g.focus_step = (focus - g.focus) * self.focus_mix;
                g.tail_step = (self.release - g.tail_level).min(0.) / self.analyzer.hop as f32;
            }
        }
        self.bounce.advance(
            self.analyzer.hop as f32 / self.rate,
            s.motion,
            &mut self.rng,
        );
        self.space.set_decay(s.decay);
        self.image_space.set_decay(s.decay);
        if let Some(ear) = &mut self.link {
            ear.publish(heard_here(&self.memory));
            self.incoming = ear.gather(self.clock, self.rate);
        } else {
            self.incoming.fill(Heard::default());
        }
        self.steer_bloom(self.incoming, s.bloom);
    }

    fn launch_cloud(&mut self, s: Settings) -> usize {
        let tracks = &self.memory.tracks;
        let max_weight = tracks.iter().map(|t| t.weight).fold(0.0_f32, f32::max);
        let (min_hz, floor_ratio) = match s.focus {
            Focus::Lead => (125., 0.12),
            Focus::Poly => (75., 0.06),
            Focus::Full => (45., 0.03),
        };
        let floor = max_weight * floor_ratio;
        let score = |t: &Track| {
            if t.weight >= floor && t.hz >= min_hz {
                match s.focus {
                    Focus::Lead => t.weight * t.weight,
                    Focus::Poly => t.weight.powf(1.4),
                    Focus::Full => t.weight,
                }
            } else {
                0.
            }
        };
        let total = tracks.iter().map(score).sum::<f32>();
        let mut draw = self.rng.unit() * total;
        let picked = tracks.iter().find(|t| {
            let w = score(t);
            draw -= w;
            w > 0. && draw <= 0.
        });
        let jitter = 0.88 + 0.24 * self.rng.unit();
        let age = picked.map_or(0., |t| t.texture_age(s.decay));
        let spacing = (0.048 - 0.020 * age) * jitter;
        if let Some(track) = picked.filter(|_| max_weight > 0.00002) {
            // Leave room for a whole chord to answer on its original onset.
            if let Some(voice) = self.grains[..VOICES - crate::analysis::PEAKS]
                .iter_mut()
                .find(|v| v.length == 0)
            {
                voice.emit(&mut self.emissions);
                let duration = 0.058 + 0.077 * age;
                let compensated = 0.64 * (spacing / duration).sqrt();
                voice.cloud(
                    track,
                    age,
                    self.bounce.x * s.motion,
                    compensated * self.release,
                    self.rng.unit(),
                );
            }
        }
        (self.rate * spacing).round().max(1.) as usize
    }

    fn launch_reply(&mut self, reply: Reply, s: Settings) {
        if reply.rest || s.melody <= 0. {
            return;
        }
        let event = reply.event;
        let count = self.phrase.event(event).notes().len();
        let mut notes = [Note::default(); crate::analysis::PEAKS];
        notes[..count].copy_from_slice(self.phrase.event(event).notes());
        let gain = 1.8 / (count.max(1) as f32).sqrt();
        let melody_range = s.focus.melody_range();
        for (index, note) in notes[..count].iter().enumerate() {
            if note.accent <= 0. {
                continue;
            }
            let multiple = if melody_range.contains(&(note.hz * reply.multiple))
                && note.hz * reply.multiple < 0.425 * self.rate
            {
                reply.multiple
            } else {
                1.
            };
            let Some(voice_at) = self.grains.iter().rposition(|voice| voice.length == 0) else {
                break;
            };
            let pan = self.bounce.x * s.motion;
            let copy = self
                .phrase
                .melody_copy(event, index)
                .is_some_and(|copy| copy.len() > 64);
            if copy {
                self.play_copy(voice_at, event, index, note, multiple, pan, gain, s.decay);
            } else {
                let focus = self.memory.reply_focus(note.hz);
                let voice = &mut self.grains[voice_at];
                voice.emit(&mut self.emissions);
                voice.reply(note, multiple, pan, gain, self.rate, s.decay);
                voice.tail_level = self.release;
                voice.focus = focus;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn play_copy(
        &mut self,
        voice_at: usize,
        event: usize,
        index: usize,
        note: &Note,
        multiple: f32,
        pan: f32,
        gain: f32,
        decay: f32,
    ) {
        let copied = if let Some(copy) = self.phrase.melody_copy(event, index) {
            let n = copy.len().min(self.grains[voice_at].audio.len() - 1);
            if n > 64 {
                self.grains[voice_at].audio[..n].copy_from_slice(&copy[..n]);
                n
            } else {
                0
            }
        } else {
            0
        };
        let focus = self.memory.reply_focus(note.hz);
        let release = self.release;
        let rate = self.rate;
        let voice = &mut self.grains[voice_at];
        voice.emit(&mut self.emissions);
        if copied > 64 {
            voice.prepare_delay(copied, note, multiple, pan, gain, rate, decay);
        } else {
            voice.reply(note, multiple, pan, gain, rate, decay);
        }
        voice.tail_level = release;
        voice.focus = focus;
    }

    fn steer_bloom(&mut self, foreign: [Heard; crate::analysis::PEAKS], amount: f32) {
        let amount = if amount.is_finite() {
            amount.clamp(0., 1.)
        } else {
            0.
        };
        if amount <= 0. {
            for voice in &mut self.bloom {
                voice.target_amp = 0.;
            }
            return;
        }

        // Fixed-size stack target list: (hz, target_amp, stereo_quad).
        let mut targets = [(0.0_f32, 0.0_f32, 0.0_f32); crate::analysis::PEAKS];
        let mut count = 0usize;

        // 1. Prioritize cross-instance linked pitches when peers are sharing notes.
        let max_foreign = foreign.iter().map(|note| note.level).fold(0., f32::max);
        if max_foreign >= 1e-5 {
            for note in foreign {
                if count >= targets.len() {
                    break;
                }
                let own = self
                    .memory
                    .tracks
                    .iter()
                    .any(|track| track.live > 0. && crate::memory::nearby(track.hz, note.hz));
                if note.hz <= 40. || note.level <= max_foreign * 0.18 || own {
                    continue;
                }
                targets[count] = (note.hz, amount * 0.12 * note.level / max_foreign, 0.0);
                count += 1;
            }
        }

        // 2. Local solo harmonic/octave shimmer from confirmed musical tracks.
        //    Adds gentle upper octave (2f) and delicate twelfth (3f) halo voices
        //    into unused Bloom slots so solo instances bloom musically too.
        if self.release > 1e-4 && count < targets.len() {
            let max_hz = 7500.0_f32.min(0.38 * self.rate);
            let mut top = [(0.0_f32, 0.0_f32); 2];
            for track in &self.memory.tracks {
                if !track.is_confirmed() || track.hz < 75. || track.hz > max_hz {
                    continue;
                }
                let energy = track.live.max(track.weight * self.release);
                if energy < 0.0004 {
                    continue;
                }
                if energy > top[0].1 {
                    if top[0].0 > 0. && !crate::memory::nearby(top[0].0, track.hz) {
                        top[1] = top[0];
                    }
                    top[0] = (track.hz, energy);
                } else if energy > top[1].1 && !crate::memory::nearby(top[0].0, track.hz) {
                    top[1] = (track.hz, energy);
                }
            }

            let mut push_shimmer = |hz: f32, amp: f32, quad: f32| {
                if count >= targets.len() || !(180.0..=max_hz).contains(&hz) || amp <= 1e-5 {
                    return;
                }
                if targets[..count]
                    .iter()
                    .any(|&(existing, _, _)| crate::memory::nearby(existing, hz))
                {
                    return;
                }
                targets[count] = (hz, amp, quad);
                count += 1;
            };

            if top[0].0 > 0. {
                let (f0, e0) = top[0];
                let drive = (e0 * 2.4).min(1.0) * self.release;
                let oct = if f0 * 2.0 <= max_hz {
                    f0 * 2.0
                } else {
                    f0 * 0.5
                };
                push_shimmer(oct, amount * 0.052 * drive, 0.52);
                push_shimmer(f0 * 3.0, amount * 0.024 * drive, -0.52);
            }
            if top[1].0 > 0. {
                let (f1, e1) = top[1];
                let drive = (e1 * 2.4).min(1.0) * self.release;
                push_shimmer(f1 * 2.0, amount * 0.034 * drive, -0.42);
            }
        }

        // Match targets to voices without pitch-jumping active tones.
        let mut assigned = [false; crate::analysis::PEAKS];
        let mut voice_used = [false; crate::analysis::PEAKS];
        for (ti, &(hz, amp, quad)) in targets[..count].iter().enumerate() {
            if let Some(vi) = self.bloom.iter().enumerate().position(|(vi, voice)| {
                !voice_used[vi] && voice.amp > 1e-4 && crate::memory::nearby(voice.hz, hz)
            }) {
                let voice = &mut self.bloom[vi];
                voice.target_hz = hz;
                voice.target_amp = amp;
                voice.stereo_quad = quad;
                assigned[ti] = true;
                voice_used[vi] = true;
            }
        }
        for (ti, &(hz, amp, quad)) in targets[..count].iter().enumerate() {
            if assigned[ti] {
                continue;
            }
            let Some(vi) = self
                .bloom
                .iter()
                .enumerate()
                .filter(|(vi, _)| !voice_used[*vi])
                .min_by(|(_, a), (_, b)| a.amp.total_cmp(&b.amp))
                .map(|(vi, _)| vi)
            else {
                break;
            };
            let voice = &mut self.bloom[vi];
            if voice.amp < 1e-4 {
                voice.hz = hz;
            }
            voice.target_hz = hz;
            voice.target_amp = amp;
            voice.stereo_quad = quad;
            voice_used[vi] = true;
        }
        for (vi, voice) in self.bloom.iter_mut().enumerate() {
            if !voice_used[vi] {
                voice.target_amp = 0.;
            }
        }
    }

    fn bloom_into(&mut self, bus: &mut [f32; 2]) {
        for voice in &mut self.bloom {
            voice.amp += self.bloom_mix * (voice.target_amp - voice.amp);
            if voice.amp < 1e-6 {
                voice.amp = 0.;
                voice.hz = voice.target_hz;
                voice.re = 1.;
                voice.im = 0.;
                voice.step_hz = -1.;
                continue;
            }
            voice.hz += self.bloom_mix * (voice.target_hz - voice.hz);
            if (voice.hz - voice.step_hz).abs() > 1e-2 {
                let (s, c) = (std::f32::consts::TAU * voice.hz / self.rate).sin_cos();
                voice.step_sin = s;
                voice.step_cos = c;
                voice.step_hz = voice.hz;
            }
            let (mut re, mut im) = (voice.re, voice.im);
            let next_re = re * voice.step_cos - im * voice.step_sin;
            let next_im = re * voice.step_sin + im * voice.step_cos;
            re = next_re;
            im = next_im;
            let inv = 1.5 - 0.5 * (re * re + im * im);
            voice.re = re * inv;
            voice.im = im * inv;
            if voice.stereo_quad == 0. {
                let sample = voice.im * voice.amp;
                bus[0] += sample;
                bus[1] += sample;
            } else {
                let main = voice.im * 0.85;
                let side = voice.re * voice.stereo_quad;
                bus[0] += (main + side) * voice.amp;
                bus[1] += (main - side) * voice.amp;
            }
        }
    }

    fn publish(&mut self) {
        self.row_number += 1;
        let mut dominant_hz = 0.0_f32;
        let mut dominant_score = 0.0_f32;
        let mut active_tracks = 0u8;
        let tracks = std::array::from_fn(|i| {
            let t = &self.memory.tracks[i];
            let mem = t.weight * self.release;
            let score = t.live.max(mem * 0.8);
            if t.hz > 0. && (t.live > 0.0003 || mem > 0.0005) {
                active_tracks = active_tracks.saturating_add(1);
                if score > dominant_score {
                    dominant_score = score;
                    dominant_hz = t.hz;
                }
            }
            Trace {
                hz: t.hz,
                level: t.live,
                memory: mem,
            }
        });
        let mut reply_activity = 0.0_f32;
        let mut active_grains = 0u8;
        for grain in &mut self.grains {
            if grain.length > 0 {
                active_grains = active_grains.saturating_add(1);
                if grain.reply_source_hz > 0. {
                    reply_activity = reply_activity.max((grain.meter * 4.5).clamp(0., 1.));
                }
            }
            grain.emit(&mut self.emissions);
        }
        let grains = std::mem::take(&mut self.emissions);
        let wet_bands = self.wet_meter.frame();
        let wet_level = (self.wet_peak * 2.6).clamp(0., 1.);
        self.wet_peak = 0.;
        let bloom_voice = self
            .bloom
            .iter()
            .map(|v| (v.amp * 14.0).clamp(0., 1.))
            .fold(0.0_f32, f32::max);
        let incoming_level = self
            .incoming
            .iter()
            .map(|n| (n.level * 4.0).clamp(0., 1.))
            .fold(0.0_f32, f32::max);
        let activity = Activity {
            tail: (self.release * 0.75 + wet_level * 0.25).clamp(0., 1.),
            clear: self.space.linger.activity(),
            bloom: bloom_voice.max(incoming_level * 0.55),
            melody: reply_activity,
            motion: (self.bounce.x.hypot(self.bounce.y) * wet_level.max(self.release * 0.5))
                .clamp(0., 1.),
            wet: wet_level,
            bounce_x: self.bounce.x,
            bounce_y: self.bounce.y,
            dominant_hz,
            active_tracks,
            active_grains,
            linked_peers: self.link.as_ref().map_or(0, link::Ear::active_peers),
        };
        self.history.force_push(Frame {
            decisions: std::mem::take(&mut self.phrase.decisions),
            number: self.row_number,
            wet: wet_bands,
            incoming: self.incoming,
            bloom: self.bloom.map(|voice| Heard {
                hz: voice.hz,
                level: voice.amp,
            }),
            tracks,
            grains,
            activity,
        });
    }

    pub fn tick(&mut self, input: [f32; 2], s: Settings) -> [f32; 2] {
        let input = input.map(|v| if v.is_finite() { v } else { 0. });
        self.clock += 1;
        if self.analyzer.push(input) {
            self.analyze(s);
        }
        if self.release > 0. {
            if self.cloud_in == 0 {
                self.cloud_in = self.launch_cloud(s);
            }
            if let Some(reply) = self
                .phrase
                .due(self.clock, &self.bounce, s.motion, &mut self.rng)
            {
                self.launch_reply(reply, s);
            }
        }
        self.cloud_in = self.cloud_in.saturating_sub(1);
        let mut grain_bus = [0.; 2];
        for grain in &mut self.grains {
            if grain.length != 0 {
                let tone = self.space.linger.gain(grain.hz);
                grain.add(&mut grain_bus, s.melody, tone);
            }
        }
        let mut excitation = std::array::from_fn(|i| {
            self.exc_low[i] += self.exc_low_coeff * (input[i] - self.exc_low[i]);
            self.exc_low[i] = crate::flush_tiny(self.exc_low[i]);
            let clean_input = input[i] - self.exc_low[i];
            0.23 * clean_input + 0.85 * grain_bus[i]
        });
        self.bloom_into(&mut excitation);
        let wash = self.space.tick(excitation, s.clear);
        let dry = std::array::from_fn(|i| 0.23 * (input[i] - self.exc_low[i]));
        let image_wash = self.image_space.tick(dry, 0.);
        self.wash_meter.push(image_wash);
        self.plot_in -= 1;
        if self.plot_in == 0 {
            self.plot.push(self.wash_meter.frame());
            self.plot_in = self.row_samples;
        }
        let wet = std::array::from_fn(|i| {
            let sample = wash[i] + 0.65 * grain_bus[i];
            self.wet_low[i] += self.wet_low_coeff * (sample - self.wet_low[i]);
            self.wet_low[i] = crate::flush_tiny(self.wet_low[i]);
            let high = sample - self.wet_low[i];
            high * (0.94 + 0.16 * self.treble_share)
                + self.wet_low[i] * (0.55 - 0.20 * self.treble_share)
        });
        if self.metering {
            self.wet_peak = self.wet_peak.max(wet[0].abs().max(wet[1].abs()));
            self.wet_meter.push(if self.mono_output {
                [(wet[0] + wet[1]) * 0.5; 2]
            } else {
                wet
            });
            self.row_in -= 1;
            if self.row_in == 0 {
                self.publish();
                self.row_in = self.row_samples;
            }
        }
        if s.mix == 0. {
            return input;
        }
        std::array::from_fn(|i| input[i] * (1. - s.mix) + wet[i] * s.mix)
    }

    pub fn tail_samples(&self, seconds: f32) -> u32 {
        // Grains can excite the network for one RT60 after release; allow a
        // further two RT60s for the last injection to fall below -120 dB.
        ((3. * seconds + 0.25) * self.rate).ceil() as u32
    }
}

fn heard_here(memory: &Memory) -> [Heard; crate::analysis::PEAKS] {
    let mut heard = [Heard::default(); crate::analysis::PEAKS];
    for track in memory
        .tracks
        .iter()
        .filter(|track| track.is_confirmed() && track.hz > 0. && track.live > 0.00015)
    {
        if let Some(slot) = heard.iter_mut().min_by(|a, b| a.level.total_cmp(&b.level)) {
            if track.live > slot.level {
                *slot = Heard {
                    hz: track.hz,
                    level: track.live,
                };
            }
        }
    }
    heard
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn melody_renders_source_overtones_above_its_fundamental_range() {
        let rate = 48000.;
        for overtone in [0., 0.45] {
            let mut engine = Engine::new(rate, Arc::new(History::new(ROWS)));
            for i in 0..60000 {
                let phase = TAU * 1200. * i as f32 / rate;
                let x = if i < 28800 {
                    0.24 * (phase.sin()
                        + overtone * (2. * phase).sin()
                        + 0.3 * (phase * 0.125).sin())
                } else {
                    0.
                };
                engine.tick(
                    [x; 2],
                    Settings {
                        melody: 0.,
                        ..Settings::default()
                    },
                );
            }
            let notes = engine.phrase.event(0).notes();
            assert_eq!(notes.len(), 1);
            engine.launch_reply(
                Reply {
                    event: 0,
                    multiple: 2.,
                    rest: false,
                },
                Settings {
                    melody: 1.,
                    ..Settings::default()
                },
            );
            let voice = &mut engine.grains[VOICES - 1];
            assert!((voice.hz - 1200.).abs() < 2.);
            let mut sums = [[0.; 2]; 2];
            let mut previous = 0.;
            let mut max_step = 0f32;
            let mut peak = 0f32;
            for i in 0..=voice.duration {
                let mut bus = [0.; 2];
                voice.add(&mut bus, 1., 1.);
                max_step = max_step.max((bus[0] - previous).abs());
                previous = bus[0];
                peak = peak.max(bus[0].abs());
                if (4800..14400).contains(&i) {
                    for (k, sum) in sums.iter_mut().enumerate() {
                        let (sin, cos) =
                            (TAU * voice.hz * (1 + k) as f32 * i as f32 / rate).sin_cos();
                        sum[0] += sin * bus[0];
                        sum[1] += cos * bus[0];
                    }
                }
            }
            let [fundamental, second] = sums.map(|s| s[0].hypot(s[1]));
            let ratio = second / fundamental;
            assert!(
                (ratio - overtone).abs() < 0.08,
                "second harmonic ratio {ratio}"
            );
            assert!(
                max_step < peak * (0.17 + overtone * 0.32),
                "step {max_step} peak {peak}"
            );
        }
    }

    #[test]
    fn visible_grain_pitches_match_rendered_harmonics() {
        let rate = 48000.;
        let history = Arc::new(History::new(ROWS));
        let mut e = Engine::new(rate, history.clone());
        let s = Settings {
            melody: 1.,
            motion: 1.,
            ..Settings::default()
        };
        for i in 0..48000 {
            let x = 0.24 * (TAU * 440. * i as f32 / rate).sin();
            e.tick([x, x], s);
        }
        for _ in 0..36000 {
            e.tick([0.; 2], s);
        }
        for step in [1., 2., 3.] {
            for g in &mut e.grains {
                g.length = 0;
                g.meter = 0.;
            }
            e.launch_reply(
                Reply {
                    event: 0,
                    multiple: step,
                    rest: false,
                },
                s,
            );
            let voice = e
                .grains
                .iter_mut()
                .rev()
                .find(|g| g.length > 0 && (g.hz - 440. * step).abs() < 7.)
                .unwrap();
            let marker_hz = voice.hz;
            let mut analyzer = Analyzer::new(rate);
            let mut measured = 0.;
            let mut loudest = 0.;
            while voice.length > 0 {
                let mut stereo = [0.; 2];
                voice.add(&mut stereo, 1., 1.);
                if analyzer.push(stereo) {
                    let peak = analyzer.peaks()[0];
                    if peak.level > loudest {
                        measured = peak.hz;
                        loudest = peak.level;
                    }
                }
            }
            let expected = 440. * step;
            while history.pop().is_some() {}
            e.publish();
            let marker = history
                .pop()
                .unwrap()
                .grains
                .into_iter()
                .find(|e| e.hz == marker_hz)
                .unwrap();
            assert!(
                marker.level > 0.01 && (marker.hz - measured).abs() < 4.,
                "step {step}: marker {} measured {measured}, level {}",
                marker.hz,
                marker.level
            );
            assert!(
                (measured - expected).abs() < 3.,
                "measured {measured}, expected {expected}"
            );
        }
    }
}

#[cfg(test)]
mod performance_tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn first_audible_reply_preserves_pitch_gaps_and_accents() {
        let rate = 48000.;
        let mut engine = Engine::new(rate, Arc::new(History::new(ROWS)));
        let s = Settings {
            melody: 1.,
            motion: 1.,
            mix: 1.,
            ..Default::default()
        };
        let mut heard = Vec::new();
        for i in 0..(rate * 3.6) as usize {
            let t = i as f32 / rate;
            let mut sample = 0.;
            for (at, hz, level) in [(0.10, 550., 0.22), (0.75, 330., 0.08), (1.40, 440., 0.16)] {
                let age = t - at;
                if (0.0..0.18).contains(&age) {
                    let envelope = (age / 0.012).min(1.) * ((0.18 - age) / 0.014).min(1.);
                    sample = level * envelope * (TAU * hz * age).sin();
                }
            }
            engine.tick([sample; 2], s);
            let lead = &engine.grains[VOICES - 1];
            if lead.length > 0 && lead.elapsed == 1 {
                let duration = lead.duration as f32 / rate;
                assert!((0.15..0.22).contains(&duration), "note gate {duration}");
                let peak = lead.audio[..lead.length]
                    .iter()
                    .fold(0f32, |p, x| p.max(x.abs()));
                heard.push((
                    t,
                    lead.hz,
                    peak * lead.gains[0].hypot(lead.gains[1]) * lead.tail_level / engine.release,
                ));
            }
        }
        assert!(heard.len() >= 3, "{heard:?}");
        assert!((1.95..2.25).contains(&heard[0].0), "{heard:?}");
        for ((_, hz, _), expected) in heard.iter().zip([550., 330., 440.]) {
            assert!((hz - expected).abs() < 5.);
        }
        assert!((heard[1].0 - heard[0].0 - 0.65).abs() < 0.025);
        assert!((heard[2].0 - heard[1].0 - 0.65).abs() < 0.025);
        assert!(
            (heard[1].2 / heard[0].2 - 0.08 / 0.22).abs() < 0.09,
            "{heard:?}"
        );
        assert!(
            (heard[2].2 / heard[0].2 - 0.16 / 0.22).abs() < 0.15,
            "{heard:?}"
        );
    }

    #[test]
    fn low_melody_replies_with_a_long_copy_and_high_ones_stay_short() {
        fn longest_reply(hz: f32) -> usize {
            let rate = 48000.;
            let mut engine = Engine::new(rate, Arc::new(History::new(ROWS)));
            engine.set_metering(false);
            let settings = Settings {
                melody: 1.,
                motion: 0.,
                mix: 1.,
                ..Settings::default()
            };
            for i in 0..(rate * 0.75) as usize {
                let x = 0.22 * (TAU * hz * i as f32 / rate).sin();
                engine.tick([x; 2], settings);
            }
            for _ in 0..(rate * 0.85) as usize {
                engine.tick([0.; 2], settings);
            }
            engine
                .grains
                .iter()
                .filter(|grain| grain.reply_source_hz > 0.)
                .map(|grain| grain.length)
                .max()
                .unwrap_or(0)
        }
        let low = longest_reply(340.);
        let high = longest_reply(1600.);
        assert!(low > 2000, "low copy length {low}");
        assert!(high < 400, "high table length {high}");
    }

    #[test]
    fn another_instances_pitches_bloom_here() {
        let rate = 48000.;
        let mut source = Engine::new(rate, Arc::new(History::new(ROWS)));
        let mut here = Engine::new(rate, Arc::new(History::new(ROWS)));
        source.link();
        here.link();
        source.set_metering(false);
        here.set_metering(true);
        let quiet = Settings {
            bloom: 0.,
            melody: 0.,
            motion: 0.,
            mix: 1.,
            decay: 6.,
            ..Settings::default()
        };
        let open = Settings { bloom: 1., ..quiet };
        let mut rest = 0f64;
        let mut bloom = 0f64;
        for i in 0..(rate * 0.9) as usize {
            let t = i as f32 / rate;
            let x = 0.28 * (TAU * 523.25 * t).sin();
            source.tick([x; 2], quiet);
            let y = here.tick([0.; 2], quiet);
            if t > 0.45 {
                rest += (y[0] as f64).powi(2) + (y[1] as f64).powi(2);
            }
        }
        let has_pitch = |notes: &[Heard]| {
            notes
                .iter()
                .any(|n| (n.hz - 523.25).abs() < 8. && n.level > 0.00012)
        };
        let mut received = false;
        while let Some(row) = here.history.pop() {
            received |= has_pitch(&row.incoming);
            assert!(!has_pitch(&row.bloom));
        }
        assert!(received);
        here.reset();
        for i in 0..(rate * 0.9) as usize {
            let t = i as f32 / rate;
            let x = 0.28 * (TAU * 523.25 * (t + 2.)).sin();
            source.tick([x; 2], quiet);
            let y = here.tick([0.; 2], open);
            if t > 0.45 {
                bloom += (y[0] as f64).powi(2) + (y[1] as f64).powi(2);
            }
        }
        assert!(std::iter::from_fn(|| here.history.pop())
            .any(|row| has_pitch(&row.incoming) && has_pitch(&row.bloom)));
        assert!(bloom > rest * 20. + 1e-6, "bloom {bloom} rest {rest}");
    }

    #[test]
    fn solo_bloom_adds_subtle_harmonic_shimmer_without_peers() {
        let rate = 48000.;
        let measure_octave = |bloom_amt: f32| {
            let history = Arc::new(History::new(ROWS));
            let mut engine = Engine::new(rate, history.clone());
            // Deliberately unlinked (solo instance, no peers).
            let settings = Settings {
                bloom: bloom_amt,
                melody: 0.,
                motion: 0.,
                mix: 1.,
                decay: 6.,
                ..Settings::default()
            };
            let mut oct_quad = [0f64; 2];
            let mut twelfth_quad = [0f64; 2];
            for i in 0..(rate * 1.1) as usize {
                let t = i as f32 / rate;
                let x = if t < 0.75 {
                    0.26 * (TAU * 440. * t).sin()
                } else {
                    0.
                };
                let y = engine.tick([x; 2], settings);
                assert!(y.iter().all(|s| s.is_finite() && s.abs() < 4.));
                if (0.35..0.95).contains(&t) {
                    let mono = (y[0] + y[1]) as f64 * 0.5;
                    let (s2, c2) = (TAU * 880. * t).sin_cos();
                    oct_quad[0] += mono * c2 as f64;
                    oct_quad[1] += mono * s2 as f64;
                    let (s3, c3) = (TAU * 1320. * t).sin_cos();
                    twelfth_quad[0] += mono * c3 as f64;
                    twelfth_quad[1] += mono * s3 as f64;
                }
            }
            let frames: Vec<_> = std::iter::from_fn(|| history.pop()).collect();
            let saw_oct = frames.iter().any(|f| {
                f.bloom
                    .iter()
                    .any(|b| (b.hz - 880.).abs() < 12. && b.level > 0.005)
            });
            let saw_twelfth = frames.iter().any(|f| {
                f.bloom
                    .iter()
                    .any(|b| (b.hz - 1320.).abs() < 16. && b.level > 0.002)
            });
            let max_act = frames
                .iter()
                .map(|f| f.activity.bloom)
                .fold(0.0_f32, f32::max);
            (
                oct_quad[0].hypot(oct_quad[1]),
                twelfth_quad[0].hypot(twelfth_quad[1]),
                saw_oct,
                saw_twelfth,
                max_act,
            )
        };

        let (oct_off, twelfth_off, saw_oct_off, saw_tw_off, act_off) = measure_octave(0.);
        let (oct_on, twelfth_on, saw_oct_on, saw_tw_on, act_on) = measure_octave(1.);

        assert!(!saw_oct_off && !saw_tw_off && act_off == 0.);
        assert!(saw_oct_on, "solo Bloom should synthesize 2f octave halo");
        assert!(saw_tw_on, "solo Bloom should synthesize 3f twelfth halo");
        assert!(act_on > 0.25, "solo Bloom activity too low: {act_on}");
        assert!(
            oct_on > oct_off * 10. + 0.5,
            "solo Bloom octave energy {oct_on} should exceed off {oct_off}"
        );
        assert!(
            twelfth_on > twelfth_off * 5. + 0.2,
            "solo Bloom twelfth energy {twelfth_on} should exceed off {twelfth_off}"
        );

        // Silence with Bloom at 100% must stay completely silent.
        let mut silent = Engine::new(rate, Arc::new(History::new(ROWS)));
        let open = Settings {
            bloom: 1.,
            mix: 1.,
            ..Settings::default()
        };
        for _ in 0..9600 {
            assert_eq!(silent.tick([0.; 2], open), [0.; 2]);
        }
    }

    #[test]
    fn shortening_decay_releases_an_already_sounding_long_reply() {
        let rate = 44100.;
        let mut e = Engine::new(rate, Arc::new(History::new(ROWS)));
        let mut s = Settings {
            decay: 60.,
            melody: 1.,
            ..Default::default()
        };
        for i in 0..4 * 44100 {
            let x = 0.2 * (TAU * 330. * i as f32 / rate).sin();
            e.tick([x; 2], s);
        }
        for _ in 0..44100 {
            e.tick([0.; 2], s);
        }
        let before = &e.grains[VOICES - 1];
        assert!(before.length > 0 && before.tail_level > 0.85 && before.duration > 3 * 44100);
        s.decay = 2.;
        for _ in 0..6000 {
            e.tick([0.; 2], s);
        }
        let fading = &e.grains[VOICES - 1];
        assert!(fading.length > 0 && fading.tail_level < 0.05);
        // Allow the final 135 ms cloud grain and the analysis window to drain.
        for _ in 0..(1.15 * rate) as usize {
            e.tick([0.; 2], s);
        }
        assert!(e.grains.iter().all(|g| g.length == 0));
    }

    #[test]
    fn release_uses_longer_softer_grains_and_decay_sets_the_transition() {
        let rate = 48000.;
        let mut e = Engine::new(rate, Arc::new(History::new(ROWS)));
        for i in 0..48000 {
            let x = 0.3 * (TAU * 330. * i as f32 / rate).sin();
            e.tick([x; 2], Settings::default());
        }
        for _ in 0..48000 {
            e.tick([0.; 2], Settings::default());
        }
        let track = e
            .memory
            .tracks
            .iter()
            .find(|t| (t.hz - 330.).abs() < 3.)
            .unwrap();
        assert!(track.texture_age(3.) > track.texture_age(30.));
        let mut grain = Grain::new(rate);
        grain.cloud(track, 0., 0., 1., 0.);
        let early = 1. / grain.inverse_attack;
        let short = grain.length;
        grain.cloud(track, 1., 0., 1., 0.);
        assert!(grain.length > short * 2);
        assert!(1. / grain.inverse_attack > 8. * early);
        assert!(grain.audio[..grain.length].iter().any(|x| x.abs() > 0.02));
    }

    fn sine(engine: &mut Engine, hz: f32, seconds: f32, settings: Settings) {
        let n = (engine.rate * seconds) as usize;
        for i in 0..n {
            let x = 0.28 * (TAU * hz * i as f32 / engine.rate).sin();
            engine.tick([x; 2], settings);
        }
    }

    fn silence(engine: &mut Engine, seconds: f32, settings: Settings) {
        for _ in 0..(engine.rate * seconds) as usize {
            engine.tick([0.; 2], settings);
        }
    }

    fn phrase_notes(engine: &Engine) -> Vec<f32> {
        (0..engine.phrase.len())
            .map(|i| engine.phrase.event(i).notes()[0].hz)
            .collect()
    }

    fn melody(decay: f32) -> Settings {
        Settings {
            melody: 1.,
            motion: 0.,
            mix: 1.,
            decay,
            ..Settings::default()
        }
    }

    #[test]
    fn a_lit_low_streak_holds_the_lane_until_it_breaks_or_the_cap() {
        let rate = 48000.;
        let mut held = Engine::new(rate, Arc::new(History::new(ROWS)));
        held.set_metering(false);
        let long = melody(8.);
        sine(&mut held, 340., 0.40, long);
        assert!(held.wash_rows(340.) >= 2, "solid {}", held.wash_rows(340.));
        sine(&mut held, 460., 0.25, long);
        silence(&mut held, 0.7, long);
        let notes = phrase_notes(&held);
        assert!(
            notes.iter().any(|hz| (hz - 340.).abs() < 8.),
            "missing low note {notes:?}"
        );
        assert!(
            notes.iter().all(|hz| (hz - 460.).abs() > 8.),
            "460 replaced a lit streak {notes:?}"
        );

        let mut released = Engine::new(rate, Arc::new(History::new(ROWS)));
        released.set_metering(false);
        let long = melody(8.);
        sine(&mut released, 340., 0.75, long);
        assert!(
            released.wash_rows(340.) >= 4,
            "cap still lit {}",
            released.wash_rows(340.)
        );
        sine(&mut released, 460., 0.25, long);
        silence(&mut released, 0.7, long);
        let notes = phrase_notes(&released);
        assert!(
            notes.iter().any(|hz| (hz - 460.).abs() < 12.),
            "cap should release {notes:?}"
        );

        let mut broken = Engine::new(rate, Arc::new(History::new(ROWS)));
        broken.set_metering(false);
        let short = melody(0.22);
        sine(&mut broken, 340., 0.20, short);
        assert!(
            broken.wash_rows(340.) >= 2,
            "no streak {}",
            broken.wash_rows(340.)
        );
        silence(&mut broken, 0.26, short);
        assert!(
            broken.wash_rows(340.) < 2,
            "column still lit {}",
            broken.wash_rows(340.)
        );
        sine(&mut broken, 460., 0.25, short);
        silence(&mut broken, 0.7, short);
        let notes = phrase_notes(&broken);
        assert!(
            notes.iter().any(|hz| (hz - 340.).abs() < 12.)
                && notes.iter().any(|hz| (hz - 460.).abs() < 12.),
            "broken column {notes:?}"
        );
    }

    #[test]
    fn a_short_high_column_allows_a_nearby_jump() {
        let mut engine = Engine::new(48000., Arc::new(History::new(ROWS)));
        engine.set_metering(false);
        let settings = melody(0.08);
        sine(&mut engine, 1750., 0.10, settings);
        silence(&mut engine, 0.14, settings);
        assert!(
            engine.wash_rows(1750.) < 2,
            "high column {}",
            engine.wash_rows(1750.)
        );
        sine(&mut engine, 1100., 0.22, settings);
        silence(&mut engine, 0.7, settings);
        let notes = phrase_notes(&engine);
        assert!(
            notes.iter().any(|hz| (hz - 1750.).abs() < 25.)
                && notes.iter().any(|hz| (hz - 1100.).abs() < 25.),
            "{notes:?}"
        );
    }
}
