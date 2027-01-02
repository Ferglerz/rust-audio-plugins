//! Geometry, strip layout, and hit-testing rectangles for the Automixer editor.
use super::*;
use pleasant_ui::layout as ui_layout;

pub(super) type Rect = ui_layout::Rect;

pub(super) const MARGIN: f32 = 24.0;
pub(super) const CONTENT_W: f32 = 1120.0 - MARGIN * 2.0;
pub(super) const HEADER_H: f32 = 64.0;
pub(super) const MODULE_Y: f32 = 76.0;
pub(super) const MODULE_H: f32 = 120.0;
pub(super) const STRIPS_TOP: f32 = 208.0;
pub(super) const STRIP_BOTTOM: f32 = 748.0;
pub(super) const TOOLTIP_Y: f32 = 764.0;
pub(super) const SIZE: (f32, f32) = (1120.0, TOOLTIP_Y + pleasant_ui::draw::TOOLTIP_HEIGHT);

pub(super) const STATUS: Rect = (196.0, 12.0, 312.0, 40.0);
pub(super) const LINK_GROUP: Rect = (524.0, 14.0, 296.0, 36.0);
pub(super) const PAGE_PREV: Rect = (840.0, 18.0, 28.0, 28.0);
pub(super) const PAGE_NEXT: Rect = (940.0, 18.0, 28.0, 28.0);
const WINDOW_BUTTONS: (Rect, Rect) =
    pleasant_ui::layout::window_buttons(SIZE.0 - MARGIN, 18.0, 80.0, 28.0);
pub(super) const THEME: Rect = WINDOW_BUTTONS.0;
pub(super) const FULLSCREEN: Rect = WINDOW_BUTTONS.1;

pub(super) const GAIN_MODULE: Rect = (MARGIN, MODULE_Y, 528.0, MODULE_H);
pub(super) const SPECTRAL_MODULE: Rect = (568.0, MODULE_Y, 528.0, MODULE_H);
pub(super) const SPECTRAL_AUDITION: Rect = (912.0, MODULE_Y + 8.0, 128.0, 32.0);
pub(super) const CONTROL_H: f32 = 56.0;
pub(super) const SETUP_POPOVER_H: f32 = 166.0;

pub(super) const TOOLTIP_RECT: Rect = (
    MARGIN,
    TOOLTIP_Y,
    CONTENT_W,
    pleasant_ui::draw::TOOLTIP_HEIGHT,
);

pub(super) const PER_PAGE: usize = 8;
pub(super) const STRIP_W: f32 = 127.0;
pub(super) const STRIP_GAP: f32 = 8.0;
pub(super) const NAME_LINE: usize = 14;
pub(super) const NAME_LIMIT: usize = NAME_LINE * 2;
pub(super) const ROW: f32 = 22.0;
pub(super) const GROUP_ROW_H: f32 = 28.0;
pub(super) const CHANNELS: i32 = 17;
pub(super) const CC_COUNT: i32 = 120;
pub(super) const CC_VISIBLE: i32 = CHANNELS;

pub(super) const GROUP_CHOICES: [MicGroup; 3] = [MicGroup::Voice, MicGroup::Other, MicGroup::Drums];

pub(super) fn inside(p: (f32, f32), r: Rect) -> bool {
    ui_layout::contains(r, p.0, p.1)
}

pub(super) struct StripLayout {
    pub(super) mic_label: Rect,
    pub(super) name: Rect,
    pub(super) meta: Rect,
    pub(super) meters: Rect,
    pub(super) speech: Rect,
    pub(super) group: Rect,
    pub(super) midi: Rect,
    pub(super) bypass: Rect,
    pub(super) weight: Rect,
    pub(super) spectral_weight: Rect,
    pub(super) eq_blend: Rect,
}

