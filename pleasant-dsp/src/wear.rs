//! Deterministic wear on a physical key. Nothing in here runs per sample.
#[derive(Clone, Copy, Default)]
pub struct Age {
    amount: f64,
    model: u32,
    reset: u32,
}

impl Age {
    /// The model is the actual action/era, independent of any external effects.
    pub fn new(amount: f32, model: u32, reset: u32) -> Self {
        Self {
            amount: f64::from(crate::finite_or_zero(amount).clamp(0., 1.)),
            model,
            reset,
        }
    }
}

pub struct KeyboardWear {
    age: Age,
    strikes: [u32; 128],
}

impl Default for KeyboardWear {
    fn default() -> Self {
        Self {
            age: Age::default(),
            strikes: [0; 128],
        }
    }
}

/// Alignment and tuning belong to the key. Touch and fatigue also vary by strike.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Wear {
    pub touch: f64,
    /// Stable seating offset of the reed, tine or felt. Never changes per hit.
    pub alignment: f64,
    pub fatigue: f64,
    pub cents: f64,
}

impl Wear {
    pub fn ratio(self) -> f64 {
        if self.cents == 0. {
            1.
        } else {
            (self.cents / 1200.).exp2()
        }
    }

    pub fn damping(self) -> f64 {
        1. - 0.76 * self.fatigue
    }

    /// Compacted contact faces are stiffer. A deeply grooved or fraying
    /// face has more give. Both tendencies stay local to the physical key.
    pub fn stiffness(self) -> f64 {
        1. + 0.65 * self.fatigue + 1.10 * self.alignment
    }

    /// Additional amplitude loss in nepers/s. A poorly seated mount or a
    /// dirty string dissipates energy, especially in higher bending modes.
    /// This is a voicing range, not a measured material ageing law.
    pub fn loss_at(self, hz: f64) -> f64 {
        let loss = self.fatigue * (1.2 + 0.9 * self.fatigue);
        loss * (1. + 4. * hz / (3000. + hz))
    }

    /// Apply loss to the oscillator radius independently of the pitch angle.
    /// Always start from the factory rotation, even on a rapid repeat.
    pub fn mode(self, sin: f64, cos: f64, step_s: f64, omega: f64) -> (f64, f64) {
        if self.fatigue == 0. {
            return (sin, cos);
        }
        let radius = (-step_s * self.loss_at(omega / std::f64::consts::TAU)).exp();
        let (s, c) = self.rotation(sin, cos);
        (radius * s, radius * c)
    }

    /// Uneven transfer from the key to the hammer, tip or pad.
    pub fn velocity(self, speed: f32) -> f32 {
        speed * (1. + 0.24 * self.touch - 0.12 * self.fatigue) as f32
    }

    /// Rotate about the original coefficients each time, preserving the radius.
    pub fn rotation(self, sin: f64, cos: f64) -> (f64, f64) {
        if self.cents == 0. {
            return (sin, cos);
        }
        let (s, c) = ((self.ratio() - 1.) * sin.atan2(cos)).sin_cos();
        (sin * c + cos * s, cos * c - sin * s)
    }
}

// Integer mixing makes the sequence independent of clock time, buffer boundaries,
// voice stealing, and the order in which other keys in a chord arrive.
fn signed(mut n: u32) -> f64 {
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb352d);
    n ^= n >> 15;
    n = n.wrapping_mul(0x846ca68b);
    n ^= n >> 16;
    f64::from(n) * (2. / f64::from(u32::MAX)) - 1.
}

impl KeyboardWear {
    pub fn set_age(&mut self, age: Age) {
        if age.reset != self.age.reset || age.model != self.age.model {
            self.strikes.fill(0);
        }
        self.age = age;
    }

    /// Call exactly once when an action accepts a new strike, including auditions.
    pub fn strike(&mut self, note: u8) -> Wear {
        let amount = self.age.amount;
        if amount == 0. {
            return Wear::default();
        }
        let count = &mut self.strikes[usize::from(note)];
        *count = count.wrapping_add(1);
        let key = self
            .age
            .model
            .wrapping_mul(131)
            .wrapping_add(u32::from(note));
        let hit = key ^ count.wrapping_mul(0x9e3779b9);
        let bias = signed(key ^ 0x16716d4b);
        let tuning = signed(key ^ 0xc72189ab);
        // Each action has its own degree of wear, with a smaller component
        // from imperfect reseating. Keep an audible floor on even the best keys.
        let severity = amount * (1.25 - 0.25 * amount);
        let drift = (2. * amount - 1.).max(0.);
        Wear {
            touch: severity * (0.85 * bias + 0.15 * signed(hit)),
            alignment: severity * signed(key ^ 0x7867261b),
            fatigue: severity
                * (0.76 + 0.18 * signed(key ^ 0xfaaf1741) + 0.06 * signed(hit ^ 0xabc5)),
            // A stable bias per key. The drift starts smoothly above halfway.
            cents: 2.
                * drift
                * drift
                * (3. - 2. * drift)
                * tuning.signum()
                * (0.35 + 0.65 * tuning.abs()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wear_is_repeatable_and_tuning_is_stable() {
        let mut keys = KeyboardWear::default();
        assert_eq!(keys.strike(60), Wear::default());
        for model in 0..32 {
            for amount in [0.25, 0.5, 0.5001, 0.75, 1.] {
                keys.set_age(Age::new(amount, model, 1));
                for n in 0..128 {
                    let first = keys.strike(n);
                    let second = keys.strike(n);
                    assert_ne!(first.touch, second.touch);
                    assert_ne!(first.fatigue, second.fatigue);
                    assert_eq!(first.alignment, second.alignment);
                    assert_eq!(first.cents, second.cents);
                    assert!(first.stiffness() > 0.);
                    assert!(first.cents.abs() <= 2.);
                    if amount == 1. {
                        assert!(first.cents.abs() >= 0.7);
                    }
                    if amount <= 0.5 {
                        assert_eq!(first.ratio(), 1.);
                    } else {
                        assert_ne!(first.cents, 0.);
                    }
                }
            }
            keys.set_age(Age::new(1., model, 2));
            let original = keys.strike(60);
            keys.set_age(Age::new(1., model, 3));
            keys.strike(61);
            assert_eq!(original, keys.strike(60));
        }
    }

    #[test]
    fn worn_contacts_can_harden_or_soften_and_high_modes_lose_energy_first() {
        let mut keys = KeyboardWear::default();
        let mut soft = false;
        let mut hard = false;
        keys.set_age(Age::new(1., 0, 1));
        for n in 33..=96 {
            let wear = keys.strike(n);
            soft |= wear.stiffness() < 0.7;
            hard |= wear.stiffness() > 1.5;
            let radius = |hz: f64| {
                let omega = std::f64::consts::TAU * hz;
                let (sin, cos) = (omega / 48000.).sin_cos();
                let (s, c) = wear.mode(sin, cos, 1. / 48000., omega);
                s.hypot(c)
            };
            assert!(radius(100.) < 1.);
            assert!(radius(5000.) < radius(100.));
        }
        assert!(soft && hard);
    }
}
