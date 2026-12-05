//! Normalized set of disjoint, sorted, non-adjacent [`Interval`]s.

use super::Interval;
use std::fmt;
use std::ops::{BitAnd, BitOr, Sub};

/// Normalized multi-interval set: sorted, disjoint, **adjacent merged**.
///
/// Example: `[1..=3] ∪ [4..=6] ∪ [10..=12]` → `{[1..=6], [10..=12]}`.
///
/// All operations return a new set (immutable style).
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct IntervalSet {
    intervals: Vec<Interval>,
}

impl IntervalSet {
    /// Empty set (no components).
    pub fn empty() -> Self {
        Self {
            intervals: Vec::new(),
        }
    }

    /// Sort + merge overlapping and adjacent intervals.
    pub fn normalize(items: impl IntoIterator<Item = Interval>) -> Self {
        let mut sorted: Vec<Interval> = items.into_iter().filter(|i| !i.is_empty()).collect();
        if sorted.is_empty() {
            return Self::empty();
        }
        sorted.sort_unstable();

        let mut out = Vec::with_capacity(sorted.len());
        let mut cur = sorted[0];
        for next in sorted.into_iter().skip(1) {
            if cur.overlaps(next) || cur.is_adjacent(next) {
                cur = cur.span(next);
            } else {
                out.push(cur);
                cur = next;
            }
        }
        out.push(cur);
        Self { intervals: out }
    }

    /// Alias for [`normalize`](Self::normalize).
    #[inline]
    pub fn merge(items: impl IntoIterator<Item = Interval>) -> Self {
        Self::normalize(items)
    }

    /// Set from a single interval (empty → empty set).
    pub fn from_interval(interval: Interval) -> Self {
        if interval.is_empty() {
            Self::empty()
        } else {
            Self {
                intervals: vec![interval],
            }
        }
    }

    /// Build from pairs `(start, end)` (each pair closed inclusive).
    pub fn from_pairs(pairs: impl IntoIterator<Item = (i64, i64)>) -> Self {
        Self::normalize(pairs.into_iter().map(|(a, b)| Interval::new(a, b)))
    }

    /// Number of disjoint components.
    #[inline]
    pub fn len(&self) -> usize {
        self.intervals.len()
    }

    /// Whether the set has no components.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.intervals.is_empty()
    }

    /// Total number of covered integer points (sum of component lengths).
    ///
    /// Panics if the sum overflows `u64`.
    pub fn covered_len(&self) -> u64 {
        self.intervals
            .iter()
            .try_fold(0u64, |acc, iv| acc.checked_add(iv.len()))
            .expect("IntervalSet::covered_len: sum overflow")
    }

    /// Borrow the normalized component list.
    #[inline]
    pub fn intervals(&self) -> &[Interval] {
        &self.intervals
    }

    /// Insert one interval (merge into the set).
    #[must_use]
    pub fn insert(self, interval: Interval) -> Self {
        if interval.is_empty() {
            self
        } else {
            Self::normalize(self.intervals.into_iter().chain(std::iter::once(interval)))
        }
    }

    /// Merge many extra intervals.
    #[must_use]
    pub fn extend(self, more: impl IntoIterator<Item = Interval>) -> Self {
        Self::normalize(self.intervals.into_iter().chain(more))
    }

    /// Remove all points of `interval` from the set.
    #[must_use]
    pub fn remove(self, interval: Interval) -> Self {
        if interval.is_empty() || self.is_empty() {
            return self;
        }
        Self::normalize(
            self.intervals
                .into_iter()
                .flat_map(|iv| iv.difference(interval)),
        )
    }

    /// Set union.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        Self::normalize(self.intervals.into_iter().chain(other.intervals))
    }

    /// Set intersection (two-pointer over normalized lists).
    #[must_use]
    pub fn intersection(self, other: Self) -> Self {
        if self.is_empty() || other.is_empty() {
            return Self::empty();
        }
        let a = self.intervals;
        let b = other.intervals;
        let mut result = Vec::new();
        let mut i = 0usize;
        let mut j = 0usize;
        while i < a.len() && j < b.len() {
            let inter = a[i].intersect(b[j]);
            if !inter.is_empty() {
                result.push(inter);
            }
            if a[i].end < b[j].end {
                i += 1;
            } else {
                j += 1;
            }
        }
        if result.is_empty() {
            Self::empty()
        } else {
            // Already sorted disjoint (subset of sorted inputs)
            Self { intervals: result }
        }
    }

    /// Set difference `self \ other`.
    #[must_use]
    pub fn difference(self, other: Self) -> Self {
        other
            .intervals
            .into_iter()
            .fold(self, |acc, iv| acc.remove(iv))
    }

    /// Points of `universe` not covered by this set.
    #[must_use]
    pub fn complement(self, universe: Interval) -> Self {
        if universe.is_empty() {
            Self::empty()
        } else {
            Self::from_interval(universe).difference(self)
        }
    }

    /// Whether `x` is covered (binary search).
    pub fn contains_point(&self, x: i64) -> bool {
        // First index with start > x; candidate is previous.
        let i = self.intervals.partition_point(|iv| iv.start <= x);
        i > 0 && self.intervals[i - 1].contains(x)
    }

    /// Whether every point of `interval` is covered (must lie in one component).
    pub fn contains_interval(&self, interval: Interval) -> bool {
        interval.is_empty()
            || self
                .intervals
                .iter()
                .any(|iv| iv.contains_interval(interval))
    }

    /// Whether any component of `self` overlaps any of `other`.
    pub fn overlaps(&self, other: &Self) -> bool {
        // Two-pointer would be faster; nested is fine for typical AoC sizes.
        self.intervals
            .iter()
            .any(|a| other.intervals.iter().any(|b| a.overlaps(*b)))
    }

    /// Bounding hull of all components (fills internal gaps).
    pub fn span(&self) -> Interval {
        match self.intervals.as_slice() {
            [] => Interval::EMPTY,
            [only] => *only,
            [first, ..] => {
                let last = *self.intervals.last().unwrap();
                Interval::new(first.start, last.end)
            }
        }
    }

    /// Gaps strictly between consecutive components (no outer universe).
    pub fn gaps(&self) -> Self {
        if self.intervals.len() <= 1 {
            return Self::empty();
        }
        let mut result = Vec::new();
        for w in self.intervals.windows(2) {
            let cur = w[0];
            let next = w[1];
            if cur.end != i64::MAX && cur.end + 1 < next.start {
                result.push(Interval::new(cur.end + 1, next.start - 1));
            }
        }
        if result.is_empty() {
            Self::empty()
        } else {
            Self { intervals: result }
        }
    }

    /// Shift every component by `delta`.
    #[must_use]
    pub fn shift(self, delta: i64) -> Self {
        if delta == 0 || self.is_empty() {
            self
        } else {
            Self::normalize(self.intervals.into_iter().map(|iv| iv.shift(delta)))
        }
    }
}

