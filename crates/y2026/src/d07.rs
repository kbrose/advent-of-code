use std::{
    collections::{HashMap, HashSet},
    ops::Add,
};

use shared::Problem;

type LocId = String;

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
struct XY {
    x: i64,
    y: i64,
}

impl Add for XY {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        XY {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl XY {
    fn between(self, other: Self) -> Self {
        Self {
            x: (self.x + other.x) / 2,
            y: (self.y + other.y) / 2,
        }
    }

    fn extends_from(self, other: Self) -> Self {
        let dx = other.x - self.x;
        let dy = other.y - self.y;
        Self {
            x: (self.x + (dx * 2)),
            y: (self.y + (dy * 2)),
        }
    }

    fn negate(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
enum UncertainLocation {
    RelativeTo(LocId, XY),
    Between(LocId, LocId),
    ExtendsFrom(LocId, LocId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct UncertainLocations {
    locations: HashSet<UncertainLocation>,
}

impl UncertainLocations {
    fn new() -> Self {
        UncertainLocations {
            locations: HashSet::new(),
        }
    }

    fn insert(&mut self, uncertain_location: UncertainLocation) {
        self.locations.insert(uncertain_location);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Location {
    IsAt(XY),
    Uncertain(UncertainLocations),
}

fn parse_input(contents: &str) -> HashMap<LocId, Location> {
    let mut locations = HashMap::new();
    for line in contents.trim().lines() {
        if let Some((id, coord_str)) = line.split_once(" is at ") {
            let (x, y) = coord_str.split_once(",").unwrap();

            locations.insert(
                id.to_string(),
                Location::IsAt(XY {
                    x: x.parse().expect("Unable to parse coord"),
                    y: y.parse().expect("Unable to parse coord"),
                }),
            );
        } else if let Some((id, between_str)) = line.split_once(" is between ") {
            let (between1, between2) = between_str.split_once(" and ").unwrap();

            if let Location::Uncertain(uncertain_locations) = locations
                .entry(id.to_string())
                .or_insert(Location::Uncertain(UncertainLocations::new()))
            {
                uncertain_locations.insert(UncertainLocation::Between(
                    between1.to_string(),
                    between2.to_string(),
                ));
            }

            if let Location::Uncertain(uncertain_locations) = locations
                .entry(between2.to_string())
                .or_insert(Location::Uncertain(UncertainLocations::new()))
            {
                uncertain_locations.insert(UncertainLocation::ExtendsFrom(
                    between1.to_string(),
                    id.to_string(),
                ));
            }

            if let Location::Uncertain(uncertain_locations) = locations
                .entry(between1.to_string())
                .or_insert(Location::Uncertain(UncertainLocations::new()))
            {
                uncertain_locations.insert(UncertainLocation::ExtendsFrom(
                    between2.to_string(),
                    id.to_string(),
                ));
            }
        } else if let Some((id, from_str)) = line.split_once(" is ") {
            let (coord_str, from) = from_str.split_once(" from ").unwrap();
            let (x, y) = coord_str.split_once(",").unwrap();
            let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
            let xy = XY { x, y };

            if let Location::Uncertain(uncertain_locations) = locations
                .entry(id.to_string())
                .or_insert(Location::Uncertain(UncertainLocations::new()))
            {
                uncertain_locations.insert(UncertainLocation::RelativeTo(from.to_string(), xy));
            }

            if let Location::Uncertain(uncertain_locations) = locations
                .entry(from.to_string())
                .or_insert(Location::Uncertain(UncertainLocations::new()))
            {
                uncertain_locations
                    .insert(UncertainLocation::RelativeTo(id.to_string(), xy.negate()));
            }
        } else {
            panic!("Unexpected input format: {line}");
        }
    }
    locations
}

fn compute_1(contents: &str) -> String {
    let mut locations = parse_input(contents);

    let to_find = "SHOVEL";

    let xy = finder(&mut locations, to_find);

    format!("{},{}", xy.x, xy.y)
}

fn compute_2(contents: &str) -> String {
    let mut locations = parse_input(contents);

    let to_find = "X";

    let xy = finder(&mut locations, to_find);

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

fn reachable_locations(locations: &HashMap<LocId, Location>, to_find: &str) -> Vec<LocId> {
    let mut observed: HashSet<LocId> = HashSet::new();
    observed.insert(to_find.to_string());

    let mut todo: Vec<LocId> = vec![to_find.to_string()];

    while let Some(loc_id) = todo.pop() {
        match &locations[&loc_id] {
            Location::IsAt(xy) => {}
            Location::Uncertain(uncertain_locations) => {
                for location in uncertain_locations.locations.iter() {
                    match location {
                        UncertainLocation::RelativeTo(other, _) => {
                            if !observed.contains(other) {
                                observed.insert(other.clone());
                                todo.push(other.clone());
                            }
                        }
                        UncertainLocation::Between(other1, other2)
                        | UncertainLocation::ExtendsFrom(other1, other2) => {
                            if !observed.contains(other1) {
                                observed.insert(other1.clone());
                                todo.push(other1.clone());
                            }

                            if !observed.contains(other2) {
                                observed.insert(other2.clone());
                                todo.push(other2.clone());
                            }
                        }
                    }
                }
            }
        }
    }

    observed.into_iter().collect()
}

fn finder(locations: &mut HashMap<LocId, Location>, to_find: &str) -> XY {
    // let variables: Vec<LocId> = locations.keys().map(|s| s.clone()).collect();
    let variables = reachable_locations(&locations, to_find);
    let n = variables.len();
    let loc_id_to_idx: HashMap<String, usize> =
        HashMap::from_iter(variables.iter().enumerate().map(|(i, v)| (v.clone(), i)));

    // Build the system of linear equations
    let mut equations_x = vec![];
    let mut equations_y = vec![];

    for (id, location_enum) in locations.iter() {
        if !variables.contains(id) {
            continue;
        }
        match location_enum {
            Location::IsAt(xy) => {
                let mut equation = vec![Fraction::whole_number(0); n + 1];
                equation[loc_id_to_idx[id]] = Fraction::whole_number(1);
                equation[n] = Fraction::whole_number(xy.x);
                equations_x.push(equation);

                let mut equation = vec![Fraction::whole_number(0); n + 1];
                equation[loc_id_to_idx[id]] = Fraction::whole_number(1);
                equation[n] = Fraction::whole_number(xy.y);
                equations_y.push(equation);
            }
            Location::Uncertain(uncertain_locations) => {
                for location in uncertain_locations.locations.iter() {
                    match location {
                        UncertainLocation::RelativeTo(other, xy) => {
                            let mut equation = vec![Fraction::whole_number(0); n + 1];
                            equation[loc_id_to_idx[id]] = Fraction::whole_number(1);
                            equation[loc_id_to_idx[other]] = Fraction::whole_number(-1);
                            equation[n] = Fraction::whole_number(xy.x);
                            equations_x.push(equation);

                            let mut equation = vec![Fraction::whole_number(0); n + 1];
                            equation[loc_id_to_idx[id]] = Fraction::whole_number(1);
                            equation[loc_id_to_idx[other]] = Fraction::whole_number(-1);
                            equation[n] = Fraction::whole_number(xy.y);
                            equations_y.push(equation);
                        }
                        UncertainLocation::Between(other1, other2) => {
                            let mut equation = vec![Fraction::whole_number(0); n + 1];
                            equation[loc_id_to_idx[id]] = Fraction::whole_number(1);
                            equation[loc_id_to_idx[other1]] = Fraction::new_unchecked(-1, 2);
                            equation[loc_id_to_idx[other2]] = Fraction::new_unchecked(-1, 2);
                            equations_x.push(equation.clone());
                            equations_y.push(equation);
                        }
                        UncertainLocation::ExtendsFrom(other1, other2) => {
                            let mut equation = vec![Fraction::whole_number(0); n + 1];
                            equation[loc_id_to_idx[id]] = Fraction::whole_number(-1);
                            equation[loc_id_to_idx[other1]] = Fraction::whole_number(-1);
                            equation[loc_id_to_idx[other2]] = Fraction::whole_number(2);
                            equations_x.push(equation.clone());
                            equations_y.push(equation);
                        }
                    }
                }
            }
        }
    }

    println!("{} x {} matrix", equations_x.len(), equations_x[0].len());

    reduced_row_echelon_form(&mut equations_x);
    reduced_row_echelon_form(&mut equations_y);

    let col_idx = loc_id_to_idx[to_find];

    let mut x = 0;
    let mut y = 0;
    for i in 0..equations_x.len() {
        if equations_x[i][col_idx] == Fraction::whole_number(1) {
            if let Some(maybe_x) = equations_x[i][n].integral() {
                x = maybe_x;
            } else {
                panic!("Found fractional x location: {:?}", equations_x[i][n]);
            }
        }
    }
    for i in 0..equations_y.len() {
        if equations_y[i][col_idx] == Fraction::whole_number(1) {
            if let Some(maybe_y) = equations_y[i][n].integral() {
                y = maybe_y;
            } else {
                panic!("Found fractional x location: {:?}", equations_y[i][n]);
            }
        }
    }

    XY { x, y }
}

// Copy/pasted from 2025 day 10 solution
mod frac {
    use std::ops::{DivAssign, Mul, Sub, SubAssign};

    // Note: since we're going to be guaranteeing a specific format
    // (reduced form, negative numerator if needed), then deriving
    // PartialEq and Eq are valid!
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct Fraction {
        num: i64,
        den: i64,
    }

    impl Fraction {
        pub fn new(num: i64, den: i64) -> Option<Fraction> {
            if den == 0 {
                None
            } else {
                Some(Fraction::new_unchecked(num, den))
            }
        }

        // Does not check for den == 0, beware!
        #[inline(always)]
        pub fn new_unchecked(mut num: i64, mut den: i64) -> Fraction {
            let is_neg = (num < 0) ^ (den < 0);
            num = num.abs();
            den = den.abs();

            let gcd = compute_gcd(num, den);
            num /= gcd;
            den /= gcd;
            Fraction {
                num: if is_neg { -(num) } else { num },
                den: den,
            }
        }

        pub fn whole_number(num: i64) -> Fraction {
            Fraction { num, den: 1 }
        }

        pub fn is_zero(&self) -> bool {
            self.num == 0
        }

        pub fn is_negative(&self) -> bool {
            self.num < 0
        }

        pub fn integral(&self) -> Option<i64> {
            if self.den == 1 { Some(self.num) } else { None }
        }
    }

    impl Mul for Fraction {
        type Output = Fraction;

        fn mul(self, rhs: Self) -> Self::Output {
            Fraction::new_unchecked(self.num * rhs.num, self.den * rhs.den)
        }
    }

    impl DivAssign for Fraction {
        fn div_assign(&mut self, rhs: Self) {
            // (a/b) / (c/d) = (a/b) * (d/c) = (ad)/(bc)
            if let Some(f) = Fraction::new(self.num * rhs.den, self.den * rhs.num) {
                self.num = f.num;
                self.den = f.den;
            } else {
                panic!("Division by zero");
            }
        }
    }

    impl Sub for Fraction {
        type Output = Fraction;

        fn sub(self, rhs: Self) -> Self::Output {
            Fraction::new_unchecked(self.num * rhs.den - rhs.num * self.den, self.den * rhs.den)
        }
    }

    impl SubAssign for Fraction {
        fn sub_assign(&mut self, rhs: Self) {
            let f = Fraction::new_unchecked(
                self.num * rhs.den - rhs.num * self.den,
                self.den * rhs.den,
            );
            self.num = f.num;
            self.den = f.den;
        }
    }

    /// Implement Euclid's algorithm
    /// https://en.wikipedia.org/wiki/Euclidean_algorithm
    /// Props to 2023 day 8
    /// Note: assumes a and b are non-negative, and that at least one is non-zero
    fn compute_gcd(mut a: i64, mut b: i64) -> i64 {
        if b < a {
            (a, b) = (b, a);
        }
        while b != 0 {
            let prev = b;
            b = a % b;
            a = prev;
        }
        a
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_gcd() {
            assert_eq!(compute_gcd(1, 1), 1);
            assert_eq!(compute_gcd(2, 2), 2);
            assert_eq!(compute_gcd(4, 2), 2);
        }

        #[test]
        fn test_new() {
            let f = Fraction::new(0, 1).unwrap();
            assert_eq!(f.num, 0);
            assert_eq!(f.den, 1);

            let f = Fraction::new(2, 4).unwrap();
            assert_eq!(f.num, 1);
            assert_eq!(f.den, 2);

            let f = Fraction::new(-2, -4).unwrap();
            assert_eq!(f.num, 1);
            assert_eq!(f.den, 2);

            assert_eq!(Fraction::new(2, -4), Fraction::new(-1, 2));
            assert_eq!(Fraction::new(100, 200), Fraction::new(1, 2));
            assert_eq!(Fraction::new(-40, 4), Fraction::new(-10, 1));

            assert_eq!(Fraction::new(1, 0), None);
        }

        #[test]
        fn test_is_zero() {
            assert!(Fraction::new(0, 1).unwrap().is_zero());
            assert!(!Fraction::new(-1, 1).unwrap().is_zero());
            assert!(!Fraction::new(1, 1).unwrap().is_zero());
        }

        #[test]
        fn test_is_negative() {
            assert!(!Fraction::new(0, 1).unwrap().is_negative());
            assert!(Fraction::new(-1, 1).unwrap().is_negative());
            assert!(!Fraction::new(1, 1).unwrap().is_negative());
        }

        #[test]
        fn test_integral() {
            assert_eq!(Fraction::new(0, 1).unwrap().integral(), Some(0));
            assert_eq!(Fraction::new(-1, 1).unwrap().integral(), Some(-1));
            assert_eq!(Fraction::new(1, 1).unwrap().integral(), Some(1));
            assert_eq!(Fraction::new(1, 2).unwrap().integral(), None);
        }

        #[test]
        fn test_mul() {
            let f1 = Fraction::new(0, 1).unwrap();
            let f2 = Fraction::new(1, 100).unwrap();
            let f3 = Fraction::new(-1, 2).unwrap();
            let f4 = Fraction::new(1, 7).unwrap();
            let f5 = Fraction::new(10, 1).unwrap();

            for fx in [f1, f2, f3, f4] {
                for fy in [f1, f2, f3, f4] {
                    assert_eq!(fx * fy, fy * fx);
                }
            }

            assert_eq!(f1 * f2, Fraction::whole_number(0));
            assert_eq!(f1 * f3, Fraction::whole_number(0));

            assert_eq!(f2 * f3, Fraction::new(-1, 200).unwrap());

            assert_eq!(f2 * f2, Fraction::new(1, 10_000).unwrap());
            assert_eq!(f3 * f3, Fraction::new(1, 4).unwrap());

            assert_eq!(f2 * f4, Fraction::new(1, 700).unwrap());

            assert_eq!(f2 * f5, Fraction::new(1, 10).unwrap());
        }

        #[test]
        fn test_div_assign() {
            let f1 = Fraction::new(0, 1).unwrap();
            let f2 = Fraction::new(1, 100).unwrap();
            let f3 = Fraction::new(-1, 2).unwrap();
            let f4 = Fraction::new(1, 7).unwrap();
            let f5 = Fraction::new(10, 1).unwrap();

            let mut f = f1.clone();
            f /= f2;
            assert_eq!(f, f1);

            let mut f = f2.clone();
            f /= f2;
            assert_eq!(f, Fraction::whole_number(1));

            let mut f = f3.clone();
            f /= f3;
            assert_eq!(f, Fraction::whole_number(1));

            let mut f = f2.clone();
            f /= f3;
            assert_eq!(f, Fraction::new(-1, 50).unwrap());

            let mut f = f2.clone();
            f /= f4;
            assert_eq!(f, Fraction::new(7, 100).unwrap());

            let mut f = f2.clone();
            f /= f5;
            assert_eq!(f, Fraction::new(1, 1000).unwrap());
        }

        #[test]
        fn test_sub() {
            let f1 = Fraction::new(0, 1).unwrap();
            let f2 = Fraction::new(1, 100).unwrap();
            let f3 = Fraction::new(-1, 2).unwrap();
            let f4 = Fraction::new(1, 7).unwrap();
            let f5 = Fraction::new(10, 1).unwrap();

            assert_eq!(f1 - f2, Fraction::new(-1, 100).unwrap());
            assert_eq!(f2 - f1, f2);

            assert_eq!(f1 - f3, Fraction::new(1, 2).unwrap());
            assert_eq!(f2 - f3, Fraction::new(51, 100).unwrap());
            assert_eq!(f3 - f2, Fraction::new(-51, 100).unwrap());
            assert_eq!(f2 - f4, Fraction::new(-93, 700).unwrap());
            assert_eq!(f2 - f5, Fraction::new(-999, 100).unwrap());
            assert_eq!(
                Fraction::new(51, 100).unwrap() - Fraction::new(1, 100).unwrap(),
                Fraction::new(1, 2).unwrap()
            );
        }

        #[test]
        fn test_sub_assign() {
            let f1 = Fraction::new(0, 1).unwrap();
            let f2 = Fraction::new(1, 100).unwrap();
            let f3 = Fraction::new(-1, 2).unwrap();
            let f4 = Fraction::new(1, 7).unwrap();

            let mut f = f1.clone();
            f -= f2;
            assert_eq!(f, Fraction::new(-1, 100).unwrap());

            let mut f = f1.clone();
            f -= f3;
            assert_eq!(f, Fraction::new(1, 2).unwrap());

            let mut f = f2.clone();
            f -= f3;
            assert_eq!(f, Fraction::new(51, 100).unwrap());

            let mut f = f2.clone();
            f -= f4;
            assert_eq!(f, Fraction::new(-93, 700).unwrap());

            let mut f = Fraction::whole_number(-10);
            f -= Fraction::whole_number(12) * Fraction::whole_number(0);
            assert_eq!(f, Fraction::whole_number(-10));
        }
    }
}

use frac::Fraction;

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
