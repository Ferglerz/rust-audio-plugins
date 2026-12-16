//! Experimental streaming model. Only the test host accepts an external path.
use crate::model::{load_session, run_prepared, BINS};
use ort::{
    session::Session,
    value::{Tensor, TensorElementType},
};
use rustfft::num_complex::Complex32;

const COMPONENTS: usize = BINS * 2;

pub(crate) struct VocalModel {
    session: Session,
    state_size: usize,
}

pub(crate) struct VocalTensors {
    pub spectrum: Tensor<f32>,
    estimates: Tensor<f32>,
    state: Tensor<f32>,
    next_state: Tensor<f32>,
}

pub(crate) struct Estimates<'a>(&'a [f32]);

impl VocalTensors {
    pub fn estimates(&self) -> Estimates<'_> {
        Estimates(self.estimates.extract_tensor().1)
    }
}

impl Estimates<'_> {
    /// Both residuals describe the previous normalized spectrum. Subtract
    /// them at that frame's original gain before applying the Strength knob.
    pub fn wet(&self, bin: usize, original: Complex32, restore: f64, dryness: f32) -> Complex32 {
        let subtract = |x: f32, idx: usize| {
            let late = self.0[idx] as f64;
            let early = self.0[COMPONENTS + idx] as f64;
            (x as f64 - (late + dryness as f64 * early) * restore) as f32
        };
        Complex32::new(
            subtract(original.re, 2 * bin),
            subtract(original.im, 2 * bin + 1),
        )
    }
}

impl VocalModel {
    #[cfg(test)]
    pub fn new(path: &std::path::Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_bytes(&bytes)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        if bytes.is_empty() {
            return Err("Rebuild the preview with VOCAL_MODEL pointing to a Vocal export".into());
        }
        let session = load_session(bytes)?;
        let metadata = session.metadata().map_err(|e| e.to_string())?;
        for (key, value) in [
            ("sample_rate", "48000"),
            ("fft", "960"),
            ("hop", "480"),
            ("delay_frames", "1"),
            ("residuals", "late,early"),
        ] {
            if metadata.custom(key).as_deref() != Some(value) {
                return Err(format!("Expected Vocal {key}={value}"));
            }
        }
        let state_size = metadata
            .custom("state_size")
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|n| *n > 0)
            .ok_or_else(|| "Missing or invalid Vocal state_size".to_owned())?;
        drop(metadata);
        let state_shape = [i64::try_from(state_size).map_err(|_| "Invalid Vocal state_size")?];
        let spec = [1, 1, BINS as i64, 2];
        let estimates = [1, 2, BINS as i64, 2];
        for (ports, name, shape) in [
            (session.inputs(), "spec", &spec[..]),
            (session.inputs(), "state_in", &state_shape[..]),
            (session.outputs(), "estimates", &estimates[..]),
            (session.outputs(), "state_out", &state_shape[..]),
        ] {
            if !ports.iter().any(|port| {
                port.name() == name
                    && port.dtype().tensor_type() == Some(TensorElementType::Float32)
                    && port
                        .dtype()
                        .tensor_shape()
                        .is_some_and(|dims| &dims[..] == shape)
            }) {
                return Err(format!("Expected Vocal {name} to be float32 {shape:?}"));
            }
        }
        Ok(Self {
            session,
            state_size,
        })
    }

    pub fn tensors(&mut self) -> Result<VocalTensors, String> {
        let state = || Tensor::from_array(([self.state_size], vec![0.; self.state_size]));
        let mut tensors = (|| -> ort::Result<_> {
            Ok(VocalTensors {
                spectrum: Tensor::from_array(([1, 1, BINS, 2], vec![0.; COMPONENTS]))?,
                estimates: Tensor::from_array(([1, 2, BINS, 2], vec![0.; 2 * COMPONENTS]))?,
                state: state()?,
                next_state: state()?,
            })
        })()
        .map_err(|e| e.to_string())?;
        for _ in 0..5 {
            if !self.run(&mut tensors) {
                return Err("Vocal model warm-up failed".into());
            }
        }
        self.reset(&mut tensors);
        Ok(tensors)
    }

    pub fn reset(&self, tensors: &mut VocalTensors) {
        tensors.state.extract_tensor_mut().1.fill(0.);
        tensors.next_state.extract_tensor_mut().1.fill(0.);
        tensors.estimates.extract_tensor_mut().1.fill(0.);
    }

    pub fn run(&mut self, tensors: &mut VocalTensors) -> bool {
        let valid = tensors
            .spectrum
            .extract_tensor()
            .1
            .iter()
            .all(|x| x.is_finite())
            && run_prepared(
                &mut self.session,
                [c"spec", c"state_in"],
                [c"estimates", c"state_out"],
                [&tensors.spectrum, &tensors.state],
                [&mut tensors.estimates, &mut tensors.next_state],
            )
            && tensors
                .estimates
                .extract_tensor()
                .1
                .iter()
                .chain(tensors.next_state.extract_tensor().1)
                .all(|x| x.is_finite());
        if valid {
            std::mem::swap(&mut tensors.state, &mut tensors.next_state);
        } else {
            self.reset(tensors);
        }
        valid
    }
}

#[cfg(test)]
#[path = "vocal_tests.rs"]
mod tests;
