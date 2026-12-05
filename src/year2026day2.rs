fn get_pos(waypoint: char) -> usize {
    match waypoint {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unknown waypoint: {waypoint}"),
    }
}

fn get_distance(instruction: char, current: char) -> usize {
    let instruction_position = get_pos(instruction);
    let current_position = get_pos(current);
    if instruction_position > current_position {
        instruction_position - current_position
    } else {
        6 + instruction_position - current_position
    }
}

pub fn part1(data: &str) -> String {
    let (_, distance) = data
        .chars()
        .filter(|instruction| !instruction.is_whitespace())
        .fold(('r', 0), |(current, distance), instruction| {
            (instruction, distance + get_distance(instruction, current))
        });
    format!("{}", distance)
}

pub fn part2(data: &str) -> String {
    let mut distance = 0;
    let mut program = data
        .chars()
        .filter(|instruction| !instruction.is_whitespace())
        .collect::<Vec<_>>();

    let mut current = 'r';
    program.sort_by_key(|instruction| get_distance(*instruction, current));
    while let Some(instruction) = program.pop() {
        distance += get_distance(instruction, current);
        current = instruction;
        program.sort_by_key(|instruction| get_distance(*instruction, current));
    }
    format!("{}", distance)
}

#[cfg(test)]
mod test {
    use super::*;
    const TEST_DATA_1: &str = "obbvb";
    const TEST_DATA_2: &str = "roygbv";
    const TEST_DATA_3: &str = "vbgyor";
    const TEST_DATA_4: &str = "vvvvvv";
    #[test]
    fn test_get_instruction_score() {
        assert_eq!(6, get_distance('r', 'r'));
        assert_eq!(1, get_distance('o', 'r'));
        assert_eq!(3, get_distance('b', 'o'));
        assert_eq!(6, get_distance('b', 'b'));
        assert_eq!(1, get_distance('v', 'b'));
        assert_eq!(3, get_distance('g', 'r'));
    }
    #[test]
    fn example_part1() {
        assert_eq!("16", part1(TEST_DATA_1));
        assert_eq!("11", part1(TEST_DATA_2));
        assert_eq!("30", part1(TEST_DATA_3));
        assert_eq!("35", part1(TEST_DATA_4));
    }
    #[test]
    fn example_part2() {
        assert_eq!("33", part2("vrvbvg"));
        assert_eq!("55", part2("groovyyoyo"));
        assert_eq!("103", part2("roygbvroygbvroygbv"));
        assert_eq!("32", part2("rybryb"));
    }
}
