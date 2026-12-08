use shared::Problem;

struct PassGen {
    seed: Vec<u8>,
    start: usize,
    length: usize,
}

fn parse_input(contents: &str) -> PassGen {
    let lines: Vec<&str> = contents.trim().splitn(3, '\n').collect();

    let seed = lines[0].split_once(": ").unwrap().1.bytes().collect();
    let start = lines[1]
        .split_once(": ")
        .unwrap()
        .1
        .parse::<usize>()
        .unwrap()
        - 1;
    let length = lines[2].split_once(": ").unwrap().1.parse().unwrap();

    PassGen {
        seed,
        start,
        length,
    }
}

fn compute_1(contents: &str) -> String {
    let passgen = parse_input(contents);
    let needed_len = passgen.start + passgen.length;
    let mut phrase = passgen.seed.clone();
    let mut step = 0;
    loop {
        let mut extension = phrase[step..(step + step + 1)]
            .iter()
            .map(|c| *c)
            .rev()
            .collect();
        phrase.append(&mut extension);

        if phrase.len() >= needed_len {
            break;
        }

        step += 1;
    }
    let pass: Vec<u8> = phrase[passgen.start..(passgen.start + passgen.length)]
        .into_iter()
        .map(|c| *c)
        .collect();
    String::from_utf8(pass).unwrap()
}

fn find_char(seed: &[u8], char_index: usize) -> u8 {
    let seed_len = seed.len();
    if char_index < seed_len {
        seed[char_index]
    } else {
        // Probably a closed form solution for this using triangulr nums
        let mut step_that_generated = 0;
        let mut len_of_full_phrase = seed_len;
        while len_of_full_phrase <= char_index {
            step_that_generated += 1;
            len_of_full_phrase += step_that_generated;
        }

        let reversed_index_within_append = len_of_full_phrase - char_index - 1;

        find_char(
            seed,
            (step_that_generated - 1) + reversed_index_within_append,
        )
    }
}

fn compute_2(contents: &str) -> String {
    let passgen = parse_input(contents);
    let seed = passgen.seed.clone();
    let mut pass = vec![];
    let adder = 100000000000000;
    let start = passgen.start + adder;
    let end = passgen.start + passgen.length + adder;
    for i in start..end {
        pass.push(find_char(&seed, i));
    }
    String::from_utf8(pass).unwrap()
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
        "rdmrwmhvrwbqhvrd".to_string()
    }
    fn solve2(&self, contents: &str) -> String {
        format!("{}", compute_2(contents))
    }
    fn expected2(&self) -> String {
        "dmbqrvrdmbqhvwrd".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_char() {
        let seed: Vec<u8> = "abcde".bytes().into_iter().collect();
        assert_eq!(String::from_utf8(vec![find_char(&seed, 0)]).unwrap(), "a");
        assert_eq!(String::from_utf8(vec![find_char(&seed, 4)]).unwrap(), "e");
        assert_eq!(String::from_utf8(vec![find_char(&seed, 5)]).unwrap(), "a");
        assert_eq!(String::from_utf8(vec![find_char(&seed, 6)]).unwrap(), "c");
        assert_eq!(String::from_utf8(vec![find_char(&seed, 59)]).unwrap(), "d");
        assert_eq!(String::from_utf8(vec![find_char(&seed, 60)]).unwrap(), "c");
        assert_eq!(String::from_utf8(vec![find_char(&seed, 61)]).unwrap(), "e");
        assert_eq!(String::from_utf8(vec![find_char(&seed, 62)]).unwrap(), "a");
        assert_eq!(String::from_utf8(vec![find_char(&seed, 63)]).unwrap(), "c");
    }
}
