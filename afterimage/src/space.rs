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
        self.data[self.pos] = value;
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
        self.harmony = crate::harmony::Harmony::new(self.rate);
    }

    pub fn tick(&mut self, input: [f32; 2]) -> [f32; 2] {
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
            reflected - self.bass_loss[i] * self.low[i]
        });
        self.harmony.damp(&mut feedback);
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
                let y = space.tick([excitation; 2]);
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
            let outputs = [original.tick([x; 2]), following.tick([x; 2])];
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
}
