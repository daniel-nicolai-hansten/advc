use aoc_runner_derive::{aoc, aoc_generator};
use nom::{IResult, Parser, bytes::complete::tag, character::complete::alpha1, sequence::preceded};
#[aoc_generator(day8)]
fn parse(input: &str) -> Input {
    let (_, parsed) = parser(input).unwrap();
    parsed
}
fn parser(input: &str) -> IResult<&str, Input> {
    let (rest, seed) = preceded(tag("Seed: "), alpha1).parse(input)?;
    let (rest, password_start) = preceded(tag("\nPassword start: "), nom::character::complete::usize).parse(rest)?;
    let (rest, password_length) = preceded(tag("\nPassword length: "), nom::character::complete::usize).parse(rest)?;

    Ok((
        rest,
        Input {
            seed: seed.chars().collect(),
            password_start,
            password_length,
        },
    ))
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct Input {
    seed: Vec<char>,
    password_start: usize,
    password_length: usize,
}
#[aoc(day8, part1)]
fn part1(input: &Input) -> String {
    let pass_start = input.password_start - 1;
    let pass_lenght = input.password_length;
    let mut seed = input.seed.clone();
    let mut password = Vec::new();
    let mut idx = 0;

    loop {
        let mut to_copy = seed[idx..(idx + idx + 1)].to_vec();
        while let Some(c) = to_copy.pop() {
            seed.push(c);
        }
        idx += 1;

        if seed.len() > pass_start + pass_lenght {
            password.extend_from_slice(&seed[pass_start..(pass_start + pass_lenght)]);
            break;
        }
    }
    password.into_iter().collect()
}

#[aoc(day8, part2)]
fn part2(input: &Input) -> String {
    let pass_start = input.password_start + 100000000000000 - 1;
    let pass_end = pass_start + input.password_length;

    (pass_start..pass_end).map(|pos| backtrack(&input.seed, pos)).collect()
}

fn backtrack(seed: &[char], pos: usize) -> char {
    if pos < seed.len() {
        return seed[pos];
    }
    let appended_pos = (pos - seed.len()) + 1;
    let mut block_number = (appended_pos * 2).isqrt();
    if block_number * (block_number + 1) / 2 < appended_pos {
        block_number += 1;
    }
    let block_begin = block_number * (block_number - 1) / 2 + 1;
    let pos_in_block = appended_pos - block_begin;
    let source_pos = 2 * (block_number - 1) - pos_in_block;
    backtrack(seed, source_pos)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TESTINPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";
    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(TESTINPUT)), "dceacbed".to_string());
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(TESTINPUT)), "edebcaac".to_string());
    }
}
