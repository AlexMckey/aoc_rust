//! Day 09 — Peaceful Parlor.
//!
//! Every open cell keeps exactly two links. Known pipe tiles fix theirs at once.
//! A cell that already has two drops every undecided link, and a cell with no
//! remaining choice takes all of them. Part 2 also drops a link that would close
//! a loop while another component is still open, so the links form one cycle.

use mckey_lib::prelude::*;
use std::collections::VecDeque;

// Cardinal bits. A cell's links are the OR of these.
const N: u8 = 0b0001;
const E: u8 = 0b0010;
const S: u8 = 0b0100;
const W: u8 = 0b1000;
const AXIS: [u8; 4] = [N, E, S, W];

/// Print-time weight of each two-direction mask. Every other mask is unused.
const COST: [i64; 16] = {
    let mut cost = [0; 16];
    cost[(N | S) as usize] = 2;
    cost[(E | W) as usize] = 3;
    cost[(S | E) as usize] = 5;
    cost[(S | W) as usize] = 7;
    cost[(N | E) as usize] = 11;
    cost[(N | W) as usize] = 13;
    cost
};

/// 2026 day 9 solution.
pub struct Day09;

#[test]
fn run() {
    mckey_lib::run::<Day09>();
}

impl Solution for Day09 {
    type Parsed = Parlor;

    const META: DayMeta = DayMeta {
        year: 2026,
        day: 9,
        title: "Peaceful Parlor",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        data.print_time(false).answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        data.print_time(true).answer()
    }

    const EXPECTED: Expected = Expected::both(7_968_858_132, 8_735_546_897);

    fn samples() -> Vec<SampleTest> {
        vec![
            SampleTest::both("Test1", TEST1, 290_521, 662_985),
            SampleTest::both("Test2", TEST2, 1_853_455, 2_663_193),
        ]
    }
}

impl SolutionParse for Day09 {
    fn parse(input: &str) -> Self::Parsed {
        Parlor::parse(input)
    }
}

const TEST1: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

const TEST2: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

/// Links already chosen (`on`) and still open (`open`), as direction bits.
#[derive(Clone, Copy, Default)]
struct Links {
    on: u8,
    open: u8,
}

/// Open-cell graph with the known pipes already applied.
pub struct Parlor {
    width: usize,
    cells: Vec<Links>,
    open_cells: usize,
}

impl Parlor {
    fn parse(input: &str) -> Self {
        let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let height = rows.len();
        let width = rows.first().map_or(0, |row| row.len());
        let mut tiles = vec![b'#'; width * height];
        let mut open_cells = 0usize;
        for (y, row) in rows.iter().enumerate() {
            let n = row.len().min(width);
            let start = y * width;
            tiles[start..start + n].copy_from_slice(&row[..n]);
            open_cells += tiles[start..start + width]
                .iter()
                .filter(|tile| **tile != b'#')
                .count();
        }

        let mut cells = vec![Links::default(); width * height];
        if width > 0 {
            for y in 0..height {
                for x in 0..width {
                    let cell = y * width + x;
                    if tiles[cell] == b'#' {
                        continue;
                    }
                    if x + 1 < width && tiles[cell + 1] != b'#' {
                        cells[cell].open |= E;
                        cells[cell + 1].open |= W;
                    }
                    if y + 1 < height && tiles[cell + width] != b'#' {
                        cells[cell].open |= S;
                        cells[cell + width].open |= N;
                    }
                }
            }
            for cell in 0..tiles.len() {
                let Some(mask) = shape_bits(tiles[cell]) else {
                    continue;
                };
                for bit in AXIS {
                    if cells[cell].open & bit != 0 {
                        assign(&mut cells, width, cell, bit, mask & bit != 0);
                    }
                }
            }
        }

        Self {
            width,
            cells,
            open_cells,
        }
    }

    /// Position-weighted print time. `single_loop` keeps every open cell in one cycle.
    fn print_time(&self, single_loop: bool) -> i64 {
        Work::new(self, single_loop).finish()
    }
}

/// Mutable completion of one part. The degree rules only turn links on or off,
/// so a cell waiting in the queue already observes every decision made so far.
struct Work {
    width: usize,
    cells: Vec<Links>,
    queue: VecDeque<usize>,
    queued: Vec<u8>,
    parent: Vec<usize>,
    rank: Vec<u8>,
    components: usize,
    single_loop: bool,
}

impl Work {
    fn new(parlor: &Parlor, single_loop: bool) -> Self {
        let n = parlor.cells.len();
        let cells = parlor.cells.clone();
        let mut queue = VecDeque::with_capacity(n);
        let mut queued = vec![0u8; n];
        for (cell, links) in cells.iter().enumerate() {
            if is_forced(*links) {
                queued[cell] = 1;
                queue.push_back(cell);
            }
        }
        let mut work = Self {
            width: parlor.width,
            cells,
            queue,
            queued,
            parent: Vec::new(),
            rank: Vec::new(),
            components: parlor.open_cells,
            single_loop,
        };
        if single_loop && n > 0 {
            work.parent = (0..n).collect();
            work.rank = vec![0; n];
            work.seed_unions();
        }
        work
    }

    fn finish(mut self) -> i64 {
        self.propagate();
        if self.single_loop {
            while self.forbid_early_loops() {
                self.propagate();
            }
        }
        self.score()
    }

    /// Links that are already on join their components before propagation starts.
    fn seed_unions(&mut self) {
        let width = self.width;
        for cell in 0..self.cells.len() {
            let on = self.cells[cell].on;
            if on & E != 0 {
                self.unite(cell, cell + 1);
            }
            if on & S != 0 {
                self.unite(cell, cell + width);
            }
        }
    }

