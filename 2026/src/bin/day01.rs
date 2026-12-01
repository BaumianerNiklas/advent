use aoc2026::{run_day, util::numbers};
use itertools::Itertools;

fn ids_by_count(input: &str) -> Vec<i64> {
    numbers::<i64>(input)
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, cnt)| cnt)
        .map(|(id, _)| id)
        .collect()
}

fn part1(input: &str) -> i64 {
    ids_by_count(input).iter().rev().take(3).product()
}

fn part2(input: &str) -> i64 {
    ids_by_count(input).iter().take(3).product()
}

run_day!();
