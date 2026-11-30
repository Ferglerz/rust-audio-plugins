use crate::{
    analysis::PEAKS,
    memory::{nearby, Memory, Track},
};
use std::f32::consts::{PI, TAU};

pub struct Random(u32);
impl Default for Random {
    fn default() -> Self {
        Self(0x7d1319ac)
    }
}
impl Random {
    pub fn unit(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / 16777216.
    }
}

pub struct Bounce {
    pub x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    pub bias: f32,
    collisions: u64,
}
impl Default for Bounce {
    fn default() -> Self {
        Self {
            x: -0.28,
            y: 0.31,
            dx: 0.8,
            dy: 0.6,
            bias: 0.5,
            collisions: 0,
        }
    }
}
impl Bounce {
    pub fn advance(&mut self, dt: f32, motion: f32, rng: &mut Random) {
        let step = dt * (0.22 + 1.9 * motion);
        self.x += self.dx * step;
        self.y += self.dy * step;
        let rr = self.x * self.x + self.y * self.y;
        if rr < 1. {
            return;
        }
        let inv = 1. / rr.sqrt();
        let (nx, ny) = (self.x * inv, self.y * inv);
        self.x = 0.998 * nx;
        self.y = 0.998 * ny;
        // Reflect about the wall normal, then perturb the inward angle.
        let incidence = (self.dx * ny - self.dy * nx).clamp(-1., 1.).asin();
        let angle = (incidence + (rng.unit() - 0.5) * motion * 0.85).clamp(-1.3, 1.3);
        let (s, c) = angle.sin_cos();
        self.dx = -nx * c + ny * s;
        self.dy = -ny * c - nx * s;
        self.collisions += 1;
        self.bias = (ny.atan2(nx) + PI) / TAU;
    }
}

const EVENTS: usize = 16;
pub const PARTIALS: usize = 6;
pub const MELODY_RANGE: std::ops::RangeInclusive<f32> = 300.0..=2000.0;

#[derive(Clone, Copy, Default)]
pub struct Note {
    pub hz: f32,
    pub accent: f32,
    pub gate: u64,
    tracking: bool,
    pub harmonics: [f32; PARTIALS - 1],
}
impl Note {
    fn capture(&mut self, track: &Track, memory: &Memory) {
        if track.live > 0. && track.average >= 0.75 * self.accent {
            self.hz = track.hz.clamp(*MELODY_RANGE.start(), *MELODY_RANGE.end());
            for (i, harmonic) in self.harmonics.iter_mut().enumerate() {
                let hz = self.hz * (i + 2) as f32;
                let level = memory
                    .tracks
                    .iter()
                    .filter(|t| (t.hz - hz).abs() < hz * 0.02)
                    .map(|t| t.live)
                    .fold(0., f32::max);
                *harmonic += 0.4 * ((level / track.live).min(1.) - *harmonic);
            }
        }
        self.accent = self.accent.max(track.average);
    }
}

