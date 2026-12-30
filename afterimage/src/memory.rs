use crate::{
    analysis::{Analyzer, Peak, PEAKS},
    params::Focus,
};
use pleasant_dsp::filters::{BiquadCoefficients, BiquadKind, TransposedDirectForm2};

pub const TRACKS: usize = 12;
pub const ATTACK_SECONDS: f32 = 0.080;

pub fn nearby(a: f32, b: f32) -> bool {
    (a - b).abs() <= 4.0_f32.max(b * 0.033)
}

pub struct Track {
    pub hz: f32,
    pub live: f32,
    pub average: f32,
    fast: f32,
    slow: f32,
    agreement: f32,
    age: f32,
    since_onset: f32,
    consecutive: u8,
    confirmed: bool,
    trough: f32,
    crest: f32,
    pub weight: f32,
    attack: Vec<f32>,
    attack_len: usize,
    edge_samples: usize,
    channel: usize,
    clip: Vec<f32>,
    write: usize,
    len: usize,
    filter: TransposedDirectForm2,
}
impl Track {
    fn new(rate: f32) -> Self {
        Self {
            hz: 0.,
            live: 0.,
            average: 0.,
            fast: 0.,
            slow: 0.,
            agreement: 0.,
            age: 0.,
            since_onset: 0.,
            consecutive: 0,
            confirmed: false,
            trough: 0.,
            crest: 0.,
            weight: 0.,
            attack: vec![0.; (rate * ATTACK_SECONDS).ceil() as usize],
            attack_len: 0,
            edge_samples: (rate * 0.005).round().max(1.) as usize,
            channel: 0,
            clip: vec![0.; (rate * crate::phrase::COPY_SECONDS).ceil() as usize],
            write: 0,
            len: 0,
            filter: Default::default(),
        }
    }
    pub fn attack(&self) -> &[f32] {
        &self.attack[..self.attack_len]
    }

    pub fn is_confirmed(&self) -> bool {
        self.confirmed
    }

    pub fn texture_age(&self, decay: f32) -> f32 {
        // A sustained note slowly sheds its attack. A released pitch blooms sooner.
        let t = (self.age + 0.22 * self.since_onset) / (0.12 * decay).max(0.2);
        t.clamp(0., 1.)
    }

    pub fn cloud_clip(&self, out: &mut [f32], age: f32, offset: f32) -> usize {
        let age = age * age * (3. - 2. * age);
        let short = (self.attack_len as f32 * 0.72).round() as usize;
        let length = (short as f32 + age * (self.len as f32 - short as f32)).round() as usize;
        let length = length.min(out.len());
        let oldest = (self.write + self.clip.len() - self.len) % self.clip.len();
        let skip = (self.len.saturating_sub(length) as f32 * offset) as usize;
        let mut source = (oldest + skip) % self.clip.len();
        for (i, dest) in out[..length].iter_mut().enumerate() {
            let onset = self.attack().get(i).copied().unwrap_or(0.);
            let fade =
                (self.attack_len.saturating_sub(i) as f32 / self.edge_samples as f32).min(1.);
            *dest = onset * fade * (1. - age) + self.clip[source] * age;
            source += 1;
            if source == self.clip.len() {
                source = 0;
            }
        }
        length
    }

