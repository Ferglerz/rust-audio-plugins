//! Modal observations of a struck beam, in physical displacement coordinates.
use crate::instrument::rotate;
use std::f64::consts::TAU;

/// Advance a hammer in unilateral Hertz contact, returning its new state and
/// the contact force in newtons. The state holds position and velocity in SI
/// units. The beam displacement is evaluated only while a hammer is present.
#[inline]
pub fn step_hammer_contact(
    hammer: Option<(f64, f64)>,
    hit_displacement: impl FnOnce() -> f64,
    stiffness: f64,
    mass_kg: f64,
    step_s: f64,
) -> (Option<(f64, f64)>, f64) {
    let Some((position, velocity)) = hammer else {
        return (None, 0.);
    };
    let compression = position - hit_displacement();
    if compression < 0. {
        return (None, 0.);
    }
    let force = stiffness * compression * compression.sqrt();
    let velocity = velocity - step_s * force / mass_kg;
    (Some((position + step_s * velocity, velocity)), force)
}

pub struct BeamMode {
    stock: (f64, f64),
    step_s: f64,
    omega: f64,
    sin: f64,
    cos: f64,
    q: f64,
    quadrature: f64,
    hit: f64,
    impulse_to_quadrature: f64,
    sensed: f64,
    other: f64,
}

impl BeamMode {
    pub fn new(f: f64, rate: f64, t60: f64, hit: f64, sensed: f64, other: f64) -> Self {
        let omega = TAU * f;
        let gain = 10_f64.powf(-3. / (t60 * rate));
        let (s, c) = (omega / rate).sin_cos();
        Self {
            stock: (s * gain, c * gain),
            step_s: rate.recip(),
            omega,
            sin: s * gain,
            cos: c * gain,
            q: 0.,
            quadrature: 0.,
            hit,
            impulse_to_quadrature: hit / omega,
            sensed,
            other,
        }
    }
    pub fn tune(&mut self, wear: crate::wear::Wear) {
        (self.sin, self.cos) = wear.mode(self.stock.0, self.stock.1, self.step_s, self.omega);
    }
    pub fn step(&mut self, impulse: f64, damping: f64) {
        self.quadrature += self.impulse_to_quadrature * impulse;
        let (q, v) = rotate(self.q, self.quadrature, self.sin, self.cos);
        self.q = damping * q;
        self.quadrature = damping * v;
    }
    #[inline]
    pub fn hit_displacement(&self) -> f64 {
        self.q * self.hit
    }
    #[inline]
    pub fn sensed_displacement(&self) -> f64 {
        self.q * self.sensed
    }
    #[inline]
    pub fn return_displacement(&self) -> f64 {
        self.q * self.other
    }
    pub fn speed_bound(&self) -> f64 {
        (self.q.abs() + self.quadrature.abs()) * self.omega * (self.sensed.abs() + self.other.abs())
    }
    pub fn clear(&mut self) {
        self.q = 0.;
        self.quadrature = 0.;
    }
}

/// Structure-of-arrays bank of `N` struck-beam modes for tight vectorizable stepping.
pub struct BeamBank<const N: usize> {
    stock: [(f64, f64); N],
    step_s: [f64; N],
    omega: [f64; N],
    sin: [f64; N],
    cos: [f64; N],
    q: [f64; N],
    quadrature: [f64; N],
    hit: [f64; N],
    impulse_to_quadrature: [f64; N],
    sensed: [f64; N],
    other: [f64; N],
}

impl<const N: usize> BeamBank<N> {
    pub fn from_modes(modes: [BeamMode; N]) -> Self {
        Self {
            stock: std::array::from_fn(|i| modes[i].stock),
            step_s: std::array::from_fn(|i| modes[i].step_s),
            omega: std::array::from_fn(|i| modes[i].omega),
            sin: std::array::from_fn(|i| modes[i].sin),
            cos: std::array::from_fn(|i| modes[i].cos),
            q: std::array::from_fn(|i| modes[i].q),
            quadrature: std::array::from_fn(|i| modes[i].quadrature),
            hit: std::array::from_fn(|i| modes[i].hit),
            impulse_to_quadrature: std::array::from_fn(|i| modes[i].impulse_to_quadrature),
            sensed: std::array::from_fn(|i| modes[i].sensed),
            other: std::array::from_fn(|i| modes[i].other),
        }
    }

    pub fn tune(&mut self, wear: crate::wear::Wear) {
        for (i, &(sn, cs)) in self.stock.iter().enumerate() {
            (self.sin[i], self.cos[i]) = wear.mode(sn, cs, self.step_s[i], self.omega[i]);
        }
    }

    #[inline]
    pub fn step(&mut self, impulse: f64, damping: f64) {
        for i in 0..N {
            let v0 = self.quadrature[i] + self.impulse_to_quadrature[i] * impulse;
            let (q, v) = rotate(self.q[i], v0, self.sin[i], self.cos[i]);
            self.q[i] = damping * q;
            self.quadrature[i] = damping * v;
        }
    }

    #[inline]
    pub fn hit_displacement(&self) -> f64 {
        let mut sum = 0.;
        for i in 0..N {
            sum += self.q[i] * self.hit[i];
        }
        sum
    }

    #[inline]
    pub fn sensed_displacement(&self) -> f64 {
        let mut sum = 0.;
        for i in 0..N {
            sum += self.q[i] * self.sensed[i];
        }
        sum
    }

    #[inline]
    pub fn return_displacement(&self) -> f64 {
        let mut sum = 0.;
        for i in 0..N {
            sum += self.q[i] * self.other[i];
        }
        sum
    }

    #[inline]
    pub fn all_speed_below(&self, limit: f64) -> bool {
        for i in 0..N {
            let bound = (self.q[i].abs() + self.quadrature[i].abs())
                * self.omega[i]
                * (self.sensed[i].abs() + self.other[i].abs());
            if bound >= limit {
                return false;
            }
        }
        true
    }

    pub fn clear(&mut self) {
        self.q = [0.; N];
        self.quadrature = [0.; N];
    }
}

pub fn beam_shape(beta: f64, x: f64) -> f64 {
    let sigma = (beta.cosh() + beta.cos()) / (beta.sinh() + beta.sin());
    let shape = |r: f64| r.cosh() - r.cos() - sigma * (r.sinh() - r.sin());
    shape(beta * x) / shape(beta)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separating_hammer_exerts_no_force_and_compression_slows_it() {
        assert_eq!(
            step_hammer_contact(Some((0., 1.)), || 0.1, 20., 1., 0.01),
            (None, 0.)
        );
        let (hammer, force) = step_hammer_contact(Some((0.25, 1.)), || 0., 20., 1., 0.01);
        assert_eq!(force, 2.5);
        assert_eq!(hammer.unwrap().1, 0.975);
        assert_eq!(beam_shape(1.875104, 0.), 0.);
        assert_eq!(beam_shape(1.875104, 1.), 1.);
    }
}
