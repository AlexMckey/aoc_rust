//! Result types for tests, parts, and full day runs.

use super::day::DayMeta;
use super::measure::Measurement;
use super::status::{SolError, Status};
use std::fmt;

/// Puzzle answer value used for comparison and display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Signed 64-bit answer.
    I64(i64),
    /// Unsigned 64-bit answer.
    U64(u64),
    /// Free-form text answer.
    Text(String),
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Answer::I64(v) => write!(f, "{v}"),
            Answer::U64(v) => write!(f, "{v}"),
            Answer::Text(v) => write!(f, "{v}"),
        }
    }
}

impl From<i32> for Answer {
    fn from(v: i32) -> Self {
        Answer::I64(i64::from(v))
    }
}

impl From<i64> for Answer {
    fn from(v: i64) -> Self {
        Answer::I64(v)
    }
}

impl From<u32> for Answer {
    fn from(v: u32) -> Self {
        Answer::U64(u64::from(v))
    }
}

impl From<u64> for Answer {
    fn from(v: u64) -> Self {
        Answer::U64(v)
    }
}

impl From<usize> for Answer {
    fn from(v: usize) -> Self {
        Answer::U64(v as u64)
    }
}

impl From<&str> for Answer {
    fn from(v: &str) -> Self {
        Answer::Text(v.to_string())
    }
}

impl From<String> for Answer {
    fn from(v: String) -> Self {
        Answer::Text(v)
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
    /// Creates a sample test with both expected parts.
    pub fn new(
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

/// Result of running a single part.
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
    /// Approximate allocated memory delta in megabytes.
    pub memory_mb: f64,
}

/// Result of running both parts on a sample test.
#[derive(Debug, Clone)]
pub struct TestRunResult {
    /// Original sample definition.
    pub test: SampleTest,
    /// Part 1 outcome.
    pub part1: PartResult,
    /// Part 2 outcome.
    pub part2: PartResult,
}

/// Full day run: samples + real input.
#[derive(Debug, Clone)]
pub struct RunResult {
    /// Day metadata (year/day/title/alt).
    pub day: DayMeta,
    /// Sample test outcomes.
    pub test_results: Vec<TestRunResult>,
    /// Real-input part outcomes (part1, part2).
    pub real_results: Vec<PartResult>,
    /// Measurement for loading the real input file.
    pub load_measurement: Measurement,
}
