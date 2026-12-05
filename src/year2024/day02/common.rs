//! Shared safety helpers for Day 02 solutions.

use mckey_lib::SampleTest;

const SAMPLE: &str = "\
7 6 4 2 1
1 2 7 8 9
9 7 6 2 1
1 3 2 4 5
8 6 4 4 1
1 3 6 7 9";

pub(super) fn sample_tests() -> Vec<SampleTest> {
    vec![SampleTest::both("Official sample", SAMPLE, 2_i64, 4_i64)]
}

/// Report is safe if levels are strictly mono and adjacent diffs in 1..=3.
pub(super) fn is_safe(report: &[i32]) -> bool {
    if report.len() < 2 {
        return true;
    }
    let mut increasing = true;
    let mut decreasing = true;
    for w in report.windows(2) {
        let d = w[1] - w[0];
        if !(1..=3).contains(&d.abs()) {
            return false;
        }
        if d <= 0 {
            increasing = false;
        }
        if d >= 0 {
            decreasing = false;
        }
    }
    increasing || decreasing
}
