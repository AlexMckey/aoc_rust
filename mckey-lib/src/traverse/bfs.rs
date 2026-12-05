//! Unweighted BFS: shortest path, flood fill, connected components.

use super::result::PathResult;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;

/// Single-source BFS.
///
/// `neighbors(&n)` yields adjacent nodes. `is_goal(&n, dist)` may early-stop;
/// use `|_, _| false` for a full flood (then [`PathResult::goal`] is `None`).
///
/// # Example
///
/// ```
/// use mckey_lib::geometry::{Dir, Pos};
/// use mckey_lib::grid::Grid;
/// use mckey_lib::traverse::bfs;
///
/// let g = Grid::from_lines(["S.#", "..E"]).unwrap();
/// let start = g.find(|c| *c == 'S').unwrap();
/// let end = g.find(|c| *c == 'E').unwrap();
/// let r = bfs(
///     start,
///     |p| g.near(*p, &Dir::AXIS, |_, c| *c != '#'),
///     |n, _| *n == end,
/// );
/// assert_eq!(r.distance_to(&end), Some(3));
/// ```
pub fn bfs<N, Nb, It, G>(start: N, neighbors: Nb, is_goal: G) -> PathResult<N>
where
    N: Clone + Eq + Hash,
    Nb: FnMut(&N) -> It,
    It: IntoIterator<Item = N>,
    G: FnMut(&N, i64) -> bool,
{
    bfs_multi(std::iter::once(start), neighbors, is_goal)
}

/// Multi-source BFS: every start has distance `0`.
///
/// Useful for “distance to nearest X” maps.
pub fn bfs_multi<N, S, Nb, It, G>(starts: S, mut neighbors: Nb, mut is_goal: G) -> PathResult<N>
where
    N: Clone + Eq + Hash,
    S: IntoIterator<Item = N>,
    Nb: FnMut(&N) -> It,
    It: IntoIterator<Item = N>,
    G: FnMut(&N, i64) -> bool,
{
    let mut dist: HashMap<N, i64> = HashMap::new();
    let mut prev: HashMap<N, N> = HashMap::new();
    let mut q = VecDeque::new();

    for s in starts {
        if let std::collections::hash_map::Entry::Vacant(e) = dist.entry(s.clone()) {
            e.insert(0);
            q.push_back(s);
        }
    }

    while let Some(u) = q.pop_front() {
        let du = dist[&u];
        if is_goal(&u, du) {
            return PathResult {
                goal: Some(u),
                dist,
                prev,
            };
        }
        for v in neighbors(&u) {
            if let std::collections::hash_map::Entry::Vacant(e) = dist.entry(v.clone()) {
                e.insert(du + 1);
                prev.insert(v.clone(), u.clone());
                q.push_back(v);
            }
        }
    }

    PathResult {
        goal: None,
        dist,
        prev,
    }
}

/// Reachable set from `start` (flood fill).
pub fn flood<N, Nb, It>(start: N, neighbors: Nb) -> HashSet<N>
where
    N: Clone + Eq + Hash,
    Nb: FnMut(&N) -> It,
    It: IntoIterator<Item = N>,
{
    flood_multi(std::iter::once(start), neighbors)
}

/// Union of reachable sets from every start.
pub fn flood_multi<N, S, Nb, It>(starts: S, neighbors: Nb) -> HashSet<N>
where
    N: Clone + Eq + Hash,
    S: IntoIterator<Item = N>,
    Nb: FnMut(&N) -> It,
    It: IntoIterator<Item = N>,
{
    bfs_multi(starts, neighbors, |_, _| false)
        .dist
        .into_keys()
        .collect()
}

/// Connected components among `nodes` under undirected `neighbors`.
///
/// Only edges that stay inside the remaining set are followed
/// (typical AoC garden / letter regions).
pub fn components<N, Nb, It>(
    nodes: impl IntoIterator<Item = N>,
    mut neighbors: Nb,
) -> Vec<HashSet<N>>
where
    N: Clone + Eq + Hash,
    Nb: FnMut(&N) -> It,
    It: IntoIterator<Item = N>,
{
    let mut remaining: HashSet<N> = nodes.into_iter().collect();
    let mut result = Vec::new();

    while let Some(start) = remaining.iter().next().cloned() {
        let comp = flood(start, |n| {
            neighbors(n).into_iter().filter(|x| remaining.contains(x))
        });
        for x in &comp {
            remaining.remove(x);
        }
        result.push(comp);
    }

    result
}

