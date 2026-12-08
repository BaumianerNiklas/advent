use std::collections::HashMap;

use aoc2026::run_day;
// shame. in retrospect this probably wasn't that much quicker than handrolling my own gaussian elim
// maybe i'll rewrite it someday :)
use z3::{SatResult, Solver, ast::Real};

#[derive(Debug)]
enum Location<'a> {
    Coord { x: i64, y: i64 },
    Offset { from: &'a str, dx: i64, dy: i64 },
    Between { a: &'a str, b: &'a str },
}

#[derive(Debug)]
struct Instruction<'a> {
    name: &'a str,
    location: Location<'a>,
}

fn parse<'a>(input: &'a str) -> Vec<Instruction<'a>> {
    let parse_coords = |s: &str| -> (i64, i64) {
        let (x, y) = s.split_once(',').unwrap();
        (x.parse().unwrap(), y.parse().unwrap())
    };
    input
        .lines()
        .map(|ln| {
            let (name, loc) = ln.split_once(" is ").unwrap();
            let parts: Vec<&str> = loc.split(' ').collect();
            let location = match parts.as_slice() {
                ["at", coords] => {
                    let (x, y) = parse_coords(coords);
                    Location::Coord { x, y }
                }
                ["between", a, "and", b] => Location::Between { a: *a, b: *b },
                [offset, "from", from] => {
                    let (dx, dy) = parse_coords(*offset);
                    Location::Offset {
                        from: *from,
                        dx,
                        dy,
                    }
                }
                _ => panic!("unrecognized line: {ln}"),
            };
            Instruction { name, location }
        })
        .collect()
}

fn create_variables<'a>(instructions: &[Instruction<'a>]) -> HashMap<&'a str, (Real, Real)> {
    let mut map = HashMap::new();
    let mut insert = |name: &'a str| {
        if map.contains_key(&name) {
            return;
        }
        let x = Real::new_const(format!("{}_x", name));
        let y = Real::new_const(format!("{}_y", name));
        map.insert(name, (x, y));
    };

    for instr in instructions {
        insert(instr.name);
        match &instr.location {
            Location::Offset { from, dx: _, dy: _ } => insert(from),
            Location::Between { a, b } => {
                insert(a);
                insert(b);
            }
            _ => {}
        }
    }

    map
}

fn solve(input: &str, target: &str) -> String {
    let instructions = parse(input);
    let vars = create_variables(&instructions);
    let solver = Solver::new();

    let real = |n: i64| -> Real { Real::from_rational(n, 1) };

    for instr in &instructions {
        let name = &instr.name;
        let (lhs_x, lhs_y) = &vars[name];
        match &instr.location {
            Location::Coord { x, y } => {
                solver.assert(&lhs_x.eq(real(*x)));
                solver.assert(&lhs_y.eq(real(*y)));
            }
            Location::Offset { from, dx, dy } => {
                let (from_x, from_y) = &vars[from];
                solver.assert(&lhs_x.eq(from_x + real(*dx)));
                solver.assert(&lhs_y.eq(from_y + real(*dy)));
            }
            Location::Between { a, b } => {
                let (a_x, a_y) = &vars[a];
                let (b_x, b_y) = &vars[b];
                solver.assert((real(2) * lhs_x).eq(a_x + b_x));
                solver.assert((real(2) * lhs_y).eq(a_y + b_y));
            }
        }
    }

    let (target_x, target_y) = &vars[target];
    match solver.check() {
        SatResult::Sat => {
            let model = solver.get_model().unwrap();

            let (nom_x, den_x) = model.eval(target_x, false).unwrap().as_rational().unwrap();
            let (nom_y, den_y) = model.eval(target_y, false).unwrap().as_rational().unwrap();

            format!("{},{}", nom_x / den_x, nom_y / den_y)
        }
        SatResult::Unsat => "no solution".to_string(),
        SatResult::Unknown => format!("Unknown: {:?}", solver.get_reason_unknown()),
    }
}

fn part1(input: &str) -> String {
    solve(input, "SHOVEL")
}

fn part2(input: &str) -> String {
    solve(input, "X")
}

run_day!();
