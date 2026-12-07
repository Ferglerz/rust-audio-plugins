//! The frequency plot as a small grayscale image.
//!
//! Rows are the same 72 log bands the wash paints, one row per display frame.
//! A streak is an unbroken bright run down a column. Melody timing reads that
//! run instead of a fixed clock.

use crate::analysis::{WetBands, BANDS, HIGH_HZ, LOW_HZ};

pub const ROWS: usize = 48;
const FLOOR: u8 = 100;
const SOLID_ROWS: u16 = 2;
/// Bands this close in level (about 6 dB) belong to one mark.
const SHOULDER: u8 = 19;

#[derive(Clone, Copy, Debug, Default)]
pub struct Mark {
    pub hz: f32,
    pub rows: u16,
    pub width: u8,
}

#[derive(Clone, Copy)]
pub struct Plot {
    rows: [[u8; BANDS]; ROWS],
    write: usize,
    filled: usize,
}

impl Default for Plot {
    fn default() -> Self {
        Self::new()
    }
}

impl Plot {
    pub fn new() -> Self {
        Self {
            rows: [[0; BANDS]; ROWS],
            write: 0,
            filled: 0,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn push(&mut self, frame: WetBands) {
        self.rows[self.write] = frame.0;
        self.write = (self.write + 1) % ROWS;
        self.filled = (self.filled + 1).min(ROWS);
    }

    /// Longest lit run near `hz`, if a mark sits on that pitch.
    pub fn own(&self, hz: f32) -> Option<Mark> {
        if hz <= 0. {
            return None;
        }
        self.marks()
            .into_iter()
            .filter(|mark| mark.rows > 0 && covers(mark.hz, hz))
            .max_by_key(|mark| mark.rows)
    }

    /// Longest lit run of a different pitch inside the melody neighborhood.
    pub fn foreign_rows(&self, hz: f32) -> Option<u16> {
        if hz <= 0. {
            return None;
        }
        self.marks()
            .into_iter()
            .filter(|mark| mark.rows >= SOLID_ROWS && foreign(mark.hz, hz))
            .map(|mark| mark.rows)
            .max()
    }

    fn marks(&self) -> [Mark; BANDS] {
        let mut out = [Mark::default(); BANDS];
        if self.filled == 0 {
            return out;
        }
        let columns = self.columns();
        let mut i = 0;
        let mut n = 0;
        while i < BANDS {
            if columns[i].1 == 0 {
                i += 1;
                continue;
            }
            let mut j = i;
            let mut peak = i;
            while j + 1 < BANDS && columns[j + 1].1 > 0 {
                j += 1;
                if columns[j].0 > columns[peak].0 {
                    peak = j;
                }
            }
            let peak_level = columns[peak].0;
            let mut lo = peak;
            let mut hi = peak;
            while lo > i && shoulder(columns[lo - 1].0, peak_level) {
                lo -= 1;
            }
            while hi < j && shoulder(columns[hi + 1].0, peak_level) {
                hi += 1;
            }
            let mut weight = 0.;
            let mut hz = 0.;
            for (offset, column) in columns[lo..=hi].iter().enumerate() {
                let w = column.0 as f32;
                weight += w;
                hz += w * band_hz(lo + offset);
            }
            if weight > 0. {
                out[n] = Mark {
                    hz: hz / weight,
                    rows: columns[peak].1,
                    width: (hi - lo + 1) as u8,
                };
                n += 1;
            }
            i = j + 1;
        }
        out
    }

    fn columns(&self) -> [(u8, u16); BANDS] {
        let mut columns = [(0u8, 0u16); BANDS];
        for (band, column) in columns.iter_mut().enumerate() {
            let mut level = 0u8;
            let mut rows = 0u16;
            for age in 0..self.filled {
                let index = (self.write + ROWS - 1 - age) % ROWS;
                let sample = self.rows[index][band];
                if age == 0 {
                    level = sample;
                }
                if sample < FLOOR {
                    break;
                }
                rows += 1;
            }
            *column = (level, rows);
        }
        columns
    }
}

pub fn band_hz(band: usize) -> f32 {
    LOW_HZ * (HIGH_HZ / LOW_HZ).powf((band as f32 + 0.5) / BANDS as f32)
}

#[cfg(test)]
fn band_for(hz: f32) -> usize {
    let t = (hz.max(LOW_HZ) / LOW_HZ).ln() / (HIGH_HZ / LOW_HZ).ln();
    (t * BANDS as f32 - 0.5)
        .round()
        .clamp(0., (BANDS - 1) as f32) as usize
}

fn covers(mark_hz: f32, hz: f32) -> bool {
    ratio(mark_hz, hz) < 1.12 || crate::memory::nearby(mark_hz, hz)
}

fn foreign(mark_hz: f32, hz: f32) -> bool {
    ratio(mark_hz, hz) < 2.2 && !crate::memory::nearby(mark_hz, hz)
}

fn ratio(a: f32, b: f32) -> f32 {
    (a / b).max(b / a)
}

fn shoulder(level: u8, peak: u8) -> bool {
    level >= FLOOR && level.saturating_add(SHOULDER) >= peak
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paint(plot: &mut Plot, hz: f32, level: u8) {
        let mut frame = WetBands::default();
        frame.0[band_for(hz)] = level;
        plot.push(frame);
    }

    #[test]
    fn band_centers_round_trip() {
        for band in 0..BANDS {
            assert_eq!(band_for(band_hz(band)), band);
        }
    }

    #[test]
    fn a_lit_column_is_a_streak_and_a_dark_row_breaks_it() {
        let mut plot = Plot::new();
        for _ in 0..10 {
            paint(&mut plot, 340., 180);
        }
        let own = plot.own(340.).unwrap();
        assert!(own.rows >= 10, "{}", own.rows);
        assert!(own.width <= 2, "{}", own.width);
        assert!(plot.foreign_rows(460.).unwrap() >= 10);

        paint(&mut plot, 340., 0);
        assert!(plot.own(340.).is_none());
        assert!(plot.foreign_rows(460.).is_none());
    }

    #[test]
    fn bright_neighbors_stay_in_the_same_streak() {
        let mut plot = Plot::new();
        let center = BANDS / 2;
        for _ in 0..2 {
            let mut frame = WetBands::default();
            frame.0[center - 1..=center + 1].copy_from_slice(&[250, 255, 240]);
            plot.push(frame);
        }

        let mark = plot.own(band_hz(center)).unwrap();
        assert_eq!(mark.rows, 2);
        assert_eq!(mark.width, 3);
    }

    #[test]
    fn the_same_pitch_is_not_a_foreign_streak() {
        let mut plot = Plot::new();
        for _ in 0..6 {
            paint(&mut plot, 880., 160);
        }
        assert!(plot.foreign_rows(880.).is_none());
        assert!(plot.own(880.).unwrap().rows >= 6);
    }
}
