pub fn part1(data: &str) -> String {
    let rows = data
        .split_whitespace()
        .filter(|e| !e.is_empty())
        .collect::<Vec<_>>();
    let mut value: i16 = 50;
    let mut count: u64 = 0;
    for row in rows {
        let letter = &row[0..1];
        let number = row.strip_prefix(letter).unwrap().parse::<i16>().unwrap();
        value = match letter {
            "L" => value - number,
            "R" => value + number,
            _ => panic!("Unexpected letter!!!!"),
        } % 100;
        if value == 0 {
            count += 1;
        }
    }
    format!("{}", count)
}

pub fn part2(data: &str) -> String {
    let rows = data
        .split_whitespace()
        .filter(|e| !e.is_empty())
        .collect::<Vec<_>>();
    let mut value: i16 = 50;
    let mut count: u64 = 0;
    for row in rows {
        let letter = &row[0..1];
        let number = row.strip_prefix(letter).unwrap().parse::<i16>().unwrap();
        let mut new_value = match letter {
            "L" => value - number,
            "R" => value + number,
            _ => panic!("Unexpected letter!!!!"),
        };
        if new_value == 0 {
            count += 1;
        }
        if new_value < 0 {
            if value != 0 {
                count += 1;
            }
            new_value += 100;
        }
        if new_value >= 100 {
            count += 1;
            new_value -= 100;
        }
        value = new_value;
    }
    format!("{}", count)
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn example_part1() {
        assert_eq!("3", part1("L68 L30 R48 L5 R60 L55 L1 L99 R14 L82"));
    }
    #[test]
    fn example_part2() {
        assert_eq!("6", part2("L68 L30 R48 L5 R60 L55 L1 L99 R14 L82"));
    }
}
