#[path = "instruments/baldwin/panel.rs"]
mod baldwin;
#[path = "instruments/claviset/panel.rs"]
mod claviset;
mod controls;
#[path = "instruments/duo/panel.rs"]
mod duo;
#[path = "instruments/elepian/panel.rs"]
mod elepian;
mod eq;
mod hohner;
#[path = "instruments/mk8/panel.rs"]
mod mk8;
mod piano_menu;
#[path = "instruments/road/panel.rs"]
mod road;
#[path = "instruments/stereovibe/panel.rs"]
mod stereovibe;
#[path = "instruments/storytone/panel.rs"]
mod storytone;
#[path = "instruments/valente/panel.rs"]
mod valente;
#[path = "instruments/vibanet/panel.rs"]
mod vibanet;
#[path = "instruments/vivi/panel.rs"]
mod vivi;
#[path = "instruments/vv64/panel.rs"]
mod vv64;
use crate::models::{ClavinetModel, Instrument, Pickup};
#[path = "instruments/neo/panel.rs"]
mod neo;
#[path = "instruments/wurli/panel.rs"]
mod reed_action;
mod regulation;
mod slide;
mod studio;

use crate::params::{GrandModel, OpenWurliUiParams, PianoType, Touch};
use crate::studio::Rig;
use controls::{visible, Knob};
use cp80::{
    plugin::Brilliance,
    ui::string_action::{Part as StringPart, StringAction},
};
use nih_plug::prelude::*;
use nih_plug_vizia::{create_vizia_editor, vizia::prelude::*, ViziaTheming};
use pleasant_ui::{
    draw::{Draw, EditorViewport, TOOLTIP_HEIGHT},
    instrument_action::StrikePreview,
    param,
    piano::Piano,
    playable_keyboard::PlayableKeyboard,
    point_in_rect,
    preferences::Appearance,
    start_frame_timer,
    theme::{BG, GOLD, LINE, MUTED, PANEL, TEAL, TEXT},
};
use slide::Slide;
use stage73::{
    era::Era,
    ui::voicing::{Part as TinePart, Voicing},
};
use std::{cell::Cell, rc::Rc, sync::Arc, time::Instant};

pleasant_ui::appearance_store!("Electric Pianos");
type Rect = (f32, f32, f32, f32);
// The action diagrams share a fixed coordinate system with Stage 73 and CP-80.
const WIDTH: f32 = 728.;
pub(crate) const EDITOR_WIDTH: f32 = 984.;
pub(crate) const HEIGHT: f32 = 620.;
const SIZE: (f32, f32) = (EDITOR_WIDTH, HEIGHT);
const KEYS: Rect = (30., 506., EDITOR_WIDTH - 60., 62.);
const REPLAY: Rect = (642., 68., 59., 23.);
const EXTENDED: Rect = (407., 452., 158., 30.);
const EQ_OVERRIDE: Rect = (603., 452., 120., 30.);
const WINDOW_BUTTONS: (Rect, Rect) =
    pleasant_ui::layout::window_buttons(EDITOR_WIDTH - 18., 10., 96., 32.);
const THEME: Rect = WINDOW_BUTTONS.0;
const FULLSCREEN: Rect = WINDOW_BUTTONS.1;
const SAG: Rect = (540., 274., 146., 26.);
const MODEL_SWITCH: Rect = (512., 273., 184., 28.);
const TREMOLO: Rect = (528., 273., 164., 28.);
const ERA: Rect = (362., 273., 139., 28.);
const BRILLIANCE: [Brilliance; 3] = [Brilliance::Low, Brilliance::Medium, Brilliance::High];

fn slider_position(x: f32, (left, _, width, _): Rect, inset: f32) -> f32 {
    ((x - left - inset) / (width - 2. * inset)).clamp(0., 1.)
}

const ERA_MENU_HEIGHT: f32 = 8. + Era::ALL.len() as f32 * 26.;
const ERA_MENU: Rect = (ERA.0, ERA.1 - ERA_MENU_HEIGHT - 4., ERA.2, ERA_MENU_HEIGHT);

fn grand_model_button(model: GrandModel) -> Rect {
    (362. + 72. * model.to_index() as f32, 273., 68., 28.)
}
fn brilliance(i: usize) -> Rect {
    (362. + i as f32 * 47., 343., 45., 28.)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Eq(eq::Band),
    Dial(Knob),
    Reed(Knob),
    Tine(TinePart),
    String(StringPart),
    PianoMenu,
    PianoChoice(Instrument),
    HohnerKey,
    Pickup(Pickup),
    ToneTab(usize),
    D6Mute,
    E7Power,
    CembaletDamper,
    CembaletPlectrum,
    CembaletElectrode,
    ElectraFork,
    ElectraPickup,
    ElectraSoft,
    ElectraSustain,
    D6Phase,
    PianetVibrato,
    SustainMod,
    ModPedal,
    EarlyLocalOut,
    Duo(duo::Part),
    Storytone(storytone::Part),
    Neo(neo::Part),
    Elepian(elepian::Part),
    Vv64(vv64::Part),
    StereoVibe(stereovibe::Part),
    Road(road::Part),
    Baldwin(baldwin::Part),
    Mk8(mk8::Part),
    Vibanet(vibanet::Part),
    Valente(valente::Part),
    Vivi(vivi::Part),
    Claviset(claviset::Part),
    Era,
    EraChoice(usize),
    GrandModel(GrandModel),
    Brilliance(usize),
    PickupMenu,
    StudioMenu,
    StudioPower,
    StudioLock,
    StudioRig(Rig),
    Touch(Touch),
    PickupSetting(Instrument, crate::regulation::Adjustment),
    Extended,
    EqOverride,
    Sag,
    Tremolo,
    Peterson,
    Theme,
    Fullscreen,
    Replay,
    Keyboard,
}
impl Target {
    fn horizontal_slider_value(self, x: f32) -> Option<f32> {
        Some(match self {
            Self::PickupSetting(m, kind) => regulation::slider_value(m, kind, x),
            Self::Duo(part) => part.slider_value(x),
            Self::Storytone(part) => part.slider_value(x),
            Self::Neo(part) => part.slider_value(x),
            Self::Elepian(part) => part.slider_value(x),
            Self::Vv64(part) => part.slider_value(x),
            Self::StereoVibe(part) => part.slider_value(x),
            Self::Baldwin(part) => part.slider_value(x),
            Self::Vibanet(part) => part.slider_value(x),
            Self::Valente(part) => part.slider_value(x),
            Self::Vivi(part) => part.slider_value(x),
            Self::Claviset(part) => part.slider_value(x),
            _ => return None,
        })
    }

