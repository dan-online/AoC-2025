use aoc2025::AdventOfCode;

const DAY: AdventOfCode = AdventOfCode::new(1, 2025);

struct Dial {
    position: usize,
    count_land_zeroes: usize,
    count_passed_zeroes: usize,
}

impl Default for Dial {
    fn default() -> Self {
        Self {
            position: 50,
            count_land_zeroes: 0,
            count_passed_zeroes: 0,
        }
    }
}

impl Dial {
    fn turn(&mut self, instruction: &Instruction) {
        let Instruction { direction, degrees } = instruction;

        let initial_position = self.position;

        let first = match direction {
            Direction::R => {
                if initial_position == 0 {
                    100
                } else {
                    100 - initial_position
                }
            }
            Direction::L => {
                if initial_position == 0 {
                    100
                } else {
                    initial_position
                }
            }
        };

        let passed = if *degrees < first {
            0
        } else {
            1 + (degrees - first) / 100
        };

        self.count_passed_zeroes += passed;

        self.position = match direction {
            Direction::R => (initial_position + (degrees % 100)) % 100,
            Direction::L => (initial_position + 100 - (degrees % 100)) % 100,
        };

        if self.position == 0 {
            self.count_land_zeroes += 1;
        }
    }

    fn apply_instructions(&mut self, instructions: &[Instruction]) {
        for instruction in instructions {
            self.turn(&instruction);
        }
    }
}

struct Instruction {
    direction: Direction,
    degrees: usize,
}

impl std::str::FromStr for Direction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.chars().next() {
            Some('R') => Ok(Direction::R),
            Some('L') => Ok(Direction::L),
            _ => Err(format!("invalid direction: {}", s)),
        }
    }
}

impl std::str::FromStr for Instruction {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err("empty instruction".into());
        }

        let (dir, rest) = s.split_at(1);
        let direction = dir.parse::<Direction>()?;
        let degrees = rest.trim().parse::<usize>().map_err(|e| e.to_string())?;

        Ok(Self { direction, degrees })
    }
}

impl Instruction {
    fn from_input(s: &str) -> Vec<Self> {
        s.lines()
            .filter(|l| !l.trim().is_empty())
            .map(|line| line.parse().unwrap())
            .collect()
    }
}

enum Direction {
    R,
    L,
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = include_str!("../../../inputs/test/day01/part1.txt");

    #[test]
    fn test_part_1() {
        let instructions = Instruction::from_input(PART1_INPUT);
        let result = part_1(instructions);

        assert_eq!(result, 3);
    }

    #[test]
    fn test_part_2() {
        let instructions = Instruction::from_input(PART1_INPUT);
        let result = part_2(instructions);

        assert_eq!(result, 6);
    }
}

fn part_1(instructions: Vec<Instruction>) -> usize {
    let mut dial = Dial::default();

    dial.apply_instructions(&instructions);
    dial.count_land_zeroes
}

fn part_2(instructions: Vec<Instruction>) -> usize {
    let mut dial = Dial::default();
    dial.apply_instructions(&instructions);
    dial.count_passed_zeroes
}

fn main() {
    let input = include_str!("../../../inputs/real/day01/part1.txt");
    DAY.run(1, input, |i| Instruction::from_input(i), part_1);
    DAY.run(2, input, |i| Instruction::from_input(i), part_2);
}