    pub fn copy_body(&self, out: &mut [f32]) -> usize {
        let length = self.len.min(out.len());
        if length == 0 {
            return 0;
        }
        let oldest = (self.write + self.clip.len() - self.len) % self.clip.len();
        let skip = self.len.saturating_sub(length);
        let mut source = (oldest + skip) % self.clip.len();
        for dest in &mut out[..length] {
            *dest = self.clip[source];
            source += 1;
            if source == self.clip.len() {
                source = 0;
            }
        }
        length
    }
    fn capture(&mut self, analyzer: &Analyzer, peak: Peak, fresh: bool) {
        let coefficients = BiquadCoefficients::design(
            BiquadKind::BandPass,
            peak.hz as f64,
            0.,
            4.0,
            analyzer.rate as f64,
        );
        let count = if fresh {
            3 * analyzer.hop
        } else {
            analyzer.hop
        };
        // Ease between stereo channels when their measured peak powers trade places.
        if fresh {
            self.channel = peak.channel;
        }
        for (i, input) in analyzer.recent(count).enumerate() {
            let sample = if self.channel == peak.channel {
                input[peak.channel]
            } else {
                let blend = ((i + 1) as f32 / self.edge_samples.min(count) as f32).min(1.);
                input[self.channel] + blend * (input[peak.channel] - input[self.channel])
            };
            self.clip[self.write] = self.filter.process(sample as f64, coefficients) as f32;
            if self.attack_len < self.attack.len() {
                self.attack[self.attack_len] = self.clip[self.write];
                self.attack_len += 1;
            }
            self.write += 1;
            if self.write == self.clip.len() {
                self.write = 0;
            }
        }
        self.channel = peak.channel;
        self.len = self.clip.len().min(self.len + count);
    }
}

pub struct Memory {
    pub tracks: [Track; TRACKS],
    average_mix: f32,
    short_release: f32,
    long_release: f32,
    attack: f32,
    dt: f32,
    strongest: f32,
}
impl Memory {
    pub fn new(rate: f32, hop: usize) -> Self {
        let dt = hop as f32 / rate;
        let coefficient = |seconds| pleasant_dsp::envelope::coefficient(seconds, dt as f64) as f32;
        Self {
            tracks: std::array::from_fn(|_| Track::new(rate)),
            average_mix: 1. - coefficient(0.045),
            short_release: coefficient(0.350),
            long_release: coefficient(8.),
            attack: 1. - coefficient(0.45),
            dt,
            strongest: 0.,
        }
    }
    pub fn reset(&mut self) {
        self.strongest = 0.;
        for t in &mut self.tracks {
            t.hz = 0.;
            t.weight = 0.;
            t.live = 0.;
            t.average = 0.;
            t.fast = 0.;
            t.slow = 0.;
            t.agreement = 0.;
            t.age = 0.;
            t.since_onset = 0.;
            t.consecutive = 0;
            t.confirmed = false;
            t.trough = 0.;
            t.crest = 0.;
            t.attack_len = 0;
            t.channel = 0;
            t.write = 0;
            t.len = 0;
            t.filter.reset();
        }
    }

    pub fn reply_focus(&self, hz: f32) -> f32 {
        if self.strongest == 0. {
            return 1.;
        }
        self.tracks
            .iter()
            .filter(|t| nearby(t.hz, hz))
            .map(|t| t.agreement)
            .fold(0., f32::max)
    }

    pub fn settled_pitches(&self, strongest: f32) -> [f32; PEAKS] {
        let mut pitches = [0.; PEAKS];
        for (slot, t) in pitches.iter_mut().zip(self.tracks.iter().filter(|t| {
            t.live > 0.00012 && t.live >= strongest * 0.1 && t.consecutive as f32 * self.dt >= 0.065
        })) {
            *slot = t.hz;
        }
        pitches
    }

