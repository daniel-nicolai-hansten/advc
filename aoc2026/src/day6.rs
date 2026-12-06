use petgraph::algo::dijkstra;
use petgraph::graph::NodeIndex;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;

use aoc_runner_derive::{aoc, aoc_generator};
use nom::character::complete::u32 as nom_u32;
use nom::{IResult, Parser, character::complete::char, multi::separated_list1, sequence::separated_pair};
use petgraph::dot::Dot;
use petgraph::graph::UnGraph;

#[aoc_generator(day6)]
fn parse(input: &str) -> (UnGraph<u32, ()>, HashMap<u32, NodeIndex>) {
    let (_rest, list) = parser(input).unwrap();
    let mut graph = UnGraph::<u32, ()>::new_undirected();
    let mut nodes = HashMap::new();
    for (from, to_list) in list {
        let from_node = *nodes.entry(from).or_insert_with(|| graph.add_node(from));
        for to in to_list {
            let to_node = *nodes.entry(to).or_insert_with(|| graph.add_node(to));
            let _edge = graph.add_edge(from_node, to_node, ());
        }
    }

    (graph, nodes)
}
fn parser(input: &str) -> IResult<&str, Vec<(u32, Vec<u32>)>> {
    separated_list1(char('\n'), separated_pair(nom_u32, char('-'), separated_list1(char(','), nom_u32))).parse(input)
}
#[aoc(day6, part1)]
fn part1((input, _nodes): &(UnGraph<u32, ()>, HashMap<u32, NodeIndex>)) -> u32 {
    let dot_output = format!("{:?}", Dot::with_config(&input, &[petgraph::dot::Config::EdgeNoLabel]));
    fs::write("d6.dot", dot_output).unwrap();
    find_center_node(input).map(|node| input[node]).unwrap_or(0)
}

fn find_center_node(graph: &UnGraph<u32, ()>) -> Option<NodeIndex> {
    graph
        .node_indices()
        .filter_map(|start| {
            let distances = dijkstra(graph, start, None, |_| 1);
            if distances.len() < graph.node_count() {
                return None;
            }
            let eccentricity = distances.values().copied().max().unwrap_or(0);
            Some((start, eccentricity))
        })
        .min_by_key(|&(_node, ecc)| ecc)
        .map(|(node, _ecc)| node)
}

#[aoc(day6, part2)]
fn part2((input, nodes): &(UnGraph<u32, ()>, HashMap<u32, NodeIndex>)) -> String {
    let dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    for corner in input.node_indices().filter(|&n| input.neighbors(n).count() == 2) {
        let neighbors = input.neighbors(corner).collect::<Vec<_>>();
        for (east, south) in [(neighbors[0], neighbors[1]), (neighbors[1], neighbors[0])] {
            let mut coords: HashMap<NodeIndex, (i32, i32)> = HashMap::new();
            let mut occupied: HashSet<(i32, i32)> = HashSet::new();
            let mut queue: VecDeque<NodeIndex> = VecDeque::new();

            coords.insert(corner, (0, 0));
            coords.insert(east, (1, 0));
            coords.insert(south, (0, 1));
            occupied.insert((0, 0));
            occupied.insert((1, 0));
            occupied.insert((0, 1));
            queue.push_back(east);
            queue.push_back(south);

            while let Some(curr) = queue.pop_front() {
                let (cx, cy) = coords[&curr];
                let mut placed = false;
                let mut tried = false;
                for neighbor in input.neighbors(curr) {
                    if coords.contains_key(&neighbor) {
                        continue;
                    }
                    tried = true;
                    let valid_spots: Vec<_> = dirs
                        .iter()
                        .map(|&(dx, dy)| (cx + dx, cy + dy))
                        .filter(|pos| !occupied.contains(pos))
                        .filter(|&(px, py)| {
                            input.neighbors(neighbor).all(|nn| match coords.get(&nn) {
                                Some(&(nx, ny)) => (px - nx).abs() + (py - ny).abs() == 1,
                                _ => true,
                            }) && px >= 0
                                && py >= 0
                        })
                        .collect();

                    if valid_spots.len() == 1 {
                        let pos = valid_spots[0];
                        coords.insert(neighbor, pos);
                        occupied.insert(pos);
                        queue.push_back(neighbor);
                        placed = true;
                    }
                }
                if !placed && tried {
                    queue.push_back(curr);
                }
            }
            let (n1, n2, n3) = (nodes[&1], nodes[&2], nodes[&3]);
            let (c1, c2, c3) = (coords[&n1], coords[&n2], coords[&n3]);
            let diff1 = (47 - c1.0, 30 - c1.1);
            let diff2 = (29 - c2.0, 59 - c2.1);
            let diff3 = (56 - c3.0, 35 - c3.1);
            if diff1 == diff2 && diff2 == diff3 {
                let light = nodes[&2026];
                let lightpos = (coords[&light].0 + diff1.0, coords[&light].1 + diff1.1);
                return format!("{},{}", lightpos.0, lightpos.1);
            }
        }
    }
    "".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    const TEST_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(TEST_INPUT)), 6);
    }

    #[test]
    fn part2_example() {
        // assert_eq!(part2(&parse(TEST_INPUT)), 0);
    }
}
