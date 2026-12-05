//! Day 03 — Foggy Forest (alt `"fast"`).
//!
//! Same squares as the direct pair scan, but candidates come from `#` already
//! stored per row, and the other two corners are probed on a dense mask.

use mckey_lib::prelude::*;

use super::common::sample_tests;

/// 2026 day 3 alternative (`fast`).
pub struct Day03Fast;

#[test]
fn run() {
    mckey_lib::run::<Day03Fast>();
}

impl Solution for Day03Fast {
    type Parsed = Forest;

    const META: DayMeta = DayMeta {
        year: 2026,
        day: 3,
        title: "Foggy Forest",
        alt: Some("fast"),
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        data.part1().answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        data.part2().answer()
    }

    const EXPECTED: Expected = Expected::both(400, 2228);

    fn samples() -> Vec<SampleTest> {
        sample_tests()
    }
}

impl SolutionParse for Day03Fast {
    fn parse(input: &str) -> Self::Parsed {
        Forest::parse(input)
    }
}

/// `#` positions grouped by row, plus a flat occupancy mask of the input rectangle.
pub struct Forest {
    rows: Vec<Vec<i32>>,
    occ: Vec<bool>,
    width: i32,
    height: i32,
}

impl Forest {
    fn parse(input: &str) -> Self {
        let lines: Vec<&str> = input.lines().collect();
        let height = lines.len() as i32;
        let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as i32;
        let mut rows = vec![Vec::new(); height as usize];
        let mut occ = vec![false; (width * height) as usize];
        if width > 0 {
            for (y, line) in lines.iter().enumerate() {
                for (x, ch) in line.chars().enumerate() {
                    if ch == '#' {
                        rows[y].push(x as i32);
                        occ[y * width as usize + x] = true;
                    }
                }
            }
        }
        Self {
            rows,
            occ,
            width,
            height,
        }
    }

    /// `true` when `(x, y)` is inside the rectangle and holds `#`.
    #[inline]
    fn has(&self, x: i32, y: i32) -> bool {
        debug_assert!((0..self.width).contains(&x) && (0..self.height).contains(&y));
        self.occ[(y * self.width + x) as usize]
    }

    /// Axis-aligned squares: both top corners lie on one row.
    fn part1(&self) -> usize {
        let mut count = 0;
        for y in 0..self.height {
            let xs = &self.rows[y as usize];
            for i in 0..xs.len() {
                for j in (i + 1)..xs.len() {
                    let dx = xs[j] - xs[i];
                    let yb = y + dx;
                    if yb < self.height && self.has(xs[i], yb) && self.has(xs[j], yb) {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    /// All squares, including tilted ones. The top edge runs to the right
    /// (`dx > 0`) and possibly downward (`dy >= 0`); `rot_r` supplies the other side.
    fn part2(&self) -> usize {
        let mut count = 0;
        for y1 in 0..self.height {
            for &x1 in &self.rows[y1 as usize] {
                // The left corner of the rotated side is `x1 - dy`, so `dy <= x1`.
                let y_hi = self.height.min(y1 + x1 + 1);
                for y2 in y1..y_hi {
                    let dy = y2 - y1;
                    let xs2 = &self.rows[y2 as usize];
                    let start = xs2.partition_point(|&x| x <= x1);
                    for &x2 in &xs2[start..] {
                        let dx = x2 - x1;
                        let y3 = y2 + dx;
                        if y3 >= self.height {
                            break;
                        }
                        let x3 = x2 - dy;
                        let y4 = y1 + dx;
                        if self.has(x1 - dy, y4) && self.has(x3, y3) {
                            count += 1;
                        }
                    }
                }
            }
        }
        count
    }
}