impl Default for IntervalSet {
    fn default() -> Self {
        Self::empty()
    }
}

impl FromIterator<Interval> for IntervalSet {
    fn from_iter<T: IntoIterator<Item = Interval>>(iter: T) -> Self {
        Self::normalize(iter)
    }
}

impl IntoIterator for IntervalSet {
    type Item = Interval;
    type IntoIter = std::vec::IntoIter<Interval>;

    fn into_iter(self) -> Self::IntoIter {
        self.intervals.into_iter()
    }
}

impl<'a> IntoIterator for &'a IntervalSet {
    type Item = &'a Interval;
    type IntoIter = std::slice::Iter<'a, Interval>;

    fn into_iter(self) -> Self::IntoIter {
        self.intervals.iter()
    }
}

impl BitOr for IntervalSet {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        self.union(rhs)
    }
}

impl BitOr<Interval> for IntervalSet {
    type Output = Self;

    fn bitor(self, rhs: Interval) -> Self {
        self.insert(rhs)
    }
}

impl BitAnd for IntervalSet {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self {
        self.intersection(rhs)
    }
}

impl Sub for IntervalSet {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        self.difference(rhs)
    }
}

impl Sub<Interval> for IntervalSet {
    type Output = Self;

    fn sub(self, rhs: Interval) -> Self {
        self.remove(rhs)
    }
}

