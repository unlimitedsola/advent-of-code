use indoc::indoc;
use itertools::Itertools;

use crate::aoc::input;

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn parse(input: &str) -> Vec<u8> {
    input.lines().exactly_one().unwrap().bytes().collect_vec()
}

const COLORS: &[u8] = b"roygbv";

fn solve1(input: &str) -> u64 {
    let insts = parse(input);

    step(&insts)
}

fn step(insts: &[u8]) -> u64 {
    let mut steps = 0;

    let mut cur = 0;
    for &i in insts {
        steps += 1;
        cur += 1;
        cur %= COLORS.len();
        while COLORS[cur] != i {
            steps += 1;
            cur += 1;
            cur %= COLORS.len();
        }
    }
    steps
}

#[test]
fn part2() {
    dbg!(solve2(&input!()));
}

fn order(b: u8) -> u8 {
    match b {
        b'r' => 0,
        b'o' => 5,
        b'y' => 4,
        b'g' => 3,
        b'b' => 2,
        b'v' => 1,
        _ => unreachable!(),
    }
}

fn solve2(input: &str) -> u64 {
    let mut insts = parse(input);
    insts.sort_unstable_by_key(|&e| order(e));
    step(&insts)
}

const EXAMPLE: &str = indoc! {"
roygbv
"};

#[test]
fn test_example() {
    assert_eq!(solve1(EXAMPLE), 11);
}

#[test]
fn test_example2() {
    assert_eq!(solve2("vrvbvg"), 33);
}
