//! Closed inclusive 1D integer interval `[start, end]`.

use std::fmt;
use std::ops::RangeInclusive;

/// Closed inclusive integer interval on `i64`.
///
/// # Model
///
/// - Non-empty: every integer `x` with `start <= x <= end`.
/// - **Empty**: `start > end` (canonical [`EMPTY`](Interval::EMPTY) = `[1, 0]`).
/// - Open / half-open bounds are **not** supported; convert at the call site
///   (`[a, b)` → `[a, b-1]`, `(a, b]` → `[a+1, b]`).
///
/// Pair hull that fills gaps is [`span`](Interval::span); set-union of many
/// intervals is [`super::IntervalSet`].
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Interval {
    /// Inclusive lower endpoint when non-empty.
    pub start: i64,
    /// Inclusive upper endpoint when non-empty.
    pub end: i64,
}

impl Interval {
    /// Canonical empty interval (`start > end`).
    pub const EMPTY: Self = Self { start: 1, end: 0 };

    /// Returns the empty interval (same as [`EMPTY`](Self::EMPTY)).
    #[inline]
    pub const fn empty() -> Self {
        Self::EMPTY
    }

    /// Builds `[start, end]`; inverted bounds become [`EMPTY`](Self::EMPTY).
    #[inline]
    pub const fn new(start: i64, end: i64) -> Self {
        if start <= end {
            Self { start, end }
        } else {
            Self::EMPTY
        }
    }

    /// `Some([start, end])` if `start <= end`, else `None`.
    #[inline]
    pub const fn try_new(start: i64, end: i64) -> Option<Self> {
        if start <= end {
            Some(Self { start, end })
        } else {
            None
        }
    }

    /// Single-point interval `[x, x]`.
    #[inline]
    pub const fn point(x: i64) -> Self {
        Self { start: x, end: x }
    }

    /// Half-open `[start, end_exclusive)` as a closed interval.
    ///
    /// Returns [`EMPTY`](Self::EMPTY) if the half-open range is empty
    /// (`end_exclusive <= start`).
    #[inline]
    pub const fn from_half_open(start: i64, end_exclusive: i64) -> Self {
        if end_exclusive <= start {
            Self::EMPTY
        } else {
            // end_exclusive >= start+1, so end_exclusive-1 is safe for i64::MIN start
            Self {
                start,
                end: end_exclusive - 1,
            }
        }
    }

    /// `true` when there are no lattice points (`start > end`).
    #[inline]
    pub const fn is_empty(self) -> bool {
        self.start > self.end
    }

    /// `true` when the interval is a single point.
    #[inline]
    pub const fn is_point(self) -> bool {
        !self.is_empty() && self.start == self.end
    }

    /// Number of integer points, or `None` if `end - start + 1` overflows `u64`
    /// (only possible near the full `i64` domain).
    pub fn checked_len(self) -> Option<u64> {
        if self.is_empty() {
            return Some(0);
        }
        let span = (self.end as i128) - (self.start as i128) + 1;
        u64::try_from(span).ok()
    }

    /// Number of integer points; panics if length does not fit in `u64`.
    pub fn len(self) -> u64 {
        self.checked_len()
            .expect("Interval::len: point count does not fit in u64")
    }

    /// Whether `x` lies in this interval.
    #[inline]
    pub const fn contains(self, x: i64) -> bool {
        !self.is_empty() && self.start <= x && x <= self.end
    }

    /// Whether every point of `other` lies in this (empty `other` is covered).
    pub const fn contains_interval(self, other: Self) -> bool {
        if other.is_empty() {
            true
        } else if self.is_empty() {
            false
        } else {
            self.start <= other.start && self.end >= other.end
        }
    }

    /// Whether the intervals share at least one point.
    pub const fn overlaps(self, other: Self) -> bool {
        !self.is_empty() && !other.is_empty() && self.start <= other.end && other.start <= self.end
    }

    /// Touching without overlap: `[1,2]` is adjacent to `[3,4]`.
    pub const fn is_adjacent(self, other: Self) -> bool {
        if self.is_empty() || other.is_empty() {
            return false;
        }
        (self.end != i64::MAX && self.end + 1 == other.start)
            || (other.end != i64::MAX && other.end + 1 == self.start)
    }

