//! Day 10 — Icy Expanse.
//!
//! Each region is a walled grid of robots (`@`) and shelters (`S`).
//! Part 1 sums, per robot, the walk to the nearest shelter.
//! Part 2 moves every robot one step in the same direction; a robot that would
//! hit a wall stays put. Walls split the region into corridors, one robot each.
//! A state packs those corridor positions into one `u64`, and A* drains buckets
//! ordered by steps taken plus the farthest robot's remaining walk.

use mckey_lib::prelude::*;
use mckey_lib::traverse::bfs;
use std::collections::VecDeque;

/// 2026 day 10 solution.
pub struct Day10;

#[test]
fn run() {
    mckey_lib::run::<Day10>();
}

impl Solution for Day10 {
    type Parsed = Blocks<CharGrid>;

    const META: DayMeta = DayMeta {
        year: 2026,
        day: 10,
        title: "Icy Expanse",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        product(data, each_dist)?.answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        product(data, synchro_dist)?.answer()
    }

    const EXPECTED: Expected = Expected::both(48_467_607_552, 1_118_870_972);

    fn samples() -> Vec<SampleTest> {
        vec![SampleTest::both("Test1", TEST, 48_384, 11_424)]
    }
}

impl AutoParse for Day10 {}

/// Product of one distance per region.
fn product(regions: &[CharGrid], dist: impl Fn(&CharGrid) -> Option<i64>) -> Option<i64> {
    let mut acc = 1i64;
    for region in regions {
        acc = acc.checked_mul(dist(region)?)?;
    }
    Some(acc)
}

/// Sum of each robot's walk to the nearest shelter.
fn each_dist(region: &CharGrid) -> Option<i64> {
    let mut sum = 0i64;
    for start in region.find_all(|cell| *cell == '@') {
        let found = bfs(
            start,
            |pos| open_near(region, *pos),
            |pos, _| region.get(*pos) == Some(&'S'),
        );
        let shelter = found.goal?;
        sum += found.distance_to(&shelter)?;
    }
    Some(sum)
}

/// Orthogonal steps that stay on an open cell.
fn open_near(region: &CharGrid, pos: Pos) -> impl Iterator<Item = Pos> + '_ {
    region.near(pos, &Dir::AXIS, |_, cell| *cell != '#')
}

/// N, E, S, W. Matches [`Dir::AXIS`].
const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// One robot's corridor: local index `0` is the robot, `goal` is its shelter.
struct Corridor {
    /// `moves[dir][cell]` is the cell reached by one step, or `cell` if blocked.
    moves: [Vec<u16>; 4],
    dist: Vec<u16>,
    goal: u16,
}

/// Steps of one shared move until every robot stands on its shelter.
fn synchro_dist(region: &CharGrid) -> Option<i64> {
    let corridors = build_corridors(region)?;
    let (shift, mask) = layout(&corridors)?;
    let goal = pack_goals(&corridors, &shift);
    search(&corridors, &shift, &mask, 0, goal).map(i64::from)
}

fn build_corridors(region: &CharGrid) -> Option<Vec<Corridor>> {
    let width = region.width();
    let height = region.height();
    let area = (width * height) as usize;
    let mut cells = vec![b'#'; area];
    for (pos, &cell) in region.iter() {
        cells[(pos.y * width + pos.x) as usize] = cell as u8;
    }
    let mut seen = vec![false; area];
    let mut local = vec![-1i32; area];
    let mut corridors = Vec::new();
    for origin in 0..area {
        if cells[origin] == b'@' && !seen[origin] {
            corridors.push(corridor_from(
                &cells, &mut seen, &mut local, width, height, origin,
            )?);
        }
    }
    Some(corridors)
}

