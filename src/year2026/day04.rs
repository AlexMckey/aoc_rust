//! Day 04 — Perilous Pier.

use mckey_lib::prelude::*;

/// 2026 day 4 solution.
pub struct Day04;

#[test]
fn run() {
    mckey_lib::run::<Day04>();
}

impl Solution for Day04 {
    type Parsed = Lines<Line>;

    const META: DayMeta = DayMeta {
        year: 2026,
        day: 4,
        title: "Perilous Pier",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        data.iter()
            .map(|line| Self::find_pattern_len(line))
            .sum::<usize>()
            .answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        let joined: String = data.iter().map(|line| line.as_str()).collect();
        Self::find_pattern_len(&joined).answer()
    }

    const EXPECTED: Expected = Expected::both(8221, 1837);

    fn samples() -> Vec<SampleTest> {
        vec![
            SampleTest::new(
                "Test1",
                "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???",
                Some(16),
                None::<i32>,
            ),
            SampleTest::new(
                "Test2",
                "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r",
                None::<i32>,
                Some(16),
            ),
        ]
    }
}

impl AutoParse for Day04 {}

impl Day04 {
    /// `len` repeats across `source`. `?` takes the first concrete char in that slot.
    fn is_pattern(source: &str, len: usize) -> bool {
        let bytes = source.as_bytes();
        let mut pattern = bytes[..len].to_vec();
        for (i, &element) in bytes.iter().enumerate() {
            if element == b'?' {
                continue;
            }
            let slot = &mut pattern[i % len];
            if *slot == b'?' {
                *slot = element;
            } else if *slot != element {
                return false;
            }
        }
        true
    }

    /// Smallest period that fits `pattern`, from 1 up to its full length.
    fn find_pattern_len(pattern: &str) -> usize {
        (1..=pattern.len())
            .find(|&len| Self::is_pattern(pattern, len))
            .unwrap_or(0)
    }
}
