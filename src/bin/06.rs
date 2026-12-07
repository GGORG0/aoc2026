use std::{
    collections::{HashMap, VecDeque},
    sync::LazyLock,
};

use itertools::Itertools;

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

fn bfs(start: u64, graph: &HashMap<u64, Vec<u64>>) -> HashMap<u64, u64> {
    let mut queue = VecDeque::from([(start, 0)]);
    let mut dists = HashMap::new();
    while let Some((node, dist)) = queue.pop_front() {
        if dists.contains_key(&node) {
            continue;
        }

        queue.extend(graph.get(&node).unwrap().iter().map(|x| (*x, dist + 1)));
        dists.entry(node).insert_entry(dist);
    }
    dists
}

pub fn part_one(input: &str) -> Option<u64> {
    let input = parse_input(input);
    let graph = make_graph(input);
    graph
        .keys()
        .map(|start| (bfs(*start, &graph).values().max().copied().unwrap(), start))
        .min()
        .map(|x| *x.1)
}

static LIGHT_COORDS: LazyLock<HashMap<u64, (u64, u64)>> = LazyLock::new(|| {
    #[cfg(test)]
    return HashMap::from([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]);
    #[cfg(not(test))]
    return HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
});

#[cfg(test)]
const TARGET_LIGHT: u64 = 7;
#[cfg(not(test))]
const TARGET_LIGHT: u64 = 2026;

pub fn part_two(input: &str) -> Option<String> {
    let input = parse_input(input);
    let graph = make_graph(input);

    let references = LIGHT_COORDS
        .iter()
        .map(|(&node, &(x, y))| (x, y, bfs(node, &graph)[&TARGET_LIGHT]))
        .collect::<Vec<_>>();

    let (x0, y0, r) = *references.first().unwrap();
    let mut candidates = (x0.saturating_sub(r)..=x0 + r)
        .flat_map(|x| (y0.saturating_sub(r)..=y0 + r).map(move |y| (x, y)))
        .filter(|&(x, y)| {
            references
                .iter()
                .all(|&(lx, ly, d)| x.abs_diff(lx) + y.abs_diff(ly) == d)
        });

    let (x, y) = candidates.next()?;
    Some(format!("{x},{y}"))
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
        assert_eq!(result, Some("12,22".to_string()));
    }
}
