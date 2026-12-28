use super::*;
use crate::program::STRUCK_START;

// Keep the original names and the live patch. Give each technique on
// the scene strip its own articulation, in the order printed on the strip.
#[rustfmt::skip]
pub(super) fn variations(i: usize) -> [Gesture; 4] {
    if i >= STRUCK_START {
        return match i - STRUCK_START {
            10 => [Thumb(8.), Nail(0.84), Room(0.23), Mute(175.)], // Thumbed Cedar
            11 => [Thumb(14.), Nail(0.82), Chorus(0.43), Mute(240.)], // Twin Courses
            12 => [Bend(-2.), Phase(0.53), Body(0.83), Mute(125.)], // Porcelain Pick
            13 => [Thumb(12.), Nail(0.91), Room(0.36), Mute(210.)], // Elastic Pizz
            14 => [Thumb(10.), Phase(0.32), Body(0.), Mute(152.)], // Pocket Zither
            15 => [Thumb(6.), Ring(0.6), Ripple(167.), Mute(89.)], // Pixel Banjo
            16 => [Swell(90.), Harmonic(12.), Sway(1.43), Ripple(313.)], // Reef Harp
            17 => [Thumb(16.), Pair(8.), Room(0.57), Harmonic(19.)], // Fifth String
            18 => [Thumb(9.), Nail(0.72), Roll(6.5), Mute(104.)], // Marble Run
            19 => [Thumb(12.), Drive(0.34), Chorus(0.66), Mute(196.)], // Velvet Plectrum
            _ => unreachable!(),
        };
    }
    match i {
        31 => [Swell(62.), Pair(-9.), Sway(1.6), Mute(152.)], // Pine needles
        32 => [Room(0.87), Body(0.17), Ripple(236.), Bend(3.)], // Crystal rain
        33 => [Thumb(10.), Body(0.5), Bend(-2.), Nail(0.82)], // Bright nylon
        34 => [Swell(110.), Pair(6.), Chorus(0.51), Mute(94.)], // Sand harp
        35 => [Thumb(16.), Phase(0.4), Ripple(342.), Bend(7.)], // Tuned drops
        36 => [Bend(-5.), Ring(0.63), Ripple(164.), Mute(93.)], // Clockwork
        43 => [Room(0.64), Body(0.33), Skip(0.09), Nail(0.79)], // Copper sampler
        66 => [Chorus(0.49), Wave(0.17), Wah(2.75), Mute(175.)], // Clavinet snap
        68 => [Thumb(13.), Pair(-7.), Bend(-3.), Nail(0.87)], // Koto string
        69 => [Room(0.51), Body(0.83), Roll(12.), Mute(202.)], // Marimba wood
        70 => [Room(0.83), Harmonic(12.), Ripple(319.), Mute(315.)], // Glass harp
        72 => [Body(0.17), Phase(0.41), Sway(4.1), Thumb(9.)], // Ceramic kalimba
        79 => [Swell(123.), Ring(0.58), Sway(1.3), Mute(231.)], // Steel chimes
        87 => [Room(0.48), Nail(0.75), Ripple(158.), Mute(124.)], // Polyrhythm tap
        92 => [Thumb(17.), Body(0.33), Flange(0.58), Mute(192.)], // Morphing strike
        99 => [Swell(142.), Pair(8.), Sway(2.2), Mute(285.)], // Strike and bow
        101 => [Room(0.63), Body(0.17), Ring(0.51), Nail(0.56)], // Pluck to glass
        107 => [Room(0.75), Shell, Roll(8.75), Mute(159.)], // Modal Drum Resonator
        _ => unreachable!(),
    }
}
