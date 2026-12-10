use std::cmp::Reverse;

use indoc::indoc;
use itertools::Itertools;

use crate::aoc::input;
use crate::util::ParseIterExt;

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn parse(input: &str) -> Vec<u64> {
    input.lines().uints().collect_vec()
}

fn solve1(input: &str) -> u64 {
    let mut nums = parse(input);
    nums.sort_unstable();

    let mut counts = vec![];
    let mut iter = nums.into_iter();
    let mut cur = iter.next().unwrap();
    let mut count = 0;
    for n in iter {
        if cur == n {
            count += 1;
        } else {
            counts.push((cur, count));
            cur = n;
            count = 1;
        }
    }
    counts.push((cur, count));

    counts.sort_unstable_by_key(|e| Reverse(e.1));

    counts[0..3].iter().map(|&e| e.0).product()
}

#[test]
fn part2() {
    dbg!(solve2(&input!()));
}

fn solve2(input: &str) -> u64 {
    let mut nums = parse(input);
    nums.sort_unstable();

    let mut counts = vec![];
    let mut iter = nums.into_iter();
    let mut cur = iter.next().unwrap();
    let mut count = 0;
    for n in iter {
        if cur == n {
            count += 1;
        } else {
            counts.push((cur, count));
            cur = n;
            count = 1;
        }
    }
    counts.push((cur, count));

    counts.sort_unstable_by_key(|e| e.1);

    counts[0..3].iter().map(|&e| e.0).product()
}

const EXAMPLE: &str = indoc! {"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"};

#[test]
fn test_example() {
    assert_eq!(solve1(EXAMPLE), 186276);
}

#[test]
fn test_example2() {
    assert_eq!(solve2(EXAMPLE), 193050);
}
