//! Solutions for Advent of Code 2024.

pub mod day01;

use day01::Day01;
use mckey_lib::Day;

/// Returns all registered 2024 day solutions.
pub fn all_days() -> Vec<Box<dyn Day>> {
    vec![Box::new(Day01)]
}
