use itertools::Itertools;

fn check(first: (usize, usize), second: (usize, usize), rows: &[&str]) -> bool {
    if second.0 <= first.0 || second.1 < first.1 {
        return false;
    }
    let dx = second.0 - first.0;
    let dy = second.1 - first.1;
    rows.len() > second.1 + dx
        && first.0 >= dy
        && second.0 >= dy
        && rows[first.1 + dx].chars().nth(first.0 - dy).unwrap() == '#'
        && rows[second.1 + dx].chars().nth(second.0 - dy).unwrap() == '#'
}

pub fn part1(data: &str) -> String {
    let rows = data
        .split("\n")
        .filter(|e| !e.is_empty())
        .collect::<Vec<_>>();
    let mut count = 0;
    for (y, &row) in rows.iter().enumerate() {
        count += row
            .char_indices()
            .filter_map(|(x, c)| if c == '#' { Some(x) } else { None })
            .array_combinations::<2>()
            .filter(|[x1, x2]| check((*x1, y), (*x2, y), rows.as_slice()))
            .count();
    }
    format!("{}", count)
}

pub fn part2(data: &str) -> String {
    let rows = data
        .split("\n")
        .filter(|e| !e.is_empty())
        .collect::<Vec<_>>();
    // let mut count = 0;
    let count = rows
        .iter()
        .cloned()
        .enumerate()
        .flat_map(|(y, row)| {
            println!("y: {}", y);
            row.char_indices()
                .filter_map(|(x, c)| if c == '#' { Some((x, y)) } else { None })
                .collect::<Vec<_>>()
        })
        .array_combinations_with_replacement::<2>()
        .filter(|[a, b]| check(*a, *b, rows.as_slice()))
        .count();
    // for (y, &row) in rows.iter().enumerate() {
    //     count += row
    //         .char_indices()
    //         .filter_map(|(x, c)| if c == '#' { Some(x) } else { None })
    //         .array_combinations::<2>()
    //         .filter(|[x1, x2]| check((*x1, y), (*x2, y), rows.as_slice()))
    //         .count();
    // }
    format!("{}", count)
}

#[cfg(test)]
mod test {
    use super::*;
    const TEST_DATA1: &str = "#...#
.....
.....
.....
#...#";
    const TEST_DATA2: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
    const TEST_DATA3: &str = "#####
#####
#####
#####
#####";
    const TEST_DATA4: &str = ".#...
....#
.....
#....
...#.";
    const TEST_DATA5: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    #[test]
    fn test_check() {
        assert!(check(
            (0, 0),
            (4, 0),
            TEST_DATA1
                .split("\n")
                .filter(|e| !e.is_empty())
                .collect::<Vec<_>>()
                .as_slice()
        ));
        assert!(check(
            (1, 0),
            (4, 1),
            TEST_DATA4
                .split("\n")
                .filter(|e| !e.is_empty())
                .collect::<Vec<_>>()
                .as_slice()
        ));
    }
    #[test]
    fn example_part1() {
        assert_eq!("1", part1(TEST_DATA1));
        assert_eq!("5", part1(TEST_DATA2));
        assert_eq!("30", part1(TEST_DATA3));
    }
    #[test]
    fn example_part2() {
        // assert_eq!("1", part2(TEST_DATA1));
        // assert_eq!("5", part2(TEST_DATA2));
        // assert_eq!("30", part2(TEST_DATA3));
        assert_eq!("1", part2(TEST_DATA4));
        assert_eq!("5", part2(TEST_DATA5));
    }
}
