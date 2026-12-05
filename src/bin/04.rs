use std::{iter::repeat_n, str::FromStr};

use itertools::Itertools;
use strum::{EnumString, VariantArray};

advent_of_code::solution!(4);

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, EnumString, Copy, Clone, VariantArray, Hash)]
enum Color {
    #[strum(serialize = "r")]
    Red,
    #[strum(serialize = "o")]
    Orange,
    #[strum(serialize = "y")]
    Yellow,
    #[strum(serialize = "g")]
    Green,
    #[strum(serialize = "b")]
    Blue,
    #[strum(serialize = "v")]
    Violet,
}

fn parse_input(input: &str) -> impl Iterator<Item = Vec<Option<Color>>> {
    input.trim().lines().map(|line| {
        line.chars()
            .map(|c| Color::from_str(&c.to_string()).ok())
            .collect()
    })
}

fn solve_code(code: Vec<Option<Color>>) -> Option<u64> {
    (1..=code.len())
        .filter_map(|instr_len| {
            let mut required = repeat_n(None, instr_len).collect::<Vec<_>>();
            for chunk in code.iter().chunks(instr_len).into_iter() {
                for (idx, color) in chunk
                    .enumerate()
                    .filter_map(|(idx, x)| x.map(|color| (idx, color)))
                {
                    if let Some(req_color) = required[idx]
                        && req_color != color
                    {
                        return None;
                    }

                    required[idx] = Some(color);
                }
            }
            Some(required.len() as u64)
        })
        .min()
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(parse_input(input).filter_map(solve_code).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    solve_code(
        parse_input(&input.lines().collect::<String>())
            .next()
            .unwrap(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
