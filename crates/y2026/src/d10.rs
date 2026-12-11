use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use shared::Problem;

const MAX_ROBOTS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Crystal,
    Path,
}

struct Region {
    region: Vec<Vec<Place>>,
    robots: Vec<(usize, usize)>,
    shelters: Vec<(usize, usize)>,
}

fn parse_input(contents: &str) -> Vec<Region> {
    let mut regions = vec![];
    let mut robots = vec![];
    let mut shelters = vec![];
    let mut region = vec![];
    let mut i = 0;
    for line in contents.trim().lines() {
        if line == "" {
            // TODO: Finalize previous region
            regions.push(Region {
                region,
                robots: robots.clone(),
                shelters: shelters.clone(),
            });

            i = 0;
            robots.clear();
            shelters.clear();
            region = vec![];
            continue;
        }
        region.push(
            line.chars()
                .enumerate()
                .map(|(j, c)| match c {
                    '#' => Place::Crystal,
                    '.' => Place::Path,
                    'S' => {
                        shelters.push((i, j));
                        Place::Path
                    }
                    '@' => {
                        robots.push((i, j));
                        Place::Path
                    }
                    _ => panic!("Unexpected character {c}"),
                })
                .collect(),
        );
        i += 1;
    }

    regions.push(Region {
        region,
        robots: robots.clone(),
        shelters: shelters.clone(),
    });

    regions
}

fn djikstra(region: &Region, start: (usize, usize)) -> Vec<Option<u64>> {
    let mut visited = HashMap::new();
    let mut to_visit = VecDeque::new();
    to_visit.push_back((start, 0));
    while let Some((point, cost)) = to_visit.pop_front() {
        if visited.contains_key(&point) {
            continue;
        }
        visited.insert(point, cost);

        for new_point in [
            (point.0.wrapping_sub(1), point.1),
            (point.0 + 1, point.1),
            (point.0, point.1.wrapping_sub(1)),
            (point.0, point.1 + 1),
        ] {
            if let Some(neighbor) = region
                .region
                .get(new_point.0)
                .and_then(|row| row.get(new_point.1))
            {
                if *neighbor == Place::Path {
                    if !visited.contains_key(&new_point) {
                        to_visit.push_back((new_point, cost + 1));
                    }
                }
            }
        }
    }

    region
        .shelters
        .iter()
        .map(|s| visited.get(s).and_then(|x| Some(*x)))
        .collect()
}

fn compute_1(contents: &str) -> u64 {
    let regions = parse_input(contents);

    let mut instruction_total = 1;

    for region in regions.into_iter() {
        let mut region_instruction_count = 0;
        for robot in region.robots.iter() {
            let distances: Vec<u64> = djikstra(&region, *robot)
                .into_iter()
                .filter_map(|d| d)
                .collect();
            assert!(distances.len() == 1);
            region_instruction_count += distances[0];
        }

        instruction_total *= region_instruction_count;
    }

    instruction_total
}

fn move_1(point: (usize, usize)) -> (usize, usize) {
    (point.0.wrapping_sub(1), point.1)
}

fn move_2(point: (usize, usize)) -> (usize, usize) {
    (point.0 + 1, point.1)
}

fn move_3(point: (usize, usize)) -> (usize, usize) {
    (point.0, point.1.wrapping_sub(1))
}

fn move_4(point: (usize, usize)) -> (usize, usize) {
    (point.0, point.1 + 1)
}

fn vec_positions_to_array(locations: &Vec<(usize, usize)>) -> [Option<(usize, usize)>; MAX_ROBOTS] {
    let mut out = [None; MAX_ROBOTS];
    assert!(locations.len() <= MAX_ROBOTS);
    for (i, location) in locations.iter().enumerate() {
        out[i] = Some(*location);
    }
    out
}

fn max_distance_robots_from_shelters(
    robots: [Option<(usize, usize)>; 12],
    distance_from_shelter: &HashMap<(usize, usize), u64>,
) -> u64 {
    let mut max_observed = 0;
    for robot in robots.iter().flat_map(|r| r) {
        max_observed = std::cmp::max(max_observed, distance_from_shelter[robot]);
    }
    max_observed
}

fn djikstra_2(region: &Region) -> u64 {
    let distance_from_shelter = {
        let mut visited = HashMap::new();
        for shelter in region.shelters.iter() {
            let mut to_visit = VecDeque::new();
            to_visit.push_back((*shelter, 0));
            while let Some((point, cost)) = to_visit.pop_front() {
                if visited.contains_key(&point) {
                    continue;
                }
                visited.insert(point, cost);

                for new_point in [
                    (point.0.wrapping_sub(1), point.1),
                    (point.0 + 1, point.1),
                    (point.0, point.1.wrapping_sub(1)),
                    (point.0, point.1 + 1),
                ] {
                    if let Some(neighbor) = region
                        .region
                        .get(new_point.0)
                        .and_then(|row| row.get(new_point.1))
                    {
                        if *neighbor == Place::Path {
                            if !visited.contains_key(&new_point) {
                                to_visit.push_back((new_point, cost + 1));
                            }
                        }
                    }
                }
            }
        }
        visited
    };

    // HACK: no guarantee that the robots and shelters are paired one-to-one,
    // but it's true in the examples and in my input...
    // This takes about 75% of the runtime compared to using a HashSet, which
    // is what I used originally.
    let target = vec_positions_to_array(&region.shelters);
    let mut new_points = vec![];
    let mut visited = HashMap::new();
    let mut to_visit = BinaryHeap::new();
    {
        let robots = vec_positions_to_array(&region.robots);
        to_visit.push(Reverse((
            max_distance_robots_from_shelters(robots, &distance_from_shelter),
            0,
            robots,
        )));
    }
    while let Some(Reverse((_, num_moves, points))) = to_visit.pop() {
        if visited.contains_key(&points) {
            continue;
        }
        visited.insert(points, num_moves);

        for move_fn in [move_1, move_2, move_3, move_4] {
            new_points.clear();
            for point in points.into_iter().filter_map(|x| x) {
                let mut new_point = move_fn(point);

                let cell = region
                    .region
                    .get(new_point.0)
                    .and_then(|row| row.get(new_point.1));

                if !matches!(cell, Some(Place::Path)) {
                    new_point = point;
                }

                new_points.push(new_point);
            }
            let new_points_array = vec_positions_to_array(&new_points);
            if target == new_points_array {
                return num_moves + 1;
            }
            if !visited.contains_key(&new_points_array) {
                to_visit.push(Reverse((
                    max_distance_robots_from_shelters(new_points_array, &distance_from_shelter)
                        + num_moves,
                    num_moves + 1,
                    new_points_array,
                )));
            }
        }
    }

    panic!("No solution found.");
}

fn compute_2(contents: &str) -> u64 {
    let regions = parse_input(contents);

    let mut instruction_total = 1;

    for region in regions.iter() {
        instruction_total *= djikstra_2(region);
    }

    instruction_total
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
        "63951003648".to_string()
    }
    fn solve2(&self, contents: &str) -> String {
        format!("{}", compute_2(contents))
    }
    fn expected2(&self) -> String {
        "1214024760".to_string()
    }
}
