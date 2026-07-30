//! Advent of Code — Rust entrypoint.
//!
//! # Usage
//!
//! ```text
//! cargo run                  # all days of the default year
//! cargo run -- 2024          # all days of 2024
//! cargo run -- 1             # day 1 of the default year
//! cargo run -- 2024 1        # day 1 of 2024
//! cargo run -- --help
//! ```

mod year2024;

use mckey_lib::{run_year, Day, DayRunner};
use std::env;
use std::process::ExitCode;

/// Default year when only a day number is given (or no args).
const DEFAULT_YEAR: u32 = 2024;

/// CLI mode selected from arguments.
enum Mode {
    /// Print usage text.
    Help,
    /// Run every registered day for `year`.
    Year { year: u32 },
    /// Run all registered solutions for `year`/`day` (including alts).
    Day { year: u32, day: u32 },
}

/// Program entry: parse args and dispatch the runner.
fn main() -> ExitCode {
    match parse_args(env::args().skip(1).collect()) {
        Ok(Mode::Help) => {
            print_usage();
            ExitCode::SUCCESS
        }
        Ok(Mode::Year { year }) => run_year_mode(year),
        Ok(Mode::Day { year, day }) => run_day_mode(year, day),
        Err(msg) => {
            print_usage();
            eprintln!();
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}

/// Parses CLI arguments into a run mode.
fn parse_args(args: Vec<String>) -> Result<Mode, String> {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        return Ok(Mode::Help);
    }

    match args.as_slice() {
        [] => Ok(Mode::Year {
            year: DEFAULT_YEAR,
        }),
        [only] => {
            let n = parse_u32(only, "argument")?;
            if is_year(n) {
                Ok(Mode::Year { year: n })
            } else if is_day(n) {
                Ok(Mode::Day {
                    year: DEFAULT_YEAR,
                    day: n,
                })
            } else {
                Err(format!(
                    "expected a year (2015..=2099) or day (1..=25), got {n}"
                ))
            }
        }
        [year_s, day_s] => {
            let year = parse_u32(year_s, "year")?;
            let day = parse_u32(day_s, "day")?;
            if !is_year(year) {
                return Err(format!("invalid year {year} (expected 2015..=2099)"));
            }
            if !is_day(day) {
                return Err(format!("invalid day {day} (expected 1..=25)"));
            }
            Ok(Mode::Day { year, day })
        }
        _ => Err("too many arguments".into()),
    }
}

/// Parses a decimal `u32` argument with a field name for errors.
fn parse_u32(s: &str, name: &str) -> Result<u32, String> {
    s.parse::<u32>()
        .map_err(|_| format!("invalid {name}: {s:?} (expected a number)"))
}

/// Returns true for plausible AoC year numbers.
fn is_year(n: u32) -> bool {
    (2015..=2099).contains(&n)
}

/// Returns true for valid AoC day numbers.
fn is_day(n: u32) -> bool {
    (1..=25).contains(&n)
}

/// Prints CLI help.
fn print_usage() {
    let years = available_years()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    println!(
        "\
Advent of Code (Rust)

Usage:
  cargo run
  cargo run -- <year>
  cargo run -- <day>
  cargo run -- <year> <day>
  cargo run -- --help

  .\\cli\\run.bat [year] [day]
  .\\cli\\day.bat <day>
  .\\cli\\day.bat <year> <day>

Examples:
  cargo run              # all days, year {DEFAULT_YEAR}
  cargo run -- 2024      # all days of 2024
  cargo run -- 1         # day 1 of {DEFAULT_YEAR}
  cargo run -- 2024 1    # day 1 of 2024

Registered years: {years}
Default year: {DEFAULT_YEAR}"
    );
}

/// Years that currently have registered solutions.
fn available_years() -> &'static [u32] {
    &[2024]
}

/// Builds the list of day solutions for a year.
fn days_for_year(year: u32) -> Result<Vec<Box<dyn Day>>, String> {
    match year {
        2024 => Ok(year2024::all_days()),
        other => Err(format!(
            "no solutions registered for year {other} (available: {:?})",
            available_years()
        )),
    }
}

/// Runs the full-year summary table.
fn run_year_mode(year: u32) -> ExitCode {
    match days_for_year(year) {
        Ok(days) if days.is_empty() => {
            eprintln!("error: year {year} has no registered days");
            ExitCode::FAILURE
        }
        Ok(days) => {
            let refs: Vec<&dyn Day> = days.iter().map(|d| d.as_ref()).collect();
            run_year(year, &refs);
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}

/// Runs one calendar day (all alts for that day number).
fn run_day_mode(year: u32, day: u32) -> ExitCode {
    let days = match days_for_year(year) {
        Ok(d) => d,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::FAILURE;
        }
    };

    let matched: Vec<&dyn Day> = days
        .iter()
        .map(|d| d.as_ref())
        .filter(|d| d.meta().day == day)
        .collect();

    if matched.is_empty() {
        eprintln!("error: no solution registered for {year} day {day:02}");
        let available: Vec<String> = days
            .iter()
            .map(|d| {
                let m = d.meta();
                match m.alt {
                    Some(alt) => format!("{:02}({alt})", m.day),
                    None => format!("{:02}", m.day),
                }
            })
            .collect();
        eprintln!("registered days: {}", available.join(", "));
        return ExitCode::FAILURE;
    }

    let runner = DayRunner::new();
    for solution in matched {
        runner.run_and_print(solution);
        println!();
    }
    ExitCode::SUCCESS
}
