use crate::dsp::constants::MAX_DISPLAY_BINS;
use crate::strength::{PreparedStrengthCurve, StrengthNode};
use atomic_float::AtomicF32;
use crossbeam_queue::ArrayQueue;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

pub struct Shared {
    pub display_revision: pleasant_rt::Revision,
    pub sample_rate: AtomicF32,
    pub fft_size: AtomicUsize,
    pub gr_db: AtomicF32,
    pub out_peak_db: AtomicF32,
    pub spectrum_in_db: RwLock<Vec<f32>>,
    pub spectrum_out_db: RwLock<Vec<f32>>,
    pub spectral_gain_db: RwLock<Vec<f32>>,
    nodes: RwLock<Arc<PreparedStrengthCurve>>,
    retired_nodes: ArrayQueue<Arc<PreparedStrengthCurve>>,
}

impl Default for Shared {
    fn default() -> Self {
        Self::new()
    }
}

impl Shared {
    pub fn new() -> Self {
        Self {
            display_revision: Default::default(),
            sample_rate: AtomicF32::new(44_100.0),
            fft_size: AtomicUsize::new(crate::dsp::stft::DEFAULT_FFT_SIZE),
            gr_db: AtomicF32::new(0.0),
            out_peak_db: AtomicF32::new(-120.0),
            spectrum_in_db: RwLock::new(Vec::with_capacity(MAX_DISPLAY_BINS)),
            spectrum_out_db: RwLock::new(Vec::with_capacity(MAX_DISPLAY_BINS)),
            spectral_gain_db: RwLock::new(Vec::with_capacity(MAX_DISPLAY_BINS)),
            nodes: RwLock::new(Arc::new(PreparedStrengthCurve::new(Arc::from([])))),
            retired_nodes: ArrayQueue::new(8),
        }
    }

    pub fn publish_nodes(&self, nodes: Arc<[StrengthNode]>) {
        // Sorting, allocation, and reclamation belong to the publishing thread.
        let prepared = Arc::new(PreparedStrengthCurve::for_grid(
            nodes,
            self.fft_size.load(Ordering::Relaxed),
            f64::from(self.sample_rate.load(Ordering::Relaxed)),
        ));
        while self.retired_nodes.pop().is_some() {}
        match self.nodes.write() {
            Ok(mut current) => *current = prepared,
            Err(poisoned) => *poisoned.into_inner() = prepared,
        }
    }

    pub fn node_snapshot(&self) -> Option<Arc<PreparedStrengthCurve>> {
        self.nodes.try_read().ok().map(|nodes| Arc::clone(&nodes))
    }

    pub fn refresh_node_snapshot(&self, current: &mut Arc<PreparedStrengthCurve>) -> bool {
        if self.retired_nodes.is_full() {
            return false;
        }
        let Ok(published) = self.nodes.try_read() else {
            return false;
        };
        if Arc::ptr_eq(current, &published) {
            return false;
        }
        let next = Arc::clone(&published);
        pleasant_rt::try_adopt(current, next, &self.retired_nodes).is_ok()
    }
}
