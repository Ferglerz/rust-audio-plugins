/// Convert decibels to a linear amplitude ratio.
#[inline]
pub fn db_to_linear(db: f64) -> f64 {
    10.0_f64.powf(db / 20.0)
}

/// Single-precision amplitude conversion for native f32 signal paths.
#[inline]
pub fn db_to_gain(db: f32) -> f32 {
    10.0_f32.powf(db / 20.0)
}

#[inline]
pub fn gain_to_db(gain: f32) -> f32 {
    20.0 * gain.log10()
}

/// Convert a linear amplitude ratio to decibels using pleasant-ui's legacy floor.
#[inline]
pub fn linear_to_db(lin: f64) -> f64 {
    linear_to_db_with_floor(lin, 1.0e-9)
}

/// Convert a linear amplitude ratio to decibels with an explicit floor.
#[inline]
pub fn linear_to_db_with_floor(lin: f64, floor: f64) -> f64 {
    20.0 * lin.max(floor).log10()
}

/// Convert a pitch offset in semitones to a frequency ratio.
#[inline]
pub fn semitone_ratio(semitones: f32) -> f32 {
    2.0_f32.powf(semitones / 12.0)
}

/// Constant-power stereo pan law for `pan` in `-1.0..=1.0`.
#[inline]
pub fn equal_power_pan(pan: f32) -> [f32; 2] {
    let angle = (pan.clamp(-1.0, 1.0) * 0.5 + 0.5) * std::f32::consts::FRAC_PI_2;
    [angle.cos(), angle.sin()]
}

/// Fast Padé (3,3) approximation of `tanh(x)` clamped to `[-1, 1]` beyond `±3`.
#[inline]
pub fn fast_tanh_f32(x: f32) -> f32 {
    if x <= -3.0 {
        -1.0
    } else if x >= 3.0 {
        1.0
    } else {
        let x2 = x * x;
        x * (27.0 + x2) / (27.0 + 9.0 * x2)
    }
}

/// Fast Padé (3,3) approximation of `tanh(x)` clamped to `[-1, 1]` beyond `±3`.
#[inline]
pub fn fast_tanh_f64(x: f64) -> f64 {
    if x <= -3.0 {
        -1.0
    } else if x >= 3.0 {
        1.0
    } else {
        let x2 = x * x;
        x * (27.0 + x2) / (27.0 + 9.0 * x2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions_preserve_legacy_values() {
        for db in [-60.0, -18.0, 0.0, 6.0, 24.0] {
            assert!((linear_to_db(db_to_linear(db)) - db).abs() < 1.0e-10);
        }
        assert_eq!(linear_to_db(0.0), -180.0);
        assert_eq!(linear_to_db_with_floor(0.0, 1.0e-12), -240.0);
    }

    #[test]
    fn pitch_pan_and_fast_tanh_match_expectations() {
        assert!((semitone_ratio(12.0) - 2.0).abs() < 1.0e-6);
        assert!((semitone_ratio(-12.0) - 0.5).abs() < 1.0e-6);

        let [l, r] = equal_power_pan(0.0);
        assert!((l * l + r * r - 1.0).abs() < 1.0e-6);
        assert!((l - r).abs() < 1.0e-6);
        assert_eq!(equal_power_pan(-1.0)[0], 1.0);
        assert!((equal_power_pan(1.0)[1] - 1.0).abs() < 1.0e-6);

        let mut prev = -1.0_f64;
        for step in -40..=40 {
            let x = step as f64 * 0.1;
            let approx64 = fast_tanh_f64(x);
            let approx32 = fast_tanh_f32(x as f32);
            assert!(approx64 >= prev);
            prev = approx64;
            assert!((approx64 - x.tanh()).abs() < 0.025, "x={x}, approx={approx64}");
            assert!((approx32 - (x as f32).tanh()).abs() < 0.025);
        }
        assert_eq!(fast_tanh_f32(-5.0), -1.0);
        assert_eq!(fast_tanh_f32(5.0), 1.0);
    }
}
