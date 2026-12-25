use atomic_float::AtomicF32;
use pleasant_rt::AtomicSeqLock;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum TransportStage {
    #[default]
    Idle,
    Live,
    Braking,
    Returning,
    Crossfading,
    Position,
}

impl TransportStage {
    fn from_byte(value: u8) -> Self {
        match value {
            1 => Self::Live,
            2 => Self::Braking,
            3 => Self::Returning,
            4 => Self::Crossfading,
            5 => Self::Position,
            _ => Self::Idle,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct TransportFrame {
    pub stage: TransportStage,
    pub speed: [f32; 2],
    pub brake_progress: [f32; 2],
}

pub struct TapeStopTelemetry {
    pub tempo: AtomicF32,
    pub effective_drop: AtomicF32,
    pub effective_return: AtomicF32,
    transport: AtomicSeqLock<5>,
    stage: AtomicU8,
    pub input_peak: AtomicF32,
    pub output_peak: AtomicF32,
    pub live_envelope: AtomicF32,
    pub transient_flash: AtomicF32,
    pub manual_trigger: AtomicBool,
}

impl TapeStopTelemetry {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            tempo: AtomicF32::new(120.0),
            effective_drop: AtomicF32::new(0.5),
            effective_return: AtomicF32::new(0.5),
            transport: AtomicSeqLock::new(),
            stage: AtomicU8::new(TransportStage::Idle as u8),
            input_peak: AtomicF32::new(0.0),
            output_peak: AtomicF32::new(0.0),
            live_envelope: AtomicF32::new(0.0),
            transient_flash: AtomicF32::new(0.0),
            manual_trigger: AtomicBool::new(false),
        })
    }

    pub(crate) fn publish_transport(&self, frame: TransportFrame) {
        self.stage.store(frame.stage as u8, Ordering::Relaxed);
        self.transport.write(&[
            frame.stage as u32,
            frame.speed[0].to_bits(),
            frame.speed[1].to_bits(),
            frame.brake_progress[0].to_bits(),
            frame.brake_progress[1].to_bits(),
        ]);
    }

    pub(crate) fn transport(&self) -> Option<(u64, TransportFrame)> {
        let (sequence, words) = self.transport.try_read()?;
        Some((
            sequence,
            TransportFrame {
                stage: TransportStage::from_byte(words[0] as u8),
                speed: [f32::from_bits(words[1]), f32::from_bits(words[2])],
                brake_progress: [f32::from_bits(words[3]), f32::from_bits(words[4])],
            },
        ))
    }

    pub(crate) fn is_braking(&self) -> bool {
        self.stage.load(Ordering::Relaxed) == TransportStage::Braking as u8
    }

    pub fn update_levels(
        &self,
        in_peak: f32,
        out_peak: f32,
        live_envelope: f32,
        transient_flash: f32,
    ) {
        self.input_peak.store(in_peak, Ordering::Relaxed);
        self.output_peak.store(out_peak, Ordering::Relaxed);
        self.live_envelope.store(live_envelope, Ordering::Relaxed);
        self.transient_flash
            .store(transient_flash, Ordering::Relaxed);
    }

    #[inline(always)]
    pub fn get_manual_trigger(&self) -> bool {
        self.manual_trigger.load(Ordering::Relaxed)
    }

    #[inline(always)]
    pub fn set_manual_trigger(&self, active: bool) {
        self.manual_trigger.store(active, Ordering::Relaxed);
    }
}
