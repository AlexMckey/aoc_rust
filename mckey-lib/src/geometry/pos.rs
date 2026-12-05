//! 2D integer position / vector for AoC grids.

use super::Dir;
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};
use std::str::FromStr;

/// 2D integer point or vector.
///
/// Grid convention: **x** right, **y** down. Rotations use that convention
/// (see [`Pos::rot_l`] / [`Pos::rot_r`]).
///
/// # Ordering
///
/// [`Ord`] is **row-major**: compare `y` first, then `x` (reading / scan order).
///
/// # Neighbors
///
/// [`neighbors4`](Pos::neighbors4) / [`neighbors8`](Pos::neighbors8) return raw
/// adjacent cells (no bounds check). Map-aware neighbors belong on `crate::grid`.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

impl Pos {
    /// Origin `(0, 0)`.
    pub const ZERO: Self = Self::new(0, 0);

    /// Creates a position from coordinates.
    #[inline]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Component-wise absolute value.
    ///
    /// # Panics
    ///
    /// Panics in debug if a coordinate is [`i32::MIN`] (same as [`i32::abs`]).
    #[inline]
    #[must_use]
    pub const fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs())
    }

    /// Component-wise signum: each axis in `{-1, 0, 1}`.
    #[inline]
    #[must_use]
    pub const fn sign(self) -> Self {
        Self::new(self.x.signum(), self.y.signum())
    }

    /// Swaps `x` and `y`.
    #[inline]
    #[must_use]
    pub const fn swap(self) -> Self {
        Self::new(self.y, self.x)
    }

    /// Component-wise minimum.
    #[inline]
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        Self::new(self.x.min(other.x), self.y.min(other.y))
    }

    /// Component-wise maximum.
    #[inline]
    #[must_use]
    pub fn max(self, other: Self) -> Self {
        Self::new(self.x.max(other.x), self.y.max(other.y))
    }

    /// Manhattan distance `|dx| + |dy|` to `other` (via `i64`, then saturating cast).
    #[inline]
    #[must_use]
    pub fn manhattan(self, other: Self) -> i32 {
        let (ax, ay) = self.as_pair_i64();
        let (bx, by) = other.as_pair_i64();
        let d = (ax - bx).abs() + (ay - by).abs();
        d.min(i64::from(i32::MAX)) as i32
    }

    /// Manhattan distance to the origin (via `i64`).
    #[inline]
    #[must_use]
    pub fn manhattan_origin(self) -> i32 {
        self.manhattan(Self::ZERO)
    }

    /// Chebyshev (king-move / 8-neighbor) distance: `max(|dx|, |dy|)` (via `i64`).
    #[inline]
    #[must_use]
    pub fn chebyshev(self, other: Self) -> i32 {
        let (ax, ay) = self.as_pair_i64();
        let (bx, by) = other.as_pair_i64();
        let d = (ax - bx).abs().max((ay - by).abs());
        d.min(i64::from(i32::MAX)) as i32
    }

    #[inline]
    const fn as_pair_i64(self) -> (i64, i64) {
        (self.x as i64, self.y as i64)
    }

    /// Squared Euclidean distance (no floating point); uses `i64` intermediates.
    ///
    /// Saturates on overflow of `dx² + dy²` (extreme corners of `i32` space).
    #[inline]
    #[must_use]
    pub fn dist_sq(self, other: Self) -> i64 {
        let (ax, ay) = self.as_pair_i64();
        let (bx, by) = other.as_pair_i64();
        let dx = ax - bx;
        let dy = ay - by;
        dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy))
    }

    /// Dot product as `i64`.
    #[inline]
    #[must_use]
    pub fn dot(self, other: Self) -> i64 {
        let (ax, ay) = self.as_pair_i64();
        let (bx, by) = other.as_pair_i64();
        ax * bx + ay * by
    }

    /// 2D cross product (z-component) as `i64`: `x*oy - y*ox`.
    #[inline]
    #[must_use]
    pub fn cross(self, other: Self) -> i64 {
        let (ax, ay) = self.as_pair_i64();
        let (bx, by) = other.as_pair_i64();
        ax * by - ay * bx
    }

    /// 90° left (CCW) in **grid** coordinates (y down): `(x, y) → (y, -x)`.
    ///
    /// Example: `Dir::N` offset becomes `Dir::W` offset.
    #[inline]
    #[must_use]
    pub const fn rot_l(self) -> Self {
        Self::new(self.y, -self.x)
    }

    /// 90° right (CW) in **grid** coordinates (y down): `(x, y) → (-y, x)`.
    ///
    /// Example: `Dir::N` offset becomes `Dir::E` offset.
    #[inline]
    #[must_use]
    pub const fn rot_r(self) -> Self {
        Self::new(-self.y, self.x)
    }

    /// 180° rotation: `(-x, -y)`.
    #[inline]
    #[must_use]
    pub const fn flip(self) -> Self {
        Self::new(-self.x, -self.y)
    }

    /// Applies [`rot_l`](Self::rot_l) `n` times (`n` mod 4, Euclidean).
    #[must_use]
    pub fn rot_l_n(self, n: i32) -> Self {
        match n.rem_euclid(4) {
            1 => self.rot_l(),
            2 => self.flip(),
            3 => self.rot_r(),
            _ => self,
        }
    }

    /// Applies [`rot_r`](Self::rot_r) `n` times (`n` mod 4, Euclidean).
    #[must_use]
    pub fn rot_r_n(self, n: i32) -> Self {
        match n.rem_euclid(4) {
            1 => self.rot_r(),
            2 => self.flip(),
            3 => self.rot_l(),
            _ => self,
        }
    }

    /// Positive per-axis modulo (torus wrap).
    ///
    /// Result coordinates are in `0..size.x` and `0..size.y` respectively.
    ///
    /// # Panics
    ///
    /// - Debug: if `size.x <= 0` or `size.y <= 0` (`debug_assert!`).
    /// - Always: if a modulus is `0` ([`i32::rem_euclid`] panics).
    #[inline]
    #[must_use]
    pub fn wrap(self, size: Self) -> Self {
        debug_assert!(
            size.x > 0 && size.y > 0,
            "wrap size components must be > 0, got {size}"
        );
        Self::new(self.x.rem_euclid(size.x), self.y.rem_euclid(size.y))
    }

    /// Half-open origin-aligned bounds: `0 <= x < size.x && 0 <= y < size.y`.
    ///
    /// `size` is **width/height** (dimensions), not an inclusive max corner.
    /// Prefer [`Rect::from_size`] + [`Rect::contains`] for inclusive AABB geometry.
    #[inline]
    #[must_use]
    pub fn in_size(self, size: Self) -> bool {
        self.x >= 0 && self.y >= 0 && self.x < size.x && self.y < size.y
    }

    /// Four orthogonal neighbors (N, E, S, W order — same as [`Dir::AXIS`]).
    ///
    /// No clipping; use grid/`Rect` for bounds.
    #[inline]
    #[must_use]
    pub fn neighbors4(self) -> [Self; 4] {
        Dir::AXIS.map(|d| self + d)
    }

    /// Eight neighbors in compass order (same as [`Dir::ALL8`]).
    ///
    /// No clipping; use grid/`Rect` for bounds.
    #[inline]
    #[must_use]
    pub fn neighbors8(self) -> [Self; 8] {
        Dir::ALL8.map(|d| self + d)
    }

    /// Step once in direction `d` (alias of `self + d`).
    #[inline]
    #[must_use]
    pub fn neighbor(self, d: Dir) -> Self {
        self + d
    }

    /// Packs into a `u64` key: `(x as u32) << 32 | (y as u32)` (bitcast).
    ///
    /// Useful for huge `HashSet` floods; inverse is [`unpack`](Self::unpack).
    #[inline]
    #[must_use]
    pub fn pack(self) -> u64 {
        (self.x as u32 as u64) << 32 | (self.y as u32 as u64)
    }

    /// Inverse of [`pack`](Self::pack).
    #[inline]
    #[must_use]
    pub fn unpack(key: u64) -> Self {
        Self::new((key >> 32) as i32, key as i32)
    }
}

