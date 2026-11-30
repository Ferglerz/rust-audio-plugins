/// Optional post-engine sag for OpenWurli.
pub(super) struct FastFinish {
    pub(super) sag_envelope: f32,
    sag_attack: f32,
    sag_release: f32,
}

impl FastFinish {
    pub(super) fn new(sample_rate: f32) -> Self {
        let mut finish = Self {
            sag_envelope: 0.0,
            sag_attack: 0.0,
            sag_release: 0.0,
        };
        finish.set_sample_rate(sample_rate);
        finish
    }

    pub(super) fn set_sample_rate(&mut self, sample_rate: f32) {
        let sample_rate = sample_rate.max(1.0);
        self.sag_attack = 1.0 - (-1.0 / (0.008 * sample_rate)).exp();
        self.sag_release = 1.0 - (-1.0 / (0.150 * sample_rate)).exp();
    }

    pub(super) fn reset(&mut self) {
        self.sag_envelope = 0.0;
    }

    pub(super) fn process(&mut self, output: &mut [f32], sag_enabled: bool) {
        if !sag_enabled {
            self.sag_envelope = 0.0;
            return;
        }
        for sample in output {
            let magnitude = sample.abs();
            let coefficient = if magnitude > self.sag_envelope {
                self.sag_attack
            } else {
                self.sag_release
            };
            self.sag_envelope += coefficient * (magnitude - self.sag_envelope);
            *sample /= 1.0 + 12.0 * self.sag_envelope;
        }
    }
}
