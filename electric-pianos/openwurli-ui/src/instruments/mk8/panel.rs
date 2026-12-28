//! MK8 tine-to-pole voicing and the standard stereo control panel.
use super::{set, toggle, EventContext, Instrument, Knob, PianoView, Rect, Target, WIDTH};
use pleasant_ui::{
    draw::Draw,
    instrument_action::{self as action, CASTING, FELT, RUBBER, STEEL, WOOD},
    point_in_rect,
    theme::{GOLD, LINE, MUTED, PANEL, TEAL, TEXT},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Volume,
    Drive,
    Envelope,
    Resonance,
    Enable,
    Wave,
    Rate,
    Depth,
    Sustain,
    Board,
    Preamp,
    Effects,
    Alternate,
    Comp,
    Chorus,
    Phaser,
    Delay,
    Tap,
    Fx(FxKnob),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FxKnob {
    Amount,
    Makeup,
    ChorusRate,
    ChorusDepth,
    PhaserRate,
    PhaserDepth,
    Time,
    Feedback,
    Mix,
    Ratio,
    ChorusTime,
    PhaserFreq,
    Spread,
    Jitter,
    DriveOut,
    Send,
}
impl FxKnob {
    pub(super) fn param(self, p: &crate::mk8::Mk8FxTone) -> &nih_plug::prelude::FloatParam {
        match self {
            Self::Amount => &p.amount,
            Self::Makeup => &p.makeup,
            Self::ChorusRate => &p.chorus_rate,
            Self::ChorusDepth => &p.chorus_depth,
            Self::PhaserRate => &p.phaser_rate,
            Self::PhaserDepth => &p.phaser_depth,
            Self::Time => &p.time,
            Self::Feedback => &p.feedback,
            Self::Mix => &p.mix,
            Self::Ratio => &p.ratio,
            Self::ChorusTime => &p.chorus_time,
            Self::PhaserFreq => &p.phaser_freq,
            Self::Spread => &p.spread,
            Self::Jitter => &p.jitter,
            Self::DriveOut => &p.drive_out,
            Self::Send => &p.send,
        }
    }
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Amount => "AMOUNT",
            Self::Makeup => "MAKEUP",
            Self::ChorusRate => "RATE",
            Self::ChorusDepth => "DEPTH",
            Self::PhaserRate => "RATE",
            Self::PhaserDepth => "DEPTH",
            Self::Time => "TIME",
            Self::Feedback => "FEEDBACK",
            Self::Mix => "MIX",
            Self::Ratio => "COMP RATIO",
            Self::ChorusTime => "CHORUS TIME",
            Self::PhaserFreq => "PHASER FREQ",
            Self::Spread => "DELAY SPREAD",
            Self::Jitter => "DELAY JITTER",
            Self::DriveOut => "DRIVE OUT",
            Self::Send => "FX SEND",
        }
    }
    pub(super) fn help(self) -> &'static str {
        match self{
            Self::Amount => "Adjust the threshold of the compressor detector.",
            Self::Makeup => "Raise the compressor output level feeding Drive.",
            Self::ChorusRate => "Adjust the clock modulation speed of the two chorus lines.",
            Self::ChorusDepth => "Adjust the excursion of the chorus delay clocks.",
            Self::PhaserRate => "Adjust the speed of the four-stage phaser sweep.",
            Self::PhaserDepth => "Adjust the excursion of the two swept phaser notches.",
            Self::Time => "Set the bucket-brigade delay from 60 to 800 ms. Turning this knob replaces the tapped time.",
            Self::Feedback => "Return part of each delayed signal to its input. High settings sustain the echoes.",
            Self::Mix => "Blend the direct and delayed stereo signals.",
            Self::Ratio => "Change the compressor gain reduction above the threshold.",
            Self::ChorusTime => "Shift the center delay of the chorus sweep.",
            Self::PhaserFreq => "Shift both phaser notches up or down.",
            Self::Spread => "Offset the two delay clocks for a wider stereo image.",
            Self::Jitter => "Randomly modulate the delay clocks for wobble and shimmer.",
            Self::DriveOut => "Adjust the level from the diode drive into the equalizer.",
            Self::Send => "Adjust the level from the equalizer into the onboard effects.",}
    }
    pub(super) fn rect(self) -> Rect {
        Part::Fx(self).rect()
    }
}

