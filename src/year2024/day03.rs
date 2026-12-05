//! Day 3 — Mull It Over.
//!
//! Corrupted memory: keep only valid `mul(X,Y)`, plus `do()` / `don't()` for part 2.

use mckey_lib::parse::{Parse, extract};
use mckey_lib::prelude::*;
use regex::Regex;
use std::sync::LazyLock;

/// 2024 day 3 solution.
pub struct Day03;

#[test]
fn run() {
    mckey_lib::run::<Day03>();
}

/// Tokens from the corrupted program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Parse)]
pub enum Instruction {
    #[format("mul({0},{1})")]
    Mul(u64, u64),
    #[format("don't()")]
    Disable,
    #[format("do()")]
    Enable,
}

impl Instruction {
    fn product(&self) -> Option<u64> {
        match *self {
            Instruction::Mul(a, b) => Some(a * b),
            Instruction::Enable | Instruction::Disable => None,
        }
    }
}

impl Solution for Day03 {
    type Parsed = Vec<Instruction>;

    const META: DayMeta = DayMeta {
        year: 2024,
        day: 3,
        title: "Mull It Over",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        data.iter()
            .filter_map(Instruction::product)
            .sum::<u64>()
            .answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        let (total, _) = data
            .iter()
            .fold((0_u64, true), |(acc, on), instr| match instr {
                Instruction::Mul(a, b) if on => (acc + a * b, on),
                Instruction::Enable => (acc, true),
                Instruction::Disable => (acc, false),
                Instruction::Mul(_, _) => (acc, on),
            });
        total.answer()
    }

    const EXPECTED: Expected = Expected::both(170_778_545, 82_868_252);

    fn samples() -> Vec<SampleTest> {
        vec![
            SampleTest::both(
                "Sample",
                "xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))",
                161_u64,
                161_u64,
            ),
            SampleTest::both(
                "Sample with switches",
                "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))",
                161_u64,
                48_u64,
            ),
        ]
    }
}

impl SolutionParse for Day03 {
    fn parse(input: &str) -> Self::Parsed {
        static RE: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"mul\(\d+,\d+\)|don't\(\)|do\(\)").expect("day03 regex"));
        extract::<Instruction>(&RE)
            .parse(input)
            .unwrap_or_else(|e| panic!("parse failed: {e}"))
    }
}
