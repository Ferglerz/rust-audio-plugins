//! Offline PadSynth-style spectral pad generator.
//!
//! All FFT/IFFT synthesis runs off the audio thread. The resulting stereo
//! buffer loops seamlessly and is stored as a normal `Clip` so voice playback
//! costs only a standard linear-interpolating sample read.

use crate::assets::Clip;
use crate::spectrum::{Spectrum, PARTIALS};
use rustfft::{num_complex::Complex32 as Bin, FftPlanner};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

pub const DEFAULT_BASE_HZ: f32 = 261.6256;
pub const DEFAULT_SAMPLE_RATE: u32 = 48_000;
pub const DEFAULT_SIZE: usize = 131_072;
pub const MIN_SIZE: usize = 16_384;
pub const MAX_SIZE: usize = 262_144;
const MAX_PROFILE_RADIUS: usize = 4_096;

/// Frequency-bin broadening shape around each harmonic.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Profile {
    #[default]
    Gaussian,
    Lorentzian,
    Triangular,
    Detuned,
}

impl Profile {
    pub const ALL: [Self; 4] = [
        Self::Gaussian,
        Self::Lorentzian,
        Self::Triangular,
        Self::Detuned,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Gaussian => "Gaussian",
            Self::Lorentzian => "Lorentzian",
            Self::Triangular => "Triangular",
            Self::Detuned => "Detuned",
        }
    }

    #[inline]
    pub fn eval(self, normalized_offset: f32) -> f32 {
        match self {
            Self::Gaussian => (-normalized_offset * normalized_offset).exp(),
            Self::Lorentzian => 1.0 / (1.0 + normalized_offset * normalized_offset),
            Self::Triangular => (1.0 - normalized_offset.abs()).max(0.0),
            Self::Detuned => {
                let left = (normalized_offset + 0.65) * 1.75;
                let right = (normalized_offset - 0.65) * 1.75;
                0.5 * ((-left * left).exp() + (-right * right).exp())
            }
        }
    }

    const fn support_factor(self) -> f32 {
        match self {
            Self::Gaussian => 3.5,
            Self::Lorentzian => 8.0,
            Self::Triangular => 1.0,
            Self::Detuned => 3.5,
        }
    }
}

/// Configuration for offline spectral pad generation.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PadConfig {
    /// Base harmonic broadening width in cents at the fundamental.
    pub bandwidth_cents: f32,
    /// Exponent controlling how bandwidth scales with harmonic index:
    /// `bw_hz = base_hz * h^spread * (2^(bandwidth_cents / 1200) - 1)`.
    /// `0.0` = constant Hz, `1.0` = constant cents, `>1.0` = wider upper partials.
    pub spread: f32,
    /// Distribution shape used to broaden each harmonic across frequency bins.
    pub profile: Profile,
    /// Phase randomness in `0.0..=1.0`. `0.0` = coherent aligned phases,
    /// `1.0` = uniformly random phase per frequency bin.
    pub diffusion: f32,
    /// Left/right spectral phase independence in `0.0..=1.0`.
    /// `0.0` = identical mono spectrum, `1.0` = independent stereo phase streams.
    pub stereo: f32,
    /// Repeatable PRNG seed for phase generation.
    pub seed: u32,
    /// Fundamental frequency of the generated looping waveform.
    pub base_hz: f32,
    /// Target output sample rate in Hz.
    pub sample_rate: u32,
    /// IFFT buffer length (rounded to a power of two within `MIN_SIZE..=MAX_SIZE`).
    pub size: usize,
}

impl Default for PadConfig {
    fn default() -> Self {
        Self {
            bandwidth_cents: 40.0,
            spread: 1.0,
            profile: Profile::Gaussian,
            diffusion: 1.0,
            stereo: 1.0,
            seed: 1,
            base_hz: DEFAULT_BASE_HZ,
            sample_rate: DEFAULT_SAMPLE_RATE,
            size: DEFAULT_SIZE,
        }
    }
}

