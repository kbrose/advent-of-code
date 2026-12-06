use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet},
};

use shared::Problem;

type NodeType = u16;

struct Graph {
    adj_mat: Vec<Vec<bool>>,
    nodes: Vec<NodeType>,
    node_to_index: HashMap<NodeType, usize>,
}

impl Graph {
    fn num_nodes(&self) -> usize {
        self.adj_mat.len()
    }

    fn num_edges(&self, idx: usize) -> u8 {
        self.adj_mat[idx]
            .iter()
            .map(|e| if *e { 1 } else { 0 })
            .reduce(|acc, e| acc + e)
            .unwrap_or(0)
    }

    fn neighbors(&self, idx: usize) -> Vec<usize> {
        self.adj_mat[idx]
            .iter()
            .enumerate()
            .filter_map(|(i, e)| if *e { Some(i) } else { None })
            .collect()
    }
}

fn parse_input(contents: &str) -> Graph {
    let mut nodes: HashSet<NodeType> = HashSet::new();
    let mut edges: Vec<(NodeType, NodeType)> = vec![];
    for line in contents.trim().lines() {
        let mut split = line.split('-');
        let node1: NodeType = split
            .next()
            .expect("Unexpected input format")
            .parse()
            .expect("Unable to parse as number");
        nodes.insert(node1);
        for other_node_str in split.next().expect("Unexpected input format").split(',') {
            let node2: NodeType = other_node_str.parse().expect("Unable to parse as number");
            nodes.insert(node2);
            edges.push((node1, node2));
        }
    }

    let mut nodes: Vec<_> = nodes.into_iter().collect();
    nodes.sort();
    let mut node_to_index: HashMap<NodeType, usize> = HashMap::new();
    for (i, node) in nodes.iter().enumerate() {
        node_to_index.insert(*node, i);
    }

    let mut adj_mat = vec![vec![false; nodes.len()]; nodes.len()];
    for (n1, n2) in edges.iter() {
        adj_mat[node_to_index[n1]][node_to_index[n2]] = true;
        adj_mat[node_to_index[n2]][node_to_index[n1]] = true;
    }

    Graph {
        adj_mat,
        nodes,
        node_to_index,
    }
}

fn adjacent_empty_grid_spots(
    pos: (usize, usize),
    grid: &Vec<Vec<Option<usize>>>,
) -> Vec<(usize, usize)> {
    let mut possible_spots = vec![];
    for (x_delta, y_delta) in [(0, 1), (0, -1), (-1, 0), (1, 0)] {
        let pos = if x_delta < 0 {
            (pos.0.wrapping_sub(1), pos.1)
        } else if x_delta > 0 {
            (pos.0 + 1, pos.1)
        } else if y_delta < 0 {
            (pos.0, pos.1.wrapping_sub(1))
        } else
        /* if y_delta > 0 */
        {
            (pos.0, pos.1 + 1)
        };
        if pos.0 < grid.len() && pos.1 < grid.len() && grid[pos.0][pos.1].is_none() {
            possible_spots.push(pos);
        }
    }
    possible_spots
}

