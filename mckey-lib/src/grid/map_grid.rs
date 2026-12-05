//! Sparse grid: `HashMap<Pos, T>` + envelope [`Rect`].
//!
//! # Semantics
//!
//! - [`contains`](MapGrid::contains) — **key present** (not geometric membership).
//! - Envelope: [`bounds`](MapGrid::bounds) → use `map.bounds().contains(p)` for geometry
//!   (no separate `in_bounds`; see module note below).
//!
//! # Not in P0 (use instead)
//!
//! | Dropped | Replacement |
//! |---------|-------------|
//! | `in_bounds(p)` | `map.bounds().contains(p)` |
//! | `has_cell` | [`contains`](MapGrid::contains) |
//! | `updated_if_contains` | `if map.contains(p) { map.updated(p, v) } else { map }` |
//! | `near4` / `near8` | `near(p, &Dir::AXIS, …)` / `&Dir::ALL8` |
//! | BFS / flood / components | [`crate::traverse`] |
//! | `find_value` / `positions_*` | [`find`](MapGrid::find) / [`find_all`](MapGrid::find_all) |
//! | `*Around` (rot around point) | day-local / future wishlist |
//!
//! ## Why no `in_bounds`?
//!
//! On sparse maps “inside envelope” and “has a cell” are different — that part stays.
//! But envelope checks already exist on [`Rect`]: adding `in_bounds` only renames
//! `bounds().contains(p)` and invites dense/sparse API confusion.
//! Keep the geometric test on [`Rect`]; keep `contains` for keys only.
//!
//! When is envelope useful?
//! - After `from_lines_skip`, `bounds` is the **full input rectangle** (holes allowed).
//! - Clip movement / render: `if map.bounds().contains(p) { … }` even if `!map.contains(p)`.

use crate::geometry::{Dir, Pos, Rect};
use crate::grid::Grid;
use crate::grid::error::GridError;
use std::collections::HashMap;
use std::fmt;

/// Sparse map of stored cells plus a bounding [`Rect`] envelope.
#[derive(Clone, Debug)]
pub struct MapGrid<T> {
    cells: HashMap<Pos, T>,
    bounds: Rect,
}

impl<T> Default for MapGrid<T> {
    fn default() -> Self {
        Self::empty()
    }
}

impl<T: PartialEq> PartialEq for MapGrid<T> {
    /// Equality by **cells only** (bounds may differ if both cover the same keys).
    fn eq(&self, other: &Self) -> bool {
        self.cells == other.cells
    }
}

impl<T: Eq> Eq for MapGrid<T> {}

impl<T> MapGrid<T> {
    pub fn empty() -> Self {
        Self {
            cells: HashMap::new(),
            bounds: Rect::EMPTY,
        }
    }

    pub fn single(pos: Pos, value: T) -> Self {
        let mut cells = HashMap::new();
        cells.insert(pos, value);
        Self {
            cells,
            bounds: Rect::single(pos),
        }
    }

    /// Build from entries; `bounds` = bounding box of keys (or empty).
    pub fn from_iter(items: impl IntoIterator<Item = (Pos, T)>) -> Self {
        let cells: HashMap<Pos, T> = items.into_iter().collect();
        Self::from_map(cells)
    }

    pub fn from_map(cells: HashMap<Pos, T>) -> Self {
        if cells.is_empty() {
            return Self::empty();
        }
        let bounds = Rect::bounding(cells.keys().copied());
        Self { cells, bounds }
    }

    /// Explicit envelope; every key must lie in `bounds`.
    pub fn from_map_with_bounds(cells: HashMap<Pos, T>, bounds: Rect) -> Result<Self, GridError> {
        if cells.is_empty() {
            return Ok(Self::empty());
        }
        if bounds.is_empty() {
            return Err(GridError::BoundsDoNotCoverKeys);
        }
        if cells.keys().any(|p| !bounds.contains(*p)) {
            return Err(GridError::BoundsDoNotCoverKeys);
        }
        Ok(Self { cells, bounds })
    }

