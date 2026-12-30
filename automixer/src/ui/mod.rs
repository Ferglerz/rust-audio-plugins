mod events;
mod layout;
mod pulls;
mod render;

use crate::{
    network::{self, Network, CAPACITY},
    params::{AutomixerParams, MicGroup},
};
use layout::*;
use nih_plug::prelude::*;
use nih_plug_vizia::{
    create_vizia_editor,
    vizia::prelude::*,
    widgets::util::ModifiersExt,
    ViziaTheming,
};
use pleasant_ui::{
    draw::{Draw, EditorViewport, KnobLayout},
    param,
    pointer::ValuePress,
    readout::{self, EditAction, PressAction},
    start_frame_timer, UiFonts,
    value_edit::ValueEdit,
    with_alpha, BG, GOLD, LINE, MUTED, PANEL, TEAL, TEXT,
};
use pulls::PullMotion;
use std::{
    cell::Cell,
    sync::{atomic::Ordering, Arc},
    time::{Duration, Instant},
};

pleasant_ui::appearance_store!("Automixer");

#[derive(Clone, Copy, PartialEq, Eq)]
enum Control {
    Strength,
    SpectralBlend(usize),
    SpectralWeight(usize),
    SpectralAmount,
    SpectralCut,
    Low,
    High,
    Attack,
    Release,
    Smooth,
    Voices,
    Threshold,
    Hold,
    Fade,
    Assist,
    Weight(usize),
}

const GAIN_SETUP: [Control; 5] = [
    Control::Threshold,
    Control::Assist,
    Control::Voices,
    Control::Hold,
    Control::Fade,
];

