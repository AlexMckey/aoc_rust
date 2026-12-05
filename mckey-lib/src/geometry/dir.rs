//! Unit compass directions (8-way). No standstill variant.

use super::Pos;
use std::fmt;
use std::str::FromStr;

/// Unit direction on a grid (y increases downward).
///
/// # Design
///
/// - **Enum**, not a type alias of [`Pos`]: exhaustive matching and safe facing.
/// - **No `Stand`**: a direction always means a unit step. “Do not move” is
///   expressed by not stepping (or by day-local logic), not by a zero dir.
/// - Rotations use the **8-ring** index (see [`Dir::ALL8`]), not vector formulas.
/// - Movement uses [`Dir::offset`] → [`Pos`], or `pos + dir`.
///
/// # Ring order (CW from North)
///
/// `N → NE → E → SE → S → SW → W → NW → (N)`
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum Dir {
    /// North / up: `(0, -1)`.
    N,
    /// North-east: `(1, -1)`.
    NE,
    /// East / right: `(1, 0)`.
    E,
    /// South-east: `(1, 1)`.
    SE,
    /// South / down: `(0, 1)`.
    S,
    /// South-west: `(-1, 1)`.
    SW,
    /// West / left: `(-1, 0)`.
    W,
    /// North-west: `(-1, -1)`.
    NW,
}

impl Dir {
    /// Cardinal directions clockwise from north: N, E, S, W.
    pub const AXIS: [Self; 4] = [Self::N, Self::E, Self::S, Self::W];

    /// Diagonal directions clockwise from NE: NE, SE, SW, NW.
    pub const DIAG: [Self; 4] = [Self::NE, Self::SE, Self::SW, Self::NW];

    /// All eight directions in ring order (CW from N).
    ///
    /// Index basis for [`rot_l_45`](Self::rot_l_45) / [`rot_r_45`](Self::rot_r_45).
    pub const ALL8: [Self; 8] = [
        Self::N,
        Self::NE,
        Self::E,
        Self::SE,
        Self::S,
        Self::SW,
        Self::W,
        Self::NW,
    ];

    /// Unit step as a [`Pos`] vector (grid: y down).
    #[inline]
    pub const fn offset(self) -> Pos {
        match self {
            Dir::N => Pos::new(0, -1),
            Dir::NE => Pos::new(1, -1),
            Dir::E => Pos::new(1, 0),
            Dir::SE => Pos::new(1, 1),
            Dir::S => Pos::new(0, 1),
            Dir::SW => Pos::new(-1, 1),
            Dir::W => Pos::new(-1, 0),
            Dir::NW => Pos::new(-1, -1),
        }
    }

    /// Index in [`ALL8`] (`0..8`).
    ///
    /// Uses the fieldless enum discriminant; **do not reorder** variants without
    /// updating this contract (see tests).
    #[inline]
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Direction from a ring index (`index` mod 8).
    #[inline]
    pub const fn from_index(index: usize) -> Self {
        Self::ALL8[index % 8]
    }

    /// Rotates `steps` × 45° on the ring (`steps > 0` = right/CW, `< 0` = left/CCW).
    #[inline]
    #[must_use]
    pub fn rotate_steps(self, steps: i32) -> Self {
        let i = (self.index() as i32 + steps).rem_euclid(8) as usize;
        Self::from_index(i)
    }

    /// 45° right (CW) on the compass ring.
    #[inline]
    #[must_use]
    pub fn rot_r_45(self) -> Self {
        self.rotate_steps(1)
    }

    /// 45° left (CCW) on the compass ring.
    #[inline]
    #[must_use]
    pub fn rot_l_45(self) -> Self {
        self.rotate_steps(-1)
    }

    /// 90° right (CW): N→E→S→W→N (and diagonals similarly).
    #[inline]
    #[must_use]
    pub fn rot_r(self) -> Self {
        self.rotate_steps(2)
    }

    /// 90° left (CCW): N→W→S→E→N.
    #[inline]
    #[must_use]
    pub fn rot_l(self) -> Self {
        self.rotate_steps(-2)
    }

    /// 180° turn.
    #[inline]
    #[must_use]
    pub fn flip(self) -> Self {
        self.rotate_steps(4)
    }

    /// Applies [`rot_r`](Self::rot_r) `n` times (`n` mod 4).
    #[must_use]
    pub fn rot_r_n(self, n: i32) -> Self {
        self.rotate_steps(2 * n.rem_euclid(4))
    }

    /// Applies [`rot_l`](Self::rot_l) `n` times (`n` mod 4).
    #[must_use]
    pub fn rot_l_n(self, n: i32) -> Self {
        self.rotate_steps(-2 * n.rem_euclid(4))
    }

    /// `true` for N/E/S/W.
    #[inline]
    pub const fn is_axis(self) -> bool {
        matches!(self, Dir::N | Dir::E | Dir::S | Dir::W)
    }

