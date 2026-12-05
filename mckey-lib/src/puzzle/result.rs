//! Result types for tests, parts, and full day runs.

use super::day::{DayMeta, PhaseResult, SolveOutcome};
use super::measure::Measurement;
use super::status::{SolError, Status};
use std::fmt;

/// Puzzle answer: canonical string form for comparison and display.
///
/// Numbers and strings convert via [`From`] / `.into()`, so `i64(11)` and
/// `u64(11)` compare equal. Use `Option<Answer>` in parts: `None` = unsolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer(String);

impl Answer {
    /// Returns the underlying answer text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<i32> for Answer {
    fn from(v: i32) -> Self {
        Answer(v.to_string())
    }
}

impl From<i64> for Answer {
    fn from(v: i64) -> Self {
        Answer(v.to_string())
    }
}

impl From<u32> for Answer {
    fn from(v: u32) -> Self {
        Answer(v.to_string())
    }
}

impl From<u64> for Answer {
    fn from(v: u64) -> Self {
        Answer(v.to_string())
    }
}

impl From<usize> for Answer {
    fn from(v: usize) -> Self {
        Answer(v.to_string())
    }
}

impl From<&str> for Answer {
    fn from(v: &str) -> Self {
        Answer(v.to_string())
    }
}

impl From<String> for Answer {
    fn from(v: String) -> Self {
        Answer(v)
    }
}

/// Convert a value into [`Answer`] / `Option<Answer>` for `part1` / `part2`.
///
/// Implemented for every type that has [`From`] / [`Into`] into [`Answer`]
/// (`i32`, `i64`, `u32`, `u64`, `usize`, `&str`, `String`, [`Answer`] itself).
///
/// ```
/// use mckey_lib::IntoAnswer;
///
/// assert_eq!(42_i64.to_answer(), mckey_lib::Answer::from(42));
/// assert_eq!(18_usize.answer(), Some(mckey_lib::Answer::from(18usize)));
/// ```
///
/// Day style (return type pins nothing extra — always `Answer`):
///
/// ```ignore
/// fn part1(data: &Self::Parsed) -> Option<Answer> {
///     data.iter().count().answer()
/// }
/// ```
pub trait IntoAnswer: Sized {
    /// Build an [`Answer`] (`self.into()`).
    fn to_answer(self) -> Answer;

    /// `Some(self.to_answer())` — typical `part1` / `part2` return.
    #[inline]
    fn answer(self) -> Option<Answer> {
        Some(self.to_answer())
    }
}

impl<T: Into<Answer>> IntoAnswer for T {
    #[inline]
    fn to_answer(self) -> Answer {
        self.into()
    }
}

#[cfg(test)]
mod answer_tests {
    use super::{Answer, IntoAnswer, SampleTest};

    #[test]
    fn numeric_forms_compare_equal() {
        assert_eq!(Answer::from(11_i64), Answer::from(11_u64));
        assert_eq!(Answer::from(11_i32), Answer::from(11_usize));
        assert_eq!(Answer::from(11_i64), Answer::from("11"));
    }

    #[test]
    fn sample_constructors_mirror_expected_style() {
        let both = SampleTest::both("b", "x", 18, 9);
        assert_eq!(both.expected_part1, Some(Answer::from(18)));
        assert_eq!(both.expected_part2, Some(Answer::from(9)));

        let opt = SampleTest::new("o", "x", Some(18), None::<i32>);
        assert_eq!(opt.expected_part1, Some(Answer::from(18)));
        assert!(opt.expected_part2.is_none());
    }

    #[test]
    fn into_answer_helpers() {
        assert_eq!(11_i64.to_answer(), Answer::from(11));
        assert_eq!(11_usize.answer(), Some(Answer::from(11usize)));
        assert_eq!(Answer::from(3).answer(), Some(Answer::from(3)));
        assert_eq!("hi".to_answer(), Answer::from("hi"));
    }
}

/// Expected answers for the real puzzle input.
#[derive(Debug, Clone, Default)]
pub struct ExpectedResult {
    /// Expected part 1 answer.
    pub part1: Option<Answer>,
    /// Expected part 2 answer.
    pub part2: Option<Answer>,
}

impl ExpectedResult {
    /// Creates expected answers for both parts.
    pub fn new(part1: impl Into<Answer>, part2: impl Into<Answer>) -> Self {
        Self {
            part1: Some(part1.into()),
            part2: Some(part2.into()),
        }
    }

    /// Creates expected answers with optional parts.
    pub fn optional(part1: Option<Answer>, part2: Option<Answer>) -> Self {
        Self { part1, part2 }
    }
}

