//! Day 02 — Red-Nosed Reports (primary).
//!
//! Part 2 dampener: rebuild report without the i-th level via `take` / `skip`.

use mckey_lib::prelude::*;

use super::common::{is_safe, sample_tests};

/// 2024 day 2 primary solution.
pub struct Day02;

#[test]
fn run() {
    mckey_lib::run::<Day02>();
}

impl Solution for Day02 {
    type Parsed = Vec<Vec<i32>>;

    const META: DayMeta = DayMeta {
        year: 2024,
        day: 2,
        title: "Red-Nosed Reports",
        alt: None,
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

impl AutoParse for Day02 {}

fn is_safe_dampened(report: &[i32]) -> bool {
    if is_safe(report) {
        return true;
    }
    (0..report.len()).any(|i| {
        let stripped: Vec<i32> = report
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, &v)| v)
            .collect();
        is_safe(&stripped)
    })
}