    /// `true` for NE/SE/SW/NW.
    #[inline]
    pub const fn is_diag(self) -> bool {
        matches!(self, Dir::NE | Dir::SE | Dir::SW | Dir::NW)
    }

    /// Splits a diagonal into two axis directions (N/S first, then E/W);
    /// axis dirs stay single.
    pub fn simplify(self) -> &'static [Self] {
        match self {
            Dir::N => &[Dir::N],
            Dir::E => &[Dir::E],
            Dir::S => &[Dir::S],
            Dir::W => &[Dir::W],
            Dir::NE => &[Dir::N, Dir::E],
            Dir::SE => &[Dir::S, Dir::E],
            Dir::SW => &[Dir::S, Dir::W],
            Dir::NW => &[Dir::N, Dir::W],
        }
    }

    /// Parses a cardinal (axis) direction from a character.
    ///
    /// Accepts: `^ v < >`, `U D L R`, `N S W E`.
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            '^' | 'U' | 'N' => Some(Dir::N),
            '>' | 'R' | 'E' => Some(Dir::E),
            'v' | 'D' | 'S' => Some(Dir::S),
            '<' | 'L' | 'W' => Some(Dir::W),
            _ => None,
        }
    }

    /// Maps a delta to a unit 8-direction via per-axis signum.
    ///
    /// `(0,0)` → `None` (no Stand). Non-axis-aligned non-diagonal ratios still
    /// map through signum (e.g. `(5,0)` → `E`, `(3,3)` → `SE`).
    #[inline]
    pub fn from_delta(delta: Pos) -> Option<Self> {
        match (delta.x.signum(), delta.y.signum()) {
            (0, -1) => Some(Dir::N),
            (1, -1) => Some(Dir::NE),
            (1, 0) => Some(Dir::E),
            (1, 1) => Some(Dir::SE),
            (0, 1) => Some(Dir::S),
            (-1, 1) => Some(Dir::SW),
            (-1, 0) => Some(Dir::W),
            (-1, -1) => Some(Dir::NW),
            _ => None,
        }
    }

    /// Direction from `from` toward `to` (unit step via sign of delta).
    #[inline]
    pub fn between(from: Pos, to: Pos) -> Option<Self> {
        Self::from_delta(to - from)
    }

    /// Arrow character for axis dirs (`^>v<`); `None` for diagonals.
    pub fn to_arrow_char(self) -> Option<char> {
        match self {
            Dir::N => Some('^'),
            Dir::E => Some('>'),
            Dir::S => Some('v'),
            Dir::W => Some('<'),
            _ => None,
        }
    }
}

impl From<Dir> for Pos {
    /// Same as [`Dir::offset`].
    fn from(d: Dir) -> Self {
        d.offset()
    }
}

impl TryFrom<char> for Dir {
    type Error = ParseDirError;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        Self::from_char(c).ok_or(ParseDirError)
    }
}

impl FromStr for Dir {
    type Err = ParseDirError;

    /// Parses a single direction character (after trim).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        let mut chars = s.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => Self::try_from(c),
            _ => Err(ParseDirError),
        }
    }
}

impl fmt::Display for Dir {
    /// Short name: `N`, `NE`, …
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Dir::N => "N",
            Dir::NE => "NE",
            Dir::E => "E",
            Dir::SE => "SE",
            Dir::S => "S",
            Dir::SW => "SW",
            Dir::W => "W",
            Dir::NW => "NW",
        })
    }
}

/// Error returned when parsing a [`Dir`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseDirError;

impl fmt::Display for ParseDirError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("failed to parse Dir")
    }
}

