//! Spend only the spare alignment delay on asynchronous Live processing.
//! Packets are recycled. A late packet can never shift the output timeline.
use crate::{
    dsp::Engine,
    weighting::{FrameLevel, Weighting},
};
use crossbeam_queue::ArrayQueue;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
};

const BLOCK: usize = 128;
type Activity = (usize, FrameLevel, f32);

struct Packet {
    epoch: u64,
    index: u64,
    valid_from: usize,
    audio: Vec<f32>,
    strength: [f32; BLOCK],
    curve: [Weighting; BLOCK],
    #[cfg(any(test, feature = "vocal-preview"))]
    dryness: [f32; BLOCK],
    activity: Activity,
    recovering: bool,
}

struct Bus {
    free: ArrayQueue<Box<Packet>>,
    jobs: ArrayQueue<Box<Packet>>,
    ready: ArrayQueue<Box<Packet>>,
    stop: AtomicBool,
}

struct Live {
    bus: Arc<Bus>,
    worker: Option<thread::JoinHandle<()>>,
    input: Option<Box<Packet>>,
    output: Option<Box<Packet>>,
    curve: Weighting,
    #[cfg(any(test, feature = "vocal-preview"))]
    dryness: f32,
    channels: usize,
    epoch: u64,
    position: u64,
    ahead: u64,
    activity: Activity,
    recovering: bool,
}

pub(crate) struct Processor {
    direct: Option<Engine>,
    live: Option<Box<Live>>,
    #[cfg(test)]
    latency: u32,
}

impl Processor {
    pub fn new(mut engine: Engine, channels: usize, latency: u32, asynchronous: bool) -> Self {
        let ahead = (latency - engine.latency()) as usize / BLOCK;
        let mut result = Self {
            direct: None,
            live: None,
            #[cfg(test)]
            latency,
        };
        if !asynchronous || ahead < 2 {
            engine.pad_to_latency(latency);
            result.direct = Some(engine);
            return result;
        }
        engine.pad_to_latency(latency - (ahead * BLOCK) as u32);
        let count = ahead + 4;
        let bus = Arc::new(Bus {
            free: ArrayQueue::new(count),
            jobs: ArrayQueue::new(count),
            ready: ArrayQueue::new(count),
            stop: AtomicBool::new(false),
        });
        for _ in 0..count {
            assert!(bus
                .free
                .push(Box::new(Packet {
                    epoch: 0,
                    index: 0,
                    valid_from: 0,
                    audio: vec![0.; BLOCK * channels],
                    strength: [0.; BLOCK],
                    curve: [Weighting::default(); BLOCK],
                    #[cfg(any(test, feature = "vocal-preview"))]
                    dryness: [0.; BLOCK],
                    activity: Default::default(),
                    recovering: false,
                }))
                .is_ok());
        }
        #[cfg(any(test, feature = "vocal-preview"))]
        let dryness = engine.dryness();
        let queue = bus.clone();
        let worker = thread::spawn(move || {
            let mut expected = None;
            let mut warmup = 0usize;
            while !queue.stop.load(Ordering::Acquire) {
                let Some(mut packet) = queue.jobs.pop() else {
                    thread::park();
                    continue;
                };
                if expected != Some((packet.epoch, packet.index)) {
                    engine.reset();
                    // A dropped input invalidates recurrent history. Pass through
                    // aligned dry until the new model output covers this gap.
                    warmup = if packet.index == 0 {
                        0
                    } else {
                        engine.latency() as usize
                    };
                }
                packet.valid_from = warmup.min(BLOCK);
                warmup = warmup.saturating_sub(BLOCK);
                expected = Some((packet.epoch, packet.index + 1));
                for (i, frame) in packet.audio.chunks_exact_mut(channels).enumerate() {
                    engine.set_weighting(packet.curve[i]);
                    #[cfg(any(test, feature = "vocal-preview"))]
                    engine.set_dryness(packet.dryness[i]);
                    for (ch, sample) in frame.iter_mut().enumerate() {
                        // Spectral Live does not mix dry internally.
                        *sample = engine.process_sample(ch, *sample, 0., packet.strength[i]);
                    }
                }
                packet.activity = engine.activity();
                packet.recovering = engine.recovering();
                assert!(queue.ready.push(packet).is_ok());
            }
        });
        result.live = Some(Box::new(Live {
            bus,
            worker: Some(worker),
            input: None,
            output: None,
            curve: Default::default(),
            #[cfg(any(test, feature = "vocal-preview"))]
            dryness,
            channels,
            epoch: 0,
            position: 0,
            ahead: ahead as u64,
            activity: Default::default(),
            recovering: false,
        }));
        result
    }

