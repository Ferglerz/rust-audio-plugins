use crate::{
    params::{DereverbParams, EngineKind},
    telemetry::POINTS,
};
use nih_plug::prelude::FloatParam;
use pleasant_ui::draw::KnobLayout;

pub(super) type Rect = (f32, f32, f32, f32);
pub(super) const SIZE: (f32, f32) = (800.0, 588.0 + pleasant_ui::draw::TOOLTIP_HEIGHT);
pub(super) const KNOB: Rect = (600.0, 146.0, 160.0, 198.0);
const WINDOW_BUTTONS: (Rect, Rect) =
    pleasant_ui::layout::window_buttons(SIZE.0 - 20., 23., 72., 28.);
pub(super) const THEME: Rect = WINDOW_BUTTONS.0;
pub(super) const FULLSCREEN: Rect = WINDOW_BUTTONS.1;
pub(super) const LIVE: Rect = (478.0, 23.0, 62.0, 28.0);
pub(super) const HIGH_QUALITY: Rect = (548.0, 23.0, 120.0, 28.0);
#[cfg(not(feature = "vocal-preview"))]
pub(super) const ENGINE_BUTTONS: &[(Rect, &str, EngineKind)] = &[
    ((200.0, 23.0, 86.0, 28.0), "DPDFNet", EngineKind::DpdfNet),
    ((294.0, 23.0, 99.0, 28.0), "NARA-WPE", EngineKind::NaraWpe),
    ((401.0, 23.0, 62.0, 28.0), "DTLN", EngineKind::Dtln),
];
#[cfg(feature = "vocal-preview")]
pub(super) const ENGINE_BUTTONS: &[(Rect, &str, EngineKind)] = &[
    ((178.0, 23.0, 74.0, 28.0), "DPDFNet", EngineKind::DpdfNet),
    ((259.0, 23.0, 84.0, 28.0), "NARA-WPE", EngineKind::NaraWpe),
    ((350.0, 23.0, 50.0, 28.0), "DTLN", EngineKind::Dtln),
    ((407.0, 23.0, 56.0, 28.0), "Vocal", EngineKind::Vocal),
];
pub(super) const GRAPH: Rect = (64.0, 432.0, 496.0, 88.0);
pub(super) const HISTORY_FLOOR: f32 = -90.0;
pub(super) const CURVE: Rect = (64.0, 142.0, 496.0, 210.0);
pub(super) const RELATIVE: Rect = (302.0, 86.0, 120.0, 28.0);
pub(super) const ABSOLUTE: Rect = (432.0, 86.0, 128.0, 28.0);
pub(super) const FLAT: Rect = (600.0, 370.0, 70.0, 28.0);
pub(super) const LOUDER_BUTTON: Rect = (680.0, 370.0, 84.0, 28.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ParamSlider {
    Guard,
    #[cfg(feature = "vocal-preview")]
    Dryness,
}

impl ParamSlider {
    pub(super) fn rect(self) -> Rect {
        match self {
            Self::Guard => (600.0, 517.0, 164.0, 34.0),
            #[cfg(feature = "vocal-preview")]
            Self::Dryness => (LIVE.0, 20.0, HIGH_QUALITY.0 + HIGH_QUALITY.2 - LIVE.0, 34.0),
        }
    }

    pub(super) fn track(self) -> (f32, f32) {
        let (x, _, w, _) = self.rect();
        (x + 4.0, w - 8.0)
    }

    pub(super) fn param(self, params: &DereverbParams) -> &FloatParam {
        match self {
            Self::Guard => &params.transient_guard,
            #[cfg(feature = "vocal-preview")]
            Self::Dryness => &params.dryness,
        }
    }

    pub(super) fn at(_engine: EngineKind, (x, y): (f32, f32)) -> Option<Self> {
        #[cfg(feature = "vocal-preview")]
        if _engine == EngineKind::Vocal && pleasant_ui::point_in_rect(x, y, Self::Dryness.rect()) {
            return Some(Self::Dryness);
        }
        pleasant_ui::point_in_rect(x, y, Self::Guard.rect()).then_some(Self::Guard)
    }
}

#[cfg(all(test, feature = "vocal-preview"))]
#[test]
fn vocal_slider_reuses_only_the_quality_area() {
    assert!(ENGINE_BUTTONS.windows(2).all(|buttons| {
        let (x, _, width, _) = buttons[0].0;
        let (next, _, _, _) = buttons[1].0;
        x + width < next
    }));
    let (x, _, width, _) = ENGINE_BUTTONS.last().unwrap().0;
    assert!(x + width < ParamSlider::Dryness.rect().0);
    let (left, span) = ParamSlider::Dryness.track();
    assert!(left + span < THEME.0);
    for point in [(left, 47.0), (left + span, 47.0)] {
        for (engine, _) in EngineKind::MODES {
            let expected = (engine == EngineKind::Vocal).then_some(ParamSlider::Dryness);
            assert_eq!(ParamSlider::at(engine, point), expected);
        }
    }
}

pub(super) fn value_rect() -> Rect {
    KnobLayout::new(KNOB).value_rect(KNOB.0 + 20.0, KNOB.2 - 40.0)
}

pub(super) fn recent_power(history: &[f32; POINTS]) -> f64 {
    let recent = &history[POINTS - 20..];
    recent
        .iter()
        .map(|&rms| f64::from(rms).powi(2))
        .sum::<f64>()
        / recent.len() as f64
}
