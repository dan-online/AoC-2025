use aoc2025::AdventOfCode;

const DAY: AdventOfCode = AdventOfCode::new(3, 2025);

#[derive(Clone)]
struct Battery(u8);

struct Bank {
    batteries: Vec<Battery>,
}

impl Bank {
    fn slice_to_num(slice: &[Battery]) -> u64 {
        slice
            .iter()
            .map(|b| b.0.to_string())
            .collect::<String>()
            .parse::<u64>()
            .unwrap()
    }

    fn _largest_2(&self) -> u8 {
        let mut largest = 0;

        for i in 0..self.batteries.len() {
            for j in (i + 1)..self.batteries.len() {
                let sum = Bank::slice_to_num(&self.batteries[i..=j]) as u8;

                if sum > largest {
                    largest = sum;
                }
            }
        }

        largest
    }

    // fn _largest_n(&self, n: u32) -> u64 {
    //     let mut largest = 0;

    //     for combination in self.batteries.iter().combinations(n as usize) {
    //         let sum =
    //             Bank::slice_to_num(&combination.iter().map(|b| (*b).clone()).collect::<Vec<_>>());

    //         if sum > largest {
    //             largest = sum;
    //         }
    //     }

    //     largest
    // }

    fn largest_n(&self, n: u32) -> u64 {
        if n == 0 {
            return 0;
        }

        let mut i = 0;
        let mut j = n as usize;

        let mut largest_i = 0;
        let mut largest = 0;

        while j <= self.batteries.len() {
            let slice = &self.batteries[i..j];
            let new_largest = largest.max(Bank::slice_to_num(slice));

            if new_largest > largest
                && (new_largest / 10u64.pow(n - 1)) > (largest / 10u64.pow(n - 1))
            {
                largest = new_largest;
                largest_i = i;
            }

            i += 1;
            j += 1;
        }

        let most_left_val = (largest / 10u64.pow(n - 1)) * 10u64.pow(n - 1);
        let new_bank = Bank {
            batteries: self.batteries[(largest_i + 1)..].to_vec(),
        };

        largest = largest.max(most_left_val + new_bank.largest_n(n - 1));

        largest
    }
}

fn decode(input: &str) -> Vec<Bank> {
    input
        .lines()
        .map(|line| Bank {
            batteries: line
                .chars()
                .map(|c| Battery(c.to_digit(10).unwrap() as u8))
                .collect(),
        })
        .collect()
}

fn part_1(banks: Vec<Bank>) -> u64 {
    banks.iter().map(|bank| bank.largest_n(2)).sum()
}

fn part_2(banks: Vec<Bank>) -> u64 {
    banks.iter().map(|bank| bank.largest_n(12)).sum()
}

fn main() {
    let input = include_str!("../../../inputs/real/day03/part1.txt");

    DAY.run(1, input, decode, part_1);
    DAY.run(2, input, decode, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = include_str!("../../../inputs/test/day03/part1.txt");
    const PART2_INPUT: &str = PART1_INPUT;

    #[test]
    fn test_part_1() {
        let result = part_1(decode(PART1_INPUT));

        assert_eq!(result, 357);
    }

    #[test]
    fn test_part_2() {
        let result = part_2(decode(PART2_INPUT));

        assert_eq!(result, 3121910778619);
    }
}
