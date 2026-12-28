use super::{
    preset,
    scenes::Art::{self, *},
    Bore::{self, *},
    Horn,
    Players::{self, *},
};

const fn horn(
    name: &'static str,
    first: &'static str,
    bore: Bore,
    register: i8,
    players: Players,
    voice: [f32; 6],
    variations: [(&'static str, Art); 4],
) -> Horn {
    let tags: &[&str] = match players {
        Legato(_) => &["Brass", "Lead", "Expressive"],
        Trio(..) => &["Brass", "Keys", "Expressive"],
        _ if register == -24 => &["Brass", "Bass", "Expressive"],
        _ => &["Brass", "Expressive"],
    };
    let [(n1, b), (n2, c), (n3, d), (n4, e)] = variations;
    Horn {
        preset: preset(name, tags, [first, n1, n2, n3, n4]),
        bore,
        register,
        players,
        voice,
        variations: [b, c, d, e],
    }
}

// Register in semitones. The array holds lip position, low-pass cutoff,
// resonance, attack and release in ms, and initial pitch dip in cents.
// Scene four is the wheel destination, paired with continuous vibrato.
#[rustfmt::skip]
pub(super) const HORNS: [Horn; 20] = [
    horn("Session Horn", "Clear", AllRound, 0, Solo, [0.36, 0.57, 0.13, 42., 256., 36.],
        [("Veil", Soft(95.)), ("Scoop", Scoop(2.)), ("Sing", Sing(5.26)), ("Pluck", Short(264.))]),
    horn("Round French Horn", "Horn", Conical, 0, Solo, [0.05, 0.50, 0.16, 66., 370., 33.],
        [("Stopped", Stop(0.55)), ("Call", Accent(14.)), ("Bloom", Bloom(215.)), ("Detached", Short(466.))]),
    horn("Solo Trumpet", "Open", Cylindrical, 12, Solo, [0.39, 0.68, 0.38, 24., 168., 41.],
        [("Cup", Cup(0.38)), ("Tongue", Accent(5.)), ("Brill", Flare(0.18)), ("Fall", Finish(-7.))]),
    horn("Tenor Trombone", "Tenor", Cylindrical, -12, Solo, [0.43, 0.53, 0.41, 47., 235., 44.],
        [("Bucket", Cup(0.26)), ("Slide", Scoop(5.)), ("Growl", Growl(19.)), ("Drop", Finish(-5.))]),
    horn("Satin Euphonium", "Round", Conical, -12, Solo, [0.08, 0.46, 0.39, 79., 398., 29.],
        [("Hush", Soft(151.)), ("Tenuto", Tenuto(586.)), ("Singing", Sing(4.74)), ("Portato", Short(559.))]),
    horn("Concert Tuba", "Tuba", Bass, -24, Solo, [0.21, 0.42, 0.32, 92., 306., 37.],
        [("Velvet", Soft(161.)), ("Punch", Accent(22.)), ("Blare", Flare(0.28)), ("Oom", Short(350.))]),

    // The four desks mirror the distinct sizes of the reference ensembles.
    horn("Seven French Horns", "Desks", Conical, 0, Section(7, 5.1), [0.04, 0.52, 0.17, 88., 419., 28.],
        [("Far", Space(0.83)), ("Pairs", Desks(2, 3.6)), ("Unfurl", Bloom(304.)), ("Calls", Short(455.))]),
    horn("Balcony Trumpets", "Four", Cylindrical, 12, Section(4, 3.7), [0.34, 0.71, 0.36, 34., 244., 32.],
        [("Mute", Cup(0.41)), ("Peal", Accent(9.)), ("Forward", Flare(0.21)), ("Doit", Finish(7.))]),
    horn("Six Trombones", "Six", Cylindrical, -12, Section(6, 6.2), [0.32, 0.54, 0.37, 59., 322., 36.],
        [("Duo", Desks(2, 5.)), ("Shove", Scoop(3.)), ("Brazen", Growl(15.)), ("Hits", Short(306.))]),
    horn("Euphonium Choir", "Choir", Conical, -12, Section(7, 5.7), [0.07, 0.48, 0.34, 113., 487., 24.],
        [("Near", Desks(3, 4.)), ("Arch", Space(0.76)), ("Swell", Bloom(381.)), ("March", Accent(18.))]),

    // Solo colours, slide techniques and mutes.
    horn("Evening Flugelhorn", "Warm", Conical, 0, Legato(38.), [0.14, 0.56, 0.21, 56., 312., 40.],
        [("Breath", Soft(107.)), ("Lean", Scoop(1.5)), ("Lilt", Sing(5.48)), ("Sigh", Finish(-3.))]),
    horn("Silver Cornet", "Cornet", Conical, 12, Legato(21.), [0.23, 0.64, 0.29, 32., 211., 35.],
        [("Silk", Tenuto(356.)), ("Point", Accent(6.)), ("Lift", Flare(0.15)), ("Skip", Short(201.))]),
    horn("Piccolo Trumpet", "High", Cylindrical, 19, Solo, [0.26, 0.76, 0.27, 17., 128., 21.],
        [("Lace", Soft(53.)), ("Twin", Desks(2, 4.)), ("Crown", Sing(6.05)), ("Stacc", Short(129.))]),
    horn("Bass Trombone", "Bass", Bass, -12, Legato(92.), [0.38, 0.47, 0.32, 54., 276., 45.],
        [("Round", Tenuto(435.)), ("Reach", Scoop(7.)), ("Rasp", Growl(23.)), ("Fall", Finish(-9.))]),
    horn("Hunting Horn", "Field", Conical, 0, Solo, [0.24, 0.58, 0.22, 33., 434., 30.],
        [("Shade", Stop(0.36)), ("Rally", Accent(8.)), ("Valley", Space(0.77)), ("Leap", Finish(5.))]),
    horn("Velvet Cup Trumpet", "Cup", Muted, 12, Legato(26.), [0.30, 0.59, 0.35, 39., 184., 34.],
        [("Deep", Cup(0.29)), ("Open", Open), ("Shake", Sing(6.43)), ("Spit", Short(182.))]),
    horn("Plunger Trombone", "Half", Muted, -12, Legato(71.), [0.46, 0.50, 0.42, 28., 215., 42.],
        [("Closed", Stop(0.66)), ("Open", Open), ("Wah", Plunger(2.56)), ("Laugh", Finish(4.))]),

    // Three individual notes per key, voiced from the bottom up.
    horn("Chapel Brass Trio", "Fifth", Conical, -12, Trio(7, 12), [0.15, 0.53, 0.21, 96., 507., 23.],
        [("Major", Chord(4, 12)), ("Minor", Chord(3, 12)), ("Nave", Space(0.91)), ("Amen", Chord(5, 9))]),
    horn("Tower Fanfare", "Open", Cylindrical, 0, Trio(12, 19), [0.33, 0.68, 0.27, 27., 301., 36.],
        [("Sus", Chord(5, 12)), ("Flame", Accent(7.)), ("Blaze", Flare(0.23)), ("Stabs", Short(248.))]),
    horn("Low Brass Choir", "Low", Bass, -24, Trio(12, 19), [0.26, 0.45, 0.26, 142., 647., 31.],
        [("Hollow", Chord(7, 12)), ("Pedal", Chord(12, 24)), ("Rise", Bloom(442.)), ("Heavy", Accent(25.))]),
];
