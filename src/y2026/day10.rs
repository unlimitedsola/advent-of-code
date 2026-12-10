use grid::Grid;
use indoc::indoc;
use itertools::Itertools;
use pathfinding::directed::{astar, bfs::bfs};

use crate::aoc::input;
use crate::util::{Dir, GridExt, ParseExt, ParseIterExt, bfs_distances};

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn solve1(input: &str) -> usize {
    let grids = input.blocks().byte_grids().collect_vec();
    grids.iter().map(solve_p1_grid).product()
}

fn solve_p1_grid(grid: &Grid<u8>) -> usize {
    let starts = grid.find_all(&b'@').collect_vec();
    let res = starts
        .iter()
        .map(|s| {
            bfs(
                s,
                |&prev| {
                    grid.neighbors4(prev)
                        .filter(|&(_, &c)| c != b'#')
                        .map(|(p, _)| p)
                },
                |&prev| grid.at(prev) == Some(&b'S'),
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
    let grids = input.blocks().byte_grids().collect_vec();
    grids.iter().map(solve_p2_grid).product()
}

fn solve_p2_grid(grid: &Grid<u8>) -> usize {
    let robots = grid.find_all(&b'@').collect_vec();
    let goals = grid.find_all(&b'S').collect_vec();

    let dists = goals
        .iter()
        .map(|&s| {
            bfs_distances([s], |&p| {
                grid.neighbors4(p)
                    .filter(|&(_, &c)| c != b'#')
                    .map(|(np, _)| np)
            })
        })
        .collect_vec();

    let dists = dists
        .into_iter()
        .map(|m| {
            let robot = m.iter().find(|&(&k, _)| grid.at(k) == Some(&b'@')).unwrap();
            let ri = robots.iter().enumerate().find(|p| p.1 == robot.0).unwrap();
            (ri.0, m)
        })
        .sorted_by_key(|e| e.0)
        .map(|e| e.1)
        .collect_vec();

    let res = astar::astar(
        &robots,
        |robots| {
            Dir::ALL
                .map(|d| {
                    robots
                        .iter()
                        .map(|&prev| {
                            let next = prev + d;
                            if grid.at(next).is_some_and(|&c| c != b'#') {
                                next
                            } else {
                                prev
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
        |robots| robots.iter().all(|&r| grid.at(r) == Some(&b'S')),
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
