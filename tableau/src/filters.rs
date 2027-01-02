//! Three stereo filter paths per voice. Coefficients update on the modulation
//! clock, while the integrators run at the oversampled audio rate.
mod classic;
use classic::Classic;
use crate::{patch::*, waves::shape};
use rustfft::num_complex::Complex32;
use std::f32::consts::PI;

#[derive(Default, Clone, Copy)]
struct State {
    s1: f32,
    s2: f32,
}

#[derive(Clone, Copy, Default)]
struct Coeff {
    g: f32,
    damping: f32,
    norm: f32,
    mode: f32,
    bridge: f32,
}

impl Coeff {
    fn new(g: f32, damping: f32, mode: f32, bridge: f32) -> Self {
        Self {
            g,
            damping,
            norm: (1. + g * (g + damping)).recip(),
            mode,
            bridge,
        }
    }
    #[inline]
    fn tick(self, state: &mut State, input: f32) -> (f32, f32) {
        let hp = (input - (self.damping + self.g) * state.s1 - state.s2) * self.norm;
        let bp = self.g * hp + state.s1;
        state.s1 = self.g * hp + bp;
        let lp = self.g * bp + state.s2;
        state.s2 = self.g * bp + lp;
        let [w_lp, w_bp, w_hp] = crate::waves::shape_weights(self.mode, self.bridge);
        (w_lp * lp + w_bp * bp + w_hp * hp, bp)
    }
    fn response(self, w: f32) -> (Complex32, Complex32) {
        let omega = w / self.g;
        let denom = Complex32::new(1. - omega * omega, self.damping * omega);
        let [w_lp, w_bp, w_hp] = crate::waves::shape_weights(self.mode, self.bridge);
        (
            Complex32::new(w_lp - w_hp * omega * omega, omega * w_bp) / denom,
            Complex32::new(0., omega) / denom,
        )
    }
}

#[derive(Default, Clone, Copy)]
pub struct Section {
    first: Coeff,
    second: Coeff,
    linear_weights: [f32; 4],
    wet: f32,
}

pub fn tracked(k: &[f32; N], j: usize, note: f32) -> f32 {
    k[FILTER_KEYS[j]] + k[FILTER_TRACKS[j]] * (note - 60.) / (12. * 9.55)
}

fn quadrant_linear_weights(k: &[f32; N], j: usize) -> [f32; 4] {
    let [x, y] = core_axes(j);
    let weights = core_weights(k[x], k[y]);
    let mut linear = [0.; 4];
    for (id, w) in core_corners(j).into_iter().zip(weights) {
        let kind = crate::studio::pick(k[id], crate::studio::CORES.len());
        if kind <= crate::studio::CORE_BELL {
            linear[kind] += w;
        }
    }
    linear
}

impl Section {
    pub fn new(k: &[f32; N], j: usize, note: f32, rate: f32) -> Self {
        let cut = FILTER_KEYS[j];
        let g = (PI * (cutoff(tracked(k, j, note)) / rate).min(0.225)).tan();
        let damping = 1.85 - 1.69 * k[cut + 1];
        let mode = k[cut + 2];
        let bridge = k[FILTER_MODE_Y[j]];
        Self {
            first: Coeff::new(g, damping, mode, bridge),
            second: Coeff::new(g, std::f32::consts::SQRT_2, mode, bridge),
            linear_weights: quadrant_linear_weights(k, j),
            wet: k[FILTER_MIX[j]],
        }
    }
    #[inline(always)]
    fn linear(self, state: &mut [State; 2], x: f32) -> f32 {
        let [w_svf, w_cas, w_notch, w_bell] = self.linear_weights;
        let (svf, bp) = self.first.tick(&mut state[0], x);
        if w_cas == 0. && w_notch == 0. && w_bell == 0. {
            return w_svf * svf;
        }
        let mut out = w_svf * svf;
        if w_cas > 0. {
            // Butterworth damping on the second stage avoids another
            // large resonance peak while retaining the steeper skirt.
            out += w_cas * self.second.tick(&mut state[1], svf).0;
        }
        if w_notch > 0. || w_bell > 0. {
            let band = bp * self.first.damping;
            if w_notch > 0. {
                out += w_notch * (x - (1. + self.first.mode) * band);
            }
            if w_bell > 0. {
                out += w_bell * (x + (1.5 - 2.25 * self.first.mode) * band);
            }
        }
        out
    }
    #[inline(always)]
    fn output(self, wet: f32, x: f32) -> f32 {
        if self.wet == 1. {
            wet
        } else {
            x + self.wet * (wet - x)
        }
    }
    #[inline]
    fn tick(self, state: &mut [State; 2], x: f32) -> f32 {
        self.output(self.linear(state, x), x)
    }

    // Small-signal transfer before nonlinear shaping. The bilinear transform
    // matches the two-times-oversampled processing path.
    pub fn magnitude(self, hz: f32, rate: f32, k: &[f32; N], j: usize) -> f32 {
        let w = (PI * (hz / rate).min(0.49)).tan();
        let (svf, bp) = self.first.response(w);
        let cascade = svf * self.second.response(w).0;
        let band = bp * self.first.damping;
        let unity = Complex32::new(1., 0.);
        let notch = unity - band * (1. + self.first.mode);
        let bell = unity + band * (1.5 - 2.25 * self.first.mode);
        let linear = [svf, cascade, notch, bell];
        let [x, y] = core_axes(j);
        let weights = core_weights(k[x], k[y]);
        let mut wet = Complex32::new(0., 0.);
        for (id, weight) in core_corners(j).into_iter().zip(weights) {
            if weight == 0. {
                continue;
            }
            let kind = crate::studio::pick(k[id], crate::studio::CORES.len());
            let resp = if kind <= crate::studio::CORE_BELL {
                linear[kind]
            } else if (classic::SEM..=classic::OTA).contains(&kind) {
                Classic::new(
                    kind,
                    self.first.g,
                    k[FILTER_KEYS[j] + 1],
                    self.first.mode,
                    self.first.bridge,
                )
                .response(w)
            } else {
                svf
            };
            wet += resp * weight;
        }
        (unity + (wet - unity) * self.wet).norm()
    }
}

/// Link gains are indexed by chain position. Output gains, buses and filter
/// state are indexed by filter identity, even when the order changes.
#[derive(Clone, Copy, Default)]
pub(crate) struct Chain {
    pub order: [usize; FILTERS],
    pub links: [f32; 2],
    pub gains: [f32; FILTERS],
}

