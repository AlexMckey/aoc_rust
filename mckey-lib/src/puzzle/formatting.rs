//! Human-readable formatting for times, memory, and status marks.

use super::status::Status;
use crate::console::{style_by_memory, style_by_time, AnsiStyle};

/// Formats milliseconds as `ms`, `s`, or `m`.
pub fn format_time(ms: u128) -> String {
    if ms < 1 {
        "<1ms".to_string()
    } else if ms < 1000 {
        format!("{ms}ms")
    } else if ms < 60_000 {
        format!("{:.2}s", ms as f64 / 1000.0)
    } else {
        format!("{:.2}m", ms as f64 / 60_000.0)
    }
}

/// Formats memory in MB / GB.
pub fn format_memory(mb: f64) -> String {
    if mb < 1.0 {
        "<1MB".to_string()
    } else if mb < 1024.0 {
        format!("{mb:.2}MB")
    } else {
        format!("{:.2}GB", mb / 1024.0)
    }
}

/// Returns a colored status mark for a part outcome.
pub fn status_mark(status: Status) -> String {
    match status {
        Status::Verified => "[V]".green().bold(),
        Status::Failed => "[X]".red().bold(),
        Status::Unsolved => "[?]".bright_white().bold(),
        Status::Error => "[!]".red().bold(),
    }
}

/// Formats colored `[ time | memory ]` performance string.
pub fn format_performance(time_ms: u128, memory_mb: f64) -> String {
    let time = style_by_time(time_ms)(&format_time(time_ms)).bold();
    let mem = style_by_memory(memory_mb)(&format_memory(memory_mb)).bold();
    format!(
        "{} {} {} {} {}",
        "[".white(),
        time,
        "|".white(),
        mem,
        "]".white()
    )
}
