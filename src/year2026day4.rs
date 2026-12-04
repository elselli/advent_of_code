use itertools::Itertools;

fn find_instruction(barcode: &str) -> usize {
    for i in 1..barcode.len() {
        let mut instruction = vec!['?'; i];
        if barcode.chars().chunks(i).into_iter().all(|chunk| {
            for (a, b) in chunk.zip(instruction.iter_mut()) {
                if a != '?' {
                    if *b == '?' {
                        *b = a;
                    } else if *b != a {
                        return false;
                    }
                }
            }
            true
        }) {
            return i;
        }
    }
    barcode.len()
}

pub fn part1(data: &str) -> String {
    let rows = data
        .split("\n")
        .filter(|e| !e.is_empty())
        .map(|e| e.trim())
        .collect::<Vec<_>>();
    let count = rows
        .into_iter()
        .map(|row| find_instruction(row))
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
