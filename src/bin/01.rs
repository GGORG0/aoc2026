use itertools::Itertools;

advent_of_code::solution!(1);

fn parse_input(input: &str) -> impl DoubleEndedIterator<Item = u64> {
    input
        .lines()
        .map(|x| x.parse().unwrap())
        .counts()
        .into_iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .map(|(x, _)| x)
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(parse_input(input).take(3).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(parse_input(input).rev().take(3).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
