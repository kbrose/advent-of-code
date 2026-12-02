use shared::Problem;

#[derive(Clone, Copy, Debug)]
enum Waypoint {
    R,
    O,
    Y,
    G,
    B,
    V,
}

fn dist(w1: Waypoint, w2: Waypoint) -> u64 {
    let n1 = w1 as u64;
    let mut n2 = w2 as u64;
    if n2 <= n1 {
        n2 += 6
    }
    n2 - n1
}

fn parse_input(contents: &str) -> Vec<Waypoint> {
    contents
        .trim()
        .chars()
        .map(|c| match c {
            'r' => Waypoint::R,
            'o' => Waypoint::O,
            'y' => Waypoint::Y,
            'g' => Waypoint::G,
            'b' => Waypoint::B,
            'v' => Waypoint::V,
            _ => panic!("Unexpected char {c}"),
        })
        .collect()
}

fn compute_1(contents: &str) -> u64 {
    let mut total_dist = 0;
    let mut program = vec![Waypoint::R];
    program.extend(parse_input(contents));
    for (w1, w2) in program.iter().zip(program.iter().skip(1)) {
        total_dist += dist(*w1, *w2);
    }

    total_dist
}

fn compute_2(contents: &str) -> u64 {
    let mut total_dist = 0;
    let mut program = vec![Waypoint::R];
    program.extend(parse_input(contents));
    program.sort_by(|a, b| {
        (match a {
            Waypoint::R => 6,
            _ => *a as u64,
        })
        .cmp(&match b {
            Waypoint::R => 6,
            _ => *b as u64,
        })
        .reverse()
    });
    for (w1, w2) in program.iter().zip(program.iter().skip(1)) {
        total_dist += dist(*w1, *w2);
    }
    total_dist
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
        "3228".to_string()
    }
    fn solve2(&self, contents: &str) -> String {
        format!("{}", compute_2(contents))
    }
    fn expected2(&self) -> String {
        "5443".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dist() {
        assert_eq!(dist(Waypoint::B, Waypoint::B), 6);
        assert_eq!(dist(Waypoint::R, Waypoint::O), 1);
        assert_eq!(dist(Waypoint::O, Waypoint::R), 5);
        assert_eq!(dist(Waypoint::R, Waypoint::V), 5);
        assert_eq!(dist(Waypoint::V, Waypoint::R), 1);
    }
}