impl StripLayout {
    pub(super) fn new(strip: Rect) -> Self {
        let inner = ui_layout::inset(strip, 8.0, 8.0);
        let (above_knobs, knobs_row) = ui_layout::split_bottom(inner, 96.0, 6.0);
        let [weight, spectral_weight] = ui_layout::row_equal::<2>(knobs_row, 5.0);
        let (above_midi, midi) = ui_layout::split_bottom(above_knobs, 24.0, 5.0);
        let (above_group, group) = ui_layout::split_bottom(above_midi, 26.0, 4.0);
        let (_, speech) = ui_layout::split_bottom(above_group, 16.0, 0.0);

        let bypass = (strip.0 + strip.2 - 28.0, strip.1 + 6.0, 22.0, 22.0);
        let mic_label = (strip.0 + 8.0, strip.1 + 8.0, strip.2 - 38.0, 18.0);
        let name = (strip.0 + 6.0, strip.1 + 28.0, strip.2 - 12.0, 34.0);
        let meta = (strip.0 + 6.0, strip.1 + 62.0, strip.2 - 12.0, 16.0);
        let eq_blend = (inner.0, strip.1 + 84.0, inner.2, 48.0);
        let spectrum_bottom = eq_blend.1 + eq_blend.3 + 6.0 + 70.0;
        let meters_y = spectrum_bottom + 6.0;
        let meters = (
            inner.0,
            meters_y,
            inner.2,
            (speech.1 - 4.0 - meters_y).max(48.0),
        );
        Self {
            mic_label,
            name,
            meta,
            meters,
            speech,
            group,
            midi,
            bypass,
            weight,
            spectral_weight,
            eq_blend,
        }
    }

    pub(super) fn meter_rect(&self, spectral: bool) -> Rect {
        if spectral {
            return self.meters;
        }
        let top = self.spectrum().1;
        (
            self.meters.0,
            top,
            self.meters.2,
            self.meters.1 + self.meters.3 - top,
        )
    }

    pub(super) fn spectrum(&self) -> Rect {
        (
            self.eq_blend.0,
            self.eq_blend.1 + self.eq_blend.3 + 6.0,
            self.eq_blend.2,
            70.0,
        )
    }
}

pub(super) struct PageStrips {
    items: [(usize, Rect); PER_PAGE],
    len: usize,
}

impl PageStrips {
    pub(super) fn iter(&self) -> impl Iterator<Item = (usize, Rect)> + '_ {
        self.items[..self.len].iter().copied()
    }

    #[cfg(test)]
    pub(super) fn first(&self) -> Option<(usize, Rect)> {
        (self.len > 0).then(|| self.items[0])
    }
}

pub(super) fn name_lines(name: &str) -> [String; 2] {
    let mut all = ['\0'; NAME_LIMIT];
    let mut len = 0;
    let mut truncated = false;
    for c in name.chars() {
        if len == NAME_LIMIT {
            truncated = true;
            break;
        }
        all[len] = c;
        len += 1;
    }
    let chars = &all[..len];
    if chars.len() <= NAME_LINE {
        return [chars.iter().collect(), String::new()];
    }
    let split = chars[..NAME_LINE]
        .iter()
        .rposition(|c| c.is_whitespace())
        .filter(|index| *index > 0)
        .unwrap_or(NAME_LINE);
    let mut rest = chars[split..]
        .iter()
        .copied()
        .skip_while(|c| c.is_whitespace());
    let mut second: String = rest.by_ref().take(NAME_LINE).collect();
    if (truncated || rest.next().is_some()) && !second.is_empty() {
        second.pop();
        second.push('…');
    }
    [
        chars[..split].iter().collect::<String>().trim().to_string(),
        second,
    ]
}

pub(super) fn channel_label(value: i32) -> String {
    if value == 0 {
        "Off".into()
    } else {
        value.to_string()
    }
}

impl AutomixerView {
    pub(super) fn collect_slots(network: &Network, out: &mut [usize; CAPACITY]) -> usize {
        let mut count = 0;
        for (i, slot) in network.slots.iter().enumerate() {
            if slot.owner.load(Ordering::Acquire) != 0 {
                out[count] = i;
                count += 1;
            }
        }
        out[..count].sort_by_key(|&i| network.slots[i].mic.load(Ordering::Acquire));
        count
    }