    /// Dense → sparse, keeping cells where `keep` is true.
    /// Bounds = full dense rect (including holes).
    pub fn from_grid(grid: &Grid<T>, mut keep: impl FnMut(&T) -> bool) -> Self
    where
        T: Clone,
    {
        if grid.is_empty() {
            return Self::empty();
        }
        let mut cells = HashMap::new();
        for (p, v) in grid.iter() {
            if keep(v) {
                cells.insert(p, v.clone());
            }
        }
        let bounds = Rect::from_size(grid.width(), grid.height());
        if cells.is_empty() {
            // Keep empty map but preserve envelope of original grid.
            return Self { cells, bounds };
        }
        Self { cells, bounds }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Geometric envelope (may include holes / empty keys).
    #[inline]
    pub fn bounds(&self) -> Rect {
        self.bounds
    }

    /// `true` if `p` is a stored key.
    #[inline]
    pub fn contains(&self, p: Pos) -> bool {
        self.cells.contains_key(&p)
    }

    #[inline]
    pub fn get(&self, p: Pos) -> Option<&T> {
        self.cells.get(&p)
    }

    #[inline]
    pub fn get_mut(&mut self, p: Pos) -> Option<&mut T> {
        self.cells.get_mut(&p)
    }

    /// Insert/update; expands envelope.
    pub fn insert(&mut self, p: Pos, value: T) -> Option<T> {
        let prev = self.cells.insert(p, value);
        self.bounds = self.bounds.expand_to_include(p);
        prev
    }

    /// Remove key; recomputes envelope from remaining keys.
    pub fn remove(&mut self, p: Pos) -> Option<T> {
        let prev = self.cells.remove(&p)?;
        self.bounds = if self.cells.is_empty() {
            Rect::EMPTY
        } else {
            Rect::bounding(self.cells.keys().copied())
        };
        Some(prev)
    }

    #[must_use]
    pub fn updated(&self, p: Pos, value: T) -> Self
    where
        T: Clone,
    {
        let mut next = self.clone();
        next.insert(p, value);
        next
    }

    #[must_use]
    pub fn removed(&self, p: Pos) -> Self
    where
        T: Clone,
    {
        let mut next = self.clone();
        next.remove(p);
        next
    }

    pub fn iter(&self) -> impl Iterator<Item = (Pos, &T)> + '_ {
        self.cells.iter().map(|(&p, v)| (p, v))
    }

    pub fn positions(&self) -> impl Iterator<Item = Pos> + '_ {
        self.cells.keys().copied()
    }

    pub fn values(&self) -> impl Iterator<Item = &T> + '_ {
        self.cells.values()
    }

    pub fn find(&self, mut pred: impl FnMut(&T) -> bool) -> Option<Pos> {
        self.iter().find_map(|(p, v)| pred(v).then_some(p))
    }

    pub fn find_all<'a>(
        &'a self,
        mut pred: impl FnMut(&T) -> bool + 'a,
    ) -> impl Iterator<Item = Pos> + 'a {
        self.iter().filter_map(move |(p, v)| pred(v).then_some(p))
    }

    pub fn count(&self, mut pred: impl FnMut(&T) -> bool) -> usize {
        self.cells.values().filter(|v| pred(v)).count()
    }

    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> MapGrid<U> {
        let cells = self.cells.into_iter().map(|(p, v)| (p, f(v))).collect();
        MapGrid {
            cells,
            bounds: self.bounds,
        }
    }

    pub fn map_pos<U>(&self, mut f: impl FnMut(Pos, &T) -> U) -> MapGrid<U> {
        let cells = self.cells.iter().map(|(&p, v)| (p, f(p, v))).collect();
        MapGrid {
            cells,
            bounds: self.bounds,
        }
    }

    /// Neighbors that **have a stored key** and pass `passable`.
    pub fn near<'a>(
        &'a self,
        p: Pos,
        dirs: &'a [Dir],
        mut passable: impl FnMut(Pos, &T) -> bool + 'a,
    ) -> impl Iterator<Item = Pos> + 'a {
        dirs.iter().filter_map(move |&d| {
            let n = p + d;
            let cell = self.get(n)?;
            if passable(n, cell) { Some(n) } else { None }
        })
    }

    /// One step from `p` in direction `d` if the destination is a **stored key**.
    #[inline]
    #[must_use]
    pub fn step(&self, p: Pos, d: Dir) -> Option<Pos> {
        let n = p + d;
        self.contains(n).then_some(n)
    }

    /// Cells from `start` **inclusive**, walking `dir`, while each cell is a stored key.
    pub fn ray(&self, start: Pos, dir: Dir) -> impl Iterator<Item = (Pos, &T)> + '_ {
        let mut p = start;
        let mut first = true;
        std::iter::from_fn(move || {
            if first {
                first = false;
            } else {
                p = p + dir;
            }
            self.get(p).map(|v| (p, v))
        })
    }

    /// Shift all keys by `delta`; envelope follows.
    #[must_use]
    pub fn translate(&self, delta: Pos) -> Self
    where
        T: Clone,
    {
        let cells = self
            .cells
            .iter()
            .map(|(&p, v)| (p + delta, v.clone()))
            .collect();
        Self::from_map(cells)
    }

    /// Union; `other` wins on key conflict.
    #[must_use]
    pub fn merge(&self, other: &Self) -> Self
    where
        T: Clone,
    {
        let mut cells = self.cells.clone();
        for (&p, v) in &other.cells {
            cells.insert(p, v.clone());
        }
        Self::from_map(cells)
    }

    /// Dense grid covering [`bounds`](Self::bounds), origin rebased to [`Pos::ZERO`].
    /// Missing keys filled with `fill`.
    pub fn to_grid(&self, fill: T) -> Grid<T>
    where
        T: Clone,
    {
        if self.bounds.is_empty() {
            return Grid::empty();
        }
        let w = self.bounds.width();
        let h = self.bounds.height();
        let min = self.bounds.min;
        Grid::fill_with(w, h, |p| {
            let abs = Pos::new(min.x + p.x, min.y + p.y);
            self.cells
                .get(&abs)
                .cloned()
                .unwrap_or_else(|| fill.clone())
        })
        .expect("bounds width/height are non-negative")
    }
}