// The delay pot stops at 800 ms. Tap tempo shares its host parameter up to 2 s.
pub(super) const TIME_LIMIT: f32 = (800. - 60.) / (2000. - 60.);

use FxKnob::*;
const EFFECTS: [Part; 9] = [
    Part::Fx(Amount),
    Part::Fx(Makeup),
    Part::Fx(ChorusRate),
    Part::Fx(ChorusDepth),
    Part::Fx(PhaserRate),
    Part::Fx(PhaserDepth),
    Part::Fx(Time),
    Part::Fx(Feedback),
    Part::Fx(Mix),
];
const ALTERNATE: [Part; 7] = [
    Part::Fx(Ratio),
    Part::Fx(ChorusTime),
    Part::Fx(PhaserFreq),
    Part::Fx(Spread),
    Part::Fx(Jitter),
    Part::Fx(DriveOut),
    Part::Fx(Send),
];
const TABS: [Part; 3] = [Part::Preamp, Part::Effects, Part::Alternate];

const PREAMP: [Part; 6] = [
    Part::Volume,
    Part::Drive,
    Part::Envelope,
    Part::Resonance,
    Part::Rate,
    Part::Depth,
];
impl Part {
    pub(super) fn rect(self) -> Rect {
        match self {
            Self::Sustain => return (460., 199., 191., 30.),
            Self::Board => return (455., 110., 201., 29.),
            Self::Preamp => return (455., 152., 68., 27.),
            Self::Effects => return (526., 152., 65., 27.),
            Self::Alternate => return (594., 152., 67., 27.),
            Self::Enable => return (470., 271., 122., 28.),
            Self::Wave => return (602., 271., 94., 28.),
            Self::Comp => return (31., 271., 140., 28.),
            Self::Chorus => return (180., 271., 140., 28.),
            Self::Phaser => return (329., 271., 140., 28.),
            Self::Delay => return (478., 271., 110., 28.),
            Self::Tap => return (594., 271., 100., 28.),
            _ => {}
        }
        for row in [&PREAMP[..], &EFFECTS[..], &ALTERNATE[..]] {
            if let Some(i) = row.iter().position(|p| *p == self) {
                let (left, width) = if row.len() == PREAMP.len() {
                    (357., 342.)
                } else {
                    (29., 670.)
                };
                let w = width / row.len() as f32;
                return (left + i as f32 * w, 305., w, 84.);
            }
        }
        unreachable!("missing MK8 knob")
    }
    pub(super) fn level(self) -> Option<Knob> {
        Some(match self {
            Self::Fx(k) => Knob::Mk8Fx(k),
            Self::Volume => Knob::Mk8Volume,
            Self::Drive => Knob::Mk8Drive,
            Self::Envelope => Knob::Mk8Envelope,
            Self::Resonance => Knob::Mk8Resonance,
            Self::Rate => Knob::Mk8Rate,
            Self::Depth => Knob::Mk8Depth,
            _ => return None,
        })
    }
    pub(super) fn help(self) -> &'static str {
        match self {
            Self::Board => "Choose the standard MK8 S or the factory-fitted MK8 FX board.",
            Self::Preamp => "Show the MK8 preamp, equalizer and stereo Vari-Pan controls.",
            Self::Effects => "Show the factory FX board controls.",
            Self::Alternate => "Show the board's alternative-mode adjustments.",
            Self::Fx(k) => k.help(),
            Self::Comp => "Switch the VCA compressor before the diode drive.",
            Self::Chorus => "Switch the stereo bucket-brigade chorus.",
            Self::Phaser => "Switch the four-stage stereo phaser.",
            Self::Delay => {
                "Switch the stereo delay. Existing repeats continue after switching off."
            }
            Self::Tap => {
                "Tap three or more times to set the delay. Tap times can exceed the dial range."
            }
            Self::Volume => "Set the master volume at the end of the stereo signal path.",
            Self::Drive => "Increase the signal into the preamp's diode drive.",
            Self::Envelope => {
                "Sweep the resonant mid band with the level of the keys. Raise Mid for touch wah."
            }
            Self::Resonance => "Adjust the bandwidth of the swept midrange filter.",
            Self::Enable => "Switch the stereo Vari-Pan circuit on or off.",
            Self::Wave => {
                "Cycle the Vari-Pan waveform through square, rising ramp, triangle and sine."
            }
            Self::Rate => "Set the Vari-Pan oscillator between 0.1 Hz and 3 kHz.",
            Self::Depth => "Set how far the signal moves between the left and right outputs.",
            Self::Sustain => "Lift the wool dampers. MIDI CC64 operates the same pedal.",
        }
    }
}
fn panel_rows(page: u8) -> (&'static [Part], &'static [Part]) {
    match page {
        1 => (
            &[
                Part::Comp,
                Part::Chorus,
                Part::Phaser,
                Part::Delay,
                Part::Tap,
            ],
            &EFFECTS,
        ),
        2 => (&[], &ALTERNATE),
        _ => (&[Part::Enable, Part::Wave], &PREAMP),
    }
}

