//! Day 02 — Fulminating Farmland.

use mckey_lib::prelude::*;

/// 2026 day 2 solution.
pub struct Day02;

#[test]
fn run() {
    mckey_lib::run::<Day02>();
}

impl Solution for Day02 {
    type Parsed = Vec<char>;

    const META: DayMeta = DayMeta {
        year: 2026,
        day: 2,
        title: "Fulminating Farmland",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        Self::distance(data).answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        Self::part2_distance(data).answer()
    }

    const EXPECTED: Expected = Expected::both(3937, 6397);

    fn samples() -> Vec<SampleTest> {
        vec![
            SampleTest::new("Test1", "obbvb", Some(16), None::<i32>),
            SampleTest::new("Test2", "roygbv", Some(11), None::<i32>),
            SampleTest::new("Test3", "vbgyor", Some(30), None::<i32>),
            SampleTest::new("Test4", "vvvvvv", Some(35), None::<i32>),
            SampleTest::new("Test5", "rybryb", None::<i32>, Some(32)),
            SampleTest::new("Test6", "groovyyoyo", None::<i32>, Some(55)),
            SampleTest::new("Test7", "roygbvroygbvroygbv", None::<i32>, Some(103)),
        ]
    }
}

impl AutoParse for Day02 {}

impl Day02 {
    /// `roygbv` plus the closing `r`, so `r` sits at [`LEN`] rather than at 0.
    const RING: &str = "roygbvr";
    const LEN: i32 = 6;

    /// Index of `ch` on [`RING`](Self::RING), searching from the second char.
    fn jump(ch: char) -> i32 {
        Self::RING[1..]
            .find(ch)
            .map(|i| i as i32 + 1)
            .unwrap_or_else(|| panic!("not a color: {ch}"))
    }

    /// Forward steps from `from` to `to` on a ring of length [`LEN`](Self::LEN).
    fn forward(from: i32, to: i32) -> i32 {
        let delta = to - from;
        if delta > 0 { delta } else { delta + Self::LEN }
    }

    /// Walk the colors in order, always moving forward from 0.
    fn distance(data: &[char]) -> i32 {
        data.iter()
            .map(|&ch| Self::jump(ch))
            .fold((0, 0), |(sum, from), to| {
                (sum + Self::forward(from, to), to)
            })
            .0
    }

    /// Shortest forward route: start at the earliest color, then one full turn per extra step.
    fn part2_distance(data: &[char]) -> i32 {
        let start = data
            .iter()
            .map(|&ch| Self::jump(ch))
            .min()
            .expect("empty input");
        start + (data.len() as i32 - 1) * Self::LEN
    }
}
