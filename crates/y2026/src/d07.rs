use std::collections::{HashMap, HashSet};

use shared::{Fraction, Problem};

type LocId = String;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
struct XY {
    x: i64,
    y: i64,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
enum Location {
    IsAt(XY),
    RelativeTo(LocId, XY),
    Between(LocId, LocId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Locations {
    locations: HashSet<Location>,
}

impl Locations {
    fn new() -> Self {
        Locations {
            locations: HashSet::new(),
        }
    }

    fn insert(&mut self, uncertain_location: Location) {
        self.locations.insert(uncertain_location);
    }
}

fn parse_input(contents: &str) -> (HashMap<LocId, Locations>, HashMap<LocId, Vec<LocId>>) {
    let mut locations = HashMap::new();
    let mut neighbors: HashMap<LocId, Vec<LocId>> = HashMap::new();

    for line in contents.trim().lines() {
        if let Some((id, coord_str)) = line.split_once(" is at ") {
            let (x, y) = coord_str.split_once(",").unwrap();

            locations
                .entry(id.to_string())
                .or_insert(Locations::new())
                .insert(Location::IsAt(XY {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                }));
        } else if let Some((id, between_str)) = line.split_once(" is between ") {
            let (between1, between2) = between_str.split_once(" and ").unwrap();

            locations
                .entry(id.to_string())
                .or_insert(Locations::new())
                .insert(Location::Between(
                    between1.to_string(),
                    between2.to_string(),
                ));

            for pair in [(id, between1), (id, between2), (between1, between2)] {
                neighbors
                    .entry(pair.0.to_string())
                    .or_default()
                    .push(pair.1.to_string());
                neighbors
                    .entry(pair.1.to_string())
                    .or_default()
                    .push(pair.0.to_string());
            }
        } else if let Some((id, from_str)) = line.split_once(" is ") {
            let (coord_str, from) = from_str.split_once(" from ").unwrap();
            let (x, y) = coord_str.split_once(",").unwrap();
            let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
            let xy = XY { x, y };

            locations
                .entry(id.to_string())
                .or_insert(Locations::new())
                .insert(Location::RelativeTo(from.to_string(), xy));

            neighbors
                .entry(id.to_string())
                .or_default()
                .push(from.to_string());
            neighbors
                .entry(from.to_string())
                .or_default()
                .push(id.to_string());
        } else {
            panic!("Unexpected input format: {line}");
        }
    }
    (locations, neighbors)
}

fn compute_1(contents: &str) -> String {
    let (mut locations, neighbors) = parse_input(contents);

    let xy = finder(&mut locations, neighbors, "SHOVEL");

    format!("{},{}", xy.x, xy.y)
}

fn compute_2(contents: &str) -> String {
    let (mut locations, neighbors) = parse_input(contents);

    let xy = finder(&mut locations, neighbors, "X");

    format!("{},{}", xy.x, xy.y)
}

// From 2025 day 10, with minor adapatations
fn reduced_row_echelon_form(equations: &mut Vec<Vec<Fraction>>) {
    let rows = equations.len();
    let cols = equations[0].len();

    let mut lead = 0;
    for r in 0..rows {
        if lead >= cols {
            return;
        }
        let mut i = r;
        while equations[i][lead].is_zero() {
            i += 1;
            if i == rows {
                i = r;
                lead += 1;
                if lead == cols {
                    return;
                }
            }
        }
        equations.swap(i, r);
        let lv = equations[r][lead];
        for val in equations[r].iter_mut() {
            *val /= lv;
        }
        for i in 0..rows {
            if i != r {
                let lv = equations[i][lead];
                for j in 0..cols {
                    equations[i][j] = equations[i][j] - lv * equations[r][j];
                }
            }
        }
        lead += 1;
    }
}

fn reachable_locations(neighbors: &HashMap<LocId, Vec<LocId>>, to_find: &str) -> Vec<LocId> {
    let mut observed: HashSet<LocId> = HashSet::new();
    observed.insert(to_find.to_string());

    let mut todo: Vec<LocId> = vec![to_find.to_string()];

    while let Some(loc_id) = todo.pop() {
        for neighbor in neighbors[&loc_id].iter() {
            if !observed.contains(neighbor) {
                observed.insert(neighbor.clone());
                todo.push(neighbor.clone());
            }
        }
    }

    observed.into_iter().collect()
}

fn finder(
    locations: &mut HashMap<LocId, Locations>,
    neighbors: HashMap<LocId, Vec<LocId>>,
    to_find: &str,
) -> XY {
    // We don't need to solve for _every_ variable in the puzzle input. We only
    // care about ones that are reachable from the node we want to find.
    let variables = reachable_locations(&neighbors, to_find);
    let n = variables.len();
    let loc_id_to_idx: HashMap<String, usize> =
        HashMap::from_iter(variables.iter().enumerate().map(|(i, v)| (v.clone(), i)));

    // Build the system of linear equations
    // Unlike a normal augmented matrix that has one column of constants,
    // we'll have _two_ columns of constants, one for x and one for y.
    // This is twice as fast as creating two separate system of equations.
    let mut equations = vec![];

    let equation_row_builder = || vec![Fraction::whole_number(0); n + 2];

    for (id, locations) in locations.iter() {
        if !variables.contains(id) {
            continue;
        }
        for location in locations.locations.iter() {
            match location {
                Location::IsAt(xy) => {
                    // id = xy
                    let mut equation = equation_row_builder();
                    equation[loc_id_to_idx[id]] = Fraction::whole_number(1);
                    equation[n] = Fraction::whole_number(xy.x);
                    equation[n + 1] = Fraction::whole_number(xy.y);
                    equations.push(equation);
                }
                Location::RelativeTo(other, xy) => {
                    // id = other + xy
                    // id - other = xy
                    let mut equation = equation_row_builder();
                    equation[loc_id_to_idx[id]] = Fraction::whole_number(1);
                    equation[loc_id_to_idx[other]] = Fraction::whole_number(-1);
                    equation[n] = Fraction::whole_number(xy.x);
                    equation[n + 1] = Fraction::whole_number(xy.y);
                    equations.push(equation);
                }
                Location::Between(other1, other2) => {
                    // id = other1 / 2 + other2 / 2
                    // id - other1 / 2 - other2 / 2 = 0
                    let mut equation = equation_row_builder();
                    equation[loc_id_to_idx[id]] = Fraction::whole_number(1);
                    equation[loc_id_to_idx[other1]] = Fraction::new_unchecked(-1, 2);
                    equation[loc_id_to_idx[other2]] = Fraction::new_unchecked(-1, 2);
                    equations.push(equation.clone());
                }
            }
        }
    }

    reduced_row_echelon_form(&mut equations);

    let col_idx = loc_id_to_idx[to_find];

    let mut x = None;
    let mut y = None;

    let mut expected = vec![Fraction::whole_number(0); n];
    expected[col_idx] = Fraction::whole_number(1);
    let expected = expected; // Intentional: removes mutability

    for equation in equations {
        if equation[0..n] == expected {
            if let Some(maybe_x) = equation[n].integral() {
                x = Some(maybe_x);
            } else {
                panic!("Solution found a fractional x: {:?}", equation[n]);
            }
            if let Some(maybe_y) = equation[n + 1].integral() {
                y = Some(maybe_y);
            } else {
                panic!("Solution found a fractional y: {:?}", equation[n + 1]);
            }
            break;
        }
    }

    XY {
        x: x.expect("No (unique) solution found"),
        y: y.expect("No (unique) solution found"),
    }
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
        "19811,18879".to_string()
    }
    fn solve2(&self, contents: &str) -> String {
        format!("{}", compute_2(contents))
    }
    fn expected2(&self) -> String {
        "16335,17193".to_string()
    }
}
