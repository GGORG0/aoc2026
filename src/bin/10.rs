use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
};

use itertools::{Either, Itertools};
use strum::EnumString;

advent_of_code::solution!(10);

#[derive(EnumString, PartialEq, Eq)]
enum Tile {
    #[strum(serialize = ".")]
    Path,
    #[strum(serialize = "#")]
    Crystal,
    #[strum(serialize = "@")]
    Robot,
    #[strum(serialize = "S")]
    Shelter,
}

fn parse_input(input: &str) -> impl Iterator<Item = Vec<Vec<Tile>>> {
    input.split("\n\n").map(|region| {
        region
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| Tile::from_str(&c.to_string()).unwrap())
                    .collect()
            })
            .collect()
    })
}

fn find_robots_shelters(
    region: &Vec<Vec<Tile>>,
) -> (HashSet<(usize, usize)>, HashSet<(usize, usize)>) {
    region
        .iter()
        .enumerate()
        .flat_map(|(i, line)| {
            line.iter()
                .enumerate()
                .filter_map(move |(j, tile)| match tile {
                    Tile::Robot => Some(Either::Left((i, j))),
                    Tile::Shelter => Some(Either::Right((i, j))),
                    _ => None,
                })
        })
        .partition_map(|x| x)
}

fn bfs(
    start: (usize, usize),
    shelters: &mut HashSet<(usize, usize)>,
    region: &Vec<Vec<Tile>>,
) -> Option<u64> {
    let mut queue = VecDeque::from([(start, 0)]);
    let mut vis = HashSet::new();
    while let Some((node, depth)) = queue.pop_front() {
        if shelters.contains(&node) {
            shelters.remove(&node);
            return Some(depth);
        }

        queue.extend(
            [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .into_iter()
                .filter_map(|(dx, dy)| {
                    let x = node.0.checked_add_signed(dx)?;
                    let y = node.1.checked_add_signed(dy)?;

                    (x < region.len()
                        && y < region[x].len()
                        && !vis.contains(&(x, y))
                        && region[x][y] != Tile::Crystal)
                        .then_some(((x, y), depth + 1))
                }),
        );
        vis.insert(node);
    }
    None
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        parse_input(input)
            .map(|region| {
                let (robots, mut shelters) = find_robots_shelters(&region);
                robots
                    .into_iter()
                    .map(|robot| bfs(robot, &mut shelters, &region).unwrap())
                    .sum::<u64>()
            })
            .product(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
