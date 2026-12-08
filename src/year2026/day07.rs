//! Day 07 — Lava Flows.
//!
//! Each clue is one linear equation. Sparse Gauss–Jordan over the rationals
//! finds a location only when that name has a unique integer value.

use mckey_lib::prelude::*;
use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, ToPrimitive, Zero};
use std::collections::{BTreeMap, HashMap};

/// 2026 day 7 solution (sparse elimination).
pub struct Day07;

#[test]
fn run() {
    mckey_lib::run::<Day07>();
}

/// One clue about a named location.
#[derive(Debug, Clone, PartialEq, Eq, Parse)]
pub enum Location {
    #[format("{name} is at {pos}")]
    At { name: Word, pos: Pos },
    #[format("{name} is {delta} from {from}")]
    Offset { name: Word, delta: Pos, from: Word },
    #[format("{name} is between {a} and {b}")]
    Between { name: Word, a: Word, b: Word },
}

impl Solution for Day07 {
    type Parsed = Vec<Location>;

    const META: DayMeta = DayMeta {
        year: 2026,
        day: 7,
        title: "Lava Flows",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        locate(data, "SHOVEL")?.answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        locate(data, "X")?.answer()
    }

    const EXPECTED: Expected = Expected::text("10364,15127", "17387,11625");

    fn samples() -> Vec<SampleTest> {
        vec![SampleTest::new(
            "Test1",
            "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B",
            Some("10185,13797"),
            None::<&str>,
        )]
    }
}

impl AutoParse for Day07 {}

/// `"x,y"` when `target` is mentioned and both axes are unique integers.
fn locate(locations: &[Location], target: &str) -> Option<String> {
    let x = coordinate(locations, target, |pos| pos.x)?;
    let y = coordinate(locations, target, |pos| pos.y)?;
    Some(format!("{x},{y}"))
}

/// Unique integer value of `target` on one axis, if the clues determine it.
fn coordinate(locations: &[Location], target: &str, axis: impl Fn(Pos) -> i32) -> Option<i32> {
    let mut names = NameTable::default();
    let equations = locations
        .iter()
        .map(|location| match location {
            Location::At { name, pos } => Eqn::terms(axis(*pos), [(names.id(name), 1)]),
            Location::Offset { name, delta, from } => {
                Eqn::terms(axis(*delta), [(names.id(name), 1), (names.id(from), -1)])
            }
            Location::Between { name, a, b } => Eqn::terms(
                0,
                [(names.id(name), 2), (names.id(a), -1), (names.id(b), -1)],
            ),
        })
        .collect();
    let target_id = names.get(target)?;
    let rows = solve(equations, &names.names)?;
    as_i32(&fixed(&rows, target_id)?)
}

fn as_i32(value: &BigRational) -> Option<i32> {
    if value.denom().is_one() {
        value.numer().to_i32()
    } else {
        None
    }
}

#[derive(Default)]
struct NameTable {
    ids: HashMap<String, usize>,
    names: Vec<String>,
}

impl NameTable {
    fn id(&mut self, name: &str) -> usize {
        if let Some(&id) = self.ids.get(name) {
            return id;
        }
        let id = self.names.len();
        self.names.push(name.to_string());
        self.ids.insert(self.names[id].clone(), id);
        id
    }

    fn get(&self, name: &str) -> Option<usize> {
        self.ids.get(name).copied()
    }
}

/// One sparse row: `coeff · vars = constant`.
#[derive(Clone)]
struct Eqn {
    coeff: BTreeMap<usize, BigRational>,
    constant: BigRational,
}

impl Eqn {
    fn terms(constant: i32, terms: impl IntoIterator<Item = (usize, i32)>) -> Self {
        let mut summed: BTreeMap<usize, i32> = BTreeMap::new();
        for (id, coefficient) in terms {
            *summed.entry(id).or_default() += coefficient;
        }
        let coeff = summed
            .into_iter()
            .filter(|&(_, coefficient)| coefficient != 0)
            .map(|(id, coefficient)| (id, rat(coefficient)))
            .collect();
        Self {
            coeff,
            constant: rat(constant),
        }
    }

