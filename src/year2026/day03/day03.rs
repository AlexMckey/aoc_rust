//! Day 03 — Foggy Forest.

use mckey_lib::prelude::*;

use super::common::sample_tests;

/// 2026 day 3 solution.
pub struct Day03;

#[test]
fn run() {
    mckey_lib::run::<Day03>();
}

impl Solution for Day03 {
    type Parsed = MapGrid<char>;

    const META: DayMeta = DayMeta {
        year: 2026,
        day: 3,
        title: "Foggy Forest",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        Self::part(data, false).answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        Self::part(data, true).answer()
    }

    const EXPECTED: Expected = Expected::both(400, 2228);

    fn samples() -> Vec<SampleTest> {
        sample_tests()
    }
}

impl SolutionParse for Day03 {
    fn parse(input: &str) -> Self::Parsed {
        MapGrid::from_lines_skip(input.lines(), |c| c == '.')
    }
}

impl Day03 {
    /// Other two corners of the square on the edge `p1 → p2`, turned 90° right.
    fn is_square(grid: &MapGrid<char>, p1: Pos, p2: Pos) -> bool {
        let edge = p2 - p1;
        let side = edge.rot_r();
        grid.contains(p2 + side) && grid.contains(p1 + side)
    }

    /// Count squares whose stored corners are `#`.
    ///
    /// `check_rotated`: also accept a diagonal top edge (`p2.y >= p1.y`).
    /// Otherwise the top edge stays on one row. `p2.x > p1.x` counts each square once.
    fn part(grid: &MapGrid<char>, check_rotated: bool) -> usize {
        let ps: Vec<Pos> = grid.positions().collect();
        let far = grid.bounds().max;
        ps.iter()
            .copied()
            .filter(|p| p.x != far.x && p.y != far.y)
            .map(|p1| {
                ps.iter()
                    .copied()
                    .filter(|&p2| {
                        p2.x > p1.x
                            && (if check_rotated {
                                p2.y >= p1.y
                            } else {
                                p2.y == p1.y
                            })
                            && Self::is_square(grid, p1, p2)
                    })
                    .count()
            })
            .sum()
    }
}
