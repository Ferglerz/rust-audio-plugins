use crate::{
    dsp::{
        constants::MAX_BINS,
        drive::DriveLimiter,
        leveling::SpectralLeveler,
        ring_buffer::DelayLine,
        stft::{StftProcessor, DEFAULT_FFT_SIZE},
        telemetry::Shared,
    },
    strength::PreparedStrengthCurve,
};
use pleasant_dsp::{
    spectrum::{peak_hold, spectrum_fall_db},
    units::linear_to_db,
};
use std::sync::{atomic::Ordering, Arc};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineSettings {
    pub fft_size: usize,
    pub amount: f64,
    pub drive: f64,
    pub color: f64,
    pub space: f64,
    pub speed: f64,
    pub tilt_db: f64,
    pub ceiling_db: f64,
    pub mix: f64,
    pub auto_gain: bool,
    pub delta: bool,
    pub bypassed: bool,
}

impl Default for EngineSettings {
    fn default() -> Self {
        Self {
            fft_size: DEFAULT_FFT_SIZE,
            amount: -0.25,
            drive: 0.0,
            color: 0.0,
            space: 0.0,
            speed: 0.5,
            tilt_db: -3.0,
            ceiling_db: -0.3,
            mix: 1.0,
            auto_gain: true,
            delta: false,
            bypassed: false,
        }
    }
}

pub struct Engine {
    pub shared: Arc<Shared>,
    pub sample_rate: f64,
    stft: StftProcessor,
    leveler: SpectralLeveler,
    drive: DriveLimiter,
    dry_delay_l: DelayLine,
    dry_delay_r: DelayLine,
    curve_offsets: Vec<f64>,
    nodes: Arc<PreparedStrengthCurve>,
    curve_grid: Option<(usize, u64)>,
    display_enabled: bool,
    display_fresh_samples_remaining: usize,
    spectrum_reset_pending: bool,
    bypass_mix: f64,
    delta_mix: f64,
    mix_initialized: bool,
    toggle_coeff: f64,
}

impl Engine {
    pub fn new(shared: Arc<Shared>, sample_rate: f64) -> Self {
        let srate = if sample_rate.is_finite() && sample_rate > 0.0 {
            sample_rate
        } else {
            44_100.0
        };
        let stft = StftProcessor::new(DEFAULT_FFT_SIZE);
        let mut leveler = SpectralLeveler::new();
        leveler.prepare_grid(stft.fft_size(), srate);
        let drive = DriveLimiter::new(srate);

        shared.sample_rate.store(srate as f32, Ordering::Relaxed);
        shared.fft_size.store(stft.fft_size(), Ordering::Relaxed);
        let nodes = shared.node_snapshot().unwrap_or_default();

        Self {
            shared,
            sample_rate: srate,
            stft,
            leveler,
            drive,
            dry_delay_l: DelayLine::new(),
            dry_delay_r: DelayLine::new(),
            curve_offsets: vec![0.0; MAX_BINS],
            nodes,
            curve_grid: None,
            display_enabled: true,
            display_fresh_samples_remaining: 0,
            spectrum_reset_pending: true,
            bypass_mix: 0.0,
            delta_mix: 0.0,
            mix_initialized: false,
            toggle_coeff: (-1.0 / (0.005 * srate)).exp(),
        }
    }

    pub fn reset(&mut self) {
        self.stft.reset();
        self.leveler.reset();
        self.drive.reset();
        self.dry_delay_l.reset();
        self.dry_delay_r.reset();
        self.bypass_mix = 0.0;
        self.delta_mix = 0.0;
        self.mix_initialized = false;
        self.spectrum_reset_pending = true;
        self.display_fresh_samples_remaining = self.stft.fft_size();
        self.shared.gr_db.store(0.0, Ordering::Relaxed);
        self.shared.out_peak_db.store(-120.0, Ordering::Relaxed);
        if let Ok(mut lock) = self.shared.spectrum_in_db.try_write() {
            lock.fill(-120.0);
        }
        if let Ok(mut lock) = self.shared.spectrum_out_db.try_write() {
            lock.fill(-120.0);
        }
        if let Ok(mut lock) = self.shared.spectral_gain_db.try_write() {
            lock.fill(0.0);
        }
    }

