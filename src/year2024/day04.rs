//! Day 4 — Ceres Search.

use mckey_lib::prelude::*;

pub struct Day04;

#[test]
fn run() {
    //mckey_lib::run_samples::<Day04>(); // ONLY TEST ASSERT
    //mckey_lib::run_real::<Day04>(); // ONLY REAL DATA
    mckey_lib::run::<Day04>(); // TEST SAMPLES AND REAL DATA
}

impl Solution for Day04 {
    type Parsed = CharGrid;

    const META: DayMeta = DayMeta {
        year: 2024,
        day: 4,
        title: "Ceres Search",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        data.find_all(|c| *c == 'X')
            .map(|p| {
                Dir::ALL8
                    .iter()
                    .filter(|d| is_word(data, p, **d, "XMAS"))
                    .count()
            })
            .sum::<usize>()
            .answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        data.find_all(|c| *c == 'A')
            .filter(|p| is_xmas_center(data, *p))
            .count()
            .answer()
    }

    const EXPECTED: Expected = Expected::both(2549, 2003);

    fn samples() -> Vec<SampleTest> {
        vec![SampleTest::both("Official sample", SAMPLE, 18, 9)]
    }
}

impl AutoParse for Day04 {}

// fn is_word(g: &CharGrid, start: Pos, dir: Dir, word: &str) -> bool {
//     word.chars().enumerate().all(|(i, c)| {
//         let p = start + dir.offset() * (i as i32);
//         g.get(p) == Some(&c)
//     })
// }
fn is_word(g: &CharGrid, start: Pos, dir: Dir, word: &str) -> bool {
    g.ray(start, dir)
        .map(|(_, c)| *c)
        .take(word.len())
        .eq(word.chars())
}

fn is_xmas_center(grid: &CharGrid, center: Pos) -> bool {
    Dir::DIAG
        .iter()
        .filter(|d| {
            grid.get(center + d.offset()) == Some(&'M')
                && grid.get(center + d.flip().offset()) == Some(&'S')
        })
        .count()
        == 2
}

const SAMPLE: &str = "\
MMMSXXMASM
MSAMXMSMSA
AMXSXMAAMM
MSAMASMSMX
XMASAMXAMM
XXAMMXXAMA
SMSMSASXSS
SAXAMASAAA
MAMMMXMMMM
MXMXAXMASX";

//Year 2024 Day 04 : Ceres Search
// === TEST: Official sample ===
//      Parse : [  <1ms |    1KB ]
//  [V] Part 1: [  <1ms |    0KB ] -> 18
//  [V] Part 2: [  <1ms |    0KB ] -> 9
// === Running on Real Data ===
//      Load  : [  <1ms |   77KB ]
//      Parse : [  <1ms |  147KB ]
//  [V] Part 1: [   8ms |    0KB ] -> 2549
//  [V] Part 2: [   2ms |    0KB ] -> 2003
//      Total : [  10ms |  147KB ]
