//! Dense rectangular grid: origin [`Pos::ZERO`], row-major `Vec`.
//!
//! # Not in surface (use instead)
//!
//! | Dropped | Replacement |
//! |---------|-------------|
//! | `tabulate` | [`fill_with`](Grid::fill_with) |
//! | `in_bounds` / `dims` / `area` / `as_rect` / `rect` | [`contains`](Grid::contains); `Pos::new(w,h)`; `w*h`; `Rect::from_size(w, h)` |
//! | `get_unchecked` | [`get`](Grid::get) / [`Index`](std::ops::Index) (panic on OOB) |
//! | `updated_if_contains` | `if g.contains(p) { g.updated(p, v) } else { g }` |
//! | `updated_all` | fold `updated`, or rebuild via [`from_values`](Grid::from_values) |
//! | `find_value` / `find_eq` | `find(\|c\| c == &v)` |
//! | `positions_where` / `positions_of` | [`find_all`](Grid::find_all) |
//! | `positions_where_pos` | `iter().filter(\|(p,v)\| …).map(\|(p,\_)\| p)` |
//! | `count_where` / `count_of` | [`count`](Grid::count) with pred |
//! | `near4` / `near8` | `near(p, &Dir::AXIS, …)` / `&Dir::ALL8` |
//! | `neighbors_fn` / BFS / flood | [`crate::traverse`] + `\|p\| g.near(…)` |
//! | `rows` / `col` | [`row`](Grid::row); or `iter` |
//! | `map_ref` | [`map_pos`](Grid::map_pos) / clone + [`map`](Grid::map) |

use crate::geometry::{Dir, Pos};
use crate::grid::error::GridError;
use std::fmt;
use std::ops::{Index, IndexMut};

/// Dense rectangular map. Top-left is [`Pos::ZERO`]. Row-major: index = `y * width + x`.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct Grid<T> {
    width: i32,
    height: i32,
    data: Vec<T>,
}

/// Char map alias (AoC default).
pub type CharGrid = Grid<char>;

impl<T> Grid<T> {
    /// Empty `0×0` grid.
    #[inline]
    pub fn empty() -> Self {
        Self {
            width: 0,
            height: 0,
            data: Vec::new(),
        }
    }

    /// Fill every cell with clones of `value`.
    pub fn fill(width: i32, height: i32, value: T) -> Result<Self, GridError>
    where
        T: Clone,
    {
        let area = checked_area(width, height)?;
        if area == 0 {
            return Ok(Self::empty());
        }
        Ok(Self {
            width,
            height,
            data: vec![value; area],
        })
    }

    /// Build cell at each [`Pos`] via `f` (preferred over Scala-style `tabulate`).
    ///
    /// Idiomatic Rust parallel: [`std::array::from_fn`] — name `fill_with` pairs with [`fill`](Self::fill).
    pub fn fill_with(
        width: i32,
        height: i32,
        mut f: impl FnMut(Pos) -> T,
    ) -> Result<Self, GridError> {
        let area = checked_area(width, height)?;
        if area == 0 {
            return Ok(Self::empty());
        }
        let w = width as usize;
        let mut data = Vec::with_capacity(area);
        for i in 0..area {
            let x = (i % w) as i32;
            let y = (i / w) as i32;
            data.push(f(Pos::new(x, y)));
        }
        Ok(Self {
            width,
            height,
            data,
        })
    }

    /// From rectangular rows (equal lengths). Empty input or zero-width rows → empty grid.
    pub fn from_rows(
        rows: impl IntoIterator<Item = impl IntoIterator<Item = T>>,
    ) -> Result<Self, GridError> {
        let mut data = Vec::new();
        let mut width: Option<usize> = None;
        let mut height = 0i32;
        for row in rows {
            let mut row_len = 0usize;
            for cell in row {
                data.push(cell);
                row_len += 1;
            }
            match width {
                None => width = Some(row_len),
                Some(w) if w != row_len => return Err(GridError::UnequalRowWidths),
                Some(_) => {}
            }
            height += 1;
        }
        let width = width.unwrap_or(0);
        if height == 0 || width == 0 {
            return Ok(Self::empty());
        }
        let width = i32::try_from(width).map_err(|_| GridError::InvalidDimensions {
            width: i32::MAX,
            height,
        })?;
        debug_assert_eq!(data.len(), (width as usize) * (height as usize));
        Ok(Self {
            width,
            height,
            data,
        })
    }

