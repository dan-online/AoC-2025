use aoc2025::AdventOfCode;

const DAY: AdventOfCode = AdventOfCode::new(2, 2025);

struct Counter {
    pub count_twice: u64,
}

impl Counter {
    fn apply_range_part_1(&mut self, range: &Range) {
        for i in range.start..=range.end {
            let str_value = i.to_string();

            let len = str_value.len();
            let (first_half, second_half) = str_value.split_at(len / 2);

            if first_half == second_half {
                self.count_twice += i;
                continue;
            }
        }
    }
    fn apply_range_part_2(&mut self, range: &Range) {
        for i in range.start..=range.end {
            let str_value = i.to_string();

            for sub_length in 1..=(str_value.len() / 2) {
                if str_value.len() % sub_length != 0 {
                    continue;
                }

                let pattern = &str_value[0..sub_length];
                let mut constructed = String::new();
                let repeat_count = str_value.len() / sub_length;

                for _ in 0..repeat_count {
                    constructed.push_str(pattern);
                }

                if constructed == str_value {
                    self.count_twice += i;
                    break;
                }
            }
        }
    }
}

struct Range {
    start: u64,
    end: u64,
}

impl Range {
    fn decode(input: &str) -> Self {
        let (start, end) = input.split_once('-').unwrap();

        Self {
            start: start.parse().unwrap(),
            end: end.parse().unwrap(),
        }
    }
}

fn decode(input: &str) -> Vec<Range> {
    input
        .trim()
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Range::decode)
        .collect()
}

fn part_1(ranges: Vec<Range>) -> u64 {
    let mut counter = Counter { count_twice: 0 };

    for range in &ranges {
        counter.apply_range_part_1(range);
    }

    counter.count_twice
}

fn part_2(ranges: Vec<Range>) -> u64 {
    let mut counter = Counter { count_twice: 0 };

    for range in &ranges {
        counter.apply_range_part_2(range);
    }

    counter.count_twice
}

fn main() {
    let input = include_str!("../../../inputs/real/day02/part1.txt");

    DAY.run(1, input, decode, part_1);
    DAY.run(2, input, decode, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = include_str!("../../../inputs/test/day02/part1.txt");
    const PART2_INPUT: &str = PART1_INPUT;

    #[test]
    fn test_part_1() {
        let result = part_1(decode(PART1_INPUT));

        assert_eq!(result, 1227775554);
    }

    #[test]
    fn test_part_2() {
        let result = part_2(decode(PART2_INPUT));

        assert_eq!(result, 4174379265);
    }
}
