//! Four short allpasses build early density. The eight feedback delays use
//! an orthogonal Householder reflection and a per-line RT60 coefficient.
struct Delay {
    data: Vec<f32>,
    pos: usize,
}
impl Delay {
    fn new(rate: f32, ms: f32) -> Self {
        Self {
            data: vec![0.; (rate * ms * 0.001).round().max(1.) as usize],
            pos: 0,
        }
    }
    fn read(&self) -> f32 {
        self.data[self.pos]
    }
    fn write(&mut self, value: f32) {
        self.data[self.pos] = crate::flush_tiny(value);
        self.pos += 1;
        if self.pos == self.data.len() {
            self.pos = 0;
        }
    }
    fn allpass(&mut self, x: f32) -> f32 {
        let delayed = self.read();
        let y = delayed - 0.62 * x;
        self.write(x + 0.62 * y);
        y
    }
    fn reset(&mut self) {
        self.data.fill(0.);
        self.pos = 0;
    }
}

pub struct Space {
    pub harmony: crate::harmony::Harmony,
    pub(crate) linger: crate::linger::Linger,
    rate: f32,
    diffusers: [Delay; 4],
    lines: [Delay; 8],
    feedback: [f32; 8],
    low: [f32; 8],
    bass_loss: [f32; 8],
    damping: f32,
    decay: f32,
}

impl Space {
    pub fn new(rate: f32) -> Self {
        let mut space = Self {
            harmony: crate::harmony::Harmony::new(rate),
            linger: crate::linger::Linger::new(rate),
            rate,
            diffusers: [4.7, 7.3, 9.1, 5.3].map(|ms| Delay::new(rate, ms)),
            lines: [31.1, 37.7, 43.3, 47.9, 53.3, 59.3, 67.1, 73.7].map(|ms| Delay::new(rate, ms)),
            feedback: [0.; 8],
            low: [0.; 8],
            bass_loss: [0.; 8],
            damping: 1. - (-std::f32::consts::TAU * 550. / rate).exp(),
            decay: 0.,
        };
        space.set_decay(16.);
        space
    }

    pub fn set_decay(&mut self, seconds: f32) {
        if seconds == self.decay {
            return;
        }
        self.decay = seconds;
        self.feedback = std::array::from_fn(|i| {
            0.001_f32.powf(self.lines[i].data.len() as f32 / (seconds * self.rate))
        });
        // At DC the line gain is cubed, giving bass one third of the treble RT60.
        self.bass_loss = self.feedback.map(|gain| 1. - gain * gain);
    }

    pub fn reset(&mut self) {
        for line in self.diffusers.iter_mut().chain(self.lines.iter_mut()) {
            line.reset();
        }
        self.low.fill(0.);
        self.set_decay(16.);
        self.harmony = crate::harmony::Harmony::new(self.rate);
        self.linger.reset();
    }

