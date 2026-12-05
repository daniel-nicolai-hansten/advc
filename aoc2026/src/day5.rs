use std::collections::HashSet;

use aoc_runner_derive::{aoc, aoc_generator};
use nom::character::complete::u8 as nom_u8;
use nom::sequence::separated_pair;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::{complete::char, complete::space1},
    combinator::map,
    multi::separated_list1,
    sequence::{delimited, preceded},
};
#[aoc_generator(day5)]
fn parse(input: &str) -> Vec<ButtonActions> {
    let (rest, actions) = parser(input).unwrap();
    println!("{:?} {}", actions, rest);
    actions
}
fn parser(input: &str) -> IResult<&str, Vec<ButtonActions>> {
    let number = |input| map(nom_u8, ButtonActions::Num).parse(input);
    let mult = |input| map(preceded(char('*'), nom_u8), ButtonActions::Mult).parse(input);
    let div = |input| map(preceded(char('/'), nom_u8), ButtonActions::Div).parse(input);
    let replace = |input| map(separated_pair(nom_u8, tag("->"), nom_u8), |(from, to)| ButtonActions::Replace(from, to)).parse(input);
    let oct = |input| map(tag("oct"), |_| ButtonActions::Oct).parse(input);
    let bksp = |input| map(tag("bksp"), |_| ButtonActions::Bksp).parse(input);
    let (rest, actions) = separated_list1(space1, delimited(char('['), alt((mult, div, replace, oct, bksp, number)), char(']'))).parse(input)?;
    Ok((rest, actions))
}

#[aoc(day5, part1)]
fn part1(input: &[ButtonActions]) -> usize {
    let states = recurse(input, 0, 2);
    states.iter().sum()
}
fn recurse(actions: &[ButtonActions], state: usize, depth: usize) -> Vec<usize> {
    let mut result = vec![0];
    for &action in actions {
        let mut new_state = state;
        press(action, &mut new_state);
        result.push(new_state);
        match depth {
            0 => (),
            _ => result.extend(recurse(actions, new_state, depth - 1)),
        };
    }
    result.sort();
    result.dedup();
    result
}
fn press(action: ButtonActions, state: &mut usize) {
    let mut newstate = *state;
    match action {
        ButtonActions::Num(n) => newstate = newstate * 10 + n as usize,
        ButtonActions::Mult(n) => {
            newstate = newstate * n as usize;
        }
        ButtonActions::Div(n) => {
            newstate /= n as usize;
        }
        ButtonActions::Replace(from, to) => {
            let mut digits = Vec::new();
            let mut n = newstate;
            if n == 0 {
                digits.push(0);
            } else {
                while n > 0 {
                    digits.push((n % 10) as u8);
                    n /= 10;
                }
            }

            for d in &mut digits {
                if *d == from {
                    *d = to;
                }
            }
            newstate = digits.iter().enumerate().fold(0, |acc, (i, &d)| acc + d as usize * 10_usize.pow(i as u32));
        }
        ButtonActions::Oct => newstate = format!("{:o}", newstate).parse::<usize>().unwrap(),
        ButtonActions::Bksp => {
            newstate /= 10;
        }
    }
    if newstate < 10000 {
        *state = newstate;
    }
}
fn recurse2(actions: &[ButtonActions], state: usize, visited: &mut HashSet<usize>) -> Vec<usize> {
    let mut result = vec![0];
    for &action in actions {
        let mut new_state = state;
        press(action, &mut new_state);
        result.push(new_state);
        if !visited.contains(&new_state) {
            visited.insert(new_state);
            result.extend(recurse2(actions, new_state, visited));
        }
    }
    result.sort();
    result.dedup();
    result
}
#[aoc(day5, part2)]
fn part2(input: &[ButtonActions]) -> usize {
    let mut visited = HashSet::new();
    let state = 0;
    let result = recurse2(input, state, &mut visited);
    result.iter().sum()
}
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum ButtonActions {
    Num(u8),
    Mult(u8),
    Div(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}
#[cfg(test)]
mod tests {
    use crate::day5::ButtonActions;

    use super::*;
    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(TEST_INPUT)), 4268);
        let mut state = 0;
        press(ButtonActions::Replace(0, 8), &mut state);
        assert_eq!(state, 8);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(TEST_INPUT)), 35332647);
    }
}