// --- ops -------------------------------------------------------------------

impl Add for Pos {
    type Output = Self;

    /// Vector addition (wrapping in release, overflow checks in debug).
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign for Pos {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Pos {
    type Output = Self;

    /// Vector subtraction.
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl SubAssign for Pos {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Neg for Pos {
    type Output = Self;

    /// Negates both components.
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y)
    }
}

impl Mul<i32> for Pos {
    type Output = Self;

    /// Scalar multiplication.
    #[inline]
    fn mul(self, k: i32) -> Self {
        Self::new(self.x * k, self.y * k)
    }
}

impl Div<i32> for Pos {
    type Output = Self;

    /// Component-wise truncating division toward zero.
    ///
    /// # Panics
    ///
    /// Panics if `k == 0`.
    #[inline]
    fn div(self, k: i32) -> Self {
        assert_ne!(k, 0);
        Self::new(self.x / k, self.y / k)
    }
}

impl Add<Dir> for Pos {
    type Output = Self;

    /// Moves one step in `dir` (`self + dir.offset()`).
    #[inline]
    fn add(self, dir: Dir) -> Self {
        self + dir.offset()
    }
}

impl AddAssign<Dir> for Pos {
    #[inline]
    fn add_assign(&mut self, dir: Dir) {
        *self = *self + dir;
    }
}

impl Sub<Dir> for Pos {
    type Output = Self;

    /// Moves one step opposite to `dir`.
    #[inline]
    fn sub(self, dir: Dir) -> Self {
        self - dir.offset()
    }
}

impl SubAssign<Dir> for Pos {
    #[inline]
    fn sub_assign(&mut self, dir: Dir) {
        *self = *self - dir;
    }
}

// --- conversions / traits --------------------------------------------------

impl From<(i32, i32)> for Pos {
    /// `(x, y)` → [`Pos`].
    fn from(value: (i32, i32)) -> Self {
        Self::new(value.0, value.1)
    }
}

impl From<Pos> for (i32, i32) {
    /// [`Pos`] → `(x, y)`.
    fn from(value: Pos) -> Self {
        (value.x, value.y)
    }
}

impl FromStr for Pos {
    type Err = ParsePosError;

    /// Parses `"x,y"`, `"x;y"`, `"(x,y)"`, or `"(x;y)"` with optional whitespace.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        let s = s
            .strip_prefix('(')
            .and_then(|inner| inner.strip_suffix(')'))
            .map(str::trim)
            .unwrap_or(s);

        let (xs, ys) = s.split_once([',', ';']).ok_or(ParsePosError)?;
        let x = xs.trim().parse().map_err(|_| ParsePosError)?;
        let y = ys.trim().parse().map_err(|_| ParsePosError)?;
        Ok(Self::new(x, y))
    }
}

impl fmt::Display for Pos {
    /// Formats as `(x,y)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

impl Hash for Pos {
    /// Fast hash: write `x` and `y` as `u32` bit patterns (not derived).
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_u32(self.x as u32);
        state.write_u32(self.y as u32)
    }
}

impl PartialOrd for Pos {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Pos {
    /// Row-major order: `y` first, then `x`.
    fn cmp(&self, other: &Self) -> Ordering {
        (self.y, self.x).cmp(&(other.y, other.x))
    }
}

/// Error returned by [`Pos::from_str`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsePosError;

impl fmt::Display for ParsePosError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("failed to parse Pos")
    }
}

