use crate::{
    network::{self, Network, Observer, Slot},
    params::SharedParams,
};
use std::sync::atomic::Ordering;

#[derive(Clone, Copy)]
pub struct Settings {
    pub strength: f32,
    pub voices: usize,
    pub threshold: f32,
    pub hold_ms: f32,
    pub fade_ms: f32,
    pub assist: f32,
}
impl Settings {
    pub fn from_params(p: &SharedParams) -> Self {
        Self {
            strength: if p.gain_bypass.value() {
                0.0
            } else {
                p.strength.value() * 0.01
            },
            voices: p.voices.value() as usize,
            threshold: p.threshold.value(),
            hold_ms: p.hold.value(),
            fade_ms: p.fade.value(),
            assist: p.assist.value() * 0.01,
        }
    }
}

#[derive(Default)]
pub struct Activity {
    pub active: bool,
    on_ms: f32,
    off_ms: f32,
}
impl Activity {
    pub fn update(&mut self, level: f32, threshold: f32, dt_ms: f32, hold_ms: f32) {
        if self.active {
            self.off_ms = if level < threshold - 3.0 {
                self.off_ms + dt_ms
            } else {
                0.0
            };
            if self.off_ms >= hold_ms {
                self.active = false;
                self.on_ms = 0.0;
            }
        } else {
            self.on_ms = if level >= threshold {
                self.on_ms + dt_ms
            } else {
                0.0
            };
            if self.on_ms >= 20.0 {
                self.active = true;
                self.off_ms = 0.0;
            }
        }
    }
}

#[derive(Default)]
pub struct Chorus {
    pub active: bool,
    quiet_ms: f32,
}
impl Chorus {
    pub fn update(&mut self, count: usize, limit: usize, dt_ms: f32, hold_ms: f32) {
        if limit == 0 {
            self.active = false;
            self.quiet_ms = 0.0;
        } else if count > limit {
            self.active = true;
            self.quiet_ms = 0.0;
        } else if self.active {
            self.quiet_ms += dt_ms;
            if self.quiet_ms >= hold_ms {
                self.active = false;
            }
        }
    }

    pub fn clear(&mut self) {
        self.active = false;
        self.quiet_ms = 0.0;
    }
}

#[derive(Default)]
pub struct Ramp {
    pub value: f32,
}
impl Ramp {
    pub fn tick(&mut self, target: f32, samples: f32) -> f32 {
        let step = 1.0 / samples.max(1.0);
        self.value += (target - self.value).clamp(-step, step);
        self.value
    }
}

pub fn assisted_threshold(threshold: f32, assist: f32, speech: f32) -> f32 {
    threshold
        - pleasant_dynamics::VOICE_THRESH_SHIFT_DB as f32
            * assist.clamp(0.0, 1.0)
            * speech.clamp(0.0, 1.0)
}

/// Uncapped share in dB. The 1e-9 ratio floor avoids an infinite value from a
/// silent input; it is not a user gain-reduction limit.
pub fn share_reduction(own: f32, total: f32) -> f32 {
    if !own.is_finite() || !total.is_finite() || total <= 1e-15 {
        return 0.0;
    }
    -pleasant_dsp::units::gain_to_db((own / total).clamp(1e-9, 1.0))
}

pub struct Engine {
    pub activity: Activity,
    pub chorus: Chorus,
    pub chorus_mix: Ramp,
    voice_mix: Ramp,
    strength: Ramp,
    engaged: Ramp,
    observer: Observer,
    pub active_count: usize,
    pub members: usize,
    pub conflict: bool,
    pub reduction: f32,
    last_reduction: f32,
    last_gain: f32,
    sample_rate: f32,
    envelope: f64,
    output_envelope: f64,
    envelope_coeff: f64,
    drums: bool,
    drum_attack: f64,
    drum_release: f64,
    fast_attack: f32,
    fast_release: f32,
    drum_target: f32,
    drum_current: f32,
    opening_coeff: f32,
    closing_coeff: f32,
    control_interval: u32,
    countdown: u32,
    share_target: f32,
    share_current: f32,
    weight: f32,
    stale_after: u64,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new(48_000.0, 512)
    }
}

