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

fn grid_coords(graph: &HashMap<u64, Vec<u64>>, nodes: &[u64]) -> Vec<(u64, u64)> {
    let corners: Vec<u64> = graph
        .iter()
        .filter(|(_, ns)| ns.len() == 2)
        .map(|(&n, _)| n)
        .collect();
    let c = corners[0];
    let dc = bfs(c, graph);
    let far = corners.iter().copied().max_by_key(|n| dc[n]).unwrap();
    let mut sides = corners.iter().copied().filter(|&n| n != c && n != far);
    let (a, b) = (sides.next().unwrap(), sides.next().unwrap());
    let (da, db) = (bfs(a, graph), bfs(b, graph));

    nodes
        .iter()
        .map(|n| ((dc[n] + dc[&a] - da[n]) / 2, (dc[n] + dc[&b] - db[n]) / 2))
        .collect()
}

pub fn part_two(input: &str) -> Option<String> {
    let input = parse_input(input);
    let graph = make_graph(input);

    let lights_world = LIGHT_COORDS.values().copied().collect::<Vec<_>>();
    let mut nodes: Vec<u64> = LIGHT_COORDS.keys().copied().collect();
    nodes.push(TARGET_LIGHT);

    let mut local = grid_coords(&graph, &nodes);
    let (tx, ty) = local.pop().unwrap();
    let references = lights_world.into_iter().zip(local).collect::<Vec<_>>();

    let ((x0, y0), (l0x, l0y)) = references[0];
    let r = tx.abs_diff(l0x) + ty.abs_diff(l0y);
    let mut candidates = (x0.saturating_sub(r)..=x0 + r)
        .flat_map(|x| (y0.saturating_sub(r)..=y0 + r).map(move |y| (x, y)))
        .filter(|&(x, y)| {
            [false, true].into_iter().any(|swap| {
                references.iter().all(|&((wx, wy), (lx, ly))| {
                    let (ax, ay) = (tx.abs_diff(lx), ty.abs_diff(ly));
                    let (ax, ay) = if swap { (ay, ax) } else { (ax, ay) };
                    x.abs_diff(wx) == ax && y.abs_diff(wy) == ay
                })
            })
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
