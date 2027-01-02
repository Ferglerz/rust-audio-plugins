use crate::assets::Kind;
use crate::patch::*;
use pleasant_ui::point_in_rect;

pub type Rect = (f32, f32, f32, f32);
// Both left views share one rail. All editor input stays in center-local coordinates.
pub const RAIL_WIDTH: f32 = 264.;
pub const LEFT: f32 = RAIL_WIDTH + 12.;
pub const SIZE: (f32, f32) = (1160. + LEFT, 764.);
const WINDOW_BUTTONS: (Rect, Rect) =
    pleasant_ui::layout::window_buttons(1144., 14., 76., 29.);
pub const THEME: Rect = WINDOW_BUTTONS.0;
pub const FULLSCREEN: Rect = WINDOW_BUTTONS.1;
pub const WHEEL_PANEL: Rect = (16. - LEFT, 658., 208., 66.);
const KEYS_X: f32 = WHEEL_PANEL.0 + WHEEL_PANEL.2 + 12.;
pub const KEYS: Rect = (KEYS_X, 660., 1144. - KEYS_X, 64.);
pub fn wheel_rect(index: usize) -> Rect {
    (WHEEL_PANEL.0 + 10. + 48. * index as f32, 674., 38., 46.)
}
pub const SIDE: Rect = (886., 64., 258., 588.);
pub const OUTPUT: Rect = (THEME.0 - 128., 7., 116., 44.);
pub const OUTPUT_SCOPE: Rect = (OUTPUT.0 - 130., 11., 124., 36.);
pub const PRESET: Rect = (16. - LEFT, 6., 196., 48.);
pub const ROUTING: Rect = (OUTPUT_SCOPE.0, 15., OUTPUT_SCOPE.2, 28.);
pub const FADE: Rect = (898., 603., 130., 44.);
pub const LIVE_BUTTON: Rect = (984., 73., 64., 26.);
pub const CANCEL: Rect = (1064., 73., 67., 26.);
pub const CLEAR: Rect = (986., 73., 71., 26.);
pub const STAGES: [usize; 4] = [DRIVE_A, DRIVE_B, DRIVE_C, MIX];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViewState {
    pub expanded_filter: usize,
    pub cloud: [bool; 3],
    pub loop_open: bool,
}
pub const MOD_STRIP: Rect = (16. - LEFT, 64., RAIL_WIDTH, 588.);
const RAIL_PAD: f32 = 12.;
pub const RAIL_IN_X: f32 = MOD_STRIP.0 + RAIL_PAD;
pub const RAIL_IN_W: f32 = RAIL_WIDTH - 2. * RAIL_PAD;
pub fn rail_tab(inspector: bool) -> Rect {
    let width = (RAIL_IN_W - 4.) * 0.5;
    (
        RAIL_IN_X + (width + 4.) * f32::from(inspector),
        75.,
        width,
        24.,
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
    Orbit,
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
pub const TABS: [(Page, &str); 5] = [
    (Page::Orbit, "Orbit"),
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
            y + 11.,
            Self::TAB + shares[i] * Self::TRAVEL,
            h - 22.,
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
pub enum OrbitLockKind {
    MouseLatch,
    OrbitPlayback,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrbitPanel {
    Presets,
    Motion,
    Biospheres,
    LoadParts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    Inputs,
    Back,
    InputDestinations(usize),
    InputLinks(usize, bool),
    Page(Page),
    Theme,
    Fullscreen,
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
    ProbExcite(ProbExciteControl),
    BodyPlace,
    BodyTopology,
    CaptureBody,
    ClearBody,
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
    Damaged(usize),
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
    PreEqToggle(EqBus),
    VocToggle,
    ChorusMode,
    RackSlot(usize),
    RackToggle(usize),
    FlowEqFocus(EqBus),
    InputAction(InputControl),
    CaptureLive(usize),
    OscInputBus(usize),
    OscNoiseColor(usize, usize),
    Retrigger(usize),
    EnvTarget(usize, usize),
    EnvOp(usize),
    Engine(usize),
    EqPoint(EqBus, usize),
    Rail(bool),
    EditGroup(ModGroup),
    MotionExpand(usize),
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
    FilterBypass(usize),
    FilterDrivePlace(usize),
    FilterLoopToggle,
    FilterChainMode(bool),
    OrbitPad,
    OrbitButton(usize),
    OrbitLock(OrbitLockKind),
    OrbitTogglePanel(OrbitPanel),
    OrbitClearSky,
    Biosphere(crate::biosphere::Biosphere),
    OrbitView(bool),
    OrbitPresetSort,
    PresetHeader,
    AtlasGalaxy(usize),
    GalaxyPreset(usize),
    GalaxySpace,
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
    EnvPoint(usize, usize),
}

const TAB_LEFT: f32 = PRESET.0 + PRESET.2 + 12.;
const TAB_WIDTH: f32 = (OUTPUT_SCOPE.0 - 12. - TAB_LEFT) / (TABS.len() + 1) as f32;
pub const INPUTS: Rect = tab(TABS.len());
pub const fn tab(i: usize) -> Rect {
    (TAB_LEFT + i as f32 * TAB_WIDTH, 9., TAB_WIDTH, 40.)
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
pub fn scene_name(slot: usize) -> Rect {
    let (x, y, _, h) = row(slot);
    let left = x + 12.;
    (left, y, arm(slot).0 - left - 5., h)
}

pub const MACRO_SOURCES: [usize; 4] = [9, 10, 11, 12];
pub const LFO_SOURCES: [usize; 4] = [0, 1, 15, 16];
pub const MOD_ENV_SOURCES: [usize; 4] = [17, 18, 19, 20];
pub const RANDOM_SOURCES: [usize; 2] = [7, 8];
pub const EXPRESSION_ORDER: [usize; 3] = [VELOCITY, PRESSURE, SLIDE];
pub const NOTE_SOURCES: [usize; 3] = [KEY_SOURCE, STRIKE_SOURCE, GLIDE_VELOCITY];
pub const INPUT_SOURCES: [usize; 3] = [MAIN_MOD, AUX_MOD, GAIN_REDUCTION];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModGroup {
    Macros,
    Lfos,
    AmpEnvs,
    ModEnvs,
    Random,
    Expression,
    Inputs,
}

impl ModGroup {
    pub const ALL: [Self; 7] = [
        Self::Macros,
        Self::Lfos,
        Self::AmpEnvs,
        Self::ModEnvs,
        Self::Random,
        Self::Expression,
        Self::Inputs,
    ];

    pub fn for_source(s: usize) -> Option<Self> {
        match s {
            9..=12 => Some(Self::Macros),
            0 | 1 | 15 | 16 => Some(Self::Lfos),
            2 | 5 | 6 | ENV4_SOURCE => Some(Self::AmpEnvs),
            17..=20 => Some(Self::ModEnvs),
            7 | 8 => Some(Self::Random),
            VELOCITY | PRESSURE | SLIDE => Some(Self::Expression),
            MAIN_MOD | AUX_MOD => Some(Self::Inputs),
            _ => None,
        }
    }

    pub fn collapsible_for(s: usize) -> Option<Self> {
        Self::for_source(s).filter(|g| !matches!(g, Self::AmpEnvs | Self::Inputs))
    }

    pub const fn default_source(self) -> usize {
        match self {
            Self::Macros => 9,
            Self::Lfos => 0,
            Self::AmpEnvs => 2,
            Self::ModEnvs => 17,
            Self::Random => 7,
            Self::Expression => VELOCITY,
            Self::Inputs => MAIN_MOD,
        }
    }

    pub const fn sources(self) -> &'static [usize] {
        match self {
            Self::Macros => &MACRO_SOURCES,
            Self::Lfos => &LFO_SOURCES,
            Self::AmpEnvs => &AMP_SOURCES,
            Self::ModEnvs => &MOD_ENV_SOURCES,
            Self::Random => &RANDOM_SOURCES,
            Self::Expression => &EXPRESSION_ORDER,
            Self::Inputs => &[MAIN_MOD, AUX_MOD],
        }
    }

    pub const fn collapsed_height(self) -> f32 {
        match self {
            Self::Macros | Self::Lfos | Self::ModEnvs => COLLAPSED_4,
            Self::Expression => COLLAPSED_3,
            Self::Random => COLLAPSED_2,
            Self::AmpEnvs | Self::Inputs => 0.,
        }
    }

    pub const fn header_rect(self) -> Rect {
        match self {
            Self::Macros => MACRO_HEADER,
            Self::Lfos => LFO_HEADER,
            Self::AmpEnvs => ENV_OPEN,
            Self::ModEnvs => MOD_ENV_HEADER,
            Self::Random => RANDOM_HEADER,
            Self::Expression => EXPRESSION_HEADER,
            Self::Inputs => INPUTS_HEADER,
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Macros => "Macros",
            Self::Lfos => "LFO 1–4",
            Self::AmpEnvs => "Amp Env 1–4",
            Self::ModEnvs => "Env 5–8",
            Self::Random => "Random",
            Self::Expression => "Expression",
            Self::Inputs => "Inputs",
        }
    }
}

pub const MACRO_HEADER: Rect = (RAIL_IN_X, 101., RAIL_IN_W, 18.);
pub const LFO_HEADER: Rect = (RAIL_IN_X, 191., RAIL_IN_W, 18.);
pub const ENV_LINK: Rect = (RAIL_IN_X, 273., 28., 20.);
pub const ENV_OPEN: Rect = (RAIL_IN_X + 30., 273., RAIL_IN_W - 30., 20.);
pub const MOD_ENV_HEADER: Rect = (RAIL_IN_X, 358., RAIL_IN_W, 18.);
#[cfg(test)]
pub const RANDOM_PANEL: Rect = (RAIL_IN_X - 3., 436., RAIL_IN_W + 6., 54.);
pub const RANDOM_HEADER: Rect = (RAIL_IN_X, 437., RAIL_IN_W, 18.);
pub const EXPRESSION_HEADER: Rect = (RAIL_IN_X, 499., RAIL_IN_W, 18.);
pub const INPUTS_HEADER: Rect = (RAIL_IN_X, 571., RAIL_IN_W, 18.);
pub const RAIL_DIVIDERS: [f32; 6] = [186.5, 268.5, 353.5, 431.5, 494.5, 566.5];

const RAIL_COL2_GAP: f32 = 4.;
const RAIL_COL2_W: f32 = (RAIL_IN_W - RAIL_COL2_GAP) * 0.5;
const RAIL_COL3_GAP: f32 = 4.;
const RAIL_COL3_W: f32 = (RAIL_IN_W - 2. * RAIL_COL3_GAP) / 3.;
const RAIL_RANDOM_GAP: f32 = 6.;
const RAIL_RANDOM_W: f32 = (RAIL_IN_W - RAIL_RANDOM_GAP) * 0.5;

fn rail_grid2(col: usize, y: f32, h: f32) -> Rect {
    (
        RAIL_IN_X + col as f32 * (RAIL_COL2_W + RAIL_COL2_GAP),
        y,
        RAIL_COL2_W,
        h,
    )
}

fn rail_grid3(col: usize, y: f32, h: f32) -> Rect {
    (
        RAIL_IN_X + col as f32 * (RAIL_COL3_W + RAIL_COL3_GAP),
        y,
        RAIL_COL3_W,
        h,
    )
}

/// Source IDs are stable host IDs. The display order groups related gestures.
pub fn source(s: usize) -> Rect {
    match s {
        9..=12 => {
            let w = RAIL_IN_W / 4.;
            (RAIL_IN_X + (s - 9) as f32 * w, 120., w, 62.)
        }
        0 | 1 => rail_grid2(s, 210., 26.),
        15 | 16 => rail_grid2(s - 15, 238., 26.),
        2 | 5 | 6 | ENV4_SOURCE => {
            let j = AMP_SOURCES.iter().position(|&k| k == s).unwrap();
            rail_grid2(j % 2, 295. + (j / 2) as f32 * 28., 26.)
        }
        17..=20 => {
            let j = s - 17;
            rail_grid2(j % 2, 377. + (j / 2) as f32 * 26., 24.)
        }
        7 | 8 => (
            RAIL_IN_X + (s - 7) as f32 * (RAIL_RANDOM_W + RAIL_RANDOM_GAP),
            456.,
            RAIL_RANDOM_W,
            32.,
        ),
        VELOCITY | PRESSURE | SLIDE => {
            let col = EXPRESSION_ORDER.iter().position(|&id| id == s).unwrap();
            rail_grid3(col, 518., 21.)
        }
        KEY_SOURCE | STRIKE_SOURCE | GLIDE_VELOCITY => {
            let col = NOTE_SOURCES.iter().position(|&id| id == s).unwrap();
            rail_grid3(col, 541., 21.)
        }
        MAIN_MOD | AUX_MOD | GAIN_REDUCTION => {
            let col = INPUT_SOURCES.iter().position(|&id| id == s).unwrap();
            rail_grid3(col, 590., 21.)
        }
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
        ORBIT_SPEED..=ORBIT_PROXIMITY => orbit_motion_chip(s - ORBIT_SPEED, false),
        _ => unreachable!(),
    }
}

pub fn macro_dial(j: usize) -> Rect {
    let (x, y, w, _) = source(9 + j);
    (x + 9., y + 16., w - 18., 45.)
}

pub fn rail_preview(r: Rect) -> Rect {
    (r.0 + 48., r.1 + 2., r.2 - 52., r.3 - 4.)
}

pub const MOTION_PANEL: Rect = (16., 64., 858., 588.);
pub const MOTION_ROW_GAP: f32 = 7.;
pub const COLLAPSED_4: f32 = 58.;
pub const COLLAPSED_3: f32 = 62.;
pub const COLLAPSED_2: f32 = 68.;

pub fn collapsible_row(row: usize, expanded: usize, count: usize, collapsed_h: f32) -> Rect {
    let expanded_h =
        MOTION_PANEL.3 - (count - 1) as f32 * (collapsed_h + MOTION_ROW_GAP);
    let mut y = MOTION_PANEL.1;
    for i in 0..row {
        y += if i == expanded { expanded_h } else { collapsed_h } + MOTION_ROW_GAP;
    }
    let h = if row == expanded {
        expanded_h
    } else {
        collapsed_h
    };
    (MOTION_PANEL.0, y, MOTION_PANEL.2, h)
}

pub fn motion_expand_btn(r: Rect) -> Rect {
    (776., r.1 + (r.3 - 28.) * 0.5, 84., 28.)
}

pub fn motion_source_handle(row_y: f32) -> Rect {
    (28., row_y + 6., 196., 32.)
}

pub fn macro_row(j: usize, expanded: usize) -> Rect {
    collapsible_row(j, expanded, 4, COLLAPSED_4)
}

pub fn lfo_row(j: usize, expanded: usize) -> Rect {
    collapsible_row(j, expanded, 4, COLLAPSED_4)
}

pub fn mod_env_row(j: usize, expanded: usize) -> Rect {
    collapsible_row(j, expanded, 4, COLLAPSED_4)
}

pub fn random_row(j: usize, expanded: usize) -> Rect {
    collapsible_row(j, expanded, 2, COLLAPSED_2)
}

pub fn gesture_row_index(s: usize) -> usize {
    EXPRESSION_ORDER.iter().position(|&id| id == s).unwrap()
}

pub fn gesture_row(row: usize, expanded: usize) -> Rect {
    collapsible_row(row, expanded, 3, COLLAPSED_3)
}

pub fn macro_trace_rect(j: usize) -> Rect {
    let y = macro_row(j, j).1;
    (36., y + 44., 822., 184.)
}

pub fn macro_knobs_rect(j: usize) -> Rect {
    let y = macro_row(j, j).1;
    (16., y + 288., 858., 96.)
}

pub fn generator_graph_rect(gen_index: usize, editing_expr: bool) -> Rect {
    let y = macro_row(2 + gen_index, 2 + gen_index).1;
    if editing_expr {
        (36., y + 70., 822., 258.)
    } else {
        (36., y + 46., 822., 282.)
    }
}

pub fn random_trace_rect(j: usize) -> Rect {
    let y = random_row(j, j).1;
    (36., y + 50., 822., 392.)
}

pub fn random_page_bar(j: usize) -> Rect {
    let y = random_row(j, j).1;
    (36., y + 456., 822., 42.)
}

pub fn curve(j: usize) -> Rect {
    let row = if j < 4 { j } else { j - 4 };
    let y = collapsible_row(row, row, 4, COLLAPSED_4).1;
    (36., y + 48., 822., 276.)
}

pub const ENV_OPS: [&str; 2] = ["Add", "Multiply"];
pub const ENV_TARGETS: [&str; AMP_SOURCES.len()] = ["Osc A", "Osc B", "Osc C", "Feed"];
pub const ENV_PAGE_LINK: Rect = (216., 75., 38., 30.);
pub fn env_strip(row: usize) -> Rect {
    rail_preview(source(AMP_SOURCES[row]))
}

// Keep short stages visible in the read-only thumbnail.
pub fn env_stages(row: usize, k: &[f32; N]) -> [Rect; 4] {
    let (x, y, w, h) = env_strip(row);
    let start = env_edit_key(k, ADSR[row]);
    let span = |i: usize| 10. + (w * 0.28 - 10.) * k[start + i].clamp(0., 1.);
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
pub fn env_edit_key(k: &[f32; N], key: usize) -> usize {
    if editing_linked(k) {
        if let Some(row) = env_index(key) {
            return LINK_ADSR + (key - ADSR[row]);
        }
    }
    key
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
pub fn lfo_buttons(j: usize) -> [(LfoButton, Rect); 6] {
    let y = lfo_row(j, j).1;
    [
        (LfoButton::Custom, (296., y + 9., 98., 28.)),
        (LfoButton::Division, (36., y + 346., 98., 30.)),
        (LfoButton::Mode, (494., y + 9., 106., 28.)),
        (LfoButton::Key, (608., y + 9., 98., 28.)),
        (LfoButton::Stereo, (714., y + 9., 144., 28.)),
        (LfoButton::Reset, (402., y + 9., 84., 28.)),
    ]
}
pub fn motion_bar(i: usize) -> Rect {
    if (AUDIO..TONE).contains(&i) {
        let j = i - AUDIO;
        let y = lfo_row(j, j).1;
        return (382., y + 340., 224., 41.);
    }
    if i >= RANDOM {
        let (x, y, w, _) = source(7 + i - RANDOM);
        return (x + 4., y + 17., w - 8., 14.);
    }
    let j = (i - RATE_1) / 2;
    let y = lfo_row(j, j).1;
    if i % 2 == 1 {
        (146., y + 340., 224., 41.)
    } else {
        (618., y + 340., 240., 41.)
    }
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
    "Bnd", "Gld", "Sz", "Sp", "GR", "OSpd", "OAcc", "ODX", "ODY", "OCrv", "OPrx",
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
        26, 27, 7, 14, 13, 28, 29, 30, 31, 32, 33, 34, 35, 36,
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
            let pos = POSITIONS[selected];
            visit(pos + 4, OSC_LEVEL, "Level");
            visit(pos + 3, OSC_PAN, "Pan");
            visit(pos + 1, OSC_PITCH, "Pitch");
            visit(OSC_SYMMETRY[selected], OSC_SYMMETRY_BAR, "Symmetry");
            visit(OSC_TRACK[selected], OSC_TRACK_BAR, "Tracking");
            let u = stack(selected);
            visit(u, OSC_UNISON_VOICES, "Voices");
            visit(u + 1, OSC_UNISON_DETUNE, "Detune");
            visit(u + 2, OSC_UNISON_SPREAD, "Spread");
            engine_fields(selected, engines[selected], view.cloud[selected], &mut visit);
        }
        Page::Filters => {
            visit(PATHS + 1, FILTER_BUS_STEREO, "Stereo");
            if view.loop_open {
                let keys = ["Share", "Drive", "Shape", "Low cut"];
                let (bx, by, bw, bh) = FILTER_LOOP_TRACKS;
                let w = bw / 4.;
                for (i, name) in keys.into_iter().enumerate() {
                    visit(PATHS + 2 + i, (bx + i as f32 * w, by, w - 6., bh), name);
                }
            }
        }
        Page::Paths => {
            stage(
                &mut visit,
                MIX,
                (251., 144., 120., 95.),
                (250., 248., 122., 112.),
                "Drive",
            );
            for (slot, bus) in [EqBus::PreFx, EqBus::PostFx].into_iter().enumerate() {
                let base = eq_base(bus);
                for (col, label) in crate::effects::EQ_LABELS.into_iter().enumerate() {
                    visit(base + col, flow_eq_knob(slot, col), label);
                }
            }
        }
        Page::Resonance(_) => {
            for (band, keys) in RESONANCE_BANDS.into_iter().enumerate() {
                for (col, key) in keys.iter().copied().enumerate() {
                    visit(key, resonance_cell_n(band, col, keys.len()), NAMES[key]);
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
            group(&mut visit, macro_knobs_rect(s - 9), &keys);
        }
        Page::Matrix
        | Page::Effects
        | Page::Orbit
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
        (FULLSCREEN, Hit::Fullscreen),
        (ECO, Hit::Eco),
        (SETTINGS_COG, Hit::Page(Page::Library)),
        (UNDO, Hit::History(false)),
        (REDO, Hit::History(true)),
        (PRESET, Hit::PresetHeader),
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
    for i in [0, 1, 6, 4, 2] {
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
    if over(ENV_LINK) {
        return Some(Hit::Value(Value::Knob(AMP_LINK)));
    }
    for group in ModGroup::ALL {
        if over(group.header_rect()) {
            return Some(Hit::EditGroup(group));
        }
    }
    for s in 0..SOURCES.len() {
        if ORBIT_MOTION_SOURCES.contains(&s) {
            continue;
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
            if over(BODY_TOPOLOGY) {
                return Some(Hit::BodyTopology);
            }
            if over(BODY_PLACE) {
                return Some(Hit::BodyPlace);
            }
            if over(BODY_CAPTURE_BTN) {
                return Some(Hit::CaptureBody);
            }
            if over(BODY_CLEAR_BTN) {
                return Some(Hit::ClearBody);
            }
        }
        Page::Filters | Page::Paths | Page::Unison(_) | Page::OscMod(_) => {
            if matches!(page, Page::Filters) {
                let exp = view.expanded_filter;
                for (j, &tone) in FILTER_TONES.iter().enumerate() {
                    if over(filter_power(j, exp)) {
                        return Some(Hit::FilterBypass(j));
                    }
                    if !view.loop_open && over(filter_return_link(j)) {
                        return Some(Hit::Reveal(Value::Knob(tone + 4)));
                    }
                }
                if over(FILTER_CHAIN_PARALLEL) {
                    return Some(Hit::FilterChainMode(false));
                }
                if over(FILTER_CHAIN_SERIAL) {
                    return Some(Hit::FilterChainMode(true));
                }
                for (link, key) in [(0, SERIES), (1, PATHS)] {
                    if over(filter_serial_arrow(link, exp)) {
                        return Some(Hit::Value(Value::Knob(key)));
                    }
                }
                if over(FILTER_BLEND) {
                    return Some(Hit::Value(Value::Knob(BLEND_X)));
                }
                if over(FILTER_LOOP_TOGGLE) {
                    return Some(Hit::FilterLoopToggle);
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
                for (slot, bus) in [EqBus::PreFx, EqBus::PostFx].into_iter().enumerate() {
                    if over(flow_eq_power(slot)) {
                        return Some(Hit::Value(Value::Knob(
                            eq_base(bus) + crate::effects::POWER,
                        )));
                    }
                }
                if over(feed_level()) {
                    return Some(Hit::Value(Value::Knob(AUX)));
                }
                for j in 0..3 {
                    if over(path_preview(j)) {
                        return Some(Hit::Oscillator(j));
                    }
                }
                if (0..FILTERS).any(|j| over(path_filter(j))) || over(PATH_MIX_NODE) {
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
                    return Some(Hit::Value(Value::Knob(AMP_LINK)));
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
            if let Some(group) = ModGroup::collapsible_for(s) {
                let sources = group.sources();
                let exp = sources.iter().position(|&id| id == s).unwrap();
                let row_y = collapsible_row(exp, exp, sources.len(), group.collapsed_height()).1;
                if over(motion_source_handle(row_y)) {
                    return Some(Hit::Source(s));
                }
                match s {
                    0 | 1 | 15..=20 => {
                        let j = if s < 2 { s } else { s - 13 };
                        let (cx, cy, cw, ch) = curve(j);
                        if over((cx - 8., cy - 8., cw + 16., ch + 16.)) {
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
                    7 | 8 if over(random_page_bar(s - 7)) => {
                        return Some(Hit::Value(Value::Knob(RANDOM + s - 7)));
                    }
                    9..=12 if over(macro_amount(s)) => {
                        return Some(Hit::Value(Value::Macro(s - 9)));
                    }
                    11 | 12 => {
                        let gen_idx = s - 11;
                        for i in 2..=4 {
                            if over(gen_button(gen_idx, i)) {
                                return Some(Hit::Generator(i));
                            }
                        }
                        if over(generator_graph_rect(gen_idx, false)) {
                            return Some(Hit::MotionGraph);
                        }
                    }
                    VELOCITY | PRESSURE | SLIDE if over(gesture_mode_btn(exp)) => {
                        return Some(Hit::GestureMode);
                    }
                    _ => (),
                }
                for (row, &src) in sources.iter().enumerate() {
                    if row != exp
                        && over(collapsible_row(
                            row,
                            exp,
                            sources.len(),
                            group.collapsed_height(),
                        ))
                    {
                        return Some(Hit::MotionExpand(src));
                    }
                }
            } else if over(motion_source_handle(MOTION_PANEL.1)) {
                return Some(Hit::Source(s));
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
                (GLIDE_MODE, Hit::GlideMode),
                (GLIDE_CURVE, Hit::GlideCurve),
                (GLIDE_BAR, Hit::Value(Value::Knob(GLIDE))),
                (PRIORITY, Hit::Priority),
                (ZONE, Hit::Zone),
                (TAKEOVER, Hit::Takeover),
                (RANGE, Hit::Range),
                (SETTINGS_AMP_MODE, Hit::AmpMode),
                (SETTINGS_TOUCH_PERSIST, Hit::TouchPersist),
                (EXPRESSIVE_SETUP, Hit::ExpressiveSetup),
                (SCALE, Hit::Scale(true)),
                (EQUAL, Hit::Scale(false)),
                (PROB_EXCITE_ON, Hit::ProbExcite(ProbExciteControl::Enabled)),
                (PROB_EXCITE_TARGET, Hit::ProbExcite(ProbExciteControl::Target)),
                (PROB_EXCITE_RATE, Hit::ProbExcite(ProbExciteControl::Rate)),
                (PROB_EXCITE_PROB, Hit::ProbExcite(ProbExciteControl::Probability)),
                (PROB_EXCITE_REG, Hit::ProbExcite(ProbExciteControl::Regularity)),
                (PROB_EXCITE_DRIVE, Hit::ProbExcite(ProbExciteControl::Drive)),
                (PROB_EXCITE_QUANT, Hit::ProbExcite(ProbExciteControl::Quantize)),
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
                if damage_rect(preset_row(i), fav_rect(i)).is_some_and(over) {
                    return Some(Hit::Damaged(i));
                }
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
        Page::Orbit => {}
    }
    None
}

pub const WAVE_PAD: Rect = (601.0, 298.0, 218.0, 218.0);
pub const OSC_DETAIL: Rect = (268.0, 64.0, 606.0, 588.0);
pub const OSC_LEVEL: Rect = (282.0, 75.0, 72.0, 82.0);
pub const OSC_PAN: Rect = (356.0, 75.0, 82.0, 82.0);
pub const OSC_PITCH: Rect = (440.0, 75.0, 90.0, 82.0);
pub const OSC_UNISON_VOICES: Rect = (546.0, 76.0, 284.0, 39.0);
pub const OSC_UNISON_DETUNE: Rect = (546.0, 119.0, 138.0, 39.0);
pub const OSC_UNISON_SPREAD: Rect = (692.0, 119.0, 138.0, 39.0);
pub const OSC_RATE_BTN: Rect = (282.0, 178.0, 120.0, 26.0);
pub const OSC_RETRIGGER: Rect = (410.0, 178.0, 120.0, 26.0);
pub const OSC_SYMMETRY_BAR: Rect = (546.0, 166.0, 138.0, 38.0);
pub const OSC_TRACK_BAR: Rect = (692.0, 166.0, 138.0, 38.0);
pub const ENGINE_PANEL: Rect = (273.0, 212.0, 565.0, 428.0);
pub const IMPORT: Rect = (404.0, 526.0, 80.0, 28.0);
pub const RESTORE: Rect = (490.0, 526.0, 70.0, 28.0);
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
pub const PERIOD: Rect = (282.0, 526.0, 116.0, 28.0);
pub const PERIODS: [usize; 5] = [2048, 1024, 512, 256, 0];
pub const DRAWING: Rect = (282.0, 248.0, 548.0, 152.0);

pub const SAMPLE_WAVE: Rect = (282.0, 276.0, 548.0, 157.0);
pub const SAMPLE_WAVE_TALL: Rect = (282.0, 276.0, 548.0, 247.0);
pub fn sample_wave_rect(cloud_open: bool) -> Rect {
    if cloud_open {
        SAMPLE_WAVE
    } else {
        SAMPLE_WAVE_TALL
    }
}
pub const SAMPLE_TRIM_IN: Rect = (448.0, 222.0, 92.0, 28.0);
pub const SAMPLE_TRIM_OUT: Rect = (546.0, 222.0, 92.0, 28.0);
pub fn noise_color_pill(i: usize) -> Rect {
    let w = (548. - 18.) / 4.;
    (282. + i as f32 * (w + 6.), 255., w, 28.)
}
pub const NOISE_OSC_PLOT: Rect = (282.0, 295.0, 548.0, 227.0);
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
        (648., 222., 91., 30.)
    } else {
        (746., 222., 84., 30.)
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
pub const BODY_CAPTURE_BTN: Rect = (448.0, 82.0, 74.0, 31.0);
pub const BODY_CLEAR_BTN: Rect = (528.0, 82.0, 50.0, 31.0);
pub const BODY_TOPOLOGY: Rect = (586.0, 82.0, 124.0, 31.0);
pub const BODY_PLACE: Rect = (718.0, 82.0, 136.0, 31.0);
pub const BODY_GRAPH: Rect = (287.0, 122.0, 566.0, 144.0);
pub const RESONANCE_BAND_TITLES: [&str; 4] = ["Exciter", "Body A", "Body B", "Decay & Output"];
pub const RESONANCE_BANDS: [&[usize]; 4] = [
    &[225, 226, 237, 227, BODY_FEEDBACK],
    &[231, 233, 236, 235, 232],
    &[BODY_B_MATERIAL, BODY_B_TUNE, BODY_COUPLING, BODY_COUPLING_PRESS],
    &[228, 229, BODY_FREQ_DAMP, BODY_REL_DAMP, 224],
];
pub fn resonance_band_y(band: usize) -> f32 {
    276. + band as f32 * 92.
}
pub fn resonance_cell_n(band: usize, col: usize, cols: usize) -> Rect {
    let gap = 10.;
    let w = (566. - gap * (cols as f32 - 1.)) / cols as f32;
    (
        287. + col as f32 * (w + gap),
        resonance_band_y(band) + 20.,
        w,
        66.,
    )
}
pub const ENV_SPREAD_SLIDER: Rect = (274., 74., 160., 32.);
pub const ENV_SPREAD_GRID: Rect = (444., 74., 246., 32.);
pub const ENV_MODE: Rect = (706., 75., 150., 30.);
pub const SETTINGS_AMP_MODE: Rect = (654., 310., 114., 26.);
pub const SETTINGS_TOUCH_PERSIST: Rect = (774., 310., 80., 26.);
pub const EXPRESSIVE_SETUP: Rect = (734., 250., 120., 24.);
pub fn gesture_mode_btn(row: usize) -> Rect {
    let y = gesture_row(row, row).1;
    (250., y + 9., 132., 28.)
}
pub fn gesture_recipe_btn(row: usize) -> Rect {
    let y = gesture_row(row, row).1;
    (392., y + 9., 200., 28.)
}
pub fn gesture_formula_btn(row: usize) -> Rect {
    let y = gesture_row(row, row).1;
    (392., y + 9., 466., 28.)
}
pub fn gesture_graph_rect(row: usize, mode: crate::studio::ExpressionMode, editing_expr: bool) -> Rect {
    let y = gesture_row(row, row).1;
    let top = y + if editing_expr { 70. } else { 48. };
    let bottom = match mode {
        crate::studio::ExpressionMode::Direct => y + 436.,
        crate::studio::ExpressionMode::Formula => gesture_rise_btn(row).1 - 14.,
        crate::studio::ExpressionMode::Shaped => gesture_driver_btn(row).1 - 12.,
    };
    (36., top, 822., bottom - top)
}
pub fn gesture_driver_btn(row: usize) -> Rect {
    let y = gesture_row(row, row).1;
    (36., y + 302., 405., 30.)
}
pub fn gesture_combine_btn(row: usize) -> Rect {
    let y = gesture_row(row, row).1;
    (453., y + 302., 405., 30.)
}
pub fn gesture_bar(row: usize, bar: usize) -> Rect {
    let y = gesture_row(row, row).1;
    (36. + bar as f32 * 279., y + 344., 264., 42.)
}
pub fn gesture_rise_btn(row: usize) -> Rect {
    let y = gesture_row(row, row).1;
    (36., y + 398., 405., 32.)
}
pub fn gesture_persist_btn(row: usize) -> Rect {
    let y = gesture_row(row, row).1;
    (453., y + 398., 405., 32.)
}
pub const FORMULA_CHIPS: [&str; 13] = [
    "z", "dz", "s", "key", "gate", "v", "l1", "e1", "glide", "bend", "size", "span", "gr",
];
pub fn formula_chip(row_y: f32, i: usize) -> Rect {
    (36. + i as f32 * 56., row_y + 41., 50., 22.)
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
    let (x, y, w, _) = osc_header(j);
    let width = w * 0.5 - 7.;
    (x + w - 7. - width, y + 6., width, 28.)
}
pub fn osc_wave_for(j: usize, live: bool) -> Rect {
    let (x, y, w, h) = osc_column(j);
    let top = if live {
        let (_, cy, _, ch) = osc_capture_rect(j);
        cy + ch + 4.
    } else {
        y + osc_header(j).3 + 4.
    };
    (x + 7., top, w - 14., y + h - 6. - top)
}
#[cfg(test)]
pub fn osc_wave(j: usize) -> Rect {
    osc_wave_for(j, false)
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

pub const FILTER_BUS: Rect = (16., 537., 858., 115.);
pub const FILTER_CHAIN_SWITCH: Rect = (28., 558., 182., 24.);
pub const FILTER_CHAIN_PARALLEL: Rect = (28., 558., 91., 24.);
pub const FILTER_CHAIN_SERIAL: Rect = (119., 558., 91., 24.);
pub const FILTER_BLEND: Rect = (226., 560., 132., 88.);
pub const FILTER_BUS_STEREO: Rect = (366., 562., 90., 82.);
pub const FILTER_LOOP_DIVIDER_X: f32 = 464.;
pub const FILTER_LOOP_TOGGLE: Rect = (474., 546., 160., 26.);
pub const FILTER_LOOP_TRACKS: Rect = (474., 580., 390., 65.);
pub fn filter_return_link(j: usize) -> Rect {
    (476. + j as f32 * 130., 585., 122., 54.)
}
pub fn filter_power(j: usize, expanded: usize) -> Rect {
    let (_, y, ..) = filter_row(j, expanded);
    (21., y + if j == expanded { 9. } else { 10. }, 25., 26.)
}
pub fn filter_row(j: usize, expanded: usize) -> Rect {
    let mut y = 64.;
    for i in 0..j {
        y += if i == expanded { 322. } else { 56. } + 16.;
    }
    let h = if j == expanded { 322. } else { 56. };
    (16., y, 858., h)
}
pub fn filter_serial_arrow(link: usize, expanded: usize) -> Rect {
    let (_, y, _, h) = filter_row(link, expanded);
    (28., y + h, 146., 16.)
}
pub fn filter_plot(j: usize, expanded: usize) -> Rect {
    let (_, y, _, _) = filter_row(j, expanded);
    if j == expanded {
        (28., y + 43., 424., 175.)
    } else {
        (114., y + 7., 120., 42.)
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
    (28., y + 224., 154., 92.)
}
pub fn filter_sends(j: usize, expanded: usize) -> Rect {
    let (_, y, _, _) = filter_row(j, expanded);
    if j == expanded {
        (114., y + 6., 338., 28.)
    } else {
        (244., y + 14., 326., 28.)
    }
}
pub fn filter_spread_bar(j: usize) -> Rect {
    let (_, y, _, _) = filter_row(j, j);
    (476., y + 6., 154., 28.)
}
pub fn filter_spread_grid(j: usize) -> Rect {
    let (_, y, _, _) = filter_row(j, j);
    (638., y + 6., 222., 28.)
}
pub fn filter_drive_place(j: usize) -> Rect {
    let (_, y, _, _) = filter_row(j, j);
    (770., y + 202., 90., 28.)
}
pub fn filter_expand_btn(j: usize, expanded: usize) -> Rect {
    let (_, y, _, h) = filter_row(j, expanded);
    (776., y + (h - 28.) * 0.5, 84., 28.)
}
pub fn is_send(k: usize) -> bool {
    (SEND..FX).contains(&k) || (SEND3..SEND3 + 4).contains(&k)
}
/// Visit interactive filter controls for the current expanded filter plus all sends and bus controls.
pub fn filter_bars_view(expanded: usize, mut visit: impl FnMut(usize, Rect, &'static str)) {
    for j in 0..FILTERS {
        let (left, top, width, height) = filter_sends(j, expanded);
        let left = left + 22.;
        let width = width - 22.;
        let narrow = ((width - 104.) / 3.).floor();
        for (i, label) in ["A", "B", "C", "Feed"].into_iter().enumerate() {
            let x = left + narrow * i as f32;
            let w = if i == 3 { width - narrow * 3. } else { narrow - 3. };
            visit(FILTER_SENDS[j] + i, (x, top, w, height), label);
        }
    }
    let j = expanded;
    let y = filter_row(j, j).1;
    visit(FILTER_TRACKS[j], (192., y + 232., 124., 78.), "Tracking");
    visit(FILTER_MIX[j], (324., y + 232., 128., 78.), "Mix");
    visit(FILTER_SPREAD[j], filter_spread_bar(j), "Spread");
    let t = FILTER_TONES[j];
    visit(t + 2, (476., y + 186., 156., 46.), "Amount");
    visit(t + 3, (640., y + 186., 122., 46.), "Shape");
    visit(t + 4, (476., y + 256., 122., 60.), "Return");
    visit(t + 5, (606., y + 256., 122., 60.), "Damp");
    visit(t + 6, (736., y + 256., 124., 60.), "Delay");

    visit(SERIES, (28., 587., 88., 59.), "F1 → F2");
    visit(PATHS, (122., 587., 88., 59.), "F2 → F3");
}

pub const RACK_VISIBLE: usize = 7;
pub const RACK_THIN_H: f32 = 28.;
pub const RACK_FULL_H: f32 = 73.;
pub const RACK_GAP: f32 = 4.;
const RACK_STEP: f32 = 79.;
pub const RACK_TRACK: Rect = (861., 104., 13., 548.);
pub const VOC_TOGGLE: Rect = (16., 64., 96., 28.);
pub const PRE_EQ_CLOSE_BTN: Rect = (120., 64., 156., 28.);

#[derive(Clone, Copy, Debug)]
pub struct RackEntry {
    pub slot: usize,
    pub unit: usize,
    pub y: f32,
    pub h: f32,
    pub open: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct RackLayout {
    pub entries: [RackEntry; UNITS],
    pub total_height: f32,
}

impl RackLayout {
    pub fn build(order: crate::effects::Order, open: [bool; UNITS]) -> Self {
        let ids = order.ids();
        let mut y = 0.;
        let mut entries = [RackEntry {
            slot: 0,
            unit: 0,
            y: 0.,
            h: RACK_THIN_H,
            open: false,
        }; UNITS];
        for (slot, &unit) in ids.iter().enumerate() {
            let is_open = open[unit];
            let h = if is_open { RACK_FULL_H } else { RACK_THIN_H };
            entries[slot] = RackEntry {
                slot,
                unit,
                y,
                h,
                open: is_open,
            };
            y += h + RACK_GAP;
        }
        let total_height = (y - RACK_GAP).max(0.);
        Self {
            entries,
            total_height,
        }
    }

    pub fn max_scroll(&self) -> f32 {
        (self.total_height - RACK_TRACK.3).max(0.)
    }

    pub fn clamp_scroll(&self, scroll: f32) -> f32 {
        scroll.clamp(0., self.max_scroll())
    }

    pub fn row_rect(&self, slot: usize, scroll: f32) -> Rect {
        let e = self.entries[slot];
        (16., RACK_TRACK.1 + e.y - scroll, 840., e.h)
    }

    pub fn slot_at(&self, scroll: f32, x: f32, y: f32) -> Option<usize> {
        if !point_in_rect(x, y, (16., RACK_TRACK.1 - 1., 840., RACK_TRACK.3 + 2.)) {
            return None;
        }
        let cy = y - RACK_TRACK.1 + scroll;
        let half_gap = RACK_GAP * 0.5;
        for e in &self.entries {
            if cy >= e.y - half_gap && cy <= e.y + e.h + half_gap {
                return Some(e.slot);
            }
        }
        None
    }

    pub fn drop_slot(&self, scroll: f32, x: f32, y: f32) -> Option<usize> {
        if !point_in_rect(x, y, (16., RACK_TRACK.1 - 1., 840., RACK_TRACK.3 + 2.)) {
            return None;
        }
        let cy = y - RACK_TRACK.1 + scroll;
        self.entries
            .iter()
            .min_by(|a, b| {
                let da = ((a.y + a.h * 0.5) - cy).abs();
                let db = ((b.y + b.h * 0.5) - cy).abs();
                da.total_cmp(&db)
            })
            .map(|e| e.slot)
    }

    pub fn ensure_visible(&self, scroll: f32, slot: usize) -> f32 {
        let e = self.entries[slot];
        let mut s = scroll;
        if e.y < s {
            s = e.y;
        } else if e.y + e.h > s + RACK_TRACK.3 {
            s = e.y + e.h - RACK_TRACK.3;
        }
        self.clamp_scroll(s)
    }
}

pub fn insert_row(vis_slot: usize) -> Rect {
    (16., RACK_TRACK.1 + vis_slot as f32 * RACK_STEP, 840., RACK_FULL_H)
}
pub fn insert_control_in(row_top: f32, open: bool, column: usize) -> Rect {
    if column == crate::effects::POWER {
        if open {
            (38., row_top + 21., 28., 30.)
        } else {
            (38., row_top + 2., 28., 24.)
        }
    } else {
        // Keep Mix anchored at the right and use the spare room as a gutter.
        let x = if column == 5 { 756. } else { 286. + column as f32 * 91. };
        (x, row_top + 10., 88., 52.)
    }
}
pub fn rack_toggle_in(row_top: f32, open: bool) -> Rect {
    if open {
        (68., row_top + 26., 20., 20.)
    } else {
        (68., row_top + 4., 20., 20.)
    }
}
pub fn rack_thin_graph_btn(row_top: f32) -> Rect {
    (194., row_top + 4., 54., 20.)
}
pub fn insert_preview_in(row_top: f32) -> Rect {
    (173., row_top + 15., 105., 42.)
}
pub fn insert_preview_with_pre_eq_in(row_top: f32) -> Rect {
    (152., row_top + 14., 62., 44.)
}
pub fn rack_pre_eq_btn_in(row_top: f32) -> Rect {
    (218., row_top + 14., 60., 44.)
}
pub fn eq_link_in(row_top: f32) -> Rect {
    (170., row_top + 13., 110., 46.)
}
pub fn rack_mode_chip_in(row_top: f32) -> Rect {
    (76., row_top + 37., 98., 26.)
}
pub fn rack_chorus_chip_in(row_top: f32) -> Rect {
    (76., row_top + 38., 94., 25.)
}
pub fn rack_listen_in(row_top: f32) -> Rect {
    (180., row_top + 37., 94., 26.)
}
pub fn rack_source_in(row_top: f32) -> Rect {
    rack_listen_in(row_top)
}
pub fn insert_control(vis_slot: usize, column: usize) -> Rect {
    insert_control_in(insert_row(vis_slot).1, true, column)
}
pub fn insert_hit_layout(
    layout: &RackLayout,
    scroll: f32,
    x: f32,
    y: f32,
) -> Option<Hit> {
    let slot = layout.slot_at(scroll, x, y)?;
    let entry = layout.entries[slot];
    let top = RACK_TRACK.1 + entry.y - scroll;
    let u = entry.unit;
    if point_in_rect(x, y, insert_control_in(top, entry.open, crate::effects::POWER)) {
        return Some(Hit::Value(Value::Knob(effect(u) + crate::effects::POWER)));
    }
    if point_in_rect(x, y, rack_toggle_in(top, entry.open)) {
        return Some(Hit::RackToggle(u));
    }
    if !entry.open {
        if matches!(
            u,
            crate::effects::SHAPER
                | crate::effects::VOCODER
                | crate::effects::DELAY
                | crate::effects::REVERB
        ) && point_in_rect(x, y, rack_thin_graph_btn(top))
        {
            return Some(match u {
                crate::effects::VOCODER => Hit::VocToggle,
                crate::effects::DELAY => Hit::PreEqToggle(EqBus::DelayPre),
                crate::effects::REVERB => Hit::PreEqToggle(EqBus::ReverbPre),
                _ => Hit::RackSlot(slot),
            });
        }
        return if x < 192. {
            Some(Hit::Insert(slot))
        } else {
            Some(Hit::RackToggle(u))
        };
    }
    if u == crate::effects::CHORUS && point_in_rect(x, y, rack_chorus_chip_in(top)) {
        return Some(Hit::ChorusMode);
    }
    if u == crate::effects::DELAY && point_in_rect(x, y, rack_pre_eq_btn_in(top)) {
        return Some(Hit::PreEqToggle(EqBus::DelayPre));
    }
    if u == crate::effects::REVERB && point_in_rect(x, y, rack_pre_eq_btn_in(top)) {
        return Some(Hit::PreEqToggle(EqBus::ReverbPre));
    }
    if u == crate::effects::SHAPER && point_in_rect(x, y, eq_link_in(top)) {
        return Some(Hit::RackSlot(slot));
    }
    if u == crate::effects::VOCODER && point_in_rect(x, y, eq_link_in(top)) {
        return Some(Hit::VocToggle);
    }
    if u == crate::effects::SC_COMP && point_in_rect(x, y, rack_mode_chip_in(top)) {
        return Some(Hit::InputAction(InputControl::ScSource));
    }
    if u == crate::effects::SC_COMP && point_in_rect(x, y, rack_listen_in(top)) {
        return Some(Hit::InputAction(InputControl::ScListen));
    }
    if u == crate::effects::SPECTRAL && point_in_rect(x, y, rack_mode_chip_in(top)) {
        return Some(Hit::InputAction(InputControl::SpectralMode));
    }
    if u == crate::effects::SPECTRAL && point_in_rect(x, y, rack_source_in(top)) {
        return Some(Hit::InputAction(InputControl::SpectralSource));
    }
    insert_parameter_in(u, top, x, y).or_else(|| (x < 282.).then_some(Hit::Insert(slot)))
}
pub fn insert_parameter_in(unit: usize, row_top: f32, x: f32, y: f32) -> Option<Hit> {
    (0..STRIDE)
        .find(|&i| point_in_rect(x, y, insert_control_in(row_top, true, i)))
        .map(|i| Hit::Value(Value::Knob(effect(unit) + i)))
}
pub fn insert_parameter(unit: usize, row: usize, x: f32, y: f32) -> Option<Hit> {
    insert_parameter_in(unit, insert_row(row).1, x, y)
}
pub fn eq_row_parameter(slot: EqBus, row: usize, x: f32, y: f32) -> Option<Hit> {
    let base = eq_base(slot);
    (0..STRIDE)
        .find(|&i| point_in_rect(x, y, insert_control(row, i)))
        .map(|i| Hit::Value(Value::Knob(base + i)))
}

pub const BACK: Rect = (842., 731., 88., 27.);
pub const UNDO: Rect = (937., 731., 66., 27.);
pub const REDO: Rect = (1010., 731., 66., 27.);
pub const ECO: Rect = (1083., 731., 27., 27.);
pub const SETTINGS_COG: Rect = (1117., 731., 27., 27.);
pub const ROUTE_LINKS: [(Rect, Page, &str); 2] = [
    ((RAIL_IN_X, 617., RAIL_COL2_W, 24.), Page::Active, "Mod routes"),
    ((RAIL_IN_X + RAIL_COL2_W + RAIL_COL2_GAP, 617., RAIL_COL2_W, 24.), Page::Matrix, "Matrix"),
];
pub const PRESET_PANEL: Rect = (16., 64., 504., 588.);
pub const SETTINGS_PANEL: Rect = (532., 64., 342., 588.);
pub const VOICING: [(Rect, Option<crate::performance::Mode>); 4] = [
    ((555., 112., 112., 22.), None),
    ((669., 112., 56., 22.), Some(crate::performance::Mode::Poly)),
    ((727., 112., 58., 22.), Some(crate::performance::Mode::Mono)),
    (
        (787., 112., 64., 22.),
        Some(crate::performance::Mode::Legato),
    ),
];
pub const PRIORITY: Rect = (712., 78., 142., 24.);
pub const GLIDE_MODE: Rect = (728., 198., 48., 20.);
pub const GLIDE_CURVE: Rect = (780., 198., 68., 20.);
pub const GLIDE_BAR: Rect = (552., 148., 302., 76.);
pub const TAKEOVER: Rect = (720., 344., 134., 26.);
pub const ZONE: Rect = (654., 282., 114., 26.);
pub const RANGE: Rect = (774., 282., 80., 26.);
pub const SCALE: Rect = (712., 493., 74., 24.);
pub const EQUAL: Rect = (792., 493., 62., 24.);
pub const PROB_EXCITE_ON: Rect = (624., 534., 56., 24.);
pub const PROB_EXCITE_TARGET: Rect = (686., 534., 82., 24.);
pub const PROB_EXCITE_RATE: Rect = (774., 534., 80., 24.);
pub const PROB_EXCITE_PROB: Rect = (552., 564., 71., 24.);
pub const PROB_EXCITE_REG: Rect = (629., 564., 71., 24.);
pub const PROB_EXCITE_DRIVE: Rect = (706., 564., 71., 24.);
pub const PROB_EXCITE_QUANT: Rect = (783., 564., 71., 24.);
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
pub const VOC_ROUTING_BTN: Rect = (34., 118., 164., 32.);
pub const VOC_STEREO_BTN: Rect = (206., 118., 108., 32.);
// Paired Inputs. The modulation section and expanded destinations share
// the lower part of each bus, keeping both meters and the sends stationary.
pub const AUDIO_TRIGGER_ROW: Rect = (16., 64., 858., 60.);
pub const AUDIO_BUS_CARD: [Rect; 2] = [(16., 136., 423., 362.), (451., 136., 423., 362.)];
pub const AUDIO_SENDS: Rect = (16., 510., 858., 142.);
pub const AUDIO_FLOW: Rect = (795., 78., 67., 32.);
pub fn audio_trigger(i: usize) -> Rect {
    let (x, w) = [(131., 62.), (196., 61.), (260., 86.)][i];
    (x, 78., w, 32.)
}
pub const AUDIO_GATE_SRC_BTN: Rect = (359., 78., 84., 32.);
pub const AUDIO_GATE_PITCH_BTN: Rect = (451., 78., 86., 32.);
pub const AUDIO_GATE_BAR: Rect = (548., 74., 146., 40.);

pub fn audio_bus_gain(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 14., 220., 188., 40.)
}
pub fn audio_bus_width(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 221., 220., 188., 40.)
}
pub fn audio_bus_channel(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 18., 270., 156., 32.)
}
pub fn audio_bus_freeze(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 186., 270., 219., 32.)
}
pub fn audio_bus_handle(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 12., 335., 32., 34.)
}
pub fn audio_bus_feature(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 48., 335., 163., 34.)
}
pub fn audio_bus_stereo(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 305., 335., 100., 34.)
}
pub fn audio_bus_rate(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 14., 387., 395., 40.)
}
pub fn audio_disclosure(bus: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 12., 448., 399., 39.)
}
pub const AUDIO_ROWS: usize = 4;
pub fn audio_page(bus: usize, next: bool) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + if next { 336. } else { 300. }, 452., 32., 31.)
}
pub fn audio_destination(bus: usize, i: usize) -> Rect {
    (AUDIO_BUS_CARD[bus].0 + 12., 318. + i as f32 * 31., 399., 30.)
}

pub const AUDIO_THRU_BAR: Rect = (30., 598., 269., 40.);
pub const AUDIO_FEED_LINK: Rect = (323., 518., 97., 30.);
pub const AUDIO_BODY_LINK: Rect = (596., 518., 129., 30.);
pub const AUDIO_AUX_SEND_BTN: Rect = (329., 553., 240., 32.);
pub const AUDIO_BODY_EXCITE_BTN: Rect = (602., 553., 254., 32.);
pub const AUDIO_FEED_BAR: Rect = (325., 598., 248., 40.);
pub const AUDIO_BODY_EXCITE_BAR: Rect = (598., 598., 262., 40.);
pub fn osc_input_rect(j: usize) -> Rect {
    let (x, y, w, h) = osc_header(j);
    (x + 7., y + h, (w - 20.) * 0.5, 23.)
}
pub fn osc_capture_rect(j: usize) -> Rect {
    let (x, y, w, h) = osc_input_rect(j);
    (x + w + 6., y, w, h)
}
pub fn preset_row(i: usize) -> Rect {
    (32., PRESET_TRACK.1 + i as f32 * 41., 458., 38.)
}
pub fn fav_rect(i: usize) -> Rect {
    let (x, y, w, _) = preset_row(i);
    (x + w - 42., y + 6., 36., 26.)
}
pub fn preset_review_enabled() -> bool {
    cfg!(any(test, debug_assertions)) || option_env!("TABLEAU_PRESET_REVIEW") == Some("1")
}

// Protect the whole column from loading a potentially broken preset.
pub fn damage_rect(row: Rect, star: Rect) -> Option<Rect> {
    preset_review_enabled().then_some((star.0 - star.2, row.1, star.2, row.3))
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
    let row = j - 4;
    let y = mod_env_row(row, row).1;
    (if start { 518. } else { 640. }, y + 346., 114., 30.)
}
pub fn speed_bar(j: usize) -> Rect {
    let row = if j < 4 { j } else { j - 4 };
    let y = collapsible_row(row, row, 4, COLLAPSED_4).1;
    (36., y + 340., if j >= 4 { 470. } else { 718. }, 41.)
}
pub fn shape_buttons(j: usize) -> [(LfoButton, Rect); 4] {
    let row = if j < 4 { j } else { j - 4 };
    let y = collapsible_row(row, row, 4, COLLAPSED_4).1;
    [
        (LfoButton::Division, (512., y + 9., 98., 28.)),
        (LfoButton::Mode, (618., y + 9., 116., 28.)),
        (LfoButton::Key, (742., y + 9., 116., 28.)),
        (LfoButton::Reset, (766., y + 346., 92., 30.)),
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
    Pad,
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
            Self::Pad=>"Generate an offline stereo PadSynth sample from this frame (new phase seed each click) and load it looping.",
        }
    }
}
pub const TABLE_FIELDS: [Rect; 2] = [(578., 569., 252., 29.), (578., 604., 252., 29.)];
pub const TABLE_MODES: Rect = (578.0, 526.0, 175.0, 28.0);
pub const TABLE_TWEEN: Rect = (762.0, 496.0, 68.0, 28.0);
const fn table_segment(index: usize) -> Rect {
    let (x, y, w, h) = TABLE_MODES;
    (x + index as f32 * (w / 3.), y, w / 3., h)
}
pub const TABLE_TOOLS: [(TableTool, Rect); 8] = [
    (TableTool::Wave, table_segment(0)),
    (TableTool::Levels, table_segment(1)),
    (TableTool::Phase, table_segment(2)),
    (TableTool::Band, (759., 526., 71., 28.)),
    (TableTool::Tween, TABLE_TWEEN),
    (TableTool::Transform, (282., 593., 138., 28.)),
    (TableTool::Bake, (425., 593., 62., 28.)),
    (TableTool::Pad, (492., 593., 68., 28.)),
];
pub fn choice_button((x, y, w, _): Rect) -> Rect {
    (x + 5., y + 28., w - 10., 34.)
}
pub fn gen_button(gen_index: usize, i: usize) -> Rect {
    let y = macro_row(2 + gen_index, 2 + gen_index).1;
    let (x, w) = match i {
        2 => (242., 140.),
        3 => (390., 76.),
        4 => (474., 384.),
        _ => unreachable!(),
    };
    (x, y + 9., w, 28.)
}
pub fn macro_amount(s: usize) -> Rect {
    let j = s - 9;
    let y = macro_row(j, j).1;
    if j < 2 {
        (36., y + 238., 822., 40.)
    } else {
        (36., y + 340., 822., 40.)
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
pub const WIDE_ORBIT: Rect = (16. - LEFT, 64., 1128. + LEFT, 588.);
pub const ORBIT_GRAPH: Rect = (909., 376., 212., 212.);
pub const ORBIT_HIT: Rect = (899., 366., 232., 232.);
pub const ORBIT_MENU: Rect = (548., 280., 326., 254.);
pub const ORBIT_MENU_LOCK: Rect = (744., 291., 28., 28.);
pub const ORBIT_MENU_LATCH_LOCK: Rect = (712., 291., 28., 28.);

// Borderless Orbit controls. Shared by drawing and pointer routing.
pub const ORBIT_CX: f32 = SIZE.0 * 0.5 - LEFT;
pub const ORBIT_VIEW_HUD: Rect = (WIDE_ORBIT.0, 66., 380., 50.);
pub const ORBIT_BANK_SELECTOR: Rect = (22. - LEFT, 70., 169., 44.);
pub const ORBIT_VIEW_SOLAR: Rect = (201. - LEFT, 70., 82., 44.);
pub const ORBIT_VIEW_GALAXY: Rect = (286. - LEFT, 70., 96., 44.);
pub const ORBIT_CLEAR_SKY_BTN: Rect = (1100., 70., 44., 44.);
pub const ORBIT_LIVE_BUTTON: Rect = (1022., 70., 72., 44.);
pub const ORBIT_EXIT_SOLO: Rect = (1014., 70., 128., 44.);
pub const ORBIT_BIOSPHERES: Rect = (830., 70., 180., 44.);
pub const BIOSPHERE_LIST: Rect = (ORBIT_CX - 396., 117., 792., 67.);
pub fn biosphere_choice(index: usize) -> Rect {
    let (x, y, w, h) = BIOSPHERE_LIST;
    let width = w / crate::biosphere::Biosphere::ALL.len() as f32;
    (x + index as f32 * width, y, width, h)
}

pub const ORBIT_PRESET_DRAWER: Rect = (22. - LEFT, 119., 276., 522.);
pub const ORBIT_PRESET_COLLAPSE: Rect = (24. - LEFT, 124., 26., 32.);
pub const ORBIT_SAVE_DIRECT: Rect = (154. - LEFT, 591., 52., 32.);
pub const ORBIT_SAVE: Rect = (210. - LEFT, 591., 74., 32.);
pub const ORBIT_NAME_BOX: Rect = (32. - LEFT, 591., 174., 32.);
pub const ORBIT_SEARCH_BOX: Rect = (54. - LEFT, 124., 161., 32.);
pub const ORBIT_SEARCH_CLEAR: Rect = (192. - LEFT, 127., 22., 25.);
pub const ORBIT_SORT_BRIGHT: Rect = (216. - LEFT, 124., 71., 32.);
pub const ORBIT_LOAD_PARTS_BTN: Rect = (32. - LEFT, 160., 125., 34.);
pub const ORBIT_FILTER_FAV: Rect = (159. - LEFT, 160., 128., 34.);
pub const ORBIT_PRESET_ROWS: usize = 12;
pub const ORBIT_PRESET_ROWS_COMPACT: usize = 8;

pub fn orbit_preset_rows(load_parts_open: bool) -> usize {
    if load_parts_open {
        ORBIT_PRESET_ROWS_COMPACT
    } else {
        ORBIT_PRESET_ROWS
    }
}

pub fn orbit_preset_list_top(load_parts_open: bool) -> f32 {
    if load_parts_open {
        314.
    } else {
        199.
    }
}

pub fn orbit_preset_track(load_parts_open: bool) -> Rect {
    let top = orbit_preset_list_top(load_parts_open);
    let rows = orbit_preset_rows(load_parts_open) as f32;
    (ORBIT_PRESET_DRAWER.0 + 260., top, 12., rows * 32. - 3.)
}

pub fn orbit_preset_row(i: usize, load_parts_open: bool) -> Rect {
    let top = orbit_preset_list_top(load_parts_open);
    (ORBIT_PRESET_DRAWER.0 + 10., top + i as f32 * 32., 246., 30.)
}

pub fn orbit_preset_fav(i: usize, load_parts_open: bool) -> Rect {
    let (x, y, w, h) = orbit_preset_row(i, load_parts_open);
    (x + w - 28., y + 3., 24., h - 6.)
}

pub fn orbit_load_part_chip(i: usize) -> Rect {
    let col = (i % 3) as f32;
    let row = (i / 3) as f32;
    (
        ORBIT_PRESET_DRAWER.0 + 10. + col * 86.,
        198. + row * 26.,
        82.,
        22.,
    )
}
pub const ORBIT_LOAD_ALL: Rect = (ORBIT_PRESET_DRAWER.0 + 10., 253., 70., 24.);
pub const ORBIT_KEEP_TAILS: Rect = (ORBIT_PRESET_DRAWER.0 + 86., 253., 180., 24.);
pub const ORBIT_VOICING: [(Rect, Option<crate::performance::Mode>); 4] = [
    ((ORBIT_PRESET_DRAWER.0 + 60., 282., 50., 23.), None),
    (
        (ORBIT_PRESET_DRAWER.0 + 112., 282., 44., 23.),
        Some(crate::performance::Mode::Poly),
    ),
    (
        (ORBIT_PRESET_DRAWER.0 + 158., 282., 48., 23.),
        Some(crate::performance::Mode::Mono),
    ),
    (
        (ORBIT_PRESET_DRAWER.0 + 208., 282., 58., 23.),
        Some(crate::performance::Mode::Legato),
    ),
];

pub const ORBIT_TRANSPORT: Rect = (ORBIT_CX - 280., 572., 580., 72.);
pub const DOCK_LATCH_BTN: Rect = (ORBIT_CX - 266., 588., 72., 40.);
pub const DOCK_LATCH_LOCK: Rect = (ORBIT_CX - 194., 588., 26., 40.);
pub const DOCK_FADE_BAR: Rect = (ORBIT_CX - 164., 585., 128., 46.);
pub const DOCK_REC_BTN: Rect = (ORBIT_CX + 35., 589., 38., 38.);
pub const DOCK_PLAY_BTN: Rect = (ORBIT_CX - 33., 575., 66., 66.);
pub const DOCK_PLAYBACK_SEL: Rect = (ORBIT_CX + 74., 588., 84., 40.);
pub const DOCK_SPEED_SEL: Rect = (ORBIT_CX + 159., 588., 75., 40.);
pub const DOCK_ORBIT_LOCK: Rect = (ORBIT_CX + 235., 588., 24., 40.);
pub const DOCK_MORE_BTN: Rect = (ORBIT_CX + 260., 588., 36., 40.);
pub const ORBIT_MOTION: Rect = (828., 159., 302., 407.);
pub const DOCK_JITTER_BAR: Rect = (850., 217., 264., 51.);
pub const DOCK_OFFSET_BAR: Rect = (850., 271., 264., 51.);
pub const DOCK_PER_VOICE: Rect = (850., 322., 130., 34.);
pub const DOCK_CLOSE_LOOP: Rect = (988., 322., 126., 34.);
pub const DOCK_RESET: Rect = (1016., 177., 98., 36.);

pub fn orbit_motion_chip(idx: usize, expanded: bool) -> Rect {
    if expanded {
        (
            848. + (idx % 2) as f32 * 138.,
            413. + (idx / 2) as f32 * 42.,
            128.,
            40.,
        )
    } else {
        (
            562. + (idx % 3) as f32 * 101.,
            470. + (idx / 3) as f32 * 28.,
            96.,
            24.,
        )
    }
}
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
pub const LOW_PANEL: Rect = (306.0, 75.0, 274.0, 128.0);
pub const HIGH_PANEL: Rect = (590.0, 75.0, 275.0, 128.0);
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
pub const SCAN_PLOT: Rect = (282.0, 276.0, 548.0, 205.0);
pub fn orbit_screen((x, y, w, h): Rect, v: [f32; 2]) -> (f32, f32) {
    (x + w * v[0], y + h * v[1])
}
pub fn panel_button(i: usize) -> Rect {
    match i {
        0 => (1033., 610., 30., 30.),
        1 => (1067., 610., 30., 30.),
        6 => (1101., 610., 30., 30.),
        4 => (1073., 334., 27., 27.),
        2 => (1104., 334., 27., 27.),
        3 => (777., 291., 82., 28.),
        7 => (562., 426., 144., 34.),
        8 => (716., 426., 144., 34.),
        _ => unreachable!(),
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbExciteControl {
    Enabled,
    Target,
    Rate,
    Probability,
    Regularity,
    Drive,
    Quantize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryControl {
    Target,
    Learn,
    Clear,
}
pub fn library_option(i: LibraryControl) -> Rect {
    match i {
        LibraryControl::Target => (602., 605., 116., 28.),
        LibraryControl::Learn => (724., 605., 94., 28.),
        LibraryControl::Clear => (822., 605., 24., 28.),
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
    (602., y + 58., 132., 104.)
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
pub const FLOW_EQ_CARD: [Rect; 2] = [(16., 409., 424., 243.), (450., 409., 424., 243.)];
pub fn flow_eq_power(slot: usize) -> Rect {
    let (x, y, ..) = FLOW_EQ_CARD[slot];
    (x + 10., y + 7., 24., 24.)
}
pub fn flow_eq_graph(slot: usize) -> Rect {
    let (x, y, w, ..) = FLOW_EQ_CARD[slot];
    (x + 34., y + 36., w - 46., 128.)
}
pub fn flow_eq_knob(slot: usize, col: usize) -> Rect {
    let (x, y, w, h) = FLOW_EQ_CARD[slot];
    let cell_w = (w - 16.) / 6.;
    (x + 8. + col as f32 * cell_w, y + h - 66., cell_w - 2., 60.)
}
pub const MOD_ROW_HEIGHT: f32 = 66.;
pub const MATRIX_LEFT: f32 = 366.;
pub const MATRIX_WIDTH: f32 = 165.;
pub const PATH_AUX: Rect = (26., 72., 96., 26.);
pub const PATH_MAIN: Rect = (130., 72., 104., 26.);
pub const PATH_DIRECT: Rect = (250., 72., 122., 26.);
pub const PATH_MIX_NODE: Rect = (510., 210., 18., 20.);
pub const BODY_LINK: Rect = (532., 199., 84., 42.);
pub fn path_body(place: crate::studio::BodyPlace) -> Rect {
    match place {
        crate::studio::BodyPlace::PreFilters | crate::studio::BodyPlace::Parallel => {
            (532., 326., 84., 42.)
        }
        crate::studio::BodyPlace::PostFilters => BODY_LINK,
    }
}
pub const DRIVE_PANEL: Rect = (250., 122., 122., 264.);
pub const PATH_EXCITE: Rect = (528., 266., 92., 26.);
pub const PATH_PRE_EQ: Rect = (632., 199., 54., 42.);
pub const PATH_FX: Rect = (700., 199., 58., 42.);
pub const PATH_POST_EQ: Rect = (772., 199., 54., 42.);
pub const PATH_OUT: Rect = (836., 199., 30., 42.);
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
    (26., 124. + 68. * i as f32, 156., 56.)
}
pub fn feed_level() -> Rect {
    let (x, y, w, h) = path_preview(3);
    (x + 92., y, w - 92., h)
}
pub fn path_filter(j: usize) -> Rect {
    (392., path_preview(j).1 + 7., 114., 42.)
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
