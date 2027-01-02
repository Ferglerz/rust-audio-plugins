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

// A quiet layer can be opened by a modulation route. Only start linked
// if all audible contours agree in every scene.
pub(super) fn initialize_link(p: &mut super::Program) {
    let mut used = [false; 4];
    let sounds = || {
        std::iter::once(p.live.as_ref())
            .chain(p.bank.slots.iter().flatten().map(|slot| &slot.sound))
    };
    for patch in sounds() {
        for (row, target) in p.design.amp_routing.targets.iter().enumerate() {
            used[row] |= target.audible(patch, [false; 4])
                || patch.depth[AMP_SOURCES[row]].iter().any(|&d| d != 0.);
        }
    }
    let start = ADSR[used.iter().position(|&v| v).unwrap_or(0)];
    let split = sounds().any(|s| {
        ADSR.into_iter().enumerate().any(|(row, a)| {
            // Factory scene offsets can round a shared stage by one ULP.
            if used[row] && (0..4).any(|i| {
                (s.knobs[a + i] - s.knobs[start + i]).abs() > f32::EPSILON
            }) {
                return true;
            }
            // A common depth (e.g. Macro 4 on all Juno releases) belongs
            // to both versions. Keep row-specific or conditioned routes split.
            s.depth.iter().enumerate().any(|(src, route)| {
                route[a..a + 4] != route[start..start + 4]
                    || (a..a + 4).any(|key| {
                        route[key] != 0.
                            && (p.design.modifiers.get(src, key) != 0
                                || p.design.map(src, key) != 0
                                || p.design.timing.get(crate::timing::id(src, key)).is_some())
                    })
            })
        })
    });
    for patch in std::iter::once(p.live.as_mut())
        .chain(p.bank.slots.iter_mut().flatten().map(|slot| &mut slot.sound))
    {
        patch.knobs.copy_within(start..start + 4, LINK_ADSR);
        patch.knobs[AMP_LINK] = if split { 0. } else { 1. };
        if !split {
            for route in &mut patch.depth {
                route.copy_within(start..start + 4, LINK_ADSR);
            }
            // Start all four layers together, including the silent ones.
            for a in ADSR {
                patch.knobs.copy_within(LINK_ADSR..LINK_ADSR + 4, a);
            }
        }
    }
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
                assert!(editing_linked(&p.live.knobs), "{name}");
            }
            for sound in std::iter::once(p.live.as_ref())
                .chain(p.bank.slots.iter().flatten().map(|slot| &slot.sound))
            {
                if editing_linked(&sound.knobs) {
                    for a in ADSR {
                        assert_eq!(sound.knobs[a..a + 4], sound.knobs[LINK_ADSR..], "{name}");
                        assert!(sound.depth.iter().all(|d| d[a..a + 4] == d[LINK_ADSR..]), "{name}");
                    }
                }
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
                restored.live.knobs[AMP_LINK..], original.live.knobs[AMP_LINK..],
                "{name}"
            );
            for slot in 0..SLOTS.len() {
                let before = original.bank.scene(slot).unwrap();
                let after = restored.bank.scene(slot).unwrap();
                for start in CONTOURS {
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
