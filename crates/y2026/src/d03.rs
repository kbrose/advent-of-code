use shared::Problem;

fn parse_input(contents: &str) -> Vec<Vec<bool>> {
    let mut grid = vec![];
    for line in contents.trim().lines() {
        grid.push(line.chars().map(|c| c == '#').collect());
    }
    grid
}

fn compute_1(contents: &str) -> u64 {
    let grid = parse_input(contents);
    let num_rows = grid.len();
    let mut total = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, present) in row.iter().enumerate() {
            if *present {
                for j2 in (j + 1)..row.len() {
                    let side_len = j2 - j;
                    if side_len + i >= num_rows {
                        break;
                    }
                    let other_row = &grid[i + side_len];
                    if row[j2] && other_row[j] && other_row[j2] {
                        total += 1;
                    }
                }
            }
        }
    }
    total
}

fn compute_2(contents: &str) -> u64 {
    let grid = parse_input(contents);
    let num_rows = grid.len();
    let mut total = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, present) in row.iter().enumerate() {
            if *present {
                for i2 in i..num_rows {
                    for j2 in (j + 1)..row.len() {
                        if grid[i2][j2] {
                            let delta = (i2 - i, j2 - j);
                            let p1 = (i + delta.0 + delta.1, j2.wrapping_sub(delta.0));
                            if p1.0 >= num_rows {
                                break;
                            }
                            let p2 = (i + delta.1, j.wrapping_sub(delta.0));
                            if p2.0 >= num_rows || p2.1 >= row.len() {
                                continue;
                            }
                            if grid[p1.0][p1.1] && grid[p2.0][p2.1] {
                                total += 1;
                            }
                        }
                    }
                }
            }
        }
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
        "334".to_string()
    }
    fn solve2(&self, contents: &str) -> String {
        format!("{}", compute_2(contents))
    }
    fn expected2(&self) -> String {
        "1620".to_string()
    }
}
