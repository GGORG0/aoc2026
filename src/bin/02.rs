use std::{
    iter::repeat_n,
    ops::{Add, Sub},
    str::FromStr,
};

use itertools::Itertools;
use strum::{EnumString, VariantArray};

advent_of_code::solution!(2);

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, EnumString, Copy, Clone, VariantArray, Hash)]
enum Waypoint {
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

impl Sub for Waypoint {
    type Output = isize;

    fn sub(self, rhs: Self) -> Self::Output {
        self as isize - rhs as isize
    }
}

impl Add for Waypoint {
    type Output = isize;

    fn add(self, rhs: Self) -> Self::Output {
        self as isize + rhs as isize
    }
}

impl Waypoint {
    fn distance(&self, other: &Self) -> isize {
        if other > self {
            *other - *self
        } else {
            *other - *self + Waypoint::VARIANTS.len() as isize
        }
    }
}

fn parse_input(input: &str) -> impl Iterator<Item = Waypoint> {
    input
        .trim()
        .chars()
        .map(|x| Waypoint::from_str(&x.to_string()).unwrap())
}

fn solve(input: impl Iterator<Item = Waypoint>) -> u64 {
    let mut last = Waypoint::Red;
    let mut acc = 0;
    for wp in input {
        acc += last.distance(&wp);
        last = wp;
    }
    acc as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    let input = parse_input(input);
    Some(solve(input))
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut input = parse_input(input).collect::<Vec<_>>();
    let reds = *input.iter().counts().get(&Waypoint::Red).unwrap_or(&0);
    input.sort();
    input.reverse();

    let new =
        repeat_n(Waypoint::Red, reds).chain(input.into_iter().filter(|x| *x != Waypoint::Red));

    Some(solve(new))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
