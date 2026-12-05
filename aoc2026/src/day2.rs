use aoc_runner_derive::{aoc, aoc_generator};
#[aoc_generator(day2)]
fn parse(input: &str) -> String {
    input.to_string()
}

#[aoc(day2, part1)]
fn part1(input: &str) -> u32 {
    let waypoints = "roygbv";
    let mut steps = 0;
    let mut idx = 0;
    for c in input.chars() {
        let (new_idx, step) = next(waypoints, idx, c);
        idx = new_idx;
        steps += step;
    }
    steps
}
fn next(waypoints: &str, idx: usize, c: char) -> (usize, u32) {
    let mut steps = 0;
    let mut new_idx = idx;
    while waypoints.chars().nth(new_idx).unwrap() != c {
        new_idx = (new_idx + 1) % waypoints.len();
        steps += 1;
    }
    steps = match steps {
        0 => 6,
        _ => steps,
    };
    (new_idx, steps)
}

#[aoc(day2, part2)]
fn part2(input: &str) -> u32 {
    let waypoints = "roygbv";
    let mut program: Vec<char> = input.chars().collect();
    let mut steps = 0;
    let mut idx = 0;
    while !program.is_empty() {
        let mut max_steps = 0;
        let mut max_idx = 0;
        let mut best_p_idx = 0;
        for (p_idx, p_char) in program.iter().enumerate() {
            let (new_idx, step) = next(waypoints, idx, *p_char);
            if step > max_steps {
                max_steps = step;
                max_idx = new_idx;
                best_p_idx = p_idx;
                if step == 6 {
                    break;
                }
            }
        }

        program.swap_remove(best_p_idx);
        idx = max_idx;
        steps += max_steps;
    }
    steps
}

#[cfg(test)]
mod tests {
    const TESTINPUT: &str = "obbvb";
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(TESTINPUT)), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("groovyyoyo")), 55);
    }
}