impl std::error::Error for ParsePosError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Dir;
    use std::collections::HashSet;

    fn p(x: i32, y: i32) -> Pos {
        Pos::new(x, y)
    }

    // --- constructors / components ----------------------------------------

    #[test]
    fn zero_and_new() {
        assert_eq!(Pos::ZERO, p(0, 0));
        assert_eq!(p(3, -2).x, 3);
        assert_eq!(p(3, -2).y, -2);
    }

    #[test]
    fn abs_sign_swap_min_max() {
        assert_eq!(p(-3, 2).abs(), p(3, 2));
        assert_eq!(p(-3, 0).sign(), p(-1, 0));
        assert_eq!(p(0, 5).sign(), p(0, 1));
        assert_eq!(p(4, -1).swap(), p(-1, 4));
        assert_eq!(p(1, 5).min(p(3, 2)), p(1, 2));
        assert_eq!(p(1, 5).max(p(3, 2)), p(3, 5));
    }

    // --- arithmetic --------------------------------------------------------

    #[test]
    fn add_sub_neg_mul_div() {
        assert_eq!(p(1, 2) + p(3, -1), p(4, 1));
        assert_eq!(p(1, 2) - p(3, -1), p(-2, 3));
        assert_eq!(-p(1, -2), p(-1, 2));
        assert_eq!(p(2, -3) * 4, p(8, -12));
        assert_eq!(p(7, -8) / 2, p(3, -4));
    }

    #[test]
    fn add_assign_sub_assign() {
        let mut a = p(1, 1);
        a += p(2, 3);
        assert_eq!(a, p(3, 4));
        a -= p(1, 1);
        assert_eq!(a, p(2, 3));
    }

    #[test]
    #[should_panic]
    fn div_by_zero_panics() {
        let _ = p(1, 1) / 0;
    }

    // --- distances / products ----------------------------------------------

    #[test]
    fn manhattan_and_chebyshev() {
        assert_eq!(p(0, 0).manhattan(p(3, 4)), 7);
        assert_eq!(p(3, 4).manhattan_origin(), 7);
        assert_eq!(p(0, 0).chebyshev(p(3, 4)), 4);
        assert_eq!(p(1, 1).chebyshev(p(1, 1)), 0);
    }

    #[test]
    fn dist_sq_dot_cross() {
        assert_eq!(p(0, 0).dist_sq(p(3, 4)), 25);
        assert_eq!(p(1, 2).dist_sq(p(4, 6)), 25);
        assert_eq!(p(2, 3).dot(p(4, 5)), 2 * 4 + 3 * 5);
        assert_eq!(p(2, 3).cross(p(4, 5)), 2 * 5 - 3 * 4);
    }

    // --- rotations (grid y-down) -------------------------------------------

    #[test]
    fn rot_grid_y_down() {
        // N-like (0,-1): rot_r → E (1,0), rot_l → W (-1,0)
        assert_eq!(p(0, -1).rot_r(), p(1, 0));
        assert_eq!(p(0, -1).rot_l(), p(-1, 0));
        assert_eq!(p(3, 5).rot_l(), p(5, -3));
        assert_eq!(p(3, 5).rot_r(), p(-5, 3));
        assert_eq!(p(3, 5).flip(), p(-3, -5));
    }

    #[test]
    fn rot_n_mod4_and_negative() {
        let v = p(2, 1);
        assert_eq!(v.rot_l_n(0), v);
        assert_eq!(v.rot_l_n(1), v.rot_l());
        assert_eq!(v.rot_l_n(2), v.flip());
        assert_eq!(v.rot_l_n(3), v.rot_r());
        assert_eq!(v.rot_l_n(4), v);
        assert_eq!(v.rot_l_n(-1), v.rot_r()); // -1 ≡ 3 (mod 4)

        assert_eq!(v.rot_r_n(1), v.rot_r());
        assert_eq!(v.rot_r_n(2), v.flip());
        assert_eq!(v.rot_r_n(-1), v.rot_l());
    }

    #[test]
    fn dir_offset_rot_matches_pos_formula() {
        for d in Dir::ALL8 {
            let o = d.offset();
            assert_eq!(
                Dir::from_delta(o.rot_r()),
                Some(d.rot_r()),
                "rot_r mismatch for {d:?}"
            );
            assert_eq!(
                Dir::from_delta(o.rot_l()),
                Some(d.rot_l()),
                "rot_l mismatch for {d:?}"
            );
            assert_eq!(
                Dir::from_delta(o.flip()),
                Some(d.flip()),
                "flip mismatch for {d:?}"
            );
        }
    }

    // --- wrap / in_size ----------------------------------------------------

    #[test]
    fn wrap_torus() {
        let size = p(10, 7);
        assert_eq!(p(-1, 5).wrap(size), p(9, 5));
        assert_eq!(p(10, 0).wrap(size), p(0, 0));
        assert_eq!(p(3, -1).wrap(size), p(3, 6));
    }

    #[test]
    #[should_panic]
    fn wrap_zero_width_panics() {
        let _ = p(1, 1).wrap(p(0, 5));
    }

    #[test]
    fn manhattan_extreme_no_overflow() {
        // via i64 intermediates — must not panic
        let a = p(i32::MAX, i32::MAX);
        let b = p(i32::MIN, i32::MIN);
        let _ = a.manhattan(b);
        let _ = a.chebyshev(b);
        let _ = a.dist_sq(b);
    }

    #[test]
    fn in_size_half_open() {
        let size = p(3, 2);
        assert!(p(0, 0).in_size(size));
        assert!(p(2, 1).in_size(size));
        assert!(!p(3, 0).in_size(size));
        assert!(!p(0, 2).in_size(size));
        assert!(!p(-1, 0).in_size(size));
    }

    // --- neighbors / Dir step ----------------------------------------------

    #[test]
    fn neighbors4_order_and_values() {
        let n = p(5, 5).neighbors4();
        assert_eq!(n, [p(5, 4), p(6, 5), p(5, 6), p(4, 5)]); // N E S W
    }

    #[test]
    fn neighbors8_matches_all8() {
        let origin = p(0, 0);
        let n8 = origin.neighbors8();
        let expected: [Pos; 8] = Dir::ALL8.map(|d| origin + d);
        assert_eq!(n8, expected);
        assert_eq!(n8.len(), 8);
        assert_eq!(HashSet::<Pos>::from_iter(n8).len(), 8);
    }

    #[test]
    fn add_sub_dir_and_neighbor() {
        let start = p(2, 2);
        assert_eq!(start + Dir::E, p(3, 2));
        assert_eq!(start - Dir::N, p(2, 3)); // minus N offset (0,-1) → +y
        assert_eq!(start.neighbor(Dir::W), p(1, 2));

        let mut q = start;
        q += Dir::S;
        assert_eq!(q, p(2, 3));
        q -= Dir::S;
        assert_eq!(q, start);
    }

    // --- pack / ord / hash / display / from --------------------------------

    #[test]
    fn pack_unpack_roundtrip() {
        for sample in [p(0, 0), p(1, -1), p(-5, 9), p(i32::MAX, i32::MIN)] {
            assert_eq!(Pos::unpack(sample.pack()), sample);
        }
    }

    #[test]
    fn ord_row_major() {
        // y first: (1,0) < (0,1) because y=0 < y=1
        assert!(p(1, 0) < p(0, 1));
        assert!(p(0, 0) < p(1, 0));
        assert!(p(0, 1) < p(1, 1));
    }

    #[test]
    fn hash_equal_positions() {
        use std::hash::{Hash, Hasher};
        fn h(pos: Pos) -> u64 {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            pos.hash(&mut hasher);
            hasher.finish()
        }
        assert_eq!(h(p(3, 4)), h(p(3, 4)));
        let mut set = HashSet::new();
        set.insert(p(1, 2));
        assert!(set.contains(&p(1, 2)));
    }

    #[test]
    fn display_and_tuple_convert() {
        assert_eq!(format!("{}", p(3, -1)), "(3,-1)");
        assert_eq!(Pos::from((7, 8)), p(7, 8));
        assert_eq!(<(i32, i32)>::from(p(7, 8)), (7, 8));
    }

    #[test]
    fn from_str_formats() {
        assert_eq!("1,2".parse::<Pos>().unwrap(), p(1, 2));
        assert_eq!("1;2".parse::<Pos>().unwrap(), p(1, 2));
        assert_eq!("(1,2)".parse::<Pos>().unwrap(), p(1, 2));
        assert_eq!("(1;2)".parse::<Pos>().unwrap(), p(1, 2));
        assert_eq!(" -3 , 4 ".parse::<Pos>().unwrap(), p(-3, 4));
        assert!("".parse::<Pos>().is_err());
        assert!("1".parse::<Pos>().is_err());
        assert!("a,b".parse::<Pos>().is_err());
    }
}
