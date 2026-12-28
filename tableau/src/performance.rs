//! Preset-level performance choices. Audio reads a fixed-size copy at block boundaries.
use crate::voice::Channel;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Poly,
    Mono,
    Legato,
}
impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Poly => "Poly",
            Self::Mono => "Mono",
            Self::Legato => "Legato",
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Retrigger {
    #[default]
    Follow,
    Always,
    Hold,
}
impl Retrigger {
    pub const ALL: [Self; 3] = [Self::Follow, Self::Always, Self::Hold];
    pub fn label(self) -> &'static str {
        match self {
            Self::Follow => "Follow",
            Self::Always => "Always",
            Self::Hold => "Hold",
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Priority {
    #[default]
    Last,
    Low,
    High,
}
impl Priority {
    pub const ALL: [Self; 3] = [Self::Last, Self::Low, Self::High];
    pub fn label(self) -> &'static str {
        match self {
            Self::Last => "Last note",
            Self::Low => "Lowest note",
            Self::High => "Highest note",
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlideMode {
    #[default]
    Time,
    Rate,
}
impl GlideMode {
    pub const ALL: [Self; 2] = [Self::Time, Self::Rate];
    pub fn label(self) -> &'static str {
        match self {
            Self::Time => "Constant time",
            Self::Rate => "Constant rate",
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlideCurve {
    #[default]
    Linear,
    EaseIn,
    EaseOut,
    SCurve,
    Steps,
}
impl GlideCurve {
    pub const ALL: [Self; crate::modulation::MAPS.len()] = [
        Self::Linear,
        Self::EaseIn,
        Self::EaseOut,
        Self::SCurve,
        Self::Steps,
    ];

    pub fn label(self) -> &'static str {
        crate::modulation::MAPS[self as usize]
    }

    pub fn position(self, progress: f32) -> f32 {
        crate::modulation::remap(self as u8, progress)
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Zone {
    #[default]
    Off,
    Lower,
    Upper,
}
/// Handling of MPE member channels shared by a new note and older tails.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AmpMode {
    #[default]
    Envelope,
    Touch,
    Blend,
}
impl AmpMode {
    pub const ALL: [Self; 3] = [Self::Envelope, Self::Touch, Self::Blend];
    pub fn label(self) -> &'static str {
        match self {
            Self::Envelope => "Envelope",
            Self::Touch => "Touch (Z)",
            Self::Blend => "Blend",
        }
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Takeover {
    #[default]
    Follow,
    OnReuse,
    OnRelease,
}
impl Takeover {
    pub const ALL: [Self; 3] = [Self::Follow, Self::OnReuse, Self::OnRelease];
    pub fn label(self) -> &'static str {
        match self {
            Self::Follow => "Follow channel",
            Self::OnReuse => "Hold on reuse",
            Self::OnRelease => "Hold on release",
        }
    }
}

impl Zone {
    pub fn master(self) -> Option<usize> {
        match self {
            Self::Off => None,
            Self::Lower => Some(0),
            Self::Upper => Some(15),
        }
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Scale {
    pub name: String,
    pub degrees: Vec<f32>,
}
impl Scale {
    pub fn parse(text: &str) -> Result<Self, &'static str> {
        let mut lines = text
            .trim_start_matches('\u{feff}')
            .lines()
            .map(|s| s.split('!').next().unwrap().trim())
            .filter(|s| !s.is_empty());
        let name = lines
            .next()
            .ok_or("Missing scale name")?
            .chars()
            .take(60)
            .collect();
        let count = lines
            .next()
            .and_then(|l| l.parse::<usize>().ok())
            .filter(|n| (1..=256).contains(n))
            .ok_or("Invalid scale length")?;
        let mut degrees = Vec::with_capacity(count);
        for _ in 0..count {
            let value = lines
                .next()
                .and_then(|s| s.split_whitespace().next())
                .ok_or("Missing scale degree")?;
            let number = |v: &str| v.parse::<f64>().map_err(|_| "Invalid scale degree");
            let semis = if let Some((a, b)) = value.split_once('/') {
                12. * (number(a)? / number(b)?).log2()
            } else if value.contains('.') {
                number(value)? / 100.
            } else {
                12. * number(value)?.log2()
            };
            degrees.push(semis as f32);
        }
        let scale = Self { name, degrees };
        if !scale.valid() {
            return Err("Invalid scale intervals");
        }
        Ok(scale)
    }
    pub fn valid(&self) -> bool {
        (1..=256).contains(&self.degrees.len())
            && self
                .degrees
                .iter()
                .all(|d| d.is_finite() && *d > 0. && *d <= 128.)
            && self.degrees.windows(2).all(|w| w[0] < w[1])
    }
    fn offset(&self, note: i32) -> f32 {
        let size = self.degrees.len() as i32;
        let delta = note - 69;
        let index = delta.rem_euclid(size);
        let interval = if index == 0 {
            0.
        } else {
            self.degrees[index as usize - 1]
        };
        let pitch = interval + self.degrees[size as usize - 1] * delta.div_euclid(size) as f32;
        (pitch - delta as f32).clamp(-120., 120.)
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Setup {
    pub name: String,
    pub mode: Mode,
    pub priority: Priority,
    pub glide_mode: GlideMode,
    pub glide_curve: GlideCurve,
    pub retrigger: [Retrigger; 4],
    pub zone: Zone,
    pub takeover: Takeover,
    pub range: u8,
    pub scale: Option<Scale>,
    #[serde(default)]
    pub amp_mode: AmpMode,
    #[serde(default)]
    pub touch_persist: u8,
}
impl Default for Setup {
    fn default() -> Self {
        Self {
            name: "Initial sound".into(),
            mode: Mode::Poly,
            priority: Priority::Last,
            glide_mode: GlideMode::Time,
            glide_curve: GlideCurve::Linear,
            retrigger: [Retrigger::Follow; 4],
            zone: Zone::Off,
            takeover: Takeover::Follow,
            range: 48,
            scale: None,
            amp_mode: AmpMode::Envelope,
            touch_persist: 6,
        }
    }
}
impl Setup {
    pub fn performance(&self) -> Performance {
        let mut p = Performance {
            mode: self.mode,
            priority: self.priority,
            glide_mode: self.glide_mode,
            glide_curve: self.glide_curve,
            retrigger: self.retrigger,
            zone: self.zone,
            takeover: self.takeover,
            range: self.range.clamp(1, 96) as f32,
            offsets: [0.; 128],
            amp_mode: self.amp_mode,
            touch_persist: self.touch_persist.min((crate::timing::TIMES.len() - 1) as u8),
        };
        if let Some(scale) = self.scale.as_ref().filter(|s| s.valid()) {
            p.offsets = std::array::from_fn(|i| scale.offset(i as i32));
        }
        p
    }
}
#[derive(Clone, Copy)]
pub struct Performance {
    pub mode: Mode,
    pub priority: Priority,
    pub glide_mode: GlideMode,
    pub glide_curve: GlideCurve,
    pub retrigger: [Retrigger; 4],
    pub zone: Zone,
    pub takeover: Takeover,
    pub range: f32,
    pub offsets: [f32; 128],
    pub amp_mode: AmpMode,
    pub touch_persist: u8,
}
impl Performance {
    pub fn channel(&self, channels: &[Channel; 17], ch: u8) -> Channel {
        self.voice_channel(channels, ch, None)
    }
    pub fn member(&self, ch: u8) -> bool {
        ch < 16 && self.zone.master().is_some_and(|m| m != ch as usize)
    }
    pub fn voice_channel(
        &self,
        channels: &[Channel; 17],
        ch: u8,
        held: Option<Channel>,
    ) -> Channel {
        let i = ch as usize;
        let mut c = held.unwrap_or(channels[i]);
        // Freeze member expression only. Pedals and the master continue
        // to affect every sounding note, including sustained releases.
        c.pedal = channels[i].pedal;
        if let Some(master) = self.zone.master().filter(|&m| i < 16 && i != m) {
            let global = channels[master];
            c.bend = c.bend * self.range * 0.5 + global.bend;
            c.wheel = c.wheel.max(global.wheel);
            c.pressure = c.pressure.max(global.pressure);
            c.pedal |= global.pedal;
        }
        c
    }
}
#[derive(Clone, Copy)]
pub enum Expression {
    Pressure(f32),
    Slide(f32),
    Pitch(f32),
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Key {
    pub channel: u8,
    pub note: u8,
    pub velocity: f32,
    pub id: Option<i32>,
}
impl Key {
    pub fn matches(self, ch: u8, note: u8, id: Option<i32>) -> bool {
        self.channel == ch && self.note == note && (id.is_none() || self.id == id)
    }
}
pub struct Held {
    keys: [Key; 128],
    len: usize,
}
impl Default for Held {
    fn default() -> Self {
        Self {
            keys: [Key::default(); 128],
            len: 0,
        }
    }
}
impl Held {
    pub fn contains(&self, channel: u8, note: u8, id: Option<i32>) -> bool {
        self.keys[..self.len].iter().any(|k| k.matches(channel, note, id))
    }

    pub fn push(&mut self, key: Key) {
        self.remove(|k| k.matches(key.channel, key.note, key.id));
        if self.len == self.keys.len() {
            self.keys.rotate_left(1);
            self.len -= 1;
        }
        self.keys[self.len] = key;
        self.len += 1;
    }
    pub fn remove(&mut self, drop: impl Fn(Key) -> bool) {
        let mut count = 0;
        for i in 0..self.len {
            if !drop(self.keys[i]) {
                self.keys[count] = self.keys[i];
                count += 1;
            }
        }
        self.len = count;
    }
    pub fn selected(&self, priority: Priority) -> Option<Key> {
        let held = &self.keys[..self.len];
        // max_by_key picks the newest equal pitch, including across MPE channels.
        match priority {
            Priority::Last => held.last(),
            Priority::Low => held.iter().max_by_key(|key| std::cmp::Reverse(key.note)),
            Priority::High => held.iter().max_by_key(|key| key.note),
        }
        .copied()
    }
    pub fn bits(&self) -> u128 {
        self.keys[..self.len]
            .iter()
            .fold(0, |bits, k| bits | 1u128 << k.note)
    }
}
