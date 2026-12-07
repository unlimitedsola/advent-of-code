use std::{collections::HashMap, hash::RandomState};

use indoc::indoc;
use itertools::Itertools;
use rustworkx_core::{
    connectivity::bfs_undirected,
    petgraph::{graphmap::UnGraphMap, visit::Visitable},
};
use z3::{SatResult, Solver, ast::Real};

use crate::aoc::input;

#[test]
fn part1() {
    dbg!(solve1(&input!()));
}

fn parse(input: &str) -> Vec<(&str, Inst<'_>)> {
    input.lines().map(|l| parse_line(l)).collect_vec()
}

fn parse_line(line: &str) -> (&str, Inst<'_>) {
    let (p, rest) = line.split_once(" is ").unwrap();
    if let Some(loc) = rest.strip_prefix("at ") {
        let (x, y) = loc.split_once(',').unwrap();
        return (p, Inst::At(V2([x.parse().unwrap(), y.parse().unwrap()])));
    } else if let Some(rest) = rest.strip_prefix("between ") {
        let (a, b) = rest.split_once(" and ").unwrap();
        return (p, Inst::Between(a, b));
    } else if let Some((loc, b)) = rest.split_once(" from ") {
        let (x, y) = loc.split_once(',').unwrap();
        let loc = [x.parse().unwrap(), y.parse().unwrap()];
        return (p, Inst::Offset(V2(loc), b));
    }

    todo!()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Inst<'a> {
    At(V2),
    Offset(V2, &'a str),
    Between(&'a str, &'a str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct V2([i64; 2]);

impl V2 {
    fn add(&self, o: Self) -> Self {
        V2([self.0[0] + o.0[0], self.0[1] + o.0[1]])
    }
    fn between(a: Self, b: Self) -> Self {
        V2([(a.0[0] + b.0[0]) / 2, (a.0[1] + b.0[1]) / 2])
    }
}

fn solve1(input: &str) -> V2 {
    let insts = parse(input);
    let insts = insts.into_iter().collect();

    step1(&insts, "SHOVEL").unwrap()
}

fn step1(insts: &HashMap<&str, Inst>, to_solve: &str) -> Option<V2> {
    let inst = insts.get(to_solve)?;
    Some(match inst {
        &Inst::At(v2) => v2,
        &Inst::Offset(v2, p) => {
            let p = step1(insts, p)?;
            p.add(v2)
        }
        Inst::Between(a, b) => V2::between(step1(insts, a)?, step1(insts, b)?),
    })
}

#[test]
fn part2() {
    dbg!(solve2(&input!()));
}

fn solve2<'a>(input: &'a str) -> V2 {
    let insts = parse(input);
    let mut g = UnGraphMap::<_, _, RandomState>::new();
    for &(s, i) in insts.iter() {
        g.add_node(s);
        match i {
            Inst::At(_) => {}
            Inst::Offset(_, p) => {
                g.add_edge(s, p, ());
            }
            Inst::Between(a, b) => {
                g.add_edge(s, a, ());
                g.add_edge(s, b, ());
            }
        }
    }

    let b = bfs_undirected(&g, "X", &mut g.visit_map());

    let solver = Solver::new();
    let mut vars: HashMap<&'a str, (Real, Real)> = HashMap::new();

    let mut point = |name: &'a str| -> (Real, Real) {
        vars.entry(name)
            .or_insert_with(|| {
                (
                    Real::new_const(format!("{name}_x")),
                    Real::new_const(format!("{name}_y")),
                )
            })
            .clone()
    };

    let v_insts = insts.iter().filter(|e| b.contains(e.0)).collect_vec();

    for &&(n, inst) in &v_insts {
        let (nx, ny) = point(n);
        match inst {
            Inst::At(p) => {
                solver.assert(nx.eq(Real::from_rational(p.0[0], 1)));
                solver.assert(ny.eq(Real::from_rational(p.0[1], 1)));
            }
            Inst::Offset(d, s) => {
                let (sx, sy) = point(s);
                solver.assert(nx.eq(&sx + Real::from_rational(d.0[0], 1)));
                solver.assert(ny.eq(&sy + Real::from_rational(d.0[1], 1)));
            }
            Inst::Between(p, q) => {
                let (px, py) = point(p);
                let (qx, qy) = point(q);
                solver.assert((&nx + &nx).eq(&px + &qx));
                solver.assert((&ny + &ny).eq(&py + &qy));
            }
        }
    }

    assert_eq!(solver.check(), SatResult::Sat, "unsatisfiable");
    let model = solver.get_model().unwrap();
    let (xx, xy) = &vars["X"];

    let x = model.eval(xx, true).and_then(|v| v.as_rational()).unwrap();
    let y = model.eval(xy, true).and_then(|v| v.as_rational()).unwrap();
    assert_eq!((x.1, y.1), (1, 1));

    V2([x.0, y.0])
}

const EXAMPLE: &str = indoc! {"
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"};

#[test]
fn test_example() {
    assert_eq!(solve1(EXAMPLE), V2([10185, 13797]));
}
