use nih_plug::prelude::ProcessStatus;

/// A running scheduler has no fixed end time. A pure delay has a finite drain.
pub fn output_status(scheduled: bool, delay: u32) -> ProcessStatus {
    match (scheduled, delay) {
        (true, _) => ProcessStatus::KeepAlive,
        (_, 0) => ProcessStatus::Normal,
        (_, samples) => ProcessStatus::Tail(samples),
    }
}
