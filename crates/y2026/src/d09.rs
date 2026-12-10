use std::collections::HashSet;

use shared::Problem;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConnectionStatus {
    Impossible,
    Possible,
    MustBe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn pair_to_trace(self, other: Dir) -> Trace {
        match (self, other) {
            (Dir::Up, Dir::Down) | (Dir::Down, Dir::Up) => Trace::UpDown,
            (Dir::Up, Dir::Left) | (Dir::Left, Dir::Up) => Trace::UpLeft,
            (Dir::Up, Dir::Right) | (Dir::Right, Dir::Up) => Trace::UpRight,
            (Dir::Down, Dir::Left) | (Dir::Left, Dir::Down) => Trace::DownLeft,
            (Dir::Down, Dir::Right) | (Dir::Right, Dir::Down) => Trace::DownRight,
            (Dir::Left, Dir::Right) | (Dir::Right, Dir::Left) => Trace::LeftRight,

            _ => panic!("Should never see same direction as MustBe and Possible"),
        }
    }

    fn get_next(self, prev: (usize, usize)) -> (usize, usize) {
        match self {
            Dir::Up => (prev.0 - 1, prev.1),
            Dir::Down => (prev.0 + 1, prev.1),
            Dir::Left => (prev.0, prev.1 - 1),
            Dir::Right => (prev.0, prev.1 + 1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ConnectionStatuses {
    up: ConnectionStatus,
    down: ConnectionStatus,
    left: ConnectionStatus,
    right: ConnectionStatus,
}

impl ConnectionStatuses {
    fn num_must_be(&self) -> u8 {
        ((self.up == ConnectionStatus::MustBe) as u8)
            + ((self.down == ConnectionStatus::MustBe) as u8)
            + ((self.left == ConnectionStatus::MustBe) as u8)
            + ((self.right == ConnectionStatus::MustBe) as u8)
    }

    fn num_connectable(&self) -> u8 {
        ((self.up != ConnectionStatus::Impossible) as u8)
            + ((self.down != ConnectionStatus::Impossible) as u8)
            + ((self.left != ConnectionStatus::Impossible) as u8)
            + ((self.right != ConnectionStatus::Impossible) as u8)
    }

    // Get's one of the MustBe's, if one exists.
    fn get_must_be(&self) -> Option<Dir> {
        if self.up == ConnectionStatus::MustBe {
            Some(Dir::Up)
        } else if self.down == ConnectionStatus::MustBe {
            Some(Dir::Down)
        } else if self.left == ConnectionStatus::MustBe {
            Some(Dir::Left)
        } else if self.right == ConnectionStatus::MustBe {
            Some(Dir::Right)
        } else {
            None
        }
    }

    fn get_possibles(&self) -> [Option<Trace>; 6] {
        if self.num_must_be() > 2 || self.num_connectable() < 2 {
            [None, None, None, None, None, None]
        } else if self.num_must_be() == 2 {
            use ConnectionStatus::*;
            match (self.up, self.down, self.left, self.right) {
                (MustBe, MustBe, _, _) => [Some(Trace::UpDown), None, None, None, None, None],
                (MustBe, _, MustBe, _) => [Some(Trace::UpLeft), None, None, None, None, None],
                (MustBe, _, _, MustBe) => [Some(Trace::UpRight), None, None, None, None, None],
                (_, MustBe, MustBe, _) => [Some(Trace::DownLeft), None, None, None, None, None],
                (_, MustBe, _, MustBe) => [Some(Trace::DownRight), None, None, None, None, None],
                (_, _, MustBe, MustBe) => [Some(Trace::LeftRight), None, None, None, None, None],
                _ => panic!("Cannot happen!"),
            }
        } else if self.num_must_be() == 1 {
            let must_be = self.get_must_be().unwrap();
            [
                if self.up == ConnectionStatus::Possible {
                    match must_be {
                        Dir::Up => panic!(),
                        Dir::Down => Some(Trace::UpDown),
                        Dir::Left => Some(Trace::UpLeft),
                        Dir::Right => Some(Trace::UpRight),
                    }
                } else {
                    None
                },
                if self.down == ConnectionStatus::Possible {
                    match must_be {
                        Dir::Up => Some(Trace::UpDown),
                        Dir::Down => panic!(),
                        Dir::Left => Some(Trace::DownLeft),
                        Dir::Right => Some(Trace::DownRight),
                    }
                } else {
                    None
                },
                if self.left == ConnectionStatus::Possible {
                    match must_be {
                        Dir::Up => Some(Trace::UpLeft),
                        Dir::Down => Some(Trace::DownLeft),
                        Dir::Left => panic!(),
                        Dir::Right => Some(Trace::LeftRight),
                    }
                } else {
                    None
                },
                if self.right == ConnectionStatus::Possible {
                    match must_be {
                        Dir::Up => Some(Trace::UpRight),
                        Dir::Down => Some(Trace::DownRight),
                        Dir::Left => Some(Trace::LeftRight),
                        Dir::Right => panic!(),
                    }
                } else {
                    None
                },
                None,
                None,
            ]
        } else {
            let pos = ConnectionStatus::Possible;
            [
                if self.up == pos && self.down == pos {
                    Some(Trace::UpDown)
                } else {
                    None
                },
                if self.up == pos && self.left == pos {
                    Some(Trace::UpLeft)
                } else {
                    None
                },
                if self.up == pos && self.right == pos {
                    Some(Trace::UpRight)
                } else {
                    None
                },
                if self.down == pos && self.left == pos {
                    Some(Trace::DownLeft)
                } else {
                    None
                },
                if self.down == pos && self.right == pos {
                    Some(Trace::DownRight)
                } else {
                    None
                },
                if self.left == pos && self.right == pos {
                    Some(Trace::LeftRight)
                } else {
                    None
                },
            ]
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trace {
    UpDown = 2,
    LeftRight = 3,
    DownRight = 5,
    DownLeft = 7,
    UpRight = 11,
    UpLeft = 13,
    Damaged,
    Obstruction,
}

impl Trace {
    fn from_char(c: char) -> Trace {
        match c {
            '#' => Trace::Obstruction,
            '.' => Trace::Damaged,
            '|' => Trace::UpDown,
            '-' => Trace::LeftRight,
            'F' => Trace::DownRight,
            '7' => Trace::DownLeft,
            'L' => Trace::UpRight,
            'J' => Trace::UpLeft,
            _ => panic!("Unexpected character {c}"),
        }
    }

    fn connected_up(&self) -> ConnectionStatus {
        if *self == Trace::UpDown || *self == Trace::UpRight || *self == Trace::UpLeft {
            ConnectionStatus::MustBe
        } else if *self == Trace::Damaged {
            ConnectionStatus::Possible
        } else {
            ConnectionStatus::Impossible
        }
    }

    fn connected_down(&self) -> ConnectionStatus {
        if *self == Trace::UpDown || *self == Trace::DownRight || *self == Trace::DownLeft {
            ConnectionStatus::MustBe
        } else if *self == Trace::Damaged {
            ConnectionStatus::Possible
        } else {
            ConnectionStatus::Impossible
        }
    }

    fn connected_left(&self) -> ConnectionStatus {
        if *self == Trace::LeftRight || *self == Trace::UpLeft || *self == Trace::DownLeft {
            ConnectionStatus::MustBe
        } else if *self == Trace::Damaged {
            ConnectionStatus::Possible
        } else {
            ConnectionStatus::Impossible
        }
    }

    fn connected_right(&self) -> ConnectionStatus {
        if *self == Trace::LeftRight || *self == Trace::UpRight || *self == Trace::DownRight {
            ConnectionStatus::MustBe
        } else if *self == Trace::Damaged {
            ConnectionStatus::Possible
        } else {
            ConnectionStatus::Impossible
        }
    }

    fn connection_statuses(traces: &Vec<Vec<Trace>>, i: usize, j: usize) -> ConnectionStatuses {
        let up = if let Some(trace) = traces.get(i.wrapping_sub(1)).and_then(|row| row.get(j)) {
            trace.connected_down()
        } else {
            ConnectionStatus::Impossible
        };

        let down = if let Some(trace) = traces.get(i + 1).and_then(|row| row.get(j)) {
            trace.connected_up()
        } else {
            ConnectionStatus::Impossible
        };

        let left = if let Some(trace) = traces[i].get(j.wrapping_sub(1)) {
            trace.connected_right()
        } else {
            ConnectionStatus::Impossible
        };

        let right = if let Some(trace) = traces[i].get(j + 1) {
            trace.connected_left()
        } else {
            ConnectionStatus::Impossible
        };

        ConnectionStatuses {
            up,
            down,
            left,
            right,
        }
    }

    fn dirs(&self) -> Option<[Dir; 2]> {
        match self {
            Self::UpDown => Some([Dir::Up, Dir::Down]),
            Self::LeftRight => Some([Dir::Left, Dir::Right]),
            Self::DownRight => Some([Dir::Down, Dir::Right]),
            Self::DownLeft => Some([Dir::Down, Dir::Left]),
            Self::UpRight => Some([Dir::Up, Dir::Right]),
            Self::UpLeft => Some([Dir::Up, Dir::Left]),
            Self::Damaged => None,
            Self::Obstruction => None,
        }
    }

    #[allow(unused)]
    fn to_char(&self) -> char {
        match self {
            Trace::Obstruction => '#',
            Trace::Damaged => '.',
            Trace::UpDown => '|',
            Trace::LeftRight => '-',
            Trace::DownRight => 'F',
            Trace::DownLeft => '7',
            Trace::UpRight => 'L',
            Trace::UpLeft => 'J',
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MainBoard {
    traces: Vec<Vec<Trace>>,
    conn_comps: Vec<Vec<usize>>,
    next_conn_comp: usize,
    used_conn_comps: HashSet<usize>,
    num_rows: usize,
    num_cols: usize,
    num_fillable: usize,
}

impl MainBoard {
    fn new(traces: Vec<Vec<Trace>>, num_fillable: usize) -> Self {
        let mut conn_comps = Vec::new();
        for row in traces.iter() {
            conn_comps.push(vec![0; row.len()]);
        }
        let next_conn_comp = 1;
        let used_conn_comps = HashSet::new();

        let mut main_board = MainBoard {
            num_rows: traces.len(),
            num_cols: traces[0].len(),
            traces,
            num_fillable,
            conn_comps,
            next_conn_comp,
            used_conn_comps,
        };

        for i in 0..main_board.traces.len() {
            for j in 0..main_board.traces[0].len() {
                if main_board.conn_comps[i][j] == 0 {
                    main_board.color_conn_comp(i, j);
                }
            }
        }

        main_board
    }

    fn num_conn_comps(&self) -> usize {
        self.used_conn_comps.len()
    }

    fn color_conn_comp(&mut self, i: usize, j: usize) {
        let trace = self.traces[i][j];
        if trace == Trace::Damaged || trace == Trace::Obstruction {
            return;
        }

        let color = self.next_conn_comp;
        self.next_conn_comp += 1;

        self.used_conn_comps.remove(&self.conn_comps[i][j]);
        self.conn_comps[i][j] = color;

        let start = (i, j);
        let mut prev;
        let mut curr;
        for dir in trace.dirs().unwrap() {
            prev = start;
            curr = dir.get_next(prev);
            self.used_conn_comps
                .remove(&self.conn_comps[curr.0][curr.1]);
            self.conn_comps[curr.0][curr.1] = color;
            while curr != start {
                let trace = self.traces[curr.0][curr.1];
                if let Some(next) = get_next(trace, prev, curr) {
                    prev = curr;
                    curr = next;
                    self.used_conn_comps
                        .remove(&self.conn_comps[next.0][next.1]);
                    self.conn_comps[curr.0][curr.1] = color;
                } else {
                    break;
                }
            }
        }
        self.used_conn_comps.insert(color);
    }

    #[allow(unused)]
    fn show(&self) {
        for i in 0..self.num_rows {
            for j in 0..self.num_cols {
                let trace = self.traces[i][j];
                print!("{}", trace.to_char());
            }
            println!("");
        }
        println!("");
    }

    #[allow(unused)]
    fn show_color(&self) {
        let colors: Vec<char> = "qwertyuiopasdfghjkl;'zxcvbnm,./QWERTYUIOPASDFGHJKL:\"ZXCVBNM<>?[{]}1234567890-=!@#$%^&*()_+".chars().collect();
        let n = colors.len();
        for i in 0..self.num_rows {
            for j in 0..self.num_cols {
                let color = self.conn_comps[i][j];
                print!("{}", colors[color % n]);
            }
            println!("");
        }
        println!("");
    }

    fn print_cost(&self) -> u64 {
        let mut print_cost = 0;
        for i in 0..self.num_rows {
            for j in 0..self.num_cols {
                let trace = self.traces[i][j];
                if trace != Trace::Damaged && trace != Trace::Obstruction {
                    print_cost += (1 + i as u64 + (j as u64) * 1000) * (trace as u64);
                }
            }
        }

        print_cost
    }

    fn possibles_given_coloring(&self, i: usize, j: usize) -> [Option<Trace>; 6] {
        assert!(self.traces[i][j] == Trace::Damaged);

        let connection_statuses = Trace::connection_statuses(&self.traces, i, j);
        let mut possibles = connection_statuses.get_possibles();

        for trace in connection_statuses
            .get_possibles()
            .into_iter()
            .filter_map(|t| t)
        {
            let dir1 = trace.dirs().unwrap()[0];
            let dir2 = trace.dirs().unwrap()[1];

            let pos1 = dir1.get_next((i, j));
            let pos2 = dir2.get_next((i, j));

            let color1 = self.conn_comps[pos1.0][pos1.1];
            let color2 = self.conn_comps[pos2.0][pos2.1];

            if color1 != 0 && color2 != 0 {
                if color1 == color2 && self.num_conn_comps() > 1 {
                    // dir1 and dir2 can't be connected
                    let impossible_trace = dir1.pair_to_trace(dir2);
                    for k in 0..possibles.len() {
                        if let Some(maybe_trace) = possibles[k] {
                            if maybe_trace == impossible_trace {
                                possibles[k] = None;
                            }
                        }
                    }
                }
            }
        }
        possibles
    }
}

fn get_next(trace: Trace, prev: (usize, usize), curr: (usize, usize)) -> Option<(usize, usize)> {
    match trace {
        Trace::UpDown => Some(if prev.0 > curr.0 {
            (curr.0 - 1, curr.1)
        } else {
            (curr.0 + 1, curr.1)
        }),
        Trace::LeftRight => Some(if prev.1 < curr.1 {
            (curr.0, curr.1 + 1)
        } else {
            (curr.0, curr.1 - 1)
        }),
        Trace::DownRight => Some(if prev.1 != curr.1 {
            (curr.0 + 1, curr.1)
        } else {
            (curr.0, curr.1 + 1)
        }),
        Trace::DownLeft => Some(if prev.1 != curr.1 {
            (curr.0 + 1, curr.1)
        } else {
            (curr.0, curr.1 - 1)
        }),
        Trace::UpRight => Some(if prev.0 != curr.0 {
            (curr.0, curr.1 + 1)
        } else {
            (curr.0 - 1, curr.1)
        }),
        Trace::UpLeft => Some(if prev.0 != curr.0 {
            (curr.0, curr.1 - 1)
        } else {
            (curr.0 - 1, curr.1)
        }),
        Trace::Damaged => None,
        Trace::Obstruction => panic!("Impossible to be in obstruction?"),
    }
}

fn parse_input(contents: &str) -> MainBoard {
    let mut num_fillable = 0;
    let traces = contents
        .trim()
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| {
                    let trace = Trace::from_char(c);
                    if trace != Trace::Obstruction {
                        num_fillable += 1;
                    }
                    trace
                })
                .collect()
        })
        .collect();
    MainBoard::new(traces, num_fillable)
}

fn deduce(main_board: &mut MainBoard) -> bool {
    let mut did_update;

    loop {
        did_update = false;
        for i in 0..main_board.num_rows {
            for j in 0..main_board.num_cols {
                if main_board.traces[i][j] == Trace::Damaged {
                    let connection_statuses = Trace::connection_statuses(&main_board.traces, i, j);

                    if connection_statuses.num_connectable() < 2
                        || connection_statuses.num_must_be() > 2
                    {
                        // Not satisfiable.
                        return false;
                    }

                    use ConnectionStatus::*;
                    match (
                        connection_statuses.up,
                        connection_statuses.down,
                        connection_statuses.left,
                        connection_statuses.right,
                    ) {
                        (MustBe, MustBe, _, _) => {
                            main_board.traces[i][j] = Trace::UpDown;
                            did_update = true;
                        }
                        (MustBe, _, MustBe, _) => {
                            main_board.traces[i][j] = Trace::UpLeft;
                            did_update = true;
                        }
                        (MustBe, _, _, MustBe) => {
                            main_board.traces[i][j] = Trace::UpRight;
                            did_update = true;
                        }
                        (_, MustBe, MustBe, _) => {
                            main_board.traces[i][j] = Trace::DownLeft;
                            did_update = true;
                        }
                        (_, MustBe, _, MustBe) => {
                            main_board.traces[i][j] = Trace::DownRight;
                            did_update = true;
                        }
                        (_, _, MustBe, MustBe) => {
                            main_board.traces[i][j] = Trace::LeftRight;
                            did_update = true;
                        }

                        (MustBe | Possible, MustBe | Possible, Impossible, Impossible) => {
                            main_board.traces[i][j] = Trace::UpDown;
                            did_update = true;
                        }
                        (MustBe | Possible, Impossible, MustBe | Possible, Impossible) => {
                            main_board.traces[i][j] = Trace::UpLeft;
                            did_update = true;
                        }
                        (MustBe | Possible, Impossible, Impossible, MustBe | Possible) => {
                            main_board.traces[i][j] = Trace::UpRight;
                            did_update = true;
                        }
                        (Impossible, MustBe | Possible, MustBe | Possible, Impossible) => {
                            main_board.traces[i][j] = Trace::DownLeft;
                            did_update = true;
                        }
                        (Impossible, MustBe | Possible, Impossible, MustBe | Possible) => {
                            main_board.traces[i][j] = Trace::DownRight;
                            did_update = true;
                        }
                        (Impossible, Impossible, MustBe | Possible, MustBe | Possible) => {
                            main_board.traces[i][j] = Trace::LeftRight;
                            did_update = true;
                        }

                        _ => {}
                    }
                }
            }
        }
        if !did_update {
            break;
        }
    }
    true
}

fn compute_1(contents: &str) -> u64 {
    let mut main_board = parse_input(contents);

    assert!(deduce(&mut main_board), "Unsatisfiable?");

    main_board.print_cost()
}

fn deduce_2(main_board: &mut MainBoard) -> bool {
    let mut did_update;

    let mut possibles: Vec<Trace> = Vec::with_capacity(6);

    loop {
        did_update = false;
        for i in 0..main_board.num_rows {
            for j in 0..main_board.num_cols {
                if main_board.traces[i][j] == Trace::Damaged {
                    possibles.clear();
                    for maybe_trace in main_board.possibles_given_coloring(i, j).into_iter() {
                        if let Some(trace) = maybe_trace {
                            possibles.push(trace);
                        }
                    }

                    let num_possibilities = possibles.len();
                    if num_possibilities == 0 {
                        return false;
                    } else if num_possibilities == 1 {
                        main_board.traces[i][j] = possibles[0];
                        main_board.color_conn_comp(i, j);
                        did_update = true;
                    }
                }
            }
        }
        if !did_update {
            break;
        }
    }
    true
}

fn compute_2(contents: &str) -> u64 {
    let mut main_board = parse_input(contents);

    assert!(deduce_2(&mut main_board), "Unsatisfiable?");

    main_board.print_cost()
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
        "7983854902".to_string()
    }
    fn solve2(&self, contents: &str) -> String {
        format!("{}", compute_2(contents))
    }
    fn expected2(&self) -> String {
        "8670422589".to_string()
    }
}