    fn knob(self) -> Option<Knob> {
        match self {
            Self::Dial(k) | Self::Reed(k) => Some(k),
            Self::PickupSetting(m, k) => Some(Knob::PickupSetting(m, k)),
            Self::Duo(part) => part.level(),
            Self::Storytone(part) => part.level(),
            Self::Neo(part) => part.level(),
            Self::Elepian(part) => part.level(),
            Self::Vv64(part) => part.level(),
            Self::StereoVibe(part) => part.level(),
            Self::Baldwin(part) => part.level(),
            Self::Mk8(part) => part.level(),
            Self::Vibanet(part) => part.level(),
            Self::Valente(part) => part.level(),
            Self::Vivi(part) => part.level(),
            Self::Claviset(part) => part.level(),
            Self::Tine(TinePart::Tine) => Some(Knob::TineHeight),
            Self::Tine(TinePart::Pickup) => Some(Knob::PickupGap),
            _ => None,
        }
    }
}

struct Drag {
    model: Instrument,
    target: Target,
    knob: Knob,
    start: (f32, f32),
    initial: f32,
}

struct Frame;

struct PianoView {
    slide: Slide,
    params: Arc<OpenWurliUiParams>,
    keyboard: Rc<PlayableKeyboard>,
    strikes: Rc<[StrikePreview; Instrument::VIEW_COUNT]>,
    fonts: pleasant_ui::UiFonts,
    hover: Option<(f32, f32)>,
    drag: Option<Drag>,
    eq_drag: Option<eq::Gesture>,
    eq_cache: std::cell::RefCell<eq::Cache>,
    era_open: bool,
    piano_menu_open: bool,
    regulation_open: bool,
    rig_open: bool,
}

impl PianoView {
    fn strike(&self, model: PianoType) -> &StrikePreview {
        &self.strikes[model.to_index()]
    }

