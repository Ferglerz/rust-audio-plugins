use super::{
    paint::{button, SOURCE},
    *,
};
use crate::spectrum::{Spectrum, PAGE};
use crate::{
    assets::{Clip, Custom, Drawing},
    waves::{self, LEN},
};
use pleasant_ui::{with_alpha as tint, BG, LINE, MUTED, PANEL, TEXT};
use std::path::{Path, PathBuf};

const INKS: [Ink; 4] = paint::LFO_COLORS;
pub(super) const TABLE_NAMES: [&str; 3] = ["Classic", "Prism", "Glass"];

// Draw the nominal DSF spectrum before the voice's pitch-dependent alias limit.
pub(super) fn preview_sample(
    kind: Kind,
    j: usize,
    k: &[f32; N],
    phase: f32,
    table: impl FnOnce(f32) -> f32,
) -> f32 {
    let pos = k[POSITIONS[j]];
    let phase = if kind.supports_symmetry() {
        waves::Symmetry::new(k[OSC_SYMMETRY[j]]).phase(phase)
    } else {
        phase
    };
    if kind != Kind::Dsf {
        return crate::voice::engine_sample(kind, phase, j, k, || table(phase));
    }
    let a = pos * 0.9;
    let theta = phase * std::f32::consts::TAU;
    let beta = theta * (1. + 3. * k[stack(j) + 3]) + k[stack(j) + 4] * std::f32::consts::PI;
    let denom = (1. + a * a - 2. * a * beta.cos()).max(0.06);
    ((theta.sin() - a * (theta - beta).sin()) / denom * (1. - a * a).sqrt()).clamp(-1., 1.)
}

/// Nominal grain start before the randomized scatter in tick_live.
pub(super) fn lookback(position: f32) -> f32 {
    (position * 0.9).clamp(0.002, 0.98) * crate::input::RING_SECONDS
}

pub(super) struct TweenCache {
    osc: usize,
    count: usize,
    first: Vec<f32>,
    last: Vec<f32>,
    pub frames: Vec<Vec<f32>>,
    spectra: Vec<std::cell::OnceCell<Spectrum>>,
}

impl TweenCache {
    // The strip and spectral editor share the same immutable preview during paint.
    pub fn spectrum(&self, frame: usize) -> &Spectrum {
        self.spectra[frame].get_or_init(|| Spectrum::read(&self.frames[frame]))
    }
}

#[derive(Default)]
pub(super) struct AssetEditor {
    pub inspect: Option<(usize, Kind)>,
    pub frame: usize,
    pub hovered_frame: Option<(usize, usize)>,
    pub period: usize,
    pub error: Option<&'static str>,
    pub drawing: Option<Drawing>,
    pub mode: TableTool,
    pub band: usize,
    pub clipboard: Option<Vec<f32>>,
    pub spectrum: Option<Spectrum>,
    pub tween_cache: std::cell::RefCell<Option<TweenCache>>,
    pub tween_hover_since: std::cell::Cell<Option<std::time::Instant>>,
    pub pad_seed: std::cell::Cell<u32>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FileKind {
    Wav,
    Scale,
    Preset,
}
pub(super) fn choose_wav() -> Result<Option<PathBuf>, &'static str> {
    choose_file(FileKind::Wav)
}
pub(super) fn choose_file(kind: FileKind) -> Result<Option<PathBuf>, &'static str> {
    // Show a modal file dialog from the UI thread. No user path is inserted
    // into executable code, and the audio callback keeps rendering.
    #[cfg(target_os = "macos")]
    let script = match kind {
        FileKind::Wav => {
            r#"POSIX path of (choose file with prompt "Tableau • Load a WAV" of type {"com.microsoft.waveform-audio", "wav"})"#
        }
        FileKind::Scale => {
            r#"POSIX path of (choose file with prompt "Tableau • Load a Scala scale" of type {"scl"})"#
        }
        FileKind::Preset => {
            r#"POSIX path of (choose file with prompt "Tableau • Import a preset" of type {"tableau"})"#
        }
    };
    #[cfg(target_os = "macos")]
    let output = std::process::Command::new("/usr/bin/osascript")
        .args(["-e", script])
        .output();
    #[cfg(target_os = "windows")]
    let filter = match kind {
        FileKind::Wav => "Audio|*.wav",
        FileKind::Scale => "Scale|*.scl",
        FileKind::Preset => "Preset|*.tableau",
    };
    #[cfg(target_os = "windows")]
    let output = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "Add-Type -AssemblyName System.Windows.Forms; $f=New-Object System.Windows.Forms.OpenFileDialog; $f.Filter='{filter}'; if($f.ShowDialog() -eq 'OK'){{$f.FileName}}"
            ),
        ])
        .output();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let filter = match kind {
        FileKind::Wav => "--file-filter=*.wav *.WAV",
        FileKind::Scale => "--file-filter=*.scl *.SCL",
        FileKind::Preset => "--file-filter=*.tableau *.TABLEAU",
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let output = std::process::Command::new("zenity")
        .args(["--file-selection", filter])
        .output();
    let result = output.map_err(|_| "File dialog unavailable")?;
    if !result.status.success() {
        if String::from_utf8_lossy(&result.stderr).contains("-128") || result.stderr.is_empty() {
            return Ok(None);
        }
        return Err("File dialog failed");
    }
    let path = String::from_utf8(result.stdout).map_err(|_| "Invalid file name")?;
    let path = path.trim_end_matches(['\r', '\n']);
    Ok((!path.is_empty()).then(|| PathBuf::from(path)))
}

