use indoc::indoc;
use std::collections::HashSet;

use itertools::Itertools;

use crate::aoc::input;

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn parse(input: &str) -> Vec<Button> {
    input
        .lines()
        .exactly_one()
        .unwrap()
        .split_ascii_whitespace()
        .map(|b| {
            let b = b.trim_prefix('[').trim_suffix(']');

            Button::parse(b)
        })
        .collect_vec()
}

#[derive(Debug)]
enum Button {
    N(char),
    Mul(u64),
    Div(u64),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Button {
    fn parse(s: &str) -> Self {
        match s {
            "bksp" => return Button::Bksp,
            "oct" => return Button::Oct,
            _ => {}
        };
        if let Some(n) = s.strip_prefix('*') {
            return Button::Mul(n.parse().unwrap());
        }
        if let Some(n) = s.strip_prefix('/') {
            return Button::Div(n.parse().unwrap());
        }
        if let Some((a, b)) = s.split_once("->") {
            return Button::Replace(a.to_owned(), b.to_owned());
        }
        if let Ok(n) = s.chars().exactly_one() {
            return Button::N(n);
        }
        unreachable!()
    }
    fn step(&self, n: u64) -> u64 {
        match self {
            Button::N(m) => format!("{n}{m}").parse().unwrap(),
            Button::Mul(m) => n * m,
            Button::Div(m) => n / m,
            Button::Replace(a, b) => {
                let s = n.to_string();
                let s = s.replace(a, b);
                s.parse().unwrap()
            }
            Button::Oct => format!("{n:o}").parse().unwrap(),
            Button::Bksp => {
                let mut s = n.to_string();
                s.pop();
                if s.is_empty() { 0 } else { s.parse().unwrap() }
            }
        }
    }
}

fn solve1(input: &str) -> u64 {
    let buttons = parse(input);

    let mut visited = HashSet::new();

    for b1 in &buttons {
        for b2 in &buttons {
            for b3 in &buttons {
                let n = b1.step(0);
                let n = b2.step(n);
                let n = b3.step(n);
                visited.insert(n);
            }
        }
    }
    visited.into_iter().sum()
}

#[test]
fn part2() {
    dbg!(solve2(&input!()));
}

fn solve2(input: &str) -> u64 {
    let buttons = parse(input);
    let mut visited = HashSet::new();
    let mut cur = HashSet::new();
    cur.insert(0);
    while let Some(n) = cur.iter().next().cloned() {
        cur.remove(&n);
        visited.insert(n);
        for b in &buttons {
            let n = b.step(n);
            if n <= 9999 && !visited.contains(&n) {
                cur.insert(n);
            }
        }
    }
    visited.into_iter().sum()
}

const EXAMPLE: &str = indoc! {"
[9] [*9] [/2] [1->9] [oct] [bksp]
"};

#[test]
fn test_example() {
    assert_eq!(solve1(EXAMPLE), 4268);
}

#[test]
fn test_example2() {
    assert_eq!(solve2(EXAMPLE), 35332647);
}
