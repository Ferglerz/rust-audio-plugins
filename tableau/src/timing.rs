//! Route-local sample conditioning. Audio state belongs to a voice (or
//! the shared clock), never to the editable patch or a destination knob.
use crate::{morph::Sources, patch::*};
use serde::{Deserialize, Serialize};
pub const TIMES: [u16; 13] = [0, 1, 3, 6, 12, 25, 50, 100, 200, 400, 800, 1600, 3200];
pub const LEVELS: [u8; 10] = [0, 2, 3, 4, 5, 7, 8, 12, 16, 32];
pub const LIMIT: usize = 32;
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Setting {
    pub key: u16,
    pub time: u8,
    pub steps: u8,
    #[serde(default)]
    pub fall: u8,
}
const TIMING_WIDTH: usize = DESTINATIONS.len() + SLOTS.len();
pub fn id(s: usize, i: usize) -> u16 {
    (1 + s * TIMING_WIDTH
        + if i < N {
            CHANNEL[i]
        } else {
            DESTINATIONS.len() + (i - N)
        }) as u16
}
impl Setting {
    pub fn ms(self) -> u16 {
        TIMES[self.time as usize % TIMES.len()]
    }
    /// Asymmetric fall/persistence time in ms. `fall == 0` matches `time` (symmetric).
    pub fn fall_ms(self) -> u16 {
        if self.fall == 0 {
            self.ms()
        } else {
            TIMES[self.fall as usize % TIMES.len()]
        }
    }
    pub fn levels(self) -> u8 {
        LEVELS[self.steps as usize % LEVELS.len()]
    }
}
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Timing(#[serde(deserialize_with = "read_settings")] pub [Setting; LIMIT]);

fn read_settings<'de, D: serde::Deserializer<'de>>(d: D) -> Result<[Setting; LIMIT], D::Error> {
    let stored = <[Setting; LIMIT]>::deserialize(d)?;
    if stored
        .iter()
        .any(|s| s.key as usize > TIMING_WIDTH * SOURCES.len())
    {
        return Err(serde::de::Error::custom("Invalid timing destination"));
    }
    Ok(stored)
}
impl Timing {
    pub fn get(&self, key: u16) -> Option<usize> {
        self.0
            .iter()
            .take_while(|v| v.key != 0)
            .position(|v| v.key == key)
    }
    pub fn set(&mut self, v: Setting) -> bool {
        let clear = v.ms() == 0 && v.fall == 0 && v.levels() == 0;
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
        let ms = if x < self.y && opt.fall != 0 {
            opt.fall_ms()
        } else {
            opt.ms()
        };
        if self.key != opt.key || ms == 0 {
            self.y = x;
            self.key = opt.key;
        } else {
            self.y += (x - self.y) * (dt / (dt + 0.001 * ms as f32));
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
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn advance(&mut self, timing: &Timing, src: &Sources, dt: f32) {
        let mut n = 0;
        for &opt in &timing.0 {
            if opt.key == 0 {
                break;
            }
            let index = opt.key as usize - 1;
            let s = index / TIMING_WIDTH;
            if let Some(&x) = src.get(s) {
                self.slots[n].tick(opt, x, bipolar_source(s), dt);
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
