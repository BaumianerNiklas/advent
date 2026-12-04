use aoc2026::run_day;

fn matches_rest(pattern: &[u8], code: &[u8]) -> bool {
    let mut pattern = pattern.to_vec();

    code.chunks(pattern.len()).all(|chunk| {
        pattern.iter_mut().zip(chunk).all(|(p, s)| match (&p, s) {
            (_, b'?') => true,
            (b'?', s) => {
                *p = *s;
                true
            }
            _ => p == s,
        })
    })
}

fn smallest_pattern(barcode: &str) -> usize {
    let barcode = barcode.as_bytes();
    (1..)
        .find(|&n| matches_rest(&barcode[..n], &barcode[n..]))
        .unwrap()
}

fn part1(input: &str) -> usize {
    input.lines().map(smallest_pattern).sum()
}

fn part2(input: &str) -> usize {
    let barcode: String = input.lines().collect();
    smallest_pattern(&barcode)
}

run_day!();
