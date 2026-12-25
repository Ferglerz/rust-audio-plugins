use std::sync::Arc;

/// Parse a numeric string after optionally stripping one of the given unit suffixes
/// (case-insensitive). Returns `None` for empty, non-numeric, or non-finite values.
pub fn parse_number_with_units(input: &str, units: &[&str]) -> Option<f32> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let mut num = trimmed;
    for unit in units {
        let unit_lower = unit.to_ascii_lowercase();
        if !unit_lower.is_empty() && lower.ends_with(&unit_lower) {
            let split = trimmed.len().saturating_sub(unit.len());
            num = trimmed[..split].trim();
            break;
        }
    }
    num.parse::<f32>().ok().filter(|v| v.is_finite())
}

/// Format a millisecond value as `ms` below 1000 ms and `s` at or above 1000 ms.
pub fn v2s_time_ms() -> Arc<dyn Fn(f32) -> String + Send + Sync> {
    Arc::new(|value: f32| {
        if value >= 1000.0 {
            format!("{:.2} s", value * 0.001)
        } else if value < 10.0 {
            format!("{value:.1} ms")
        } else {
            format!("{value:.0} ms")
        }
    })
}

/// Parse a time string in `ms`, `s`, or bare milliseconds, clamped to `min_ms..=max_ms`.
pub fn s2v_time_ms(min_ms: f32, max_ms: f32) -> Arc<dyn Fn(&str) -> Option<f32> + Send + Sync> {
    Arc::new(move |text: &str| {
        let trimmed = text.trim();
        let lower = trimmed.to_ascii_lowercase();
        let ms = if let Some(val) = lower.strip_suffix("ms") {
            val.trim().parse::<f32>().ok()?
        } else if let Some(val) = lower.strip_suffix('s') {
            val.trim().parse::<f32>().ok()? * 1000.0
        } else {
            trimmed.parse::<f32>().ok()?
        };
        ms.is_finite().then(|| ms.clamp(min_ms, max_ms))
    })
}

/// Format a decibel value with `digits` decimal places.
pub fn v2s_db(digits: usize) -> Arc<dyn Fn(f32) -> String + Send + Sync> {
    Arc::new(move |value: f32| format!("{value:.digits$} dB"))
}

/// Parse a decibel string with optional `dB` suffix, clamped to `min_db..=max_db`.
pub fn s2v_db(min_db: f32, max_db: f32) -> Arc<dyn Fn(&str) -> Option<f32> + Send + Sync> {
    Arc::new(move |text: &str| {
        parse_number_with_units(text, &["db"]).map(|v| v.clamp(min_db, max_db))
    })
}

/// Format a frequency value in Hz below 1000 Hz and kHz at or above 1000 Hz.
pub fn v2s_hz() -> Arc<dyn Fn(f32) -> String + Send + Sync> {
    Arc::new(|value: f32| {
        if value >= 1000.0 {
            format!("{:.2} kHz", value * 0.001)
        } else if value >= 100.0 {
            format!("{value:.0} Hz")
        } else {
            format!("{value:.1} Hz")
        }
    })
}

/// Parse a frequency string accepting `Hz`, `kHz`, `k`, or bare Hz, clamped to `min_hz..=max_hz`.
pub fn s2v_hz(min_hz: f32, max_hz: f32) -> Arc<dyn Fn(&str) -> Option<f32> + Send + Sync> {
    Arc::new(move |text: &str| {
        let trimmed = text.trim();
        let lower = trimmed.to_ascii_lowercase();
        let hz = if let Some(val) = lower.strip_suffix("khz") {
            val.trim().parse::<f32>().ok()? * 1000.0
        } else if let Some(val) = lower.strip_suffix('k') {
            val.trim().parse::<f32>().ok()? * 1000.0
        } else if let Some(val) = lower.strip_suffix("hz") {
            val.trim().parse::<f32>().ok()?
        } else {
            trimmed.parse::<f32>().ok()?
        };
        hz.is_finite().then(|| hz.clamp(min_hz, max_hz))
    })
}
