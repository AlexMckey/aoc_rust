//! Shared library for Advent of Code solutions.
//!
//! Provides the puzzle runner framework, input loading, and lightweight ANSI
//! console styling. Puzzle input parsing is done with the `aoc-parse` crate.

pub mod console;
pub mod puzzle;

/// Re-export `aoc-parse` so solutions can use `mckey_lib::aoc_parse` or prelude.
pub use aoc_parse;

pub use puzzle::*;
