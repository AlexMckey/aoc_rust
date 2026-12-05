//! Shared library for Advent of Code solutions.
//!
//! Provides the puzzle runner framework, input loading, integer geometry
//! ([`geometry`]), map storage ([`grid`]), 1D intervals ([`intervals`]),
//! graph search ([`traverse`]), declarative parsing ([`parse`]), and
//! lightweight ANSI console styling.
//!
//! Day files can use a short import surface via [`prelude`]:
//!
//! ```ignore
//! use mckey_lib::prelude::*;
//! ```
//!
//! Parsing (prefer this over raw `aoc-parse` for common shapes):
//! - layer 1: [`Vec`], [`parse_input`], wrappers [`Lines`] / [`Blocks`] / [`Sep`] as override
//! - layer 2: `#[derive(Parse)]` + `#[format("…")]`
//! - layer 3: [`parse::Parser`], [`parse::extract`], [`parse::ints`]
//! - layer 4: domain (`Dir`, `Pos`, `CharGrid`)
//!
//! Memoization: [`memo::memo`] / [`memo::memo_rec`].
//!
//! # Heap tracking
//!
//! Install once in the binary crate so [`measure`] reports peak heap growth:
//!
//! ```ignore
//! #[global_allocator]
//! static GLOBAL: mckey_lib::TrackingAllocator = mckey_lib::TrackingAllocator;
//! ```

// So `#[derive(Parse)]` codegen (`::mckey_lib::…`) works in this crate's tests.
extern crate self as mckey_lib;

pub mod console;
pub mod geometry;
pub mod grid;
pub mod intervals;
pub mod memo;
pub mod memory;
pub mod parse;
pub mod prelude;
pub mod puzzle;
pub mod traverse;

/// Re-export `aoc-parse` so solutions can use `mckey_lib::aoc_parse` or prelude.
pub use aoc_parse;

pub use geometry::{Dir, Pos, Rect, Walker};
pub use grid::{CharGrid, Grid, GridError, MapGrid};
pub use intervals::{Interval, IntervalSet};
pub use memo::{memo, memo_rec};
pub use memory::TrackingAllocator;
pub use parse::{Blocks, Lines, Parse, ParseError, Sep, parse as parse_input};
pub use puzzle::*;