/// Number of distinct **shortest** unweighted paths from `start` to `goal`.
///
/// O(V+E) BFS. Returns `0` if unreachable; `1` if `start == goal`.
pub fn count_shortest_paths<N, Nb, It>(start: N, goal: N, mut neighbors: Nb) -> i64
where
    N: Clone + Eq + Hash,
    Nb: FnMut(&N) -> It,
    It: IntoIterator<Item = N>,
{
    if start == goal {
        return 1;
    }

    let mut dist: HashMap<N, i64> = HashMap::new();
    let mut ways: HashMap<N, i64> = HashMap::new();
    let mut q = VecDeque::new();

    dist.insert(start.clone(), 0);
    ways.insert(start.clone(), 1);
    q.push_back(start);

    while let Some(u) = q.pop_front() {
        let du = dist[&u];
        let goal_d = dist.get(&goal).copied().unwrap_or(i64::MAX);
        if du >= goal_d {
            continue;
        }
        let wu = ways[&u];
        for v in neighbors(&u) {
            let cand = du + 1;
            match dist.get(&v).copied() {
                None => {
                    dist.insert(v.clone(), cand);
                    ways.insert(v.clone(), wu);
                    q.push_back(v);
                }
                Some(dv) if dv == cand => {
                    let w = ways.get_mut(&v).expect("ways follows dist");
                    *w = w.saturating_add(wu);
                }
                Some(_) => {}
            }
        }
    }

    ways.get(&goal).copied().unwrap_or(0)
}

