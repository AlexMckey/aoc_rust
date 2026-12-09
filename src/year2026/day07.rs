//! Day 07 — Lava Flows.
//!
//! Each clue is an affine constraint on a named point: a fixed position, an
//! offset from another name, or a midpoint. Part 1 walks forward from the
//! fixed positions until SHOVEL is known. Part 2 asks for a name those steps
//! never reach, so both axes are solved together as one sparse integer system.

use mckey_lib::prelude::*;
use std::collections::{HashMap, VecDeque};

/// 2026 day 7 solution.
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
        let pos = shovel(data)?;
        Some(format!("{},{}", pos.x, pos.y).into())
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        let (x, y) = solve(data, "X")?;
        Some(format!("{x},{y}").into())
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

/// Position of SHOVEL, walking only from already known points.
fn shovel(locations: &[Location]) -> Option<Pos> {
    let mut known: HashMap<&str, Pos> = HashMap::new();
    let mut queue = VecDeque::new();
    for location in locations {
        if let Location::At { name, pos } = location
            && known.insert(name.as_str(), *pos).is_none()
        {
            queue.push_back(name.as_str());
        }
    }
    // Clues that can fire once `from` or an endpoint becomes known.
    let mut waiting: HashMap<&str, Vec<usize>> = HashMap::new();
    for (index, location) in locations.iter().enumerate() {
        match location {
            Location::Offset { from, .. } => waiting.entry(from.as_str()).or_default().push(index),
            Location::Between { a, b, .. } => {
                waiting.entry(a.as_str()).or_default().push(index);
                waiting.entry(b.as_str()).or_default().push(index);
            }
            Location::At { .. } => {}
        }
    }
    while let Some(name) = queue.pop_front() {
        let Some(dependents) = waiting.get(name).cloned() else {
            continue;
        };
        for dependent in dependents {
            let Some((next, pos)) = deduce(&locations[dependent], &known) else {
                continue;
            };
            if known.contains_key(next) {
                continue;
            }
            known.insert(next, pos);
            if next == "SHOVEL" {
                return Some(pos);
            }
            queue.push_back(next);
        }
    }
    known.get("SHOVEL").copied()
}

/// The point a clue defines once its inputs are known.
fn deduce<'a>(location: &'a Location, known: &HashMap<&str, Pos>) -> Option<(&'a str, Pos)> {
    match location {
        Location::At { .. } => None,
        Location::Offset { name, delta, from } => {
            let base = *known.get(from.as_str())?;
            Some((name.as_str(), base + *delta))
        }
        Location::Between { name, a, b } => {
            let left = *known.get(a.as_str())?;
            let right = *known.get(b.as_str())?;
            Some((name.as_str(), midpoint(left, right)?))
        }
    }
}

fn midpoint(left: Pos, right: Pos) -> Option<Pos> {
    let x = i64::from(left.x) + i64::from(right.x);
    let y = i64::from(left.y) + i64::from(right.y);
    if x % 2 != 0 || y % 2 != 0 {
        return None;
    }
    Some(Pos::new(
        i32::try_from(x / 2).ok()?,
        i32::try_from(y / 2).ok()?,
    ))
}

/// Unique integer coordinates of `target`, or `None` when the clues leave it free.
fn solve(locations: &[Location], target: &str) -> Option<(i32, i32)> {
    let mut ids: HashMap<&str, u32> = HashMap::new();
    let mut equations = Vec::with_capacity(locations.len());
    for location in locations {
        let mut row = Sparse::default();
        match location {
            Location::At { name, pos } => {
                row.push(intern(&mut ids, name.as_str()), 1);
                row.rhs = [i128::from(pos.x), i128::from(pos.y)];
            }
            Location::Offset { name, delta, from } => {
                row.push(intern(&mut ids, name.as_str()), 1);
                row.push(intern(&mut ids, from.as_str()), -1);
                row.rhs = [i128::from(delta.x), i128::from(delta.y)];
            }
            Location::Between { name, a, b } => {
                row.push(intern(&mut ids, name.as_str()), 2);
                row.push(intern(&mut ids, a.as_str()), -1);
                row.push(intern(&mut ids, b.as_str()), -1);
            }
        }
        row.normalize();
        equations.push(row);
    }
    let target_id = *ids.get(target)?;
    let mut system = System::new(ids.len());
    for row in equations {
        system.ingest(row, target_id)?;
    }
    let [x, y] = system.value(target_id)?;
    Some((ratio_i32(x)?, ratio_i32(y)?))
}

