//! [`Parse`] trait and top-level helpers.

use super::cursor::{Cursor, normalize_newlines};
use super::error::ParseError;

/// Types that can be parsed from an AoC input fragment.
///
/// | Layer | Source of impl |
/// |-------|----------------|
/// | **1** | primitives, [`Vec`], [`HashSet`](std::collections::HashSet), [`super::Lines`], … |
/// | **2** | `#[derive(Parse)]` + `#[format]` → expands into [`super::layer2`] |
/// | **3** | [`super::layer2::Parser`] / hand-written `parse_from` |
/// | **4** | domain (`Dir`, `Pos`, `CharGrid`) next to / with the type |
pub trait Parse: Sized {
    /// Parse a complete fragment. Trailing newlines are allowed; other leftover is an error.
    /// CRLF is normalized.
    fn parse(input: &str) -> Result<Self, ParseError> {
        parse_with(input, |c| c.expect_end())
    }

    /// Parse a complete fragment. Nothing may remain, including a trailing newline.
    fn parse_exact(input: &str) -> Result<Self, ParseError> {
        parse_with(input, |c| c.expect_end_exact())
    }

    /// Parse from a cursor, consuming only what this type needs.
    fn parse_from(c: &mut Cursor<'_>) -> Result<Self, ParseError>;
}

fn parse_with<T: Parse>(
    input: &str,
    end: impl FnOnce(&mut Cursor<'_>) -> Result<(), ParseError>,
) -> Result<T, ParseError> {
    if input.as_bytes().contains(&b'\r') {
        let owned = normalize_newlines(input);
        parse_normalized(&owned, end)
    } else {
        parse_normalized(input, end)
    }
}

fn parse_normalized<T: Parse>(
    input: &str,
    end: impl FnOnce(&mut Cursor<'_>) -> Result<(), ParseError>,
) -> Result<T, ParseError> {
    let mut c = Cursor::from_normalized(input);
    let v = T::parse_from(&mut c)?;
    end(&mut c)?;
    Ok(v)
}

/// Parse a type from an origin window `[lo, hi)` (already LF-normalized).
/// Line/column stay absolute. The window must be fully consumed (no leftover,
/// including a trailing newline).
pub fn parse_window<T: Parse>(origin: &str, lo: usize, hi: usize) -> Result<T, ParseError> {
    let mut sub = Cursor::from_window(origin, lo, hi);
    let v = T::parse_from(&mut sub)?;
    sub.expect_end_exact()?;
    Ok(v)
}

/// Parse or panic with a short label (for `Solution::parse`).
#[inline]
pub fn parse<T: Parse>(input: &str) -> T {
    T::parse(input).unwrap_or_else(|e| panic!("parse failed: {e}"))
}

/// Parse or panic with a custom label.
#[inline]
pub fn parse_labeled<T: Parse>(label: &str, input: &str) -> T {
    T::parse(input).unwrap_or_else(|e| panic!("{label}: {e}"))
}
