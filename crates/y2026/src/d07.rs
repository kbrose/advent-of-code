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

            neighbors
                .entry(id.to_string())
                .or_default()
                .push(between1.to_string());
            neighbors
                .entry(id.to_string())
                .or_default()
                .push(between2.to_string());

            neighbors
                .entry(between1.to_string())
                .or_default()
                .push(id.to_string());
            neighbors
                .entry(between1.to_string())
                .or_default()
                .push(between2.to_string());

            neighbors
                .entry(between2.to_string())
                .or_default()
                .push(id.to_string());
            neighbors
                .entry(between2.to_string())
                .or_default()
                .push(between1.to_string());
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

            // if let Locations::Uncertain(uncertain_locations) = locations
            //     .entry(from.to_string())
            //     .or_insert(Locations::Uncertain(UncertainLocations::new()))
            // {
            //     uncertain_locations.insert(Location::RelativeTo(id.to_string(), xy.negate()));
            // }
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

// https://rosettacode.org/wiki/Reduced_row_echelon_form#Python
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
                // // No non-zero values in the rest of the column means it's
                // // a free variable
                // self.free.push(lead - 1);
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
    // let variables: Vec<LocId> = locations.keys().map(|s| s.clone()).collect();
    let variables = reachable_locations(&neighbors, to_find);
    let n = variables.len();
    let loc_id_to_idx: HashMap<String, usize> =
        HashMap::from_iter(variables.iter().enumerate().map(|(i, v)| (v.clone(), i)));

    // Build the system of linear equations
    let mut equations = vec![];

    for (id, locations) in locations.iter() {
        if !variables.contains(id) {
            continue;
        }
        for location in locations.locations.iter() {
            match location {
                Location::IsAt(xy) => {
                    let mut equation = vec![Fraction::whole_number(0); n + 2];
                    equation[loc_id_to_idx[id]] = Fraction::whole_number(1);
                    equation[n] = Fraction::whole_number(xy.x);
                    equation[n + 1] = Fraction::whole_number(xy.y);
                    equations.push(equation);
                }
                Location::RelativeTo(other, xy) => {
                    let mut equation = vec![Fraction::whole_number(0); n + 2];
                    equation[loc_id_to_idx[id]] = Fraction::whole_number(1);
                    equation[loc_id_to_idx[other]] = Fraction::whole_number(-1);
                    equation[n] = Fraction::whole_number(xy.x);
                    equation[n + 1] = Fraction::whole_number(xy.y);
                    equations.push(equation);
                }
                Location::Between(other1, other2) => {
                    let mut equation = vec![Fraction::whole_number(0); n + 2];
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

    let mut x = 0;
    let mut y = 0;
    for i in 0..equations.len() {
        if equations[i][0..col_idx].iter().all(|value| value.is_zero())
            && equations[i][col_idx] == Fraction::whole_number(1)
        {
            if let Some(maybe_x) = equations[i][n].integral() {
                x = maybe_x;
            } else {
                panic!("Found fractional x: {:?}", equations[i][n]);
            }
            if let Some(maybe_y) = equations[i][n + 1].integral() {
                y = maybe_y;
            } else {
                panic!("Found fractional y: {:?}", equations[i][n + 1]);
            }
            break;
        }
    }

    XY { x, y }
}

// fn finder(locations: &mut HashMap<String, Location>, to_find: &str) {
//     // let mut reachable = get_reachable(locations, to_find);
//     let mut reachable: Vec<LocId> = locations.keys().map(|s| s.clone()).collect();
//
//     // for node in [
//     //     "X", "BDVK", "TBN", "RR", "NGSJ", "HG", "F", "BTJNF", "GMCT", "CTFSPB", "CHBWT", "JN",
//     //     "FVCNSC", "HTVK", "CF", "FK", "NG", "HTHGHF", "MBKRG", "VHCC", "PBJMJQ", "VJV", "DTNV",
//     //     "HPNRRD", "RBSC", "PSF", "NCRSMW",
//     // ] {
//     //     println!(
//     //         "{node} is reachable? {:?}",
//     //         reachable.contains(&node.to_string())
//     //     );
//     // }
//
//     let print_debug = true;
//
//     'main_loop: for loop_counter in 0.. {
//         let idx = loop_counter % reachable.len();
//         let id = &reachable[idx];
//         match &locations[id] {
//             Location::IsAt(_) => {
//                 if id == to_find {
//                     break 'main_loop;
//                 } else {
//                     reachable.swap_remove(idx);
//                     // if print_debug {
//                     //     println!("New reachables: {reachable:?}");
//                     // }
//                     continue 'main_loop;
//                 }
//             }
//             Location::Uncertain(uncertain_locations) => {
//                 for location in uncertain_locations.locations.iter() {
//                     match location {
//                         UncertainLocation::RelativeTo(other, relative_xy) => {
//                             if let Location::IsAt(other_xy) = locations[other] {
//                                 // id.clone() is theoretically unnecessary b/c we know it already exists,
//                                 // and in that case the hashmap does _not_ use the passed in value.
//                                 // But can't prove that to the borrow checker...
//                                 locations
//                                     .insert(id.clone(), Location::IsAt(other_xy + *relative_xy));
//                                 if print_debug {
//                                     println!(
//                                         "Figured out {id} at iteration {loop_counter} with relative"
//                                     );
//                                 }
//                                 continue 'main_loop;
//                             }
//                         }
//                         UncertainLocation::Between(other1, other2) => {
//                             if let (Location::IsAt(xy1), Location::IsAt(xy2)) =
//                                 (&locations[other1], &locations[other2])
//                             {
//                                 locations.insert(id.clone(), Location::IsAt(xy1.between(*xy2)));
//                                 if print_debug {
//                                     println!(
//                                         "Figured out {id} at iteration {loop_counter} with between"
//                                     );
//                                 }
//                                 continue 'main_loop;
//                             }
//                         }
//                         UncertainLocation::ExtendsFrom(other1, other2) => {
//                             if let (Location::IsAt(xy1), Location::IsAt(xy2)) =
//                                 (&locations[other1], &locations[other2])
//                             {
//                                 locations
//                                     .insert(id.clone(), Location::IsAt(xy1.extends_from(*xy2)));
//                                 if print_debug {
//                                     println!(
//                                         "Figured out {id} at iteration {loop_counter} with extends"
//                                     );
//                                 }
//                                 continue 'main_loop;
//                             }
//                         }
//                     }
//                 }
//             }
//         };
//     }
// }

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
