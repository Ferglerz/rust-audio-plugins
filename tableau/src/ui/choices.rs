//! A single modal chooser for discrete options. No edit until a named choice
//! is committed. Larger source lists wrap into columns to stay in the editor.
use super::*;
use crate::assets::Source;
use crate::{
    modulation::MUTE,
    spectrum::{Transform, PAGE, PARTIALS},
    timing::{self, LEVELS, TIMES},
};
use paint::AQUA;
use pleasant_ui::{draw::dropdown_menu_hit, with_alpha as tint, LINE, MUTED, TEXT};

use crate::performance::{GlideCurve, GlideMode, Priority, Retrigger, Takeover, Zone};
use nih_plug_vizia::widgets::util::ModifiersExt;
const ZONES: [Zone; 3] = [Zone::Off, Zone::Lower, Zone::Upper];
const RANGES: [u8; 5] = [2, 12, 24, 48, 96];
const TRANSFORMS: [Transform; 6] = [
    Transform::Stretch,
    Transform::Shift,
    Transform::Smear,
    Transform::Skew,
    Transform::Odd,
    Transform::Comb,
];
pub(super) const DSF_NAME: &str = "Discrete Summation Formula";

fn menu_width(hit: Hit) -> f32 {
    if matches!(hit, Hit::Engine(_)) {
        242.
    } else {
        164.
    }
}
const ROW: f32 = 29.;

pub(super) fn select(d: &mut Draw, r: Rect, label: &str, c: Ink, on: bool) {
    selector(d, r, label, c, on, 12.);
}

/// Draw a discrete selector with an inline shaper transfer-function preview icon
/// so the active curve shape is immediately legible without opening the dropdown.
pub(super) fn select_shaper(
    d: &mut Draw,
    r: Rect,
    label: &str,
    c: Ink,
    on: bool,
    shape: usize,
    knobs: &[f32; N],
) {
    let (x, y, w, h) = r;
    let hover = d.is_hovered(r);
    d.panel_fill(
        r,
        if hover || on {
            tint(c, if hover { 0.19 } else { 0.12 })
        } else {
            tint(LINE, 0.8)
        },
    );
    let ink = if on || hover { c } else { TEXT };
    let icon_w = 24.;
    let inset = 6.;
    let arrow = 11.;
    let cy = y + h * 0.5;
    menu_icons::Icons::Shaper.draw(d, (x + inset, cy), c, shape, knobs);
    let text_x = x + inset + icon_w + 4.;
    d.with_label_font(|d| {
        let width = (w - (text_x - x) - arrow - 5.).max(18.);
        let text = d.fit_text(label, width, 11.5);
        d.text_middle(text_x, cy, &text, 11.5, ink);
    });
    let (ax, ay) = (x + w - arrow, cy);
    d.poly(
        &[(ax - 3., ay - 1.), (ax, ay + 2.), (ax + 3., ay - 1.)],
        if on { ink } else { MUTED },
        1.5,
    );
}

pub(super) fn table_select(d: &mut Draw, r: Rect, label: &str, c: Ink) {
    selector(d, r, label, c, false, 13.);
}

pub(super) fn engine_button(d: &mut Draw, r: Rect, kind: Source, c: Ink) {
    selector(d, r, kind.label(), c, false, 11.5);
}

fn selector(d: &mut Draw, r: Rect, label: &str, c: Ink, on: bool, size: f32) {
    let (x, y, w, h) = r;
    let hover = d.is_hovered(r);
    d.panel_fill(
        r,
        if hover || on {
            tint(c, if hover { 0.19 } else { 0.12 })
        } else {
            tint(LINE, 0.8)
        },
    );
    let ink = if on || hover { c } else { TEXT };
    let narrow = w <= 55.;
    let inset = if narrow { 4. } else { 7. };
    let arrow = if narrow { 9. } else { 11. };
    d.with_label_font(|d| {
        let width = w - inset - arrow - 7.;
        let text = d.fit_text(paint::pressure_label(d, label, width, size), width, size);
        d.text_middle(x + inset, y + h / 2., &text, size, ink);
    });
    let (x, y) = (x + w - arrow, y + h / 2.);
    d.poly(
        &[(x - 3., y - 1.), (x, y + 2.), (x + 3., y - 1.)],
        if on { ink } else { MUTED },
        1.5,
    );
}