    fn piano(&self) -> Piano {
        let r = self.params.key_range();
        Piano::new(KEYS, *r.start(), *r.end())
    }
    fn reed(&self) -> reed_action::Motion {
        reed_action::Motion::new(
            self.strike(PianoType::Wurli).elapsed(),
            self.strike(PianoType::Wurli).note(),
            self.params.reed_decay.value(),
            self.params.pickup_height.value(),
            self.params.pickup_drive.value(),
        )
    }
    fn tine(&self) -> Voicing {
        let p = &self.params.stage;
        Voicing::for_key(
            p.era.value(),
            self.strike(PianoType::Stage).note(),
            p.height.value(),
            p.gap.value(),
            Some(self.strike(PianoType::Stage).elapsed()),
        )
    }
    fn string_action(&self) -> StringAction {
        let strike = self.strike(PianoType::Grand);
        match self.params.grand_model.value() {
            GrandModel::Cp80 => StringAction::new(strike),
            GrandModel::Cp70B => StringAction::cp70b(strike),
        }
    }
    fn hit(&self, x: f32, y: f32) -> Option<Target> {
        let on = |r| point_in_rect(x, y, r);
        let p = &self.params;
        let model = p.piano.value();
        let selected = p.instrument();
        if on(piano_menu::SELECTOR) {
            return Some(Target::PianoMenu);
        }
        if self.piano_menu_open {
            return piano_menu::hit(x, y);
        }
        if self.regulation_open && on(regulation::panel(selected)) {
            return self.regulation_hit(selected, x, y);
        }
        if on(regulation::BUTTON) {
            return Some(Target::PickupMenu);
        }
        if selected == Instrument::Piano(PianoType::Stage)
            && self.era_open
            && !self.slide.moving()
            && on(ERA_MENU)
        {
            return pleasant_ui::draw::dropdown_menu_hit(ERA_MENU, Era::ALL.len(), x, y)
                .map(Target::EraChoice);
        }
        if on(studio::CARD) {
            return self.studio_hit(x, y);
        }
        for touch in Touch::ALL {
            if on(touch_rect(touch)) {
                return Some(Target::Touch(touch));
            }
        }
        for (r, t) in [
            (KEYS, Target::Keyboard),
            (Knob::Volume.rect(), Target::Dial(Knob::Volume)),
            (Knob::Age.rect(), Target::Dial(Knob::Age)),
            (EQ_OVERRIDE, Target::EqOverride),
            (EXTENDED, Target::Extended),
            (THEME, Target::Theme),
            (FULLSCREEN, Target::Fullscreen),
        ] {
            if on(r) {
                return Some(t);
            }
        }
        if self.slide.moving() {
            return None;
        }
        if let Some(t) = self.eq_hit(x, y) {
            return Some(t);
        }
        if on(REPLAY) {
            return Some(Target::Replay);
        }
        if let Some((enabled, _)) = self.params.sustain_mod.display(selected) {
            let (switch, pedal) = sustain_rects(selected);
            if on(switch) {
                return Some(Target::SustainMod);
            }
            if enabled && on(pedal) {
                return Some(Target::ModPedal);
            }
        }
        if !matches!(selected, Instrument::Piano(_)) {
            return match selected {
                Instrument::Storytone => self.storytone_hit(x, y),
                Instrument::Neo => self.neo_hit(x, y),
                Instrument::Elepian => self.elepian_hit(x, y),
                Instrument::Vv64 => self.vv64_hit(x, y),
                Instrument::StereoVibe => self.stereovibe_hit(x, y),
                Instrument::Road => self.road_hit(x, y),
                Instrument::Baldwin => self.baldwin_hit(x, y),
                Instrument::Mk8 => self.mk8_hit(x, y),
                Instrument::Vibanet => self.vibanet_hit(x, y),
                Instrument::Valente => self.valente_hit(x, y),
                Instrument::Vivi => self.vivi_hit(x, y),
                Instrument::Claviset(_) => self.claviset_hit(x, y),
                _ => self.hohner_hit(selected, x, y),
            };
        }
        if let Some(&k) = visible(model, p.stage.era.value(), p.stage.peterson.value())
            .iter()
            .find(|k| on(k.rect()))
        {
            return Some(Target::Dial(k));
        }
        if model == PianoType::Grand {
            for grand in [GrandModel::Cp80, GrandModel::Cp70B] {
                if on(grand_model_button(grand)) {
                    return Some(Target::GrandModel(grand));
                }
            }
        }
        match model {
            PianoType::Wurli if on(SAG) => Some(Target::Sag),
            PianoType::Stage if p.stage.era.value() != Era::Sparkletop && on(MODEL_SWITCH) => {
                Some(Target::Peterson)
            }
            PianoType::Stage if on(ERA) => Some(Target::Era),
            PianoType::Grand if on(TREMOLO) => Some(Target::Tremolo),
            PianoType::Stage if p.stage.era.value() == Era::Sparkletop && on(TREMOLO) => {
                Some(Target::Tremolo)
            }
            PianoType::Wurli => {
                reed_action::hit(x, y, self.reed()).map(|part| Target::Reed(part.knob))
            }
            PianoType::Stage => self.tine().hit(x, y).map(Target::Tine),
            PianoType::Grand => (0..3)
                .find(|&i| p.grand_model.value() == GrandModel::Cp80 && on(brilliance(i)))
                .map(Target::Brilliance)
                .or_else(|| self.string_action().hit(x, y).map(Target::String)),
        }
    }
    fn help(&self, target: Option<Target>) -> &'static str {
        match target {
            Some(Target::Eq(band)) => band.help(self.params.eq.enabled.value()),
            Some(Target::StudioMenu) => "Choose the recording chain for this piano. Drive sets the level into the amp or console.",
            Some(Target::StudioPower) if self.params.studio.setup(self.studio_index()).enabled.value() =>
                "Bypass Studio. The piano’s own electronics stay in circuit.",
            Some(Target::StudioPower) => "Enable Studio to hear the selected recording chain.",
            Some(Target::StudioLock) if self.params.studio.locked.value() => "Unlock and keep the current setup on this piano only.",
            Some(Target::StudioLock) => "Keep the current Studio setup while switching pianos. Unlock to save it on the selected piano.",
            Some(Target::StudioRig(Rig::Clean)) => "A clean amplifier with a midrange dip and a bright miked cabinet.",
            Some(Target::StudioRig(Rig::Driven)) => "A driven amplifier with more midrange and a darker miked cabinet.",
            Some(Target::StudioRig(Rig::Console)) => "A line input with gentle saturation and no speaker cabinet.",
            Some(Target::Touch(_)) => "Set the strike strength for the keyboard and action diagrams. Incoming MIDI keeps its own velocity.",
            Some(Target::Replay) if !self.params.key_range().contains(&self.strikes[self.params.instrument().index()].note()) =>
                "That pitch is outside this keyboard. Play another note or turn on Extended Notes.",
            Some(Target::Replay) => "Hold to replay the displayed note at the selected touch. Play another key to change the pitch.",
            Some(Target::Dial(Knob::Volume)) => match self.params.instrument() {
                Instrument::Piano(PianoType::Grand) => "Set output level. The jack pots also change the output response and tremolo depth.",
                Instrument::Clavinet(_) => "Set output level. The jack pot also changes the load on the Clavinet preamp.",
                _ => Knob::Volume.help(),
            },
            Some(Target::Dial(Knob::PianetSwell)) if self.params.instrument() == Instrument::Reed(pianet_n::Model::Cembalet) =>
                "Move the early Cembalet knee lever to change the output level.",

            Some(Target::EarlyLocalOut) if self.params.instrument() == Instrument::Reed(pianet_n::Model::C) =>
                "Switch between the external amplifier DIN and the headphone output after the AC125/AC126 driver.",
            Some(Target::EarlyLocalOut) => "Switch between the external amplifier DIN and the voltage across the pair of 5 Ω speakers.",
            Some(Target::Dial(Knob::PianetSwell)) if self.params.instrument() == Instrument::Reed(pianet_n::Model::C) =>
                "Move the 250 kΩ knee control to set Pianet C swell.",
            Some(Target::Dial(Knob::PianetSwell)) if self.params.instrument() == Instrument::Reed(pianet_n::Model::L) =>
                "Move the 1 MΩ knee control to set Pianet L swell. At zero it opens the power switch.",
            None if self.params.sustain_mod.display(self.params.instrument()).is_some_and(|(enabled,_)| enabled) =>
                "With Sustain Mod on, the pedal holds released Pianet pads above the reeds until pedal-up.",
            None if matches!(self.params.instrument(), Instrument::Reed(pianet_n::Model::C | pianet_n::Model::L)) =>
                "Click the adhesive pad to pluck the reed. Its motion changes capacitance at the stationary electrode.",
            Some(Target::Reed(k) | Target::Dial(k)) => k.help(),
            Some(Target::PickupSetting(m, kind)) => kind.help(m),
            Some(Target::PickupMenu) if self.params.instrument() == Instrument::Piano(PianoType::Grand) =>
                "The piezo pickups are bonded to the string bearings. Their fixed contact senses string force.",
            Some(Target::PickupMenu) => "Adjust the pickup distance and, where fitted, the pad return sound. Double-click a slider for stock regulation.",
            Some(Target::Vv64(part)) => part.help(),
            Some(Target::StereoVibe(part)) => part.help(),
            None if self.params.instrument() == Instrument::StereoVibe => "Strike the tine and adjust the active StereoVibe preamp and optical stereo tremolo.",
            Some(Target::Road(part)) => part.help(),
            None if self.params.instrument() == Instrument::Road => "Strike the upright action. The soundboard loads each string and the three magnetic strips feed the mono jack.",
            Some(Target::Baldwin(part)) => part.help(),
            None if self.params.instrument() == Instrument::Baldwin => "Strike the upright hammer to drive the two sections of the piezo pickup rail.",
            Some(Target::Mk8(part)) => part.help(),
            None if self.params.instrument() == Instrument::Mk8 => "Strike a tine and adjust the active preamp or the stereo Vari-Pan.",
            Some(Target::Vibanet(part)) => part.help(),
            None if self.params.instrument() == Instrument::Vibanet => "Strike a string or adjust its pickups, stepped equalizer and envelope-controlled wah.",
            Some(Target::Valente(part)) => part.help(),
            Some(Target::Vivi(part)) => part.help(),
            None if self.params.instrument() == Instrument::Vivi => "Strike a tone bar or move a pedal to change its electrical level or lift the dampers.",
            None if self.params.instrument() == Instrument::Valente => "Strike a steel reed to hear its magnetic pickup through the passive volume and brilliance controls.",
            None if self.params.instrument() == Instrument::Vv64 => "Strike the tine to hear the pickup through the passive volume, bass and treble controls.",
            Some(Target::Elepian(part)) => part.help(),
            None if self.params.instrument() == Instrument::Elepian => "Click the action to strike a reed. The pickup feeds the passive tone and volume circuit.",
            Some(Target::Neo(part)) => part.help(),
            None if self.params.instrument() == Instrument::Neo => "Click the microhammer action to play the string. The pickup heads feed the valve amplifier.",
            Some(Target::Storytone(part)) => part.help(),
            Some(Target::Claviset(part)) => part.help(),
            None if matches!(self.params.instrument(), Instrument::Claviset(_)) => "Click a key to turn the cam and pluck the reed. Release it to apply the felt damper.",
            None if self.params.instrument() == Instrument::Storytone => "Strike a key to see the hammer, strings and bridge plate move. The three pedals control soft, swell and sustain.",
            Some(Target::Duo(duo::Part::Foot)) if self.params.sustain_mod.duo.enabled.value() =>
                "Select pedal A or B here. With Sustain Mod on, MIDI CC64 holds the Pianet pads up.",
            Some(Target::Duo(part)) => part.help(),
            None if self.params.instrument() == Instrument::Duo => "Play either action from the keyboard. The selector and footswitch route the two instruments.",
            Some(Target::E7Power) => "Switch the E7 electronics off or on. Strings continue vibrating while power is off.",
            Some(Target::ElectraFork) => "The unequal steel arms exchange vibration after the hammer strikes the lighter arm.",
            Some(Target::ElectraPickup) => "The inductive coil senses the lighter arm. The coils feed a seven-group balancing network and an output transformer.",
            Some(Target::ElectraSoft) => "Insert the left-pedal resistance. MIDI CC67 controls the same circuit.",
            Some(Target::ElectraSustain) => "Raise the dampers so released forks keep ringing. MIDI CC64 controls the same mechanism.",
            None if self.params.instrument() == Instrument::Electra => "Click the hammer or keyboard to play. The right pedal raises the dampers and the left pedal reduces the output.",
            Some(Target::CembaletDamper) => "Press to lift the separate damper. Releasing the key seats it on the reed.",
            Some(Target::CembaletPlectrum) => "Press to raise the plectrum under the reed until it slips past the tip.",
            Some(Target::CembaletElectrode) if self.params.instrument() == Instrument::Reed(pianet_n::Model::Cembalet) =>
                "Reed motion changes the RF tank capacitance. The tube detector recovers the audio.",
            Some(Target::CembaletElectrode) => "Reed motion changes capacitance to the DC-biased electrode and drives the transformer.",
            Some(Target::Tine(TinePart::Pickup)) => Knob::PickupGap.help(),
            Some(Target::Tine(TinePart::Tine)) => Knob::TineHeight.help(),
            Some(Target::GrandModel(_)) => "Choose the grand piano scale and matching pickup circuit.",
            Some(Target::String(StringPart::Strings)) if self.params.grand_model.value() == GrandModel::Cp70B =>
                "CP-70B uses one wound string through F♯2, two wound strings through E4, then pairs of plain wires.",
            Some(Target::String(part)) => part.help(),
            Some(Target::PianoMenu | Target::PianoChoice(_)) => "Choose a piano. Each instrument retains its own voicing and tone settings.",
            Some(Target::HohnerKey) => "Click and hold to play the displayed key. Release it to hear its mechanical damping.",
            Some(Target::Pickup(_)) => "Select the centre or bridge pickup, or combine them in phase or in opposition.",
            Some(Target::ToneTab(_)) if self.params.instrument() == Instrument::Clavinet(ClavinetModel::E7) =>
                "Engage this E7 filter branch. With all four tabs off, the jack has faint residual feedthrough.",
            Some(Target::ToneTab(_)) => "Engage this D6 tone circuit. With all four tabs off the output jack is silent.",
            Some(Target::D6Mute) => "Bring the felt mute against the strings to shorten their vibration.",
            Some(Target::SustainMod) if self.params.instrument()==Instrument::Duo => "Enable the Pianet pad latch. CC64 then holds the Pianet reeds and the registration pedal stays under panel control.",
            Some(Target::SustainMod) => "Enable a pedal-operated latch that keeps released pads clear of their reeds. Switch off to restore the original action.",
            Some(Target::ModPedal) => "Latch released Pianet pads above their reeds. Click again or release MIDI CC64 to return the pads.",
            Some(Target::PianetVibrato) => "Switch the selected instrument’s modulation on or off.",
            Some(Target::D6Phase) => "Exchange the two paired pickup positions to follow the alternate pickup wiring.",
            None if matches!(self.params.instrument(),Instrument::Clavinet(_)) => "Click the tangent to play. Click either pickup to hear it on its own.",
            None if matches!(self.params.instrument(), Instrument::Reed(m) if m.is_cembalet()) => "Click the plectrum or damper to play. The key releases the reed and returns its separate damper.",
            None if self.params.instrument()==Instrument::Reed(pianet_n::Model::N) => "The adhesive pad lifts the reed until it detaches. Key release brings the pad back onto the reed.",
            None if self.params.instrument()==Instrument::Reed(pianet_n::Model::T) => "The silicone pad pulls the reed by suction. A passive magnetic pickup senses each reed.",
            Some(Target::EraChoice(i)) => Era::ALL[i].help(),
            Some(Target::Peterson) => "Route the harp through the Peterson 80-watt Suitcase preamp. Switch off for the passive Stage panel.",
            Some(Target::Era) => self.params.stage.era.value().help(),
            Some(Target::Brilliance(_)) => "Switch the electric grand’s high-frequency circuit.",
            Some(Target::EqOverride) => "Unlock fixed EQ frequencies. Drag gold points sideways to tune them. Turn off to hear the factory frequencies without losing edits.",
            Some(Target::Extended) => "Extend the selected piano from its original keyboard to all 128 MIDI pitches.",
            Some(Target::Sag) => "Add power-supply sag to soften strong Wurli attacks.",
            Some(Target::Fullscreen) => pleasant_ui::editor::FULLSCREEN_HELP,
            Some(Target::Theme) => "Cycle Dark, Light and Auto appearance.",
            Some(Target::Tremolo) => "Switch tremolo on or off. Rate and depth retain their settings.",
            Some(Target::Keyboard) => "Click or drag to play. Gold keys are pressed. Teal marks show notes held by a pedal.",
            None => match self.params.piano.value() {
                PianoType::Wurli => "OpenWurli DSP by HAL0ZER0 · Drag the hammer, reed or pickup to adjust its voicing.",
                PianoType::Stage if self.params.stage.peterson.value() && self.params.stage.era.value() != Era::Sparkletop =>
                    "Peterson 80-watt Suitcase · The two lamps move the harp signal between the stereo outputs.",
                PianoType::Stage => self.params.stage.era.value().help(),
                PianoType::Grand => "Click the hammer or the keyboard to hear the displayed string action.",
            }
        }
    }
    fn draw_dial(&self, d: &mut Draw, k: Knob) {
        let p = k.param(&self.params);
        let n = p.unmodulated_normalized_value();
        use mk8::FxKnob;
        let value = match k {
            Knob::Speed => format!("{:.2} Hz", cp80::engine::tremolo_hz(p.value().into())),
            Knob::TremoloResponse => format!(
                "{:.1} ms",
                openwurli_dsp::tremolo::release_ms(p.value().into())
            ),
            Knob::Mk8Volume
            | Knob::Mk8Drive
            | Knob::Mk8Envelope
            | Knob::Mk8Resonance
            | Knob::Mk8Depth
            | Knob::Mk8Fx(
                FxKnob::Amount
                | FxKnob::ChorusDepth
                | FxKnob::PhaserDepth
                | FxKnob::Feedback
                | FxKnob::Mix
                | FxKnob::Spread
                | FxKnob::Jitter,
            ) => format!("{:.0} %", p.value() * 100.),
            Knob::Mk8Rate if p.value() >= 1000. => {
                format!("{:.2} kHz", p.value() / 1000.)
            }
            _ => p.normalized_value_to_string(n, true),
        };
        let label = k.label();
        let n = if k == Knob::Mk8Fx(mk8::FxKnob::Time) {
            (n / mk8::TIME_LIMIT).min(1.)
        } else {
            n
        };
        if let Some((x, y, w)) = k.inline() {
            let (cx, cy) = (x - 19., y - 4.);
            let angle = (135. + 270. * n).to_radians();
            d.circle(cx, cy, 10., LINE, true);
            d.circle(cx, cy, 8., PANEL, true);
            d.line(
                cx,
                cy,
                cx + 8. * angle.cos(),
                cy + 8. * angle.sin(),
                TEAL,
                2.2,
            );
            // Action captions and their leaders are painted by the physical diagrams.
            d.text(x + w, y, &value, 11., TEAL);
        } else if matches!(
            k,
            Knob::StudioTrim(..) | Knob::Mk8Fx(mk8::FxKnob::DriveOut | mk8::FxKnob::Send)
        ) {
            let bypassed = matches!(k, Knob::StudioTrim(slot, _) if !self.params.studio.setup(slot).enabled.value());
            d.knob_bipolar(k.rect(), label, &value, n, GOLD, bypassed);
        } else {
            let inactive = match k {
                Knob::Mk8Rate | Knob::Mk8Depth => !self.params.mk8.pan_enabled.value(),
                Knob::TremoloResponse => self.params.tremolo_depth.value() == 0.,
                Knob::Rate | Knob::Depth => !self.params.stage.tremolo.value(),
                Knob::Speed | Knob::GrandDepth => !self.params.grand.tremolo.value(),
                _ => false,
            };
            let trem = matches!(
                k,
                Knob::Mk8Rate
                    | Knob::Mk8Depth
                    | Knob::Tremolo
                    | Knob::TremoloResponse
                    | Knob::Rate
                    | Knob::Speed
                    | Knob::GrandDepth
                    | Knob::Depth
            );
            d.knob(
                k.rect(),
                label,
                &value,
                n,
                if trem { TEAL } else { GOLD },
                inactive,
            );
        }
    }
    fn tremolo(&self) -> &BoolParam {
        if self.params.piano.value() == PianoType::Stage {
            &self.params.stage.tremolo
        } else {
            &self.params.grand.tremolo
        }
    }
    fn paint(&self, d: &mut Draw, appearance: Appearance) {
        let p = &self.params;
        let target = self
            .drag
            .as_ref()
            .filter(|drag| drag.model == p.instrument())
            .map(|drag| drag.target)
            .or_else(|| self.eq_drag.as_ref().map(|drag| Target::Eq(drag.band)))
            .or_else(|| self.hover.and_then(|(x, y)| self.hit(x, y)));
        d.hover = self.hover;
        d.editor_header(EDITOR_WIDTH, 52., "ELECTRIC PIANOS", 18., true);
        piano_menu::selector(d, p.instrument(), self.piano_menu_open);
        d.appearance_button(THEME, appearance.label());
        d.fullscreen_button(FULLSCREEN, &self.params.editor_state);
        self.paint_instrument(d, target);
        self.paint_studio(d);
        self.paint_globals(d);
        self.paint_overlays(d, target);
    }

    fn paint_globals(&self, d: &mut Draw) {
        let p = &self.params;
        d.panel((18., 409., EDITOR_WIDTH - 36., 171.), PANEL, LINE);
        for x in [178., 387., 585., 739.] {
            d.line(x, 425., x, 486., LINE, 1.);
        }
        self.draw_dial(d, Knob::Volume);
        self.draw_dial(d, Knob::Age);
        d.text_centered(282., 438., "TOUCH", 12., TEXT);
        for t in Touch::ALL {
            d.tab_button(
                touch_rect(t),
                Touch::variants()[t.to_index()],
                t == p.touch.value(),
                TEAL,
            );
        }
        let range = p.key_range();
        let compass = format!(
            "{} – {}  ·  {} KEYS",
            pleasant_ui::instrument_action::note_name(*range.start()),
            pleasant_ui::instrument_action::note_name(*range.end()),
            range.count()
        );
        d.text_centered(486., 438., &compass, 12., TEXT);
        d.toggle_switch(EXTENDED, "EXTENDED NOTES", p.extended_notes.value(), TEAL);
        d.text_centered(663., 438., "EQ FREQUENCY", 12., TEXT);
        d.toggle_switch(EQ_OVERRIDE, "OVERRIDE", p.eq.enabled.value(), GOLD);
        d.text_centered(843., 438., self.source_label(), 12., TEXT);
        self.paint_pickup_button(d, p.instrument());
        self.keyboard.draw(d, self.piano());
    }

    fn paint_instrument(&self, d: &mut Draw, target: Option<Target>) {
        let p = &self.params;
        d.c.save();
        d.scissor(0., 53., WIDTH, 351.);
        let offset = d.offset_x;
        for (page, x) in self.slide.panels() {
            if x.abs() >= 1. {
                continue;
            }
            d.offset_x = offset + x * WIDTH;
            d.square_rect(0., 53., WIDTH, 351., BG);
            d.hover = if self.slide.moving() {
                None
            } else {
                self.hover
            };
            match page {
                Instrument::Piano(piano) => {
                    self.paint_model(d, piano, if self.slide.moving() { None } else { target })
                }
                Instrument::Storytone => self.paint_storytone(d),
                Instrument::Neo => self.paint_neo(d),
                Instrument::Elepian => self.paint_elepian(d),
                Instrument::Vv64 => self.paint_vv64(d),
                Instrument::StereoVibe => self.paint_stereovibe(d),
                Instrument::Road => self.paint_road(d),
                Instrument::Baldwin => self.paint_baldwin(d),
                Instrument::Mk8 => self.paint_mk8(d),
                Instrument::Vibanet => self.paint_vibanet(d),
                Instrument::Valente => self.paint_valente(d),
                Instrument::Vivi => self.paint_vivi(d),
                Instrument::Claviset(_) => self.paint_claviset(d),
                other => self.paint_hohner(d, other),
            }
            self.paint_eq(d, page, if self.slide.moving() { None } else { target });
            let note = self.strikes[page.index()].note();
            let active = self.keyboard.is_down(note) && page == p.instrument();
            let replay_color = if active {
                GOLD
            } else if target == Some(Target::Replay) {
                TEAL
            } else {
                LINE
            };
            d.outline(REPLAY, replay_color);
            d.fill_poly(
                &[(651., 75.), (658., 79.5), (651., 84.)],
                if active { GOLD } else { MUTED },
            );
            if let Some((enabled, held)) = p.sustain_mod.display(page) {
                let (switch, pedal) = sustain_rects(page);
                d.toggle_switch(switch, "SUSTAIN MOD", enabled, TEAL);
                if enabled {
                    d.button(pedal, "Sustain pedal", held, GOLD);
                }
            }
        }
        d.offset_x = offset;
        d.hover = self.hover;
        d.c.restore();
    }

    fn paint_overlays(&self, d: &mut Draw, target: Option<Target>) {
        let p = &self.params;
        if p.instrument() == Instrument::Piano(PianoType::Stage)
            && self.era_open
            && !self.slide.moving()
        {
            d.dropdown_menu(
                ERA_MENU,
                Era::variants(),
                Some(p.stage.era.value().to_index()),
                GOLD,
            );
        }
        if self.regulation_open && !crate::regulation::adjustments(p.instrument()).is_empty() {
            self.paint_regulation(d, p.instrument());
        }
        if self.piano_menu_open {
            piano_menu::paint(d, p.instrument());
        }
        let unlock;
        let help = if target == Some(Target::StudioLock) && p.studio.locked.value() {
            unlock = format!(
                "Unlock and replace the saved setup for {} only. All other setups stay unchanged.",
                self.studio_name()
            );
            &unlock
        } else {
            self.help(target)
        };
        d.bottom_tooltip(
            (
                26.,
                HEIGHT - TOOLTIP_HEIGHT,
                EDITOR_WIDTH - 52.,
                TOOLTIP_HEIGHT,
            ),
            help,
            MUTED,
        );
    }
    fn paint_model(&self, d: &mut Draw, model: PianoType, target: Option<Target>) {
        let p = &self.params;
        match model {
            PianoType::Wurli => reed_action::draw(d, self.reed(), target.and_then(Target::knob)),
            PianoType::Stage => self.tine().draw(
                d,
                match target.and_then(Target::knob) {
                    Some(Knob::TineHeight) => Some(TinePart::Tine),
                    Some(Knob::PickupGap) => Some(TinePart::Pickup),
                    _ => None,
                },
            ),
            PianoType::Grand => self.string_action().draw(
                d,
                match target {
                    Some(Target::String(part)) => Some(part),
                    _ => None,
                },
            ),
        }
        d.panel((18., 267., 692., 131.), PANEL, LINE);
        if model == PianoType::Wurli {
            d.text(32., 290., "TONE & RESPONSE", 12., TEXT);
        }
        match model {
            PianoType::Wurli => d.toggle_switch(SAG, "EXTRA SAG", p.rail_sag.value(), TEAL),
            PianoType::Stage => {
                d.button(
                    ERA,
                    Era::variants()[p.stage.era.value().to_index()],
                    self.era_open,
                    GOLD,
                );
                let (x, y) = (ERA.0 + ERA.2 - 12., ERA.1 + 14.);
                d.poly(
                    &[(x - 4., y - 2.), (x, y + 2.), (x + 4., y - 2.)],
                    TEXT,
                    1.4,
                );
                if p.stage.era.value() == Era::Sparkletop {
                    d.toggle_switch(TREMOLO, "TREMOLO", p.stage.tremolo.value(), TEAL);
                } else {
                    d.toggle_switch(
                        MODEL_SWITCH,
                        "PETERSON SUITCASE",
                        p.stage.peterson.value(),
                        TEAL,
                    );
                }
            }
            PianoType::Grand => {
                for grand in [GrandModel::Cp80, GrandModel::Cp70B] {
                    d.tab_button(
                        grand_model_button(grand),
                        GrandModel::variants()[grand.to_index()],
                        p.grand_model.value() == grand,
                        GOLD,
                    );
                }
                if p.grand_model.value() == GrandModel::Cp80 {
                    d.text(362., 330., "BRILLIANCE", 11., TEXT);
                    for (i, label) in ["Low", "Med", "High"].iter().enumerate() {
                        d.button(
                            brilliance(i),
                            label,
                            p.grand.brilliance.value() == BRILLIANCE[i],
                            GOLD,
                        );
                    }
                }
                d.toggle_switch(TREMOLO, "TREMOLO", p.grand.tremolo.value(), TEAL);
            }
        }
        for &k in visible(model, p.stage.era.value(), p.stage.peterson.value()) {
            self.draw_dial(d, k);
        }
    }

    fn end(&mut self, cx: &mut EventContext) {
        if let Some(drag) = self.eq_drag.take() {
            drag.end(cx);
            cx.release();
        }
        if let Some(drag) = self.drag.take() {
            param::end(cx, drag.knob.param(&self.params).as_ptr());
            cx.release();
        }
    }
    fn press(&mut self, cx: &mut EventContext, target: Option<Target>, x: f32, y: f32) {
        self.end(cx);
        if self.rig_open {
            self.rig_open = false;
            if !matches!(target, Some(Target::StudioRig(_) | Target::PianoMenu)) {
                return;
            }
        }
        if !matches!(target, Some(Target::PickupSetting(..) | Target::PickupMenu)) {
            self.regulation_open = false;
        }
        if self.piano_menu_open {
            self.piano_menu_open = false;
            if let Some(Target::PianoChoice(model)) = target {
                set(cx, &self.params.claviset_model, model.into());
                set(cx, &self.params.neo_enabled, model == Instrument::Neo);
                set(cx, &self.params.vv64_enabled, model == Instrument::Vv64);
                set(
                    cx,
                    &self.params.stereovibe_enabled,
                    model == Instrument::StereoVibe,
                );
                set(cx, &self.params.road_enabled, model == Instrument::Road);
                set(
                    cx,
                    &self.params.baldwin_enabled,
                    model == Instrument::Baldwin,
                );
                set(cx, &self.params.mk8_enabled, model == Instrument::Mk8);
                set(
                    cx,
                    &self.params.vibanet_enabled,
                    model == Instrument::Vibanet,
                );
                set(
                    cx,
                    &self.params.valente_enabled,
                    model == Instrument::Valente,
                );
                set(cx, &self.params.vivi_enabled, model == Instrument::Vivi);
                set(
                    cx,
                    &self.params.elepian_enabled,
                    model == Instrument::Elepian,
                );
                set(
                    cx,
                    &self.params.storytone_enabled,
                    model == Instrument::Storytone,
                );
                set(cx, &self.params.duo_enabled, model == Instrument::Duo);
                set(
                    cx,
                    &self.params.electra_enabled,
                    model == Instrument::Electra,
                );
                if let Instrument::Piano(piano) = model {
                    set(cx, &self.params.piano, piano);
                }
                if let Instrument::Clavinet(revision) = model {
                    set(cx, &self.params.clavinet_model, revision);
                }
                if let Some(revision) = model.pianet_revision() {
                    set(cx, &self.params.pianet_revision, revision);
                }
                if let Some(revision) = model.reed_selection() {
                    set(cx, &self.params.reed_model, revision);
                }
                set(cx, &self.params.model_bank, model.bank());
            }
            return;
        }
        if self.era_open {
            self.era_open = false;
            if let Some(Target::EraChoice(i)) = target {
                set(cx, &self.params.stage.era, Era::ALL[i]);
                return;
            }
            if !matches!(target, Some(Target::PianoMenu)) {
                return;
            }
        }
        match target {
            Some(Target::StudioMenu) => self.rig_open = true,
            Some(Target::StudioLock) => {
                let slot = self.params.studio_slot(self.params.instrument());
                self.params.studio.toggle_lock(slot, |ptr, value| {
                    param::set_normalized_once(cx, ptr, value)
                });
            }
            Some(Target::StudioPower) => {
                toggle(cx, &self.params.studio.setup(self.studio_index()).enabled)
            }
            Some(Target::StudioRig(rig)) => {
                set(cx, &self.params.studio.setup(self.studio_index()).rig, rig)
            }
            Some(Target::Touch(touch)) => set(cx, &self.params.touch, touch),
            Some(Target::GrandModel(model)) => set(cx, &self.params.grand_model, model),
            Some(Target::PianoMenu) => self.piano_menu_open = true,
            Some(Target::Pickup(choice)) => set(cx, &self.params.d6.pickup, choice),
            Some(Target::ToneTab(i)) => toggle(cx, self.params.d6.tabs()[i]),
            Some(Target::D6Mute) => toggle(cx, &self.params.d6.mute),
            Some(Target::ElectraSoft) => toggle(cx, &self.params.electra_soft),
            Some(Target::ElectraSustain) => toggle(cx, &self.params.electra_sustain),
            Some(Target::Claviset(part)) if part.level().is_none() => self.claviset_press(cx, part),
            Some(Target::Vv64(part)) if part.level().is_none() => self.vv64_press(cx, part),
            Some(Target::StereoVibe(part)) if part.level().is_none() => {
                self.stereovibe_press(cx, part)
            }
            Some(Target::Road(part)) => self.road_press(cx, part),
            Some(Target::Baldwin(part)) if part.level().is_none() => self.baldwin_press(cx, part),
            Some(Target::Mk8(part)) if part.level().is_none() => self.mk8_press(cx, part),
            Some(Target::Vibanet(part)) if part.level().is_none() => self.vibanet_press(cx, part),
            Some(Target::Valente(part)) if part.level().is_none() => self.valente_press(cx, part),
            Some(Target::Vivi(part)) if part.level().is_none() => self.vivi_press(cx, part),
            Some(Target::Elepian(part)) if part.level().is_none() => self.elepian_press(cx, part),
            Some(Target::Neo(part)) if part.level().is_none() => self.neo_press(cx, part),
            Some(Target::Storytone(part)) if part.level().is_none() => {
                self.storytone_press(cx, part)
            }
            Some(Target::Duo(part)) if part.level().is_none() => self.duo_press(cx, part),
            Some(Target::E7Power) => toggle(cx, &self.params.clavinet_e7_power),
            Some(Target::D6Phase) => toggle(cx, &self.params.d6.invert_da),
            Some(Target::SustainMod | Target::ModPedal) => {
                if let Some(m) = self.params.sustain_mod.for_model(self.params.instrument()) {
                    if target == Some(Target::SustainMod) {
                        toggle(cx, &m.enabled);
                    } else if m.enabled.value() {
                        toggle(cx, &m.pedal);
                    }
                }
            }
            Some(Target::PianetVibrato) => toggle(cx, self.params.reed_controls().1),
            Some(Target::EarlyLocalOut) => toggle(cx, &self.params.early_local_output),
            Some(Target::Peterson) => toggle(cx, &self.params.stage.peterson),
            Some(Target::Era) => self.era_open = true,
            Some(Target::Brilliance(i)) => set(cx, &self.params.grand.brilliance, BRILLIANCE[i]),
            Some(Target::PickupMenu) => {
                self.regulation_open = !self.regulation_open
                    && !crate::regulation::adjustments(self.params.instrument()).is_empty()
            }
            Some(Target::EqOverride) => toggle(cx, &self.params.eq.enabled),
            Some(Target::Extended) => toggle(cx, &self.params.extended_notes),
            Some(Target::Sag) => toggle(cx, &self.params.rail_sag),
            Some(Target::Tremolo) => toggle(cx, self.tremolo()),
            Some(Target::Fullscreen) => self.params.editor_state.toggle_fullscreen(),
            Some(Target::Theme) => {
                prefs().toggle();
            }
            Some(Target::Eq(band)) => {
                self.eq_drag = Some(eq::Gesture::new(self, band, (x, y)));
                cx.capture();
            }
            Some(t) if t.knob().is_some() => {
                let knob = t.knob().unwrap();
                let p = knob.param(&self.params);
                param::begin(cx, p.as_ptr());
                if let Some(value) = t.horizontal_slider_value(x) {
                    param::set_normalized(cx, p.as_ptr(), value);
                }
                self.drag = Some(Drag {
                    model: self.params.instrument(),
                    target: t,
                    knob,
                    start: (x, y),
                    initial: p.unmodulated_normalized_value(),
                });
                cx.capture();
            }
            _ => {}
        }
    }
}

