use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    fmt::Write,
};

use shared::Problem;

mod state_machine {
    use super::Room;

    pub enum ProcessResult {
        NextState(Box<dyn StateMachine>),
        Room(Room),
    }

    pub trait StateMachine {
        fn process(self: Box<Self>, line: &str) -> ProcessResult;
    }

    pub fn initial() -> Box<dyn StateMachine> {
        Box::new(Initial {})
    }

    struct Initial {}

    impl StateMachine for Initial {
        fn process(self: Box<Self>, line: &str) -> ProcessResult {
            if line == "" {
                ProcessResult::NextState(self)
            } else {
                ProcessResult::NextState(Box::new(Named::new(
                    line.split('"')
                        .skip(1)
                        .next()
                        .unwrap()
                        .chars()
                        .next()
                        .unwrap(),
                )))
            }
        }
    }

    struct Named {
        name: char,
        has_seen_table_rows: bool,
        recursive_table: Vec<Vec<char>>,
    }

    impl Named {
        fn new(name: char) -> Self {
            Named {
                name,
                has_seen_table_rows: false,
                recursive_table: vec![],
            }
        }
    }

    impl StateMachine for Named {
        fn process(mut self: Box<Self>, line: &str) -> ProcessResult {
            if line == "" && self.has_seen_table_rows {
                ProcessResult::NextState(Box::new(RecursiveDefined::new(
                    self.name,
                    self.recursive_table,
                )))
            } else if line == "" {
                ProcessResult::NextState(self)
            } else {
                self.has_seen_table_rows = true;
                self.recursive_table.push(line.chars().collect());
                ProcessResult::NextState(self)
            }
        }
    }

    struct RecursiveDefined {
        name: char,
        recursive_table: Vec<Vec<char>>,
        mundane_table: Vec<Vec<bool>>,
        has_seen_table_rows: bool,
    }

    impl RecursiveDefined {
        fn new(name: char, recursive_table: Vec<Vec<char>>) -> Self {
            RecursiveDefined {
                name,
                recursive_table,
                has_seen_table_rows: false,
                mundane_table: vec![],
            }
        }
    }

    impl StateMachine for RecursiveDefined {
        fn process(mut self: Box<Self>, line: &str) -> ProcessResult {
            if line == "" && self.has_seen_table_rows {
                ProcessResult::Room(Room {
                    name: self.name,
                    recursive: self.recursive_table,
                    mundane: self.mundane_table,
                })
            } else if line == "" {
                ProcessResult::NextState(self)
            } else {
                self.has_seen_table_rows = true;
                self.mundane_table
                    .push(line.chars().map(|c| c == '.').collect());
                ProcessResult::NextState(self)
            }
        }
    }
}

#[derive(Clone, Debug)]
struct Room {
    name: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<bool>>, // true == path, false == wall
}

impl std::fmt::Display for Room {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}:\n\n", self.name))?;
        for row in self.recursive.iter() {
            f.write_str(&row.iter().map(|c| *c).collect::<String>())?;
            f.write_char('\n')?;
        }
        f.write_char('\n')?;
        for row in self.mundane.iter() {
            f.write_str(
                &row.iter()
                    .map(|&cell| if cell { '.' } else { '#' })
                    .collect::<String>(),
            )?;
            f.write_char('\n')?;
        }
        f.write_char('\n')?;
        std::fmt::Result::Ok(())
    }
}

fn parse_input(contents: &str) -> HashMap<char, Room> {
    let mut rooms = HashMap::new();
    let mut state = state_machine::initial();
    for line in contents.trim().lines().chain("\n".lines()) {
        match state.process(line) {
            state_machine::ProcessResult::NextState(state_machine) => {
                state = state_machine;
            }
            state_machine::ProcessResult::Room(room) => {
                state = state_machine::initial();
                rooms.insert(room.name, room);
            }
        }
    }
    rooms
}

const SIDE_LEN: usize = 19;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
enum Side {
    Top,
    Left,
    Right,
    Bottom,
}

