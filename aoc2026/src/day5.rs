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
fn parse(input: &str) -> Vec<ButtonAction> {
    let (_, actions) = parser(input).unwrap();
    actions
}
fn parser(input: &str) -> IResult<&str, Vec<ButtonAction>> {
    let number = |input| map(nom_u8, ButtonAction::Num).parse(input);
    let mult = |input| map(preceded(char('*'), nom_u8), ButtonAction::Mult).parse(input);
    let div = |input| map(preceded(char('/'), nom_u8), ButtonAction::Div).parse(input);
    let replace = |input| map(separated_pair(nom_u8, tag("->"), nom_u8), |(from, to)| ButtonAction::Replace(from, to)).parse(input);
    let oct = |input| map(tag("oct"), |_| ButtonAction::Oct).parse(input);
    let bksp = |input| map(tag("bksp"), |_| ButtonAction::Bksp).parse(input);
    let (rest, actions) = separated_list1(space1, delimited(char('['), alt((mult, div, replace, oct, bksp, number)), char(']'))).parse(input)?;
    Ok((rest, actions))
}

#[aoc(day5, part1)]
fn part1(input: &[ButtonAction]) -> usize {
    let mut states = HashSet::new();
    recurse(input, 0, &mut states, 2);
    states.iter().sum()
}

fn press(action: ButtonAction, state: &mut usize) {
    let newstate = match action {
        ButtonAction::Num(n) => *state * 10 + n as usize,
        ButtonAction::Mult(n) => *state * n as usize,
        ButtonAction::Div(n) => *state / n as usize,
        ButtonAction::Replace(from, to) => int_to_b10_arr(*state)
            .iter()
            .map(|n| match *n == from {
                true => to,
                false => *n,
            })
            .enumerate()
            .fold(0, |acc, (i, d)| acc + d as usize * 10_usize.pow(i as u32)),
        ButtonAction::Oct => format!("{:o}", state).parse().unwrap(),
        ButtonAction::Bksp => *state / 10,
    };
    if newstate < 10000 {
        *state = newstate;
    }
}
fn int_to_b10_arr(mut n: usize) -> Vec<u8> {
    let mut ret = Vec::new();
    while n != 0 || ret.is_empty() {
        ret.push((n % 10).try_into().unwrap_or(0));
        n /= 10;
    }
    ret
}
fn recurse(actions: &[ButtonAction], state: usize, visited: &mut HashSet<usize>, depth: usize) {
    for &action in actions {
        let mut new_state = state;
        press(action, &mut new_state);
        if visited.insert(new_state) && depth != 0 {
            recurse(actions, new_state, visited, depth - 1);
        }
    }
}
#[aoc(day5, part2)]
fn part2(input: &[ButtonAction]) -> usize {
    let mut visited = HashSet::new();
    let state = 0;
    recurse(input, state, &mut visited, usize::MAX);
    visited.into_iter().sum()
}
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum ButtonAction {
    Num(u8),
    Mult(u8),
    Div(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}
#[cfg(test)]
mod tests {
    use crate::day5::ButtonAction;

    use super::*;
    const TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(TEST_INPUT)), 4268);
        let mut state = 0;
        press(ButtonAction::Replace(0, 8), &mut state);
        assert_eq!(state, 8);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(TEST_INPUT)), 35332647);
    }
}
