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

// fn parse_input(input: &str) -> Vec<(usize, usize)> {
//     input
//         .trim()
//         .lines()
//         .map(|l| l.trim())
//         .enumerate()
//         .flat_map(|(i, l)| {
//             l.chars()
//                 .enumerate()
//                 .filter_map(|(j, c)| if c == '#' { Some((i, j)) } else { None })
//                 .collect::<Vec<_>>()
//         })
//         .collect()
// }

fn rows_cols(input: Vec<Vec<bool>>) -> (Vec<HashSet<isize>>, Vec<HashSet<isize>>) {
    let rows = input
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .filter(|(_, x)| **x)
                .map(|(idx, _)| idx as isize)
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
                .map(|(idx, _)| idx as isize)
                .collect()
        })
        .collect();

    (rows, cols)
}

pub fn part_one(input: &str) -> Option<u64> {
    dbg!("start");
    let input = parse_input(input);
    let (rows, cols) = rows_cols(input);

    let mut squares = HashSet::new();

    for (i, row) in rows.iter().enumerate() {
        let i = i as isize;
        for j in row {
            for in_row in row {
                if in_row == j {
                    continue;
                }

                let side = j.abs_diff(*in_row) as isize;
                let in_col = i + side;
                if in_col < 0 {
                    continue;
                }

                let sorted: (Vec<_>, Vec<_>) = (
                    [*j, *in_row].into_iter().sorted().collect(),
                    [i, in_col].into_iter().sorted().collect(),
                );

                if cols[*j as usize].contains(&in_col)
                    && cols[*in_row as usize].contains(&in_col)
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
        // let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        // assert_eq!(result, None);
    }
}
