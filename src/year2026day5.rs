use std::collections::HashSet;

use regex::Regex;
#[derive(Clone)]
enum Instruction {
    Number(u8),
    Multiply(u8),
    Divide(u8),
    Replace { from: String, to: String },
    Oct,
    Bksp,
}

impl Instruction {
    fn parse(instruction: &str) -> Instruction {
        match instruction {
            "[oct]" => return Instruction::Oct,
            "[bksp]" => return Instruction::Bksp,
            _ => {}
        };

        let instruction = instruction
            .strip_prefix("[")
            .unwrap()
            .strip_suffix("]")
            .unwrap();

        if instruction.starts_with("*") {
            return Instruction::Multiply(
                instruction
                    .strip_prefix("*")
                    .unwrap()
                    .parse::<u8>()
                    .unwrap(),
            );
        }

        if instruction.starts_with("/") {
            return Instruction::Divide(
                instruction
                    .strip_prefix("/")
                    .unwrap()
                    .parse::<u8>()
                    .unwrap(),
            );
        }

        let replace_pattern = Regex::new(r"([0-9]+)->([0-9]+)").unwrap();
        if let Some(captures) = replace_pattern.captures(instruction) {
            return Instruction::Replace {
                from: captures.get(1).unwrap().as_str().to_string(),
                to: captures.get(2).unwrap().as_str().to_string(),
            };
        }

        Instruction::Number(instruction.parse::<u8>().unwrap())
    }
}

fn apply(current: &str, instruction: &Instruction) -> String {
    let new_value = match instruction {
        Instruction::Number(num) => {
            if current == "0" {
                format!("{}", num)
            } else {
                format!("{}{}", current, num)
            }
        }
        Instruction::Multiply(value) => {
            format!("{}", current.parse::<u64>().unwrap() * *value as u64)
        }
        Instruction::Divide(value) => {
            format!("{}", current.parse::<u64>().unwrap() / *value as u64)
        }
        Instruction::Replace { from, to } => {
            format!("{}", current.replace(from, to))
        }
        Instruction::Oct => format!("{:#o}", current.parse::<u64>().unwrap())
            .strip_prefix("0o")
            .unwrap()
            .to_string(),
        Instruction::Bksp => {
            if current.len() <= 1 {
                "0".to_string()
            } else {
                format!("{}", &current[0..(current.len() - 1)])
            }
        }
    };
    if new_value.len() > 4 {
        current.to_string()
    } else {
        new_value
    }
}

pub fn part1(data: &str) -> String {
    let buttons = data
        .split_whitespace()
        .filter(|e| !e.is_empty())
        .map(|i| Instruction::parse(i))
        .collect::<Vec<_>>();
    let mut results = HashSet::new();
    for first in 0..buttons.len() {
        results.insert(apply("0", &buttons[first]));
        for second in 0..buttons.len() {
            results.insert(apply(
                apply("0", &buttons[first]).as_str(),
                &buttons[second],
            ));
            for third in 0..buttons.len() {
                results.insert(apply(
                    apply(apply("0", &buttons[first]).as_str(), &buttons[second]).as_str(),
                    &buttons[third],
                ));
            }
        }
    }

    format!(
        "{}",
        results
            .iter()
            .map(|v| v.parse::<u64>().unwrap())
            .sum::<u64>()
    )
}

pub fn part2(data: &str) -> String {
    let buttons = data
        .split_whitespace()
        .filter(|e| !e.is_empty())
        .map(|i| Instruction::parse(i))
        .collect::<Vec<_>>();
    let mut results = HashSet::new();
    let mut search_queue = vec!["0".to_string()];
    while let Some(value) = search_queue.pop() {
        for button in buttons.iter() {
            let new_value = apply(&value, button);
            if new_value != value && !results.contains(&new_value) {
                search_queue.push(new_value);
            }
            results.insert(value.clone());
        }
    }

    format!(
        "{}",
        results
            .iter()
            .map(|v| v.parse::<u64>().unwrap())
            .sum::<u64>()
    )
}

#[cfg(test)]
mod test {
    use super::*;
    const TEST_DATA: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_apply() {
        assert_eq!("9", apply("0", &Instruction::Number(9)));
        assert_eq!("99", apply("9", &Instruction::Number(9)));
        assert_eq!("39", apply("3", &Instruction::Number(9)));
        assert_eq!("1353", apply("123", &Instruction::Multiply(11)));
        assert_eq!("16", apply("118", &Instruction::Divide(7)));
        assert_eq!("2", apply("16", &Instruction::parse("[/7]")));
        assert_eq!(
            "808",
            apply(
                "101",
                &Instruction::Replace {
                    from: "1".to_string(),
                    to: "8".to_string()
                }
            )
        );
        assert_eq!("173", apply("123", &Instruction::Oct));
        assert_eq!("255", apply("173", &Instruction::Oct));
        assert_eq!("2", apply("26", &Instruction::Bksp));
        assert_eq!("0", apply("2", &Instruction::Bksp));
        assert_eq!("9", apply("0", &Instruction::parse("[9]")));
        assert_eq!("808", apply("101", &Instruction::parse("[1->8]")));
        assert_eq!("8192", apply("4096", &Instruction::parse("[*2]")));
        assert_eq!("8192", apply("8192", &Instruction::parse("[*2]")));
    }
    #[test]
    fn example_part1() {
        assert_eq!("4268", part1(TEST_DATA));
    }
    #[test]
    fn example_part2() {
        assert_eq!("35332647", part2(TEST_DATA));
    }
}
