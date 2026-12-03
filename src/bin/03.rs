use std::collections::HashSet;

use itertools::Itertools;

advent_of_code::solution!(3);

fn parse_input(input: &str) -> Vec<Vec<bool>> {
    input
        .trim()
        .lines()
        .map(|l| l.trim())
        .map(|l| {
            l.chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    _ => unimplemented!(),
                })
                .collect()
        })
        .collect()
}

fn rows_cols(input: Vec<Vec<bool>>) -> (Vec<HashSet<usize>>, Vec<HashSet<usize>>) {
    let rows = input
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .filter(|(_, x)| **x)
                .map(|(idx, _)| idx)
                .collect()
        })
        .collect();

    let cols = (0..input[0].len())
        .map(|col| {
            input
                .iter()
                .map(|row| row[col])
                .enumerate()
                .filter(|(_, x)| *x)
                .map(|(idx, _)| idx)
                .collect()
        })
        .collect();

    (rows, cols)
}

pub fn part_one(input: &str) -> Option<u64> {
    let input = parse_input(input);
    let (rows, cols) = rows_cols(input);

    let mut squares = HashSet::new();

    for (i, row) in rows.iter().enumerate() {
        for j in row {
            for in_row in row {
                if in_row == j {
                    continue;
                }

                let side = j.abs_diff(*in_row);
                let in_col = i + side;

                let sorted: (Vec<_>, Vec<_>) = (
                    [*j, *in_row].into_iter().sorted().collect(),
                    [i, in_col].into_iter().sorted().collect(),
                );

                if cols[*j].contains(&in_col)
                    && cols[*in_row].contains(&in_col)
                    && !squares.contains(&sorted)
                {
                    squares.insert(sorted);
                }
            }
        }
    }

    Some(squares.len() as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(
            part_one(
                r#"
            #...#
            .....
            .....
            .....
            #...#
            "#
            ),
            Some(1)
        );

        assert_eq!(
            part_one(
                r#"
            .#..#
            .....
            .....
            .#..#
            .....
            "#
            ),
            Some(1)
        );

        assert_eq!(
            part_one(
                r#"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
            "#
            ),
            Some(1)
        );

        assert_eq!(
            part_one(
                r#"
            #..#
            .##.
            .##.
            #..#
            "#
            ),
            Some(2)
        );

        assert_eq!(
            part_one(
                r#"
            #...#
            .....
            ..#.#
            .....
            #.#.#
            "#
            ),
            Some(2)
        );

        assert_eq!(
            part_one(
                r#"
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
            "#
            ),
            Some(2)
        );

        assert_eq!(
            part_one(
                r#"
            .##..
            .##.#
            .....
            #.##.
            ..##.
            "#
            ),
            Some(2)
        );

        assert_eq!(
            part_one(
                r#"
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
            "#
            ),
            Some(5)
        );

        assert_eq!(
            part_one(
                r#"
            #####
            #####
            #####
            #####
            #####
            "#
            ),
            Some(30)
        );
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            part_one(
                r#"
                #...#
                .....
                .....
                .....
                #...#
            "#
            ),
            Some(1)
        );
        
        assert_eq!(
            part_one(
                r#"
                .#...
                ....#
                .....
                #....
                ...#.
            "#
            ),
            Some(1)
        );
        
        assert_eq!(
            part_one(
                r#"
                ..#..
                .....
                #...#
                .....
                ..#..
            "#
            ),
            Some(1)
        );
        
        assert_eq!(
            part_one(
                r#"
                ....#..
                .......
                #......
                .......
                ......#
                .......
                ..#....
            "#
            ),
            Some(1)
        );
        
        assert_eq!(
            part_one(
                r#"
                #..#..#
                .......
                .......
                #..#..#
                .......
                .......
                #..#..#
            "#
            ),
            Some(6)
        );
        
        assert_eq!(
            part_one(
                r#"
                ..#....
                ....#..
                .#....#
                ...#...
                #....#.
                ..#....
                ....#..
            "#
            ),
            Some(6)
        );
        
        assert_eq!(
            part_one(
                r#"
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            "#
            ),
            Some(5)
        );

        assert_eq!(
            part_one(
                r#"
                #######
                #######
                #######
                #######
                #######
                #######
                #######
            "#
            ),
            Some(196)
        );
    }
}