impl PadConfig {
    pub fn sanitized(self) -> Self {
        let size = if self.size <= MIN_SIZE {
            MIN_SIZE
        } else {
            self.size
                .next_power_of_two()
                .clamp(MIN_SIZE, MAX_SIZE)
        };
        let sample_rate = self.sample_rate.clamp(8_000, 192_000);
        let base_hz = if self.base_hz.is_finite() {
            self.base_hz.clamp(20.0, sample_rate as f32 * 0.25)
        } else {
            DEFAULT_BASE_HZ
        };
        Self {
            bandwidth_cents: if self.bandwidth_cents.is_finite() {
                self.bandwidth_cents.clamp(1.0, 240.0)
            } else {
                40.0
            },
            spread: if self.spread.is_finite() {
                self.spread.clamp(0.0, 2.0)
            } else {
                1.0
            },
            profile: self.profile,
            diffusion: if self.diffusion.is_finite() {
                self.diffusion.clamp(0.0, 1.0)
            } else {
                1.0
            },
            stereo: if self.stereo.is_finite() {
                self.stereo.clamp(0.0, 1.0)
            } else {
                1.0
            },
            seed: self.seed,
            base_hz,
            sample_rate,
            size,
        }
    }
}

/// Source material analyzed into harmonic amplitudes before spectral broadening.
#[derive(Clone, Copy)]
pub enum PadSource<'a> {
    /// Drawn harmonic amplitudes for partials `1..=len`.
    Harmonics(&'a [f32]),
    /// Single-cycle wavetable frame.
    Cycle(&'a [f32]),
    /// Imported stereo PCM recording.
    Recording { pcm: &'a [[i16; 2]], rate: u32 },
}

/// Extract positive harmonic magnitudes (`1..=PARTIALS`) from Tableau's `Spectrum`.
pub fn harmonics_from_spectrum(spectrum: &Spectrum) -> Vec<f32> {
    (1..=PARTIALS)
        .map(|h| {
            let v = spectrum.value(h, false);
            v * v
        })
        .collect()
}

/// Generate a seamlessly looping stereo spectral pad buffer (`Vec<[f32; 2]>`).
pub fn generate_stereo(
    source: PadSource<'_>,
    config: &PadConfig,
) -> Result<Vec<[f32; 2]>, &'static str> {
    let cfg = config.sanitized();
    let harmonics = extract_harmonics(source, cfg.base_hz)?;
    if harmonics.iter().all(|&a| a <= 1e-6) {
        return Err("Spectral pad source is silent");
    }

    let size = cfg.size;
    let nyquist_bin = size / 2;
    let sr = cfg.sample_rate as f32;
    let bw_ratio = 2.0_f32.powf(cfg.bandwidth_cents / 1200.0) - 1.0;

    // Power-sum broadened harmonic envelopes across bins.
    let mut mag_sq = vec![0.0_f32; nyquist_bin];
    let max_h = harmonics.len().min(PARTIALS);
    let mut weights: Vec<f32> = Vec::new();

    for (idx, &amp) in harmonics.iter().take(max_h).enumerate() {
        let h = idx + 1;
        if !amp.is_finite() || amp <= 1e-6 {
            continue;
        }
        let center_hz = cfg.base_hz * h as f32;
        if center_hz >= sr * 0.48 {
            break;
        }
        let bw_hz = (cfg.base_hz * (h as f32).powf(cfg.spread) * bw_ratio).max(0.25);
        let center_bin = center_hz * size as f32 / sr;
        let bw_bins = (bw_hz * size as f32 / sr).max(0.5);
        let radius = ((bw_bins * cfg.profile.support_factor()).ceil() as usize)
            .clamp(1, MAX_PROFILE_RADIUS);

        let center_i = center_bin.round() as isize;
        let lo = (center_i - radius as isize).max(1) as usize;
        let hi = (center_i + radius as isize).min((nyquist_bin - 1) as isize) as usize;
        if lo > hi {
            continue;
        }

        weights.clear();
        weights.reserve(hi - lo + 1);
        let mut energy = 0.0_f32;
        for bin in lo..=hi {
            let offset = (bin as f32 - center_bin) / bw_bins;
            let w = cfg.profile.eval(offset);
            weights.push(w);
            energy += w * w;
        }
        if energy <= 1e-12 {
            continue;
        }
        let scale = amp / energy.sqrt();
        for (i, &w) in weights.iter().enumerate() {
            if w > 0.0 {
                let s = w * scale;
                mag_sq[lo + i] += s * s;
            }
        }
    }

    let mut spec_l = vec![Bin::default(); size];
    let mut spec_r = vec![Bin::default(); size];

    let mut rng_l = SplitMix64::new(cfg.seed as u64 ^ 0x9E37_79B9_7F4A_7C15);
    let mut rng_r = SplitMix64::new((cfg.seed as u64).wrapping_add(1) ^ 0xD1B5_4A32_D192_ED03);

    for (b, &m2) in mag_sq.iter().enumerate().skip(1) {
        if m2 <= 0.0 {
            continue;
        }
        let mag = m2.sqrt();
        let r_l = rng_l.next_f32() * TAU;
        let r_r = rng_r.next_f32() * TAU;
        let delta = (r_r - r_l + PI).rem_euclid(TAU) - PI;
        let phi_l = cfg.diffusion * r_l;
        let phi_r = cfg.diffusion * (r_l + cfg.stereo * delta);

        let xl = Bin::from_polar(mag, phi_l);
        let xr = Bin::from_polar(mag, phi_r);
        spec_l[b] = xl;
        spec_l[size - b] = xl.conj();
        spec_r[b] = xr;
        spec_r[size - b] = xr.conj();
    }

    let ifft = FftPlanner::<f32>::new().plan_fft_inverse(size);
    ifft.process(&mut spec_l);
    ifft.process(&mut spec_r);

    let mut peak = 1e-6_f32;
    for i in 0..size {
        peak = peak.max(spec_l[i].re.abs()).max(spec_r[i].re.abs());
    }
    let gain = 0.9 / peak;

    let mut out = Vec::with_capacity(size);
    for i in 0..size {
        out.push([spec_l[i].re * gain, spec_r[i].re * gain]);
    }
    Ok(out)
}

/// Generate a looping stereo spectral pad directly as a Tableau `Clip`.
pub fn generate_clip(
    name: impl Into<String>,
    source: PadSource<'_>,
    config: &PadConfig,
) -> Result<Clip, &'static str> {
    let cfg = config.sanitized();
    let stereo = generate_stereo(source, &cfg)?;
    let pcm = stereo
        .into_iter()
        .map(|[l, r]| {
            [
                (l.clamp(-1.0, 1.0) * 32767.0).round() as i16,
                (r.clamp(-1.0, 1.0) * 32767.0).round() as i16,
            ]
        })
        .collect();
    Clip::from_pcm(name.into(), cfg.sample_rate, pcm)
}