    pub fn update(
        &mut self,
        peaks: &[Peak; PEAKS],
        analyzer: &Analyzer,
        focus: Focus,
    ) -> [f32; PEAKS] {
        let (min_hops, onset_gate, vibrato_ratio) = match focus {
            Focus::Lead => (3u8, 0.16, 0.048),
            Focus::Poly => (2u8, 0.08, 0.036),
            Focus::Full => (2u8, 0.04, 0.036),
        };
        self.strongest = peaks[0].level;
        let mut onsets = [0.; PEAKS];
        for t in &mut self.tracks {
            t.live = 0.;
            t.age += self.dt;
            t.since_onset += self.dt;
        }
        for (i, &p) in peaks.iter().take_while(|p| p.level > 0.).enumerate() {
            // Reserve already matched voices for close notes in the same frame.
            // Recently live tracks tolerate wider vibrato in Lead mode so vocal pitch
            // motion stays on one track instead of fracturing into micro-pitches.
            let matched = self.tracks.iter().position(|t| {
                t.live == 0.
                    && t.hz > 0.
                    && if t.age <= 2.5 * self.dt {
                        (t.hz - p.hz).abs() <= 5.0_f32.max(p.hz * vibrato_ratio)
                    } else {
                        nearby(t.hz, p.hz)
                    }
            });
            let Some(index) = matched.or_else(|| {
                self.tracks
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| t.live == 0.)
                    .min_by(|(_, a), (_, b)| a.weight.total_cmp(&b.weight))
                    .map(|(index, _)| index)
            }) else {
                continue;
            };
            let t = &mut self.tracks[index];
            let fresh = matched.is_none() || t.age > 0.095;
            if matched.is_none() {
                t.fast = 0.;
                t.slow = 0.;
                t.agreement = 0.;
            }
            if matched.is_none() || t.age > 1.5 * self.dt {
                t.consecutive = 0;
            }
            let pitch_stable = fresh || (p.hz - t.hz).abs() <= 5.0_f32.max(t.hz * 0.028);
            if !t.confirmed && !pitch_stable {
                t.consecutive = 1;
                t.hz = p.hz;
            } else {
                t.consecutive = t.consecutive.saturating_add(1);
            }
            if fresh {
                t.since_onset = 0.;
                t.average = p.level;
                t.confirmed = false;
                t.attack_len = 0;
                t.write = 0;
                t.len = 0;
                t.filter.reset();
                t.hz = p.hz;
                t.trough = t.average;
                t.crest = t.average;
            } else {
                t.hz += 0.35 * (p.hz - t.hz);
            }
            t.average += self.average_mix * (p.level - t.average);
            t.trough = t.trough.min(t.average);
            // Require a fall and a renewed attack. The first attack of a held
            // tone routinely takes several FFT hops to reach its full level.
            let swell = t.since_onset > 0.125
                && t.trough < 0.48 * t.crest
                && t.average > 2.1 * t.trough
                && t.average > 0.5 * t.crest;
            if (!t.confirmed && t.consecutive >= min_hops) || (t.confirmed && swell) {
                t.confirmed = true;
                if swell {
                    t.attack_len = 0;
                }
                if t.average >= self.strongest * onset_gate {
                    onsets[i] = t.hz;
                }
                t.since_onset = 0.;
                t.trough = t.average;
                t.crest = t.average;
            }
            if t.average >= t.crest {
                t.crest = t.average;
                t.trough = t.average;
            }
            t.age = 0.;
            t.live = p.level;
            t.capture(analyzer, p, fresh);
        }
        for t in &mut self.tracks {
            if t.hz == 0. {
                continue;
            }
            t.fast = (t.fast * self.short_release).max(t.live);
            t.slow *= self.long_release;
            t.slow += self.attack * (t.live - t.slow).max(0.);
            if peaks[0].level > 0. {
                let target = t.live / self.strongest;
                let factor = if t.live > 0. { 0.35 } else { self.average_mix };
                t.agreement += factor * (target - t.agreement);
            }
            t.weight = if t.confirmed {
                let env = 0.72 * t.fast + 0.28 * t.slow;
                let balance = match focus {
                    Focus::Lead => 0.005 + 0.995 * t.agreement,
                    Focus::Poly => 0.18 + 0.82 * t.agreement.sqrt(),
                    Focus::Full => 0.28 + 0.72 * t.agreement.sqrt(),
                };
                env * balance
            } else {
                0.
            };
        }
        onsets
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloud_blend_fades_through_the_end_of_the_saved_attack() {
        let mut track = Track::new(48000.);
        track.attack.fill(1.);
        track.attack_len = track.attack.len();
        track.len = track.clip.len();
        let mut samples = vec![0.; track.len];
        let length = track.cloud_clip(&mut samples, 0.5, 0.);
        assert!(length > track.attack_len);
        assert!(samples[0] > 0.4);
        assert!(samples[..length]
            .windows(2)
            .all(|pair| (pair[1] - pair[0]).abs() < 0.003));
    }
}
