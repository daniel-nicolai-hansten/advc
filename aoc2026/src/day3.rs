use aoc_runner_derive::{aoc, aoc_generator};
#[aoc_generator(day3)]
fn parse(input: &str) -> Vec<Vec<char>> {
    let mut ret = Vec::new();
    for line in input.lines() {
        ret.push(line.chars().collect());
    }
    ret
}

#[aoc(day3, part1)]
fn part1(input: &[Vec<char>]) -> usize {
    let mut count = 0;
    for (i, c) in input.iter().enumerate() {
        for (r, j) in c.iter().enumerate() {
            if *j == '#' {
                count += square(input, (i, r));
            }
        }
    }
    count
}
fn square(input: &[Vec<char>], pos: (usize, usize)) -> usize {
    let p0 = pos;
    let mut p1 = pos;
    let mut p2 = pos;
    let mut p3 = pos;
    let mut count = 0;
    loop {
        p1.1 += 1;
        p2.0 += 1;
        p3.0 += 1;
        p3.1 += 1;
        if p1.1 >= input[0].len() || p2.0 >= input.len() || p3.0 >= input.len() || p3.1 >= input[0].len() {
            break;
        }
        if input[p0.0][p0.1] == '#' && input[p1.0][p1.1] == '#' && input[p2.0][p2.1] == '#' && input[p3.0][p3.1] == '#' {
            count += 1;
        }
    }
    count
}
fn square_rotated(input: &[Vec<char>], pos: (usize, usize)) -> usize {
    let (row, col) = pos;
    let mut count = 0;
    for dr in 0..=col.min(input.len() - row - 1) {
        for dc in 1..(input.len() - row - dr).min(input[0].len() - col) {
            if input[row + dr][col + dc] == '#' && input[row + dc][col - dr] == '#' && input[row + dr + dc][col + dc - dr] == '#' {
                count += 1;
            }
        }
    }
    count
}

#[aoc(day3, part2)]
fn part2(input: &[Vec<char>]) -> usize {
    let mut count = 0;
    for (i, c) in input.iter().enumerate() {
        for (r, j) in c.iter().enumerate() {
            if *j == '#' {
                count += square_rotated(input, (i, r));
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    const TESTINPUT: &str = "#...#
.....
.....
.....
#...#";
    const TESTINPUT2: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
    const TESTINPUT3: &str = "#######
#######
#######
#######
#######
#######
#######";
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(TESTINPUT)), 1);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(TESTINPUT2)), 5);
        assert_eq!(part2(&parse(TESTINPUT3)), 196);
    }
}
