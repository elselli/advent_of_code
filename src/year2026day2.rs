const WAYPOINTS: &str = "roygbv";

pub fn part1(data: &str) -> String {
    let mut count = 0;
    let mut waypoint_iterator = WAYPOINTS.chars().cycle().skip(1);
    for instruction in data.chars() {
        if instruction.is_whitespace() {
            continue;
        }
        loop {
            let Some(pos) = waypoint_iterator.next() else {
                panic!("A cycled iterator cannot reach the end!");
            };
            count += 1;
            if pos == instruction {
                break;
            }
        }
    }
    format!("{}", count)
}

pub fn get_instruction_score(instruction: char, current_pos: char) -> usize {
    let waypoint_iterator = WAYPOINTS.chars().cycle().skip(1);
    // let waypoint_iterator = waypoint_iterator.skip_while(|pos| *pos == current_pos);
    // let count = waypoint_iterator
    //     .take_while(|pos| *pos == instruction)
    //     .count();
    // loop {
    //     let Some(pos) = waypoint_iterator.next() else {
    //         panic!("A cycled iterator cannot reach the end!");
    //     };
    //     if pos == current_pos {
    //         break;
    //     }
    // }
    let mut count = 0;
    let mut waypoint_iterator = waypoint_iterator.skip_while(|pos| *pos == current_pos);
    loop {
        let Some(pos) = waypoint_iterator.next() else {
            panic!("A cycled iterator cannot reach the end!");
        };
        count += 1;
        if pos == instruction {
            break;
        }
    }
    count
}

pub fn part2(data: &str) -> String {
    let mut count = 0;
    let mut program = data
        .chars()
        .filter(|instruction| !instruction.is_whitespace())
        .collect::<Vec<_>>();
    program.sort_by_cached_key(|instruction| {
        get_instruction_score(*instruction, WAYPOINTS.chars().next().unwrap())
    });
    let mut waypoint_iterator = WAYPOINTS.chars().cycle().skip(1);
    let mut run_instructions = Vec::new();

    while let Some(instruction) = program.pop() {
        run_instructions.push(instruction);
        loop {
            let Some(pos) = waypoint_iterator.next() else {
                panic!("A cycled iterator cannot reach the end!");
            };
            count += 1;
            if pos == instruction {
                break;
            }
        }
        program.sort_by_cached_key(|instruction| {
            get_instruction_score(*instruction, WAYPOINTS.chars().next().unwrap())
        });
    }
    println!("{}", run_instructions.into_iter().collect::<String>());
    format!("{}", count)
}

#[cfg(test)]
mod test {
    use super::*;
    const TEST_DATA_1: &str = "obbvb";
    const TEST_DATA_2: &str = "roygbv";
    const TEST_DATA_3: &str = "vbgyor";
    const TEST_DATA_4: &str = "vvvvvv";
    #[test]
    fn example_part1() {
        assert_eq!("16", part1(TEST_DATA_1));
        assert_eq!("11", part1(TEST_DATA_2));
        assert_eq!("30", part1(TEST_DATA_3));
        assert_eq!("35", part1(TEST_DATA_4));
    }
    #[test]
    fn example_part2() {
        assert_eq!("32", part2("rybryb"));
        assert_eq!("33", part2("vrvbvg"));
        assert_eq!("55", part2("groovyyoyo"));
        assert_eq!("103", part2("roygbvroygbvroygbv"));
    }
}
