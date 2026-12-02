use crate::{BandCoefficients, BandSettings};
use pleasant_dsp::units::db_to_linear;
use realfft::{num_complex::Complex, ComplexToReal, RealFftPlanner, RealToComplex};
use std::sync::Arc;

pub const PARTITION_SIZE: usize = 1024;
const FFT_SIZE: usize = PARTITION_SIZE * 2;

const BINS: usize = FFT_SIZE / 2 + 1;

pub struct LinearPhaseEq {
    kernels: Vec<Complex<f64>>,
    history: [Vec<Complex<f64>>; 2],
    time_domain: Vec<f64>,
    input: [[f64; 2]; PARTITION_SIZE],
    output: [[f64; 2]; PARTITION_SIZE],
    overlap: [[f64; 2]; PARTITION_SIZE],
    work: Vec<Complex<f64>>,
    scratch: Vec<Complex<f64>>,
    forward: Arc<dyn RealToComplex<f64>>,
    inverse: Arc<dyn ComplexToReal<f64>>,
    position: usize,
    head: usize,
    latency_samples: u32,
}

impl LinearPhaseEq {
    /// Prepare a linear-phase kernel. `order` is rounded up to whole partitions.
    pub fn prepare(bands: &[BandSettings], sample_rate: f64, order: usize) -> Self {
        let order = order.max(PARTITION_SIZE * 2).div_ceil(PARTITION_SIZE) * PARTITION_SIZE;
        let design_size = (order * 2).next_power_of_two();
        let mut planner = RealFftPlanner::<f64>::new();
        let design_inverse = planner.plan_fft_inverse(design_size);
        let prepared: Vec<_> = bands
            .iter()
            .filter(|band| band.enabled)
            .map(|band| BandCoefficients::prepare(band, sample_rate))
            .collect();
        let mut response: Vec<_> = (0..=design_size / 2)
            .map(|index| {
                let frequency = index as f64 * sample_rate / design_size as f64;
                let decibels: f64 = prepared
                    .iter()
                    .map(|coefficients| coefficients.response_db(frequency, sample_rate))
                    .sum();
                Complex::new(db_to_linear(decibels.clamp(-240.0, 120.0)), 0.0)
            })
            .collect();
        let mut impulse = design_inverse.make_output_vec();
        design_inverse
            .process(&mut response, &mut impulse)
            .expect("design spectrum matches the plan");

        let forward = planner.plan_fft_forward(FFT_SIZE);
        let inverse = planner.plan_fft_inverse(FFT_SIZE);
        let kernel: Vec<_> = (0..=order)
            .map(|index| {
                let source = (index + design_size - order / 2) % design_size;
                let phase = std::f64::consts::TAU * index as f64 / order as f64;
                impulse[source] / design_size as f64
                    * (0.42 - 0.5 * phase.cos() + 0.08 * (2.0 * phase).cos())
            })
            .collect();
        let mut time_domain = forward.make_input_vec();
        let mut kernels = vec![Complex::default(); kernel.len().div_ceil(PARTITION_SIZE) * BINS];
        for (partition, chunk) in kernels
            .chunks_exact_mut(BINS)
            .zip(kernel.chunks(PARTITION_SIZE))
        {
            time_domain.fill(0.0);
            time_domain[..chunk.len()].copy_from_slice(chunk);
            forward
                .process(&mut time_domain, partition)
                .expect("partition matches the plan");
        }
        let history = std::array::from_fn(|_| vec![Complex::default(); kernels.len()]);
        let scratch =
            vec![Complex::default(); forward.get_scratch_len().max(inverse.get_scratch_len())];
        Self {
            kernels,
            time_domain,
            history,
            input: [[0.0; 2]; PARTITION_SIZE],
            output: [[0.0; 2]; PARTITION_SIZE],
            overlap: [[0.0; 2]; PARTITION_SIZE],
            work: vec![Complex::default(); BINS],
            scratch,
            forward,
            inverse,
            position: 0,
            head: 0,
            latency_samples: (order / 2 + PARTITION_SIZE) as u32,
        }
    }

    pub fn process_sample(&mut self, input: [f64; 2]) -> [f64; 2] {
        let output = self.output[self.position];
        self.input[self.position] = input.map(|v| if v.is_finite() { v } else { 0.0 });
        self.position += 1;
        if self.position == PARTITION_SIZE {
            self.position = 0;
            for channel in 0..2 {
                self.time_domain[PARTITION_SIZE..].fill(0.0);
                for (value, input) in self.time_domain.iter_mut().zip(&self.input) {
                    *value = input[channel];
                }
                let start = self.head * BINS;
                let current = &mut self.history[channel][start..start + BINS];
                if self
                    .forward
                    .process_with_scratch(&mut self.time_domain, current, &mut self.scratch)
                    .is_err()
                {
                    current.fill(Complex::default());
                }
                self.work.fill(Complex::default());
                let partitions = self.kernels.len() / BINS;
                for (partition, kernel) in self.kernels.chunks_exact(BINS).enumerate() {
                    let offset = ((self.head + partitions - partition) % partitions) * BINS;
                    let source = &self.history[channel][offset..offset + BINS];
                    for ((sum, input), coefficient) in self.work.iter_mut().zip(source).zip(kernel)
                    {
                        *sum += input * coefficient;
                    }
                }
                if self
                    .inverse
                    .process_with_scratch(&mut self.work, &mut self.time_domain, &mut self.scratch)
                    .is_err()
                {
                    self.time_domain.fill(0.0);
                }
                for index in 0..PARTITION_SIZE {
                    self.output[index][channel] =
                        self.time_domain[index] / FFT_SIZE as f64 + self.overlap[index][channel];
                    self.overlap[index][channel] =
                        self.time_domain[index + PARTITION_SIZE] / FFT_SIZE as f64;
                }
            }
            self.head = (self.head + 1) % (self.kernels.len() / BINS);
        }
        output
    }

    pub fn reset(&mut self) {
        for channel in &mut self.history {
            channel.fill(Complex::default());
        }
        self.input.fill([0.0; 2]);
        self.output.fill([0.0; 2]);
        self.overlap.fill([0.0; 2]);
        self.position = 0;
        self.head = 0;
    }

    pub fn latency_samples(&self) -> u32 {
        self.latency_samples
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unity_kernel_delays_each_channel_by_reported_latency() {
        let mut eq = LinearPhaseEq::prepare(&[], 192_000., 4096);
        for frame in 0..8192 {
            let result = eq.process_sample(if frame == 0 { [1., -0.5] } else { [0.; 2] });
            let expected = if frame == eq.latency_samples() as usize {
                [1., -0.5]
            } else {
                [0.; 2]
            };
            for (actual, target) in result.into_iter().zip(expected) {
                assert!((actual - target).abs() < 1e-12);
            }
        }
    }
}
