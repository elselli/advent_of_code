use itertools::Itertools;

fn merge(barcode1: Option<String>, barcode2: Option<String>) -> Option<String> {
    barcode1?
        .chars()
        .zip(barcode2?.chars())
        .map(|(a, b)| {
            if a == '?' {
                Some(b)
            } else if b == '?' {
                Some(a)
            } else if a == b {
                Some(a)
            } else {
                None
            }
        })
        .collect::<Option<String>>()
}

fn find_instruction(barcode: &str) -> usize {
    for i in 1..barcode.len() {
        if barcode
            .chars()
            .chunks(i)
            .into_iter()
            .map(|e| Some(e.collect::<String>()))
            .reduce(merge)
            .expect("chunks should not return an empty iterator")
            .is_some()
        {
            return i;
        }
    }
    barcode.len()
}

pub fn part1(data: &str) -> String {
    let count = data
        .split("\n")
        .filter(|e| !e.is_empty())
        .map(|row| find_instruction(row.trim()))
        .sum::<usize>();
    format!("{}", count)
}

pub fn part2(data: &str) -> String {
    let data = data
        .split("\n")
        .filter(|e| !e.is_empty())
        .flat_map(|e| e.trim().chars())
        .collect::<String>();
    format!("{}", find_instruction(&data))
}

#[cfg(test)]
mod test {
    use super::*;
    const TEST_DATA: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    const TEST_DATA_PART2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test_merge() {
        assert_eq!(
            Some("r".to_string()),
            merge(Some("r".to_string()), Some("?".to_string()))
        );
        assert_eq!(None, merge(Some("r".to_string()), Some("g".to_string())));
        assert_eq!(
            Some("??".to_string()),
            merge(Some("??".to_string()), Some("??".to_string()))
        );
        assert_eq!(
            Some("r?".to_string()),
            merge(Some("r?".to_string()), Some("??".to_string()))
        );
        assert_eq!(None, merge(None, Some("??".to_string())));
        assert_eq!(None, merge(Some("r?".to_string()), Some("g?".to_string())));
    }
    #[test]
    fn test_find_instruction() {
        assert_eq!(3, find_instruction("rgbrgbrgbr"));
        assert_eq!(2, find_instruction("?rv"));
        assert_eq!(5, find_instruction("o??v???y"));
        assert_eq!(4, find_instruction("??bg?v??"));
        assert_eq!(1, find_instruction("??b?????"));
        assert_eq!(1, find_instruction("???"));
    }
    #[test]
    fn example_part1() {
        assert_eq!("16", part1(TEST_DATA));
    }
    #[test]
    fn example_part2() {
        assert_eq!("16", part2(TEST_DATA_PART2));
    }
}