fn corridor_from(
    cells: &[u8],
    seen: &mut [bool],
    local: &mut [i32],
    width: i32,
    height: i32,
    origin: usize,
) -> Option<Corridor> {
    let mut members = Vec::new();
    let mut queue = VecDeque::from([origin]);
    seen[origin] = true;
    while let Some(current) = queue.pop_front() {
        members.push(current);
        let x = (current as i32) % width;
        let y = (current as i32) / width;
        for &(dx, dy) in &DIRS {
            let nx = x + dx;
            let ny = y + dy;
            if nx < 0 || ny < 0 || nx >= width || ny >= height {
                continue;
            }
            let next = (ny * width + nx) as usize;
            if cells[next] != b'#' && !seen[next] {
                seen[next] = true;
                queue.push_back(next);
            }
        }
    }

    let mut robots = 0;
    let mut shelters = 0;
    let mut goal = 0u16;
    for (index, &id) in members.iter().enumerate() {
        local[id] = index as i32;
        match cells[id] {
            b'@' => robots += 1,
            b'S' => {
                shelters += 1;
                goal = index as u16;
            }
            _ => {}
        }
    }
    let ok = robots == 1 && shelters == 1 && members.len() <= u16::MAX as usize;
    let corridor = ok.then(|| {
        let mut moves: [Vec<u16>; 4] = std::array::from_fn(|_| vec![0; members.len()]);
        for (index, &id) in members.iter().enumerate() {
            let x = (id as i32) % width;
            let y = (id as i32) / width;
            for (dir, &(dx, dy)) in DIRS.iter().enumerate() {
                let nx = x + dx;
                let ny = y + dy;
                let next = if (0..width).contains(&nx) && (0..height).contains(&ny) {
                    let cell = (ny * width + nx) as usize;
                    if local[cell] >= 0 {
                        local[cell] as u16
                    } else {
                        index as u16
                    }
                } else {
                    index as u16
                };
                moves[dir][index] = next;
            }
        }
        let mut dist = vec![u16::MAX; members.len()];
        let mut bfs = VecDeque::from([goal]);
        dist[goal as usize] = 0;
        while let Some(current) = bfs.pop_front() {
            let so_far = dist[current as usize];
            for dir in 0..4 {
                let next = moves[dir][current as usize];
                if next != current && dist[next as usize] == u16::MAX {
                    dist[next as usize] = so_far + 1;
                    bfs.push_back(next);
                }
            }
        }
        (moves, dist)
    });
    for id in members {
        local[id] = -1;
    }
    let (moves, dist) = corridor?;
    if dist.iter().any(|&distance| distance == u16::MAX) {
        return None;
    }
    Some(Corridor { moves, dist, goal })
}

/// Bits of each corridor, packed from the low end of a `u64`.
fn layout(corridors: &[Corridor]) -> Option<(Vec<u32>, Vec<u64>)> {
    let mut shift = Vec::with_capacity(corridors.len());
    let mut mask = Vec::with_capacity(corridors.len());
    let mut bit = 0u32;
    for corridor in corridors {
        let bits = bits_for(corridor.dist.len());
        if bit + bits > 64 {
            return None;
        }
        shift.push(bit);
        mask.push(if bits == 64 {
            u64::MAX
        } else {
            (1u64 << bits) - 1
        });
        bit += bits;
    }
    Some((shift, mask))
}

/// Smallest `bits` with `2^bits >= size`. A single cell still takes one bit.
fn bits_for(size: usize) -> u32 {
    size.next_power_of_two().trailing_zeros().max(1)
}

fn pack_goals(corridors: &[Corridor], shift: &[u32]) -> u64 {
    let mut packed = 0u64;
    for (index, corridor) in corridors.iter().enumerate() {
        packed |= u64::from(corridor.goal) << shift[index];
    }
    packed
}

fn search(
    corridors: &[Corridor],
    shift: &[u32],
    mask: &[u64],
    start: u64,
    goal: u64,
) -> Option<u32> {
    let mut costs = CostMap::new(1 << 18);
    let mut buckets: Vec<VecDeque<(u64, u32)>> = Vec::new();
    let start_f = remaining(corridors, shift, mask, start);
    costs.improve(start, 0);
    push(&mut buckets, start_f, start, 0);
    let mut cursor = start_f as usize;
    while cursor < buckets.len() {
        let Some((state, g_cost)) = buckets[cursor].pop_front() else {
            cursor += 1;
            continue;
        };
        if costs.get(state) != Some(g_cost) {
            continue;
        }
        if state == goal {
            return Some(g_cost);
        }
        for dir in 0..4 {
            let next = step(corridors, shift, mask, state, dir);
            if next == state {
                continue;
            }
            let next_cost = g_cost + 1;
            if costs.improve(next, next_cost) {
                let estimate = next_cost + remaining(corridors, shift, mask, next);
                push(&mut buckets, estimate, next, next_cost);
            }
        }
    }
    None
}

