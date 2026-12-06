use indoc::indoc;
use num::integer::Roots;
use rustworkx_core::{
    petgraph::{graphmap::UnGraphMap, visit::NodeIndexable},
    shortest_path::distance_matrix,
};
use std::{collections::HashMap, hash::RandomState};

use itertools::Itertools;

use crate::aoc::input;

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn parse(input: &str) -> Vec<(u64, Vec<u64>)> {
    input
        .lines()
        .map(|l| {
            let (a, b) = l.split_once('-').unwrap();
            let a = a.parse().unwrap();
            let b = b.split(',').map(|n| n.parse().unwrap()).collect_vec();
            (a, b)
        })
        .collect_vec()
}

fn solve1(input: &str) -> u64 {
    let edges = parse(input);
    let mut g = UnGraphMap::<_, _, RandomState>::new();
    for e in &edges {
        g.add_node(e.0);
        for ee in &e.1 {
            g.add_node(*ee);
        }
        for ee in &e.1 {
            g.add_edge(e.0, *ee, ());
        }
    }
    let dm = distance_matrix(&g, 300, false, f64::MAX);
    let md = dm
        .outer_iter()
        .enumerate()
        .min_by_key(|nn| nn.1.iter().map(|&f| f as u64).max().unwrap())
        .unwrap();

    g.from_index(md.0)
}

#[test]
fn part2() {
    dbg!(solve2(&input!(), COORDS, 2026));
}

const COORDS: &[[i64; 2]; 3] = &[[47, 30], [29, 59], [56, 35]];
const DIRS: &[[i64; 2]; 4] = &[[1, 0], [0, 1], [-1, 0], [0, -1]];

fn solve2(input: &str, coords: &[[i64; 2]; 3], target: u64) -> [i64; 2] {
    let edges = parse(input);
    let mut g = UnGraphMap::<_, _, RandomState>::new();
    for e in &edges {
        g.add_node(e.0);
        for ee in &e.1 {
            g.add_node(*ee);
        }
        for ee in &e.1 {
            g.add_edge(e.0, *ee, ());
        }
    }
    let dm = distance_matrix(&g, 300, false, f64::MAX);
    let dm = dm.mapv_into_any(|f| f as u64);

    let dim = g.node_count().sqrt();
    let corners = g
        .nodes()
        .filter(|&n| g.neighbors(n).count() == 2)
        .collect_vec();
    assert!(corners.len() == 4);

    for &topleft in &corners {
        let oppo = dm
            .row(g.to_index(topleft))
            .iter()
            .enumerate()
            .max_by_key(|e| e.1)
            .unwrap()
            .0;
        let oppo = g.from_index(oppo);

        let other_corners = corners
            .iter()
            .copied()
            .filter(|&c| c != topleft && c != oppo)
            .collect_vec();

        let d2tl = dm.row(g.to_index(topleft));

        for other in other_corners {
            // use another corner to constrain the placement order
            let d2other = dm.row(g.to_index(other));
            let mut order = g.nodes().collect_vec();
            order.sort_by_key(|&n| {
                let i = g.to_index(n);
                (d2tl[i], d2other[i])
            });

            for &[dx, dy] in DIRS {
                for [rx, ry] in [[dy, -dx], [-dy, dx]] {
                    let mut map = HashMap::new();
                    map.insert(topleft, [0, 0]);

                    let mut cur = order.iter().copied();
                    let dim = dim as i64;
                    // place based on distance from topleft
                    for di in 0..(dim * 2) {
                        for dj in 0..=di {
                            let x = di - dj;
                            let y = dj;
                            if x >= dim || y >= dim {
                                continue;
                            }
                            let pos = [dx * x + rx * y, dy * x + ry * y];
                            map.insert(cur.next().unwrap(), pos);
                        }
                    }
                    assert!(cur.next().is_none());
                    let offset1 = offset(map[&1], coords[0]);
                    let offset2 = offset(map[&2], coords[1]);
                    let offset3 = offset(map[&3], coords[2]);
                    if offset1 != offset2 {
                        continue;
                    }
                    assert!(offset1 == offset3);
                    let pos = offset(map[&target], offset1);
                    return pos;
                }
            }
        }
    }
    unreachable!()
}

fn offset([ax, ay]: [i64; 2], [bx, by]: [i64; 2]) -> [i64; 2] {
    [ax - bx, ay - by]
}

const EXAMPLE: &str = indoc! {"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"};

const EXAMPLE_COORDS: &[[i64; 2]; 3] = &[[11, 20], [10, 22], [12, 20]];

#[test]
fn test_example() {
    assert_eq!(solve1(EXAMPLE), 6);
}

#[test]
fn test_example2() {
    assert_eq!(solve2(EXAMPLE, EXAMPLE_COORDS, 7), [12, 22]);
}
