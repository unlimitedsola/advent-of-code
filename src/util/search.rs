//! Generic unweighted graph traversal utilities (BFS distances and flood fill).

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;

/// Computes shortest unweighted distances from `starts` to all reachable nodes.
///
/// Duplicate entries in `starts` are deduplicated at distance `0`.
pub fn bfs_distances<N, FN, IN>(
    starts: impl IntoIterator<Item = N>,
    mut successors: FN,
) -> HashMap<N, usize>
where
    N: Eq + Hash + Clone,
    FN: FnMut(&N) -> IN,
    IN: IntoIterator<Item = N>,
{
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();

    for start in starts {
        if let Entry::Vacant(entry) = dist.entry(start) {
            let queued = entry.key().clone();
            entry.insert(0);
            queue.push_back(queued);
        }
    }

    while let Some(node) = queue.pop_front() {
        let d = dist[&node];
        for next in successors(&node) {
            if let Entry::Vacant(entry) = dist.entry(next) {
                let queued = entry.key().clone();
                entry.insert(d + 1);
                queue.push_back(queued);
            }
        }
    }

    dist
}

/// Returns the set of all nodes reachable from `start` via depth-first traversal.
pub fn flood_fill<N, FN, IN>(start: N, mut successors: FN) -> HashSet<N>
where
    N: Eq + Hash + Clone,
    FN: FnMut(&N) -> IN,
    IN: IntoIterator<Item = N>,
{
    let mut visited = HashSet::new();
    visited.insert(start.clone());
    let mut stack = vec![start];

    while let Some(node) = stack.pop() {
        for next in successors(&node) {
            if visited.insert(next.clone()) {
                stack.push(next);
            }
        }
    }

    visited
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bfs_single_and_multi_source_with_walls_and_cycles() {
        // 3x4 grid with `#` walls and an isolated `.` at (2, 3):
        // ..#.
        // .#..
        // ..#.
        let rows = ["..#.", ".#..", "..#."];
        let is_open = |(r, c): (isize, isize)| -> bool {
            usize::try_from(r)
                .ok()
                .and_then(|ru| rows.get(ru))
                .and_then(|row| {
                    usize::try_from(c)
                        .ok()
                        .and_then(|cu| row.as_bytes().get(cu))
                })
                .is_some_and(|&b| b == b'.')
        };
        let neighbors = |&(r, c): &(isize, isize)| {
            [(-1, 0), (0, 1), (1, 0), (0, -1)]
                .into_iter()
                .map(move |(dr, dc)| (r + dr, c + dc))
                .filter(|&p| is_open(p))
        };

        let single = bfs_distances([(0, 0)], neighbors);
        assert_eq!(single.get(&(0, 0)), Some(&0));
        assert_eq!(single.get(&(0, 1)), Some(&1));
        assert_eq!(single.get(&(2, 1)), Some(&3));
        assert_eq!(single.get(&(0, 3)), None);
        assert_eq!(single.get(&(2, 3)), None);

        // Multi-source with duplicate start and two components.
        let multi = bfs_distances([(0, 0), (0, 0), (0, 3)], neighbors);
        assert_eq!(multi.get(&(0, 0)), Some(&0));
        assert_eq!(multi.get(&(0, 3)), Some(&0));
        assert_eq!(multi.get(&(1, 3)), Some(&1));
        assert_eq!(multi.get(&(1, 2)), Some(&2));
        assert_eq!(multi.get(&(2, 3)), Some(&2));

        let empty = bfs_distances(std::iter::empty::<(isize, isize)>(), neighbors);
        assert!(empty.is_empty());
    }

    #[test]
    fn flood_fill_disconnected_and_cyclic() {
        let edges = |&n: &u8| -> Vec<u8> {
            match n {
                0 => vec![1, 2],
                1 => vec![0, 2],
                2 => vec![0, 1],
                3 => vec![4],
                4 => vec![3],
                _ => vec![],
            }
        };

        assert_eq!(flood_fill(0, edges), HashSet::from([0, 1, 2]));
        assert_eq!(flood_fill(3, edges), HashSet::from([3, 4]));
    }
}
