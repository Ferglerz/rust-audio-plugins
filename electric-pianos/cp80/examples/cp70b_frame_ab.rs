//! Compare the historical CP-70B and its current frame model at matched levels.
use cp80::engine::Engine;
use hound::{SampleFormat, WavSpec, WavWriter};
use std::{error::Error, path::PathBuf};

const RATE: u32 = 48_000;

#[derive(Clone, Copy)]
enum Event {
    On(u8, u8),
    Off(u8),
    Pedal(bool),
}
use Event::{Off, On, Pedal};

const HELD: &[(u32, Event)] = &[
    (200, On(40, 87)),
    (200, On(47, 81)),
    (200, On(52, 84)),
    (1000, Pedal(true)),
    (2600, Pedal(false)),
    (3100, Off(40)),
    (3100, Off(47)),
    (3100, Off(52)),
];

const ARPEGGIO: &[(u32, Event)] = &[
    (150, Pedal(true)),
    (200, On(48, 70)),
    (360, On(55, 63)),
    (520, On(60, 64)),
    (680, On(64, 61)),
    (780, Off(48)),
    (780, Off(55)),
    (840, On(67, 58)),
    (970, Off(60)),
    (970, Off(64)),
    (1040, On(72, 53)),
    (1150, Off(67)),
    (1270, Off(72)),
    (1850, Pedal(false)),
    (1970, Pedal(true)),
    (2000, On(45, 68)),
    (2160, On(52, 60)),
    (2320, On(57, 58)),
    (2480, On(60, 60)),
    (2520, Off(45)),
    (2560, Off(52)),
    (2640, On(64, 55)),
    (2740, Off(57)),
    (2800, On(69, 56)),
    (2890, Off(60)),
    (3020, Off(64)),
    (3140, Off(69)),
    (4800, Pedal(false)),
];

fn render(mut engine: Engine, duration_ms: u32, events: &[(u32, Event)]) -> Vec<f64> {
    let mut events = events.iter().peekable();
    (0..duration_ms * (RATE / 1000))
        .map(|sample| {
            while let Some(&(ms, event)) = events.peek().copied() {
                if ms * (RATE / 1000) != sample {
                    break;
                }
                events.next();
                match event {
                    On(note, velocity) => engine.note_on(note, f32::from(velocity) / 127.),
                    Off(note) => engine.note_off(note),
                    Pedal(on) => engine.sustain(on),
                }
            }
            f64::from(engine.sample()[0])
        })
        .collect()
}

fn rms(take: &[f64]) -> f64 {
    (take.iter().map(|x| x * x).sum::<f64>() / take.len() as f64).sqrt()
}

fn db(gain: f64) -> f64 {
    20. * gain.log10()
}

fn comparison(
    name: &str,
    duration_ms: u32,
    events: &[(u32, Event)],
) -> Result<[Vec<f64>; 2], Box<dyn Error>> {
    let rate = f64::from(RATE);
    let a = render(
        Engine::cp70b_comparison_reference(rate),
        duration_ms,
        events,
    );
    let mut b = render(Engine::cp70b(rate, false), duration_ms, events);
    let a_rms = rms(&a);
    let b_rms = rms(&b);
    if !a_rms.is_finite() || !b_rms.is_finite() || a_rms == 0. || b_rms == 0. {
        return Err(format!("{name} produced a silent or non-finite take").into());
    }
    let difference_rms =
        (a.iter().zip(&b).map(|(a, b)| (b - a).powi(2)).sum::<f64>() / a.len() as f64).sqrt();
    let match_gain = a_rms / b_rms;
    for x in &mut b {
        *x *= match_gain;
    }
    println!(
        "{name}: B gain {:+.3} dB for RMS match, raw B−A {:.2} dB relative to A",
        db(match_gain),
        db(difference_rms / a_rms)
    );
    Ok([a, b])
}

fn main() -> Result<(), Box<dyn Error>> {
    let output = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("usage: cp70b_frame_ab OUTPUT.wav")?;
    let takes = [
        comparison("Held chord", 3750, HELD)?,
        comparison("Arpeggio", 5350, ARPEGGIO)?,
    ];
    let peak = takes
        .iter()
        .flatten()
        .flatten()
        .map(|x| x.abs())
        .fold(0., f64::max);
    let gain = 10_f64.powf(-1. / 20.) / peak;
    let mut writer = WavWriter::create(
        output,
        WavSpec {
            channels: 1,
            sample_rate: RATE,
            bits_per_sample: 24,
            sample_format: SampleFormat::Int,
        },
    )?;
    for (i, take) in takes.iter().flatten().enumerate() {
        if i > 0 {
            for _ in 0..RATE / 2 {
                writer.write_sample(0_i32)?;
            }
        }
        for x in take {
            writer.write_sample((x * gain * 8_388_607.).round() as i32)?;
        }
    }
    writer.finalize()?;
    Ok(())
}
