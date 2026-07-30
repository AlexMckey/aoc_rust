//! Day and year runners.

use super::day::Day;
use super::loader::FileLoader;
use super::measure::measure;
use super::output::OutputFormatter;
use super::result::{Answer, PartResult, RunResult, TestRunResult};
use super::status::{SolError, Status};
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Runs individual days and entire years.
pub struct DayRunner {
    loader: FileLoader,
}

impl Default for DayRunner {
    fn default() -> Self {
        Self::new()
    }
}

impl DayRunner {
    /// Creates a runner with the default input loader.
    pub fn new() -> Self {
        Self {
            loader: FileLoader::new(),
        }
    }

    /// Creates a runner with a custom input loader.
    pub fn with_loader(loader: FileLoader) -> Self {
        Self { loader }
    }

    /// Runs a day (samples + real input) without printing.
    pub fn run(&self, day: &dyn Day) -> RunResult {
        let meta = day.meta();

        let (input_result, load_measurement) =
            measure(|| self.loader.load_input(meta.year, meta.day));

        let test_results = day
            .tests()
            .into_iter()
            .map(|test| {
                let part1 = Self::run_part(day, 1, &test.input, test.expected_part1.clone());
                let part2 = Self::run_part(day, 2, &test.input, test.expected_part2.clone());
                TestRunResult {
                    test,
                    part1,
                    part2,
                }
            })
            .collect();

        let real_results = match input_result {
            Ok(input) => {
                let expected = day.expected();
                vec![
                    Self::run_part(day, 1, &input, expected.part1),
                    Self::run_part(day, 2, &input, expected.part2),
                ]
            }
            Err(err) => vec![
                PartResult {
                    part: 1,
                    result: None,
                    expected: day.expected().part1,
                    status: Status::Error,
                    error: Some(SolError::Runtime {
                        message: err.to_string(),
                    }),
                    time_ms: 0,
                    memory_mb: 0.0,
                },
                PartResult {
                    part: 2,
                    result: None,
                    expected: day.expected().part2,
                    status: Status::Error,
                    error: Some(SolError::Runtime {
                        message: err.to_string(),
                    }),
                    time_ms: 0,
                    memory_mb: 0.0,
                },
            ],
        };

        RunResult {
            day: meta,
            test_results,
            real_results,
            load_measurement,
        }
    }

    /// Runs a day and prints the formatted report.
    pub fn run_and_print(&self, day: &dyn Day) -> RunResult {
        let result = self.run(day);
        OutputFormatter::print_day_result(&result);
        result
    }

    /// Runs one part with panic isolation and status checks.
    fn run_part(
        day: &dyn Day,
        part: u8,
        input: &str,
        expected: Option<Answer>,
    ) -> PartResult {
        let (outcome, measurement) = measure(|| {
            catch_unwind(AssertUnwindSafe(|| match part {
                1 => day.part1(input),
                2 => day.part2(input),
                _ => None,
            }))
        });

        match outcome {
            Ok(result) => {
                let status = match (&result, &expected) {
                    (None, _) => Status::Unsolved,
                    (Some(_), None) => Status::Verified,
                    (Some(got), Some(exp)) if got == exp => Status::Verified,
                    (Some(_), Some(_)) => Status::Failed,
                };
                PartResult {
                    part,
                    result,
                    expected,
                    status,
                    error: None,
                    time_ms: measurement.time_ms,
                    memory_mb: measurement.memory_mb,
                }
            }
            Err(payload) => {
                let message = panic_message(payload);
                PartResult {
                    part,
                    result: None,
                    expected,
                    status: Status::Error,
                    error: Some(SolError::Runtime { message }),
                    time_ms: measurement.time_ms,
                    memory_mb: measurement.memory_mb,
                }
            }
        }
    }
}

/// Runs all days for a year and prints the summary table.
pub fn run_year(year: u32, days: &[&dyn Day]) {
    let runner = DayRunner::new();
    let results: Vec<RunResult> = days.iter().map(|d| runner.run(*d)).collect();
    OutputFormatter::print_year_summary(year, &results);
}

/// Extracts a readable message from a panic payload.
fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown panic".to_string()
    }
}
