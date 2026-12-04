use std::{
    fmt::Display,
    fs,
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    time::Instant,
};

pub mod util;

// vibeslopped template for conveniently running the individual days

pub fn input_path(bin: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("{bin}.txt"))
}

pub fn sample_path(bin: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("{bin}.sample.txt"))
}

/// Runs one part, catching panics so a `todo!()` in one part never prevents
/// the other parts (e.g. part1 on the real input) from running.
fn run_part<T: Display>(label: &str, f: impl Fn(&str) -> T, input: &str) {
    let start = Instant::now();
    match catch_unwind(AssertUnwindSafe(|| f(input))) {
        Ok(output) => println!("  {label}: {output}  ({:.1?})", start.elapsed()),
        Err(payload) => {
            let msg = payload
                .downcast_ref::<&str>()
                .map(|s| (*s).to_string())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "unknown panic".to_string());
            println!("  {label}: <panicked: {msg}>  ({:.1?})", start.elapsed());
        }
    }
}

/// Entry point used by the `run_day!` macro. Runs both parts on the sample
/// (if `inputs/<bin>.sample.txt` exists and is non-empty) and on the real
/// input (unless `--sample` was passed on the command line). A panicking
/// part is reported but does not stop the remaining parts from running.
pub fn run<P1, P2, R1, R2>(bin: &str, part1: P1, part2: P2)
where
    P1: Fn(&str) -> R1,
    P2: Fn(&str) -> R2,
    R1: Display,
    R2: Display,
{
    let only_sample = std::env::args()
        .skip(1)
        .any(|arg| arg == "--sample" || arg == "sample");

    println!("== {bin} ==");

    let sample_path = sample_path(bin);
    match fs::read_to_string(&sample_path) {
        Ok(sample) if !sample.trim().is_empty() => {
            println!("sample:");
            run_part("part1", &part1, &sample.trim());
            run_part("part2", &part2, &sample.trim());
        }
        _ => println!("sample: skipped (no non-empty {})", sample_path.display()),
    }

    if only_sample {
        return;
    }

    let input_path = input_path(bin);
    match fs::read_to_string(&input_path) {
        Ok(input) if !input.trim().is_empty() => {
            println!("input:");
            run_part("part1", &part1, &input.trim());
            run_part("part2", &part2, &input.trim());
        }
        _ => eprintln!(
            "input: skipped (no non-empty {} — download it from adventofcode.com, or pass --sample)",
            input_path.display()
        ),
    }
}

/// Expands to a `main` that runs `part1` and `part2` (both defined in the
/// same file) against the sample and real input for this binary's day.
///
/// A day binary `src/bin/dayNN.rs` only needs:
///
/// ```ignore
/// use aoc2026::run_day;
///
/// fn part1(input: &str) -> i64 { /* ... */ 0 }
/// fn part2(input: &str) -> i64 { /* ... */ 0 }
///
/// run_day!();
/// ```
#[macro_export]
macro_rules! run_day {
    () => {
        fn main() {
            $crate::run(env!("CARGO_BIN_NAME"), part1, part2);
        }
    };
}
