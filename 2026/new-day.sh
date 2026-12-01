#!/usr/bin/env bash
# Scaffold a new day: ./new-day.sh 7
#   -> src/bin/day07.rs  +  inputs/day07.txt  +  inputs/day07.sample.txt
set -euo pipefail
cd "$(dirname "$0")"

if [[ $# -ne 1 || ! $1 =~ ^[0-9]+$ ]]; then
    echo "usage: ./new-day.sh <day-number>" >&2
    exit 1
fi

printf -v day "%02d" "$1"
bin="day${day}"

mkdir -p src/bin inputs

cat > "src/bin/${bin}.rs" <<'EOF'
use aoc2026::run_day;

fn part1(_input: &str) -> i64 {
    todo!("part 1")
}

fn part2(_input: &str) -> i64 {
    todo!("part 2")
}

run_day!();
EOF

# Puzzle inputs are gitignored repo-wide; these are local-only by design.
touch "inputs/${bin}.txt" "inputs/${bin}.sample.txt"

echo "created src/bin/${bin}.rs, inputs/${bin}.txt, inputs/${bin}.sample.txt"
echo "run with: cargo run --release --bin ${bin}"
