//! A take belongs to one input at one instant. Changing its destination never
//! re-reads audio. Only confirmation changes the program or adds an undo step.
use super::*;
use crate::assets::{Clip, Custom, Drawing};
use paint::{button, AQUA, IRIS};
use pleasant_ui::{with_alpha as tint, BG, LINE, MUTED, PANEL, TEXT};

const CARD: Rect = (201., 203., 488., 316.);
const ERROR_CARD: Rect = (201., 292., 488., 144.);
const CLOSE: Rect = (555., 380., 114., 36.);
const TRACE: Rect = (221., 253., 448., 80.);
const DISMISS: Rect = (349., 463., 96., 36.);
const APPLY: Rect = (453., 463., 216., 36.);
const OSC: [&str; 3] = ["Osc A", "Osc B", "Osc C"];
fn target(j: usize) -> Rect {
    (221. + j as f32 * 152., 347., 144., 34.)
}
fn format_button(table: bool) -> Rect {
    (if table { 449. } else { 221. }, 389., 220., 34.)
}

pub(super) struct Take {
    bus: &'static str,
    osc: usize,
    table: bool,
    clip: Result<Clip, &'static str>,
}

impl Take {
    pub fn help(&self) -> &'static str {
        if self.clip.is_err() {
            "The sound is unchanged. Check the input in the host and let audio reach Tableau before capturing again."
        } else if self.table {
            "Confirm to replace the wavetable with cycles from this take and switch the oscillator to Table. Escape cancels."
        } else {
            "Confirm to replace the sample with this take and switch the oscillator to Sample. Escape cancels."
        }
    }

    pub fn draw(&self, ui: &Surface, d: &mut Draw) {
        let c = if self.bus == "Main" { AQUA } else { IRIS };
        d.panel_fill((-LEFT, 0., SIZE.0, 724.), tint(BG, 0.65));
        let clip = match &self.clip {
            Ok(clip) => clip,
            Err(reason) => {
                d.panel(ERROR_CARD, PANEL, LINE);
                ui.title(d, 221., 325., "Capture audio", 16., TEXT);
                d.text(221., 356., &format!("{} · {reason}", self.bus), 14., c);
                button(d, CLOSE, "Close", c, false);
                return;
            }
        };
        d.panel(CARD, PANEL, LINE);
        ui.title(d, 221., 234., "Capture audio", 16., TEXT);
        let seconds = clip.pcm.len() as f32 / clip.rate as f32;
        let format = if self.table { "Table" } else { "Sample" };
        let summary = format!(
            "{} · {seconds:.2} s → {} · {format}",
            self.bus, OSC[self.osc]
        );
        d.text_right(669., 234., &summary, 13., c);
        d.panel_fill(TRACE, BG);
        let (x, y, w, h) = TRACE;
        for i in 0..w as usize {
            let start = i * clip.pcm.len() / w as usize;
            let end = ((i + 1) * clip.pcm.len() / w as usize).max(start + 1);
            let mut peaks = [0u16; 2];
            for pair in &clip.pcm[start..end] {
                for ch in 0..2 {
                    peaks[ch] = peaks[ch].max(pair[ch].unsigned_abs());
                }
            }
            for (ch, peak) in peaks.iter().enumerate() {
                let mid = y + h * (0.25 + ch as f32 * 0.5);
                let a = (*peak as f32 * (h * 0.25 - 2.) / 32768.).max(0.5);
                let xp = x + i as f32;
                d.line(xp, mid - a, xp, mid + a, c, 1.);
            }
        }
        for (j, label) in OSC.iter().enumerate() {
            button(d, target(j), label, c, self.osc == j);
        }
        for (table, label) in [(false, "Sample"), (true, "Table")] {
            button(d, format_button(table), label, c, self.table == table);
        }
        let library = ui.controls.view_library();
        let active = library.engines[self.osc];
        let destination = if self.table {
            Kind::Table
        } else {
            Kind::Sample
        };
        let action = if active == destination {
            format!("Replace {} · {format}", OSC[self.osc])
        } else {
            format!("Switch {} to {format}", OSC[self.osc])
        };
        let existing = if self.table {
            library.tables[self.osc].as_ref().map(|v| &v.drawing.name)
        } else {
            library.clips[self.osc].as_ref().map(|v| &v.name)
        };
        d.text(
            221.,
            450.,
            &format!("Current · {}", active.label()),
            12.,
            MUTED,
        );
        if let Some(name) = existing {
            let text = format!("Replaces · {name}");
            let fitted = d.fit_text(&text, 248., 12.).into_owned();
            d.text_right(669., 450., &fitted, 12., TEXT);
        }
        button(d, DISMISS, "Cancel", MUTED, false);
        button(d, APPLY, &action, c, true);
    }
}