impl PianoView {
    pub(super) fn mk8_hit(&self, x: f32, y: f32) -> Option<Target> {
        if point_in_rect(x, y, (36., 101., 396., 134.)) {
            return Some(Target::HohnerKey);
        }
        let fx = &self.params.mk8.fx;
        let (buttons, controls) = panel_rows(fx.page());
        let tabs = if fx.fitted.value() { &TABS[..] } else { &[] };
        [Part::Board, Part::Sustain]
            .into_iter()
            .chain(tabs.iter().copied())
            .chain(buttons.iter().copied())
            .chain(controls.iter().copied())
            .find(|p| point_in_rect(x, y, p.rect()))
            .map(Target::Mk8)
    }
    pub(super) fn mk8_press(&mut self, cx: &mut EventContext, part: Part) {
        let p = &self.params.mk8;
        match part {
            Part::Board => {
                p.fx.set_page(if p.fx.fitted.value() { 0 } else { 1 });
                toggle(cx, &p.fx.fitted)
            }
            Part::Preamp => p.fx.set_page(0),
            Part::Effects => p.fx.set_page(1),
            Part::Alternate => p.fx.set_page(2),
            Part::Comp => toggle(cx, &p.fx.compressor),
            Part::Chorus => toggle(cx, &p.fx.chorus),
            Part::Phaser => toggle(cx, &p.fx.phaser),
            Part::Delay => toggle(cx, &p.fx.delay),
            Part::Tap => {
                if let Some(ms) = p.fx.tap() {
                    set(cx, &p.fx.time, ms)
                }
            }
            Part::Enable => toggle(cx, &p.pan_enabled),
            Part::Wave => set(cx, &p.wave, (p.wave.value() + 1) % 4),
            Part::Sustain => toggle(cx, &p.sustain_pedal),
            _ => {}
        }
    }
    pub(super) fn paint_mk8(&self, d: &mut Draw) {
        let p = &self.params.mk8;
        let (c, pedal, fx, page) = p.display_state();
        let strike = &self.strikes[Instrument::Mk8.index()];
        let n = strike.note();
        let t = strike.elapsed();
        let down = self.keyboard.is_down(n);
        let rise = action::hammer_lift(t);
        let ring = if down || pedal {
            action::vibration(t, 0.8) * 4.
        } else {
            0.
        };
        let gap = self.params.regulation.mk8.value();
        action::panel(
            d,
            WIDTH,
            if fx.fitted {
                "RHODES  ·  MK8 FX"
            } else {
                "RHODES  ·  MK8 S"
            },
            n,
        );
        action::hardware(d, |d| {
            let lift = if down || pedal { 11. } else { 0. };
            action::solid(
                d,
                [(80., 144.), (120., 144.), (120., 167.), (80., 167.)],
                (4., -2.),
                CASTING,
            );
            d.line(107., 143., 152., 122., STEEL, 5.);
            d.poly(
                &[(152., 122.), (227., 122.), (319., 132. + 0.5 * ring)],
                STEEL,
                6.,
            );
            action::screw(d, 100., 148., 4.);
            action::screw(d, 113., 148., 4.);
            d.poly(
                &[
                    (117., 157.),
                    (192., 157. + 0.15 * ring),
                    (255., 157. + 0.55 * ring),
                    (318., 157. + ring),
                ],
                STEEL,
                2.,
            );
            for i in 0..5 {
                let x = 292. + 1.8 * i as f32;
                d.line(
                    x,
                    154. + ring * 0.85,
                    x + 1.,
                    160. + ring * 0.85,
                    CASTING,
                    1.5,
                );
            }
            let px = 325. + gap * 6.;
            d.panel((px + 5., 147., 29., 18.), CASTING, LINE);
            for i in 0..8 {
                let x = px + 6. + i as f32 * 3.;
                d.line(x, 149., x + 1., 163., WOOD, 1.4);
            }
            d.square_rect(px, 152., 7., 8., STEEL);
            d.line(84., 209., 174., 193. - 28. * rise, CASTING, 5.);
            action::screw(d, 84., 209., 4.);
            let hy = 192. - 28. * rise;
            action::solid(
                d,
                [
                    (166., hy - 6.),
                    (177., hy - 8.),
                    (180., hy + 1.),
                    (166., hy + 1.),
                ],
                (2., -1.),
                RUBBER,
            );
            d.line(101., 201., 225., 166. + lift, STEEL, 2.);
            d.square_rect(216., 160. + lift, 19., 6., FELT);
        });
        d.text(60., 231., "ABS HAMMER", 10., MUTED);
        d.text(179., 231., "WOOL DAMPER", 10., MUTED);
        d.text(303., 231., "FLAT POLE", 10., MUTED);
        d.button(
            Part::Board.rect(),
            if fx.fitted {
                "Board · MK8 FX"
            } else {
                "Board · MK8 S"
            },
            fx.fitted,
            TEAL,
        );
        if fx.fitted {
            for ((part, label), i) in TABS.into_iter().zip(["Preamp", "Effects", "Alt"]).zip(0..) {
                d.tab_button(part.rect(), label, i == page, TEAL);
            }
        } else {
            d.text(460., 166., &format!("SETBACK   {gap:+0.2} mm"), 11., TEXT);
        }
        d.button(Part::Sustain.rect(), "Damper pedal", pedal, GOLD);
        d.panel((18., 264., 692., 134.), PANEL, LINE);
        let (buttons, controls) = panel_rows(page);
        if page != 1 {
            d.text(
                if page == 2 { 32. } else { 363. },
                290.,
                if page == 2 { "FX ALTERNATE" } else { "PREAMP" },
                12.,
                TEXT,
            );
        }
        for &part in buttons {
            let (label, on) = match part {
                Part::Comp => ("Compressor", fx.compressor),
                Part::Chorus => ("Chorus", fx.chorus),
                Part::Phaser => ("Phaser", fx.phaser),
                Part::Delay => ("Delay", fx.delay),
                Part::Tap => ("Tap tempo", p.fx.tap_active()),
                Part::Enable => {
                    d.toggle_switch(part.rect(), "VARI-PAN", c.pan_enabled, TEAL);
                    continue;
                }
                Part::Wave => (
                    ["Square", "Ramp", "Triangle", "Sine"][p.wave.value() as usize],
                    false,
                ),
                _ => unreachable!(),
            };
            d.button(part.rect(), label, on, GOLD);
        }
        for part in controls {
            self.draw_dial(d, part.level().unwrap());
        }
    }
}
