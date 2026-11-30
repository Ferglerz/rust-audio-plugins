use crate::{
    dsp::{
        constants::MAX_FFT_SIZE,
        fft_analyzer::FftAnalyzer,
        filter_bank::FilterBank,
        leveling::LevelingProcessor,
        ring_buffer::{AnalysisRing, DelayLine},
        telemetry::Shared,
        tilt::calculate_tilt_multiplier_scaled,
    },
    strength::PreparedStrengthCurve,
};
use pleasant_dsp::{
    spectrum::{peak_hold, spectrum_fall_db},
    units::{db_to_linear, linear_to_db},
};
use std::sync::{atomic::Ordering, Arc};

const FFT_SIZES: [usize; 7] = [128, 256, 512, 1024, 2048, 4096, 8192];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineSettings {
    pub fft_size: usize,
    pub bypassed: bool,
    pub tilt: f64,
    pub tilt_frequency_hz: f64,
    pub contrast_db: f64,
    pub max_change_db: f64,
    pub output_gain_db: f64,
    pub mid_side: bool,
    pub input_rms_ms: f64,
    pub minimum_operating_db: f64,
    pub maximum_operating_db: f64,
    pub stereo_link: f64,
    pub neighbor_radius: usize,
    pub attack_ms: f64,
    pub release_ms: f64,
}

pub struct Engine {
    pub shared: Arc<Shared>,
    pub sample_rate: f64,
    pub fft_size: usize,
    pub hop_size: usize,
    pub hop_counter: usize,
    pub analysis_delay: usize,
    delay_l: DelayLine,
    delay_r: DelayLine,
    ring_l: AnalysisRing,
    ring_r: AnalysisRing,
    analyzer: FftAnalyzer,
    prepared_analyzers: Vec<FftAnalyzer>,
    leveler: LevelingProcessor,
    filter_bank: FilterBank,
    filter_bank_r: FilterBank,
    window_samples_l: Vec<f64>,
    window_samples_r: Vec<f64>,
    target_gains: Vec<f64>,
    target_gains_r: Vec<f64>,
    contrast_ratios: Vec<f64>,
    radii: Vec<usize>,
    nodes: Arc<PreparedStrengthCurve>,
    curve_grid: Option<(usize, u64)>,
    curve_default_radius: Option<usize>,
    display_enabled: bool,
    display_fresh_samples_remaining: usize,
    spectrum_reset_pending: bool,
    last_analysis_settings: Option<EngineSettings>,
    last_output_gain_db: f64,
    output_gain_linear: f64,
    mid_side: bool,
}

impl Engine {
    pub fn new(shared: Arc<Shared>, sample_rate: f64) -> Self {
        let fft_size = 512;
        let hop_size = fft_size / 2;
        let analysis_delay = hop_size;

        let mut filter_bank = FilterBank::new();
        filter_bank.init_frequencies(fft_size, sample_rate);
        let mut filter_bank_r = FilterBank::new();
        filter_bank_r.init_frequencies(fft_size, sample_rate);
        let prepared_analyzers = FFT_SIZES
            .into_iter()
            .filter(|size| *size != fft_size)
            .map(FftAnalyzer::new)
            .collect();
        shared
            .sample_rate
            .store(sample_rate as f32, Ordering::Relaxed);
        shared.fft_size.store(fft_size, Ordering::Relaxed);
        let nodes = shared.node_snapshot().unwrap_or_default();

        Self {
            shared,
            sample_rate,
            fft_size,
            hop_size,
            hop_counter: 0,
            analysis_delay,
            delay_l: DelayLine::new(),
            delay_r: DelayLine::new(),
            ring_l: AnalysisRing::new(),
            ring_r: AnalysisRing::new(),
            analyzer: FftAnalyzer::new(fft_size),
            prepared_analyzers,
            leveler: LevelingProcessor::new(),
            filter_bank,
            filter_bank_r,
            window_samples_l: vec![0.0; MAX_FFT_SIZE],
            window_samples_r: vec![0.0; MAX_FFT_SIZE],
            target_gains: vec![1.0; MAX_FFT_SIZE / 2],
            target_gains_r: vec![1.0; MAX_FFT_SIZE / 2],
            contrast_ratios: vec![1.0; MAX_FFT_SIZE / 2],
            radii: vec![1; MAX_FFT_SIZE / 2],
            nodes,
            curve_grid: None,
            curve_default_radius: None,
            display_enabled: true,
            display_fresh_samples_remaining: 0,
            spectrum_reset_pending: true,
            last_analysis_settings: None,
            last_output_gain_db: 0.0,
            output_gain_linear: 1.0,
            mid_side: false,
        }
    }

