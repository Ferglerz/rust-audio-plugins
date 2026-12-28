//! Small-signal 80 W Suitcase preamp and optical pan, factory figure 11-8.
use crate::circuit::HARP_GROUP_FACTOR;
use crate::harp_network::{Filter, Network};

// Nominal 5 uF astable, 22k base feeds and 50k speed rheostat.
// Endpoint periods from research/peterson_lfo.cir.
pub const MIN_HZ: f64 = 1.92;
pub const MAX_HZ: f64 = 7.23;

pub struct PetersonPreamp {
    filter: Filter<27>,
    rate: f64,
    eq_ratios: [f64; 2],
    setting: (f64, f64, f64),
}

impl PetersonPreamp {
    pub fn new(rate: f64) -> Self {
        let mut preamp = Self {
            filter: Filter::default(),
            rate,
            eq_ratios: [1.; 2],
            setting: (-1., -1., -1.),
        };
        preamp.set(1., 0.5, 0.5);
        preamp
    }

    pub fn set_eq_ratios(&mut self, ratios: [f64; 2]) {
        if self.eq_ratios != ratios {
            self.eq_ratios = ratios;
            let (volume, bass, treble) = self.setting;
            self.setting.0 = -1.;
            self.set(volume, bass, treble);
        }
    }
    pub fn set(&mut self, volume: f64, bass: f64, treble: f64) {
        let setting = pots(volume, bass, treble);
        if setting != self.setting {
            self.setting = setting;
            let circuit: Network<28, 27> = preamp_network(self.rate, setting, self.eq_ratios);
            circuit.compile(26, &mut self.filter);
            self.filter.fold_three_steps();
        }
    }

    pub fn tick(&mut self, harp: f64) -> f64 {
        self.filter.tick(harp)
    }
}

fn pots(volume: f64, bass: f64, treble: f64) -> (f64, f64, f64) {
    (
        volume.clamp(0., 1.),
        bass.clamp(0., 1.),
        treble.clamp(0., 1.),
    )
}

fn preamp_network<const N: usize, const S: usize>(
    rate: f64,
    (volume, bass, treble): (f64, f64, f64),
    ratios: [f64; 2],
) -> Network<N, S> {
    let mut n = Network::new(3. * rate, 1, HARP_GROUP_FACTOR, 0.);
    // Local supply, input pair and AC-coupled send to the tone network.
    n.resistor(0, 2, 3.3e3);
    n.capacitor(2, 0, 100e-6);
    n.capacitor(1, 3, 0.22e-6);
    n.resistor(2, 3, 390e3);
    n.resistor(3, 0, 33e3);
    n.resistor(2, 4, 12e3);
    n.resistor(5, 0, 1.5e3);
    n.resistor(6, 0, 4.7e3);
    n.capacitor(6, 7, 5e-6);

    // Treble's feed and return resistors are in series with the pot ends.
    n.resistor(7, 8, 6.8e3 + 100e3 * (1. - treble));
    n.resistor(8, 15, 6.8e3 + 100e3 * treble);
    n.capacitor(8, 12, 4.7e-9 / ratios[1]);
    n.resistor(7, 9, 6.8e3);
    n.resistor(9, 10, 100e3 * (1. - bass));
    n.resistor(10, 11, 100e3 * bass);
    n.resistor(11, 15, 6.8e3);
    n.capacitor(9, 10, 0.1e-6 / ratios[0]);
    n.capacitor(10, 11, 0.1e-6 / ratios[0]);
    n.resistor(10, 12, 22e3);
    n.capacitor(12, 13, 47e-9);

    // Collector-feedback Darlington, low-pass follower and loudness return.
    n.resistor(13, 0, 390e3);
    n.resistor(15, 13, 1e6);
    n.resistor(2, 15, 12e3);
    n.resistor(15, 16, 6.8e3);
    n.resistor(16, 17, 68e3);
    n.capacitor(17, 0, 470e-12);
    n.capacitor(16, 18, 4.7e-9);
    n.resistor(18, 0, 6.8e3);
    n.resistor(18, 19, 100e3 * (1. - volume));
    n.resistor(19, 20, 100e3 * volume);
    n.resistor(18, 21, 10e3);
    n.capacitor(21, 20, 1e-9);
    n.resistor(20, 22, 100.);
    n.capacitor(22, 0, 1e-6);

    // Buffer up to the optical branch's 3.3 kΩ return.
    n.capacitor(19, 23, 0.22e-6);
    n.resistor(24, 23, 100e3);
    n.resistor(23, 0, 100e3);
    n.resistor(0, 24, 1.5e3);
    n.capacitor(24, 0, 50e-6);
    n.resistor(25, 0, 4.7e3);
    n.capacitor(25, 26, 5e-6);
    n.resistor(26, 0, 3.3e3);

    // Q1–Q6 at the bias point of research/peterson_audio.cir (ngspice
    // "op", then "show q1 q2 q3 q4 q5 q6"). Capacitances are in pF.
    // Q1's base-collector capacitance is in parallel with the drawn 330 pF.
    #[rustfmt::skip]
        let transistors = [
            ([4, 3, 5],   9.706619e-3, 4.447436e-5, 2.300651e-6, 21.1375, 330. + 1.70704),
            ([2, 4, 6],   7.754685e-2, 3.760602e-4, 1.945353e-5, 62.4627, 2.32546),
            ([15, 13, 14], 1.393991e-4, 6.767981e-7, 3.501060e-8, 14.1984, 2.34968),
            ([15, 14, 0], 2.898774e-2, 1.400387e-4, 7.244179e-6, 33.0373, 2.25229),
            ([2, 17, 18], 1.905969e-2, 8.723066e-5, 4.512428e-6, 26.9434, 1.70011),
            ([24, 23, 25], 7.966088e-2, 3.578455e-4, 1.851129e-5, 63.7164, 1.59854),
        ];
    for ([c, b, e], gm, gpi, go, cpi, cmu) in transistors {
        n.transconductance(c, e, b, gm);
        n.resistor(b, e, 1. / gpi);
        n.resistor(c, e, 1. / go);
        n.capacitor(b, e, cpi * 1e-12);
        n.capacitor(b, c, cmu * 1e-12);
    }
    n
}

