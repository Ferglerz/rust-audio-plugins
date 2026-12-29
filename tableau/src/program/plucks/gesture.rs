use super::*;

// Times are in ms, intervals in semitones, unison offsets in cents,
// modulation rates in Hz. Other values are normalized patch controls.
#[derive(Clone, Copy)]
pub(super) enum Gesture {
    Thumb(f32),
    Nail(f32),
    Mute(f32),
    Harmonic(f32),
    Pair(f32),
    Strum(f32, f32),
    Bend(f32),
    Roll(f32),
    Wah(f32),
    Sway(f32),
    Ripple(f32),
    Room(f32),
    Swell(f32),
    Chorus(f32),
    Phase(f32),
    Body(f32),
    Drive(f32),
    Ring(f32),
    Wave(f32),
    Flange(f32),
    Skip(f32),
    Shell,
}

pub(super) fn delay(k: &mut [f32; N], time: f32, feedback: f32, wet: f32) {
    echo(k, (time / 10.).ln() / 200f32.ln(), feedback, wet);
}

fn extend(k: &mut [f32; N], amount: f32) {
    // Keep the pick transient short even when a course rings out.
    for a in [ATTACK, ENV2] {
        k[a + 1] = (k[a + 1] + amount).min(1.);
        k[a + 3] = (k[a + 3] + amount).min(1.);
    }
}

fn cycle(k: &mut [f32; N], hz: f32) {
    k[RATE_2] = (hz / rate(0.)).log2() / 9.;
    k[RATE_2 + 1] = 0.;
}

