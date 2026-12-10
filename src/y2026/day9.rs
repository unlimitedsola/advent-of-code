use std::{collections::HashMap, iter};

use grid::Grid;
use indoc::indoc;

use crate::aoc::input;
use crate::util::{Dir, GridExt, ParseExt, Pos, format_byte_grid};

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn tile_from_dir(dirs: [bool; 4]) -> Option<u8> {
    match dirs {
        // Dir::ALL = [Up, Right, Down, Left]
        [true, false, false, true] => Some(b'J'),
        [true, false, true, false] => Some(b'|'),
        [true, true, false, false] => Some(b'L'),
        [false, false, true, true] => Some(b'7'),
        [false, true, false, true] => Some(b'-'),
        [false, true, true, false] => Some(b'F'),
        _ => None,
    }
}

fn solve1(input: &str) -> usize {
    let grid = input.byte_grid();
    let mut map = Map::new(grid, false);
    assert!(map.propagate());
    println!("{}\n", format_byte_grid(&map.grid));
    grid_cost(&map.grid)
}
#[derive(Clone)]
struct Map {
    grid: Grid<u8>,
    edges: HashMap<(Pos, Pos), bool>,
    ends: HashMap<Pos, Pos>,
    lens: HashMap<Pos, usize>,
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
        for p in self.grid.positions() {
            self.ends.insert(p, p);
            self.lens.insert(p, 1);
        }
        let (rows, cols) = self.grid.size();
        for r in 0..rows {
            for c in 0..cols {
                let a = Pos::from_usize(r, c);
                let tile = *self.grid.at(a).unwrap();
                if tile == b'.' {
                    continue;
                }
                for d in Dir::ALL {
                    let b = a + d;
                    if !self.grid.in_bounds(b) {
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

    fn degree(&self, a: Pos) -> usize {
        Dir::ALL
            .iter()
            .filter(|&&d| self.edges.get(&(a, a + d)) == Some(&true))
            .count()
    }

    fn connect(&mut self, a: Pos, b: Pos) -> bool {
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

        if self.part2 && len > 2 && len < self.total && aa.is_adj4(bb) {
            return self.block(aa, bb);
        }
        true
    }

    fn block(&mut self, a: Pos, b: Pos) -> bool {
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
                let a = Pos::from_usize(r, c);
                if self.grid.at(a) != Some(&b'.') {
                    continue;
                }
                let edges = Dir::ALL.map(|d| {
                    let b = a + d;
                    if self.grid.in_bounds(b) {
                        self.edges.get(&(a, b)).copied()
                    } else {
                        Some(false)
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
                    *self.grid.at_mut(a).unwrap() = tile_from_dir(dirs)?;
                    updated = true;

                    for (d, is_on) in iter::zip(Dir::ALL, dirs) {
                        let b = a + d;
                        if !self.grid.in_bounds(b) {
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

    fn candidate(&self) -> Option<(Pos, Pos)> {
        let (rows, cols) = self.grid.size();

        for r in 0..rows {
            for c in 0..cols {
                let a = Pos::from_usize(r, c);
                if self.grid.at(a) != Some(&b'.') {
                    continue;
                }

                for d in Dir::ALL {
                    let b = a + d;
                    if !self.grid.in_bounds(b) {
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

fn accepts(c: u8, dir: Dir) -> bool {
    matches!(
        (c, dir),
        (b'|', Dir::Up | Dir::Down)
            | (b'-', Dir::Left | Dir::Right)
            | (b'L', Dir::Up | Dir::Right)
            | (b'J', Dir::Up | Dir::Left)
            | (b'7', Dir::Left | Dir::Down)
            | (b'F', Dir::Down | Dir::Right)
            | (b'.', _)
    )
}

#[test]
fn part2() {
    dbg!(solve2(&input!()));
}

fn solve2(input: &str) -> usize {
    let grid = input.byte_grid();
    let mut map = Map::new(grid, true);
    let solved = map.search().expect("no valid single-loop solution found");
    println!("{}\n", format_byte_grid(&solved));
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