pub(super) struct Menu {
    hit: Hit,
    labels: Vec<String>,
    selected: usize,
    cursor: Option<usize>,
    origin: (f32, f32),
    rows: usize,
    first: usize,
}
pub(super) fn filter_description(index: usize) -> String {
    use crate::studio::*;
    let sound = match index {
        CORE_SVF_12 => "A gentle slope. Keeps more of the sound beyond the cutoff.",
        CORE_CASCADE_24 => "A steep slope. Removes more of the sound beyond the cutoff.",
        CORE_NOTCH => "Scoops out a narrow band. Sweep the cutoff for a moving hollow sound.",
        CORE_BELL => "Accents or softens a band around the cutoff.",
        CORE_SEM => "A gentle sweep with a rounded peak near the cutoff.",
        CORE_TRANSISTOR => "A steep sweep. Raising resonance thins the bass as the peak grows.",
        CORE_IR3109 => "A steep sweep with a higher ringing peak and more low end at high resonance.",
        CORE_CEM3320 => "Two slightly different cutoff points soften the peak as you sweep.",
        CORE_SSM2040 => "A steep sweep that keeps more bass. The peak grows fastest near maximum resonance.",
        CORE_OTA => "A gentle slope with a pronounced peak even at moderate resonance.",
        CORE_DIODE => "Adds uneven distortion as the sound gets louder.",
        CORE_K35 => "A gentler slope with a gritty edge on loud notes.",
        CORE_COMB_PLUS => "Adds a very short echo for a hollow, pitched ring. Raise resonance to hear it.",
        CORE_COMB_MINUS => "Subtracts a very short echo for a different set of ringing pitches.",
        CORE_STRING => "Rings like a plucked string. Use cutoff to tune it.",
        CORE_PIPE => "Rings like a hollow pipe. Use cutoff to tune it.",
        CORE_FORMANT => "Emphasizes bands of sound like a vowel.",
        CORE_BANK => "Highlights six bands of sound together. Sweep the cutoff to move them.",
        CORE_HARMONIC => "Highlights a series of related pitches for a more tonal ring.",
        CORE_CUT_WARP => "Louder sounds push the cutoff higher.",
        CORE_RES_WARP => "Louder sounds bring out more resonance.",
        _ => return String::new(),
    };
    format!("{}   ·   {sound}", CORES[index])
}

impl Menu {
    pub(super) fn filter_help(&self, hover: Option<(f32, f32)>) -> Option<String> {
        let Hit::Value(Value::Knob(key)) = self.hit else { return None };
        if !(0..FILTERS).any(|j| core_corners(j).contains(&key)) {
            return None;
        }
        let index = self.cursor.or_else(|| hover.and_then(|(x, y)| self.at(x, y))).unwrap_or(self.selected);
        Some(filter_description(index))
    }

