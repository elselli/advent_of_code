use std::collections::HashSet;

use itertools::Itertools;

fn find_pairs(row: &str) -> HashSet<[usize; 2]> {
    row.char_indices()
        .filter(|(_, c)| *c == '#')
        .map(|(index, _)| index)
        .array_combinations::<2>()
        .collect::<HashSet<_>>()
}

pub fn part1(data: &str) -> String {
    let rows = data
        .split("\n")
        .filter(|e| !e.is_empty())
        .map(|row| find_pairs(row))
        .collect::<Vec<_>>();
    println!("rows.len(): {}", rows.len());
    let mut count = 0;
    for (i, pairs) in rows.iter().enumerate() {
        for pair in pairs {
            let size = pair[1] - pair[0];
            println!("i: {}, size: {}", i, size);
            if i + size >= rows.len() {
                continue;
            }
            if rows[i + size].contains(pair) {
                count += 1;
            }
        }
        // count += rows
        //     .iter()
        //     .enumerate()
        //     .filter(|(j, _)| *j != i)
        //     .map(|(j, b)| {
        //         a.iter()
        //             .filter(|&e| b.contains(e) && j > i && e[1] - e[0] == (j - i))
        //             .count()
        //     })
        //     .sum::<usize>()
        // .map(|row| pairs.into_iter().any())
        // .c
    }
    format!("{}", count)
}

pub fn part2(_data: &str) -> String {
    "".to_string()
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
    #[test]
    fn example_part1() {
        assert_eq!(
            vec![[0, 2], [0, 4], [2, 4]].iter().sorted().collect_vec(),
            find_pairs("# # #").iter().sorted().collect_vec()
        );
        assert_eq!("1", part1(TEST_DATA1));
        assert_eq!("5", part1(TEST_DATA2));
        assert_eq!("30", part1(TEST_DATA3));
    }
    #[test]
    fn example_part2() {
        assert_eq!("", part2(TEST_DATA1));
    }
}
