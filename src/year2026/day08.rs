//! Day 08 — Word Pass.
//!
//! The password is a window of the infinite string grown from the seed:
//! step `i` appends the reverse of `i` characters starting at index `i - 1`.
//! A character far past the seed is the image of an earlier index, found from
//! the triangular numbers that mark each step.

use mckey_lib::prelude::*;

/// 2026 day 8 solution.
pub struct Day08;

#[test]
fn run() {
    mckey_lib::run::<Day08>();
}

/// Seed and the 1-based window to read.
#[derive(Debug, Clone, PartialEq, Eq, Parse)]
#[format("Seed: {seed}\nPassword start: {from}\nPassword length: {len}")]
pub struct Input {
    seed: Word,
    from: i64,
    len: i32,
}

impl Solution for Day08 {
    type Parsed = Input;

    const META: DayMeta = DayMeta {
        year: 2026,
        day: 8,
        title: "Word Pass",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        password(&data.seed, data.from, data.len).answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        password(&data.seed, data.from + 100_000_000_000_000, data.len).answer()
    }

    const EXPECTED: Expected = Expected::text("vvbgdvckbqrdkvcq", "cqrkdgbvdgbvcqqb");

    fn samples() -> Vec<SampleTest> {
        vec![SampleTest::both(
            "Test1",
            "Seed: abcde\nPassword start: 60\nPassword length: 8",
            "dceacbed",
            "edebcaac",
        )]
    }
}

impl AutoParse for Day08 {}

/// `len` characters starting at the 1-based index `from`.
fn password(seed: &str, from: i64, len: i32) -> String {
    let seed = seed.as_bytes();
    (0..len)
        .map(|offset| char_at(seed, from + i64::from(offset) - 1) as char)
        .collect()
}

/// Character at the 0-based index of the grown string.
fn char_at(seed: &[u8], mut index: i64) -> u8 {
    let seed_len = seed.len() as i64;
    loop {
        if index < seed_len {
            return seed[index as usize];
        }
        let n = index - seed_len;
        let step = triangular_root(n);
        let offset = n - triangular(step);
        index = step + (step - offset);
    }
}

/// `k * (k + 1) / 2`.
fn triangular(k: i64) -> i64 {
    let k = i128::from(k);
    let value = if k & 1 == 0 {
        (k >> 1) * (k + 1)
    } else {
        k * ((k >> 1) + 1)
    };
    value as i64
}

/// Largest `k >= 0` such that `triangular(k) <= n`.
fn triangular_root(n: i64) -> i64 {
    // `triangular(4294967295)` fits in `i64`; the next one does not.
    const MAX_K: i64 = 4_294_967_295;
    let mut lo = 0i64;
    let mut hi = if n < MAX_K { n } else { MAX_K };
    while lo != hi {
        let mid = lo + (hi - lo) / 2;
        if triangular(mid + 1) <= n {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

//Year 2026 Day 08 : Word Pass
// === TEST: Test1 ===
//      Parse : [  <1ms |    0KB ]
//  [V] Part 1: [  <1ms |    0KB ] -> dceacbed
//  [V] Part 2: [  <1ms |    0KB ] -> edebcaac
// === Running on Real Data ===
//      Load  : [  <1ms |    0KB ]
//      Parse : [  <1ms |    0KB ]
//  [V] Part 1: [  <1ms |    0KB ] -> vvbgdvckbqrdkvcq
//  [V] Part 2: [  <1ms |    0KB ] -> cqrkdgbvdgbvcqqb
//      Total : [  <1ms |    0KB ]
