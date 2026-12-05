//! Wall-time and peak-heap measurement helpers.

use crate::memory::TrackingAllocator;
use std::time::Instant;

/// Timing and peak-heap measurement for a run.
#[derive(Debug, Clone, Copy, Default)]
pub struct Measurement {
    /// Elapsed wall time in milliseconds.
    pub time_ms: u128,
    /// Peak live heap growth during the measured window, in megabytes.
    ///
    /// Requires [`crate::TrackingAllocator`] installed as `#[global_allocator]`;
    /// otherwise always `0.0`.
    pub memory_mb: f64,
}

/// Runs `f` and returns its result together with elapsed time and peak heap growth.
///
/// Peak is the high-water mark of live allocated bytes during `f`, minus the
/// live total at the start of the call (so pre-existing heap is excluded).
pub fn measure<T, F>(f: F) -> (T, Measurement)
where
    F: FnOnce() -> T,
{
    let baseline = TrackingAllocator::current_bytes();
    TrackingAllocator::reset_peak();

    let start = Instant::now();
    let value = f();
    let elapsed = start.elapsed();

    let peak = TrackingAllocator::peak_bytes();
    let peak_delta = peak.saturating_sub(baseline);
    let memory_mb = peak_delta as f64 / (1024.0 * 1024.0);

    (
        value,
        Measurement {
            time_ms: elapsed.as_millis(),
            memory_mb,
        },
    )
}
