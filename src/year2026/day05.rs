//! Day 05 — Rhythmic Factory.

use mckey_lib::prelude::*;
use std::collections::{HashSet, VecDeque};

/// 2026 day 5 solution.
pub struct Day05;

#[test]
fn run() {
    mckey_lib::run::<Day05>();
}

/// One key from the factory keypad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Parse)]
pub enum Key {
    #[format("[*{d}]")]
    Mul { d: i32 },
    #[format("[/{d}]")]
    Div { d: i32 },
    #[format("[{from}->{to}]")]
    Rep { from: char, to: char },
    #[format("[oct]")]
    Oct,
    #[format("[bksp]")]
    Bksp,
    #[format("[{d}]")]
    Dig { d: i32 },
}

impl Key {
    /// Apply this key to `v`. Division is truncating, as in the Scala `Int` ops.
    fn apply(self, v: i32) -> i32 {
        match self {
            Key::Dig { d } => {
                if v == 0 {
                    d
                } else {
                    v * 10 + d
                }
            }
            Key::Mul { d } => v * d,
            Key::Div { d } => v / d,
            Key::Rep { from, to } => v
                .to_string()
                .replace(from, &to.to_string())
                .parse()
                .expect("replaced digits"),
            Key::Oct => format!("{v:o}").parse().expect("octal digits"),
            Key::Bksp => {
                if v >= 10 {
                    v / 10
                } else {
                    0
                }
            }
        }
    }
}

impl Solution for Day05 {
    type Parsed = Vec<Key>;

    const META: DayMeta = DayMeta {
        year: 2026,
        day: 5,
        title: "Rhythmic Factory",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        Self::triples(data).answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        Self::reachable(data).answer()
    }

    const EXPECTED: Expected = Expected::both(21_813, 41_811_222);

    fn samples() -> Vec<SampleTest> {
        vec![SampleTest::both(
            "Test1",
            "[9] [*9] [/2] [1->9] [oct] [bksp]",
            4268,
            35_332_647,
        )]
    }
}

impl AutoParse for Day05 {}

impl Day05 {
    /// Sum of distinct values of every 3-key program started from 0.
    fn triples(keys: &[Key]) -> i64 {
        let mut nums = HashSet::new();
        for &a in keys {
            for &b in keys {
                for &c in keys {
                    nums.insert(c.apply(b.apply(a.apply(0))));
                }
            }
        }
        nums.into_iter().map(i64::from).sum()
    }

    /// Sum of values `<= 9999` reachable from 0 by any sequence of keys.
    fn reachable(keys: &[Key]) -> i64 {
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([0]);
        while let Some(v) = queue.pop_front() {
            for &key in keys {
                let n = key.apply(v);
                if n <= 9999 && seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        seen.into_iter().map(i64::from).sum()
    }
}