impl Chain {
    /// Gains reaching the mix after the links divert part of each output.
    pub fn output_gains(self) -> [f32; FILTERS] {
        let mut output = self.gains;
        output[self.order[0]] *= 1. - self.links[0];
        output[self.order[1]] *= 1. - self.links[1];
        output
    }

    pub fn new(k: &[f32; N]) -> Self {
        let order = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ][crate::studio::pick(k[CHAIN_ORDER], 6)];
        let links = [k[SERIES], k[PATHS]];
        let (x, y) = (k[BLEND_X], k[BLEND_Y]);
        let gains = if x == 0.5 && y == 1. / 3. {
            [1.; FILTERS]
        } else {
            // Barycentric ratios, with unity gain at the centre and vertices.
            let weights = [(1. - y) * (1. - x), (1. - y) * x, y];
            let peak = weights.into_iter().fold(0., f32::max);
            weights.map(|w| w / peak)
        };
        Self {
            order,
            links,
            gains,
        }
    }
}

// The filter input shaper follows the mixer and precedes the feedback
// return. Its two dynamic choices need a separate history per channel.
#[derive(Default, Clone, Copy)]
pub(crate) struct InputDrive {
    shape: usize,
    coefficient: f32,
    memory: [f32; 2],
}

impl InputDrive {
    pub fn prepare(&mut self, shape: usize, amount: f32, rate: f32) {
        if self.shape != shape || amount == 0. {
            self.memory = [0.; 2];
        }
        self.shape = shape;
        self.coefficient = match shape {
            9 => {
                // One-pole bass shelf between the two saturating stages.
                let w = 2. * PI * 180.;
                w / (rate + w)
            }
            // Maximum slope in full-scale units per oversampled tick.
            10 => (1800. + 17000. * (1. - amount).powi(2)) / rate,
            _ => 0.,
        };
    }

    #[inline]
    pub fn tick(&mut self, k: &[f32; N], x: f32, amount: f32, ch: usize) -> f32 {
        if amount == 0. {
            return x;
        }
        let state = &mut self.memory[ch];
        let y = match self.shape {
            9 => {
                let stage = (x * (1. + 8. * amount)).tanh();
                *state += self.coefficient * (stage - *state);
                ((stage + 0.72 * amount * *state) * (1. + 1.8 * amount)).tanh()
            }
            10 => {
                let target = (x * (1. + 12. * amount)).tanh();
                *state += (target - *state).clamp(-self.coefficient, self.coefficient);
                *state
            }
            i => return crate::studio::distort_choice(k, x, amount, i),
        };
        x + amount * (y - x)
    }
}

#[derive(Default, Clone, Copy)]
pub struct Rack {
    note: f32,
    rate: f32,
    filters: [Section; FILTERS],
    section_keys: [[u32; 12]; FILTERS],
    tones: [Tone; FILTERS],
    states: [[[State; 2]; 2]; FILTERS],
    input_drive: [InputDrive; FILTERS],
    bypass: [bool; FILTERS],
    pub post_drive: [bool; FILTERS],
    pub extra_drive: f32,
    pub split: bool,
    pub extra: bool,
    second_active: bool,
    third_active: bool,
    chain: Chain,
}
fn filter_needs_extended(k: &[f32; N], j: usize) -> bool {
    let t = FILTER_TONES[j];
    if k[t + 2] != 0. || k[t + 4] != 0. || k[t + 5] != 0. || k[t + 6] != 0. {
        return true;
    }
    let [x, y] = core_axes(j);
    let weights = core_weights(k[x], k[y]);
    core_corners(j).into_iter().zip(weights).any(|(id, w)| {
        w > 0. && crate::studio::pick(k[id], crate::studio::CORES.len()) > crate::studio::CORE_BELL
    })
}
fn extended_path(k: &[f32; N], chain: Chain) -> bool {
    (0..FILTERS).any(|j| filter_needs_extended(k, j))
        || k[PATHS..PATHS + 6].iter().any(|&x| x != 0.)
        || k[BLEND_X] != 0.5
        || k[BLEND_Y] != 1. / 3.
        || (k[SERIES] != 0. && chain.order != [0, 1, 2])
}
impl Rack {
    pub fn set_bypass(&mut self, bypass: [bool; FILTERS]) {
        if self.bypass != bypass {
            for (j, &off) in bypass.iter().enumerate() {
                if off && !self.bypass[j] {
                    self.states[j] = Default::default();
                    self.input_drive[j] = Default::default();
                }
            }
            self.bypass = bypass;
        }
    }

    #[inline]
    fn stage(&mut self, j: usize, ch: usize, input: f32) -> f32 {
        if self.bypass[j] {
            input
        } else {
            self.filters[j].tick(&mut self.states[j][ch], input)
        }
    }

