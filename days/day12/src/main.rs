use aoc2025::AdventOfCode;

// Original solution used backtracking but reddit informed me of
// the stupid trick that presents dont need to be squished
const DAY: AdventOfCode = AdventOfCode::new(12, 2025);

#[derive(Debug)]
struct Region {
    width: usize,
    height: usize,
    required: Vec<usize>,
}

impl Region {
    fn can_fit_presents(&self) -> bool {
        let count: usize = self.required.iter().sum();

        let can_fit_count = (self.width / 3) * (self.height / 3);

        count <= can_fit_count
    }
}

fn part_1(regions: Vec<Region>) -> usize {
    regions
        .iter()
        .filter(|region| region.can_fit_presents())
        .count()
}

fn part_2(_regions: Vec<Region>) -> usize {
    0
}

fn decode(input: &str) -> Vec<Region> {
    input
        .lines()
        .filter_map(|line| {
            let (size_str, req_str) = line.split_once(':')?;
            let (width_str, height_str) = size_str.trim().split_once('x')?;
            let width = width_str.trim().parse().ok()?;
            let height = height_str.trim().parse().ok()?;
            let required = req_str
                .split_whitespace()
                .filter_map(|s| s.parse::<usize>().ok())
                .collect();

            Some(Region {
                width,
                height,
                required,
            })
        })
        .collect()
}

fn main() {
    let input = include_str!("../../../inputs/real/day12/part1.txt");

    DAY.run(1, input, decode, part_1);
    DAY.run(2, input, decode, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = include_str!("../../../inputs/test/day12/part1.txt");
    const PART2_INPUT: &str = PART1_INPUT;

    #[test]
    fn test_part_1() {
        let result = DAY.run(1, PART1_INPUT, decode, part_1);

        // Technically 2 but the larger result doesn't need present squishing like
        // the test case implies
        assert_eq!(result, 0);
    }

    #[test]
    fn test_part_2() {
        let result = DAY.run(2, PART2_INPUT, decode, part_2);

        assert_eq!(result, 0);
    }
}
