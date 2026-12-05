use std::collections::HashSet;

use regex::Regex;
#[derive(Clone)]
enum Button {
    Number(u8),
    Multiply(u8),
    Divide(u8),
    Replace { from: String, to: String },
    Oct,
    Bksp,
}

impl Button {
    fn parse(label: &str) -> Button {
        match label {
            "[oct]" => return Button::Oct,
            "[bksp]" => return Button::Bksp,
            _ => {}
        };

        let label = label.strip_prefix("[").unwrap().strip_suffix("]").unwrap();

        if label.starts_with("*") {
            return Button::Multiply(label.strip_prefix("*").unwrap().parse::<u8>().unwrap());
        }

        if label.starts_with("/") {
            return Button::Divide(label.strip_prefix("/").unwrap().parse::<u8>().unwrap());
        }

        let replace_pattern = Regex::new(r"([0-9]+)->([0-9]+)").unwrap();
        if let Some(captures) = replace_pattern.captures(label) {
            return Button::Replace {
                from: captures.get(1).unwrap().as_str().to_string(),
                to: captures.get(2).unwrap().as_str().to_string(),
            };
        }

        Button::Number(label.parse::<u8>().unwrap())
    }
}

fn apply(current: &str, instruction: &Button) -> String {
    let new_value = match instruction {
        Button::Number(num) => {
            if current == "0" {
                format!("{}", num)
            } else {
                format!("{}{}", current, num)
            }
        }
        Button::Multiply(value) => {
            format!("{}", current.parse::<u64>().unwrap() * *value as u64)
        }
        Button::Divide(value) => {
            format!("{}", current.parse::<u64>().unwrap() / *value as u64)
        }
        Button::Replace { from, to } => {
            format!("{}", current.replace(from, to))
        }
        Button::Oct => format!("{:#o}", current.parse::<u64>().unwrap())
            .strip_prefix("0o")
            .unwrap()
            .to_string(),
        Button::Bksp => {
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

fn parse_data(data: &str) -> Vec<Button> {
    data.split_whitespace()
        .filter(|e| !e.is_empty())
        .map(|i| Button::parse(i))
        .collect::<Vec<_>>()
}
pub fn part1(data: &str) -> String {
    let buttons = parse_data(data);
    let mut results = HashSet::new();
    let mut search_queue = vec![("0".to_string(), 0)];
    while let Some((value, depth)) = search_queue.pop() {
        for button in buttons.iter() {
            let new_value = apply(&value, button);
            if depth < 3 {
                search_queue.push((new_value, depth + 1));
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

pub fn part2(data: &str) -> String {
    let buttons = parse_data(data);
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
        assert_eq!("9", apply("0", &Button::Number(9)));
        assert_eq!("99", apply("9", &Button::Number(9)));
        assert_eq!("39", apply("3", &Button::Number(9)));
        assert_eq!("1353", apply("123", &Button::Multiply(11)));
        assert_eq!("16", apply("118", &Button::Divide(7)));
        assert_eq!("2", apply("16", &Button::parse("[/7]")));
        assert_eq!(
            "808",
            apply(
                "101",
                &Button::Replace {
                    from: "1".to_string(),
                    to: "8".to_string()
                }
            )
        );
        assert_eq!("173", apply("123", &Button::Oct));
        assert_eq!("255", apply("173", &Button::Oct));
        assert_eq!("2", apply("26", &Button::Bksp));
        assert_eq!("0", apply("2", &Button::Bksp));
        assert_eq!("9", apply("0", &Button::parse("[9]")));
        assert_eq!("808", apply("101", &Button::parse("[1->8]")));
        assert_eq!("8192", apply("4096", &Button::parse("[*2]")));
        assert_eq!("8192", apply("8192", &Button::parse("[*2]")));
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