fn touch_rect(touch: Touch) -> Rect {
    (191. + 62. * touch.to_index() as f32, 452., 59., 30.)
}

fn sustain_rects(model: Instrument) -> (Rect, Rect) {
    if model == Instrument::Duo {
        ((182., 217., 135., 31.), (324., 217., 123., 31.))
    } else {
        ((317., 344., 139., 31.), (461., 344., 122., 31.))
    }
}
fn set<P: Param>(cx: &mut EventContext, p: &P, value: P::Plain) {
    param::set_normalized_once(cx, p.as_ptr(), p.preview_normalized(value));
}
fn toggle(cx: &mut EventContext, p: &BoolParam) {
    set(cx, p, !p.value());
}

impl View for PianoView {
    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        if self
            .eq_drag
            .as_ref()
            .is_some_and(|drag| !drag.valid(&self.params))
        {
            self.end(cx);
        }
        if let Some(drag) = &self.drag {
            let p = &self.params;
            let model = p.piano.value();
            if drag.model != p.instrument()
                || matches!(drag.knob, Knob::StudioTrim(slot, _) if self.studio_index() != slot)
                || (matches!(drag.model, Instrument::Piano(_))
                    && !matches!(
                        drag.knob,
                        Knob::Volume | Knob::Age | Knob::PickupSetting(..) | Knob::StudioTrim(..)
                    )
                    && !visible(model, p.stage.era.value(), p.stage.peterson.value())
                        .contains(&drag.knob))
            {
                self.end(cx);
            }
        }
        event.map(|_: &Frame, _| {
            let now = Instant::now();
            if self.slide.select(self.params.instrument(), now) {
                self.end(cx);
                self.era_open = false;
                self.piano_menu_open = false;
                self.rig_open = false;
            }
            if self.slide.tick(now) {
                cx.needs_redraw();
            }
        });
        event.map(|e, _| {
            let b = cx.bounds();
            let Some(v) = EditorViewport::fit((b.x, b.y, b.w, b.h), SIZE) else {
                return;
            };
            let (x, y) = v.to_local(cx.mouse().cursorx, cx.mouse().cursory);
            let target = self.hit(x, y);
            self.keyboard
                .set_audition_velocity(self.params.touch.value().velocity());
            self.keyboard.event_for_note(cx, e, || {
                if self.era_open || self.piano_menu_open || self.rig_open {
                    None
                } else {
                    match target {
                        Some(Target::Keyboard) => self.piano().note_at(x, y),
                        Some(
                            Target::Replay
                            | Target::HohnerKey
                            | Target::CembaletDamper
                            | Target::CembaletPlectrum,
                        ) => Some(self.strikes[self.params.instrument().index()].note()),
                        Some(Target::String(StringPart::Hammer)) => {
                            Some(self.strike(PianoType::Grand).note())
                        }
                        _ => None,
                    }
                }
            });
            if self.params.piano.value() != PianoType::Stage {
                self.era_open = false;
            }
            match e {
                WindowEvent::MouseDown(MouseButton::Left) => self.press(cx, target, x, y),
                WindowEvent::MouseDoubleClick(MouseButton::Left) if !self.era_open => {
                    if let Some(Target::Eq(band)) = target {
                        self.end(cx);
                        band.reset(cx, &self.params);
                    } else if let Some(k) = target.and_then(Target::knob) {
                        self.end(cx);
                        let p = k.param(&self.params);
                        param::set_normalized_once(cx, p.as_ptr(), p.default_normalized_value());
                    }
                }
                WindowEvent::MouseMove(..) => {
                    self.hover = Some((x, y));
                    if let Some(drag) = &mut self.eq_drag {
                        drag.update(cx, &self.params, x, y);
                    }
                    if let Some(drag) = &self.drag {
                        let p = drag.knob.param(&self.params);
                        let value = drag.target.horizontal_slider_value(x).unwrap_or_else(|| {
                            match drag.target {
                                Target::Tine(part) => p.preview_normalized(
                                    p.preview_plain(drag.initial)
                                        + part.drag_mm(drag.start, (x, y)),
                                ),
                                Target::Reed(Knob::PickupHeight) => p.preview_normalized(
                                    p.preview_plain(drag.initial)
                                        + (drag.start.1 - y) / reed_action::HEIGHT_PX_PER_MM,
                                ),
                                Target::Mk8(mk8::Part::Fx(mk8::FxKnob::Time)) => {
                                    (drag.initial.min(mk8::TIME_LIMIT)
                                        + (drag.start.1 - y) / 140. * mk8::TIME_LIMIT)
                                        .min(mk8::TIME_LIMIT)
                                }
                                _ => drag.initial + (drag.start.1 - y) / 140.,
                            }
                        });
                        param::set_normalized(cx, p.as_ptr(), value.clamp(0., 1.));
                    }
                }
                WindowEvent::MouseUp(MouseButton::Left) => self.end(cx),
                WindowEvent::FocusOut => {
                    self.end(cx);
                    self.era_open = false;
                    self.piano_menu_open = false;
                    self.rig_open = false;
                    self.regulation_open = false;
                }
                WindowEvent::KeyDown(Code::Escape, _) => {
                    self.era_open = false;
                    self.piano_menu_open = false;
                    self.rig_open = false;
                    self.regulation_open = false;
                }
                WindowEvent::MouseLeave => self.hover = None,
                _ => return,
            }
            cx.needs_redraw();
        });
    }
    fn draw(&self, cx: &mut DrawContext, c: &mut Canvas) {
        let b = cx.bounds();
        let (font, labels) = self.fonts.load(c);
        let appearance = prefs().mode();
        if let Some(mut d) = Draw::new_fitted(
            c,
            appearance.resolved() == Appearance::Light,
            (b.x, b.y, b.w, b.h),
            SIZE,
            font,
        ) {
            d.with_readable_style(labels, |d| self.paint(d, appearance));
        }
    }
}

