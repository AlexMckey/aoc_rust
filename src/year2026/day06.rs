//! Day 06 — Obscured Airfield.

use mckey_lib::prelude::*;
use mckey_lib::traverse::bfs;
use std::collections::{HashMap, VecDeque};

/// 2026 day 6 solution.
pub struct Day06;

#[test]
fn run() {
    mckey_lib::run::<Day06>();
}

/// One wire record: `from` joined to each id in `to`.
#[derive(Debug, Clone, Parse)]
#[format("{from}-{to:comma}")]
struct Wires {
    from: i32,
    to: Vec<i32>,
}

/// Wires, known anchor positions, and the light to locate.
pub struct Task {
    wires: Vec<Wires>,
    anchors: Vec<(i32, Pos)>,
    target: i32,
}

/// Anchors for the real puzzle when the input has no position block.
const REAL_ANCHORS: [(i32, Pos); 3] = [
    (1, Pos::new(47, 30)),
    (2, Pos::new(29, 59)),
    (3, Pos::new(56, 35)),
];

const REAL_TARGET: i32 = 2026;

impl Solution for Day06 {
    type Parsed = Task;

    const META: DayMeta = DayMeta {
        year: 2026,
        day: 6,
        title: "Obscured Airfield",
        alt: None,
    };

    fn part1(data: &Self::Parsed) -> Option<Answer> {
        let lights = Lights::from_wires(&data.wires);
        farthest(&lights.corners, &lights.adj).answer()
    }

    fn part2(data: &Self::Parsed) -> Option<Answer> {
        locate(&data.wires, &data.anchors, data.target)?.answer()
    }

    const EXPECTED: Expected = Expected::part2_text(1079, "31,40");

    fn samples() -> Vec<SampleTest> {
        vec![SampleTest::both(
            "Test1",
            "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n\n1 11,20\n2 10,22\n3 12,20\n7",
            6,
            "12,22",
        )]
    }
}

impl SolutionParse for Day06 {
    fn parse(input: &str) -> Self::Parsed {
        let (wires_src, tail) = match input.split_once("\n\n") {
            Some((wires, tail)) => (wires, Some(tail)),
            None => (input, None),
        };
        let wires: Vec<Wires> = parse_input(wires_src);
        let Some(tail) = tail else {
            return Task {
                wires,
                anchors: REAL_ANCHORS.to_vec(),
                target: REAL_TARGET,
            };
        };
        let lines: Vec<&str> = tail.lines().filter(|line| !line.is_empty()).collect();
        let (&target_line, anchor_lines) = lines.split_last().expect("target id");
        let anchors = anchor_lines
            .iter()
            .map(|line| {
                let (id, xy) = line.split_once(' ').expect("anchor id");
                let (x, y) = xy.split_once(',').expect("anchor pos");
                (
                    id.parse().expect("anchor id"),
                    Pos::new(x.parse().expect("x"), y.parse().expect("y")),
                )
            })
            .collect();
        Task {
            wires,
            anchors,
            target: target_line.parse().expect("target"),
        }
    }
}

/// Undirected wiring. `corners` are lights with exactly two neighbors, in the
/// order they first appear in the wire list.
struct Lights {
    adj: HashMap<i32, Vec<i32>>,
    corners: Vec<i32>,
}

impl Lights {
    fn from_wires(wires: &[Wires]) -> Self {
        let mut adj: HashMap<i32, Vec<i32>> = HashMap::new();
        let mut order = Vec::new();
        for wire in wires {
            for &to in &wire.to {
                link(&mut adj, &mut order, wire.from, to);
                link(&mut adj, &mut order, to, wire.from);
            }
        }
        let corners = order.into_iter().filter(|id| adj[id].len() == 2).collect();
        Self { adj, corners }
    }
}

fn link(adj: &mut HashMap<i32, Vec<i32>>, order: &mut Vec<i32>, from: i32, to: i32) {
    let neighbors = adj.entry(from).or_insert_with(|| {
        order.push(from);
        Vec::new()
    });
    if !neighbors.contains(&to) {
        neighbors.push(to);
    }
}

/// Light farthest from the nearest corner. Ties keep the first one BFS visits.
fn farthest(corners: &[i32], adj: &HashMap<i32, Vec<i32>>) -> i32 {
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();
    for &start in corners {
        if dist.insert(start, 0).is_none() {
            queue.push_back(start);
        }
    }
    let mut best = 0;
    let mut best_dist = -1;
    while let Some(id) = queue.pop_front() {
        let d = dist[&id];
        if d > best_dist {
            best_dist = d;
            best = id;
        }
        for &next in &adj[&id] {
            if let std::collections::hash_map::Entry::Vacant(slot) = dist.entry(next) {
                slot.insert(d + 1);
                queue.push_back(next);
            }
        }
    }
    best
}

/// Place `target` on the airfield by matching anchor lights under a symmetry of `Pos`.
fn locate(wires: &[Wires], anchors: &[(i32, Pos)], target: i32) -> Option<String> {
    let lights = Lights::from_wires(wires);
    let c1 = *lights.corners.first()?;
    let dist1 = bfs(c1, |id: &i32| lights.adj[id].clone(), |_, _| false).dist;
    let c2 = lights
        .corners
        .iter()
        .copied()
        .filter(|&id| id != c1)
        .min_by_key(|id| dist1[id])?;
    let dist2 = bfs(c2, |id: &i32| lights.adj[id].clone(), |_, _| false).dist;
    let side = dist2.values().copied().max()? / 2;
    let grid: HashMap<i32, Pos> = dist1
        .iter()
        .map(|(&id, &d)| {
            let x = ((d - dist2[&id] + side) / 2) as i32;
            (id, Pos::new(x, (d - i64::from(x)) as i32))
        })
        .collect();

    let &(pivot, origin) = anchors.first()?;
    let local = grid[&pivot];
    let kind = (0..8).find(|&kind| {
        anchors[1..]
            .iter()
            .all(|&(id, pos)| origin + symmetry(kind, grid[&id] - local) == pos)
    })?;
    let p = origin + symmetry(kind, grid[&target] - local);
    Some(format!("{},{}", p.x, p.y))
}

/// Eight symmetries: rotations, then the same rotations after mirroring x.
///
/// Mirrors `PosXY.allTransformations`: `rotL` 0..3, then those applied to `flipX`.
fn symmetry(kind: u8, p: Pos) -> Pos {
    let mirrored = if kind >= 4 { Pos::new(-p.x, p.y) } else { p };
    mirrored.rot_l_n(i32::from(kind % 4))
}

//Year 2026 Day 06 : Obscured Airfield
// === TEST: Test1 ===
//      Parse : [  <1ms |    0KB ]
//  [V] Part 1: [  <1ms |    1KB ] -> 6
//  [V] Part 2: [  <1ms |    2KB ] -> 12,22
// === Running on Real Data ===
//      Load  : [   2ms |   82KB ]
//      Parse : [   2ms |   94KB ]
//  [V] Part 1: [   7ms |  128KB ] -> 1079
//  [V] Part 2: [  12ms |  196KB ] -> 31,40
//      Total : [  21ms |  196KB ]
