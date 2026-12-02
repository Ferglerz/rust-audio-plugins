//! Off-audio-thread Silero VAD sidechain.
//!
//! Audio thread: LPF + resample to 16 kHz, push into a lock-free ring, read
//! smoothed `speech_env`. Worker thread owns the ONNX session.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
#[cfg(test)]
use std::time::Duration;

use atomic_float::AtomicF32;
use crossbeam_queue::ArrayQueue;
use pleasant_dsp::filters::{BiquadCoefficients, BiquadKind, TransposedDirectForm2};

/// Official Silero VAD ONNX (v6.2.1).
/// SHA-256: 1a153a22f4509e292a94e67d6f9b85e8deb25b4988682b7e174c65279d8788e3
const SILERO_ONNX: &[u8] = include_bytes!("../models/silero_vad.onnx");

pub const VAD_SAMPLE_RATE: f64 = 16_000.0;
const CHUNK_SAMPLES: usize = 512;
const CONTEXT_SAMPLES: usize = 64;
const STATE_LEN: usize = 2 * 128;
const RING_CAP: usize = 4096; // ~256 ms at 16 kHz
const LPF_HZ: f64 = 7500.0;
const ATTACK_SECS: f32 = 0.005;
const RELEASE_SECS: f32 = 0.100;

fn design_vad_lowpass(sample_rate: f64) -> BiquadCoefficients {
    BiquadCoefficients::design(
        BiquadKind::HighCut,
        LPF_HZ,
        0.0,
        std::f64::consts::FRAC_1_SQRT_2,
        sample_rate,
    )
}

struct VadShared {
    ring: ArrayQueue<f32>,
    raw_prob: AtomicF32,
    running: AtomicBool,
    reset: AtomicBool,
    enabled: AtomicBool,
    ready: AtomicBool,
}

impl VadShared {
    fn new() -> Self {
        Self {
            ring: ArrayQueue::new(RING_CAP),
            raw_prob: AtomicF32::new(0.0),
            running: AtomicBool::new(true),
            reset: AtomicBool::new(false),
            enabled: AtomicBool::new(true),
            ready: AtomicBool::new(false),
        }
    }

    fn push(&self, sample: f32) {
        // A full queue drops the new sample without overwriting the worker's data.
        let _ = self.ring.push(sample);
    }

    fn pop_chunk(&self, dest: &mut [f32]) -> bool {
        if self.ring.len() < dest.len() {
            return false;
        }
        for slot in dest.iter_mut() {
            // This worker is the only consumer, so the available chunk stays queued.
            let Some(sample) = self.ring.pop() else {
                return false;
            };
            *slot = sample;
        }
        true
    }
}

pub struct SpeechVad {
    sample_rate: f64,
    lpf: TransposedDirectForm2,
    lpf_coeffs: BiquadCoefficients,
    frac: f64,
    step: f64,
    input_per_output: f64,
    until_wake: usize,
    prev: f32,
    speech_env: f32,
    shared: Option<Arc<VadShared>>,
    worker: Option<JoinHandle<()>>,
}

