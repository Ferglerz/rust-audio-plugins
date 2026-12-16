use super::*;

impl Engine {
    pub(crate) fn next_deadline(&mut self) -> Option<u64> {
        let performance_deadline = self.performance_arp_deadline();
        self.voices
            .iter()
            .flatten()
            .filter(|voice| !voice.layer)
            .map(|voice| voice.off)
            .chain(self.scheduled.iter().flatten().map(|event| event.at))
            .chain(self.layer_pending.iter().flatten().map(|event| event.0))
            // The arp clock and RNG also advance in the other modes.
            .chain(self.arp_deadline())
            .chain(performance_deadline)
            .chain(self.delay.deadline(
                self.now,
                self.beat,
                self.sample_rate as f64 * 60.0 / self.tempo,
            ))
            .chain(self.fx.deadline(self.fx_context()))
            .chain(self.smoothing_active().then_some(self.now))
            .min()
    }

    pub fn advance(&mut self, samples: usize, out: &mut impl FnMut(usize, Out)) {
        self.refresh_fx_lifetimes();
        self.refresh_fx_expression();
        self.refresh_arp_events();
        let mut offset = 0;
        while offset < samples {
            self.refresh_arp_events();
            let deadline = self.next_deadline().unwrap_or(u64::MAX);
            // Stop at MAX even when idle: tick owns the wrapping clock and
            // processes deadlines there before moving to zero.
            let quiet = deadline.saturating_sub(self.now).min(u64::MAX - self.now);
            let skip = quiet.min((samples - offset) as u64) as usize;
            self.now += skip as u64;
            self.beat += skip as f64 / (self.sample_rate as f64 * 60.0 / self.tempo);
            offset += skip;
            if offset < samples {
                // Retain voice-off, arp, and scheduled-slot ordering exactly.
                self.tick(&mut |event| out(offset, event));
                offset += 1;
            }
        }
    }

    pub fn tick(&mut self, out: &mut impl FnMut(Out)) {
        self.tick_route_smoothing(out);
        for i in 0..self.voices.len() {
            if self.voices[i].is_some_and(|v| !v.layer && v.off <= self.now) {
                self.end_voice(i, 0.0, out);
            }
        }
        self.tick_glissando(out);
        self.tick_automatic_arp(out);
        self.tick_performance_arp(out);
        self.tick_delay(out);
        for i in 0..self.scheduled.len() {
            if self.scheduled[i].is_some_and(|e| e.at <= self.now) {
                if let Some(e) = self.scheduled[i].take() {
                    self.strike_with_gate(e.note, e.velocity, e.duration, e.gate_step, out);
                }
            }
        }
        self.flush_fx(out);
        self.now = self.now.wrapping_add(1);
        self.beat += 1.0 / (self.sample_rate as f64 * 60.0 / self.tempo);
    }
}
