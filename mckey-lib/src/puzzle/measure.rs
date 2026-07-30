//! Wall-time measurement helpers.

use std::time::Instant;

/// Timing (and optional memory) measurement for a run.
#[derive(Debug, Clone, Copy, Default)]
pub struct Measurement {
    /// Elapsed wall time in milliseconds.
    pub time_ms: u128,
    /// Approximate memory delta in megabytes (best-effort; often 0 on Rust).
    pub memory_mb: f64,
}

/// Runs `f` and returns its result together with elapsed time.
pub fn measure<T, F>(f: F) -> (T, Measurement)
where
    F: FnOnce() -> T,
{
    let start = Instant::now();
    let value = f();
    let elapsed = start.elapsed();
    (
        value,
        Measurement {
            time_ms: elapsed.as_millis(),
            // Precise per-allocation memory is platform-specific; keep a placeholder.
            memory_mb: 0.0,
        },
    )
}
