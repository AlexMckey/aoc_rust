//! Day solution trait and metadata.

use super::result::{Answer, ExpectedResult, SampleTest};

/// Static metadata describing a puzzle day solution.
#[derive(Debug, Clone)]
pub struct DayMeta {
    /// Advent of Code year.
    pub year: u32,
    /// Day number (1..=25).
    pub day: u32,
    /// Short puzzle title.
    pub title: String,
    /// Optional alternative solution label (e.g. `"alt"`).
    pub alt: Option<String>,
}

impl DayMeta {
    /// Creates day metadata without an alternative label.
    pub fn new(year: u32, day: u32, title: impl Into<String>) -> Self {
        Self {
            year,
            day,
            title: title.into(),
            alt: None,
        }
    }

    /// Creates day metadata with an alternative solution label.
    pub fn with_alt(year: u32, day: u32, title: impl Into<String>, alt: impl Into<String>) -> Self {
        Self {
            year,
            day,
            title: title.into(),
            alt: Some(alt.into()),
        }
    }
}

/// Contract implemented by each puzzle solution.
pub trait Day: Send + Sync {
    /// Returns static day metadata.
    fn meta(&self) -> DayMeta;

    /// Known answers for the real input (optional).
    fn expected(&self) -> ExpectedResult {
        ExpectedResult::default()
    }

    /// Sample-input tests (optional).
    fn tests(&self) -> Vec<SampleTest> {
        Vec::new()
    }

    /// Solves part 1. Return `None` while unsolved.
    fn part1(&self, input: &str) -> Option<Answer>;

    /// Solves part 2. Return `None` while unsolved.
    fn part2(&self, input: &str) -> Option<Answer>;
}
