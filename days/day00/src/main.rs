use aoc2025::AdventOfCode;

const DAY: AdventOfCode = AdventOfCode::new(2, 2025);

fn part_1(_input: &str) -> u32 {
    0
}

fn part_2(_input: &str) -> u32 {
    0
}

fn decode(input: &str) -> &str {
    input
}

fn main() {
    // let input = include_str!("../../../inputs/real/day00/part1.txt");
    let input = "";

    DAY.run(1, input, decode, part_1);
    DAY.run(2, input, decode, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    // const PART1_INPUT: &str = include_str!("../../../inputs/test/day00/part1.txt");
    const PART1_INPUT: &str = "";
    // const PART2_INPUT: &str = include_str!("../../../inputs/test/day00/part2.txt");
    const PART2_INPUT: &str = "";

    #[test]
    fn test_part_1() {
        let result = DAY.run(1, PART1_INPUT, decode, part_1);

        assert_eq!(result, 0);
    }

    #[test]
    fn test_part_2() {
        let result = DAY.run(2, PART2_INPUT, decode, part_2);

        assert_eq!(result, 0);
    }
}
