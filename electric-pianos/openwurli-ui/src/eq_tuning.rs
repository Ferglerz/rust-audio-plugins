//! The editor and audio thread use the same frequency bounds and ratios.
//! On component networks these are nominal anchors. The response also depends
//! on pot positions and loading by the other sections of the circuit.
use nih_plug::prelude::*;

#[derive(Params)]
pub struct Frequency {
    pub stock_hz: f64,
    #[id = "hz"]
    pub hz: FloatParam,
}

#[derive(Params)]
pub struct Bank<const N: usize> {
    #[nested(array)]
    pub bands: [Frequency; N],
}

impl<const N: usize> Bank<N> {
    fn new(name: &str, specs: [(&str, f32, f32, f32); N]) -> Self {
        Self {
            bands: specs.map(|(label, min, stock, max)| Frequency {
                stock_hz: stock.into(),
                hz: FloatParam::new(
                    format!("{name} {label} Frequency"),
                    stock,
                    FloatRange::Skewed {
                        min,
                        max,
                        factor: FloatRange::skew_factor(-1.5),
                    },
                )
                .with_unit(" Hz")
                .with_value_to_string(formatters::v2s_f32_rounded(1)),
            }),
        }
    }
    pub fn ratios(&self, enabled: bool) -> [f64; N] {
        std::array::from_fn(|i| self.bands[i].ratio(enabled))
    }
}
impl Frequency {
    pub fn ratio(&self, enabled: bool) -> f64 {
        if enabled {
            f64::from(self.hz.value()) / self.stock_hz
        } else {
            1.
        }
    }
}

#[derive(Params)]
pub struct Tuning {
    #[id = "override"]
    pub enabled: BoolParam,
    #[nested(id_prefix = "cp80")]
    pub cp80: Bank<3>,
    #[nested(id_prefix = "cp70b")]
    pub cp70b: Bank<3>,
    #[nested(id_prefix = "jordan")]
    pub jordan: Bank<2>,
    #[nested(id_prefix = "peterson")]
    pub peterson: Bank<2>,
    #[nested(id_prefix = "stage")]
    pub stage: Bank<1>,
    #[nested(id_prefix = "early")]
    pub early: Bank<1>,
    #[nested(id_prefix = "vv64")]
    pub vv64: Bank<2>,
    #[nested(id_prefix = "stereo")]
    pub stereo: Bank<2>,
    #[nested(id_prefix = "mk8")]
    pub mk8: Bank<2>,
    #[nested(id_prefix = "vibanet")]
    pub vibanet: Bank<3>,
    #[nested(id_prefix = "elepian")]
    pub elepian: Bank<1>,
    #[nested(id_prefix = "valente")]
    pub valente: Bank<1>,
    #[nested(id_prefix = "pianotron")]
    pub pianotron: Bank<1>,
    #[nested(id_prefix = "claviset")]
    pub claviset: Bank<9>,
    #[nested(id_prefix = "d6")]
    pub d6: Bank<4>,
    #[nested(id_prefix = "e7")]
    pub e7: Bank<4>,
    #[nested(id_prefix = "duo")]
    pub duo: Bank<4>,
}

