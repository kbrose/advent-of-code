use shared::Problem;

type RegisterValue = i64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Condition {
    greater: bool,
    operand: RegisterValue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Instruction {
    x: RegisterValue,
    is_addition: bool,
    maybe_condition: Option<Condition>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Computer {
    register: RegisterValue,
}

impl Computer {
    fn process(&mut self, instruction: Instruction) {
        if let Some(condition) = instruction.maybe_condition {
            if condition.greater {
                if self.register <= condition.operand {
                    return;
                }
            } else {
                if self.register >= condition.operand {
                    return;
                }
            }
        }
        if instruction.is_addition {
            self.register = self.register + instruction.x;
        } else {
            self.register = instruction.x - self.register;
        }
    }
}

fn parse_input(contents: &str) -> Vec<Instruction> {
    let mut instructions = vec![];
    for line in contents.trim().lines() {
        let mut line = line.split_once(" = ").unwrap().1;
        let is_addition = line.starts_with("acc + ");
        if is_addition {
            line = line.strip_prefix("acc + ").unwrap();
        }

        let mut x = 0;
        let is_negative = line.starts_with('-');
        for c in line.chars() {
            match c {
                '-' => {}
                '0' => {
                    x *= 10;
                }
                '1' => {
                    x *= 10;
                    x += 1;
                }
                '2' => {
                    x *= 10;
                    x += 2;
                }
                '3' => {
                    x *= 10;
                    x += 3;
                }
                '4' => {
                    x *= 10;
                    x += 4;
                }
                '5' => {
                    x *= 10;
                    x += 5;
                }
                '6' => {
                    x *= 10;
                    x += 6;
                }
                '7' => {
                    x *= 10;
                    x += 7;
                }
                '8' => {
                    x *= 10;
                    x += 8;
                }
                '9' => {
                    x *= 10;
                    x += 9;
                }
                _ => {
                    break;
                }
            }
        }
        x = if is_negative { -x } else { x };

        if !is_addition {
            line = line.split_once(" - acc").unwrap().1;
        }
        let maybe_condition = if line.contains(" if ") {
            line = line.split_once(" if ").unwrap().1;
            let (greater, operand) = if let Some((_, num_str)) = line.split_once(" > ") {
                (true, num_str.parse::<RegisterValue>().unwrap())
            } else if let Some((_, num_str)) = line.split_once(" < ") {
                (false, num_str.parse::<RegisterValue>().unwrap())
            } else {
                panic!("")
            };
            Some(Condition { greater, operand })
        } else {
            None
        };

        instructions.push(Instruction {
            x,
            is_addition,
            maybe_condition,
        });
    }
    instructions
}

fn compute_1(contents: &str) -> RegisterValue {
    let instructions = parse_input(contents);
    let mut computer = Computer { register: 2026 };
    for instruction in instructions {
        computer.process(instruction);
    }
    return computer.register;
}

mod span_set {
    use std::collections::BTreeMap;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) struct Span {
        start: i64,
        stop: i64,
    }

    impl Span {
        pub(crate) fn new(start: i64, stop: i64) -> Self {
            Self { start, stop }
        }

        pub(crate) fn new_left(stop: i64) -> Self {
            Self {
                start: i64::MIN,
                stop,
            }
        }

        pub(crate) fn new_right(start: i64) -> Self {
            Self {
                start: start,
                stop: i64::MAX,
            }
        }

        pub(crate) fn shift(&self, n: i64) -> Span {
            Span {
                start: self.start + n,
                stop: self.stop + n,
            }
        }

        pub(crate) fn negate(&self) -> Span {
            Span {
                start: -self.stop + 1,
                stop: -self.start + 1,
            }
        }

        pub(crate) fn intersection(&self, other: Span) -> Span {
            Span {
                start: std::cmp::max(self.start, other.start),
                stop: std::cmp::min(self.stop, other.stop),
            }
        }

        // pub(crate) fn left_split(&self, split_at: i64) -> Span {
        //     Span {
        //         start: self.start,
        //         stop: std::cmp::min(self.stop, split_at),
        //     }
        // }

        // pub(crate) fn right_split(&self, split_at: i64) -> Span {
        //     Span {
        //         start: std::cmp::max(self.start, split_at + 1),
        //         stop: self.stop,
        //     }
        // }

        // pub(crate) fn contains(&self, n: i64) -> bool {
        //
        // }
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub(crate) struct SpanSet {
        // start (inclusive) --> stop (exclusive)
        spans: BTreeMap<i64, i64>,
    }

    impl SpanSet {
        pub(crate) fn new() -> Self {
            SpanSet {
                spans: BTreeMap::new(),
            }
        }

        pub(crate) fn spans(&self) -> Vec<Span> {
            self.spans
                .iter()
                .map(|(&start, &stop)| Span { start, stop })
                .collect()
        }

        #[allow(unused)]
        pub(crate) fn num_disjoint_spans(&self) -> usize {
            self.spans.len()
        }

        pub(crate) fn num_elements(&self) -> u64 {
            let mut counter = 0;
            for (&start, &stop) in self.spans.iter() {
                counter += stop.abs_diff(start);
            }
            counter
        }

        pub(crate) fn clear(&mut self) {
            self.spans.clear();
        }

        pub(crate) fn insert(&mut self, span: Span) {
            self.insert_span(span.start, span.stop);
        }

        fn insert_span(&mut self, new_start: i64, new_stop: i64) {
            if new_stop <= new_start {
                return;
            }

            let starts: Vec<i64> = self.spans.keys().copied().collect();
            let stops: Vec<i64> = self.spans.values().copied().collect();

            // Collect all existing spans that overlap or are adjacent (touching) to [new_start, new_stop).
            // Two disjoint non-empty half-open intervals [a, b) and [c, d) merge iff
            // they overlap or touch, which for integers means max(a, c) <= min(b, d)
            // (i.e. a <= d && c <= b).
            let mut merged_start = new_start;
            let mut merged_stop = new_stop;
            let mut keys_to_remove: Vec<i64> = Vec::new();

            match starts.binary_search(&new_start) {
                Ok(start_idx) => {
                    match stops.binary_search(&new_stop) {
                        Ok(stop_idx) => {
                            let end_scan = (stop_idx + 1).min(starts.len());
                            for i in start_idx..end_scan {
                                if starts[i] <= merged_stop && stops[i] >= merged_start {
                                    merged_start = merged_start.min(starts[i]);
                                    merged_stop = merged_stop.max(stops[i]);
                                    keys_to_remove.push(starts[i]);
                                }
                            }
                        }
                        Err(stop_idx) => {
                            let end_scan = (stop_idx + 1).min(starts.len());
                            for i in start_idx..end_scan {
                                if starts[i] <= merged_stop && stops[i] >= merged_start {
                                    merged_start = merged_start.min(starts[i]);
                                    merged_stop = merged_stop.max(stops[i]);
                                    keys_to_remove.push(starts[i]);
                                }
                            }
                        }
                    };
                }
                Err(start_idx) => {
                    // Check the span immediately preceding start_idx in case it overlaps or touches
                    // (`stops[start_idx - 1] >= new_start`).
                    let begin_scan = start_idx.saturating_sub(1);

                    match stops.binary_search(&new_stop) {
                        Ok(stop_idx) => {
                            let end_scan = (stop_idx + 1).min(starts.len());
                            for i in begin_scan..end_scan {
                                if starts[i] <= merged_stop && stops[i] >= merged_start {
                                    merged_start = merged_start.min(starts[i]);
                                    merged_stop = merged_stop.max(stops[i]);
                                    keys_to_remove.push(starts[i]);
                                }
                            }
                        }
                        Err(stop_idx) => {
                            let end_scan = (stop_idx + 1).min(starts.len());
                            for i in begin_scan..end_scan {
                                if starts[i] <= merged_stop && stops[i] >= merged_start {
                                    merged_start = merged_start.min(starts[i]);
                                    merged_stop = merged_stop.max(stops[i]);
                                    keys_to_remove.push(starts[i]);
                                }
                            }
                        }
                    };
                }
            };

            for k in keys_to_remove {
                self.spans.remove(&k);
            }
            self.spans.insert(merged_start, merged_stop);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_insert_num() {
            let mut span_set = SpanSet::new();
            span_set.insert_num(5);

            let mut expected = BTreeMap::new();
            expected.insert(5, 6);

            assert_eq!(span_set.spans, expected);

            span_set.insert_num(6);
            let mut expected = BTreeMap::new();
            expected.insert(5, 7);
            assert_eq!(span_set.spans, expected);

            span_set.insert_num(4);
            let mut expected = BTreeMap::new();
            expected.insert(4, 7);
            assert_eq!(span_set.spans, expected);

            span_set.insert_num(0);
            let mut expected = BTreeMap::new();
            expected.insert(0, 1);
            expected.insert(4, 7);
            assert_eq!(span_set.spans, expected);
            for i in 4..7 {
                span_set.insert_num(i);
                assert_eq!(span_set.spans, expected);
            }

            span_set.insert_num(1);
            let mut expected = BTreeMap::new();
            expected.insert(0, 2);
            expected.insert(4, 7);
            assert_eq!(span_set.spans, expected);

            span_set.insert_num(2);
            let mut expected = BTreeMap::new();
            expected.insert(0, 3);
            expected.insert(4, 7);
            assert_eq!(span_set.spans, expected);

            span_set.insert_num(3);
            let mut expected = BTreeMap::new();
            expected.insert(0, 7);

            assert_eq!(span_set.spans, expected);
        }

        #[test]
        fn test_insert_spans() {
            let mut span_set = SpanSet::new();

            span_set.insert_span(10, 15);
            let mut expected = BTreeMap::new();
            expected.insert(10, 15);
            assert_eq!(span_set.spans, expected);

            span_set.insert_span(15, 20);
            let mut expected = BTreeMap::new();
            expected.insert(10, 20);
            assert_eq!(span_set.spans, expected);

            span_set.insert_span(5, 10);
            let mut expected = BTreeMap::new();
            expected.insert(5, 20);
            assert_eq!(span_set.spans, expected);

            span_set.insert_span(0, 4);
            let mut expected = BTreeMap::new();
            expected.insert(5, 20);
            expected.insert(0, 4);
            assert_eq!(span_set.spans, expected);

            span_set.insert_span(21, 25);
            let mut expected = BTreeMap::new();
            expected.insert(5, 20);
            expected.insert(0, 4);
            expected.insert(21, 25);
            assert_eq!(span_set.spans, expected);
        }
    }
}

use span_set::{Span, SpanSet};

fn process_inverted(output_range: Span, instruction: Instruction) -> (Span, Span) {
    let input_range_if_instruction_applies = if instruction.is_addition {
        // register_value = instruction.x + prev_value;
        output_range.shift(-instruction.x)
    } else {
        // register_value = instruction.x - prev_value;
        output_range.negate().shift(instruction.x)
    };

    if let Some(condition) = instruction.maybe_condition {
        // value1 is the span that would pass through WITHOUT the condition being
        // satisfied, and that results in an appropriate output
        let value1 = if condition.greater {
            output_range.intersection(Span::new_left(condition.operand + 1))
        } else {
            output_range.intersection(Span::new_right(condition.operand))
        };

        // value2 is the span that would pass throught WITH the condition
        // being satisfied, and that results in an appropriate output.
        let value2 = if condition.greater {
            input_range_if_instruction_applies.intersection(Span::new_right(condition.operand + 1))
        } else {
            input_range_if_instruction_applies.intersection(Span::new_left(condition.operand + 1))
        };
        (value1, value2)
    } else {
        (input_range_if_instruction_applies, Span::new(0, 0))
    }
}

fn compute_2(contents: &str) -> u64 {
    let instructions = parse_input(contents);

    let mut possible_values = SpanSet::new();

    possible_values.insert(Span::new(2026, 2027));

    for (i, instruction) in instructions.into_iter().rev().enumerate() {
        let prev_possible_values = possible_values.clone();
        // println!(
        //     "step {i} (before): num distinct possible values: {}, num distinct spans: {}",
        //     prev_possible_values.num_elements(),
        //     prev_possible_values.num_disjoint_spans()
        // );
        possible_values.clear();
        for register_value_span in prev_possible_values.spans() {
            let (new_value_1, new_value_2) = process_inverted(register_value_span, instruction);

            possible_values.insert(new_value_1);
            possible_values.insert(new_value_2);
        }
    }

    possible_values.num_elements()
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
        "11308179".to_string()
    }
    fn solve2(&self, contents: &str) -> String {
        format!("{}", compute_2(contents))
    }
    fn expected2(&self) -> String {
        "195379483428990".to_string()
    }
}
