//! Lattice lines and polygon area (shoelace, Pick’s theorem).
//!
//! Core point arithmetic stays on [`Pos`]; these helpers are for trench / dig /
//! polygon days (e.g. 2023 day 18).

use super::Pos;

/// Euclidean GCD for non-negative integers.
fn gcd_u32(mut a: u32, mut b: u32) -> u32 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

/// Lattice points on the segment from `from` to `to` (**inclusive**).
///
/// Uses the GCD step: `steps = gcd(|dx|, |dy|)`, `step = delta / steps`.
/// If `from == to`, yields a single point.
///
/// - Axis-aligned and 45° diagonals hit every integer point on the segment.
/// - Not a visual Bresenham raster for arbitrary slopes (see [`bresenham_line`]).
pub fn lattice_line(from: Pos, to: Pos) -> LatticeLine {
    lattice_line_impl(from, to, true)
}

/// Like [`lattice_line`] but excludes `to` (half-open on the lattice).
///
/// If `from == to`, yields nothing.
pub fn lattice_line_exclusive(from: Pos, to: Pos) -> LatticeLine {
    lattice_line_impl(from, to, false)
}

fn lattice_line_impl(from: Pos, to: Pos, include_end: bool) -> LatticeLine {
    let delta = to - from;
    if delta == Pos::ZERO {
        return if include_end {
            LatticeLine {
                current: from,
                step: Pos::ZERO,
                left: 1,
            }
        } else {
            LatticeLine {
                current: from,
                step: Pos::ZERO,
                left: 0,
            }
        };
    }
    let steps = gcd_u32(delta.x.unsigned_abs(), delta.y.unsigned_abs()) as i32;
    let step = Pos::new(delta.x / steps, delta.y / steps);
    let left = if include_end {
        steps as usize + 1
    } else {
        steps as usize
    };
    LatticeLine {
        current: from,
        step,
        left,
    }
}

/// Iterator over lattice points on a segment.
#[derive(Clone, Debug)]
pub struct LatticeLine {
    current: Pos,
    step: Pos,
    left: usize,
}

impl Iterator for LatticeLine {
    type Item = Pos;

    fn next(&mut self) -> Option<Self::Item> {
        if self.left == 0 {
            return None;
        }
        let cur = self.current;
        self.left -= 1;
        if self.left > 0 {
            self.current = self.current + self.step;
        }
        Some(cur)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}

impl ExactSizeIterator for LatticeLine {}

/// Absolute integer polygon area via shoelace (`shoelace2 / 2`).
///
/// Vertices should be ordered along the boundary (CW or CCW).
///
/// # Panics
///
/// If doubled area is odd (non-integer area for the lattice polygon).
pub fn shoelace(points: &[Pos]) -> i64 {
    let d = shoelace2(points);
    assert_eq!(d % 2, 0, "Polygon area is not an integer: {d}/2");
    d / 2
}

/// Doubled absolute shoelace area (always even for simple lattice polygons).
///
/// `|sum cross(p_i, p_{i+1})|`; fewer than 3 vertices → `0`.
///
/// Uses wrapping addition on the signed sum (AoC polygons are small; overflow
/// of the running sum is not expected). Absolute value is taken at the end.
pub fn shoelace2(points: &[Pos]) -> i64 {
    if points.len() < 3 {
        return 0;
    }
    let mut sum = 0i64;
    for i in 0..points.len() {
        let cur = points[i];
        let next = points[(i + 1) % points.len()];
        // wrapping: keeps defined behaviour if cross products are huge
        sum = sum.wrapping_add(cur.cross(next));
    }
    sum.unsigned_abs() as i64
}

/// Integer area from Pick’s theorem: `A = i + b/2 - 1`.
///
/// # Panics
///
/// If doubled area is odd.
pub fn picks(interior: i64, boundary: i64) -> i64 {
    let d = picks2(interior, boundary);
    assert_eq!(d % 2, 0, "Pick's theorem gives non-integer area: {d}/2");
    d / 2
}

/// Doubled Pick’s result: `2A = 2i + b - 2` → returns `2i + b - 2`.
pub fn picks2(interior: i64, boundary: i64) -> i64 {
    interior
        .checked_mul(2)
        .and_then(|v| v.checked_add(boundary))
        .and_then(|v| v.checked_sub(2))
        .expect("picks2 overflow")
}

/// Bresenham raster from `a` to `b` (includes both endpoints).
///
/// Prefer [`lattice_line`] when only true lattice segment points are needed.
pub fn bresenham_line(a: Pos, b: Pos) -> BresenhamLine {
    let dx = (b.x - a.x).abs();
    let dy = -(b.y - a.y).abs();
    let sx = if a.x < b.x { 1 } else { -1 };
    let sy = if a.y < b.y { 1 } else { -1 };
    BresenhamLine {
        x: a.x,
        y: a.y,
        x1: b.x,
        y1: b.y,
        dx,
        dy,
        sx,
        sy,
        err: dx + dy,
        done: false,
    }
}

/// Iterator for [`bresenham_line`].
#[derive(Clone, Debug)]
pub struct BresenhamLine {
    x: i32,
    y: i32,
    x1: i32,
    y1: i32,
    dx: i32,
    dy: i32,
    sx: i32,
    sy: i32,
    err: i32,
    done: bool,
}

impl Iterator for BresenhamLine {
    type Item = Pos;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let current = Pos::new(self.x, self.y);
        if self.x == self.x1 && self.y == self.y1 {
            self.done = true;
        } else {
            let e2 = 2 * self.err;
            if e2 >= self.dy {
                self.err += self.dy;
                self.x += self.sx;
            }
            if e2 <= self.dx {
                self.err += self.dx;
                self.y += self.sy;
            }
        }
        Some(current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: i32, y: i32) -> Pos {
        Pos::new(x, y)
    }

