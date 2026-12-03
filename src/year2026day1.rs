use itertools::Itertools;

pub fn part1(data: &str) -> String {
    let rows = data
        .split_whitespace()
        .filter(|e| !e.is_empty())
        .collect::<Vec<_>>();
    let mut numbers = rows
        .into_iter()
        .map(|row| row.parse::<i32>().unwrap())
        .collect::<Vec<_>>();
    numbers.sort();
    let mut number_counts = numbers.into_iter().counts().into_iter().collect::<Vec<_>>();
    number_counts.sort_by_key(|(_, count)| *count);
    number_counts.reverse();
    println!("number_counts: {:?}", number_counts);
    format!(
        "{}",
        number_counts[0..3]
            .into_iter()
            .map(|(number, _)| number)
            .fold(1, |a, b| a * b)
    )
}

pub fn part2(data: &str) -> String {
    let rows = data
        .split_whitespace()
        .filter(|e| !e.is_empty())
        .collect::<Vec<_>>();
    let mut numbers = rows
        .into_iter()
        .map(|row| row.parse::<i32>().unwrap())
        .collect::<Vec<_>>();
    numbers.sort();
    let mut number_counts = numbers.into_iter().counts().into_iter().collect::<Vec<_>>();
    number_counts.sort_by_key(|(_, count)| *count);
    println!("number_counts: {:?}", number_counts);
    format!(
        "{}",
        number_counts[0..3]
            .into_iter()
            .map(|(number, _)| number)
            .fold(1, |a, b| a * b)
    )
}

#[cfg(test)]
mod test {
    use super::*;
    const TEST_DATA: &str = "57 57 55 57 76 78 57 45 43 78 43 76 43 78 57 45 57 76 43 43 76";
    #[test]
    fn example_part1() {
        assert_eq!("186276", part1(TEST_DATA));
    }
    #[test]
    fn example_part2() {
        assert_eq!("193050", part2(TEST_DATA));
    }
}
