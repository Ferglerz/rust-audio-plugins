use crate::{
    assets::Library,
    engine::{Engine, CONTROL},
    params::Controls,
    Monitor,
};

pub(super) struct Playback {
    pub current: Box<Engine>,
    previous: Box<Engine>,
    library: Library,
    previous_library: Library,
    revision: Option<i32>,
    tail: bool,
    histories_changed: bool,
    keep_tails: bool,
    orbit_phase_reset: u64,
}

impl Playback {
    pub fn new(rate: f32, main: bool, aux: bool) -> Self {
        let make_engine = || {
            let mut engine = Box::new(Engine::new(rate));
            engine.set_io_caps(main, aux);
            engine
        };
        Self {
            current: make_engine(),
            previous: make_engine(),
            library: Library::default(),
            previous_library: Library::default(),
            revision: None,
            tail: false,
            histories_changed: true,
            keep_tails: true,
            orbit_phase_reset: 0,
        }
    }

    pub fn publish_histories(&mut self, monitor: &Monitor) {
        if self.histories_changed {
            if let Some(mut histories) = monitor.histories.try_write() {
                let bus = &self.current.input;
                *histories = [
                    bus.has_main.then(|| bus.rings[0].history.clone()),
                    bus.has_aux.then(|| bus.rings[1].history.clone()),
                ];
                self.histories_changed = false;
            }
        }
    }

    pub fn reset(&mut self) {
        self.current.reset();
        self.previous.reset();
        self.tail = false;
    }

    pub fn update(&mut self, controls: &Controls, monitor: &Monitor, bpm: f32) -> bool {
        self.current.settings.bpm = bpm;
        self.previous.settings.bpm = bpm;
        if let Some(enabled) = controls.keep_patch_tails.try_read() {
            self.keep_tails = *enabled;
        }
        if let Some(manual) = monitor.orbit_manual.try_read() {
            self.current.set_orbit_manual(*manual);
        }
        let reset_gen = monitor
            .orbit_phase_reset
            .load(std::sync::atomic::Ordering::Acquire);
        if reset_gen != self.orbit_phase_reset {
            self.orbit_phase_reset = reset_gen;
            self.current.reset_orbit_phase();
        }
        let cleanup = self.update_patch(controls, monitor);
        self.current
            .set_sc_listen(monitor.sc_listen.load(std::sync::atomic::Ordering::Relaxed));
        self.publish_histories(monitor);
        cleanup
    }

    fn update_patch(&mut self, controls: &Controls, monitor: &Monitor) -> bool {
        // Structure is installed by the editor before the queued host values.
        // Wait for the final gesture so the outgoing engine stays coherent.
        let Some(load) = controls.patch_load.try_read() else {
            return false;
        };
        let changing = *load != self.revision;
        if changing && *load != Some(controls.patch_revision.value()) {
            return false;
        }
        let Some(library) = controls.library.try_read() else {
            return false;
        };
        let mut cleanup = false;
        if changing || !self.library.same_assets(&library) {
            // A dropped library can own megabytes of audio. Reclaim it outside
            // processing and keep the current sound if that slot is still full.
            let Some(mut retired) = monitor.retired_library.try_lock() else {
                return false;
            };
            if retired.is_some() {
                return true;
            }
            if changing {
                self.switch_patch();
                self.revision = *load;
            }
            if !self.library.same_assets(&library) {
                *retired = Some(std::mem::replace(&mut self.library, library.clone()));
                cleanup = true;
            }
        }
        let preview = monitor
            .preview
            .try_read()
            .map_or(self.current.preview, |v| *v);
        controls.update_engine(&mut self.current, preview);
        self.current.select_structure(&self.library);
        cleanup
    }

    fn switch_patch(&mut self) {
        if !self.keep_tails {
            self.tail = false;
            return;
        }
        if self.current.patch_active() {
            std::mem::swap(&mut self.current, &mut self.previous);
            std::mem::swap(&mut self.library, &mut self.previous_library);
            self.previous.retire_patch();
            self.current.reset();
            self.current.inherit_controllers(&self.previous);
            self.histories_changed = true;
            self.tail = true;
        } else {
            self.current.restart_patch();
        }
    }

