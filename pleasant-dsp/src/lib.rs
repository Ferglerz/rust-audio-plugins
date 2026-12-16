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

pub mod struck_keys;

/// Prevent non-finite host samples from poisoning recursive DSP state.
#[inline]
pub fn finite_or_zero<T: Copy + Default + Into<f64>>(sample: T) -> T {
    if sample.into().is_finite() { sample } else { T::default() }
}
