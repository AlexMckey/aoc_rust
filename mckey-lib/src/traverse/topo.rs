//! Topological sort (Kahn).

use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;

/// Topological order of a directed graph.
///
/// `successors(u)` = nodes `v` with edge `u → v` (**u before v** in a valid order).
/// Returns `None` if a cycle is detected.
///
/// Kahn's algorithm O(V+E). Nodes are inferred from `nodes` plus any successor endpoints.
pub fn topological_sort<N, Succ, It>(
    nodes: impl IntoIterator<Item = N>,
    mut successors: Succ,
) -> Option<Vec<N>>
where
    N: Clone + Eq + Hash,
    Succ: FnMut(&N) -> It,
    It: IntoIterator<Item = N>,
{
    let mut all: HashSet<N> = nodes.into_iter().collect();
    let mut succ: HashMap<N, Vec<N>> = HashMap::new();

    // First pass: expand all with known nodes' successors
    let seeds: Vec<N> = all.iter().cloned().collect();
    for u in seeds {
        let vs: Vec<N> = successors(&u).into_iter().collect();
        for v in &vs {
            all.insert(v.clone());
        }
        succ.insert(u, vs);
    }
    // Successors for nodes only discovered as endpoints
    let extras: Vec<N> = all
        .iter()
        .filter(|n| !succ.contains_key(*n))
        .cloned()
        .collect();
    for u in extras {
        let vs: Vec<N> = successors(&u).into_iter().collect();
        for v in &vs {
            all.insert(v.clone());
        }
        succ.insert(u, vs);
    }
    // Newly discovered from extras
    let more: Vec<N> = all
        .iter()
        .filter(|n| !succ.contains_key(*n))
        .cloned()
        .collect();
    for u in more {
        let vs: Vec<N> = successors(&u).into_iter().collect();
        succ.insert(u, vs);
    }

    let mut indeg: HashMap<N, usize> = all.iter().map(|n| (n.clone(), 0)).collect();
    for vs in succ.values() {
        for v in vs {
            *indeg.entry(v.clone()).or_insert(0) += 1;
        }
    }

    let mut q: VecDeque<N> = indeg
        .iter()
        .filter(|(_, d)| **d == 0)
        .map(|(n, _)| n.clone())
        .collect();

    let mut order = Vec::with_capacity(all.len());
    while let Some(u) = q.pop_front() {
        order.push(u.clone());
        if let Some(vs) = succ.get(&u) {
            for v in vs {
                if let Some(d) = indeg.get_mut(v) {
                    *d -= 1;
                    if *d == 0 {
                        q.push_back(v.clone());
                    }
                }
            }
        }
    }

    if order.len() == all.len() {
        Some(order)
    } else {
        None
    }
}

/// Topological sort from directed edges `(from, to)` meaning `from → to` (from before to).
/// Nodes are inferred from endpoints. `None` if cycle.
pub fn topological_sort_from_edges<N>(edges: impl IntoIterator<Item = (N, N)>) -> Option<Vec<N>>
where
    N: Clone + Eq + Hash,
{
    let mut succ: HashMap<N, Vec<N>> = HashMap::new();
    let mut nodes: HashSet<N> = HashSet::new();
    for (u, v) in edges {
        nodes.insert(u.clone());
        nodes.insert(v.clone());
        succ.entry(u).or_default().push(v.clone());
        succ.entry(v).or_default();
    }
    topological_sort(nodes, |n| succ.get(n).cloned().unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_chain() {
        let order = topological_sort_from_edges([(1, 2), (2, 3), (3, 4)]).unwrap();
        assert_eq!(order, vec![1, 2, 3, 4]);
    }

    #[test]
    fn diamond_dag() {
        // 0 → 1 → 3
        // 0 → 2 → 3
        let order = topological_sort_from_edges([(0, 1), (0, 2), (1, 3), (2, 3)]).unwrap();
        assert_eq!(order[0], 0);
        assert_eq!(order[3], 3);
        let pos: HashMap<_, _> = order.iter().enumerate().map(|(i, n)| (*n, i)).collect();
        assert!(pos[&1] < pos[&3]);
        assert!(pos[&2] < pos[&3]);
    }

    #[test]
    fn cycle_returns_none() {
        assert!(topological_sort_from_edges([(1, 2), (2, 3), (3, 1)]).is_none());
    }

    #[test]
    fn successors_callback() {
        let nodes = [0, 1, 2];
        let order = topological_sort(nodes, |n| match *n {
            0 => vec![1],
            1 => vec![2],
            _ => vec![],
        })
        .unwrap();
        assert_eq!(order, vec![0, 1, 2]);
    }

    #[test]
    fn empty() {
        let order: Option<Vec<i32>> = topological_sort_from_edges([]);
        assert_eq!(order, Some(vec![]));
    }
}