    #[inline]
    pub fn latency(&self) -> u32 {
        (self.stft.latency() + self.drive.latency()) as u32
    }

    #[inline]
    pub fn fft_size(&self) -> usize {
        self.stft.fft_size()
    }

    /// Called once per host block; spectral processing continues with the editor closed.
    pub fn set_display_enabled(&mut self, enabled: bool) {
        if enabled && !self.display_enabled {
            self.spectrum_reset_pending = true;
            self.display_fresh_samples_remaining = self.stft.fft_size();
            if let Ok(mut lock) = self.shared.spectrum_in_db.try_write() {
                lock.fill(-120.0);
                self.spectrum_reset_pending = false;
            }
            if let Ok(mut lock) = self.shared.spectrum_out_db.try_write() {
                lock.fill(-120.0);
            }
            if let Ok(mut lock) = self.shared.spectral_gain_db.try_write() {
                lock.fill(0.0);
            }
        }
        self.display_enabled = enabled;
    }

    pub fn set_fft_size(&mut self, new_size: usize) {
        if self.stft.set_fft_size(new_size) {
            self.leveler.reset();
            self.leveler.prepare_grid(new_size, self.sample_rate);
            self.curve_grid = None;
            self.spectrum_reset_pending = true;
            self.display_fresh_samples_remaining = new_size;
            self.shared.fft_size.store(new_size, Ordering::Relaxed);
        }
    }

    pub fn set_sample_rate(&mut self, srate: f64) {
        if self.sample_rate.to_bits() == srate.to_bits() || !srate.is_finite() || srate <= 0.0 {
            return;
        }
        self.sample_rate = srate;
        self.stft.reset();
        self.leveler.reset();
        self.leveler.prepare_grid(self.stft.fft_size(), srate);
        self.drive.set_sample_rate(srate);
        self.toggle_coeff = (-1.0 / (0.005 * srate)).exp();
        self.curve_grid = None;
        self.spectrum_reset_pending = true;
        self.display_fresh_samples_remaining = self.stft.fft_size();
        self.shared
            .sample_rate
            .store(srate as f32, Ordering::Relaxed);
    }

    fn update_strength_curve(&mut self) {
        let changed = self.shared.refresh_node_snapshot(&mut self.nodes);
        let fft_size = self.stft.fft_size();
        let grid = (fft_size, self.sample_rate.to_bits());
        let grid_changed = self.curve_grid != Some(grid);
        if changed || grid_changed {
            let bin_count = self.stft.bin_count();
            let bin_hz = self.sample_rate / fft_size as f64;
            self.nodes
                .fill_bin_offsets(bin_count, bin_hz, &mut self.curve_offsets);
            self.curve_grid = Some(grid);
        }
    }

