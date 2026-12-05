//! Day 01 — Historian Hysteria.

use mckey_lib::prelude::*;
use std::collections::HashMap;

/// 2024 day 1 solution.
pub struct Day01;

#[test]
fn run() {
    mckey_lib::run::<Day01>();
}

impl Solution for Day01 {
    type Parsed = Vec<(i32, i32)>;

    const META: DayMeta = DayMeta {
        year: 2024,
        day: 1,
        title: "Historian Hysteria",
        alt: None,
    };

    /// Total distance between sorted left/right lists.
    fn part1(data: &Self::Parsed) -> Option<Answer> {
        let (mut left, mut right): (Vec<i32>, Vec<i32>) = data.iter().copied().unzip();
        left.sort_unstable();
        right.sort_unstable();
        left.into_iter()
            .zip(right)
            .map(|(a, b)| (a - b).unsigned_abs() as i64)
            .sum::<i64>()
            .answer()
    }

    /// Similarity score: sum of left IDs weighted by right-side frequency.
    fn part2(data: &Self::Parsed) -> Option<Answer> {
        let (left, right): (Vec<i32>, Vec<i32>) = data.iter().copied().unzip();
        let mut counts: HashMap<i32, i64> = HashMap::new();
        for v in right {
            *counts.entry(v).or_default() += 1;
        }
        left.iter()
            .map(|&v| i64::from(v) * counts.get(&v).copied().unwrap_or(0))
            .sum::<i64>()
            .answer()
    }

    const EXPECTED: Expected = Expected::both(1_151_792, 21_790_168);

    fn samples() -> Vec<SampleTest> {
        vec![SampleTest::both(
            "Official sample",
            "\
3   4
4   3
2   5
1   3
3   9
3   3",
            11_i64,
            31_i64,
        )]
    }
}

impl AutoParse for Day01 {}
