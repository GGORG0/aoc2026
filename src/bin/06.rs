use std::collections::{HashMap, VecDeque};

use itertools::Itertools;
use rayon::iter::{IntoParallelRefIterator, ParallelIterator};

advent_of_code::solution!(6);

fn parse_input(input: &str) -> impl Iterator<Item = (u64, impl Iterator<Item = u64> + Clone)> {
    input.trim().lines().map(|line| {
        let (x, y) = line.split('-').collect_tuple().unwrap();
        (x.parse().unwrap(), y.split(',').map(|y| y.parse().unwrap()))
    })
}

fn make_graph(
    input: impl Iterator<Item = (u64, impl Iterator<Item = u64> + Clone)>,
) -> HashMap<u64, Vec<u64>> {
    let mut nodes = HashMap::new();
    for (x, y) in input {
        let node: &mut Vec<u64> = nodes.entry(x).or_default();
        node.extend(y.clone());
        for other in y {
            nodes.entry(other).or_default().push(x);
        }
    }
    nodes
}

fn bfs(start: u64, graph: &HashMap<u64, Vec<u64>>) -> u64 {
    let mut queue = VecDeque::from([(start, 0)]);
    let mut dists = HashMap::new();
    while let Some((node, dist)) = queue.pop_front() {
        queue.extend(
            graph
                .get(&node)
                .unwrap()
                .iter()
                .filter(|x| !dists.contains_key(*x))
                .map(|x| (*x, dist + 1)),
        );
        dists.entry(node).insert_entry(dist);
    }
    *dists.values().max().unwrap()
}

pub fn part_one(input: &str) -> Option<u64> {
    let input = parse_input(input);
    let graph = make_graph(input);
    graph
        .par_iter()
        .map(|(start, _)| (bfs(*start, &graph), start))
        .min()
        .map(|x| *x.1)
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
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