impl Default for Tuning {
    fn default() -> Self {
        let bass = ("Bass", 35., 90., 240.);
        let high = ("Treble", 1800., 5000., 9500.);
        let grand = [
            ("Bass", 35., 80., 220.),
            ("Mid", 300., 650., 1600.),
            ("Treble", 2200., 6000., 9500.),
        ];
        let tabs = [
            ("Soft", 30., 53., 180.),
            ("Medium", 300., 1060., 1400.),
            ("Treble", 1650., 2400., 3500.),
            ("Brilliant", 4300., 6500., 9500.),
        ];
        let tone = [("Tone", 1000., 5000., 9500.)];
        Self {
            enabled: BoolParam::new("EQ Frequency Override", false),
            cp80: Bank::new("CP-80", grand),
            cp70b: Bank::new("CP-70B", grand),
            jordan: Bank::new("Jordan", [bass, high]),
            peterson: Bank::new("Peterson", [bass, high]),
            stage: Bank::new("Stage", [bass]),
            early: Bank::new("Early Stage", tone),
            vv64: Bank::new("VV64", [bass, high]),
            stereo: Bank::new(
                "StereoVibe",
                [("Bass", 50., 140., 400.), ("Treble", 800., 1800., 6000.)],
            ),
            mk8: Bank::new(
                "MK8",
                [("Low", 30., 75., 85.), ("High", 2400., 3000., 9000.)],
            ),
            vibanet: Bank::new(
                "Vibanet",
                [
                    ("Bass", 70., 280., 650.),
                    ("Mid", 850., 1830., 3300.),
                    ("Treble", 4000., 6100., 9500.),
                ],
            ),
            elepian: Bank::new("Elepian", tone),
            valente: Bank::new("Valente", [("Brilliance", 1000., 5000., 9500.)]),
            pianotron: Bank::new("Pianotron", tone),
            // Nominal shunt corners for the nine registers, in ToneTab order.
            // The bypass capacitor and the downstream divider also shape each curve.
            claviset: Bank::new(
                "Claviset",
                [
                    ("Bass", 160., 320., 640.),
                    ("Guitar", 330., 660., 1320.),
                    ("Tutti", 440., 880., 1760.),
                    ("Piano", 530., 1060., 2120.),
                    ("Harp", 650., 1290., 2580.),
                    ("Celesta", 950., 1900., 3800.),
                    ("Music Box", 1130., 2260., 4520.),
                    ("Metallophone", 1610., 3220., 6440.),
                    ("Xylophone", 2410., 4820., 9500.),
                ],
            ),
            d6: Bank::new("D6", tabs),
            e7: Bank::new("E7", tabs),
            duo: Bank::new("Duo", tabs),
        }
    }
}

impl crate::PianoHost {
    pub(super) fn sync_eq(&mut self) {
        use crate::{
            models::{ClavinetModel, Instrument},
            params::{GrandModel, PianoType},
        };
        let t = &self.params.eq;
        let on = t.enabled.value();
        match self.active {
            Instrument::Piano(PianoType::Grand) => {
                let bank = match self.params.grand_model.value() {
                    GrandModel::Cp80 => &t.cp80,
                    GrandModel::Cp70B => &t.cp70b,
                };
                self.grand.set_eq_ratios(bank.ratios(on));
            }
            Instrument::Piano(PianoType::Stage) => self.stage.set_eq_ratios(
                t.stage.ratios(on),
                t.early.ratios(on),
                t.jordan.ratios(on),
                t.peterson.ratios(on),
            ),
            Instrument::Claviset(which) => {
                let band = match which {
                    pianet_n::claviset::Instrument::Pianotron => &t.pianotron.bands[0],
                    pianet_n::claviset::Instrument::Claviset200 => {
                        &t.claviset.bands[self.params.claviset.register.value().to_index()]
                    }
                };
                self.clavisets[which as usize].set_eq_ratios([band.ratio(on)]);
            }
            Instrument::Clavinet(m) => {
                let bank = match m {
                    ClavinetModel::D6 => &t.d6,
                    ClavinetModel::E7 => &t.e7,
                };
                self.d6.set_eq_ratios(bank.ratios(on));
            }
            Instrument::Duo => self.duo.set_eq_ratios(t.duo.ratios(on)),
            Instrument::Mk8 => self.mk8.set_eq_ratios(t.mk8.ratios(on)),
            Instrument::Vibanet => self.vibanet.set_eq_ratios(t.vibanet.ratios(on)),
            Instrument::StereoVibe => self.stereovibe.set_eq_ratios(t.stereo.ratios(on)),
            Instrument::Vv64 => self.vv64.set_eq_ratios(t.vv64.ratios(on)),
            Instrument::Elepian => self.elepian.set_eq_ratios(t.elepian.ratios(on)),
            Instrument::Valente => self.valente.set_eq_ratios(t.valente.ratios(on)),
            _ => {}
        }
    }
}
