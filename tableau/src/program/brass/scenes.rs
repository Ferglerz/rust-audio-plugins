use super::*;

#[derive(Clone, Copy)]
pub(super) enum Art {
    Soft(f32),
    Scoop(f32),
    Sing(f32),
    Short(f32),
    Accent(f32),
    Bloom(f32),
    Cup(f32),
    Stop(f32),
    Flare(f32),
    Finish(f32),
    Growl(f32),
    Tenuto(f32),
    Space(f32),
    Desks(usize, f32),
    Plunger(f32),
    Chord(i8, i8),
    Open,
}

// Extra one-shot movement for the end of a held note. Only the fall
// and doit scenes route this curve to oscillator pitch.
pub(super) fn ending(p: &mut Program) {
    let l = &mut p.design.curves.shapes[0];
    l.mode = 2;
    l.custom = true;
    l.count = 5;
    for (pt, (x, y, bend)) in l.points.iter_mut().zip([
        (0., 0., 0.),
        (0.37, 0., -0.42),
        (0.52, 0.06, -0.64),
        (0.86, 0.73, 0.31),
        (1., 1., 0.),
    ]) {
        *pt = Point { x, y, bend };
    }
    p.design.curves.rates[0] = rate_hz(1.56);
}

fn onset(k: &mut [f32; N], time: f32) {
    for (a, ratio) in ADSR.into_iter().zip([1., 1.17, 0.56, 0.27]) {
        k[a] = ms((time * ratio).max(2.));
    }
}

