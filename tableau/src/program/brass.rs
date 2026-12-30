//! Brass inspired by the Horn series and Swiss Army Horn in the supplied
//! Vital bank. The phase warp and all voicings are synthesized in Tableau.
use super::{classics::envelope, preset, struck::ms, Program, ShippedPreset};
use crate::{
    assets::{Custom, Drawing, Source::*},
    effects::REVERB,
    input::AuxSendSource,
    modulation::Point,
    morph::connection,
    patch::*,
    performance::Mode,
    waves::LEN,
};
use std::{
    f32::consts::TAU,
    sync::{Arc, OnceLock},
};

mod catalog;
mod scenes;
#[cfg(test)]
mod tests;
use catalog::HORNS;
use scenes::Art;

pub(super) const COUNT: usize = HORNS.len();

pub(super) const fn entry(i: usize) -> ShippedPreset {
    HORNS[i].preset
}

#[derive(Clone, Copy)]
enum Players {
    Solo,
    Legato(f32),         // portamento in ms
    Section(usize, f32), // players and outer detune in cents
    Trio(i8, i8),        // intervals from the lowest part
}

#[derive(Clone, Copy)]
enum Bore {
    AllRound,
    Conical,
    Cylindrical,
    Bass,
    Muted,
}

struct Horn {
    preset: ShippedPreset,
    bore: Bore,
    register: i8,
    players: Players,
    // Starting frame, cutoff, resonance, attack ms, release ms, scoop cents.
    voice: [f32; 6],
    variations: [Art; 4],
}

// A phase-warped sine. The angular map tan(phi/2) = (1-q)/(1+q) *
// tan(theta/2) squeezes the zero crossing at the centre of the cycle.
// The closed form below keeps the peak at unity and all frames in phase.
fn lip_table() -> Arc<Custom> {
    static TABLE: OnceLock<Arc<Custom>> = OnceLock::new();
    TABLE
        .get_or_init(|| {
            let cycles = (0..=12)
                .map(|frame| {
                    let x = frame as f32 / 12.;
                    let q = 1. - (1. - 0.87 * x).powf(1.47);
                    (0..LEN)
                        .map(|n| {
                            let (s, c) = (TAU * n as f32 / LEN as f32).sin_cos();
                            s * (1. - q * q) / (1. + q * q + 2. * q * c)
                        })
                        .collect()
                })
                .collect();
            Arc::new(
                Custom::try_from(Drawing {
                    name: "Lip pressure".into(),
                    cycles,
                    transform: Default::default(),
                })
                .expect("valid synthesized lip cycles"),
            )
        })
        .clone()
}

fn rate_hz(hz: f32) -> f32 {
    (hz / rate(0.)).log2() / 9.
}

fn section(k: &mut [f32; N], count: usize, cents: f32) {
    k[stack(0)] = voice_value(count);
    k[stack(0) + 1] = cents / 50.;
    k[stack(0) + 2] = if count > 1 { 0.78 } else { 0. };
}

// Peak 50 ms across three registers, velocity 0.85. Keep the player's
// output control at the same -6 dB as the other Tableau instruments.
#[rustfmt::skip]
const GAIN: [f32; COUNT] = [
    1.176, 0.870, 1.296, 1.276, 0.864,
    1.013, 1.936, 1.424, 1.598, 1.963,
    0.914, 1.014, 1.069, 1.227, 1.022,
    1.990, 1.990, 0.940, 1.006, 1.015,
];

