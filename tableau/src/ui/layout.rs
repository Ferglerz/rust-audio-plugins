use crate::assets::Kind;
use crate::patch::*;
use pleasant_ui::point_in_rect;

pub type Rect = (f32, f32, f32, f32);
// Both left views share one rail. All editor input stays in center-local coordinates.
pub const RAIL_WIDTH: f32 = 176.;
pub const LEFT: f32 = RAIL_WIDTH + 12.;
pub const SIZE: (f32, f32) = (1160. + LEFT, 764.);
pub const ECO: Rect = (183. - LEFT, 14., 65., 30.);
pub const THEME: Rect = (1058., 14., 86., 29.);
pub const KEYS: Rect = (16. - LEFT, 664., 1128. + LEFT, 60.);
pub const SIDE: Rect = (886., 64., 258., 588.);
pub const OUTPUT: Rect = (853., 10., 184., 38.);
pub const PRESET: Rect = (16. - LEFT, 6., 157., 48.);
pub const ROUTING: Rect = (746., 15., 99., 28.);
pub const FADE: Rect = (900., 607., 230., 38.);
pub const SET_BASE: Rect = (1041., 108., 90., 28.);
pub const LIVE_BUTTON: Rect = (899., 108., 64., 28.);
pub const BASE_BUTTON: Rect = (970., 108., 64., 28.);
pub const CANCEL: Rect = (1064., 73., 67., 26.);
pub const CLEAR: Rect = (986., 73., 71., 26.);
pub const AMP_PANEL: Rect = (16., 522., 858., 130.);
pub const ENV_PLOT: Rect = (28., 558., 280., 83.);
pub const STAGES: [usize; 8] = [DRIVE_A, DRIVE_B, DRIVE_C, MIX, FILTER, DRIVE2, DRIVE3, AMP];
pub const MOD_STRIP: Rect = (16. - LEFT, 64., RAIL_WIDTH, 588.);
pub fn rail_tab(inspector: bool) -> Rect {
    (MOD_STRIP.0 + 4. + 86. * f32::from(inspector), 69., 82., 28.)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    Filters,
    Paths,
    Body,
    Unison(usize),
    Sources(usize),
    #[default]
    Oscillators,
    Effects,
    Matrix,
    Motion(usize),
    Settings,
    Library,
    Active,
}
pub const TABS: [(Page, &str); 5] = [
    (Page::Oscillators, "Voice"),
    (Page::Motion(0), "Motion"),
    (Page::Effects, "Effects"),
    (Page::Active, "Routes"),
    (Page::Settings, "Settings"),
];
impl Page {
    pub fn section(self) -> Self {
        use Page::*;
        match self {
            Sources(_) | Body | Filters | Paths | Unison(_) => Oscillators,
            Motion(_) => Motion(0),
            Matrix => Active,
            page => page,
        }
    }
    pub fn editors(self) -> &'static [(Page, &'static str)] {
        use Page::*;
        match self.section() {
            Oscillators => &[
                (Oscillators, "Oscillators"),
                (Sources(0), "Sources"),
                (Unison(0), "Unison"),
                (Filters, "Filters"),
                (Paths, "Paths"),
            ],
            Active => &[(Active, "Assignments"), (Matrix, "Matrix")],
            _ => &[],
        }
    }
    pub fn section_index(self) -> Option<usize> {
        TABS.iter().position(|&(p, _)| p == self.section())
    }
    pub fn position(self) -> (Option<usize>, usize) {
        let index = self
            .editors()
            .iter()
            .position(|&(p, _)| {
                p == if matches!(self, Page::Unison(_)) {
                    Page::Unison(0)
                } else if matches!(self, Page::Sources(_)) {
                    Page::Sources(0)
                } else if self == Page::Body {
                    Page::Paths
                } else {
                    self
                }
            })
            .unwrap_or(0);
        (self.section_index(), index)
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
    Page(Page),
    Theme,
    History(bool),
    Mode(usize),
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
    FilterTag(usize),
    FilterFav,
    FilterAll,
    FilterMode,
    PresetTag(usize),
    LoadPart(usize),
    LoadAll,
    Search,
    ClearSearch,
    SaveDirect,
    ImportPreset,
    Refresh,
    Eco,
    EqToggle,
    VocToggle,
    RackSlot(usize),
    InputAction(InputControl),
    CaptureLive(usize, bool),
    OscInputBus(usize),
    Engine(usize),
    EqPoint(usize),
    Rail(bool),
    EditSource(usize),
    Oscillator(usize),
    Offset(usize, usize, usize),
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
    Pencil,
    MotionGraph,
    Generator(usize),
    Capture,
    Network(usize),
    FilterFm,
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
    SetBase,
    Cancel,
    Clear,
    Piano,
    Envelope,
    EnvPoint(usize, usize),
}

pub fn tab(i: usize) -> Rect {
    let width = 658. / TABS.len() as f32;
    (70. + i as f32 * width, 3., width, 27.)
}
pub fn editor_tab(page: Page, i: usize) -> Rect {
    let cols = page.editors().len() as f32;
    let width = (658. / cols).min(134.);
    (
        70. + (658. - width * cols) * 0.5 + i as f32 * width,
        33.,
        width,
        25.,
    )
}
pub fn row(slot: usize) -> Rect {
    (897., 141. + 48. * slot as f32, 236., 46.)
}
pub fn full_arm(slot: usize) -> Rect {
    (984., row(slot).1 + 7., 57., 33.)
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
    (1045., row(slot).1, 88., 46.)
}