const SPECTRAL_SETUP: [Control; 5] = [
    Control::Low,
    Control::High,
    Control::Attack,
    Control::Release,
    Control::Smooth,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuKind {
    Channel(usize),
    Cc(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OpenMenu {
    Midi { mic: usize, scroll: i32 },
    Group { mic: usize },
}

impl OpenMenu {
    fn mic(self) -> usize {
        match self {
            Self::Midi { mic, .. } | Self::Group { mic } => mic,
        }
    }
}

#[derive(Clone, Copy)]
enum Target {
    Parameter(Control),
    Name(usize),
    LinkGroup,
}

#[derive(Clone, Copy)]
struct BypassButton {
    slot: usize,
    owner: u64,
    rect: Rect,
}

enum Parameter<'a> {
    Float(&'a FloatParam),
    Int(&'a IntParam),
}

macro_rules! parameter_method {
    ($self:expr, $name:ident $(, $arg:expr)*) => { match $self {
        Parameter::Float(p) => p.$name($($arg),*), Parameter::Int(p) => p.$name($($arg),*),
    } };
}

impl Parameter<'_> {
    fn ptr(&self) -> ParamPtr {
        parameter_method!(self, as_ptr)
    }
    fn normalized(&self) -> f32 {
        parameter_method!(self, unmodulated_normalized_value)
    }
    fn default(&self) -> f32 {
        parameter_method!(self, default_normalized_value)
    }
    fn text(&self, value: f32, unit: bool) -> String {
        parameter_method!(self, normalized_value_to_string, value, unit)
    }
    fn parse(&self, value: &str) -> Option<f32> {
        parameter_method!(self, string_to_normalized_value, value)
    }
    fn step(&self, value: f32, positive: bool, fine: bool) -> f32 {
        if positive {
            parameter_method!(self, next_normalized_step, value, fine)
        } else {
            parameter_method!(self, previous_normalized_step, value, fine)
        }
    }
}

struct AutomixerView {
    params: Arc<AutomixerParams>,
    network: Arc<Network>,
    local_slot: Option<usize>,
    fonts: UiFonts,
    hover: Option<(f32, f32)>,
    page: usize,
    // A click targets the strip that was drawn, even if the registry has since changed.
    bypass_buttons: Cell<[Option<BypassButton>; PER_PAGE]>,
    drag: Option<(Control, (f32, f32), f32)>,
    press: Option<ValuePress<Control>>,
    edit: Option<ValueEdit<Target>>,
    menu: Option<OpenMenu>,
    setup_open: bool,
    spectral_setup: bool,
    pull_motion: Cell<PullMotion>,
}

impl AutomixerView {
    fn new(params: Arc<AutomixerParams>, network: Arc<Network>, local_slot: Option<usize>) -> Self {
        let mut slots = [0usize; CAPACITY];
        let count = Self::collect_slots(&network, &mut slots);
        let page = slots[..count]
            .iter()
            .position(|&index| Some(index) == local_slot)
            .unwrap_or(0)
            / PER_PAGE;
        Self {
            params,
            network,
            local_slot,
            fonts: UiFonts::default(),
            hover: None,
            page,
            bypass_buttons: Cell::new([None; PER_PAGE]),
            drag: None,
            press: None,
            edit: None,
            menu: None,
            setup_open: false,
            spectral_setup: false,
            pull_motion: Cell::default(),
        }
    }

    fn parameter(&self, id: Control) -> Parameter<'_> {
        let p = &self.network.params;
        match id {
            Control::Strength => Parameter::Float(&p.strength),
            Control::SpectralBlend(i) => Parameter::Float(&p.mics[i].eq_blend),
            Control::SpectralWeight(i) => Parameter::Float(&p.mics[i].spectral_weight),
            Control::SpectralAmount => Parameter::Float(&p.spectral_amount),
            Control::SpectralCut => Parameter::Float(&p.spectral_cut),
            Control::Low => Parameter::Float(&p.spectral_low),
            Control::High => Parameter::Float(&p.spectral_high),
            Control::Attack => Parameter::Float(&p.spectral_attack),
            Control::Release => Parameter::Float(&p.spectral_release),
            Control::Smooth => Parameter::Float(&p.spectral_smooth),
            Control::Voices => Parameter::Int(&p.voices),
            Control::Threshold => Parameter::Float(&p.threshold),
            Control::Hold => Parameter::Float(&p.hold),
            Control::Fade => Parameter::Float(&p.fade),
            Control::Assist => Parameter::Float(&p.assist),
            Control::Weight(i) => Parameter::Float(&p.mics[i].weight),
        }
    }

    fn linked_ptr(&self, pointer: ParamPtr) -> ParamPtr {
        self.params
            .route(&self.network.params, pointer)
            .unwrap_or(pointer)
    }

    fn control_ptr(&self, id: Control) -> ParamPtr {
        self.linked_ptr(self.parameter(id).ptr())
    }

    fn normalized(&self, id: Control) -> f32 {
        if let Control::Weight(i) = id {
            (self.network.params.mics[i].effective_weight() + 12.0) / 24.0
        } else {
            self.parameter(id).normalized()
        }
    }

    fn prepare_edit(&self, id: Control, normalized: f32) {
        if let Control::Weight(i) = id {
            let mic = &self.network.params.mics[i];
            // Changed values clear MIDI from the parameter callback, when the
            // host actually applies them. A no-op base value has no callback.
            if mic.weight.preview_plain(normalized.clamp(0.0, 1.0)) == mic.weight.value() {
                mic.manual_edit();
            }
        }
    }

    fn spectral(&self) -> bool {
        !self.network.params.spectral_bypass.value()
    }

    fn gain_bypassed(&self) -> bool {
        self.network.params.gain_bypass.value()
    }

    fn gain_control(id: Control) -> bool {
        matches!(
            id,
            Control::Strength
                | Control::Weight(_)
                | Control::Voices
                | Control::Threshold
                | Control::Hold
                | Control::Fade
                | Control::Assist
        )
    }

    fn control_enabled(&self, id: Control) -> bool {
        if Self::gain_control(id) {
            !self.gain_bypassed()
        } else {
            self.spectral()
        }
    }

    fn setup(&self) -> &[Control] {
        if self.spectral_setup {
            &SPECTRAL_SETUP
        } else {
            &GAIN_SETUP
        }
    }
}

impl View for AutomixerView {
    fn element(&self) -> Option<&'static str> {
        Some("automixer-view")
    }
    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        let editing = self.edit.is_some();
        self.handle_event(cx, event);
        pleasant_ui::value_edit::sync_text_input(cx, editing, self.edit.is_some());
    }
    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let (font, label_font) = self.fonts.load(canvas);
        let b = cx.bounds();
        if let Some(mut d) =
            Draw::new_fitted(canvas, prefs().light(), (b.x, b.y, b.w, b.h), SIZE, font)
        {
            d.label_font = label_font;
            self.paint(&mut d);
        }
    }
}

struct RefreshMembership;

