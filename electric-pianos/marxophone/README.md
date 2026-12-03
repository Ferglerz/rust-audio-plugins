# Marxophone

A standalone CLAP and VST3 instrument. It is not one of the models inside Electric Pianos.

The melody is twenty-five chromatic courses, MIDI 60 through 84. Each course is a unison pair of steel strings. A leaf spring bounces on the pair while the note is held. Four accompaniment groups, labeled C, G, F, and A minor, are single plucks of three open strings. Bearing force from every course drives a four-mode soundboard in this crate.

String motion uses the shared dispersive course in `pleasant-dsp`: the same solver as the CP-80, Storytone, Baldwin, and Neo-Bechstein. The piano hammer inside that solver stays unused for the melody. The leaf spring supplies contact force through `step_external`.

## What is assumed

No Marxophone specimen was measured for this build. Speaking length, tension, stiffness, hammer mass, contact stiffness, strike position, unison spread, chord pitches, and soundboard modes are assumed. The two-octave chromatic melody and the four chord groups follow the usual description of a Marxochime melody bank plus accompaniment, not a particular serial number.

## Expression

Per-note pressure, including MPE channel pressure, sets how close the held spring rides to the string. A deeper hold bounces faster and harder. With no pressure event, a medium hold still reiterates.

Slide is per-note pitch. `PolyTuning` and the note's MIDI channel bend add, then clamp to the Bend knob. Bend on MIDI channel 0 is the manager bend and shifts every voice. This is an expressive extension: a historical Marxophone does not fret or retune a course while it sounds.

Brightness moves that note's hammer along the string, around the Strike knob. Expression scales contact stiffness, from a soft face to a metal hammer.

The on-screen keyboard plays the melody range. The four buttons pluck the chord groups. Drag hints and the expression map stay in the bottom tooltip.