impl AssetEditor {
    pub fn coordinate(&self, x: f32, y: f32) -> (usize, f32) {
        let (l, t, w, h) = DRAWING;
        if self.mode != TableTool::Wave {
            let bin = ((x - l) / w * PAGE as f32).clamp(0., (PAGE - 1) as f32) as usize;
            let v = (1. - (y - t) / h).clamp(0., 1.);
            return (
                self.band * PAGE + 1 + bin,
                if self.mode == TableTool::Phase {
                    2. * v - 1.
                } else {
                    v
                },
            );
        }
        (
            (((x - l) / w).clamp(0., 1.) * (LEN - 1) as f32).round() as usize,
            (1. - 2. * (y - t) / h).clamp(-1., 1.),
        )
    }

    fn ensure_tween_cache(&self, osc: usize, count: usize, first: &[f32], last: &[f32]) {
        let mut slot = self.tween_cache.borrow_mut();
        let valid = slot.as_ref().is_some_and(|c| {
            c.osc == osc && c.count == count && c.first == first && c.last == last
        });
        if valid {
            return;
        }
        let mut frames = Vec::with_capacity(count);
        for i in 0..count {
            if i == 0 {
                frames.push(first.to_vec());
            } else if i + 1 == count {
                frames.push(last.to_vec());
            } else {
                frames.push(vec![0.; first.len()]);
            }
        }
        if count > 2 {
            Spectrum::tween(&mut frames);
        }
        *slot = Some(TweenCache {
            osc,
            count,
            first: first.to_vec(),
            last: last.to_vec(),
            frames,
            spectra: (0..count).map(|_| std::cell::OnceCell::new()).collect(),
        });
    }

    pub(super) fn cached_tween(
        &self,
        osc: usize,
        count: usize,
        first: &[f32],
        last: &[f32],
    ) -> std::cell::Ref<'_, TweenCache> {
        self.ensure_tween_cache(osc, count, first, last);
        std::cell::Ref::map(self.tween_cache.borrow(), |slot| slot.as_ref().unwrap())
    }

    pub fn stroke(&mut self, from: (usize, f32), to: (usize, f32)) {
        if let Some(drawing) = self.drawing.as_mut() {
            if self.mode == TableTool::Wave {
                drawing.stroke(self.frame, from, to);
            } else {
                let row = &mut drawing.cycles[self.frame];
                let s = self.spectrum.get_or_insert_with(|| Spectrum::read(row));
                s.stroke(self.mode == TableTool::Phase, from, to);
                *row = s.cycle();
            }
        }
    }
}
impl Surface {
    pub(super) fn table_drawing(&self, osc: usize) -> Drawing {
        self.controls.view_library().tables[osc]
            .as_ref()
            .map(|t| t.drawing.clone())
            .unwrap_or_else(|| Drawing::factory(osc))
    }
    pub(super) fn table_action(&mut self, cx: &mut EventContext, osc: usize, tool: TableTool) {
        use TableTool::*;
        self.assets.error = None;
        match tool {
            Wave | Levels | Phase => {
                self.assets.mode = tool;
                return;
            }
            _ => {}
        }
        let mut drawing = self.table_drawing(osc);
        let f = if matches!(tool, Copy | Paste) {
            let Some(target) = self.overlay_target(osc, drawing.cycles.len()) else {
                return;
            };
            target
        } else {
            self.assets.frame % drawing.cycles.len()
        };
        match tool {
            Copy => {
                self.assets.clipboard = Some(drawing.cycles[f].clone());
                return;
            }
            Paste => {
                if let Some(row) = &self.assets.clipboard {
                    drawing.cycles[f].clone_from(row);
                } else {
                    self.assets.error = Some("Frame clipboard empty");
                    return;
                }
            }
            Tween => {
                if drawing.cycles.len() > 2 {
                    let len = drawing.cycles.len();
                    let cached = self.assets.cached_tween(
                        osc,
                        len,
                        &drawing.cycles[0],
                        &drawing.cycles[len - 1],
                    );
                    for (dst, src) in drawing.cycles.iter_mut().zip(cached.frames.iter()) {
                        dst.clone_from(src);
                    }
                } else {
                    Spectrum::tween(&mut drawing.cycles);
                }
            }

            Bake => drawing.cycles[f] = Spectrum::bake(&drawing.cycles[f], drawing.transform),
            Pad => {
                use crate::spectral_pad::{harmonics_from_spectrum, PadConfig, PadSource};
                let seed = self.assets.pad_seed.get().wrapping_add(1);
                self.assets.pad_seed.set(seed);
                let cfg = PadConfig {
                    seed,
                    ..PadConfig::default()
                };
                let result = if self.assets.mode != TableTool::Wave {
                    let spectrum = Spectrum::read(&drawing.cycles[f]);
                    let harmonics = harmonics_from_spectrum(&spectrum);
                    crate::spectral_pad::generate_clip(
                        format!("{} Pad", drawing.name),
                        PadSource::Harmonics(&harmonics),
                        &cfg,
                    )
                } else {
                    crate::spectral_pad::generate_clip(
                        format!("{} Pad", drawing.name),
                        PadSource::Cycle(&drawing.cycles[f]),
                        &cfg,
                    )
                };
                match result {
                    Ok(clip) => {
                        if self.controls.solo().is_none() {
                            self.edit_live(cx);
                        }
                        let previous = self.controls.edit_clip(osc).replace(Arc::new(clip));
                        drop(previous);
                        self.controls.library.write().engines[osc] = Kind::Sample;
                        Value::Knob(trim(osc)).once(self, cx, 0.0);
                        Value::Knob(trim(osc) + 1).once(self, cx, 1.0);
                        Value::Knob(PLAYBACK + osc).once(self, cx, 1.0);
                        self.assets.inspect = None;
                        self.bank_edited(cx);
                    }
                    Err(e) => self.assets.error = Some(e),
                }
                return;
            }
            _ => return,
        }
        self.assets.error = self.publish_table(osc, drawing).err();
        self.bank_edited(cx);
    }

