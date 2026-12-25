//! Files and FFTs stay on the editor / state-loading side of the plugin.
//! The audio callback only reads the published tables and PCM.
use crate::waves::{self, Tables, Wave, FRAMES, LEN};
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::Arc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Kind {
    #[default]
    Table,
    Sine,
    Saw,
    Pulse,
    Triangle,
    Noise,
    Organ,
    Fm,
    Sample,
    Granular,
    Additive,
    Resynthesis,
    Dsf,
    LiveIn,
    LiveCloud,
}
impl Kind {
    pub const ALL: [Self; 15] = [
        Self::Table,
        Self::Sine,
        Self::Saw,
        Self::Pulse,
        Self::Triangle,
        Self::Noise,
        Self::Organ,
        Self::Fm,
        Self::Sample,
        Self::Granular,
        Self::Additive,
        Self::Resynthesis,
        Self::Dsf,
        Self::LiveIn,
        Self::LiveCloud,
    ];
    pub fn label(self) -> &'static str {
        crate::studio::ENGINES[self as usize]
    }
    pub fn cyclic(self) -> bool {
        !matches!(
            self,
            Self::Sample
                | Self::Granular
                | Self::Additive
                | Self::Resynthesis
                | Self::LiveIn
                | Self::LiveCloud
        )
    }
    pub fn player(self) -> bool {
        matches!(self, Self::Sample | Self::Granular)
    }
    pub fn file(self) -> bool {
        self.player() || self == Self::Resynthesis
    }
    pub fn live(self) -> bool {
        matches!(self, Self::LiveIn | Self::LiveCloud)
    }
}
pub type Clips = [Option<Arc<Clip>>; 3];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OscRate {
    Single,
    #[default]
    Double,
    Quad,
}
impl OscRate {
    pub const ALL: [Self; 3] = [Self::Single, Self::Double, Self::Quad];
    pub const LABELS: [&'static str; 3] = ["1×", "2×", "4×"];
    pub fn scale(self) -> f32 {
        match self {
            Self::Single => 2.,
            Self::Double => 1.,
            Self::Quad => 0.5,
        }
    }
}

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(try_from = "LibraryData", into = "LibraryData")]
pub struct Library {
    pub capture: bool,
    pub snapshots: [Option<Arc<Timbre>>; 7],
    pub tables: [Option<Arc<Custom>>; 3],
    pub engines: [Kind; 3],
    pub rates: [OscRate; 3],
    #[serde(default)]
    pub input_bus: [u8; 3],
    pub clips: Clips,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Drawing {
    pub name: String,
    pub cycles: Vec<Vec<f32>>,
    pub transform: crate::spectrum::Transform,
}

#[derive(Serialize, Deserialize)]
#[serde(try_from = "Drawing")]
pub struct Custom {
    #[serde(flatten)]
    pub drawing: Drawing,
    #[serde(skip)]
    pub tables: Tables,
}
impl TryFrom<Drawing> for Custom {
    type Error = &'static str;
    fn try_from(drawing: Drawing) -> Result<Self, Self::Error> {
        if !(2..=60).contains(&drawing.cycles.len())
            || drawing
                .cycles
                .iter()
                .any(|c| c.len() != LEN || c.iter().any(|x| !x.is_finite() || x.abs() > 2.))
        {
            return Err("Invalid wavetable");
        }
        let tables = Tables::from_cycles(&drawing.cycles, drawing.transform);
        Ok(Self { drawing, tables })
    }
}
impl Drawing {
    pub fn factory(bank: usize) -> Self {
        Self {
            name: "Drawn".to_owned(),
            transform: Default::default(),
            cycles: (0..FRAMES)
                .map(|i| waves::tables().cycle(bank, i).to_vec())
                .collect(),
        }
    }
    pub fn from_clip(clip: &Clip, period: usize) -> Self {
        let len = clip.pcm.len();
        let width = if period == 0 { len } else { period.min(len) };
        let count = len / width;
        let frames = (count / 5).clamp(1, 12) * 5;
        let cycles = (0..frames)
            .map(|i| {
                let start = (i * (count - 1) + (frames - 1) / 2) / (frames - 1) * width;
                let read = |j: usize| {
                    let [a, b] = clip.pcm[start + j % width];
                    (a as f32 + b as f32) / 65536.
                };
                (0..LEN)
                    .map(|j| {
                        let x = j as f32 * width as f32 / LEN as f32;
                        let a = read(x as usize);
                        a + (read(x as usize + 1) - a) * x.fract()
                    })
                    .collect()
            })
            .collect();
        Self {
            name: clip.name.clone(),
            transform: Default::default(),
            cycles,
        }
    }
    pub fn stroke(&mut self, frame: usize, from: (usize, f32), to: (usize, f32)) {
        let (a, b) = if from.0 <= to.0 {
            (from, to)
        } else {
            (to, from)
        };
        let row = &mut self.cycles[frame];
        if a.0 == b.0 {
            row[a.0] = to.1;
            return;
        }
        for (i, sample) in row[a.0..=b.0].iter_mut().enumerate() {
            *sample = a.1 + (b.1 - a.1) * i as f32 / (b.0 - a.0) as f32;
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(try_from = "RawClip")]
pub struct Clip {
    #[serde(skip)]
    pub analysis: crate::studio::Analysis,
    pub name: String,
    pub rate: u32,
    pub pcm: Vec<[i16; 2]>,
}
#[derive(Deserialize)]
struct RawClip {
    name: String,
    rate: u32,
    pcm: Vec<[i16; 2]>,
}
impl TryFrom<RawClip> for Clip {
    type Error = &'static str;
    fn try_from(c: RawClip) -> Result<Self, Self::Error> {
        if !(2..=1_200_000).contains(&c.pcm.len()) || !(8000..=192000).contains(&c.rate) {
            return Err("Invalid sample");
        }
        Ok(Self {
            name: c.name,
            rate: c.rate,
            analysis: crate::studio::Analysis::new(&c.pcm, c.rate),
            pcm: c.pcm,
        })
    }
}
impl Clip {
    pub fn strike() -> Self {
        let rate = 48000;
        let pcm = (0..48000)
            .map(|i| {
                let t = i as f32 / rate as f32;
                let a = std::f32::consts::TAU * 261.6256 * t;
                let x = ((t * 1300.).min(1.)
                    * (-t * 6.).exp()
                    * (18000. * a.sin()
                        + 8500. * (2.01 * a).sin()
                        + 5200. * (4.07 * a).sin() * (-t * 24.).exp()))
                    as i16;
                [x, x]
            })
            .collect();
        Self::try_from(RawClip {
            name: "Copper strike.wav".into(),
            pcm,
            rate,
        })
        .unwrap()
    }

    pub fn read(path: &Path) -> Result<Self, &'static str> {
        let mut reader = hound::WavReader::open(path).map_err(|_| "Cannot read WAV")?;
        let spec = reader.spec();
        if !(1..=2).contains(&spec.channels) || !(8000..=192000).contains(&spec.sample_rate) {
            return Err("Use mono or stereo WAV, 8–192 kHz");
        }
        let frames = reader.duration() as usize;
        if !(2..=1_200_000).contains(&frames) {
            return Err("WAV must have 2–1,200,000 frames");
        }
        let mut pcm = Vec::with_capacity(frames);
        let mut decode=|samples:&mut dyn Iterator<Item=Result<f32,hound::Error>>|->Result<(),&'static str>{
            let mut next=||{
                let v=samples.next().and_then(Result::ok).filter(|v|v.is_finite()).ok_or("Invalid WAV samples")?;
                Ok::<i16,&'static str>((v*32768.).round() as i16)
            };
            for _ in 0..frames {
                let l=next()?;
                let r=if spec.channels==2 {next()?}else{l};
                pcm.push([l,r]);
            }
            Ok(())
        };
        match spec.sample_format {
            hound::SampleFormat::Float => decode(&mut reader.samples::<f32>())?,
            hound::SampleFormat::Int => {
                let scale = 2f32.powi(1 - spec.bits_per_sample as i32);
                decode(&mut reader.samples::<i32>().map(|v| v.map(|x| x as f32 * scale)))?;
            }
        }
        Ok(Self {
            name: path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            analysis: crate::studio::Analysis::new(&pcm, spec.sample_rate),
            rate: spec.sample_rate,
            pcm,
        })
    }
}

impl Library {
    pub fn table<'a>(&'a self, factory: &'a Tables, osc: usize) -> (&'a Tables, usize) {
        self.tables[osc]
            .as_ref()
            .map_or((factory, osc), |t| (&t.tables, 0))
    }
    pub fn preview(&self, osc: usize, position: f32, phase: f32, spectral: f32, warp: f32) -> f32 {
        let (t, bank) = self.table(waves::tables(), osc);
        Wave::new(0, position, 150., 48000.)
            .in_bank(bank, t)
            .warped(t, phase, spectral, warp)
    }
}

