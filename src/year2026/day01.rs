//! Day 01 — Dusty Shed.

use itertools::Itertools;
use mckey_lib::prelude::*;

/// 2026 day 1 solution.
pub struct Day01;

#[test]
fn run() {
    mckey_lib::run::<crate::year2026::day01::Day01>();
}

impl Solution for Day01 {
    type Parsed = Vec<i32>;

    const META: DayMeta = DayMeta {
        year: 2026,
        day: 1,
        title: "Dusty Shed",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        Self::part(data, true).answer()
    }
    fn part2(data: &Self::Parsed) -> Option<Answer> {
        Self::part(data, false).answer()
    }

    const EXPECTED: Expected = Expected::both(145_344_468, 11_290_448);

    fn samples() -> Vec<SampleTest> {
        vec![SampleTest::both(
            "Official sample",
            "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76",
            186_276,
            193_050,
        )]
    }
}

impl Day01 {
    /// Product of the three most or least frequent values.
    fn part(data: &[i32], most_frequent: bool) -> i32 {
        let mut ranked: Vec<_> = data.iter().copied().counts().into_iter().collect();
        ranked.sort_by(|&(_, a), &(_, b)| if most_frequent { b.cmp(&a) } else { a.cmp(&b) });
        ranked.into_iter().take(3).map(|(n, _)| n).product()
    }
}

impl AutoParse for Day01 {}

//Year 2026 Day 01 : Dusty Shed
// === TEST: Official sample ===
//      Parse : [  <1ms |    1KB ]
//  [V] Part 1: [  <1ms |    0KB ] -> 186276
//  [V] Part 2: [  <1ms |    0KB ] -> 193050
// === Running on Real Data ===
//      Load  : [  <1ms |   32KB ]
//      Parse : [  <1ms |   40KB ]
//  [V] Part 1: [  <1ms |   33KB ] -> 145344468
//  [V] Part 2: [  <1ms |   33KB ] -> 11290448
//      Total : [  <1ms |   40KB ]