    pub(super) fn page_strips(&self) -> PageStrips {
        let mut slots = [0usize; CAPACITY];
        let count = Self::collect_slots(&self.network, &mut slots);
        let page = self.page.min(Self::page_count(count) - 1);
        let height = STRIP_BOTTOM - STRIPS_TOP;
        let stride = STRIP_W + STRIP_GAP;
        let mut items = [(0, (0.0, 0.0, 0.0, 0.0)); PER_PAGE];
        let mut len = 0;
        for (column, &slot) in slots[..count]
            .iter()
            .skip(page * PER_PAGE)
            .take(PER_PAGE)
            .enumerate()
        {
            items[column] = (
                slot,
                (MARGIN + column as f32 * stride, STRIPS_TOP, STRIP_W, height),
            );
            len += 1;
        }
        PageStrips { items, len }
    }

    #[cfg(test)]
    pub(super) fn visible(&self) -> Vec<(usize, Rect)> {
        self.page_strips().iter().collect()
    }

    pub(super) fn page_count(registered: usize) -> usize {
        registered.div_ceil(PER_PAGE).max(1)
    }

    pub(super) fn page_count_now(&self) -> usize {
        let mut slots = [0usize; CAPACITY];
        Self::page_count(Self::collect_slots(&self.network, &mut slots))
    }

    pub(super) fn module_power(module: Rect) -> Rect {
        (module.0 + 12.0, module.1 + 10.0, 28.0, 28.0)
    }

    pub(super) fn module_cog(module: Rect) -> Rect {
        (module.0 + module.2 - 48.0, module.1 + 8.0, 36.0, 32.0)
    }

    pub(super) fn strength_rect() -> Rect {
        (
            GAIN_MODULE.0 + 16.0,
            GAIN_MODULE.1 + 50.0,
            GAIN_MODULE.2 - 32.0,
            CONTROL_H,
        )
    }

    pub(super) fn spectral_control_rect(index: usize) -> Rect {
        let row = (
            SPECTRAL_MODULE.0 + 16.0,
            SPECTRAL_MODULE.1 + 50.0,
            SPECTRAL_MODULE.2 - 32.0,
            CONTROL_H,
        );
        ui_layout::row_equal::<2>(row, 10.0)[index]
    }

    pub(super) fn setup_popover_rect(spectral: bool) -> Rect {
        let module = if spectral {
            SPECTRAL_MODULE
        } else {
            GAIN_MODULE
        };
        (
            module.0,
            module.1 + module.3 + 4.0,
            module.2,
            SETUP_POPOVER_H,
        )
    }

    pub(super) fn setup_close_rect(spectral: bool) -> Rect {
        let pop = Self::setup_popover_rect(spectral);
        (pop.0 + pop.2 - 32.0, pop.1 + 7.0, 22.0, 22.0)
    }

    pub(super) fn setup_control_rect(spectral: bool, index: usize) -> Rect {
        let pop = Self::setup_popover_rect(spectral);
        let x = pop.0 + 16.0;
        let w = pop.2 - 32.0;
        if index < 2 {
            ui_layout::row_equal::<2>((x, pop.1 + 36.0, w, CONTROL_H), 10.0)[index]
        } else {
            ui_layout::row_equal::<3>((x, pop.1 + 100.0, w, CONTROL_H), 10.0)[index - 2]
        }
    }

    pub(super) fn setup_contains(&self, point: (f32, f32)) -> bool {
        self.setup_open && inside(point, Self::setup_popover_rect(self.spectral_setup))
    }

    #[cfg(test)]
    pub(super) fn controls(&self) -> Vec<(Control, Rect)> {
        let mut result = vec![
            (Control::Strength, Self::strength_rect()),
            (Control::SpectralAmount, Self::spectral_control_rect(0)),
            (Control::SpectralCut, Self::spectral_control_rect(1)),
        ];
        if self.setup_open {
            result.extend(
                self.setup()
                    .iter()
                    .copied()
                    .enumerate()
                    .map(|(i, id)| (id, Self::setup_control_rect(self.spectral_setup, i))),
            );
        }
        for (slot, rect) in self.page_strips().iter() {
            let layout = StripLayout::new(rect);
            let mic = self.network.slots[slot].mic.load(Ordering::Acquire);
            result.push((Control::Weight(mic), layout.weight));
            result.push((Control::SpectralWeight(mic), layout.spectral_weight));
            result.push((Control::SpectralBlend(mic), layout.eq_blend));
        }
        result
    }

