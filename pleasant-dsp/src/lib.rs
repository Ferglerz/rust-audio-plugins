//! Host-independent numerical and DSP primitives.

pub mod axis;
pub mod beam;
pub mod circuit;
pub mod envelope;
pub mod filters;
pub mod instrument;
pub mod interpolation;
pub mod piezo;
pub mod spectrum;
#[cfg(feature = "struck-string")]
pub mod struck_string;
pub mod sympathetic;
pub mod tempo;
pub mod units;
pub mod wear;

pub mod struck_keys;

/// Prevent non-finite host samples from poisoning recursive DSP state.
#[inline]
pub fn finite_or_zero<T: Copy + Default + Into<f64>>(sample: T) -> T {
    if sample.into().is_finite() { sample } else { T::default() }
}

/// Flush IEEE-754 subnormal values to zero to avoid slow recursive tails.
#[inline]
pub fn flush_subnormal_f32(sample: f32) -> f32 {
    if sample.is_subnormal() { 0.0 } else { sample }
}

/// Flush IEEE-754 subnormal values to zero to avoid slow recursive tails.
#[inline]
pub fn flush_subnormal_f64(sample: f64) -> f64 {
    if sample.is_subnormal() { 0.0 } else { sample }
}

/// Flush samples whose magnitude is below `threshold` to zero.
#[inline]
pub fn flush_below_f32(sample: f32, threshold: f32) -> f32 {
    if sample.abs() < threshold { 0.0 } else { sample }
}

/// Flush samples whose magnitude is below `threshold` to zero.
#[inline]
pub fn flush_below_f64(sample: f64, threshold: f64) -> f64 {
    if sample.abs() < threshold { 0.0 } else { sample }
}