    fn new(hit: Hit, labels: Vec<String>, selected: usize, anchor: Rect) -> Self {
        let (x, y, w, h) = anchor;
        let below = y + h + 4.;
        // Keep even Osc C's engine list below its trigger and above the keyboard.
        let max_rows = if matches!(hit, Hit::Engine(_)) {
            ((652. - below - 8.) / ROW).floor().clamp(1., 12.) as usize
        } else {
            12
        };
        let (rows, width, first) = if hit == Hit::PresetBank {
            // User banks are unbounded. Keep them in one scrolling column.
            let rows = labels.len().min(max_rows);
            (
                rows,
                w,
                selected.saturating_sub(rows / 2).min(labels.len() - rows),
            )
        } else {
            let cols = labels.len().div_ceil(max_rows).max(1);
            (
                labels.len().div_ceil(cols),
                menu_width(hit) * cols as f32,
                0,
            )
        };
        let height = rows as f32 * ROW + 8.;
        let left = (x + (w - width) * 0.5).clamp(8. - LEFT, 1144. - width);
        let above = y - height - 4.;
        let top = if below + height <= 652. || above < 8. {
            below
        } else {
            above
        };
        Self {
            hit,
            labels,
            selected,
            cursor: None,
            origin: (left, top.clamp(8., 652. - height)),
            rows,
            first,
        }
    }
    fn visible(&self) -> &[String] {
        if self.hit == Hit::PresetBank {
            &self.labels[self.first..self.first + self.rows]
        } else {
            &self.labels
        }
    }
    pub fn column(&self, col: usize) -> Rect {
        if self.hit == Hit::PresetBank {
            return (
                self.origin.0,
                self.origin.1,
                BANK_SELECTOR.2,
                self.rows as f32 * ROW + 8.,
            );
        }
        let n = (self.labels.len() - self.rows * col).min(self.rows);
        (
            self.origin.0 + menu_width(self.hit) * col as f32,
            self.origin.1,
            menu_width(self.hit),
            n as f32 * ROW + 8.,
        )
    }
    pub fn item(&self, i: usize) -> Rect {
        assert!(i < self.labels.len());
        let i = i - self.first;
        let r = self.column(i / self.rows);
        (r.0, r.1 + 4. + ROW * (i % self.rows) as f32, r.2, ROW)
    }
    fn at(&self, x: f32, y: f32) -> Option<usize> {
        self.visible()
            .chunks(self.rows)
            .enumerate()
            .find_map(|(col, labels)| {
                dropdown_menu_hit(self.column(col), labels.len(), x, y)
                    .map(|i| self.first + col * self.rows + i)
            })
    }
    pub fn draw(&self, d: &mut Draw, k: &[f32; N]) {
        let hover = d.hover;
        if let Some(i) = self.cursor {
            let r = self.item(i);
            d.hover = Some((r.0 + 12., r.1 + 12.));
        }
        for (col, labels) in self.visible().chunks(self.rows).enumerate() {
            let r = self.column(col);
            if self.hit == Hit::PresetBank {
                let fitted: Vec<_> = labels
                    .iter()
                    .map(|s| {
                        d.fit_text(s, r.2 - 32., pleasant_ui::theme::TYPOGRAPHY.label)
                            .into_owned()
                    })
                    .collect();
                let names: Vec<_> = fitted.iter().map(String::as_str).collect();
                d.dropdown_menu(r, &names, self.selected.checked_sub(self.first), AQUA);
                if self.labels.len() > self.rows {
                    let scale = (r.3 - 8.) / self.labels.len() as f32;
                    d.rect(
                        r.0 + r.2 - 6.,
                        r.1 + 4. + self.first as f32 * scale,
                        2.,
                        scale * self.rows as f32,
                        AQUA,
                    );
                }
            } else if let Some(icons) = menu_icons::Icons::for_hit(self.hit) {
                d.panel(r, pleasant_ui::PANEL, LINE);
                for (row, label) in labels.iter().enumerate() {
                    let i = col * self.rows + row;
                    let (x, y, w, h) = self.item(i);
                    let area = (x + 4., y, w - 8., h);
                    let hover = d.is_hovered(area);
                    let selected = self.selected == i;
                    if hover || selected {
                        d.panel_fill(area, if hover { LINE } else { tint(LINE, 0.55) });
                    }
                    let ink = if selected { AQUA } else { TEXT };
                    icons.draw(
                        d,
                        (x + 13., y + h / 2.),
                        if selected || hover { ink } else { MUTED },
                        i,
                        k,
                    );
                    d.with_label_font(|d| {
                        d.text_middle(
                            x + 46.,
                            y + h / 2.,
                            label,
                            pleasant_ui::theme::TYPOGRAPHY.label,
                            ink,
                        )
                    });
                }
            } else {
                let labels: Vec<_> = labels.iter().map(String::as_str).collect();
                d.dropdown_menu(r, &labels, self.selected.checked_sub(col * self.rows), AQUA);
            }
        }
        d.hover = hover;
    }
}
fn modulators(j: usize) -> [usize; 3] {
    [[0, 1, 2], [1, 0, 2], [2, 0, 1]][j]
}
fn strings(labels: &[&str]) -> Vec<String> {
    labels.iter().map(|v| v.to_string()).collect()
}