    fn mul(&self, factor: &BigRational) -> Self {
        if factor.is_zero() {
            return Self {
                coeff: BTreeMap::new(),
                constant: BigRational::zero(),
            };
        }
        let coeff = self
            .coeff
            .iter()
            .filter_map(|(&id, coefficient)| {
                let next = coefficient * factor;
                (!next.is_zero()).then_some((id, next))
            })
            .collect();
        Self {
            coeff,
            constant: &self.constant * factor,
        }
    }

    fn sub(&self, other: &Self) -> Self {
        let mut coeff = self.coeff.clone();
        for (&id, value) in &other.coeff {
            let next = match coeff.get(&id) {
                Some(current) => current - value,
                None => -value,
            };
            if next.is_zero() {
                coeff.remove(&id);
            } else {
                coeff.insert(id, next);
            }
        }
        Self {
            coeff,
            constant: &self.constant - &other.constant,
        }
    }

    /// Remove `variable` using a pivot row whose coefficient of it is 1.
    fn eliminate(&self, variable: usize, pivot: &Self) -> Self {
        match self.coeff.get(&variable) {
            Some(coefficient) => self.sub(&pivot.mul(coefficient)),
            None => self.clone(),
        }
    }
}

/// Pivot variable plus the row that defines it.
struct Row {
    pivot: usize,
    eqn: Eqn,
}

fn rat(value: i32) -> BigRational {
    BigRational::from_integer(BigInt::from(value))
}

/// Gauss–Jordan. `None` when the clues contradict each other.
fn solve(equations: Vec<Eqn>, names: &[String]) -> Option<Vec<Row>> {
    let mut rows = Vec::new();
    for equation in equations {
        add(&mut rows, equation, names)?;
    }
    Some(rows)
}

fn add(rows: &mut Vec<Row>, equation: Eqn, names: &[String]) -> Option<()> {
    let mut reduced = equation;
    for row in rows.iter() {
        reduced = reduced.eliminate(row.pivot, &row.eqn);
    }
    let Some(variable) = choose_pivot(&reduced, rows, names) else {
        return if reduced.constant.is_zero() {
            Some(())
        } else {
            None
        };
    };
    let coefficient = &reduced.coeff[&variable];
    let pivot = reduced.mul(&coefficient.recip());
    for row in rows.iter_mut() {
        row.eqn = row.eqn.eliminate(variable, &pivot);
    }
    rows.push(Row {
        pivot: variable,
        eqn: pivot,
    });
    Some(())
}

/// Fewest existing rows first, then the shortest coefficient, then the name.
fn choose_pivot(equation: &Eqn, rows: &[Row], names: &[String]) -> Option<usize> {
    equation.coeff.keys().copied().min_by(|&left, &right| {
        uses(rows, left)
            .cmp(&uses(rows, right))
            .then_with(|| weight(&equation.coeff[&left]).cmp(&weight(&equation.coeff[&right])))
            .then_with(|| names[left].cmp(&names[right]))
    })
}

fn uses(rows: &[Row], variable: usize) -> usize {
    rows.iter()
        .filter(|row| row.eqn.coeff.contains_key(&variable))
        .count()
}

fn weight(value: &BigRational) -> u64 {
    value.numer().bits() + value.denom().bits()
}

/// Value of a pivot that no longer depends on a free variable.
fn fixed(rows: &[Row], variable: usize) -> Option<BigRational> {
    let row = rows.iter().find(|row| row.pivot == variable)?;
    if row.eqn.coeff.len() == 1 && row.eqn.coeff.contains_key(&variable) {
        Some(row.eqn.constant.clone())
    } else {
        None
    }
}

//Year 2026 Day 07 : Lava Flows
// === TEST: Test1 ===
//      Parse : [  <1ms |    1KB ]
//  [V] Part 1: [  <1ms |   11KB ] -> 10185,13797
//  [-] Part 2: [  <1ms |    8KB ] -> unsolved
// === Running on Real Data ===
//      Load  : [  <1ms |   89KB ]
//      Parse : [  19ms |  126KB ]
//  [V] Part 1: [ 987ms |  913KB ] -> 10364,15127
//  [V] Part 2: [ 1.02s |  913KB ] -> 17387,11625
//      Total : [ 2.03s |  913KB ]