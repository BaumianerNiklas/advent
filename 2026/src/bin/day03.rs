use aoc2026::run_day;

fn parse_map(input: &str) -> (Vec<Vec<bool>>, Vec<(usize, usize)>) {
    let mut trees: Vec<(usize, usize)> = Vec::new();
    let map = input
        .trim()
        .lines()
        .enumerate()
        .map(|(y, ln)| {
            ln.chars()
                .enumerate()
                .map(|(x, ch)| match ch {
                    '.' => false,
                    '#' => {
                        trees.push((y, x));
                        true
                    }
                    _ => panic!("Unrecognized char {}", ch),
                })
                .collect()
        })
        .collect();

    (map, trees)
}

fn count_trees(input: &str, count_rotations: bool) -> i64 {
    let (map, trees) = parse_map(input);
    let n = map.len() as isize;

    let tree_at = |y: isize, x: isize| -> bool {
        if y < 0 || x < 0 {
            false
        } else {
            *map.get(y as usize)
                .and_then(|row| row.get(x as usize))
                .unwrap_or(&false)
        }
    };

    let mut squares = 0;
    for s in 1isize..n {
        let rotations = if count_rotations { (-s + 1)..=s } else { 0..=0 };
        for r in rotations {
            for &(y, x) in &trees {
                let (y, x) = (y as isize, x as isize);
                if tree_at(y, x)
                    && tree_at(y + r, x + s)
                    && tree_at(y + s, x - r)
                    && tree_at(y + s + r, x + s - r)
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn part1(input: &str) -> i64 {
    count_trees(input, false)
}

fn part2(input: &str) -> i64 {
    count_trees(input, true)
}

run_day!();
