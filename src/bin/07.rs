use std::{collections::HashMap, str::FromStr};

use enum_dispatch::enum_dispatch;
use itertools::Itertools;
use z3::{
    SatResult, Solver,
    ast::{Bool, Int, Real},
};

advent_of_code::solution!(7);

#[enum_dispatch]
trait Followable {
    fn follow(
        &self,
        points: &mut HashMap<String, (u64, u64)>,
        instructions: &HashMap<String, Instruction>,
    ) -> (u64, u64);
}

mod instruction {
    use std::collections::HashMap;

    use crate::{Followable, Instruction};

    pub struct At {
        pub point: String,
        pub x: u64,
        pub y: u64,
    }

    impl Followable for At {
        fn follow(
            &self,
            points: &mut HashMap<String, (u64, u64)>,
            _instructions: &HashMap<String, Instruction>,
        ) -> (u64, u64) {
            let val = (self.x, self.y);
            points.insert(self.point.clone(), val);
            val
        }
    }

    pub struct From {
        pub point: String,
        pub dx: i64,
        pub dy: i64,
        pub other: String,
    }

    impl Followable for From {
        fn follow(
            &self,
            points: &mut HashMap<String, (u64, u64)>,
            instructions: &HashMap<String, Instruction>,
        ) -> (u64, u64) {
            let other = points.get(&self.other).cloned().unwrap_or_else(|| {
                instructions
                    .get(&self.other)
                    .unwrap()
                    .follow(points, instructions)
            });
            let val = (
                other.0.checked_add_signed(self.dx).unwrap(),
                other.1.checked_add_signed(self.dy).unwrap(),
            );
            points.insert(self.point.clone(), val);
            val
        }
    }

    pub struct Between {
        pub point: String,
        pub other_a: String,
        pub other_b: String,
    }

    impl Followable for Between {
        fn follow(
            &self,
            points: &mut HashMap<String, (u64, u64)>,
            instructions: &HashMap<String, Instruction>,
        ) -> (u64, u64) {
            let other_a = points.get(&self.other_a).cloned().unwrap_or_else(|| {
                instructions
                    .get(&self.other_a)
                    .unwrap()
                    .follow(points, instructions)
            });
            let other_b = points.get(&self.other_b).cloned().unwrap_or_else(|| {
                instructions
                    .get(&self.other_b)
                    .unwrap()
                    .follow(points, instructions)
            });
            let val = ((other_a.0 + other_b.0) / 2, (other_a.1 + other_b.1) / 2);
            points.insert(self.point.clone(), val);
            val
        }
    }
}

#[enum_dispatch(Followable)]
enum Instruction {
    At(instruction::At),
    From(instruction::From),
    Between(instruction::Between),
}

impl Instruction {
    fn point(&self) -> String {
        match self {
            Self::At(instruction::At { point, .. }) => point,
            Self::From(instruction::From { point, .. }) => point,
            Self::Between(instruction::Between { point, .. }) => point,
        }
        .clone()
    }
}

impl FromStr for Instruction {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut words = s.split_ascii_whitespace();
        let point = words.next().unwrap().to_string();
        let _is = words.next().unwrap();

        Ok(match words.next().unwrap() {
            "at" => {
                let (x, y) = words
                    .next()
                    .unwrap()
                    .split(',')
                    .map(|x| x.parse().unwrap())
                    .collect_tuple()
                    .unwrap();
                Self::At(instruction::At { point, x, y })
            }
            "between" => {
                let (other_a, _and, other_b) =
                    words.map(ToString::to_string).collect_tuple().unwrap();
                Self::Between(instruction::Between {
                    point,
                    other_a,
                    other_b,
                })
            }
            vector => {
                let (dx, dy) = vector
                    .split(',')
                    .map(|x| x.parse().unwrap())
                    .collect_tuple()
                    .unwrap();
                let (_from, other) = words.map(ToString::to_string).collect_tuple().unwrap();
                Self::From(instruction::From {
                    point,
                    dx,
                    dy,
                    other,
                })
            }
        })
    }
}

fn parse_input(input: &str) -> HashMap<String, Instruction> {
    input
        .trim()
        .lines()
        .map(|line| Instruction::from_str(line).unwrap())
        .map(|instr| (instr.point(), instr))
        .collect()
}

fn solve(input: &str, target: &str) -> (u64, u64) {
    let input = parse_input(input);
    let mut points = HashMap::new();
    input.get(target).unwrap().follow(&mut points, &input)
}

pub fn part_one(input: &str) -> Option<String> {
    let (x, y) = solve(input, "SHOVEL");
    Some(format!("{x},{y}"))
}

pub fn part_two(input: &str) -> Option<String> {
    let solver = Solver::new();
    let location = |name: &str| [0, 1].map(|axis| Real::new_const(format!("{name}_{axis}")));

    let input = parse_input(input);
    for (point, instr) in input.into_iter() {
        let point = location(&point);
        for axis in 0..2 {
            let value = match &instr {
                Instruction::At(instr) => Int::from_u64([instr.x, instr.y][axis]).to_real(),
                Instruction::From(instr) => {
                    &location(&instr.other)[axis]
                        + Real::from_rational([instr.dx, instr.dy][axis], 1)
                }
                Instruction::Between(instr) => {
                    (&location(&instr.other_a)[axis] + &location(&instr.other_b)[axis])
                        / Real::from_rational(2, 1)
                }
            };
            solver.assert(point[axis].eq(&value));
        }
    }

    if solver.check() != SatResult::Sat {
        return None;
    }
    let model = solver.get_model()?;
    let [x, y] = location("X");
    let x_value = model.eval(&x, true)?;
    let y_value = model.eval(&y, true)?;

    solver.assert(Bool::or(&[x.eq(&x_value).not(), y.eq(&y_value).not()]));
    if solver.check() != SatResult::Unsat {
        return None;
    }
    let (x, x_denom) = x_value.as_rational()?;
    let (y, y_denom) = y_value.as_rational()?;
    (x_denom == 1 && y_denom == 1).then(|| format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two_example_one() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some("2,0".to_string()));
    }

    #[test]
    fn test_part_two_example_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some("6,0".to_string()));
    }
}