    pub(super) fn load_wav(
        &self,
        cx: &mut EventContext,
        osc: usize,
        path: &Path,
    ) -> Result<(), &'static str> {
        let clip = Clip::read(path)?;
        if self.controls.solo().is_none() {
            self.edit_live(cx)
        }
        if self.engines()[osc].file() {
            let previous = self.controls.edit_clip(osc).replace(Arc::new(clip));
            drop(previous);
        } else {
            self.publish_table(osc, Drawing::from_clip(&clip, PERIODS[self.assets.period]))?;
        }
        Ok(())
    }
    pub(super) fn publish_table(&self, osc: usize, drawing: Drawing) -> Result<(), &'static str> {
        let ready = Custom::try_from(drawing)?;
        let previous = self.controls.edit_table(osc).replace(Arc::new(ready));
        drop(previous);
        Ok(())
    }
    pub(super) fn sample_marker(&self, j: usize, x: f32, y: f32) -> usize {
        let cloud_open = self.view_state().cloud[j];
        let (l, t, w, h) = sample_wave_rect(cloud_open);
        // The grain playhead occupies its own lane at the bottom when Cloud is active.
        if cloud_open && y >= t + h - 20. {
            return grain(j) + 1;
        }
        let k = self.sound().knobs;
        let (a, b) = (k[trim(j)], k[trim(j) + 1]);
        let t = (x - l) / w;
        if (t <= (a + b) * 0.5) == (a <= b) {
            trim(j)
        } else {
            trim(j) + 1
        }
    }
    pub(super) fn overlay_target(&self, osc: usize, count: usize) -> Option<usize> {
        let (owner, index) = self.assets.hovered_frame?;
        (owner == osc && index < count && self.drag.is_none()).then_some(index)
    }

    pub(super) fn frame_action_at(&self, osc: usize, x: f32, y: f32) -> Option<Hit> {
        self.assets.hovered_frame?;
        let count = self.frame_count(osc);
        let index = self.overlay_target(osc, count)?;
        frame_actions(index, count)
            .into_iter()
            .find(|&(_, r)| point_in_rect(x, y, r))
            .map(|(hit, _)| hit)
    }

    fn frame_overlay(&self, d: &mut Draw, osc: usize, count: usize, c: Ink) {
        let Some(index) = self.overlay_target(osc, count) else {
            return;
        };
        let actions = frame_actions(index, count);
        let (x, y, _, _) = actions[0].1;
        let (l, t, w, h) = FRAME_STRIP;
        let step = w / count as f32;
        let tile = (l + index as f32 * step + 1., t, step - 2., h);
        if !d.is_hovered(FRAME_STRIP) && !d.is_hovered((x, y, 96., 24.)) {
            return;
        }
        d.outline(tile, tint(c, 0.7));
        d.panel_fill((x - 1., y - 1., 98., 26.), BG);
        for (hit, r) in actions {
            self.state(hit).draw(d, |d| {
                let hover = d.is_hovered(r);
                let accent = if hit == Hit::DeleteFrame { INKS[3] } else { c };
                if hover {
                    d.panel_fill(r, tint(accent, 0.2));
                }
                let ink = if hover { accent } else { TEXT };
                let (x, y) = (r.0 + 12., r.1 + 12.);
                let mut path = |points: &[(f32, f32)]| {
                    for pair in points.windows(2) {
                        let [(a, b), (u, v)] = pair else { continue };
                        d.line(x + a, y + b, x + u, y + v, ink, 1.4);
                    }
                };
                match hit {
                    Hit::Wavetable(TableTool::Copy) => {
                        path(&[(-5., 2.), (-5., -6.), (2., -6.)]);
                        path(&[(-2., -3.), (5., -3.), (5., 6.), (-2., 6.), (-2., -3.)]);
                    }
                    Hit::Wavetable(TableTool::Paste) => {
                        path(&[
                            (-2., -4.),
                            (-5., -4.),
                            (-5., 6.),
                            (5., 6.),
                            (5., -4.),
                            (2., -4.),
                        ]);
                        path(&[(-2., -6.), (2., -6.), (2., -2.), (-2., -2.), (-2., -6.)]);
                        path(&[(-2., 1.), (2., 1.)]);
                    }
                    Hit::DuplicateFrame => {
                        path(&[(-6., 2.), (-6., -6.), (2., -6.)]);
                        path(&[(-3., -3.), (6., -3.), (6., 6.), (-3., 6.), (-3., -3.)]);
                        path(&[(-1., 1.5), (4., 1.5)]);
                        path(&[(1.5, -1.), (1.5, 4.)]);
                    }
                    Hit::DeleteFrame => {
                        path(&[(-6., -4.), (6., -4.)]);
                        path(&[(-2., -6.), (2., -6.)]);
                        path(&[(-4., -3.), (-3., 6.), (3., 6.), (4., -3.)]);
                        path(&[(0., -2.), (0., 4.)]);
                    }
                    _ => unreachable!(),
                }
            });
        }
    }

    pub(super) fn frame_count(&self, osc: usize) -> usize {
        self.controls.view_library().tables[osc]
            .as_ref()
            .map_or(5, |t| t.drawing.cycles.len())
    }

    pub(super) fn engines(&self) -> [Kind; 3] {
        let mut kinds = self.controls.library.read().engines;
        if let Some((j, kind)) = self.assets.inspect {
            if self.page == Page::Oscillators(j) {
                kinds[j] = kind
            }
        }
        kinds
    }
    pub(super) fn source_toolbar(&self, d: &mut Draw, osc: usize) {
        let c = INKS[osc];
        let kind = self.engines()[osc];
        if kind.file() || kind == Kind::Table {
            let size = if kind == Kind::Table { 13. } else { 12. };
            self.state(Hit::Import).draw(d, |d| {
                paint::button_sized(d, file_action(kind, IMPORT), "Load WAV", c, false, size);
            });
            self.state(Hit::Restore).draw(d, |d| {
                paint::button_sized(
                    d,
                    file_action(kind, RESTORE),
                    if kind.file() { "Clear" } else { "Factory" },
                    MUTED,
                    false,
                    size,
                );
            });
        }
        if kind == Kind::Table {
            let period = PERIODS[self.assets.period];
            let label = if period == 0 {
                "One cycle".into()
            } else {
                format!("{period} / cycle")
            };
            self.state(Hit::Period)
                .draw(d, |d| choices::table_select(d, PERIOD, &label, c));
        }
    }

    pub(super) fn live_toolbar(&self, d: &mut Draw, j: usize, bus: u8, c: Ink) {
        let label = if bus == 0 { "Main" } else { "Aux" };
        choices::select(d, osc_input_rect(j), label, c, true);
        button(d, osc_capture_rect(j), "Capture", c, false);
    }

    fn live_plot(
        &self,
        d: &mut Draw,
        f: &Frame,
        bus: usize,
        cloud: Option<usize>,
        (x, y, w, h): Rect,
        c: Ink,
    ) {
        use crate::input::RING_SECONDS;
        let history = self.monitor.histories.read()[bus].clone();
        let tiny = h < 80.;
        let large = w > 500.;
        let top = y + if tiny || large { 1. } else { 20. };
        let bottom = y + h - if tiny { 1. } else { 19. };
        let height = bottom - top;
        let age = cloud.map(|g| lookback(f.values[g + 1]));
        let at = |seconds: f32| x + w * (1. - (seconds / RING_SECONDS).clamp(0., 1.));
        if !tiny {
            let status = self.trigger_status(f);
            let input = self.bus_status(f, bus);
            let duration = format!("{input} · {:.2} s", f.input_seconds[bus]);
            if large {
                let text = format!("{status} · {duration} buffered");
                d.text_right(x + w, y - 15., &text, 12., TEXT);
            } else {
                d.text(x + 5., y + 14., status, 11., TEXT);
                d.text_right(x + w - 5., y + 14., &duration, 11., c);
            }
            d.text(x + 5., y + h - 4., "−2 s", 11., MUTED);
            d.text_right(x + w - 5., y + h - 4., "Now", 11., MUTED);
            if let Some(age) = age {
                let label = if f.input_seconds[bus] > 0. {
                    let ms = (age.min(f.input_seconds[bus]) * 1000.).round() as u32;
                    format!("Age {ms} ms")
                } else {
                    "Age —".to_owned()
                };
                d.text_centered(x + w * 0.5, y + h - 4., &label, 11., c);
            }
        }
        let Some(history) = history else { return };
        let filled = at(f.input_seconds[bus]);
        d.rect(filled, top, x + w - filled, height, tint(c, 0.055));
        let window = cloud.map(|g| {
            let center = lookback(f.values[g + 1]).min(f.input_seconds[bus]);
            let half = (0.012 + f.values[g + 2].powi(2) * 0.48) * 0.5;
            let scatter = f.values[g + 4] * RING_SECONDS * 0.2;
            for (radius, alpha) in [(half + scatter, 0.085), (half, 0.21)] {
                let left = at(center + radius).max(filled);
                let right = at(center - radius);
                d.rect(left, top, (right - left).max(0.), height, tint(c, alpha));
            }
            (at(center), at(center + half).max(filled), at(center - half))
        });
        for channel in [0.25, 0.75] {
            let mid = top + height * channel;
            d.line(x, mid, x + w, mid, tint(c, 0.35), 1.);
        }
        history.waveform(w as usize, |column, peaks| {
            let xp = x + column as f32 + 0.5;
            for (channel, peak) in peaks.into_iter().enumerate() {
                if peak > 0. {
                    let mid = top + height * (0.25 + 0.5 * channel as f32);
                    let amplitude = (peak * (height * 0.25 - 1.)).max(0.5);
                    d.line(xp, mid - amplitude, xp, mid + amplitude, c, 1.);
                }
            }
        });
        if let Some((xp, left, right)) = window.filter(|_| f.input_seconds[bus] > 0.) {
            // Delimit the duration even when the waveform fills both lanes.
            for y in [top + 1., bottom - 1.] {
                d.line(left, y, right, y, TEXT, 1.5);
            }
            d.line(xp, top, xp, bottom, TEXT, 1.4);
        }
        if large || height > 100. {
            for (label, lane) in [("L", 0.25), ("R", 0.75)] {
                let mid = top + height * lane;
                d.panel_fill((x + 3., mid - 8., 15., 16.), tint(BG, 0.88));
                d.text_centered(x + 10.5, mid + 3.5, label, 10., TEXT);
            }
        }
    }

    pub(super) fn generator_plot(
        &self,
        d: &mut Draw,
        f: &Frame,
        lib: &crate::assets::Library,
        j: usize,
        kind: Kind,
        (x, y, w, h): Rect,
        c: Ink,
    ) {
        let k = &f.values;
        let full = w > 500.;
        if kind.live() {
            let bus = usize::from(lib.input_bus[j] != 0);
            let cloud = (kind == Kind::LiveCloud).then(|| grain(j));
            self.live_plot(d, f, bus, cloud, (x, y, w, h), c);
            return;
        }
        if kind == Kind::Noise {
            let mut gen = crate::input::OscNoise::default();
            gen.prepare(lib.noise_color[j], f.rate.max(8000.) * 2., 0x516ab89 ^ j as u32);
            let tilt = k[POSITIONS[j]];
            let width = k[stack(j) + 3];
            let density = k[stack(j) + 4];
            for _ in 0..256 {
                gen.tick(tilt, width, density, 0.);
            }
            let mid = y + h * 0.5;
            let amp = h * 0.45;
            let mut left = [(0., 0.); 281];
            let mut right = [(0., 0.); 281];
            for i in 0..281 {
                let [l, r] = gen.tick(tilt, width, density, 0.);
                let px = x + 1. + (w - 2.) * i as f32 / 280.;
                left[i] = (px, mid - (l * 1.45).clamp(-1., 1.) * amp);
                right[i] = (px, mid - (r * 1.45).clamp(-1., 1.) * amp);
            }
            if width > 0.02 {
                d.poly(&right, tint(paint::IRIS, 0.55), 1.15);
            }
            d.area(&left, mid, tint(c, 0.12));
            d.poly(&left, c, 1.3);
            return;
        }
        if kind.cyclic() {
            let points: [_; 401] = std::array::from_fn(|i| {
                let t = i as f32 / 400.;
                let a = preview_sample(kind, j, k, t, |_| 0.);
                (x + t * w, y + h * 0.5 - a * (h * 0.5 - 4.))
            });
            d.area(&points, y + h * 0.5, tint(c, 0.1));
            plots::glow(d, &points, c);
            return;
        }
        if kind == Kind::Additive {
            let a = &k[additive(j)..];
            let count = 1 + crate::studio::pick(a[0], 32);
            let dx = w / 32.;
            for i in 0..32 {
                let n = (1 + i) as f32;
                let gain = (if i % 2 == 1 { 1. - a[2] } else { 1. }) * n.powf(-0.5 - a[3]);
                let l = x + dx * (i as f32 + 0.5);
                let b = y + h - 4.;
                let top = b - gain * (h - 10.);
                let ink = if i < count { c } else { tint(MUTED, 0.22) };
                d.line(l, b, l, top, ink, (dx * 0.36).max(1.));
                if full {
                    d.circle(l, top, 3., ink, true)
                }
            }
            return;
        }
        let clip = lib.clips[j].as_ref();
        let cloud_open = k[grain(j)] > 0.001;
        let lane = if full && kind.player() && cloud_open { 22. } else { 0. };
        let spectrum = kind == Kind::Resynthesis && full;
        let band = if spectrum { h * 0.62 } else { 0. };
        let timeline_y = y + band;
        let h = h - lane - band;
        let start = if kind.player() { k[trim(j)] } else { 0. };
        let end = if kind.player() {
            k[trim(j) + 1].max(start)
        } else {
            1.
        };
        d.rect(
            x + w * start,
            timeline_y,
            w * (end - start),
            h,
            tint(c, 0.08),
        );
        if let Some(clip) = clip.filter(|a| a.pcm.len() > 1) {
            let count = clip.pcm.len();
            let cols = w as usize;
            for i in 0..cols {
                let a = i * count / cols;
                let b = ((i + 1) * count / cols).max(a + 1);
                let (mut lo, mut hi) = (0i16, 0i16);
                for &[l, r] in clip.pcm[a..b].iter().step_by(((b - a) / 48).max(1)) {
                    lo = lo.min(l).min(r);
                    hi = hi.max(l).max(r);
                }
                let xp = x + i as f32;
                let py = |s: i16| timeline_y + h * 0.5 - s as f32 * h / 68000.;
                let ink = if kind == Kind::Resynthesis && !full {
                    tint(c, 0.25)
                } else if (start..=end).contains(&(i as f32 / w)) {
                    c
                } else {
                    MUTED
                };
                d.line(xp, py(hi), xp, py(lo) + 0.8, ink, 1.);
            }
            if kind == Kind::Resynthesis {
                let pos = if f.voices > 0 {
                    f.sample_position[j]
                } else {
                    k[scan(j) + 1]
                };
                let bottom = if spectrum { timeline_y - 23. } else { y + h };
                if spectrum {
                    for (hz, label) in [
                        (50f32, "50 Hz"),
                        (200., "200 Hz"),
                        (1000., "1 kHz"),
                        (5000., "5 kHz"),
                        (16000., "16 kHz"),
                    ] {
                        let l = x + w * (hz / 24.).log2() / 10.;
                        d.text_centered(l, bottom + 14., label, 10.5, MUTED);
                    }
                }
                if let Some(frame) = clip.analysis.at(pos) {
                    let count = 1 + crate::studio::pick(k[scan(j) + 4], crate::studio::BINS);
                    let max = frame.iter().map(|v| v[1]).fold(0.001, f32::max);
                    for &[hz, amp] in &frame[..count] {
                        if hz <= 0. {
                            continue;
                        }
                        let px = x + w * ((hz / 24.).log2() / 10.).clamp(0., 1.);
                        d.line(
                            px,
                            bottom,
                            px,
                            bottom - (bottom - y - 5.) * (amp / max).sqrt(),
                            c,
                            if full { 4. } else { 1.5 },
                        );
                    }
                }
                let px = x + w * k[scan(j) + 1];
                d.line(px, timeline_y, px, timeline_y + h, c, 2.);
            }
            if f.voices > 0 {
                let xp = x + w * f.sample_position[j];
                d.line(xp, timeline_y, xp, timeline_y + h, TEXT, 1.5)
            }
        }
        if full && kind.player() {
            for n in [start, end] {
                let l = x + w * n;
                d.line(l, y, l, y + h, c, 2.);
                d.circle(l, y + 4., 4., c, true)
            }
            if lane > 0. {
                let gy = y + h + 14.;
                paint::slider_fill(d, (x, gy, w), 8., 0., k[grain(j) + 1], c);
            }
        }
    }
    pub(super) fn source_page(&self, d: &mut Draw, osc: usize, p: &Patch, f: &Frame) {
        let c = INKS[osc];
        let library = self.controls.view_library();
        let kind = self.engines()[osc];
        d.line(282., ENGINE_PANEL.1, 830., ENGINE_PANEL.1, LINE, 1.);
        let osc_name = ["Osc A", "Osc B", "Osc C"][osc];
        if kind.live() {
            let mut r = (282., 256., 548., 174.);
            if kind == Kind::LiveIn {
                r.3 = 378.;
            }
            let bus = if library.input_bus[osc] == 0 {
                "Main"
            } else {
                "Aux"
            };
            self.title(
                d,
                282.,
                240.,
                &format!("{osc_name}   {bus} · {}", kind.label()),
                14.,
                c,
            );
            plots::grid(d, r, 16);
            self.generator_plot(d, f, &library, osc, kind, r, c);
        } else if kind == Kind::Noise {
            let color_mode = library.noise_color[osc];
            self.title(
                d,
                282.,
                240.,
                &format!("{osc_name}   Noise · {}", color_mode.label()),
                14.,
                c,
            );
            for (i, mode) in crate::assets::NoiseColor::ALL.into_iter().enumerate() {
                button(d, noise_color_pill(i), mode.label(), c, mode == color_mode);
            }
            self.generator_plot(d, f, &library, osc, kind, NOISE_OSC_PLOT, c);
        } else if kind != Kind::Table {
            let cloud_open = self.view_state().cloud[osc];
            let r = if kind == Kind::Dsf {
                (282., 257., 548., 303.)
            } else if kind == Kind::Basic {
                let (x, y, w, h) = WAVE_PAD;
                let weights = core_weights(f.values[WAVE_X[osc]], f.values[WAVE_Y[osc]]);
                d.line(587., 274., 587., 631., LINE, 1.);
                for (n, wave) in ["Sine", "Triangle", "Saw", "Pulse"].into_iter().enumerate() {
                    let strength = weights[n];
                    let label = format!("{wave}  {:.0}%", 100. * strength);
                    let baseline = if n < 2 { y - 10. } else { y + h + 20. };
                    let ink = if strength > 0.001 { c } else { MUTED };
                    if n % 2 == 0 {
                        d.text(x, baseline, &label, 12., ink);
                    } else {
                        d.text_right(x + w, baseline, &label, 12., ink);
                    }
                }
                (282., 266., 294., 271.)
            } else if kind.player() {
                sample_wave_rect(cloud_open)
            } else {
                SCAN_PLOT
            };
            let clip = library.clips[osc].as_deref();
            let name = if kind == Kind::Dsf {
                choices::DSF_NAME
            } else if kind.file() {
                clip.map_or("No WAV", |v| v.name.as_str())
            } else {
                kind.source(osc, &p.knobs).label()
            };
            let max_w = if kind.player() { 160. } else { 300. };
            let label = d
                .fit_text(&format!("{osc_name}   {name}"), max_w, 14.)
                .into_owned();
            self.title(d, 282., 240., &label, 14., c);
            let status = if library.engines[osc] != kind {
                format!("{} · inactive", kind.label())
            } else if kind.file() {
                clip.map_or_else(
                    || kind.label().into(),
                    |v| {
                        format!(
                            "{}    {:.2} s    {} Hz    C4",
                            kind.label(),
                            v.pcm.len() as f32 / v.rate as f32,
                            v.rate
                        )
                    },
                )
            } else if kind == Kind::Additive {
                format!(
                    "{} partials",
                    readout(additive(osc), f.values[additive(osc)])
                )
            } else {
                format!("{}× unison", self.effective_voices(osc, &f.values))
            };
            d.text_right(
                830.,
                if kind.file() { 268. } else { 240. },
                &status,
                12.,
                TEXT,
            );
            plots::grid(d, r, 16);
            let state = if kind.player() {
                self.knob_state(trim(osc))
            } else if kind == Kind::Resynthesis {
                self.knob_state(scan(osc) + 1)
            } else {
                ControlState::Active
            };
            state.draw(d, |d| self.generator_plot(d, f, &library, osc, kind, r, c));
        } else {
            d.line(569., 501., 569., 633., LINE, 1.);
            for (x, y, label) in [
                (282., 515., "Source"),
                (578., 515., "Frame editor"),
                (282., 582., "Transform"),
            ] {
                self.title(d, x, y, label, 13., TEXT);
            }
            let c = if library.engines[osc] == kind {
                c
            } else {
                MUTED
            };
            let custom = library.tables[osc].as_ref();
            let name = custom.map_or(TABLE_NAMES[osc], |t| t.drawing.name.as_str());
            let name = d
                .fit_text(&format!("{osc_name}   {name}"), 238., 13.)
                .into_owned();
            self.title(d, 282., 237., &name, 14., c);
            let cycles = self
                .assets
                .drawing
                .as_ref()
                .or_else(|| custom.map(|t| &t.drawing));
            let count = cycles.map_or(5, |t| t.cycles.len());
            let selected = self.assets.frame % count;
            d.text_right(749., 515., &format!("{} of {count}", selected + 1), 12., c);
            let key = POSITIONS[osc];
            let position = p.knobs[key];
            let live = f.values[key];
            let editing = self.source();
            let (status, ink) = if let Some(s) = editing {
                let depth = p.depth[s][key] * 100.;
                let mut label = format!("{} → Position {depth:+.1}%", SOURCES[s]);
                if d.text_width(&label, 12.) > 183. {
                    label = format!("{} → Position {depth:+.1}%", SHORT[s]);
                }
                (label, SOURCE[s])
            } else if (live - position).abs() > 0.001 {
                (
                    format!("Position {:.1}% → {:.1}%", 100. * position, 100. * live),
                    c,
                )
            } else {
                (format!("Position   {:.1}%", 100. * position), c)
            };
            let status = d.fit_text(&status, 212., 12.).into_owned();
            d.text_right(DRAWING.0 + DRAWING.2, 237., &status, 12., ink);
            let (x, y, w, h) = DRAWING;
            plots::grid(d, DRAWING, 16);
            let tween_hover = count > 2 && self.drag.is_none() && d.is_hovered(TABLE_TWEEN);
            let first_row =
                cycles.map_or_else(|| waves::tables().cycle(osc, 0), |tab| &tab.cycles[0][..]);
            let last_row = cycles.map_or_else(
                || waves::tables().cycle(osc, count - 1),
                |tab| &tab.cycles[count - 1][..],
            );
            let (pulse, tween_preview) = if tween_hover {
                let start = self.assets.tween_hover_since.get().unwrap_or_else(|| {
                    let now = std::time::Instant::now();
                    self.assets.tween_hover_since.set(Some(now));
                    now
                });
                self.animating.set(true);
                let pulse = 0.5
                    - 0.5 * (start.elapsed().as_secs_f32() * std::f32::consts::TAU * 1.15).cos();
                (
                    pulse,
                    Some(self.assets.cached_tween(osc, count, first_row, last_row)),
                )
            } else {
                self.assets.tween_hover_since.set(None);
                (0., None)
            };
            let (l, t, width, height) = FRAME_STRIP;
            let step = width / count as f32;
            let wave_mid = t + (height - 17.) * 0.5;
            let wave_scale = (height - 25.) * 0.5;
            for i in 0..count {
                let x = l + i as f32 * step;
                let r = (x + 1., t, step - 2., height);
                let endpoint = i == 0 || i + 1 == count;
                let row =
                    cycles.map_or_else(|| waves::tables().cycle(osc, i), |tab| &tab.cycles[i][..]);
                let ink = if tween_hover {
                    if endpoint {
                        c
                    } else {
                        tint(c, 0.58 + 0.35 * pulse)
                    }
                } else if i == selected {
                    c
                } else if d.is_hovered(r) {
                    TEXT
                } else {
                    MUTED
                };
                if tween_hover {
                    if endpoint {
                        d.panel_fill(r, tint(c, 0.16 + 0.14 * pulse));
                        d.outline(r, tint(c, 0.55 + 0.45 * pulse));
                    } else {
                        d.panel_fill(r, tint(c, 0.04 + 0.06 * pulse));
                        let ghost: [_; 48] = std::array::from_fn(|j| {
                            let n = j as f32 / 47.;
                            (
                                x + 3. + (step - 6.) * n,
                                wave_mid
                                    - wave_scale * row[(row.len() - 1) * j / 47].clamp(-1., 1.),
                            )
                        });
                        d.poly(&ghost, tint(MUTED, 0.28), 0.9);
                    }
                } else if i == selected || d.is_hovered(r) {
                    d.panel_fill(r, tint(ink, if i == selected { 0.17 } else { 0.08 }));
                } else {
                    d.panel_fill(r, tint(pleasant_ui::BG, 0.52));
                }
                let shown = tween_preview
                    .as_deref()
                    .filter(|_| !endpoint)
                    .map_or(row, |cache| &cache.frames[i][..]);
                let trace: [_; 48] = std::array::from_fn(|j| {
                    let n = j as f32 / 47.;
                    (
                        x + 3. + (step - 6.) * n,
                        wave_mid - wave_scale * shown[(shown.len() - 1) * j / 47].clamp(-1., 1.),
                    )
                });
                let stroke = if tween_hover {
                    if endpoint {
                        1.7
                    } else {
                        1.45
                    }
                } else if i == selected {
                    1.7
                } else {
                    1.1
                };
                d.poly(&trace, ink, stroke);
                if step > 28.
                    || i == selected
                    || d.is_hovered(r)
                    || (tween_hover && endpoint)
                    || (i + 1) % 5 == 0 && selected.abs_diff(i) > 1
                {
                    d.text_centered(
                        x + step / 2.,
                        t + height - 7.,
                        &(i + 1).to_string(),
                        10.5,
                        ink,
                    );
                }
            }
            let (start, span) = frame_span(count);
            let cy = FRAME_POSITION.1 + FRAME_POSITION.3 * 0.5;

            let (base, pos) = if let Some(s) = editing {
                (0.5, 0.5 + p.depth[s][key] * 0.5)
            } else {
                (0., position)
            };
            paint::slider_fill(d, (start, cy, span), 7.4, base, pos, ink);
            let pos = start + pos * span;
            if editing.is_some() {
                d.line(
                    start + 0.5 * span,
                    cy - 6.,
                    start + 0.5 * span,
                    cy + 6.,
                    MUTED,
                    1.,
                );
            } else {
                if (live - position).abs() > 0.001 {
                    let at = start + live * span;
                    d.line(at, cy - 6., at, cy + 6., TEXT, 1.7);
                }
                for (s, &accent) in SOURCE.iter().enumerate() {
                    if p.depth[s][key].abs() > 1e-5 {
                        let end = (position + p.depth[s][key]).clamp(0., 1.);
                        d.line(
                            pos,
                            cy + 7.,
                            start + span * end,
                            cy + 7.,
                            tint(accent, 0.65),
                            1.5,
                        );
                    }
                }
            }
            let transform = custom.map(|t| t.drawing.transform).unwrap_or_default();
            let start = self.assets.band * PAGE;
            let band = format!("{}–{}", start + 1, start + PAGE);
            let choice = format!("Spec {transform:?}");
            d.panel_fill(TABLE_MODES, tint(LINE, 0.72));
            for (tool, r) in TABLE_TOOLS {
                use TableTool::*;
                let label = match tool {
                    Wave => "Wave",
                    Levels => "Levels",
                    Phase => "Phase",
                    Band => &band,
                    Copy | Paste => unreachable!(),
                    Tween => "Tween",
                    Transform => &choice,
                    Bake => "Bake",
                    Pad => "Pad",
                };
                self.state(Hit::Wavetable(tool)).draw(d, |d| {
                    match tool {
                        Band | Transform => choices::table_select(d, r, label, c),
                        Wave | Levels | Phase => {
                            let (x, y, w, h) = r;
                            let active = self.assets.mode == tool;
                            if active || d.is_hovered(r) {
                                d.panel_fill(r, tint(c, if active { 0.17 } else { 0.08 }));
                            }
                            if tool == Levels {
                                for edge in [x, x + w] {
                                    d.line(edge, y + 6., edge, y + h - 6., tint(MUTED, 0.22), 1.);
                                }
                            }
                            d.with_label_font(|d| {
                                d.text_centered(
                                    x + w / 2.,
                                    y + h / 2. + 4.5,
                                    label,
                                    13.,
                                    if active { c } else { TEXT },
                                );
                            });
                        }
                        _ => paint::button_sized(d, r, label, c, false, 13.),
                    }
                });
            }
            let selected_interior = selected > 0 && selected + 1 < count;
            if self.assets.mode != TableTool::Wave {
                let frame = selected;
                let row = cycles.map_or_else(
                    || waves::tables().cycle(osc, frame),
                    |t| &t.cycles[frame][..],
                );
                let computed;
                let spectrum =
                    if let Some(cache) = tween_preview.as_deref().filter(|_| selected_interior) {
                        cache.spectrum(frame)
                    } else if let Some(s) = &self.assets.spectrum {
                        s
                    } else {
                        computed = Spectrum::read(row);
                        &computed
                    };
                let phase = self.assets.mode == TableTool::Phase;
                if let Some((px, py)) = d.hover.filter(|&(a, b)| point_in_rect(a, b, DRAWING)) {
                    let (bin, _) = self.assets.coordinate(px, py);
                    let bw = w / PAGE as f32;
                    d.rect(x + (bin - start - 1) as f32 * bw, y, bw, h, tint(c, 0.15));
                }
                let base = if phase { y + h * 0.5 } else { y + h };
                let width = w / PAGE as f32;
                let bar_alpha = if tween_hover && selected_interior {
                    0.35 + 0.30 * pulse
                } else {
                    0.45
                };
                for j in 0..PAGE {
                    let bin = start + j + 1;
                    let left = x + width * j as f32 + 1.5;
                    let value = spectrum.value(bin, phase);
                    let top = base - (base - y) * value;
                    let ink = if phase && value < 0. {
                        INKS[(osc + 1) % 3]
                    } else {
                        c
                    };
                    d.rect(
                        left,
                        base.min(top),
                        width - 3.,
                        (base - top).abs(),
                        tint(ink, bar_alpha),
                    );
                    d.rect(
                        left,
                        top.clamp(y, y + h - 2.),
                        width - 3.,
                        2.,
                        if spectrum.value(bin, false) < 0.001 {
                            LINE
                        } else {
                            ink
                        },
                    );
                }
                d.line(x, base, x + w, base, tint(c, 0.5), 1.);
                if tween_hover {
                    let alpha = if selected_interior {
                        0.25 + 0.25 * pulse
                    } else {
                        0.35 + 0.40 * pulse
                    };
                    d.outline(DRAWING, tint(c, alpha));
                }
            } else {
                // Onion-skin the adjacent frames across the whole table.
                let first = selected.saturating_sub(2);
                for i in first..(selected + 3).min(count) {
                    let cycle = if let Some(data) = cycles {
                        &data.cycles[i][..]
                    } else {
                        waves::tables().cycle(osc, i)
                    };
                    let trace: [_; LEN] = std::array::from_fn(|i| {
                        (
                            x + w * i as f32 / (LEN - 1) as f32,
                            y + h * 0.5 - cycle[i] * (h * 0.5 - 1.),
                        )
                    });
                    if i == selected {
                        if tween_hover && selected_interior {
                            d.poly(&trace, tint(MUTED, 0.38), 1.1);
                            if let Some(cache) = tween_preview.as_deref() {
                                let preview = &cache.frames[selected];
                                let ptrace: [_; LEN] = std::array::from_fn(|k| {
                                    (
                                        x + w * k as f32 / (LEN - 1) as f32,
                                        y + h * 0.5 - preview[k] * (h * 0.5 - 1.),
                                    )
                                });
                                d.area(&ptrace, y + h * 0.5, tint(c, 0.08 + 0.06 * pulse));
                                plots::glow(d, &ptrace, tint(c, 0.72 + 0.28 * pulse));
                                d.outline(DRAWING, tint(c, 0.25 + 0.25 * pulse));
                            }
                        } else {
                            d.area(&trace, y + h * 0.5, tint(c, 0.12));
                            plots::glow(d, &trace, c);
                            if tween_hover {
                                d.outline(DRAWING, tint(c, 0.35 + 0.40 * pulse));
                            }
                        }
                    } else {
                        d.poly(&trace, tint(c, 0.13), 1.);
                    }
                }
            }
            self.frame_overlay(d, osc, count, c);
        }
        if let Some(error) = self.assets.error {
            d.rect(22., 293., 479., 26., PANEL);
            d.text(29., 311., error, 12., INKS[3]);
        }
    }
}