    /// Flat row-major buffer; length must be `width * height` (or both zero).
    ///
    /// Canonical low-level ctor — used after custom transforms / packing.
    pub fn from_values(
        width: i32,
        height: i32,
        values: impl IntoIterator<Item = T>,
    ) -> Result<Self, GridError> {
        let area = checked_area(width, height)?;
        let data: Vec<T> = values.into_iter().collect();
        if data.len() != area {
            return Err(GridError::LengthMismatch {
                expected: area,
                got: data.len(),
            });
        }
        if area == 0 {
            return Ok(Self::empty());
        }
        Ok(Self {
            width,
            height,
            data,
        })
    }

    #[inline]
    pub fn width(&self) -> i32 {
        self.width
    }

    #[inline]
    pub fn height(&self) -> i32 {
        self.height
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// `true` when `p` is inside `[0, width) × [0, height)`.
    #[inline]
    pub fn contains(&self, p: Pos) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.width && p.y < self.height
    }

    #[inline]
    fn index(&self, p: Pos) -> Option<usize> {
        if self.contains(p) {
            Some((p.y as usize) * (self.width as usize) + (p.x as usize))
        } else {
            None
        }
    }

    #[inline]
    pub fn get(&self, p: Pos) -> Option<&T> {
        self.index(p).map(|i| &self.data[i])
    }

    #[inline]
    pub fn get_mut(&mut self, p: Pos) -> Option<&mut T> {
        let i = self.index(p)?;
        Some(&mut self.data[i])
    }

    /// Clone-on-write single cell update. Panics if `p` out of bounds.
    ///
    /// Prefer checking [`contains`](Self::contains) first, or use [`get`](Self::get).
    #[must_use]
    pub fn updated(&self, p: Pos, value: T) -> Self
    where
        T: Clone,
    {
        let i = self
            .index(p)
            .unwrap_or_else(|| panic!("Grid::updated: {p} outside {}x{}", self.width, self.height));
        let mut data = self.data.clone();
        data[i] = value;
        Self {
            width: self.width,
            height: self.height,
            data,
        }
    }

