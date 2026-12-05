use std::collections::HashSet;

use shared::Problem;

#[derive(Clone, Debug)]
struct MicroDisplay {
    digits: Vec<u8>,
}

impl MicroDisplay {
    fn new() -> Self {
        Self { digits: vec![0] }
    }

    fn clear(&mut self) {
        self.digits.clear();
        // This is ugly, but it ends up being necessary that we always
        // have at least a "0" in the vector. Without this, a 0->8
        // transition fails to work correctly.
        //
        // There may be a cleaner way to make sure this invariant is held.
        self.digits.push(0);
    }

    fn to_num(&self) -> u64 {
        let mut n = 0;
        let mut mult = 1;
        for digit in self.digits.iter().rev() {
            n += (*digit as u64) * mult;
            mult *= 10;
        }
        n
    }

    fn from_num(n: u64) -> Self {
        Self {
            digits: Self::digits_from_num(n, 10),
        }
    }

    fn digits_from_num(mut n: u64, base: u64) -> Vec<u8> {
        let mut digits = vec![];
        while n > 0 {
            digits.push(n.rem_euclid(base) as u8);
            n /= base;
        }
        digits.reverse();
        digits
    }

    fn append(&mut self, a: u8) {
        self.digits.push(a);
    }

    fn mult(&mut self, a: u8) {
        self.digits = Self::digits_from_num(self.to_num() * (a as u64), 10);
    }

    fn div(&mut self, a: u8) {
        self.digits = Self::digits_from_num(self.to_num() / (a as u64), 10);
        if self.digits.is_empty() {
            self.digits.push(0);
        }
    }

    fn swap(&mut self, a: u8, b: u8) {
        for i in 0..self.digits.len() {
            if self.digits[i] == a {
                self.digits[i] = b;
            }
        }
    }

    fn octal(&mut self) {
        self.digits = Self::digits_from_num(self.to_num(), 8);
    }

    fn backspace(&mut self) {
        self.digits.pop();
        if self.digits.is_empty() {
            self.digits.push(0);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Button {
    Append(u8),
    Mult(u8),
    Div(u8),
    Swap(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    fn process(self, display: &mut MicroDisplay) {
        match self {
            Self::Append(a) => display.append(a),
            Self::Mult(a) => display.mult(a),
            Self::Div(a) => display.div(a),
            Self::Swap(a, b) => display.swap(a, b),
            Self::Octal => display.octal(),
            Self::Backspace => display.backspace(),
        }
    }
}

fn parse_input(contents: &str) -> Vec<Button> {
    contents
        .trim()
        .replace('[', "")
        .replace(']', "")
        .split(' ')
        .map(|s| {
            if s.contains("->") {
                let mut split = s.split("->");
                Button::Swap(
                    split
                        .next()
                        .expect("Impossible!")
                        .parse()
                        .expect(&format!("Unable to parse number from {s}")),
                    split
                        .next()
                        .expect("Expected two parts after splitting on ->")
                        .parse()
                        .expect(&format!("Unable to parse number from {s}")),
                )
            } else if s.starts_with(|c: char| c.is_numeric()) {
                Button::Append(
                    s.parse()
                        .expect(&format!("Unable to parse number from {s}")),
                )
            } else if let Some(stripped) = s.strip_prefix('*') {
                Button::Mult(
                    stripped
                        .parse()
                        .expect(&format!("Unable to parse number from {s}")),
                )
            } else if let Some(stripped) = s.strip_prefix('/') {
                Button::Div(
                    stripped
                        .parse()
                        .expect(&format!("Unable to parse number from {s}")),
                )
            } else if s == "oct" {
                Button::Octal
            } else if s == "bksp" {
                Button::Backspace
            } else {
                panic!("Unsupported button {s}")
            }
        })
        .collect()
}

fn compute_1(contents: &str) -> u64 {
    // We need buttons to be a slice so that it is Copy.
    let buttons = &parse_input(contents);

    let mut observed_nums = HashSet::new();
    observed_nums.insert(0);

    let mut display = MicroDisplay::new();

    for button in buttons.iter() {
        display.clear();

        button.process(&mut display);
        observed_nums.insert(display.to_num());
    }

    for (button1, button2) in buttons
        .iter()
        .flat_map(|button1| buttons.iter().map(move |button2| (button1, button2)))
    {
        display.clear();

        button1.process(&mut display);
        button2.process(&mut display);

        observed_nums.insert(display.to_num());
    }

    for (button1, button2, button3) in buttons.iter().flat_map(move |button1| {
        buttons.iter().flat_map(move |button2| {
            buttons
                .iter()
                .map(move |button3| (button1, button2, button3))
        })
    }) {
        display.clear();

        button1.process(&mut display);
        button2.process(&mut display);
        button3.process(&mut display);

        observed_nums.insert(display.to_num());
    }

    observed_nums
        .into_iter()
        .reduce(|acc, e| acc + e)
        .unwrap_or(0)
}

fn compute_2(contents: &str) -> u64 {
    let buttons = parse_input(contents);

    let mut completed_nums = HashSet::new();

    let mut nums_to_do = HashSet::new();
    nums_to_do.insert(0);

    while let Some(&n) = nums_to_do.iter().next() {
        let display_base = MicroDisplay::from_num(n);
        for button in buttons.iter() {
            let mut display = display_base.clone();
            button.process(&mut display);
            let new_n = display.to_num();
            if new_n <= 9999 && !completed_nums.contains(&new_n) {
                nums_to_do.insert(new_n);
            }
        }
        // This has to be after the loop over buttons, just in case
        // pushing a button resulted in the same number `n`. If we'd
        // removed it at the start of the while loop then it would
        // be re-added to `nums_to_do` inside the button loop, and
        // we'd iterate forever.
        nums_to_do.remove(&n);
        completed_nums.insert(n);
    }

    completed_nums
        .into_iter()
        .reduce(|acc, e| acc + e)
        .unwrap_or(0)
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
        "17893".to_string()
    }
    fn solve2(&self, contents: &str) -> String {
        format!("{}", compute_2(contents))
    }
    fn expected2(&self) -> String {
        "45651060".to_string()
    }
}
