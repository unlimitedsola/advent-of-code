use grid::Grid;
use indoc::indoc;
use itertools::Itertools;

use crate::aoc::input;
use crate::util::{GridExt, ParseExt, Pos};

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn solve1(input: &str) -> u64 {
    let grid = input.grid();
    let mut count = 0;
    for p in grid.find_all(&b'#') {
        for c2 in (p.c + 1)..(grid.cols() as isize) {
            if grid.at(Pos { r: p.r, c: c2 }) == Some(&b'#') && check_square1(&grid, p, c2) {
                count += 1;
            }
        }
    }
    count
}

fn check_square1(grid: &Grid<u8>, p: Pos, c2: isize) -> bool {
    let d = c2 - p.c;
    grid.at(Pos { r: p.r + d, c: p.c }) == Some(&b'#')
        && grid.at(Pos { r: p.r + d, c: c2 }) == Some(&b'#')
}

#[test]
fn part2() {
    dbg!(solve2(&input!()));
}

fn solve2(input: &str) -> u64 {
    let grid = input.grid();
    let trees = grid.find_all(&b'#').collect_vec();
    trees
        .into_iter()
        .array_combinations()
        .filter(|&[a, b]| check_square2(&grid, a, b))
        .count() as u64
}

fn check_square2(grid: &Grid<u8>, a: Pos, b: Pos) -> bool {
    if a.c >= b.c {
        return false;
    }
    let d = b - a;
    let step = Pos { r: d.c, c: -d.r };
    grid.at(a + step) == Some(&b'#') && grid.at(b + step) == Some(&b'#')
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