fn network_fingerprint(network: &Network) -> u64 {
    use std::sync::atomic::Ordering::Relaxed;
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut mix = |v: u64| {
        hash ^= v;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    };
    mix(network.conflict_mask());
    mix(network.params.spectral_audition.load(Relaxed) as u64);
    for slot in &network.slots {
        let owner = slot.owner.load(Relaxed);
        if owner == 0 {
            continue;
        }
        mix(owner);
        mix(slot.mic.load(Relaxed) as u64);
        mix(slot.signal.load(Relaxed));
        mix(slot.input_db.load(Relaxed).to_bits() as u64);
        mix(slot.output_db.load(Relaxed).to_bits() as u64);
        mix(slot.reduction_db.load(Relaxed).to_bits() as u64);
        mix(slot.chorus_mix.load(Relaxed).to_bits() as u64);
        mix(slot.speech.load(Relaxed).to_bits() as u64);
        mix(slot.vad_ready.load(Relaxed) as u64);
        mix(slot.active.load(Relaxed) as u64);
        mix(slot.voice.load(Relaxed) as u64);
        mix(slot.state.load(Relaxed) as u64);
    }
    hash
}

struct LiveView {
    inner: AutomixerView,
    watch: param::ParameterWatch,
    last_fingerprint: u64,
    last_light: bool,
}

impl View for LiveView {
    fn element(&self) -> Option<&'static str> {
        self.inner.element()
    }

    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        let mut is_refresh = false;
        event.map(|_: &RefreshMembership, meta| {
            is_refresh = true;
            meta.consume();
        });
        let mut membership_changed = false;
        let view = &mut self.inner;
        let membership = view.params.membership.load_full();
        if let Some(member) = membership.as_ref() {
            if !Arc::ptr_eq(&member.network, &view.network) || member.index != view.local_slot {
                view.end_drag(cx);
                pleasant_ui::value_edit::sync_text_input(cx, view.edit.is_some(), false);
                *view =
                    AutomixerView::new(view.params.clone(), member.network.clone(), member.index);
                membership_changed = true;
            }
        }
        if is_refresh {
            let fingerprint = network_fingerprint(&view.network);
            let light = prefs().light();
            let dirty = membership_changed
                || self.watch.changed()
                || fingerprint != self.last_fingerprint
                || light != self.last_light;
            if dirty {
                self.last_fingerprint = fingerprint;
                self.last_light = light;
                cx.needs_redraw();
            }
            return;
        }
        view.event(cx, event);
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        self.inner.draw(cx, canvas);
    }
}