impl Art {
    pub(super) fn apply(self, scene: &mut Patch) {
        use Art::*;
        // Pull back the open bell and the smaller, more coherent groups
        // that replace the wide seven-player stacks.
        match self {
            Open => Program::trim_patch(scene, 0.57),
            Desks(..) if voice_count(0, &scene.knobs) == 7 => Program::trim_patch(scene, 0.58),
            _ => {}
        }
        let k = &mut scene.knobs;
        let d = &mut scene.depth;
        let hall = effect(REVERB);
        match self {
            Soft(time) => {
                onset(k, time);
                k[POS_A] = (k[POS_A] - 0.13).max(0.);
                k[CUTOFF] -= 0.066;
                k[AUX] *= 0.47;
                k[POS_C + 4] *= 0.47;
                k[RELEASE] = ms(421.);
            }
            Scoop(step) => {
                k[RATE_1] = rate_hz(2.26);
                for pos in POSITIONS {
                    d[0][pos + 1] = step / 48.;
                }
                d[0][CUTOFF] = 0.15;
                k[GLIDE] = 0.24;
            }
            Sing(hz) => {
                k[RATE_2] = rate_hz(hz);
                // The vibrato itself is wheel-scaled. LFO 4 adds a light
                // independent pulse to the tone even on a direct recall.
                d[16][POS_A] = 0.056;
                d[16][POS_A + 4] = 0.11 * k[POS_A + 4];
                d[1][POS_A + 1] = 0.18 / 48.;
                k[POS_A] += 0.083;
                k[CUTOFF] += 0.063;
                k[RELEASE] = ms(428.);
            }
            Short(time) => {
                onset(k, 6.);
                for a in ADSR {
                    k[a + 1] = k[a + 1].min(ms(time));
                    k[a + 2] = 0.;
                    k[a + 3] = ms(time * 0.21);
                }
                k[hall + 5] *= 0.47;
                k[MIX] = 0.08;
                d[ENV4_SOURCE][POS_A + 4] = 0.14 * k[POS_A + 4];
                d[3][CUTOFF] = 0.18;
                d[2][POS_A] = 0.43;
            }
            Accent(attack) => {
                onset(k, attack);
                k[DECAY] = ms(322.);
                k[SUSTAIN] = 0.63;
                k[POS_C + 4] *= 1.37;
                k[AUX] *= 1.26;
                k[RES] += 0.09;
                k[MIX] = 0.11;
                d[ENV4_SOURCE][POS_A + 1] = 0.01;
                d[ENV4_SOURCE][CUTOFF] = 0.21;
                d[ENV4_SOURCE][POS_A] = 0.22;
            }
            Bloom(time) => {
                onset(k, time);
                // The bell opens after the fundamental.
                k[ENV2] = ms(time * 1.68);
                k[POS_A] = (k[POS_A] - 0.08).max(0.);
                d[2][POS_A] = 0.48;
                d[AMP_SOURCES[1]][CUTOFF] = 0.18;
                k[RELEASE] = ms(638.);
                k[hall + 5] += 0.075;
            }
            Cup(mode) => {
                k[MODE] = mode;
                k[WET] = 0.90;
                k[CUTOFF] -= 0.072;
                k[RES] = 0.42;
                k[POS_B + 4] *= 0.57;
                k[OSC_SYMMETRY[0]] = 0.38;
                k[hall + 5] *= 0.57;
            }
            Stop(amount) => {
                k[MODE] = 0.24;
                k[WET] = 0.79;
                k[RES] = amount;
                k[CUTOFF] -= 0.045;
                k[POS_A] += 0.12;
                k[OSC_SYMMETRY[0]] = 0.68;
                d[ENV4_SOURCE][POS_A + 1] = -0.019;
                k[RELEASE] = ms(124.);
            }
            Flare(amount) => {
                k[POS_A] += amount;
                k[CUTOFF] += 0.104;
                k[MIX] = 0.14;
                k[RES] += 0.058;
                d[PRESSURE][POS_B + 4] = 0.096;
                k[POS_C + 4] *= 1.24;
            }
            Finish(step) => {
                for pos in POSITIONS {
                    d[15][pos + 1] = step / 48.;
                    d[15][pos + 4] = -k[pos + 4];
                }
                d[15][CUTOFF] = -0.19;
                d[15][POS_A] = 0.18;
                k[hall + 5] += 0.06;
            }
            Growl(hz) => {
                k[RATE_2] = rate_hz(hz);
                k[MIX] = 0.10;
                k[POS_A] += 0.07;
                d[1][POS_A] = 0.11;
                d[1][POS_A + 4] = 0.23 * k[POS_A + 4];
                d[1][CUTOFF] = 0.061;
                k[MATRIX_RING + 1] = 0.21;
            }
            Tenuto(tail) => {
                k[RELEASE] = ms(tail);
                k[ENV2 + 3] = ms(tail * 0.8);
                k[SUSTAIN] = 1.;
                k[POS_A] = (k[POS_A] - 0.08).max(0.);
                k[POS_B + 4] *= 1.46;
                k[ATTACK] = ms(106.);
                k[RATE_1] = rate_hz(9.);
            }
            Space(size) => {
                k[hall] = size;
                k[hall + 1] = 0.68;
                k[hall + 4] = 0.31;
                k[hall + 5] = 0.53;
                k[CUTOFF] -= 0.06;
                k[POS_B + 3] = 0.12;
                k[POS_C + 3] = 0.88;
                k[RELEASE] = ms(843.);
            }
            Desks(count, width) => {
                section(k, count, width);
                k[POS_B + 3] = 0.18;
                k[POS_C + 3] = 0.82;
                k[hall + 5] = 0.18;
                k[ATTACK] = ms(49.);
            }
            Plunger(hz) => {
                k[RATE_2] = rate_hz(hz);
                k[RES] = 0.54;
                d[1][CUTOFF] = 0.19;
                d[1][MODE] = -0.25;
                d[1][POS_A] = 0.093;
            }
            Chord(b, c) => {
                k[POS_B + 1] = k[POS_A + 1] + b as f32 / 48.;
                k[POS_C + 1] = k[POS_A + 1] + c as f32 / 48.;
                k[ENV2] = ms(68.);
                k[ADSR[2]] = ms(115.);
            }
            Open => {
                k[MODE] = 0.;
                k[RES] = 0.17;
                k[CUTOFF] += 0.12;
                k[POS_A] -= 0.12;
                k[RELEASE] = ms(292.);
            }
        }
    }
}
