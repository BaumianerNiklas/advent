use std::collections::{HashMap, HashSet};

use aoc2026::run_day;

type Adjlist = HashMap<u64, HashSet<u64>>;
type Point = (i32, i32);

// Sample
// const COORD1: Point = (11, 20);
// const COORD2: Point = (10, 22);
// const COORD3: Point = (12, 20);
// const TARGET_NODE: u64 = 7;

const COORD1: Point = (47, 30);
const COORD2: Point = (29, 59);
const COORD3: Point = (56, 35);
const TARGET_NODE: u64 = 2026;

fn build_graph(input: &str) -> Adjlist {
    let mut adjlist: Adjlist = HashMap::new();

    for line in input.lines() {
        let (from, to) = line.split_once("-").unwrap();
        let from: u64 = from.parse().unwrap();
        for light in to.split(',') {
            let light: u64 = light.parse().unwrap();
            adjlist.entry(from).or_default().insert(light);
            adjlist.entry(light).or_default().insert(from);
        }
    }

    adjlist
}

/// builds the grid in a random orientation and finds the coordinates of points 1, 2, 3 and TARGET in that orientation
fn construct_grid(adjlist: &Adjlist) -> (Vec<Vec<u64>>, [Point; 4]) {
    let mut coords = [(0, 0); 4];

    let deg = |v: u64| -> usize { adjlist[&v].len() };
    let mut maybe_save_coords = |v: u64, y: i32, x: i32| {
        match v {
            TARGET_NODE => coords[0] = (y, x),
            1 => coords[1] = (y, x),
            2 => coords[2] = (y, x),
            3 => coords[3] = (y, x),
            _ => {}
        };
    };

    let corners: Vec<_> = adjlist.keys().filter(|v| deg(**v) == 2).collect();
    let start = *corners[0];

    let mut grid = Vec::new();
    let mut placed: HashSet<u64> = HashSet::new();
    grid.push(Vec::new());

    let mut sidelen: usize = 1;
    let mut curr = start;
    grid[0].push(start);
    placed.insert(start);
    maybe_save_coords(start, 0, 0);
    loop {
        curr = *adjlist[&curr]
            .iter()
            .find(|v| deg(**v) < 4 && !placed.contains(v))
            .unwrap();
        grid[0].push(curr);
        placed.insert(curr);
        maybe_save_coords(start, 0, sidelen as i32);
        sidelen += 1;

        if deg(curr) == 2 {
            break;
        }
    }

    for y in 1..sidelen {
        grid.push(Vec::new());
        for x in 0..sidelen {
            let v = if x == 0 {
                adjlist[&grid[y - 1][0]]
                    .iter()
                    .find(|v| deg(**v) < 4 && !placed.contains(v))
                    .unwrap()
            } else {
                adjlist[&grid[y - 1][x]]
                    .intersection(&adjlist[&grid[y][x - 1]])
                    .find(|v| !placed.contains(v))
                    .unwrap()
            };

            grid[y].push(*v);
            placed.insert(*v);
            maybe_save_coords(*v, y as i32, x as i32);
        }
    }

    (grid, coords)
}

fn part1(input: &str) -> u64 {
    let adjlist = build_graph(input);
    let (grid, _) = construct_grid(&adjlist);
    let s = grid.len();
    grid[s / 2][s / 2]
}

/// solves a system of linear equations to reconstruct the affine linear map that transformed lhs into rhs
fn solve(lhs: [Point; 3], rhs: [i32; 3]) -> [i32; 3] {
    let (x1, x2, x3) = (lhs[0].0, lhs[1].0, lhs[2].0);
    let (y1, y2, y3) = (lhs[0].1, lhs[1].1, lhs[2].1);
    let (o1, o2, o3) = (rhs[0], rhs[1], rhs[2]);

    let det = x3 * (y2 - y1) + x2 * (y1 - y3) + x1 * (y3 - y2);
    let a = (-y2 * o1 + y3 * o1 + y1 * o2 - y3 * o2 - y1 * o3 + y2 * o3) / det;
    let b = (x2 * o1 - x3 * o1 - x1 * o2 + x3 * o2 + x1 * o3 - x2 * o3) / det;
    let e = (x3 * y2 * o1 - x2 * y3 * o1 - x3 * y1 * o2 + x1 * y3 * o2 + x2 * y1 * o3
        - x1 * y2 * o3)
        / det;

    [a, b, e]
}

fn part2(input: &str) -> String {
    let adjlist = build_graph(input);
    let (_, coords) = construct_grid(&adjlist);

    let (p1, p2, p3, (tx, ty)) = (coords[1], coords[2], coords[3], coords[0]);

    let [a, b, e] = solve([p1, p2, p3], [COORD1.0, COORD2.0, COORD3.0]);
    let [c, d, f] = solve([p1, p2, p3], [COORD1.1, COORD2.1, COORD3.1]);

    let x = a * tx + b * ty + e;
    let y = c * tx + d * ty + f;

    format!("{},{}", x, y)
}

run_day!();