pub fn create(params: Arc<OpenWurliUiParams>) -> Option<Box<dyn Editor>> {
    create_vizia_editor(
        params.editor_state.clone(),
        ViziaTheming::Custom,
        move |cx, gui| {
            let keyboard = Rc::new(PlayableKeyboard::new(params.keyboard.clone(), move || {
                gui.request_process()
            }));
            let strikes: Rc<[StrikePreview; Instrument::VIEW_COUNT]> = Rc::default();
            let watch = pleasant_ui::param::ParameterWatch::new(params.clone());
            let poll = params.clone();
            let last = Cell::new(None);
            PianoView {
                slide: Slide::new(params.instrument()),
                params: params.clone(),
                keyboard: keyboard.clone(),
                strikes: strikes.clone(),
                fonts: pleasant_ui::UiFonts::default(),
                hover: None,
                drag: None,
                eq_drag: None,
                eq_cache: Default::default(),
                era_open: false,
                piano_menu_open: false,
                regulation_open: false,
                rig_open: false,
            }
            .build(cx, |cx| {
                start_frame_timer(cx, pleasant_ui::FRAME_INTERVAL, move |cx| {
                    cx.emit(Frame);
                    let mode = prefs().mode();
                    let inst = poll.instrument();
                    let key = (
                        inst,
                        mode,
                        mode.resolved(),
                        poll.sustain_mod.display(inst),
                        poll.sustain_mod.pad_is_caught(strikes[inst.index()].note()),
                        poll.electra_pedal_state(),
                        poll.display_rate.load(std::sync::atomic::Ordering::Relaxed),
                    );
                    let changed = last.replace(Some(key)) != Some(key) || watch.changed();
                    if strikes[inst.index()].poll(&keyboard) || changed {
                        cx.needs_redraw();
                    }
                })
            })
            .width(Stretch(1.))
            .height(Stretch(1.));
        },
    )
}

#[cfg(test)]
mod tests;