impl SpeechVad {
    pub fn new(sample_rate: f64) -> Self {
        let sr = sample_rate.max(8000.0);
        Self {
            sample_rate: sr,
            lpf: TransposedDirectForm2::default(),
            lpf_coeffs: design_vad_lowpass(sr),
            frac: 0.0,
            step: VAD_SAMPLE_RATE / sr,
            input_per_output: sr / VAD_SAMPLE_RATE,
            until_wake: CHUNK_SAMPLES,
            prev: 0.0,
            speech_env: 0.0,
            shared: None,
            worker: None,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        let sr = sample_rate.max(8000.0);
        if (self.sample_rate - sr).abs() > 0.1 {
            self.sample_rate = sr;
            self.step = VAD_SAMPLE_RATE / sr;
            self.input_per_output = sr / VAD_SAMPLE_RATE;
            self.lpf_coeffs = design_vad_lowpass(sr);
            self.lpf.reset();
            self.frac = 0.0;
            self.prev = 0.0;
            if let Some(shared) = &self.shared {
                shared.reset.store(true, Ordering::Release);
            }
        }
    }

    /// Spawn the ONNX worker. Safe to call once from `Plugin::initialize`.
    pub fn start_worker(&mut self) {
        self.start_worker_enabled(true);
    }

    /// Prepare an idle worker when assistance starts disabled. Session creation
    /// remains on the worker when assistance is enabled during playback.
    pub fn start_worker_enabled(&mut self, enabled: bool) {
        if self.worker.is_some() {
            return;
        }
        let shared = Arc::new(VadShared::new());
        shared.enabled.store(enabled, Ordering::Relaxed);
        let worker_shared = Arc::clone(&shared);
        let handle = thread::Builder::new()
            .name("pleasant-silero-vad".into())
            .spawn(move || vad_worker_loop(worker_shared))
            .ok();
        if handle.is_some() {
            self.shared = Some(shared);
            self.worker = handle;
        }
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        if let Some(shared) = &self.shared {
            if shared.enabled.swap(enabled, Ordering::Relaxed) != enabled {
                self.reset();
            }
        }
    }

    pub fn ready(&self) -> bool {
        self.shared.as_ref().is_some_and(|s| {
            s.enabled.load(Ordering::Relaxed)
                && s.running.load(Ordering::Acquire)
                && s.ready.load(Ordering::Acquire)
        })
    }

    #[inline(always)]
    pub fn speech_env(&self) -> f32 {
        self.speech_env
    }

    pub fn reset(&mut self) {
        self.lpf.reset();
        self.frac = 0.0;
        self.prev = 0.0;
        self.speech_env = 0.0;
        if let Some(shared) = &self.shared {
            shared.reset.store(true, Ordering::Release);
            shared.raw_prob.store(0.0, Ordering::Relaxed);
            shared.ready.store(false, Ordering::Release);
            if let Some(worker) = &self.worker {
                worker.thread().unpark();
            }
        }
    }

    #[inline]
    pub fn push_sample(&mut self, x: f32) {
        let Some(shared) = &self.shared else {
            return;
        };
        if !shared.enabled.load(Ordering::Relaxed) || !shared.running.load(Ordering::Relaxed) {
            return;
        }
        let y = self.lpf.process(x as f64, self.lpf_coeffs) as f32;
        self.frac += self.step;
        while self.frac >= 1.0 {
            self.frac -= 1.0;
            let t = (1.0 - self.frac * self.input_per_output) as f32;
            let out = self.prev + (y - self.prev) * t.clamp(0.0, 1.0);
            shared.push(out);
            self.until_wake -= 1;
            if self.until_wake == 0 {
                self.until_wake = CHUNK_SAMPLES;
                if let Some(worker) = &self.worker {
                    worker.thread().unpark();
                }
            }
        }
        self.prev = y;
    }

    pub fn push_samples(&mut self, mono: &[f32]) {
        for &x in mono {
            self.push_sample(x);
        }
    }

    pub fn push_block(&mut self, mono: &[f32], block_secs: f32) {
        self.push_samples(mono);
        self.end_block(block_secs);
    }

    pub fn end_block(&mut self, block_secs: f32) {
        if let Some(shared) = &self.shared {
            if !shared.enabled.load(Ordering::Relaxed) || !shared.running.load(Ordering::Relaxed) {
                self.speech_env = 0.0;
                return;
            }
            let raw = shared.raw_prob.load(Ordering::Relaxed).clamp(0.0, 1.0);
            self.speech_env = smooth_env(self.speech_env, raw, block_secs);
        } else {
            self.speech_env = 0.0;
        }
    }
}

impl Drop for SpeechVad {
    fn drop(&mut self) {
        if let Some(shared) = &self.shared {
            shared.running.store(false, Ordering::Release);
        }
        if let Some(handle) = self.worker.take() {
            handle.thread().unpark();
            let _ = handle.join();
        }
    }
}

fn smooth_env(current: f32, target: f32, block_secs: f32) -> f32 {
    let tau = if target > current {
        ATTACK_SECS
    } else {
        RELEASE_SECS
    };
    let alpha = 1.0 - (-block_secs / tau.max(1.0e-4)).exp();
    current + (target - current) * alpha.clamp(0.0, 1.0)
}

fn vad_worker_loop(shared: Arc<VadShared>) {
    let mut session = None;

    let mut state = vec![0.0f32; STATE_LEN];
    let mut context = [0.0f32; CONTEXT_SAMPLES];
    let mut chunk = [0.0f32; CHUNK_SAMPLES];
    let mut input = vec![0.0f32; CONTEXT_SAMPLES + CHUNK_SAMPLES];

    while shared.running.load(Ordering::Relaxed) {
        if !shared.enabled.load(Ordering::Relaxed) {
            thread::park();
            continue;
        }
        let session = match &mut session {
            Some(s) => s,
            None => match build_session() {
                Ok(s) => session.insert(s),
                Err(_) => {
                    shared.running.store(false, Ordering::Release);
                    return;
                }
            },
        };
        if shared.reset.swap(false, Ordering::AcqRel) {
            state.fill(0.0);
            context.fill(0.0);
            shared.raw_prob.store(0.0, Ordering::Relaxed);
            // Discard pre-reset audio; the queue has fixed, bounded capacity.
            for _ in 0..RING_CAP {
                if shared.ring.pop().is_none() {
                    break;
                }
            }
        }

        if !shared.pop_chunk(&mut chunk) {
            thread::park();
            continue;
        }

        input[..CONTEXT_SAMPLES].copy_from_slice(&context);
        input[CONTEXT_SAMPLES..].copy_from_slice(&chunk);
        context.copy_from_slice(&input[CHUNK_SAMPLES..]);

        match run_chunk(session, &input, &mut state) {
            Ok(prob) if prob.is_finite() => {
                shared
                    .raw_prob
                    .store(prob.clamp(0.0, 1.0), Ordering::Relaxed);
                shared.ready.store(true, Ordering::Release);
            }
            _ => {
                shared.raw_prob.store(0.0, Ordering::Relaxed);
                shared.ready.store(false, Ordering::Release);
            }
        }
    }
}

fn build_session() -> ort::Result<ort::session::Session> {
    use ort::session::builder::GraphOptimizationLevel;
    use ort::session::Session;

    pleasant_ort::initialize().map_err(ort::Error::new)?;
    Session::builder()?
        .with_optimization_level(GraphOptimizationLevel::Level3)?
        .with_intra_threads(1)?
        .with_inter_threads(1)?
        .commit_from_memory(SILERO_ONNX)
}

fn run_chunk(
    session: &mut ort::session::Session,
    input: &[f32],
    state: &mut [f32],
) -> ort::Result<f32> {
    use ort::value::TensorRef;

    let audio = TensorRef::from_array_view(([1usize, input.len()], input))?;
    let state_t = TensorRef::from_array_view(([2usize, 1, 128], &*state))?;
    let sr = TensorRef::from_array_view(([1usize], &[16_000i64][..]))?;

    let outputs = session.run(ort::inputs![
        "input" => audio,
        "state" => state_t,
        "sr" => sr,
    ])?;

    let (_, prob_data) = outputs
        .get("output")
        .ok_or_else(|| ort::Error::new("missing Silero VAD 'output' tensor"))?
        .try_extract_tensor::<f32>()?;
    let prob = *prob_data
        .first()
        .ok_or_else(|| ort::Error::new("empty Silero VAD 'output' tensor"))?;

    let (_, next_state) = outputs
        .get("stateN")
        .ok_or_else(|| ort::Error::new("missing Silero VAD 'stateN' tensor"))?
        .try_extract_tensor::<f32>()?;
    if next_state.len() != state.len() {
        return Err(ort::Error::new(
            "unexpected Silero VAD 'stateN' tensor length",
        ));
    }
    state.copy_from_slice(next_state);

    Ok(prob)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noninteger_resampling_places_outputs_between_the_correct_input_samples() {
        let mut vad = SpeechVad::new(40_000.);
        vad.lpf_coeffs = BiquadCoefficients::IDENTITY;
        let shared = Arc::new(VadShared::new());
        vad.shared = Some(shared.clone());
        for i in 1..=10 {
            vad.push_sample(i as f32);
        }
        for expected in [2.5, 5.0, 7.5, 10.0] {
            assert!((shared.ring.pop().unwrap() - expected).abs() < 1e-5);
        }
        assert!(shared.ring.is_empty());
    }

    #[test]
    fn queue_overflow_preserves_unread_samples() {
        let shared = VadShared::new();
        for i in 0..RING_CAP * 2 {
            shared.push(i as f32);
        }
        let mut chunk = [0.0; CHUNK_SAMPLES];
        for offset in (0..RING_CAP).step_by(CHUNK_SAMPLES) {
            assert!(shared.pop_chunk(&mut chunk));
            for (i, sample) in chunk.iter().enumerate() {
                assert_eq!(*sample, (offset + i) as f32);
            }
        }
        assert!(!shared.pop_chunk(&mut chunk));
        shared.push(-1.0);
        assert_eq!(shared.ring.pop(), Some(-1.0));
    }

    #[test]
    fn queue_concurrent_overflow_keeps_samples_ordered() {
        let shared = Arc::new(VadShared::new());
        let producer = Arc::clone(&shared);
        let done = Arc::new(AtomicBool::new(false));
        let producer_done = Arc::clone(&done);
        let handle = thread::spawn(move || {
            for i in 0..100_000 {
                producer.push(i as f32);
            }
            producer_done.store(true, Ordering::Release);
        });
        let mut chunk = [0.0; 32];
        let mut previous = -1.0;
        loop {
            if shared.pop_chunk(&mut chunk) {
                for sample in chunk {
                    assert!(sample > previous, "{sample} followed {previous}");
                    previous = sample;
                }
            } else if done.load(Ordering::Acquire) {
                while let Some(sample) = shared.ring.pop() {
                    assert!(sample > previous, "{sample} followed {previous}");
                    previous = sample;
                }
                break;
            } else {
                thread::yield_now();
            }
        }
        handle.join().unwrap();
        assert!(previous >= 0.0);
    }

    #[test]
    fn vad_biquad_lowpass_attenuates_high_frequencies() {
        let sr = 48000.0;
        let coeffs = design_vad_lowpass(sr);
        let mut filter = TransposedDirectForm2::default();

        let mut peak_low = 0.0_f64;
        for i in 0..480 {
            let s = (2.0 * std::f64::consts::PI * 1000.0 * i as f64 / sr).sin();
            let y = filter.process(s, coeffs);
            if i > 200 {
                peak_low = peak_low.max(y.abs());
            }
        }
        assert!(peak_low > 0.9, "1 kHz should pass, got {peak_low}");

        filter.reset();
        let mut peak_high = 0.0_f64;
        for i in 0..480 {
            let s = (2.0 * std::f64::consts::PI * 18000.0 * i as f64 / sr).sin();
            let y = filter.process(s, coeffs);
            if i > 200 {
                peak_high = peak_high.max(y.abs());
            }
        }
        assert!(peak_high < 0.25, "18 kHz should be cut, got {peak_high}");
    }

    #[test]
    fn silero_onnx_inference_evaluates_silence_and_probe() {
        let mut session = build_session().expect("embedded Silero model must load");
        let mut state = [0.0; STATE_LEN];
        let input = [0.0; CONTEXT_SAMPLES + CHUNK_SAMPLES];
        for _ in 0..4 {
            let probability =
                run_chunk(&mut session, &input, &mut state).expect("Silero inference must succeed");
            assert!(
                (0.0..0.35).contains(&probability),
                "silence probability: {probability}"
            );
        }
    }

    #[test]
    fn disabled_worker_accepts_no_audio_and_can_enable_during_playback() {
        let mut vad = SpeechVad::new(16_000.0);
        vad.start_worker_enabled(false);
        vad.push_block(&[0.5; CHUNK_SAMPLES], 0.032);
        assert!(vad.shared.as_ref().unwrap().ring.is_empty());
        assert!(!vad.ready());
        vad.set_enabled(true);
        for _ in 0..400 {
            vad.push_block(&[0.0; CHUNK_SAMPLES], 0.032);
            if vad.ready() {
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        assert!(
            vad.ready(),
            "enabled worker must produce a real inference result"
        );
        vad.set_enabled(false);
        assert!(!vad.ready());
        assert_eq!(vad.speech_env(), 0.0);
    }
}
