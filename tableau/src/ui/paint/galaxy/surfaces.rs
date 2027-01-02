//! One outstanding CPU job per editor. Only the canvas thread owns image IDs.
use super::{planet::Skin, terrain, *};
use crate::biosphere::{self, Biosphere, Traits};
use nih_plug_vizia::vizia::vg::{
    imgref::Img,
    rgb::{RGB8, RGBA8},
    ImageFlags, ImageId,
};
use std::{sync::mpsc, thread};

pub(super) const FRAMES: usize = 16;
const WIND: usize = 120;
const MAP: usize = 48;
const DETAIL: usize = 320;

#[derive(Clone, Copy, PartialEq)]
struct Profile {
    sound: Traits,
    family: Biosphere,
}

#[derive(Clone, Copy, PartialEq)]
enum Layer {
    Map,
    Detail,
    Clouds,
}

#[derive(Clone, Copy)]
struct Job {
    slot: usize,
    profile: Profile,
    layer: Layer,
}

enum Pixels {
    Surface(Vec<RGB8>, usize),
    Clouds(Vec<RGBA8>),
}

impl Job {
    fn render(self) -> Pixels {
        let t = self.profile.sound;
        let size = match self.layer {
            Layer::Map => MAP,
            Layer::Detail => DETAIL,
            Layer::Clouds => {
                let alpha = terrain::weather(t, WIND, FRAMES);
                return Pixels::Clouds(
                    alpha
                        .into_iter()
                        .map(|a| RGBA8::new(255, 255, 255, a))
                        .collect(),
                );
            }
        };
        Pixels::Surface(
            terrain::sphere(t, size, &[self.profile.family as usize]).remove(0),
            size,
        )
    }
}

struct Worker {
    submit: mpsc::Sender<Job>,
    done: mpsc::Receiver<(Job, Pixels)>,
    handle: thread::JoinHandle<()>,
}

impl Worker {
    fn start() -> std::io::Result<Self> {
        let (submit, jobs) = mpsc::channel::<Job>();
        let (results, done) = mpsc::channel();
        let handle = thread::Builder::new()
            .name("Tableau planets".into())
            .spawn(move || {
                while let Ok(job) = jobs.recv() {
                    if results.send((job, job.render())).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self {
            submit,
            done,
            handle,
        })
    }
}

#[derive(Default)]
struct Tile {
    profile: Option<Profile>,
    map: Option<ImageId>,
    detail: Option<ImageId>,
    clouds: Option<ImageId>,
}

impl Tile {
    fn update(&mut self, d: &mut Draw, next: Option<Profile>) {
        if self.profile == next {
            return;
        }
        if self.profile.map(|p| p.sound) != next.map(|p| p.sound) {
            if let Some(id) = self.clouds.take() {
                d.c.delete_image(id);
            }
        }
        for id in [self.map.take(), self.detail.take()].into_iter().flatten() {
            d.c.delete_image(id);
        }
        self.profile = next;
    }

    fn upload(&mut self, d: &mut Draw, job: Job, pixels: Pixels) {
        if self.profile != Some(job.profile) {
            return;
        }
        let flags = ImageFlags::GENERATE_MIPMAPS;
        let image = match pixels {
            Pixels::Surface(rgb, size) => {
                d.c.create_image(Img::new(rgb.as_slice(), size, size), flags)
            }
            Pixels::Clouds(rgba) => d.c.create_image(
                Img::new(rgba.as_slice(), WIND * FRAMES, WIND),
                ImageFlags::empty(),
            ),
        };
        let Ok(id) = image else { return };
        let dest = match job.layer {
            Layer::Map => &mut self.map,
            Layer::Detail => &mut self.detail,
            Layer::Clouds => &mut self.clouds,
        };
        if let Some(old) = dest.replace(id) {
            d.c.delete_image(old);
        }
    }

    fn skin(&self) -> Option<Skin> {
        let profile = self.profile?;
        Some(Skin {
            overview: self.map?,
            close: self.detail.unwrap_or(self.map?),
            traits: profile.sound,
            family: profile.family,
            weather: self.clouds,
        })
    }
}

#[derive(Default)]
pub(super) struct Surfaces {
    tiles: [Tile; SLOTS.len()],
    worker: Option<Worker>,
    pending: bool,
    last_check: Option<(Instant, i32)>,
}

impl Drop for Surfaces {
    fn drop(&mut self) {
        // A plug-in may be unloaded as soon as its last editor is closed.
        if let Some(w) = self.worker.take() {
            drop(w.submit);
            let _ = w.handle.join();
        }
    }
}

impl Surfaces {
    fn next_job(&self, focus: Option<usize>) -> Option<Job> {
        let job = |slot: usize, layer| {
            let tile = &self.tiles[slot];
            let profile = tile.profile?;
            let present = match layer {
                Layer::Map => tile.map,
                Layer::Detail => tile.detail,
                Layer::Clouds => tile.clouds,
            };
            present.is_none().then_some(Job {
                slot,
                profile,
                layer,
            })
        };
        (0..SLOTS.len())
            .find_map(|i| job(i, Layer::Map))
            .or_else(|| {
                let slot = focus?;
                job(slot, Layer::Detail).or_else(|| job(slot, Layer::Clouds))
            })
            .or_else(|| (0..SLOTS.len()).find_map(|i| job(i, Layer::Clouds)))
    }

    pub(super) fn update(
        &mut self,
        d: &mut Draw,
        bank: &Bank,
        controls: &crate::params::Controls,
        focus: Option<usize>,
        acoustic: Option<&[Option<crate::biosphere::AcousticMetrics>; SLOTS.len()]>,
    ) -> [Option<Skin>; SLOTS.len()] {
        let revision = controls.patch_revision.value();
        // Check for host restores and direct timbre edits even if no UI action ran.
        let refresh = self
            .last_check
            .is_none_or(|(when, r)| r != revision || when.elapsed().as_millis() >= 200);
        if refresh {
            self.last_check = Some((Instant::now(), revision));
            let design = controls.design.read();
            let lib = controls.library.read();
            for (i, tile) in self.tiles.iter_mut().enumerate() {
                let profile = bank.slots[i].as_ref().map(|scene| {
                    let base = biosphere::for_scene(scene, i, &design, &lib);
                    let sound = match acoustic.and_then(|arr| arr[i]) {
                        Some(metrics) => biosphere::apply_acoustic(base, metrics),
                        None => base,
                    };
                    Profile {
                        sound,
                        family: scene
                            .biosphere
                            .unwrap_or_else(|| biosphere::automatic(sound)),
                    }
                });
                tile.update(d, profile);
            }
        } else {
            for (tile, scene) in self.tiles.iter_mut().zip(&bank.slots) {
                let profile = scene.as_ref().and_then(|scene| {
                    let mut p = tile.profile?;
                    p.family = scene
                        .biosphere
                        .unwrap_or_else(|| biosphere::automatic(p.sound));
                    Some(p)
                });
                tile.update(d, profile);
            }
        }
        if let Some(worker) = &self.worker {
            if let Ok((job, pixels)) = worker.done.try_recv() {
                self.pending = false;
                self.tiles[job.slot].upload(d, job, pixels);
            }
        }
        if !self.pending {
            if let Some(job) = self.next_job(focus) {
                if self.worker.is_none() {
                    self.worker = Worker::start().ok();
                }
                if let Some(worker) = &self.worker {
                    self.pending = worker.submit.send(job).is_ok();
                }
            }
        }
        std::array::from_fn(|i| self.tiles[i].skin())
    }
}
