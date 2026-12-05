//! Integer grid geometry for Advent of Code.
//!
//! # Types
//!
//! | Type | Role |
//! |------|------|
//! | [`Pos`] | 2D point / vector (`i32`), arithmetic, formula rotations |
//! | [`Dir`] | Unit compass direction (enum, 8-way), ring rotations |
//! | [`Rect`] | Inclusive axis-aligned rectangle (may be empty) |
//! | [`Walker`] | Agent state `(pos, dir)` for guard/robot simulations |
//!
//! Lattice / polygon helpers live in [`lattice`].
//!
//! # Conventions
//!
//! - **x** increases right, **y** increases **down** (AoC map default).
//! - [`Dir`] has **no** standstill variant; facing is always a unit step.
//! - Geometric rectangle membership: [`Rect::contains`].
//! - Raw neighbors: [`Pos::neighbors4`] / [`neighbors8`] (no clipping).
//! - Map storage / map-aware `near` / pathfinding: [`crate::grid`] (separate module).
//!
//! # Note on naming
//!
//! [`Rect`] is the Scala/Kotlin `Box` equivalent (avoids clashing with
//! [`std::boxed::Box`]). 2D stays unprefixed; 3D later is `Rect3` / `Pos3`.

mod dir;
mod lattice;
mod pos;
mod rect;
mod walker;

pub use dir::Dir;
pub use lattice::{
    BresenhamLine, LatticeLine, bresenham_line, lattice_line, lattice_line_exclusive, picks,
    picks2, shoelace, shoelace2,
};
pub use pos::Pos;
pub use rect::Rect;
pub use walker::Walker;
