//! Files and FFTs stay on the editor / state-loading side of the plugin.
//! The audio callback only reads the published tables and PCM.
use crate::waves::{self, Tables, Wave, FRAMES, LEN};
use serde::{Deserialize, Serialize};
use std::{path::Path, sync::Arc};

/// Audio engine identities. Waveform corners belong to the patch, not the library.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Kind {
    #[default]
    Table,
    Basic,
    Noise,
    Sample,
    Additive,
    Resynthesis,
    Dsf,
    LiveIn,
    LiveCloud,
}

/// Spectral color for the Noise oscillator engine.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum NoiseColor {
    #[default]
    White,
    Pink,
    Brown,
    Crackle,
}

impl NoiseColor {
    pub const ALL: [Self; 4] = [Self::White, Self::Pink, Self::Brown, Self::Crackle];
    pub const LABELS: [&'static str; 4] = ["White", "Pink", "Brown", "Crackle"];

    pub fn label(self) -> &'static str {
        Self::LABELS[self as usize]
    }
}

/// Engine chooser commands, also used to author factory sounds. Only Kind
/// is serialized. Sine, Saw, Pulse and Triangle set the two Basic axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Table,
    Sine,
    Saw,
    Pulse,
    Triangle,
    Noise,
    Sample,
    Additive,
    Resynthesis,
    Dsf,
    LiveIn,
    LiveCloud,
    Basic,
}
impl Source {
    pub const ALL: [Self; 13] = [
        Self::Table,
        Self::Sine,
        Self::Saw,
        Self::Pulse,
        Self::Triangle,
        Self::Noise,
        Self::Sample,
        Self::Additive,
        Self::Resynthesis,
        Self::Dsf,
        Self::LiveIn,
        Self::LiveCloud,
        Self::Basic,
    ];
    pub fn label(self) -> &'static str {
        crate::studio::ENGINES[self as usize]
    }
    pub fn xy(self) -> Option<[f32; 2]> {
        Some(match self {
            Self::Sine => [0., 0.],
            Self::Triangle => [1., 0.],
            Self::Saw => [0., 1.],
            Self::Pulse => [1., 1.],
            _ => return None,
        })
    }
    pub fn kind(self) -> Kind {
        match self {
            Self::Sine | Self::Triangle | Self::Saw | Self::Pulse | Self::Basic => Kind::Basic,
            Self::Table => Kind::Table,
            Self::Noise => Kind::Noise,
            Self::Sample => Kind::Sample,
            Self::Additive => Kind::Additive,
            Self::Resynthesis => Kind::Resynthesis,
            Self::Dsf => Kind::Dsf,
            Self::LiveIn => Kind::LiveIn,
            Self::LiveCloud => Kind::LiveCloud,
        }
    }
}
impl Kind {
    #[cfg(test)]
    pub const ALL: [Self; 9] = [
        Self::Table,
        Self::Basic,
        Self::Noise,
        Self::Sample,
        Self::Additive,
        Self::Resynthesis,
        Self::Dsf,
        Self::LiveIn,
        Self::LiveCloud,
    ];
    pub fn source(self, j: usize, k: &[f32; crate::patch::N]) -> Source {
        use crate::patch::{WAVE_X, WAVE_Y};
        if self == Self::Basic {
            let xy = [k[WAVE_X[j]], k[WAVE_Y[j]]];
            for corner in [Source::Sine, Source::Triangle, Source::Saw, Source::Pulse] {
                if corner.xy() == Some(xy) {
                    return corner;
                }
            }
        }
        self.command()
    }
    fn command(self) -> Source {
        Source::ALL
            .into_iter()
            .find(|s| s.kind() == self && s.xy().is_none())
            .unwrap()
    }
    pub fn label(self) -> &'static str {
        self.command().label()
    }
    pub fn cyclic(self) -> bool {
        !matches!(
            self,
            Self::Sample | Self::Additive | Self::Resynthesis | Self::LiveIn | Self::LiveCloud
        )
    }
    pub fn supports_symmetry(self) -> bool {
        self.cyclic() && self != Self::Noise
    }
    pub fn player(self) -> bool {
        self == Self::Sample
    }
    pub fn file(self) -> bool {
        self.player() || self == Self::Resynthesis
    }
    /// Input clips, analyzed spectra and the live ring play at 1× on C4.
    pub fn native_c4(self) -> bool {
        self.file() || self == Self::LiveCloud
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
    pub snapshots: [Option<Arc<Timbre>>; crate::patch::SLOTS.len()],
    pub tables: [Option<Arc<Custom>>; 3],
    pub engines: [Kind; 3],
    pub rates: [OscRate; 3],
    pub bypass: [bool; 3],
    #[serde(default)]
    pub input_bus: [u8; 3],
    #[serde(default)]
    pub noise_color: [NoiseColor; 3],
    pub clips: Clips,
}

