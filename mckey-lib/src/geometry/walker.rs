//! Immutable agent state: position + facing.
//!
//! For guard / robot simulations (e.g. 2024 day 6). Not for word-search rays
//! (`p + d * k`) or bulk BFS — those use [`Pos`] / [`crate::grid`] + [`crate::traverse`].

use super::{Dir, Pos};

/// Agent with a cell position and a unit facing direction.
///
/// Facing is always a real [`Dir`] (no standstill). Loop detection typically
/// uses `HashSet<Walker>` or `HashSet<(Pos, Dir)>`.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct Walker {
    /// Current cell.
    pub pos: Pos,
    /// Facing (unit direction).
    pub dir: Dir,
}

impl Walker {
    /// Creates a walker at `pos` facing `dir`.
    #[inline]
    pub const fn new(pos: Pos, dir: Dir) -> Self {
        Self { pos, dir }
    }

    /// Apply `f` to facing; position unchanged.
    #[inline]
    #[must_use]
    pub fn map_dir(self, f: impl FnOnce(Dir) -> Dir) -> Self {
        Self {
            pos: self.pos,
            dir: f(self.dir),
        }
    }

    /// One cell forward along [`dir`](Self::dir); facing unchanged.
    #[inline]
    #[must_use]
    pub fn step(self) -> Self {
        Self {
            pos: self.pos + self.dir,
            dir: self.dir,
        }
    }

    /// Jump `n` cells forward (`n >= 0`); facing unchanged.
    ///
    /// # Panics
    ///
    /// If `n < 0`.
    #[must_use]
    pub fn fwd(self, n: i32) -> Self {
        assert!(n >= 0, "fwd count must be non-negative, got {n}");
        Self {
            pos: self.pos + self.dir.offset() * n,
            dir: self.dir,
        }
    }

    /// Turn 90° right (CW); position unchanged.
    #[inline]
    #[must_use]
    pub fn turn_r(self) -> Self {
        self.map_dir(Dir::rot_r)
    }

    /// Turn 90° left (CCW); position unchanged.
    #[inline]
    #[must_use]
    pub fn turn_l(self) -> Self {
        self.map_dir(Dir::rot_l)
    }

    /// Turn 180°; position unchanged.
    #[inline]
    #[must_use]
    pub fn turn_around(self) -> Self {
        self.map_dir(Dir::flip)
    }

    /// Position one step ahead without moving (peek).
    #[inline]
    #[must_use]
    pub fn peek(self) -> Pos {
        self.pos + self.dir
    }

    /// Successful forward steps while `pred` holds.
    ///
    /// Does **not** include `self`; first candidate is [`step`](Self::step).
    #[must_use]
    pub fn walk_while<F>(self, pred: F) -> WalkWhile<F>
    where
        F: Fn(Walker) -> bool,
    {
        let first = self.step();
        WalkWhile {
            next: if pred(first) { Some(first) } else { None },
            pred,
        }
    }
}

/// Iterator produced by [`Walker::walk_while`].
pub struct WalkWhile<F> {
    next: Option<Walker>,
    pred: F,
}

impl<F> Iterator for WalkWhile<F>
where
    F: Fn(Walker) -> bool,
{
    type Item = Walker;

    fn next(&mut self) -> Option<Self::Item> {
        let cur = self.next.take()?;
        let nxt = cur.step();
        if (self.pred)(nxt) {
            self.next = Some(nxt);
        }
        Some(cur)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn w(x: i32, y: i32, d: Dir) -> Walker {
        Walker::new(Pos::new(x, y), d)
    }

    #[test]
    fn step_and_peek() {
        let a = w(2, 2, Dir::E);
        assert_eq!(a.peek(), Pos::new(3, 2));
        assert_eq!(a.step(), w(3, 2, Dir::E));
        assert_eq!(a.pos, Pos::new(2, 2)); // immutable original
    }

    #[test]
    fn fwd() {
        assert_eq!(w(0, 0, Dir::S).fwd(0), w(0, 0, Dir::S));
        assert_eq!(w(0, 0, Dir::S).fwd(3), w(0, 3, Dir::S));
        assert_eq!(w(1, 1, Dir::NW).fwd(2), w(-1, -1, Dir::NW));
    }

    #[test]
    #[should_panic]
    fn fwd_negative_panics() {
        let _ = w(0, 0, Dir::N).fwd(-1);
    }

    #[test]
    fn turns() {
        let a = w(5, 5, Dir::N);
        assert_eq!(a.turn_r().dir, Dir::E);
        assert_eq!(a.turn_l().dir, Dir::W);
        assert_eq!(a.turn_around().dir, Dir::S);
        assert_eq!(a.turn_r().pos, a.pos);
        assert_eq!(a.map_dir(Dir::rot_r).dir, Dir::E);
    }

    #[test]
    fn turn_then_step_guard_style() {
        let a = w(0, 0, Dir::N).turn_r().step();
        assert_eq!(a, w(1, 0, Dir::E));
    }

    #[test]
    fn walk_while_excludes_start() {
        let start = w(0, 0, Dir::E);
        let path: Vec<_> = start.walk_while(|g| g.pos.x < 3).map(|g| g.pos).collect();
        assert_eq!(path, vec![Pos::new(1, 0), Pos::new(2, 0)]);
    }

    #[test]
    fn walk_while_empty_if_first_fails() {
        let start = w(0, 0, Dir::E);
        assert_eq!(start.walk_while(|_| false).count(), 0);
    }

    #[test]
    fn walk_while_stops_before_failing_cell() {
        let start = w(0, 0, Dir::E);
        let path: Vec<_> = start
            .walk_while(|g| g.pos.x <= 2)
            .map(|g| g.pos.x)
            .collect();
        assert_eq!(path, vec![1, 2]);
    }

    #[test]
    fn hash_set_loop_detection() {
        let mut seen = HashSet::new();
        let a = w(0, 0, Dir::N);
        assert!(seen.insert(a));
        assert!(!seen.insert(a));
        assert!(seen.insert(a.step()));
    }
}
