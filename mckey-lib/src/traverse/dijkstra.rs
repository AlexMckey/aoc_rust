//! Weighted shortest paths: Dijkstra and A*.

use super::result::PathResult;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;

/// Dijkstra with non-negative edge weights.
///
/// `neighbors(&n)` yields `(neighbor, edge_cost)` pairs. `is_goal(&n, cost)` may
/// early-stop; use `|_, _| false` to explore all reachable nodes.
///
/// # Panics
///
/// Debug-asserts (and always checks) that every edge cost is `>= 0`.
///
/// # Example
///
/// ```
/// use mckey_lib::traverse::dijkstra;
///
/// // 0 --1--> 1 --2--> 2
/// let r = dijkstra(
///     0,
///     |n| match *n {
///         0 => vec![(1, 1)],
///         1 => vec![(2, 2)],
///         _ => vec![],
///     },
///     |n, _| *n == 2,
/// );
/// assert_eq!(r.distance_to(&2), Some(3));
/// assert_eq!(r.path_to(&2), Some(vec![0, 1, 2]));
/// ```
pub fn dijkstra<N, Nb, It, G>(start: N, mut neighbors: Nb, mut is_goal: G) -> PathResult<N>
where
    N: Clone + Eq + Hash,
    Nb: FnMut(&N) -> It,
    It: IntoIterator<Item = (N, i64)>,
    G: FnMut(&N, i64) -> bool,
{
    let mut dist: HashMap<N, i64> = HashMap::new();
    let mut prev: HashMap<N, N> = HashMap::new();
    let mut heap = BinaryHeap::new();

    dist.insert(start.clone(), 0);
    heap.push(HeapEntry {
        cost: 0,
        node: start,
    });

    while let Some(HeapEntry { cost: du, node: u }) = heap.pop() {
        let Some(&best) = dist.get(&u) else {
            continue;
        };
        if du != best {
            continue; // stale
        }
        if is_goal(&u, du) {
            return PathResult {
                goal: Some(u),
                dist,
                prev,
            };
        }
        for (v, w) in neighbors(&u) {
            assert!(
                w >= 0,
                "Dijkstra requires non-negative edge weights, got {w}"
            );
            let nd = match du.checked_add(w) {
                Some(x) => x,
                None => continue, // overflow → skip path
            };
            let improve = match dist.get(&v) {
                None => true,
                Some(&old) => nd < old,
            };
            if improve {
                dist.insert(v.clone(), nd);
                prev.insert(v.clone(), u.clone());
                heap.push(HeapEntry { cost: nd, node: v });
            }
        }
    }

    PathResult {
        goal: None,
        dist,
        prev,
    }
}

/// A* search: Dijkstra guided by admissible heuristic `h`.
///
/// `h(n)` must never overestimate the remaining cost to the goal region.
/// Edge weights must be non-negative.
pub fn astar<N, Nb, It, H, G>(
    start: N,
    mut neighbors: Nb,
    mut h: H,
    mut is_goal: G,
) -> PathResult<N>
where
    N: Clone + Eq + Hash,
    Nb: FnMut(&N) -> It,
    It: IntoIterator<Item = (N, i64)>,
    H: FnMut(&N) -> i64,
    G: FnMut(&N) -> bool,
{
    let mut dist: HashMap<N, i64> = HashMap::new();
    let mut prev: HashMap<N, N> = HashMap::new();
    let mut heap = BinaryHeap::new();

    let h0 = h(&start);
    assert!(h0 >= 0, "A* heuristic must be non-negative, got {h0}");
    dist.insert(start.clone(), 0);
    heap.push(AStarEntry {
        f: h0,
        g: 0,
        node: start,
    });

    while let Some(AStarEntry {
        f: _,
        g: gu,
        node: u,
    }) = heap.pop()
    {
        let Some(&best) = dist.get(&u) else {
            continue;
        };
        if gu != best {
            continue;
        }
        if is_goal(&u) {
            return PathResult {
                goal: Some(u),
                dist,
                prev,
            };
        }
        for (v, w) in neighbors(&u) {
            assert!(w >= 0, "A* requires non-negative edge weights, got {w}");
            let ng = match gu.checked_add(w) {
                Some(x) => x,
                None => continue,
            };
            let improve = match dist.get(&v) {
                None => true,
                Some(&old) => ng < old,
            };
            if improve {
                let hv = h(&v);
                assert!(hv >= 0, "A* heuristic must be non-negative, got {hv}");
                let f = ng.saturating_add(hv);
                dist.insert(v.clone(), ng);
                prev.insert(v.clone(), u.clone());
                heap.push(AStarEntry { f, g: ng, node: v });
            }
        }
    }

    PathResult {
        goal: None,
        dist,
        prev,
    }
}