fn intern<'a>(ids: &mut HashMap<&'a str, u32>, name: &'a str) -> u32 {
    if let Some(&id) = ids.get(name) {
        return id;
    }
    let id = ids.len() as u32;
    ids.insert(name, id);
    id
}

fn ratio_i32(value: Ratio) -> Option<i32> {
    if value.d == 1 {
        i32::try_from(value.n).ok()
    } else {
        None
    }
}

/// One sparse equation, `terms · vars = rhs`, kept for both axes at once.
#[derive(Clone, Default)]
struct Sparse {
    terms: Vec<(u32, i128)>,
    rhs: [i128; 2],
}

impl Sparse {
    fn push(&mut self, var: u32, coeff: i128) {
        if coeff == 0 {
            return;
        }
        match self.terms.binary_search_by_key(&var, |term| term.0) {
            Ok(index) => {
                self.terms[index].1 += coeff;
                if self.terms[index].1 == 0 {
                    self.terms.remove(index);
                }
            }
            Err(index) => self.terms.insert(index, (var, coeff)),
        }
    }

    fn coeff(&self, var: u32) -> i128 {
        self.terms
            .binary_search_by_key(&var, |term| term.0)
            .map(|index| self.terms[index].1)
            .unwrap_or(0)
    }

    fn normalize(&mut self) {
        let mut divisor = 0i128;
        for (_, coeff) in &self.terms {
            divisor = gcd(divisor, *coeff);
        }
        divisor = gcd(divisor, self.rhs[0]);
        divisor = gcd(divisor, self.rhs[1]);
        if divisor > 1 {
            for term in &mut self.terms {
                term.1 /= divisor;
            }
            self.rhs[0] /= divisor;
            self.rhs[1] /= divisor;
        }
    }

    /// `self = (cp / g) * self - (cr / g) * pivot`, cancelling `var`.
    fn eliminate(&mut self, pivot: &Sparse, var: u32) -> Option<()> {
        let cr = self.coeff(var);
        if cr == 0 {
            return Some(());
        }
        let cp = pivot.coeff(var);
        let g = gcd(cr, cp);
        let cr = cr / g;
        let cp = cp / g;
        for term in &mut self.terms {
            term.1 = term.1.checked_mul(cp)?;
        }
        self.rhs[0] = self.rhs[0].checked_mul(cp)?;
        self.rhs[1] = self.rhs[1].checked_mul(cp)?;

        let mut merged = Vec::with_capacity(self.terms.len() + pivot.terms.len());
        let mut i = 0;
        let mut j = 0;
        while i < self.terms.len() && j < pivot.terms.len() {
            let (left_var, left) = self.terms[i];
            let (right_var, right) = pivot.terms[j];
            if left_var < right_var {
                merged.push((left_var, left));
                i += 1;
            } else if right_var < left_var {
                let coeff = right.checked_mul(-cr)?;
                if coeff != 0 {
                    merged.push((right_var, coeff));
                }
                j += 1;
            } else {
                let coeff = left.checked_sub(right.checked_mul(cr)?)?;
                if coeff != 0 {
                    merged.push((left_var, coeff));
                }
                i += 1;
                j += 1;
            }
        }
        merged.extend_from_slice(&self.terms[i..]);
        for &(var, coeff) in &pivot.terms[j..] {
            let coeff = coeff.checked_mul(-cr)?;
            if coeff != 0 {
                merged.push((var, coeff));
            }
        }
        self.terms = merged;
        self.rhs[0] = self.rhs[0].checked_sub(pivot.rhs[0].checked_mul(cr)?)?;
        self.rhs[1] = self.rhs[1].checked_sub(pivot.rhs[1].checked_mul(cr)?)?;
        self.normalize();
        Some(())
    }
}

/// Echelon form of the clues. Rows stay at a handful of terms when the earliest
/// name is pivoted first and the requested name is left until last.
struct System {
    pivot_of: Vec<Option<usize>>,
    pivots: Vec<Sparse>,
    cache: Vec<Cache>,
}

#[derive(Clone, Copy)]
enum Cache {
    Empty,
    Open,
    Free,
    Ready([Ratio; 2]),
}

impl System {
    fn new(variables: usize) -> Self {
        Self {
            pivot_of: vec![None; variables],
            pivots: Vec::new(),
            cache: vec![Cache::Empty; variables],
        }
    }

