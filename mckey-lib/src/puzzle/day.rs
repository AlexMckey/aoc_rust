//! Solution trait, day metadata, type-erased registration, and IDE runners.

use super::measure::Measurement;
use super::result::{Answer, ExpectedResult, SampleTest};
use super::status::SolError;
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Const-friendly passport for a day solution (`Solution::META`).
///
/// - `title`: empty string → display as `"Year YYYY Day DD"` (with alt suffix if set).
/// - `alt`: `None` for the primary solution; `Some("filter")` for alternatives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DayMeta {
    /// Advent of Code year.
    pub year: u32,
    /// Day number (1..=25).
    pub day: u32,
    /// Short puzzle title, or `""` for the default label.
    pub title: &'static str,
    /// Optional alternative solution label (e.g. `"filter"`).
    pub alt: Option<&'static str>,
}

impl DayMeta {
    /// Human-readable title (resolves empty `title` to the default format).
    pub fn resolved_title(&self) -> String {
        if self.title.is_empty() {
            match self.alt {
                Some(a) => format!("Year {} Day {:02} ({a})", self.year, self.day),
                None => format!("Year {} Day {:02}", self.year, self.day),
            }
        } else {
            self.title.to_string()
        }
    }

    /// Sort key: day, then primary (no alt) before alts, then alt name.
    pub fn sort_key(&self) -> (u32, u8, &str) {
        match self.alt {
            None => (self.day, 0, ""),
            Some(a) => (self.day, 1, a),
        }
    }

    /// Label like `2024/day01` or `2024/day02(filter)`.
    pub fn label(&self) -> String {
        match self.alt {
            Some(alt) => format!("{}/day{:02}({alt})", self.year, self.day),
            None => format!("{}/day{:02}", self.year, self.day),
        }
    }
}

/// Const-friendly expected answers for the real input (`Solution::EXPECTED`).
///
/// Use [`Expected::NONE`] while unsolved; set `Some(n)` after you know the answer.
/// Numeric answers are `i64`. A text answer (coordinates, a short string) overrides
/// the number for that part via [`Expected::text`] and [`Expected::part2_text`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Expected {
    /// Expected part 1 answer (`None` = not set).
    pub part1: Option<i64>,
    /// Expected part 2 answer (`None` = not set).
    pub part2: Option<i64>,
    /// Text form of part 1. When set, replaces [`part1`](Self::part1).
    pub part1_text: Option<&'static str>,
    /// Text form of part 2. When set, replaces [`part2`](Self::part2).
    pub part2_text: Option<&'static str>,
}

impl Expected {
    /// Both parts unset.
    pub const NONE: Self = Self {
        part1: None,
        part2: None,
        part1_text: None,
        part2_text: None,
    };

    /// Both parts known as numbers.
    pub const fn both(part1: i64, part2: i64) -> Self {
        Self {
            part1: Some(part1),
            part2: Some(part2),
            part1_text: None,
            part2_text: None,
        }
    }

    /// Both parts known as text (`"10364,15127"`, `"dceacbed"`).
    pub const fn text(part1: &'static str, part2: &'static str) -> Self {
        Self {
            part1: None,
            part2: None,
            part1_text: Some(part1),
            part2_text: Some(part2),
        }
    }

    /// Part 1 is a number, part 2 is text (`"31,40"`).
    pub const fn part2_text(part1: i64, part2: &'static str) -> Self {
        Self {
            part1: Some(part1),
            part2: None,
            part1_text: None,
            part2_text: Some(part2),
        }
    }

    /// Converts to runtime [`ExpectedResult`] for comparisons.
    pub fn to_result(self) -> ExpectedResult {
        ExpectedResult {
            part1: Self::answer(self.part1_text, self.part1),
            part2: Self::answer(self.part2_text, self.part2),
        }
    }

    fn answer(text: Option<&str>, number: Option<i64>) -> Option<Answer> {
        text.map(Answer::from).or_else(|| number.map(Answer::from))
    }
}

