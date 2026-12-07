use std::collections::HashMap;
use std::collections::VecDeque;

use crate::ipos::IPos;
use aoc_runner_derive::{aoc, aoc_generator};
use nom::IResult;
use nom::Parser;
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::alpha1;
use nom::character::complete::i32 as nom_i32;
use nom::character::complete::newline;
use nom::combinator::map;
use nom::multi::separated_list1;
use nom::sequence::separated_pair;
use z3::ast::{Bool, Real};
use z3::{SatResult, Solver};

#[aoc_generator(day7)]
fn parse(input: &str) -> Vec<Instruction> {
    let (_, instructions) = parser(input).unwrap();
    instructions
}

fn parser(input: &str) -> IResult<&str, Vec<Instruction>> {
    let at = |input| {
        map(
            separated_pair(alpha1.map(|s: &str| s.to_string()), tag(" is at "), separated_pair(nom_i32, tag(","), nom_i32)),
            |(name, position)| Instruction::At(name, position),
        )
        .parse(input)
    };
    let from = |input| {
        map(
            separated_pair(
                separated_pair(alpha1.map(|s: &str| s.to_string()), tag(" is "), separated_pair(nom_i32, tag(","), nom_i32)),
                tag(" from "),
                alpha1.map(|s: &str| s.to_string()),
            ),
            |((name, position), from)| Instruction::From(name, from, position),
        )
        .parse(input)
    };
    let between = |input| {
        map(
            separated_pair(
                alpha1.map(|s: &str| s.to_string()),
                tag(" is between "),
                separated_pair(alpha1.map(|s: &str| s.to_string()), tag(" and "), alpha1.map(|s: &str| s.to_string())),
            ),
            |(name, (first, second))| Instruction::Between(name, first, second),
        )
        .parse(input)
    };

    separated_list1(newline, alt((at, from, between))).parse(input)
}
#[derive(Debug, Clone)]
enum Instruction {
    At(String, (i32, i32)),
    From(String, String, IPos),
    Between(String, String, String),
}

fn add_variable(indices: &mut HashMap<String, usize>, name: &str) -> usize {
    let next_index = indices.len();
    *indices.entry(name.to_string()).or_insert(next_index)
}

fn solve_target(input: &[Instruction], target: &str) -> Result<IPos, String> {
    let mut indices = HashMap::new();
    for instruction in input {
        match instruction {
            Instruction::At(name, _) => {
                add_variable(&mut indices, name);
            }
            Instruction::From(name, from, _) => {
                add_variable(&mut indices, name);
                add_variable(&mut indices, from);
            }
            Instruction::Between(name, first, second) => {
                add_variable(&mut indices, name);
                add_variable(&mut indices, first);
                add_variable(&mut indices, second);
            }
        }
    }
    let Some(&target_i) = indices.get(target) else {
        return Err(format!("target {target} does not occur in the instructions"));
    };

    let solver = Solver::new();
    let positions: Vec<[Real; 2]> = (0..indices.len()).map(|_| std::array::from_fn(|_| Real::fresh_const("coordinate"))).collect();
    for instruction in input {
        match instruction {
            Instruction::At(name, (x, y)) => {
                for (coordinate, value) in positions[indices[name]].iter().zip([*x, *y]) {
                    solver.assert(coordinate.eq(Real::from_rational(i64::from(value), 1)));
                }
            }
            Instruction::From(name, from, (x, y)) => {
                for (axis, value) in [*x, *y].into_iter().enumerate() {
                    solver.assert(positions[indices[name]][axis].eq(&positions[indices[from]][axis] + Real::from_rational(i64::from(value), 1)));
                }
            }
            Instruction::Between(name, first, second) => {
                for axis in 0..2 {
                    solver.assert(
                        (&positions[indices[name]][axis] * Real::from_rational(2, 1)).eq(&positions[indices[first]][axis] + &positions[indices[second]][axis]),
                    );
                }
            }
        }
    }
    match solver.check() {
        SatResult::Unsat => return Err("the instructions are inconsistent".to_string()),
        SatResult::Unknown => return Err(format!("Z3 could not solve the instructions: {:?}", solver.get_reason_unknown())),
        SatResult::Sat => {}
    }

    let model = solver.get_model().ok_or("Z3 returned no model")?;
    let x = model
        .eval(&positions[target_i][0], true)
        .ok_or("Z3 could not evaluate the target's x coordinate")?;
    let y = model
        .eval(&positions[target_i][1], true)
        .ok_or("Z3 could not evaluate the target's y coordinate")?;
    solver.assert(Bool::or(&[positions[target_i][0].eq(&x).not(), positions[target_i][1].eq(&y).not()]));
    match solver.check() {
        SatResult::Sat => return Err(format!("position of {target} is underdetermined")),
        SatResult::Unknown => return Err(format!("Z3 could not determine uniqueness: {:?}", solver.get_reason_unknown())),
        SatResult::Unsat => {}
    }
    let coordinate = |value: &Real| {
        value
            .as_rational()
            .and_then(|(numerator, denominator)| (denominator == 1).then_some(numerator))
            .and_then(|value| i32::try_from(value).ok())
            .ok_or_else(|| format!("position of {target} is not an integer coordinate"))
    };
    Ok((coordinate(&x)?, coordinate(&y)?))
}

#[aoc(day7, part1)]
fn part1(input: &[Instruction]) -> String {
    let mut positions = HashMap::new();
    let mut remaning: VecDeque<Instruction> = input.iter().cloned().collect();
    loop {
        if let Some(instruction) = remaning.pop_front() {
            match instruction {
                Instruction::At(name, position) => {
                    positions.insert(name, position);
                }
                Instruction::From(name, from, position) => {
                    if let Some(&from_position) = positions.get(&from) {
                        let actual_position = (from_position.0 + position.0, from_position.1 + position.1);
                        positions.insert(name, actual_position);
                    } else {
                        remaning.push_back(Instruction::From(name, from, position));
                    }
                }
                Instruction::Between(name, first, second) => {
                    if let (Some(&first_position), Some(&second_position)) = (positions.get(&first), positions.get(&second)) {
                        let actual_position = ((first_position.0 + second_position.0) / 2, (first_position.1 + second_position.1) / 2);
                        positions.insert(name, actual_position);
                    } else {
                        remaning.push_back(Instruction::Between(name, first, second));
                    }
                }
            }
        } else {
            break;
        }
        if let Some(pos) = positions.get("SHOVEL") {
            return format!("{},{}", pos.0, pos.1);
        }
    }
    "not found".to_string()
}

#[aoc(day7, part2)]
fn part2(input: &[Instruction]) -> String {
    match solve_target(input, "X") {
        Ok((x, y)) => format!("{x},{y}"),
        Err(error) => format!("Unable to solve X: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const TEST_INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
X is between F and C";
    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(TEST_INPUT)), "10185,13797");
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(TEST_INPUT)), "10185,13797");
    }
}