    /// Row-major `(pos, &cell)`.
    pub fn iter(&self) -> impl Iterator<Item = (Pos, &T)> + '_ {
        let w = self.width;
        self.data.iter().enumerate().map(move |(i, v)| {
            let x = (i % w as usize) as i32;
            let y = (i / w as usize) as i32;
            (Pos::new(x, y), v)
        })
    }

    /// Row-major `(pos, &mut cell)`.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Pos, &mut T)> + '_ {
        let w = self.width;
        self.data.iter_mut().enumerate().map(move |(i, v)| {
            let x = (i % w as usize) as i32;
            let y = (i / w as usize) as i32;
            (Pos::new(x, y), v)
        })
    }

    /// All cell positions (row-major).
    pub fn positions(&self) -> impl Iterator<Item = Pos> + '_ {
        self.iter().map(|(p, _)| p)
    }

    pub fn values(&self) -> impl Iterator<Item = &T> + '_ {
        self.data.iter()
    }

    /// One row as a slice, or `None` if `y` out of range.
    pub fn row(&self, y: i32) -> Option<&[T]> {
        if y < 0 || y >= self.height || self.width == 0 {
            return None;
        }
        let start = (y as usize) * (self.width as usize);
        let end = start + self.width as usize;
        Some(&self.data[start..end])
    }

    /// First position where `pred` holds.
    pub fn find(&self, mut pred: impl FnMut(&T) -> bool) -> Option<Pos> {
        self.iter().find_map(|(p, v)| pred(v).then_some(p))
    }

    /// All positions where `pred` holds (row-major).
    pub fn find_all<'a>(
        &'a self,
        mut pred: impl FnMut(&T) -> bool + 'a,
    ) -> impl Iterator<Item = Pos> + 'a {
        self.iter().filter_map(move |(p, v)| pred(v).then_some(p))
    }

    pub fn count(&self, mut pred: impl FnMut(&T) -> bool) -> usize {
        self.data.iter().filter(|v| pred(v)).count()
    }

    pub fn map<U>(self, f: impl FnMut(T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            data: self.data.into_iter().map(f).collect(),
        }
    }

    pub fn map_pos<U>(&self, mut f: impl FnMut(Pos, &T) -> U) -> Grid<U> {
        let w = self.width;
        let data = self
            .data
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let x = (i % w as usize) as i32;
                let y = (i / w as usize) as i32;
                f(Pos::new(x, y), v)
            })
            .collect();
        Grid {
            width: self.width,
            height: self.height,
            data,
        }
    }

    /// Neighbors of `p` along `dirs`, still inside the grid, passing `passable(next, cell)`.
    ///
    /// ```ignore
    /// g.near(p, &Dir::AXIS, |_, _| true);
    /// g.near(p, &Dir::ALL8, |_, c| *c != '#');
    /// ```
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

    /// One step from `p` in direction `d` if the destination is in bounds.
    #[inline]
    #[must_use]
    pub fn step(&self, p: Pos, d: Dir) -> Option<Pos> {
        let n = p + d;
        self.contains(n).then_some(n)
    }

    /// Cells from `start` **inclusive**, walking `dir`, until out of bounds.
    ///
    /// Use for word-search rays, beams, sight lines. Fixed-length match:
    /// `g.ray(p, d).map(|(_, c)| *c).take(n).eq(word.chars())`.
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

    /// Mirror left–right (`x' = width - 1 - x`).
    #[must_use]
    pub fn flip_h(&self) -> Self
    where
        T: Clone,
    {
        let w = self.width;
        Self::fill_with(self.width, self.height, |p| {
            self.get(Pos::new(w - 1 - p.x, p.y))
                .expect("flip_h in bounds")
                .clone()
        })
        .expect("same dims")
    }

    /// Mirror top–bottom (`y' = height - 1 - y`).
    #[must_use]
    pub fn flip_v(&self) -> Self
    where
        T: Clone,
    {
        let h = self.height;
        Self::fill_with(self.width, self.height, |p| {
            self.get(Pos::new(p.x, h - 1 - p.y))
                .expect("flip_v in bounds")
                .clone()
        })
        .expect("same dims")
    }

    /// 90° clockwise (y-down). New size is `height × width`.
    ///
    /// `(x, y) → (height - 1 - y, x)`.
    #[must_use]
    pub fn rot_cw(&self) -> Self
    where
        T: Clone,
    {
        let (w, h) = (self.width, self.height);
        Self::fill_with(h, w, |p| {
            // inverse: old (x,y) with x=p.y, y=h-1-p.x
            let src = Pos::new(p.y, h - 1 - p.x);
            self.get(src).expect("rot_cw in bounds").clone()
        })
        .expect("valid dims")
    }

    /// 90° counter-clockwise (y-down). New size is `height × width`.
    ///
    /// `(x, y) → (y, width - 1 - x)`.
    #[must_use]
    pub fn rot_ccw(&self) -> Self
    where
        T: Clone,
    {
        let (w, h) = (self.width, self.height);
        Self::fill_with(h, w, |p| {
            let src = Pos::new(w - 1 - p.y, p.x);
            self.get(src).expect("rot_ccw in bounds").clone()
        })
        .expect("valid dims")
    }

    /// Transpose: swap axes. New size is `height × width`.
    ///
    /// `(x, y) → (y, x)`.
    #[must_use]
    pub fn transpose(&self) -> Self
    where
        T: Clone,
    {
        let (w, h) = (self.width, self.height);
        Self::fill_with(h, w, |p| {
            self.get(Pos::new(p.y, p.x))
                .expect("transpose in bounds")
                .clone()
        })
        .expect("valid dims")
    }

    /// The eight dihedral orientations of this grid (rotations + reflections).
    ///
    /// Order: id, cw, 180, ccw, flip_h, flip_h∘cw, flip_h∘180, flip_h∘ccw
    /// (unique only if the grid is not symmetric).
    #[must_use]
    pub fn orientations(&self) -> [Self; 8]
    where
        T: Clone,
    {
        let r0 = self.clone();
        let r1 = r0.rot_cw();
        let r2 = r1.rot_cw();
        let r3 = r2.rot_cw();
        let f0 = r0.flip_h();
        let f1 = f0.rot_cw();
        let f2 = f1.rot_cw();
        let f3 = f2.rot_cw();
        [r0, r1, r2, r3, f0, f1, f2, f3]
    }
}