    fn propagate(&mut self) {
        while let Some(cell) = self.queue.pop_front() {
            self.queued[cell] = 0;
            self.relax(cell);
        }
    }

    fn relax(&mut self, cell: usize) {
        let open = self.cells[cell].open;
        if open == 0 {
            return;
        }
        let linked = self.cells[cell].on.count_ones();
        let pending = open.count_ones();
        let turn_on = if linked == 2 {
            false
        } else if linked + pending <= 2 {
            true
        } else {
            return;
        };
        for bit in AXIS {
            if open & bit != 0 {
                self.decide(cell, bit, turn_on);
            }
        }
    }

    fn decide(&mut self, cell: usize, bit: u8, turn_on: bool) {
        let Some(other) = assign(&mut self.cells, self.width, cell, bit, turn_on) else {
            return;
        };
        if turn_on && self.single_loop {
            self.unite(cell, other);
        }
        self.enqueue(cell.min(other));
        self.enqueue(cell.max(other));
    }

    /// Same-component links would close a loop before every open cell is in it.
    fn forbid_early_loops(&mut self) -> bool {
        if self.components <= 1 {
            return false;
        }
        let width = self.width;
        let mut changed = false;
        for cell in 0..self.cells.len() {
            let open = self.cells[cell].open;
            if open & E != 0 && self.same(cell, cell + 1) {
                self.decide(cell, E, false);
                changed = true;
            }
            if open & S != 0 && self.same(cell, cell + width) {
                self.decide(cell, S, false);
                changed = true;
            }
        }
        changed
    }

    fn score(&self) -> i64 {
        let width = self.width;
        let mut sum = 0i64;
        for (cell, links) in self.cells.iter().enumerate() {
            if links.on.count_ones() != 2 {
                continue;
            }
            debug_assert_ne!(COST[links.on as usize], 0);
            let x = (cell % width) as i64;
            let y = (cell / width) as i64;
            sum += COST[links.on as usize] * (1 + y + 1000 * x);
        }
        sum
    }

    fn enqueue(&mut self, cell: usize) {
        if self.queued[cell] == 0 {
            self.queued[cell] = 1;
            self.queue.push_back(cell);
        }
    }

    fn same(&mut self, a: usize, b: usize) -> bool {
        self.find(a) == self.find(b)
    }

    fn find(&mut self, mut cell: usize) -> usize {
        let mut root = cell;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        while self.parent[cell] != root {
            let next = self.parent[cell];
            self.parent[cell] = root;
            cell = next;
        }
        root
    }

    fn unite(&mut self, a: usize, b: usize) {
        let mut a = self.find(a);
        let mut b = self.find(b);
        if a == b {
            return;
        }
        if self.rank[a] < self.rank[b] {
            std::mem::swap(&mut a, &mut b);
        }
        self.parent[b] = a;
        if self.rank[a] == self.rank[b] {
            self.rank[a] += 1;
        }
        self.components -= 1;
    }
}

/// `true` when every undecided link of this cell is already determined.
fn is_forced(links: Links) -> bool {
    let pending = links.open.count_ones();
    if pending == 0 {
        return false;
    }
    let linked = links.on.count_ones();
    linked == 2 || linked + pending <= 2
}

/// Direction bits of a known pipe, or `None` for a blank or a wall.
fn shape_bits(tile: u8) -> Option<u8> {
    Some(match tile {
        b'|' => N | S,
        b'-' => E | W,
        b'F' => S | E,
        b'7' => S | W,
        b'L' => N | E,
        b'J' => N | W,
        _ => return None,
    })
}

/// Writes one undecided link onto both ends. Returns the far cell.
fn assign(cells: &mut [Links], width: usize, cell: usize, bit: u8, turn_on: bool) -> Option<usize> {
    if cells[cell].open & bit == 0 {
        return None;
    }
    let other = neighbor(cell, bit, width);
    let back = opposite(bit);
    cells[cell].open &= !bit;
    cells[other].open &= !back;
    if turn_on {
        cells[cell].on |= bit;
        cells[other].on |= back;
    }
    Some(other)
}

#[inline]
fn neighbor(cell: usize, bit: u8, width: usize) -> usize {
    match bit {
        N => cell - width,
        E => cell + 1,
        S => cell + width,
        W => cell - 1,
        _ => unreachable!("direction bit"),
    }
}

#[inline]
fn opposite(bit: u8) -> u8 {
    match bit {
        N => S,
        E => W,
        S => N,
        W => E,
        _ => unreachable!("direction bit"),
    }
}

//Year 2026 Day 09 : Peaceful Parlor
// === TEST: Test1 ===
//      Parse : [  <1ms |    0KB ]
//  [V] Part 1: [  <1ms |    0KB ] -> 290521
//  [V] Part 2: [  <1ms |    1KB ] -> 662985
// === TEST: Test2 ===
//      Parse : [  <1ms |    1KB ]
//  [V] Part 1: [  <1ms |    1KB ] -> 1853455
//  [V] Part 2: [  <1ms |    2KB ] -> 2663193
// === Running on Real Data ===
//      Load  : [  <1ms |   77KB ]
//      Parse : [   2ms |   61KB ]
//  [V] Part 1: [   3ms |  211KB ] -> 7968858132
//  [V] Part 2: [   6ms |  383KB ] -> 8735546897
//      Total : [  11ms |  383KB ]
