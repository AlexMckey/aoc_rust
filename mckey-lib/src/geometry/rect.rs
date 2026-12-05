//! Inclusive axis-aligned rectangles on the integer lattice.
//!
//! Named [`Rect`] (not `Box`) to avoid clashing with [`std::boxed::Box`].
//! 3D later: `Rect3` (keep 2D as plain `Rect`, not `Rect2`).

use super::Pos;
use std::fmt;

/// Inclusive axis-aligned rectangle on the integer lattice.
///
/// Equivalent of Scala/Kotlin `Box`. Future 3D type: `Rect3`.
///
/// # Model
///
/// - Corners [`min`](Rect::min) and [`max`](Rect::max) are **inclusive**
///   (`min.x..=max.x`, `min.y..=max.y` when non-empty).
/// - **Empty** rect: `min.x > max.x || min.y > max.y` (inverted bounds).
///   This is the single representation of “no area” (union identity, failed
///   intersect / deflate), similar to empty intervals and Scala `Box.Empty`.
///
/// # Dense vs sparse grids (contract for [`crate::grid`])
///
/// - **Dense**: cell exists ⇔ `rect.contains(p)` (grid origin-aligned size).
/// - **Sparse**: cell exists ⇔ key in map; `Rect` is only a bounding envelope.
///
/// # Construction
///
/// Prefer [`Rect::new`] (normalizes corner order) or [`Rect::from_size`].
/// Use [`Rect::EMPTY`] / [`Rect::empty`] for the empty value.
///
/// Note: [`area`](Rect::area) is the lattice-point count; there is no separate
/// `size()` (that name is ambiguous with dimensions — use [`width`]/[`height`]/
/// or [`dims`](Rect::dims)).
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct Rect {
    /// Inclusive lower-left corner when non-empty (smaller x and y).
    pub min: Pos,
    /// Inclusive upper-right corner when non-empty (larger x and y).
    pub max: Pos,
}

impl Rect {
    /// Canonical empty rect (`min` past `max`).
    ///
    /// `is_empty() == true`, `area() == 0`, `contains` always false.
    pub const EMPTY: Self = Self {
        min: Pos::new(1, 1),
        max: Pos::new(0, 0),
    };

    /// Returns the empty rect (same as [`EMPTY`](Self::EMPTY)).
    pub const fn empty() -> Self {
        Self::EMPTY
    }

    /// Builds a rect from two corners; **normalizes** so `min = a.min(b)`,
    /// `max = a.max(b)`.
    pub fn new(a: Pos, b: Pos) -> Self {
        Self {
            min: a.min(b),
            max: a.max(b),
        }
    }

    /// Rect from origin `(0,0)` to `p` (corners normalized).
    pub fn new_from_origin(p: Pos) -> Self {
        Self::new(Pos::ZERO, p)
    }

    /// Single-cell rect containing only `p`.
    pub fn single(p: Pos) -> Self {
        Self { min: p, max: p }
    }

    /// Origin-aligned dense map bounds: `(0,0)..=(width-1, height-1)`.
    ///
    /// Returns [`EMPTY`](Self::EMPTY) if `width <= 0 || height <= 0`.
    pub fn from_size(width: i32, height: i32) -> Self {
        if width <= 0 || height <= 0 {
            Self::EMPTY
        } else {
            Self {
                min: Pos::ZERO,
                max: Pos::new(width - 1, height - 1),
            }
        }
    }

    /// Smallest rect containing every point; [`EMPTY`](Self::EMPTY) if none.
    pub fn bounding(points: impl IntoIterator<Item = Pos>) -> Self {
        let mut iter = points.into_iter();
        let Some(first) = iter.next() else {
            return Self::EMPTY;
        };
        let mut r = Self::single(first);
        for p in iter {
            r = r.expand_to_include(p);
        }
        r
    }