/// Harp EMF to the two loaded J1 pins, in volts. The three external currents
/// terminate the variable optical and intensity resistors at each harp sample.
pub struct PetersonJ1 {
    filter: Filter<37, 10, 11>,
    rate: f64,
    eq_ratios: [f64; 2],
    setting: (f64, f64, f64),
}

impl PetersonJ1 {
    pub fn new(rate: f64) -> Self {
        let mut circuit = Self {
            filter: Filter::default(),
            rate,
            eq_ratios: [1.; 2],
            setting: (-1., -1., -1.),
        };
        circuit.set(1., 0.5, 0.5);
        circuit
    }

    pub fn set_eq_ratios(&mut self, ratios: [f64; 2]) {
        if self.eq_ratios != ratios {
            self.eq_ratios = ratios;
            let (volume, bass, treble) = self.setting;
            self.setting.0 = -1.;
            self.set(volume, bass, treble);
        }
    }
    pub fn set(&mut self, volume: f64, bass: f64, treble: f64) {
        let setting = pots(volume, bass, treble);
        if self.setting == setting {
            return;
        }
        self.setting = setting;
        let mut n: Network<39, 37> = preamp_network(self.rate, setting, self.eq_ratios);
        let (optical, mix, rail, bias) = (26, 27, 28, 29);
        n.resistor(optical, mix, 10e3);
        n.resistor(0, rail, 4.7e3);
        n.capacitor(rail, 0, 100e-6);
        n.resistor(rail, bias, 47e3);
        n.resistor(bias, 0, 47e3);
        n.capacitor(bias, 0, 10e-6);
        // Identical selected 2N3392s biased at 1.137 mA in the J1 deck.
        for (tap, base, emitter, pin) in [(30, 31, 32, 33), (34, 35, 36, 37)] {
            n.resistor(mix, tap, 47e3);
            n.capacitor(tap, base, 0.22e-6);
            n.resistor(bias, base, 100e3);
            n.transconductance(rail, emitter, base, 0.0439316);
            n.resistor(base, emitter, 1. / 0.000204227);
            n.resistor(rail, emitter, 1. / 1.05646e-5);
            n.capacitor(base, emitter, 42.1136e-12);
            n.capacitor(base, rail, 1.80711e-12);
            n.resistor(emitter, 0, 4.7e3);
            n.capacitor(emitter, pin, 5e-6);
            n.resistor(pin, 0, 10e3); // power-module input trimmer
        }
        let ports = [(optical, 30), (optical, 34), (mix, 0)];
        let mut fine = Filter::default();
        n.compile_ports(
            &ports,
            [ports[0], ports[1], ports[2], (33, 0), (37, 0)],
            &mut fine,
        );
        fine.fold_j1_steps(&mut self.filter);
    }