fn push(buckets: &mut Vec<VecDeque<(u64, u32)>>, estimate: u32, state: u64, g_cost: u32) {
    let index = estimate as usize;
    if index >= buckets.len() {
        buckets.resize_with(index + 1, VecDeque::new);
    }
    buckets[index].push_back((state, g_cost));
}

fn remaining(corridors: &[Corridor], shift: &[u32], mask: &[u64], state: u64) -> u32 {
    let mut best = 0u32;
    for (index, corridor) in corridors.iter().enumerate() {
        let at = ((state >> shift[index]) & mask[index]) as usize;
        best = best.max(u32::from(corridor.dist[at]));
    }
    best
}

fn step(corridors: &[Corridor], shift: &[u32], mask: &[u64], state: u64, dir: usize) -> u64 {
    let mut packed = 0u64;
    for (index, corridor) in corridors.iter().enumerate() {
        let at = ((state >> shift[index]) & mask[index]) as usize;
        packed |= u64::from(corridor.moves[dir][at]) << shift[index];
    }
    packed
}

/// Open-addressed `state -> g`. An empty slot stores cost `0`; a real `g` is stored as `g + 1`.
struct CostMap {
    keys: Vec<u64>,
    costs: Vec<u32>,
    mask: usize,
    used: usize,
}

impl CostMap {
    fn new(capacity: usize) -> Self {
        let capacity = capacity.next_power_of_two();
        Self {
            keys: vec![0; capacity],
            costs: vec![0; capacity],
            mask: capacity - 1,
            used: 0,
        }
    }

    fn get(&self, state: u64) -> Option<u32> {
        let mut slot = mix(state) & self.mask;
        loop {
            let stored = self.costs[slot];
            if stored == 0 {
                return None;
            }
            if self.keys[slot] == state {
                return Some(stored - 1);
            }
            slot = (slot + 1) & self.mask;
        }
    }

    fn improve(&mut self, state: u64, g_cost: u32) -> bool {
        if self.used * 2 >= self.keys.len() {
            self.grow();
        }
        let mut slot = mix(state) & self.mask;
        while self.costs[slot] != 0 && self.keys[slot] != state {
            slot = (slot + 1) & self.mask;
        }
        let stored = self.costs[slot];
        if stored == 0 {
            self.keys[slot] = state;
            self.costs[slot] = g_cost + 1;
            self.used += 1;
            true
        } else if g_cost < stored - 1 {
            self.costs[slot] = g_cost + 1;
            true
        } else {
            false
        }
    }

    fn grow(&mut self) {
        let old_keys = std::mem::take(&mut self.keys);
        let old_costs = std::mem::take(&mut self.costs);
        let capacity = old_keys.len() * 2;
        self.keys = vec![0; capacity];
        self.costs = vec![0; capacity];
        self.mask = capacity - 1;
        self.used = 0;
        for index in 0..old_keys.len() {
            if old_costs[index] != 0 {
                self.insert_new(old_keys[index], old_costs[index] - 1);
            }
        }
    }

    fn insert_new(&mut self, state: u64, g_cost: u32) {
        let mut slot = mix(state) & self.mask;
        while self.costs[slot] != 0 {
            slot = (slot + 1) & self.mask;
        }
        self.keys[slot] = state;
        self.costs[slot] = g_cost + 1;
        self.used += 1;
    }
}

fn mix(state: u64) -> usize {
    let mut z = state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^= z >> 31;
    z as usize
}

const TEST: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

//Year 2026 Day 10 : Icy Expanse
// === TEST: Test1 ===
//      Parse : [  <1ms |    4KB ]
//  [V] Part 1: [  <1ms |    3KB ] -> 48384
//  [V] Part 2: [   4ms | 3.06MB ] -> 11424
// === Running on Real Data ===
//      Load  : [  <1ms |   27KB ]
//      Parse : [  <1ms |   46KB ]
//  [V] Part 1: [   4ms |   85KB ] -> 48467607552
//  [V] Part 2: [ 225ms | 4.72MB ] -> 1118870972
//      Total : [ 229ms | 4.72MB ]