    /// `true` when the rect has no lattice points (`min` past `max` on an axis).
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.min.x > self.max.x || self.min.y > self.max.y
    }

    /// Negation of [`is_empty`](Self::is_empty).
    pub const fn is_non_empty(self) -> bool {
        !self.is_empty()
    }

    /// Number of columns when non-empty: `max.x - min.x + 1`; else `0`.
    pub fn width(self) -> i32 {
        if self.is_empty() {
            0
        } else {
            self.max.x - self.min.x + 1
        }
    }

    /// Number of rows when non-empty: `max.y - min.y + 1`; else `0`.
    pub fn height(self) -> i32 {
        if self.is_empty() {
            0
        } else {
            self.max.y - self.min.y + 1
        }
    }

    /// Dimensions as `Pos::new(width, height)`; `(0,0)` if empty.
    pub fn dims(self) -> Pos {
        Pos::new(self.width(), self.height())
    }

    /// Lattice point count as `i64` (`width * height`); `0` if empty.
    pub fn area(self) -> i64 {
        self.width() as i64 * self.height() as i64
    }

    /// Inclusive containment of a point. Always `false` if empty.
    #[inline]
    pub fn contains(self, p: Pos) -> bool {
        self.is_non_empty()
            && (self.min.x..=self.max.x).contains(&p.x)
            && (self.min.y..=self.max.y).contains(&p.y)
    }

    /// Whether `other` is completely inside `self` (empty ⊆ anything).
    pub fn contains_rect(self, other: Self) -> bool {
        if other.is_empty() {
            return true;
        }
        if self.is_empty() {
            return false;
        }
        self.contains(other.min) && self.contains(other.max)
    }

    /// Axis-aligned union (smallest rect covering both). `empty ∪ r = r`.
    pub fn union(self, other: Self) -> Self {
        match (self.is_empty(), other.is_empty()) {
            (true, true) => Self::EMPTY,
            (true, false) => other,
            (false, true) => self,
            (false, false) => Self {
                min: self.min.min(other.min),
                max: self.max.max(other.max),
            },
        }
    }

    /// Intersection; may be empty if no overlap.
    pub fn intersect(self, other: Self) -> Self {
        if self.is_empty() || other.is_empty() {
            return Self::EMPTY;
        }
        let min = self.min.max(other.min);
        let max = self.max.min(other.max);
        let r = Self { min, max };
        if r.is_empty() { Self::EMPTY } else { r }
    }

    /// Expands to include `p` (no-op if already contains). Empty + p = single cell.
    pub fn expand_to_include(self, p: Pos) -> Self {
        if self.is_empty() {
            Self::single(p)
        } else if self.contains(p) {
            self
        } else {
            Self {
                min: self.min.min(p),
                max: self.max.max(p),
            }
        }
    }

    /// Grows by `by` cells on every side (`by >= 0`). Empty stays empty.
    ///
    /// # Panics
    ///
    /// If `by < 0`.
    pub fn inflate(self, by: i32) -> Self {
        assert!(by >= 0, "inflate amount must be non-negative, got {by}");
        if self.is_empty() {
            Self::EMPTY
        } else {
            Self {
                min: Pos::new(self.min.x - by, self.min.y - by),
                max: Pos::new(self.max.x + by, self.max.y + by),
            }
        }
    }

    /// Shrinks by `by` cells on every side; may become empty.
    ///
    /// # Panics
    ///
    /// If `by < 0`.
    pub fn deflate(self, by: i32) -> Self {
        assert!(by >= 0, "deflate amount must be non-negative, got {by}");
        if self.is_empty() {
            return Self::EMPTY;
        }
        let r = Self {
            min: Pos::new(self.min.x + by, self.min.y + by),
            max: Pos::new(self.max.x - by, self.max.y - by),
        };
        if r.is_empty() { Self::EMPTY } else { r }
    }

    /// Four corners when non-empty.
    ///
    /// Order: `(min, (max.x, min.y), max, (min.x, max.y))`.
    /// Empty → [`None`] (no sentinel zeros).
    #[must_use]
    pub fn corners(self) -> Option<[Pos; 4]> {
        if self.is_empty() {
            None
        } else {
            Some([
                self.min,
                Pos::new(self.max.x, self.min.y),
                self.max,
                Pos::new(self.min.x, self.max.y),
            ])
        }
    }

    /// Number of boundary lattice points; `0` if empty.
    ///
    /// - 1×1: `1`
    /// - otherwise: `2 * (w + h) - 4` (corners counted once).
    pub fn perimeter(self) -> i64 {
        let w = self.width() as i64;
        let h = self.height() as i64;
        if w == 0 || h == 0 {
            0
        } else if w == 1 && h == 1 {
            1
        } else if w == 1 {
            h
        } else if h == 1 {
            w
        } else {
            2 * (w + h) - 4
        }
    }

    /// Iterates all lattice points in row-major order (`y` outer, `x` inner).
    #[must_use]
    pub fn iter(self) -> RectIter {
        if self.is_empty() {
            RectIter {
                x: 0,
                y: 0,
                min_x: 0,
                max_x: -1,
                max_y: -1,
                done: true,
            }
        } else {
            RectIter {
                x: self.min.x,
                y: self.min.y,
                min_x: self.min.x,
                max_x: self.max.x,
                max_y: self.max.y,
                done: false,
            }
        }
    }

    /// Iterates boundary cells only (no strict interior). Empty → empty.
    ///
    /// Streaming: no heap allocation (unlike a collected edge list).
    #[must_use]
    pub fn edge_iter(self) -> RectEdgeIter {
        if self.is_empty() {
            return RectEdgeIter::done();
        }
        let remaining = self.perimeter() as usize;
        let w = self.width();
        let h = self.height();
        if w == 1 && h == 1 {
            return RectEdgeIter {
                min_x: self.min.x,
                min_y: self.min.y,
                max_x: self.max.x,
                max_y: self.max.y,
                phase: EdgePhase::Single,
                cur: 0,
                remaining,
            };
        }
        RectEdgeIter {
            min_x: self.min.x,
            min_y: self.min.y,
            max_x: self.max.x,
            max_y: self.max.y,
            phase: EdgePhase::Top,
            cur: self.min.x,
            remaining,
        }
    }
}

