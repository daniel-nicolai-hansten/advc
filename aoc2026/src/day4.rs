use aoc_runner_derive::{aoc, aoc_generator};
#[aoc_generator(day4)]
fn parse(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

#[aoc(day4, part1)]
fn part1(input: &[Vec<char>]) -> usize {
    let mut sum = 0;
    for code in input {
        if let Some(size) = find_unique_window(&code) {
            sum += size;
        }
    }
    sum
}

fn find_unique_window(input: &[char]) -> Option<usize> {
    for n in 1..=input.len() {
        let mut window = None;
        let mut uniquevec = Vec::new();
        for chars in input.chunks(n) {
            match window {
                None => {
                    window = Some(chars.to_vec());
                    for &c in chars {
                        match c {
                            '?' => uniquevec.push(0),
                            _ => uniquevec.push(1),
                        }
                    }
                }
                Some(ref mut prev) => {
                    for (i, &c) in chars.iter().enumerate() {
                        match c {
                            '?' => (),
                            _ if c == prev[i] => (),
                            _ if prev[i] == '?' => {
                                prev[i] = c;
                                uniquevec[i] += 1
                            }
                            _ => uniquevec[i] += 1,
                        }
                    }
                }
            }
        }
        if uniquevec.iter().all(|&x| x <= 1) {
            return Some(n);
        }
    }
    None
}
#[aoc(day4, part2)]
fn part2(input: &[Vec<char>]) -> usize {
    let chars: Vec<char> = input.iter().flatten().cloned().collect();
    find_unique_window(&chars).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    const TEST_INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    const TESTINPUT2: &str = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(TEST_INPUT)), 16);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part1(&parse(TESTINPUT2)), 16);
    }
}