pub(super) fn build(p: &mut Program, i: usize) {
    let horn = &HORNS[i];
    p.fade = 0.055;
    p.routes[connection(4, 3)].depth = 1.;
    voice(p, horn);
    if matches!(horn.preset.name, "Round French Horn" | "Evening Flugelhorn") {
        // Very light singing harmonic Sustainer on solo conical horns (restrained mix).
        let b = effect(crate::effects::SUSTAINER);
        p.live.knobs[b..b + 6].copy_from_slice(&[0.35, 0.40, 0.45, 0.38, 0.55, 0.18]);
        p.live.knobs[b + crate::effects::POWER] = 1.;
    }
    if horn.variations.iter().any(|v| matches!(v, Art::Finish(_))) {
        scenes::ending(p);
    }
    p.trim_layers(GAIN[i]);
    for (slot, name) in horn.preset.scenes.into_iter().enumerate() {
        let mut scene = *p.live;
        if slot > 0 {
            horn.variations[slot - 1].apply(&mut scene);
        }
        p.bank.save(slot, &scene);
        p.bank.slots[slot].as_mut().unwrap().name = name.into();
    }
}

fn voice(p: &mut Program, horn: &Horn) {
    let [frame, cut, res, attack, release, dip] = horn.voice;
    let k = &mut p.live.knobs;
    let d = &mut p.live.depth;
    // A is the sustained lip oscillation. B reinforces the bore and C
    // speaks briefly with the tongue. In a trio B and C are full parts.
    let root = horn.register as f32;
    let (tracking, upper, edge, vibrato, room) = match horn.bore {
        Bore::AllRound => (0.36, 0.054, 0.064, 5.26, 0.30),
        Bore::Conical => (0.08, 0.063, 0.046, 4.94, 0.34),
        Bore::Cylindrical => (0.32, 0.082, 0.102, 5.56, 0.24),
        Bore::Bass => (0.18, 0.124, 0.077, 4.43, 0.29),
        Bore::Muted => (0.24, 0.098, 0.134, 5.86, 0.17),
    };
    p.library.tables[0] = Some(lip_table());
    p.design.input.aux_send = AuxSendSource::Pink;
    let rank = matches!(horn.players, Players::Section(..));
    let (b, c, level_b, level_c, env_b, env_c) = match horn.players {
        Players::Trio(b, c) => {
            p.library.set_sources(k, [Table, Table, Table]);
            p.library.tables[1] = Some(lip_table());
            p.library.tables[2] = Some(lip_table());
            (
                root + b as f32,
                root + c as f32,
                0.27,
                0.20,
                [attack * 1.31, 1150., 0.86, release * 0.86],
                [attack * 0.76, 810., 0.75, release * 0.67],
            )
        }
        players => {
            p.library.set_sources(k, [Table, Triangle, Dsf]);
            match players {
                Players::Section(n, cents) => section(k, n, cents),
                Players::Legato(glide) => {
                    p.setup.mode = Mode::Legato;
                    k[GLIDE] = (glide / 2000.).sqrt();
                }
                _ => {}
            }
            // Keep reinforcement on the harmonic series at the top of
            // the tuning range. Clamping the piccolo would add a fourth.
            let octave = if root <= 12. { root + 12. } else { root };
            (
                octave,
                if root <= 5. { root + 19. } else { octave },
                upper,
                edge,
                [attack * 1.34, 660., 0.68, release * 0.71],
                [(attack * 0.24).max(2.), attack + 94., 0., 52.],
            )
        }
    };
    for (j, (pos, (semi, cents, pan, level))) in POSITIONS
        .into_iter()
        .zip([
            (root, 0., 0.5, 0.48),
            (b, if rank { 4. } else { 1.6 }, 0.29, level_b),
            (c, -3.4, 0.71, level_c),
        ])
        .enumerate()
    {
        k[pos + 1] = pitch_value(semi + cents / 100.);
        k[pos + 3] = pan;
        k[pos + 4] = level;
        // A single scoop per note followed by wheel-controlled vibrato.
        d[0][pos + 1] = dip / 100. * [1., 0.78, 0.55][j] / 48.;
        d[1][pos + 1] = [0.10, 0.092, 0.114][j] / 48.;
        *p.design.modifiers.get_mut(1, pos + 1) = 5;
        if j == 0 || matches!(horn.players, Players::Trio(..)) {
            // Compensate the upper register without darkening the root.
            k[pos] = frame + tracking * 0.45;
            d[KEY_SOURCE][pos] = -tracking;
            d[AMP_SOURCES[j]][pos] = 0.313;
            d[3][pos] = 0.065;
            d[PRESSURE][pos] = 0.16;
            d[SLIDE][pos] = -0.13;
            d[9][pos] = 0.28;
        }
    }
    if !matches!(horn.players, Players::Trio(..)) {
        k[POS_C] = 0.47;
        d[AMP_SOURCES[2]][POS_C] = 0.29;
    }
    for (a, shape) in ADSR.into_iter().zip([
        [attack, 1200., 0.93, release],
        env_b,
        env_c,
        [(attack * 0.12).max(2.), attack + 118., 0., 42.],
    ]) {
        k[a..a + 4].copy_from_slice(&envelope(shape));
        d[10][a] = 0.22;
        d[3][a] = -0.043;
    }
    // Separate breath and bell resonances. Feed is just the short air jet.
    k[SEND + 3] = 0.;
    k[FILTER_SENDS[1] + 3] = 1.;
    k[AUX] = if rank { 0.093 } else { 0.061 };
    k[CUT2] = cut + 0.08;
    k[MODE2] = 0.5;
    k[RES2] = 0.31;
    k[CUTOFF] = cut;
    k[TRACK] = 0.44;
    k[RES] = res;
    if matches!(horn.bore, Bore::Muted) {
        k[MODE] = 0.30;
        k[WET] = 0.92;
    }
    d[3][CUTOFF] = 0.071;
    d[3][AUX] = 0.043;
    d[PRESSURE][CUTOFF] = 0.16;
    d[PRESSURE][POS_A + 4] = 0.132;
    d[SLIDE][MODE] = 0.24;
    d[SLIDE][RES] = 0.20;
    d[ENV4_SOURCE][CUTOFF] = 0.069;
    // The four controls follow the reference's timbre, attack, low-pass
    // and pluck controls. The last scales a transient filter contour.
    d[9][RES] = if matches!(horn.bore, Bore::AllRound) {
        0.39
    } else {
        0.11
    };
    d[11][CUTOFF] = 0.26;
    d[12][CUTOFF] = -0.16;
    d[ENV4_SOURCE][RES] = 0.25;
    *p.design.modifiers.get_mut(ENV4_SOURCE, RES) = 13;
    d[AMP_SOURCES[2]][CUTOFF] = 0.29;
    *p.design.modifiers.get_mut(AMP_SOURCES[2], CUTOFF) = 13;
    for a in ADSR {
        d[12][a + 2] = -0.94;
        d[12][a + 1] = -0.16;
    }
    // Subtle breath fluctuations are strongest on the flexible solo horn.
    let drift = match horn.bore {
        Bore::AllRound => 1.,
        _ if rank => 0.68,
        _ => 0.39,
    };
    k[RANDOM + 1] = rate_hz(1.73);
    d[8][POS_A + 1] = 0.027 * drift / 48.;
    d[8][POS_A + 4] = 0.048 * drift;
    d[8][POS_B + 1] = -0.042 * drift / 48.;
    k[RATE_1] = rate_hz(5.);
    let scoop = &mut p.design.lfos[0];
    scoop.custom = true;
    scoop.count = 5;
    scoop.mode = 2;
    for (point, (x, y, bend)) in scoop.points.iter_mut().zip([
        (0., -1., 0.71),
        (0.14, -0.46, 0.32),
        (0.39, -0.13, 0.44),
        (0.74, -0.027, 0.28),
        (1., 0., 0.),
    ]) {
        *point = Point { x, y, bend };
    }
    k[RATE_2] = rate_hz(vibrato);
    k[RATE_2 + 1] = 0.;
    let r = effect(REVERB);
    k[r..r + STRIDE].copy_from_slice(&[
        0.49,
        0.46,
        0.49,
        0.91,
        0.12,
        room + if rank { 0.065 } else { 0. },
        1.,
    ]);
}
