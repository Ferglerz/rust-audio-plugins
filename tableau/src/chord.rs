//! Control-rate chord measurements. Track keys separately from allocation:
//! mono priority and voice stealing can leave a held key without a voice.
use crate::{
    engine::AUDITION,
    modulation::AmpRouting,
    patch::{seconds, ADSR, AMP_LINK, AUX, LINK_ADSR, N},
    performance::Key,
    voice::{Envelope, Voice},
};

#[derive(Clone, Copy, PartialEq)]
enum State {
    Down,
    Pedal,
    Release,
}

struct Note {
    key: Key,
    state: State,
    voice: Option<(usize, u64)>,
    envelopes: [Envelope; 4],
    gate: f32,
}

impl Note {
    fn release(&mut self) {
        self.state = State::Release;
        for env in &mut self.envelopes {
            env.release();
        }
    }
}

/// Distinct sounding pitches before the size and span modulators are capped.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bracket {
    pub low: u8,
    pub high: u8,
    /// Last multi-note count stays with the bracket while it fades out.
    pub count: u8,
    /// The keyboard readouts also need single notes and silence.
    pub sounding: u8,
    pub opacity: f32,
}

pub struct Chord {
    notes: Vec<Note>,
    values: [f32; 2],
    pub bracket: Bracket,
}

impl Default for Chord {
    fn default() -> Self {
        Self {
            notes: Vec::with_capacity(256),
            values: [0.; 2],
            bracket: Bracket::default(),
        }
    }
}

impl Chord {
    pub fn reset(&mut self) {
        self.notes.clear();
        self.values = [0.; 2];
        self.bracket = Bracket::default();
    }

    pub fn holds(&self, channel: u8, pitch: u8, id: Option<i32>) -> bool {
        self.notes
            .iter()
            .any(|n| n.state == State::Down && n.key.matches(channel, pitch, id))
    }

    pub fn press(&mut self, key: Key) {
        // Fixed audio-thread budget. Prefer dropping a tail over a held key.
        if self.notes.len() == self.notes.capacity() {
            let i = self
                .notes
                .iter()
                .position(|n| n.state == State::Release)
                .unwrap_or(0);
            self.notes.remove(i);
        }
        self.notes.push(Note {
            key,
            state: State::Down,
            voice: None,
            envelopes: [Envelope::default(); 4],
            gate: 0.,
        });
    }

    pub fn assign(&mut self, key: Key, slot: usize, age: u64) {
        if let Some(n) = self
            .notes
            .iter_mut()
            .rev()
            .find(|n| n.key == key && n.state == State::Down)
        {
            n.voice = Some((slot, age));
        }
    }

    pub fn lift(&mut self, channel: u8, pitch: u8, id: Option<i32>, pedal: bool, choke: bool) {
        self.notes.retain_mut(|n| {
            if n.key.matches(channel, pitch, id) {
                if choke {
                    return false;
                }
                if n.state == State::Down {
                    if pedal {
                        n.state = State::Pedal;
                    } else {
                        n.release();
                    }
                }
            }
            true
        });
    }

    pub fn controller(&mut self, channel: u8, master: bool, cc: u8, pedal: impl Fn(u8) -> bool) {
        self.notes.retain_mut(|n| {
            let ch = n.key.channel;
            if ch == channel || (master && ch < AUDITION) {
                if cc == 120 {
                    return false;
                }
                if cc == 123 && n.state == State::Down {
                    n.state = State::Pedal;
                }
                if n.state == State::Pedal && !pedal(ch) {
                    n.release();
                }
            }
            true
        });
    }

