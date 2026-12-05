use std::collections::HashMap;

use aoc_runner_derive::{aoc, aoc_generator};
#[aoc_generator(day1)]
fn parse(input: &str) -> Vec<(i32, i32)> {
    let mut tots = HashMap::new();
    for line in input.lines() {
        tots.entry(line.parse().unwrap()).and_modify(|n| *n += 1).or_insert(1);
    }
    let mut tots: Vec<(i32, i32)> = tots.iter().map(|(n1, n2)| (*n2, *n1)).collect();
    tots.sort();
    tots
}

#[aoc(day1, part1)]
fn part1(input: &[(i32, i32)]) -> i32 {
    input.iter().rev().take(3).fold(1, |acc, (_, number)| acc * number)
}

#[aoc(day1, part2)]
fn part2(input: &[(i32, i32)]) -> i32 {
    input.iter().take(3).fold(1, |acc, (_, number)| acc * number)
}

#[cfg(test)]
mod tests {
    const TESTINPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(TESTINPUT)), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(TESTINPUT)), 193050);
    }
}
