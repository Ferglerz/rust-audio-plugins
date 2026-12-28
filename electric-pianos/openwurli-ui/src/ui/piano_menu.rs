//! Shared geometry for the instrument selector, menu drawing and pointer hits.
use super::*;

pub(super) const SELECTOR: Rect = ((EDITOR_WIDTH - 252.) / 2., 10., 252., 32.);
const COLUMN: f32 = 204.;
const PAD: f32 = 8.;
const MENU: Rect = (
    (EDITOR_WIDTH - 3. * COLUMN) / 2.,
    SELECTOR.1 + SELECTOR.3 + 4.,
    3. * COLUMN,
    350.,
);

pub(super) fn entries() -> impl Iterator<Item = (Rect, &'static str, Option<Instrument>)> {
    Instrument::MENU_COLUMNS
        .iter()
        .enumerate()
        .flat_map(|(i, groups)| {
            let x = MENU.0 + i as f32 * COLUMN + PAD;
            let width = COLUMN - 2. * PAD;
            let mut y = MENU.1 + PAD;
            let count = groups.iter().map(|(_, items)| items.len()).sum::<usize>();
            let row = (MENU.3 - 2. * PAD - groups.len() as f32 * 21.) / count as f32;
            groups.iter().flat_map(move |&(heading, models)| {
                let top = y;
                y += 21. + row * models.len() as f32;
                std::iter::once(((x, top, width, 21.), heading, None)).chain(
                    models.iter().enumerate().map(move |(j, &model)| {
                        (
                            (x, top + 21. + j as f32 * row, width, row),
                            model.label(),
                            Some(model),
                        )
                    }),
                )
            })
        })
}

pub(super) fn hit(x: f32, y: f32) -> Option<Target> {
    entries().find_map(|(rect, _, model)| {
        model
            .filter(|_| point_in_rect(x, y, rect))
            .map(Target::PianoChoice)
    })
}

pub(super) fn selector(d: &mut Draw, model: Instrument, open: bool) {
    d.tab_button(SELECTOR, model.label(), true, GOLD);
    let (x, y, w, h) = SELECTOR;
    let (cx, cy) = (x + w - 16., y + h / 2.);
    let dy = if open { -2. } else { 2. };
    d.poly(
        &[(cx - 4., cy - dy), (cx, cy + dy), (cx + 4., cy - dy)],
        if open { GOLD } else { MUTED },
        1.4,
    );
}

pub(super) fn paint(d: &mut Draw, selected: Instrument) {
    d.panel(MENU, PANEL, LINE);
    for i in 1..3 {
        let x = MENU.0 + i as f32 * COLUMN;
        d.line(x, MENU.1 + PAD, x, MENU.1 + MENU.3 - PAD, LINE, 1.);
    }
    for (rect, label, model) in entries() {
        if let Some(model) = model {
            d.button(rect, label, selected == model, GOLD);
        } else {
            d.text(rect.0 + 8., rect.1 + 15., label, 11., TEXT);
        }
    }
}
