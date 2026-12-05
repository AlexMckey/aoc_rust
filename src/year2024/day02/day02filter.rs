//! Day 02 — Red-Nosed Reports (alt `"filter"`).
//!
//! Part 2 dampener: skip the i-th level with `enumerate` + `filter` + `collect`.

use mckey_lib::prelude::*;

use super::common::{is_safe, sample_tests};

/// 2024 day 2 alternative solution (`filter` dampener).
pub struct Day02Filter;

#[test]
fn run() {
    mckey_lib::run::<Day02Filter>();
}

impl Solution for Day02Filter {
    type Parsed = Vec<Vec<i32>>;

    const META: DayMeta = DayMeta {
        year: 2024,
        day: 2,
        title: "Red-Nosed Reports",
        alt: Some("filter"),
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        data.iter().filter(|r| is_safe(r)).count().answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        data.iter().filter(|r| is_safe_dampened(r)).count().answer()
    }

    const EXPECTED: Expected = Expected::both(432, 488);

    fn samples() -> Vec<SampleTest> {
        sample_tests()
    }
}

impl AutoParse for Day02Filter {}

/// Dampener via `enumerate` + `filter` (drop i-th) + `collect`.
fn is_safe_dampened(report: &[i32]) -> bool {
    if is_safe(report) {
        return true;
    }
    (0..report.len()).any(|i| {
        let skipped: Vec<i32> = report
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, &x)| x)
            .collect();
        is_safe(&skipped)
    })
}
