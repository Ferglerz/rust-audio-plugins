//! Analyze isolated panel copies on the editor thread. The reference keeps the
//! same volume and load, so the trace shows what the tone controls contribute.
use super::{Circuit, ClavinetModel, Graph, Pickup};
use pleasant_ui::graph::AxisMapping;
use realfft::RealFftPlanner;
use Circuit::*;

// Sample narrow notches in the switched ladders between screen pixels.
pub(super) const N: usize = 751;
type Curve = [f32; N];

#[derive(Default)]
pub(in crate::ui) struct Cache {
    planner: RealFftPlanner<f64>,
    panels: Vec<Entry>,
}

struct Entry {
    settings: Graph,
    reference: Option<Curve>,
    curve: Curve,
}

fn hz(graph: Graph, i: usize) -> f64 {
    graph.axis().position_to_value(i as f64 / (N - 1) as f64)
}

impl Cache {
    pub(super) fn response(&mut self, g: Graph) -> &Curve {
        let index = self
            .panels
            .iter()
            .position(|p| p.settings.circuit == g.circuit);
        if let Some(i) = index {
            if self.panels[i].settings == g {
                return &self.panels[i].curve;
            }
        }
        let panel = g.circuit;
        let rate = g.rate;
        let [a, b, c] = g.gains.map(f64::from);
        let mut reference = None;
        let curve = if matches!(panel, Mk8 | Vibanet) {
            let (coeffs, fs) = if panel == Mk8 {
                let settings = rhodes_mk8::panel::Controls {
                    low_db: (a - 0.5) * 30.,
                    mid_db: (b - 0.5) * 30.,
                    high_db: (c - 0.5) * 30.,
                    mid_hz: g.hz(1),
                    resonance: g.resonance,
                    ..Default::default()
                };
                (
                    rhodes_mk8::panel::Panel::resting_eq(
                        rate,
                        settings,
                        [g.ratios[0], g.ratios[2]],
                    ),
                    rate,
                )
            } else {
                let fs = rate * (88200. / rate).ceil();
                let steps = g.gains.map(|n| (4. * n).round() as i8 - 2);
                (
                    clavinet_d6::vibanet::Panel::equalizer(
                        fs,
                        steps,
                        [g.ratios[0], g.ratios[1], g.ratios[2]],
                    ),
                    fs,
                )
            };
            std::array::from_fn(|i| {
                let point = pleasant_dsp::filters::ResponsePoint::new(hz(g, i), fs);
                coeffs
                    .iter()
                    .map(|section| section.response_at(point))
                    .sum::<f64>() as f32
            })
        } else {
            let flat = g.reference();
            reference = index.and_then(|i| {
                let entry = &self.panels[i];
                entry
                    .reference
                    .filter(|_| entry.settings.reference() == flat)
            });
            if g == flat {
                [0.; N]
            } else {
                let baseline = reference.get_or_insert_with(|| self.panel_db(flat));
                let db = self.panel_db(g);
                std::array::from_fn(|i| db[i] - baseline[i])
            }
        };
        let entry = Entry {
            settings: g,
            reference,
            curve,
        };
        let i = if let Some(i) = index {
            self.panels[i] = entry;
            i
        } else {
            self.panels.push(entry);
            self.panels.len() - 1
        };
        &self.panels[i].curve
    }

