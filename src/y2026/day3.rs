use grid::Grid;
use indoc::indoc;
use itertools::Itertools;

use crate::aoc::input;

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn parse_grid(input: &str) -> Grid<char> {
    input
        .trim()
        .lines()
        .map(|l| l.trim().chars().collect_vec())
        .collect_vec()
        .into()
}

fn parse(input: &str) -> Grid<char> {
    parse_grid(input)
}

fn solve1(input: &str) -> u64 {
    let grid = parse(input);
    let mut count = 0;
    for ((x, y), &c) in grid.indexed_iter() {
        if c != '#' {
            continue;
        }
        for zy in (y + 1)..grid.size().1 {
            let &c = grid.get(x, zy).unwrap();
            if c != '#' {
                continue;
            }
            if check_sqaure1(&grid, x, y, zy) {
                count += 1;
            }
        }
    }
    count
}

fn check_sqaure1(grid: &Grid<char>, x: usize, y1: usize, y2: usize) -> bool {
    let d = y2 - y1;
    grid.get(x + d, y1).is_some_and(|&c| c == '#') && grid.get(x + d, y2).is_some_and(|&c| c == '#')
}

#[test]
fn part2() {
    dbg!(solve2(&input!()));
}

fn solve2(input: &str) -> u64 {
    let grid = parse(input);
    let trees = grid
        .indexed_iter()
        .filter(|&(_, &c)| c == '#')
        .map(|(loc, _)| loc)
        .collect_vec();
    trees
        .iter()
        .tuple_combinations()
        .filter(|&(&a, &b)| check_sqaure2(&grid, a, b))
        .count() as u64
}

fn check_sqaure2(grid: &Grid<char>, (x1, y1): (usize, usize), (x2, y2): (usize, usize)) -> bool {
    if y1 >= y2 {
        return false;
    }
    let d = ((x2 - x1), (y2 - y1));
    if y1 < d.0 || y2 < d.0 {
        return false;
    }
    let p1 = (x1 + d.1, y1 - d.0);
    let p2 = (x2 + d.1, y2 - d.0);
    grid.get(p1.0, p1.1).is_some_and(|&c| c == '#')
        && grid.get(p2.0, p2.1).is_some_and(|&c| c == '#')
}

#[test]
fn test_example() {
    const EXAMPLE: &str = indoc! {"
#####
#####
#####
#####
#####
"};
    assert_eq!(solve1(EXAMPLE), 30);
}

#[test]
fn test_example2() {
    const EXAMPLE: &str = indoc! {"
#######
#######
#######
#######
#######
#######
#######
"};
    assert_eq!(solve2(EXAMPLE), 196);
}
