use super::*;
use nih_plug_vizia::vizia::vg::{Paint, Path};
use pleasant_ui::piano::is_black;

// Trace one closed key, cutting the neighbouring accidentals out of each
// natural and rounding the four outer corners of the keyboard so no opaque
// corner mask bleeds black triangles over the cosmic backdrop.
fn append_key(bounds: Rect, path: &mut Path, note: u8, inset: f32) {
    let (x, y, w, h) = piano(bounds).key_rect(note);
    let (left, right) = (x + inset, x + w - inset);
    let (top, bottom) = (y + inset, y + h - inset);
    let rad = (6.5 - inset).max(0.);
    let round_left = note == 21 && rad > 0.5;
    let round_right = note == 108 && rad > 0.5;
    let k = 0.55228 * rad;

    // Bottom edge: left -> right
    if round_left {
        path.move_to(left + rad, bottom);
    } else {
        path.move_to(left, bottom);
    }
    if round_right {
        path.line_to(right - rad, bottom);
        path.bezier_to(right - rad + k, bottom, right, bottom - rad + k, right, bottom - rad);
    } else {
        path.line_to(right, bottom);
    }
    // Right edge: bottom -> top
    if note < 108 && is_black(note + 1) {
        let (bx, by, _, bh) = piano(bounds).key_rect(note + 1);
        path.line_to(right, by + bh + inset);
        path.line_to(bx - inset, by + bh + inset);
        path.line_to(bx - inset, top);
    } else if round_right {
        path.line_to(right, top + rad);
        path.bezier_to(right, top + rad - k, right - rad + k, top, right - rad, top);
    } else {
        path.line_to(right, top);
    }
    // Top edge & left edge: top -> bottom
    if note > 21 && is_black(note - 1) {
        let (bx, by, bw, bh) = piano(bounds).key_rect(note - 1);
        path.line_to(bx + bw + inset, top);
        path.line_to(bx + bw + inset, by + bh + inset);
        path.line_to(left, by + bh + inset);
    } else if round_left {
        path.line_to(left + rad, top);
        path.bezier_to(left + rad - k, top, left, top + rad - k, left, top + rad);
    } else {
        path.line_to(left, top);
    }
    if round_left {
        path.line_to(left, bottom - rad);
        path.bezier_to(left, bottom - rad + k, left + rad - k, bottom, left + rad, bottom);
    }
    path.close();
}

// Black keys lie on natural-key boundaries, so a uniform semitone grid
// would put peaks slightly off the centres of the keys they represent.
fn centre(bounds: Rect, note: u8) -> f32 {
    let (x, _, w, _) = piano(bounds).key_rect(note);
    x + w * 0.5
}

fn chord_bounds(bounds: Rect, chord: crate::chord::Bracket) -> Option<(f32, f32)> {
    if chord.count < 2 || chord.opacity <= 0. || chord.high < 21 || chord.low > 108 {
        return None;
    }
    let (x, _, w, _) = bounds;
    let left = if chord.low < 21 { x } else { centre(bounds, chord.low) };
    let right = if chord.high > 108 {
        x + w
    } else {
        centre(bounds, chord.high)
    };
    // Leave room for the count even for a semitone or a clipped interval.
    if right - left >= 30. {
        return Some((left, right));
    }
    let start = ((left + right - 30.) * 0.5).clamp(x, x + w - 30.);
    Some((start, start + 30.))
}

fn midi_x(bounds: Rect, midi: f32) -> Option<f32> {
    if !(21. ..=108.).contains(&midi) {
        return None;
    }
    let n = (midi.floor() as u8).min(107);
    Some(centre(bounds, n) + (centre(bounds, n + 1) - centre(bounds, n)) * (midi - n as f32))
}