    pub fn reset(&mut self) {
        self.delay_l.reset();
        self.delay_r.reset();
        self.ring_l.reset();
        self.ring_r.reset();
        self.analyzer.reset();
        self.leveler.reset();
        self.last_analysis_settings = None;
        self.filter_bank.reset();
        self.filter_bank_r.reset();
        self.hop_counter = 0;
        self.spectrum_reset_pending = true;
        self.display_fresh_samples_remaining = self.fft_size;
        if let Ok(mut lock) = self.shared.spectrum_mags_db.try_write() {
            lock.fill(-120.0);
        }
    }

    pub fn latency(&self) -> u32 {
        self.analysis_delay as u32
    }

    /// Called once per host block; spectral processing continues with the editor closed.
    pub fn set_display_enabled(&mut self, enabled: bool) {
        if enabled && !self.display_enabled {
            self.spectrum_reset_pending = true;
            self.display_fresh_samples_remaining = self.fft_size;
            if let Ok(mut spectrum) = self.shared.spectrum_mags_db.try_write() {
                spectrum.fill(-120.0);
                self.spectrum_reset_pending = false;
            }
        }
        self.display_enabled = enabled;
    }

    fn update_strength_curves(&mut self, default_radius: usize) -> bool {
        let changed = self.shared.refresh_node_snapshot(&mut self.nodes);
        let grid = (self.fft_size, self.sample_rate.to_bits());
        let grid_changed = self.curve_grid != Some(grid);
        let radius_changed = self.curve_default_radius != Some(default_radius);
        let half = self.fft_size / 2;
        let bin_hz = self.sample_rate / self.fft_size as f64;
        if changed || grid_changed {
            self.nodes
                .fill_bin_weights(half, bin_hz, &mut self.contrast_ratios);
        }
        if changed || grid_changed || radius_changed {
            self.nodes
                .fill_bin_radii(half, bin_hz, default_radius, &mut self.radii);
        }
        self.curve_grid = Some(grid);
        self.curve_default_radius = Some(default_radius);
        changed
    }

    pub fn set_fft_size(&mut self, new_size: usize) {
        if self.fft_size == new_size {
            return;
        }
        let Some(index) = self
            .prepared_analyzers
            .iter()
            .position(|analyzer| analyzer.fft_size == new_size)
        else {
            return;
        };
        std::mem::swap(&mut self.analyzer, &mut self.prepared_analyzers[index]);
        self.analyzer.reset();
        self.last_analysis_settings = None;
        self.fft_size = new_size;
        self.spectrum_reset_pending = true;
        self.display_fresh_samples_remaining = new_size;
        self.hop_size = new_size / 2;
        self.analysis_delay = self.hop_size;
        self.hop_counter = 0;
        self.filter_bank
            .init_frequencies(new_size, self.sample_rate);
        self.filter_bank_r
            .init_frequencies(new_size, self.sample_rate);
        self.shared.fft_size.store(new_size, Ordering::Relaxed);
    }

    pub fn set_sample_rate(&mut self, srate: f64) {
        if self.sample_rate != srate {
            self.spectrum_reset_pending = true;
            self.display_fresh_samples_remaining = self.fft_size;
        }
        self.last_analysis_settings = None;
        self.sample_rate = srate;
        self.filter_bank.init_frequencies(self.fft_size, srate);
        self.filter_bank_r.init_frequencies(self.fft_size, srate);
        self.shared
            .sample_rate
            .store(srate as f32, Ordering::Relaxed);
    }

