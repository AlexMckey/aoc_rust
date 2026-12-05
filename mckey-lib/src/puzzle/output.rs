//! Pretty-printed day and year run output (layout only).
//!
//! Metric strings, padding, and status marks live in [`super::formatting`].

use super::formatting::{
    format_memory, format_performance, format_time, pad_center, pad_right, status_mark,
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
        let alt = day.alt.map(|a| format!(" {a}")).unwrap_or_default();
        let title = day.resolved_title();

        println!(
            "{}{}{}{}{}{}{}",
            "Year ".cyan(),
            day.year.to_string().blue().bold(),
            " Day ".cyan(),
            format!("{:02}", day.day).blue().bold(),
            alt.green(),
            " : ".cyan(),
            title.blue().bold()
        );

        for test in &result.test_results {
            println!("=== TEST: {} ===", test.test.name.yellow().bold());
            Self::print_phase_line("Parse ", &test.parse.measurement, None, None);
            Self::print_part(&test.part1, PartStyle::Sample);
            Self::print_part(&test.part2, PartStyle::Sample);
        }

        println!("{}", "=== Running on Real Data ===".white());

        // Indent matches `" " + "[V]" + " "` so the performance `[` lines up with parts.
        println!(
            "     {} {}",
            "Load  :".purple(),
            format_performance(
                result.load_measurement.time_ms,
                result.load_measurement.memory_mb
            )
        );

        if let Some(msg) = &result.load_error {
            println!(
                " {mark} {label} {msg}",
                mark = status_mark(Status::Error),
                label = "Error :".purple(),
                msg = msg.red().bold()
            );
            return;
        }

        if let Some(solve) = &result.real_solve {
            Self::print_phase_line(
                "Parse ",
                &solve.parse.measurement,
                None,
                solve.parse.error.as_ref(),
            );
            for part in &result.real_results {
                Self::print_part(part, PartStyle::Real);
            }
            println!(
                "     {} {}",
                "Total :".purple(),
                format_performance(solve.total_time_ms(), solve.total_memory_mb())
            );
        }
    }

    /// Prints a year summary table for multiple day runs (real input only).
    pub fn print_year_summary(year: u32, results: &[RunResult]) {
        let total_solutions = results.len();

        println!(
            "\n{}",
            format!("*** Advent of Code {year} - Real data runs ***")
                .cyan()
                .bold()
        );
        println!(
            "{}{}",
            "Solutions : ".white(),
            total_solutions.to_string().blue().bold()
        );
        println!();

        // Column widths = max visible chars (pad_* truncates with `…` if longer).
        let widths = [3usize, 6, 20, 7, 10, 12, 12, 8];
        let headers = [
            "Day", "Alt", "Title", "Correct", "Total", "Part1", "Part2", "Mem",
        ];
        let header_cells: Vec<String> = headers
            .iter()
            .zip(widths)
            .map(|(h, w)| pad_center(h, w))
            .collect();
        println!("| {} |", header_cells.join(" | "));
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
            let all_correct = !result.real_results.is_empty()
                && result
                    .real_results
                    .iter()
                    .all(|p| p.status == Status::Verified);
            let total_time = result.real_total_time_ms();
            let total_mem = result.real_total_memory_mb();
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
            let alt = day.alt.unwrap_or("");
            let title = day.resolved_title();

            // Truncation is inside pad_*; color after plain answers so SGR stays intact.
            let cells = [
                pad_center(&format!("{:02}", day.day), widths[0]),
                pad_center(alt, widths[1]),
                pad_right(&title, widths[2]),
                pad_center(&correct, widths[3]),
                pad_center(&format_time(total_time), widths[4]),
                pad_center(&part1.green().bold(), widths[5]),
                pad_center(&part2.green().bold(), widths[6]),
                pad_center(&format_memory(total_mem), widths[7]),
            ];
            println!("| {} |", cells.join(" | "));
        }
    }

    fn print_phase_line(
        label: &str,
        measurement: &super::measure::Measurement,
        answer: Option<&str>,
        error: Option<&SolError>,
    ) {
        let mark = if error.is_some() {
            status_mark(Status::Error)
        } else {
            "   ".to_string()
        };
        let perf = format_performance(measurement.time_ms, measurement.memory_mb);
        if let Some(err) = error {
            println!(
                " {mark} {} {perf} -> {}",
                format!("{label}:").purple(),
                format!("error: {}", format_sol_error(err)).red().bold()
            );
        } else if let Some(ans) = answer {
            println!(
                " {mark} {} {perf} -> {}",
                format!("{label}:").purple(),
                ans.bright_green().bold()
            );
        } else {
            println!(" {mark} {} {perf}", format!("{label}:").purple());
        }
    }

    /// Prints one part line (sample or real). Real style adds expected/error footnotes.
    fn print_part(part: &PartResult, style: PartStyle) {
        let mark = status_mark(part.status);
        let perf = format_performance(part.time_ms, part.memory_mb);
        let result = part
            .result
            .as_ref()
            .map(|a| match style {
                PartStyle::Sample => a.to_string().blue().bold(),
                PartStyle::Real => a.to_string().bright_green().bold(),
            })
            .unwrap_or_else(|| "unsolved".bright_white().bold());
        println!(
            " {mark} {} {perf} -> {result}",
            format!("Part {}:", part.part).purple()
        );

        if style != PartStyle::Real {
            return;
        }

        if part.status == Status::Failed {
            if let Some(expected) = &part.expected {
                println!(
                    "        {}",
                    format!("expected: {expected}").yellow().bold()
                );
            }
        }

        if part.status == Status::Error {
            if let Some(err) = &part.error {
                println!(
                    "        {}",
                    format!("error: {}", format_sol_error(err)).red().bold()
                );
            }
        }
    }
}

/// Sample vs real answer coloring / diagnostics.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PartStyle {
    Sample,
    Real,
}

fn format_sol_error(err: &SolError) -> String {
    match err {
        SolError::Timeout { ms } => format!("Timeout after {ms}ms"),
        SolError::Runtime { message } => message.clone(),
    }
}