impl Side {
    fn all_sides() -> [Side; 4] {
        use Side::*;
        [Top, Left, Right, Bottom]
    }

    fn to_point(&self) -> (usize, usize) {
        let lowpoint = 0;
        let midpoint = SIDE_LEN / 2;
        let highpoint = SIDE_LEN - 1;

        match self {
            Self::Top => (lowpoint, midpoint),
            Self::Left => (midpoint, lowpoint),
            Self::Right => (midpoint, highpoint),
            Self::Bottom => (highpoint, midpoint),
        }
    }

    fn adjacent_point_and_side(&self, point: (usize, usize)) -> Option<((usize, usize), Side)> {
        match self {
            Self::Top => {
                if point.0 > 0 {
                    Some(((point.0 - 1, point.1), Self::Bottom))
                } else {
                    None
                }
            }
            Self::Left => {
                if point.1 > 0 {
                    Some(((point.0, point.1 - 1), Self::Right))
                } else {
                    None
                }
            }
            Self::Right => {
                if point.1 < SIDE_LEN - 1 {
                    Some(((point.0, point.1 + 1), Self::Left))
                } else {
                    None
                }
            }
            Self::Bottom => {
                if point.0 < SIDE_LEN - 1 {
                    Some(((point.0 + 1, point.1), Self::Top))
                } else {
                    None
                }
            }
        }
    }
}

type Distances = HashMap<Side, HashMap<Side, u64>>;

fn djikstra_unweighted(mundane: &Vec<Vec<bool>>) -> Distances {
    let side_len = mundane.len();
    assert_eq!(SIDE_LEN, side_len);
    assert_eq!(side_len, mundane[0].len());

    let mut distances: Distances = HashMap::new();

    let points_of_interest = Side::all_sides();

    // Only consider the first 3 POIs, the 4th one will already have distances
    // computed between all other pairs.
    for &starting_side in points_of_interest.iter().take(3) {
        let starting_point = starting_side.to_point();
        assert!(mundane[starting_point.0][starting_point.1]);
        let mut visited: HashMap<(usize, usize), u64> = HashMap::new();
        let mut to_visit = VecDeque::new();
        to_visit.push_back((starting_point, 0));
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
                if let Some(&cell) = mundane
                    .get(new_point.0)
                    .and_then(|row| row.get(new_point.1))
                {
                    if cell {
                        if !visited.contains_key(&new_point) {
                            to_visit.push_back((new_point, cost + 1));
                        }
                    }
                }
            }
        }

        for ending_side in points_of_interest {
            let ending_point = ending_side.to_point();
            let dist = *visited.get(&ending_point).unwrap_or(&u64::MAX);
            // We will do extra work here by re-computing distances between start/end
            // pairs we've already seen, but whatever...
            distances
                .entry(starting_side)
                .or_default()
                .insert(ending_side, dist);
            distances
                .entry(ending_side)
                .or_default()
                .insert(starting_side, dist);
        }
    }

    distances
}

