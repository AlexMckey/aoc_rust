//! Human-readable formatting for times, memory, padding, and status marks.
//!
//! All plain metric strings (`format_time`, `format_memory`) and colored
//! performance brackets live here. Report layout / `println!` is in [`super::output`].

use super::status::Status;
use crate::console::{AnsiStyle, style_by_memory, style_by_time, visible_length};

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

/// Truncates to at most `width` visible characters (ANSI SGR sequences preserved).
///
/// If the text is longer, the last visible character becomes `…` (U+2026).
/// An SGR reset is appended after truncation so open color codes do not leak.
pub fn truncate_visible(text: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    if visible_length(text) <= width {
        return text.to_string();
    }

    // Keep `width - 1` visible chars, then `…`.
    let keep = width - 1;
    let mut out = String::with_capacity(text.len());
    let mut visible = 0usize;
    let mut saw_ansi = false;
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            saw_ansi = true;
            out.push(c);
            if chars.peek() == Some(&'[') {
                out.push(chars.next().unwrap());
                while let Some(ch) = chars.next() {
                    out.push(ch);
                    if ch.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
            continue;
        }
        if visible >= keep {
            break;
        }
        out.push(c);
        visible += 1;
    }

    out.push('…');
    // Close open SGR only if we copied escape sequences into the prefix.
    if saw_ansi {
        out.push_str("\u{1b}[0m");
    }
    out
}

/// Left-pads `text` to exactly `width` visible characters (ANSI-aware, truncates).
pub fn pad_left(text: &str, width: usize) -> String {
    let text = truncate_visible(text, width);
    let vis = visible_length(&text);
    if vis >= width {
        text
    } else {
        format!("{}{text}", " ".repeat(width - vis))
    }
}

/// Right-pads `text` to exactly `width` visible characters (ANSI-aware, truncates).
pub fn pad_right(text: &str, width: usize) -> String {
    let text = truncate_visible(text, width);
    let vis = visible_length(&text);
    if vis >= width {
        text
    } else {
        format!("{text}{}", " ".repeat(width - vis))
    }
}

/// Centers `text` in exactly `width` visible characters (ANSI-aware, truncates).
pub fn pad_center(text: &str, width: usize) -> String {
    let text = truncate_visible(text, width);
    let vis = visible_length(&text);
    if vis >= width {
        return text;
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
        Status::Unsolved => "[-]".bright_white().bold(),
        Status::Unknown => "[?]".yellow().bold(),
        Status::Error => "[!]".red().bold(),
    }
}

/// 0–9.99 → 2dp, 10–99.9 → 1dp, otherwise integer (fits fixed-width metric fields).
fn format_auto_precision(x: f64) -> String {
    if x < 10.0 {
        format!("{x:.2}")
    } else if x < 100.0 {
        format!("{x:.1}")
    } else {
        format!("{x:.0}")
    }
}

/// Colors and right-aligns `value`, then appends colored `unit` to fill `field_width`.
fn paint_metric(value: &str, unit: &str, field_width: usize, style: fn(&str) -> String) -> String {
    let colored_value = style(value).bold();
    let colored_unit = style(unit).bold();
    let value_width = field_width.saturating_sub(unit.len());
    format!("{}{}", pad_left(&colored_value, value_width), colored_unit)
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
        (format_auto_precision(ms as f64 / 1000.0), "s")
    } else {
        (format_auto_precision(ms as f64 / 60_000.0), "m")
    };

    paint_metric(&value, unit, time_width, style_by_time(ms))
}

/// Colored, fixed-width memory field (value right-aligned, unit on the right).
///
/// Chooses precision so `value + unit` fits in `memory_width` (default 6 → `1.22MB`).
fn format_memory_colored(mb: f64, memory_width: usize) -> String {
    let (value, unit) = if mb < 1.0 {
        (format!("{:.0}", (mb * 1024.0).max(0.0)), "KB")
    } else if mb < 1024.0 {
        (format_auto_precision(mb), "MB")
    } else {
        (format_auto_precision(mb / 1024.0), "GB")
    };

    paint_metric(&value, unit, memory_width, style_by_memory(mb))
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
    use crate::console::{is_enabled, set_enabled};

    /// Restores previous ANSI enable flag when dropped (parallel-test safe-ish).
    struct AnsiGuard {
        prev: bool,
    }

    impl AnsiGuard {
        fn disable() -> Self {
            let prev = is_enabled();
            set_enabled(false);
            Self { prev }
        }
    }

    impl Drop for AnsiGuard {
        fn drop(&mut self) {
            set_enabled(self.prev);
        }
    }

    #[test]
    fn performance_brackets_align() {
        let _guard = AnsiGuard::disable();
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
    }

    #[test]
    fn truncate_and_pad_respect_width() {
        let _guard = AnsiGuard::disable();
        assert_eq!(truncate_visible("filter", 4), "fil…");
        assert_eq!(truncate_visible("ab", 4), "ab");
        assert_eq!(visible_length(&pad_center("filter", 4)), 4);
        assert_eq!(
            visible_length(&pad_right("Historian Hysteria Extra", 10)),
            10
        );
        assert_eq!(
            visible_length(&pad_center(&"123456789012345".green().bold(), 12)),
            12
        );
    }
}
