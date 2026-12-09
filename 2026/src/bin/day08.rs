use aoc2026::run_day;

fn resolve_char(seed: &[u8], pos: usize) -> u8 {
    let len = seed.len();
    if pos <= len {
        return seed[pos - 1];
    }

    let block = ((2. * (pos - len) as f64 + 0.25f64).sqrt() - 0.5).ceil() as usize;
    // offset from the back of the block, which gives the desired reversing behavior
    let offset = (block * (block + 1)) / 2 - (pos - len);
    return resolve_char(seed, block + offset);
}

fn solve(input: &str, offset: usize) -> String {
    let lines: Vec<&str> = input.lines().collect();
    let seed = lines[0].split_once(": ").unwrap().1;
    let start: usize = lines[1].split_once(": ").unwrap().1.parse().unwrap();
    let start = start + offset;
    let length: usize = lines[2].split_once(": ").unwrap().1.parse().unwrap();

    let mut out = Vec::with_capacity(length);
    for i in start..(start + length) {
        out.push(resolve_char(seed.as_bytes(), i));
    }
    unsafe { String::from_utf8_unchecked(out) } // SAFETY: we know the input is ASCII
}

fn part1(input: &str) -> String {
    solve(input, 0)
}

fn part2(input: &str) -> String {
    solve(input, 100000000000000)
}

run_day!();
