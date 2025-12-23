use std::ops::RangeInclusive;

use aoc2025::AdventOfCode;

const DAY: AdventOfCode = AdventOfCode::new(5, 2025);

struct Inventory {
    ranges: Vec<RangeInclusive<usize>>,
    items: Vec<usize>,
}

impl Inventory {
    fn from(input: &str) -> Self {
        let mut sections = input.split("\n\n");
        let ranges_section = sections.next().unwrap();
        let items_section = sections.next().unwrap();

        let ranges = ranges_section
            .lines()
            .map(|line| {
                let (start, end) = line.split_once('-').unwrap();
                start.parse().unwrap()..=end.parse().unwrap()
            })
            .collect();

        let items = items_section
            .lines()
            .map(|line| line.parse().unwrap())
            .collect();

        Self { ranges, items }
    }

    fn count_fresh(&self) -> usize {
        let mut count = 0;

        for &item in &self.items {
            if self.ranges.iter().any(|range| range.contains(&item)) {
                count += 1;
            }
        }

        count
    }

    fn count_max_fresh(&self) -> usize {
        let mut ranges_sorted = self.ranges.clone();

        ranges_sorted.sort_by_key(|r| *r.start());

        let mut covered_count = 0usize;
        let mut current_start = *ranges_sorted[0].start();
        let mut current_end = *ranges_sorted[0].end();

        for range in &ranges_sorted[1..] {
            let start = *range.start();
            let end = *range.end();

            if start > current_end + 1 {
                // disjoint range -> add current and start a new one
                covered_count += current_end - current_start + 1;
                current_start = start;
                current_end = end;
            } else {
                // overlapping or contiguous -> extend current end if needed
                if end > current_end {
                    current_end = end;
                }
            }
        }

        covered_count + (current_end - current_start + 1)
    }
}

fn part_1(input: Inventory) -> usize {
    input.count_fresh()
}

fn part_2(input: Inventory) -> usize {
    input.count_max_fresh()
}

fn decode(input: &str) -> Inventory {
    Inventory::from(input)
}

fn main() {
    let input = include_str!("../../../inputs/real/day05/part1.txt");

    DAY.run(1, input, decode, part_1);
    DAY.run(2, input, decode, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = include_str!("../../../inputs/test/day05/part1.txt");
    const PART2_INPUT: &str = PART1_INPUT;
    // const PART1_INPUT: &str = "";
    // const PART2_INPUT: &str = include_str!("../../../inputs/test/day00/part2.txt");
    // const PART2_INPUT: &str = "";

    #[test]
    fn test_part_1() {
        let result = DAY.run(1, PART1_INPUT, decode, part_1);

        assert_eq!(result, 3);
    }

    #[test]
    fn test_part_2() {
        let result = DAY.run(2, PART2_INPUT, decode, part_2);

        assert_eq!(result, 14);
    }
}
