//! Host-independent communication between audio and display threads.
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Default)]
pub struct Revision(AtomicU64);

impl Revision {
    pub fn publish(&self) {
        self.0.fetch_add(1, Ordering::Release);
    }

    pub fn current(&self) -> u64 {
        self.0.load(Ordering::Acquire)
    }
}

/// Transfer ownership to the consumer only when retirement succeeds.
/// On contention return the unconsumed update to its owner.
pub fn try_adopt<T>(
    current: &mut T,
    next: T,
    retired: &crossbeam_queue::ArrayQueue<T>,
) -> Result<(), T> {
    let previous = std::mem::replace(current, next);
    retired
        .push(previous)
        .map_err(|previous| std::mem::replace(current, previous))
}

#[cfg(test)]
mod tests {
    #[test]
    fn backpressure_preserves_both_snapshots() {
        let queue = crossbeam_queue::ArrayQueue::new(1);
        let mut current = 1;
        assert_eq!(super::try_adopt(&mut current, 2, &queue), Ok(()));
        assert_eq!(super::try_adopt(&mut current, 3, &queue), Err(3));
        assert_eq!((current, queue.pop()), (2, Some(1)));
    }
}
