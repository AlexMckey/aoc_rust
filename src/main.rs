//! Advent of Code — Rust entrypoint.

mod year2024;

use mckey_lib::run_year;
use year2024::all_days;

/// Runs all registered solutions for the current focus year.
fn main() {
    let days = all_days();
    let refs: Vec<&dyn mckey_lib::Day> = days.iter().map(|d| d.as_ref()).collect();
    run_year(2024, &refs);
}