impl Engine {
    pub fn new(sample_rate: f32, max_buffer: u32) -> Self {
        Self {
            activity: Activity::default(),
            chorus: Chorus::default(),
            chorus_mix: Ramp::default(),
            voice_mix: Ramp::default(),
            strength: Ramp::default(),
            engaged: Ramp::default(),
            observer: Observer::default(),
            active_count: 0,
            members: 0,
            conflict: false,
            reduction: 0.0,
            last_reduction: 0.0,
            last_gain: 1.0,
            sample_rate,
            envelope: 0.0,
            output_envelope: 0.0,
            drums: false,
            drum_attack: (-1.0 / (sample_rate as f64 * 0.001)).exp(),
            drum_release: (-1.0 / (sample_rate as f64 * 0.003)).exp(),
            fast_attack: 1.0 - (-1.0 / (sample_rate * 0.002)).exp(),
            fast_release: 1.0 - (-1.0 / (sample_rate * 0.015)).exp(),
            drum_target: 0.0,
            drum_current: 0.0,
            envelope_coeff: (-1.0 / (sample_rate as f64 * 0.015)).exp(),
            opening_coeff: 1.0 - (-1.0 / (sample_rate * 0.010)).exp(),
            closing_coeff: 1.0 - (-1.0 / (sample_rate * 0.080)).exp(),
            control_interval: (sample_rate * 0.005).round().max(1.0) as u32,
            countdown: 0,
            share_target: 0.0,
            share_current: 0.0,
            weight: 0.0,
            stale_after: (sample_rate * 0.5) as u64 + 2 * max_buffer as u64,
        }
    }

    pub fn reset(&mut self) {
        let stale_after = self.stale_after;
        *self = Self::new(self.sample_rate, 0);
        self.stale_after = stale_after;
    }

    pub fn input_db(&self) -> f32 {
        Self::power_db(self.envelope)
    }

    fn power_db(power: f64) -> f32 {
        (10.0 * power.max(1e-12).log10()) as f32
    }

    pub fn set_drums(&mut self, drums: bool) {
        self.drums = drums;
        self.control_interval = (self.sample_rate * if drums { 0.001 } else { 0.005 })
            .round()
            .max(1.0) as u32;
        self.countdown = self.countdown.min(self.control_interval - 1);
    }

    fn detector_coefficient(&self, power: f64, envelope: f64) -> f64 {
        if self.drums {
            if power > envelope {
                self.drum_attack
            } else {
                self.drum_release
            }
        } else {
            self.envelope_coeff
        }
    }

    pub fn analyze_output(&mut self, power: f64) {
        let coeff = self.detector_coefficient(power, self.output_envelope);
        self.output_envelope += (power.min(1e12) - self.output_envelope) * (1.0 - coeff);
        if self.output_envelope < 1e-24 {
            self.output_envelope = 0.0;
        }
    }

    pub fn analyze(&mut self, power: f64) -> bool {
        let coeff = self.detector_coefficient(power, self.envelope);
        self.envelope += (power.min(1e12) - self.envelope) * (1.0 - coeff);
        if self.envelope < 1e-24 {
            self.envelope = 0.0;
        }
        if self.countdown == 0 {
            self.countdown = self.control_interval - 1;
            true
        } else {
            self.countdown -= 1;
            false
        }
    }