    /// Solve V = Vopen + Z I with V = -R I for the two ORP61s and R1A.
    /// The three port impedances come from the same circuit as the jack
    /// outputs, so their currents also load the upstream 5 µF / 3.3 kΩ node.
    pub fn tick(&mut self, harp: f64, resistances: [f64; 3]) -> [f64; 2] {
        let z = self.filter.feedthrough();
        let [a, b, c] = std::array::from_fn(|k| z[0][k + 1]);
        let [d, e, f] = std::array::from_fn(|k| z[1][k + 1]);
        let [g, h, k] = std::array::from_fn(|k| z[2][k + 1]);
        let [r1, r2, pot] = resistances;
        let a = a + r1;
        let d = d / a;
        let g = g / a;
        let e = e + r2 - d * b;
        let f = f - d * c;
        let h = (h - g * b) / e;
        let k = k + pot.max(0.01) - g * c - h * f;
        // The photocell currents follow the waveform on each fine step.
        // Holding those currents for all three steps creates a phase error
        // at the quiet pin when R1A is grounded.
        let mut input = [0.; 10];
        input[0] = harp;
        for step in 0..3 {
            let port = 3 * step;
            let x = -self.filter.voltage(port, &input);
            let y = -self.filter.voltage(port + 1, &input) - d * x;
            let i3 = (-self.filter.voltage(port + 2, &input) - g * x - h * y) / k;
            let i2 = (y - f * i3) / e;
            let i1 = (x - b * i2 - c * i3) / a;
            input[port + 1..port + 4].copy_from_slice(&[i1, i2, i3]);
        }
        let pins = [
            self.filter.voltage(9, &input),
            self.filter.voltage(10, &input),
        ];
        self.filter.advance(&input);
        pins
    }
}

pub(crate) struct Peterson {
    pub(crate) preamp: PetersonJ1,
    phase: f64,
    rate: f64,
    lamp: [f64; 2],
    cell: [f64; 2],
    thermal: [f64; 2],
    photo: [f64; 2],
}

impl Peterson {
    const LIT: f64 = 1. / 2e3;
    const DARK: f64 = 1. / 2e6;

    pub(crate) fn new(rate: f64, oversample: usize) -> Self {
        let alpha = |ms: f64| -(-1000. / (rate * ms)).exp_m1();
        Self {
            preamp: PetersonJ1::new(rate * oversample as f64),
            phase: 0.,
            rate,
            lamp: [1.; 2],
            cell: [1.; 2],
            // The 50 ms heating estimate fits the published Peterson envelope at 5 Hz.
            thermal: [alpha(50.), alpha(24.)],
            photo: [alpha(6.), alpha(16.)],
        }
    }

    pub(crate) fn clear_audio(&mut self) {
        self.preamp.filter.reset();
    }

    pub(crate) fn clear(&mut self) {
        self.clear_audio();
        self.phase = 0.;
        self.lamp = [1.; 2];
        self.cell = [1.; 2];
    }

    pub(crate) fn audio(&mut self, harp: f64, resistances: [f64; 3]) -> [f64; 2] {
        // Preserve the prior 1 kHz, vibrato-off jack-to-host alignment.
        // In ngspice J1-2 / the previous unloaded optical node is 0.96555815.
        self.preamp
            .tick(harp, resistances)
            .map(|v| v * (0.0645 / 0.96555815))
    }

