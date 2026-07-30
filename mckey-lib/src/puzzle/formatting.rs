//! Human-readable formatting for times, memory, and status marks.

use super::status::Status;
use crate::console::{style_by_memory, style_by_time, visible_length, AnsiStyle};

/// Default visible width of the time field inside `[ time | memory ]`.
const TIME_WIDTH: usize = 5;
/// Default visible width of the memory field inside `[ time | memory ]`.
const MEMORY_WIDTH: usize = 6;

/// Formats milliseconds as `ms`, `s`, or `m` (unpadded, uncolored).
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

/// Formats memory in KB / MB / GB (unpadded, uncolored).
pub fn format_memory(mb: f64) -> String {
    if mb < 1.0 {
        format!("{:.0}KB", mb * 1024.0)
    } else if mb < 1024.0 {
        format!("{mb:.2}MB")
    } else {
        format!("{:.2}GB", mb / 1024.0)
    }
}

/// Left-pads `text` to `width` visible characters (ANSI-aware).
pub fn pad_left(text: &str, width: usize) -> String {
    let vis = visible_length(text);
    if vis >= width {
        text.to_string()
    } else {
        format!("{}{text}", " ".repeat(width - vis))
    }
}

/// Right-pads `text` to `width` visible characters (ANSI-aware).
pub fn pad_right(text: &str, width: usize) -> String {
    let vis = visible_length(text);
    if vis >= width {
        text.to_string()
    } else {
        format!("{text}{}", " ".repeat(width - vis))
    }
}

/// Centers `text` in `width` visible characters (ANSI-aware).
pub fn pad_center(text: &str, width: usize) -> String {
    let vis = visible_length(text);
    if vis >= width {
        return text.to_string();
    }
    let total = width - vis;
    let left = total / 2;
    let right = total - left;
    format!("{}{text}{}", " ".repeat(left), " ".repeat(right))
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

/// Colored, fixed-width time field (value right-aligned, unit on the right).
///
/// Chooses precision so `value + unit` fits in `time_width` (default 5 → `1.23s`, `12.5s`).
fn format_time_colored(ms: u128, time_width: usize) -> String {
    let (value, unit) = if ms < 1 {
        ("<1".to_string(), "ms")
    } else if ms < 1000 {
        (ms.to_string(), "ms")
    } else if ms < 60_000 {
        let s = ms as f64 / 1000.0;
        // Fit into width 5 with unit "s": 0.01–9.99 → 2dp, 10–99.9 → 1dp, else integer.
        let v = if s < 10.0 {
            format!("{s:.2}")
        } else if s < 100.0 {
            format!("{s:.1}")
        } else {
            format!("{s:.0}")
        };
        (v, "s")
    } else {
        let m = ms as f64 / 60_000.0;
        let v = if m < 10.0 {
            format!("{m:.2}")
        } else if m < 100.0 {
            format!("{m:.1}")
        } else {
            format!("{m:.0}")
        };
        (v, "m")
    };

    let style = style_by_time(ms);
    let colored_value = style(&value).bold();
    let colored_unit = style(unit).bold();
    // Pad the numeric part so value+unit fills `time_width`.
    let value_width = time_width.saturating_sub(unit.len());
    format!("{}{}", pad_left(&colored_value, value_width), colored_unit)
}

/// Colored, fixed-width memory field (value right-aligned, unit on the right).
///
/// Chooses precision so `value + unit` fits in `memory_width` (default 6 → `1.22MB`).
fn format_memory_colored(mb: f64, memory_width: usize) -> String {
    let (value, unit) = if mb < 1.0 {
        (format!("{:.0}", (mb * 1024.0).max(0.0)), "KB")
    } else if mb < 1024.0 {
        let v = if mb < 10.0 {
            format!("{mb:.2}")
        } else if mb < 100.0 {
            format!("{mb:.1}")
        } else {
            format!("{mb:.0}")
        };
        (v, "MB")
    } else {
        let gb = mb / 1024.0;
        let v = if gb < 10.0 {
            format!("{gb:.2}")
        } else if gb < 100.0 {
            format!("{gb:.1}")
        } else {
            format!("{gb:.0}")
        };
        (v, "GB")
    };

    let style = style_by_memory(mb);
    let colored_value = style(&value).bold();
    let colored_unit = style(unit).bold();
    let value_width = memory_width.saturating_sub(unit.len());
    format!("{}{}", pad_left(&colored_value, value_width), colored_unit)
}

/// Formats colored `[ time | memory ]` with aligned `|` and `]`.
///
/// Example (visible columns):
/// ```text
/// [  <1ms |    0KB ]
/// [   4ms |    0KB ]
/// [ 1.25s | 1.22MB ]
/// ```
pub fn format_performance(time_ms: u128, memory_mb: f64) -> String {
    let time = format_time_colored(time_ms, TIME_WIDTH);
    let memory = format_memory_colored(memory_mb, MEMORY_WIDTH);
    format!(
        "{} {} {} {} {}",
        "[".white(),
        time,
        "|".white(),
        memory,
        "]".white()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::set_enabled;

    #[test]
    fn performance_brackets_align() {
        set_enabled(false);
        let a = format_performance(0, 0.0);
        let b = format_performance(4, 0.0);
        let c = format_performance(12_500, 1.22);
        // Same visible length and same positions of '|' and ']'.
        assert_eq!(visible_length(&a), visible_length(&b));
        assert_eq!(visible_length(&a), visible_length(&c));
        let pos = |s: &str, ch: char| s.chars().position(|c| c == ch).unwrap();
        assert_eq!(pos(&a, '|'), pos(&b, '|'));
        assert_eq!(pos(&a, '|'), pos(&c, '|'));
        assert_eq!(pos(&a, ']'), pos(&b, ']'));
        assert_eq!(pos(&a, ']'), pos(&c, ']'));
        set_enabled(true);
    }
}