    pub fn prepare(&mut self, k: &[f32; N], raw: &[f32; N], note: f32, rate: f32) {
        self.note = note;
        self.rate = rate;
        self.chain = Chain::new(k);
        self.extra = extended_path(k, self.chain);
        self.second_active |= self.extra;
        let third = k[SEND3..CHAIN_ORDER] != [0.; 4];
        // Keep an activated path running for its cutoff and feedback tails.
        self.third_active |= third || self.extra;
        self.split = third || k[SEND..SEND + 4] != [1.; 4] || k[SEND + 4..FX] != [0.; 4];
        self.second_active |= k[SERIES] > 0. || k[SEND + 4..SEND + 8] != [0.; 4];
        for j in 0..FILTERS {
            let tone = FILTER_TONES[j];
            let shape = crate::studio::pick(k[tone + 3], crate::studio::SHAPES.len());
            self.input_drive[j].prepare(shape, (k[tone + 2] + self.extra_drive).min(1.), rate);
            if (j == 1 && !self.second_active) || (j == 2 && !self.third_active) {
                continue;
            }
            let cut = FILTER_KEYS[j];
            let [cx, cy] = core_axes(j);
            let [c0, c1, c2, c3] = core_corners(j);
            let section_key = [
                tracked(k, j, note).to_bits(),
                rate.to_bits(),
                k[cut + 1].to_bits(),
                k[cut + 2].to_bits(),
                k[FILTER_MODE_Y[j]].to_bits(),
                k[FILTER_MIX[j]].to_bits(),
                k[cx].to_bits(),
                k[cy].to_bits(),
                k[c0].to_bits(),
                k[c1].to_bits(),
                k[c2].to_bits(),
                k[c3].to_bits(),
            ];
            if self.section_keys[j] != section_key {
                self.section_keys[j] = section_key;
                let section = Section::new(k, j, note, rate);
                // Clear dormant cascade state once on the control clock.
                if section.linear_weights[crate::studio::CORE_CASCADE_24] == 0. {
                    for channel in &mut self.states[j] {
                        channel[1] = State::default();
                    }
                }
                self.filters[j] = section;
            }
            if self.extra {
                // Voice drift affects Section's cutoff. As in earlier patches
                // the core and feedback delay follow the undrifted control.
                self.tones[j].prepare(raw, j, note, rate);
            }
        }
    }
    pub fn resume_right(&mut self, other: &Self) {
        self.second_active |= other.second_active;
        self.third_active |= other.third_active;
        for j in 0..FILTERS {
            self.states[j][1] = other.states[j][1];
            self.input_drive[j].memory[1] = other.input_drive[j].memory[1];
        }
    }
    #[inline]
    pub fn tick(&mut self, k: &[f32; N], buses: [[f32; 2]; FILTERS], ch: usize) -> f32 {
        let pre_drive = (k[MIX] + self.extra_drive * 0.5).min(1.);
        let pre = |x| shape(x, pre_drive, k[MIX + 1], k[curve_y(MIX)]);
        let pair = self.filtered(
            pre(buses[0][ch]),
            if self.second_active {
                pre(buses[1][ch])
            } else {
                0.
            },
            k[SERIES],
            ch,
        );
        if self.third_active {
            pair + self.stage(2, ch, pre(buses[2][ch]))
        } else {
            pair
        }
    }
    // The split buses are independent up to the serial filter connection.
    // Apply the memoryless drive in contiguous runs before the recurrences.
    pub fn process_channel<const LEN: usize>(
        &mut self,
        k: &[f32; N],
        [a, b, c]: &mut [[f32; LEN]; FILTERS],
        ch: usize,
        mem: &mut Memory,
    ) {
        if self.extra {
            // Every delay reaches at least four samples back (cutoff is
            // capped at 0.225 of the processing rate). A shorter block
            // keeps both the interpolated and integer taps causal.
            if self.tones[..if self.third_active { FILTERS } else { 2 }]
                .iter()
                .all(|tone| tone.lag >= LEN as f32)
            {
                self.extended_block(k, a, b, c, ch, mem);
            } else if LEN.is_multiple_of(4) {
                let chunks = a
                    .as_chunks_mut::<4>()
                    .0
                    .iter_mut()
                    .zip(b.as_chunks_mut::<4>().0)
                    .zip(c.as_chunks_mut::<4>().0);
                for ((x, y), z) in chunks {
                    self.extended_block(k, x, y, z, ch, mem);
                }
            } else {
                for ((x, y), z) in a.iter_mut().zip(b).zip(c) {
                    self.extended_block(
                        k,
                        std::array::from_mut(x),
                        std::array::from_mut(y),
                        std::array::from_mut(z),
                        ch,
                        mem,
                    );
                }
            }
            return;
        }
        let pre_drive = (k[MIX] + self.extra_drive * 0.5).min(1.);
        let pre = |x: &mut f32| *x = shape(*x, pre_drive, k[MIX + 1], k[curve_y(MIX)]);
        a.iter_mut().for_each(pre);
        if self.second_active {
            b.iter_mut().for_each(pre);
        }
        for (x, y) in a.iter_mut().zip(b) {
            *x = self.filtered(*x, *y, k[SERIES], ch);
        }
        if self.third_active {
            c.iter_mut().for_each(pre);
            for (x, z) in a.iter_mut().zip(c) {
                *x += self.stage(2, ch, *z);
            }
        }
    }
    #[inline]
    fn filtered(&mut self, a: f32, b: f32, series: f32, ch: usize) -> f32 {
        let f1 = self.stage(0, ch, a);
        if !self.second_active {
            return f1;
        }
        let f2 = self.stage(1, ch, b + series * f1);
        f1 * (1. - series) + f2
    }
}

