use itertools::Itertools;

use crate::aoc::input;

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn parse(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|s| s.as_bytes().to_vec()).collect_vec()
}

fn solve1(input: &str) -> u64 {
    let cases = parse(input);
    let mut sum = 0;

    for c in cases {
        sum += min_len(&c);
    }
    sum
}

fn min_len(l: &[u8]) -> u64 {
    for end in 1..=l.len() {
        if validate(l, &l[0..end]) {
            return end as u64;
        }
    }
    0
}

fn validate(l: &[u8], s: &[u8]) -> bool {
    let mut s = s.to_vec();
    for (i, &c) in l.iter().enumerate() {
        let si = i % s.len();
        let sc = s[si];
        if c != b'?' && c != sc {
            if sc == b'?' {
                s[si] = c;
            } else {
                return false;
            }
        }
    }
    true
}

#[test]
fn part2() {
    dbg!(solve2(&input!()));
}

fn solve2(input: &str) -> u64 {
    let joined = input.lines().join("");
    min_len(joined.as_bytes())
}

#[test]
fn test_example() {
    assert_eq!(min_len(b"o??v???y"), 5);
    assert_eq!(min_len(b"????"), 1);
    assert_eq!(min_len(b"??bg?v??"), 4);
    assert_eq!(min_len(b"??b?????"), 1);
}

#[test]
fn test_example2() {
    assert_eq!(
        min_len(b"rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
        16
    );
}