pub struct Event {
    pub sample: u64,
    notes: [Note; PEAKS],
    count: usize,
}
impl Event {
    pub fn notes(&self) -> &[Note] {
        &self.notes[..self.count]
    }
    fn new() -> Self {
        Self {
            sample: 0,
            notes: [Note::default(); PEAKS],
            count: 0,
        }
    }
    fn add(&mut self, hz: f32) {
        if self.count == PEAKS || self.notes().iter().any(|n| nearby(n.hz, hz)) {
            return;
        }
        let n = &mut self.notes[self.count];
        *n = Note {
            hz,
            tracking: true,
            ..Note::default()
        };
        self.count += 1;
    }
}
struct Bank {
    events: [Event; EVENTS],
    count: usize,
}
impl Bank {
    fn new() -> Self {
        Self {
            events: std::array::from_fn(|_| Event::new()),
            count: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variation {
    None,
    Lift,
    Stretch,
    Rest,
    Neighbor,
}
#[derive(Clone, Copy)]
pub struct Reply {
    pub event: usize,
    pub multiple: f32,
    pub rest: bool,
}

pub struct Phrase {
    rate: f32,
    capture: Box<Bank>,
    playback: Box<Bank>,
    last_sound: u64,
    end_gap: u64,
    next_sample: u64,
    cursor: usize,
    pass: usize,
    collision: u64,
    change_at: usize,
    change: Variation,
}
impl Phrase {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            capture: Box::new(Bank::new()),
            playback: Box::new(Bank::new()),
            last_sound: 0,
            end_gap: 0,
            next_sample: u64::MAX,
            cursor: 0,
            pass: 0,
            collision: 0,
            change_at: 0,
            change: Variation::None,
        }
    }
    pub fn reset(&mut self) {
        self.capture.count = 0;
        self.playback.count = 0;
        self.last_sound = 0;
        self.next_sample = u64::MAX;
        self.cursor = 0;
        self.pass = 0;
        self.change = Variation::None;
        self.collision = 0;
    }
    fn close(&mut self, clock: u64) {
        self.end_gap = (clock - self.capture.events[self.capture.count - 1].sample)
            .max((self.rate * 0.25) as u64);
        std::mem::swap(&mut self.capture, &mut self.playback);
        self.capture.count = 0;
        self.next_sample = clock;
        self.cursor = 0;
        self.pass = 0;
        self.change = Variation::None;
    }
    pub fn observe(&mut self, clock: u64, onsets: [f32; PEAKS], memory: &Memory) {
        let onsets = onsets.map(|hz| if MELODY_RANGE.contains(&hz) { hz } else { 0. });
        let has_onset = onsets.iter().any(|&f| f > 0.);
        let merge_samples = (self.rate * 0.060) as u64;
        let last_age = self
            .capture
            .count
            .checked_sub(1)
            .map(|i| clock - self.capture.events[i].sample);
        let new_event = has_onset && last_age.is_none_or(|age| age >= merge_samples);
        if self.capture.count == EVENTS
            && (new_event || last_age.unwrap() >= (self.rate * 0.10) as u64)
        {
            self.close(clock);
        }
        if new_event {
            let next = &mut self.capture.events[self.capture.count];
            next.sample = clock;
            next.count = 0;
            self.capture.count += 1;
        }
        if self.capture.count == 0 {
            return;
        }
        let event = &mut self.capture.events[self.capture.count - 1];
        for hz in onsets.into_iter().filter(|&hz| hz > 0.) {
            event.add(hz);
        }
        // Overlapping notes keep their own gates across later event boundaries.
        for event in &mut self.capture.events[..self.capture.count] {
            let age = clock - event.sample;
            for note in event.notes[..event.count].iter_mut().filter(|n| n.tracking) {
                let retrigger =
                    age >= merge_samples && onsets.iter().any(|&hz| nearby(note.hz, hz));
                if retrigger || age - note.gate > (self.rate * 0.095) as u64 {
                    note.tracking = false;
                    continue;
                }
                if let Some(t) = memory
                    .tracks
                    .iter()
                    .find(|t| t.live > 0. && nearby(t.hz, note.hz))
                {
                    note.capture(t, memory);
                    if t.average > (note.accent * 0.07).max(0.00015) {
                        note.gate = age;
                    }
                }
            }
        }
        let event = &self.capture.events[self.capture.count - 1];
        let accent = event.notes().iter().map(|n| n.accent).fold(0., f32::max);
        if has_onset
            || memory
                .tracks
                .iter()
                .any(|t| t.live > (accent * 0.035).max(0.00015))
        {
            self.last_sound = clock;
        }
        if clock - self.last_sound >= (self.rate * 0.5) as u64 {
            self.close(clock);
        }
    }
    pub fn event(&self, index: usize) -> &Event {
        &self.playback.events[index]
    }

    pub fn due(
        &mut self,
        clock: u64,
        bounce: &Bounce,
        motion: f32,
        rng: &mut Random,
    ) -> Option<Reply> {
        if clock < self.next_sample || self.playback.count == 0 {
            return None;
        }
        if self.cursor == 0 {
            self.change = Variation::None;
            if self.pass > 0 && bounce.collisions != self.collision && rng.unit() < motion * motion
            {
                self.change_at = ((bounce.bias * self.playback.count as f32) as usize)
                    .min(self.playback.count - 1);
                self.change = match (rng.unit() * 4.) as usize {
                    0 => Variation::Stretch,
                    1 if self.playback.count > 1 => Variation::Rest,
                    2 if self.playback.count > 1 => Variation::Neighbor,
                    _ => Variation::Lift,
                };
            }
            self.collision = bounce.collisions;
        }
        let index = self.cursor;
        let change = if self.change_at == index {
            self.change
        } else {
            Variation::None
        };
        let last = index + 1 == self.playback.count;
        let gap = if last {
            self.end_gap
        } else {
            self.event(index + 1).sample - self.event(index).sample
        };
        self.next_sample = clock
            + if change == Variation::Stretch {
                gap * 2
            } else {
                gap
            };
        self.cursor = if last { 0 } else { index + 1 };
        if last {
            self.pass = self.pass.saturating_add(1);
        }
        Some(Reply {
            event: if change == Variation::Neighbor {
                (index + 1) % self.playback.count
            } else {
                index
            },
            multiple: if change == Variation::Lift {
                if rng.unit() < 0.2 {
                    3.
                } else {
                    2.
                }
            } else {
                1.
            },
            rest: change == Variation::Rest,
        })
    }
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.capture.count.max(self.playback.count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_reply_keeps_the_rhythm_with_at_most_one_collision_variation() {
        let mut phrase = Phrase::new(48000.);
        for (i, sample) in [1000, 10600, 34600].into_iter().enumerate() {
            phrase.capture.events[i].sample = sample;
        }
        phrase.capture.count = 3;
        let mut clock = 58600;
        phrase.close(clock);
        let mut bounce = Bounce::default();
        let mut rng = Random::default();
        let mut kinds = [false; 4];
        for pass in 0..150 {
            bounce.collisions += 1;
            bounce.bias = rng.unit();
            let mut changed = 0;
            for (i, gap) in [9600, 24000, 24000].into_iter().enumerate() {
                let r = phrase.due(clock, &bounce, 1., &mut rng).unwrap();
                let delta = phrase.next_sample - clock;
                assert!(delta == gap || delta == 2 * gap);
                let changes = [r.event != i, r.multiple != 1., r.rest, delta != gap];
                for (seen, flag) in kinds.iter_mut().zip(changes) {
                    *seen |= flag;
                }
                changed += changes.iter().filter(|x| **x).count();
                clock = phrase.next_sample;
                assert!(phrase.due(clock - 1, &bounce, 1., &mut rng).is_none());
            }
            assert_eq!(changed, usize::from(pass > 0));
        }
        assert_eq!(kinds, [true; 4]);
    }
}
