use aoc_runner_derive::{aoc, aoc_generator};
use nom::{
    character::complete::{newline, one_of},
    multi::{many0, many1, separated_list1},
    IResult, Parser,
};
#[aoc_generator(day20)]
fn parse(input: &str) -> (Vec<bool>, Vec<Vec<bool>>) {
    let (_, (lookup, numbers)) = parser(input).unwrap();
    (lookup, numbers)
}
fn parser(input: &str) -> IResult<&str, (Vec<bool>, Vec<Vec<bool>>)> {
    let (rest, lookup) = many0(one_of(".#").map(|c| c == '#')).parse(input)?;
    let (rest, _) = many0(newline).parse(rest)?;
    let (rest, numbers) = separated_list1(newline, many1(one_of(".#").map(|c| c == '#'))).parse(rest)?;
    Ok((rest, (lookup, numbers)))
}

#[aoc(day20, part1)]
fn part1(input: &(Vec<bool>, Vec<Vec<bool>>)) -> usize {
    let (lookup, map) = input;
    let mut map = map.clone();
    for _ in 0..2 {
        map = step(&map, lookup);
    }
    map.iter().flatten().filter(|&&b| b).count()
}
// Output grows by one cell on each side; out-of-bounds cells take the background value.
fn step(map: &[Vec<bool>], lookup: &[bool]) -> Vec<Vec<bool>> {
    let (h, w) = (map.len() as i32, map[0].len() as i32);
    let get = |y, x| {
        if y < 0 || x < 0 || y >= h || x >= w {
            false
        } else {
            map[y as usize][x as usize]
        }
    };
    (-1..=h)
        .map(|y| {
            (-1..=w)
                .map(|x| {
                    let mut key = 0;
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            key = key << 1 | get(y + dy, x + dx) as usize;
                        }
                    }
                    lookup[key]
                })
                .collect()
        })
        .collect()
}
#[aoc(day20, part2)]
fn part2(input: &(Vec<bool>, Vec<Vec<bool>>)) -> usize {
    let (lookup, map) = input;
    let mut map = map.clone();
    let mut bg = false;
    for _ in 0..50 {
        map = step(&map, lookup, bg);
        bg = if bg { lookup[511] } else { lookup[0] };
    }
    map.iter().flatten().filter(|&&b| b).count()
}

#[cfg(test)]
static EXAMPLE: &str = "..#.#..#####.#.#.#.###.##.....###.##.#..###.####..#####..#....#..#..##..###..######.###...####..#..#####..##..#.#####...##.#.#..#.##..#.#......#.###.######.###.####...#.##.##..#..#..#####.....#.#....###..#.##......#.....#..#..#..##..#...##.######.####.####.#.#...#.......#..#.#.#...####.##.#......#..#...##.#.##..#...##.#.##..###.#......#.#.......#.#.#.####.###.##...#.....####.#..#..#.##.#....##..#.####....##...##..#...#......#.#.......#.......##..####..#...#.#.#...##..#.#..###..#####........#..####......#..#

#..#.
#....
##..#
..#..
..###";
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 35);
    }
    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(&parse(EXAMPLE)), "<RESULT>");
    // }
}
