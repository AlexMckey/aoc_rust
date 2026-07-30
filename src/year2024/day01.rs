//! Day 01 — Historian Hysteria.

use mckey_lib::{
    Answer, Day, DayMeta, DayRunner, ExpectedResult, ParseInput, SampleTest,
};
use std::collections::HashMap;

/// 2024 day 1 solution.
pub struct Day01;

impl Day01 {
    /// Parses paired location IDs into two columns.
    fn parse_input(input: &str) -> (Vec<i32>, Vec<i32>) {
        let nums = input.all_ints();
        let mut left = Vec::with_capacity(nums.len() / 2);
        let mut right = Vec::with_capacity(nums.len() / 2);
        for chunk in nums.chunks_exact(2) {
            left.push(chunk[0]);
            right.push(chunk[1]);
        }
        (left, right)
    }
}

impl Day for Day01 {
    /// Returns day metadata.
    fn meta(&self) -> DayMeta {
        DayMeta::new(2024, 1, "Historian Hysteria")
    }

    /// Known answers for the real puzzle input.
    fn expected(&self) -> ExpectedResult {
        ExpectedResult::new(1_151_792_i64, 21_790_168_i64)
    }

    /// Official sample tests.
    fn tests(&self) -> Vec<SampleTest> {
        vec![SampleTest::new(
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

    /// Total distance between sorted left/right lists.
    fn part1(&self, input: &str) -> Option<Answer> {
        let (mut left, mut right) = Self::parse_input(input);
        left.sort_unstable();
        right.sort_unstable();
        let sum: i64 = left
            .into_iter()
            .zip(right)
            .map(|(a, b)| (a - b).unsigned_abs() as i64)
            .sum();
        Some(sum.into())
    }

    /// Similarity score: sum of left IDs weighted by right-side frequency.
    fn part2(&self, input: &str) -> Option<Answer> {
        let (left, right) = Self::parse_input(input);
        let mut counts: HashMap<i32, i64> = HashMap::new();
        for v in right {
            *counts.entry(v).or_default() += 1;
        }
        let score: i64 = left
            .into_iter()
            .map(|v| i64::from(v) * counts.get(&v).copied().unwrap_or(0))
            .sum();
        Some(score.into())
    }
}

/// Standalone entry for this day: `cargo run --bin day01` is not required;
/// call from tests or a dedicated binary if needed.
#[allow(dead_code)]
fn run_standalone() {
    DayRunner::new().run_and_print(&Day01);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_parts() {
        let day = Day01;
        let sample = "\
3   4
4   3
2   5
1   3
3   9
3   3";
        assert_eq!(day.part1(sample), Some(Answer::I64(11)));
        assert_eq!(day.part2(sample), Some(Answer::I64(31)));
    }
}
