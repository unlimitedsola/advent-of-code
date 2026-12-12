use std::collections::{HashMap, HashSet};

use grid::Grid;
use indoc::indoc;
use itertools::Itertools;
use pathfinding::directed::bfs::bfs;
use rustworkx_core::petgraph::algo::dijkstra;
use rustworkx_core::petgraph::graphmap::UnGraphMap;

use crate::aoc::input;
use crate::util::{Dir, GridExt, ParseExt, Pos};

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn parse(input: &str) -> HashMap<u8, [Grid<u8>; 2]> {
    input
        .split("\n\n\n")
        .map(|r| {
            let [name, recur, mundane] = r.blocks().collect_array().unwrap();
            let name = name
                .strip_prefix("Room \"")
                .unwrap()
                .strip_suffix("\":")
                .unwrap()
                .as_bytes()[0];
            let map = [recur.grid(), mundane.grid()];
            (name, map)
        })
        .collect()
}

type MapGraph = UnGraphMap<(Dir, usize), usize>;

fn solve1(input: &str) -> usize {
    let maps = parse(input);
    let msz = maps[&b'T'][0].size().0;
    let mut graphs: HashMap<u8, MapGraph> = maps
        .iter()
        .map(|(&name, rooms)| {
            let dists = dist_map(&rooms[1]);
            (name, dists)
        })
        .collect();
    let mut sz = 1;
    for _ in 0..9 {
        let ng = maps
            .iter()
            .map(|(r, m)| (*r, recurse(&m[0], &graphs, sz)))
            .collect();
        graphs = ng;
        sz *= msz;
    }
    dbg!(graphs[&b'T'].edge_count());
    graphs[&b'T']
        .all_edges()
        .filter(|(a, b, _)| a.0 == b.0.opposite() && [Dir::Left, Dir::Right].contains(&a.0))
        .map(|e| e.2)
        .copied()
        .sorted()
        .min()
        .unwrap()
}

fn recurse(rr: &Grid<u8>, maps: &HashMap<u8, MapGraph>, sz: usize) -> MapGraph {
    let (sr, sc) = rr.size();
    assert!(sr == sc);

    let mut entrances = HashSet::new();

    type InnerGraph = UnGraphMap<(Pos, (Dir, usize)), usize>;
    let mut g = InnerGraph::new();
    // import inner room edges
    for (p, r) in rr.pos_iter() {
        let edge = pos2edge(p, sr, sc);
        let mg = &maps[r];
        for (a, b, &w) in mg.all_edges() {
            g.add_edge((p, a), (p, b), w);
            if edge == Some(a.0) {
                entrances.insert((p, a));
            }
            if edge == Some(b.0) {
                entrances.insert((p, b));
            }
        }
    }

    // connect rooms
    for (pa, ra) in rr.pos_iter() {
        for d in Dir::ALL {
            let pb = pa + d;
            let Some(rb) = rr.at(pb) else {
                continue;
            };
            let ea = maps[ra].nodes().filter(|n| n.0 == d).collect_vec();
            let eb = maps[rb]
                .nodes()
                .filter(|n| n.0 == d.opposite())
                .collect_vec();

            for e in ea.into_iter().merge_join_by(eb, |a, b| a.1.cmp(&b.1)) {
                match e {
                    itertools::EitherOrBoth::Left(_) => continue,
                    itertools::EitherOrBoth::Right(_) => continue,
                    itertools::EitherOrBoth::Both(a, b) => {
                        g.add_edge((pa, a), (pb, b), 1);
                    }
                }
            }
        }
    }

    // calc shortest path
    let edges = entrances
        .into_iter()
        .array_combinations()
        .map(|[a, b]| {
            let w = dijkstra(&g, a, Some(b), |(_, _, w)| *w);
            ([a, b], w.get(&b).copied())
        })
        .collect_vec();

    let mut rg = MapGraph::new();
    for ([(ap, (ad, ao)), (bp, (bd, bo))], w) in edges {
        let Some(w) = w else {
            continue;
        };
        let a = (ad, edge_index(ad, ap) * sz + ao);
        let b = (bd, edge_index(bd, bp) * sz + bo);
        rg.add_edge(a, b, w);
        dbg!(a, b, w);
    }
    rg
}

fn edge_index(d: Dir, p: Pos) -> usize {
    (match d {
        Dir::Up => p.c,
        Dir::Right => p.r,
        Dir::Down => p.c,
        Dir::Left => p.r,
    }) as usize
}

fn pos2edge(p: Pos, sr: usize, sc: usize) -> Option<Dir> {
    if p.r == 0 {
        Some(Dir::Up)
    } else if p.c == 0 {
        Some(Dir::Left)
    } else if p.r + 1 == sr as isize {
        Some(Dir::Down)
    } else if p.c + 1 == sc as isize {
        Some(Dir::Right)
    } else {
        None
    }
}

fn dist_map(room: &Grid<u8>) -> MapGraph {
    let mut g = UnGraphMap::new();
    let (sr, sc) = room.size();
    assert!(sr == sc);
    let door = |dir: Dir| match dir {
        Dir::Up => Pos::from_usize(0, sc / 2),
        Dir::Right => Pos::from_usize(sr / 2, sc - 1),
        Dir::Down => Pos::from_usize(sr - 1, sc / 2),
        Dir::Left => Pos::from_usize(sr / 2, 0),
    };
    for [&a, &b] in Dir::ALL.iter().array_combinations() {
        let [ad, bd] = [a, b].map(door);
        let path = bfs(
            &ad,
            |&prev| {
                room.neighbors4(prev)
                    .filter(|(_, c)| **c == b'.')
                    .map(|v| v.0)
            },
            |&prev| prev == bd,
        );
        if let Some(path) = path {
            g.add_edge((a, 0usize), (b, 0usize), path.len() - 1);
        }
    }
    g
}

const EXAMPLE: &str = indoc! {r#"
Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#};

#[test]
fn test_example1() {
    assert_eq!(solve1(EXAMPLE), 19472200);
}

fn example(input: &str) -> usize {
    let maps = parse(input);
    let graphs: HashMap<u8, MapGraph> = maps
        .iter()
        .map(|(&name, rooms)| {
            let dists = dist_map(&rooms[1]);
            (name, dists)
        })
        .collect();
    let res = recurse(&maps[&b'T'][0], &graphs, 1);
    dbg!(res.edge_count());
    dbg!(res.all_edges().collect_vec());
    res.all_edges()
        .filter(|(a, b, _)| a.0 == b.0.opposite() && [Dir::Left, Dir::Right].contains(&a.0))
        .map(|e| e.2)
        .copied()
        .sorted()
        .min()
        .unwrap()
}

#[test]
fn test_example() {
    assert_eq!(example(EXAMPLE), 40);
}
