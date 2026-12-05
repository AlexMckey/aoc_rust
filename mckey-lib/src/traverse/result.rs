//! Result of a graph search / flood (`bfs`, `dijkstra`, …).

use std::collections::HashMap;
use std::hash::Hash;

/// Outcome of a traversal over nodes of type `N`.
///
/// - [`goal`](Self::goal) — first node that matched `is_goal`, or `None` for a full flood.
/// - [`dist`](Self::dist) — cost (unweighted distance for BFS) from the start(s) to each reached node.
/// - [`prev`](Self::prev) — predecessor map for path reconstruction; starts have no entry.
///
/// # Contracts
///
/// - Every start is in `dist` with cost `0`.
/// - `path_to(start)` yields `Some(vec![start])`.
/// - Unreachable nodes are absent from `dist` / return `None` from helpers.
#[derive(Clone, Debug)]
pub struct PathResult<N> {
    /// First node that satisfied the goal predicate, if any.
    pub goal: Option<N>,
    /// Distance / cost from the start set.
    pub dist: HashMap<N, i64>,
    /// Predecessor of each non-start node on a shortest path.
    pub prev: HashMap<N, N>,
}

impl<N: Eq + Hash + Clone> PathResult<N> {
    /// Whether a goal node was found (`goal.is_some()`).
    #[inline]
    pub fn found(&self) -> bool {
        self.goal.is_some()
    }

    /// Cost from the start set to `node`, if reached.
    #[inline]
    pub fn distance_to(&self, node: &N) -> Option<i64> {
        self.dist.get(node).copied()
    }

    /// Reconstruct the path from a start to `node` (inclusive), if reachable.
    pub fn path_to(&self, node: &N) -> Option<Vec<N>> {
        if !self.dist.contains_key(node) {
            return None;
        }
        let mut path = Vec::new();
        let mut cur = node.clone();
        loop {
            path.push(cur.clone());
            match self.prev.get(&cur) {
                Some(p) => cur = p.clone(),
                None => break,
            }
        }
        path.reverse();
        Some(path)
    }

    /// Path to [`goal`](Self::goal), if a goal was found and is reachable.
    pub fn path_to_goal(&self) -> Option<Vec<N>> {
        self.goal.as_ref().and_then(|g| self.path_to(g))
    }

    /// Path nodes paired with cumulative cost from the start set.
    pub fn path_with_costs(&self, node: &N) -> Option<Vec<(N, i64)>> {
        let path = self.path_to(node)?;
        Some(
            path.into_iter()
                .map(|n| {
                    let d = self.dist[&n];
                    (n, d)
                })
                .collect(),
        )
    }

    /// [`path_with_costs`](Self::path_with_costs) for the goal node, if any.
    pub fn path_with_costs_to_goal(&self) -> Option<Vec<(N, i64)>> {
        self.goal.as_ref().and_then(|g| self.path_with_costs(g))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_result() -> PathResult<i32> {
        // 0 -> 1 -> 2 -> 3
        let mut dist = HashMap::new();
        dist.insert(0, 0);
        dist.insert(1, 1);
        dist.insert(2, 2);
        dist.insert(3, 3);
        let mut prev = HashMap::new();
        prev.insert(1, 0);
        prev.insert(2, 1);
        prev.insert(3, 2);
        PathResult {
            goal: Some(3),
            dist,
            prev,
        }
    }

    #[test]
    fn path_to_start_and_goal() {
        let r = line_result();
        assert!(r.found());
        assert_eq!(r.path_to(&0), Some(vec![0]));
        assert_eq!(r.path_to(&3), Some(vec![0, 1, 2, 3]));
        assert_eq!(r.path_to_goal(), Some(vec![0, 1, 2, 3]));
        assert_eq!(r.distance_to(&3), Some(3));
        assert_eq!(r.distance_to(&9), None);
        assert_eq!(r.path_to(&9), None);
    }

    #[test]
    fn path_with_costs() {
        let r = line_result();
        assert_eq!(r.path_with_costs(&2), Some(vec![(0, 0), (1, 1), (2, 2)]));
        assert_eq!(
            r.path_with_costs_to_goal(),
            Some(vec![(0, 0), (1, 1), (2, 2), (3, 3)])
        );
    }
}
