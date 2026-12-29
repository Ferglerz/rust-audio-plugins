use super::*;
use nih_plug_vizia::vizia::vg::{Paint, Path};
use pleasant_ui::piano::is_black;

// Trace one closed key, cutting the neighbouring accidentals out of each
// natural. The inset follows the same edges for hover and held notes.
fn append_key(path: &mut Path, note: u8, inset: f32) {
    let (x, y, w, h) = PIANO.key_rect(note);
    let (left, right) = (x + inset, x + w - inset);
    let (top, bottom) = (y + inset, y + h - inset);
    path.move_to(left, bottom);
    path.line_to(right, bottom);
    if note < 108 && is_black(note + 1) {
        let (bx, by, _, bh) = PIANO.key_rect(note + 1);
        path.line_to(right, by + bh + inset);
        path.line_to(bx - inset, by + bh + inset);
        path.line_to(bx - inset, top);
    } else {
        path.line_to(right, top);
    }
    if note > 21 && is_black(note - 1) {
        let (bx, by, bw, bh) = PIANO.key_rect(note - 1);
        path.line_to(bx + bw + inset, top);
        path.line_to(bx + bw + inset, by + bh + inset);
        path.line_to(left, by + bh + inset);
    } else {
        path.line_to(left, top);
    }
    path.close();
}

// Black keys lie on natural-key boundaries, so a uniform semitone grid
// would put peaks slightly off the centres of the keys they represent.
fn centre(note: u8) -> f32 {
    let (x, _, w, _) = PIANO.key_rect(note);
    x + w * 0.5
}

fn chord_bounds(chord: crate::chord::Bracket) -> Option<(f32, f32)> {
    if chord.count < 2 || chord.opacity <= 0. || chord.high < 21 || chord.low > 108 {
        return None;
    }
    let (x, _, w, _) = KEYS;
    let left = if chord.low < 21 { x } else { centre(chord.low) };
    let right = if chord.high > 108 {
        x + w
    } else {
        centre(chord.high)
    };
    // Leave room for the count even for a semitone or a clipped interval.
    if right - left >= 30. {
        return Some((left, right));
    }
    let start = ((left + right - 30.) * 0.5).clamp(x, x + w - 30.);
    Some((start, start + 30.))
}

fn midi_x(midi: f32) -> Option<f32> {
    if !(21. ..=108.).contains(&midi) {
        return None;
    }
    let n = (midi.floor() as u8).min(107);
    Some(centre(n) + (centre(n + 1) - centre(n)) * (midi - n as f32))
}

fn frequency_x(hz: f32) -> Option<f32> {
    midi_x(69. + 12. * (hz / 440.).log2())
}

struct Tracking {
    root: f32,
    radius: f32,
    ink: Ink,
}

impl Tracking {
    fn new(p: &Patch, osc: usize) -> Self {
        // Use the Pitch control's tuning, independent of the sounding voice.
        const C3: f32 = 48.;
        Self {
            root: C3 + pitch(p.knobs[POSITIONS[osc] + 1]),
            radius: 12. * p.knobs[OSC_TRACK[osc]],
            ink: color(POSITIONS[osc]),
        }
    }

