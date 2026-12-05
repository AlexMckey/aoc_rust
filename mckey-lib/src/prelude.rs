//! Common imports for day solutions.
//!
//! ```
//! use mckey_lib::prelude::*;
//! ```
//!
//! Does **not** dump all of `traverse` or raw `aoc_parse` — pull those when needed
//! (`use mckey_lib::traverse::bfs`, `use aoc_parse::…`).
//! Parsing helpers ([`Parse`], [`Lines`], [`Sep`], …) are included.

pub use crate::geometry::{Dir, Pos, Rect, Walker};
pub use crate::grid::{CharGrid, Grid, GridError, MapGrid};
pub use crate::intervals::{Interval, IntervalSet};
pub use crate::parse::{
    Bits, Blocks, Digits, Line, LineSet, Lines, Parse, ParseError, Parser, Rest, SelfDelimited,
    Sep, SepSpec, Word, explain_separator, extract, extract_pat, ints, longs, parse as parse_input,
    regex,
};
pub use crate::puzzle::{
    Answer, AutoParse, DayMeta, Expected, IntoAnswer, SampleTest, Solution, SolutionParse,
};