    pub fn engines(&mut self) -> impl Iterator<Item = &mut Engine> {
        std::iter::once(self.current.as_mut()).chain(self.tail.then_some(self.previous.as_mut()))
    }

    pub fn note_off(&mut self, channel: u8, note: u8, id: Option<i32>, choke: bool) {
        if self.tail {
            let held = self.previous.holds(channel, note, id);
            self.previous.note_off(channel, note, id, choke);
            // Unidentified repeated pitches release in the order they started.
            if held && !choke {
                return;
            }
        }
        self.current.note_off(channel, note, id, choke);
    }

    pub fn audition(&mut self, key: Option<u8>, velocity: f32) {
        if self.tail {
            self.previous.audition(None, 0.);
        }
        self.current.audition(key, velocity);
    }

    pub fn held(&self) -> u128 {
        self.current.held() | if self.tail { self.previous.held() } else { 0 }
    }

    pub fn active(&self) -> bool {
        self.tail || self.current.active()
    }

    pub fn remaining(&self) -> usize {
        self.current.remaining()
    }

    pub fn render(&mut self, main: &[[f32; 2]], aux: &[[f32; 2]], out: &mut [[f32; 2]]) {
        self.current
            .render_chunk_with_inputs(&self.library, main, aux, out);
        if !self.tail {
            return;
        }
        let mut older = [[0.; 2]; CONTROL];
        let mut start = 0;
        while start < out.len() {
            let end = (start + self.previous.remaining()).min(out.len());
            self.previous.render_chunk_with_inputs(
                &self.previous_library,
                &main[start..end],
                &aux[start..end],
                &mut older[start..end],
            );
            start = end;
        }
        for (pair, old) in out.iter_mut().zip(older) {
            for (sample, tail) in pair.iter_mut().zip(old) {
                *sample = (*sample + tail).clamp(-1., 1.);
            }
        }
        self.tail = self.previous.patch_active();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{assets::Kind, performance::Mode};
    use nih_plug::prelude::{IntParam, IntRange};

    #[test]
    fn patch_switch_keeps_the_old_engine_sound_and_routes_new_notes() {
        let mut controls = Controls::default();
        assert!(*controls.keep_patch_tails.read());
        let monitor = Monitor::default();
        let mut player = Playback::new(8_000., false, false);
        let mut reference = Playback::new(8_000., false, false);
        let silence = [[0.; 2]; CONTROL];
        let mut output = silence;
        let mut expected = silence;
        for playback in [&mut player, &mut reference] {
            playback.update(&controls, &monitor, 120.);
            playback.current.note_on(0, 48, 0.8, None);
            for _ in 0..64 {
                playback.render(&silence, &silence, &mut output);
            }
        }

        controls.library.write().engines[0] = Kind::Basic;
        controls.setup.write().mode = Mode::Legato;
        *controls.patch_load.write() = Some(1);
        player.update(&controls, &monitor, 120.);
        assert_ne!(player.current.settings.engines[0], Kind::Basic);
        controls.patch_revision = IntParam::new(
            "Revision",
            1,
            IntRange::Linear {
                min: 0,
                max: 65_535,
            },
        );
        player.update(&controls, &monitor, 120.);
        assert_eq!(player.current.settings.engines[0], Kind::Basic);
        assert!(player.previous.holds(0, 48, None));
        assert_eq!(player.current.held(), 0);

        player.render(&silence, &silence, &mut output);
        reference.render(&silence, &silence, &mut expected);
        assert_eq!(output, expected);
        assert!(output.iter().flatten().any(|v| v.abs() > 1e-5));

        player.current.note_on(0, 48, 0.8, None);
        player.note_off(0, 48, None, false);
        assert!(!player.previous.holds(0, 48, None));
        assert!(player.current.holds(0, 48, None));
        player.note_off(0, 48, None, false);
        assert_eq!(player.held(), 0);
    }
}
