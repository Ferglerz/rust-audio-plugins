//! Route-local sample conditioning. Audio state belongs to a voice (or
//! the shared clock), never to the editable patch or a destination knob.
use crate::{morph::Sources, patch::*};
use serde::{Deserialize, Serialize};
pub const TIMES: [u16; 12] = [0, 1, 3, 6, 12, 25, 50, 100, 200, 400, 800, 1600];
pub const LEVELS: [u8; 10] = [0, 2, 3, 4, 5, 7, 8, 12, 16, 32];
pub const LIMIT: usize = 32;
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Setting {
    pub key: u16,
    pub time: u8,
    pub steps: u8,
}
// Keep saved timing keys stable across scene count changes.
const TIMING_WIDTH: usize = ORIGINAL_N + STORED_SLOTS;
const EXTENDED: usize = TIMING_WIDTH * SOURCES.len();
pub fn id(s: usize, i: usize) -> u16 {
    if (ORIGINAL_N..N).contains(&i) {
        return (1 + EXTENDED + s * (N - ORIGINAL_N) + CHANNEL[i] - ORIGINAL_N) as u16;
    }
    (1 + s * TIMING_WIDTH
        + if i < N {
            CHANNEL[i]
        } else {
            ORIGINAL_N + (i - N)
        }) as u16
}
impl Setting {
    pub fn ms(self) -> u16 {
        TIMES[self.time as usize % TIMES.len()]
    }
    pub fn levels(self) -> u8 {
        LEVELS[self.steps as usize % LEVELS.len()]
    }
}
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Timing(#[serde(deserialize_with = "read_settings")] pub [Setting; LIMIT]);

// Discard retired destinations on restore so they do not consume route capacity.
fn read_settings<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[Setting; LIMIT], D::Error> {
    let stored = <[Setting; LIMIT]>::deserialize(d)?;
    let mut settings = [Setting::default(); LIMIT];
    let keep = stored.into_iter().take_while(|s| s.key != 0).filter(|s| {
        let index = (s.key - 1) as usize;
        if index >= EXTENDED {
            return true;
        }
        let channel = index % TIMING_WIDTH;
        if channel >= ORIGINAL_N {
            channel - ORIGINAL_N < SLOTS.len()
        } else {
            !retired(DESTINATIONS[channel])
        }
    });
    for (slot, setting) in settings.iter_mut().zip(keep) {
        *slot = setting;
    }
    Ok(settings)
}
impl Timing {
    pub fn get(&self, key: u16) -> Option<usize> {
        self.0
            .iter()
            .take_while(|v| v.key != 0)
            .position(|v| v.key == key)
    }
    pub fn set(&mut self, v: Setting) -> bool {
        let clear = v.ms() == 0 && v.levels() == 0;
        if let Some(i) = self.get(v.key) {
            if clear {
                self.0.copy_within(i + 1.., i);
                self.0[LIMIT - 1] = Setting::default();
            } else {
                self.0[i] = v;
            }
        } else if !clear {
            let Some(slot) = self.0.iter_mut().find(|v| v.key == 0) else {
                return false;
            };
            *slot = v;
        }
        true
    }
}
#[derive(Clone, Copy, Default)]
pub struct Filter {
    key: u16,
    y: f32,
}
impl Filter {
    pub fn tick(&mut self, opt: Setting, mut x: f32, bipolar: bool, dt: f32) -> f32 {
        if opt.levels() > 1 {
            let n = (opt.levels() - 1) as f32;
            if bipolar {
                x = x * 0.5 + 0.5;
            }
            x = (x * n).round() / n;
            if bipolar {
                x = x * 2. - 1.;
            }
        }
        if self.key != opt.key || opt.ms() == 0 {
            self.y = x;
            self.key = opt.key;
        } else {
            self.y += (x - self.y) * (dt / (dt + 0.001 * opt.ms() as f32));
        }
        self.y
    }
}
#[derive(Clone, Copy, Default)]
pub struct State {
    slots: [Filter; LIMIT],
    len: usize,
}
impl State {
    pub fn advance(&mut self, timing: &Timing, src: &Sources, dt: f32) {
        let mut n = 0;
        for &opt in &timing.0 {
            if opt.key == 0 {
                break;
            }
            let index = opt.key as usize - 1;
            let s = if index < EXTENDED {
                index / TIMING_WIDTH
            } else {
                (index - EXTENDED) / (N - ORIGINAL_N)
            };
            if let Some(&x) = src.get(s) {
                self.slots[n].tick(opt, x, is_lfo(s), dt);
                n += 1;
            }
        }
        if n < self.len {
            self.slots[n..self.len].fill(Filter::default());
        }
        self.len = n;
    }
    pub fn feed<'a>(&'a self, raw: &'a Sources) -> Feed<'a> {
        Feed {
            raw,
            slots: &self.slots[..self.len],
        }
    }
}
#[derive(Clone, Copy)]
pub struct Feed<'a> {
    pub raw: &'a Sources,
    slots: &'a [Filter],
}
impl<'a> From<&'a Sources> for Feed<'a> {
    fn from(raw: &'a Sources) -> Self {
        Self { raw, slots: &[] }
    }
}
impl Feed<'_> {
    #[inline]
    pub fn at(self, s: usize, i: usize) -> f32 {
        let key = id(s, i);
        self.slots
            .iter()
            .find(|v| v.key == key)
            .map_or(self.raw[s], |v| v.y)
    }
}
