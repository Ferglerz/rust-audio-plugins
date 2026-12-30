//! Pitches heard by other Afterimage instances in this process.
//! Detection is shared lock-free. Audio stays inside each plugin.
use std::sync::{
    atomic::{AtomicBool, AtomicU32, Ordering},
    OnceLock,
};

pub const PEAKS: usize = crate::analysis::PEAKS;
const SLOTS: usize = 8;

#[derive(Clone, Copy, Default)]
pub struct Heard {
    pub hz: f32,
    pub level: f32,
}

struct Slot {
    seq: pleasant_rt::Revision,
    used: AtomicBool,
    hz: [AtomicU32; PEAKS],
    level: [AtomicU32; PEAKS],
}
impl Slot {
    fn new() -> Self {
        Self {
            seq: Default::default(),
            used: AtomicBool::new(false),
            hz: std::array::from_fn(|_| AtomicU32::new(0)),
            level: std::array::from_fn(|_| AtomicU32::new(0)),
        }
    }

    fn write(&self, heard: [Heard; PEAKS]) {
        self.seq.publish();
        std::sync::atomic::fence(Ordering::Release);
        for (i, note) in heard.iter().enumerate() {
            let hz = if note.hz.is_finite() { note.hz } else { 0. };
            let level = if note.level.is_finite() {
                note.level
            } else {
                0.
            };
            self.hz[i].store(hz.to_bits(), Ordering::Relaxed);
            self.level[i].store(level.to_bits(), Ordering::Relaxed);
        }
        self.seq.publish();
    }

    fn read(&self) -> Option<[Heard; PEAKS]> {
        let start = self.seq.current();
        if start & 1 == 1 {
            return None;
        }
        let mut heard = [Heard::default(); PEAKS];
        for (note, (hz, level)) in heard.iter_mut().zip(self.hz.iter().zip(self.level.iter())) {
            let hz = f32::from_bits(hz.load(Ordering::Relaxed));
            let level = f32::from_bits(level.load(Ordering::Relaxed));
            *note = if hz.is_finite() && level.is_finite() {
                Heard { hz, level }
            } else {
                Heard::default()
            };
        }
        std::sync::atomic::fence(Ordering::Acquire);
        if self.seq.current() == start {
            Some(heard)
        } else {
            None
        }
    }
}

fn slots() -> &'static [Slot; SLOTS] {
    static SLOTS_BUS: OnceLock<[Slot; SLOTS]> = OnceLock::new();
    SLOTS_BUS.get_or_init(|| std::array::from_fn(|_| Slot::new()))
}

pub struct Ear {
    index: usize,
    seq: [u64; SLOTS],
    fresh: [u64; SLOTS],
    peers: u8,
}
impl Ear {
    pub fn claim() -> Option<Self> {
        let slots = slots();
        let index = slots.iter().position(|slot| {
            slot.used
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
                .is_ok()
        })?;
        slots[index].write([Heard::default(); PEAKS]);
        Some(Self {
            index,
            seq: [0; SLOTS],
            fresh: [0; SLOTS],
            peers: 0,
        })
    }

    pub fn active_peers(&self) -> u8 {
        self.peers
    }

    pub fn reset(&mut self) {
        self.publish([Heard::default(); PEAKS]);
        self.fresh.fill(0);
        self.peers = 0;
        self.seq = std::array::from_fn(|i| slots()[i].seq.current());
    }

    pub fn publish(&self, heard: [Heard; PEAKS]) {
        slots()[self.index].write(heard);
    }

    pub fn gather(&mut self, clock: u64, rate: f32) -> [Heard; PEAKS] {
        let stale = (rate * 0.25) as u64;
        let mut out = [Heard::default(); PEAKS];
        let mut peers = 0u8;
        for (i, slot) in slots().iter().enumerate() {
            if i == self.index || !slot.used.load(Ordering::Acquire) {
                continue;
            }
            let seq = slot.seq.current();
            if seq != self.seq[i] {
                self.seq[i] = seq;
                self.fresh[i] = clock;
            }
            if self.fresh[i] == 0 || clock.saturating_sub(self.fresh[i]) > stale {
                continue;
            }
            peers = peers.saturating_add(1);
            let Some(heard) = slot.read() else {
                continue;
            };
            for note in heard {
                if note.hz <= 0. || note.level <= 0. {
                    continue;
                }
                if let Some(dest) = out.iter_mut().min_by(|a, b| a.level.total_cmp(&b.level)) {
                    if note.level > dest.level {
                        *dest = note;
                    }
                }
            }
        }
        self.peers = peers;
        out
    }
}
impl Drop for Ear {
    fn drop(&mut self) {
        let slot = &slots()[self.index];
        slot.write([Heard::default(); PEAKS]);
        slot.used.store(false, Ordering::Release);
    }
}