    #[cfg(test)]
    pub fn latency(&self) -> u32 {
        self.latency
    }
    pub fn reset(&mut self) {
        if let Some(engine) = &mut self.direct {
            return engine.reset();
        }
        let live = self.live.as_mut().unwrap();
        live.epoch = live.epoch.wrapping_add(1);
        live.position = 0;
        live.activity = Default::default();
        live.recovering = false;
        live.recycle();
    }
    pub fn recovering(&self) -> bool {
        self.direct.as_ref().map_or_else(
            || self.live.as_ref().unwrap().recovering,
            Engine::recovering,
        )
    }
    pub fn activity(&self) -> Activity {
        self.direct
            .as_ref()
            .map_or_else(|| self.live.as_ref().unwrap().activity, Engine::activity)
    }
    pub fn set_weighting(&mut self, curve: Weighting) {
        if let Some(engine) = &mut self.direct {
            return engine.set_weighting(curve);
        }
        self.live.as_mut().unwrap().curve = curve;
    }
    #[cfg(any(test, feature = "vocal-preview"))]
    pub fn set_dryness(&mut self, dryness: f32) {
        if let Some(engine) = &mut self.direct {
            return engine.set_dryness(dryness);
        }
        self.live.as_mut().unwrap().dryness = dryness;
    }
    pub fn process_sample(&mut self, ch: usize, input: f32, dry: f32, strength: f32) -> f32 {
        if let Some(engine) = &mut self.direct {
            return engine.process_sample(ch, input, dry, strength);
        }
        self.live
            .as_mut()
            .unwrap()
            .process(ch, input, dry, strength)
    }
}

impl Live {
    fn recycle(&mut self) {
        // Each queue fits the entire pool, so a checked-out packet always fits.
        if let Some(p) = self.output.take() {
            assert!(self.bus.free.push(p).is_ok());
        }
        if let Some(p) = self.input.take() {
            assert!(self.bus.free.push(p).is_ok());
        }
    }

    fn process(&mut self, ch: usize, sample: f32, dry: f32, strength: f32) -> f32 {
        let i = self.position as usize % BLOCK;
        let index = self.position / BLOCK as u64;
        if i == 0 && ch == 0 {
            if self
                .output
                .as_ref()
                .is_some_and(|p| p.index + self.ahead < index)
            {
                self.recycle();
            }
            self.input = self.bus.free.pop();
            if let Some(p) = &mut self.input {
                p.epoch = self.epoch;
                p.index = index;
            }
            while self.output.is_none() {
                let Some(packet) = self.bus.ready.pop() else {
                    break;
                };
                if packet.epoch == self.epoch && packet.index + self.ahead >= index {
                    self.output = Some(packet);
                    break;
                }
                assert!(self.bus.free.push(packet).is_ok());
            }
            if let Some(packet) = self
                .output
                .as_ref()
                .filter(|p| p.index + self.ahead == index)
            {
                self.activity = packet.activity;
                self.recovering = packet.recovering || packet.valid_from > 0;
            } else {
                self.recovering = index >= self.ahead;
            }
        }
        let offset = i * self.channels + ch;
        if let Some(p) = &mut self.input {
            p.audio[offset] = sample;
            p.strength[i] = strength;
            p.curve[i] = self.curve;
            #[cfg(any(test, feature = "vocal-preview"))]
            {
                p.dryness[i] = self.dryness;
            }
        }
        let wet = self
            .output
            .as_ref()
            .filter(|p| p.index + self.ahead == index && i >= p.valid_from)
            .map_or(dry, |p| p.audio[offset]);
        if ch + 1 == self.channels {
            self.position += 1;
            if i + 1 == BLOCK {
                if let Some(packet) = self.input.take() {
                    assert!(self.bus.jobs.push(packet).is_ok());
                    self.worker.as_ref().unwrap().thread().unpark();
                }
            }
        }
        wet
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.bus.stop.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::Quality;

    #[test]
    fn live_packets_match_synchronous_audio_across_reset() {
        let latency = Engine::maximum_latency(48000.);
        let make = |async_mode| {
            Processor::new(
                Engine::new(48000., 2, Quality::Live).unwrap(),
                2,
                latency,
                async_mode,
            )
        };
        let mut background = make(true);
        let mut reference = make(false);
        assert!(background.live.is_some());
        for pass in 0..2 {
            background.reset();
            reference.reset();
            for block in 0..64 {
                for frame in 0..BLOCK {
                    for ch in 0..2 {
                        let input =
                            ((pass * 100 + block * BLOCK + frame + ch) as f32 * 0.041).sin() * 0.25;
                        let expected = reference.process_sample(ch, input, 0., 0.7);
                        let actual = background.process_sample(ch, input, 0., 0.7);
                        assert!(
                            (expected - actual).abs() < 1e-5,
                            "pass {pass}, block {block}, frame {frame}: {expected} vs {actual}"
                        );
                    }
                }
                // Wait only in the test host. Force the early-result case.
                let live = background.live.as_ref().unwrap();
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
                let due = (block + 1).min(live.ahead as usize + 1);
                while live.bus.ready.len() + usize::from(live.output.is_some()) < due {
                    assert!(std::time::Instant::now() < deadline);
                    thread::yield_now();
                }
            }
        }
    }
}
