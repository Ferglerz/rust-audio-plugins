use super::*;
use pleasant_dsp::spectrum::smooth_bins_f32;

const INPUT_FLOOR_DB: f32 = -120.0;

#[derive(Default)]
pub(super) struct DisplayFrame {
    pub(super) spec_in: Vec<f32>,
    pub(super) spec_out: Vec<f32>,
    pub(super) gain_db: Vec<f32>,
}

impl DisplayFrame {
    pub(super) fn refresh(&mut self, shared: &Shared, fft_size: usize, sample_rate: f64) {
        let on_grid = || {
            shared.fft_size.load(Ordering::Relaxed) == fft_size
                && f64::from(shared.sample_rate.load(Ordering::Relaxed)) == sample_rate
        };
        let expected = fft_size / 2;
        self.spec_in.clear();
        self.spec_out.clear();
        self.gain_db.clear();
        if !on_grid() || fft_size < 2 || sample_rate <= 0.0 || !sample_rate.is_finite() {
            return;
        }
        if let Ok(raw) = shared.spectrum_in_db.read() {
            if raw.len() == expected {
                self.spec_in.resize(raw.len(), INPUT_FLOOR_DB);
                smooth_bins_f32(&raw, &mut self.spec_in);
            }
        }
        if let Ok(raw) = shared.spectrum_out_db.read() {
            if raw.len() == expected {
                self.spec_out.resize(raw.len(), INPUT_FLOOR_DB);
                smooth_bins_f32(&raw, &mut self.spec_out);
            }
        }
        if let Ok(raw) = shared.spectral_gain_db.read() {
            if raw.len() == expected {
                self.gain_db.extend_from_slice(&raw);
            }
        }
        if !on_grid() {
            self.spec_in.clear();
            self.spec_out.clear();
            self.gain_db.clear();
        }
    }

    pub(super) fn reading(
        &self,
        layout: &GraphLayout,
        x: f32,
        fft_size: usize,
        bin_hz: f64,
        bypassed: bool,
    ) -> Option<Reading> {
        if !bin_hz.is_finite() || bin_hz <= 0.0 || fft_size < 2 {
            return None;
        }
        let max_idx = (fft_size / 2).saturating_sub(1);
        let hz = layout.x_to_freq(x).clamp(layout.min_freq, layout.max_freq);
        let bin = ((hz / bin_hz).round() as usize).clamp(1, max_idx + 1) - 1;
        Some(Reading {
            frequency: (bin + 1) as f64 * bin_hz,
            in_db: self.spec_in.get(bin).copied().filter(|v| v.is_finite()),
            out_db: self.spec_out.get(bin).copied().filter(|v| v.is_finite()),
            gain_db: if bypassed {
                Some(0.0)
            } else {
                self.gain_db.get(bin).copied().filter(|v| v.is_finite())
            },
            bypassed,
        })
    }
}

pub(super) struct Reading {
    frequency: f64,
    in_db: Option<f32>,
    out_db: Option<f32>,
    gain_db: Option<f32>,
    bypassed: bool,
}

impl Reading {
    pub(super) fn paint(&self, d: &mut Draw, layout: &GraphLayout) {
        let x = layout.freq_to_x(self.frequency);
        let top = layout.gy;
        let bottom = layout.gy + layout.gh;
        d.scissor(layout.gx, top, layout.gw, layout.gh);
        d.line(x, top, x, bottom, pleasant_ui::theme::with_alpha(MUTED, 0.7), 1.0);
        if let Some(gain) = self.gain_db {
            let y = layout
                .gain_db_to_y(f64::from(gain))
                .clamp(top + 5.0, bottom - 5.0);
            let col = if gain < -0.05 { TEAL } else { GOLD };
            d.circle(x, y, 4.0, col, true);
            d.circle(x, y, 4.0, TEXT, false);
        }
        if let Some(in_db) = self.in_db {
            let y = layout
                .mag_to_y(f64::from(in_db))
                .clamp(top + 5.0, bottom - 5.0);
            d.circle(x, y, 3.5, PANEL, true);
            d.circle(x, y, 3.5, TEXT, false);
        }
        d.reset_scissor();
    }

    pub(super) fn paint_footer(&self, d: &mut Draw, mut x: f32, y: f32) {
        let fmt_db = |db: Option<f32>| {
            db.map_or_else(
                || "—".into(),
                |v| {
                    if v <= INPUT_FLOOR_DB {
                        "≤ −120 dB".into()
                    } else {
                        format!("{v:.1} dB")
                    }
                },
            )
        };
        let frequency = if self.frequency >= 1000.0 {
            format!("{:.2} kHz", self.frequency / 1000.0)
        } else {
            format!("{:.0} Hz", self.frequency)
        };
        let input = fmt_db(self.in_db);
        let output = fmt_db(self.out_db);
        let gain = self.gain_db.map_or_else(
            || "—".into(),
            |v| {
                if v.abs() < 0.05 {
                    "0.0 dB".into()
                } else {
                    format!("{v:+.1} dB")
                }
            },
        );
        for (text, label) in [
            (frequency.as_str(), false),
            ("  ·  In ", true),
            (input.as_str(), false),
            ("  ·  Out ", true),
            (output.as_str(), false),
            ("  ·  Spectral ", true),
            (gain.as_str(), false),
        ] {
            let mut run = |d: &mut Draw| {
                d.text(
                    x,
                    y,
                    text,
                    READABLE_LABEL_SIZE,
                    if label { MUTED } else { TEXT },
                );
                x += d.text_width(text, READABLE_LABEL_SIZE);
            };
            if label {
                d.with_label_font(run);
            } else {
                run(d);
            }
        }
        if self.bypassed {
            d.with_label_font(|d| d.text(x, y, "  ·  Bypassed", READABLE_LABEL_SIZE, TEXT));
        }
    }
}
