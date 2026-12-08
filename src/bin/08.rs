use std::{collections::HashMap, str::FromStr};

use itertools::Itertools;

advent_of_code::solution!(8);

struct Input {
    pub seed: String,
    pub pass_start: usize,
    pub pass_len: usize,
}

impl FromStr for Input {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lines = s
            .trim()
            .lines()
            .map(|line| {
                line.split(':')
                    .map(|part| part.trim())
                    .collect_tuple()
                    .unwrap()
            })
            .collect::<HashMap<_, _>>();
        Ok(Self {
            seed: lines["Seed"].to_owned(),
            pass_start: lines["Password start"].parse().unwrap(),
            pass_len: lines["Password length"].parse().unwrap(),
        })
    }
}

fn find_step(idx: usize, seed: &str) -> usize {
    let delta = (1 + 8 * idx - 8 * (seed.len() - 1)) as f64;
    ((delta.sqrt() - 1.0) / 2.0).ceil() as usize
}

fn get_idx(idx: usize, seed: &str) -> char {
    seed.chars().nth(idx).unwrap_or_else(|| {
        let step = find_step(idx, seed);
        let step_start = seed.len() + (step * (step - 1)) / 2;
        get_idx(step * 2 - 1 - (idx - step_start), seed)
    })
}

fn get_password(input: Input) -> String {
    let seed = " ".to_string() + input.seed.as_str();
    (input.pass_start..(input.pass_start + input.pass_len))
        .map(|idx| get_idx(idx, &seed))
        .collect()
}

pub fn part_one(input: &str) -> Option<String> {
    let input = Input::from_str(input).unwrap();
    Some(get_password(input))
}

pub fn part_two(input: &str) -> Option<String> {
    let mut input = Input::from_str(input).unwrap();
    input.pass_start += 100000000000000;
    Some(get_password(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
