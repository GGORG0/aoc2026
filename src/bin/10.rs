use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
};

use itertools::{Either, Itertools};
use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};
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

fn find_robots_shelters(region: &[Vec<Tile>]) -> (Vec<(usize, usize)>, HashSet<(usize, usize)>) {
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
    region: &[Vec<Tile>],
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

fn wall_add(
    (x, y): (usize, usize),
    (dx, dy): (isize, isize),
    region: &[Vec<Tile>],
) -> (usize, usize) {
    x.checked_add_signed(dx)
        .zip(y.checked_add_signed(dy))
        .filter(|(nx, ny)| {
            *nx < region.len() && *ny < region[*nx].len() && region[*nx][*ny] != Tile::Crystal
        })
        .unwrap_or((x, y))
}

fn bfs_part_two(region: &[Vec<Tile>]) -> Option<u64> {
    let (robots, shelters) = find_robots_shelters(region);
    let mut queue = VecDeque::from([(robots, 0)]);
    let mut vis = HashSet::new();
    while let Some((robots, depth)) = queue.pop_front() {
        if robots.iter().all(|robot| shelters.contains(robot)) {
            return Some(depth);
        }

        queue.extend(
            [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .into_iter()
                .map(|delta| {
                    robots
                        .iter()
                        .map(|robot| wall_add(*robot, delta, region))
                        .collect()
                })
                .filter(|new_robots| !vis.contains(new_robots))
                .map(|new_robots| (new_robots, depth + 1)),
        );
        vis.insert(robots);
    }
    None
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(
        parse_input(input)
            .collect::<Vec<_>>()
            .par_iter()
            .map(|region| bfs_part_two(region).unwrap())
            .enumerate()
            .inspect(|(region, res)| eprintln!("Region {region}: {res}"))
            .map(|(_, res)| res)
            .product(),
    )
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
        assert_eq!(result, Some(11424));
    }
}