pub fn create(params: Arc<AutomixerParams>) -> Option<Box<dyn Editor>> {
    create_vizia_editor(
        params.editor_state.clone(),
        ViziaTheming::Custom,
        move |cx, _| {
            let Some(membership) = params.membership.load_full() else {
                return;
            };
            let watch = param::ParameterWatch::new(params.clone());
            let last_fingerprint = network_fingerprint(&membership.network);
            let last_light = prefs().light();
            LiveView {
                inner: AutomixerView::new(
                    params.clone(),
                    membership.network.clone(),
                    membership.index,
                ),
                watch,
                last_fingerprint,
                last_light,
            }
            .build(cx, |cx| {
                start_frame_timer(cx, Duration::from_millis(33), |cx| {
                    cx.emit(RefreshMembership);
                });
            })
            .width(Stretch(1.0))
            .height(Stretch(1.0));
        },
    )
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    fn view() -> AutomixerView {
        let network = Arc::new(Network::default());
        let params = Arc::new(AutomixerParams::new(network.params.clone(), None, 0));
        AutomixerView::new(params, network, None)
    }

    #[test]
    fn midi_dropdown_targets_strip_and_keeps_channel_and_cc_in_one_popup() {
        let network = Arc::new(Network::default());
        let registrations: Vec<_> = (0..8).map(|_| network.register()).collect();
        let params = Arc::new(AutomixerParams::new(network.params.clone(), None, 0));
        let mut editor = AutomixerView::new(params, network, None);
        let (slot, rect) = editor.visible()[7];
        let mic = editor.network.slots[slot].mic.load(Ordering::Acquire);
        let layout = StripLayout::new(rect);
        assert_eq!(
            editor.midi_at((layout.midi.0 + 2.0, layout.midi.1 + 2.0)),
            Some(mic)
        );
        assert!(layout.meters.1 + layout.meters.3 < layout.midi.1);
        editor.open_midi_menu(mic);
        let body = editor.midi_menu_body().unwrap();
        assert!(body.0 >= 0.0 && body.0 + body.2 <= SIZE.0);
        assert!(body.1 >= 0.0 && body.1 + body.3 < TOOLTIP_RECT.1);
        let channel = AutomixerView::menu_row(body, 0, 16);
        assert!(
            matches!(editor.menu_index_at((channel.0 + 2.0, channel.1 + 2.0)), Some((MenuKind::Channel(target), 16)) if target == mic)
        );
        for _ in 0..200 {
            editor.scroll_menu(-1.0);
        }
        let cc = AutomixerView::menu_row(body, 1, 16);
        assert!(
            matches!(editor.menu_index_at((cc.0 + 2.0, cc.1 + 2.0)), Some((MenuKind::Cc(target), 119)) if target == mic)
        );
        drop(registrations);
    }

    #[test]
    fn channel_type_dropdown_opens_in_bounds_and_maps_all_three_choices() {
        let network = Arc::new(Network::default());
        let registrations: Vec<_> = (0..8).map(|_| network.register()).collect();
        let params = Arc::new(AutomixerParams::new(network.params.clone(), None, 0));
        let mut editor = AutomixerView::new(params, network, None);
        let (slot, rect) = editor.visible()[0];
        let mic = editor.network.slots[slot].mic.load(Ordering::Acquire);
        let layout = StripLayout::new(rect);
        assert_eq!(
            editor.group_at((layout.group.0 + 4.0, layout.group.1 + 4.0)),
            Some(mic)
        );
        editor.open_group_menu(mic);
        let body = editor.group_menu_body().unwrap();
        assert!(body.0 >= MARGIN && body.0 + body.2 <= SIZE.0 - MARGIN);
        assert!(body.1 >= 0.0 && body.1 + body.3 <= TOOLTIP_RECT.1);
        for (i, expected) in GROUP_CHOICES.into_iter().enumerate() {
            let row = AutomixerView::group_menu_row(body, i);
            assert_eq!(
                editor.group_menu_choice_at((row.0 + 4.0, row.1 + 4.0)),
                Some((mic, expected))
            );
        }
        drop(registrations);
    }

    #[test]
    fn setup_starts_closed() {
        let ids: Vec<_> = view().controls().into_iter().map(|(id, _)| id).collect();
        assert!(ids.contains(&Control::Strength));
        assert!(ids.contains(&Control::SpectralAmount));
        assert!(ids.contains(&Control::SpectralCut));
        assert!(!ids.contains(&Control::Threshold));
        assert!(!ids.contains(&Control::Voices));
        assert!(!ids.contains(&Control::Hold));
        assert!(!ids.contains(&Control::Fade));
        assert!(!ids.contains(&Control::Assist));
    }

    #[test]
    fn setup_reveals_detector_controls_anchored_near_module_gear() {
        let mut editor = view();
        editor.setup_open = true;
        editor.spectral_setup = false;
        let ids: Vec<_> = editor.controls().into_iter().map(|(id, _)| id).collect();
        for id in GAIN_SETUP {
            assert!(ids.contains(&id));
        }
        let gain_pop = AutomixerView::setup_popover_rect(false);
        let gain_cog = AutomixerView::module_cog(GAIN_MODULE);
        assert_eq!(gain_pop.0, GAIN_MODULE.0);
        assert_eq!(gain_pop.2, GAIN_MODULE.2);
        assert!((gain_pop.1 - (GAIN_MODULE.1 + GAIN_MODULE.3)).abs() <= 8.0);
        assert!(gain_pop.1 - (gain_cog.1 + gain_cog.3) < 120.0);

        let spec_pop = AutomixerView::setup_popover_rect(true);
        assert_eq!(spec_pop.0, SPECTRAL_MODULE.0);
        assert_eq!(spec_pop.2, SPECTRAL_MODULE.2);
        assert!(spec_pop.1 + spec_pop.3 < TOOLTIP_RECT.1);
    }

    #[test]
    fn setup_popover_blocks_strip_controls_underneath() {
        let network = Arc::new(Network::default());
        let registrations: Vec<_> = (0..4).map(|_| network.register()).collect();
        let params = Arc::new(AutomixerParams::new(network.params.clone(), None, 0));
        let mut editor = AutomixerView::new(params, network, None);
        let (_, strip) = editor.visible()[0];
        let layout = StripLayout::new(strip);
        let eq_pt = (layout.eq_blend.0 + 8.0, layout.eq_blend.1 + 8.0);
        assert!(matches!(
            editor.placed_control_at(eq_pt),
            Some((Control::SpectralBlend(_), _))
        ));
        editor.setup_open = true;
        editor.spectral_setup = false;
        assert!(editor.setup_contains(eq_pt));
        assert!(!matches!(
            editor.placed_control_at(eq_pt),
            Some((Control::SpectralBlend(_), _))
        ));
        drop(registrations);
    }

    #[test]
    fn setup_preserves_meter_geometry_and_page_change_advances_page() {
        let strip = (MARGIN, STRIPS_TOP, STRIP_W, STRIP_BOTTOM - STRIPS_TOP);
        assert_eq!(
            StripLayout::new(strip).meters,
            StripLayout::new(strip).meter_rect(true)
        );
        let network = Arc::new(Network::default());
        let instances: Vec<_> = (0..9).map(|_| crate::Automixer::new(&network)).collect();
        let mut editor = AutomixerView::new(
            instances[0].params.clone(),
            network,
            instances[0].registration.index,
        );
        let before = editor.visible()[0].1;
        editor.setup_open = true;
        assert_eq!(editor.visible()[0].1, before);
        editor.setup_open = false;
        editor.change_page(true);
        assert_eq!(editor.page, 1);
        assert_eq!(editor.visible().len(), 1);
    }

    #[test]
    fn combined_controls_keep_gain_sharing_and_independent_track_controls() {
        let mut network = Network::default();
        Arc::get_mut(&mut network.params).unwrap().spectral_bypass =
            BoolParam::new("Bypass spectral", false).non_automatable();
        let network = Arc::new(network);
        let registration = network.register();
        let params = Arc::new(AutomixerParams::new(network.params.clone(), None, 0));
        let mut editor = AutomixerView::new(params, network, None);
        editor.setup_open = true;
        let ids: Vec<_> = editor.controls().into_iter().map(|(id, _)| id).collect();
        for id in [
            Control::Strength,
            Control::Voices,
            Control::Assist,
            Control::SpectralAmount,
            Control::SpectralCut,
            Control::Weight(0),
            Control::SpectralWeight(0),
            Control::SpectralBlend(0),
        ] {
            assert!(ids.contains(&id));
        }
        let strength = AutomixerView::strength_rect();
        assert!(
            strength.0 >= GAIN_MODULE.0 && strength.0 + strength.2 <= GAIN_MODULE.0 + GAIN_MODULE.2
        );
        let duck = AutomixerView::spectral_control_rect(0);
        assert!(duck.0 >= SPECTRAL_MODULE.0);
        assert!(editor.control_at((duck.0 + 4.0, duck.1 + 4.0)).is_some());
        editor.spectral_setup = true;
        let ids: Vec<_> = editor.controls().into_iter().map(|(id, _)| id).collect();
        assert!(ids.contains(&Control::Low) && ids.contains(&Control::High));
        assert!(ids.contains(&Control::Strength));
        let (_, rect) = editor.visible()[0];
        let layout = StripLayout::new(rect);
        assert!(layout.meters.3 >= 80.0);
        assert!(layout.eq_blend.1 + layout.eq_blend.3 <= layout.spectrum().1);
        assert!(layout.spectrum().1 + layout.spectrum().3 <= layout.meters.1);
        assert!((layout.weight.1 - layout.spectral_weight.1).abs() < 0.5);
        assert!(layout.weight.0 + layout.weight.2 <= layout.spectral_weight.0);
        assert!(layout.spectral_weight.0 + layout.spectral_weight.2 <= rect.0 + rect.2);
        drop(registration);
    }

    #[test]
    fn bypassed_modules_keep_their_controls_visible_but_do_not_edit() {
        let mut network = Network::default();
        {
            let params = Arc::get_mut(&mut network.params).unwrap();
            params.gain_bypass = BoolParam::new("Bypass gain sharing", true);
            params.spectral_bypass = BoolParam::new("Bypass spectral", true).non_automatable();
        }
        let network = Arc::new(network);
        let params = Arc::new(AutomixerParams::new(network.params.clone(), None, 0));
        let editor = AutomixerView::new(params, network, None);
        let strength = AutomixerView::strength_rect();
        assert!(editor
            .placed_control_at((strength.0 + 8.0, strength.1 + 8.0))
            .is_some());
        assert!(editor
            .control_at((strength.0 + 8.0, strength.1 + 8.0))
            .is_none());
        let duck = AutomixerView::spectral_control_rect(0);
        assert!(editor.control_at((duck.0 + 8.0, duck.1 + 8.0)).is_none());
    }

    #[test]
    fn long_names_use_two_lines() {
        let lines = name_lines("Choir Left Overhead");
        assert_eq!(lines[0], "Choir Left");
        assert_eq!(lines[1], "Overhead");
        let short = name_lines("ALICE");
        assert_eq!(short[0], "ALICE");
        assert!(short[1].is_empty());
    }
}

#[cfg(all(test, target_os = "macos"))]
#[path = "../ui_preview.rs"]
mod preview;
