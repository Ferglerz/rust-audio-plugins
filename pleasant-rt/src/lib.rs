//! Host-independent communication between audio and display threads.
use std::sync::atomic::{fence, AtomicU32, AtomicU64, Ordering};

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

/// Lock-free fixed-width seqlock for wait-free writer and torn-read-free reader.
pub struct AtomicSeqLock<const N: usize> {
    seq: AtomicU64,
    words: [AtomicU32; N],
}

impl<const N: usize> Default for AtomicSeqLock<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> AtomicSeqLock<N> {
    pub fn new() -> Self {
        Self {
            seq: AtomicU64::new(0),
            words: std::array::from_fn(|_| AtomicU32::new(0)),
        }
    }

    /// Publish a complete snapshot. Safe for a single writer (e.g. audio thread).
    #[inline]
    pub fn write(&self, values: &[u32; N]) {
        self.seq.fetch_add(1, Ordering::AcqRel);
        for (slot, &value) in self.words.iter().zip(values) {
            slot.store(value, Ordering::Relaxed);
        }
        self.seq.fetch_add(1, Ordering::Release);
    }

    /// Attempt to read a consistent snapshot alongside its even sequence number.
    #[inline]
    pub fn try_read(&self) -> Option<(u64, [u32; N])> {
        let s1 = self.seq.load(Ordering::Acquire);
        if s1 & 1 != 0 {
            return None;
        }
        let values = std::array::from_fn(|i| self.words[i].load(Ordering::Relaxed));
        fence(Ordering::Acquire);
        let s2 = self.seq.load(Ordering::Acquire);
        (s1 == s2).then_some((s1, values))
    }

    #[inline]
    pub fn sequence(&self) -> u64 {
        self.seq.load(Ordering::Acquire)
    }
}

/// Single-producer / single-consumer slot that defers reclamation off the audio thread.
pub struct PublishedSlot<T> {
    pending: crossbeam_queue::ArrayQueue<T>,
    retired: crossbeam_queue::ArrayQueue<T>,
}

impl<T> PublishedSlot<T> {
    pub fn new(capacity: usize) -> Self {
        Self::with_capacities(capacity, capacity)
    }

    pub fn with_capacities(pending_cap: usize, retired_cap: usize) -> Self {
        Self {
            pending: crossbeam_queue::ArrayQueue::new(pending_cap.max(1)),
            retired: crossbeam_queue::ArrayQueue::new(retired_cap.max(1)),
        }
    }

    #[inline]
    pub fn is_pending_full(&self) -> bool {
        self.pending.is_full()
    }

    #[inline]
    pub fn is_pending_empty(&self) -> bool {
        self.pending.is_empty()
    }

    #[inline]
    pub fn is_retired_full(&self) -> bool {
        self.retired.is_full()
    }

    #[inline]
    pub fn try_publish(&self, value: T) -> Result<(), T> {
        self.pending.push(value)
    }

    #[inline]
    pub fn pop_pending(&self) -> Option<T> {
        self.pending.pop()
    }

    #[inline]
    pub fn try_retire(&self, value: T) -> Result<(), T> {
        self.retired.push(value)
    }

    /// Producer / UI thread: reclaim retired values and publish a new snapshot.
    /// If the pending queue is full, drops the oldest unconsumed snapshot.
    pub fn publish(&self, mut value: T) {
        self.reclaim();
        loop {
            match self.pending.push(value) {
                Ok(()) => return,
                Err(returned) => {
                    let _ = self.pending.pop();
                    value = returned;
                }
            }
        }
    }

    /// Audio thread: adopt pending snapshots without ever dropping `T` on the audio thread.
    /// Returns `true` if at least one snapshot was adopted.
    pub fn adopt(&self, current: &mut T) -> bool {
        let mut adopted = false;
        while !self.retired.is_full() {
            let Some(next) = self.pending.pop() else {
                break;
            };
            match try_adopt(current, next, &self.retired) {
                Ok(()) => adopted = true,
                Err(unconsumed) => {
                    let _ = self.pending.push(unconsumed);
                    break;
                }
            }
        }
        adopted
    }