impl MapGrid<char> {
    /// Parse lines; skip chars for which `skip` is true.
    ///
    /// Envelope = full input rectangle `(0,0)..=(w-1,h-1)` (holes allowed), even if
    /// corners were skipped — so `bounds().contains` still matches the original map size.
    pub fn from_lines_skip(
        lines: impl IntoIterator<Item = impl AsRef<str>>,
        mut skip: impl FnMut(char) -> bool,
    ) -> Self {
        let lines: Vec<String> = lines.into_iter().map(|l| l.as_ref().to_owned()).collect();
        if lines.is_empty() {
            return Self::empty();
        }
        let height = lines.len() as i32;
        let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
        let mut cells = HashMap::new();
        for (y, line) in lines.iter().enumerate() {
            for (x, ch) in line.chars().enumerate() {
                if !skip(ch) {
                    cells.insert(Pos::new(x as i32, y as i32), ch);
                }
            }
        }
        let bounds = Rect::from_size(width, height);
        if cells.is_empty() {
            return Self { cells, bounds };
        }
        Self { cells, bounds }
    }
}

impl<T: fmt::Display> fmt::Display for MapGrid<T> {
    /// Print envelope rectangle; missing cells as `'.'`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.bounds.is_empty() {
            return Ok(());
        }
        let min = self.bounds.min;
        let max = self.bounds.max;
        for y in min.y..=max.y {
            if y > min.y {
                writeln!(f)?;
            }
            for x in min.x..=max.x {
                let p = Pos::new(x, y);
                match self.cells.get(&p) {
                    Some(v) => write!(f, "{v}")?,
                    None => write!(f, ".")?,
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Dir;

    #[test]
    fn sparse_contains_vs_bounds() {
        let m = MapGrid::from_lines_skip(["#.#", "..."], |c| c == '.');
        assert_eq!(m.len(), 2);
        assert!(m.contains(Pos::new(0, 0)));
        assert!(!m.contains(Pos::new(1, 0))); // hole
        assert!(m.bounds().contains(Pos::new(1, 0))); // still in envelope
        assert!(m.bounds().contains(Pos::new(2, 1)));
        assert!(!m.bounds().contains(Pos::new(3, 0)));
    }

    #[test]
    fn insert_remove_translate_merge() {
        let mut m = MapGrid::single(Pos::new(1, 1), 'A');
        m.insert(Pos::new(2, 0), 'B');
        assert!(m.bounds().contains(Pos::new(1, 1)));
        assert!(m.bounds().contains(Pos::new(2, 0)));

        m.remove(Pos::new(1, 1));
        assert!(!m.contains(Pos::new(1, 1)));
        assert_eq!(m.bounds(), Rect::single(Pos::new(2, 0)));

        let t = m.translate(Pos::new(-2, 0));
        assert!(t.contains(Pos::new(0, 0)));

        let other = MapGrid::single(Pos::new(0, 0), 'Z');
        let u = t.merge(&other);
        assert_eq!(u.get(Pos::new(0, 0)), Some(&'Z')); // other wins
    }

    #[test]
    fn to_grid_and_from_grid() {
        let m = MapGrid::from_lines_skip(["#.", ".#"], |c| c == '.');
        let g = m.to_grid('.');
        assert_eq!(g.width(), 2);
        assert_eq!(g.get(Pos::new(0, 0)), Some(&'#'));
        assert_eq!(g.get(Pos::new(1, 0)), Some(&'.'));

        let back = MapGrid::from_grid(&g, |c| *c == '#');
        assert_eq!(back.len(), 2);
        assert_eq!(back.bounds(), Rect::from_size(g.width(), g.height()));
    }

    #[test]
    fn near_only_keys() {
        let m = MapGrid::from_iter([(Pos::new(0, 0), '#'), (Pos::new(1, 0), '#')]);
        let n: Vec<_> = m.near(Pos::new(0, 0), &Dir::AXIS, |_, _| true).collect();
        assert_eq!(n, vec![Pos::new(1, 0)]); // E only; S/W/N missing keys
    }

    #[test]
    fn find_count() {
        let m = MapGrid::from_iter([
            (Pos::new(0, 0), 1),
            (Pos::new(5, 5), 2),
            (Pos::new(1, 0), 1),
        ]);
        assert_eq!(m.count(|v| *v == 1), 2);
        assert!(m.find(|v| *v == 2).is_some());
    }

    #[test]
    fn eq_ignores_looser_bounds() {
        let a = MapGrid::from_iter([(Pos::ZERO, 'x')]);
        let mut cells = HashMap::new();
        cells.insert(Pos::ZERO, 'x');
        let b = MapGrid::from_map_with_bounds(cells, Rect::from_size(10, 10)).unwrap();
        assert_eq!(a, b);
    }
}
