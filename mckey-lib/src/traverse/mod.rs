//! Graph search for Advent of Code: BFS, Dijkstra, A\*, DFS, topo sort.
//!
//! Algorithms are **generic over the node type** (`Pos`, `(Pos, Dir)`, …) and take
//! a **neighbors callback** at the call site. Map-aware steps use
//! [`Grid::near`](crate::grid::Grid::near) / [`MapGrid::near`](crate::grid::MapGrid::near)
//! — nothing here hangs search methods on grid storage.
//!
//! # Surface
//!
//! | API | Role |
//! |-----|------|
//! | [`PathResult`] | `dist` / `prev` / path helpers |
//! | [`bfs`] / [`bfs_multi`] | unweighted shortest path or full flood |
//! | [`flood`] / [`flood_multi`] | reachable set |
//! | [`components`] | connected components |
//! | [`count_shortest_paths`] / [`all_shortest_paths`] | unweighted path counts / lists |
//! | [`dijkstra`] / [`astar`] | non-negative weighted shortest path |
//! | [`dfs`] / [`find_all_simple_paths`] | discovery / simple-path enum (not shortest) |
//! | [`topological_sort`] | Kahn; `None` on cycle |
//!
//! # With `Grid::near`
//!
//! ```
//! use mckey_lib::geometry::{Dir, Pos};
//! use mckey_lib::grid::Grid;
//! use mckey_lib::traverse::{bfs, dijkstra, flood};
//!
//! let g = Grid::from_lines(["S.#", "..E"]).unwrap();
//! let start = g.find(|c| *c == 'S').unwrap();
//! let end = g.find(|c| *c == 'E').unwrap();
//! let open = |p: &Pos| g.near(*p, &Dir::AXIS, |_, c| *c != '#');
//!
//! let r = bfs(start, open, |n, _| *n == end);
//! assert_eq!(r.distance_to(&end), Some(3));
//! assert_eq!(flood(start, open).len(), 5);
//!
//! let w = |p: &Pos| open(p).map(|n| (n, 1i64));
//! assert_eq!(dijkstra(start, w, |n, _| *n == end).distance_to(&end), Some(3));
//! ```
//!
//! Own implementation (Kotlin-style free functions + [`PathResult`]).
//! Crate `pathfinding` is not used as the core.

mod bfs;
mod dfs;
mod dijkstra;
mod result;
mod topo;

pub use bfs::{
    all_shortest_paths, bfs, bfs_multi, components, count_shortest_paths, flood, flood_multi,
};
pub use dfs::{dfs, find_all_simple_paths, find_all_simple_paths_to};
pub use dijkstra::{astar, dijkstra};
pub use result::PathResult;
pub use topo::{topological_sort, topological_sort_from_edges};