    pub(crate) fn resistances(&mut self, hz: f64, intensity: f64, vibrato_on: bool) -> [f64; 3] {
        self.phase = (self.phase + hz / self.rate).fract();
        let mut branches = [0.; 2];
        for (ch, branch) in branches.iter_mut().enumerate() {
            // Zero is the host's S1 off position. CR5/CR6 provide a return
            // for both lamps there. Their equal steady illumination is nominal.
            let drive = f64::from(!vibrato_on || (self.phase < 0.5) == (ch == 0));
            let lamp = &mut self.lamp[ch];
            *lamp += self.thermal[usize::from(drive < *lamp)] * (drive - *lamp);
            // Light output rises steeply with filament temperature. The incident
            // illuminance and cell time constants are provisional.
            let light = lamp.powi(3);
            let cell = &mut self.cell[ch];
            *cell += self.photo[usize::from(light < *cell)] * (light - *cell);
            *branch = 1. / (Self::DARK + *cell * (Self::LIT - Self::DARK));
        }
        let pot = 50e3 * (1. - intensity).powi(2);
        [branches[0], branches[1], pot]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    #[test]
    fn low_e_reaches_both_j1_pins_with_the_loaded_spice_gain() {
        // E1, unity harp EMF, centered EQ, full volume. Freeze opposite
        // cells at the half-intensity stop to expose a missing cap or a pin swap.
        let fs = 48000. * 4.;
        let hz = 440. * 2f64.powf((28. - 69.) / 12.);
        let mut preamp = PetersonJ1::new(fs);
        let mut real = [0.; 2];
        let mut imag = [0.; 2];
        for i in 0..fs as usize {
            let pins = preamp.tick(f64::from(i == 0), [2000., 2e6, 12500.]);
            let (sin, cos) = (TAU * hz * i as f64 / fs).sin_cos();
            for ch in 0..2 {
                real[ch] += pins[ch] * cos;
                imag[ch] -= pins[ch] * sin;
            }
        }
        for (ch, spice_db) in [12.16711, 4.31557].into_iter().enumerate() {
            let db = 20. * real[ch].hypot(imag[ch]).log10();
            assert!((db - spice_db).abs() < 0.002, "J1 pin {}, {db} dB", ch + 2);
        }
    }

    #[test]
    fn half_intensity_tracks_both_loaded_j1_pins() {
        // Reference: check_peterson_j1.py, 1 kHz carrier, 5 Hz pan,
        // 12.5k R1A, and 10k at each J1 output.
        for rate in [44_100, 48_000, 96_000] {
            let mut pan = Peterson::new(f64::from(rate), 1);
            // Turning S1 off while the host ramps R1A must keep both lit
            // lamps equally bright, including on the first block after reset.
            assert_eq!(pan.resistances(5., 0.7, false)[..2], [2000.; 2]);
            assert_eq!(pan.resistances(5., 0., false), [2000., 2000., 50000.]);
            let body: Vec<_> = (0..2 * rate + 1)
                .filter_map(|i| {
                    let resistances = pan.resistances(5., 0.5, true);
                    let tone = (TAU * 1000. * i as f64 / rate as f64).sin();
                    let pins = pan.audio(tone, resistances);
                    (i >= rate).then_some(pins)
                })
                .collect();
            let mut lo = [f64::INFINITY; 3];
            let mut hi = [0_f64; 3];
            let mut left_cycle = [0.; 200];
            // Uniform 1 ms RMS windows, including at 44.1 kHz where the
            // 1 kHz carrier period is a fractional number of host samples.
            for ms in 0..1000 {
                let mut power = [0.; 3];
                for j in 0..48 {
                    let pos = f64::from(ms * 48 + j) * f64::from(rate) / 48000.;
                    let i = pos as usize;
                    let [l, r] = std::array::from_fn(|ch| {
                        body[i][ch] + pos.fract() * (body[i + 1][ch] - body[i][ch])
                    });
                    for (p, v) in power.iter_mut().zip([l, r, (l + r) * 0.5]) {
                        *p += v * v;
                    }
                }
                for n in 0..3 {
                    let rms = (power[n] / 48.).sqrt();
                    lo[n] = lo[n].min(rms);
                    hi[n] = hi[n].max(rms);
                    if n == 0 && ms < 200 {
                        left_cycle[ms as usize] = rms;
                    }
                }
                if ms == 75 {
                    assert!(power[0] > power[1]);
                }
            }
            for (n, expected) in [7.396, 7.396, 1.317].into_iter().enumerate() {
                let depth = 20. * (hi[n] / lo[n]).log10();
                assert!(
                    (depth - expected).abs() < 0.10,
                    "{rate} Hz, channel {n}: {depth}"
                );
            }
            let trough = (0..200)
                .min_by(|&a, &b| left_cycle[a].total_cmp(&left_cycle[b]))
                .unwrap();
            left_cycle.rotate_left(trough);
            let crossing = |fraction| {
                let threshold = lo[0] + fraction * (hi[0] - lo[0]);
                left_cycle.iter().position(|&v| v >= threshold).unwrap()
            };
            let opening_ms = crossing(0.8) - crossing(0.2);
            assert!(
                (26..=29).contains(&opening_ms),
                "{rate} Hz: {opening_ms} ms opening"
            );
            for _ in 0..2 * rate {
                pan.resistances(5., 0., false);
            }
            assert!(pan.resistances(5., 0., false)[..2]
                .iter()
                .all(|r| (r - 2000.).abs() < 1e-6));
        }
    }

    #[test]
    fn steady_tone_measures_opposed_envelopes_and_mono_overlap() {
        let rate = 48_000.;
        for hz in [MIN_HZ, 5., MAX_HZ] {
            let mut preamp = Peterson::new(rate, 1);
            let mut envelope = Vec::new();
            let mut power = [0.; 3];
            for i in 0..144_000 {
                let optics = preamp.resistances(hz, 1., true);
                let [l, r] = preamp.audio((TAU * 1000. * i as f64 / rate).sin(), optics);
                for (p, x) in power.iter_mut().zip([l, r, (l + r) * 0.5]) {
                    *p += x * x;
                }
                if (i + 1) % 48 == 0 {
                    if i >= 48_000 {
                        envelope.push(power.map(|p| (p / 48.).sqrt()));
                    }
                    power = [0.; 3];
                }
            }
            let extrema = |ch: usize| {
                envelope
                    .iter()
                    .map(|v| v[ch])
                    .fold((f64::INFINITY, 0_f64), |(lo, hi), x| (lo.min(x), hi.max(x)))
            };
            for ch in 0..2 {
                let (lo, hi) = extrema(ch);
                let db = 20. * (hi / lo).log10();
                let threshold = |fraction| lo + (hi - lo) * fraction;
                let crossings = |fraction: f64, rising| {
                    envelope
                        .windows(2)
                        .enumerate()
                        .filter_map(|(i, w)| {
                            let y = threshold(fraction);
                            let cross = if rising {
                                w[0][ch] < y && w[1][ch] >= y
                            } else {
                                w[0][ch] >= y && w[1][ch] < y
                            };
                            cross.then_some(i)
                        })
                        .collect::<Vec<_>>()
                };
                let duration = |rising| {
                    let (a, b) = if rising { (0.1, 0.9) } else { (0.9, 0.1) };
                    let start = crossings(a, rising)[0];
                    crossings(b, rising)
                        .into_iter()
                        .find(|&i| i > start)
                        .unwrap()
                        - start
                };
                let peaks = crossings(0.5, true);
                let period = (peaks.last().unwrap() - peaks[0]) as f64 / (peaks.len() - 1) as f64;
                let rise = duration(true);
                let fall = duration(false);
                assert!((1000. / period - hz).abs() < 0.04);
                assert!(
                    db > 4. && db < 40. && (2..120).contains(&rise) && (2..120).contains(&fall)
                );
                eprintln!("{hz} Hz channel {ch}: rise {rise} ms, fall {fall} ms, depth {db:.2} dB");
            }
            let (lo, hi) = extrema(2);
            let ripple = 20. * (hi / lo).log10();
            assert!(lo > 0.1 && ripple < 6.);
            // Envelopes are measured every millisecond. Compare at the
            // fractional half-period, including speeds off the millisecond grid.
            let delay = 500. / hz;
            let samples = delay.floor() as usize;
            for (left, opposite) in envelope.iter().zip(envelope[samples..].windows(2)) {
                let right = opposite[0][1] + delay.fract() * (opposite[1][1] - opposite[0][1]);
                assert!(
                    (left[0] - right).abs() < 0.006,
                    "{hz} Hz half-cycle error {}",
                    left[0] - right
                );
            }
            eprintln!("{hz} Hz mono ripple {ripple:.2} dB");
        }
    }
}
