use crate::morph::*;
use crate::patch::*;
use nih_plug::prelude::*;
use nih_plug_vizia::ViziaState;
use parking_lot::RwLock;
use std::{
    array,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

#[derive(Params)]
pub struct Destination {
    #[id = "t47_v"]
    pub knob: FloatParam,
    #[nested(array)]
    pub routes: [Depth; SOURCES.len()],
}

#[derive(Params)]
pub struct Depth {
    #[id = "t47_d"]
    pub amount: FloatParam,
}

#[derive(Params)]
pub struct Morph {
    #[id = "t47_m"]
    pub amount: FloatParam,
}

#[derive(Params)]
pub struct Macro {
    #[id = "t47_macro"]
    pub amount: FloatParam,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct OrbitLocks {
    pub mouse_latch: bool,
    pub orbit_playback: bool,
}

#[derive(Params)]
pub struct Controls {
    // The two playback engines may have different snapshots after a patch
    // handoff. Each independently observes the same live parameter edits.
    instance: u64,
    live_revision: Arc<AtomicU64>,
    // Editor audition only. Never serialized, automated.
    solo: std::sync::atomic::AtomicUsize,
    // The editor publishes the revision last, after the host parameter gestures.
    pub patch_load: RwLock<Option<i32>>,
    #[id = "t47_patch-revision"]
    pub patch_revision: IntParam,
    #[persist = "t47_keep-patch-tails"]
    pub keep_patch_tails: RwLock<bool>,
    #[persist = "t47_orbit-locks"]
    pub orbit_locks: RwLock<OrbitLocks>,
    #[persist = "t47_orbit-latch"]
    pub orbit_latch: RwLock<bool>,
    // Instance-level performance choice. The loaded patch keeps its own mode.
    #[persist = "t47_voicing"]
    pub mode_override: RwLock<Option<crate::performance::Mode>>,
    #[persist = "t47_editor"]
    pub editor: Arc<ViziaState>,
    #[persist = "t48_scenes"]
    pub bank: RwLock<Bank>,
    #[persist = "t47_performance"]
    pub setup: RwLock<crate::performance::Setup>,
    #[persist = "t47_source-library"]
    pub library: RwLock<crate::assets::Library>,
    // A bank-only change (for example a rename) also needs a host gesture.
    #[id = "t47_edit"]
    pub edited: BoolParam,
    #[id = "t47_cue"]
    pub cue: IntParam,
    #[id = "t47_fade"]
    pub fade: FloatParam,
    #[nested(array, group = "Gravity")]
    pub morph: [Morph; SLOTS.len()],
    #[nested(array, group = "Live")]
    pub live: Box<[Destination]>,
    #[nested(array, group = "Scene routing")]
    pub connections: Box<[SceneRoute]>,
    #[persist = "t48_modulators"]
    pub design: RwLock<crate::modulation::Design>,
    #[nested(array, group = "Macros")]
    pub macros: [Macro; 4],
}

const UNIT: FloatRange = FloatRange::Linear { min: 0., max: 1. };
const PATCH_REVISION_MAX: i32 = 65_535;

impl Default for Controls {
    fn default() -> Self {
        let initial = crate::program::Program::shipped(0);
        static NEXT_INSTANCE: AtomicU64 = AtomicU64::new(0);
        let live_revision = Arc::new(AtomicU64::new(0));
        let edited = {
            let revision = live_revision.clone();
            Arc::new(move |_: f32| {
                revision.fetch_add(1, Ordering::Release);
            })
        };
        let bank = *initial.bank;
        let base = initial.live;
        let percent = || Arc::new(|v: f32| format!("{:.1}%", v * 100.));
        Self {
            instance: NEXT_INSTANCE.fetch_add(1, Ordering::Relaxed),
            live_revision,
            solo: Default::default(),
            patch_load: RwLock::default(),
            patch_revision: IntParam::new(
                "Patch revision",
                0,
                IntRange::Linear {
                    min: 0,
                    max: PATCH_REVISION_MAX,
                },
            )
            .hide(),
            keep_patch_tails: RwLock::new(true),
            orbit_locks: RwLock::new(OrbitLocks::default()),
            orbit_latch: RwLock::new(false),
            mode_override: RwLock::new(None),
            editor: ViziaState::new_screen_sized("Tableau", || {
                (crate::ui::SIZE.0 as u32, crate::ui::SIZE.1 as u32)
            }),
            bank: RwLock::new(bank),
            setup: RwLock::new(initial.setup),
            library: RwLock::default(),
            edited: BoolParam::new("Scene revision", false).hide(),
            cue: IntParam::new(
                "Cue",
                LIVE as i32,
                IntRange::Linear {
                    min: 0,
                    max: (FIRST + SLOTS.len() - 1) as i32,
                },
            )
            .with_value_to_string(Arc::new(|i| match i as usize {
                LIVE => "Live".into(),
                slot => SLOTS[slot - FIRST].into(),
            })),
            fade: FloatParam::new("Jump Speed", 0.16, UNIT)
                .with_value_to_string(Arc::new(fade_label)),
            morph: array::from_fn(|i| Morph {
                amount: FloatParam::new(format!("Gravity {}", SLOTS[i]), 0., UNIT)
                    .with_value_to_string(percent()),
            }),
            connections: (0..CONNECTIONS).map(SceneRoute::new).collect(),
            design: RwLock::new(*initial.design),
            macros: array::from_fn(|i| Macro {
                amount: FloatParam::new(SOURCES[9 + i], 0., UNIT).with_value_to_string(percent()),
            }),
            live: DESTINATIONS
                .into_iter()
                .map(|i| Destination {
                    knob: FloatParam::new(NAMES[i], base.knobs[i], UNIT)
                        .with_callback(edited.clone())
                        .with_value_to_string(Arc::new(move |v| readout(i, v))),
                    routes: array::from_fn(|s| Depth {
                        amount: FloatParam::new(
                            format!("{} to {}", SOURCES[s], NAMES[i]),
                            base.depth[s][i],
                            FloatRange::Linear { min: -1., max: 1. },
                        )
                        .with_callback(edited.clone())
                        .with_value_to_string(percent()),
                    }),
                })
                .collect(),
        }
    }
}

impl Controls {
    pub fn next_patch_revision(&self, previous: i32) -> i32 {
        previous % PATCH_REVISION_MAX + 1
    }

    pub fn solo(&self) -> Option<usize> {
        self.solo
            .load(std::sync::atomic::Ordering::Relaxed)
            .checked_sub(1)
    }
    // A host preset restore can replace the bank while the editor is open.
    pub fn solo_in(&self, bank: &Bank) -> Option<usize> {
        let i = self.solo()?;
        if bank.slots[i].is_some() {
            return Some(i);
        }
        use std::sync::atomic::Ordering::Relaxed;
        let _ = self.solo.compare_exchange(i + 1, 0, Relaxed, Relaxed);
        None
    }
    pub fn set_solo(&self, slot: Option<usize>) {
        self.solo.store(
            slot.filter(|&i| i < SLOTS.len()).map_or(0, |i| i + 1),
            std::sync::atomic::Ordering::Relaxed,
        );
    }
    pub fn working_into(&self, out: &mut Patch) {
        for (&i, param) in DESTINATIONS.iter().zip(&self.live) {
            out.knobs[i] = param.knob.value();
            for (depth, route) in out.depth.iter_mut().zip(&param.routes) {
                depth[i] = route.amount.value();
            }
        }
    }
    pub fn working(&self) -> Patch {
        let mut patch = Patch::default();
        self.working_into(&mut patch);
        patch
    }
    pub fn weights(&self) -> crate::morph::Weights {
        array::from_fn(|i| self.morph[i].amount.value())
    }
    pub fn scene_weights(
        &self,
        bank: &Bank,
        patch: &Patch,
        phase: f32,
        note: u8,
    ) -> crate::morph::Weights {
        let enabled = array::from_fn(|i| bank.slots[i].is_some());
        let mut weights = array::from_fn(|i| {
            if enabled[i] {
                self.morph[i].amount.value()
            } else {
                0.
            }
        });
        self.design
            .read()
            .pad
            .apply(&mut weights, enabled, &patch.knobs, phase, note);
        weights
    }

    pub fn sound_at(&self, bank: &Bank, cue: usize, phase: f32, note: u8) -> Patch {
        if let Some(i) = self.solo_in(bank) {
            return *bank.scene(i).unwrap();
        }
        let live = self.working();
        bank.resolve(&live, cue, self.scene_weights(bank, &live, phase, note))
    }
}

#[derive(Params)]
pub struct SceneRoute {
    #[id = "t47_md"]
    pub depth: FloatParam,
    #[id = "t47_mb"]
    pub bypass: BoolParam,
    #[id = "t47_mp"]
    pub bipolar: BoolParam,
    #[id = "t47_mn"]
    pub per_note: BoolParam,
}

impl SceneRoute {
    fn new(index: usize) -> Self {
        let (source, slot) = pair(index);
        let name = format!("{} to Gravity {}", SOURCES[source], slot + 1);
        Self {
            depth: FloatParam::new(&name, 0., FloatRange::Linear { min: -1., max: 1. })
                .with_value_to_string(Arc::new(|v| format!("{:+.1}%", v * 100.))),
            bypass: BoolParam::new(format!("{name} bypass"), false),
            bipolar: BoolParam::new(format!("{name} bipolar"), Route::initial(source).bipolar),
            per_note: BoolParam::new(format!("{name} per note"), false),
        }
    }
    pub fn value(&self) -> Route {
        Route {
            depth: self.depth.value(),
            bypass: self.bypass.value(),
            bipolar: self.bipolar.value(),
            per_note: self.per_note.value(),
        }
    }
}

impl Controls {
    pub fn scene_route(&self, s: usize, i: usize, preview: Option<Preview>) -> Route {
        let mut route = self.connections[connection(s, i)].value();
        if let Some(Preview::Scene(_, _, amount)) =
            preview.filter(|v| matches!(v,Preview::Scene(src,slot,_) if (*src,*slot)==(s,i)))
        {
            route.bypass = false;
            if let Some(depth) = amount {
                route.depth = depth;
            } else if route.depth == 0. {
                route.depth = scene_drop(self.morph[i].amount.value());
            }
        }
        route
    }

    pub fn routes(&self, preview: Option<Preview>) -> [Route; CONNECTIONS] {
        array::from_fn(|k| self.scene_route(pair(k).0, pair(k).1, preview))
    }

    pub fn playing_mode(&self) -> crate::performance::Mode {
        let mode = *self.mode_override.read();
        mode.unwrap_or_else(|| self.setup.read().mode)
    }

    #[inline(never)]
    pub fn update_engine(&self, synth: &mut crate::engine::Engine, preview: Option<Preview>) {
        if let (Some(setup), Some(mode)) = (self.setup.try_read(), self.mode_override.try_read()) {
            let mut performance = setup.performance();
            performance.mode = mode.unwrap_or(setup.mode);
            synth.set_performance(performance);
        }
        if let Some(design) = self.design.try_read() {
            synth.settings.design = *design;
            if let Some(Preview::Sound(s, key, _)) = preview {
                *synth.settings.design.modifiers.get_mut(s, key) &= !crate::modulation::MUTE;
            }
        }
        synth.settings.macros = array::from_fn(|i| self.macros[i].amount.value());
        let mut weights = self.weights();
        for (n, &id) in synth
            .settings
            .macros
            .iter_mut()
            .chain(&mut weights)
            .zip(&synth.settings.design.midi)
        {
            if let Some(x) = synth
                .cc_values
                .get(id.wrapping_sub(1) as usize)
                .copied()
                .flatten()
            {
                *n = x;
            }
        }
        if let Some(bank) = self.bank.try_read() {
            if let Some(i) = self.solo_in(&bank) {
                synth.isolate(&bank, i);
                synth.preview = preview.filter(|p| matches!(p, Preview::Sound(..)));
                return;
            }
            let cue = self.cue.value() as usize;
            // Read the generation before copying. A concurrent edit will
            // then always be seen on this update or on the following one.
            let revision = (self.instance, self.live_revision.load(Ordering::Acquire));
            if let Some(live) = synth.live_update(revision) {
                self.working_into(live);
            }
            synth.configure_live(&bank, cue, self.fade.value(), weights, self.routes(preview));
        }
        synth.preview = preview;
    }
}

// The solo editor reads the same structural snapshot as the audio engine.
// A solo edit detaches the scene from shared assets on first use.
impl Controls {
    pub fn view_design(&self) -> crate::modulation::Design {
        let mut d = *self.design.read();
        if let Some(i) = self.solo() {
            if let Some(t) = self.library.read().snapshot(FIRST + i) {
                t.apply(&mut d);
            }
        }
        d
    }
    pub fn view_library(&self) -> crate::assets::Library {
        let mut lib = self.library.read().clone();
        let cue = self.solo().map_or(self.cue.value() as usize, |i| FIRST + i);
        if let Some(t) = lib.snapshot(cue) {
            let clips = t.clips.clone();
            lib.tables = t.tables.clone();
            lib.clips = clips;
        }
        lib
    }
    fn snapshot_mut(
        &self,
    ) -> Option<parking_lot::MappedRwLockWriteGuard<'_, crate::assets::Timbre>> {
        let slot = self.solo()?;
        let design = self.design.read();
        let mut lib = self.library.write();
        if lib.snapshots[slot].is_none() {
            lib.store(slot, &design);
        }
        Some(parking_lot::RwLockWriteGuard::map(lib, |lib| {
            Arc::make_mut(lib.snapshots[slot].as_mut().unwrap())
        }))
    }
    pub fn edit_curve(
        &self,
        j: usize,
    ) -> parking_lot::MappedRwLockWriteGuard<'_, crate::modulation::Lfo> {
        if let Some(t) = self.snapshot_mut() {
            parking_lot::MappedRwLockWriteGuard::map(t, |t| {
                if j < 2 {
                    &mut t.lfos[j]
                } else {
                    &mut t.curves.shapes[j - 2]
                }
            })
        } else {
            parking_lot::RwLockWriteGuard::map(self.design.write(), |d| d.curve_mut(j))
        }
    }
    pub fn edit_curves(
        &self,
    ) -> parking_lot::MappedRwLockWriteGuard<'_, crate::modulation::Curves> {
        if let Some(t) = self.snapshot_mut() {
            parking_lot::MappedRwLockWriteGuard::map(t, |t| &mut t.curves)
        } else {
            parking_lot::RwLockWriteGuard::map(self.design.write(), |d| &mut d.curves)
        }
    }
    pub fn edit_offsets(&self) -> parking_lot::MappedRwLockWriteGuard<'_, crate::unison::Offsets> {
        if let Some(t) = self.snapshot_mut() {
            parking_lot::MappedRwLockWriteGuard::map(t, |t| &mut t.offsets)
        } else {
            parking_lot::RwLockWriteGuard::map(self.design.write(), |d| &mut d.offsets)
        }
    }
    pub fn edit_order(&self) -> parking_lot::MappedRwLockWriteGuard<'_, crate::effects::Order> {
        if let Some(t) = self.snapshot_mut() {
            parking_lot::MappedRwLockWriteGuard::map(t, |t| &mut t.order)
        } else {
            parking_lot::RwLockWriteGuard::map(self.design.write(), |d| &mut d.order)
        }
    }
    pub fn edit_chorus_mode(
        &self,
    ) -> parking_lot::MappedRwLockWriteGuard<'_, crate::effects::ChorusMode> {
        if let Some(t) = self.snapshot_mut() {
            parking_lot::MappedRwLockWriteGuard::map(t, |t| &mut t.chorus_mode)
        } else {
            parking_lot::RwLockWriteGuard::map(self.design.write(), |d| &mut d.chorus_mode)
        }
    }
    pub fn edit_clip(
        &self,
        j: usize,
    ) -> parking_lot::MappedRwLockWriteGuard<'_, Option<Arc<crate::assets::Clip>>> {
        if let Some(t) = self.snapshot_mut() {
            parking_lot::MappedRwLockWriteGuard::map(t, |t| &mut t.clips[j])
        } else {
            parking_lot::RwLockWriteGuard::map(self.library.write(), |l| &mut l.clips[j])
        }
    }
    pub fn edit_table(
        &self,
        i: usize,
    ) -> parking_lot::MappedRwLockWriteGuard<'_, Option<Arc<crate::assets::Custom>>> {
        if let Some(t) = self.snapshot_mut() {
            parking_lot::MappedRwLockWriteGuard::map(t, |t| &mut t.tables[i])
        } else {
            parking_lot::RwLockWriteGuard::map(self.library.write(), |lib| &mut lib.tables[i])
        }
    }
    pub fn edit_body(
        &self,
    ) -> parking_lot::MappedRwLockWriteGuard<'_, Option<Arc<crate::studio::BodyProfile>>> {
        if let Some(t) = self.snapshot_mut() {
            parking_lot::MappedRwLockWriteGuard::map(t, |t| &mut t.body)
        } else {
            parking_lot::RwLockWriteGuard::map(self.library.write(), |lib| &mut lib.body)
        }
    }
}