impl Surface {
    // Use the pointer only to disambiguate duplicated route controls.
    fn menu_anchor(&self, hit: Hit, x: f32, y: f32) -> Option<Rect> {
        Some(match hit {
            Hit::InputAction(a) => a.anchor(self, x, y)?,
            Hit::ChorusMode => {
                let slot = self.controls.view_design().order.slot(crate::effects::CHORUS);
                let layout = self.rack_layout();
                let scroll = layout.clamp_scroll(self.rack_scroll);
                rack_chorus_chip_in(layout.row_rect(slot, scroll).1)
            }
            Hit::OscInputBus(j) => osc_input_rect(j),
            Hit::OscRate(_) => OSC_RATE_BTN,
            Hit::Engine(j) => osc_engine(j),
            Hit::Value(Value::Knob(i)) => {
                let (_, r) = self.locate(i)?;
                if r.3 == 90. {
                    choice_button(r)
                } else {
                    r
                }
            }
            Hit::PresetBank => {
                if self.orbit_expanded {
                    ORBIT_BANK_SELECTOR
                } else {
                    BANK_SELECTOR
                }
            }
            Hit::LibraryOption(option) => library_option(option),
            Hit::Takeover => TAKEOVER,
            Hit::Priority => PRIORITY,
            Hit::EnvOp(j) => env_op(j),
            Hit::Retrigger(j) => match self.page {
                Page::Motion(_) => env_retrigger(j),
                _ => OSC_RETRIGGER,
            },
            Hit::GlideMode => GLIDE_MODE,
            Hit::GlideCurve => GLIDE_CURVE,
            Hit::Zone => ZONE,
            Hit::AmpMode => {
                if matches!(self.page, Page::Motion(_)) {
                    ENV_MODE
                } else {
                    SETTINGS_AMP_MODE
                }
            }
            Hit::TouchPersist => SETTINGS_TOUCH_PERSIST,
            Hit::BodyTopology => BODY_TOPOLOGY,
            Hit::BodyPlace => BODY_PLACE,
            Hit::GestureMode => gesture_mode_btn(self.page_gesture_row()?),
            Hit::GestureRecipe => gesture_recipe_btn(self.page_gesture_row()?),
            Hit::GestureDriver => gesture_driver_btn(self.page_gesture_row()?),
            Hit::GestureCombine => gesture_combine_btn(self.page_gesture_row()?),
            Hit::GestureRise => gesture_rise_btn(self.page_gesture_row()?),
            Hit::GesturePersist => gesture_persist_btn(self.page_gesture_row()?),
            Hit::Range => RANGE,
            Hit::Lfo(j, b) if j < 2 => lfo_buttons(j).into_iter().find(|v| v.0 == b)?.1,
            Hit::Lfo(j, b) => shape_buttons(j).into_iter().find(|v| v.0 == b)?.1,
            Hit::Period => PERIOD,
            Hit::Wavetable(tool) => TABLE_TOOLS.into_iter().find(|v| v.0 == tool)?.1,
            Hit::Generator(i) => gen_button(self.generator(), i),
            Hit::EnvMarker(j, start) => marker(j, start),
            Hit::Via(key) | Hit::Response(key) | Hit::TimingValue(key, _) => {
                if point_in_rect(x, y, MOD_STRIP) {
                    (0..self.inspector.rows())
                        .flat_map(|n| inspector::row(n, key, self.inspector.timing))
                        .find(|(r, _)| point_in_rect(x, y, *r))?
                        .0
                } else if self.page == Page::Matrix {
                    MAPPING
                } else {
                    (0..routing::ROWS)
                        .flat_map(|n| routing::columns(n, key))
                        .find(|(r, _)| point_in_rect(x, y, *r))?
                        .0
                }
            }
            _ => return None,
        })
    }
    pub(super) fn menu_for(&self, hit: Hit, x: f32, y: f32) -> Option<Menu> {
        if self.state(hit).blocked() {
            return None;
        }
        let b = &self.browser;
        let (labels, selected) = match hit {
            Hit::PresetBank => (
                b.banks.iter().map(|bank| bank.menu_label()).collect(),
                b.banks.iter().position(|bank| *bank == b.bank).unwrap_or(0),
            ),
            Hit::InputAction(a) => {
                let (labels, selected) = a.menu(&self.controls.design.read().input)?;
                (strings(labels), selected)
            }
            Hit::ChorusMode => (
                strings(&crate::effects::ChorusMode::ALL.map(crate::effects::ChorusMode::label)),
                self.controls.view_design().chorus_mode as usize,
            ),
            Hit::OscInputBus(j) => (
                strings(&["Main In", "Aux In"]),
                usize::from(self.controls.library.read().input_bus[j] != 0),
            ),
            Hit::OscRate(j) => (
                strings(&crate::assets::OscRate::LABELS),
                self.controls.library.read().rates[j] as usize,
            ),
            Hit::Engine(j) => (
                {
                    let mut labels = strings(&crate::studio::ENGINES[..Source::Basic as usize]);
                    labels[Source::Dsf as usize] = DSF_NAME.into();
                    labels
                },
                self.controls.library.read().engines[j].source(j, &self.sound().knobs) as usize,
            ),
            Hit::Value(Value::Knob(i)) if self.selected.is_none() => {
                if i == 200 && self.free_orbit() {
                    return None;
                }
                let value = self.sound().knobs[i];
                if (175..=177).contains(&i) {
                    let j = i - 175;
                    let ids = modulators(j);
                    let labels = ids.map(|id| {
                        if id == j {
                            "Self"
                        } else {
                            ["Oscillator A", "Oscillator B", "Oscillator C"][id]
                        }
                    });
                    let selected = ids
                        .iter()
                        .position(|&id| id == crate::studio::modulator(j, value))
                        .unwrap();
                    (strings(&labels), selected)
                } else {
                    let names = crate::studio::choices(i)?;
                    (strings(names), crate::studio::pick(value, names.len()))
                }
            }
            Hit::LibraryOption(LibraryControl::Target) => (
                (1..=4)
                    .map(|i| format!("Macro {i}"))
                    .chain(SLOTS.map(|s| format!("Gravity {s}")))
                    .collect(),
                b.target,
            ),
            Hit::Takeover => (
                strings(&Takeover::ALL.map(Takeover::label)),
                self.controls.setup.read().takeover as usize,
            ),
            Hit::EnvOp(j) => (
                strings(&ENV_OPS),
                self.controls.design.read().amp_routing.ops[j] as usize,
            ),
            Hit::Retrigger(j) => (
                strings(&Retrigger::ALL.map(Retrigger::label)),
                self.controls.setup.read().retrigger[j] as usize,
            ),
            Hit::Priority => (
                strings(&Priority::ALL.map(Priority::label)),
                self.controls.setup.read().priority as usize,
            ),
            Hit::GlideCurve => (
                strings(&MAPS),
                self.controls.setup.read().glide_curve as usize,
            ),
            Hit::GlideMode => (
                strings(&GlideMode::ALL.map(GlideMode::label)),
                self.controls.setup.read().glide_mode as usize,
            ),
            Hit::AmpMode => (
                strings(&crate::performance::AmpMode::ALL.map(crate::performance::AmpMode::label)),
                self.controls.setup.read().amp_mode as usize,
            ),
            Hit::TouchPersist => (
                TIMES
                    .map(|v| {
                        if v == 0 {
                            "Off".into()
                        } else {
                            format!("{v} ms")
                        }
                    })
                    .to_vec(),
                self.controls.setup.read().touch_persist as usize,
            ),
            Hit::BodyTopology => (
                strings(&crate::studio::BodyTopology::ALL.map(crate::studio::BodyTopology::label)),
                self.controls.design.read().body_topology as usize,
            ),
            Hit::BodyPlace => (
                strings(&crate::studio::BodyPlace::ALL.map(crate::studio::BodyPlace::label)),
                self.controls.design.read().body_place as usize,
            ),
            Hit::GestureMode => (
                strings(&crate::studio::ExpressionMode::LABELS),
                self.controls.design.read().gestures[self.page_gesture()?].mode as usize,
            ),
            Hit::GestureRecipe => {
                let idx = (self.page_gesture()).unwrap_or(0);
                (
                    strings(&crate::studio::GESTURE_RECIPES),
                    self.controls.design.read().gestures[idx].recipe as usize,
                )
            }
            Hit::GestureDriver => {
                let idx = (self.page_gesture()).unwrap_or(0);
                (
                    strings(&crate::studio::GESTURE_DRIVERS),
                    self.controls.design.read().gestures[idx].spec.driver as usize,
                )
            }
            Hit::GestureCombine => {
                let idx = (self.page_gesture()).unwrap_or(0);
                (
                    strings(&crate::studio::GESTURE_COMBINES),
                    self.controls.design.read().gestures[idx].spec.combine as usize,
                )
            }
            Hit::GestureRise => {
                let idx = (self.page_gesture()).unwrap_or(0);
                (
                    TIMES
                        .map(|v| if v == 0 { "Off".into() } else { format!("{v} ms") })
                        .to_vec(),
                    self.controls.design.read().gestures[idx].spec.rise as usize,
                )
            }
            Hit::GesturePersist => {
                let idx = (self.page_gesture()).unwrap_or(0);
                (
                    TIMES
                        .map(|v| if v == 0 { "Off".into() } else { format!("{v} ms") })
                        .to_vec(),
                    self.controls.design.read().gestures[idx].spec.persist as usize,
                )
            }
            Hit::Zone => (
                strings(&["MPE off", "MPE lower", "MPE upper"]),
                ZONES
                    .iter()
                    .position(|z| *z == self.controls.setup.read().zone)
                    .unwrap_or(0),
            ),
            Hit::Lfo(j, LfoButton::Mode) => {
                let labels = if j >= 4 {
                    ["Sustain", "Loop", "Once"]
                } else {
                    MODES
                };
                (
                    strings(&labels),
                    self.controls.view_design().curve_mut(j).mode.min(2),
                )
            }
            Hit::Range => (
                RANGES.map(|n| format!("±{n} st")).to_vec(),
                RANGES
                    .iter()
                    .position(|&n| n == self.controls.setup.read().range)
                    .unwrap_or(0),
            ),
            Hit::Period => (
                PERIODS
                    .map(|v| {
                        if v == 0 {
                            "One cycle".into()
                        } else {
                            format!("{v} / cycle")
                        }
                    })
                    .to_vec(),
                self.assets.period,
            ),
            Hit::Wavetable(TableTool::Band) => (
                (0..PARTIALS / PAGE)
                    .map(|n| format!("{}–{}", n * PAGE + 1, (n + 1) * PAGE))
                    .collect(),
                self.assets.band,
            ),
            Hit::Wavetable(TableTool::Transform) => {
                let Page::Oscillators(osc @ 0..=2) = self.page else {
                    return None;
                };
                let lib = self.controls.view_library();
                let table = lib.tables[osc].as_ref();
                let mode = table.map_or(Transform::default(), |t| t.drawing.transform);
                (
                    TRANSFORMS.map(|v| format!("{v:?}")).to_vec(),
                    TRANSFORMS.iter().position(|&v| v == mode).unwrap_or(0),
                )
            }
            Hit::Generator(2) => (
                strings(&crate::studio::GENERATOR_MODES),
                self.controls.design.read().generators[self.generator()].mode as usize,
            ),
            Hit::Lfo(j, option @ (LfoButton::Division | LfoButton::Stereo)) => {
                let mut design = self.controls.view_design();
                let l = design.curve_mut(j);
                if option == LfoButton::Division {
                    (strings(&DIVISIONS), l.division)
                } else {
                    (
                        (0..5).map(|i| format!("R  {}°", 45 * i)).collect(),
                        l.stereo,
                    )
                }
            }
            Hit::EnvMarker(j, start) => {
                let c = self.controls.view_design().curves;
                let (from, hold) = c.bounds(j - 2);
                if start {
                    (
                        (0..hold.max(1))
                            .map(|i| format!("From point {}", i + 1))
                            .collect(),
                        from,
                    )
                } else {
                    let end = c.shapes[j - 2].nodes().len().saturating_sub(2).max(1);
                    (
                        (1..=end).map(|i| format!("Hold point {}", i + 1)).collect(),
                        hold.saturating_sub(1),
                    )
                }
            }
            Hit::Response(key) => {
                let (s, i, scene) = routing::parts(key);
                if scene && self.controls.bank.read().slots[i].is_none() {
                    return None;
                }
                let d = self.controls.design.read();
                let mode = if scene { d.scene[s][i] } else { d.map(s, i) };
                let mut labels = strings(&MAPS);
                labels.push("Draw curve…".into());
                (labels, (mode as usize).min(MAPS.len()))
            }
            Hit::Via(k) => {
                let (s, i, scene) = routing::parts(k);
                let d = self.controls.design.read();
                let via = if scene {
                    d.scene_via[s][i]
                } else {
                    d.modifiers.get(s, i)
                };
                (
                    std::iter::once("Direct".into())
                        .chain(strings(&SOURCES))
                        .collect(),
                    (via & !MUTE) as usize,
                )
            }
            Hit::TimingValue(k, field) => {
                let (s, i, scene) = routing::parts(k);
                let d = self.controls.design.read();
                let opt = d
                    .timing
                    .get(timing::id(s, if scene { N + i } else { i }))
                    .map(|v| d.timing.0[v])
                    .unwrap_or_default();
                match field {
                    2 => (
                        LEVELS
                            .map(|v| {
                                if v == 0 {
                                    "Continuous".into()
                                } else {
                                    format!("{v} levels")
                                }
                            })
                            .to_vec(),
                        opt.steps as usize,
                    ),
                    1 => (
                        TIMES
                            .iter()
                            .enumerate()
                            .map(|(idx, &v)| {
                                if idx == 0 {
                                    "Match rise".into()
                                } else {
                                    format!("{v} ms")
                                }
                            })
                            .collect(),
                        opt.fall as usize,
                    ),
                    _ => (
                        TIMES
                            .map(|v| {
                                if v == 0 {
                                    "Off".into()
                                } else {
                                    format!("{v} ms")
                                }
                            })
                            .to_vec(),
                        opt.time as usize,
                    ),
                }
            }
            _ => return None,
        };
        let anchor = self.menu_anchor(hit, x, y)?;
        Some(Menu::new(hit, labels, selected, anchor))
    }