// Clip indices are local to each instrument. The runtime only sees shared, immutable buffers.
#[derive(Serialize, Deserialize)]
struct LibraryData {
    capture: bool,
    engines: [Kind; 3],
    #[serde(default)]
    rates: [OscRate; 3],
    #[serde(default)]
    input_bus: [u8; 3],
    tables: [Option<Arc<Custom>>; 3],
    snapshots: [Option<Arc<Timbre>>; 7],
    pool: Vec<Arc<Clip>>,
    files: [[Option<usize>; 3]; 8],
}
impl From<Library> for LibraryData {
    fn from(l: Library) -> Self {
        let mut pool: Vec<Arc<Clip>> = vec![];
        let files = std::array::from_fn(|idx| {
            let clips = if idx == 0 {
                Some(&l.clips)
            } else {
                l.snapshots[idx - 1].as_ref().map(|s| &s.clips)
            };
            std::array::from_fn(|j| {
                let c = clips?[j].as_ref()?;
                if let Some(i) = pool.iter().position(|v| {
                    Arc::ptr_eq(v, c) || (v.name == c.name && v.rate == c.rate && v.pcm == c.pcm)
                }) {
                    return Some(i);
                }
                pool.push(c.clone());
                Some(pool.len() - 1)
            })
        });
        Self {
            capture: l.capture,
            engines: l.engines,
            rates: l.rates,
            input_bus: l.input_bus,
            tables: l.tables,
            snapshots: l.snapshots,
            pool,
            files,
        }
    }
}
impl TryFrom<LibraryData> for Library {
    type Error = &'static str;
    fn try_from(mut d: LibraryData) -> Result<Self, Self::Error> {
        if d.pool.len() > 24
            || d.files
                .iter()
                .flatten()
                .flatten()
                .any(|&id| id >= d.pool.len())
        {
            return Err("Invalid sample bank");
        }
        d.snapshots[1 + crate::patch::SLOTS.len()..].fill(None);
        let files = |i: usize| d.files[i].map(|id| id.map(|id| d.pool[id].clone()));
        for (i, t) in d.snapshots.iter_mut().enumerate() {
            if let Some(s) = t {
                let snapshot = Arc::make_mut(s);
                snapshot.clips = files(i + 1);
                // Reuse identical published tables after a host round-trip.
                for (copy, live) in snapshot.tables.iter_mut().zip(&d.tables) {
                    if let (Some(a), Some(b)) = (copy.as_ref(), live.as_ref()) {
                        if a.drawing == b.drawing {
                            *copy = Some(b.clone())
                        }
                    }
                }
            }
        }
        Ok(Self {
            capture: d.capture,
            engines: d.engines,
            rates: d.rates,
            input_bus: d.input_bus,
            tables: d.tables,
            snapshots: d.snapshots,
            clips: files(0),
        })
    }
}
impl Library {
    pub fn table_changes(&self) -> bool {
        self.capture
            && self.snapshots.iter().flatten().any(|s| {
                (0..3).any(|j| {
                    self.engines[j] == Kind::Table
                        && self.tables[j].as_ref().map(Arc::as_ptr)
                            != s.tables[j].as_ref().map(Arc::as_ptr)
                })
            })
    }
    pub fn valid(&self) -> bool {
        self.clips
            .iter()
            .chain(self.snapshots.iter().flatten().flat_map(|s| &s.clips))
            .flatten()
            .all(|c| (2..=1_200_000).contains(&c.pcm.len()) && (8000..=192000).contains(&c.rate))
    }
    pub fn clip_at(&self, j: usize, cue: usize) -> Option<&Clip> {
        self.snapshot(cue).map_or(&self.clips, |s| &s.clips)[j].as_deref()
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Timbre {
    #[serde(default)]
    pub offsets: crate::unison::Offsets,
    #[serde(skip)]
    pub clips: Clips,
    pub tables: [Option<Arc<Custom>>; 3],
    pub lfos: [crate::modulation::Lfo; 2],
    pub curves: crate::modulation::Curves,
    pub order: crate::effects::Order,
}
impl Timbre {
    pub fn apply(&self, d: &mut crate::modulation::Design) {
        d.offsets = self.offsets;
        d.lfos = self.lfos;
        d.curves = self.curves;
        d.order = self.order;
    }
}
impl Library {
    pub fn store(&mut self, i: usize, d: &crate::modulation::Design) {
        self.snapshots[i] = self.capture.then(|| {
            Arc::new(Timbre {
                clips: self.clips.clone(),
                tables: self.tables.clone(),
                offsets: d.offsets,
                lfos: d.lfos,
                curves: d.curves,
                order: d.order,
            })
        });
    }
    pub fn snapshot(&self, cue: usize) -> Option<&Timbre> {
        if !self.capture || cue == 0 {
            return None;
        }
        self.snapshots
            .get(cue - 1)?
            .as_deref()
            .or(self.snapshots[0].as_deref())
    }
    pub fn table_at<'a>(
        &'a self,
        factory: &'a Tables,
        osc: usize,
        cue: usize,
    ) -> (&'a Tables, usize) {
        if let Some(t) = self.snapshot(cue) {
            t.tables[osc]
                .as_ref()
                .map_or((factory, osc), |t| (&t.tables, 0))
        } else {
            self.table(factory, osc)
        }
    }
}