    /// Strictly entirely to the left of `other` (no touch).
    pub const fn is_before(self, other: Self) -> bool {
        !self.is_empty() && !other.is_empty() && self.end < other.start
    }

    /// Strictly entirely to the right of `other`.
    pub const fn is_after(self, other: Self) -> bool {
        other.is_before(self)
    }

    /// Set intersection; empty if disjoint.
    pub fn intersect(self, other: Self) -> Self {
        if !self.overlaps(other) {
            Self::EMPTY
        } else {
            Self::new(self.start.max(other.start), self.end.min(other.end))
        }
    }

    /// Bounding hull (may fill a gap). Not set-union — use [`super::IntervalSet`].
    pub fn span(self, other: Self) -> Self {
        if self.is_empty() {
            other
        } else if other.is_empty() {
            self
        } else {
            Self::new(self.start.min(other.start), self.end.max(other.end))
        }
    }

    /// Set difference `self \ other` as zero, one, or two closed intervals.
    pub fn difference(self, other: Self) -> Vec<Self> {
        if self.is_empty() {
            return Vec::new();
        }
        if other.is_empty() || !self.overlaps(other) {
            return vec![self];
        }

        let mut out = Vec::with_capacity(2);
        if self.start < other.start {
            out.push(Self::new(self.start, other.start - 1));
        }
        if other.end != i64::MAX && self.end > other.end {
            out.push(Self::new(other.end + 1, self.end));
        }
        out.retain(|iv| !iv.is_empty());
        out
    }

    /// Translate both endpoints by `offset` (checked; panics on overflow).
    pub fn shift(self, offset: i64) -> Self {
        if self.is_empty() || offset == 0 {
            return self;
        }
        let start = self
            .start
            .checked_add(offset)
            .expect("Interval::shift: start overflow");
        let end = self
            .end
            .checked_add(offset)
            .expect("Interval::shift: end overflow");
        Self::new(start, end)
    }

    /// Grow both ends by `amount` (negative shrinks). Empty stays empty.
    pub fn expand(self, amount: i64) -> Self {
        if self.is_empty() {
            return Self::EMPTY;
        }
        if amount == 0 {
            return self;
        }
        let start = self
            .start
            .checked_sub(amount)
            .expect("Interval::expand: start overflow");
        let end = self
            .end
            .checked_add(amount)
            .expect("Interval::expand: end overflow");
        Self::new(start, end)
    }

    /// Shrink both ends by `amount` (`expand(-amount)`).
    pub fn shrink(self, amount: i64) -> Self {
        self.expand(
            amount
                .checked_neg()
                .expect("Interval::shrink: amount negation overflow"),
        )
    }

    /// Clip to `bounds` (`intersect`).
    pub fn clamp(self, bounds: Self) -> Self {
        self.intersect(bounds)
    }

    /// Inclusive range of every integer point (empty → empty range `1..=0`).
    pub fn iter(self) -> RangeInclusive<i64> {
        if self.is_empty() {
            1..=0
        } else {
            self.start..=self.end
        }
    }
}

