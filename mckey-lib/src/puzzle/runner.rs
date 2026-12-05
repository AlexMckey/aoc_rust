//! Day and year runners.

use super::day::{DayRegistration, SolveOutcome};
use super::loader::FileLoader;
use super::measure::measure;
use super::output::OutputFormatter;
use super::result::{PartResult, RunResult, TestRunResult};
use super::status::{SolError, Status};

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

    /// Runs a day (samples for display + real input) without printing.
    pub fn run(&self, reg: &DayRegistration) -> RunResult {
        self.run_with_options(reg, true)
    }

    /// Runs only real input (no sample battery) — year summary.
    pub fn run_real_only(&self, reg: &DayRegistration) -> RunResult {
        self.run_with_options(reg, false)
    }

    /// Runs a day (samples for display + real) and prints the formatted report.
    ///
    /// Used by IDE [`super::day::run`] and CLI single-day mode.
    pub fn run_and_print(&self, reg: &DayRegistration) -> RunResult {
        let result = self.run(reg);
        OutputFormatter::print_day_result(&result);
        result
    }

    fn run_with_options(&self, reg: &DayRegistration, run_samples: bool) -> RunResult {
        let meta = reg.meta;

        let test_results = if run_samples {
            (reg.samples)()
                .into_iter()
                .map(|test| {
                    let solve = (reg.solve)(&test.input);
                    TestRunResult {
                        part1: PartResult::from_phase(1, &solve.part1, test.expected_part1.clone()),
                        part2: PartResult::from_phase(2, &solve.part2, test.expected_part2.clone()),
                        parse: solve.parse,
                        test,
                    }
                })
                .collect()
        } else {
            Vec::new()
        };

        let (input_result, load_measurement) =
            measure(|| self.loader.load_input(meta.year, meta.day));

        let (real_solve, real_results, load_error) = match input_result {
            Ok(input) => {
                let expected = reg.expected.clone();
                let solve = (reg.solve)(&input);
                let real_results = vec![
                    PartResult::from_phase(1, &solve.part1, expected.part1),
                    PartResult::from_phase(2, &solve.part2, expected.part2),
                ];
                (Some(solve), real_results, None)
            }
            Err(err) => {
                let message = err.to_string();
                let error = Some(SolError::Runtime {
                    message: message.clone(),
                });
                let failed = |part: u8| PartResult {
                    part,
                    result: None,
                    expected: None,
                    status: Status::Error,
                    error: error.clone(),
                    time_ms: 0,
                    memory_mb: 0.0,
                };
                (None, vec![failed(1), failed(2)], Some(message))
            }
        };

        RunResult {
            day: meta,
            test_results,
            real_solve,
            real_results,
            load_measurement,
            load_error,
        }
    }
}

/// Runs all given day registrations (real input only) and prints the year summary.
pub fn run_year(year: u32, regs: &[&DayRegistration]) {
    let runner = DayRunner::new();
    let results: Vec<RunResult> = regs.iter().map(|r| runner.run_real_only(r)).collect();
    OutputFormatter::print_year_summary(year, &results);
}

/// Asserts that every sample from the registration matches part1 / part2.
pub fn assert_registration_samples(reg: &DayRegistration) {
    let label = reg.meta.label();

    for test in (reg.samples)() {
        let solve: SolveOutcome = (reg.solve)(&test.input);
        if let Some(err) = &solve.parse.error {
            panic!("{label} sample \"{}\" parse error: {err:?}", test.name);
        }
        if let Some(expected) = &test.expected_part1 {
            assert_eq!(
                solve.part1.result.as_ref(),
                Some(expected),
                "{label} sample \"{}\" part1",
                test.name
            );
            assert!(
                solve.part1.error.is_none(),
                "{label} sample \"{}\" part1 error: {:?}",
                test.name,
                solve.part1.error
            );
        }
        if let Some(expected) = &test.expected_part2 {
            assert_eq!(
                solve.part2.result.as_ref(),
                Some(expected),
                "{label} sample \"{}\" part2",
                test.name
            );
            assert!(
                solve.part2.error.is_none(),
                "{label} sample \"{}\" part2 error: {:?}",
                test.name,
                solve.part2.error
            );
        }
    }
}