impl fmt::Display for Rect {
    /// Formats as `[min:max]` or `[]` if empty.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            f.write_str("[]")
        } else {
            write!(f, "[{}:{}]", self.min, self.max)
        }
    }
}

/// Iterator over all cells in a [`Rect`] (row-major).
#[derive(Clone, Debug)]
pub struct RectIter {
    x: i32,
    y: i32,
    min_x: i32,
    max_x: i32,
    max_y: i32,
    done: bool,
}

impl Iterator for RectIter {
    type Item = Pos;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let cur = Pos::new(self.x, self.y);
        if self.x < self.max_x {
            self.x += 1;
        } else if self.y < self.max_y {
            self.y += 1;
            self.x = self.min_x;
        } else {
            self.done = true;
        }
        Some(cur)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        if self.done {
            return (0, Some(0));
        }
        let remaining_in_row = (self.max_x - self.x + 1) as usize;
        let full_rows_below = (self.max_y - self.y) as usize;
        let row_w = (self.max_x - self.min_x + 1) as usize;
        let n = remaining_in_row + full_rows_below * row_w;
        (n, Some(n))
    }
}

impl ExactSizeIterator for RectIter {}

/// Which side of the boundary is being walked (CW from top row).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EdgePhase {
    /// Single-cell rect: yield min once.
    Single,
    /// `y = min_y`, `x` from min to max.
    Top,
    /// `x = max_x`, `y` from min_y+1 to max_y.
    Right,
    /// `y = max_y`, `x` from max_x-1 down to min_x.
    Bottom,
    /// `x = min_x`, `y` from max_y-1 down to min_y+1.
    Left,
    Done,
}

/// Streaming iterator over boundary cells of a [`Rect`] (no heap allocation).
#[derive(Clone, Debug)]
pub struct RectEdgeIter {
    min_x: i32,
    min_y: i32,
    max_x: i32,
    max_y: i32,
    phase: EdgePhase,
    /// Current x (Top/Bottom) or y (Right/Left).
    cur: i32,
    remaining: usize,
}

