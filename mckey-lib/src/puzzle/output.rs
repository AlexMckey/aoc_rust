//! Pretty-printed day and year run output.

use super::formatting::{
    format_performance, format_time, pad_center, pad_right, status_mark,
};
use super::result::{PartResult, RunResult};
use super::status::{SolError, Status};
use crate::console::AnsiStyle;

/// Formats and prints solution run results.
pub struct OutputFormatter;

impl OutputFormatter {
    /// Prints a single-day run (samples + real data).
    pub fn print_day_result(result: &RunResult) {
        let day = &result.day;
        let alt = day
            .alt
            .as_ref()
            .map(|a| format!(" {a}"))
            .unwrap_or_default();

        println!(
            "{}{}{}{}{}{}{}",
            "Year ".cyan(),
            day.year.to_string().blue().bold(),
            " Day ".cyan(),
            format!("{:02}", day.day).blue().bold(),
            alt.green(),
            " : ".cyan(),
            day.title.blue().bold()
        );

        if !result.test_results.is_empty() {
            println!();
            for test in &result.test_results {
                println!(
                    "  === TEST: {} ===",
                    test.test.name.yellow().bold()
                );
                Self::print_test_part(&test.part1);
                Self::print_test_part(&test.part2);
                println!();
            }
        }

        println!("\n{}", "=== Running on Real Data ===".white());
        println!(
            "{}{}{}{}{}{}{}",
            "Year ".cyan(),
            day.year.to_string().blue().bold(),
            " Day ".cyan(),
            format!("{:02}", day.day).blue().bold(),
            alt.green(),
            " : ".cyan(),
            day.title.blue().bold()
        );

        // Indent matches `"  " + "[V]" + " "` so the performance `[` lines up with parts.
        println!(
            "      {} {}",
            "Load  :".purple(),
            format_performance(
                result.load_measurement.time_ms,
                result.load_measurement.memory_mb
            )
        );

        for part in &result.real_results {
            Self::print_real_part(part);
        }
    }

    /// Prints a year summary table for multiple day runs.
    pub fn print_year_summary(year: u32, results: &[RunResult]) {
        let total_solutions = results.len();
        let total_tests = results.iter().map(|r| r.test_results.len() * 2).sum::<usize>();
        let passed_tests = results
            .iter()
            .flat_map(|r| &r.test_results)
            .map(|t| {
                (t.part1.status == Status::Verified) as usize
                    + (t.part2.status == Status::Verified) as usize
            })
            .sum::<usize>();
        let all_tests_ok = results.iter().all(|r| {
            r.test_results.iter().all(|t| {
                t.part1.status != Status::Failed && t.part2.status != Status::Failed
            })
        });

        println!(
            "\n{}",
            format!("*** Advent of Code {year} - Tests summary ***")
                .cyan()
                .bold()
        );
        println!(
            "{}{}",
            "Solutions : ".white(),
            total_solutions.to_string().blue().bold()
        );
        println!(
            "{}{}",
            "Tests     : ".white(),
            format!("{passed_tests}/{total_tests} passed").blue().bold()
        );
        let status_line = if all_tests_ok {
            "[V] All tests passed".green().bold()
        } else {
            "[X] Some tests failed".red().bold()
        };
        println!("{}{}", "Status    : ".white(), status_line);

        println!("\n{}", "=".repeat(80).white());
        println!(
            "\n{}",
            format!("*** Advent of Code {year} - Real data runs ***")
                .cyan()
                .bold()
        );
        println!();

        // Column widths are visible (ANSI-stripped) character counts.
        let widths = [3usize, 4, 22, 7, 10, 12, 12];
        let headers = ["Day", "Alt", "Title", "Correct", "Total Time", "Part1", "Part2"];
        let header_cells: Vec<String> = headers
            .iter()
            .zip(widths)
            .map(|(h, w)| pad_center(h, w))
            .collect();
        println!(
            "| {} |",
            header_cells.join(" | ")
        );
        println!(
            "|{}|",
            widths
                .iter()
                .map(|w| "-".repeat(w + 2))
                .collect::<Vec<_>>()
                .join("|")
        );

        for result in results {
            let day = &result.day;
            let all_correct = result
                .real_results
                .iter()
                .all(|p| p.status == Status::Verified);
            let total_time = result.load_measurement.time_ms
                + result.real_results.iter().map(|p| p.time_ms).sum::<u128>();
            let part1 = result
                .real_results
                .first()
                .and_then(|p| p.result.as_ref())
                .map(|a| a.to_string())
                .unwrap_or_default();
            let part2 = result
                .real_results
                .get(1)
                .and_then(|p| p.result.as_ref())
                .map(|a| a.to_string())
                .unwrap_or_default();
            let correct = if all_correct {
                "[V]".green().bold()
            } else {
                "[X]".red().bold()
            };
            let alt = day.alt.clone().unwrap_or_default();

            let cells = [
                pad_center(&format!("{:02}", day.day), widths[0]),
                pad_center(&alt, widths[1]),
                pad_right(&day.title, widths[2]),
                pad_center(&correct, widths[3]),
                pad_center(&format_time(total_time), widths[4]),
                pad_center(&part1.green().bold(), widths[5]),
                pad_center(&part2.green().bold(), widths[6]),
            ];
            println!("| {} |", cells.join(" | "));
        }
    }

    /// Prints a sample-test part line.
    fn print_test_part(part: &PartResult) {
        let mark = status_mark(part.status);
        let result = part
            .result
            .as_ref()
            .map(|a| a.to_string().blue().bold())
            .unwrap_or_else(|| "unsolved".bright_white().bold());
        println!(
            " {mark} {} {result}",
            format!("Part {}:", part.part).purple()
        );
    }

    /// Prints a real-input part line with performance and diagnostics.
    fn print_real_part(part: &PartResult) {
        let mark = status_mark(part.status);
        let perf = format_performance(part.time_ms, part.memory_mb);
        let result = part
            .result
            .as_ref()
            .map(|a| a.to_string().bright_green().bold())
            .unwrap_or_else(|| "unsolved".bright_white().bold());
        // `"  [V] Part 1: "` is the same prefix width as `"      Load  : "`.
        println!(
            "  {mark} {} {perf} -> {result}",
            format!("Part {}:", part.part).purple()
        );

        if part.status == Status::Failed {
            if let Some(expected) = &part.expected {
                println!(
                    "         {}",
                    format!("expected: {expected}").yellow().bold()
                );
            }
        }

        if part.status == Status::Error {
            if let Some(err) = &part.error {
                let msg = match err {
                    SolError::Timeout { ms } => format!("Timeout after {ms}ms"),
                    SolError::Runtime { message } => message.clone(),
                };
                println!("         {}", format!("error: {msg}").red().bold());
            }
        }
    }
}
