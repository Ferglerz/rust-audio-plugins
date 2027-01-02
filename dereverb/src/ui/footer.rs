use super::*;

impl DereverbView {
    pub(super) fn paint_footer(
        &self,
        d: &mut Draw,
        engine: EngineKind,
        neural: bool,
        history_hover: Option<history::HistorySample>,
    ) {
        let status = self.shared.status.load(Ordering::Relaxed);
        let rate = self.shared.sample_rate.load(Ordering::Relaxed);
        let latency = self.shared.latency.load(Ordering::Relaxed);
        let active_quality = self.shared.quality.load(Ordering::Relaxed);
        let active_engine = self.shared.engine.load(Ordering::Relaxed);
        let active_slot = EngineKind::MODES
            .iter()
            .position(|&(kind, quality)| {
                kind as u32 == active_engine
                    && (!kind.has_quality() || quality.index() as u32 == active_quality)
            })
            .expect("active engine/quality must match a known mode");
        let switching = active_slot != engine.index(self.params.quality.value());
        let mode = match EngineKind::MODES[active_slot] {
            (EngineKind::Dtln, _) => "DTLN denoise",
            (EngineKind::NaraWpe, Quality::Live) => "NARA-WPE · Short",
            (EngineKind::NaraWpe, Quality::HighQuality) => "NARA-WPE · 20 MS",
            (EngineKind::DpdfNet, Quality::HighQuality) => "DPDFNet high quality",
            (EngineKind::DpdfNet, Quality::Live) => "DPDFNet live",
            #[cfg(feature = "vocal-preview")]
            (EngineKind::Vocal, _) => "Vocal preview",
        };
        let state: std::borrow::Cow<'static, str> = if switching {
            format!("{mode} · Switching mode").into()
        } else {
            match status {
                telemetry::ACTIVE => format!(
                    "{mode}   {:.1} kHz   {:.1} ms",
                    rate / 1000.0,
                    1000.0 * latency as f32 / rate.max(1.0)
                )
                .into(),
                telemetry::RECOVERING => "Recovering · Aligned passthrough".into(),
                telemetry::PREPARING => "Preparing engine · Aligned passthrough".into(),
                telemetry::FAILED => "Bypassed · Engine unavailable".into(),
                _ => "Waiting for audio".into(),
            }
        };
        d.line(36.0, 559.0, 764.0, 559.0, LINE, 1.0);
        let status_color = if status == telemetry::ACTIVE && !switching {
            TEAL
        } else {
            GOLD
        };
        if d.light {
            d.circle(39.0, 577.0, 3.0, status_color, true);
        }
        d.with_label_font(|d| {
            d.text(
                if d.light { 49.0 } else { 36.0 },
                581.0,
                &state,
                READABLE_LABEL_SIZE,
                if d.light { TEXT } else { status_color },
            );
        });
        let slider = self
            .slider_drag
            .map(|(slider, _, _)| slider)
            .or_else(|| self.hover.and_then(|point| ParamSlider::at(engine, point)));
        let tooltip: std::borrow::Cow<'static, str> = if status == telemetry::FAILED {
            self.shared.errors.lock().unwrap_or_else(|e| e.into_inner())[active_slot]
                .chars()
                .take(105)
                .collect::<String>()
                .into()
        } else if let Some(slider) = slider {
            match slider {
                ParamSlider::Guard => "Drag or scroll to set protection for attacks and s, sh, and h. Shift for fine adjustment.",
                #[cfg(feature = "vocal-preview")]
                ParamSlider::Dryness => "Drag or scroll to remove more early reflections. Shift for fine control. Double-click for Natural.",
            }.into()
        } else if let Some(sample) = history_hover {
            sample.tooltip().into()
        } else if self.hover.is_some_and(|p| point_in_rect(p.0, p.1, FULLSCREEN)) {
            pleasant_ui::editor::FULLSCREEN_HELP.into()
        } else if self.hover.is_some_and(|p| point_in_rect(p.0, p.1, THEME)) {
            "Cycle Dark, Light, and Auto appearance.".into()
        } else if let Some((_, _, kind)) = ENGINE_BUTTONS
            .iter()
            .find(|(rect, _, _)| self.hover.is_some_and(|p| point_in_rect(p.0, p.1, *rect)))
        {
            match kind {
                EngineKind::DpdfNet => "DPDFNet: neural voice restoration with Live and High Quality modes.",
                EngineKind::NaraWpe => "NARA-WPE: adaptive late reverb reduction. The filter learns from the incoming audio.",
                EngineKind::Dtln => "DTLN: speech denoising. At full strength, wet audio is limited to about 8 kHz.",
                #[cfg(feature = "vocal-preview")]
                EngineKind::Vocal => "Vocal targets room reflections in speech and singing. Adjust dryness separately from Strength.",
            }.into()
        } else if engine == EngineKind::NaraWpe
            && self.hover.is_some_and(|p| point_in_rect(p.0, p.1, LIVE))
        {
            "10 ms analysis window. A half-second average of the learned filter steadies removal."
                .into()
        } else if engine == EngineKind::NaraWpe
            && self
                .hover
                .is_some_and(|p| point_in_rect(p.0, p.1, HIGH_QUALITY))
        {
            "20 ms analysis window with finer frequency resolution and faster filter response."
                .into()
        } else if neural && self.hover.is_some_and(|p| point_in_rect(p.0, p.1, LIVE)) {
            "Live uses lighter neural spectral correction.".into()
        } else if neural
            && self
                .hover
                .is_some_and(|p| point_in_rect(p.0, p.1, HIGH_QUALITY))
        {
            "High Quality uses the full neural model with deep filtering.".into()
        } else if self
            .hover
            .is_some_and(|p| point_in_rect(p.0, p.1, RELATIVE))
        {
            "Relative: level against a 1-second RMS reference; weighting follows whole-recording gain changes.".into()
        } else if self
            .hover
            .is_some_and(|p| point_in_rect(p.0, p.1, ABSOLUTE))
        {
            "Absolute: original input RMS in dBFS; gain before Dereverb intentionally changes the weighting.".into()
        } else if self.hover.is_some_and(|p| point_in_rect(p.0, p.1, FLAT)) {
            "Flat: apply the same Strength at every input level.".into()
        } else if self
            .hover
            .is_some_and(|p| point_in_rect(p.0, p.1, LOUDER_BUTTON))
        {
            "Louder: reduce processing on quieter sounds. Drag the curve points to fine-tune."
                .into()
        } else if self.curve_drag.is_some()
            || self
                .hover
                .is_some_and(|p| self.node_at(p).is_some() || point_in_rect(p.0, p.1, CURVE))
        {
            "Drag points vertically; Shift for fine control. Double-click resets. The teal dot follows the loudest channel.".into()
        } else if self.edit.is_some() {
            "Type a percentage. Enter applies; Escape cancels.".into()
        } else if self.hover.is_some_and(|p| point_in_rect(p.0, p.1, KNOB)) {
            "Drag or scroll Strength; Shift for fine control. Click its value to type; double-click to reset.".into()
        } else {
            "Hover the history to inspect aligned levels. The In and Out readouts average the last 200 ms.".into()
        };
        d.bottom_tooltip(
            (
                36.0,
                588.0,
                SIZE.0 - 72.0,
                pleasant_ui::draw::TOOLTIP_HEIGHT,
            ),
            &tooltip,
            MUTED,
        );
    }
}
