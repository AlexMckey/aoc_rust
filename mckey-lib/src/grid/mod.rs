//! Dense and sparse 2D maps for Advent of Code.
//!
//! Built on [`crate::geometry`] (`Pos`, `Dir`, `Rect`). This module owns
//! **storage** and map-aware ops (`near`, `step`, orientations, parse) — not free
//! lattice geometry.
//!
//! # Types
//!
//! | Type | Role |
//! |------|------|
//! | [`Grid`] | Dense, origin `(0,0)`, row-major `Vec` |
//! | [`MapGrid`] | Sparse `HashMap<Pos, T>` + [`Rect`] envelope |
//! | [`CharGrid`] | Alias [`Grid<char>`] |
//!
//! # Naming choices
//!
//! - **`fill_with`** (not `tabulate`): pairs with [`Grid::fill`]; same idea as
//!   [`std::array::from_fn`].
//! - **No `MapGrid::in_bounds`**: use `map.bounds().contains(p)`. Sparse `contains`
//!   means **key present**; geometric membership lives on [`Rect`].
//! - **No `near4` / `near8`**: `near(p, &Dir::AXIS, …)` / `&Dir::ALL8`.
//! - File [`grid.rs`](grid.rs) holds the dense type (submodule name `grid` under
//!   `crate::grid` — clippy module_inception allowed).
//!
//! Pathfinding lives in [`crate::traverse`] — **not** on `Grid` itself.
//! Neighbors at the call site: `g.near(p, &Dir::AXIS, …)`.
//! Wishlist: repo-root `FUTURE.md`.

mod error;
#[allow(clippy::module_inception)]
mod grid;
mod map_grid;

pub use error::GridError;
pub use grid::{CharGrid, Grid};
pub use map_grid::MapGrid;
