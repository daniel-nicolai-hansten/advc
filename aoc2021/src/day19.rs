use std::collections::{HashSet, VecDeque};

use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use nom::bytes::complete::{tag, take_while};
use nom::character::complete::{i32 as nom_i32, newline};
use nom::multi::{many1, separated_list1};

use crate::pos3::{Coord, Pos};
use nom::sequence::{delimited, preceded, terminated};
use nom::{AsChar, IResult, Parser};
#[aoc_generator(day19)]
fn parse(input: &str) -> Vec<Vec<Pos>> {
    parser(input).unwrap().1
}
fn parser(input: &str) -> IResult<&str, Vec<Vec<Pos>>> {
    let header = |input| delimited(tag("--- scanner "), take_while(AsChar::is_alphanum), (tag(" ---"), newline)).parse(input);
    let position = |input| (terminated(nom_i32, tag(",")), terminated(nom_i32, tag(",")), nom_i32).parse(input);
    let scan = |input| preceded(header, separated_list1(newline, position)).parse(input);
    let (rest, scans) = separated_list1(many1(newline), scan).parse(input)?;
    Ok((rest, scans))
}
#[aoc(day19, part1)]
fn part1(input: &[Vec<Pos>]) -> usize {
    let mut alligened_readings = Vec::new();
    let mut unalligned_readings = VecDeque::from_iter(input.iter().map(|v| v.clone()));
    alligened_readings.push(unalligned_readings.pop_front().unwrap());
    loop {
        let current_reading = unalligned_readings.pop_front().unwrap();
        let mut curren_read_iters: Vec<_> = current_reading.iter().map(|r| r.rotations()).collect();
        let mut current_alligned = None;
        'outer: while let Some(reading) = curren_read_iters.iter_mut().map(|it| it.next()).collect::<Option<Vec<_>>>() {
            for alligned_read in &alligened_readings {
                if check_overlap(&abs_dists(&reading), &abs_dists(&alligned_read)) >= 66 {
                    let alligned_set: HashSet<Pos> = alligned_read.iter().cloned().collect();
                    for &p1 in reading.iter() {
                        for &p2 in alligned_read {
                            let diff = p1.sub(&p2);
                            let diffed_reading: HashSet<Pos> = reading.iter().map(|&p| p.sub(&diff)).collect();
                            if diffed_reading.intersection(&alligned_set).count() >= 12 {
                                current_alligned = Some(diffed_reading.into_iter().collect());
                                break 'outer;
                            }
                        }
                    }
                }
            }
        }
        match current_alligned {
            Some(reading) => alligened_readings.push(reading),
            None => unalligned_readings.push_back(current_reading),
        }
        if unalligned_readings.is_empty() {
            break;
        }
    }
    let mut aligned_sorted: Vec<_> = alligened_readings.iter().flatten().collect();
    aligned_sorted.sort();
    aligned_sorted.dedup();
    aligned_sorted.len()
}
fn check_overlap(reading: &[(u32, u32, u32)], target_reading: &[(u32, u32, u32)]) -> usize {
    let reading: HashSet<&(u32, u32, u32)> = HashSet::from_iter(reading);
    let target_reading = HashSet::from_iter(target_reading);
    reading.intersection(&target_reading).count()
}
fn abs_dists(reading: &[Pos]) -> Vec<(u32, u32, u32)> {
    reading.iter().tuple_combinations().map(|(p1, p2)| p1.dist(p2)).collect()
}

#[aoc(day19, part2)]
fn part2(input: &[Vec<Pos>]) -> u32 {
    let mut alligened_readings = Vec::new();
    let mut unalligned_readings = VecDeque::from_iter(input.iter().map(|v| v.clone()));
    let mut scanner_positions = Vec::new();
    alligened_readings.push(unalligned_readings.pop_front().unwrap());
    scanner_positions.push((0, 0, 0));
    loop {
        let current_reading = unalligned_readings.pop_front().unwrap();
        let mut curren_read_iters: Vec<_> = current_reading.iter().map(|r| r.rotations()).collect();
        let mut current_alligned = None;
        'outer: while let Some(reading) = curren_read_iters.iter_mut().map(|it| it.next()).collect::<Option<Vec<_>>>() {
            for alligned_read in &alligened_readings {
                if check_overlap(&abs_dists(&reading), &abs_dists(&alligned_read)) >= 66 {
                    let alligned_set: HashSet<Pos> = alligned_read.iter().cloned().collect();
                    for &p1 in reading.iter() {
                        for &p2 in alligned_read {
                            let diff = p1.sub(&p2);

                            let diffed_reading: HashSet<Pos> = reading.iter().map(|&p| p.sub(&diff)).collect();
                            if diffed_reading.intersection(&alligned_set).count() >= 12 {
                                current_alligned = Some(diffed_reading.into_iter().collect());
                                scanner_positions.push(diff);
                                break 'outer;
                            }
                        }
                    }
                }
            }
        }
        match current_alligned {
            Some(reading) => alligened_readings.push(reading),
            None => unalligned_readings.push_back(current_reading),
        }
        if unalligned_readings.is_empty() {
            break;
        }
    }
    scanner_positions
        .iter()
        .tuple_combinations()
        .map(|(p1, p2)| p1.dist_manhattan(p2))
        .max()
        .unwrap()
}

