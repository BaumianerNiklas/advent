use std::collections::{HashMap, HashSet};

use aoc2026::run_day;
use itertools::Itertools;

fn part1(input: &str) -> u64 {
    let mut adjlist: HashMap<u64, HashSet<u64>> = HashMap::new();

    for line in input.lines() {
        let (from, to) = line.split_once("-").unwrap();
        let from: u64 = from.parse().unwrap();
        for light in to.split(',') {
            let light: u64 = light.parse().unwrap();
            adjlist.entry(from).or_default().insert(light);
            adjlist.entry(light).or_default().insert(from);
        }
    }

    while adjlist.len() > 1 {
        let max_degree = adjlist.values().map(|s| s.len()).max().unwrap();

        let removed = adjlist
            .extract_if(|_, v| v.len() < max_degree)
            .collect_vec();
        for (node, neighbors) in removed {
            for neighbor in neighbors {
                adjlist.entry(neighbor).and_modify(|s| {
                    s.remove(&node);
                });
            }
        }
    }

    *adjlist.iter().next().unwrap().0
}

fn part2(_input: &str) -> i64 {
    todo!("part 2")
}

run_day!();
