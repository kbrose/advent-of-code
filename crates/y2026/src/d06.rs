use std::collections::{HashMap, HashSet};

use shared::Problem;

type NodeType = u16;

struct Graph {
    adj_mat: Vec<Vec<bool>>,
    nodes: Vec<NodeType>,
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

    Graph { adj_mat, nodes }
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

    let grid = get_grid(&graph);

    graph.nodes[grid[grid.len() / 2][grid.len() / 2].unwrap()]
}

fn get_grid(graph: &Graph) -> Vec<Vec<Option<usize>>> {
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
    grid
}

fn compute_2(contents: &str) -> String {
    let graph = parse_input(contents);

    let grid = get_grid(&graph);

    let mut pos_1 = (0, 0);
    let mut pos_2 = (0, 0);
    let mut pos_3 = (0, 0);
    let mut pos_2026 = (0, 0);
    for (i, row) in grid.iter().enumerate() {
        let i = i as i64;
        for (j, node_index) in row.iter().enumerate() {
            let j = j as i64;
            let node = graph.nodes[node_index.unwrap()];
            if node == 1 {
                pos_1 = (i, j);
            } else if node == 2 {
                pos_2 = (i, j);
            } else if node == 3 {
                pos_3 = (i, j);
            } else if node == 2026 {
                pos_2026 = (i, j);
            }
        }
    }

    let exp_1 = (47, 30);
    let exp_2 = (29, 59);
    let exp_3 = (56, 35);

    // Loop over all possible coordinate transforms. The first layer
    // of transforms are defined by: (1) flip, (2) rotate multiple of 90 degrees
    for swap_xy in [true, false] {
        for neg_x in [true, false] {
            for neg_y in [true, false] {
                let f = |(a, b): (i64, i64)| {
                    let mut out = (a, b);
                    if neg_x {
                        out = (-out.0, out.1);
                    }
                    if neg_y {
                        out = (out.0, -out.1);
                    }
                    if swap_xy {
                        out = (out.1, out.0);
                    }
                    out
                };
                let new_1 = f(pos_1);
                let translation = (exp_1.0 - new_1.0, exp_1.1 - new_1.1);
                // The actual transform of interest is the flip/rotations
                // followed by the translation.
                let g = |(a, b)| {
                    let new = f((a, b));
                    (new.0 + translation.0, new.1 + translation.1)
                };
                // The transform is valid if 2 and 3 get mapped to the right spot.
                if g(pos_2) == exp_2 && g(pos_3) == exp_3 {
                    let out = g(pos_2026);
                    return format!("{},{}", out.0, out.1);
                }
            }
        }
    }

    panic!("No solution found!");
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
        "42,40".to_string()
    }
}