impl Library {
    pub fn set_source(&mut self, k: &mut [f32; crate::patch::N], j: usize, source: Source) {
        use crate::patch::{WAVE_X, WAVE_Y};
        self.engines[j] = source.kind();
        if let Some([x, y]) = source.xy() {
            k[WAVE_X[j]] = x;
            k[WAVE_Y[j]] = y;
        }
    }
    pub fn set_sources(&mut self, k: &mut [f32; crate::patch::N], sources: [Source; 3]) {
        for (j, source) in sources.into_iter().enumerate() {
            self.set_source(k, j, source);
        }
    }
    pub fn same_assets(&self, other: &Self) -> bool {
        fn same<T, const N: usize>(a: &[Option<Arc<T>>; N], b: &[Option<Arc<T>>; N]) -> bool {
            a.iter().zip(b).all(|(a, b)| match (a, b) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            })
        }
        self.engines == other.engines
            && self.rates == other.rates
            && self.bypass == other.bypass
            && self.input_bus == other.input_bus
            && self.noise_color == other.noise_color
            && same(&self.snapshots, &other.snapshots)
            && same(&self.tables, &other.tables)
            && same(&self.clips, &other.clips)
    }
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
    pub fn from_pcm(name: String, rate: u32, pcm: Vec<[i16; 2]>) -> Result<Self, &'static str> {
        Self::try_from(RawClip { name, rate, pcm })
    }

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
    engines: [Kind; 3],
    #[serde(default)]
    rates: [OscRate; 3],
    #[serde(default)]
    bypass: [bool; 3],
    #[serde(default)]
    input_bus: [u8; 3],
    #[serde(default)]
    noise_color: [NoiseColor; 3],
    tables: [Option<Arc<Custom>>; 3],
    snapshots: [Option<Arc<Timbre>>; crate::patch::SLOTS.len()],
    pool: Vec<Arc<Clip>>,
    files: [[Option<usize>; 3]; crate::patch::CUES],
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
            engines: l.engines,
            rates: l.rates,
            bypass: l.bypass,
            input_bus: l.input_bus,
            noise_color: l.noise_color,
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
        if d.pool.len() > 3 * crate::patch::CUES
            || d.files
                .iter()
                .flatten()
                .flatten()
                .any(|&id| id >= d.pool.len())
        {
            return Err("Invalid sample bank");
        }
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
            engines: d.engines,
            rates: d.rates,
            bypass: d.bypass,
            input_bus: d.input_bus,
            noise_color: d.noise_color,
            tables: d.tables,
            snapshots: d.snapshots,
            clips: files(0),
        })
    }
}
impl Library {
    pub fn table_changes(&self) -> bool {
        self.snapshots.iter().flatten().any(|s| {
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
    pub fn generate_spectral_pad(
        &mut self,
        osc: usize,
        name: impl Into<String>,
        source: crate::spectral_pad::PadSource<'_>,
        config: &crate::spectral_pad::PadConfig,
    ) -> Result<(), &'static str> {
        let clip = crate::spectral_pad::generate_clip(name, source, config)?;
        self.clips[osc] = Some(Arc::new(clip));
        self.engines[osc] = Kind::Sample;
        Ok(())
    }
    pub fn spectral_pad_from_osc(
        &mut self,
        osc: usize,
        config: &crate::spectral_pad::PadConfig,
    ) -> Result<(), &'static str> {
        use crate::spectral_pad::{generate_clip, PadSource};
        let clip = if self.engines[osc].file() {
            let src = self.clips[osc]
                .as_deref()
                .ok_or("No recording loaded for spectral pad")?;
            generate_clip(
                format!("{} Pad", src.name),
                PadSource::Recording {
                    pcm: &src.pcm,
                    rate: src.rate,
                },
                config,
            )?
        } else if let Some(custom) = self.tables[osc].as_deref() {
            let cycle = custom
                .drawing
                .cycles
                .first()
                .ok_or("Wavetable has no frames")?;
            generate_clip(
                format!("{} Pad", custom.drawing.name),
                PadSource::Cycle(cycle),
                config,
            )?
        } else {
            let cycle = waves::tables().cycle(osc, 0);
            generate_clip("Spectral Pad", PadSource::Cycle(cycle), config)?
        };
        self.clips[osc] = Some(Arc::new(clip));
        self.engines[osc] = Kind::Sample;
        Ok(())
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
        self.snapshots[i] = Some(Arc::new(Timbre {
            clips: self.clips.clone(),
            tables: self.tables.clone(),
            offsets: d.offsets,
            lfos: d.lfos,
            curves: d.curves,
            order: d.order,
        }));
    }
    pub fn snapshot(&self, cue: usize) -> Option<&Timbre> {
        self.snapshots
            .get(cue.checked_sub(crate::patch::FIRST)?)?
            .as_deref()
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