fn extract_harmonics(source: PadSource<'_>, base_hz: f32) -> Result<Vec<f32>, &'static str> {
    match source {
        PadSource::Harmonics(amps) => {
            if amps.is_empty() {
                return Err("Harmonic spectrum is empty");
            }
            Ok(amps
                .iter()
                .take(PARTIALS)
                .map(|&v| if v.is_finite() { v.max(0.0) } else { 0.0 })
                .collect())
        }
        PadSource::Cycle(cycle) => {
            if cycle.len() < 4 {
                return Err("Wavetable cycle too short");
            }
            let len = cycle.len();
            let mut bins: Vec<Bin> = cycle
                .iter()
                .map(|&x| Bin::new(if x.is_finite() { x } else { 0.0 }, 0.0))
                .collect();
            FftPlanner::<f32>::new()
                .plan_fft_forward(len)
                .process(&mut bins);
            let max_h = (len / 2).min(PARTIALS);
            let norm = 2.0 / len as f32;
            Ok((1..=max_h).map(|h| bins[h].norm() * norm).collect())
        }
        PadSource::Recording { pcm, rate } => {
            if pcm.len() < 16 || !(8_000..=192_000).contains(&rate) {
                return Err("Recording too short or invalid sample rate");
            }
            let fft_len = pcm.len().next_power_of_two().clamp(1024, 8192);
            let mut planner = FftPlanner::<f32>::new();
            let fft = planner.plan_fft_forward(fft_len);
            let window: Vec<f32> = (0..fft_len)
                .map(|i| 0.5 - 0.5 * (TAU * i as f32 / fft_len as f32).cos())
                .collect();
            let mut mag_acc = vec![0.0_f32; fft_len / 2 + 1];
            let hop = (fft_len / 2).max(1);
            let max_frames = 8usize;
            let total_avail = pcm.len().saturating_sub(fft_len) / hop + 1;
            let frames = total_avail.clamp(1, max_frames);
            let stride = if frames > 1 && pcm.len() > fft_len {
                (pcm.len() - fft_len) / (frames - 1)
            } else {
                0
            };

            let mut buf = vec![Bin::default(); fft_len];
            for f in 0..frames {
                let start = f * stride;
                for (i, slot) in buf.iter_mut().enumerate() {
                    let s = if start + i < pcm.len() {
                        let [l, r] = pcm[start + i];
                        (l as f32 + r as f32) / 65536.0
                    } else {
                        0.0
                    };
                    *slot = Bin::new(s * window[i], 0.0);
                }
                fft.process(&mut buf);
                for (b, m) in mag_acc.iter_mut().enumerate() {
                    *m += buf[b].norm();
                }
            }
            let inv_frames = 1.0 / frames as f32;
            for m in &mut mag_acc {
                *m *= inv_frames;
            }

            // Estimate fundamental bin from the strongest peak in 55 Hz..1200 Hz.
            let min_bin = ((55.0 * fft_len as f32 / rate as f32).floor() as usize).max(1);
            let max_bin = ((1200.0 * fft_len as f32 / rate as f32).ceil() as usize)
                .min(mag_acc.len() - 1);
            let mut peak_bin = ((base_hz * fft_len as f32 / rate as f32).round() as usize)
                .clamp(min_bin, max_bin);
            let mut peak_val = 0.0_f32;
            for (b, &m) in mag_acc.iter().enumerate().take(max_bin + 1).skip(min_bin) {
                if m > peak_val {
                    peak_val = m;
                    peak_bin = b;
                }
            }
            let f0_hz = (peak_bin as f32 * rate as f32 / fft_len as f32).max(55.0);
            let bin_hz = rate as f32 / fft_len as f32;

            let mut harmonics = Vec::with_capacity(PARTIALS);
            for h in 1..=PARTIALS {
                let target_hz = f0_hz * h as f32;
                if target_hz >= rate as f32 * 0.48 {
                    break;
                }
                let c = (target_hz / bin_hz).round() as usize;
                let lo = c.saturating_sub(1).max(1);
                let hi = (c + 1).min(mag_acc.len() - 1);
                let mut local = 0.0_f32;
                for &m in &mag_acc[lo..=hi] {
                    local = local.max(m);
                }
                harmonics.push(local);
            }
            Ok(harmonics)
        }
    }
}

struct SplitMix64(u64);

impl SplitMix64 {
    const fn new(seed: u64) -> Self {
        Self(seed)
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    #[inline]
    fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) * (1.0 / (1u64 << 24) as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::waves;

    fn saw_harmonics(count: usize) -> Vec<f32> {
        (1..=count).map(|h| 1.0 / h as f32).collect()
    }

    fn lr_correlation(buf: &[[f32; 2]]) -> f32 {
        let mut ll = 0.0_f64;
        let mut rr = 0.0_f64;
        let mut lr = 0.0_f64;
        for &[l, r] in buf {
            let (lf, rf) = (l as f64, r as f64);
            ll += lf * lf;
            rr += rf * rf;
            lr += lf * rf;
        }
        let denom = (ll * rr).sqrt();
        if denom <= 1e-12 {
            0.0
        } else {
            (lr / denom) as f32
        }
    }

    #[test]
    fn deterministic_seed_and_variation() {
        let src = saw_harmonics(32);
        let cfg_a = PadConfig {
            size: 16_384,
            seed: 42,
            ..Default::default()
        };
        let cfg_b = PadConfig {
            seed: 99,
            ..cfg_a
        };
        let a1 = generate_stereo(PadSource::Harmonics(&src), &cfg_a).unwrap();
        let a2 = generate_stereo(PadSource::Harmonics(&src), &cfg_a).unwrap();
        let b = generate_stereo(PadSource::Harmonics(&src), &cfg_b).unwrap();
        assert_eq!(a1.len(), 16_384);
        assert_eq!(a1, a2, "same seed must be repeatable");
        assert_ne!(a1, b, "different seeds must vary");
    }

    #[test]
    fn stereo_independence_controls_lr_correlation() {
        let src = saw_harmonics(24);
        let mono_cfg = PadConfig {
            size: 16_384,
            stereo: 0.0,
            diffusion: 1.0,
            ..Default::default()
        };
        let wide_cfg = PadConfig {
            stereo: 1.0,
            ..mono_cfg
        };
        let mono = generate_stereo(PadSource::Harmonics(&src), &mono_cfg).unwrap();
        let wide = generate_stereo(PadSource::Harmonics(&src), &wide_cfg).unwrap();
        let c_mono = lr_correlation(&mono);
        let c_wide = lr_correlation(&wide);
        assert!(c_mono > 0.9999, "stereo=0 must be mono, got {c_mono}");
        assert!(c_wide.abs() < 0.25, "stereo=1 must decorrelate L/R, got {c_wide}");
    }

    #[test]
    fn diffusion_zero_is_coherent_and_peak_bounded() {
        let src = saw_harmonics(32);
        let coherent_cfg = PadConfig {
            size: 16_384,
            diffusion: 0.0,
            stereo: 1.0,
            bandwidth_cents: 30.0,
            ..Default::default()
        };
        let diffused_cfg = PadConfig {
            diffusion: 1.0,
            ..coherent_cfg
        };
        let coh = generate_stereo(PadSource::Harmonics(&src), &coherent_cfg).unwrap();
        let dif = generate_stereo(PadSource::Harmonics(&src), &diffused_cfg).unwrap();
        assert!(lr_correlation(&coh) > 0.9999, "diffusion=0 stays phase-coherent");
        // Random phase lowers crest factor relative to coherent cosine stack.
        let crest = |buf: &[[f32; 2]]| {
            let peak = buf.iter().fold(0.0_f32, |p, s| p.max(s[0].abs()));
            let rms = (buf.iter().map(|s| s[0] * s[0]).sum::<f32>() / buf.len() as f32).sqrt();
            peak / rms.max(1e-6)
        };
        assert!(crest(&dif) < crest(&coh), "diffusion should lower crest factor");
        let peak = dif.iter().fold(0.0_f32, |p, s| p.max(s[0].abs()).max(s[1].abs()));
        assert!((peak - 0.9).abs() < 1e-4, "expected 0.9 normalization, got {peak}");
    }

    #[test]
    fn bandwidth_spread_and_profiles_produce_distinct_spectra() {
        let src = saw_harmonics(24);
        let base = PadConfig {
            size: 16_384,
            ..Default::default()
        };
        let mut results = Vec::new();
        for profile in Profile::ALL {
            let cfg = PadConfig { profile, ..base };
            let buf = generate_stereo(PadSource::Harmonics(&src), &cfg).unwrap();
            assert!(buf.iter().all(|s| s[0].is_finite() && s[1].is_finite()));
            results.push(buf);
        }
        assert_ne!(results[0], results[1]);
        assert_ne!(results[0], results[2]);
        assert_ne!(results[0], results[3]);

        let narrow = generate_stereo(
            PadSource::Harmonics(&src),
            &PadConfig {
                bandwidth_cents: 5.0,
                spread: 0.0,
                ..base
            },
        )
        .unwrap();
        let wide = generate_stereo(
            PadSource::Harmonics(&src),
            &PadConfig {
                bandwidth_cents: 90.0,
                spread: 1.6,
                ..base
            },
        )
        .unwrap();
        assert_ne!(narrow, wide);
    }

    #[test]
    fn supports_wavetable_cycle_and_recording_sources() {
        let cfg = PadConfig {
            size: 16_384,
            ..Default::default()
        };
        let cycle = waves::tables().cycle(0, 3);
        let from_table = generate_clip("Table Pad", PadSource::Cycle(cycle), &cfg).unwrap();
        assert_eq!(from_table.pcm.len(), 16_384);
        assert_eq!(from_table.rate, DEFAULT_SAMPLE_RATE);

        let recording = Clip::strike();
        let from_rec = generate_clip(
            "Strike Pad",
            PadSource::Recording {
                pcm: &recording.pcm,
                rate: recording.rate,
            },
            &cfg,
        )
        .unwrap();
        assert_eq!(from_rec.pcm.len(), 16_384);
        assert!(from_rec.pcm.iter().any(|&[l, r]| l != 0 || r != 0));
    }

    #[test]
    fn silent_source_returns_error() {
        let cfg = PadConfig {
            size: 16_384,
            ..Default::default()
        };
        let zeros = vec![0.0_f32; 16];
        assert!(generate_stereo(PadSource::Harmonics(&zeros), &cfg).is_err());
    }

    #[test]
    #[ignore]
    fn spectral_pad_render_examples() {
        use std::path::PathBuf;
        let out_dir = PathBuf::from(
            "/Users/ferg/.gemini/antigravity/brain/2d64a176-2a86-4b13-a31c-a387c4a323ab/scratch/examples/spectral-pad",
        );
        std::fs::create_dir_all(&out_dir).unwrap();

        let sr = DEFAULT_SAMPLE_RATE as usize;
        let dur_s = 4usize;
        let frames = sr * dur_s;
        let notes_hz = [130.8128_f32, 155.5635, 195.9977, 233.0819, 293.6648]; // Cmin9
        let cycle = waves::tables().cycle(0, 3);
        let cfg = PadConfig {
            bandwidth_cents: 45.0,
            spread: 1.1,
            profile: Profile::Gaussian,
            diffusion: 1.0,
            stereo: 1.0,
            seed: 7,
            base_hz: DEFAULT_BASE_HZ,
            sample_rate: DEFAULT_SAMPLE_RATE,
            size: DEFAULT_SIZE,
        };
        let pad = generate_stereo(PadSource::Cycle(cycle), &cfg).unwrap();

        let env = |i: usize| -> f32 {
            let t = i as f32 / sr as f32;
            let atk = (t / 0.45).min(1.0);
            let rel = ((dur_s as f32 - t) / 0.7).clamp(0.0, 1.0);
            atk * rel
        };

        let sample_cycle = |phase: f32| -> f32 {
            let x = phase.rem_euclid(1.0) * cycle.len() as f32;
            let idx = x as usize % cycle.len();
            let next = (idx + 1) % cycle.len();
            let frac = x.fract();
            cycle[idx] + frac * (cycle[next] - cycle[idx])
        };

        let sample_pad = |phase: f32| -> [f32; 2] {
            let x = phase.rem_euclid(1.0) * pad.len() as f32;
            let idx = x as usize % pad.len();
            let next = (idx + 1) % pad.len();
            let frac = x.fract();
            [
                pad[idx][0] + frac * (pad[next][0] - pad[idx][0]),
                pad[idx][1] + frac * (pad[next][1] - pad[idx][1]),
            ]
        };

        let mut before = vec![[0.0_f32; 2]; frames];
        let mut after = vec![[0.0_f32; 2]; frames];
        let voice_gain = 1.0 / notes_hz.len() as f32;

        for (i, (b, a)) in before.iter_mut().zip(after.iter_mut()).enumerate() {
            let t = i as f32 / sr as f32;
            let e = env(i) * voice_gain;
            let mut sb = [0.0_f32; 2];
            let mut sa = [0.0_f32; 2];
            for (v, &hz) in notes_hz.iter().enumerate() {
                let raw_phase = hz * t + v as f32 * 0.137;
                let y = sample_cycle(raw_phase);
                sb[0] += y;
                sb[1] += y;

                let pad_phase = (hz / cfg.base_hz) * t * (sr as f32 / pad.len() as f32)
                    + v as f32 * 0.173;
                let p = sample_pad(pad_phase);
                sa[0] += p[0];
                sa[1] += p[1];
            }
            *b = [sb[0] * e, sb[1] * e];
            *a = [sa[0] * e, sa[1] * e];
        }

        // Shared peak normalization to 0.75 for fair listening comparison.
        let norm_buf = |buf: &mut [[f32; 2]]| {
            let peak = buf
                .iter()
                .fold(1e-6_f32, |p, s| p.max(s[0].abs()).max(s[1].abs()));
            let g = 0.75 / peak;
            for s in buf {
                s[0] *= g;
                s[1] *= g;
            }
        };
        norm_buf(&mut before);
        norm_buf(&mut after);

        let write_wav = |path: &std::path::Path, buf: &[[f32; 2]]| {
            let spec = hound::WavSpec {
                channels: 2,
                sample_rate: DEFAULT_SAMPLE_RATE,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            };
            let mut w = hound::WavWriter::create(path, spec).unwrap();
            for &[l, r] in buf {
                w.write_sample((l.clamp(-1.0, 1.0) * 32767.0).round() as i16)
                    .unwrap();
                w.write_sample((r.clamp(-1.0, 1.0) * 32767.0).round() as i16)
                    .unwrap();
            }
            w.finalize().unwrap();
        };

        let before_path = out_dir.join("before.wav");
        let after_path = out_dir.join("after.wav");
        write_wav(&before_path, &before);
        write_wav(&after_path, &after);

        let stats = |name: &str, buf: &[[f32; 2]]| {
            let mut peak = 0.0_f32;
            let mut sum_sq = 0.0_f64;
            let mut mid_sq = 0.0_f64;
            let mut side_sq = 0.0_f64;
            for &[l, r] in buf {
                peak = peak.max(l.abs()).max(r.abs());
                let (lf, rf) = (l as f64, r as f64);
                sum_sq += 0.5 * (lf * lf + rf * rf);
                let m = 0.5 * (lf + rf);
                let s = 0.5 * (lf - rf);
                mid_sq += m * m;
                side_sq += s * s;
            }
            let rms = (sum_sq / buf.len() as f64).sqrt() as f32;
            let crest = peak / rms.max(1e-6);
            let corr = lr_correlation(buf);
            let side_mid = (side_sq / mid_sq.max(1e-12)).sqrt() as f32;
            eprintln!(
                "{name}: peak={peak:.4} rms={rms:.4} crest={crest:.3} lr_corr={corr:.4} side_mid={side_mid:.4}"
            );
        };
        stats("before", &before);
        stats("after", &after);
    }
}