fn djikstra_weighted(
    recursive: &Vec<Vec<char>>,
    distances: &HashMap<char, Distances>,
) -> Distances {
    let mut out: Distances = HashMap::new();

    // Only consider 3 of the four starting points.
    // Saves about 25% of the runtime because this is the hot loop.
    for starting_side in Side::all_sides().into_iter().take(3) {
        let mut min_distances: HashMap<((usize, usize), Side), u64> = HashMap::new();
        let mut to_visit = BinaryHeap::new();
        // When starting at a given side of the recursive table, we _also_ start
        // at _that side within the node of that table_. Isn't that fun?
        to_visit.push(Reverse((0, starting_side.to_point(), starting_side)));

        while let Some(Reverse((dist, point, side))) = to_visit.pop() {
            if min_distances.contains_key(&(point, side)) {
                continue;
            }
            min_distances.insert((point, side), dist);
            if dist == u64::MAX {
                // This isn't really connected, so don't bother doing anything else with
                // this point / side
                continue;
            }

            let room_name = recursive[point.0][point.1];

            for new_side in Side::all_sides() {
                if new_side != side {
                    let dist_from_side_to_new_side = distances[&room_name][&side][&new_side];
                    if !min_distances.contains_key(&(point, new_side)) {
                        to_visit.push(Reverse((
                            dist.saturating_add(dist_from_side_to_new_side),
                            point,
                            new_side,
                        )));
                    }

                    if let Some((neighbor_point, neighbor_side)) =
                        new_side.adjacent_point_and_side(point)
                    {
                        if !min_distances.contains_key(&(neighbor_point, neighbor_side)) {
                            to_visit.push(Reverse((
                                dist.saturating_add(dist_from_side_to_new_side)
                                    .saturating_add(1),
                                neighbor_point,
                                neighbor_side,
                            )));
                        }
                    }
                }
            }
        }

        for ending_side in Side::all_sides() {
            let ending_point = ending_side.to_point();
            let dist = *min_distances
                .get(&(ending_point, ending_side)) // The point and side are the same, neat!
                .unwrap_or(&u64::MAX);
            // We will do extra work here by re-computing distances between start/end
            // pairs we've already seen, but whatever...
            out.entry(starting_side)
                .or_default()
                .insert(ending_side, dist);
            out.entry(ending_side)
                .or_default()
                .insert(starting_side, dist);
        }

        // These are "unnecessary" to solve the problem, but the whole trick we rely on
        // here is that the recursive rooms also have the "four door" property. But that
        // was mostly a hunch, but one that we can prove to ourselves here.
        //
        // That being said, because we're using another trick above where we only
        // start at 3 of the 4 door locations, because that implicitly gives us the
        // shortest path from door 4 to every other door, we don't _really_ check
        // this for everything. (But I did update the code to use all four doors,
        // just once, to be sure it _was_ true.)
        for i in 0..SIDE_LEN {
            for (j, side) in [0, SIDE_LEN - 1]
                .into_iter()
                .zip([Side::Left, Side::Right].into_iter())
            {
                if i != SIDE_LEN / 2 {
                    assert_eq!(
                        &u64::MAX,
                        min_distances.get(&((i, j), side)).unwrap_or(&u64::MAX),
                        "Found finite distance from {starting_side:?} to ({i}, {j}) ({side:?})."
                    )
                }
            }
        }

        for j in 0..SIDE_LEN {
            for (i, side) in [0, SIDE_LEN - 1]
                .into_iter()
                .zip([Side::Top, Side::Bottom].into_iter())
            {
                if j != SIDE_LEN / 2 {
                    assert_eq!(
                        &u64::MAX,
                        min_distances.get(&((i, j), side)).unwrap_or(&u64::MAX),
                        "Found finite distance from {starting_side:?} to ({i}, {j}) ({side:?})."
                    )
                }
            }
        }
    }

    out
}

fn compute_1(contents: &str) -> u64 {
    let rooms = parse_input(contents);

    let mut mundane_distances = HashMap::new();
    for (name, room) in rooms.iter() {
        mundane_distances.insert(*name, djikstra_unweighted(&room.mundane));
    }

    let mut prev_dists;
    let mut curr_dists = mundane_distances;
    for _ in 0..8 {
        prev_dists = curr_dists.clone();
        curr_dists.clear();
        for (name, room) in rooms.iter() {
            curr_dists.insert(*name, djikstra_weighted(&room.recursive, &prev_dists));
        }
    }

    // 8 levels of recursion + 1 starting deployment of T
    djikstra_weighted(&rooms[&'T'].recursive, &curr_dists)[&Side::Left][&Side::Right]
}

fn compute_2(_: &str) -> String {
    "Fin.".to_string()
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
        "960368508048404".to_string()
    }
    fn solve2(&self, contents: &str) -> String {
        format!("{}", compute_2(contents))
    }
    fn expected2(&self) -> String {
        "Fin.".to_string()
    }
}
