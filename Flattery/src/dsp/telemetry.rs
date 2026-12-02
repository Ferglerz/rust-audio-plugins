use crate::strength::{PreparedStrengthCurve, StrengthNode};
use atomic_float::AtomicF32;
use crossbeam_queue::ArrayQueue;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

pub struct Shared {
    pub sample_rate: AtomicF32,
    pub fft_size: AtomicUsize,
    pub spectrum_mags_db: RwLock<Vec<f32>>,
    pub filter_display: RwLock<Vec<(f32, f32)>>, // (center_hz, gain_db)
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
            sample_rate: AtomicF32::new(44100.0),
            fft_size: AtomicUsize::new(512),
            spectrum_mags_db: RwLock::new(Vec::with_capacity(4096)),
            filter_display: RwLock::new(Vec::with_capacity(1024)),
            nodes: RwLock::new(Arc::default()),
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
        let lock = &self.nodes;
        match lock.write() {
            Ok(mut current) => *current = prepared,
            Err(poisoned) => *poisoned.into_inner() = prepared,
        }
    }

    pub fn node_snapshot(&self) -> Option<Arc<PreparedStrengthCurve>> {
        let lock = &self.nodes;
        lock.try_read().ok().map(|nodes| Arc::clone(&nodes))
    }

    pub fn refresh_node_snapshot(&self, current: &mut Arc<PreparedStrengthCurve>) -> bool {
        if self.retired_nodes.is_full() {
            return false;
        }
        let lock = &self.nodes;
        let Ok(published) = lock.try_read() else {
            return false;
        };
        if Arc::ptr_eq(current, &published) {
            return false;
        }
        // Keep the read guard until adoption (or rollback) completes. A publisher
        // must not retire `next` while this thread could still drop its last Arc.
        let next = Arc::clone(&published);
        let previous = std::mem::replace(current, next);
        if let Err(previous) = self.retired_nodes.push(previous) {
            *current = previous;
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_defers_while_writer_holds_snapshot() {
        let shared = Shared::new();
        let mut current = shared.node_snapshot().unwrap();
        shared.publish_nodes(Arc::from([StrengthNode::new(1, 1000.0, 0.5)]));
        let writer = shared.nodes.write().unwrap();
        assert!(!shared.refresh_node_snapshot(&mut current));
        assert!(current.nodes().is_empty());
        drop(writer);
        assert!(shared.refresh_node_snapshot(&mut current));
        assert_eq!(current.nodes()[0].id, 1);
        assert!(!shared.refresh_node_snapshot(&mut current));
    }

    #[test]
    fn full_retirement_queue_defers_refresh_until_publisher_reclaims() {
        let shared = Shared::new();
        let mut readers: Vec<_> = (0..9).map(|_| shared.node_snapshot().unwrap()).collect();
        shared.publish_nodes(Arc::from([StrengthNode::new(1, 1000.0, 0.5)]));
        for reader in &mut readers[..8] {
            assert!(shared.refresh_node_snapshot(reader));
        }
        assert!(!shared.refresh_node_snapshot(&mut readers[8]));
        assert!(readers[8].nodes().is_empty());
        shared.publish_nodes(Arc::from([StrengthNode::new(2, 2000.0, 2.0)]));
        assert!(shared.refresh_node_snapshot(&mut readers[8]));
        assert_eq!(readers[8].nodes()[0].id, 2);
    }
}