    #[inline]
    pub fn tick(&mut self, in_l: f64, in_r: f64, settings: &EngineSettings) -> (f64, f64) {
        if settings.fft_size != self.stft.fft_size() {
            self.set_fft_size(settings.fft_size);
        }

        let in_l = if in_l.is_finite() { in_l } else { 0.0 };
        let in_r = if in_r.is_finite() { in_r } else { 0.0 };

        let total_lat = self.stft.latency() + self.drive.latency();
        let dry_out_l = self.dry_delay_l.write_and_read(in_l, total_lat);
        let dry_out_r = self.dry_delay_r.write_and_read(in_r, total_lat);

        if self.display_enabled {
            self.display_fresh_samples_remaining =
                self.display_fresh_samples_remaining.saturating_sub(1);
        }

        let (stft_l, stft_r, trigger) = self.stft.tick_io(in_l, in_r);
        if trigger {
            let n = self.stft.fft_size();
            let bin_count = self.stft.bin_count();
            let display_bins = n / 2;
            let frame_dt = self.stft.hop_size() as f64 / self.sample_rate;

            self.stft.analyze_frame();
            self.update_strength_curve();

            self.leveler.process(
                &self.stft.mag_in,
                &self.stft.mag_m,
                &self.stft.mag_s,
                bin_count,
                &self.curve_offsets,
                self.nodes.is_all_zero,
                settings.amount,
                settings.space,
                settings.speed,
                settings.tilt_db,
                frame_dt,
            );

            self.stft
                .synthesize_frame(&self.leveler.gain_m_lin, &self.leveler.gain_s_lin);

            if self.display_enabled {
                self.stft.analyze_display_output();
                self.publish_display(display_bins, settings.bypassed);
            }
        }

        let wet = self.drive.process(
            [stft_l, stft_r],
            [dry_out_l, dry_out_r],
            settings.drive,
            settings.color,
            settings.ceiling_db,
            settings.auto_gain,
        );

        let mix = settings.mix.clamp(0.0, 1.0);
        let mixed = if mix >= 1.0 {
            wet
        } else if mix <= 0.0 {
            [dry_out_l, dry_out_r]
        } else {
            [
                dry_out_l + (wet[0] - dry_out_l) * mix,
                dry_out_r + (wet[1] - dry_out_r) * mix,
            ]
        };

        let bypass_target = if settings.bypassed { 1.0 } else { 0.0 };
        let delta_target = if settings.delta { 1.0 } else { 0.0 };
        if !self.mix_initialized {
            self.bypass_mix = bypass_target;
            self.delta_mix = delta_target;
            self.mix_initialized = true;
        } else {
            let tc = self.toggle_coeff;
            self.bypass_mix = tc * self.bypass_mix + (1.0 - tc) * bypass_target;
            self.delta_mix = tc * self.delta_mix + (1.0 - tc) * delta_target;
            if (self.bypass_mix - bypass_target).abs() < 1e-6 {
                self.bypass_mix = bypass_target;
            }
            if (self.delta_mix - delta_target).abs() < 1e-6 {
                self.delta_mix = delta_target;
            }
        }

        let delta_l = mixed[0] - dry_out_l;
        let delta_r = mixed[1] - dry_out_r;
        let active_l = mixed[0] + (delta_l - mixed[0]) * self.delta_mix;
        let active_r = mixed[1] + (delta_r - mixed[1]) * self.delta_mix;
        let out_l = active_l + (dry_out_l - active_l) * self.bypass_mix;
        let out_r = active_r + (dry_out_r - active_r) * self.bypass_mix;

        if self.display_enabled {
            self.stft.push_display_output(out_l, out_r);
        }
        (out_l, out_r)
    }

    fn publish_display(&mut self, display_bins: usize, bypassed: bool) {
        self.shared
            .gr_db
            .store(self.drive.reduction_db() as f32, Ordering::Relaxed);
        let peak_db = self.drive.take_out_peak_db() as f32;
        self.shared.out_peak_db.store(peak_db, Ordering::Relaxed);

        let fall = spectrum_fall_db(self.stft.hop_size() as f32);
        if let Ok(mut lock) = self.shared.spectrum_in_db.try_write() {
            if self.spectrum_reset_pending || lock.len() != display_bins {
                lock.clear();
                lock.resize(display_bins, -120.0);
                self.spectrum_reset_pending = false;
            }
            if self.display_fresh_samples_remaining == 0 {
                for (k, slot) in lock.iter_mut().enumerate() {
                    let db = linear_to_db(self.stft.mag_in[k + 1]) as f32;
                    *slot = peak_hold(*slot, db, fall);
                }
            }
        }
        if let Ok(mut lock) = self.shared.spectrum_out_db.try_write() {
            if lock.len() != display_bins {
                lock.clear();
                lock.resize(display_bins, -120.0);
            }
            if self.display_fresh_samples_remaining == 0 {
                for (k, slot) in lock.iter_mut().enumerate() {
                    let src = if bypassed {
                        self.stft.mag_in[k + 1]
                    } else {
                        self.stft.mag_post[k + 1]
                    };
                    let db = linear_to_db(src) as f32;
                    *slot = peak_hold(*slot, db, fall);
                }
            }
        }
        if let Ok(mut lock) = self.shared.spectral_gain_db.try_write() {
            if lock.len() != display_bins {
                lock.clear();
                lock.resize(display_bins, 0.0);
            }
            if self.display_fresh_samples_remaining == 0 {
                for (k, slot) in lock.iter_mut().enumerate() {
                    *slot = if bypassed {
                        0.0
                    } else {
                        self.leveler.final_avg_db[k + 1] as f32
                    };
                }
            }
        }
        self.shared.display_revision.publish();
    }
}