fn frequency_x(bounds: Rect, hz: f32) -> Option<f32> {
    midi_x(bounds, 69. + 12. * (hz / 440.).log2())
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
fn spectrum_points(bounds: Rect, bins: &[f32], rate: f32) -> Vec<(f32, f32)> {
    let (_, y, _, h) = bounds;
    let mut points = vec![(centre(bounds, 21), y + h)];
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
        if let Some(x) = frequency_x(bounds, hz) {
            points.push((x, y + h - (h - 2.) * ((db + 84.) / 84.).clamp(0., 1.)));
        }
    }
    points.push((centre(bounds, 108), y + h));
    points
}
impl Surface {
    pub(super) fn performance_wheels(&self, d: &mut Draw, p: &Patch, f: &Frame) {
        let (_, y, _, _) = WHEEL_PANEL;
        let span = if f.chord.sounding >= 2 {
            f.chord.high - f.chord.low
        } else {
            0
        };
        let pulse = 0.5 + 0.5 * (self.started.elapsed().as_secs_f32() * 3.8).sin();
        for (s, number) in [(CHORD_SIZE, f.chord.sounding), (CHORD_SPAN, span)] {
            let r @ (x, y, w, h) = source(s);
            let ink = SOURCE[s];
            let mod_active = self.source() == Some(s);
            let active = mod_active || self.page == Page::Motion(s);
            if active || d.is_hovered(r) {
                d.panel_fill(
                    r,
                    tint(
                        ink,
                        if mod_active {
                            0.14 + 0.14 * pulse
                        } else {
                            0.14
                        },
                    ),
                );
            }
            if mod_active {
                d.outline_rounded(
                    x + 0.5,
                    y + 0.5,
                    w - 1.,
                    h - 1.,
                    5.,
                    tint(ink, 0.48 + 0.48 * pulse),
                    1.2 + 0.7 * pulse,
                );
            }
            if self.source_assigned(p, s) {
                d.circle(x + 4., y + 11., 1.8, ink, true);
            }
            d.with_label_font(|d| d.text(x + 10., y + 15., SOURCES[s], 11., TEXT));
            d.text_right(x + w - 4., y + 15., &number.to_string(), 10., ink);
            meter_fill(d, (x + 10., y + h - 6., w - 14.), 3., 0., f.shared[s], ink);
        }
        let pending = *self.monitor.wheels.lock();
        for (i, (s, label)) in [(PITCH_WHEEL, "Pitch"), (MOD_WHEEL, "Mod")]
            .into_iter()
            .enumerate()
        {
            let (l, top, width, h) = wheel_rect(i);
            let cx = l + width * 0.5;
            let ink = SOURCE[s];
            let mod_active = self.source() == Some(s);
            if d.is_hovered(source(s)) || mod_active {
                d.panel_fill(
                    source(s),
                    tint(ink, if mod_active { 0.14 + 0.14 * pulse } else { 0.14 }),
                );
            }
            if mod_active {
                let sr = source(s);
                d.outline_rounded(
                    sr.0 + 0.5,
                    sr.1 + 0.5,
                    sr.2 - 1.,
                    sr.3 - 1.,
                    5.,
                    tint(ink, 0.48 + 0.48 * pulse),
                    1.2 + 0.7 * pulse,
                );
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
        let bounds = self.key_bounds();
        let Some((left, right)) = chord_bounds(bounds, chord) else {
            return;
        };
        let mid = (left + right) * 0.5;
        let y = KEYS.1 - 3.5;
        let count = chord.count.to_string();
        let ink = tint(SOURCE[CHORD_SPAN], chord.opacity);
        let font = d.font;
        d.font = self.bold.get();
        let gap = 4. + d.text_width(&count, 12.) * 0.5;
        for (x, end) in [(left, mid - gap), (right, mid + gap)] {
            d.poly(&[(x, y + 4.), (x, y), (end, y)], ink, 1.25);
        }
        d.text_centered(
            mid,
            y + 3.,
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
        let bounds = self.key_bounds();
        let (x, y, w, h) = bounds;
        d.rounded_rect(x, y, w, h, 6.5, PANEL);
        if scope.opacity > 0. {
            let points = spectrum_points(bounds, &scope.levels, rate);
            d.scissor(x + 2., y + 2., w - 4., h - 4.);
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
        let hovered = d.hover.and_then(|(x, y)| piano(bounds).note_at(x, y));
        let mut white = Path::new();
        let mut black = Path::new();
        let mut held = Path::new();
        let mut hover = Path::new();
        for n in piano(bounds).keys() {
            let keys = if is_black(n) { &mut black } else { &mut white };
            append_key(bounds, keys, n, 0.);
            if self.keyboard.is_down(n) {
                append_key(bounds, &mut held, n, 1.);
            } else if hovered == Some(n) {
                append_key(bounds, &mut hover, n, 1.);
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
        // Persistent dark-to-bright spectral shading across white keys, plus a
        // subtle tinted top-edge sheen (~12%) on black keys preserving contrast.
        let shade_a = if d.light { 0.16 } else { 0.24 };
        let white_grad = Paint::linear_gradient_stops(
            x,
            y,
            x + w,
            y,
            [
                (0.0, d.raw_color(tint(rgb(88, 72, 224), shade_a * 1.10))),
                (0.35, d.raw_color(tint(rgb(226, 134, 72), shade_a * 0.92))),
                (0.70, d.raw_color(tint(rgb(246, 212, 102), shade_a * 0.98))),
                (1.0, d.raw_color(tint(rgb(84, 242, 232), shade_a * 1.16))),
            ],
        );
        d.c.fill_path(&white, &white_grad);
        d.c.fill_path(&black, &Paint::color(d.color(black_fill)));
        let sheen_a = if d.light { 0.11 } else { 0.13 };
        let spectral_at = |t: f32| {
            let t = t.clamp(0., 1.);
            if t < 0.35 {
                lerp_ink(rgb(88, 72, 224), rgb(226, 134, 72), t / 0.35)
            } else if t < 0.70 {
                lerp_ink(rgb(226, 134, 72), rgb(246, 212, 102), (t - 0.35) / 0.35)
            } else {
                lerp_ink(rgb(246, 212, 102), rgb(84, 242, 232), (t - 0.70) / 0.30)
            }
        };
        for n in piano(bounds).keys() {
            if !is_black(n) {
                continue;
            }
            let (kx, ky, kw, kh) = piano(bounds).key_rect(n);
            let t = (kx + kw * 0.5 - x) / w.max(1.);
            let top_col = d.raw_color(tint(spectral_at(t), sheen_a));
            let fade_col = d.raw_color(tint(spectral_at(t), 0.));
            let mut key = Path::new();
            append_key(bounds, &mut key, n, 0.5);
            let sheen = Paint::linear_gradient(kx, ky, kx, ky + kh * 0.28, top_col, fade_col);
            d.c.fill_path(&key, &sheen);
        }
        // Keep the tint under held notes and inside the exact piano key outlines.
        if let Some(range) = &tracking {
            for note in piano(bounds).keys() {
                let amount = range.amount(note);
                if amount > 0. {
                    let mut key = Path::new();
                    append_key(bounds, &mut key, note, 0.);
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
        d.c.restore();

        // While dragging a galaxy orb or bank selector onto the keyboard, render the
        // Darker <-> Brighter spectral drop zone, preset brightness ticks, atmospheric
        // mouse-following burst, and live preview pill.
        if let Some(Drag::GalaxyToKey {
            bank_index,
            dragged: true,
            ..
        }) = self.drag
        {
            if let Some(bank) = self.browser.banks.get(bank_index) {
                let (sx, sy) = (d.ox + (x + d.offset_x) * d.s, d.oy + y * d.s);
                let (sw, sh) = (w * d.s, h * d.s);
                let mut strip = Path::new();
                strip.rounded_rect(sx, sy, sw, sh, 6.5 * d.s);
                let grad = Paint::linear_gradient_stops(
                    sx,
                    sy,
                    sx + sw,
                    sy,
                    [
                        (0.0, d.raw_color(tint(rgb(88, 72, 224), 0.34))),
                        (0.35, d.raw_color(tint(rgb(226, 134, 72), 0.30))),
                        (0.70, d.raw_color(tint(rgb(246, 212, 102), 0.32))),
                        (1.0, d.raw_color(tint(rgb(84, 242, 232), 0.40))),
                    ],
                );
                d.c.fill_path(&strip, &grad);
                d.outline_rounded(x, y, w, h, 6.5, tint(AQUA, 0.85), 1.5);

                // Preset star ticks along the top edge of the keyboard.
                for (pos, _) in self.browser.normalized_brightness_ticks(bank) {
                    let tx = x + pos * w;
                    d.circle(tx, y + 6., 2.2, tint(TEXT, 0.82), true);
                }

                if let Some((hx, hy)) = self.hover.filter(|&(hx, hy)| point_in_rect(hx, hy, bounds)) {
                    let target = ((hx - x) / w).clamp(0., 1.);
                    let col = galaxy::brightness_ink(target);
                    // Atmospheric mouse-following bloom bursting slightly vertically and
                    // horizontally around the cursor to give the drop gesture weight.
                    let (bhx, bhy) = (d.ox + (hx + d.offset_x) * d.s, d.oy + hy * d.s);
                    let rx = 148. * d.s;
                    let ry = (h * 0.92 + 22.) * d.s;
                    let mut bloom = Path::new();
                    bloom.circle(0., 0., rx);
                    let c0 = d.raw_color(tint(col, if d.light { 0.36 } else { 0.56 }));
                    let c1 = d.raw_color(tint(col, if d.light { 0.14 } else { 0.24 }));
                    let c2 = d.raw_color(tint(col, 0.));
                    let bpaint = Paint::radial_gradient_stops(
                        0.,
                        0.,
                        0.,
                        rx,
                        [(0., c0), (0.42, c1), (1., c2)],
                    );
                    d.c.save();
                    if !d.light {
                        d.c.global_composite_operation(
                            nih_plug_vizia::vizia::vg::CompositeOperation::Lighter,
                        );
                    }
                    d.c.translate(bhx, bhy);
                    d.c.scale(1., (ry / rx).max(0.1));
                    d.c.fill_path(&bloom, &bpaint);
                    d.c.restore();

                    // Vertical burst column accenting the target key position.
                    let mut vburst = Path::new();
                    let vrx = 26. * d.s;
                    let vry = (h * 1.15 + 26.) * d.s;
                    vburst.circle(0., 0., vrx);
                    d.c.save();
                    if !d.light {
                        d.c.global_composite_operation(
                            nih_plug_vizia::vizia::vg::CompositeOperation::Lighter,
                        );
                    }
                    d.c.translate(bhx, d.oy + (y + h * 0.5) * d.s);
                    d.c.scale(1., (vry / vrx).max(0.1));
                    let vpaint = Paint::radial_gradient_stops(
                        0.,
                        0.,
                        0.,
                        vrx,
                        [
                            (0., d.raw_color(tint(col, if d.light { 0.32 } else { 0.48 }))),
                            (0.55, d.raw_color(tint(col, if d.light { 0.10 } else { 0.16 }))),
                            (1., c2),
                        ],
                    );
                    d.c.fill_path(&vburst, &vpaint);
                    d.c.restore();

                    d.line(hx, y - 4., hx, y + h + 4., col, 2.2);
                    if let Some((matched, _)) = self.browser.pick_preset_by_brightness(bank, target) {
                        let label = format!(
                            "{}  ·  {} ({:.0}%)",
                            bank.short_label(),
                            matched.name,
                            target * 100.
                        );
                        let pw = (d.text_width(&label, 11.5) + 20.).clamp(120., 310.);
                        let px = (hx - pw * 0.5).clamp(x, x + w - pw);
                        let py = y - 30.;
                        d.rounded_rect(px, py, pw, 22., 11., tint(BG, 0.90));
                        d.outline_rounded(px, py, pw, 22., 11., tint(col, 0.90), 1.2);
                        d.text_centered(px + pw * 0.5, py + 14.5, &label, 11.5, TEXT);
                    }
                } else {
                    let prompt = format!("Darker ←  {}  → Brighter", bank.short_label());
                    d.text_centered(x + w * 0.5, y - 10., &prompt, 11., AQUA);
                }
            }
        } else if self.orbit_expanded {
            let hovered_bank = self.hovered().and_then(|h| match h {
                Hit::AtlasGalaxy(i) => self.browser.banks.get(i),
                Hit::PresetBank | Hit::OrbitView(true) => Some(&self.browser.bank),
                _ => None,
            });
            let active_bank = hovered_bank.unwrap_or(&self.browser.bank);
            let boost = if hovered_bank.is_some() { 1.0 } else { 0.55 };
            let active_name = self.controls.setup.read().name.clone();
            for (pos, entry_name) in self.browser.normalized_brightness_ticks(active_bank) {
                let tx = x + pos * w;
                let is_current = entry_name == active_name;
                let col = galaxy::brightness_ink(pos);
                if is_current {
                    d.circle(tx, y + 3.2, 3.8, tint(col, 0.92), false);
                    d.circle(tx, y + 3.2, 2.0, TEXT, true);
                } else {
                    d.circle(tx, y + 3.2, 1.35, tint(col, 0.65 * boost), true);
                }
            }
        }

        if let Some(range) = tracking {
            if let Some(cx) = midi_x(bounds, range.root) {
                d.circle(cx, y + 10., 5., BG, true);
                d.circle(cx, y + 10., 3., range.ink, true);
            }
        }

        const OCTAVE_LABELS: [&str; 8] = ["C1", "C2", "C3", "C4", "C5", "C6", "C7", "C8"];
        for (idx, n) in (24..=108).step_by(12).enumerate() {
            d.text_centered(
                centre(bounds, n),
                y + h - 4.,
                OCTAVE_LABELS[idx],
                10.,
                if d.light { TEXT } else { BG },
            );
        }
    }

    pub(super) fn stereo_wave(&self, d: &mut Draw, bounds: Rect, opacity: f32) {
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
            d.poly(&points, tint(ink, opacity * scope.opacity), 1.25);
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
        assert_eq!(midi_x(KEYS, range.root), Some(centre(KEYS, 54)));
        assert_eq!(range.amount(48), 1.);
        assert_eq!(range.amount(60), 1.);
        assert_eq!(range.amount(61), 0.);
        p.knobs[POS_C + 1] = pitch_value(-1.5);
        p.knobs[OSC_TRACK[2]] = 0.;
        let range = Tracking::new(&p, 2);
        assert_eq!(midi_x(KEYS, range.root), Some((centre(KEYS, 46) + centre(KEYS, 47)) / 2.));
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
            chord_bounds(KEYS, crate::chord::Bracket {
                low,
                high,
                count: 2,
                sounding: 2,
                opacity: 1.,
            })
        };
        assert_eq!(bounds(49, 66), Some((centre(KEYS, 49), centre(KEYS, 66))));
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
        assert_eq!(frequency_x(KEYS, 20.), None);
        assert_eq!(frequency_x(KEYS, 5000.), None);
        for note in 21..=108 {
            let hz = 440. * 2_f32.powf((note as f32 - 69.) / 12.);
            let x = frequency_x(KEYS, hz).unwrap();
            assert!((centre(KEYS, note) - x).abs() < 0.01);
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
                let points = spectrum_points(KEYS, &a.levels, rate);
                let peak = points.iter().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
                let error = (peak.0 - centre(KEYS, note)).abs();
                assert!(error < 1.5, "MIDI {note} at {rate} Hz missed by {error} px");
            }
        }
    }
}
