use super::*;
use pleasant_ui::piano::is_black;

// Black keys lie on natural-key boundaries, so a uniform semitone grid
// would put peaks slightly off the centres of the keys they represent.
fn centre(note: u8) -> f32 {
    let (x, _, w, _) = PIANO.key_rect(note);
    x + w * 0.5
}
fn frequency_x(hz: f32) -> Option<f32> {
    let midi = 69. + 12. * (hz / 440.).log2();
    if !(21. ..=108.).contains(&midi) {
        return None;
    }
    let n = (midi.floor() as u8).min(107);
    Some(centre(n) + (centre(n + 1) - centre(n)) * (midi - n as f32))
}

// Interpolate local maxima in dB to avoid snapping low notes to FFT bins.
fn spectrum_points(bins: &[f32], rate: f32) -> Vec<(f32, f32)> {
    let (_, y, _, h) = KEYS;
    let mut points = vec![(centre(21), y + h)];
    let step = rate / scope::SIZE as f32;
    for (i, v) in bins.windows(3).enumerate() {
        let bin = (i + 1) as f32;
        if (bin - 1.) * step > 4187. {
            break;
        }
        let mut db = v[1];
        let mut offset = 0.;
        if db > v[0] && db >= v[2] {
            offset = 0.5 * (v[0] - v[2]) / (v[0] - 2. * db + v[2]);
            db -= 0.25 * (v[0] - v[2]) * offset;
        }
        let hz = (bin + offset) * step;
        // Allow for sub-bin estimation error exactly at the two end keys.
        let hz = if offset != 0. && (hz - 27.5).abs() < 0.025 * step {
            27.5
        } else if offset != 0. && (hz - 4186.009).abs() < 0.025 * step {
            4186.009
        } else {
            hz
        };
        if let Some(x) = frequency_x(hz) {
            points.push((x, y + h - (h - 2.) * ((db + 84.) / 84.).clamp(0., 1.)));
        }
    }
    points.push((centre(108), y + h));
    points
}
impl Surface {
    pub(super) fn keyboard_with_spectrum(&self, d: &mut Draw, rate: f32) {
        let scope = self.scope.borrow();
        let (x, y, w, h) = KEYS;
        d.rect(x, y, w, h, PANEL);
        if scope.opacity > 0. {
            let points = spectrum_points(&scope.levels, rate);
            d.scissor(x, y, w, h);
            d.area_gradient_span(
                &points,
                y + h,
                x,
                x + w,
                tint(AQUA, 0.62 * scope.opacity),
                tint(IRIS, 0.58 * scope.opacity),
            );
            d.poly_gradient_above(
                &points,
                y + h,
                x,
                x + w,
                tint(AQUA, scope.opacity),
                tint(IRIS, scope.opacity),
                2.3,
            );
            d.reset_scissor();
        }
        let hovered = d.hover.and_then(|(x, y)| PIANO.note_at(x, y));
        let mut white_rects = [(0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32); 52];
        let mut white_count = 0usize;
        let mut black_rects = [(0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32); 36];
        let mut black_count = 0usize;
        let mut outline_segs = [((0.0_f32, 0.0_f32), (0.0_f32, 0.0_f32)); 88 * 4];
        let mut outline_count = 0usize;
        for n in PIANO.keys() {
            let r = PIANO.key_rect(n);
            if is_black(n) {
                if black_count < black_rects.len() {
                    black_rects[black_count] = r;
                    black_count += 1;
                }
            } else if white_count < white_rects.len() {
                white_rects[white_count] = r;
                white_count += 1;
            }
            let (rx, ry, rw, rh) = r;
            outline_segs[outline_count] = ((rx, ry), (rx + rw, ry));
            outline_segs[outline_count + 1] = ((rx + rw, ry), (rx + rw, ry + rh));
            outline_segs[outline_count + 2] = ((rx + rw, ry + rh), (rx, ry + rh));
            outline_segs[outline_count + 3] = ((rx, ry + rh), (rx, ry));
            outline_count += 4;
        }
        let white_fill = if d.light { tint(BG, 0.32) } else { tint(TEXT, 0.48) };
        let black_fill = if d.light { tint(TEXT, 0.76) } else { tint(BG, 0.78) };
        d.fill_rects(&white_rects[..white_count], white_fill);
        d.fill_rects(&black_rects[..black_count], black_fill);
        for n in PIANO.keys() {
            if self.keyboard.is_down(n) || hovered == Some(n) {
                Piano::highlight(
                    d,
                    PIANO.key_rect(n),
                    tint(GOLD, if self.keyboard.is_down(n) { 0.72 } else { 0.28 }),
                );
            }
        }
        d.stroke_segments(&outline_segs[..outline_count], if d.light { LINE } else { BG }, 1.0);
        const OCTAVE_LABELS: [&str; 8] = ["C1", "C2", "C3", "C4", "C5", "C6", "C7", "C8"];
        for (idx, n) in (24..=108).step_by(12).enumerate() {
            d.text_centered(
                centre(n),
                y + h - 4.,
                OCTAVE_LABELS[idx],
                10.,
                if d.light { TEXT } else { BG },
            );
        }
    }

    pub(super) fn orbit_wave(&self, d: &mut Draw) {
        let scope = self.scope.borrow();
        let peak = scope
            .wave
            .iter()
            .flatten()
            .map(|v| v.abs())
            .fold(0., f32::max);
        if peak < 1e-5 || scope.opacity <= 0. {
            return;
        }
        let (x, y, w, h) = ORBIT_HIT;
        let gain = 0.44 * h / peak.max(0.04);
        d.scissor(x, y, w, h);
        for (channel, ink) in [(1, SKY), (0, AQUA)] {
            let points: [_; 360] = std::array::from_fn(|i| {
                (
                    x + 1. + (w - 2.) * i as f32 / 359.,
                    y + h * 0.5 - scope.wave[i][channel] * gain,
                )
            });
            d.poly(&points, tint(ink, 0.15 * scope.opacity), 1.25);
        }
        d.reset_scissor();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pitches_and_pointer_hits_share_all_88_key_centres() {
        assert_eq!(PIANO.keys().count(), 88);
        assert_eq!(frequency_x(20.), None);
        assert_eq!(frequency_x(5000.), None);
        for note in 21..=108 {
            let hz = 440. * 2_f32.powf((note as f32 - 69.) / 12.);
            let x = frequency_x(hz).unwrap();
            assert!((centre(note) - x).abs() < 0.01);
            assert_eq!(PIANO.note_at(x, KEYS.1 + 10.), Some(note));
        }
    }

    #[test]
    fn stereo_tone_peaks_align_with_naturals_and_accidentals() {
        let mut a = scope::Analyzer::default();
        for rate in [44100., 48000.] {
            for note in [21, 22, 48, 61, 69, 82, 108] {
                let hz = 440. * 2_f32.powf((note as f32 - 69.) / 12.);
                for i in 0..scope::SIZE {
                    let v = 0.5 * (std::f32::consts::TAU * hz * i as f32 / rate).sin();
                    a.trace.push([v, -v]);
                }
                a.analyze();
                let points = spectrum_points(&a.levels, rate);
                let peak = points.iter().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
                let error = (peak.0 - centre(note)).abs();
                assert!(error < 1.5, "MIDI {note} at {rate} Hz missed by {error} px");
            }
        }
    }
}