impl Default for Interval {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl From<RangeInclusive<i64>> for Interval {
    fn from(r: RangeInclusive<i64>) -> Self {
        let (a, b) = r.into_inner();
        Self::new(a, b)
    }
}

impl From<Interval> for RangeInclusive<i64> {
    fn from(iv: Interval) -> Self {
        if iv.is_empty() {
            // Empty inclusive range: start > end
            1..=0
        } else {
            iv.start..=iv.end
        }
    }
}

impl fmt::Display for Interval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            write!(f, "∅")
        } else {
            write!(f, "[{}..={}]", self.start, self.end)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_creates_closed_interval() {
        let i = Interval::new(1, 5);
        assert!(!i.is_empty());
        assert_eq!(i.start, 1);
        assert_eq!(i.end, 5);
        assert_eq!(i.len(), 5);
        assert!(i.contains(1));
        assert!(i.contains(5));
        assert!(!i.contains(0));
        assert!(!i.contains(6));
    }

    #[test]
    fn empty_representation() {
        assert!(Interval::EMPTY.is_empty());
        assert!(Interval::EMPTY.start > Interval::EMPTY.end);
        assert_eq!(Interval::EMPTY.len(), 0);
        assert_eq!(Interval::new(5, 1), Interval::EMPTY);
        assert!(Interval::try_new(5, 1).is_none());
    }

    #[test]
    fn point_interval() {
        let p = Interval::point(3);
        assert!(p.is_point());
        assert_eq!(p.len(), 1);
        assert!(p.contains(3));
        assert!(!p.contains(2));
    }

    #[test]
    fn from_half_open() {
        assert_eq!(Interval::from_half_open(1, 5), Interval::new(1, 4));
        assert!(Interval::from_half_open(3, 3).is_empty());
        assert!(Interval::from_half_open(5, 2).is_empty());
    }

    #[test]
    fn contains_interval() {
        let i = Interval::new(1, 10);
        assert!(i.contains(5));
        assert!(i.contains_interval(Interval::new(3, 5)));
        assert!(i.contains_interval(Interval::EMPTY));
        assert!(!Interval::EMPTY.contains_interval(i));
    }

    #[test]
    fn overlaps_and_intersect() {
        let a = Interval::new(1, 5);
        let b = Interval::new(5, 8);
        let c = Interval::new(6, 9);
        assert!(a.overlaps(b));
        assert!(!Interval::new(1, 4).overlaps(c));
        assert_eq!(a.intersect(b), Interval::point(5));
    }

    #[test]
    fn span_fills_gap() {
        assert_eq!(
            Interval::new(1, 3).span(Interval::new(10, 12)),
            Interval::new(1, 12)
        );
    }

    #[test]
    fn adjacent() {
        assert!(Interval::new(1, 3).is_adjacent(Interval::new(4, 6)));
        assert!(!Interval::new(1, 3).is_adjacent(Interval::new(5, 6)));
        assert!(!Interval::new(1, 3).is_adjacent(Interval::new(2, 4)));
    }

    #[test]
    fn difference_middle() {
        let parts = Interval::new(1, 10).difference(Interval::new(4, 6));
        assert_eq!(parts, vec![Interval::new(1, 3), Interval::new(7, 10)]);
    }

    #[test]
    fn difference_left_clip() {
        let parts = Interval::new(1, 10).difference(Interval::new(1, 3));
        assert_eq!(parts, vec![Interval::new(4, 10)]);
    }

    #[test]
    fn difference_disjoint_and_empty() {
        let src = Interval::new(1, 3);
        assert_eq!(src.difference(Interval::new(5, 7)), vec![src]);
        assert_eq!(src.difference(Interval::EMPTY), vec![src]);
        assert!(Interval::EMPTY.difference(src).is_empty());
    }

    #[test]
    fn shift_expand_shrink_clamp() {
        let i = Interval::new(10, 20);
        assert_eq!(i.shift(5), Interval::new(15, 25));
        assert_eq!(i.expand(1), Interval::new(9, 21));
        assert_eq!(i.shrink(1), Interval::new(11, 19));
        assert_eq!(i.clamp(Interval::new(0, 12)), Interval::new(10, 12));
    }

    #[test]
    fn range_inclusive_roundtrip() {
        let i = Interval::from(1..=5);
        assert_eq!(i, Interval::new(1, 5));
        let r: RangeInclusive<i64> = i.into();
        assert_eq!(r, 1..=5);
    }

    #[test]
    fn display() {
        assert_eq!(Interval::EMPTY.to_string(), "∅");
        assert_eq!(Interval::new(1, 5).to_string(), "[1..=5]");
    }

    #[test]
    fn iter_points() {
        assert_eq!(
            Interval::new(2, 4).iter().collect::<Vec<_>>(),
            vec![2, 3, 4]
        );
        assert_eq!(Interval::EMPTY.iter().count(), 0);
    }

    #[test]
    fn full_domain_checked_len() {
        let full = Interval::new(i64::MIN, i64::MAX);
        // 2^64 points — does not fit in u64
        assert!(full.checked_len().is_none());
    }
}