impl fmt::Display for IntervalSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_empty() {
            write!(f, "∅")
        } else {
            write!(f, "{{")?;
            for (i, iv) in self.intervals.iter().enumerate() {
                if i > 0 {
                    write!(f, ", ")?;
                }
                write!(f, "{iv}")?;
            }
            write!(f, "}}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_set() {
        let e = IntervalSet::empty();
        assert!(e.is_empty());
        assert_eq!(e.len(), 0);
        assert_eq!(e.covered_len(), 0);
        assert_eq!(e.to_string(), "∅");
    }

    #[test]
    fn from_pairs_merges_adjacent() {
        let s = IntervalSet::from_pairs([(1, 3), (4, 6), (10, 12)]);
        assert_eq!(s.intervals(), &[Interval::new(1, 6), Interval::new(10, 12)]);
        assert_eq!(s.covered_len(), 6 + 3);
    }

    #[test]
    fn normalize_unsorted() {
        let s = IntervalSet::normalize([Interval::new(5, 8), Interval::new(1, 6)]);
        assert_eq!(s.intervals(), &[Interval::new(1, 8)]);
    }

    #[test]
    fn insert_chain() {
        let s = IntervalSet::from_interval(Interval::new(1, 3))
            .insert(Interval::new(4, 6))
            .insert(Interval::new(10, 12));
        assert_eq!(s.intervals(), &[Interval::new(1, 6), Interval::new(10, 12)]);
    }

    #[test]
    fn remove_splits() {
        let s = IntervalSet::from_interval(Interval::new(1, 10)).remove(Interval::new(4, 6));
        assert_eq!(s.intervals(), &[Interval::new(1, 3), Interval::new(7, 10)]);
    }

    #[test]
    fn difference_multi() {
        let left = IntervalSet::from_pairs([(1, 10), (20, 30)]);
        let right = IntervalSet::from_pairs([(3, 5), (25, 28)]);
        let d = left.difference(right);
        assert_eq!(
            d.intervals(),
            &[
                Interval::new(1, 2),
                Interval::new(6, 10),
                Interval::new(20, 24),
                Interval::new(29, 30),
            ]
        );
    }

    #[test]
    fn intersection_two_pointer() {
        let left = IntervalSet::from_pairs([(1, 8), (20, 30)]);
        let right = IntervalSet::from_pairs([(5, 10), (25, 40)]);
        let i = left.intersection(right);
        assert_eq!(i.intervals(), &[Interval::new(5, 8), Interval::new(25, 30)]);
    }

    #[test]
    fn union_merges() {
        let left = IntervalSet::from_pairs([(1, 3), (20, 22)]);
        let right = IntervalSet::from_pairs([(4, 6), (10, 12)]);
        let u = left.union(right);
        assert_eq!(
            u.intervals(),
            &[
                Interval::new(1, 6),
                Interval::new(10, 12),
                Interval::new(20, 22),
            ]
        );
    }

    #[test]
    fn contains_point_and_interval() {
        let s = IntervalSet::from_pairs([(1, 3), (10, 12)]);
        assert!(s.contains_point(2));
        assert!(s.contains_point(10));
        assert!(!s.contains_point(5));
        assert!(s.contains_interval(Interval::new(1, 2)));
        assert!(!s.contains_interval(Interval::new(2, 5)));
    }

    #[test]
    fn overlaps_sets() {
        let left = IntervalSet::from_pairs([(1, 3), (10, 12)]);
        assert!(left.overlaps(&IntervalSet::from_pairs([(3, 5)])));
        assert!(!left.overlaps(&IntervalSet::from_pairs([(5, 7)])));
    }

    #[test]
    fn complement_universe() {
        let s = IntervalSet::from_pairs([(3, 5), (8, 10)]);
        let result = s.complement(Interval::new(1, 12));
        assert_eq!(
            result.intervals(),
            &[
                Interval::new(1, 2),
                Interval::new(6, 7),
                Interval::new(11, 12),
            ]
        );
    }

    #[test]
    fn complement_of_empty() {
        let result = IntervalSet::empty().complement(Interval::new(1, 5));
        assert_eq!(result.intervals(), &[Interval::new(1, 5)]);
    }

    #[test]
    fn span_and_gaps() {
        let s = IntervalSet::from_pairs([(10, 12), (1, 3), (20, 25)]);
        assert_eq!(s.span(), Interval::new(1, 25));
        assert!(IntervalSet::empty().span().is_empty());

        let g = IntervalSet::from_pairs([(1, 3), (10, 12)]).gaps();
        assert_eq!(g.intervals(), &[Interval::new(4, 9)]);
        assert!(
            IntervalSet::from_interval(Interval::new(1, 5))
                .gaps()
                .is_empty()
        );
    }

    #[test]
    fn shift_set() {
        let s = IntervalSet::from_pairs([(1, 3), (10, 12)]).shift(100);
        assert_eq!(
            s.intervals(),
            &[Interval::new(101, 103), Interval::new(110, 112)]
        );
    }

    #[test]
    fn operators() {
        let s = IntervalSet::from_interval(Interval::new(1, 5)) | Interval::new(6, 8);
        assert_eq!(s.intervals(), &[Interval::new(1, 8)]);
        let t = s - Interval::point(3);
        assert_eq!(t.intervals(), &[Interval::new(1, 2), Interval::new(4, 8)]);
    }

    #[test]
    fn equality_order_independent_input() {
        let a = IntervalSet::from_pairs([(1, 3), (5, 7)]);
        let b = IntervalSet::normalize([Interval::new(5, 7), Interval::new(1, 3)]);
        assert_eq!(a, b);
    }

    #[test]
    fn from_iterator() {
        let s: IntervalSet = [Interval::new(1, 2), Interval::new(3, 4)]
            .into_iter()
            .collect();
        assert_eq!(s.intervals(), &[Interval::new(1, 4)]);
    }
}
