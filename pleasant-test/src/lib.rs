use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::Cell,
};

pub struct CountingAllocator;

thread_local! {
    static COUNTS: Cell<(bool, usize, usize)> = const { Cell::new((false, 0, 0)) };
}

fn record(allocation: bool, deallocation: bool) {
    let _ = COUNTS.try_with(|counts| {
        let (enabled, allocated, freed) = counts.get();
        if enabled {
            counts.set((
                true,
                allocated + usize::from(allocation),
                freed + usize::from(deallocation),
            ));
        }
    });
}

// SAFETY: Every operation delegates the original pointer/layout unchanged to
// System; the thread-local bookkeeping neither allocates nor touches user memory.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(true, false);
        // SAFETY: The caller supplies the valid allocation layout.
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(true, false);
        // SAFETY: The caller supplies the valid allocation layout.
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        record(false, true);
        // SAFETY: The caller supplies a live System allocation and its layout.
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record(true, true);
        // SAFETY: The caller supplies a live System allocation and valid new size.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

pub fn allocations_and_frees(f: impl FnOnce()) -> (usize, usize) {
    struct StopCounting;
    impl Drop for StopCounting {
        fn drop(&mut self) {
            COUNTS.with(|counts| {
                let (_, allocated, freed) = counts.get();
                counts.set((false, allocated, freed));
            });
        }
    }
    COUNTS.with(|counts| counts.set((true, 0, 0)));
    let stop = StopCounting;
    f();
    drop(stop);
    let (_, allocated, freed) = COUNTS.with(Cell::get);
    (allocated, freed)
}

pub fn assert_no_allocations_or_frees(f: impl FnOnce()) {
    let (allocated, freed) = allocations_and_frees(f);
    assert_eq!(
        (allocated, freed),
        (0, 0),
        "audio thread allocated or reclaimed heap memory"
    );
}

use nih_plug::prelude::*;

struct Host {
    transport: Transport,
    note: bool,
}

impl<P: Plugin> InitContext<P> for Host {
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Clap
    }
    fn execute(&self, _: P::BackgroundTask) {}
    fn set_latency_samples(&self, _: u32) {}
    fn set_current_voice_capacity(&self, _: u32) {}
}

impl<P: Plugin> ProcessContext<P> for Host {
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Clap
    }
    fn execute_background(&self, _: P::BackgroundTask) {}
    fn execute_gui(&self, _: P::BackgroundTask) {}
    fn transport(&self) -> &Transport {
        &self.transport
    }
    fn next_event(&mut self) -> Option<PluginNoteEvent<P>> {
        std::mem::take(&mut self.note).then_some(NoteEvent::NoteOn {
            timing: 0,
            voice_id: None,
            channel: 0,
            note: 60,
            velocity: 0.7,
        })
    }
    fn send_event(&mut self, _: PluginNoteEvent<P>) {}
    fn set_latency_samples(&self, _: u32) {}
    fn set_current_voice_capacity(&self, _: u32) {}
}

fn buffer(channels: &mut [Vec<f32>], frames: usize) -> Buffer<'_> {
    let mut buffer = Buffer::default();
    // SAFETY: Each channel is exclusively borrowed for the buffer's lifetime
    // and exposes exactly the frame count given to the host adapter.
    unsafe {
        buffer.set_slices(frames, |v| {
            v.extend(channels.iter_mut().map(|c| &mut c[..frames]))
        })
    };
    buffer
}

fn render<P: Plugin>(
    plugin: &mut P,
    layout: &AudioIOLayout,
    host: &mut Host,
    blocks: &[usize],
) -> Vec<f32> {
    let channels = layout.main_output_channels.map_or(0, |c| c.get() as usize);
    let mut rendered = Vec::new();
    let mut position = 0;
    for &frames in blocks {
        let signal: Vec<_> = (position..position + frames)
            .map(|i| (i as f32 * 0.071).sin() * 0.125)
            .collect();
        let mut main = vec![signal; channels];
        position += frames;
        let ports = |counts: &[std::num::NonZeroU32]| {
            counts
                .iter()
                .map(|c| vec![vec![0.0; frames]; c.get() as usize])
                .collect::<Vec<_>>()
        };
        let mut inputs = ports(layout.aux_input_ports);
        let mut outputs = ports(layout.aux_output_ports);
        let mut input_buffers: Vec<_> = inputs.iter_mut().map(|c| buffer(c, frames)).collect();
        let mut output_buffers: Vec<_> = outputs.iter_mut().map(|c| buffer(c, frames)).collect();
        let mut aux = AuxiliaryBuffers {
            inputs: &mut input_buffers,
            outputs: &mut output_buffers,
        };
        let mut audio = buffer(&mut main, frames);
        assert_no_allocations_or_frees(|| {
            assert!(!matches!(
                plugin.process(&mut audio, &mut aux, host),
                ProcessStatus::Error(_)
            ));
        });
        for i in 0..frames {
            for channel in &main {
                assert!(channel[i].is_finite());
                rendered.push(channel[i]);
            }
        }
    }
    rendered
}

pub fn check_audio_contract<P: Plugin>() {
    for rate in [22_050.0, 48_000.0, 192_000.0, 384_000.0] {
        let mut plugin = P::default();
        let layout = &P::AUDIO_IO_LAYOUTS[0];
        let mut host = Host {
            transport: Transport::new(rate),
            note: P::MIDI_INPUT != MidiConfig::None,
        };
        let config = BufferConfig {
            sample_rate: rate,
            min_buffer_size: None,
            max_buffer_size: 257,
            process_mode: ProcessMode::Realtime,
        };
        let params = plugin.params();
        for (_, ptr, _) in params.param_map() {
            // SAFETY: params owns every pointer and only the test thread uses the instance.
            unsafe {
                ptr.update_smoother(rate, true);
            }
        }
        drop(params);
        if !plugin.initialize(layout, &config, &mut host) {
            assert_ne!(rate, 48_000.0, "plugin rejected the reference rate");
            continue;
        }
        let blocks = [1, 31, 257, 63, 251, 257, 257, 257];
        let original = render(&mut plugin, layout, &mut host, &blocks);
        assert_no_allocations_or_frees(|| plugin.reset());
        if rate == 48_000.0 {
            host.note = P::MIDI_INPUT != MidiConfig::None;
            let reset = render(&mut plugin, layout, &mut host, &[229; 6]);
            assert_eq!(original.len(), reset.len());
            for (i, (before, after)) in original.iter().zip(reset).enumerate() {
                assert!(
                    (before - after).abs() <= 2.0e-5,
                    "reset or block partition changed sample {i}: {before} vs {after}"
                );
            }
        }
        plugin.deactivate();
    }
}

#[macro_export]
macro_rules! audio_contract {
    ($plugin:ty) => {
        #[global_allocator]
        static ALLOCATOR: $crate::CountingAllocator = $crate::CountingAllocator;

        #[test]
        fn realtime_audio_contract() {
            $crate::check_audio_contract::<$plugin>();
        }
    };
}