    fn panel_db(&mut self, g: Graph) -> Curve {
        let [a, b, c] = g.gains.map(f64::from);
        let rate = g.rate;
        let volume = g.volume.max(0.001);
        let [lo, mid, hi, _] = g.ratios;
        let stage = rate * (176400. / rate).ceil().clamp(1., 8.);
        let reed = rate * (88200. / rate).ceil();
        match g.circuit {
            Grand(_) => {
                let fs = 4. * rate;
                let mut panel = if g.circuit == Grand(super::GrandModel::Cp80) {
                    cp80::panel::Panel::new(fs)
                } else {
                    cp80::panel::Panel::cp70b(fs)
                };
                panel.set(cp80::panel::Controls {
                    bass: a,
                    middle: b,
                    treble: c,
                    brilliance: g.brilliance,
                    ..Default::default()
                });
                panel.set_eq_ratios([lo, mid, hi]);
                self.measure(g, fs, |x| panel.tick(x, 0.))
            }
            Jordan => {
                let mut panel = stage73::period_panel::Jordan::new(stage);
                panel.set(volume, a, b);
                panel.set_eq_ratios([lo, mid]);
                self.measure(g, stage, |x| panel.tick(x))
            }
            Peterson => {
                let mut panel = stage73::peterson::PetersonPreamp::new(stage);
                panel.set(volume, a, b);
                panel.set_eq_ratios([lo, mid]);
                self.measure(g, stage, |x| panel.tick(x))
            }
            Early => {
                let mut panel = stage73::period_panel::EarlyPanel::new(stage);
                panel.set_loaded(volume, a, g.cable);
                panel.set_eq_ratios([lo]);
                self.measure(g, stage, |x| panel.tick(x))
            }
            Stage => {
                let mut panel = stage73::circuit::Panel::new(stage);
                panel.set_loaded(volume, a, g.cable);
                panel.set_eq_ratios([lo]);
                self.measure(g, stage, |x| panel.tick(x))
            }
            Passive => {
                use vintage_vibe_64::panel::{Controls, Panel};
                let mut panel = Panel::new(
                    rate,
                    Controls {
                        volume,
                        bass: a,
                        treble: b,
                    },
                );
                panel.set_eq_ratios([lo, mid]);
                self.measure(g, rate, |x| panel.tick(x).jack_v)
            }
            Stereo => {
                use vintage_vibe_64::stereo::{Controls, Panel};
                let mut panel = Panel::new(
                    rate,
                    Controls {
                        bass: a,
                        treble: b,
                        ..Default::default()
                    },
                );
                panel.set_eq_ratios([lo, mid]);
                self.measure(g, rate, |x| panel.tick(x).left_v)
            }
            Elepian => {
                use pianet_n::elepian::{Controls, Panel};
                let mut panel = Panel::new(reed, 1e6);
                panel.set(Controls {
                    volume,
                    tone: a,
                    ..Default::default()
                });
                panel.set_eq_ratios([lo]);
                self.measure(g, reed, |x| panel.step(x))
            }
            Valente => {
                use pianet_n::valente::{Controls, Panel};
                let mut panel = Panel::new(reed, 1e6);
                panel.set(Controls {
                    volume,
                    brilliance: a,
                });
                panel.set_eq_ratios([lo]);
                self.measure(g, reed, |x| panel.step(x))
            }
            Pianotron => {
                use pianet_n::claviset::{Controls, Instrument, Panel};
                let mut panel = Panel::new(Instrument::Pianotron, reed);
                panel.set(Controls {
                    tone: a,
                    ..Default::default()
                });
                panel.set_eq_ratios([lo]);
                self.measure(g, reed, |x| panel.step(x))
            }
            Registers => {
                use pianet_n::claviset::{Controls, Instrument, Panel, Register};
                let mut panel = Panel::new(Instrument::Claviset200, reed);
                panel.set(Controls {
                    register: Register::ALL[g.register],
                    ..Default::default()
                });
                panel.set_eq_ratios([lo]);
                self.measure(g, reed, |x| panel.step(x))
            }
            Tabs(_) | Duo if g.tabs == 0 => [0.; N],
            Tabs(board) => {
                use clavinet_d6::{
                    panel::{Board, Panel},
                    Pickups, Wiring,
                };
                let board = match board {
                    ClavinetModel::D6 => Board::D6,
                    ClavinetModel::E7 => Board::E7,
                };
                let mut panel = Panel::for_board(
                    board,
                    reed,
                    g.pickup.selector(),
                    Wiring::DaAdds,
                    g.tabs,
                    volume,
                );
                panel.set_eq_ratios(g.ratios);
                // Excite one connected coil so an opposed pair cannot cancel the probe.
                self.measure(g, reed, |x| {
                    panel.process(if g.pickup == Pickup::Bridge {
                        Pickups {
                            centre: 0.,
                            bridge: x,
                        }
                    } else {
                        Pickups {
                            centre: x,
                            bridge: 0.,
                        }
                    })
                })
            }
            Duo => {
                let controls = hohner_duo::Controls {
                    split: g.split,
                    pickup: g.pickup.selector(),
                    tones: g.tabs,
                    clavinet_volume: volume,
                    ..Default::default()
                };
                let mut panel = hohner_duo::circuit::Panel::new(reed, controls);
                panel.set_eq_ratios(g.ratios, controls);
                self.measure(g, reed, |x| {
                    if g.pickup == Pickup::Bridge {
                        panel.tick(0., x, 0.)[0]
                    } else {
                        panel.tick(x, 0., 0.)[0]
                    }
                })
            }
            Mk8 | Vibanet => unreachable!(),
        }
    }

    fn measure(&mut self, g: Graph, rate: f64, mut tick: impl FnMut(f64) -> f64) -> Curve {
        // At least 100 ms of the impulse, with a cosine tail to suppress
        // leakage from slow coupling capacitors. Interpolate in log magnitude.
        let n = ((rate / 10.).ceil() as usize).next_power_of_two();
        let fft = self.planner.plan_fft_forward(n);
        let mut input = fft.make_input_vec();
        input[0] = tick(1.);
        for sample in &mut input[1..] {
            *sample = tick(0.);
        }
        for (i, sample) in input[n / 2..].iter_mut().enumerate() {
            *sample *= 0.5 + 0.5 * (std::f64::consts::TAU * i as f64 / n as f64).cos();
        }
        let mut spectrum = fft.make_output_vec();
        fft.process(&mut input, &mut spectrum)
            .expect("matching real FFT buffers");
        let db = |i: usize| 10. * spectrum[i].norm_sqr().max(1e-36).log10();
        std::array::from_fn(|i| {
            let bin = hz(g, i) * n as f64 / rate;
            let j = bin as usize;
            (db(j) + (db(j + 1) - db(j)) * bin.fract()) as f32
        })
    }
}
