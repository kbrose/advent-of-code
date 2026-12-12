use std::collections::{HashMap, HashSet};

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
        let mut is_negative = line.starts_with('-');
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

fn process_inverted(
    output_register_value: RegisterValue,
    instruction: Instruction,
) -> (Option<RegisterValue>, Option<RegisterValue>) {
    let input_value_if_instruction_applies = if instruction.is_addition {
        // register_value = instruction.x + prev_value;
        output_register_value - instruction.x // = prev_value;
    } else {
        // register_value = instruction.x - prev_value;
        instruction.x - output_register_value
    };

    if let Some(condition) = instruction.maybe_condition {
        let value1 = if condition.greater {
            if output_register_value <= condition.operand {
                Some(output_register_value)
            } else {
                None
            }
        } else {
            if output_register_value >= condition.operand {
                Some(output_register_value)
            } else {
                None
            }
        };

        let value2 = if condition.greater {
            if input_value_if_instruction_applies > condition.operand {
                Some(input_value_if_instruction_applies)
            } else {
                None
            }
        } else {
            if input_value_if_instruction_applies < condition.operand {
                Some(input_value_if_instruction_applies)
            } else {
                None
            }
        };
        (value1, value2)
    } else {
        (Some(input_value_if_instruction_applies), None)
    }
}

fn compute_2(contents: &str) -> usize {
    let instructions = parse_input(contents);

    let mut possible_values: HashSet<RegisterValue> = HashSet::new();
    possible_values.insert(2026);

    for (i, instruction) in instructions.into_iter().rev().enumerate() {
        let prev_possible_values = possible_values.clone();
        println!(
            "step {i} (before): num distinct possible values: {}",
            prev_possible_values.len()
        );
        possible_values.clear();
        for register_value in prev_possible_values.into_iter() {
            let (maybe_new_value_1, maybe_new_value_2) =
                process_inverted(register_value, instruction);

            if let Some(new_value) = maybe_new_value_1 {
                possible_values.insert(new_value);
            }

            if let Some(new_value) = maybe_new_value_2 {
                possible_values.insert(new_value);
            }
        }
    }

    possible_values.len()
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
        "xyz".to_string()
    }
}
