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
    // Possible solutions, sorted longest to shortest
    let mut options = Vec::with_capacity(barcode.len());
    for i in (1..=barcode.len()).rev() {
        let mut option = Vec::with_capacity(i);
        for j in 0..i {
            option.push(barcode[j]);
        }
        options.push(option);
    }

    for (i, color) in barcode.into_iter().enumerate() {
        if color != Color::Unknown {
            // We have to iterate backwards because we're going to be removing
            // elements from the vec as we iterate over it. If we want the
            // iteration indices to stay valid, we need to go from back to front.
            for option_index in (0..options.len()).rev() {
                let option = options.get_mut(option_index).unwrap();
                // Early stopping: impossible for an option that is longer than
                // our current position to be invalidated by the current position's
                // color. (Because we iterate from shortest to longest.)
                // Shaves off ~75% of runtime on part 2.
                if option.len() > i {
                    break;
                }
                let color_idx = i.rem_euclid(option.len());
                if option[color_idx] == Color::Unknown {
                    option[color_idx] = color;
                } else if option[color_idx] != color {
                    options.remove(option_index);
                }
            }
        }
    }
    options.last().unwrap().len()
}

fn compute_2(contents: &str) -> usize {
    let mut total = 0;
    let mut barcodes = parse_input(contents);
    let big_barcode = barcodes
        .into_iter()
        .flat_map(|barcode| barcode.into_iter())
        .collect();
    barcodes = vec![big_barcode];
    for barcode in barcodes {
        total += solve_barcode(barcode);
    }
    total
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