    // --- lattice_line ------------------------------------------------------

    #[test]
    fn lattice_same_point() {
        assert_eq!(
            lattice_line(p(1, 2), p(1, 2)).collect::<Vec<_>>(),
            vec![p(1, 2)]
        );
        assert_eq!(lattice_line_exclusive(p(1, 2), p(1, 2)).count(), 0);
    }

    #[test]
    fn lattice_axis_aligned() {
        assert_eq!(
            lattice_line(p(0, 0), p(3, 0)).collect::<Vec<_>>(),
            vec![p(0, 0), p(1, 0), p(2, 0), p(3, 0)]
        );
        assert_eq!(
            lattice_line_exclusive(p(0, 0), p(3, 0)).collect::<Vec<_>>(),
            vec![p(0, 0), p(1, 0), p(2, 0)]
        );
        assert_eq!(
            lattice_line(p(0, 0), p(0, -2)).collect::<Vec<_>>(),
            vec![p(0, 0), p(0, -1), p(0, -2)]
        );
    }

    #[test]
    fn lattice_diagonal_and_gcd_step() {
        // 45°: every cell
        assert_eq!(
            lattice_line(p(0, 0), p(2, 2)).collect::<Vec<_>>(),
            vec![p(0, 0), p(1, 1), p(2, 2)]
        );
        // slope 2/4 → step (1,2), points: (0,0) (1,2) (2,4)
        assert_eq!(
            lattice_line(p(0, 0), p(2, 4)).collect::<Vec<_>>(),
            vec![p(0, 0), p(1, 2), p(2, 4)]
        );
        // reverse
        assert_eq!(
            lattice_line(p(2, 4), p(0, 0)).collect::<Vec<_>>(),
            vec![p(2, 4), p(1, 2), p(0, 0)]
        );
    }

    #[test]
    fn lattice_exact_len() {
        assert_eq!(lattice_line(p(0, 0), p(5, 0)).len(), 6);
        assert_eq!(lattice_line_exclusive(p(0, 0), p(5, 0)).len(), 5);
    }

    // --- shoelace / picks --------------------------------------------------

    #[test]
    fn shoelace_unit_square() {
        // (0,0)-(1,0)-(1,1)-(0,1) area 1
        let poly = [p(0, 0), p(1, 0), p(1, 1), p(0, 1)];
        assert_eq!(shoelace2(&poly), 2);
        assert_eq!(shoelace(&poly), 1);
        // reverse orientation same absolute area
        let rev = [p(0, 0), p(0, 1), p(1, 1), p(1, 0)];
        assert_eq!(shoelace(&rev), 1);
    }

    #[test]
    fn shoelace_triangle() {
        // right triangle area 1/2 → shoelace2 = 1
        let t = [p(0, 0), p(2, 0), p(0, 1)];
        assert_eq!(shoelace2(&t), 2);
        assert_eq!(shoelace(&t), 1);
    }

    #[test]
    fn shoelace_too_few_points() {
        assert_eq!(shoelace2(&[]), 0);
        assert_eq!(shoelace2(&[p(0, 0)]), 0);
        assert_eq!(shoelace2(&[p(0, 0), p(1, 0)]), 0);
        assert_eq!(shoelace(&[]), 0);
    }

    #[test]
    #[should_panic]
    fn picks_odd_panics() {
        // picks2(0,1) = -1; not divisible by 2
        let _ = picks(0, 1);
    }

    #[test]
    fn picks_known() {
        // unit square: i=0, b=4 → A = 0 + 4/2 - 1 = 1
        assert_eq!(picks2(0, 4), 2);
        assert_eq!(picks(0, 4), 1);
        // 2×2 square of cells (0,0)-(2,0)-(2,2)-(0,2): area 4
        // interior 1, boundary 8 → A = 1 + 4 - 1 = 4
        assert_eq!(picks(1, 8), 4);
    }

    // --- bresenham ---------------------------------------------------------

    #[test]
    fn bresenham_includes_endpoints() {
        let line: Vec<_> = bresenham_line(p(0, 0), p(3, 0)).collect();
        assert_eq!(line.first(), Some(&p(0, 0)));
        assert_eq!(line.last(), Some(&p(3, 0)));
        assert_eq!(line, vec![p(0, 0), p(1, 0), p(2, 0), p(3, 0)]);
    }

    #[test]
    fn bresenham_diagonal() {
        assert_eq!(
            bresenham_line(p(0, 0), p(2, 2)).collect::<Vec<_>>(),
            vec![p(0, 0), p(1, 1), p(2, 2)]
        );
    }

    #[test]
    fn bresenham_single_point() {
        assert_eq!(
            bresenham_line(p(5, 5), p(5, 5)).collect::<Vec<_>>(),
            vec![p(5, 5)]
        );
    }

    #[test]
    fn bresenham_steep() {
        let line: Vec<_> = bresenham_line(p(0, 0), p(1, 3)).collect();
        assert_eq!(line.first(), Some(&p(0, 0)));
        assert_eq!(line.last(), Some(&p(1, 3)));
        assert!(line.len() >= 2);
    }
}