    fn amount(&self, note: u8) -> f32 {
        (self.radius + 1. - (note as f32 - self.root).abs()).clamp(0., 1.)
    }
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
    pub(super) fn performance_wheels(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let (_, y, _, _) = WHEEL_PANEL;
        let fraction = self.orbit_fraction();
        if fraction > 0. {
            let prev = d.alpha_mul;
            d.alpha_mul = prev * fraction;
            glass_panel(d, WHEEL_PANEL, 1.);
            d.alpha_mul = prev;
        }
        let span = if f.chord.sounding >= 2 {
            f.chord.high - f.chord.low
        } else {
            0
        };
        for (s, number) in [(CHORD_SIZE, f.chord.sounding), (CHORD_SPAN, span)] {
            let r @ (x, y, w, h) = source(s);
            let ink = SOURCE[s];
            let active = self.source() == Some(s) || self.page == Page::Motion(s);
            if active || d.is_hovered(r) {
                d.panel_fill(r, tint(ink, 0.14));
            }
            if self.source_assigned(p, s) {
                d.circle(x + 4., y + 11., 1.8, ink, true);
            }
            d.with_label_font(|d| d.text(x + 10., y + 15., SOURCES[s], 11., TEXT));
            d.text_right(x + w - 4., y + 15., &number.to_string(), 10., ink);
            slider_fill(d, (x + 10., y + h - 6., w - 14.), 3., 0., f.shared[s], ink);
        }
        let pending = *self.monitor.wheels.lock();
        for (i, (s, label)) in [(PITCH_WHEEL, "Pitch"), (MOD_WHEEL, "Mod")]
            .into_iter()
            .enumerate()
        {
            let (l, top, width, h) = wheel_rect(i);
            let cx = l + width * 0.5;
            let ink = SOURCE[s];
            if d.is_hovered(source(s)) || self.source() == Some(s) {
                d.panel_fill(source(s), tint(ink, 0.14));
            }
            if self.source_assigned(p, s) {
                d.circle(cx - 18., y + 7., 1.8, ink, true);
            }
            d.with_label_font(|d| d.text_centered(cx, y + 11., label, 11., ink));
            let n = pending[i].unwrap_or(f.wheels[i]);
            let cy = top + 5. + (1. - n) * (h - 10.);
            d.rounded_rect(cx - 14., top, 28., h, 5., BG);
            d.rounded_rect(cx - 10., top + 2., 20., h - 4., 4., LINE);
            for ridge in 0..11 {
                let t = (ridge as f32 + ((1. - n) * 9.).fract()) / 11.;
                let strength = 1. - (2. * t - 1.).abs();
                let py = top + 3. + t * (h - 6.);
                d.line(
                    cx - 9.,
                    py,
                    cx + 9.,
                    py,
                    tint(TEXT, 0.09 + 0.28 * strength),
                    1.,
                );
            }
            d.rounded_rect(cx - 12., cy - 4., 24., 8., 3., BG);
            d.rounded_rect(cx - 10., cy - 1.5, 20., 3., 1.5, ink);
            for tick in 0..=4 {
                let py = top + 5. + tick as f32 * (h - 10.) / 4.;
                d.line(
                    cx + 15.,
                    py,
                    cx + 18.,
                    py,
                    if tick == 2 && i == 0 { ink } else { MUTED },
                    1.,
                );
            }
        }
    }

    pub(super) fn chord_bracket(&self, d: &mut Draw, chord: crate::chord::Bracket) {
        let Some((left, right)) = chord_bounds(chord) else {
            return;
        };
        let mid = (left + right) * 0.5;
        let y = KEYS.1 + KEYS.3 + 9.5;
        let count = chord.count.to_string();
        let ink = tint(SOURCE[CHORD_SPAN], chord.opacity);
        let font = d.font;
        d.font = self.bold.get();
        let gap = 4. + d.text_width(&count, 12.) * 0.5;
        for (x, end) in [(left, mid - gap), (right, mid + gap)] {
            d.poly(&[(x, y - 5.), (x, y), (end, y)], ink, 1.25);
        }
        d.text_centered(
            mid,
            y + 4.,
            &count,
            12.,
            tint(SOURCE[CHORD_SIZE], chord.opacity),
        );
        d.font = font;
    }

    pub(in crate::ui) fn tracking_oscillator(&self) -> Option<usize> {
        self.page.overview_osc()?;
        let key = match self.drag {
            Some(
                Drag::Position(Value::Knob(i), ..)
                | Drag::Adjust {
                    key: Value::Knob(i) | Value::Depth(_, i),
                    ..
                },
            ) => i,
            None | Some(Drag::Route(_)) => destination(self.hovered())?,
            _ => return None,
        };
        (0..3).find(|&j| key == OSC_TRACK[j] || key == POSITIONS[j] + 1)
    }