/// Sample-input test case.
#[derive(Debug, Clone)]
pub struct SampleTest {
    /// Human-readable test name.
    pub name: String,
    /// Sample puzzle input.
    pub input: String,
    /// Expected part 1 result (if known).
    pub expected_part1: Option<Answer>,
    /// Expected part 2 result (if known).
    pub expected_part2: Option<Answer>,
}

impl SampleTest {
    /// Sample with independently optional expected parts (same idea as building [`Expected`] field-wise).
    ///
    /// `None` = do not verify that part. For a missing side use `None::<i32>` (type inference):
    ///
    /// ```ignore
    /// SampleTest::new("Official sample", SAMPLE, Some(18), None::<i32>)
    /// SampleTest::new("…", SAMPLE, Some(18), Some(9))
    /// ```
    ///
    /// When both answers are known, prefer [`both`](Self::both).
    pub fn new<A, B>(
        name: impl Into<String>,
        input: impl Into<String>,
        expected_part1: Option<A>,
        expected_part2: Option<B>,
    ) -> Self
    where
        A: Into<Answer>,
        B: Into<Answer>,
    {
        Self {
            name: name.into(),
            input: input.into(),
            expected_part1: expected_part1.map(Into::into),
            expected_part2: expected_part2.map(Into::into),
        }
    }

    /// Both expected parts known (values via [`Into<Answer>`] — no `.into()` at call site).
    ///
    /// ```ignore
    /// SampleTest::both("Official sample", SAMPLE, 18, 9)
    /// ```
    pub fn both(
        name: impl Into<String>,
        input: impl Into<String>,
        expected_part1: impl Into<Answer>,
        expected_part2: impl Into<Answer>,
    ) -> Self {
        Self {
            name: name.into(),
            input: input.into(),
            expected_part1: Some(expected_part1.into()),
            expected_part2: Some(expected_part2.into()),
        }
    }
}

/// Result of running a single part (with status vs expected).
#[derive(Debug, Clone)]
pub struct PartResult {
    /// Part number (1 or 2).
    pub part: u8,
    /// Computed answer, if any.
    pub result: Option<Answer>,
    /// Expected answer, if configured.
    pub expected: Option<Answer>,
    /// Verification status.
    pub status: Status,
    /// Error details when status is `Error`.
    pub error: Option<SolError>,
    /// Elapsed wall time in milliseconds.
    pub time_ms: u128,
    /// Peak live heap growth during the part, in megabytes.
    pub memory_mb: f64,
}

impl PartResult {
    /// Builds a part result from a phase outcome and expected answer.
    pub fn from_phase(part: u8, phase: &PhaseResult, expected: Option<Answer>) -> Self {
        let status = if phase.error.is_some() {
            Status::Error
        } else {
            match (&phase.result, &expected) {
                (None, _) => Status::Unsolved,
                (Some(_), None) => Status::Unknown,
                (Some(got), Some(exp)) if got == exp => Status::Verified,
                (Some(_), Some(_)) => Status::Failed,
            }
        };
        Self {
            part,
            result: phase.result.clone(),
            expected,
            status,
            error: phase.error.clone(),
            time_ms: phase.measurement.time_ms,
            memory_mb: phase.measurement.memory_mb,
        }
    }
}

/// Result of running both parts on a sample test.
#[derive(Debug, Clone)]
pub struct TestRunResult {
    /// Original sample definition.
    pub test: SampleTest,
    /// Parse phase for this sample.
    pub parse: PhaseResult,
    /// Part 1 outcome.
    pub part1: PartResult,
    /// Part 2 outcome.
    pub part2: PartResult,
}

/// Full day run: optional samples + real input.
#[derive(Debug, Clone)]
pub struct RunResult {
    /// Day metadata (year/day/title/alt); title may be empty (resolve via [`DayMeta::resolved_title`]).
    pub day: DayMeta,
    /// Sample test outcomes (empty for year-summary runs).
    pub test_results: Vec<TestRunResult>,
    /// Real-input solve (parse + parts), when input loaded.
    pub real_solve: Option<SolveOutcome>,
    /// Real-input part outcomes with expected comparison.
    pub real_results: Vec<PartResult>,
    /// Measurement for loading the real input file.
    pub load_measurement: Measurement,
    /// Load error message, if any.
    pub load_error: Option<String>,
}

impl RunResult {
    /// Total solution wall time on real input (parse + parts), if solved.
    pub fn real_total_time_ms(&self) -> u128 {
        self.real_solve
            .as_ref()
            .map(SolveOutcome::total_time_ms)
            .unwrap_or(0)
    }

    /// Peak memory across real parse/parts (MB).
    pub fn real_total_memory_mb(&self) -> f64 {
        self.real_solve
            .as_ref()
            .map(SolveOutcome::total_memory_mb)
            .unwrap_or(0.0)
    }
}
