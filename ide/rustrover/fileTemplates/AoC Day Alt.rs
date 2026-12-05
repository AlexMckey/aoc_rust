//! Day ${DAY} — ${TITLE} (alt `"${ALT}"`).

use mckey_lib::prelude::*;

/// ${YEAR} day ${DAY} alternative (`${ALT}`).
pub struct ${NAME};

#[test]
fn run() {
    mckey_lib::run::<${NAME}>();
}

impl Solution for ${NAME} {
    type Parsed = ();

    const META: DayMeta = DayMeta {
        year: ${YEAR},
        day: ${DAY},
        title: "${TITLE}",
        alt: Some("${ALT}"),
    };

    const EXPECTED: Expected = Expected::NONE;

    fn samples() -> Vec<SampleTest> {
        vec![]
    }

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        let _ = data;
        None
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        let _ = data;
        None
    }
}

impl AutoParse for ${NAME} {}