    pub fn tick(&mut self, mut input: [f32; 2], clear: f32) -> [f32; 2] {
        self.linger.attenuate_input(&mut input);
        let l = self.diffusers[0].allpass(input[0]);
        let l = self.diffusers[1].allpass(l);
        let r = self.diffusers[2].allpass(input[1]);
        let r = self.diffusers[3].allpass(r);
        let taps: [f32; 8] = std::array::from_fn(|i| self.lines[i].read());
        let twice_mean = 0.25 * taps.iter().sum::<f32>();
        let excitation = [l, r, -r, l, -l, -r, r, -l];
        let mut feedback = std::array::from_fn(|i| {
            let reflected = taps[i] - twice_mean;
            self.low[i] += self.damping * (reflected - self.low[i]);
            self.low[i] = crate::flush_tiny(self.low[i]);
            reflected - self.bass_loss[i] * self.low[i]
        });
        self.harmony.damp(&mut feedback);
        self.linger.damp(&mut feedback, clear);
        for i in 0..8 {
            self.lines[i].write(0.28 * excitation[i] + self.feedback[i] * feedback[i]);
        }
        [
            0.5 * (taps[0] + taps[1] - taps[4] + taps[6]),
            0.5 * (taps[2] - taps[3] + taps[5] + taps[7]),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    #[test]
    fn bass_decays_faster_than_treble_in_the_feedback_network() {
        fn loss(hz: f32) -> f64 {
            let mut space = Space::new(48000.);
            space.set_decay(4.);
            let mut power = [0.; 2];
            for i in 0..96000 {
                let t = i as f32 / 48000.;
                let excitation = if i < 24000 {
                    (TAU * hz * t).sin() * (std::f32::consts::PI * t / 0.5).sin().powi(2)
                } else {
                    0.
                };
                let y = space.tick([excitation; 2], 0.);
                let energy = y.into_iter().map(|v| (v as f64).powi(2)).sum::<f64>();
                if (28800..38400).contains(&i) {
                    power[0] += energy;
                }
                if (76800..86400).contains(&i) {
                    power[1] += energy;
                }
            }
            10. * (power[1] / power[0]).log10()
        }
        let (bass, treble) = (loss(95.), loss(3200.));
        assert!(bass < treble - 12., "bass {bass} dB, treble {treble} dB");
    }

    #[test]
    fn departure_damps_energy_already_in_feedback_and_preserves_shared_tones() {
        let rate = 48000.;
        let c_major = [261.63, 329.63, 392., 0., 0., 0.];
        let a_minor = [261.63, 329.63, 440., 0., 0., 0.];
        let (mut original, mut following) = (Space::new(rate), Space::new(rate));
        let mut power = [[[[0f64; 2]; 2]; 3]; 2];
        for i in 0..120000 {
            let t = i as f32 / rate;
            if i % 480 == 0 {
                following
                    .harmony
                    .observe(if t < 1. { c_major } else { a_minor }, 0.01);
            }
            let x = if t < 1. {
                c_major[..3]
                    .iter()
                    .map(|hz| 0.16 * (TAU * hz * t).sin())
                    .sum()
            } else {
                0.
            };
            let outputs = [original.tick([x; 2], 0.), following.tick([x; 2], 0.)];
            if (1.65..2.15).contains(&t) {
                let window = 0.5 - 0.5 * (TAU * (t - 1.65) / 0.5).cos();
                for (bands, channels) in power.iter_mut().zip(outputs) {
                    for (band, hz) in bands.iter_mut().zip(c_major) {
                        let (sin, cos) = (TAU * hz * t).sin_cos();
                        for (quadrature, y) in band.iter_mut().zip(channels) {
                            quadrature[0] += (window * y * cos) as f64;
                            quadrature[1] += (window * y * sin) as f64;
                        }
                    }
                }
            }
        }
        let levels = power.map(|bands| {
            bands.map(|channels| channels.into_iter().flatten().map(|x| x * x).sum::<f64>())
        });
        let changes: [f64; 3] =
            std::array::from_fn(|i| 10. * (levels[1][i] / levels[0][i]).log10());
        assert!(changes[2] < -6., "departing G change {changes:?} dB");
        assert!(
            changes[..2].iter().all(|db| db.abs() < 3.),
            "shared C/E changes {changes:?} dB"
        );
    }

    fn quadrature(y: f32, hz: f32, t: f32, window: f32, acc: &mut [f64; 2]) {
        let (sin, cos) = (TAU * hz * t).sin_cos();
        acc[0] += (window * y * cos) as f64;
        acc[1] += (window * y * sin) as f64;
    }

    #[test]
    fn clear_holds_a_ringing_pitch_and_lets_a_new_one_through() {
        let rate = 48000.;
        let (g, a) = (392., 880.);
        let chord = |t: f32| {
            if t < 1.35 {
                [261.63, 329.63, g]
            } else {
                [523.25, 659.25, a]
            }
        };
        let mut level = [0f64; 2];
        for clear in [0., 1.] {
            let mut space = Space::new(rate);
            space.set_decay(14.);
            let (mut old, mut new) = ([0f64; 2], [0f64; 2]);
            for i in 0..(rate * 2.05) as usize {
                let t = i as f32 / rate;
                if i % 480 == 0 {
                    let sounding = chord(t);
                    space
                        .linger
                        .observe([sounding[0], sounding[1], sounding[2], 0., 0., 0.]);
                }
                let x = chord(t).iter().map(|hz| 0.11 * (TAU * hz * t).sin()).sum();
                let y = space.tick([x; 2], clear);
                assert!(y
                    .iter()
                    .all(|sample| sample.is_finite() && sample.abs() < 4.));
                if clear == 1. && (1.15..1.32).contains(&t) {
                    assert!(
                        space.linger.gain(g) < 0.4,
                        "held G gain {} at {t}",
                        space.linger.gain(g)
                    );
                    assert_eq!(space.linger.gain(a), 1.);
                }
                if (1.5..1.95).contains(&t) {
                    let window = 0.5 - 0.5 * (TAU * (t - 1.5) / 0.45).cos();
                    quadrature(y[0], g, t, window, &mut old);
                    quadrature(y[0], a, t, window, &mut new);
                }
            }
            let old = old[0] * old[0] + old[1] * old[1];
            let new = new[0] * new[0] + new[1] * new[1];
            if clear == 0. {
                level = [old, new];
            } else {
                let departed = 10. * (old / level[0]).log10();
                let arrived = 10. * (new / level[1]).log10();
                assert!(
                    departed < -6.,
                    "departed G {departed} dB, new A {arrived} dB"
                );
                assert!(
                    arrived > -3.5,
                    "departed G {departed} dB, new A {arrived} dB"
                );
            }
        }
    }

    #[test]
    fn clear_keeps_the_same_pitch_down_until_the_ring_recovers() {
        let rate = 48000.;
        let hz = 220.;
        let replay = |gap: f32| {
            let mut space = Space::new(rate);
            space.set_decay(14.);
            let mut acc = [0f64; 2];
            let replay_at = 1.3 + gap;
            let end = replay_at + 0.5;
            for i in 0..(rate * end) as usize {
                let t = i as f32 / rate;
                let sounding = t < 1.25 || t >= replay_at;
                if i % 480 == 0 {
                    space.linger.observe(if sounding {
                        [hz, 0., 0., 0., 0., 0.]
                    } else {
                        [0.; 6]
                    });
                }
                let x = if sounding {
                    0.16 * (TAU * hz * t).sin()
                } else {
                    0.
                };
                let y = space.tick([x; 2], 1.);
                let start = replay_at + 0.12;
                if (start..end).contains(&t) {
                    let window = 0.5 - 0.5 * (TAU * (t - start) / 0.38).cos();
                    quadrature(y[0], hz, t, window, &mut acc);
                }
                if gap < 0.1 && (replay_at..replay_at + 0.12).contains(&t) {
                    assert!(
                        space.linger.gain(hz) < 0.45,
                        "restrike gain {} after {gap}s",
                        space.linger.gain(hz)
                    );
                }
            }
            acc[0] * acc[0] + acc[1] * acc[1]
        };
        let soon = replay(0.05);
        let later = replay(1.1);
        let change = 10. * (later / soon).log10();
        assert!(
            change > 6.,
            "recovered restrike {change} dB above the early one"
        );
    }
}