/// Source IDs are stable host IDs. The display order groups related gestures.
pub fn source(s: usize) -> Rect {
    let l = MOD_STRIP.0 + 5.;
    let width = MOD_STRIP.2 - 10.;
    let line = |y, h| (l, y, width, h);
    let half = |i: usize, y, h| {
        (
            l + (i % 2) as f32 * (width * 0.5 + 1.),
            y,
            width * 0.5 - 1.,
            h,
        )
    };
    match s {
        0 | 1 => line(102. + s as f32 * 23., 23.),
        15 | 16 => line(148. + (s - 15) as f32 * 23., 23.),
        2 => line(198., 22.),
        5 | 6 | 17..=20 => {
            let i = if s < 7 { s - 5 } else { s - 15 };
            half(i, 220. + 22. * (i / 2) as f32, 22.)
        }
        3 | 4 => half(s - 3, 290., 22.),
        13 | 14 => half(s - 13, 312., 22.),
        21 | 22 => half(s - 21, 334., 22.),
        23 | 24 => line(362. + (s - 23) as f32 * 24., 24.),
        7 | 8 => half(s - 7, 416., 40.),
        9..=12 => line(464. + (s - 9) as f32 * 26., 26.),
        25 | 26 => line(578. + (s - 25) as f32 * 30., 28.),
        _ => unreachable!(),
    }
}
pub fn source_link(s: usize) -> Option<Rect> {
    let (x, y, w, h) = source(s);
    matches!(s, 0..=2 | 5 | 6 | 9..=12 | 15..=20 | 23..=26).then_some((x + w - 20., y, 20., h))
}
pub fn macro_bar(j: usize) -> Rect {
    let (x, y, w, h) = source(9 + j);
    (x + 67., y, w - 87., h)
}
pub const MOTION_PANEL: Rect = (16., 64., 858., 588.);
pub const MOTION_AMOUNT: Rect = (35., 598., 820., 41.);
pub const MOTION_KNOBS: Rect = (16., 546., 858., 104.);
pub const GENERATOR_GRAPH: Rect = (36., 128., 818., 446.);
pub fn curve(_j: usize) -> Rect {
    (36., 129., 818., 442.)
}
pub const AUX_PLOT: Rect = (36., 125., 818., 404.);
pub fn env_start(s: usize) -> usize {
    if s == 2 {
        ATTACK
    } else {
        ENV2 + (s - 5) * 4
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputControl {
    Channel(usize),
    Feature(usize),
    StereoEnv(usize),
    Thru,
    GateSource,
    GatePitch,
    AuxSend,
    BodyExcite,
    ScSource,
    VocRouting,
    VocStereo,
    SpectralMode,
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
        (LfoButton::Division, (414., 79., 88., 30.)),
        (LfoButton::Mode, (510., 79., 108., 30.)),
        (LfoButton::Key, (626., 79., 104., 30.)),
        (LfoButton::Stereo, (738., 79., 116., 30.)),
        (LfoButton::Reset, (764., 600., 90., 31.)),
    ]
}
pub fn motion_bar(i: usize) -> Rect {
    if i >= RANDOM {
        let (x, y, w, _) = source(7 + i - RANDOM);
        return (x + 5., y + 18., w - 10., 20.);
    }
    (36. + ((i - RATE_1) % 2) as f32 * 364., 596., 340., 41.)
}
pub const MAPPING: Rect = (288., 599., 103., 33.);
pub const MORPH_JUMP: Rect = (16., 64., 142., 30.);
pub const GROUP_MENU: Rect = (604., 64., 270., 30.);
pub const MATRIX_ROWS: usize = 14;
pub const MATRIX_KEYS: [usize; N - 16] = {
    let mut keys = [0; N - 16];
    let (mut i, mut n) = (0, 0);
    while i < N {
        if !retired(DESTINATIONS[i]) {
            keys[n] = DESTINATIONS[i];
            n += 1;
        }
        i += 1;
    }
    assert!(n == keys.len());
    keys
};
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
    "L1", "L2", "Amp", "Vel", "Whl", "E2", "E3", "Hold", "Smth", "M1", "M2", "M3", "M4", "Prs",
    "Sld", "L3", "L4", "E4", "E5", "E6", "E7", "Key", "Strk", "G1", "G2", "In", "Aux",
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
    (155. + s as f32 * 25.85, 135. + row as f32 * 32., 24.4, 28.)
}

