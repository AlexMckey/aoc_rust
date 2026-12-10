//! Solutions for Advent of Code 2026.
//!
//! Explicit registration list — add `entry::<DayNN>()` when creating a new day.

mod day00;
mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;

use mckey_lib::{DayRegistration, entry};

/// All 2026 solutions (primary + alts), in display order.
pub fn registrations() -> Vec<DayRegistration> {
    vec![
        entry::<day00::Day00>(),
        entry::<day01::Day01>(),
        entry::<day02::Day02>(),
        entry::<day03::Day03>(),
        entry::<day03::Day03Fast>(),
        entry::<day04::Day04>(),
        entry::<day05::Day05>(),
        entry::<day06::Day06>(),
        entry::<day07::Day07>(),
        entry::<day08::Day08>(),
        entry::<day09::Day09>(),
        entry::<day10::Day10>(),
    ]
}