    pub(super) fn keyboard_with_spectrum(&self, d: &mut Draw, p: &Patch, rate: f32) {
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
        let tracking = self.tracking_oscillator().map(|j| Tracking::new(p, j));
        let hovered = d.hover.and_then(|(x, y)| PIANO.note_at(x, y));
        let mut white = Path::new();
        let mut black = Path::new();
        let mut held = Path::new();
        let mut hover = Path::new();
        for n in PIANO.keys() {
            let keys = if is_black(n) { &mut black } else { &mut white };
            append_key(keys, n, 0.);
            if self.keyboard.is_down(n) {
                append_key(&mut held, n, 1.);
            } else if hovered == Some(n) {
                append_key(&mut hover, n, 1.);
            }
        }
        let white_fill = if d.light {
            tint(BG, 0.32)
        } else {
            tint(TEXT, 0.48)
        };
        let black_fill = if d.light {
            tint(TEXT, 0.76)
        } else {
            tint(BG, 0.78)
        };
        d.c.save();
        d.c.translate(d.ox + d.offset_x * d.s, d.oy);
        d.c.scale(d.s, d.s);
        d.c.fill_path(&white, &Paint::color(d.color(white_fill)));
        d.c.fill_path(&black, &Paint::color(d.color(black_fill)));
        // Keep the tint under held notes and inside the exact piano key outlines.
        if let Some(range) = &tracking {
            for note in PIANO.keys() {
                let amount = range.amount(note);
                if amount > 0. {
                    let mut key = Path::new();
                    append_key(&mut key, note, 0.);
                    let opacity = if is_black(note) { 0.36 } else { 0.68 };
                    let fill = tint(range.ink, amount * opacity);
                    d.c.fill_path(&key, &Paint::color(d.color(fill)));
                }
            }
        }
        for (path, fill) in [(&held, tint(GOLD, 0.72)), (&hover, tint(GOLD, 0.28))] {
            if !path.is_empty() {
                d.c.fill_path(path, &Paint::color(d.color(fill)));
            }
        }
        let outline = Paint::color(d.color(if d.light { LINE } else { BG }));
        d.c.stroke_path(&white, &outline);
        d.c.stroke_path(&black, &outline);
        // Mask the outer corners after compositing the keys and spectrum.
        let mut corners = Path::new();
        for (a, b, dx, dy) in [
            (x, y, 1., 1.),
            (x + w, y, -1., 1.),
            (x, y + h, 1., -1.),
            (x + w, y + h, -1., -1.),
        ] {
            corners.move_to(a - dx, b - dy);
            corners.line_to(a + 8. * dx, b - dy);
            corners.line_to(a + 8. * dx, b);
            corners.bezier_to(a + 3.58 * dx, b, a, b + 3.58 * dy, a, b + 8. * dy);
            corners.line_to(a - dx, b + 8. * dy);
            corners.close();
        }
        d.c.fill_path(&corners, &Paint::color(d.color(BG)));
        d.c.restore();

        if let Some(range) = tracking {
            if let Some(cx) = midi_x(range.root) {
                d.circle(cx, y + 10., 5., BG, true);
                d.circle(cx, y + 10., 3., range.ink, true);
            }
        }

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

    pub(super) fn orbit_wave(&self, d: &mut Draw, bounds: Rect) {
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
        let (x, y, w, h) = bounds;
        let gain = 0.44 * h / peak.max(0.04);
        for (channel, ink) in [(1, SKY), (0, AQUA)] {
            let points: [_; 360] = std::array::from_fn(|i| {
                (
                    x + 1. + (w - 2.) * i as f32 / 359.,
                    y + h * 0.5 - scope.wave[i][channel] * gain,
                )
            });
            d.poly(&points, tint(ink, 0.15 * scope.opacity), 1.25);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracking_range_uses_c3_plus_oscillator_tuning() {
        let mut p = Patch::default();
        let range = Tracking::new(&p, 0);
        assert_eq!(range.root, 48.);
        assert_eq!(PIANO.keys().filter(|&n| range.amount(n) > 0.).count(), 25);
        p.knobs[POS_B + 1] = pitch_value(6.);
        p.knobs[OSC_TRACK[1]] = 0.5;
        let range = Tracking::new(&p, 1);
        assert_eq!(midi_x(range.root), Some(centre(54)));
        assert_eq!(range.amount(48), 1.);
        assert_eq!(range.amount(60), 1.);
        assert_eq!(range.amount(61), 0.);
        p.knobs[POS_C + 1] = pitch_value(-1.5);
        p.knobs[OSC_TRACK[2]] = 0.;
        let range = Tracking::new(&p, 2);
        assert_eq!(midi_x(range.root), Some((centre(46) + centre(47)) / 2.));
        assert_eq!(range.amount(46), 0.5);
        assert_eq!(range.amount(47), 0.5);
        assert_eq!(range.amount(48), 0.);
        p.knobs[POS_A + 1] = pitch_value(-24.);
        let range = Tracking::new(&p, 0);
        assert_eq!(range.root, 24.);
        assert_eq!(PIANO.keys().filter(|&n| range.amount(n) > 0.).count(), 16);
    }

    #[test]
    fn chord_bracket_tracks_black_keys_and_stays_under_the_visible_keyboard() {
        let bounds = |low, high| {
            chord_bounds(crate::chord::Bracket {
                low,
                high,
                count: 2,
                sounding: 2,
                opacity: 1.,
            })
        };
        assert_eq!(bounds(49, 66), Some((centre(49), centre(66))));
        assert_eq!(bounds(0, 127), Some((KEYS.0, KEYS.0 + KEYS.2)));
        assert_eq!(bounds(0, 16), None);
        assert_eq!(bounds(115, 120), None);
        for n in 21..108 {
            let (l, r) = bounds(n, n + 1).unwrap();
            assert!(l >= KEYS.0 && r <= KEYS.0 + KEYS.2 && r - l >= 29.99);
        }
    }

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