fn compute_1(contents: &str) -> NodeType {
    let graph = parse_input(contents);

    for i in 0..graph.num_nodes() {
        assert!(2 <= graph.num_edges(i));
        assert!(graph.num_edges(i) <= 4);
    }

    let mut side_len = 1;
    while side_len * side_len < graph.adj_mat.len() {
        side_len += 1;
    }
    assert_eq!(side_len * side_len, graph.adj_mat.len());

    let mut grid = vec![vec![None; side_len]; side_len];

    let mut observed: HashSet<usize> = HashSet::new();

    // I think it's impossible to ever have 3 possible spots, but just in case...
    let mut possible_spots_3: Vec<(usize, [(usize, usize); 3])> = vec![];
    let mut possible_spots_2: Vec<(usize, [(usize, usize); 2])> = vec![];
    let mut possible_spots_1: Vec<(usize, (usize, usize))> = vec![];

    // First, find any corner.
    // Finds a valid square. Unique, modulo rotation / flipping.
    for i in 0..graph.num_nodes() {
        if graph.num_edges(i) == 2 {
            grid[0][0] = Some(i);
            observed.insert(i);

            // We're going to cheat a little and pretend as if one of the neighbors
            // only has 1 possible spot.
            for neighbor in graph.neighbors(i).into_iter() {
                observed.insert(neighbor);
                possible_spots_1.push((neighbor, (0, 1)));
                break;
            }
            break;
        }
    }

    while possible_spots_1.len() > 0 || possible_spots_2.len() > 0 || possible_spots_3.len() > 0 {
        let mut placed_this_round = vec![];
        // Place all the nodes that only have 1 possible spot
        while let Some((node, pos)) = possible_spots_1.pop() {
            grid[pos.0][pos.1] = Some(node);
            placed_this_round.push(pos);

            let possible_placements = adjacent_empty_grid_spots(pos, &grid);
            for neighbor in graph.neighbors(node) {
                if !observed.contains(&neighbor) {
                    observed.insert(neighbor);
                    if graph.num_edges(neighbor) <= 3 {
                        // Sides/corners must be on edge of grid.
                        let actual_possible_placements: Vec<(usize, usize)> = possible_placements
                            .iter()
                            .filter_map(|neighbor_pos| {
                                if neighbor_pos.0 == 0
                                    || neighbor_pos.1 == 0
                                    || neighbor_pos.0 == (side_len - 1)
                                    || neighbor_pos.1 == (side_len - 1)
                                {
                                    Some(*neighbor_pos)
                                } else {
                                    None
                                }
                            })
                            .collect();
                        match actual_possible_placements.len() {
                            3 => possible_spots_3
                                .push((neighbor, actual_possible_placements.try_into().unwrap())),
                            2 => possible_spots_2
                                .push((neighbor, actual_possible_placements.try_into().unwrap())),
                            1 => possible_spots_1.push((neighbor, actual_possible_placements[0])),
                            _ => {
                                panic!("Inconceivable 1! Got {actual_possible_placements:?}")
                            }
                        }
                    } else {
                        match possible_placements.len() {
                            3 => possible_spots_3
                                .push((neighbor, possible_placements.clone().try_into().unwrap())),
                            2 => possible_spots_2
                                .push((neighbor, possible_placements.clone().try_into().unwrap())),
                            1 => possible_spots_1.push((neighbor, possible_placements[0])),
                            _ => panic!("Inconceivable 2! Got {possible_placements:?}"),
                        }
                    }
                }
            }
        }

        // If we filled in a "possible spot", it needs to be reduced (3->2 or 2->1).
        possible_spots_3 = possible_spots_3
            .into_iter()
            .filter_map(|(node, positions)| {
                let mut reduced = false;
                for placed in placed_this_round.iter() {
                    if positions[0] == *placed {
                        possible_spots_2.push((node, [positions[1], positions[2]]));
                        reduced = true;
                        break;
                    } else if positions[1] == *placed {
                        possible_spots_2.push((node, [positions[0], positions[2]]));
                        reduced = true;
                        break;
                    } else if positions[2] == *placed {
                        possible_spots_2.push((node, [positions[0], positions[1]]));
                        reduced = true;
                        break;
                    }
                }
                if reduced {
                    None
                } else {
                    Some((node, positions))
                }
            })
            .collect();

        possible_spots_2 = possible_spots_2
            .into_iter()
            .filter_map(|(node, positions)| {
                let mut reduced = false;
                for placed in placed_this_round.iter() {
                    if positions[0] == *placed {
                        possible_spots_1.push((node, positions[1]));
                        reduced = true;
                        break;
                    } else if positions[1] == *placed {
                        possible_spots_1.push((node, positions[0]));
                        reduced = true;
                        break;
                    }
                }
                if reduced {
                    None
                } else {
                    Some((node, positions))
                }
            })
            .collect();
    }

    graph.nodes[grid[grid.len() / 2][grid.len() / 2].unwrap()]
}

fn compute_2(contents: &str) -> u64 {
    let x = parse_input(contents);
    todo!()
}

pub(crate) struct Day {}

impl Problem for Day {
    fn source_code_file(&self) -> String {
        file!().to_string()
    }
    fn solve1(&self, contents: &str) -> String {
        format!("{}", compute_1(contents))
    }
    fn expected1(&self) -> String {
        "1252".to_string()
    }
    fn solve2(&self, contents: &str) -> String {
        format!("{}", compute_2(contents))
    }
    fn expected2(&self) -> String {
        "xyz".to_string()
    }
}
