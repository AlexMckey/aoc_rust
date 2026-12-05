//! 1D closed integer intervals and normalized multi-interval sets.
//!
//! # Types
//!
//! | Type | Role |
//! |------|------|
//! | [`Interval`] | Closed range `[start, end]` on `i64` (may be empty) |
//! | [`IntervalSet`] | Sorted, disjoint, adjacent-merged union of intervals |
//!
//! # Model
//!
//! - **Closed inclusive** only (`start..=end`). No open / half-open variants.
//!   Convert at the boundary: half-open via [`Interval::from_half_open`].
//! - **Empty** interval: `start > end` (canonical [`Interval::EMPTY`]).
//! - Pair hull that fills gaps: [`Interval::span`] / [`IntervalSet::span`].
//! - True set union / coverage: [`IntervalSet`].
//!
//! # Examples
//!
//! Coverage length on a line:
//!
//! ```
//! use mckey_lib::intervals::{Interval, IntervalSet};
//!
//! let covered = IntervalSet::from_pairs([(1, 3), (4, 6), (10, 12)]);
//! assert_eq!(covered.covered_len(), 9); // [1..=6] ∪ [10..=12]
//! assert_eq!(covered.gaps().intervals(), &[Interval::new(7, 9)]);
//! ```
//!
//! Free cells inside a universe:
//!
//! ```
//! use mckey_lib::intervals::{Interval, IntervalSet};
//!
//! let blocked = IntervalSet::from_pairs([(3, 5), (8, 10)]);
//! let free = blocked.complement(Interval::new(1, 12));
//! assert_eq!(free.covered_len(), 6);
//! ```
//!
//! # Not in this module
//!
//! 2D lattice segments (`Pos`→`Pos`) belong in geometry, not here.

mod interval;
mod set;

pub use interval::Interval;
pub use set::IntervalSet;