/// Drawing, hit testing and route overlays all use the same control rectangles.
pub fn primary(j: usize, kind: Kind) -> Option<(usize, &'static str)> {
    Some(match kind {
        Kind::Sample => (grain(j), "Cloud"),
        Kind::Granular => (grain(j) + 1, "Position"),
        Kind::Additive => (additive(j), "Partials"),
        Kind::Resynthesis => (scan(j) + 1, "Scan"),
        Kind::Table => (POSITIONS[j], "Position"),
        Kind::Pulse => (POSITIONS[j], "Pulse width"),
        Kind::Fm => (POSITIONS[j], "Index"),
        Kind::Dsf => (POSITIONS[j], "Brightness"),
        _ => return None,
    })
}
pub fn knobs(page: Page, visit: impl FnMut(usize, Rect, &'static str)) {
    knobs_for(page, [Kind::Table; 3], visit)
}
pub fn knobs_for(page: Page, engines: [Kind; 3], mut visit: impl FnMut(usize, Rect, &'static str)) {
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
    // A shaper consists of a draggable transfer plot and a two-axis pad.
    let stage = |visit: &mut dyn FnMut(usize, Rect, &'static str),
                 drive: usize,
                 r: Rect,
                 pad: Rect,
                 name| {
        visit(drive, r, name);
        visit(drive + 1, pad, "Curve");
    };
    let row_stage = |visit: &mut dyn FnMut(usize, Rect, &'static str), drive: usize, j: usize| {
        let y = voice_row(j).1;
        stage(
            visit,
            drive,
            (737., y + 6., 125., 54.),
            (733., y + 60., 133., 88.),
            "Drive",
        );
    };
    match page {
        Page::Oscillators => {
            for (j, pos) in POSITIONS.into_iter().enumerate() {
                let x = osc_column(j).0 + 10.;
                let u = stack(j);
                let g = grain(j);
                let a = additive(j);
                let b = scan(j);
                let field = |col: usize, row: usize| {
                    (x + 134. * col as f32, 243. + 42. * row as f32, 128., 36.)
                };
                visit(pos + 1, field(0, 0), "Pitch");
                visit(pos + 2, field(1, 0), "Fine");
                if engines[j].cyclic() {
                    if engines[j] == Kind::Table {
                        visit(u + 3, field(0, 1), "Spectral");
                        visit(u + 4, field(1, 1), "Phase warp");
                    } else if engines[j] == Kind::Dsf {
                        visit(u + 3, field(0, 1), "Ratio");
                        visit(u + 4, field(1, 1), "Tilt");
                    }
                } else {
                    let keys = match engines[j] {
                        Kind::Sample => [trim(j), trim(j) + 1, PLAYBACK + j, g + 2, g + 6],
                        Kind::Granular => [g, g + 4, g + 2, g + 3, g + 6],
                        Kind::Additive => [a + 1, a + 2, a + 3, a + 4, a + 5],
                        _ => [b + 2, b + 3, b, b + 4, b + 6],
                    };
                    for (i, key) in keys.into_iter().enumerate() {
                        let r = if i < 2 {
                            field(i, 1)
                        } else {
                            (x + 89. * (i - 2) as f32, 327., 84., 36.)
                        };
                        visit(key, r, ENGINE_LABELS[engine_control(key).unwrap().1]);
                    }
                }
                for (i, label) in ["Pan", "Level"].into_iter().enumerate() {
                    visit(
                        pos + 3 + i,
                        field(i, if engines[j].cyclic() { 2 } else { 3 }),
                        label,
                    );
                }
                let top = if engines[j].cyclic() { 373. } else { 415. };
                stage(
                    &mut visit,
                    DRIVES[j],
                    (x, top, 123., 521. - top),
                    (x + 129., top, 133., 521. - top),
                    "Drive",
                );
            }
            stage(
                &mut visit,
                MIX,
                (28., 550., 106., 92.),
                (143., 548., 111., 96.),
                "Mix drive",
            );
            visit(AUX, (275., 551., 94., 90.), "Noise");
            let keys: [_; 5] = std::array::from_fn(|n| (SHAPE + 9 + n, NAMES[SHAPE + 9 + n]));
            group(&mut visit, (495., 551., 378., 94.), &keys);
        }
        Page::Filters => {
            for (j, drive) in FILTER_DRIVES.into_iter().enumerate() {
                row_stage(&mut visit, drive, j);
            }
            let keys = ["Stereo", "Crossfeed", "Loop drive", "Loop curve", "Loop HP"];
            let fields: [_; 5] = std::array::from_fn(|n| (PATHS + 1 + n, keys[n]));
            group(&mut visit, (333., 551., 428., 94.), &fields);
        }
        Page::Paths => {
            stage(
                &mut visit,
                AMP,
                (631., 541., 104., 92.),
                (744., 538., 119., 98.),
                "Amp drive",
            );
            group(
                &mut visit,
                (311., AMP_PANEL.1, 312., 114.),
                &[
                    (ATTACK, "Attack"),
                    (DECAY, "Decay"),
                    (SUSTAIN, "Sustain"),
                    (RELEASE, "Release"),
                ],
            );
            group(
                &mut visit,
                (PATH_AUDIO.0, PATH_AUDIO.1, PATH_AUDIO.2, 148.),
                &[(AUDIO, "LFO 1 rate"), (AUDIO + 1, "LFO 2 rate")],
            );
        }
        Page::Unison(j) => {
            let u = stack(j);
            group(
                &mut visit,
                STACK_PANEL,
                &[(u, "Voices"), (u + 1, "Detune"), (u + 2, "Spread")],
            );
            for (panel, [level, wave, shift]) in [(LOW_PANEL, LOWER[j]), (HIGH_PANEL, UPPER[j])] {
                group(
                    &mut visit,
                    panel,
                    &[(level, "Level"), (wave, "Wave"), (shift, "Shift")],
                );
            }
            let [depth, scatter, _, phase, _, _, rate] = VARIATION[j];
            group(
                &mut visit,
                PITCH_MOTION,
                &[
                    (depth, "Drift"),
                    (rate, "Rate"),
                    (scatter, "Scatter"),
                    (phase, "Free phase"),
                    (DRIFT_MIX + j, "Poly / Stack"),
                ],
            );
            group(
                &mut visit,
                VOICE_CHARACTER,
                &[(244, "Age"), (245, "Warmth")],
            );
            for (row, label) in SPREAD_LABELS.into_iter().enumerate() {
                visit(crate::unison::row_key(j, row), spread_row(row), label);
            }
        }
        Page::Body => {
            let start = BODY;
            for row in 0..2 {
                let keys: [_; 7] = std::array::from_fn(|j| {
                    let i = start + row * 7 + j;
                    (i, NAMES[i])
                });
                group(&mut visit, editor_row(row), &keys);
            }
        }
        Page::Sources(j) if !engines[j].cyclic() => {
            let p = POSITIONS[j];
            let line = |visit: &mut _, n, keys: [usize; 7]| {
                group(
                    visit,
                    engine_row(n),
                    &keys.map(|k| (k, ENGINE_LABELS[engine_control(k).unwrap().1])),
                )
            };
            if engines[j].player() {
                let g = grain(j);
                line(
                    &mut visit,
                    0,
                    [trim(j), trim(j) + 1, PLAYBACK + j, g, g + 1, g + 2, g + 3],
                );
                line(&mut visit, 1, std::array::from_fn(|i| g + 4 + i));
            } else {
                let start = if engines[j] == Kind::Additive {
                    additive(j)
                } else {
                    scan(j)
                };
                line(&mut visit, 1, std::array::from_fn(|i| start + i));
            }
            group(
                &mut visit,
                engine_row(2),
                &[
                    (p + 1, "Pitch"),
                    (p + 2, "Fine"),
                    (p + 3, "Pan"),
                    (p + 4, "Level"),
                ],
            );
        }
        Page::Sources(j) if engines[j] != Kind::Table => {
            let p = POSITIONS[j];
            if let Some(main) = primary(j, engines[j]) {
                group(&mut visit, (16., 435., 858., 106.), &[main]);
            }
            group(
                &mut visit,
                engine_row(2),
                &[
                    (p + 1, "Pitch"),
                    (p + 2, "Fine"),
                    (p + 3, "Pan"),
                    (p + 4, "Level"),
                ],
            );
        }
        Page::Sources(osc) => {
            let p = POSITIONS[osc];
            let u = stack(osc);
            group(
                &mut visit,
                engine_row(2),
                &[
                    (p + 1, "Pitch"),
                    (p + 2, "Fine"),
                    (p + 3, "Pan"),
                    (p + 4, "Level"),
                ],
            );
            group(
                &mut visit,
                (574., 412., 300., 106.),
                &[(u + 3, "Spectral"), (u + 4, "Phase warp")],
            );
        }
        Page::Motion(s @ (2 | 5 | 6)) => {
            let a = env_start(s);
            group(
                &mut visit,
                MOTION_KNOBS,
                &[
                    (a, "Attack"),
                    (a + 1, "Decay"),
                    (a + 2, "Sustain"),
                    (a + 3, "Release"),
                ],
            );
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
        | Page::Settings
        | Page::Library
        | Page::Motion(_)
        | Page::Active => {}
    }
}

#[cfg(test)]
pub fn hit(page: Page, armed: Option<usize>, x: f32, y: f32) -> Option<Hit> {
    hit_for(page, [Kind::Table; 3], armed, x, y)
}
pub fn hit_for(
    page: Page,
    engines: [Kind; 3],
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
        (THEME, Hit::Theme),
        (ECO, Hit::Eco),
        (UNDO, Hit::History(false)),
        (REDO, Hit::History(true)),
        (PRESET, Hit::Page(Page::Library)),
        (OUTPUT, Hit::Value(Value::Knob(OUT))),
        (KEYS, Hit::Piano),
        (FADE, Hit::Value(Value::Fade)),
        (ROUTING, Hit::FinishRouting),
        (SET_BASE, Hit::SetBase),
        (LIVE_BUTTON, Hit::Cue(LIVE)),
        (BASE_BUTTON, Hit::Cue(BASE)),
    ] {
        if over(r) {
            return Some(h);
        }
    }
    for (i, &(p, _)) in page.editors().iter().enumerate() {
        if over(editor_tab(page, i)) {
            return Some(Hit::Page(p));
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
    if over(CAPTURE) && armed.is_none() {
        return Some(Hit::Capture);
    }
    if over(ORBIT_HIT) {
        return Some(Hit::OrbitPad);
    }
    for i in 0..3 {
        if over(panel_button(i)) {
            return Some(Hit::OrbitButton(i));
        }
    }
    if over(orbit_control(202)) {
        return Some(Hit::Value(Value::Knob(202)));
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
    for open in [false, true] {
        if over(rail_tab(open)) {
            return Some(Hit::Rail(open));
        }
    }
    for k in RANDOM..=RANDOM + 1 {
        if over(motion_bar(k)) {
            return Some(Hit::Value(Value::Knob(k)));
        }
    }
    for j in 0..4 {
        if over(macro_bar(j)) {
            return Some(Hit::Value(Value::Macro(j)));
        }
    }
    for s in 0..SOURCES.len() {
        if source_link(s).is_some_and(over) {
            return Some(Hit::EditSource(s));
        }
        if over(source(s)) {
            return Some(Hit::Source(s));
        }
    }
    if let Page::Unison(j) = page {
        for osc in 0..3 {
            if over(osc_tab(osc)) {
                return Some(Hit::Page(Page::Unison(osc)));
            }
        }
        for row in 0..8 {
            let r = offset_grid(row);
            if over(r) {
                let v = (((x - r.0) * 16. / r.2) as usize).min(15);
                return Some(Hit::Offset(j, row, v));
            }
        }
    }
    let mut result = None;
    knobs_for(page, engines, |k, r, _| {
        if over(r) {
            result = Some(Hit::Value(Value::Knob(k)));
        }
    });
    if result.is_some() {
        return result;
    }
    match page {
        Page::Filters | Page::Paths | Page::Unison(_) | Page::Body => {
            if page == Page::Filters {
                if over(FILTER_BLEND) {
                    return Some(Hit::Value(Value::Knob(BLEND_X)));
                }
                if over(FILTER_FM) {
                    return Some(Hit::FilterFm);
                }
                if over(FILTER_RATES) {
                    return Some(Hit::Page(Page::Paths));
                }
                filter_bars(|k, r, _| {
                    if over(r) {
                        result = Some(Hit::Value(Value::Knob(k)));
                    }
                });
                if result.is_some() {
                    return result;
                }
                for j in 0..FILTERS {
                    if over(filter_plot(j)) {
                        return Some(Hit::Filter(j));
                    }
                    if over(core_pad(j)) {
                        return Some(Hit::Value(Value::Knob(core_axes(j)[0])));
                    }
                    for (n, key) in core_corners(j).into_iter().enumerate() {
                        if over(core_rect(j, n)) {
                            return Some(Hit::Value(Value::Knob(key)));
                        }
                    }
                }
            }
            if page == Page::Paths {
                if let Some(j) = (0..3).find(|&j| over(osc_rate(j))) {
                    return Some(Hit::OscRate(j));
                }
                if over(BODY_LINK) {
                    return Some(Hit::Page(Page::Body));
                }
                for j in 0..3 {
                    if over(network_tab(j)) {
                        return Some(Hit::Network(j));
                    }
                    if over(path_preview(j)) {
                        return Some(Hit::Oscillator(j));
                    }
                }
                if (0..FILTERS).any(|j| over(path_filter(j))) || over(PATH_SERIAL) {
                    return Some(Hit::Page(Page::Filters));
                }
                if over(ENV_PLOT) {
                    return Some(Hit::Envelope);
                }
                path_controls(|key, r| {
                    if over(r) {
                        result = Some(Hit::Value(Value::Knob(key)));
                    }
                });
                return result;
            }
            if page == Page::Body && over(BODY_BACK) {
                return Some(Hit::Page(Page::Paths));
            }
            if page == Page::Body && over(BODY_PLACE) {
                return Some(Hit::BodyPlace);
            }
            if page == Page::Paths && over(PATH_AMP_MODE) {
                return Some(Hit::AmpMode);
            }
        }
        Page::Motion(s) => {
            if over((28., 75., 174., 35.)) {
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
                        for k in [RATE_1 + j * 2, RATE_1 + j * 2 + 1] {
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
                2 | 5 | 6 if over(AUX_PLOT) => return Some(Hit::Source(s)),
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
                23 | 24 => {
                    for (r, h) in [
                        (GESTURE_MODE_BTN, Hit::GestureMode),
                        (GESTURE_RECIPE_BTN, Hit::GestureRecipe),
                        (GESTURE_FORMULA_BTN, Hit::Generator(4)),
                        (GESTURE_DRIVER_BTN, Hit::GestureDriver),
                        (GESTURE_COMBINE_BTN, Hit::GestureCombine),
                        (GESTURE_RISE_BTN, Hit::GestureRise),
                        (GESTURE_PERSIST_BTN, Hit::GesturePersist),
                        (GESTURE_BAR_0, Hit::GestureBar(0)),
                        (GESTURE_BAR_1, Hit::GestureBar(1)),
                        (GESTURE_BAR_2, Hit::GestureBar(2)),
                    ] {
                        if over(r) {
                            return Some(h);
                        }
                    }
                }
                _ => (),
            }
        }
        Page::Sources(osc) => {
            if let Some(j) = (0..3).find(|&j| over(osc_tab(j))) {
                return Some(Hit::Page(Page::Sources(j)));
            }
            if over(SOURCE_ENGINE) {
                return Some(Hit::Engine(osc));
            }
            let kind = engines[osc];
            if kind.file() || kind == Kind::Table {
                if over(IMPORT) {
                    return Some(Hit::Import);
                }
                if over(RESTORE) {
                    return Some(Hit::Restore);
                }
            }
            if kind == Kind::Resynthesis && over(SCAN_PLOT) {
                return Some(Hit::Wave(scan(osc) + 1));
            }
            if kind == Kind::Table {
                if over(FRAME_DELETE) {
                    return Some(Hit::DeleteFrame);
                }
                if over(FRAME_DUPLICATE) {
                    return Some(Hit::DuplicateFrame);
                }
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
                if over(PREVIEW) || over(FRAME_POSITION) {
                    return Some(Hit::Wave(POSITIONS[osc]));
                }
            }
        }
        Page::Settings => {
            for option in [
                LibraryControl::Target,
                LibraryControl::Learn,
                LibraryControl::Clear,
            ] {
                if over(library_option(option)) {
                    return Some(Hit::LibraryOption(option));
                }
            }
            for (i, r) in MODES_ROW.into_iter().enumerate() {
                if over(r) {
                    return Some(Hit::Mode(i));
                }
            }
            for (r, h) in [
                (GLIDE_BAR, Hit::Value(Value::Knob(GLIDE))),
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
        }
        Page::Active | Page::Matrix => (),
        Page::Library => {
            if over(FILTER_MODE) {
                return Some(Hit::FilterMode);
            }
            if over(FILTER_ALL) {
                return Some(Hit::FilterAll);
            }
            if over(FILTER_FAV) {
                return Some(Hit::FilterFav);
            }
            for i in 0..crate::program::TAGS.len() {
                if over(filter_tag_chip(i)) {
                    return Some(Hit::FilterTag(i));
                }
                if over(preset_tag_chip(i)) {
                    return Some(Hit::PresetTag(i));
                }
            }
            if over(LOAD_ALL_CHIP) {
                return Some(Hit::LoadAll);
            }
            for i in 0..LOAD_PARTS.len() {
                if over(load_part_chip(i)) {
                    return Some(Hit::LoadPart(i));
                }
            }
            if over(SEARCH_CLEAR) {
                return Some(Hit::ClearSearch);
            }
            if over(SEARCH_BOX) {
                return Some(Hit::Search);
            }
            for (r, h) in [
                (SAVE_DIRECT, Hit::SaveDirect),
                (SAVE, Hit::Save),
                (IMPORT_PRESET, Hit::ImportPreset),
                (REFRESH, Hit::Refresh),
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
        Page::Oscillators => {
            for (j, kind) in engines.into_iter().enumerate() {
                if over(osc_engine(j)) {
                    return Some(Hit::Engine(j));
                }
                if over(osc_edit(j)) {
                    return Some(Hit::Page(Page::Sources(j)));
                }
                if over(osc_wave(j)) || over(osc_position(j)) {
                    return Some(
                        primary(j, kind).map_or(Hit::Page(Page::Sources(j)), |(i, _)| Hit::Wave(i)),
                    );
                }
            }
            if over(TRANSFER) {
                return Some(Hit::Value(Value::Knob(knot(x))));
            }
        }
        Page::Effects => (),
    }
    None
}

pub const IMPORT: Rect = (663., 102., 110., 30.);
pub const RESTORE: Rect = (780., 102., 94., 30.);
pub const FRAME_STRIP: Rect = (29., 419., 522., 76.);
pub const FRAME_POSITION: Rect = (
    FRAME_STRIP.0,
    FRAME_STRIP.1 + FRAME_STRIP.3 + 4.,
    FRAME_STRIP.2,
    28.,
);
pub const FRAME_DUPLICATE: Rect = (365., 384., 96., 27.);
pub const FRAME_DELETE: Rect = (467., 384., 84., 27.);
pub const PERIOD: Rect = (535., 102., 120., 30.);
pub const PERIODS: [usize; 5] = [2048, 1024, 512, 256, 0];
pub const DRAWING: Rect = (29., 176., 522., 154.);
pub const PREVIEW: Rect = (588., 176., 272., 164.);
pub const SAMPLE_WAVE: Rect = (32., 183., 826., 110.);
pub fn engine_row(i: usize) -> Rect {
    (16., 324. + 111. * i as f32, 858., 106.)
}
pub const TRANSFER: Rect = (381., 570., 110., 68.);
pub const BODY_LINK: Rect = (780., 135., 80., 32.);
pub const BODY_BACK: Rect = (27., 73., 98., 30.);
pub const BODY_PLACE: Rect = (220., 73., 128., 30.);
pub const PATH_AMP_MODE: Rect = (165., 530., 116., 24.);
pub const SETTINGS_AMP_MODE: Rect = (34., 342., 120., 28.);
pub const SETTINGS_TOUCH_PERSIST: Rect = (162., 342., 116., 28.);
pub const EXPRESSIVE_SETUP: Rect = (286., 342., 138., 28.);
pub const GESTURE_MODE_BTN: Rect = (303., 79., 104., 30.);
pub const GESTURE_RECIPE_BTN: Rect = (415., 79., 180., 30.);
pub const GESTURE_FORMULA_BTN: Rect = (603., 79., 251., 30.);
pub const GESTURE_GRAPH: Rect = (36., 128., 818., 340.);
pub const GESTURE_DRIVER_BTN: Rect = (36., 484., 196., 32.);
pub const GESTURE_COMBINE_BTN: Rect = (242., 484., 196., 32.);
pub const GESTURE_RISE_BTN: Rect = (448., 484., 196., 32.);
pub const GESTURE_PERSIST_BTN: Rect = (654., 484., 200., 32.);
pub const GESTURE_BAR_0: Rect = (36., 530., 262., 42.);
pub const GESTURE_BAR_1: Rect = (314., 530., 262., 42.);
pub const GESTURE_BAR_2: Rect = (592., 530., 262., 42.);
pub const FORMULA_CHIPS: [&str; 8] = ["z", "dz", "s", "key", "gate", "v", "l1", "e1"];
pub fn formula_chip(i: usize) -> Rect {
    (36. + i as f32 * 56., 114., 50., 24.)
}
pub fn knot(x: f32) -> usize {
    SHAPE + crate::studio::pick((x - TRANSFER.0) / TRANSFER.2, 9)
}
pub const SOURCE_ENGINE: Rect = (16., 102., 147., 30.);
pub fn osc_column(j: usize) -> Rect {
    (osc_tab(j).0, 64., 282., 469.)
}
pub fn osc_engine(j: usize) -> Rect {
    (osc_column(j).0 + 62., 70., 112., 28.)
}
pub fn osc_edit(j: usize) -> Rect {
    let (x, y, w, h) = osc_engine(j);
    let left = x + w + 3.;
    (left, y, osc_column(j).0 + 274. - left, h)
}
pub fn osc_wave(j: usize) -> Rect {
    (osc_column(j).0 + 10., 106., 262., 90.)
}
pub fn osc_position(j: usize) -> Rect {
    (osc_column(j).0 + 10., 202., 262., 35.)
}

pub fn frame_index(x: f32, count: usize) -> usize {
    (((x - FRAME_STRIP.0) / FRAME_STRIP.2 * count as f32) as usize).min(count - 1)
}
// The first and last frame centers are the endpoints for playback.
pub fn frame_span(count: usize) -> (f32, f32) {
    let step = FRAME_POSITION.2 / count as f32;
    (FRAME_POSITION.0 + step * 0.5, FRAME_POSITION.2 - step)
}

pub const FILTER_BLEND: Rect = (183., 548., 149., 96.);
pub const ORDER_MENU: Rect = (28., 549., 146., 26.);
pub const FILTER_FM: Rect = (766., 559., 96., 32.);
pub const FILTER_RATES: Rect = (766., 603., 96., 30.);
pub fn voice_row(j: usize) -> Rect {
    (16., 64. + j as f32 * 159., 858., 151.)
}
pub fn filter_plot(j: usize) -> Rect {
    (28., voice_row(j).1 + 40., 179., 62.)
}
pub fn is_send(k: usize) -> bool {
    (SEND..FX).contains(&k) || (SEND3..CHAIN_ORDER).contains(&k)
}
pub fn horizontal_filter(k: usize) -> bool {
    is_send(k)
        || FILTER_MODELS.contains(&k)
        || FILTER_KEYS.iter().any(|&cut| k == cut || k == cut + 1)
        || matches!(k, SERIES | PATHS | CHAIN_ORDER)
}
/// Each row has a response column and its own four-corner core column.
/// The same compact fields handle automation, depth edits and route drops.
pub fn filter_bars(mut visit: impl FnMut(usize, Rect, &'static str)) {
    for (j, cut) in FILTER_KEYS.into_iter().enumerate() {
        let y = voice_row(j).1;
        for (i, label) in ["A", "B", "C", "Aux"].into_iter().enumerate() {
            visit(
                FILTER_SENDS[j] + i,
                (
                    95. + 64. * i as f32,
                    y + 6.,
                    if i == 3 { 85. } else { 59. },
                    27.,
                ),
                label,
            );
        }
        visit(cut, (217., y + 37., 154., 31.), "Cutoff");
        visit(cut + 1, (217., y + 71., 154., 31.), "Resonance");
        visit(FILTER_MODELS[j], (28., y + 109., 157., 36.), "Model");
        visit(cut + 2, (188., y + 106., 59., 39.), "Type");
        visit(FILTER_TRACKS[j], (249., y + 106., 65., 39.), "Tracking");
        visit(FILTER_MIX[j], (316., y + 106., 56., 39.), "Mix");
        let mut x = 389.;
        for (n, label) in ["Blend", "Input", "Shape", "Return", "Damp", "Delay"]
            .into_iter()
            .enumerate()
        {
            let w = [47., 44., 66., 49., 43., 64.][n];
            visit(FILTER_TONES[j] + 1 + n, (x, y + 106., w, 39.), label);
            x += w + 2.;
        }
    }
    visit(CHAIN_ORDER, ORDER_MENU, "Order");
    visit(SERIES, (28., 579., 146., 31.), "F1 → F2");
    visit(PATHS, (28., 613., 146., 31.), "F2 → F1");
}

pub const RACK_VISIBLE: usize = 7;
pub const RACK_TRACK: Rect = (861., 104., 13., 548.);
pub const EQ_TOGGLE: Rect = (16., 64., 90., 28.);
pub const VOC_TOGGLE: Rect = (110., 64., 96., 28.);
pub fn chain_item(slot: usize) -> Rect {
    (216. + slot as f32 * 66., 65., 60., 28.)
}
pub fn insert_row(vis_slot: usize) -> Rect {
    (16., 104. + vis_slot as f32 * 79., 840., 73.)
}
pub fn insert_control(vis_slot: usize, column: usize) -> Rect {
    let y = insert_row(vis_slot).1 + 7.;
    if column == crate::effects::POWER {
        (41., y + 14., 30., 30.)
    } else {
        (286. + column as f32 * 94., y + 3., 88., 52.)
    }
}
pub fn insert_slot(x: f32, y: f32) -> Option<usize> {
    if !point_in_rect(x, y, (16., 103., 840., 549.)) {
        return None;
    }
    Some((((y - 101.) / 79.) as usize).min(RACK_VISIBLE - 1))
}
pub fn insert_hit(order: crate::effects::Order, first: usize, x: f32, y: f32) -> Option<Hit> {
    let vis = insert_slot(x, y)?;
    let slot = (first + vis).min(UNITS - 1);
    let u = order.ids()[slot];
    if u == crate::effects::EQ && point_in_rect(x, y, eq_link(vis)) {
        return Some(Hit::EqToggle);
    }
    if u == crate::effects::VOCODER && point_in_rect(x, y, eq_link(vis)) {
        return Some(Hit::VocToggle);
    }
    if u == crate::effects::SC_COMP && point_in_rect(x, y, rack_mode_chip(vis)) {
        return Some(Hit::InputAction(InputControl::ScSource));
    }
    if u == crate::effects::SPECTRAL && point_in_rect(x, y, rack_mode_chip(vis)) {
        return Some(Hit::InputAction(InputControl::SpectralMode));
    }
    insert_parameter(u, vis, x, y).or_else(|| (x < 282.).then_some(Hit::Insert(slot)))
}
pub fn rack_mode_chip(vis_slot: usize) -> Rect {
    (76., insert_row(vis_slot).1 + 44., 86., 20.)
}
pub fn insert_parameter(unit: usize, row: usize, x: f32, y: f32) -> Option<Hit> {
    (0..STRIDE)
        .find(|&i| point_in_rect(x, y, insert_control(row, i)))
        .map(|i| Hit::Value(Value::Knob(effect(unit) + i)))
}

pub const UNDO: Rect = (1005., 731., 66., 27.);
pub const REDO: Rect = (1078., 731., 66., 27.);
pub const MODES_ROW: [Rect; 3] = [
    (34., 118., 124., 36.),
    (166., 118., 124., 36.),
    (298., 118., 124., 36.),
];
pub const GLIDE_BAR: Rect = (34., 179., 388., 43.);
pub const TAKEOVER: Rect = (222., 481., 193., 34.);
pub const ZONE: Rect = (34., 314., 212., 36.);
pub const RANGE: Rect = (254., 314., 168., 36.);
pub const SCALE: Rect = (468., 191., 190., 36.);
pub const EQUAL: Rect = (666., 191., 190., 36.);
pub const SAVE_DIRECT: Rect = (678., 78., 78., 30.);
pub const SAVE: Rect = (764., 78., 94., 30.);
pub const SEARCH_BOX: Rect = (348., 116., 496., 28.);
pub const SEARCH_CLEAR: Rect = (818., 118., 24., 24.);
pub const FILTER_MODE: Rect = (206., 77., 44., 22.);
pub const FILTER_ALL: Rect = (256., 77., 46., 22.);
pub const FILTER_FAV: Rect = (30., 106., 272., 26.);
pub const LOAD_ALL_CHIP: Rect = (242., 442., 60., 22.);
pub const IMPORT_PRESET: Rect = (30., 604., 132., 32.);
pub const REFRESH: Rect = (170., 604., 132., 32.);
pub const PRESET_ROWS: usize = 11;
// The expanded insert uses the bottom row for its normal rack controls.
// Its processing position is independent of this display row.
pub const EQ_ROW: usize = RACK_VISIBLE - 1;
pub const EQ_GRAPH: Rect = (74., 128., 766., 406.);
pub const EQ_MODEL: Rect = (139., 597., 139., 35.);
pub const VOC_ROUTING_BTN: Rect = (74., 108., 150., 28.);
pub const VOC_STEREO_BTN: Rect = (232., 108., 120., 28.);
pub const AUDIO_BUS_CARD: [Rect; 2] = [(36., 124., 400., 350.), (454., 124., 400., 350.)];
pub const AUDIO_GLOBAL_STRIP: Rect = (36., 488., 818., 144.);
pub fn audio_bus_gain(bus: usize) -> Rect {
    let r = AUDIO_BUS_CARD[bus];
    (r.0 + 18., r.1 + 92., 174., 42.)
}
pub fn audio_bus_width(bus: usize) -> Rect {
    let r = AUDIO_BUS_CARD[bus];
    (r.0 + 208., r.1 + 92., 174., 42.)
}
pub fn audio_bus_channel(bus: usize) -> Rect {
    let r = AUDIO_BUS_CARD[bus];
    (r.0 + 18., r.1 + 150., 174., 32.)
}
pub fn audio_bus_feature(bus: usize) -> Rect {
    let r = AUDIO_BUS_CARD[bus];
    (r.0 + 208., r.1 + 150., 174., 32.)
}
pub fn audio_bus_stereo(bus: usize) -> Rect {
    let r = AUDIO_BUS_CARD[bus];
    (r.0 + 18., r.1 + 196., 174., 30.)
}
pub fn audio_bus_freeze(bus: usize) -> Rect {
    let r = AUDIO_BUS_CARD[bus];
    (r.0 + 208., r.1 + 196., 174., 30.)
}
pub const AUDIO_THRU_BTN: Rect = (54., 522., 140., 32.);
pub const AUDIO_GATE_SRC_BTN: Rect = (204., 522., 120., 32.);
pub const AUDIO_GATE_PITCH_BTN: Rect = (334., 522., 120., 32.);
pub const AUDIO_THRU_BAR: Rect = (470., 516., 180., 42.);
pub const AUDIO_GATE_BAR: Rect = (662., 516., 174., 42.);
pub const AUDIO_AUX_SEND_BTN: Rect = (54., 576., 180., 32.);
pub const AUDIO_BODY_EXCITE_BTN: Rect = (248., 576., 180., 32.);
pub const AUDIO_BODY_EXCITE_BAR: Rect = (442., 570., 190., 42.);
pub const FILTER_AUX_SRC: Rect = (360., 559., 130., 28.);
pub const PATH_EXT_MAIN: Rect = (636., 474., 110., 34.);
pub const PATH_EXT_AUX: Rect = (752., 474., 110., 34.);
pub fn osc_bus_btn(j: usize) -> Rect {
    (osc_column(j).0 + 10., 202., 84., 30.)
}
pub fn osc_capture_sample(j: usize) -> Rect {
    (osc_column(j).0 + 100., 202., 84., 30.)
}
pub fn osc_capture_table(j: usize) -> Rect {
    (osc_column(j).0 + 190., 202., 82., 30.)
}
pub fn insert_preview(slot: usize) -> Rect {
    (173., insert_row(slot).1 + 15., 105., 42.)
}
pub fn eq_link(slot: usize) -> Rect {
    let (x, y, w, h) = insert_preview(slot);
    (x - 33., y, w + 33., h)
}
pub fn preset_row(i: usize) -> Rect {
    (348., 152. + i as f32 * 41., 496., 38.)
}
pub fn fav_rect(i: usize) -> Rect {
    (802., preset_row(i).1 + 6., 36., 26.)
}
pub fn filter_tag_chip(i: usize) -> Rect {
    let col = (i % 3) as f32;
    let row = (i / 3) as f32;
    (30. + col * 93., 138. + row * 31., 86., 25.)
}
pub fn preset_tag_chip(i: usize) -> Rect {
    let col = (i % 3) as f32;
    let row = (i / 3) as f32;
    (30. + col * 93., 306. + row * 30., 86., 24.)
}
pub fn load_part_chip(i: usize) -> Rect {
    let col = (i % 2) as f32;
    let row = (i / 2) as f32;
    (30. + col * 140., 472. + row * 33., 132., 27.)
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
            Self::Copy=>"Copy the selected frame for use in any oscillator.",
            Self::Paste=>"Replace the selected frame with the copied waveform.",
            Self::Tween=>"Interpolate all interior frames between the first and last using levels and shortest phase paths.",
            Self::Transform=>"Choose the spectral transform for all frames. Route to Spectral to blend it in per scene.",
            Self::Bake=>"Apply the full transform to this frame. Set Spectral to zero to hear just the baked result.",
        }
    }
}
pub const TABLE_TOOLS: [(TableTool, Rect); 9] = [
    (TableTool::Wave, (29., 338., 58., 29.)),
    (TableTool::Levels, (91., 338., 64., 29.)),
    (TableTool::Phase, (159., 338., 58., 29.)),
    (TableTool::Band, (221., 338., 88., 29.)),
    (TableTool::Copy, (327., 338., 62., 29.)),
    (TableTool::Paste, (393., 338., 66., 29.)),
    (TableTool::Tween, (463., 338., 88., 29.)),
    (TableTool::Transform, (588., 349., 184., 29.)),
    (TableTool::Bake, (778., 349., 82., 29.)),
];
pub fn choice_button((x, y, w, _): Rect) -> Rect {
    (x + 5., y + 28., w - 10., 34.)
}
pub fn editor_row(i: usize) -> Rect {
    (16., 421. + i as f32 * 119., 858., 112.)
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
pub const CAPTURE: Rect = (968., 74., 110., 26.);
pub const ORBIT_GRAPH: Rect = (909., 375., 212., 176.);
pub const ORBIT_HIT: Rect = (899., 365., 232., 196.);
pub const ORBIT_MENU: Rect = (548., 302., 326., 332.);
pub const ORBIT_OPTIONS: [usize; 9] = [199, 200, 198, 209, 201, 203, 204, 205, 206];
pub fn orbit_control(key: usize) -> Rect {
    match key {
        196 | 197 => (928. + 98. * (key - 196) as f32, 448., 76., 30.),
        202 => (900., 566., 230., 36.),
        201 => (562., 447., 298., 39.),
        _ => {
            let i = ORBIT_OPTIONS.iter().position(|&v| v == key).unwrap();
            let (row, y) = if i >= 5 { (i - 5, 520.) } else { (i, 355.) };
            (
                562. + 154. * (row % 2) as f32,
                y + 46. * (row / 2) as f32,
                144.,
                39.,
            )
        }
    }
}
pub const MOTION_GRAPH: Rect = (36., 124., 818., 265.);
pub fn osc_tab(j: usize) -> Rect {
    (16. + j as f32 * 288., 64., 282., 31.)
}
pub const LOW_PANEL: Rect = (16., 102., 228., 122.);
pub const HIGH_PANEL: Rect = (251., 102., 228., 122.);
pub const STACK_PANEL: Rect = (486., 102., 388., 122.);
pub const SPREAD_PANEL: Rect = (16., 231., 858., 294.);
pub const PITCH_MOTION: Rect = (16., 532., 590., 120.);
pub const VOICE_CHARACTER: Rect = (613., 532., 261., 120.);
pub fn voice_depth_rect(r: Rect, extra: bool) -> Rect {
    (r.0 + 6., r.1 + if extra { 45. } else { 0. }, r.2 - 12., 45.)
}
pub const SPREAD_LABELS: [&str; 5] = ["Pitch", "Pan", "Level", "Amp timing", "Filter cutoff"];
pub fn spread_row(i: usize) -> Rect {
    (24., SPREAD_PANEL.1 + 31. + 51. * i as f32, 168., 50.)
}
pub fn offset_grid(row: usize) -> Rect {
    let (_, y, _, h) = spread_row(row % 5);
    if row >= 5 {
        (491., y, 278., h)
    } else {
        (203., y, if row >= 3 { 566. } else { 278. }, h)
    }
}
pub const SCAN_PLOT: Rect = (32., 183., 826., 233.);
pub fn screen(v: [f32; 2]) -> (f32, f32) {
    let (x, y, w, h) = ORBIT_GRAPH;
    (x + w * v[0], y + h * v[1])
}
pub fn panel_button(i: usize) -> Rect {
    match i {
        0 => (971., 334., 79., 27.),
        1 => (1055., 334., 35., 27.),
        2 => (1095., 334., 36., 27.),
        3 => (777., 313., 82., 28.),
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
        LibraryControl::Target => (468., 314., 388., 36.),
        LibraryControl::Learn => (468., 386., 190., 36.),
        LibraryControl::Clear => (666., 386., 190., 36.),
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
pub fn core_pad(j: usize) -> Rect {
    (499., voice_row(j).1 + 9., 105., 92.)
}
pub fn core_rect(j: usize, n: usize) -> Rect {
    let (_, y, _, h) = core_pad(j);
    (
        if n.is_multiple_of(2) { 390. } else { 611. },
        if n < 2 { y } else { y + h - 26. },
        102.,
        26.,
    )
}
// Oscillators, insert folds and the post-filter stage use one diagram.
// The same rectangles are used for modulation, ordinary edits and menus.
pub const PATH_SIGNAL: Rect = (16., 64., 858., 252.);
pub const PATH_MATRIX: Rect = (16., 326., 596., 186.);
pub const PATH_AUDIO: Rect = (624., 326., 250., 186.);
pub const PATH_SERIAL: Rect = (600., 72., 154., 28.);
pub fn path_enabled(engines: [Kind; 3], key: usize) -> bool {
    if (CROSS..CROSS + 12).contains(&key) {
        return (key - CROSS) % 4 == 1 || engines[(key - CROSS) / 4].cyclic();
    }
    if (NETWORK..NETWORK + 18).contains(&key) {
        return engines[((key - NETWORK) % 9) / 3].cyclic();
    }
    true
}
pub fn path_y(i: usize) -> f32 {
    105. + i as f32 * 70.
}
pub fn osc_rate(j: usize) -> Rect {
    (29., path_y(j) + 33., 122., 27.)
}
pub fn path_preview(i: usize) -> Rect {
    (160., path_y(i), 78., 60.)
}
pub fn path_filter(j: usize) -> Rect {
    (609., path_y(j) + 12., 136., 36.)
}
pub fn path_controls(mut visit: impl FnMut(usize, Rect)) {
    for i in 0..3 {
        let y = path_y(i);
        visit(175 + i, (29., y, 122., 29.));
        for j in 0..3 {
            visit(cross(i) + j, (242. + 83. * j as f32, y, 83., 60.));
        }
        visit(178 + i, (496., y, 62., 60.));
    }
    visit(181, (784., path_y(1), 72., 60.));
}

pub fn network_tab(i: usize) -> Rect {
    (124. + i as f32 * 76., PATH_MATRIX.1 + 15., 71., 30.)
}
pub fn network_cell(i: usize) -> Rect {
    if i == MATRIX_MIX {
        return (372., PATH_MATRIX.1 + 11., 225., 39.);
    }
    let n = (i - NETWORK) % 9;
    (
        118. + (n % 3) as f32 * 162.,
        PATH_MATRIX.1 + 72. + (n / 3) as f32 * 36.,
        154.,
        34.,
    )
}
