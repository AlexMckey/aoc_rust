//! Day 00 — Simple Sample.

use mckey_lib::prelude::*;

/// 2026 day 0 solution.
pub struct Day00;

#[test]
fn run() {
    mckey_lib::run::<Day00>();
}

impl Solution for Day00 {
    const META: DayMeta = DayMeta {
        year: 2026,
        day: 0,
        title: "Simple Sample",
        alt: None,
    };

    type Parsed = Vec<i64>;
    fn part1(data: &Self::Parsed) -> Option<Answer> {
        data.iter().sum::<i64>().answer()
    }
    fn part2(data: &Self::Parsed) -> Option<Answer> {
        data.iter().product::<i64>().answer()
    }

    const EXPECTED: Expected = Expected::both(120, 20_118_067_200_i64);

    fn samples() -> Vec<SampleTest> {
        vec![SampleTest::both(
            "Official sample",
            "1,2,3,4,5,6,7,8,9",
            45_i32,
            362_880_i64,
        )]
    }
}

impl AutoParse for Day00 {}

//Year 2026 Day 00 : Simple Sample
// === TEST: Official sample ===
//      Parse : [  <1ms |    0KB ]
//  [V] Part 1: [  <1ms |    0KB ] -> 45
//  [V] Part 2: [  <1ms |    0KB ] -> 362880
// === Running on Real Data ===
//      Load  : [  <1ms |    0KB ]
//      Parse : [  <1ms |    0KB ]
//  [V] Part 1: [  <1ms |    0KB ] -> 120
//  [V] Part 2: [  <1ms |    0KB ] -> 20118067200
//      Total : [  <1ms |    0KB ]
