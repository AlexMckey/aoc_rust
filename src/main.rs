//! Advent of Code — Rust entrypoint.
//!
//! # Usage
//!
//! ```text
//! cargo run                  # all days of the default year
//! cargo run -- 2024          # all days of 2024
//! cargo run -- 1             # day 1 of the default year
//! cargo run -- 2024 1        # day 1 of 2024
//! cargo run -- --ask         # prompt year/day in the console (IDE-friendly)
//! cargo run -- --help
//! ```

mod year2024;
mod year2026;

use mckey_lib::{
    DayRegistration, DayRunner, TrackingAllocator, for_day, for_year, registered_years, run_year,
};
use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

/// Tracks live/peak heap so day reports can show memory usage.
#[global_allocator]
static GLOBAL: TrackingAllocator = TrackingAllocator;

/// Default year when only a day number is given (or no args).
const DEFAULT_YEAR: u32 = 2026;

/// All registered solutions from linked year modules.
fn all_registrations() -> Vec<DayRegistration> {
    let mut regs = year2024::registrations();
    regs.extend(year2026::registrations());
    regs
}

/// CLI mode selected from arguments.
enum Mode {
    /// Print usage text.
    Help,
    /// Ask year/day interactively on stdin (for IDE run configs).
    Ask,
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
        Ok(Mode::Ask) => match ask_year_day() {
            Ok((year, day)) => run_day_mode(year, day),
            Err(msg) => {
                eprintln!("error: {msg}");
                ExitCode::FAILURE
            }
        },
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
    if args.iter().any(|a| a == "-i" || a == "--ask") {
        return Ok(Mode::Ask);
    }

    // JetBrains `$Prompt$` is not expanded in Cargo Command configs — detect leftovers.
    if args
        .iter()
        .any(|a| a.contains("$Prompt") || a.contains("$prompt"))
    {
        return Err(
            "got unexpanded JetBrains $Prompt$ in argv (Cargo Command does not expand it).\n\
             Use:  cargo run -- --ask\n\
             Or run config \"AoC Day ask\", or ▶ on `fn run` in the day file.\n\
             Run → Edit Configurations… → delete old \"AoC Day\" if it still has $Prompt$."
                .into(),
        );
    }

    match args.as_slice() {
        [] => Ok(Mode::Year { year: DEFAULT_YEAR }),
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
        other => Err(format!(
            "too many arguments: {other:?}\n\
             Usage: cargo run -- [<year>] [<day>] | --ask\n\
             If you see $Prompt$ here, fix/delete the IDE run configuration."
        )),
    }
}

/// Interactive year/day selection (stdin). Empty year → [`DEFAULT_YEAR`].
fn ask_year_day() -> Result<(u32, u32), String> {
    let all = all_registrations();
    let years = registered_years(&all);
    let years_hint = if years.is_empty() {
        format!("{DEFAULT_YEAR}")
    } else {
        years
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    };

    let year = {
        let line = prompt(&format!(
            "Year [{DEFAULT_YEAR}] (registered: {years_hint}): "
        ))?;
        if line.is_empty() {
            DEFAULT_YEAR
        } else {
            let y = parse_u32(&line, "year")?;
            if !is_year(y) {
                return Err(format!("invalid year {y} (expected 2015..=2099)"));
            }
            y
        }
    };

    let registered_days: Vec<u32> = {
        let mut d: Vec<u32> = for_year(&all, year).iter().map(|r| r.meta.day).collect();
        d.sort_unstable();
        d.dedup();
        d
    };
    let days_hint = if registered_days.is_empty() {
        "none".to_string()
    } else {
        registered_days
            .iter()
            .map(|d| format!("{d:02}"))
            .collect::<Vec<_>>()
            .join(", ")
    };

    let day = {
        let line = prompt(&format!("Day (1-25), registered: {days_hint}: "))?;
        if line.is_empty() {
            return Err("day is required".into());
        }
        let d = parse_u32(&line, "day")?;
        if !is_day(d) {
            return Err(format!("invalid day {d} (expected 1..=25)"));
        }
        d
    };

    Ok((year, day))
}

/// Prints `message`, reads one line from stdin, trims it.
fn prompt(message: &str) -> Result<String, String> {
    print!("{message}");
    io::stdout()
        .flush()
        .map_err(|e| format!("stdout flush: {e}"))?;
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .map_err(|e| format!("stdin read: {e}"))?;
    Ok(line.trim().to_string())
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

/// Returns true for valid AoC day numbers (calendar slot; count of solutions is free).
fn is_day(n: u32) -> bool {
    (0..=25).contains(&n)
}

/// Prints CLI help.
fn print_usage() {
    let all = all_registrations();
    let years = registered_years(&all)
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ");
    let years = if years.is_empty() {
        "(none linked)".to_string()
    } else {
        years
    };
    println!(
        "\
Advent of Code (Rust)

Usage:
  cargo run
  cargo run -- <year>
  cargo run -- <day>
  cargo run -- <year> <day>
  cargo run -- --ask | -i     # interactive year/day (IDE run config)
  cargo run -- --help

  .\\cli\\run.bat [year] [day]
  .\\cli\\day.bat <day>
  .\\cli\\day.bat <year> <day>

Examples:
  cargo run              # all days, year {DEFAULT_YEAR}
  cargo run -- 2024      # all days of 2024
  cargo run -- 1         # day 1 of {DEFAULT_YEAR}
  cargo run -- 2024 1    # day 1 of 2024
  cargo run -- --ask     # prompt in console

Registered years: {years}
Default year: {DEFAULT_YEAR}"
    );
}

/// Runs the full-year summary table (real input only; no sample battery).
fn run_year_mode(year: u32) -> ExitCode {
    let all = all_registrations();
    let days = for_year(&all, year);
    if days.is_empty() {
        let available = registered_years(&all);
        eprintln!("error: no solutions registered for year {year} (available: {available:?})");
        return ExitCode::FAILURE;
    }
    run_year(year, &days);
    ExitCode::SUCCESS
}

/// Runs one calendar day (all alts for that day number): samples display + real.
fn run_day_mode(year: u32, day: u32) -> ExitCode {
    let all = all_registrations();
    let matched = for_day(&all, year, day);

    if matched.is_empty() {
        eprintln!("error: no solution registered for {year} day {day:02}");
        let available: Vec<String> = for_year(&all, year)
            .iter()
            .map(|r| match r.meta.alt {
                Some(alt) => format!("{:02}({alt})", r.meta.day),
                None => format!("{:02}", r.meta.day),
            })
            .collect();
        if available.is_empty() {
            eprintln!(
                "no days registered for {year} (available years: {:?})",
                registered_years(&all)
            );
        } else {
            eprintln!("registered days: {}", available.join(", "));
        }
        return ExitCode::FAILURE;
    }

    let runner = DayRunner::new();
    for reg in matched {
        runner.run_and_print(reg);
        println!();
    }
    ExitCode::SUCCESS
}