impl std::error::Error for ParseDirError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Pos;

    #[test]
    fn offsets_unit_and_y_down() {
        assert_eq!(Dir::N.offset(), Pos::new(0, -1));
        assert_eq!(Dir::E.offset(), Pos::new(1, 0));
        assert_eq!(Dir::S.offset(), Pos::new(0, 1));
        assert_eq!(Dir::W.offset(), Pos::new(-1, 0));
        assert_eq!(Dir::NE.offset(), Pos::new(1, -1));
        assert_eq!(Dir::SE.offset(), Pos::new(1, 1));
        assert_eq!(Dir::SW.offset(), Pos::new(-1, 1));
        assert_eq!(Dir::NW.offset(), Pos::new(-1, -1));

        for d in Dir::ALL8 {
            let o = d.offset();
            assert!(o.x.abs() <= 1 && o.y.abs() <= 1);
            assert_ne!(o, Pos::ZERO);
        }
    }

    #[test]
    fn axis_diag_all8_consistency() {
        assert_eq!(Dir::AXIS, [Dir::N, Dir::E, Dir::S, Dir::W]);
        assert_eq!(Dir::DIAG, [Dir::NE, Dir::SE, Dir::SW, Dir::NW]);
        assert_eq!(Dir::ALL8.len(), 8);
        for d in Dir::AXIS {
            assert!(d.is_axis());
            assert!(!d.is_diag());
        }
        for d in Dir::DIAG {
            assert!(d.is_diag());
            assert!(!d.is_axis());
        }
    }

    #[test]
    fn index_roundtrip() {
        for (i, &d) in Dir::ALL8.iter().enumerate() {
            assert_eq!(d.index(), i);
            assert_eq!(d as usize, i);
            assert_eq!(Dir::from_index(i), d);
        }
        assert_eq!(Dir::N as usize, 0);
        assert_eq!(Dir::from_index(8), Dir::N);
        assert_eq!(Dir::from_index(9), Dir::NE);
    }

    #[test]
    fn ring_rotations() {
        assert_eq!(Dir::N.rot_r_45(), Dir::NE);
        assert_eq!(Dir::N.rot_r(), Dir::E);
        assert_eq!(Dir::N.rot_l(), Dir::W);
        assert_eq!(Dir::N.flip(), Dir::S);
        assert_eq!(Dir::NE.rot_r(), Dir::SE);
        assert_eq!(Dir::NE.rot_l(), Dir::NW);

        // full circle
        let mut d = Dir::N;
        for _ in 0..8 {
            d = d.rot_r_45();
        }
        assert_eq!(d, Dir::N);

        assert_eq!(Dir::N.rot_r_n(1), Dir::E);
        assert_eq!(Dir::N.rot_r_n(2), Dir::S);
        assert_eq!(Dir::N.rot_l_n(1), Dir::W);
        assert_eq!(Dir::N.rot_r_n(-1), Dir::W);
        assert_eq!(Dir::E.rot_l_n(-1), Dir::S); // -1 ≡ 3 left turns from E → S
    }

    #[test]
    fn rotate_steps_negative() {
        assert_eq!(Dir::N.rotate_steps(-1), Dir::NW);
        assert_eq!(Dir::N.rotate_steps(8), Dir::N);
        assert_eq!(Dir::N.rotate_steps(-8), Dir::N);
    }

    #[test]
    fn simplify() {
        assert_eq!(Dir::E.simplify(), &[Dir::E]);
        assert_eq!(Dir::NE.simplify(), &[Dir::N, Dir::E]);
        assert_eq!(Dir::SW.simplify(), &[Dir::S, Dir::W]);
    }

    #[test]
    fn from_char_and_arrows() {
        assert_eq!(Dir::from_char('^'), Some(Dir::N));
        assert_eq!(Dir::from_char('>'), Some(Dir::E));
        assert_eq!(Dir::from_char('v'), Some(Dir::S));
        assert_eq!(Dir::from_char('<'), Some(Dir::W));
        assert_eq!(Dir::from_char('U'), Some(Dir::N));
        assert_eq!(Dir::from_char('R'), Some(Dir::E));
        assert_eq!(Dir::from_char('D'), Some(Dir::S));
        assert_eq!(Dir::from_char('L'), Some(Dir::W));
        assert_eq!(Dir::from_char('N'), Some(Dir::N));
        assert_eq!(Dir::from_char('E'), Some(Dir::E));
        assert_eq!(Dir::from_char('x'), None);

        assert_eq!(Dir::N.to_arrow_char(), Some('^'));
        assert_eq!(Dir::NE.to_arrow_char(), None);

        assert_eq!("^".parse::<Dir>().unwrap(), Dir::N);
        assert_eq!("  > ".parse::<Dir>().unwrap(), Dir::E);
        assert!("".parse::<Dir>().is_err());
        assert!("NE".parse::<Dir>().is_err()); // single char only
        assert!(Dir::try_from('x').is_err());
    }

    #[test]
    fn from_delta_and_between() {
        assert_eq!(Dir::from_delta(Pos::new(0, -1)), Some(Dir::N));
        assert_eq!(Dir::from_delta(Pos::new(5, 0)), Some(Dir::E)); // via sign
        assert_eq!(Dir::from_delta(Pos::new(3, 3)), Some(Dir::SE));
        assert_eq!(Dir::from_delta(Pos::ZERO), None);

        assert_eq!(Dir::between(Pos::new(1, 1), Pos::new(4, 1)), Some(Dir::E));
        assert_eq!(Dir::between(Pos::new(0, 0), Pos::new(0, 0)), None);
    }

    #[test]
    fn display_and_into_pos() {
        assert_eq!(format!("{}", Dir::N), "N");
        assert_eq!(format!("{}", Dir::NE), "NE");
        assert_eq!(Pos::from(Dir::S), Dir::S.offset());
    }

    #[test]
    fn no_stand_in_all8() {
        assert!(!Dir::ALL8.iter().any(|d| d.offset() == Pos::ZERO));
    }
}
