use std::collections::HashMap;

use shared::Problem;

fn parse_input(contents: &str) -> Vec<u64> {
    contents
        .trim()
        .lines()
        .map(|n| n.parse().expect("Unable to extract u64"))
        .collect()
}

fn compute_1(contents: &str) -> u64 {
    let ids = parse_input(contents);
    let mut counter: HashMap<u64, u64> = HashMap::new();

    for id in ids {
        *counter.entry(id).or_insert(0) += 1;
    }

    let mut counter: Vec<(u64, u64)> = counter.into_iter().collect();

    counter.sort_by(|a, b| a.1.cmp(&b.1).reverse());

    counter[0].0 * counter[1].0 * counter[2].0
}

fn compute_2(contents: &str) -> u64 {
    let ids = parse_input(contents);
    let mut counter: HashMap<u64, u64> = HashMap::new();

    for id in ids {
        *counter.entry(id).or_insert(0) += 1;
    }

    let mut counter: Vec<(u64, u64)> = counter.into_iter().collect();

    counter.sort_by(|a, b| a.1.cmp(&b.1));

    counter[0].0 * counter[1].0 * counter[2].0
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
        "71020800".to_string()
    }
    fn solve2(&self, contents: &str) -> String {
        format!("{}", compute_2(contents))
    }
    fn expected2(&self) -> String {
        "31507434".to_string()
    }
}
