use super::{
    paint::{button, AQUA, IRIS, SOURCE},
    *,
};
use crate::spectrum::{Spectrum, PAGE};
use crate::{
    assets::{Clip, Custom, Drawing},
    waves::{self, LEN},
};
use pleasant_ui::{theme::rgb, with_alpha as tint, LINE, MUTED, PANEL, TEXT};
use std::path::{Path, PathBuf};

const INKS: [Ink; 4] = [AQUA, IRIS, rgb(185, 218, 129), rgb(247, 137, 167)];
pub(super) const TABLE_NAMES: [&str; 3] = ["Classic", "Prism", "Glass"];

pub(super) struct TweenCache {
    osc: usize,
    count: usize,
    first: Vec<f32>,
    last: Vec<f32>,
    frames: Vec<Vec<f32>>,
    spectrum: Option<(usize, Spectrum)>,
}

#[derive(Default)]
pub(super) struct AssetEditor {
    pub inspect: Option<(usize, Kind)>,
    pub frame: usize,
    pub period: usize,
    pub error: Option<&'static str>,
    pub drawing: Option<Drawing>,
    pub mode: TableTool,
    pub band: usize,
    pub clipboard: Option<Vec<f32>>,
    pub spectrum: Option<Spectrum>,
    pub tween_cache: std::cell::RefCell<Option<TweenCache>>,
    pub tween_hover_since: std::cell::Cell<Option<std::time::Instant>>,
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
            spectrum: None,
        });
    }

    pub(super) fn cached_tween(
        &self,
        osc: usize,
        count: usize,
        first: &[f32],
        last: &[f32],
    ) -> std::cell::Ref<'_, [Vec<f32>]> {
        self.ensure_tween_cache(osc, count, first, last);
        std::cell::Ref::map(self.tween_cache.borrow(), |slot| {
            slot.as_ref().map(|c| c.frames.as_slice()).unwrap_or(&[])
        })
    }

    pub(super) fn cached_tween_spectrum(
        &self,
        osc: usize,
        count: usize,
        first: &[f32],
        last: &[f32],
        frame: usize,
    ) -> std::cell::Ref<'_, Spectrum> {
        self.ensure_tween_cache(osc, count, first, last);
        {
            let mut slot = self.tween_cache.borrow_mut();
            if let Some(cache) = slot.as_mut() {
                if cache.spectrum.as_ref().is_none_or(|(f, _)| *f != frame) {
                    let s = Spectrum::read(&cache.frames[frame]);
                    cache.spectrum = Some((frame, s));
                }
            }
        }
        std::cell::Ref::map(self.tween_cache.borrow(), |slot| {
            &slot.as_ref().unwrap().spectrum.as_ref().unwrap().1
        })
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
        let f = self.assets.frame % drawing.cycles.len();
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
                    for (dst, src) in drawing.cycles.iter_mut().zip(cached.iter()) {
                        dst.clone_from(src);
                    }
                } else {
                    Spectrum::tween(&mut drawing.cycles);
                }
            }

            Bake => drawing.cycles[f] = Spectrum::bake(&drawing.cycles[f], drawing.transform),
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
        let (l, t, w, h) = SAMPLE_WAVE;
        // The grain playhead occupies its own lane at the bottom.
        if y >= t + h - 20. {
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
    pub(super) fn frame_count(&self, osc: usize) -> usize {
        self.controls.view_library().tables[osc]
            .as_ref()
            .map_or(5, |t| t.drawing.cycles.len())
    }

    pub(super) fn engines(&self) -> [Kind; 3] {
        let mut kinds = self.controls.library.read().engines;
        if let Some((j, kind)) = self.assets.inspect {
            if self.page == Page::Sources(j) {
                kinds[j] = kind
            }
        }
        kinds
    }
    pub(super) fn source_toolbar(&self, d: &mut Draw, osc: usize, _p: &Patch) {
        let c = INKS[osc];
        let kind = self.engines()[osc];
        if kind.file() || kind == Kind::Table {
            self.state(Hit::Import).draw(d, |d| {
                button(d, IMPORT, "Load WAV", c, false);
            });
            self.state(Hit::Restore).draw(d, |d| {
                button(
                    d,
                    RESTORE,
                    if kind.file() { "Clear" } else { "Factory" },
                    MUTED,
                    false,
                );
            });
        }
        let active = self.controls.library.read().engines[osc];
        choices::engine_button(d, SOURCE_ENGINE, active, c);
        if kind == Kind::Table {
            let period = PERIODS[self.assets.period];
            let label = if period == 0 {
                "One cycle".into()
            } else {
                format!("{period} / cycle")
            };
            self.state(Hit::Period)
                .draw(d, |d| choices::select(d, PERIOD, &label, c, false));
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
        if kind.cyclic() {
            let points: [_; 401] = std::array::from_fn(|i| {
                let t = i as f32 / 400.;
                let a = crate::voice::engine_sample(kind as usize, t, k[POSITIONS[j]], || 0.);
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
        let lane = if full && kind.player() { 22. } else { 0. };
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
        if lane > 0. {
            for n in [start, end] {
                let l = x + w * n;
                d.line(l, y, l, y + h, c, 2.);
                d.circle(l, y + 4., 4., c, true)
            }
            let gy = y + h + 14.;
            let c = if k[grain(j)] == 0. { tint(c, 0.72) } else { c };
            let gx = x + w * k[grain(j) + 1];
            d.line(x, gy, x + w, gy, LINE, 2.);
            d.line(x, gy, gx, gy, c, 2.);
            d.circle(gx, gy, 4., c, true)
        }
    }
    pub(super) fn source_page(&self, d: &mut Draw, osc: usize, p: &Patch, f: &Frame) {
        let c = INKS[osc];
        let library = self.controls.view_library();
        let kind = self.engines()[osc];
        if kind != Kind::Table {
            let player = kind.player();
            let r = if player { SAMPLE_WAVE } else { SCAN_PLOT };
            d.panel_fill((16., 138., 858., r.3 + 57.), PANEL);
            for i in (if player { 0 } else { 1 })..3 {
                d.panel_fill(engine_row(i), PANEL)
            }
            let clip = library.clips[osc].as_deref();
            let name = if kind.file() {
                clip.map_or("No WAV", |v| v.name.as_str())
            } else {
                kind.label()
            };
            let label = d.fit_text(name, 440., 14.).into_owned();
            self.title(d, 32., 168., &label, 14., c);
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
            d.text_right(857., 168., &status, 12., TEXT);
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
            for r in [
                (16., 138., 548., 398.),
                (574., 138., 300., 398.),
                engine_row(2),
            ] {
                d.panel_fill(r, PANEL);
            }
            d.line(29., 376., 551., 376., LINE, 1.);
            d.line(588., 391., 860., 391., LINE, 1.);
            let c = if library.engines[osc] == kind {
                c
            } else {
                MUTED
            };
            let custom = library.tables[osc].as_ref();
            let name = custom.map_or(TABLE_NAMES[osc], |t| t.drawing.name.as_str());
            let name = d.fit_text(name, 330., 13.).into_owned();
            self.title(d, 29., 164., &name, 13., c);
            let count = custom.map_or(5, |t| t.drawing.cycles.len());
            let selected = self.assets.frame % count;
            d.text_right(
                551.,
                164.,
                &format!("Frame {} of {count}", selected + 1),
                12.,
                c,
            );
            let key = POSITIONS[osc];
            let position = p.knobs[key];
            let live = f.values[key];
            let editing = self.source();
            self.title(d, 29., 402., "Frames", 13., TEXT);
            let (status, ink) = if let Some(s) = editing {
                (
                    format!(
                        "{} → Position   {:+.1}%",
                        SOURCES[s],
                        p.depth[s][key] * 100.
                    ),
                    SOURCE[s],
                )
            } else if (live - position).abs() > 0.001 {
                (
                    format!(
                        "Position   {:.1}%   →   {:.1}%",
                        100. * position,
                        100. * live
                    ),
                    c,
                )
            } else {
                (format!("Position   {:.1}%", 100. * position), c)
            };
            let status = d.fit_text(&status, 258., 12.).into_owned();
            d.text(98., 402., &status, 12., ink);
            for (hit, r, label) in [
                (Hit::DuplicateFrame, FRAME_DUPLICATE, "Duplicate"),
                (Hit::DeleteFrame, FRAME_DELETE, "Delete"),
            ] {
                self.state(hit).draw(d, |d| button(d, r, label, c, false));
            }
            let (x, y, w, h) = DRAWING;
            plots::grid(d, DRAWING, 16);
            let cycles = self
                .assets
                .drawing
                .as_ref()
                .or_else(|| custom.map(|t| &t.drawing));
            let tween_rect = TABLE_TOOLS
                .iter()
                .find(|(t, _)| *t == TableTool::Tween)
                .map(|&(_, r)| r)
                .unwrap_or((0., 0., 0., 0.));
            let tween_hover = count > 2 && self.drag.is_none() && d.is_hovered(tween_rect);
            let first_row =
                cycles.map_or_else(|| waves::tables().cycle(osc, 0), |tab| &tab.cycles[0][..]);
            let last_row = cycles.map_or_else(
                || waves::tables().cycle(osc, count - 1),
                |tab| &tab.cycles[count - 1][..],
            );
            let (pulse, tween_frames) = if tween_hover {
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
                                t + 28. - 20. * row[(row.len() - 1) * j / 47].clamp(-1., 1.),
                            )
                        });
                        d.poly(&ghost, tint(MUTED, 0.28), 0.9);
                    }
                } else if i == selected || d.is_hovered(r) {
                    d.panel_fill(r, tint(ink, if i == selected { 0.17 } else { 0.08 }));
                } else {
                    d.panel_fill(r, tint(pleasant_ui::BG, 0.52));
                }
                let shown = tween_frames
                    .as_deref()
                    .filter(|_| !endpoint)
                    .map_or(row, |frames| &frames[i][..]);
                let trace: [_; 48] = std::array::from_fn(|j| {
                    let n = j as f32 / 47.;
                    (
                        x + 3. + (step - 6.) * n,
                        t + 28. - 20. * shown[(shown.len() - 1) * j / 47].clamp(-1., 1.),
                    )
                });
                let stroke = if tween_hover {
                    if endpoint { 1.7 } else { 1.45 }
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
                    d.text_centered(x + step / 2., t + 65., &(i + 1).to_string(), 10.5, ink);
                }
            }
            let (start, span) = frame_span(count);
            let cy = FRAME_POSITION.1 + FRAME_POSITION.3 * 0.5;
            d.line(start, cy, start + span, cy, LINE, 2.);
            let (base, pos) = if let Some(s) = editing {
                (0.5, 0.5 + p.depth[s][key] * 0.5)
            } else {
                (0., position)
            };
            let pos = start + pos * span;
            d.line(start + base * span, cy, pos, cy, ink, 2.5);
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
            d.circle(
                pos,
                cy,
                if d.is_hovered(FRAME_POSITION) {
                    5.
                } else {
                    3.7
                },
                ink,
                true,
            );
            let transform = custom.map(|t| t.drawing.transform).unwrap_or_default();
            let start = self.assets.band * PAGE;
            let band = format!("{}–{}", start + 1, start + PAGE);
            let choice = format!("Spectral   {transform:?}");
            for (tool, r) in TABLE_TOOLS {
                use TableTool::*;
                let label = match tool {
                    Wave => "Wave",
                    Levels => "Levels",
                    Phase => "Phase",
                    Band => &band,
                    Copy => "Copy",
                    Paste => "Paste",
                    Tween => "Tween",
                    Transform => &choice,
                    Bake => "Bake",
                };
                let ink = if tool == Paste && self.assets.clipboard.is_none() {
                    MUTED
                } else {
                    c
                };
                self.state(Hit::Wavetable(tool)).draw(d, |d| {
                    if matches!(tool, Band | Transform) {
                        choices::select(d, r, label, ink, false)
                    } else {
                        button(d, r, label, ink, tool == self.assets.mode);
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
                let cached_preview;
                let spectrum = if tween_hover && selected_interior {
                    cached_preview = self
                        .assets
                        .cached_tween_spectrum(osc, count, first_row, last_row, frame);
                    &*cached_preview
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
                            if let Some(frames) = tween_frames.as_deref() {
                                let preview = &frames[selected];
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
            drop(tween_frames);
            self.title(
                d,
                588.,
                164.,
                if self.assets.drawing.is_some() {
                    "Frame preview"
                } else {
                    "Output"
                },
                13.,
                TEXT,
            );
            let stack_size = self.effective_voices(osc, &f.values);
            let label = if library.engines[osc] == Kind::Table {
                format!("{stack_size}×")
            } else {
                "Table · inactive".into()
            };
            d.text_right(860., 164., &label, 12., c);
            let (x, y, w, h) = PREVIEW;
            plots::grid(d, PREVIEW, 8);
            let k = &f.values;
            let u = stack(osc);
            let v = DRIVES[osc];
            let points: [_; 401] = std::array::from_fn(|i| {
                let t = i as f32 / 400.;
                if let Some(drawing) = &self.assets.drawing {
                    let sample = drawing.cycles[selected][(t * LEN as f32) as usize % LEN];
                    return (
                        x + t * w,
                        y + h * 0.5 - sample.clamp(-1., 1.) * (h * 0.5 - 3.),
                    );
                }
                let amount = library.preview(osc, k[POSITIONS[osc]], t, k[u + 3], k[u + 4]);
                (
                    x + t * w,
                    y + h * 0.5
                        - waves::shape(amount, k[v], k[v + 1], k[curve_y(v)]) * (h * 0.5 - 3.),
                )
            });
            d.area(&points, y + h * 0.5, tint(c, 0.1));
            plots::glow(d, &points, c);
        }
        if let Some(error) = self.assets.error {
            d.rect(22., 142., 534., 32., PANEL);
            d.text(29., 164., error, 12., INKS[3]);
        }
    }
}
