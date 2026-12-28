//! Amp routing belongs to the program. Each scene owns its four contours.
//! Keep a destination for Feed on voices that use noise or external audio.
use super::{struck::ms, ShippedPreset};
use crate::{
    modulation::{AmpOp, AmpRouting, AmpTarget, Design},
    patch::*,
};

pub(super) fn design() -> Box<Design> {
    let mut design = Box::<Design>::default();
    design.amp_routing = AmpRouting {
        targets: [
            AmpTarget::OscA,
            AmpTarget::OscB,
            AmpTarget::OscC,
            AmpTarget::Feed,
        ],
        ops: [AmpOp::Add; 4],
    };
    design
}

// Link changes editing only. A quiet layer can still be opened by a
// modulation route, and another scene can introduce a different contour.
pub(super) fn needs_split(p: &super::Program) -> bool {
    let mut used = [false; 4];
    let sounds = || {
        std::iter::once(p.live.as_ref())
            .chain(p.bank.slots.iter().flatten().map(|slot| &slot.sound))
    };
    for patch in sounds() {
        let active =
            |key: usize| patch.knobs[key] != 0. || patch.depth.iter().any(|d| d[key] != 0.);
        for (row, target) in p.design.amp_routing.targets.iter().enumerate() {
            used[row] |= [POS_A + 4, POS_B + 4, POS_C + 4, AUX]
                .into_iter()
                .enumerate()
                .any(|(j, level)| {
                    target.includes(j)
                        && (active(level)
                            || (j < 3 && (active(LOWER[j][0]) || active(UPPER[j][0]))))
                        && FILTER_SENDS.iter().any(|send| active(send + j))
                })
                || patch.depth[AMP_SOURCES[row]].iter().any(|&d| d != 0.);
        }
    }
    let Some(first) = used.iter().position(|&v| v) else {
        return false;
    };
    let start = ADSR[first];
    sounds().any(|s| {
        ADSR.into_iter().enumerate().any(|(row, a)| {
            // Factory scene offsets can round a shared stage by one ULP.
            used[row] && (0..4).any(|i| (s.knobs[a + i] - s.knobs[start + i]).abs() > f32::EPSILON)
        })
    })
}

// Feed is silent. A second attack reinforces the paired string
// briefly after the first pick, without lengthening the tail.
pub(super) fn course(design: &mut Design, k: &mut [f32; N], stagger: f32) {
    design.amp_routing.targets[3] = AmpTarget::OscB;
    k[ENV2] = ms(stagger);
    k[ADSR[3]] = ms(stagger * 2.6);
    k[ADSR[3] + 1] = ms(133.);
}

// Voices with a single specified VCA contour use it for the fundamental.
// Scale the other layers in time, preserving each scene's attack and tail.
// The timing knobs cover twelve octaves. Sustain is a linear fraction.
pub(super) fn layers(k: &mut [f32; N], preset: ShippedPreset) {
    let has = |tag| preset.tags.contains(&tag);
    let [a, d, s, r] = [k[ATTACK], k[DECAY], k[SUSTAIN], k[RELEASE]];
    let mut shape = |row: usize, onset: f32, decay: f32, hold: f32, release: f32| {
        let time = |value: f32, ratio: f32| (value + ratio.log2() / 12.).clamp(0., 1.);
        let start = ADSR[row];
        k[start..start + 4].copy_from_slice(&[
            time(a, onset),
            time(d, decay),
            s * hold,
            time(r, release),
        ]);
    };
    if has("Pluck") {
        // The course follows the body. Pick and fret noise die away first.
        shape(1, 1.28, 0.76, 0.48, 0.75);
        shape(2, 0.8, 0.32, 0., 0.39);
        shape(3, 0.67, 0.15, 0., 0.24);
    } else if has("Bell") || has("Keys") {
        shape(1, 1.1, 0.81, 0.84, 0.8);
        shape(2, 0.91, 0.45, 0.31, 0.51);
        shape(3, 0.72, 0.21, 0., 0.36);
    } else if has("Bass") || has("Lead") || has("Seq") {
        // Preserve the sub on sustained notes. Shorten the upper edge.
        shape(1, 1., 0.88, 0.96, 0.86);
        shape(2, 0.91, 0.7, 0.81, 0.72);
        shape(3, 0.81, 0.56, 0.56, 0.66);
    } else if has("Pad") || has("Texture") {
        shape(1, 1.15, 1.12, 0.94, 1.09);
        shape(2, 1.36, 1.21, 0.81, 1.17);
        shape(3, 0.89, 0.74, 0.72, 0.85);
    } else {
        shape(1, 1.08, 0.94, 0.98, 0.9);
        shape(2, 1.17, 0.84, 0.86, 0.82);
        shape(3, 0.77, 0.68, 0.81, 0.69);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::{Program, SHIPPED};

    #[test]
    fn factory_envelope_routes() {
        let mut sum = 0;
        let mut product = 0;
        for (i, preset) in SHIPPED.iter().enumerate() {
            let p = Program::shipped(i);
            let name = preset.name;
            if matches!(
                name,
                "Initial sound" | "Copper sampler" | "Six Voice Strings"
            ) {
                assert!(!p.design.split_envelopes, "{name}");
            }
            let routing = p.design.amp_routing;
            for (source, target) in AmpTarget::ALL.into_iter().enumerate() {
                if routing.targets.iter().any(|t| t.includes(source)) {
                    continue;
                }
                // An unassigned layer would bypass the contour when held.
                let level = [POS_A + 4, POS_B + 4, POS_C + 4, AUX][source];
                for scene in std::iter::once(p.live.as_ref())
                    .chain(p.bank.slots.iter().flatten().map(|s| &s.sound))
                {
                    assert_eq!(scene.knobs[level], 0., "{name} has an ungated {target:?}");
                    assert!(
                        scene.depth.iter().all(|d| d[level] == 0.),
                        "{name} can open an ungated {target:?}"
                    );
                }
            }
            if routing.targets[3] != AmpTarget::Feed {
                match routing.ops[3] {
                    AmpOp::Add => sum += 1,
                    AmpOp::Multiply => product += 1,
                }
            }
        }
        assert!(sum > 0 && product > 0);
    }

    #[test]
    #[ignore = "round-trip all factory sounds and five scene contours in memory"]
    fn factory_envelope_round_trip() {
        for (i, preset) in SHIPPED.iter().enumerate() {
            let original = Program::shipped(i);
            let bytes = serde_json::to_vec(&original).unwrap();
            let restored: Program = serde_json::from_slice(&bytes).unwrap();
            let name = preset.name;
            assert!(restored.valid(), "{name}");
            assert_eq!(
                restored.design.amp_routing, original.design.amp_routing,
                "{name}"
            );
            assert_eq!(
                restored.design.split_envelopes, original.design.split_envelopes,
                "{name}"
            );
            for slot in 0..SLOTS.len() {
                let before = original.bank.scene(slot).unwrap();
                let after = restored.bank.scene(slot).unwrap();
                for start in ADSR {
                    assert_eq!(
                        &before.knobs[start..start + 4],
                        &after.knobs[start..start + 4],
                        "{name} scene {slot}"
                    );
                }
            }
        }
    }
}