/// Author-facing contract for a single solution.
///
/// Register with [`entry`] in the year module; implement this trait in the day file.
/// IDE entrypoints (source-level `#[test]` for gutter ▶):
/// ```ignore
/// mckey_lib::run_samples::<Day01>(); // (1) samples only
/// mckey_lib::run_real::<Day01>();    // (2) real only
/// mckey_lib::run::<Day01>();         // (3) samples + real
/// ```
///
/// # Parsing
///
/// | Case | What you write |
/// |------|----------------|
/// | Shape is [`crate::parse::Parse`] (`Lines`, `CharGrid`, `#[derive(Parse)]`, …) | `impl Solution` + empty **`impl AutoParse for DayNN {}`** — no `parse` body |
/// | Exotic (regex, fuzzy) | `impl Solution` + short **`impl SolutionParse for DayNN { fn parse … }`** — no newtype |
pub trait Solution: Sized + Send + Sync + 'static {
    /// Owned parse result shared by both parts (any type — no `Parse` bound).
    type Parsed;

    /// Year / day / title / alt (struct fields, const).
    const META: DayMeta;

    /// Solves part 1 from parsed data. `None` = unsolved.
    fn part1(data: &Self::Parsed) -> Option<Answer>;

    /// Solves part 2 from parsed data. `None` = unsolved.
    fn part2(data: &Self::Parsed) -> Option<Answer>;

    /// Known real-input answers (`Expected::NONE` while unsolved).
    const EXPECTED: Expected = Expected::NONE;

    /// Sample inputs for unit checks via [`run_samples`].
    fn samples() -> Vec<SampleTest> {
        Vec::new()
    }
}

/// Opt-in: use default parse via [`crate::parse::Parse`] on [`Solution::Parsed`].
///
/// Empty impl is enough (no method body):
/// ```ignore
/// impl AutoParse for Day01 {}
/// ```
///
/// Do **not** implement this for days with a manual [`SolutionParse`].
pub trait AutoParse: Solution {}

/// How a day turns raw input into [`Solution::Parsed`].
///
/// - **Automatic:** implement [`AutoParse`] (`Parsed: Parse`) → blanket below.
/// - **Manual:** implement this trait yourself (regex / hand / aoc-parse).
pub trait SolutionParse: Solution {
    /// Parses puzzle input once per run.
    fn parse(input: &str) -> Self::Parsed;
}

impl<S> SolutionParse for S
where
    S: AutoParse,
    S::Parsed: crate::parse::Parse,
{
    fn parse(input: &str) -> Self::Parsed {
        crate::parse::parse(input)
    }
}

/// Outcome of one instrumented phase (parse / part1 / part2).
#[derive(Debug, Clone)]
pub struct PhaseResult {
    /// Computed answer (parts only; parse leaves this `None`).
    pub result: Option<Answer>,
    /// Wall time and peak heap for this phase.
    pub measurement: Measurement,
    /// Set when the phase panicked.
    pub error: Option<SolError>,
}

/// Full instrumented solve: parse once, then both parts.
#[derive(Debug, Clone)]
pub struct SolveOutcome {
    /// Parse phase (timing / error; `result` unused).
    pub parse: PhaseResult,
    /// Part 1 outcome.
    pub part1: PhaseResult,
    /// Part 2 outcome.
    pub part2: PhaseResult,
}

impl SolveOutcome {
    /// Sum of parse + part1 + part2 wall times.
    pub fn total_time_ms(&self) -> u128 {
        self.parse.measurement.time_ms
            + self.part1.measurement.time_ms
            + self.part2.measurement.time_ms
    }

    /// Max peak-heap among the three phases (MB).
    pub fn total_memory_mb(&self) -> f64 {
        self.parse
            .measurement
            .memory_mb
            .max(self.part1.measurement.memory_mb)
            .max(self.part2.measurement.memory_mb)
    }
}

/// Builds [`ExpectedResult`] from optional values (independent part types).
pub fn expect_pair<A, B>(part1: Option<A>, part2: Option<B>) -> ExpectedResult
where
    A: Into<Answer>,
    B: Into<Answer>,
{
    ExpectedResult {
        part1: part1.map(Into::into),
        part2: part2.map(Into::into),
    }
}

/// Runs `S::parse` once, then `part1` / `part2`, each under measure + panic isolation.
pub fn run_solution<S: SolutionParse>(input: &str) -> SolveOutcome {
    let (parsed, parse_phase) = {
        let (outcome, measurement) =
            super::measure::measure(|| catch_unwind(AssertUnwindSafe(|| S::parse(input))));
        match outcome {
            Ok(data) => (
                Some(data),
                PhaseResult {
                    result: None,
                    measurement,
                    error: None,
                },
            ),
            Err(payload) => (
                None,
                PhaseResult {
                    result: None,
                    measurement,
                    error: Some(SolError::Runtime {
                        message: panic_message(payload),
                    }),
                },
            ),
        }
    };

    let Some(data) = parsed else {
        let failed = PhaseResult {
            result: None,
            measurement: Measurement::default(),
            error: parse_phase.error.clone(),
        };
        return SolveOutcome {
            parse: parse_phase,
            part1: failed.clone(),
            part2: failed,
        };
    };

    let part1 = run_part_phase(|| S::part1(&data));
    let part2 = run_part_phase(|| S::part2(&data));

    SolveOutcome {
        parse: parse_phase,
        part1,
        part2,
    }
}

