//! Depth-first discovery and enumeration of simple paths.
//!
//! DFS discovery depths are **not** shortest-path distances — use [`super::bfs`] for those.

use super::result::PathResult;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

/// Iterative DFS discovery. Early-stops when `is_goal` matches.
///
/// [`PathResult::dist`] holds **discovery depth**, not BFS distance.
pub fn dfs<N, Nb, It, G>(start: N, mut neighbors: Nb, mut is_goal: G) -> PathResult<N>
where
    N: Clone + Eq + Hash,
    Nb: FnMut(&N) -> It,
    It: IntoIterator<Item = N>,
    G: FnMut(&N) -> bool,
{
    let mut dist: HashMap<N, i64> = HashMap::new();
    let mut prev: HashMap<N, N> = HashMap::new();
    let mut stack = Vec::new();

    dist.insert(start.clone(), 0);
    stack.push(start);

    while let Some(u) = stack.pop() {
        let du = dist[&u];
        if is_goal(&u) {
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
                stack.push(v);
            }
        }
    }

    PathResult {
        goal: None,
        dist,
        prev,
    }
}

/// All **simple** paths from `start` to nodes matching `is_goal` (no vertex reuse on a path).
///
/// Can be exponential. Optional `max_depth` caps edge count on a path
/// (`max_depth = 0` only allows the start if it is a goal).
pub fn find_all_simple_paths<N, Nb, It, G>(
    start: N,
    mut neighbors: Nb,
    mut is_goal: G,
    max_depth: usize,
) -> Vec<Vec<N>>
where
    N: Clone + Eq + Hash,
    Nb: FnMut(&N) -> It,
    It: IntoIterator<Item = N>,
    G: FnMut(&N) -> bool,
{
    if is_goal(&start) {
        return vec![vec![start]];
    }

    let mut result = Vec::new();
    let mut path = vec![start.clone()];
    let mut on_path: HashSet<N> = HashSet::from([start.clone()]);
    // Stack of neighbor iterators at each depth (parallel to `path`).
    let mut stack = vec![neighbors(&start).into_iter()];

    while let Some(neigh) = stack.last_mut() {
        match neigh.next() {
            Some(next) => {
                if on_path.contains(&next) {
                    continue;
                }
                // path.len() - 1 == edges so far
                if path.len() - 1 >= max_depth {
                    continue;
                }
                path.push(next.clone());
                on_path.insert(next.clone());
                if is_goal(&next) {
                    result.push(path.clone());
                    on_path.remove(&next);
                    path.pop();
                } else {
                    let next_neigh = neighbors(&next).into_iter();
                    stack.push(next_neigh);
                }
            }
            None => {
                stack.pop();
                if !stack.is_empty() {
                    if let Some(done) = path.pop() {
                        on_path.remove(&done);
                    }
                }
            }
        }
    }

    result
}

/// [`find_all_simple_paths`] with a fixed target node.
pub fn find_all_simple_paths_to<N, Nb, It>(
    start: N,
    goal: N,
    neighbors: Nb,
    max_depth: usize,
) -> Vec<Vec<N>>
where
    N: Clone + Eq + Hash,
    Nb: FnMut(&N) -> It,
    It: IntoIterator<Item = N>,
{
    find_all_simple_paths(start, neighbors, |n| *n == goal, max_depth)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diamond(n: &i32) -> Vec<i32> {
        //   1
        //  / \
        // 0   3
        //  \ /
        //   2
        match *n {
            0 => vec![1, 2],
            1 => vec![0, 3],
            2 => vec![0, 3],
            3 => vec![1, 2],
            _ => vec![],
        }
    }

    #[test]
    fn dfs_finds_something() {
        let r = dfs(0, diamond, |n| *n == 3);
        assert!(r.found());
        assert!(r.distance_to(&3).is_some());
        let path = r.path_to(&3).unwrap();
        assert_eq!(path.first(), Some(&0));
        assert_eq!(path.last(), Some(&3));
    }

    #[test]
    fn all_simple_paths_diamond() {
        let paths = find_all_simple_paths_to(0, 3, diamond, usize::MAX);
        assert_eq!(paths.len(), 2);
        let mut sorted = paths;
        sorted.sort();
        assert_eq!(sorted[0], vec![0, 1, 3]);
        assert_eq!(sorted[1], vec![0, 2, 3]);
    }

    #[test]
    fn all_simple_paths_max_depth() {
        // depth 1 cannot reach 3 (needs 2 edges)
        let paths = find_all_simple_paths_to(0, 3, diamond, 1);
        assert!(paths.is_empty());
        let paths = find_all_simple_paths_to(0, 3, diamond, 2);
        assert_eq!(paths.len(), 2);
    }

    #[test]
    fn start_is_goal() {
        let paths = find_all_simple_paths(0, diamond, |n| *n == 0, 10);
        assert_eq!(paths, vec![vec![0]]);
    }
}
