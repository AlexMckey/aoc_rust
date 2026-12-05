//! Minimal ANSI styling helpers (no external dependencies).

use std::sync::atomic::{AtomicBool, Ordering};

const ESC: &str = "\u{1b}";

/// Whether ANSI colors are currently enabled.
static ENABLED: AtomicBool = AtomicBool::new(true);

/// Enables or disables ANSI color codes.
pub fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
}

/// Returns true if ANSI color codes are enabled.
pub fn is_enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Wraps text with an ANSI SGR code when colors are enabled.
fn wrap(code: u8, text: &str) -> String {
    if is_enabled() {
        format!("{ESC}[{code}m{text}{ESC}[0m")
    } else {
        text.to_string()
    }
}

/// Visible length of a string ignoring ANSI escape sequences.
pub fn visible_length(text: &str) -> usize {
    let mut len = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                chars.next();
                while let Some(ch) = chars.next() {
                    if ch.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            len += 1;
        }
    }
    len
}

/// Extension methods for ANSI-styled strings.
pub trait AnsiStyle {
    /// Applies bold.
    fn bold(&self) -> String;
    /// Applies red.
    fn red(&self) -> String;
    /// Applies green.
    fn green(&self) -> String;
    /// Applies yellow.
    fn yellow(&self) -> String;
    /// Applies blue.
    fn blue(&self) -> String;
    /// Applies purple/magenta.
    fn purple(&self) -> String;
    /// Applies cyan.
    fn cyan(&self) -> String;
    /// Applies white.
    fn white(&self) -> String;
    /// Applies bright white.
    fn bright_white(&self) -> String;
    /// Applies bright black (gray).
    fn bright_black(&self) -> String;
    /// Applies bright green.
    fn bright_green(&self) -> String;
}

impl AnsiStyle for str {
    fn bold(&self) -> String {
        wrap(1, self)
    }
    fn red(&self) -> String {
        wrap(31, self)
    }
    fn green(&self) -> String {
        wrap(32, self)
    }
    fn yellow(&self) -> String {
        wrap(33, self)
    }
    fn blue(&self) -> String {
        wrap(34, self)
    }
    fn purple(&self) -> String {
        wrap(35, self)
    }
    fn cyan(&self) -> String {
        wrap(36, self)
    }
    fn white(&self) -> String {
        wrap(37, self)
    }
    fn bright_white(&self) -> String {
        wrap(97, self)
    }
    fn bright_black(&self) -> String {
        wrap(90, self)
    }
    fn bright_green(&self) -> String {
        wrap(92, self)
    }
}

impl AnsiStyle for String {
    fn bold(&self) -> String {
        self.as_str().bold()
    }
    fn red(&self) -> String {
        self.as_str().red()
    }
    fn green(&self) -> String {
        self.as_str().green()
    }
    fn yellow(&self) -> String {
        self.as_str().yellow()
    }
    fn blue(&self) -> String {
        self.as_str().blue()
    }
    fn purple(&self) -> String {
        self.as_str().purple()
    }
    fn cyan(&self) -> String {
        self.as_str().cyan()
    }
    fn white(&self) -> String {
        self.as_str().white()
    }
    fn bright_white(&self) -> String {
        self.as_str().bright_white()
    }
    fn bright_black(&self) -> String {
        self.as_str().bright_black()
    }
    fn bright_green(&self) -> String {
        self.as_str().bright_green()
    }
}

/// Styles a string with a color chosen by elapsed time (Rust/AoC scale).
///
/// - green: under 50 ms — typical day / part
/// - yellow: under 500 ms — noticeable
/// - red: 500 ms and above — slow for Rust AoC
pub fn style_by_time(ms: u128) -> fn(&str) -> String {
    if ms < 50 {
        |s| s.green()
    } else if ms < 500 {
        |s| s.yellow()
    } else {
        |s| s.red()
    }
}

/// Styles a string by peak heap growth in megabytes (Rust/AoC scale).
///
/// - green: under 5 MB — input + ordinary structures
/// - yellow: under 50 MB — dense grids / memo
/// - red: 50 MB and above — unusual for AoC
pub fn style_by_memory(mb: f64) -> fn(&str) -> String {
    if mb < 5.0 {
        |s| s.green()
    } else if mb < 50.0 {
        |s| s.yellow()
    } else {
        |s| s.red()
    }
}
