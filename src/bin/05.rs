use std::{collections::HashSet, iter::repeat_n, str::FromStr};

use enum_dispatch::enum_dispatch;
use itertools::Itertools;

advent_of_code::solution!(5);

#[enum_dispatch]
trait Pressable {
    fn press(&self, value: u64) -> u64;
}

mod button {
    use crate::Pressable;

    pub struct Append(pub u64);
    impl Pressable for Append {
        fn press(&self, value: u64) -> u64 {
            value * 10 + self.0
        }
    }

    pub struct Multiply(pub u64);
    impl Pressable for Multiply {
        fn press(&self, value: u64) -> u64 {
            value * self.0
        }
    }

    pub struct Divide(pub u64);
    impl Pressable for Divide {
        fn press(&self, value: u64) -> u64 {
            value / self.0
        }
    }

    pub struct Replace(pub char, pub char);
    impl Pressable for Replace {
        fn press(&self, value: u64) -> u64 {
            value
                .to_string()
                .replace(self.0, &self.1.to_string())
                .parse()
                .unwrap()
        }
    }

    pub struct Octal;
    impl Pressable for Octal {
        fn press(&self, value: u64) -> u64 {
            format!("{value:o}").parse().unwrap()
        }
    }

    pub struct Backspace;
    impl Pressable for Backspace {
        fn press(&self, value: u64) -> u64 {
            value / 10
        }
    }
}

#[enum_dispatch(Pressable)]
enum Button {
    Append(button::Append),
    Multiply(button::Multiply),
    Divide(button::Divide),
    Replace(button::Replace),
    Octal(button::Octal),
    Backspace(button::Backspace),
}

impl FromStr for Button {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_matches(['[', ']']);

        Ok(match s {
            "bksp" => Self::Backspace(button::Backspace),
            "oct" => Self::Octal(button::Octal),
            s if s.starts_with('/') => {
                Self::Divide(button::Divide(s.trim_start_matches('/').parse().unwrap()))
            }
            s if s.starts_with('*') => {
                Self::Multiply(button::Multiply(s.trim_start_matches('*').parse().unwrap()))
            }
            s if s.contains("->") => {
                let (left, right) = s.split("->").collect_tuple().unwrap();
                Self::Replace(button::Replace(
                    left.parse().unwrap(),
                    right.parse().unwrap(),
                ))
            }
            _ => Self::Append(button::Append(s.parse().unwrap())),
        })
    }
}

fn parse_input(input: &str) -> Vec<Button> {
    input
        .split_ascii_whitespace()
        .map(FromStr::from_str)
        .collect::<Result<_, !>>()
        .unwrap()
}

pub fn part_one(input: &str) -> Option<u64> {
    let input = parse_input(input);

    Some(
        (0..=3)
            .flat_map(|len| repeat_n(input.iter(), len).multi_cartesian_product())
            .map(|seq| seq.iter().fold(0u64, |acc, x| x.press(acc)))
            .unique()
            .sum(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = parse_input(input);

    let mut seen = HashSet::new();
    let mut q = vec![0];

    while let Some(value) = q.pop() {
        let results = input
            .iter()
            .map(|button| button.press(value))
            .filter(|x| *x <= 9999 && !seen.contains(x))
            .collect::<Vec<_>>();

        seen.extend(results.clone());
        q.extend(results);
    }

    Some(seen.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