    /// Producer / UI thread: drop retired snapshots off the audio thread.
    pub fn reclaim(&self) {
        while self.retired.pop().is_some() {}
    }
}

/// RAII guard that enables hardware flush-to-zero / denormals-are-zero on audio threads.
pub struct DenormalGuard {
    #[cfg(target_arch = "x86_64")]
    previous_mxcsr: u32,
    #[cfg(target_arch = "aarch64")]
    previous_fpcr: u64,
}

impl DenormalGuard {
    #[inline]
    pub fn enter() -> Self {
        #[cfg(target_arch = "x86_64")]
        {
            // SAFETY: Reading and setting the thread-local SSE MXCSR control
            // register with FTZ (bit 15) and DAZ (bit 6) is always safe on x86_64.
            unsafe {
                let previous_mxcsr = core::arch::x86_64::_mm_getcsr();
                core::arch::x86_64::_mm_setcsr(previous_mxcsr | 0x8040);
                Self { previous_mxcsr }
            }
        }
        #[cfg(target_arch = "aarch64")]
        {
            const FZ: u64 = 1 << 24;
            let previous_fpcr: u64;
            // SAFETY: Reading and setting the thread-local AArch64 FPCR FZ bit
            // only affects subnormal arithmetic mode on the current thread.
            unsafe {
                core::arch::asm!("mrs {}, fpcr", out(reg) previous_fpcr, options(nomem, nostack, preserves_flags));
                core::arch::asm!("msr fpcr, {}", in(reg) (previous_fpcr | FZ), options(nomem, nostack, preserves_flags));
            }
            Self { previous_fpcr }
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        {
            Self {}
        }
    }
}

impl Drop for DenormalGuard {
    #[inline]
    fn drop(&mut self) {
        #[cfg(target_arch = "x86_64")]
        {
            // SAFETY: Restores the previously saved thread-local MXCSR value.
            unsafe {
                core::arch::x86_64::_mm_setcsr(self.previous_mxcsr);
            }
        }
        #[cfg(target_arch = "aarch64")]
        {
            // SAFETY: Restores the previously saved thread-local FPCR value.
            unsafe {
                core::arch::asm!("msr fpcr, {}", in(reg) self.previous_fpcr, options(nomem, nostack, preserves_flags));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backpressure_preserves_both_snapshots() {
        let queue = crossbeam_queue::ArrayQueue::new(1);
        let mut current = 1;
        assert_eq!(try_adopt(&mut current, 2, &queue), Ok(()));
        assert_eq!(try_adopt(&mut current, 3, &queue), Err(3));
        assert_eq!((current, queue.pop()), (2, Some(1)));
    }

    #[test]
    fn atomic_seqlock_round_trips_and_advances_sequence() {
        let lock = AtomicSeqLock::<3>::new();
        assert_eq!(lock.sequence(), 0);
        assert_eq!(lock.try_read(), Some((0, [0, 0, 0])));
        lock.write(&[10, 20, 30]);
        assert_eq!(lock.sequence(), 2);
        assert_eq!(lock.try_read(), Some((2, [10, 20, 30])));
        lock.write(&[1, 2, 3]);
        assert_eq!(lock.try_read(), Some((4, [1, 2, 3])));
    }

    #[test]
    fn published_slot_adopts_reclaims_and_respects_backpressure() {
        let slot = PublishedSlot::new(1);
        let mut current = 10;
        assert!(!slot.adopt(&mut current));
        slot.publish(20);
        assert!(slot.adopt(&mut current));
        assert_eq!(current, 20);
        // Retired queue capacity is 1 and full; further adopt refuses without dropping.
        assert!(slot.pending.push(30).is_ok());
        assert!(!slot.adopt(&mut current));
        assert_eq!(current, 20);
        slot.reclaim();
        assert!(slot.adopt(&mut current));
        assert_eq!(current, 30);
    }

    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    #[test]
    fn denormal_guard_flushes_subnormals_and_restores() {
        let a = std::hint::black_box(1.0e-30_f32);
        let b = std::hint::black_box(1.0e-15_f32);
        let guard = DenormalGuard::enter();
        assert_eq!(std::hint::black_box(a * b), 0.0);
        drop(guard);
    }
}