    pub fn control(
        &mut self,
        network: &Network,
        slot: &Slot,
        mic: usize,
        speech: f32,
        bypass: bool,
        voice: bool,
        settings: Settings,
    ) {
        let dt_ms = self.control_interval as f32 / self.sample_rate * 1000.0;
        let threshold = if voice {
            assisted_threshold(settings.threshold, settings.assist, speech)
        } else {
            settings.threshold
        };
        if self.drums {
            // Percussive activity has no speech-onset debounce or long voice hold.
            if self.input_db() >= threshold {
                self.activity.active = true;
                self.activity.off_ms = 0.0;
            } else {
                self.activity
                    .update(self.input_db(), threshold, dt_ms, 20.0);
            }
        } else {
            self.activity
                .update(self.input_db(), threshold, dt_ms, settings.hold_ms);
        }
        let desired_weight = network.params.mics[mic].effective_weight();
        self.weight += (desired_weight - self.weight) * (1.0 - (-dt_ms / 20.0).exp());
        let own = (self.envelope.sqrt() as f32).max(1e-9) * pleasant_dsp::units::db_to_gain(self.weight);
        if bypass {
            slot.withdraw();
        } else {
            slot.publish(own, self.activity.active, voice);
        }
        let snapshot = self
            .observer
            .read(network, self.control_interval, self.stale_after);
        self.active_count = snapshot.active;
        self.members = snapshot.members;
        self.conflict = snapshot.conflicts & (1 << mic) != 0;
        let total = if voice {
            snapshot.voice_total
        } else {
            snapshot.other_total
        };
        let full_target = share_reduction(own, total);
        // Keep sustained non-drum sharing on its original envelope. Only the
        // extra reduction caused by drums takes the fast attack/release path.
        self.share_target = if !voice && !self.drums {
            share_reduction(own, (total - snapshot.drum_total).max(own))
        } else {
            full_target
        };
        self.drum_target = (full_target - self.share_target).max(0.0);
        if voice {
            self.chorus.update(
                snapshot.voice_active,
                settings.voices,
                dt_ms,
                settings.hold_ms,
            );
        } else {
            self.chorus.clear();
        }
        if network.params.spectral_bypass.value() {
            slot.input_db.store(self.input_db(), Ordering::Relaxed);
            slot.output_db
                .store(Self::power_db(self.output_envelope), Ordering::Relaxed);
            slot.reduction_db.store(self.reduction, Ordering::Relaxed);
        }
        slot.speech.store(speech, Ordering::Relaxed);
        slot.active
            .store(self.activity.active && !bypass, Ordering::Relaxed);
        slot.state.store(
            if bypass {
                network::BYPASSED
            } else if self.conflict {
                network::CONFLICT
            } else if !self.activity.active {
                network::QUIET
            } else if self.chorus_mix.value > 0.01 {
                network::CHORUS
            } else {
                network::MIXING
            },
            Ordering::Relaxed,
        );
    }

    pub fn gain(&mut self, settings: Settings, voice_group: bool, bypass: bool) -> f32 {
        let fade_samples = settings.fade_ms * 0.001 * self.sample_rate;
        let chorus_target = if voice_group {
            self.chorus.active as u8 as f32
        } else {
            0.0
        };
        let chorus = self.chorus_mix.tick(chorus_target, fade_samples);
        let open = self
            .voice_mix
            .tick(self.activity.active as u8 as f32, fade_samples);
        let strength = self.strength.tick(settings.strength, fade_samples);
        let engaged = self.engaged.tick(
            (!bypass && !self.conflict) as u8 as f32,
            self.sample_rate * 0.020,
        );
        let coefficient = if self.drums {
            if self.share_target < self.share_current {
                self.fast_attack
            } else {
                self.fast_release
            }
        } else if self.share_target < self.share_current {
            self.opening_coeff
        } else {
            self.closing_coeff
        };
        self.share_current += (self.share_target - self.share_current) * coefficient;
        let drum_coefficient = if self.drum_target > self.drum_current {
            self.fast_attack
        } else {
            self.fast_release
        };
        self.drum_current += (self.drum_target - self.drum_current) * drum_coefficient;
        // Chorus applies only to the Voice group. Active voice mics fade open.
        // Quiet voice mics keep their uncapped share. Strength scales that
        // reduction in dB. Other mics keep their own share.
        let shared = self.share_current + self.drum_current;
        let opened = if voice_group { chorus * open } else { 0.0 };
        self.reduction = (strength * engaged * shared * (1.0 - opened)).max(0.0);
        if self.reduction.to_bits() != self.last_reduction.to_bits() {
            self.last_reduction = self.reduction;
            self.last_gain = pleasant_dsp::units::db_to_gain(-self.reduction);
        }
        self.last_gain
    }
}