    fn choose(&mut self, cx: &mut EventContext, hit: Hit, n: usize) {
        if self.state(hit).blocked() || (hit == Hit::Value(Value::Knob(200)) && self.free_orbit()) {
            return;
        }
        match hit {
            Hit::Response(key) if n == MAPS.len() => {
                self.response = Some(response::Editor::new(
                    key,
                    self.inspector.open && !matches!(self.page, Page::Active | Page::Matrix),
                ));
            }
            Hit::PresetBank => {
                self.browser.choose_bank(n);
                self.set_atlas_mode(false);
                self.ensure_galaxy_neighbors();
            }
            Hit::LibraryOption(LibraryControl::Target) => {
                self.browser.target = n;
                self.monitor
                    .learn
                    .store(0, std::sync::atomic::Ordering::Relaxed);
            }
            Hit::Period => self.assets.period = n,
            Hit::Wavetable(TableTool::Band) => {
                self.assets.band = n;
                if self.assets.mode == TableTool::Wave {
                    self.assets.mode = TableTool::Levels;
                }
            }
            _ => {
                self.history.staged =
                    Some(crate::program::Edit::sound(&self.controls));
                self.dirty.set(false);
                match hit {
                    Hit::InputAction(a) => {
                        a.choose(&mut self.controls.design.write().input, n);
                        self.bank_edited(cx);
                    }
                    Hit::ChorusMode => {
                        *self.controls.edit_chorus_mode() = crate::effects::ChorusMode::ALL[n];
                        self.bank_edited(cx);
                    }
                    Hit::OscInputBus(j) => {
                        self.controls.library.write().input_bus[j] = n as u8;
                        self.bank_edited(cx);
                    }
                    Hit::OscRate(j) => {
                        self.controls.library.write().rates[j] = crate::assets::OscRate::ALL[n];
                        self.bank_edited(cx);
                    }
                    Hit::Engine(j) => {
                        let choice = Source::ALL[n];
                        let kind = choice.kind();
                        self.assets.inspect = None;
                        self.assets.error = None;
                        self.controls.library.write().engines[j] = kind;
                        if let Some([x, y]) = choice.xy() {
                            Value::Knob(WAVE_X[j]).once(self, cx, x);
                            Value::Knob(WAVE_Y[j]).once(self, cx, y);
                        }
                        if kind == Kind::Basic && matches!(self.page, Page::Oscillators(_)) {
                            self.open_page(Page::Oscillators(j));
                        }
                        self.bank_edited(cx);
                    }
                    Hit::Value(Value::Knob(i)) => {
                        if i == 199 && self.controls.design.read().pad.paused {
                            self.controls.design.write().pad.paused = false;
                            self.bank_edited(cx);
                        }
                        let names = crate::studio::choices(i).unwrap();
                        let index = if (175..=177).contains(&i) {
                            if n == 0 {
                                4
                            } else {
                                modulators(i - 175)[n] + 1
                            }
                        } else {
                            n
                        };
                        Value::Knob(i).once(self, cx, index as f32 / (names.len() - 1) as f32);
                    }
                    Hit::TimingValue(k, steps) => self.set_timing(cx, k, steps, n),
                    Hit::Via(k) => self.set_via(cx, k, n.checked_sub(1)),
                    Hit::Wavetable(TableTool::Transform) => {
                        if let Page::Oscillators(osc) = self.page {
                            let mut table = self.table_drawing(osc);
                            table.transform = TRANSFORMS[n];
                            self.assets.error = self.publish_table(osc, table).err();
                            if self.assets.error.is_none() {
                                self.bank_edited(cx);
                            }
                        }
                    }
                    _ => {
                        match hit {
                            Hit::Takeover => {
                                self.controls.setup.write().takeover = Takeover::ALL[n]
                            }
                            Hit::EnvOp(j) => {
                                self.controls.design.write().amp_routing.ops[j] =
                                    crate::modulation::AmpOp::ALL[n];
                            }
                            Hit::Retrigger(j) => {
                                self.controls.setup.write().retrigger[j] = Retrigger::ALL[n]
                            }
                            Hit::Priority => self.controls.setup.write().priority = Priority::ALL[n],
                            Hit::GlideCurve => {
                                self.controls.setup.write().glide_curve = GlideCurve::ALL[n]
                            }
                            Hit::GlideMode => {
                                self.controls.setup.write().glide_mode = GlideMode::ALL[n]
                            }
                            Hit::AmpMode => {
                                self.controls.setup.write().amp_mode =
                                    crate::performance::AmpMode::ALL[n]
                            }
                            Hit::TouchPersist => {
                                self.controls.setup.write().touch_persist = n as u8
                            }
                            Hit::BodyTopology => {
                                self.controls.design.write().body_topology =
                                    crate::studio::BodyTopology::ALL[n]
                            }
                            Hit::BodyPlace => {
                                self.controls.design.write().body_place =
                                    crate::studio::BodyPlace::ALL[n]
                            }
                            Hit::GestureMode => {
                                if let Some(idx) = self.page_gesture() {
                                    self.controls.design.write().gestures[idx].mode =
                                        crate::studio::ExpressionMode::ALL[n];
                                }
                            }
                            Hit::GestureRecipe => {
                                if let Some(idx) = self.page_gesture() {
                                    self.controls.design.write().gestures[idx].apply_recipe(n);
                                }
                            }
                            Hit::GestureDriver => {
                                if let Some(idx) = self.page_gesture() {
                                    self.controls.design.write().gestures[idx].spec.driver = n as u8;
                                }
                            }
                            Hit::GestureCombine => {
                                if let Some(idx) = self.page_gesture() {
                                    self.controls.design.write().gestures[idx].spec.combine = n as u8;
                                }
                            }
                            Hit::GestureRise => {
                                if let Some(idx) = self.page_gesture() {
                                    self.controls.design.write().gestures[idx].spec.rise = n as u8;
                                }
                            }
                            Hit::GesturePersist => {
                                if let Some(idx) = self.page_gesture() {
                                    self.controls.design.write().gestures[idx].spec.persist = n as u8;
                                }
                            }
                            Hit::Zone => self.controls.setup.write().zone = ZONES[n],
                            Hit::Lfo(j, LfoButton::Mode) => self.controls.edit_curve(j).mode = n,
                            Hit::Range => self.controls.setup.write().range = RANGES[n],
                            Hit::EnvMarker(j, start) => {
                                let mut c = self.controls.edit_curves();
                                if start {
                                    c.loop_from[j - 4] = (n + 1) as u8;
                                } else {
                                    c.hold[j - 4] = if n + 1 == c.shapes[j - 2].nodes().len() - 2 {
                                        0
                                    } else {
                                        (n + 1) as u8
                                    };
                                }
                            }
                            Hit::Generator(2) => {
                                self.controls.design.write().generators[self.generator()].mode =
                                    n as u8;
                            }
                            Hit::Lfo(j, LfoButton::Division) => {
                                self.controls.edit_curve(j).division = n
                            }
                            Hit::Lfo(j, LfoButton::Stereo) => {
                                self.controls.edit_curve(j).stereo = n
                            }
                            Hit::Response(k) => {
                                let (s, i, scene) = routing::parts(k);
                                *self.controls.design.write().map_mut(s, i, scene) = n as u8;
                            }
                            _ => unreachable!(),
                        }
                        self.bank_edited(cx);
                    }
                }
                if self.dirty.get() {
                    self.history.commit();
                }
                self.history.staged = None;
            }
        }
    }