impl Gesture {
    pub(super) fn apply(self, s: &mut Patch) {
        let k = &mut s.knobs;
        let d = &mut s.depth;
        match self {
            Thumb(attack) => {
                k[ATTACK] = ms(attack);
                k[ENV2] = ms(attack * 1.6);
                k[POS_C + 4] *= 0.16;
                k[POS_B + 4] *= 0.72;
                k[CUTOFF] = (k[CUTOFF] - 0.105).max(0.18);
                d[AMP_SOURCES[2]][CUTOFF] *= 0.38;
            }
            Nail(bite) => {
                k[ATTACK] = 0.;
                k[POS_C + 4] = (k[POS_C + 4] * (1. + bite)).min(1.);
                k[CUTOFF] = (k[CUTOFF] + 0.17 * bite).min(1.);
                k[RES] = 0.18 + 0.33 * bite;
                k[MIX] = 0.23 * bite;
                d[2][POS_A + 1] = 0.024 * bite;
            }
            Mute(decay) => {
                for a in ADSR {
                    k[a + 1] = k[a + 1].min(ms(decay));
                    k[a + 2] = 0.;
                    k[a + 3] = ms(decay * 0.25);
                }
                for fx in [DELAY, REVERB, CHORUS] {
                    k[effect(fx) + POWER] = 0.;
                }
                k[CUTOFF] = (k[CUTOFF] - 0.095).max(0.2);
                k[POS_B + 4] *= 0.47;
                k[BODY + 5] = 0.86;
                k[BODY_REL_DAMP] = 0.85;
            }
            Harmonic(interval) => {
                k[POS_B + 1] = k[POS_A + 1];
                k[POS_A + 1] = (k[POS_A + 1] + interval / 48.).min(1.);
                k[POS_B + 4] *= 0.29;
                k[POS_C + 4] *= 0.22;
                k[ATTACK] = ms(5.);
                k[CUTOFF] = (k[CUTOFF] + 0.11).min(1.);
                extend(k, 0.064);
            }
            Pair(cents) => {
                k[POS_B + 1] = k[POS_A + 1];
                k[POS_B + 1] = (k[POS_B + 1] + cents / 100. / 48.).clamp(0., 1.);
                k[POS_B + 4] = 0.79 * k[POS_A + 4];
                k[POS_A + 4] *= 0.78;
                k[POS_A + 3] = 0.21;
                k[POS_B + 3] = 0.79;
                k[ENV2] = ms(9.);
                k[ENV2 + 1] = k[DECAY];
                k[POS_C + 4] *= 0.56;
            }
            Strum(b, c) => {
                for (j, step, delay, level) in [(1, b, 24., 0.71), (2, c, 57., 0.53)] {
                    let pos = POSITIONS[j];
                    k[pos + 1] = (k[POS_A + 1] + step / 48.).clamp(0., 1.);
                    k[pos + 4] = k[POS_A + 4] * level;
                    k[ADSR[j]] = ms(delay);
                    k[ADSR[j] + 1] = k[DECAY];
                    k[ADSR[j] + 3] = k[RELEASE];
                }
                k[POS_A + 4] *= 0.78;
                // A long third string must not hold the pick modulation open.
                for v in &mut d[AMP_SOURCES[2]] {
                    *v *= 0.22;
                }
            }
            Bend(interval) => {
                for pos in POSITIONS {
                    d[AMP_SOURCES[3]][pos + 1] = interval / 48.;
                }
                k[ADSR[3] + 1] = ms(310.);
                k[RES] = 0.32;
                extend(k, 0.043);
            }
            Roll(hz) => {
                cycle(k, hz);
                extend(k, 0.16);
                for pos in POSITIONS {
                    k[pos + 4] *= 0.73;
                    d[1][pos + 4] = k[pos + 4];
                }
                // Keep the external exciter in time with the internal hit.
                if k[BODY_EXT_EXCITE] > 0. {
                    k[BODY] *= 0.65;
                    d[1][BODY] = k[BODY];
                }
                d[1][CUTOFF] = 0.13;
            }
            Wah(hz) => {
                cycle(k, hz);
                k[CUTOFF] = 0.44;
                // Retain the fundamental through the bottom of the sweep.
                k[RES] = 0.56;
                k[MODE] = 0.12;
                k[WET] = 0.81;
                d[1][CUTOFF] = 0.29;
                extend(k, 0.09);
            }
            Sway(hz) => {
                cycle(k, hz);
                extend(k, 0.11);
                d[1][POS_A + 3] = 0.48;
                d[1][POS_B + 3] = -0.39;
                d[1][POS_A + 1] = 0.16 / 48.;
            }
            Ripple(time) => {
                k[POS_A + 3] = 0.28;
                k[POS_B + 3] = 0.67;
                k[DECAY] = (k[DECAY] - 0.075).max(0.3);
                delay(k, time, 0.52, 0.39);
            }
            Room(size) => {
                let r = effect(REVERB);
                k[r..r + STRIDE].copy_from_slice(&[
                    size,
                    0.3 + 0.55 * size,
                    0.46,
                    0.96,
                    0.19,
                    0.16 + size * 0.24,
                    1.,
                ]);
                k[POS_B + 3] = 0.78;
                extend(k, 0.046 + 0.049 * size);
            }
            Swell(rise) => {
                k[ATTACK] = ms(rise);
                k[ENV2] = ms(rise * 1.3);
                k[POS_C + 4] *= 0.09;
                d[2][CUTOFF] = 0.21;
                extend(k, 0.15);
            }
            Chorus(depth) => {
                let ch = effect(CHORUS);
                k[ch..ch + STRIDE].copy_from_slice(&[0.27, depth, 0.24, 0.77, 0.4, 0.41, 1.]);
                k[POS_B + 1] = (k[POS_B + 1] - 0.17 * depth / 48.).clamp(0., 1.);
                extend(k, 0.085);
            }
            Phase(index) => {
                k[NETWORK + 1] = index;
                k[POS_B + 1] = (k[POS_A + 1] + 19. / 48.).min(1.);
                d[2][NETWORK + 1] = 0.17;
                k[CUTOFF] = (k[CUTOFF] + 0.086).min(1.);
            }
            Body(material) => {
                k[BODY] = 0.24;
                k[BODY + 1] = material;
                k[BODY + 2] = 0.35;
                k[BODY + 4] = 0.67;
                k[BODY + 5] = 0.26;
                k[BODY_FREQ_DAMP] = (0.72 - 0.38 * material).clamp(0.24, 0.78);
                k[BODY + 8] = 0.78;
                extend(k, 0.085);
            }
            Shell => {
                // With Aux continuously exciting the resonator, tune down
                // the shell and shorten the modes without raising the mix.
                k[BODY + 1] = 0.;
                k[BODY + 4] = 0.32;
                k[BODY + 7] = 0.39;
                k[BODY_EXT_EXCITE] = 0.43;
                k[CUTOFF] = 0.39;
                k[POS_A + 1] = 0.25;
                k[POS_A + 3] = 0.23;
                k[POS_A + 4] = 0.22;
            }
            Drive(amount) => {
                k[DRIVE_A] = amount;
                k[DRIVE_A + 1] = 0.41;
                k[MIX] = 0.27;
                k[RES] = 0.39;
                k[CUTOFF] = (k[CUTOFF] + 0.055).min(1.);
            }
            Ring(ring) => {
                k[MATRIX_RING + 1] = ring;
                k[POS_B + 1] = (k[POS_A + 1] + 0.18).min(1.);
                d[2][POS_B + 1] = 0.031;
                extend(k, 0.067);
            }
            Wave(position) => {
                k[POS_A] = position;
                d[2][POS_A] = 0.47 - position;
                k[RES] = 0.4;
                k[POS_C + 4] *= 0.38;
                extend(k, 0.072);
            }
            Flange(mix) => {
                let fl = effect(crate::effects::FLANGER);
                k[fl..fl + STRIDE].copy_from_slice(&[0.41, 0.73, 0.59, 0.27, 0.71, mix, 1.]);
                k[DECAY] = (k[DECAY] - 0.058).max(0.28);
                k[CUTOFF] = (k[CUTOFF] + 0.12).min(1.);
            }
            Skip(offset) => {
                k[trim(0)] = offset;
                k[ATTACK] = ms(7.);
                k[POS_A + 1] = (k[POS_A + 1] - 0.17 / 48.).clamp(0., 1.);
                extend(k, 0.07);
            }
        }
    }
}
