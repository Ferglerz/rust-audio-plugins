use crate::assets::Kind;
use crate::patch::*;
use pleasant_ui::point_in_rect;

pub type Rect = (f32, f32, f32, f32);
// Both left views share one rail. All editor input stays in center-local coordinates.
pub const MACRO_WIDTH: f32 = 88.;
pub const RAIL_WIDTH: f32 = MACRO_WIDTH + 176.;
pub const LEFT: f32 = RAIL_WIDTH + 12.;
pub const SIZE: (f32, f32) = (1160. + LEFT, 764.);
pub const THEME: Rect = (1058., 14., 86., 29.);
pub const WHEEL_PANEL: Rect = (16. - LEFT, 658., 208., 66.);
const KEYS_X: f32 = WHEEL_PANEL.0 + WHEEL_PANEL.2 + 12.;
pub const KEYS: Rect = (KEYS_X, 660., 1144. - KEYS_X, 50.);
pub fn wheel_rect(index: usize) -> Rect {
    (WHEEL_PANEL.0 + 10. + 48. * index as f32, 674., 38., 46.)
}
pub const SIDE: Rect = (886., 64., 258., 588.);
pub const OUTPUT: Rect = (853., 10., 184., 38.);
pub const PRESET: Rect = (16. - LEFT, 6., 196., 48.);
pub const ROUTING: Rect = (746., 15., 99., 28.);
pub const FADE: Rect = (900., 607., 230., 38.);
pub const LIVE_BUTTON: Rect = (984., 73., 64., 26.);
pub const CANCEL: Rect = (1064., 73., 67., 26.);
pub const CLEAR: Rect = (986., 73., 71., 26.);
pub const STAGES: [usize; 4] = [DRIVE_A, DRIVE_B, DRIVE_C, MIX];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViewState {
    pub expanded_filter: usize,
    pub cloud: [bool; 3],
}
pub const MOD_STRIP: Rect = (16. - LEFT, 64., RAIL_WIDTH, 588.);
pub const SOURCE_X: f32 = MOD_STRIP.0 + MACRO_WIDTH;
pub const SOURCE_WIDTH: f32 = RAIL_WIDTH - MACRO_WIDTH;
pub fn rail_tab(inspector: bool) -> Rect {
    let width = (RAIL_WIDTH - 12.) * 0.5;
    (
        MOD_STRIP.0 + 4. + (width + 4.) * f32::from(inspector),
        69.,
        width,
        28.,
    )
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Filters,
    Noise(usize),
    Paths,
    OscMod(usize),
    Resonance(usize),
    Unison(usize),
    Oscillators(usize),
    Effects,
    Matrix,
    Motion(usize),
    Library,
    Active,
}
impl Default for Page {
    fn default() -> Self {
        Self::Oscillators(0)
    }
}
pub const TABS: [(Page, &str); 4] = [
    (Page::Oscillators(0), "Oscillators"),
    (Page::Filters, "Filters"),
    (Page::Paths, "Flow"),
    (Page::Effects, "Effects"),
];
impl Page {
    pub fn inputs(self) -> bool {
        matches!(self, Self::Motion(MAIN_MOD | AUX_MOD))
    }

    pub fn overview_osc(self) -> Option<usize> {
        match self {
            Self::Oscillators(j) | Self::Unison(j) | Self::Noise(j) | Self::OscMod(j) | Self::Resonance(j) => Some(j),
            _ => None,
        }
    }

    pub fn select_osc(self, j: usize) -> Self {
        match self {
            Self::Unison(_) => Self::Unison(j),
            _ => Self::Oscillators(j),
        }
    }

    pub fn detail(self) -> Option<Detail> {
        match self {
            Self::Oscillators(_) => Some(Detail::Engine),
            Self::Unison(_) => Some(Detail::Unison),
            _ => None,
        }
    }

    pub fn section_index(self) -> Option<usize> {
        let home = if self.overview_osc().is_some() {
            Self::Oscillators(0)
        } else {
            self
        };
        TABS.iter().position(|&(p, _)| p == home)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    Engine,
    Unison,
}
pub const DETAILS: [Detail; 2] = [Detail::Engine, Detail::Unison];

impl Detail {
    const TAB: f32 = 26.;
    const GAP: f32 = 5.;
    const TRAVEL: f32 = OSC_DETAIL.2 - 3. * Self::GAP - 2. * Self::TAB;

    pub fn page(self, osc: usize) -> Page {
        match self {
            Self::Engine => Page::Oscillators(osc),
            Self::Unison => Page::Unison(osc),
        }
    }

    pub fn shares(self) -> [f32; 2] {
        DETAILS.map(|item| f32::from(item == self))
    }

    pub fn rect(self, active: Self) -> Rect {
        self.animated_rect(active.shares())
    }