    pub(super) fn menu_input(&mut self, cx: &mut EventContext, e: &WindowEvent, x: f32, y: f32) {
        let open = self.menu.as_ref().unwrap();
        if matches!(e, WindowEvent::MouseDoubleClick(MouseButton::Left))
            && !cx.modifiers().shift()
            && open.at(x, y).is_none()
            && self.inspect_parameter(open.hit)
        {
            self.menu = None;
            return;
        }
        let menu = self.menu.as_mut().unwrap();
        let choice = match *e {
            WindowEvent::MouseScroll(_, dy) if menu.hit == Hit::PresetBank && dy != 0. => {
                menu.cursor = None;
                menu.first = menu.first.saturating_add_signed(-dy.signum() as isize)
                    .min(menu.labels.len() - menu.rows);
                return;
            }
            WindowEvent::MouseMove(..) => {
                menu.cursor = None;
                self.hover = Some((x, y));
                return;
            }
            WindowEvent::KeyDown(key @ (Code::ArrowDown | Code::ArrowUp), _) => {
                let len = menu.labels.len();
                // A wave blend has no matching row in the engine menu.
                let n = menu.cursor.unwrap_or(if menu.selected < len {
                    menu.selected
                } else if key == Code::ArrowDown {
                    len - 1
                } else {
                    0
                });
                let next = (n + if key == Code::ArrowDown { 1 } else { len - 1 }) % len;
                menu.cursor = Some(next);
                if menu.hit == Hit::PresetBank {
                    menu.first = menu.first.clamp((next + 1).saturating_sub(menu.rows), next);
                }
                return;
            }
            WindowEvent::KeyDown(Code::Enter | Code::NumpadEnter, _) => {
                Some(menu.cursor.unwrap_or(menu.selected))
            }
            WindowEvent::MouseDown(MouseButton::Left) => menu.at(x, y),
            WindowEvent::MouseDown(_)
            | WindowEvent::KeyDown(Code::Escape, _)
            | WindowEvent::FocusOut => None,
            _ => return,
        };
        let menu = self.menu.take().unwrap();
        if choice.is_none()
            && matches!(e, WindowEvent::MouseDown(MouseButton::Left))
            && self.page == Page::Library
            && (point_in_rect(x, y, PRESET) || point_in_rect(x, y, SETTINGS_COG))
        {
            self.open_page(Page::Library);
            return;
        }
        if matches!(menu.hit, Hit::Engine(_)) && choice == Some(menu.selected) {
            self.assets.inspect = None;
        }
        if let Some(n) = choice.filter(|&n| {
            n < menu.labels.len()
                && (n != menu.selected
                    || menu.hit == Hit::Wavetable(TableTool::Band)
                    || n == MAPS.len() && matches!(menu.hit, Hit::Response(_)))
        }) {
            self.choose(cx, menu.hit, n);
        }
    }
}