fn run_part_phase(f: impl FnOnce() -> Option<Answer>) -> PhaseResult {
    let (outcome, measurement) = super::measure::measure(|| catch_unwind(AssertUnwindSafe(f)));
    match outcome {
        Ok(result) => PhaseResult {
            result,
            measurement,
            error: None,
        },
        Err(payload) => PhaseResult {
            result: None,
            measurement,
            error: Some(SolError::Runtime {
                message: panic_message(payload),
            }),
        },
    }
}

/// Type-erased entry for one registered solution (year list / CLI).
pub struct DayRegistration {
    pub meta: DayMeta,
    pub expected: ExpectedResult,
    pub samples: fn() -> Vec<SampleTest>,
    pub solve: fn(&str) -> SolveOutcome,
}

impl DayRegistration {
    /// Resolved display title.
    pub fn title(&self) -> String {
        self.meta.resolved_title()
    }

    /// Sort key: day, then primary before alts, then alt name.
    pub fn sort_key(&self) -> (u32, u8, &str) {
        self.meta.sort_key()
    }
}

/// Builds a type-erased registration from a [`Solution`] (+ [`SolutionParse`]) type.
pub fn entry<S: SolutionParse>() -> DayRegistration {
    DayRegistration {
        meta: S::META,
        expected: S::EXPECTED.to_result(),
        samples: S::samples,
        solve: run_solution::<S>,
    }
}

/// Filters and sorts registrations for `year`.
pub fn for_year(regs: &[DayRegistration], year: u32) -> Vec<&DayRegistration> {
    let mut days: Vec<&DayRegistration> = regs.iter().filter(|r| r.meta.year == year).collect();
    days.sort_by_key(|r| r.sort_key());
    debug_assert_unique(&days);
    days
}

/// Filters registrations for one calendar day (all alts), sorted.
pub fn for_day(regs: &[DayRegistration], year: u32, day: u32) -> Vec<&DayRegistration> {
    for_year(regs, year)
        .into_iter()
        .filter(|r| r.meta.day == day)
        .collect()
}

/// Distinct years present in `regs`, sorted.
pub fn registered_years(regs: &[DayRegistration]) -> Vec<u32> {
    let mut years: Vec<u32> = regs.iter().map(|r| r.meta.year).collect();
    years.sort_unstable();
    years.dedup();
    years
}

fn debug_assert_unique(days: &[&DayRegistration]) {
    debug_assert!(
        {
            let mut keys: Vec<_> = days
                .iter()
                .map(|r| (r.meta.year, r.meta.day, r.meta.alt))
                .collect();
            let n = keys.len();
            keys.sort_unstable();
            keys.dedup();
            keys.len() == n
        },
        "duplicate (year, day, alt) in day registrations"
    );
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown panic".to_string()
    }
}

/// **(1) Samples only** — assert every [`Solution::samples`] case (no real input, no report).
///
/// Panic with a clear label on mismatch. Use when you only want sample checks.
///
/// ```ignore
/// #[test]
/// fn samples() {
///     mckey_lib::run_samples::<Day01>();
/// }
/// ```
pub fn run_samples<S: SolutionParse>() {
    let label = S::META.label();
    for test in S::samples() {
        let solve = run_solution::<S>(&test.input);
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

/// **(2) Real input only** — load puzzle file, solve, print report (no samples).
///
/// ```ignore
/// #[test]
/// fn real() {
///     mckey_lib::run_real::<Day01>();
/// }
/// ```
pub fn run_real<S: SolutionParse>() {
    let reg = entry::<S>();
    let runner = super::runner::DayRunner::new();
    let result = runner.run_real_only(&reg);
    super::output::OutputFormatter::print_day_result(&result);
}

/// **(3) Samples + real** — assert samples, then print full report (samples display + real).
///
/// ```ignore
/// #[test]
/// fn run() {
///     mckey_lib::run::<Day01>();
/// }
/// ```
pub fn run<S: SolutionParse>() {
    run_samples::<S>();
    let reg = entry::<S>();
    super::runner::DayRunner::new().run_and_print(&reg);
}