    // Both panels divide one fixed length of travel, even mid-reversal.
    pub fn animated_rect(self, shares: [f32; 2]) -> Rect {
        let i = self as usize;
        let (x, y, _, h) = OSC_DETAIL;
        let before = shares[..i].iter().sum::<f32>();
        (
            x + Self::GAP + i as f32 * (Self::TAB + Self::GAP) + before * Self::TRAVEL,
            y + Self::GAP,
            Self::TAB + shares[i] * Self::TRAVEL,
            h - 2. * Self::GAP,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    Knob(usize),
    Depth(usize, usize),
    Morph(usize),
    SceneDepth(usize, usize),
    Fade,
    Macro(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    Inputs,
    Back,
    InputLinks(usize, bool),
    Page(Page),
    Theme,
    History(bool),
    Voicing(Option<crate::performance::Mode>),
    Priority,
    GlideMode,
    KeepPatchTails,
    GlideCurve,
    Zone,
    Takeover,
    Range,
    AmpMode,
    TouchPersist,
    ExpressiveSetup,
    BodyPlace,
    GestureMode,
    GestureRecipe,
    GestureDriver,
    GestureCombine,
    GestureRise,
    GesturePersist,
    GestureBar(usize),
    Scale(bool),
    Preset(usize),
    Fav(usize),
    PresetBank,
    NewBank,
    FilterTag(usize),
    FilterFav,
    FilterAll,
    FilterMode,
    EditPresetTags,
    LoadPart(usize),
    LoadAll,
    Search,
    ClearSearch,
    SaveDirect,
    ImportPreset,
    Refresh,
    Eco,
    ShapePreset(usize),
    EqToggle,
    VocToggle,
    RackSlot(usize),
    InputAction(InputControl),
    CaptureLive(usize),
    OscInputBus(usize),
    OscNoiseColor(usize, usize),
    Retrigger(usize),
    EnvTarget(usize, usize),
    EnvOp(usize),
    Engine(usize),
    EqPoint(usize),
    Rail(bool),
    EditSource(usize),
    Oscillator(usize),
    Offset(crate::unison::SpreadRow, usize),
    Reveal(Value),
    InspectBack,
    Pin,
    InspectAxis(usize),
    InspectorTiming,
    InspectScene(usize),
    Response(Value),
    Save,
    LibraryOption(LibraryControl),
    Insert(usize),
    Speed(usize),
    Via(Value),
    Silence(Value),
    ActiveFilter,
    GroupMenu,
    MatrixGroup(usize),
    MorphJump,
    Timing,
    TimingValue(Value, u8),
    Delete(Value),
    Import,
    Restore,
    Period,
    Frame(usize),
    DuplicateFrame,
    DeleteFrame,
    OscRate(usize),
    OscBypass(usize),
    NoiseBypass,
    OscModBypass,
    ResonanceBypass,
    Pencil,
    MotionGraph,
    Generator(usize),
    FilterExpand(usize),
    FilterDrivePlace(usize),
    OrbitPad,
    OrbitButton(usize),
    Wavetable(TableTool),
    Curve(usize),
    EnvMarker(usize, bool),
    Lfo(usize, LfoButton),
    Source(usize),
    FinishRouting,
    RouteOption(OptionKey),
    Value(Value),
    Wave(usize),
    Filter(usize),
    Cue(usize),
    Arm(usize),
    Solo(usize),
    Cancel,
    Clear,
    Piano,
    Wheel(usize),
    LinkEnvelopes,
    EnvPoint(usize, usize),
}

pub const INPUTS: Rect = (621., 9., 115., 40.);
const TAB_LEFT: f32 = PRESET.0 + PRESET.2 + 12.;
pub fn tab(i: usize) -> Rect {
    let width = (INPUTS.0 - 8. - TAB_LEFT) / TABS.len() as f32;
    (TAB_LEFT + i as f32 * width, INPUTS.1, width, INPUTS.3)
}
pub fn row(slot: usize) -> Rect {
    (897., 103. + 46. * slot as f32, 236., 44.)
}
pub fn full_arm(slot: usize) -> Rect {
    (1076., row(slot).1 + 6., 57., 32.)
}
pub fn arm(slot: usize) -> Rect {
    let (x, y, _, h) = full_arm(slot);
    (x, y, 27., h)
}
pub fn solo(slot: usize) -> Rect {
    let (x, y, _, h) = full_arm(slot);
    (x + 30., y, 27., h)
}
pub fn morph(slot: usize) -> Rect {
    let (x, y, _, h) = row(slot);
    (x, y, 48., h)
}
pub fn scene_name(slot: usize) -> Rect {
    let (x, y, w, h) = morph(slot);
    let left = x + w + 6.;
    (left, y, arm(slot).0 - left - 5., h)
}

pub const MOTION_SOURCE: Rect = (28., 75., 174., 35.);
const MACRO_STEP: f32 = 63.;
const RANDOM_ROW: f32 = 42.;
pub const RANDOM_PANEL: Rect = (MOD_STRIP.0 + 3., 358., MACRO_WIDTH - 6., 26. + 2. * RANDOM_ROW);

/// Source IDs are stable host IDs. The display order groups related gestures.
pub fn source(s: usize) -> Rect {
    let left = |y, h| (MOD_STRIP.0 + 3., y, MACRO_WIDTH - 6., h);
    let right = |y, h| (SOURCE_X + 5., y, SOURCE_WIDTH - 10., h);
    match s {
        9..=12 => left(102. + (s - 9) as f32 * MACRO_STEP, 19.),
        7 | 8 => left(RANDOM_PANEL.1 + 24. + (s - 7) as f32 * RANDOM_ROW, RANDOM_ROW),
        MAIN_MOD | AUX_MOD => left(471. + (s - MAIN_MOD) as f32 * 25., 25.),
        GAIN_REDUCTION => left(521., 25.),
        VELOCITY | PRESSURE | SLIDE | GLIDE_VELOCITY => {
            let row = [VELOCITY, PRESSURE, SLIDE, GLIDE_VELOCITY]
                .iter()
                .position(|&id| id == s)
                .unwrap();
            left(552. + row as f32 * 24., 24.)
        }
        0 | 1 => right(102. + s as f32 * 34., 34.),
        15 | 16 => right(170. + (s - 15) as f32 * 34., 34.),
        2 | 5 | 6 | ENV4_SOURCE => {
            let j = AMP_SOURCES.iter().position(|&k| k == s).unwrap();
            right(ENV_OPEN.1 + ENV_OPEN.3 + j as f32 * 32., 32.)
        }
        17..=20 => right(410. + 32. * (s - 17) as f32, 32.),
        KEY_SOURCE | STRIKE_SOURCE => right(552. + (s - KEY_SOURCE) as f32 * 30., 30.),
        PITCH_WHEEL | MOD_WHEEL => {
            let (x, y, w, _) = wheel_rect(usize::from(s == MOD_WHEEL));
            (x - 5., y - 20., w + 10., 20.)
        }
        CHORD_SIZE | CHORD_SPAN => (
            WHEEL_PANEL.0 + 108.,
            659. + 31. * (s - CHORD_SIZE) as f32,
            WHEEL_PANEL.2 - 115.,
            28.,
        ),
        _ => unreachable!(),
    }
}
pub fn source_link(s: usize) -> Option<Rect> {
    let (x, y, w, h) = source(s);
    matches!(s, 0..=1 | VELOCITY | 9..=20 | MAIN_MOD | AUX_MOD).then_some((x + w - 20., y, 20., h))
}
pub fn macro_dial(j: usize) -> Rect {
    let (x, y, w, h) = source(9 + j);
    (x + 4., y + h, w - 8., MACRO_STEP - h)
}
pub const MOTION_PANEL: Rect = (16., 64., 858., 588.);
pub const MOTION_AMOUNT: Rect = (35., 598., 820., 41.);
pub const MOTION_KNOBS: Rect = (16., 546., 858., 104.);
pub const GENERATOR_GRAPH: Rect = (36., 128., 818., 446.);
pub fn curve(_j: usize) -> Rect {
    (36., 129., 818., 442.)
}
pub const ENV_OPS: [&str; 2] = ["Add", "Multiply"];
pub const ENV_TARGETS: [&str; AMP_SOURCES.len()] = ["Osc A", "Osc B", "Osc C", "Feed"];
pub const ENV_LINK: Rect = (SOURCE_X + 5., 246., 34., 26.);
pub const ENV_OPEN: Rect = (SOURCE_X + 41., 245., 130., 28.);
pub const ENV_PAGE_LINK: Rect = (216., 75., 38., 30.);
// Keep both preview types in the same column, clear of the LFO chevrons.
pub const MOD_PREVIEW_X: f32 = SOURCE_X + 64.;
pub const MOD_PREVIEW_WIDTH: f32 = MOD_STRIP.0 + MOD_STRIP.2 - 29. - MOD_PREVIEW_X;
pub fn env_strip(row: usize) -> Rect {
    let (_, y, _, h) = source(AMP_SOURCES[row]);
    (MOD_PREVIEW_X, y, MOD_PREVIEW_WIDTH, h)
}

// Keep short stages visible in the read-only thumbnail.
pub fn env_stages(row: usize, k: &[f32; N]) -> [Rect; 4] {
    let (x, y, w, h) = env_strip(row);
    let span = |i: usize| 12. + (w * 0.28 - 12.) * k[ADSR[row] + i].clamp(0., 1.);
    let peak = x + span(0);
    let hold = peak + span(1);
    let release = x + w - span(3);
    let edges = [x, peak, hold, release, x + w];
    std::array::from_fn(|i| (edges[i], y, edges[i + 1] - edges[i], h))
}
pub fn env_plot(row: usize) -> Rect {
    (245., 130. + row as f32 * 131., 262., 102.)
}
pub fn env_handle(row: usize) -> Rect {
    (27., env_plot(row).1, 211., 102.)
}
pub fn amp_label(row: usize, target: crate::modulation::AmpTarget) -> &'static str {
    crate::modulation::AmpTarget::ALL
        .iter()
        .position(|&t| t == target)
        .map_or(SOURCES[AMP_SOURCES[row]], |i| ENV_TARGETS[i])
}
pub fn env_target(row: usize, source: usize) -> Rect {
    let (x, y, ..) = env_handle(row);
    (
        x + 5. + source as f32 * 25.,
        y + 28.,
        if source == 3 { 40. } else { 22. },
        28.,
    )
}
pub fn env_op(row: usize) -> Rect {
    let (x, y, ..) = env_handle(row);
    (x + 126., y + 28., 80., 28.)
}
pub fn env_retrigger(row: usize) -> Rect {
    let (x, y, ..) = env_handle(row);
    (x + 99., y + 66., 107., 28.)
}
pub fn env_index(key: usize) -> Option<usize> {
    ADSR.iter().position(|&a| (a..a + 4).contains(&key))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputControl {
    Channel(usize),
    Feature(usize),
    StereoEnv(usize),
    Trigger(usize),
    GateSource,
    GatePitch,
    AuxSend,
    BodyExcite,
    ScSource,
    ScListen,
    VocRouting,
    VocStereo,
    SpectralMode,
    SpectralSource,
    FreezeRing(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LfoButton {
    Custom,
    Division,
    Mode,
    Key,
    Stereo,
    Reset,
}
pub fn lfo_buttons(_j: usize) -> [(LfoButton, Rect); 6] {
    [
        (LfoButton::Custom, (303., 79., 103., 30.)),
        (LfoButton::Division, (36., 601., 98., 31.)),
        (LfoButton::Mode, (510., 79., 108., 30.)),
        (LfoButton::Key, (626., 79., 104., 30.)),
        (LfoButton::Stereo, (738., 79., 116., 30.)),
        (LfoButton::Reset, (414., 79., 88., 30.)),
    ]
}
pub fn motion_bar(i: usize) -> Rect {
    if (AUDIO..TONE).contains(&i) {
        return (380., 596., 224., 41.);
    }
    if i >= RANDOM {
        let (x, y, w, _) = source(7 + i - RANDOM);
        return (x + 5., y + 18., w - 10., 21.);
    }
    (if i % 2 == 1 { 146. } else { 630. }, 596., 224., 41.)
}
pub const MAPPING: Rect = (288., 599., 103., 33.);
pub const MORPH_JUMP: Rect = (16., 64., 142., 30.);
pub const GROUP_MENU: Rect = (604., 64., 270., 30.);
pub const MATRIX_ROWS: usize = 14;
pub const MATRIX_KEYS: [usize; DESTINATIONS.len()] = DESTINATIONS;
pub const MATRIX_TOTAL: usize = SLOTS.len() + MATRIX_KEYS.len();
pub fn matrix_index(key: usize) -> usize {
    MATRIX_KEYS
        .iter()
        .position(|&k| k == key)
        .expect("visible destination")
}
pub fn sound_group(key: usize) -> usize {
    GROUPS.partition_point(|&(start, _)| start <= key) - 1
}
pub const GROUP_LIST: Rect = (256., 100., 618., 362.);
pub fn group_tab(i: usize) -> Rect {
    const ROWS: usize = GROUPS.len().div_ceil(3);
    let step = (GROUP_LIST.3 - 16.) / ROWS as f32;
    (
        GROUP_LIST.0 + 10. + 202. * (i / ROWS) as f32,
        GROUP_LIST.1 + 8. + step * (i % ROWS) as f32,
        195.,
        step - 2.,
    )
}
pub const SHORT: [&str; SOURCES.len()] = [
    "L1", "L2", "E1", "Vel", "Whl", "E2", "E3", "Hold", "Smth", "M1", "M2", "M3", "M4", "Press.",
    "Sld", "L3", "L4", "E5", "E6", "E7", "E8", "Key", "Strk", "Main", "Aux", "E4",
    "Bnd", "Gld", "Sz", "Sp", "GR",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKey {
    Scope,
    Polarity,
    Bypass,
    Remove,
}
pub const OPTIONS: [(OptionKey, Rect); 4] = [
    (OptionKey::Scope, (399., 599., 120., 33.)),
    (OptionKey::Polarity, (530., 599., 116., 33.)),
    (OptionKey::Bypass, (657., 599., 94., 33.)),
    (OptionKey::Remove, (762., 599., 93., 33.)),
];

pub fn matrix_link(row: usize) -> Rect {
    (24., matrix(row, 0).1, 129., 28.)
}
pub fn matrix(row: usize, s: usize) -> Rect {
    // Keep LFOs and envelopes in rail order while routing by source ID.
    const COLUMN: [usize; SOURCES.len()] = [
        0, 1, 4, 12, 15, 5, 6, 20, 21, 22, 23, 24, 25, 16, 17, 2, 3, 8, 9, 10, 11, 18, 19,
        26, 27, 7, 14, 13, 28, 29, 30,
    ];
    let step = (851. - 155.) / SOURCES.len() as f32;
    (
        155. + COLUMN[s] as f32 * step,
        135. + row as f32 * 32.,
        step - 0.5,
        28.,
    )
}

/// Drawing, hit testing and route overlays all use the same control rectangles.
pub fn position_slider(kind: Kind) -> Rect {
    match kind {
        Kind::Basic => (282., 563., 294., 44.),
        Kind::Noise => noise_osc_field(0),
        Kind::Dsf => dsf_field(0),
        _ => FRAME_POSITION,
    }
}
#[cfg(test)]
pub fn knobs(page: Page, visit: impl FnMut(usize, Rect, &'static str)) {
    knobs_for_view(page, [Kind::Table; 3], ViewState::default(), visit)
}
pub fn knobs_for(page: Page, engines: [Kind; 3], visit: impl FnMut(usize, Rect, &'static str)) {
    knobs_for_view(page, engines, ViewState::default(), visit)
}
pub fn knobs_for_view(
    page: Page,
    engines: [Kind; 3],
    view: ViewState,
    mut visit: impl FnMut(usize, Rect, &'static str),
) {
    fn group(
        visit: &mut impl FnMut(usize, Rect, &'static str),
        r: Rect,
        keys: &[(usize, &'static str)],
    ) {
        let w = (r.2 - 16.) / keys.len() as f32;
        for (i, &(k, name)) in keys.iter().enumerate() {
            visit(k, (r.0 + 8. + i as f32 * w, r.1 + r.3 - 94., w, 90.), name);
        }
    }
    // One geometry for painting, automation gestures and route discovery.
    // A shaper consists of a Drive knob and a two-axis pad.
    let stage = |visit: &mut dyn FnMut(usize, Rect, &'static str),
                 drive: usize,
                 r: Rect,
                 pad: Rect,
                 name| {
        visit(drive, r, name);
        visit(drive + 1, pad, "Curve");
    };
    if page.overview_osc().is_some() {
        for (j, pos) in POSITIONS.into_iter().enumerate() {
            let (x, y, _, h) = osc_column(j);
            // Live inputs keep their bus and Capture row below the header.
            let top = if engines[j].live() {
                let (_, t, _, height) = osc_capture_rect(j);
                t + height + 1.
            } else {
                y + osc_header(j).3 + 4.
            };
            let row = |left, width| (x + left, top, width, y + h - top - 1.);
            // Each caption and its readout belong to the same hit target.
            visit(pos + 4, row(3., 66.), "Level");
            visit(pos + 3, row(70., 82.), "Pan");
            visit(pos + 1, row(153., 89.), "Pitch");
        }
    }
    match page {
        Page::Noise(_) => {
            visit(AUX, NOISE_LEVEL, "Level");
        }
        Page::OscMod(_) => {
            for i in 0..3 {
                stage(
                    &mut visit,
                    DRIVES[i],
                    osc_mod_drive(i),
                    osc_mod_curve(i),
                    "Drive",
                );
            }
        }
        Page::Oscillators(selected) => {
            visit(OSC_SYMMETRY[selected], OSC_SYMMETRY_BAR, "Symmetry");
            visit(OSC_TRACK[selected], OSC_TRACK_BAR, "Tracking");
            let u = stack(selected);
            visit(u, OSC_UNISON_VOICES, "Voices");
            visit(u + 1, OSC_UNISON_DETUNE, "Detune");
            visit(u + 2, OSC_UNISON_SPREAD, "Spread");
            engine_fields(selected, engines[selected], view.cloud[selected], &mut visit);
        }
        Page::Filters => {
            let keys = ["Stereo", "Crossfeed", "Loop drive", "Loop curve", "Loop HP"];
            let fields: [_; 5] = std::array::from_fn(|n| (PATHS + 1 + n, keys[n]));
            let (bx, by, bw, bh) = FILTER_BUS_TRACKS;
            let w = bw / 5.;
            for (i, &(k, name)) in fields.iter().enumerate() {
                visit(k, (bx + i as f32 * w, by, w - 6., bh), name);
            }
        }
        Page::Paths => {
            stage(
                &mut visit,
                MIX,
                (287., 144., 124., 95.),
                (286., 248., 126., 112.),
                "Pre-filter Drive",
            );
        }
        Page::Resonance(_) => {
            for (band, keys) in RESONANCE_BANDS.into_iter().enumerate() {
                for (col, key) in keys.into_iter().enumerate() {
                    visit(key, resonance_cell(band, col), NAMES[key]);
                }
            }
        }
        Page::Unison(j) => {
            for (panel, [level, wave, shift]) in [(LOW_PANEL, LOWER[j]), (HIGH_PANEL, UPPER[j])] {
                // Circular Level knob on the left, bespoke Shift and Wave tracks on the right.
                visit(level, (panel.0 + 8., panel.1 + 28., 84., 94.), "Level");
                visit(shift, (panel.0 + 98., panel.1 + 30., panel.2 - 108., 44.), "Shift");
                visit(wave, (panel.0 + 98., panel.1 + 78., panel.2 - 108., 44.), "Wave");
            }
            let [depth, scatter, _, phase, _, _, rate] = VARIATION[j];
            for (i, &(k, name)) in [
                (depth, "Drift"),
                (rate, "Rate"),
                (scatter, "Scatter"),
                (phase, "Free phase"),
            ]
            .iter()
            .enumerate()
            {
                visit(k, drift_cell(i), name);
            }
            for (row, label) in SPREAD_LABELS.into_iter().enumerate() {
                let target = crate::unison::SpreadRow::Osc {
                    osc: j,
                    row,
                    stack: false,
                };
                visit(target.key(), spread_row(row), label);
            }
        }
        Page::Motion(s) if AMP_SOURCES.contains(&s) => {
            visit(241, ENV_SPREAD_SLIDER, "Amp timing");
            for (row, a) in ADSR.into_iter().enumerate() {
                group(
                    &mut visit,
                    (516., env_plot(row).1, 348., 98.),
                    &[
                        (a, "Attack"),
                        (a + 1, "Decay"),
                        (a + 2, "Sustain"),
                        (a + 3, "Release"),
                    ],
                );
            }
        }
        Page::Motion(s @ 9..=10) => {
            let keys: [_; 7] = std::array::from_fn(|j| {
                let i = MATH + (s - 9) * 7 + j;
                (i, NAMES[i])
            });
            group(&mut visit, MOTION_KNOBS, &keys);
        }
        Page::Matrix
        | Page::Effects
        | Page::Library
        | Page::Motion(_)
        | Page::Active => {}
    }
}

#[cfg(test)]
pub fn hit(page: Page, armed: Option<usize>, x: f32, y: f32) -> Option<Hit> {
    hit_for_view(page, [Kind::Table; 3], ViewState::default(), armed, x, y)
}
pub fn hit_for(
    page: Page,
    engines: [Kind; 3],
    armed: Option<usize>,
    x: f32,
    y: f32,
) -> Option<Hit> {
    hit_for_view(page, engines, ViewState::default(), armed, x, y)
}
pub fn hit_for_view(
    page: Page,
    engines: [Kind; 3],
    view: ViewState,
    armed: Option<usize>,
    x: f32,
    y: f32,
) -> Option<Hit> {
    let over = |r| point_in_rect(x, y, r);
    for (i, (p, _)) in TABS.into_iter().enumerate() {
        if over(tab(i)) {
            return Some(Hit::Page(p));
        }
    }
    for (r, h) in [
        (INPUTS, Hit::Inputs),
        (THEME, Hit::Theme),
        (ECO, Hit::Eco),
        (SETTINGS_COG, Hit::Page(Page::Library)),
        (UNDO, Hit::History(false)),
        (REDO, Hit::History(true)),
        (PRESET, Hit::Page(Page::Library)),
        (OUTPUT, Hit::Value(Value::Knob(OUT))),
        (KEYS, Hit::Piano),
        (wheel_rect(0), Hit::Wheel(0)),
        (wheel_rect(1), Hit::Wheel(1)),
        (FADE, Hit::Value(Value::Fade)),
        (ROUTING, Hit::FinishRouting),
    ] {
        if over(r) {
            return Some(h);
        }
    }
    if armed.is_some() {
        if over(CANCEL) {
            return Some(Hit::Cancel);
        }
        if over(CLEAR) {
            return Some(Hit::Clear);
        }
    }
    if over(LIVE_BUTTON) && armed.is_none() {
        return Some(Hit::Cue(LIVE));
    }
    if over(ORBIT_HIT) {
        return Some(Hit::OrbitPad);
    }
    for i in [0, 1, 6, 4, 5, 2] {
        if over(panel_button(i)) {
            return Some(Hit::OrbitButton(i));
        }
    }
    for i in 0..SLOTS.len() {
        if over(arm(i)) || (armed == Some(i) && over(full_arm(i))) {
            return Some(Hit::Arm(i));
        }
        if over(solo(i)) && armed.is_none() {
            return Some(Hit::Solo(i));
        }
        if over(morph(i)) {
            return Some(Hit::Value(Value::Morph(i)));
        }
        if over(row(i)) {
            return Some(Hit::Cue(i + FIRST));
        }
    }
    if page == Page::Library && over(MOD_STRIP) {
        for (r, h) in [
            (FILTER_MODE, Hit::FilterMode),
            (FILTER_ALL, Hit::FilterAll),
            (FILTER_FAV, Hit::FilterFav),
            (EDIT_PRESET_TAGS, Hit::EditPresetTags),
            (LOAD_ALL_CHIP, Hit::LoadAll),
            (KEEP_PATCH_TAILS, Hit::KeepPatchTails),
            (NEW_BANK, Hit::NewBank),
            (IMPORT_PRESET, Hit::ImportPreset),
            (REFRESH, Hit::Refresh),
        ] {
            if over(r) {
                return Some(h);
            }
        }
        if let Some(i) = (0..crate::program::TAGS.len()).find(|&i| over(filter_tag_chip(i))) {
            return Some(Hit::FilterTag(i));
        }
        return (0..LOAD_PARTS.len())
            .find(|&i| over(load_part_chip(i)))
            .map(Hit::LoadPart);
    }
    for open in [false, true] {
        if over(rail_tab(open)) {
            return Some(Hit::Rail(open));
        }
    }
    for (r, page, _) in ROUTE_LINKS {
        if over(r) {
            return Some(Hit::Page(page));
        }
    }
    for k in RANDOM..=RANDOM + 1 {
        if over(motion_bar(k)) {
            return Some(Hit::Value(Value::Knob(k)));
        }
    }
    for j in 0..4 {
        if over(macro_dial(j)) {
            return Some(Hit::Value(Value::Macro(j)));
        }
    }
    if over(ENV_LINK) || over(ENV_OPEN) {
        return Some(Hit::EditSource(2));
    }
    for s in 0..SOURCES.len() {
        if source_link(s).is_some_and(over) {
            return Some(Hit::EditSource(s));
        }
        if over(source(s)) {
            return Some(Hit::Source(s));
        }
    }
    if let Some(osc) = page.overview_osc() {
        if let Some(active) = page.detail() {
            for detail in DETAILS {
                if detail != active && over(detail.rect(active)) {
                    return Some(Hit::Page(detail.page(osc)));
                }
            }
        }
        for (tab, page, toggle) in [
            (NOISE_TAB, Page::Noise(osc), Hit::NoiseBypass),
            (OSC_MOD_TAB, Page::OscMod(osc), Hit::OscModBypass),
            (RESONANCE_TAB, Page::Resonance(osc), Hit::ResonanceBypass),
        ] {
            if over(tab) {
                return Some(if over(power_rect(tab)) { toggle } else { Hit::Page(page) });
            }
        }
        for (j, kind) in engines.into_iter().enumerate() {
            if over(osc_bypass(j)) {
                return Some(Hit::OscBypass(j));
            }
            if over(osc_engine(j)) {
                return Some(Hit::Engine(j));
            }
            if kind.live() {
                if over(osc_input_rect(j)) {
                    return Some(Hit::OscInputBus(j));
                }
                if over(osc_capture_rect(j)) {
                    return Some(Hit::CaptureLive(j));
                }
            }
        }
    }
    if let Page::Unison(j) = page {
        for stack in [false, true] {
            for row in 0..3 {
                let r = offset_grid(row, stack);
                if over(r) {
                    let v = (((x - r.0) * 16. / r.2) as usize).min(15);
                    return Some(Hit::Offset(
                        crate::unison::SpreadRow::Osc { osc: j, row, stack },
                        v,
                    ));
                }
            }
        }
    }
    let mut result = None;
    knobs_for_view(page, engines, view, |k, r, _| {
        if over(r) {
            result = Some(Hit::Value(Value::Knob(k)));
        }
    });
    if result.is_some() {
        return result;
    }
    // The rest of each overview card selects the engine. Controls win first.
    if page.overview_osc().is_some() {
        if let Some(j) = (0..3).find(|&j| over(osc_column(j))) {
            return Some(Hit::Page(page.select_osc(j)));
        }
    }
    match page {
        Page::Noise(osc) => {
            if over(NOISE_SOURCE) {
                return Some(Hit::InputAction(InputControl::AuxSend));
            }
            if over(NOISE_MATRIX) {
                return Some(Hit::Page(Page::OscMod(osc)));
            }
            if let Some((key, _)) = noise_bars().find(|&(_, r)| over(r)) {
                return Some(Hit::Value(Value::Knob(key)));
            }
        }
        Page::Resonance(_) => {
            if over(BODY_PLACE) {
                return Some(Hit::BodyPlace);
            }
        }
        Page::Filters | Page::Paths | Page::Unison(_) | Page::OscMod(_) => {
            if matches!(page, Page::Filters) {
                let exp = view.expanded_filter;
                if over(FILTER_BLEND) {
                    return Some(Hit::Value(Value::Knob(BLEND_X)));
                }
                filter_bars_view(exp, |k, r, _| {
                    if over(r) {
                        result = Some(Hit::Value(Value::Knob(k)));
                    }
                });
                if result.is_some() {
                    return result;
                }
                if over(filter_spread_grid(exp)) {
                    let r = filter_spread_grid(exp);
                    let v = (((x - r.0) * 16. / r.2) as usize).min(15);
                    return Some(Hit::Offset(
                        crate::unison::SpreadRow::FilterCutoff(exp),
                        v,
                    ));
                }
                if over(filter_drive_place(exp)) {
                    return Some(Hit::FilterDrivePlace(exp));
                }
                if over(filter_response_pad(exp)) {
                    return Some(Hit::Value(Value::Knob(FILTER_KEYS[exp] + 2)));
                }
                if over(filter_plot(exp, exp)) {
                    return Some(Hit::Filter(exp));
                }
                if over(core_pad(exp, exp)) {
                    return Some(Hit::Value(Value::Knob(core_axes(exp)[0])));
                }
                for (n, key) in core_corners(exp).into_iter().enumerate() {
                    if over(core_rect(exp, n, exp)) {
                        return Some(Hit::Value(Value::Knob(key)));
                    }
                }
                for j in 0..FILTERS {
                    if j != exp && over(filter_row(j, exp)) {
                        return Some(Hit::FilterExpand(j));
                    }
                }
            }
            if page == Page::Paths {
                if over(feed_level()) {
                    return Some(Hit::Value(Value::Knob(AUX)));
                }
                for j in 0..3 {
                    if over(path_preview(j)) {
                        return Some(Hit::Oscillator(j));
                    }
                }
                if (0..FILTERS).any(|j| over(path_filter(j))) || over(PATH_SERIAL) {
                    return Some(Hit::Page(Page::Filters));
                }
            }
            if let Page::OscMod(osc) = page {
                if over(noise_link()) {
                    return Some(Hit::Page(Page::Noise(osc)));
                }
                if let Some(key) = matrix_controls().find(|&k| over(network_cell(k))) {
                    return Some(Hit::Value(Value::Knob(key)));
                }
                path_controls(|key, r| {
                    if over(r) {
                        result = Some(Hit::Value(Value::Knob(key)));
                    }
                });
                return result;
            }
        }
        Page::Motion(s) => {
            if AMP_SOURCES.contains(&s) {
                if over(ENV_PAGE_LINK) {
                    return Some(Hit::LinkEnvelopes);
                }
                if over(ENV_MODE) {
                    return Some(Hit::AmpMode);
                }
                if over(ENV_SPREAD_GRID) {
                    let r = ENV_SPREAD_GRID;
                    let v = (((x - r.0) * 16. / r.2) as usize).min(15);
                    return Some(Hit::Offset(crate::unison::SpreadRow::AmpTiming, v));
                }
                for row in 0..ADSR.len() {
                    if let Some(source) = (0..4).find(|&i| over(env_target(row, i))) {
                        return Some(Hit::EnvTarget(row, source));
                    }
                    if over(env_op(row)) {
                        return Some(Hit::EnvOp(row));
                    }
                    if over(env_retrigger(row)) {
                        return Some(Hit::Retrigger(row));
                    }
                }
                return AMP_SOURCES
                    .into_iter()
                    .enumerate()
                    .find(|&(row, _)| over(env_plot(row)) || over(env_handle(row)))
                    .map(|(_, src)| Hit::Source(src));
            }
            if over(MOTION_SOURCE) {
                return Some(Hit::Source(s));
            }
            match s {
                0 | 1 | 15..=20 => {
                    let j = if s < 2 { s } else { s - 13 };
                    let (x, y, w, h) = curve(j);
                    if over((x - 8., y - 8., w + 16., h + 16.)) {
                        return Some(Hit::Curve(j));
                    }
                    if j < 2 {
                        for (b, r) in lfo_buttons(j) {
                            if over(r) {
                                return Some(Hit::Lfo(j, b));
                            }
                        }
                        for k in [RATE_1 + j * 2, AUDIO + j, RATE_1 + j * 2 + 1] {
                            if over(motion_bar(k)) {
                                return Some(Hit::Value(Value::Knob(k)));
                            }
                        }
                    } else {
                        if over(speed_bar(j)) {
                            return Some(Hit::Speed(j));
                        }
                        for (b, r) in shape_buttons(j) {
                            if over(r) {
                                return Some(Hit::Lfo(j, b));
                            }
                        }
                    }
                }
                7 | 8 if over(MOTION_AMOUNT) => {
                    return Some(Hit::Value(Value::Knob(RANDOM + s - 7)))
                }
                9..=12 if over(macro_amount(s)) => return Some(Hit::Value(Value::Macro(s - 9))),
                11 | 12 => {
                    for i in 2..=4 {
                        if over(gen_button(i)) {
                            return Some(Hit::Generator(i));
                        }
                    }
                    if over(GENERATOR_GRAPH) {
                        return Some(Hit::MotionGraph);
                    }
                }
                VELOCITY | PRESSURE | SLIDE if over(GESTURE_MODE_BTN) => {
                    return Some(Hit::GestureMode);
                }
                _ => (),
            }
        }
        Page::Oscillators(osc) => {
            if over(OSC_RATE_BTN) {
                return Some(Hit::OscRate(osc));
            }
            if over(OSC_RETRIGGER) {
                return Some(Hit::Retrigger(osc));
            }
            let kind = engines[osc];
            if kind == Kind::Noise {
                if let Some(color_idx) = (0..4).find(|&i| over(noise_color_pill(i))) {
                    return Some(Hit::OscNoiseColor(osc, color_idx));
                }
            }
            if kind.file() || kind == Kind::Table {
                if over(file_action(kind, IMPORT)) {
                    return Some(Hit::Import);
                }
                if over(file_action(kind, RESTORE)) {
                    return Some(Hit::Restore);
                }
            }
            if kind == Kind::Resynthesis && over(SCAN_PLOT) {
                return Some(Hit::Wave(scan(osc) + 1));
            }
            if kind == Kind::Table {
                if over(PERIOD) {
                    return Some(Hit::Period);
                }
                for (tool, r) in TABLE_TOOLS {
                    if over(r) {
                        return Some(Hit::Wavetable(tool));
                    }
                }
                if over(DRAWING) {
                    return Some(Hit::Pencil);
                }
                if over(FRAME_POSITION) {
                    return Some(Hit::Wave(POSITIONS[osc]));
                }
            }
        }
        Page::Active | Page::Matrix => (),
        Page::Library => {
            for option in [
                LibraryControl::Target,
                LibraryControl::Learn,
                LibraryControl::Clear,
            ] {
                if over(library_option(option)) {
                    return Some(Hit::LibraryOption(option));
                }
            }
            for (r, mode) in VOICING {
                if over(r) {
                    return Some(Hit::Voicing(mode));
                }
            }
            for (r, h) in [
                (GLIDE_BAR, Hit::Value(Value::Knob(GLIDE))),
                (PRIORITY, Hit::Priority),
                (GLIDE_MODE, Hit::GlideMode),
                (GLIDE_CURVE, Hit::GlideCurve),
                (ZONE, Hit::Zone),
                (TAKEOVER, Hit::Takeover),
                (RANGE, Hit::Range),
                (SETTINGS_AMP_MODE, Hit::AmpMode),
                (SETTINGS_TOUCH_PERSIST, Hit::TouchPersist),
                (EXPRESSIVE_SETUP, Hit::ExpressiveSetup),
                (SCALE, Hit::Scale(true)),
                (EQUAL, Hit::Scale(false)),
            ] {
                if over(r) {
                    return Some(h);
                }
            }
            if over(SEARCH_CLEAR) {
                return Some(Hit::ClearSearch);
            }
            if over(SEARCH_BOX) {
                return Some(Hit::Search);
            }
            for (r, h) in [
                (BANK_SELECTOR, Hit::PresetBank),
                (SAVE_DIRECT, Hit::SaveDirect),
                (SAVE, Hit::Save),
            ] {
                if over(r) {
                    return Some(h);
                }
            }
            for i in 0..PRESET_ROWS {
                if over(fav_rect(i)) {
                    return Some(Hit::Fav(i));
                }
                if over(preset_row(i)) {
                    return Some(Hit::Preset(i));
                }
            }
        }
        Page::Effects => {
            if over(TRANSFER) {
                return Some(Hit::Value(Value::Knob(knot(x))));
            }
            if let Some(i) = (0..SHAPE_PRESETS.len()).find(|&i| over(shape_preset(i))) {
                return Some(Hit::ShapePreset(i));
            }
        }
    }
    None
}

pub const WAVE_PAD: Rect = (601.0, 298.0, 218.0, 218.0);
pub const OSC_DETAIL: Rect = (268.0, 64.0, 606.0, 588.0);
pub const OSC_RATE_BTN: Rect = (282.0, 88.0, 122.0, 26.0);
pub const OSC_RETRIGGER: Rect = (282.0, 134.0, 122.0, 26.0);
pub const OSC_SYMMETRY_BAR: Rect = (423.0, 77.0, 144.0, 38.0);
pub const OSC_TRACK_BAR: Rect = (423.0, 128.0, 144.0, 38.0);
pub const OSC_UNISON_VOICES: Rect = (586.0, 72.0, 244.0, 48.0);
pub const OSC_UNISON_DETUNE: Rect = (586.0, 124.0, 118.0, 48.0);
pub const OSC_UNISON_SPREAD: Rect = (712.0, 124.0, 118.0, 48.0);
pub const ENGINE_PANEL: Rect = (273.0, 183.0, 565.0, 463.0);
pub const IMPORT: Rect = (404.0, 530.0, 80.0, 30.0);
pub const RESTORE: Rect = (490.0, 530.0, 70.0, 30.0);
pub const FRAME_STRIP: Rect = (282.0, 409.0, 548.0, 56.0);
pub const FRAME_POSITION: Rect = (282.0, 467.0, 548.0, 28.0);
pub const FRAME_ACTIONS: [Hit; 4] = [
    Hit::Wavetable(TableTool::Copy),
    Hit::Wavetable(TableTool::Paste),
    Hit::DuplicateFrame,
    Hit::DeleteFrame,
];
pub fn frame_actions(index: usize, count: usize) -> [(Hit, Rect); 4] {
    let (x, y, w, _) = FRAME_STRIP;
    let mid = x + w * (index as f32 + 0.5) / count as f32;
    let left = (mid - 48.).clamp(x, x + w - 96.);
    std::array::from_fn(|i| (FRAME_ACTIONS[i], (left + 24. * i as f32, y - 21., 24., 24.)))
}
pub const PERIOD: Rect = (282.0, 530.0, 116.0, 30.0);
pub const PERIODS: [usize; 5] = [2048, 1024, 512, 256, 0];
pub const DRAWING: Rect = (282.0, 219.0, 548.0, 181.0);

pub const SAMPLE_WAVE: Rect = (282.0, 247.0, 548.0, 186.0);
pub const SAMPLE_WAVE_TALL: Rect = (282.0, 247.0, 548.0, 276.0);
pub fn sample_wave_rect(cloud_open: bool) -> Rect {
    if cloud_open {
        SAMPLE_WAVE
    } else {
        SAMPLE_WAVE_TALL
    }
}
pub const SAMPLE_TRIM_IN: Rect = (448.0, 193.0, 92.0, 28.0);
pub const SAMPLE_TRIM_OUT: Rect = (546.0, 193.0, 92.0, 28.0);
pub fn noise_color_pill(i: usize) -> Rect {
    let w = (548. - 18.) / 4.;
    (282. + i as f32 * (w + 6.), 226., w, 28.)
}
pub const NOISE_OSC_PLOT: Rect = (282.0, 266.0, 548.0, 256.0);
pub fn noise_osc_field(col: usize) -> Rect {
    let w = (548. - 24.) / 3.;
    (282. + col as f32 * (w + 12.), 538., w, 92.)
}
fn dsf_field(column: usize) -> Rect {
    (282. + 188. * column as f32, 576., 172., 62.)
}
pub fn sampler_cloud_cell(n: usize) -> Rect {
    let col = n % 4;
    let row = n / 4;
    let w = (548. - 30.) / 4.;
    (282. + col as f32 * (w + 10.), 446. + row as f32 * 66., w, 58.)
}
pub fn sampler_simple_cell(is_cloud: bool) -> Rect {
    if is_cloud {
        (466., 540., 364., 90.)
    } else {
        (282., 540., 172., 90.)
    }
}
pub fn spectral_cell(n: usize) -> Rect {
    if n < 4 {
        let w = (548. - 30.) / 4.;
        (282. + n as f32 * (w + 10.), 494., w, 66.)
    } else {
        let w = (548. - 20.) / 3.;
        (282. + (n - 4) as f32 * (w + 10.), 572., w, 66.)
    }
}
pub fn live_cloud_cell(n: usize) -> Rect {
    let col = n % 5;
    let row = n / 5;
    let w = (548. - 32.) / 5.;
    (282. + col as f32 * (w + 8.), 448. + row as f32 * 96., w, 84.)
}

// Engine controls belong to the selected tab.
fn engine_fields(
    j: usize,
    kind: Kind,
    cloud_open: bool,
    visit: &mut dyn FnMut(usize, Rect, &'static str),
) {
    let u = stack(j);
    match kind {
        Kind::Basic => {
            visit(WAVE_X[j], WAVE_PAD, "Wave mix");
            visit(POSITIONS[j], position_slider(kind), "Pulse width");
        }
        Kind::Noise => {
            visit(POSITIONS[j], noise_osc_field(0), "Color tilt");
            visit(u + 3, noise_osc_field(1), "Stereo width");
            visit(u + 4, noise_osc_field(2), "Density");
        }
        Kind::Table => {
            visit(u + 3, TABLE_FIELDS[0], "Spectral");
            visit(u + 4, TABLE_FIELDS[1], "Phase warp");
        }
        Kind::Dsf => {
            visit(POSITIONS[j], position_slider(kind), "Brightness");
            visit(u + 3, dsf_field(1), "Ratio");
            visit(u + 4, dsf_field(2), "Tilt");
        }
        Kind::Sample => {
            visit(trim(j), SAMPLE_TRIM_IN, "In");
            visit(trim(j) + 1, SAMPLE_TRIM_OUT, "Out");
            if cloud_open {
                let keys = [
                    (PLAYBACK + j, "Playback"),
                    (grain(j), "Cloud"),
                    (grain(j) + 1, "Position"),
                    (grain(j) + 2, "Size"),
                    (grain(j) + 3, "Density"),
                    (grain(j) + 4, "Scatter"),
                    (grain(j) + 5, "Detune"),
                    (grain(j) + 6, "Width"),
                    (grain(j) + 7, "Reverse"),
                    (grain(j) + 8, "Window"),
                    (grain(j) + 9, "Freeze"),
                    (grain(j) + 10, "Grain pitch"),
                ];
                for (n, (key, label)) in keys.into_iter().enumerate() {
                    visit(key, sampler_cloud_cell(n), label);
                }
            } else {
                visit(PLAYBACK + j, sampler_simple_cell(false), "Playback");
                visit(grain(j), sampler_simple_cell(true), "Cloud");
            }
        }
        Kind::LiveCloud => {
            for n in 0..10 {
                let key = grain(j) + 1 + n;
                let label = if n == 0 {
                    "Lookback"
                } else {
                    ENGINE_LABELS[engine_control(key).unwrap().1]
                };
                visit(key, live_cloud_cell(n), label);
            }
        }
        Kind::Additive => {
            let start = additive(j);
            for n in 0..7 {
                let key = start + n;
                visit(key, spectral_cell(n), ENGINE_LABELS[engine_control(key).unwrap().1]);
            }
        }
        Kind::Resynthesis => {
            let start = scan(j);
            for n in 0..7 {
                let key = start + n;
                visit(key, spectral_cell(n), ENGINE_LABELS[engine_control(key).unwrap().1]);
            }
        }
        Kind::LiveIn => (),
    }
}

pub fn file_action(kind: Kind, r: Rect) -> Rect {
    if kind == Kind::Table {
        r
    } else if r == IMPORT {
        (648., 193., 91., 30.)
    } else {
        (746., 193., 84., 30.)
    }
}
pub const SHAPER_PANEL: Rect = (16., 104., 840., 466.);
pub const TRANSFER: Rect = (46., 159., 780., 387.);
pub const SHAPE_PRESETS: [&str; 5] = ["Linear", "Soft clip", "Hard clip", "Fold", "Rectify"];
pub fn shape_preset(i: usize) -> Rect {
    (379. + i as f32 * 91., 116., 86., 28.)
}
pub fn shape_points(i: usize) -> [f32; 9] {
    std::array::from_fn(|j| {
        let x = j as f32 * 0.25 - 1.;
        let y = match i {
            1 => (2. * x).tanh() / 2f32.tanh(),
            2 => (2. * x).clamp(-1., 1.),
            3 => 1. - ((2. * x + 1.).rem_euclid(4.) - 2.).abs(),
            4 => x.abs(),
            _ => x,
        };
        0.5 + 0.5 * y
    })
}
pub const BODY_PLACE: Rect = (659.0, 82.0, 195.0, 31.0);
pub const BODY_GRAPH: Rect = (287.0, 126.0, 566.0, 152.0);
pub const RESONANCE_BAND_TITLES: [&str; 3] = ["Exciter", "Body", "Decay & Output"];
pub const RESONANCE_BANDS: [[usize; 4]; 3] = [
    [225, 226, 237, 227],
    [231, 233, 236, 235],
    [228, 229, 232, 224],
];
pub fn resonance_band_y(band: usize) -> f32 {
    292. + band as f32 * 114.
}
pub fn resonance_cell(band: usize, col: usize) -> Rect {
    let w = (566. - 30.) / 4.;
    (
        287. + col as f32 * (w + 10.),
        resonance_band_y(band) + 22.,
        w,
        82.,
    )
}
pub const ENV_SPREAD_SLIDER: Rect = (274., 74., 160., 32.);
pub const ENV_SPREAD_GRID: Rect = (444., 74., 246., 32.);
pub const ENV_MODE: Rect = (706., 75., 150., 30.);
pub const SETTINGS_AMP_MODE: Rect = (546., 292., 154., 26.);
pub const SETTINGS_TOUCH_PERSIST: Rect = (706., 292., 154., 26.);
pub const EXPRESSIVE_SETUP: Rect = (706., 228., 154., 26.);
pub const GESTURE_MODE_BTN: Rect = (280., 79., 132., 30.);
pub const GESTURE_RECIPE_BTN: Rect = (422., 79., 192., 30.);
pub const GESTURE_FORMULA_BTN: Rect = (422., 79., 432., 30.);
pub const GESTURE_GRAPH: Rect = (36., 128., 818., 340.);
pub const GESTURE_DRIVER_BTN: Rect = (36., 484., 403., 32.);
pub const GESTURE_COMBINE_BTN: Rect = (451., 484., 403., 32.);
pub const GESTURE_RISE_BTN: Rect = (36., 594., 403., 32.);
pub const GESTURE_PERSIST_BTN: Rect = (451., 594., 403., 32.);
pub const GESTURE_BAR_0: Rect = (36., 530., 262., 42.);
pub const GESTURE_BAR_1: Rect = (314., 530., 262., 42.);
pub const GESTURE_BAR_2: Rect = (592., 530., 262., 42.);
pub const FORMULA_CHIPS: [&str; 13] = [
    "z", "dz", "s", "key", "gate", "v", "l1", "e1", "glide", "bend", "size", "span", "gr",
];
pub fn formula_chip(i: usize) -> Rect {
    (36. + i as f32 * 56., 114., 50., 24.)
}
pub fn knot(x: f32) -> usize {
    SHAPE + crate::studio::pick((x - TRANSFER.0) / TRANSFER.2, 9)
}
pub fn osc_column(j: usize) -> Rect {
    (16., 64. + 156. * j as f32, 246., 136.)
}
pub fn osc_header(j: usize) -> Rect {
    let (x, y, w, _) = osc_column(j);
    (x, y, w, 39.)
}
pub fn osc_bypass(j: usize) -> Rect {
    power_rect(osc_header(j))
}
pub fn power_rect((x, y, _, h): Rect) -> Rect {
    (x + 5., y + (h * 0.5).round() - 13., 24., 26.)
}
pub fn osc_engine(j: usize) -> Rect {
    let (x, y, ..) = osc_header(j);
    (x + 75., y + 6., 90., 28.)
}
pub fn osc_wave(j: usize) -> Rect {
    let (x, y, w, _) = osc_header(j);
    let (left, _, width, _) = osc_engine(j);
    let start = left + width + 5.;
    (start, y + 6., x + w - 7. - start, 28.)
}
pub fn osc_control_y((_, y, _, h): Rect) -> f32 {
    y + (h - 16.) * 0.5
}
pub fn frame_index(x: f32, count: usize) -> usize {
    (((x - FRAME_STRIP.0) / FRAME_STRIP.2 * count as f32) as usize).min(count - 1)
}
// The first and last frame centers are the endpoints for playback.
pub fn frame_span(count: usize) -> (f32, f32) {
    let step = FRAME_POSITION.2 / count as f32;
    (FRAME_POSITION.0 + step * 0.5, FRAME_POSITION.2 - step)
}

pub const FILTER_BUS: Rect = (16., 541., 858., 111.);
pub const FILTER_BLEND: Rect = (218., 548., 136., 98.);
pub const ORDER_MENU: Rect = (28., 549., 180., 26.);
pub const FILTER_BUS_TRACKS: Rect = (368., 552., 496., 90.);
pub fn filter_row(j: usize, expanded: usize) -> Rect {
    let mut y = 64.;
    for i in 0..j {
        y += if i == expanded { 334. } else { 61. } + 7.;
    }
    let h = if j == expanded { 334. } else { 61. };
    (16., y, 858., h)
}
pub fn filter_plot(j: usize, expanded: usize) -> Rect {
    let (_, y, _, _) = filter_row(j, expanded);
    if j == expanded {
        (28., y + 44., 424., 180.)
    } else {
        (114., y + 8., 120., 45.)
    }
}
pub fn filter_mod_overlay(j: usize, expanded: usize, is_res: bool) -> Rect {
    let (gx, gy, gw, gh) = filter_plot(j, expanded);
    let h = 34.;
    let top = gy + gh - (if is_res { h + 6. } else { h * 2. + 12. });
    (gx + 10., top, gw - 20., h)
}
pub fn filter_response_pad(j: usize) -> Rect {
    let (_, y, _, _) = filter_row(j, j);
    (28., y + 232., 154., 92.)
}
pub fn filter_sends(j: usize, expanded: usize) -> Rect {
    let (_, y, _, _) = filter_row(j, expanded);
    if j == expanded {
        (114., y + 8., 338., 28.)
    } else {
        (244., y + 16., 304., 28.)
    }
}
pub fn filter_spread_bar(j: usize) -> Rect {
    let (_, y, _, _) = filter_row(j, j);
    (476., y + 8., 154., 28.)
}
pub fn filter_spread_grid(j: usize) -> Rect {
    let (_, y, _, _) = filter_row(j, j);
    (638., y + 8., 222., 28.)
}
pub fn filter_drive_place(j: usize) -> Rect {
    let (_, y, _, _) = filter_row(j, j);
    (770., y + 196., 90., 30.)
}
pub fn filter_expand_btn(j: usize, expanded: usize) -> Rect {
    let (_, y, _, h) = filter_row(j, expanded);
    (776., y + (h - 28.) * 0.5, 84., 28.)
}
pub fn is_send(k: usize) -> bool {
    (SEND..FX).contains(&k) || (SEND3..CHAIN_ORDER).contains(&k)
}
/// Visit interactive filter controls for the current expanded filter plus all sends and bus controls.
pub fn filter_bars_view(expanded: usize, mut visit: impl FnMut(usize, Rect, &'static str)) {
    for j in 0..FILTERS {
        let (left, top, width, height) = filter_sends(j, expanded);
        let narrow = ((width - 110.) / 3.).floor();
        for (i, label) in ["A", "B", "C", "Feed"].into_iter().enumerate() {
            let x = left + narrow * i as f32;
            let w = if i == 3 { width - narrow * 3. } else { narrow - 4. };
            visit(FILTER_SENDS[j] + i, (x, top, w, height), label);
        }
    }
    let j = expanded;
    let y = filter_row(j, j).1;
    visit(FILTER_TRACKS[j], (192., y + 240., 124., 78.), "Tracking");
    visit(FILTER_MIX[j], (324., y + 240., 128., 78.), "Mix");
    visit(FILTER_SPREAD[j], filter_spread_bar(j), "Spread");
    let t = FILTER_TONES[j];
    visit(t + 2, (476., y + 178., 156., 66.), "Drive");
    visit(t + 3, (640., y + 188., 122., 46.), "Shape");
    visit(t + 4, (476., y + 252., 122., 72.), "Return");
    visit(t + 5, (606., y + 252., 122., 72.), "Damp");
    visit(t + 6, (736., y + 252., 124., 72.), "Delay");

    visit(CHAIN_ORDER, ORDER_MENU, "Order");
    visit(SERIES, (28., 582., 88., 62.), "F1 → F2");
    visit(PATHS, (122., 582., 88., 62.), "F2 → F3");
}

pub const RACK_VISIBLE: usize = 7;
const RACK_STEP: f32 = 79.;
pub const RACK_TRACK: Rect = (861., 104., 13., 548.);
pub const EQ_TOGGLE: Rect = (16., 64., 90., 28.);
pub const VOC_TOGGLE: Rect = (110., 64., 96., 28.);
pub fn insert_row(vis_slot: usize) -> Rect {
    (16., RACK_TRACK.1 + vis_slot as f32 * RACK_STEP, 840., 73.)
}
pub fn insert_control(vis_slot: usize, column: usize) -> Rect {
    let y = insert_row(vis_slot).1 + 7.;
    if column == crate::effects::POWER {
        (41., y + 14., 30., 30.)
    } else {
        // Keep Mix anchored at the right and use the spare room as a gutter.
        let x = if column == 5 { 756. } else { 286. + column as f32 * 91. };
        (x, y + 3., 88., 52.)
    }
}
// Drag state and drop targets always use absolute slots.
// Only card geometry uses rows relative to the current scroll position.
pub fn insert_slot(first: usize, x: f32, y: f32) -> Option<usize> {
    let (left, top, width, height) = insert_row(0);
    let span = insert_row(RACK_VISIBLE - 1).1 - top + height;
    if !point_in_rect(x, y, (left, top - 1., width, span + 2.)) {
        return None;
    }
    let half_gap = (RACK_STEP - height) * 0.5;
    let vis = (((y - top + half_gap) / RACK_STEP) as usize).min(RACK_VISIBLE - 1);
    (first + vis < UNITS).then_some(first + vis)
}
pub fn insert_hit(order: crate::effects::Order, first: usize, x: f32, y: f32) -> Option<Hit> {
    let slot = insert_slot(first, x, y)?;
    let vis = slot - first;
    let u = order.ids()[slot];
    if u == crate::effects::SHAPER && point_in_rect(x, y, eq_link(vis)) {
        return Some(Hit::RackSlot(slot));
    }
    if u == crate::effects::EQ && point_in_rect(x, y, eq_link(vis)) {
        return Some(Hit::EqToggle);
    }
    if u == crate::effects::VOCODER && point_in_rect(x, y, eq_link(vis)) {
        return Some(Hit::VocToggle);
    }
    if u == crate::effects::SC_COMP && point_in_rect(x, y, rack_mode_chip(vis)) {
        return Some(Hit::InputAction(InputControl::ScSource));
    }
    if u == crate::effects::SC_COMP && point_in_rect(x, y, rack_listen(vis)) {
        return Some(Hit::InputAction(InputControl::ScListen));
    }
    if u == crate::effects::SPECTRAL && point_in_rect(x, y, rack_mode_chip(vis)) {
        return Some(Hit::InputAction(InputControl::SpectralMode));
    }
    if u == crate::effects::SPECTRAL && point_in_rect(x, y, rack_source(vis)) {
        return Some(Hit::InputAction(InputControl::SpectralSource));
    }
    insert_parameter(u, vis, x, y).or_else(|| (x < 282.).then_some(Hit::Insert(slot)))
}
pub fn rack_mode_chip(vis_slot: usize) -> Rect {
    (76., insert_row(vis_slot).1 + 37., 98., 26.)
}
pub fn rack_listen(vis_slot: usize) -> Rect {
    (180., insert_row(vis_slot).1 + 37., 94., 26.)
}
pub fn rack_source(vis_slot: usize) -> Rect {
    rack_listen(vis_slot)
}
pub fn insert_parameter(unit: usize, row: usize, x: f32, y: f32) -> Option<Hit> {
    (0..STRIDE)
        .find(|&i| point_in_rect(x, y, insert_control(row, i)))
        .map(|i| Hit::Value(Value::Knob(effect(unit) + i)))
}

pub const BACK: Rect = (842., 731., 88., 27.);
pub const UNDO: Rect = (937., 731., 66., 27.);
pub const REDO: Rect = (1010., 731., 66., 27.);
pub const ECO: Rect = (1083., 731., 27., 27.);
pub const SETTINGS_COG: Rect = (1117., 731., 27., 27.);
pub const ROUTE_LINKS: [(Rect, Page, &str); 2] = [
    ((SOURCE_X + 5., 620., 88., 28.), Page::Active, "Mod routes"),
    ((SOURCE_X + 97., 620., 74., 28.), Page::Matrix, "Matrix"),
];
pub const PRESET_PANEL: Rect = (16., 64., 504., 588.);
pub const SETTINGS_PANEL: Rect = (532., 64., 342., 588.);
pub const VOICING: [(Rect, Option<crate::performance::Mode>); 4] = [
    ((546., 108., 120., 28.), None),
    ((670., 108., 56., 28.), Some(crate::performance::Mode::Poly)),
    ((730., 108., 58., 28.), Some(crate::performance::Mode::Mono)),
    ((792., 108., 68., 28.), Some(crate::performance::Mode::Legato)),
];
pub const PRIORITY: Rect = (682., 76., 178., 26.);
pub const GLIDE_MODE: Rect = (546., 143., 154., 27.);
pub const GLIDE_CURVE: Rect = (706., 143., 154., 27.);
pub const GLIDE_BAR: Rect = (546., 175., 314., 36.);
pub const TAKEOVER: Rect = (706., 361., 154., 26.);
pub const ZONE: Rect = (546., 260., 154., 26.);
pub const RANGE: Rect = (706., 260., 154., 26.);
pub const SCALE: Rect = (546., 518., 154., 27.);
pub const EQUAL: Rect = (706., 518., 154., 27.);
pub const SAVE_DIRECT: Rect = (324., 78., 78., 30.);
pub const SAVE: Rect = (410., 78., 94., 30.);
pub const PRESET_NAME: Rect = (118., 78., 284., 30.);
pub const BANK_SELECTOR: Rect = (32., 116., 201., 28.);
pub const SEARCH_BOX: Rect = (241., 116., 249., 28.);
pub const SEARCH_CLEAR: Rect = (464., 118., 24., 24.);
pub const PRESET_TRACK: Rect = (496., 152., 16., 448.);
const FILTER_X: f32 = MOD_STRIP.0 + 12.;
pub const FILTER_MODE: Rect = (FILTER_X + 142., 77., 44., 23.);
pub const FILTER_ALL: Rect = (FILTER_X + 192., 77., 48., 23.);
pub const FILTER_FAV: Rect = (FILTER_X, 108., 240., 26.);
pub const EDIT_PRESET_TAGS: Rect = (FILTER_X, 294., 88., 29.);
pub const LOAD_ALL_CHIP: Rect = (FILTER_X + 192., 346., 48., 23.);
pub const KEEP_PATCH_TAILS: Rect = (FILTER_X, 487., 240., 29.);
pub const IMPORT_PRESET: Rect = (FILTER_X, 554., 117., 30.);
pub const REFRESH: Rect = (FILTER_X + 123., 554., 117., 30.);
pub const NEW_BANK: Rect = (FILTER_X, 593., 240., 30.);
pub const PRESET_ROWS: usize = 11;
// The expanded insert uses the bottom row for its normal rack controls.
// Its processing position is independent of this display row.
pub const EQ_ROW: usize = RACK_VISIBLE - 1;
pub const EQ_GRAPH: Rect = (74., 128., 766., 406.);
pub const EQ_MODEL: Rect = (139., 597., 139., 35.);
pub const VOC_ROUTING_BTN: Rect = (34., 118., 164., 32.);
pub const VOC_STEREO_BTN: Rect = (206., 118., 108., 32.);
pub const AUDIO_BUS_CARD: [Rect; 2] = [(16., 105., 424., 213.), (450., 105., 424., 213.)];
pub const AUDIO_FLOW: Rect = (745., 69., 129., 29.);
pub fn audio_bus_gain(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 16., 188., 120., 36.)
}
pub fn audio_bus_width(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 152., 188., 120., 36.)
}
pub fn audio_bus_rate(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 288., 188., 120., 36.)
}
pub fn audio_bus_channel(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 16., 230., 109., 30.)
}
pub fn audio_bus_feature(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 128., 271., 137., 31.)
}
pub fn audio_bus_stereo(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 133., 230., 98., 30.)
}
pub fn audio_bus_freeze(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 239., 230., 169., 30.)
}
pub fn audio_bus_handle(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 12., 271., 110., 31.)
}
pub fn audio_trigger(i: usize) -> Rect {
    (147. + 94. * i as f32, 335., 90., 30.)
}
pub const AUDIO_GATE_SRC_BTN: Rect = (448., 335., 112., 30.);
pub const AUDIO_GATE_PITCH_BTN: Rect = (568., 335., 99., 30.);
pub const AUDIO_GATE_BAR: Rect = (683., 332., 174., 37.);
pub const AUDIO_THRU_BAR: Rect = (450., 381., 406., 37.);
pub const AUDIO_AUX_SEND_BTN: Rect = (147., 431., 141., 30.);
pub const AUDIO_BODY_EXCITE_BTN: Rect = (535., 431., 121., 30.);
pub const AUDIO_BODY_EXCITE_BAR: Rect = (666., 428., 191., 37.);
pub const AUDIO_FEED_BAR: Rect = (303., 428., 122., 37.);
pub const AUDIO_FEED_LINK: Rect = (30., 431., 108., 30.);
pub const AUDIO_BODY_LINK: Rect = (434., 431., 94., 30.);
pub const AUDIO_ROWS: usize = 4;
pub fn audio_page(bus: usize, next: bool) -> Rect {
    (
        AUDIO_BUS_CARD[bus].0 + if next { 382. } else { 350. },
        488.,
        28.,
        25.,
    )
}
pub fn audio_destination(bus: usize, i: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 8., 516. + i as f32 * 32., 408., 31.)
}
pub fn osc_input_rect(j: usize) -> Rect {
    let (x, y, w, h) = osc_header(j);
    (x + 7., y + h, (w - 20.) * 0.5, 23.)
}
pub fn osc_capture_rect(j: usize) -> Rect {
    let (x, y, w, h) = osc_input_rect(j);
    (x + w + 6., y, w, h)
}
pub fn insert_preview(slot: usize) -> Rect {
    (173., insert_row(slot).1 + 15., 105., 42.)
}
pub fn eq_link(slot: usize) -> Rect {
    let (x, y, w, h) = insert_preview(slot);
    (x - 33., y, w + 33., h)
}
pub fn preset_row(i: usize) -> Rect {
    (32., PRESET_TRACK.1 + i as f32 * 41., 458., 38.)
}
pub fn fav_rect(i: usize) -> Rect {
    let (x, y, w, _) = preset_row(i);
    (x + w - 42., y + 6., 36., 26.)
}
pub fn filter_tag_chip(i: usize) -> Rect {
    let col = (i % 3) as f32;
    let row = (i / 3) as f32;
    (FILTER_X + col * 82., 140. + row * 25., 76., 22.)
}
pub const TAG_DIALOG: Rect = (372., 184., 408., 318.);
pub const TAG_CANCEL: Rect = (590., 450., 77., 32.);
pub const TAG_DONE: Rect = (675., 450., 85., 32.);
pub fn tag_checkbox(i: usize) -> Rect {
    let col = (i % 3) as f32;
    let row = (i / 3) as f32;
    (392. + col * 124., 256. + row * 31., 120., 26.)
}
pub fn load_part_chip(i: usize) -> Rect {
    let col = (i % 2) as f32;
    let row = (i / 2) as f32;
    (FILTER_X + col * 123., 378. + row * 34., 117., 28.)
}

pub fn marker(j: usize, start: bool) -> Rect {
    let (x, y, _, h) = curve(j);
    (x + if start { 498. } else { 610. }, y + h + 29., 102., 31.)
}
pub fn speed_bar(j: usize) -> Rect {
    let (x, y, w, h) = curve(j);
    (x, y + h + 25., if j >= 4 { 470. } else { w - 115. }, 41.)
}
pub fn shape_buttons(j: usize) -> [(LfoButton, Rect); 4] {
    let (x, y, w, h) = curve(j);
    [
        (LfoButton::Division, (x + w - 347., y - 50., 95., 30.)),
        (LfoButton::Mode, (x + w - 244., y - 50., 118., 30.)),
        (LfoButton::Key, (x + w - 118., y - 50., 118., 30.)),
        (LfoButton::Reset, (x + w - 90., y + h + 29., 90., 31.)),
    ]
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub enum TableTool {
    #[default]
    Wave,
    Levels,
    Phase,
    Band,
    Copy,
    Paste,
    Tween,
    Transform,
    Bake,
}
impl TableTool {
    pub fn help(self) -> &'static str {
        match self {
            Self::Wave=>"Draw the selected frame in the time domain.",
            Self::Levels=>"Edit harmonic amplitudes. The square-root scale gives fine control over quieter partials.",
            Self::Phase=>"Edit each audible partial’s phase without changing its relative level.",
            Self::Band=>"Choose from eight groups of 32 harmonics. The first bar in group one is the fundamental.",
            Self::Copy=>"Copy this frame for use in any oscillator.",
            Self::Paste=>"Paste the copied waveform into this frame.",
            Self::Tween=>"Interpolate all interior frames between the first and last using levels and shortest phase paths.",
            Self::Transform=>"Choose the spectral transform for all frames. Route to Spectral to blend it in per scene.",
            Self::Bake=>"Apply the full transform to this frame. Set Spectral to zero to hear just the baked result.",
        }
    }
}
pub const TABLE_FIELDS: [Rect; 2] = [(578., 574., 252., 31.), (578., 611., 252., 31.)];
pub const TABLE_MODES: Rect = (578.0, 530.0, 175.0, 30.0);
pub const TABLE_TWEEN: Rect = (762.0, 496.0, 68.0, 28.0);
const fn table_segment(index: usize) -> Rect {
    let (x, y, w, h) = TABLE_MODES;
    (x + index as f32 * (w / 3.), y, w / 3., h)
}
pub const TABLE_TOOLS: [(TableTool, Rect); 7] = [
    (TableTool::Wave, table_segment(0)),
    (TableTool::Levels, table_segment(1)),
    (TableTool::Phase, table_segment(2)),
    (TableTool::Band, (759., 530., 71., 30.)),
    (TableTool::Tween, TABLE_TWEEN),
    (TableTool::Transform, (282., 605., 188., 31.)),
    (TableTool::Bake, (476., 605., 84., 31.)),
];
pub fn choice_button((x, y, w, _): Rect) -> Rect {
    (x + 5., y + 28., w - 10., 34.)
}
pub fn gen_button(i: usize) -> Rect {
    let (x, w) = match i {
        2 => (278., 140.),
        3 => (426., 78.),
        4 => (512., 346.),
        _ => unreachable!(),
    };
    (x, 76., w, 30.)
}
pub fn macro_amount(s: usize) -> Rect {
    if s < 11 {
        (36., 482., 818., 41.)
    } else {
        MOTION_AMOUNT
    }
}
pub fn wide_pad() -> Rect {
    let (x, y, w, h) = WIDE_ORBIT;
    let side = w.min(h);
    (x + (w - side) * 0.5, y + (h - side) * 0.5, side, side)
}
pub fn wide_graph() -> Rect {
    let (x, y, w, h) = wide_pad();
    (x + 24., y + 24., w - 48., h - 48.)
}
pub const WIDE_PER_VOICE: Rect = (900., 532., 112., 30.);
pub const WIDE_CLOSE_LOOP: Rect = (1018., 532., 112., 30.);
pub const WIDE_RESET: Rect = (900., 568., 230., 28.);
pub const WIDE_ORBIT: Rect = (16. - LEFT, 64., 858. + LEFT, 588.);
pub const ORBIT_GRAPH: Rect = (909., 376., 212., 212.);
pub const ORBIT_HIT: Rect = (899., 366., 232., 232.);
pub const ORBIT_MENU: Rect = (548., 280., 326., 196.);
pub const ORBIT_OPTIONS: [usize; 4] = [199, 200, 209, 201];
pub fn orbit_control(key: usize) -> Rect {
    if key == 196 || key == 197 {
        return (928. + 98. * (key - 196) as f32, 467., 76., 30.);
    }
    let i = ORBIT_OPTIONS.iter().position(|&v| v == key).unwrap();
    (
        562. + 154. * (i % 2) as f32,
        333. + 46. * (i / 2) as f32,
        144.,
        39.,
    )
}
pub const NOISE_TAB: Rect = (16.0, 532.0, 246.0, 36.0);
pub const NOISE_SOURCE: Rect = (372.0, 84.0, 178.0, 32.0);
pub const NOISE_PREVIEW: Rect = (286.0, 134.0, 564.0, 224.0);
pub const NOISE_LEVEL: Rect = (296.0, 410.0, 128.0, 132.0);
pub const NOISE_MATRIX: Rect = (685.0, 84.0, 165.0, 32.0);
pub fn noise_link() -> Rect {
    (281., path_y(3) + 7., 80., 32.)
}
pub fn noise_send(j: usize) -> Rect {
    (458., 410. + j as f32 * 56., 392., 46.)
}
pub fn noise_bars() -> impl Iterator<Item = (usize, Rect)> {
    FILTER_SENDS
        .into_iter()
        .enumerate()
        .map(|(j, key)| (key + 3, noise_send(j)))
}
pub const OSC_MOD_TAB: Rect = (16.0, 574.0, 246.0, 36.0);
pub const RESONANCE_TAB: Rect = (16.0, 616.0, 246.0, 36.0);
pub const LOW_PANEL: Rect = (306.0, 71.0, 274.0, 132.0);
pub const HIGH_PANEL: Rect = (590.0, 71.0, 275.0, 132.0);
pub const SPREAD_PANEL: Rect = (305.0, 215.0, 560.0, 242.0);
pub const PITCH_MOTION: Rect = (305.0, 469.0, 560.0, 170.0);
pub fn drift_cell(col: usize) -> Rect {
    let w = (PITCH_MOTION.2 - 36.) / 4.;
    (
        PITCH_MOTION.0 + 10. + col as f32 * (w + 6.),
        PITCH_MOTION.1 + 36.,
        w,
        122.,
    )
}
pub const SPREAD_LABELS: [&str; 3] = ["Pitch", "Pan", "Level"];
pub fn spread_row(i: usize) -> Rect {
    (
        SPREAD_PANEL.0 + 6.,
        SPREAD_PANEL.1 + 36. + 66. * i as f32,
        102.,
        60.,
    )
}
pub fn offset_travel(row: usize) -> f32 {
    let height = spread_row(row % 3).3 - 12.;
    if row % 3 == 2 {
        height
    } else {
        height * 0.5
    }
}
pub fn offset_grid(row: usize, stack: bool) -> Rect {
    let (_, y, _, h) = spread_row(row % 3);
    if stack {
        (610., y, 192., h)
    } else {
        (412., y, 192., h)
    }
}
pub const SCAN_PLOT: Rect = (282.0, 247.0, 548.0, 234.0);
pub fn orbit_screen((x, y, w, h): Rect, v: [f32; 2]) -> (f32, f32) {
    (x + w * v[0], y + h * v[1])
}
pub fn panel_button(i: usize) -> Rect {
    match i {
        0 => (949., 334., 27., 27.),
        1 => (980., 334., 27., 27.),
        6 => (1011., 334., 27., 27.),
        4 => (1042., 334., 27., 27.),
        5 => (1073., 334., 27., 27.),
        2 => (1104., 334., 27., 27.),
        3 => (777., 291., 82., 28.),
        7 => (562., 428., 144., 34.),
        8 => (716., 428., 144., 34.),
        _ => unreachable!(),
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryControl {
    Target,
    Learn,
    Clear,
}
pub fn library_option(i: LibraryControl) -> Rect {
    match i {
        LibraryControl::Target => (706., 566., 154., 26.),
        LibraryControl::Learn => (546., 600., 154., 30.),
        LibraryControl::Clear => (706., 600., 154., 30.),
    }
}
pub const LOAD_PARTS: [&str; 6] = [
    "Oscillators",
    "Filters",
    "Motion",
    "Effects",
    "Scenes",
    "Voice shape",
];
pub const LOAD_ALL: u8 = (1 << 6) - 1;
pub fn core_pad(j: usize, expanded: usize) -> Rect {
    let (_, y, _, _) = filter_row(j, expanded);
    (602., y + 46., 132., 120.)
}
pub fn core_rect(j: usize, n: usize, expanded: usize) -> Rect {
    let (_, y, _, h) = core_pad(j, expanded);
    (
        if n.is_multiple_of(2) { 476. } else { 742. },
        if n < 2 { y } else { y + h - 40. },
        118.,
        40.,
    )
}
// The direct and matrix modulation controls share a row per receiving oscillator.
pub const PATH_SIGNAL: Rect = (16., 64., 858., 588.);
pub const PATH_DIAGRAM: Rect = (16., 64., 858., 337.);
pub const PATH_ROUTING: Rect = (16., 409., 858., 243.);
pub const MOD_ROW_HEIGHT: f32 = 66.;
pub const MATRIX_LEFT: f32 = 366.;
pub const MATRIX_WIDTH: f32 = 165.;
pub const PATH_AUX: Rect = (28., 78., 102., 30.);
pub const PATH_MAIN: Rect = (138., 78., 110., 30.);
pub const PATH_DIRECT: Rect = (276., 78., 118., 30.);
pub const PATH_SERIAL: Rect = (435., 335., 126., 42.);
pub const BODY_LINK: Rect = (597., 199., 104., 42.);
pub fn path_body(place: crate::studio::BodyPlace) -> Rect {
    match place {
        crate::studio::BodyPlace::PreFilters | crate::studio::BodyPlace::Parallel => {
            (597., 335., 104., 42.)
        }
        crate::studio::BodyPlace::PostFilters => BODY_LINK,
    }
}
pub const DRIVE_PANEL: Rect = (286., 121., 126., 266.);
pub const PATH_EXCITE: Rect = (594., 270., 110., 28.);
pub const PATH_FX: Rect = (730., 199., 69., 42.);
pub const PATH_OUT: Rect = (816., 199., 46., 42.);
pub fn path_enabled(engines: [Kind; 3], key: usize) -> bool {
    if (SYNC_DEPTH..SYNC_DEPTH + 3).contains(&key) {
        return engines[key - SYNC_DEPTH].cyclic();
    }
    if let Some((0 | 1, to @ 0..=2, _)) = matrix_address(key) {
        return engines[to].cyclic();
    }
    true
}
pub fn path_y(i: usize) -> f32 {
    355. + i as f32 * MOD_ROW_HEIGHT
}
pub fn osc_mod_row_y(i: usize) -> f32 {
    126. + i as f32 * 54.
}
pub fn osc_mod_drive(i: usize) -> Rect {
    (560., osc_mod_row_y(i), 118., 50.)
}
pub fn osc_mod_curve(i: usize) -> Rect {
    (684., osc_mod_row_y(i), 168., 50.)
}
pub fn path_preview(i: usize) -> Rect {
    (28., 124. + 68. * i as f32, 162., 56.)
}
pub fn feed_level() -> Rect {
    let (x, y, w, h) = path_preview(3);
    (x + 96., y, w - 96., h)
}
pub fn path_filter(j: usize) -> Rect {
    (435., path_preview(j).1 + 7., 126., 42.)
}
pub fn path_controls(mut visit: impl FnMut(usize, Rect)) {
    for i in 0..3 {
        let y = osc_mod_row_y(i);
        visit(175 + i, (348., y + 9., 112., 32.));
        visit(SYNC_DEPTH + i, (468., y + 2., 84., 46.));
    }
}

pub fn network_cell(i: usize) -> Rect {
    if i == MATRIX_MIX {
        return (682., 77., 172., 38.);
    }
    let (group, to, from) = matrix_address(i).expect("matrix amount");
    let width = (MATRIX_WIDTH - 8.) / 4.;
    (
        MATRIX_LEFT + MATRIX_WIDTH * group as f32 + 4. + from as f32 * width,
        path_y(to),
        width,
        46.,
    )
}