impl Surface {
    pub(super) fn capture_audio(&mut self, bus: usize, osc: usize) {
        let bus_name = if bus == 0 { "Main" } else { "Aux" };
        let history = self.monitor.histories.read()[bus].clone();
        let clip = history.ok_or("Input unavailable").and_then(|history| {
            let pcm = history.snapshot()?;
            Ok(Clip {
                name: format!("Captured {bus_name}.wav"),
                rate: history.rate,
                analysis: crate::studio::Analysis::new(&pcm, history.rate),
                pcm,
            })
        });
        self.capture = Some(Take {
            bus: bus_name,
            osc,
            table: false,
            clip,
        });
        self.tab_down = false;
    }

    pub(super) fn capture_input(&mut self, cx: &mut EventContext, e: &WindowEvent, x: f32, y: f32) {
        let Some(take) = self.capture.as_mut() else {
            return;
        };
        let over = |r| point_in_rect(x, y, r);
        match *e {
            WindowEvent::KeyDown(Code::Escape, _) => self.capture = None,
            WindowEvent::KeyDown(Code::Enter | Code::NumpadEnter, _) => self.apply_take(cx),
            WindowEvent::MouseDown(MouseButton::Left) => {
                if take.clip.is_err() {
                    if !over(ERROR_CARD) || over(CLOSE) {
                        self.capture = None;
                    }
                } else if !over(CARD) || over(DISMISS) {
                    self.capture = None;
                } else if over(APPLY) {
                    self.apply_take(cx);
                } else {
                    if let Some(osc) = (0..3).find(|&j| over(target(j))) {
                        take.osc = osc;
                    }
                    if let Some(table) = [false, true].into_iter().find(|&t| over(format_button(t)))
                    {
                        take.table = table;
                    }
                }
            }
            WindowEvent::MouseMove(..) => self.hover = Some((x, y)),
            _ => (),
        }
    }

