use std::collections::hash_map::Entry::{Occupied, Vacant};

use aoc2026::run_day;

use itertools::Itertools;

fn get_pos(c: char) -> i64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("unrecognized char {}", c),
    }
}

fn char_dist(c1: char, c2: char) -> i64 {
    (get_pos(c2) - get_pos(c1)).rem_euclid(6)
}

fn part1(input: &str) -> i64 {
    let chars = input.trim().chars();
    let mut total_distance = 0;
    let mut pos = 'r';
    for c in chars {
        let dist = char_dist(pos, c);
        total_distance += if dist == 0 { 6 } else { dist };
        pos = c;
    }

    total_distance
}

fn part2(input: &str) -> i64 {
    let mut counts = input.trim().chars().counts();
    let mut dist = 0;
    let mut pos = 'r';
    for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
        match counts.entry(c) {
            Vacant(_) => continue,
            Occupied(cnt) => {
                dist += char_dist(pos, c);
                dist += (*cnt.get() as i64 - 1) * 6;
                if c == 'r' {
                    dist += 6;
                }
                pos = c;
            }
        };
    }

    dist
}

run_day!();