impl Grid<char> {
    /// Parse equal-width lines into a char grid.
    pub fn from_lines(lines: impl IntoIterator<Item = impl AsRef<str>>) -> Result<Self, GridError> {
        let rows: Vec<Vec<char>> = lines
            .into_iter()
            .map(|l| l.as_ref().chars().collect())
            .collect();
        Self::from_rows(rows)
    }
}

/// Panic on out-of-bounds (same contract as slice indexing). Prefer [`Grid::get`] when unsure.
impl<T> Index<Pos> for Grid<T> {
    type Output = T;

    #[inline]
    fn index(&self, p: Pos) -> &T {
        self.get(p).unwrap_or_else(|| {
            panic!(
                "Grid index out of bounds: {p} not in {}×{}",
                self.width, self.height
            )
        })
    }
}

impl<T> IndexMut<Pos> for Grid<T> {
    #[inline]
    fn index_mut(&mut self, p: Pos) -> &mut T {
        let (w, h) = (self.width, self.height);
        self.get_mut(p)
            .unwrap_or_else(|| panic!("Grid index out of bounds: {p} not in {w}×{h}"))
    }
}

impl<T: fmt::Display> fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..self.height {
            if y > 0 {
                writeln!(f)?;
            }
            if let Some(row) = self.row(y) {
                for cell in row {
                    write!(f, "{cell}")?;
                }
            }
        }
        Ok(())
    }
}