impl RectEdgeIter {
    fn done() -> Self {
        Self {
            min_x: 0,
            min_y: 0,
            max_x: 0,
            max_y: 0,
            phase: EdgePhase::Done,
            cur: 0,
            remaining: 0,
        }
    }
}

impl Iterator for RectEdgeIter {
    type Item = Pos;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            self.phase = EdgePhase::Done;
            return None;
        }
        let pos = match self.phase {
            EdgePhase::Done => return None,
            EdgePhase::Single => {
                self.phase = EdgePhase::Done;
                Pos::new(self.min_x, self.min_y)
            }
            EdgePhase::Top => {
                let p = Pos::new(self.cur, self.min_y);
                if self.cur < self.max_x {
                    self.cur += 1;
                } else if self.min_y == self.max_y {
                    // horizontal only
                    self.phase = EdgePhase::Done;
                } else {
                    self.phase = EdgePhase::Right;
                    self.cur = self.min_y + 1;
                }
                p
            }
            EdgePhase::Right => {
                let p = Pos::new(self.max_x, self.cur);
                if self.cur < self.max_y {
                    self.cur += 1;
                } else if self.min_x == self.max_x {
                    // vertical only (top was single cell at min)
                    self.phase = EdgePhase::Done;
                } else {
                    self.phase = EdgePhase::Bottom;
                    self.cur = self.max_x - 1;
                }
                p
            }
            EdgePhase::Bottom => {
                let p = Pos::new(self.cur, self.max_y);
                if self.cur > self.min_x {
                    self.cur -= 1;
                } else {
                    // next: left column interior, if any
                    if self.max_y - 1 > self.min_y {
                        self.phase = EdgePhase::Left;
                        self.cur = self.max_y - 1;
                    } else {
                        self.phase = EdgePhase::Done;
                    }
                }
                p
            }
            EdgePhase::Left => {
                let p = Pos::new(self.min_x, self.cur);
                if self.cur > self.min_y + 1 {
                    self.cur -= 1;
                } else {
                    self.phase = EdgePhase::Done;
                }
                p
            }
        };
        self.remaining -= 1;
        Some(pos)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl ExactSizeIterator for RectEdgeIter {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn p(x: i32, y: i32) -> Pos {
        Pos::new(x, y)
    }

    fn r(x0: i32, y0: i32, x1: i32, y1: i32) -> Rect {
        Rect::new(p(x0, y0), p(x1, y1))
    }

    // --- construction ------------------------------------------------------

    #[test]
    fn empty_canonical() {
        assert!(Rect::EMPTY.is_empty());
        assert!(Rect::empty().is_empty());
        assert_eq!(Rect::EMPTY.area(), 0);
        assert_eq!(Rect::EMPTY.width(), 0);
        assert_eq!(Rect::EMPTY.height(), 0);
        assert!(!Rect::EMPTY.contains(p(0, 0)));
        assert!(!Rect::EMPTY.contains(p(1, 1)));
    }

    #[test]
    fn new_normalizes_corners() {
        let a = Rect::new(p(3, 1), p(0, 4));
        assert_eq!(a.min, p(0, 1));
        assert_eq!(a.max, p(3, 4));
        assert!(!a.is_empty());
    }

    #[test]
    fn single_and_from_origin() {
        assert_eq!(Rect::single(p(2, 3)).area(), 1);
        assert!(Rect::single(p(2, 3)).contains(p(2, 3)));
        assert!(!Rect::single(p(2, 3)).contains(p(2, 4)));

        let o = Rect::new_from_origin(p(2, 1));
        assert_eq!(o.min, p(0, 0));
        assert_eq!(o.max, p(2, 1));
        assert_eq!(o.area(), 3 * 2);
    }

    #[test]
    fn from_size_inclusive_cells() {
        // 3×2 grid → cells (0,0)..=(2,1)
        let g = Rect::from_size(3, 2);
        assert_eq!(g.min, p(0, 0));
        assert_eq!(g.max, p(2, 1));
        assert_eq!(g.area(), 6);
        assert!(g.contains(p(2, 1)));
        assert!(!g.contains(p(3, 0)));
        assert!(!g.contains(p(0, 2)));

        assert!(Rect::from_size(0, 5).is_empty());
        assert!(Rect::from_size(5, 0).is_empty());
        assert!(Rect::from_size(-1, 2).is_empty());
        assert_eq!(Rect::from_size(1, 1), Rect::single(p(0, 0)));
    }

    #[test]
    fn bounding() {
        assert!(Rect::bounding([]).is_empty());
        assert_eq!(Rect::bounding([p(1, 1)]), Rect::single(p(1, 1)));
        let b = Rect::bounding([p(1, 5), p(3, 0), p(2, 2)]);
        assert_eq!(b.min, p(1, 0));
        assert_eq!(b.max, p(3, 5));
    }

    // --- metrics -----------------------------------------------------------

    #[test]
    fn width_height_area_dims() {
        let a = r(1, 2, 4, 5); // w=4, h=4
        assert_eq!(a.width(), 4);
        assert_eq!(a.height(), 4);
        assert_eq!(a.area(), 16);
        assert_eq!(a.dims(), p(4, 4));
        assert!(a.is_non_empty());
    }

    #[test]
    fn contains_inclusive_edges() {
        let a = r(0, 0, 2, 2);
        assert!(a.contains(p(0, 0)));
        assert!(a.contains(p(2, 2)));
        assert!(a.contains(p(1, 2)));
        assert!(!a.contains(p(3, 1)));
        assert!(!a.contains(p(-1, 0)));
    }

    // --- set ops -----------------------------------------------------------

    #[test]
    fn contains_rect_and_empty_subset() {
        let outer = r(0, 0, 5, 5);
        let inner = r(1, 1, 2, 2);
        assert!(outer.contains_rect(inner));
        assert!(!inner.contains_rect(outer));
        assert!(outer.contains_rect(Rect::EMPTY)); // empty ⊆ anything
        assert!(!Rect::EMPTY.contains_rect(outer));
        assert!(Rect::EMPTY.contains_rect(Rect::EMPTY));
    }

    #[test]
    fn union() {
        assert_eq!(Rect::EMPTY.union(Rect::EMPTY), Rect::EMPTY);
        let a = r(0, 0, 1, 1);
        assert_eq!(Rect::EMPTY.union(a), a);
        assert_eq!(a.union(Rect::EMPTY), a);

        let b = r(2, 3, 4, 5);
        let u = a.union(b);
        assert_eq!(u.min, p(0, 0));
        assert_eq!(u.max, p(4, 5));
    }

    #[test]
    fn intersect() {
        let a = r(0, 0, 3, 3);
        let b = r(2, 2, 5, 5);
        let i = a.intersect(b);
        assert_eq!(i, r(2, 2, 3, 3));
        assert_eq!(i.area(), 4);

        assert!(a.intersect(r(10, 10, 12, 12)).is_empty());
        assert!(Rect::EMPTY.intersect(a).is_empty());
        assert!(a.intersect(Rect::EMPTY).is_empty());
    }

    #[test]
    fn expand_to_include() {
        assert_eq!(
            Rect::EMPTY.expand_to_include(p(3, 4)),
            Rect::single(p(3, 4))
        );
        let a = Rect::single(p(0, 0)).expand_to_include(p(2, 1));
        assert_eq!(a, r(0, 0, 2, 1));
        assert_eq!(a.expand_to_include(p(1, 0)), a); // already inside
    }

    #[test]
    fn inflate_deflate() {
        let a = r(1, 1, 3, 3);
        assert_eq!(a.inflate(1), r(0, 0, 4, 4));
        assert_eq!(a.deflate(1), Rect::single(p(2, 2)));
        assert!(a.deflate(2).is_empty());
        assert!(Rect::EMPTY.inflate(5).is_empty());
        assert!(Rect::EMPTY.deflate(1).is_empty());
    }

    #[test]
    #[should_panic]
    fn inflate_negative_panics() {
        let _ = r(0, 0, 1, 1).inflate(-1);
    }

    #[test]
    #[should_panic]
    fn deflate_negative_panics() {
        let _ = r(0, 0, 1, 1).deflate(-1);
    }

    // --- corners / perimeter / display -------------------------------------

    #[test]
    fn corners_order() {
        let a = r(0, 0, 2, 3);
        assert_eq!(a.corners(), Some([p(0, 0), p(2, 0), p(2, 3), p(0, 3)]));
        assert_eq!(Rect::EMPTY.corners(), None);
    }

    #[test]
    fn perimeter() {
        assert_eq!(Rect::EMPTY.perimeter(), 0);
        assert_eq!(Rect::single(p(0, 0)).perimeter(), 1);
        assert_eq!(r(0, 0, 2, 0).perimeter(), 3); // 1×3 row
        assert_eq!(r(0, 0, 0, 4).perimeter(), 5); // 5×1 col
        // 3×3: boundary 8
        assert_eq!(r(0, 0, 2, 2).perimeter(), 8);
        // 4×3: 2*(4+3)-4 = 10
        assert_eq!(r(0, 0, 3, 2).perimeter(), 10);
    }

    #[test]
    fn display() {
        assert_eq!(format!("{}", Rect::EMPTY), "[]");
        assert_eq!(format!("{}", r(1, 2, 3, 4)), "[(1,2):(3,4)]");
    }

    // --- iterators ---------------------------------------------------------

    #[test]
    fn iter_row_major_and_count() {
        let a = r(1, 2, 2, 3); // 2×2
        let cells: Vec<_> = a.iter().collect();
        assert_eq!(cells, vec![p(1, 2), p(2, 2), p(1, 3), p(2, 3)]);
        assert_eq!(a.iter().len(), a.area() as usize);
        assert_eq!(Rect::EMPTY.iter().count(), 0);
        assert_eq!(
            Rect::single(p(5, 5)).iter().collect::<Vec<_>>(),
            vec![p(5, 5)]
        );
    }

    #[test]
    fn edge_iter_no_interior_duplicates() {
        let a = r(0, 0, 2, 2); // 3×3
        let edge: Vec<_> = a.edge_iter().collect();
        assert_eq!(edge.len() as i64, a.perimeter());
        let set: HashSet<_> = edge.iter().copied().collect();
        assert_eq!(set.len(), edge.len()); // no duplicate corners
        assert!(!set.contains(&p(1, 1))); // interior excluded
        assert!(set.contains(&p(0, 0)));
        assert!(set.contains(&p(1, 0)));
        assert!(set.contains(&p(2, 1)));

        assert_eq!(Rect::EMPTY.edge_iter().count(), 0);
        assert_eq!(
            Rect::single(p(0, 0)).edge_iter().collect::<Vec<_>>(),
            vec![p(0, 0)]
        );
    }

    #[test]
    fn edge_iter_matches_perimeter_for_rectangles() {
        for (w, h) in [(1, 1), (1, 5), (5, 1), (2, 2), (4, 3), (10, 7)] {
            let rect = Rect::from_size(w, h);
            assert_eq!(
                rect.edge_iter().count() as i64,
                rect.perimeter(),
                "w={w} h={h}"
            );
        }
    }

    /// Any inverted bounds count as empty, not only `EMPTY` sentinel.
    #[test]
    fn arbitrary_empty_is_empty() {
        let weird = Rect {
            min: p(5, 0),
            max: p(1, 10),
        };
        assert!(weird.is_empty());
        assert_eq!(weird.area(), 0);
        assert!(!weird.contains(p(3, 5)));
        assert_eq!(weird.union(r(0, 0, 1, 1)), r(0, 0, 1, 1));
    }
}
