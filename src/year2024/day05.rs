//! Day 5 — Print Queue.

use mckey_lib::prelude::*;
use std::cmp::Ordering;
use std::collections::HashSet;

pub struct Day05;

#[test]
fn run() {
    mckey_lib::run::<Day05>();
}

/// `X|Y` ⇒ X раньше Y.
///
/// Tuple-struct ok: format uses `{0}|{1}` (named fields: `{before}|{after}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Parse)]
#[format("{0}|{1}")]
pub struct Rule(pub i32, pub i32);

#[derive(Debug, Parse)]
#[format("{rules:line}\n\n{prints:line}")]
pub struct Input {
    pub rules: HashSet<Rule>,
    pub prints: Vec<Vec<i32>>,
}

fn order_key(rules: &HashSet<Rule>) -> impl FnMut(&i32, &i32) -> Ordering + '_ {
    move |a, b| {
        if rules.contains(&Rule(*a, *b)) {
            Ordering::Less
        } else if rules.contains(&Rule(*b, *a)) {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    }
}

fn is_correct(pages: &[i32], rules: &HashSet<Rule>) -> bool {
    for (i, &a) in pages.iter().enumerate() {
        for &b in &pages[i + 1..] {
            if rules.contains(&Rule(b, a)) {
                return false;
            }
        }
    }
    true
}

fn middle(pages: &[i32]) -> i32 {
    pages[pages.len() / 2]
}

impl Solution for Day05 {
    type Parsed = Input;

    const META: DayMeta = DayMeta {
        year: 2024,
        day: 5,
        title: "Print Queue",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        data.prints
            .iter()
            .filter(|pages| is_correct(pages, &data.rules))
            .map(|pages| middle(pages))
            .sum::<i32>()
            .answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        data.prints
            .iter()
            .filter(|pages| !is_correct(pages, &data.rules))
            .map(|pages| {
                let mut ordered = pages.to_vec();
                ordered.sort_by(order_key(&data.rules));
                middle(&ordered)
            })
            .sum::<i32>()
            .answer()
    }

    const EXPECTED: Expected = Expected::both(6267, 5184);

    fn samples() -> Vec<SampleTest> {
        vec![SampleTest::both("Official sample", SAMPLE, 143, 123)]
    }
}

impl AutoParse for Day05 {}

const SAMPLE: &str = "\
47|53
97|13
97|61
97|47
75|29
61|13
75|53
29|13
97|29
53|29
61|53
97|53
61|29
47|13
75|47
97|75
47|61
75|61
47|29
75|13
53|13

75,47,61,53,29
97,61,53,29,13
75,29,13
75,97,47,61,53
61,13,29
97,13,75,29,47
";

#[test]
fn parse_sample() {
    let data = Day05::parse(SAMPLE);
    assert_eq!(data.rules.len(), 21);
    assert_eq!(data.prints.len(), 6);
    assert!(data.rules.contains(&Rule(47, 53)));
    assert_eq!(data.prints[0], vec![75, 47, 61, 53, 29]);
}
