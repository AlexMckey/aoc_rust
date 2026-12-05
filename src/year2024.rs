//! Solutions for Advent of Code 2024.
//!
//! Explicit registration list — add `entry::<DayNN>()` when creating a new day.

mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;

use mckey_lib::{DayRegistration, entry};

/// All 2024 solutions (primary + alts), in display order.
pub fn registrations() -> Vec<DayRegistration> {
    vec![
        entry::<day01::Day01>(),
        entry::<day02::Day02>(),
        entry::<day02::Day02Filter>(),
        entry::<day03::Day03>(),
        entry::<day04::Day04>(),
    ]
}
