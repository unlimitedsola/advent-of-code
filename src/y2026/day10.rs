use std::collections::{HashMap, hash_map::Entry};

use grid::Grid;
use indoc::indoc;
use itertools::Itertools;
use pathfinding::directed::{astar, bfs::bfs};

use crate::aoc::input;

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn parse(input: &str) -> Vec<Grid<u8>> {
    let mut grids = vec![];
    let mut lines = input.lines().peekable();
    loop {
        let b = lines.peek().is_some();
        if b {
            let grid = lines
                .by_ref()
                .take_while(|l| !l.is_empty())
                .map(|l| l.bytes().collect_vec())
                .collect_vec()
                .into();

            grids.push(grid);
        } else {
            break;
        }
    }
    grids
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
impl Direction {
    const ALL: &[Direction; 4] = &[
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];
    fn offset(&self) -> V2 {
        match self {
            Direction::Up => V2([-1, 0]),
            Direction::Down => V2([1, 0]),
            Direction::Left => V2([0, -1]),
            Direction::Right => V2([0, 1]),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct V2([isize; 2]);
impl V2 {
    fn add(&self, o: &Self) -> Self {
        V2([self.0[0] + o.0[0], self.0[1] + o.0[1]])
    }
    fn row(&self) -> isize {
        self.0[0]
    }
    fn col(&self) -> isize {
        self.0[1]
    }
}
impl From<(usize, usize)> for V2 {
    fn from(value: (usize, usize)) -> Self {
        V2([value.0 as isize, value.1 as isize])
    }
}

fn solve1(input: &str) -> usize {
    let grid = parse(input);
    grid.iter().map(solve_p1_grid).product()
}

fn solve_p1_grid(grid: &Grid<u8>) -> usize {
    let starts = grid
        .indexed_iter()
        .filter(|(_, c)| **c == b'@')
        .map(|t| V2::from(t.0))
        .collect_vec();
    let res = starts
        .iter()
        .map(|s| {
            bfs(
                s,
                |prev| {
                    Direction::ALL
                        .map(|d| prev.add(&d.offset()))
                        .into_iter()
                        .filter(|p| grid.get(p.row(), p.col()).is_some_and(|c| *c != b'#'))
                },
                |prev| grid.get(prev.row(), prev.col()) == Some(&b'S'),
            )
            .unwrap()
        })
        .collect_vec();

    res.into_iter().map(|v| v.len() - 1).sum()
}

#[test]
fn part2() {
    dbg!(solve2(&input!()));
}

fn solve2(input: &str) -> usize {
    let grid = parse(input);
    grid.iter().map(solve_p2_grid).product()
}

fn bfs_reach_dist(grid: &Grid<u8>, start: V2) -> HashMap<V2, usize> {
    let mut seen = HashMap::new();
    let mut queue = vec![start];
    let mut next = vec![];
    let mut dist = 0;
    loop {
        for robot in queue.drain(..) {
            match seen.entry(robot) {
                Entry::Occupied(_) => continue,
                Entry::Vacant(e) => e.insert(dist),
            };

            for dir in Direction::ALL {
                let p = robot.add(&dir.offset());
                if grid.get(p.row(), p.col()).is_some_and(|c| *c != b'#') {
                    next.push(p);
                }
            }
        }
        dist += 1;
        if next.is_empty() {
            break;
        }
        (next, queue) = (queue, next)
    }
    seen
}

fn solve_p2_grid(grid: &Grid<u8>) -> usize {
    let robots = grid
        .indexed_iter()
        .filter(|(_, c)| **c == b'@')
        .map(|t| V2::from(t.0))
        .collect_vec();
    let goals = grid
        .indexed_iter()
        .filter(|(_, c)| **c == b'S')
        .map(|t| V2::from(t.0))
        .collect_vec();

    let dists = goals.iter().map(|s| bfs_reach_dist(grid, *s)).collect_vec();

    let dists = dists
        .into_iter()
        .map(|m| {
            let robot = m
                .iter()
                .find(|(k, _)| grid.get(k.row(), k.col()) == Some(&b'@'))
                .unwrap();
            let ri = robots.iter().enumerate().find(|p| p.1 == robot.0).unwrap();
            (ri.0, m)
        })
        .sorted_by_key(|e| e.0)
        .map(|e| e.1)
        .collect_vec();

    let res = astar::astar(
        &robots,
        |robots| {
            Direction::ALL
                .map(|d| {
                    robots
                        .iter()
                        .map(|prev| {
                            let next = prev.add(&d.offset());
                            if grid.get(next.row(), next.col()).is_some_and(|c| *c != b'#') {
                                next
                            } else {
                                *prev
                            }
                        })
                        .collect_vec()
                })
                .map(|c| (c, 1usize))
        },
        |robots| {
            robots
                .iter()
                .enumerate()
                .map(|(i, p)| dists[i].get(p).copied().unwrap())
                .max()
                .unwrap_or(0)
        },
        |robots| {
            robots
                .iter()
                .all(|r| grid.get(r.row(), r.col()) == Some(&b'S'))
        },
    )
    .unwrap();

    println!("{}", res.0.len() - 1);
    res.0.len() - 1
}

const EXAMPLE: &str = indoc! {"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"};

#[test]
fn test_example() {
    assert_eq!(solve1(EXAMPLE), 48384);
}

#[test]
fn test_example2() {
    assert_eq!(solve2(EXAMPLE), 21 * 16 * 34);
}
