use std::vec;

use indoc::indoc;
use itertools::Itertools;

use crate::aoc::input;
use crate::util::ParseExt;

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

#[derive(Clone, Copy, Debug)]
struct Inst {
    op: u8,
    a: Option<i64>,
    b: Option<i64>,
    cond: Option<Cond>,
}

#[derive(Clone, Copy, Debug)]
struct Cond {
    op: u8,
    n: i64,
}

fn parse(input: &str) -> Vec<Inst> {
    input
        .lines()
        .map(|l| {
            let l = l.strip_prefix("acc = ").unwrap();
            let (rem, cond) = if let Some((a, b)) = l.split_once(" if acc ") {
                let [op, n] = b.split_ascii_whitespace().collect_array().unwrap();
                let (op, n) = (op.as_bytes()[0], n.int());
                (a, Some(Cond { op, n }))
            } else {
                (l, None)
            };
            let [sa, op, sb] = rem.split_ascii_whitespace().collect_array().unwrap();
            let (a, op, b) = (sa.parse().ok(), op.as_bytes()[0], sb.parse().ok());
            assert!(a.is_some() || sa == "acc");
            assert!(b.is_some() || sb == "acc");
            Inst { op, a, b, cond }
        })
        .collect_vec()
}

fn interpret(acc: i64, inst: Inst) -> i64 {
    if let Some(cond) = inst.cond {
        match cond.op {
            b'>' => {
                if acc <= cond.n {
                    return acc;
                }
            }
            b'<' => {
                if acc >= cond.n {
                    return acc;
                }
            }
            _ => unreachable!(),
        }
    }
    match inst.op {
        b'-' => inst.a.unwrap_or(acc) - inst.b.unwrap_or(acc),
        b'+' => inst.a.unwrap_or(acc) + inst.b.unwrap_or(acc),
        _ => unreachable!(),
    }
}

fn solve1(input: &str) -> i64 {
    let insts = parse(input);
    insts.iter().fold(2026, |acc, i| interpret(acc, *i))
}

#[test]
fn part2() {
    dbg!(solve2(&input!()));
}

type Range = (i64, i64);

fn solve2(input: &str) -> i64 {
    let mut insts = parse(input);
    let mut ranges = vec![];
    // inclusive on both ends
    ranges.push((2026i64, 2026i64));
    let mut next = vec![];

    insts.reverse();
    for inst in insts {
        for range in ranges.drain(..) {
            reverse(range, inst, &mut next);
        }
        dbg!(&next.len());
        merge_ranges(&mut next, &mut ranges);
    }
    ranges.iter().map(|r| r.1 - r.0 + 1).sum()
}

fn reverse(target: Range, inst: Inst, out: &mut Vec<Range>) {
    let input = match (inst.a, inst.op, inst.b) {
        // out = in + n => in = out - n
        (None, b'+', Some(n)) => (target.0 - n, target.1 - n),
        // out = in - n => in = out + n
        (None, b'-', Some(n)) => (target.0 + n, target.1 + n),
        // out = n - in => in = n - out (!range reverse)
        (Some(n), b'-', None) => (n - target.1, n - target.0),
        // out = n + in => in = out - n
        (Some(n), b'+', None) => (target.0 - n, target.1 - n),
        _ => unreachable!(),
    };
    if let Some(cond) = inst.cond {
        match cond.op {
            b'>' => {
                // either input > cond or target <= cond
                if input.1 > cond.n {
                    out.push((input.0.max(cond.n + 1), input.1))
                }
                if target.0 <= cond.n {
                    out.push((target.0, target.1.min(cond.n)))
                }
            }
            b'<' => {
                // either input < cond or target >= cond
                if input.0 < cond.n {
                    out.push((input.0, input.1.min(cond.n - 1)))
                }
                if target.1 >= cond.n {
                    out.push((target.0.max(cond.n), target.1))
                }
            }
            _ => unreachable!(),
        }
    } else {
        out.push(input);
    };
}

fn merge_ranges(ranges: &mut Vec<Range>, merged: &mut Vec<Range>) {
    ranges.sort_by_key(|a| a.0);
    let mut iter = ranges.drain(..);
    if let Some(first) = iter.next() {
        merged.push(first);
        for (start, end) in iter {
            let (_, l_end) = merged.last_mut().unwrap();
            // + 1 because we use inclusive
            if start <= *l_end + 1 {
                if end > *l_end {
                    *l_end = end;
                }
            } else {
                merged.push((start, end));
            }
        }
    }
}

const EXAMPLE: &str = indoc! {"
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"};

#[test]
fn test_example() {
    assert_eq!(solve1(EXAMPLE), 3545);
}

#[test]
fn test_example2() {
    assert_eq!(solve2(EXAMPLE), 40);
}
