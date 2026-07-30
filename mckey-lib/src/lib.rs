//! Shared library for Advent of Code solutions.
//!
//! Provides the puzzle runner framework, input loading, parsing helpers,
//! and lightweight ANSI console styling.

pub mod console;
pub mod parse;
pub mod puzzle;

pub use parse::*;
pub use puzzle::*;
