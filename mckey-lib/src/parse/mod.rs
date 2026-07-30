//! Lightweight string-parsing helpers for puzzle input.

use regex::Regex;
use std::sync::LazyLock;

/// Regex for signed integer tokens.
static NUMS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"-?\d+").expect("valid regex"));

/// Extracts all signed integers from the text.
pub fn all_ints(input: &str) -> Vec<i32> {
    NUMS.find_iter(input)
        .filter_map(|m| m.as_str().parse().ok())
        .collect()
}

/// Extracts all signed long integers from the text.
pub fn all_longs(input: &str) -> Vec<i64> {
    NUMS.find_iter(input)
        .filter_map(|m| m.as_str().parse().ok())
        .collect()
}

/// Splits input into non-empty lines (preserves internal spaces).
pub fn as_lines(input: &str) -> Vec<&str> {
    input.lines().collect()
}

/// Splits input into blocks separated by blank lines.
pub fn as_blocks(input: &str) -> Vec<&str> {
    input
        .split("\n\n")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

/// Parses each non-empty line as `i32`.
pub fn as_ints(input: &str) -> Vec<i32> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| l.trim().parse().ok())
        .collect()
}

/// Parses each non-empty line as `i64`.
pub fn as_longs(input: &str) -> Vec<i64> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| l.trim().parse().ok())
        .collect()
}

/// Trait for common parse helpers on string-like input.
pub trait ParseInput {
    /// All signed `i32` tokens.
    fn all_ints(&self) -> Vec<i32>;
    /// All signed `i64` tokens.
    fn all_longs(&self) -> Vec<i64>;
    /// Lines of the input.
    fn as_lines(&self) -> Vec<&str>;
    /// Blocks separated by blank lines.
    fn as_blocks(&self) -> Vec<&str>;
}

impl ParseInput for str {
    fn all_ints(&self) -> Vec<i32> {
        all_ints(self)
    }
    fn all_longs(&self) -> Vec<i64> {
        all_longs(self)
    }
    fn as_lines(&self) -> Vec<&str> {
        as_lines(self)
    }
    fn as_blocks(&self) -> Vec<&str> {
        as_blocks(self)
    }
}

impl ParseInput for String {
    fn all_ints(&self) -> Vec<i32> {
        all_ints(self)
    }
    fn all_longs(&self) -> Vec<i64> {
        all_longs(self)
    }
    fn as_lines(&self) -> Vec<&str> {
        as_lines(self)
    }
    fn as_blocks(&self) -> Vec<&str> {
        as_blocks(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_signed_ints() {
        assert_eq!(all_ints("a -1 b 42"), vec![-1, 42]);
    }

    #[test]
    fn splits_blocks() {
        let input = "a\nb\n\nc\n";
        assert_eq!(as_blocks(input), vec!["a\nb", "c"]);
    }
}