    pub fn advance(
        &mut self,
        voices: &[Voice],
        right: Option<&[Voice]>,
        routing: AmpRouting,
        bypass: [bool; 4],
        knobs: &[f32; N],
        dt: f32,
    ) -> [f32; 2] {
        if self.notes.is_empty() && self.values == [0.; 2] && self.bracket.opacity == 0. {
            return self.values;
        }
        let mut weights = [0f32; 128];
        let mut pitches = 0u128;
        let level = |env: [Envelope; 4], gate, feed: f32| {
            let mut levels = routing.levels(env.map(|e| e.level), gate);
            for (i, off) in bypass.iter().enumerate() {
                if *off {
                    levels[i] = 0.;
                }
            }
            if feed <= 0. {
                levels[3] = 0.;
            }
            levels.into_iter().fold(0., f32::max)
        };

        // Use the actual contours (including modulation) while a voice exists.
        // Preserve their last state when another note takes its slot.
        let mut fallback = None;
        self.notes.retain_mut(|n| {
            let mut weight = 0f32;
            let mut sounding = false;
            if let Some((slot, age)) = n.voice {
                for v in [Some(&voices[slot]), right.map(|r| &r[slot])]
                    .into_iter()
                    .flatten()
                {
                    if v.active && v.age == age {
                        let w = level(v.envelopes, v.amp_gate, v.values[AUX]);
                        if !sounding || w > weight {
                            n.envelopes = v.envelopes;
                            n.gate = v.amp_gate;
                            weight = w;
                        }
                        sounding = true;
                    }
                }
            }
            if !sounding {
                // A finished release is silent. If the slot was reassigned
                // mid-release, continue the stored contour independently.
                if n.state == State::Release
                    && n.voice.is_some_and(|(slot, age)| voices[slot].age == age)
                {
                    return false;
                }
                n.voice = None;
                let speed = fallback.get_or_insert_with(|| {
                    crate::voice::contour_speeds(knobs, dt)
                });
                let step = if n.state == State::Release { -dt } else { dt };
                n.gate = (n.gate + 1000. * step).clamp(0., 1.);
                let mut alive = false;
                for (i, env) in n.envelopes.iter_mut().enumerate() {
                    alive |= env.advance(i, speed, knobs, dt);
                }
                if !alive && n.gate == 0. {
                    return false;
                }
                weight = level(n.envelopes, n.gate, knobs[AUX]);
            }
            if weight > 0. {
                let pitch = n.key.note as usize;
                pitches |= 1u128 << pitch;
                weights[pitch] = weights[pitch].max(weight);
            }
            true
        });

        let [size, span] = measure(&weights, pitches);
        let count = pitches.count_ones() as u8;
        self.bracket.sounding = count;
        // Keep the last two endpoints in place as the bracket fades away.
        let opacity = if count >= 2 {
            self.bracket.low = pitches.trailing_zeros() as u8;
            self.bracket.high = 127 - pitches.leading_zeros() as u8;
            self.bracket.count = count;
            size / count as f32
        } else {
            0.
        };
        let target = [(size / 8.).min(1.), (span / 48.).min(1.), opacity];
        let mut rates = [None; 2];
        for (v, x) in self
            .values
            .iter_mut()
            .chain([&mut self.bracket.opacity])
            .zip(target)
        {
            if (x - *v).abs() < 1e-5 {
                *v = x;
                continue;
            }
            // Average in seconds, not the logarithmic knob domain. Reach
            // 99% of a step in the corresponding attack or release time.
            let release = usize::from(x < *v);
            let rate = rates[release].get_or_insert_with(|| {
                let stage = 3 * release;
                let mean = ADSR.iter().map(|a| seconds(knobs[a + stage])).sum::<f32>() * 0.25;
                let mean = mean + (seconds(knobs[LINK_ADSR + stage]) - mean) * knobs[AMP_LINK];
                1. - (-4.60517 * dt / mean).exp()
            });
            *v += (x - *v) * *rate;
        }
        self.values
    }
}

