//! Prepare newly selected models on a parked worker, once per activation.
use super::{live::Processor, dsp::Engine, params::EngineKind, telemetry::Telemetry, MODES};
use crossbeam_queue::ArrayQueue;
use std::{
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    thread,
};

struct Mailbox {
    requested: AtomicUsize,
    ready: [ArrayQueue<Option<Processor>>; MODES],
}
pub(crate) struct Loader {
    mailbox: Arc<Mailbox>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Loader {
    pub fn new(rate: f64, channels: usize, latency: u32, shared: Arc<Telemetry>) -> Self {
        let mailbox = Arc::new(Mailbox {
            requested: AtomicUsize::new(0),
            ready: std::array::from_fn(|_| ArrayQueue::new(1)),
        });
        let receiver = mailbox.clone();
        let worker = thread::spawn(move || loop {
            let requests = receiver.requested.swap(0, Ordering::AcqRel);
            if requests & (1 << MODES) != 0 {
                return;
            }
            for (index, (kind, quality)) in EngineKind::MODES.into_iter().enumerate() {
                if requests & (1 << index) == 0 {
                    continue;
                }
                let result = Engine::prepare(rate, channels, kind, quality);
                let prepared = match result {
                    Ok(engine) => Some(Processor::new(engine, channels, latency,
                        kind.uses_worker(quality))),
                    Err(message) => {
                        shared.errors.lock().unwrap_or_else(|e| e.into_inner())[index] = message;
                        None
                    }
                };
                let _ = receiver.ready[index].push(prepared);
            }
            thread::park();
        });
        Self {
            mailbox,
            worker: Some(worker),
        }
    }
    pub fn request(&self, index: usize) {
        self.mailbox
            .requested
            .fetch_or(1 << index, Ordering::Release);
        if let Some(worker) = &self.worker {
            worker.thread().unpark();
        }
    }
    pub fn take(&self, index: usize) -> Option<Option<Processor>> {
        self.mailbox.ready[index].pop()
    }
}
impl Drop for Loader {
    fn drop(&mut self) {
        self.request(MODES);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
