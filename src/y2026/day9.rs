use std::{collections::HashMap, iter};

use grid::Grid;
use indoc::indoc;
use itertools::Itertools;

use crate::aoc::input;

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn parse(input: &str) -> Grid<u8> {
    input
        .lines()
        .map(|l| l.bytes().collect_vec())
        .collect_vec()
        .into()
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
fn tile_from_dir(dirs: [bool; 4]) -> Option<u8> {
    match dirs {
        // Up, Down, Left, Right
        [true, false, true, false] => Some(b'J'),
        [true, true, false, false] => Some(b'|'),
        [true, false, false, true] => Some(b'L'),
        [false, true, true, false] => Some(b'7'),
        [false, false, true, true] => Some(b'-'),
        [false, true, false, true] => Some(b'F'),
        _ => None,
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
    fn is_adj(&self, o: &Self) -> bool {
        Direction::ALL.iter().any(|d| self.add(&d.offset()) == *o)
    }
}

impl From<(usize, usize)> for V2 {
    fn from(value: (usize, usize)) -> Self {
        V2([value.0 as isize, value.1 as isize])
    }
}

fn solve1(input: &str) -> usize {
    let grid = parse(input);
    let mut map = Map::new(grid, false);
    assert!(map.propagate());
    print_grid(&map.grid);
    grid_cost(&map.grid)
}
#[derive(Clone)]
struct Map {
    grid: Grid<u8>,
    edges: HashMap<(V2, V2), bool>,
    ends: HashMap<V2, V2>,
    lens: HashMap<V2, usize>,
    total: usize,
    part2: bool,
}

impl Map {
    fn new(grid: Grid<u8>, part2: bool) -> Self {
        let total = grid.iter().filter(|&&c| c != b'#').count();
        let mut this = Self {
            grid,
            edges: HashMap::new(),
            ends: HashMap::new(),
            lens: HashMap::new(),
            total,
            part2,
        };
        assert!(this.init(), "invalid initial board");
        this
    }

    fn init(&mut self) -> bool {
        for (i, _) in self.grid.indexed_iter() {
            self.ends.insert(i.into(), i.into());
            self.lens.insert(i.into(), 1);
        }
        let (rows, cols) = self.grid.size();
        for r in 0..rows {
            for c in 0..cols {
                let a = V2::from((r, c));
                let tile = self.grid[(r, c)];
                if tile == b'.' {
                    continue;
                }
                for &d in Direction::ALL {
                    let b = a.add(&d.offset());
                    if self.grid.get(b.row(), b.col()).is_none() {
                        continue;
                    }
                    let ok = if accepts(tile, d) {
                        self.connect(a, b)
                    } else {
                        self.block(a, b)
                    };
                    if !ok {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn degree(&self, a: V2) -> usize {
        Direction::ALL
            .iter()
            .filter(|d| self.edges.get(&(a, a.add(&d.offset()))) == Some(&true))
            .count()
    }

    fn connect(&mut self, a: V2, b: V2) -> bool {
        if let Some(&v) = self.edges.get(&(a, b)) {
            return v;
        }
        if self.degree(a) >= 2 || self.degree(b) >= 2 {
            return false;
        }
        if self.ends[&a] == b {
            if self.part2 && self.lens[&a] < self.total {
                return false;
            }
            self.edges.insert((a, b), true);
            self.edges.insert((b, a), true);
            return true;
        }

        let aa = self.ends[&a];
        let bb = self.ends[&b];
        let len = self.lens[&a] + self.lens[&b];
        self.ends.insert(aa, bb);
        self.ends.insert(bb, aa);
        self.lens.insert(aa, len);
        self.lens.insert(bb, len);
        self.edges.insert((a, b), true);
        self.edges.insert((b, a), true);

        if self.part2 && len > 2 && len < self.total && aa.is_adj(&bb) {
            return self.block(aa, bb);
        }
        true
    }

    fn block(&mut self, a: V2, b: V2) -> bool {
        if let Some(&v) = self.edges.get(&(a, b)) {
            return !v;
        }
        self.edges.insert((a, b), false);
        self.edges.insert((b, a), false);
        true
    }

    /// Returns `None` on contradiction, `Some(true)` if progress was made, `Some(false)` at fixed point.
    fn deduce_step(&mut self) -> Option<bool> {
        let mut updated = false;
        let (rows, cols) = self.grid.size();

        for r in 0..rows {
            for c in 0..cols {
                if self.grid[(r, c)] != b'.' {
                    continue;
                }
                let a = V2::from((r, c));
                let edges = Direction::ALL.map(|d| {
                    let b = a.add(&d.offset());
                    match self.grid.get(b.row(), b.col()) {
                        Some(_) => self.edges.get(&(a, b)).copied(),
                        None => Some(false),
                    }
                });

                let on_count = edges.iter().filter(|&&v| v == Some(true)).count();
                let unk_count = edges.iter().filter(|&&v| v.is_none()).count();

                if on_count > 2 || on_count + unk_count < 2 {
                    return None;
                }

                let resolved_dirs = if on_count == 2 {
                    Some(edges.map(|v| v == Some(true)))
                } else if on_count + unk_count == 2 {
                    Some(edges.map(|v| v != Some(false)))
                } else {
                    None
                };

                if let Some(dirs) = resolved_dirs {
                    self.grid[(r, c)] = tile_from_dir(dirs)?;
                    updated = true;

                    for (&d, is_on) in iter::zip(Direction::ALL, dirs) {
                        let b = a.add(&d.offset());
                        if self.grid.get(b.row(), b.col()).is_none() {
                            continue;
                        }
                        let ok = if is_on {
                            self.connect(a, b)
                        } else {
                            self.block(a, b)
                        };
                        if !ok {
                            return None;
                        }
                    }
                }
            }
        }
        Some(updated)
    }

    fn propagate(&mut self) -> bool {
        loop {
            match self.deduce_step() {
                Some(true) => continue,
                Some(false) => return true,
                None => return false,
            }
        }
    }

    fn candidate(&self) -> Option<(V2, V2)> {
        let (rows, cols) = self.grid.size();

        for r in 0..rows {
            for c in 0..cols {
                if self.grid[(r, c)] != b'.' {
                    continue;
                }
                let a = V2::from((r, c));

                for &d in Direction::ALL {
                    let b = a.add(&d.offset());
                    if self.grid.get(b.row(), b.col()).is_none() {
                        continue;
                    }
                    if !self.edges.contains_key(&(a, b)) {
                        return Some((a, b));
                    }
                }
            }
        }
        None
    }

    fn search(&mut self) -> Option<Grid<u8>> {
        if !self.propagate() {
            return None;
        }
        let Some((a, b)) = self.candidate() else {
            return Some(self.grid.clone());
        };

        let mut try_on = self.clone();
        if try_on.connect(a, b)
            && let Some(sol) = try_on.search()
        {
            return Some(sol);
        }

        if self.block(a, b) {
            return self.search();
        }
        None
    }
}

fn grid_cost(grid: &Grid<u8>) -> usize {
    grid.indexed_iter()
        .map(|(i, &c)| {
            let (y, x) = i;
            cost(c, x, y)
        })
        .sum()
}

fn cost(c: u8, x: usize, y: usize) -> usize {
    let cc = match c {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    };
    let pf = 1 + y + 1000 * x;
    cc * pf
}

fn accepts(c: u8, dir: Direction) -> bool {
    matches!(
        (c, dir),
        (b'|', Direction::Up | Direction::Down)
            | (b'-', Direction::Left | Direction::Right)
            | (b'L', Direction::Up | Direction::Right)
            | (b'J', Direction::Up | Direction::Left)
            | (b'7', Direction::Left | Direction::Down)
            | (b'F', Direction::Down | Direction::Right)
            | (b'.', _)
    )
}

fn print_grid(grid: &Grid<u8>) {
    for r in grid.iter_rows() {
        for c in r {
            print!("{}", *c as char);
        }
        println!();
    }
    println!();
}

#[test]
fn part2() {
    dbg!(solve2(&input!()));
}

fn solve2(input: &str) -> usize {
    let grid = parse(input);
    let mut map = Map::new(grid, true);
    let solved = map.search().expect("no valid single-loop solution found");
    print_grid(&solved);
    grid_cost(&solved)
}

const EXAMPLE: &str = indoc! {"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"};

#[test]
fn test_example() {
    assert_eq!(solve1(EXAMPLE), 1853455);
}

#[test]
fn test_example2() {
    assert_eq!(solve2(EXAMPLE), 2663193);
}
