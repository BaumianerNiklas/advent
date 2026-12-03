use aoc2026::run_day;

#[derive(PartialEq, Eq, Debug)]
enum Tile {
    Ground,
    Tree,
}

type Map = Vec<Vec<Tile>>;

fn parse_map(input: &str) -> (Map, Vec<(usize, usize)>) {
    let mut trees: Vec<(usize, usize)> = Vec::new();
    let map = input
        .trim()
        .lines()
        .enumerate()
        .map(|(y, ln)| {
            ln.chars()
                .enumerate()
                .map(|(x, ch)| match ch {
                    '.' => Tile::Ground,
                    '#' => {
                        trees.push((y, x));
                        Tile::Tree
                    }
                    _ => panic!("Unrecognized char {}", ch),
                })
                .collect()
        })
        .collect();

    (map, trees)
}

fn part1(input: &str) -> i64 {
    let (map, trees) = parse_map(input);
    let n = map.len();

    let mut squares = 0;
    for s in 1..n {
        for &(y, x) in &trees {
            if y >= n - s || x >= n - s {
                continue;
            }
            if [
                &map[y][x],
                &map[y][x + s],
                &map[y + s][x],
                &map[y + s][x + s],
            ]
            .iter()
            .all(|&t| *t == Tile::Tree)
            {
                squares += 1;
            }
        }
    }

    squares
}

fn part2(input: &str) -> i64 {
    let (map, trees) = parse_map(input);
    let n = map.len() as isize;

    let tile_at = |y: isize, x: isize| -> Option<&Tile> {
        if y < 0 || x < 0 {
            None
        } else {
            map.get(y as usize).and_then(|row| row.get(x as usize))
        }
    };

    let mut squares = 0;
    for s in 1isize..n {
        for r in (-s + 1)..=s {
            for &(y, x) in &trees {
                let (y, x) = (y as isize, x as isize);
                if [
                    tile_at(y, x),
                    tile_at(y + r, x + s),
                    tile_at(y + s, x - r),
                    tile_at(y + s + r, x + s - r),
                ]
                .iter()
                .all(|&t| matches!(t, Some(Tile::Tree)))
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

run_day!();