    fn apply_take(&mut self, cx: &mut EventContext) {
        let Some(mut take) = self.capture.take() else {
            return;
        };
        let Ok(clip) = take.clip else { return };
        let osc = take.osc;
        let custom = if take.table {
            let drawing = Drawing::from_clip(&clip, 512);
            // Cycle extraction sums to mono. Opposite-polarity stereo can
            // cancel completely even when the original take has signal.
            if drawing.cycles.iter().flatten().all(|&v| v == 0.) {
                take.clip = Err("Silent wavetable · use Sample");
                self.capture = Some(take);
                return;
            }
            match Custom::try_from(drawing) {
                Ok(custom) => Some(Arc::new(custom)),
                Err(reason) => {
                    take.clip = Err(reason);
                    self.capture = Some(take);
                    return;
                }
            }
        } else {
            None
        };
        self.history.staged = Some(Box::new(crate::program::Program::capture(&self.controls)));
        self.dirty.set(false);
        if let Some(custom) = custom {
            if self.controls.solo().is_none() {
                self.edit_live(cx);
            }
            *self.controls.edit_table(osc) = Some(custom);
            self.controls.library.write().engines[osc] = Kind::Table;
        } else {
            // Match the Sample engine chooser, including its cue-to-Live edit.
            Value::Knob(grain(osc)).once(self, cx, 0.);
            *self.controls.edit_clip(osc) = Some(Arc::new(clip));
            self.controls.library.write().engines[osc] = Kind::Sample;
        }
        self.assets.inspect = None;
        self.assets.error = None;
        self.assets.frame = 0;
        self.bank_edited(cx);
        self.history.commit();
        self.last_osc = osc;
        self.focus_control(Page::Oscillators(osc), osc_column(osc));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::RingBuffer;

    #[test]
    fn capture_requires_available_audio_and_confirmation_then_replaces_once() {
        let monitor = Arc::<Monitor>::default();
        let keyboard = Rc::new(PlayableKeyboard::new(monitor.keyboard.clone(), || {}));
        let mut ui = Surface::new(Arc::default(), monitor.clone(), keyboard);
        let mut cx = Context::default();
        let entity = Element::new(&mut cx).entity();
        let mut ev = EventContext::new_with_current(&mut cx, entity);
        let mut main = RingBuffer::new(48000.);
        let mut aux = RingBuffer::new(48000.);
        monitor.histories.write()[0] = Some(main.history.clone());
        ui.controls.library.write().engines[0] = Kind::LiveIn;
        ui.controls.library.write().engines[1] = Kind::LiveCloud;
        let old = ui.controls.library.read().engines;
        for bus in 0..2 {
            ui.capture_audio(bus, 0);
            assert!(ui.capture.as_ref().unwrap().clip.is_err());
            ui.apply_take(&mut ev);
        }
        monitor.histories.write()[1] = Some(aux.history.clone());
        for _ in 0..4096 {
            main.push([0.125, 0.25]);
            aux.push([-0.5, 0.75]);
        }
        let click = |ui: &mut Surface, ev: &mut EventContext, r: Rect| {
            let (x, y) = (r.0 + r.2 * 0.5, r.1 + r.3 * 0.5);
            ui.input(ev, &WindowEvent::MouseDown(MouseButton::Left), x, y);
            ui.input(ev, &WindowEvent::MouseUp(MouseButton::Left), x, y);
        };
        click(&mut ui, &mut ev, osc_capture_rect(0));
        assert_eq!(ui.capture.as_ref().unwrap().bus, "Main");
        click(&mut ui, &mut ev, DISMISS);
        assert!(ui.capture.is_none());
        assert!(ui.history.undo.is_empty());
        assert_eq!(ui.controls.library.read().engines, old);
        ui.controls.library.write().input_bus[0] = 1;
        click(&mut ui, &mut ev, osc_capture_rect(0));
        aux.reset();
        click(&mut ui, &mut ev, target(1));
        click(&mut ui, &mut ev, APPLY);
        {
            let lib = ui.controls.library.read();
            let clip = lib.clips[1].as_ref().unwrap();
            assert_eq!(clip.name, "Captured Aux.wav");
            assert_eq!(clip.pcm.len(), 4096);
            assert!(clip.pcm.iter().all(|p| *p == [-16384, 24576]));
            assert_eq!(lib.engines[0], Kind::LiveIn);
            assert_eq!(lib.engines[1], Kind::Sample);
        }
        assert_eq!(ui.history.undo.len(), 1);
        ui.history_step(&mut ev, false);
        assert_eq!(ui.controls.library.read().engines, old);
        assert!(ui.controls.library.read().clips[1].is_none());
        ui.open_page(Page::Motion(MAIN_MOD));
        click(&mut ui, &mut ev, audio_bus_freeze(0));
        assert_eq!(ui.capture.as_ref().unwrap().bus, "Main");
        assert!(ui.history.undo.is_empty());
        click(&mut ui, &mut ev, target(0));
        click(&mut ui, &mut ev, format_button(true));
        click(&mut ui, &mut ev, APPLY);
        assert_eq!(ui.controls.library.read().engines[0], Kind::Table);
        assert!(ui.controls.library.read().tables[0].is_some());
        assert_eq!(ui.history.undo.len(), 1);
        ui.history_step(&mut ev, false);
        assert_eq!(ui.controls.library.read().engines, old);
        assert!(ui.controls.library.read().tables[0].is_none());
    }

    #[test]
    fn live_capture_stays_visible_while_grain_fields_follow_selection() {
        let monitor = Arc::<Monitor>::default();
        let keyboard = Rc::new(PlayableKeyboard::new(monitor.keyboard.clone(), || {}));
        let mut ui = Surface::new(Arc::default(), monitor, keyboard);
        for j in 0..3 {
            for kind in [Kind::LiveIn, Kind::LiveCloud] {
                ui.controls.library.write().engines[j] = kind;
                for page in [Page::Oscillators((j + 1) % 3), Page::Oscillators(j)] {
                    ui.open_page(page);
                    for (r, hit) in [
                        (osc_input_rect(j), Hit::OscInputBus(j)),
                        (osc_capture_rect(j), Hit::CaptureLive(j)),
                    ] {
                        assert_eq!(ui.hit_at(r.0 + r.2 / 2., r.1 + r.3 / 2.), Some(hit));
                    }
                    let mut grains = Vec::new();
                    knobs_for(page, ui.engines(), |key, r, _| {
                        if let Some((owner, n)) = engine_control(key) {
                            if owner == j {
                                let hit = Hit::Value(Value::Knob(key));
                                assert_eq!(ui.hit_at(r.0 + r.2 / 2., r.1 + r.3 / 2.), Some(hit));
                                assert_eq!(ui.state(hit), ControlState::Active);
                                grains.push(n);
                            }
                        }
                    });
                    match kind {
                        Kind::LiveIn => assert!(grains.is_empty()),
                        _ if page != Page::Oscillators(j) => assert!(grains.is_empty()),
                        _ => assert_eq!(grains, (4..=13).collect::<Vec<_>>()),
                    }
                }
            }
            assert_eq!(ui.display_value(grain(j) + 1, 0.5), "900 ms");
            ui.reveal(Value::Knob(grain(j) + 8));
            assert_eq!(ui.page, Page::Oscillators(j));
            assert!(ui.assets.inspect.is_none());
        }
    }
}