static EXAMPLE: &str = "--- scanner 0 ---
-1,-1,1
-2,-2,2
-3,-3,3
-2,-3,1
5,6,-4
8,0,7

--- scanner 1 ---
1,-1,1
2,-2,2
3,-3,3
2,-1,3
-5,4,-6
-8,-7,0

--- scanner 2 ---
-1,-1,-1
-2,-2,-2
-3,-3,-3
-1,-3,-2
4,6,5
-7,0,8

--- scanner 3 ---
1,1,-1
2,2,-2
3,3,-3
1,3,-2
-4,-6,5
7,0,8

--- scanner 4 ---
1,1,1
2,2,2
3,3,3
3,1,2
-6,-4,-5
0,7,-8";
static EXAMPLE2: &str = "--- scanner 0 ---
404,-588,-901
528,-643,409
-838,591,734
390,-675,-793
-537,-823,-458
-485,-357,347
-345,-311,381
-661,-816,-575
-876,649,763
-618,-824,-621
553,345,-567
474,580,667
-447,-329,318
-584,868,-557
544,-627,-890
564,392,-477
455,729,728
-892,524,684
-689,845,-530
423,-701,434
7,-33,-71
630,319,-379
443,580,662
-789,900,-551
459,-707,401

--- scanner 1 ---
686,422,578
605,423,415
515,917,-361
-336,658,858
95,138,22
-476,619,847
-340,-569,-846
567,-361,727
-460,603,-452
669,-402,600
729,430,532
-500,-761,534
-322,571,750
-466,-666,-811
-429,-592,574
-355,545,-477
703,-491,-529
-328,-685,520
413,935,-424
-391,539,-444
586,-435,557
-364,-763,-893
807,-499,-711
755,-354,-619
553,889,-390

--- scanner 2 ---
649,640,665
682,-795,504
-784,533,-524
-644,584,-595
-588,-843,648
-30,6,44
-674,560,763
500,723,-460
609,671,-379
-555,-800,653
-675,-892,-343
697,-426,-610
578,704,681
493,664,-388
-671,-858,530
-667,343,800
571,-461,-707
-138,-166,112
-889,563,-600
646,-828,498
640,759,510
-630,509,768
-681,-892,-333
673,-379,-804
-742,-814,-386
577,-820,562

--- scanner 3 ---
-589,542,597
605,-692,669
-500,565,-823
-660,373,557
-458,-679,-417
-488,449,543
-626,468,-788
338,-750,-386
528,-832,-391
562,-778,733
-938,-730,414
543,643,-506
-524,371,-870
407,773,750
-104,29,83
378,-903,-323
-778,-728,485
426,699,580
-438,-605,-362
-469,-447,-387
509,732,623
647,635,-688
-868,-804,481
614,-800,639
595,780,-596

--- scanner 4 ---
727,592,562
-293,-554,779
441,611,-461
-714,465,-776
-743,427,-804
-660,-479,-426
832,-632,460
927,-485,-438
408,393,-506
466,436,-512
110,16,151
-258,-428,682
-393,719,612
-211,-452,876
808,-476,-593
-575,615,604
-485,667,467
-680,325,-822
-627,-443,-432
872,-547,-609
833,512,582
807,604,487
839,-516,451
891,-625,532
-652,-548,-490
30,-46,-14";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE2)), 79);
    }
    #[test]
    fn combinations() {
        let items = (0..12).collect::<Vec<i32>>();
        let combinations = items.iter().combinations(2).count();

        assert_eq!(combinations, 66);
    }

    // #[test]
    // fn part2_example() {
    //     assert_eq!(part2(&parse(EXAMPLE)), "<RESULT>");
    // }
}