fn checked_area(width: i32, height: i32) -> Result<usize, GridError> {
    if width < 0 || height < 0 {
        return Err(GridError::InvalidDimensions { width, height });
    }
    if (width == 0) != (height == 0) {
        return Err(GridError::InvalidDimensions { width, height });
    }
    let area = (width as i64) * (height as i64);
    if area > isize::MAX as i64 {
        return Err(GridError::InvalidDimensions { width, height });
    }
    Ok(area as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Dir;

    #[test]
    fn fill_and_get() {
        let g = Grid::fill(3, 2, 7).unwrap();
        assert_eq!(g.width(), 3);
        assert_eq!(g.height(), 2);
        assert_eq!(g.get(Pos::new(2, 1)), Some(&7));
        assert_eq!(g.get(Pos::new(3, 0)), None);
        assert!(!g.contains(Pos::new(-1, 0)));
    }

    #[test]
    fn fill_with_positions() {
        let g = Grid::fill_with(2, 2, |p| p.x + 10 * p.y).unwrap();
        assert_eq!(g.get(Pos::new(1, 1)), Some(&11));
    }

    #[test]
    fn from_values_and_lines() {
        let g = Grid::from_values(3, 2, [1, 2, 3, 4, 5, 6]).unwrap();
        assert_eq!(g.get(Pos::new(0, 1)), Some(&4));
        assert!(Grid::from_values(2, 2, [1, 2, 3]).is_err());

        let c = Grid::from_lines(["ab", "cd"]).unwrap();
        assert_eq!(c.get(Pos::new(1, 1)), Some(&'d'));
        assert_eq!(format!("{c}"), "ab\ncd");
        assert!(Grid::from_lines(["ab", "c"]).is_err());
    }

    #[test]
    fn find_count_updated_near() {
        let g = Grid::from_lines(["S.#", "..E"]).unwrap();
        assert_eq!(g.find(|c| *c == 'S'), Some(Pos::new(0, 0)));
        assert_eq!(g.find_all(|c| *c == '.').count(), 3);
        assert_eq!(g.count(|c| *c == '#'), 1);

        let g2 = g.updated(Pos::new(1, 0), 'X');
        assert_eq!(g2.get(Pos::new(1, 0)), Some(&'X'));
        assert_eq!(g.get(Pos::new(1, 0)), Some(&'.'));

        let n: Vec<_> = g
            .near(Pos::new(0, 0), &Dir::AXIS, |_, c| *c != '#')
            .collect();
        assert!(n.contains(&Pos::new(1, 0)));
        assert!(n.contains(&Pos::new(0, 1)));
        assert!(!n.contains(&Pos::new(-1, 0)));
    }

    #[test]
    fn row_and_map() {
        let g = Grid::from_values(2, 2, [1, 2, 3, 4]).unwrap();
        assert_eq!(g.row(1), Some(&[3, 4][..]));
        assert_eq!(g.row(2), None);
        let m = g.map(|x| x * 10);
        assert_eq!(m.get(Pos::new(0, 0)), Some(&10));
    }

    #[test]
    fn empty_dims() {
        let g = Grid::<i32>::empty();
        assert!(g.is_empty());
        assert_eq!(g.width(), 0);
        assert_eq!(g.height(), 0);
        assert!(Grid::fill(0, 0, 1).unwrap().is_empty());
        assert!(Grid::fill(1, 0, 1).is_err());
    }

    #[test]
    fn index_pos() {
        let mut g = Grid::from_lines(["ab", "cd"]).unwrap();
        assert_eq!(g[Pos::new(1, 0)], 'b');
        g[Pos::new(0, 1)] = 'X';
        assert_eq!(g.get(Pos::new(0, 1)), Some(&'X'));
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn index_oob_panics() {
        let g = Grid::from_lines(["ab"]).unwrap();
        let _ = g[Pos::new(2, 0)];
    }

    #[test]
    fn step_and_ray() {
        let g = Grid::from_lines(["ab", "cd"]).unwrap();
        assert_eq!(g.step(Pos::new(0, 0), Dir::E), Some(Pos::new(1, 0)));
        assert_eq!(g.step(Pos::new(1, 0), Dir::E), None);

        let ray: String = g.ray(Pos::new(0, 0), Dir::E).map(|(_, c)| *c).collect();
        assert_eq!(ray, "ab");

        let word: String = g.ray(Pos::new(0, 0), Dir::SE).map(|(_, c)| *c).collect();
        assert_eq!(word, "ad");
    }

    #[test]
    fn flip_rot_transpose() {
        // a b c
        // d e f
        let g = Grid::from_lines(["abc", "def"]).unwrap();

        assert_eq!(format!("{}", g.flip_h()), "cba\nfed");
        assert_eq!(format!("{}", g.flip_v()), "def\nabc");

        // CW: d a / e b / f c
        let cw = g.rot_cw();
        assert_eq!(cw.width(), 2);
        assert_eq!(cw.height(), 3);
        assert_eq!(format!("{cw}"), "da\neb\nfc");

        let ccw = g.rot_ccw();
        assert_eq!(format!("{ccw}"), "cf\nbe\nad");
        assert_eq!(
            format!("{}", g.rot_cw().rot_cw().rot_cw().rot_cw()),
            format!("{g}")
        );
        assert_eq!(format!("{}", g.rot_ccw().rot_cw()), format!("{g}"));

        // transpose: a d / b e / c f
        assert_eq!(format!("{}", g.transpose()), "ad\nbe\ncf");

        let orients = g.orientations();
        assert_eq!(orients.len(), 8);
        assert_eq!(format!("{}", orients[0]), format!("{g}"));
    }
}