    pub fn tick(&mut self, in_l: f64, in_r: f64, settings: &EngineSettings) -> (f64, f64) {
        if settings.fft_size != self.fft_size {
            self.set_fft_size(settings.fft_size);
        }
        if settings.mid_side != self.mid_side {
            self.mid_side = settings.mid_side;
            self.analyzer.reset();
            self.leveler.reset();
            self.last_analysis_settings = None;
            self.filter_bank.reset();
            self.filter_bank_r.reset();
        }

        let bypassed = settings.bypassed;
        self.shared.is_bypassed.store(bypassed, Ordering::Relaxed);

        let tilt = settings.tilt;
        let tilt_freq_hz = settings.tilt_frequency_hz;
        let output_gain_db = settings.output_gain_db;

        // Push to analysis rings
        self.ring_l.push(in_l);
        self.ring_r.push(in_r);
        if self.display_enabled {
            self.display_fresh_samples_remaining =
                self.display_fresh_samples_remaining.saturating_sub(1);
        }

        // Delayed dry audio aligned to analysis window
        let delayed_l = self.delay_l.write_and_read(in_l, self.analysis_delay);
        let delayed_r = self.delay_r.write_and_read(in_r, self.analysis_delay);

        self.hop_counter += 1;
        if self.hop_counter >= self.hop_size {
            self.hop_counter = 0;
            let n = self.fft_size;
            let half = n / 2;
            let bin_hz = self.sample_rate / n as f64;
            let frame_dt = self.hop_size as f64 / self.sample_rate;

            self.ring_l.read_window(n, &mut self.window_samples_l[..n]);
            self.ring_r.read_window(n, &mut self.window_samples_r[..n]);

            let is_ms = settings.mid_side;
            let input_rms_ms = settings.input_rms_ms;

            self.analyzer.analyze(
                &self.window_samples_l[..n],
                &self.window_samples_r[..n],
                is_ms,
                input_rms_ms,
                frame_dt,
            );

            let min_operate_lin = db_to_linear(settings.minimum_operating_db);
            let max_operate_lin = db_to_linear(settings.maximum_operating_db);

            let stereo_link = settings.stereo_link;
            let default_radius = settings.neighbor_radius;
            let att_ms = settings.attack_ms;
            let rel_ms = settings.release_ms;

            let nodes_changed = self.update_strength_curves(default_radius);
            // The analyzer produces one filter design per hop. Interpolate its
            // audible response when a control moves, keeping the fixed-control
            // attack and release behavior of the leveler.
            let analysis_settings = EngineSettings {
                output_gain_db: 0.0,
                ..*settings
            };
            let moved = self
                .last_analysis_settings
                .replace(analysis_settings)
                .is_some_and(|old| old != analysis_settings || nodes_changed);
            let ramp_samples = if moved { self.hop_size } else { 0 };

            self.leveler.process(
                &self.analyzer.mag_l,
                &self.analyzer.mag_r,
                half,
                &self.radii[..half],
                &self.contrast_ratios[..half],
                db_to_linear(settings.contrast_db),
                stereo_link,
                settings.max_change_db,
                min_operate_lin,
                max_operate_lin,
                att_ms,
                rel_ms,
                frame_dt,
            );

            // Map leveler gains to filter bank
            let filter_count = self.filter_bank.filters.len();

            let tilt_amount = tilt * 0.01;
            for i in 0..filter_count {
                let center_hz = self.filter_bank.filters[i].center_hz;
                let bin_idx = ((center_hz / bin_hz.max(1e-6)).floor() as usize).min(half - 1);

                let tilt_mult_scaled = calculate_tilt_multiplier_scaled(
                    center_hz,
                    tilt_freq_hz,
                    tilt_amount,
                    self.sample_rate,
                );
                // The leveler already blends each channel toward the linked target.
                for (target, raw_gain_db) in [
                    (
                        &mut self.target_gains[i],
                        self.leveler.smoothed_gain_db_l[bin_idx],
                    ),
                    (
                        &mut self.target_gains_r[i],
                        self.leveler.smoothed_gain_db_r[bin_idx],
                    ),
                ] {
                    let db = (raw_gain_db * tilt_mult_scaled)
                        .clamp(-settings.max_change_db, settings.max_change_db);
                    *target = db_to_linear(db);
                }
            }

            let max_ratio = db_to_linear(settings.max_change_db);
            self.filter_bank.set_filter_gains_ramped(
                &self.target_gains[..filter_count],
                self.sample_rate,
                max_ratio,
                ramp_samples,
            );
            self.filter_bank_r.set_filter_gains_ramped(
                &self.target_gains_r[..filter_count],
                self.sample_rate,
                max_ratio,
                ramp_samples,
            );

            // Only display publication is optional: the FFT above drives the audio.
            if self.display_enabled {
                if let Ok(mut lock) = self.shared.spectrum_mags_db.try_write() {
                    if self.spectrum_reset_pending {
                        lock.fill(-120.0);
                        self.spectrum_reset_pending = false;
                    }
                    if self.display_fresh_samples_remaining == 0 {
                        if lock.len() != half {
                            lock.clear();
                            lock.resize(half, -120.0);
                        }
                        let fall = spectrum_fall_db(self.hop_size as f32);
                        for k in 0..half {
                            let avg = 0.5 * (self.analyzer.mag_l[k] + self.analyzer.mag_r[k]);
                            let db = linear_to_db(avg) as f32;
                            lock[k] = peak_hold(lock[k], db, fall);
                        }
                    }
                }
                if let Ok(mut lock) = self.shared.filter_display.try_write() {
                    lock.clear();
                    for (l, r) in self
                        .filter_bank
                        .filters
                        .iter()
                        .zip(&self.filter_bank_r.filters)
                    {
                        let db = 0.5 * (linear_to_db(l.gain_linear) + linear_to_db(r.gain_linear));
                        lock.push((l.center_hz as f32, db as f32));
                    }
                }
            }
        }

        if bypassed {
            return (delayed_l, delayed_r);
        }

        let (domain_l, domain_r) = if self.mid_side {
            (0.5 * (delayed_l + delayed_r), 0.5 * (delayed_l - delayed_r))
        } else {
            (delayed_l, delayed_r)
        };
        let filtered_l = self.filter_bank.process_mono(domain_l);
        let filtered_r = self.filter_bank_r.process_mono(domain_r);
        let (wet_l, wet_r) = if self.mid_side {
            (filtered_l + filtered_r, filtered_l - filtered_r)
        } else {
            (filtered_l, filtered_r)
        };
        if output_gain_db != self.last_output_gain_db {
            self.output_gain_linear = db_to_linear(output_gain_db);
            self.last_output_gain_db = output_gain_db;
        }
        (
            wet_l * self.output_gain_linear,
            wet_r * self.output_gain_linear,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strength::{radius_at, response_db, StrengthNode};

    fn assert_cached_curves(engine: &Engine, default_radius: usize) {
        let bin_hz = engine.sample_rate / engine.fft_size as f64;
        let nodes = engine.nodes.nodes();
        let coefficients: Vec<_> = nodes.iter().map(StrengthNode::coefficients).collect();
        for k in 0..engine.fft_size / 2 {
            let freq = (k as f64 + 0.5) * bin_hz;
            assert_eq!(
                engine.contrast_ratios[k],
                db_to_linear(response_db(&coefficients, freq))
            );
            assert_eq!(
                engine.radii[k],
                radius_at(nodes, freq, default_radius).round() as usize
            );
        }
    }

    #[test]
    fn cached_curves_follow_nodes_fft_sample_rate_and_default_radius() {
        let shared = Arc::new(Shared::new());
        let mut engine = Engine::new(Arc::clone(&shared), 44100.0);
        engine.update_strength_curves(3);
        assert_cached_curves(&engine, 3);
        let mut high = StrengthNode::new(1, 6000.0, 2.0);
        high.radius = 11;
        let mut low = StrengthNode::new(2, 500.0, 0.5);
        low.radius = 2;
        shared.publish_nodes(Arc::from([high.clone(), low.clone()]));
        for fft_size in FFT_SIZES {
            engine.set_fft_size(fft_size);
            for sample_rate in [44100.0, 96000.0] {
                engine.set_sample_rate(sample_rate);
                for default_radius in [1, 7, 12] {
                    engine.update_strength_curves(default_radius);
                    assert_cached_curves(&engine, default_radius);
                    engine.update_strength_curves(default_radius);
                    assert_cached_curves(&engine, default_radius);
                }
            }
        }
        low.gain_db = 0.0;
        low.radius = 9;
        shared.publish_nodes(Arc::from([high, low]));
        engine.update_strength_curves(4);
        assert_cached_curves(&engine, 4);
        shared.publish_nodes(Arc::from([]));
        engine.update_strength_curves(4);
        assert_cached_curves(&engine, 4);
    }
}