#[inline]
pub fn send(buses: &mut [[f32; 2]; FILTERS], sound: [f32; 2], k: &[f32; N], index: usize) {
    for (j, bus) in buses.iter_mut().enumerate() {
        let gain = k[FILTER_SENDS[j] + index];
        bus[0] += sound[0] * gain;
        bus[1] += sound[1] * gain;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const RATE: f32 = 96000.;

    #[test]
    fn filter_input_drive_retains_bypass_channel_isolation_and_dynamic_response() {
        let k = Patch::default().knobs;
        for rate in [88200., 96000., 192000.] {
            for kind in [9, 10] {
                let mut drive = InputDrive::default();
                drive.prepare(kind, 1., rate);
                let first = drive.tick(&k, 0.08, 1., 0);
                let mut held = first;
                for _ in 0..(rate * 0.003) as usize {
                    held = drive.tick(&k, 0.08, 1., 0);
                }
                assert!(held > first + 0.05);
                assert_eq!(drive.tick(&k, 0.08, 1., 1), first);
                drive.prepare(kind, 0., rate);
                assert_eq!(drive.tick(&k, -0.5, 0., 0), -0.5);
                drive.prepare(kind, 1., rate);
                assert_eq!(drive.tick(&k, 0.08, 1., 0), first);
                if kind == 10 {
                    assert!((first * rate - 1800.).abs() < 0.005);
                }
            }
        }
    }

    #[test]
    fn filter_input_drive_preserves_loop_choices_and_drawn_mapping() {
        let mut k = Patch::default().knobs;
        let choices = crate::studio::choices(PATHS + 4).unwrap();
        assert_eq!(choices.len(), 9);
        assert_eq!(choices[8], "Drawn");
        for t in FILTER_TONES {
            let names = crate::studio::choices(t + 3).unwrap();
            assert_eq!(&names[..9], choices);
            assert_eq!(&names[9..], &["Overload", "Slew"]);
            k[t + 3] = 0.8;
            assert_eq!(crate::studio::label(t + 3, k[t + 3]), "Drawn");
        }
    }

    #[test]
    fn filter_input_drive_remains_distinct_after_level_matching() {
        use crate::program::{Program, SHIPPED};
        let mut engine = crate::engine::Engine::new(48000.);
        for (name, shape, references) in [
            ("Three Saw Bass", 9, [0, 2]),
            ("June Brass", 10, [0, 5]),
            ("Xa Brass Ensemble", 10, [0, 5]),
        ] {
            let preset = Program::shipped(SHIPPED.iter().position(|p| p.name == name).unwrap());
            let mut render = |choice| {
                let mut voice = *preset.live;
                voice.knobs[TONE + 2] = 0.66;
                voice.knobs[TONE + 3] = choice as f32 / 10.;
                engine.reset();
                engine.set_performance(preset.setup.performance());
                engine.settings.design = *preset.design;
                engine.target(voice, LIVE, 0.);
                engine.select_structure(&preset.library);
                engine.note_on(1, 60, 0.85, None);
                let mut samples = Vec::new();
                engine.render(&preset.library, 0..9600, |_, pair| samples.extend(pair));
                let norm = samples.iter().map(|v| v * v).sum::<f32>().sqrt();
                assert!(norm > 0.01, "{name}");
                samples.iter_mut().for_each(|v| *v /= norm);
                samples
            };
            let signal = render(shape);
            for reference in references {
                let difference: f32 = signal.iter().zip(render(reference))
                    .map(|(a, b)| (a - b).powi(2)).sum();
                assert!(difference > 0.0001, "{name} {shape} vs {reference}");
            }
        }
    }

    #[test]
    fn plots_match_audio_at_each_model_and_during_blends() {
        let mut k = Patch::default().knobs;
        k[CUT2] = 0.59;
        k[RES2] = 0.78;
        k[TRACK + 1] = 0.8;
        let corners = core_corners(1);
        for (i, &c) in corners.iter().enumerate() {
            k[c] = crate::studio::core_value(i);
        }
        let [cx, cy] = core_axes(1);
        for (x, y) in [(0., 0.), (1., 0.), (0., 1.), (1., 1.), (0.35, 0.65)] {
            k[cx] = x;
            k[cy] = y;
            for mode in [0., 0.33, 0.5, 0.8, 1.] {
                k[MODE2] = mode;
                for bridge in [0., 0.5, 1.] {
                    k[FILTER_MODE_Y[1]] = bridge;
                    for mix in [0., 0.57, 1.] {
                        k[WET + 1] = mix;
                        let section = Section::new(&k, 1, 67., RATE);
                        for hz in [375., 1500., 6000.] {
                            let mut state = [State::default(); 2];
                            let mut power = 0.;
                            for i in 0..8192 {
                                let sample = (2. * PI * hz * (i % 256) as f32 / RATE).sin();
                                let out = section.tick(&mut state, sample);
                                if mix == 0. {
                                    assert_eq!(out, sample);
                                }
                                if i >= 4096 {
                                    power += out * out;
                                }
                            }
                            let gain = (power / 2048.).sqrt();
                            let plot = section.magnitude(hz, RATE, &k, 1);
                            assert!(
                                (gain - plot).abs() < 0.0004,
                                "{x}/{y} {mode}/{bridge} {mix} {hz} {gain} vs {plot}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn fast_filter_coefficients_match_per_channel_rebuilds() {
        let mut k = Patch::default().knobs;
        let mut rack = Rack::default();
        let mut reference = Rack::default();
        let mut memories = [Memory::default(), Memory::default()];
        let mut expected = [Memory::default(), Memory::default()];
        for step in 0..256 {
            if step % 16 == 0 {
                k[SERIES] = if (64..128).contains(&step) { 0.45 } else { 0. };
                k[SEND3] = if (128..192).contains(&step) { 0.25 } else { 0. };
                rack.prepare(&k, &k, 60., 96000.);
                reference.prepare(&k, &k, 60., 96000.);
            }
            k[CUTOFF] = 0.5 + 0.35 * (step as f32 * 0.23).sin();
            k[core_axes(0)[0]] = if step % 31 < 9 { 0.6 } else { 0. };
            let buses = [[0.3, -0.2], [-0.17, 0.09], [0.06, 0.11]];
            rack.prepare_fast(&k);
            for ch in 0..2 {
                reference.filters = std::array::from_fn(|j| Section::new(&k, j, 60., 96000.));
                reference.extra = extended_path(&k, reference.chain);
                if reference.extra {
                    for j in 0..FILTERS {
                        reference.tones[j].prepare(&k, j, 60., 96000.);
                    }
                }
                let a = rack.process_sample(&k, buses, ch, &mut memories[ch]);
                let b = reference.process_sample(&k, buses, ch, &mut expected[ch]);
                assert_eq!(a.to_bits(), b.to_bits(), "step {step}, channel {ch}");
            }
        }
    }

    #[test]
    fn delay_blocks_match_single_taps_through_wrap_and_reset() {
        let mut block = Line::default();
        let mut single = Line::default();
        // Start off alignment so reads and writes both cross the wrap.
        block.index = 16379;
        single.index = block.index;
        for n in 0..1040 {
            if n == 320 {
                block.valid = 0;
                single.valid = 0;
            }
            let input: [f32; 16] = std::array::from_fn(|i| ((16 * n + i) as f32 * 0.13).sin() * 5.);
            let lag = [16., 24.5, 187.37][n % 3];
            let taps = block.taps::<16>(lag);
            block.push(&input);
            for (i, x) in input.into_iter().enumerate() {
                let expected = single.taps::<1>(lag)[0];
                assert_eq!(taps[i].to_bits(), expected.to_bits());
                single.push(&[x]);
            }
            assert_eq!((block.index, block.valid), (single.index, single.valid));
        }
    }

    #[test]
    fn pad_blends_keep_feedback_sample_exact_at_short_and_long_delays() {
        const LEN: usize = 16;
        let mut k = Patch::default().knobs;
        k[PATHS + 2] = 0.43;
        k[PATHS + 3] = 0.24;
        k[SERIES] = 0.32;
        let mut blocks = Rack::default();
        let mut single = Rack::default();
        let mut left = Memory::default();
        let mut reference = Memory::default();
        pleasant_test::assert_no_allocations_or_frees(|| {
            for block in 0..120 {
                // Switch among all core types and cross the lookback
                // boundary repeatedly while the feedback rings are live.
                k[CHAIN_ORDER] = (block % 6) as f32 / 5.;
                k[BLEND_Y] = (block % 11) as f32 / 10.;
                k[PATHS] = if block % 8 < 4 { 0. } else { 0.19 };
                k[CUTOFF] = if block % 5 == 0 { 0.94 } else { 0.71 };
                k[CUT2] = 0.68;
                for j in 0..FILTERS {
                    for (n, key) in core_corners(j).into_iter().enumerate() {
                        let kind = (block / 4 + n + j * 4) % crate::studio::CORES.len();
                        k[key] = crate::studio::core_value(kind);
                    }
                    k[FILTER_TONES[j] + 2] = if block % 7 == 0 { 0. } else { 0.61 };
                    k[FILTER_TONES[j] + 3] = [0.9, 1., 0.8][(block / 4 + j) % 3];
                    k[FILTER_TONES[j] + 4] = 0.28;
                    let [x, y] = core_axes(j);
                    k[x] = (block % 9) as f32 / 8.;
                    k[y] = 0.4;
                }
                blocks.prepare(&k, &k, 57., RATE);
                single.prepare(&k, &k, 57., RATE);
                assert_eq!(blocks.tones[0].lag < LEN as f32, block % 5 == 0);
                let input: [f32; LEN] =
                    std::array::from_fn(|i| ((block * LEN + i) as f32 * 0.07).sin() * 0.25);
                let mut buses = [input, [0.03; LEN], [-0.04; LEN]];
                blocks.process_channel(&k, &mut buses, 0, &mut left);
                for (i, x) in input.into_iter().enumerate() {
                    let y = single.process_sample(
                        &k,
                        [[x; 2], [0.03; 2], [-0.04; 2]],
                        0,
                        &mut reference,
                    );
                    assert_eq!(buses[0][i], y, "block {block} sample {i}");
                }
            }
        });
    }

    #[test]
    fn bypass_keeps_dry_sends_and_chain_in_both_processing_paths() {
        let mut k = Patch::default().knobs;
        k[MIX] = 0.;
        k[SEND + 4] = 1.;
        k[SEND3] = 1.;
        let signal = [0.11, -0.17, 0.23];
        for j in 0..FILTERS {
            for extended in [false, true] {
                let mut params = k;
                if extended {
                    params[FILTER_TONES[j] + 2] = 0.9;
                    params[FILTER_TONES[j] + 4] = 0.8;
                    params[CHAIN_ORDER] = 1.;
                }
                let mut rack = Rack::default();
                rack.set_bypass(std::array::from_fn(|i| i == j));
                rack.prepare(&params, &params, 60., RATE);
                assert_eq!(rack.extra, extended);
                let mut mem = Memory::default();
                let input = std::array::from_fn(|i| if i == j { signal[i] } else { 0. });
                let mut block = input.map(|x| [x; 8]);
                rack.process_channel(&params, &mut block, 0, &mut mem);
                assert_eq!(block[0], [signal[j]; 8]);
                assert_eq!(rack.process_sample(&params, input.map(|v| [v; 2]), 0, &mut mem), signal[j]);
                rack.set_bypass([false; FILTERS]);
                rack.prepare(&params, &params, 60., RATE);
                assert_ne!(rack.process_sample(&params, input.map(|v| [v; 2]), 0, &mut mem), signal[j]);
            }
        }
        for order in 0..6 {
            k[CHAIN_ORDER] = order as f32 / 5.;
            k[SERIES] = 0.4;
            k[PATHS] = 0.7;
            let mut rack = Rack::default();
            rack.set_bypass([true; FILTERS]);
            rack.prepare(&k, &k, 60., RATE);
            let mut mem = Memory::default();
            let out = rack.process_sample(&k, signal.map(|x| [x; 2]), 0, &mut mem);
            assert!((out - signal.iter().sum::<f32>()).abs() < 1e-6);
        }
    }

    #[test]
    fn three_filter_orders_and_blend_match_individual_outputs() {
        let mut k = Patch::default().knobs;
        k[MIX] = 0.;
        k[CUT2] = 0.38;
        k[CUT3] = 0.74;
        let input = [0.1, -0.2, 0.3];
        let mut memory = Memory::default();
        let orders = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ];
        for (ix, [i, j, l]) in orders.into_iter().enumerate() {
            k[CHAIN_ORDER] = ix as f32 / 5.;
            for (ab, bc) in [(0., 0.), (0.37, 0.63), (1., 1.)] {
                k[SERIES] = ab;
                k[PATHS] = bc;
                for (x, y, gains) in [
                    (0., 0., [1., 0., 0.]),
                    (1., 0., [0., 1., 0.]),
                    (0.5, 1., [0., 0., 1.]),
                    (0.5, 1. / 3., [1.; 3]),
                ] {
                    k[BLEND_X] = x;
                    k[BLEND_Y] = y;
                    let mut rack = Rack::default();
                    rack.prepare(&k, &k, 60., RATE);
                    let stage = |n: usize, v| rack.filters[n].tick(&mut [State::default(); 2], v);
                    let a = stage(i, input[i]);
                    let b = stage(j, input[j] + ab * a);
                    let c = stage(l, input[l] + bc * b);
                    let expected =
                        a * (1. - ab) * gains[i] + b * (1. - bc) * gains[j] + c * gains[l];
                    let actual = rack.process_sample(&k, input.map(|v| [v; 2]), 0, &mut memory);
                    assert!(
                        (actual - expected).abs() < 1e-6,
                        "order {ix} links {ab}/{bc} pad {x}/{y} got {actual} vs {expected}"
                    );
                }
            }
        }
    }

    #[test]
    fn tracking_and_parallel_serial_routing() {
        let mut k = Patch::default().knobs;
        k[TRACK] = 1.;
        k[MIX] = 0.;
        k[SEND + 4] = 1.;
        let ratio = cutoff(tracked(&k, 0, 72.)) / cutoff(tracked(&k, 0, 60.));
        assert!((ratio - 2.).abs() < 0.00001);
        assert_eq!(tracked(&k, 1, 48.), k[CUT2]);
        for series in [0., 0.45, 1.] {
            k[SERIES] = series;
            let mut rack = Rack::default();
            rack.prepare(&k, &k, 60., RATE);
            let mut a = [State::default(); 2];
            let mut b = a;
            let mut side = a;
            let [f1, f2, _] = rack.filters;
            for i in 0..1024 {
                let left = if i == 0 { 1. } else { 0. };
                let right = if i == 31 { 0.5 } else { 0. };
                let dry = f1.tick(&mut a, left);
                let wet = f2.tick(&mut b, dry);
                let out = [0, 1].map(|ch| rack.tick(&k, [[left, 0.], [0., right], [0.; 2]], ch));
                assert!((out[0] - (dry * (1. - series) + series * wet)).abs() < 1e-6);
                assert_eq!(out[1], f2.tick(&mut side, right));
            }
        }
    }
}

// Per-channel storage lives outside Copy voice snapshots. Reset lifetimes on
// note starts without clearing a long delay in the audio callback.
#[derive(Default)]
pub struct Memory {
    rings: [Line; FILTERS],
    cores: [FilterBank; FILTERS],
    pub body: crate::studio::Body,
}
struct Line {
    data: Vec<f32>,
    index: usize,
    valid: usize,
}
impl Default for Line {
    fn default() -> Self {
        Self {
            data: vec![0.; 16384],
            index: 0,
            valid: 0,
        }
    }
}
impl Line {
    fn taps<const LEN: usize>(&self, lag: f32) -> [f32; LEN] {
        let lag = lag.clamp(1., 16382.);
        let a = lag as usize;
        debug_assert!(a >= LEN);
        let part = lag.fract();
        let start = (self.index + 16384 - a) & 16383;
        if self.valid > a && start > 0 && start + LEN <= self.data.len() {
            let window = &self.data[start - 1..start + LEN];
            return std::array::from_fn(|i| window[i + 1] + part * (window[i] - window[i + 1]));
        }
        std::array::from_fn(|i| {
            if self.valid + i <= a {
                return 0.;
            }
            let j = (self.index + i + 16384 - a) & 16383;
            self.data[j] + part * (self.data[(j + 16383) & 16383] - self.data[j])
        })
    }
    fn push<const LEN: usize>(&mut self, samples: &[f32; LEN]) {
        if self.index + LEN <= self.data.len() {
            let dst = &mut self.data[self.index..self.index + LEN];
            for (v, &x) in dst.iter_mut().zip(samples) {
                *v = x.clamp(-4., 4.);
            }
        } else {
            for (i, &x) in samples.iter().enumerate() {
                self.data[(self.index + i) & 16383] = x.clamp(-4., 4.);
            }
        }
        self.index = (self.index + LEN) & 16383;
        self.valid = (self.valid + LEN).min(16384);
    }
    #[inline]
    fn integer_taps<const LEN: usize>(&self, delay: usize) -> [f32; LEN] {
        let a = delay.clamp(1, 16382);
        debug_assert!(a >= LEN);
        std::array::from_fn(|i| {
            if self.valid + i <= a {
                return 0.;
            }
            self.data[(self.index + i + 16384 - a) & 16383]
        })
    }
}
impl Memory {
    pub fn reset(&mut self) {
        for l in &mut self.rings {
            l.valid = 0;
        }
        self.cores = Default::default();
        self.body = Default::default();
    }
}
// Independent integrators for each corner. The feedback loop and the
// original clean path still wrap the entire filter, once per channel.
#[derive(Default)]
struct FilterBank {
    dirty: bool,
    corners: [Core; 4],
    dc: f32,
    low: f32,
}
#[derive(Default, Clone, Copy)]
struct Core {
    poles: [f32; 4],
    bands: [State; 6],
    kind: usize,
    ap_x: f32,
    ap_y: f32,
    disp_x: f32,
    disp_y: f32,
    damp: f32,
}
// Delay, corner selection and all input-independent coefficients follow
// the control clock. Audio-rate modulation refreshes them per sample.
#[derive(Default, Clone, Copy)]
struct Tone {
    inputs: [u32; 12],
    hz: f32,
    lag: f32,
    pole: f32,
    kinds: [usize; 4],
    weights: [f32; 4],
    bands: [[Coeff; 6]; 2],
    formants: [Coeff; 5],
    classic: [Classic; 4],
    scale: f32,
    comb: bool,
    has_linear: bool,
}

impl Tone {
    fn prepare(&mut self, k: &[f32; N], index: usize, note: f32, rate: f32) {
        use crate::studio::{
            CORE_BANK, CORE_BELL, CORE_COMB_MINUS, CORE_COMB_PLUS, CORE_FORMANT, CORE_HARMONIC,
        };
        let t = FILTER_TONES[index];
        let [x, y] = core_axes(index);
        let [a, b, c, d] = core_corners(index);
        let cut = FILTER_KEYS[index];
        let pitch = tracked(k, index, note);
        let inputs = [
            pitch,
            rate,
            k[t + 6],
            k[FILTER_MODE_Y[index]],
            k[cut + 1],
            k[cut + 2],
            k[x],
            k[y],
            k[a],
            k[b],
            k[c],
            k[d],
        ]
        .map(f32::to_bits);
        if self.inputs == inputs {
            return;
        }
        self.inputs = inputs;
        let freq = cutoff(pitch).min(rate * 0.225);
        self.lag = rate / freq + k[t + 6].powi(2) * rate * 0.06;
        self.comb = false;
        self.has_linear = false;
        let hz = freq / rate;
        self.hz = hz;
        let g = (std::f32::consts::TAU * hz).min(1.5);
        self.pole = g / (1. + g);
        self.weights = core_weights(k[x], k[y]);
        let mode = k[cut + 2];
        let bridge = k[FILTER_MODE_Y[index]];
        let damping = 1. - 0.97 * k[cut + 1];
        self.scale = damping.sqrt();
        for (n, id) in core_corners(index).into_iter().enumerate() {
            let kind = crate::studio::pick(k[id], crate::studio::CORES.len());
            self.kinds[n] = kind;
            if self.weights[n] == 0. {
                continue;
            }
            if kind <= CORE_BELL {
                self.has_linear = true;
                continue;
            }
            if (classic::SEM..=classic::OTA).contains(&kind) {
                self.classic[n] =
                    Classic::new(kind, (PI * hz).tan(), k[cut + 1], mode, bridge);
                continue;
            }
            if matches!(kind, CORE_COMB_PLUS | CORE_COMB_MINUS) {
                self.comb = true;
                continue;
            }
            if kind == CORE_FORMANT {
                // 5-band vocal & acoustic body formant bank.
                const PROFILES: [[f32; 5]; 5] = [
                    [730., 1090., 2440., 3400., 4500.],  // /a/ open
                    [530., 1840., 2480., 3500., 4600.],  // /e/ bright
                    [270., 2290., 3010., 3700., 4700.],  // /i/ high
                    [570., 840., 2410., 3300., 4400.],   // /o/ warm
                    [300., 870., 2240., 3100., 4200.],   // /u/ wood body
                ];
                let pos = mode * 4.;
                let idx = (pos as usize).min(3);
                let frac = pos - idx as f32;
                let tract = (freq / 650.).clamp(0.45, 2.2);
                let q = (0.28 + 0.68 * (1. - k[cut + 1])).max(0.08);
                for (j, coeff) in self.formants.iter_mut().enumerate() {
                    let f0 = PROFILES[idx][j];
                    let f1 = PROFILES[idx + 1][j];
                    let f = ((f0 + (f1 - f0) * frac) * tract / rate).min(0.42);
                    *coeff = Coeff::new((PI * f).tan(), q, 0.5, 0.);
                }
                continue;
            }
            if matches!(kind, CORE_BANK | CORE_HARMONIC) {
                let slot = usize::from(kind == CORE_HARMONIC);
                for (j, coeff) in self.bands[slot].iter_mut().enumerate() {
                    let f = if kind == CORE_BANK {
                        hz * (1. + j as f32 * (0.5 + mode * 2.)).powf(1.17)
                    } else {
                        hz * (j + 1) as f32
                    };
                    *coeff = Coeff::new((PI * f.min(0.225)).tan(), damping, mode, 0.);
                }
            }
        }
    }
}

impl Core {
    #[inline(never)]
    fn poles<const LEN: usize, const COUNT: usize>(
        &mut self,
        input: &[f32; LEN],
        tone: &Tone,
        res: f32,
        mode: f32,
        drive: impl Fn(f32) -> f32,
    ) -> [f32; LEN] {
        let feedback = (if COUNT == 4 { 4.3 } else { 2.4 }) * res;
        let mut poles = self.poles;
        let output = std::array::from_fn(|i| {
            let mut v = (input[i] - feedback * poles[COUNT - 1]).tanh();
            for y in &mut poles[..COUNT] {
                *y += tone.pole * drive(v - *y);
                v = *y;
            }
            v + mode * (input[i] - 2. * v)
        });
        self.poles = poles;
        output
    }

    fn process<const LEN: usize>(
        &mut self,
        tone: &Tone,
        input: &[f32; LEN],
        ret: &[f32; LEN],
        res: f32,
        mode: f32,
        bridge: f32,
    ) -> [f32; LEN] {
        use crate::studio::*;
        // Dispatch the transfer function once for the whole recurrence.
        match self.kind {
            CORE_DIODE => self.poles::<LEN, 4>(input, tone, res, mode, |d| (d + 0.2).tanh() - 0.2f32.tanh()),
            CORE_K35 => self.poles::<LEN, 2>(input, tone, res, mode, |d| (1.6 * d).tanh()),
            CORE_COMB_PLUS | CORE_COMB_MINUS => {
                let sign = if self.kind == CORE_COMB_MINUS { -1. } else { 1. };
                std::array::from_fn(|i| input[i] + ret[i] * 0.97 * res * sign)
            }
            CORE_BANK | CORE_HARMONIC => {
                let bands = &tone.bands[usize::from(self.kind == CORE_HARMONIC)];
                let mut states = self.bands;
                let output = std::array::from_fn(|i| {
                    let mut band = |j: usize| {
                        bands[j].tick(&mut states[j], input[i]).1 * tone.scale / (j + 1) as f32
                    };
                    band(0) + band(1) + band(2) + band(3) + band(4) + band(5)
                });
                self.bands = states;
                output
            }
            CORE_STRING => {
                // Allpass-tuned waveguide string with bridge damping and subtle dispersion.
                let frac = tone.lag.fract().clamp(0.01, 0.99);
                let ap_c = (1. - frac) / (1. + frac);
                let fb_gain = 0.55 + 0.44 * res;
                let damp_c = 1. - 0.92 * mode;
                std::array::from_fn(|i| {
                    let raw_ret = ret[i];
                    let ap = ap_c * (raw_ret - self.ap_y) + self.ap_x;
                    self.ap_x = raw_ret;
                    self.ap_y = ap;
                    let disp_c = 0.18 * (1. - mode);
                    let disp = disp_c * (ap - self.disp_y) + self.disp_x;
                    self.disp_x = ap;
                    self.disp_y = disp;
                    self.damp += damp_c * (disp - self.damp);
                    (input[i] + self.damp * fb_gain).tanh()
                })
            }
            CORE_PIPE => {
                // Inverting cylindrical pipe waveguide with nonlinear reed/jet overblowing.
                let frac = tone.lag.fract().clamp(0.01, 0.99);
                let ap_c = (1. - frac) / (1. + frac);
                let fb_gain = 0.45 + 0.52 * res;
                let damp_c = 1. - 0.88 * (0.2 + 0.8 * mode);
                std::array::from_fn(|i| {
                    let raw_ret = -ret[i];
                    let ap = ap_c * (raw_ret - self.ap_y) + self.ap_x;
                    self.ap_x = raw_ret;
                    self.ap_y = ap;
                    self.damp += damp_c * (ap - self.damp);
                    let emb = (input[i] * (0.7 + 1.1 * mode) + self.damp * fb_gain).clamp(-2., 2.);
                    (emb - 0.33 * emb * emb * emb).tanh()
                })
            }
            CORE_FORMANT => {
                // 5-band formant bank (F1..F5).
                std::array::from_fn(|i| {
                    let mut sum = 0.;
                    for (j, coeff) in tone.formants.iter().enumerate() {
                        let w = [1.0, 0.72, 0.48, 0.30, 0.18][j];
                        sum += coeff.tick(&mut self.bands[j], input[i]).1 * w;
                    }
                    (sum * tone.scale.max(0.35)).tanh()
                })
            }
            kind => std::array::from_fn(|i| {
                let x = input[i];
                // Cut warp and Res warp depend on the instantaneous input.
                let f = if kind == CORE_CUT_WARP {
                    tone.hz * (1. + mode * 2. * x.abs().min(1.))
                } else {
                    tone.hz
                };
                let damping = if kind == CORE_RES_WARP {
                    1.8 - 1.75 * (res + x.abs() * mode).min(1.)
                } else {
                    1. - 0.97 * res
                };
                let g = (PI * f.min(0.225)).tan();
                Coeff::new(g, damping, mode, bridge)
                    .tick(&mut self.bands[0], x)
                    .0
            }),
        }
    }
}
impl Rack {
    // The modulated controls are common to both channels of this voice.
    // Stereo LFOs have independent voices and therefore independent racks.
    pub fn prepare_fast(&mut self, k: &[f32; N]) {
        self.extra = extended_path(k, self.chain);
        self.filters[0] = Section::new(k, 0, self.note, self.rate);
        // Once activated, a path stays active through its feedback tail.
        if self.extra || self.second_active {
            self.filters[1] = Section::new(k, 1, self.note, self.rate);
        }
        if self.extra || self.third_active {
            self.filters[2] = Section::new(k, 2, self.note, self.rate);
        }
        if self.extra {
            for j in 0..FILTERS {
                self.tones[j].prepare(k, j, self.note, self.rate);
            }
        }
    }

    #[inline]
    pub fn process_sample(
        &mut self,
        k: &[f32; N],
        buses: [[f32; 2]; FILTERS],
        ch: usize,
        mem: &mut Memory,
    ) -> f32 {
        if !self.extra {
            return self.tick(k, buses, ch);
        }
        let mut a = [buses[0][ch]];
        self.extended_block(k, &mut a, &mut [buses[1][ch]], &mut [buses[2][ch]], ch, mem);
        a[0]
    }

    // Each path consumes the previous delay taps and the output of the
    // preceding filter. Serial, reverse and cross-feedback share one clock.
    fn extended_block<const LEN: usize>(
        &mut self,
        k: &[f32; N],
        a: &mut [f32; LEN],
        b: &mut [f32; LEN],
        c: &mut [f32; LEN],
        ch: usize,
        mem: &mut Memory,
    ) {
        let tap: [[f32; LEN]; FILTERS] = std::array::from_fn(|j| {
            if j == 2 && !self.third_active {
                [0.; LEN]
            } else {
                mem.rings[j].taps(self.tones[j].lag)
            }
        });
        let chain = self.chain;
        let [first, middle, last] = chain.order;
        let mut upstream = [0; 3];
        upstream[first] = last;
        upstream[middle] = first;
        upstream[last] = middle;
        let stereo = [first, last];
        let mut run = |j: usize, bus: &mut [f32; LEN], feed: &[f32; LEN], gain: f32| {
            let t = FILTER_TONES[j];
            let key = FILTER_KEYS[j];
            let core = &mut mem.cores[j];
            let tone = &self.tones[j];
            let side = if j == stereo[1 - ch] {
                1. - k[PATHS + 1]
            } else {
                1.
            };
            let pre_drive = (k[MIX] + self.extra_drive * 0.5).min(1.);
            let filt_drive = (k[t + 2] + self.extra_drive).min(1.);
            let mut input: [f32; LEN] = std::array::from_fn(|i| {
                shape(bus[i] * side, pre_drive, k[MIX + 1], k[curve_y(MIX)]) + feed[i] * gain
            });
            // Keep the direct sends, upstream link and downstream delay tap wired.
            // Only the local drive, feedback and filter cores leave the path.
            if self.bypass[j] {
                *bus = input;
                mem.rings[j].push(bus);
                if core.dirty {
                    *core = FilterBank::default();
                }
                return;
            }
            core.dirty = true;
            let mut ret = [0.; LEN];
            for i in 0..LEN {
                let fb = tap[j][i] + k[PATHS + 2] * (tap[upstream[j]][i] - tap[j][i]);
                core.low += (1. - 0.985 * k[t + 5]) * (fb - core.low);
                core.dc += (0.001 + 0.08 * k[PATHS + 5]) * (core.low - core.dc);
                ret[i] = core.low - core.dc;
            }
            if tone.comb || k[t + 4] != 0. {
                if k[PATHS + 3] != 0. {
                    for v in &mut ret {
                        *v = crate::studio::distort(k, *v, k[PATHS + 3], k[PATHS + 4]);
                    }
                }
                ret = ret.map(f32::tanh);
            }
            let post_drive = self.post_drive[j];
            if !post_drive && filt_drive != 0. {
                for x in &mut input {
                    *x = self.input_drive[j].tick(k, *x, filt_drive, ch);
                }
            }
            for i in 0..LEN {
                input[i] += ret[i] * k[t + 4] * 0.98;
            }
            let section = self.filters[j];
            let mut wet_sum = [0.; LEN];
            if tone.has_linear {
                let mut local = self.states[j][ch];
                for i in 0..LEN {
                    wet_sum[i] = section.linear(&mut local, input[i]);
                }
                self.states[j][ch] = local;
            }
            for (n, &kind) in tone.kinds.iter().enumerate() {
                let state = &mut core.corners[n];
                let weight = tone.weights[n];
                if weight == 0. || kind <= crate::studio::CORE_BELL {
                    state.kind = 0;
                    continue;
                }
                if kind != state.kind {
                    *state = Core {
                        kind,
                        ..Core::default()
                    };
                }
                let wg_ret;
                let core_ret = if matches!(kind, crate::studio::CORE_STRING | crate::studio::CORE_PIPE) {
                    let d = tone.lag.floor().max(1.) as usize;
                    wg_ret = mem.rings[j].integer_taps::<LEN>(d);
                    &wg_ret
                } else {
                    &ret
                };
                let special = if (classic::SEM..=classic::OTA).contains(&kind) {
                    tone.classic[n].process(state, &input)
                } else {
                    state.process(
                        tone,
                        &input,
                        core_ret,
                        k[key + 1],
                        k[key + 2],
                        k[FILTER_MODE_Y[j]],
                    )
                };
                for i in 0..LEN {
                    wet_sum[i] += weight * special[i];
                }
            }
            if post_drive && filt_drive != 0. {
                for x in &mut wet_sum {
                    *x = self.input_drive[j].tick(k, *x, filt_drive, ch);
                }
            }
            for i in 0..LEN {
                bus[i] = input[i] + section.wet * (wet_sum[i] - input[i]);
            }
            mem.rings[j].push(bus);
        };
        let mut buses = [*a, *b, *c];
        let [ab, bc] = chain.links;
        run(first, &mut buses[first], &[0.; LEN], 0.);
        let feed = buses[first];
        run(middle, &mut buses[middle], &feed, ab);
        if self.third_active {
            let feed = buses[middle];
            run(last, &mut buses[last], &feed, bc);
        } else {
            buses[last].fill(0.);
        }
        // A link diverts that share of the output before the blend. Always
        // sum by filter ID, preserving the original pair's operation order.
        for i in 0..LEN {
            buses[first][i] *= 1. - ab;
            buses[middle][i] *= 1. - bc;
            a[i] = buses[0][i] * chain.gains[0]
                + buses[1][i] * chain.gains[1]
                + buses[2][i] * chain.gains[2];
        }
    }
}