    fn ingest(&mut self, mut row: Sparse, target: u32) -> Option<()> {
        let mut guard = 0usize;
        while let Some(var) = row
            .terms
            .iter()
            .map(|term| term.0)
            .find(|&var| self.pivot_of[var as usize].is_some())
        {
            let pivot = self.pivots[self.pivot_of[var as usize].unwrap()].clone();
            row.eliminate(&pivot, var)?;
            guard += 1;
            if guard > self.pivot_of.len() {
                return None;
            }
        }
        if row.terms.is_empty() {
            return if row.rhs == [0, 0] { Some(()) } else { None };
        }
        let var = row
            .terms
            .iter()
            .map(|term| term.0)
            .find(|&var| var != target)
            .unwrap_or(target);
        if row.coeff(var) < 0 {
            for term in &mut row.terms {
                term.1 = -term.1;
            }
            row.rhs[0] = -row.rhs[0];
            row.rhs[1] = -row.rhs[1];
        }
        self.pivot_of[var as usize] = Some(self.pivots.len());
        self.pivots.push(row);
        Some(())
    }

    fn value(&mut self, var: u32) -> Option<[Ratio; 2]> {
        match self.cache[var as usize] {
            Cache::Ready(value) => return Some(value),
            Cache::Free | Cache::Open => return None,
            Cache::Empty => {}
        }
        self.cache[var as usize] = Cache::Open;
        let solved = self.substitute(var);
        self.cache[var as usize] = match solved {
            Some(value) => Cache::Ready(value),
            None => Cache::Free,
        };
        solved
    }

    fn substitute(&mut self, var: u32) -> Option<[Ratio; 2]> {
        let pivot = self.pivot_of[var as usize]?;
        let lead = self.pivots[pivot].coeff(var);
        let rhs = self.pivots[pivot].rhs;
        let deps: Vec<(u32, i128)> = self.pivots[pivot]
            .terms
            .iter()
            .copied()
            .filter(|term| term.0 != var)
            .collect();
        let mut acc = [Ratio::from_int(rhs[0]), Ratio::from_int(rhs[1])];
        for (dep, coeff) in deps {
            let value = self.value(dep)?;
            acc[0] = acc[0].sub(value[0].mul_int(coeff)?)?;
            acc[1] = acc[1].sub(value[1].mul_int(coeff)?)?;
        }
        Some([acc[0].div_int(lead)?, acc[1].div_int(lead)?])
    }
}

/// Reduced rational. The denominator is always positive.
#[derive(Clone, Copy)]
struct Ratio {
    n: i128,
    d: i128,
}

impl Ratio {
    fn from_int(n: i128) -> Self {
        Self { n, d: 1 }
    }

    fn new(mut n: i128, mut d: i128) -> Option<Self> {
        if d == 0 {
            return None;
        }
        if d < 0 {
            n = n.checked_neg()?;
            d = d.checked_neg()?;
        }
        let divisor = gcd(n, d);
        Some(Self {
            n: n / divisor,
            d: d / divisor,
        })
    }

    fn add(self, other: Self) -> Option<Self> {
        let n = self
            .n
            .checked_mul(other.d)?
            .checked_add(other.n.checked_mul(self.d)?)?;
        Self::new(n, self.d.checked_mul(other.d)?)
    }

    fn sub(self, other: Self) -> Option<Self> {
        self.add(Self::new(other.n.checked_neg()?, other.d)?)
    }

    fn mul_int(self, factor: i128) -> Option<Self> {
        Self::new(self.n.checked_mul(factor)?, self.d)
    }

    fn div_int(self, divisor: i128) -> Option<Self> {
        Self::new(self.n, self.d.checked_mul(divisor)?)
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    let mut a = a.unsigned_abs();
    let mut b = b.unsigned_abs();
    while b != 0 {
        let rest = a % b;
        a = b;
        b = rest;
    }
    if a == 0 { 1 } else { a as i128 }
}

//Year 2026 Day 07 : Lava Flows
// === TEST: Test1 ===
//      Parse : [  <1ms |    1KB ]
//  [V] Part 1: [  <1ms |    1KB ] -> 10185,13797
//  [-] Part 2: [  <1ms |    2KB ] -> unsolved
// === Running on Real Data ===
//      Load  : [  <1ms |   89KB ]
//      Parse : [  10ms |  126KB ]
//  [V] Part 1: [   1ms |   85KB ] -> 10364,15127
//  [V] Part 2: [   3ms |  367KB ] -> 17387,11625
//      Total : [  14ms |  367KB ]