/// Min-heap entry by `cost` (BinaryHeap is max-heap → reverse Ord).
#[derive(Clone)]
struct HeapEntry<N> {
    cost: i64,
    node: N,
}

impl<N> PartialEq for HeapEntry<N> {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost
    }
}
impl<N> Eq for HeapEntry<N> {}
impl<N> PartialOrd for HeapEntry<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<N> Ord for HeapEntry<N> {
    fn cmp(&self, other: &Self) -> Ordering {
        // lower cost first
        other.cost.cmp(&self.cost)
    }
}

#[derive(Clone)]
struct AStarEntry<N> {
    f: i64,
    g: i64,
    node: N,
}

impl<N> PartialEq for AStarEntry<N> {
    fn eq(&self, other: &Self) -> bool {
        self.f == other.f && self.g == other.g
    }
}
impl<N> Eq for AStarEntry<N> {}
impl<N> PartialOrd for AStarEntry<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<N> Ord for AStarEntry<N> {
    fn cmp(&self, other: &Self) -> Ordering {
        // lower f first; tie-break lower g
        match other.f.cmp(&self.f) {
            Ordering::Equal => other.g.cmp(&self.g),
            o => o,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{Dir, Pos};
    use crate::grid::Grid;

    fn weighted_line(n: &i32) -> Vec<(i32, i64)> {
        match *n {
            0 => vec![(1, 1)],
            1 => vec![(0, 1), (2, 4), (3, 10)],
            2 => vec![(1, 4), (3, 1)],
            3 => vec![(2, 1)],
            _ => vec![],
        }
    }

    #[test]
    fn dijkstra_picks_cheaper_route() {
        // 0 -1→ 1 -4→ 2 -1→ 3  vs  0 -1→ 1 -10→ 3
        let r = dijkstra(0, weighted_line, |n, _| *n == 3);
        assert_eq!(r.distance_to(&3), Some(6)); // 1+4+1
        assert_eq!(r.path_to(&3), Some(vec![0, 1, 2, 3]));
    }

    #[test]
    fn dijkstra_start_goal() {
        let r = dijkstra(0, weighted_line, |n, _| *n == 0);
        assert_eq!(r.distance_to(&0), Some(0));
        assert_eq!(r.path_to(&0), Some(vec![0]));
        assert_eq!(r.dist.len(), 1);
    }

    #[test]
    fn dijkstra_unreachable() {
        let r = dijkstra(0, |_| Vec::<(i32, i64)>::new(), |n, _| *n == 9);
        assert!(!r.found());
        assert_eq!(r.distance_to(&9), None);
    }

    #[test]
    fn dijkstra_full_explore() {
        let r = dijkstra(0, weighted_line, |_, _| false);
        assert!(!r.found());
        assert_eq!(r.distance_to(&3), Some(6));
    }

    #[test]
    #[should_panic(expected = "non-negative")]
    fn dijkstra_negative_edge_panics() {
        let _ = dijkstra(0, |_| vec![(1, -1)], |_, _| false);
    }

    #[test]
    fn astar_matches_dijkstra_on_grid() {
        let g = Grid::from_lines(["S..", ".#.", "..E"]).unwrap();
        let start = g.find(|c| *c == 'S').unwrap();
        let end = g.find(|c| *c == 'E').unwrap();
        let weighted = |p: &Pos| g.near(*p, &Dir::AXIS, |_, c| *c != '#').map(|n| (n, 1i64));
        let d = dijkstra(start, weighted, |n, _| *n == end);
        let a = astar(
            start,
            weighted,
            |p| i64::from(p.manhattan(end)),
            |n| *n == end,
        );
        assert_eq!(d.distance_to(&end), a.distance_to(&end));
        assert!(d.distance_to(&end).unwrap() > 0);
    }

    #[test]
    fn astar_zero_heuristic_is_dijkstra() {
        let r = astar(0, weighted_line, |_| 0, |n| *n == 3);
        assert_eq!(r.distance_to(&3), Some(6));
    }
}
