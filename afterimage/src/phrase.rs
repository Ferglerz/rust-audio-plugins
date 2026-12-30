use crate::{
    analysis::{Analyzer, PEAKS},
    memory::{nearby, Memory, Track},
    params::Focus,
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
    pub y: f32,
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
pub const MELODY_RANGE: std::ops::RangeInclusive<f32> = 180.0..=2200.0;
pub const LOW_MELODY_HZ: f32 = 900.;
pub const COPY_SECONDS: f32 = 0.22;

/// Clock used before a streak exists, and again once that column goes dark.
pub fn melody_gap(hz: f32) -> f32 {
    0.26 + (0.05 - 0.26) * register(hz)
}

/// Longest a still-lit streak may hold the next nearby pitch.
pub fn hold_cap(hz: f32) -> f32 {
    0.60 + (0.15 - 0.60) * register(hz)
}

fn register(hz: f32) -> f32 {
    let low = (*MELODY_RANGE.start()).log2();
    let high = (*MELODY_RANGE.end()).log2();
    ((hz.max(1.).log2() - low) / (high - low)).clamp(0., 1.)
}

const TALL_LOW_ROWS: u16 = 12;
const TALL_HIGH_ROWS: u16 = 36;
const NARROW_BANDS: u8 = 6;

#[derive(Clone, Copy, Default)]
pub struct Note {
    pub hz: f32,
    pub accent: f32,
    pub gate: u64,
    tracking: bool,
    pub harmonics: [f32; PARTIALS - 1],
    /// Tallest narrow streak seen while this note was tracking.
    image: u16,
}
impl Note {
    fn capture(&mut self, track: &Track, analyzer: &Analyzer, range: std::ops::RangeInclusive<f32>) {
        if track.live > 0. && track.average >= 0.75 * self.accent {
            self.hz = track.hz.clamp(*range.start(), *range.end());
            for (i, harmonic) in self.harmonics.iter_mut().enumerate() {
                let hz = self.hz * (i + 2) as f32;
                let level = analyzer.tone_level(hz);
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
    copy_len: usize,
    filled: [[u32; PEAKS]; EVENTS],
    copies: Box<[f32]>,
}
impl Bank {
    fn new(rate: f32) -> Self {
        let copy_len = (rate * COPY_SECONDS).round().max(1.) as usize;
        Self {
            events: std::array::from_fn(|_| Event::new()),
            count: 0,
            copy_len,
            filled: [[0; PEAKS]; EVENTS],
            copies: vec![0.; EVENTS * PEAKS * copy_len].into_boxed_slice(),
        }
    }

    fn clear(&mut self) {
        self.count = 0;
        self.filled = [[0; PEAKS]; EVENTS];
    }

    fn snapshot(&mut self, event: usize, note: usize, hz: f32, memory: &Memory, copies: &mut u128) {
        let rows = self.events[event].notes[note].image;
        let tall = if hz < LOW_MELODY_HZ {
            rows >= TALL_LOW_ROWS
        } else {
            rows >= TALL_HIGH_ROWS
        };
        if hz <= 0. || !tall || self.filled[event][note] > 0 {
            return;
        }
        let Some(track) = memory.tracks.iter().find(|track| nearby(track.hz, hz)) else {
            return;
        };
        let start = (event * PEAKS + note) * self.copy_len;
        let n = track.copy_body(&mut self.copies[start..start + self.copy_len]);
        if n > 64 {
            self.filled[event][note] = n as u32;
            *copies |= 1 << crate::image::band_for(hz);
        }
    }

    fn melody_copy(&self, event: usize, note: usize) -> Option<&[f32]> {
        let n = self.filled[event][note] as usize;
        if n < 64 {
            return None;
        }
        let start = (event * PEAKS + note) * self.copy_len;
        Some(&self.copies[start..start + n])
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

#[derive(Clone, Copy, Default)]
pub struct Decisions {
    pub holds: u128,
    pub copies: u128,
}

pub struct Phrase {
    pub decisions: Decisions,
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
            decisions: Decisions::default(),
            capture: Box::new(Bank::new(rate)),
            playback: Box::new(Bank::new(rate)),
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
        self.decisions = Decisions::default();
        self.capture.clear();
        self.playback.clear();
        self.last_sound = 0;
        self.end_gap = 0;
        self.change_at = 0;
        self.next_sample = u64::MAX;
        self.cursor = 0;
        self.pass = 0;
        self.change = Variation::None;
        self.collision = 0;
    }
    fn close(&mut self, clock: u64, memory: &Memory) {
        for event in 0..self.capture.count {
            let count = self.capture.events[event].count;
            for note in 0..count {
                let hz = self.capture.events[event].notes[note].hz;
                self.capture
                    .snapshot(event, note, hz, memory, &mut self.decisions.copies);
            }
        }
        let Some(last) = self.capture.events[..self.capture.count].last() else {
            return;
        };
        self.end_gap = (clock - last.sample).max((self.rate * 0.25) as u64);
        std::mem::swap(&mut self.capture, &mut self.playback);
        self.capture.clear();
        self.next_sample = clock;
        self.cursor = 0;
        self.pass = 0;
        self.change = Variation::None;
    }
    pub fn observe(
        &mut self,
        clock: u64,
        onsets: [f32; PEAKS],
        memory: &Memory,
        analyzer: &Analyzer,
        image: &crate::image::Plot,
        focus: Focus,
    ) {
        self.remember(image);
        let range = focus.melody_range();
        let onsets = onsets.map(|hz| if range.contains(&hz) { hz } else { 0. });
        let mut accepted = [0.; PEAKS];
        for (i, hz) in onsets.into_iter().enumerate() {
            if hz > 0. && self.allows(clock, hz, image, focus) {
                accepted[i] = hz;
            }
        }
        let has_onset = accepted.iter().any(|&f| f > 0.);
        let merge_samples = (self.rate * 0.060) as u64;
        let last_age = self
            .capture
            .count
            .checked_sub(1)
            .map(|i| clock - self.capture.events[i].sample);
        let new_event = has_onset && last_age.is_none_or(|age| age >= merge_samples);
        if self.capture.count == EVENTS
            && (new_event || last_age.is_some_and(|age| age >= (self.rate * 0.10) as u64))
        {
            self.close(clock, memory);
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
        for hz in accepted.into_iter().filter(|&hz| hz > 0.) {
            event.add(hz);
        }
        // Overlapping notes keep their own gates across later event boundaries.
        // A finished low note keeps a copy of its streak so the reply can sound like a delay.
        let count = self.capture.count;
        for ei in 0..count {
            let age = clock - self.capture.events[ei].sample;
            let notes = self.capture.events[ei].count;
            for ni in 0..notes {
                let note = &self.capture.events[ei].notes[ni];
                if !note.tracking {
                    continue;
                }
                let retrigger =
                    age >= merge_samples && onsets.iter().any(|&hz| nearby(note.hz, hz));
                if retrigger || age - note.gate > (self.rate * 0.095) as u64 {
                    let hz = note.hz;
                    self.capture
                        .snapshot(ei, ni, hz, memory, &mut self.decisions.copies);
                    self.capture.events[ei].notes[ni].tracking = false;
                    continue;
                }
                let note = &mut self.capture.events[ei].notes[ni];
                if let Some(t) = memory
                    .tracks
                    .iter()
                    .find(|t| t.live > 0. && nearby(t.hz, note.hz))
                {
                    note.capture(t, analyzer, range.clone());
                    if t.average > (note.accent * 0.07).max(0.00015) {
                        // Compensate for the extra confirmation hop so short note gates stay true.
                        note.gate = age + analyzer.hop as u64;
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
                .any(|t| t.is_confirmed() && t.live > (accent * 0.035).max(0.00015))
        {
            self.last_sound = clock;
        }
        if clock - self.last_sound >= (self.rate * 0.5) as u64 {
            self.close(clock, memory);
        }
    }
    pub fn event(&self, index: usize) -> &Event {
        &self.playback.events[index]
    }

    pub fn melody_copy(&self, event: usize, note: usize) -> Option<&[f32]> {
        self.playback.melody_copy(event, note)
    }

    fn remember(&mut self, image: &crate::image::Plot) {
        let count = self.capture.count;
        for ei in 0..count {
            let notes = self.capture.events[ei].count;
            for ni in 0..notes {
                let note = &self.capture.events[ei].notes[ni];
                if !note.tracking {
                    continue;
                }
                let Some(mark) = image.own(note.hz) else {
                    continue;
                };
                if mark.width <= NARROW_BANDS && mark.rows > note.image {
                    self.capture.events[ei].notes[ni].image = mark.rows;
                }
            }
        }
    }

    fn allows(&mut self, clock: u64, hz: f32, image: &crate::image::Plot, focus: Focus) -> bool {
        // A lit column holds the lane up to the register cap. A dark column
        // falls back to the short clock, so the first frames and a broken
        // streak can move again.
        let mark = image.foreign_mark(hz);
        let seconds = if mark.is_some() {
            hold_cap(hz)
        } else {
            melody_gap(hz)
        };
        let scale = match focus {
            Focus::Lead => 1.0,
            Focus::Poly => 0.65,
            Focus::Full => 0.45,
        };
        let gap = (self.rate * seconds * scale) as u64;
        let merge_samples = (self.rate * 0.060) as u64;
        let blocked = self.capture.events[..self.capture.count]
            .iter()
            .any(|event| {
                let age = clock.saturating_sub(event.sample);
                // In Poly/Full modes, allow simultaneous chord tones arriving within the merge window.
                if focus != Focus::Lead && age < merge_samples {
                    return false;
                }
                age < gap
                    && event.notes().iter().any(|note| {
                        let ratio = (note.hz / hz).max(hz / note.hz);
                        ratio < 2.2 && !nearby(note.hz, hz)
                    })
            });
        if blocked {
            if let Some(mark) = mark {
                self.decisions.holds |= 1 << crate::image::band_for(mark.hz);
            }
        }
        !blocked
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
            multiple: if change == Variation::Lift
                && !self
                    .event(index)
                    .notes()
                    .iter()
                    .any(|note| note.hz > 0. && note.hz < LOW_MELODY_HZ)
            {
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
    fn overflowing_capture_closes_the_full_phrase_and_starts_the_next() {
        let rate = 48000.;
        let mut phrase = Phrase::new(rate);
        let memory = Memory::new(rate, 480);
        let analyzer = Analyzer::new(rate);
        for i in 0..=EVENTS {
            let mut onsets = [0.; PEAKS];
            onsets[0] = 440.;
            phrase.observe(
                (i * 4000) as u64,
                onsets,
                &memory,
                &analyzer,
                &crate::image::Plot::new(),
                Focus::Lead,
            );
        }
        assert_eq!(phrase.playback.count, EVENTS);
        assert_eq!(phrase.capture.count, 1);
        assert_eq!(phrase.capture.events[0].sample, (EVENTS * 4000) as u64);
    }

    #[test]
    fn each_reply_keeps_the_rhythm_with_at_most_one_collision_variation() {
        let mut phrase = Phrase::new(48000.);
        for (i, sample) in [1000, 10600, 34600].into_iter().enumerate() {
            phrase.capture.events[i].sample = sample;
        }
        phrase.capture.count = 3;
        let mut clock = 58600;
        let memory = Memory::new(48000., 512);
        phrase.close(clock, &memory);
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

    #[test]
    fn low_marks_wait_longer_than_high_marks_before_a_new_pitch() {
        let rate = 48000.;
        let memory = Memory::new(rate, 512);
        let analyzer = Analyzer::new(rate);
        let later = (0.12 * rate) as u64;
        let mut low = Phrase::new(rate);
        let mut high = Phrase::new(rate);
        let mut onset = [0.; PEAKS];
        onset[0] = 340.;
        low.observe(0, onset, &memory, &analyzer, &crate::image::Plot::new(), Focus::Lead);
        onset[0] = 460.;
        low.observe(later, onset, &memory, &analyzer, &crate::image::Plot::new(), Focus::Lead);
        assert_eq!(low.capture.count, 1);
        assert_eq!(low.capture.events[0].count, 1);
        onset[0] = 1500.;
        high.observe(0, onset, &memory, &analyzer, &crate::image::Plot::new(), Focus::Lead);
        onset[0] = 1900.;
        high.observe(later, onset, &memory, &analyzer, &crate::image::Plot::new(), Focus::Lead);
        assert_eq!(high.capture.count, 2);
    }
}