    pub(super) fn placed_control_at(&self, point: (f32, f32)) -> Option<(Control, Rect)> {
        let strength = Self::strength_rect();
        if inside(point, strength) {
            return Some((Control::Strength, strength));
        }
        let amount = Self::spectral_control_rect(0);
        if inside(point, amount) {
            return Some((Control::SpectralAmount, amount));
        }
        let cut = Self::spectral_control_rect(1);
        if inside(point, cut) {
            return Some((Control::SpectralCut, cut));
        }
        if self.setup_open {
            let popover = Self::setup_popover_rect(self.spectral_setup);
            if inside(point, popover) {
                for (index, id) in self.setup().iter().copied().enumerate() {
                    let rect = Self::setup_control_rect(self.spectral_setup, index);
                    if inside(point, rect) {
                        return Some((id, rect));
                    }
                }
                return None;
            }
        }
        for (slot, rect) in self.page_strips().iter() {
            let layout = StripLayout::new(rect);
            let mic = self.network.slots[slot].mic.load(Ordering::Acquire);
            for (id, rect) in [
                (Control::Weight(mic), layout.weight),
                (Control::SpectralWeight(mic), layout.spectral_weight),
                (Control::SpectralBlend(mic), layout.eq_blend),
            ] {
                if inside(point, rect) {
                    return Some((id, rect));
                }
            }
        }
        None
    }

    pub(super) fn control_at(&self, point: (f32, f32)) -> Option<(Control, Rect)> {
        self.placed_control_at(point)
            .filter(|(id, _)| self.control_enabled(*id))
    }

    pub(super) fn value_rect(id: Control, r: Rect) -> Rect {
        if matches!(id, Control::Weight(_) | Control::SpectralWeight(_)) {
            KnobLayout::new(r).value_rect(r.0, r.2)
        } else if matches!(id, Control::SpectralBlend(_)) {
            (r.0 + r.2 * 0.48, r.1 + 3.0, r.2 * 0.52 - 5.0, 17.0)
        } else {
            (r.0 + r.2 * 0.43, r.1 + 3.0, r.2 * 0.57 - 6.0, 24.0)
        }
    }

    pub(super) fn strip_rect_for_mic(&self, mic: usize) -> Option<Rect> {
        self.page_strips()
            .iter()
            .find(|(slot, _)| self.network.slots[*slot].mic.load(Ordering::Acquire) == mic)
            .map(|(_, strip)| strip)
    }

    pub(super) fn midi_menu_body(&self) -> Option<Rect> {
        let OpenMenu::Midi { mic, .. } = self.menu? else {
            return None;
        };
        let strip = self.strip_rect_for_mic(mic)?;
        let anchor = StripLayout::new(strip).midi;
        let height = CHANNELS as f32 * ROW + 32.0;
        Some((
            anchor.0.min(SIZE.0 - MARGIN - 256.0),
            (anchor.1 - height - 4.0).max(8.0),
            256.0,
            height,
        ))
    }

    pub(super) fn group_menu_body(&self) -> Option<Rect> {
        let OpenMenu::Group { mic } = self.menu? else {
            return None;
        };
        let strip = self.strip_rect_for_mic(mic)?;
        let anchor = StripLayout::new(strip).group;
        let width = anchor.2.max(115.0);
        let height = GROUP_CHOICES.len() as f32 * GROUP_ROW_H + 8.0;
        let x = anchor.0.clamp(MARGIN, SIZE.0 - MARGIN - width);
        let below = anchor.1 + anchor.3 + 4.0;
        let y = if below + height <= TOOLTIP_Y - 4.0 {
            below
        } else {
            (anchor.1 - height - 4.0).max(8.0)
        };
        Some((x, y, width, height))
    }

    pub(super) fn active_menu_body(&self) -> Option<Rect> {
        self.midi_menu_body().or_else(|| self.group_menu_body())
    }

    pub(super) fn menu_row(body: Rect, column: usize, row: i32) -> Rect {
        (
            body.0 + 4.0 + column as f32 * 124.0,
            body.1 + 28.0 + row as f32 * ROW,
            120.0,
            ROW - 1.0,
        )
    }

    pub(super) fn group_menu_row(body: Rect, index: usize) -> Rect {
        (
            body.0 + 4.0,
            body.1 + 4.0 + index as f32 * GROUP_ROW_H,
            body.2 - 8.0,
            GROUP_ROW_H,
        )
    }
}