/// All **shortest** unweighted paths from `start` to `goal`.
///
/// May be exponential in the number of paths — prefer
/// [`count_shortest_paths`] when only the count is needed.
pub fn all_shortest_paths<N, Nb, It>(start: N, goal: N, mut neighbors: Nb) -> Vec<Vec<N>>
where
    N: Clone + Eq + Hash,
    Nb: FnMut(&N) -> It,
    It: IntoIterator<Item = N>,
{
    if start == goal {
        return vec![vec![start]];
    }

    let mut dist: HashMap<N, i64> = HashMap::new();
    let mut parents: HashMap<N, Vec<N>> = HashMap::new();
    let mut q = VecDeque::new();

    dist.insert(start.clone(), 0);
    q.push_back(start.clone());

    while let Some(u) = q.pop_front() {
        let du = dist[&u];
        let goal_d = dist.get(&goal).copied();
        if goal_d.is_some_and(|gd| du >= gd) {
            continue;
        }
        for v in neighbors(&u) {
            let cand = du + 1;
            match dist.get(&v).copied() {
                None => {
                    dist.insert(v.clone(), cand);
                    parents.entry(v.clone()).or_default().push(u.clone());
                    q.push_back(v);
                }
                Some(dv) if dv == cand => {
                    parents.entry(v).or_default().push(u.clone());
                }
                Some(_) => {}
            }
        }
    }

    if !dist.contains_key(&goal) {
        return Vec::new();
    }

    let mut result = Vec::new();
    let mut path = Vec::new();

    fn build<N: Clone + Eq + Hash>(
        node: &N,
        start: &N,
        parents: &HashMap<N, Vec<N>>,
        path: &mut Vec<N>,
        result: &mut Vec<Vec<N>>,
    ) {
        path.push(node.clone());
        if node == start {
            let mut p = path.clone();
            p.reverse();
            result.push(p);
        } else if let Some(ps) = parents.get(node) {
            for p in ps {
                build(p, start, parents, path, result);
            }
        }
        path.pop();
    }

    build(&goal, &start, &parents, &mut path, &mut result);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{Dir, Pos};
    use crate::grid::Grid;

    /// Line graph: 0—1—2—3
    fn line_neighbors(n: &i32) -> Vec<i32> {
        match *n {
            0 => vec![1],
            1 => vec![0, 2],
            2 => vec![1, 3],
            3 => vec![2],
            _ => vec![],
        }
    }

    #[test]
    fn bfs_start_is_goal() {
        let r = bfs(5, line_neighbors, |n, _| *n == 5);
        assert!(r.found());
        assert_eq!(r.goal, Some(5));
        assert_eq!(r.distance_to(&5), Some(0));
        assert_eq!(r.path_to(&5), Some(vec![5]));
        assert_eq!(r.dist.len(), 1);
    }

    #[test]
    fn bfs_path_and_dist() {
        let r = bfs(0, line_neighbors, |n, _| *n == 3);
        assert_eq!(r.distance_to(&3), Some(3));
        assert_eq!(r.path_to(&3), Some(vec![0, 1, 2, 3]));
        assert_eq!(r.path_to_goal(), Some(vec![0, 1, 2, 3]));
    }

    #[test]
    fn bfs_unreachable() {
        let r = bfs(0, line_neighbors, |n, _| *n == 99);
        assert!(!r.found());
        assert_eq!(r.distance_to(&99), None);
        // full component explored
        assert_eq!(r.dist.len(), 4);
    }

    #[test]
    fn bfs_stop_by_distance() {
        let r = bfs(0, line_neighbors, |_, d| d >= 2);
        assert_eq!(r.goal, Some(2));
        assert_eq!(r.distance_to(&2), Some(2));
        // 3 not expanded past goal when goal is dequeued first at dist 2
        assert!(!r.dist.contains_key(&3) || r.dist[&3] >= 2);
    }

    #[test]
    fn bfs_multi_nearest() {
        // starts at 0 and 3; middle nodes closer to nearer end
        let r = bfs_multi([0, 3], line_neighbors, |_, _| false);
        assert_eq!(r.distance_to(&0), Some(0));
        assert_eq!(r.distance_to(&3), Some(0));
        assert_eq!(r.distance_to(&1), Some(1));
        assert_eq!(r.distance_to(&2), Some(1));
    }

    #[test]
    fn flood_size() {
        let set = flood(0, line_neighbors);
        assert_eq!(set, HashSet::from([0, 1, 2, 3]));
    }

    #[test]
    fn components_two_islands() {
        // 0—1   2—3
        let neighbors = |n: &i32| match *n {
            0 => vec![1],
            1 => vec![0],
            2 => vec![3],
            3 => vec![2],
            _ => vec![],
        };
        let mut comps = components([0, 1, 2, 3], neighbors);
        comps.sort_by_key(|c| *c.iter().min().unwrap());
        assert_eq!(comps.len(), 2);
        assert_eq!(comps[0], HashSet::from([0, 1]));
        assert_eq!(comps[1], HashSet::from([2, 3]));
    }

    #[test]
    fn grid_near_walls() {
        // S . #
        // . . E
        let g = Grid::from_lines(["S.#", "..E"]).unwrap();
        let start = g.find(|c| *c == 'S').unwrap();
        let end = g.find(|c| *c == 'E').unwrap();
        let r = bfs(
            start,
            |p| g.near(*p, &Dir::AXIS, |_, c| *c != '#'),
            |n, _| *n == end,
        );
        assert_eq!(r.distance_to(&end), Some(3));
        let path = r.path_to(&end).unwrap();
        assert_eq!(path.first(), Some(&start));
        assert_eq!(path.last(), Some(&end));
        assert_eq!(path.len(), 4);
    }

    #[test]
    fn grid_flood_open_cells() {
        let g = Grid::from_lines(["..#", ".#.", "..."]).unwrap();
        let start = Pos::new(0, 0);
        let open = flood(start, |p| g.near(*p, &Dir::AXIS, |_, c| *c != '#'));
        // blocked center (1,1) and (2,0) wall — still most cells reachable around
        assert!(open.contains(&Pos::new(0, 0)));
        assert!(open.contains(&Pos::new(2, 2)));
        assert!(!open.contains(&Pos::new(2, 0))); // wall not entered (near never yields walls)
        assert!(!open.contains(&Pos::new(1, 1)));
    }

    #[test]
    fn grid_components_letters() {
        // a a b
        // a b b
        let g = Grid::from_lines(["aab", "abb"]).unwrap();
        let mut comps = components(g.positions(), |p| {
            let label = *g.get(*p).unwrap();
            g.near(*p, &Dir::AXIS, move |_, c| *c == label)
        });
        comps.sort_by_key(|c| c.len());
        assert_eq!(comps.len(), 2);
        assert_eq!(comps[0].len(), 3); // three a's or three b's
        assert_eq!(comps[1].len(), 3);
    }

    fn diamond(n: &i32) -> Vec<i32> {
        // 0 → 1 → 3
        // 0 → 2 → 3
        match *n {
            0 => vec![1, 2],
            1 => vec![3],
            2 => vec![3],
            3 => vec![],
            _ => vec![],
        }
    }

    #[test]
    fn count_shortest_two_routes() {
        assert_eq!(count_shortest_paths(0, 3, diamond), 2);
        assert_eq!(count_shortest_paths(0, 0, diamond), 1);
        assert_eq!(count_shortest_paths(0, 9, diamond), 0);
    }

    #[test]
    fn all_shortest_two_routes() {
        let mut paths = all_shortest_paths(0, 3, diamond);
        paths.sort();
        assert_eq!(paths, vec![vec![0, 1, 3], vec![0, 2, 3]]);
    }
}
