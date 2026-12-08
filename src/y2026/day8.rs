use indoc::indoc;
use itertools::Itertools;
use num::integer::Roots;

use crate::aoc::input;

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn parse(input: &str) -> (&str, usize, usize) {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap();
    let start = lines
        .next()
        .unwrap()
        .strip_prefix("Password start: ")
        .unwrap()
        .parse()
        .unwrap();
    let len = lines
        .next()
        .unwrap()
        .strip_prefix("Password length: ")
        .unwrap()
        .parse()
        .unwrap();
    (seed, start, len)
}

fn solve1(input: &str) -> String {
    let (seed, start, len) = parse(input);
    let mut s = String::new();
    s.push_str(seed);
    let mut i = 1;
    while s.len() < start + len {
        let a = s[(i - 1)..(i * 2 - 1)].to_owned();
        for c in a.chars().rev() {
            s.push(c);
        }
        i += 1;
    }

    s[(start - 1)..start + len - 1].to_owned()
}

#[test]
fn part2() {
    dbg!(solve2(&input!()));
}

fn solve2(input: &str) -> String {
    let (seed, start, len) = parse(input);
    let s_len = seed.len();

    // 0-based
    let step = |mut x: usize| {
        while x >= s_len {
            let s = x - s_len; // S = num of chars appended
            // S = (2a + (n-1)d) * n / 2, in our case a=0, d=1
            // S = (n-1)*n/2 => n^2 - n - 2S = 0
            // Solving using quadratic: n = (-b + sqrt(b^2+4ac)) / 2
            #[expect(clippy::manual_div_ceil)]
            let n = (1 + (1 + 8 * s).sqrt()) / 2;
            // s is within range of step n..n+1
            // d is the offset within that block
            let d = s - (n * (n - 1) / 2);
            // step n reads from n-1..=n-1+n-1, backwards
            x = (n * 2 - 2) - d
        }
        x
    };

    (0..len)
        .map(|n| start + 100000000000000 + n - 1)
        .map(step)
        .map(|i| seed.chars().nth(i).unwrap())
        .join("")
}

const EXAMPLE: &str = indoc! {"
Seed: abcde
Password start: 60
Password length: 8
"};

#[test]
fn test_example() {
    assert_eq!(solve1(EXAMPLE), "dceacbed");
}

#[test]
fn test_example2() {
    assert_eq!(solve2(EXAMPLE), "edebcaac");
}
