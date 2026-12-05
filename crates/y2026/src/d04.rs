use std::collections::HashMap;

use shared::Problem;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
    Unknown,
}

fn parse_input(contents: &str) -> Vec<Vec<Color>> {
    contents
        .trim()
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    'r' => Color::R,
                    'o' => Color::O,
                    'y' => Color::Y,
                    'g' => Color::G,
                    'b' => Color::B,
                    'v' => Color::V,
                    '?' => Color::Unknown,
                    _ => panic!("Unexpected char {c}"),
                })
                .collect()
        })
        .collect()
}

fn compute_1(contents: &str) -> usize {
    let mut total = 0;
    let barcodes = parse_input(contents);
    for barcode in barcodes {
        total += solve_barcode(barcode);
    }
    total
}

fn solve_barcode(barcode: Vec<Color>) -> usize {
    let barcode: Vec<(usize, Color)> = barcode
        .into_iter()
        .enumerate()
        .filter_map(|(i, c)| {
            if c != Color::Unknown {
                Some((i, c))
            } else {
                None
            }
        })
        .collect();

    let mut solution = HashMap::new();
    let mut solution_len = 0;
    'solver: loop {
        // Assuming it's coded correctly, this is guaranteed
        // to exit when solution_len == barcode len
        solution_len += 1;
        solution.clear();
        for (i, color) in barcode.iter() {
            if solution.entry(i.rem_euclid(solution_len)).or_insert(*color) != color {
                continue 'solver;
            }
        }
        break solution_len;
    }
}

fn compute_2(contents: &str) -> usize {
    let barcodes = parse_input(contents);
    solve_barcode(
        barcodes
            .into_iter()
            .flat_map(|barcode| barcode.into_iter())
            .collect(),
    )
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
        "8073".to_string()
    }
    fn solve2(&self, contents: &str) -> String {
        format!("{}", compute_2(contents))
    }
    fn expected2(&self) -> String {
        "1861".to_string()
    }
}
