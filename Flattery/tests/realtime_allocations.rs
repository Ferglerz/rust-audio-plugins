// The debug-alloc feature supplies its own global allocator through NIH-plug.
#![cfg(not(feature = "debug-alloc"))]

use flattery::{
    dsp::{stft::FFT_SIZES, Engine, Shared},
    params::FlatteryParams,
    strength::StrengthNode,
};
use std::sync::Arc;

use pleasant_test::{assert_no_allocations_or_frees, CountingAllocator};
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn nodes(count: usize) -> Arc<[StrengthNode]> {
    (0..count)
        .map(|i| StrengthNode::new(i as u64 + 1, 100.0 + ((i * 331) % 19_000) as f64, -30.0))
        .collect::<Vec<_>>()
        .into()
}

#[test]
fn hops_curve_replacements_quality_and_rate_changes_do_not_allocate_or_free() {
    let shared = Arc::new(Shared::new());
    let mut engine = Engine::new(Arc::clone(&shared), 48_000.0);
    let mut settings = FlatteryParams::default().process_settings();
    settings.amount = -0.4;
    settings.drive = 0.5;
    settings.space = 0.6;
    engine.set_display_enabled(true);

    for count in [2, 16, 0, 5] {
        shared.publish_nodes(nodes(count));
        assert_no_allocations_or_frees(|| {
            for _ in 0..settings.fft_size * 2 {
                std::hint::black_box(engine.tick(0.2, -0.1, &settings));
            }
        });
    }

    shared.publish_nodes(nodes(2));
    for fft_size in FFT_SIZES {
        settings.fft_size = fft_size;
        assert_no_allocations_or_frees(|| {
            engine.set_sample_rate(96_000.0);
            engine.set_display_enabled(false);
            for _ in 0..fft_size * 2 {
                std::hint::black_box(engine.tick(0.2, -0.1, &settings));
            }
            engine.set_sample_rate(384_000.0);
            engine.set_display_enabled(true);
            for _ in 0..fft_size * 2 {
                std::hint::black_box(engine.tick(0.2, -0.1, &settings));
            }
            engine.set_sample_rate(44_100.0);
            for _ in 0..fft_size * 2 {
                std::hint::black_box(engine.tick(0.2, -0.1, &settings));
            }
        });
    }
}
