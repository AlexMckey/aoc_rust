//! Day 6 — Guard Gallivant.

use mckey_lib::prelude::*;

pub struct Day06;

#[test]
fn run() {
    //mckey_lib::run_samples::<Day06>(); // ONLY TEST ASSERT
    //mckey_lib::run_real::<Day06>(); // ONLY REAL DATA
    mckey_lib::run::<Day06>(); // TEST SAMPLES AND REAL DATA
}

impl Solution for Day06 {
    type Parsed = CharGrid;

    const META: DayMeta = DayMeta {
        year: 2024,
        day: 6,
        title: "Guard Gallivant",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        let _ = data;
        //res1.answer()
        None
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        let _ = data;
        //res2.answer()
        None
    }

    const EXPECTED: Expected = Expected::both(4580, 1480);

    fn samples() -> Vec<SampleTest> {
        vec![SampleTest::both("Sample", SAMPLE, 41, 6)]
    }
}

impl AutoParse for Day06 {}

const SAMPLE: &str = "\
....#.....
.........#
..........
..#.......
.......#..
..........
.#..^.....
........#.
#.........
......#...
";
