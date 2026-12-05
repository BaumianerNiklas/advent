use std::collections::{HashSet, VecDeque};

use aoc2026::run_day;

#[derive(Debug)]
enum Button {
    Digit(u64),
    Mul(u64),
    Div(u64),
    Convert(u64, u64),
    Oct,
    Bksp,
}

impl Button {
    fn apply(&self, mut num: u64) -> u64 {
        match self {
            Self::Digit(d) => num * 10 + *d,
            Self::Mul(d) => num * d,
            Self::Div(d) => num / d,
            Self::Convert(from, to) => {
                // Not converting to strings for Convert and Oct to keep it fun :)
                if num == 0 && *from == 0 {
                    return *to;
                }
                let mut mag = 1;
                while mag <= num {
                    let d = (num / mag) % 10;
                    if d == *from {
                        num += (to - from) * mag;
                    }
                    mag *= 10;
                }
                num
            }
            Self::Oct => {
                let mut res = 0;
                let mut mag = 1;
                while num > 0 {
                    res += (num % 8) * mag;
                    num /= 8;
                    mag *= 10;
                }
                res
            }
            Self::Bksp => num / 10,
        }
    }
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_ascii_whitespace()
        .map(|btn| {
            let bytes = btn
                .strip_circumfix('[', ']')
                .expect("invalid button format")
                .as_bytes();
            let digit = |idx: usize| -> u64 { (bytes[idx] - b'0') as u64 };
            match bytes[0] {
                b'*' => Button::Mul(digit(1)),
                b'/' => Button::Div(digit(1)),
                b'o' => Button::Oct,
                b'b' => Button::Bksp,
                ch if ch.is_ascii_digit() && bytes.len() == 1 => Button::Digit(digit(0)),
                ch if ch.is_ascii_digit() && &bytes[1..=2] == b"->".as_slice() => {
                    Button::Convert(digit(0), digit(3))
                }
                _ => panic!("Unrecognized button: {}", btn),
            }
        })
        .collect()
}

struct State {
    digit: u64,
    presses: u8,
}

fn sum_possible_numbers(input: &str, max_presses: Option<u8>, max_digit: Option<u64>) -> u64 {
    let buttons = parse(input);
    let mut seen = HashSet::from([0]);
    let mut sum = 0;
    let mut queue: VecDeque<State> = VecDeque::new();
    queue.push_back(State {
        digit: 0,
        presses: 0,
    });
    while let Some(State { digit, presses }) = queue.pop_front() {
        if max_presses.is_some_and(|max| presses >= max) {
            continue;
        }

        for button in &buttons {
            let new_digit = button.apply(digit);
            if max_digit.is_some_and(|max| new_digit > max) {
                continue;
            }
            if seen.insert(new_digit) {
                queue.push_back(State {
                    digit: new_digit,
                    presses: presses + 1,
                });
                sum += new_digit;
            }
        }
    }
    sum
}

fn part1(input: &str) -> u64 {
    sum_possible_numbers(input, Some(3), None)
}

fn part2(input: &str) -> u64 {
    sum_possible_numbers(input, None, Some(9999))
}

run_day!();

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_oct() {
        assert_eq!(Button::Oct.apply(123), 173);
        assert_eq!(Button::Oct.apply(173), 255);
        assert_eq!(Button::Oct.apply(0), 0);
    }

    #[test]
    fn test_convert() {
        let btn = Button::Convert(1, 8);
        assert_eq!(btn.apply(101), 808)
    }

    #[test]
    fn test_convert0() {
        let btn = Button::Convert(0, 9);
        assert_eq!(btn.apply(0), 9)
    }
}