// Walk inward from the weaker edge. Its weight is the shared height of
// the next gap. Keep the strongest pitch seen on each side as we go.
fn measure(weights: &[f32; 128], mut pitches: u128) -> [f32; 2] {
    if pitches == 0 {
        return [0.; 2];
    }
    let mut lo = pitches.trailing_zeros() as usize;
    let mut hi = 127 - pitches.leading_zeros() as usize;
    let (mut left, mut right) = (weights[lo], weights[hi]);
    let (mut size, mut span) = (0., 0.);
    while lo < hi {
        if left <= right {
            size += weights[lo];
            pitches &= pitches - 1;
            let next = pitches.trailing_zeros() as usize;
            span += (next - lo) as f32 * left;
            lo = next;
            left = left.max(weights[lo]);
        } else {
            size += weights[hi];
            pitches ^= 1u128 << hi;
            let next = 127 - pitches.leading_zeros() as usize;
            span += (hi - next) as f32 * right;
            hi = next;
            right = right.max(weights[hi]);
        }
    }
    [size + weights[lo], span]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weighted_span_tracks_the_strongest_pitch_on_each_side() {
        let mut weights = [0.; 128];
        let pitches = [0, 24, 35, 64, 91, 127];
        let bits = pitches.iter().fold(0u128, |mask, &p| mask | 1u128 << p);
        for mut combination in 0..4usize.pow(6) {
            for &pitch in &pitches {
                weights[pitch] = (combination % 4) as f32 / 4.;
                combination /= 4;
            }
            let expected: f32 = pitches
                .windows(2)
                .map(|pair| {
                    let peak = |slice: &[f32]| slice.iter().copied().fold(0., f32::max);
                    let (a, b) = weights.split_at(pair[1]);
                    (pair[1] - pair[0]) as f32 * peak(a).min(peak(b))
                })
                .sum();
            assert_eq!(measure(&weights, bits), [weights.iter().sum(), expected]);
        }
    }

    #[test]
    fn chord_bracket_retains_the_full_count_and_range_beyond_the_modulator_limits() {
        let mut chord = Chord::default();
        let mut knobs = [0.; N];
        for a in ADSR {
            knobs[a + 2] = 1.;
        }
        let step =
            |c: &mut Chord| c.advance(&[], None, AmpRouting::default(), [false; 4], &knobs, 0.01);
        for note in [24, 24] {
            chord.press(Key {
                note,
                ..Default::default()
            });
            step(&mut chord);
            assert_eq!(chord.bracket.opacity, 0.);
            assert_eq!(chord.bracket.sounding, 1);
        }
        for note in [40, 43, 52, 55, 60, 64, 67, 72, 88] {
            chord.press(Key {
                note,
                ..Default::default()
            });
        }
        assert_eq!(step(&mut chord), [1., 1.]);
        assert_eq!(
            chord.bracket,
            Bracket {
                low: 24,
                high: 88,
                count: 10,
                sounding: 10,
                opacity: 1.
            }
        );
        chord.reset();
        assert_eq!(chord.bracket, Bracket::default());
    }

    #[test]
    fn weighted_chord_smoothing_uses_mean_stage_times_in_seconds() {
        let mut chord = Chord::default();
        let mut knobs = [0.; N];
        for (i, a) in ADSR.into_iter().enumerate() {
            knobs[a] = if i < 2 { 0. } else { 0.5 };
            knobs[a + 2] = 1.;
            knobs[a + 3] = if i < 2 { 0.25 } else { 0.75 };
        }
        for pitch in [48, 72] {
            chord.press(Key {
                note: pitch,
                ..Default::default()
            });
        }
        let dt = 0.001;
        let step = |chord: &mut Chord, off| {
            chord.advance(&[], None, AmpRouting::default(), [off; 4], &knobs, dt)
        };
        // Two attacks of 2 ms and two of 128 ms. The fastest is halfway up.
        let up = step(&mut chord, false);
        let rise = 1. - 0.01f32.powf(dt / 0.065);
        assert_eq!(
            (chord.bracket.low, chord.bracket.high, chord.bracket.count),
            (48, 72, 2)
        );
        assert!((chord.bracket.opacity - 0.5 * rise).abs() < 1e-6);
        assert!((up[0] - 0.125 * rise).abs() < 1e-6);
        assert!((up[1] - 0.25 * rise).abs() < 1e-6);
        // Muting all contributors isolates the release smoother.
        let prev = chord.bracket;
        let down = step(&mut chord, true);
        assert_eq!(chord.bracket.count, prev.count);
        assert_eq!(chord.bracket.sounding, 0);
        assert!((chord.bracket.opacity - prev.opacity * 0.01f32.powf(dt / 0.52)).abs() < 1e-6);
        for i in 0..2 {
            assert!((down[i] - up[i] * 0.01f32.powf(dt / 0.52)).abs() < 1e-6);
        }
    }
}
