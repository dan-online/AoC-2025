use std::{collections::HashMap, str::FromStr};

use aoc2025::AdventOfCode;

const DAY: AdventOfCode = AdventOfCode::new(7, 2025);

#[derive(Clone)]
struct Manifold(Vec<Vec<Cell>>);

impl Manifold {
    fn get(&self, row: usize, col: usize) -> Option<&Cell> {
        self.0.get(row).and_then(|r| r.get(col))
    }

    fn set(&mut self, row: usize, col: usize, cell: Cell) {
        if let Some(r) = self.0.get_mut(row) {
            if let Some(c) = r.get_mut(col) {
                *c = cell;
            }
        }
    }

    fn start_pos(&self) -> Option<(usize, usize)> {
        for (col, cell) in self.0[0].iter().enumerate() {
            if *cell == Cell::Start {
                return Some((0, col));
            }
        }

        None
    }

    fn _print(&self) {
        for row in &self.0 {
            for cell in row {
                let c = match cell {
                    Cell::Start => 'S',
                    Cell::Empty => '.',
                    Cell::Splitter => '^',
                    Cell::Beam => '|',
                };
                print!("{}", c);
            }
            println!();
        }
    }
}

impl From<&str> for Manifold {
    fn from(s: &str) -> Self {
        let grid = s
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| Cell::from_str(&c.to_string()).unwrap())
                    .collect()
            })
            .collect();

        Manifold(grid)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cell {
    Start,
    Empty,
    Splitter,
    Beam,
}

impl FromStr for Cell {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "S" => Ok(Cell::Start),
            "." => Ok(Cell::Empty),
            "^" => Ok(Cell::Splitter),
            "|" => Ok(Cell::Beam),
            _ => panic!("Unknown cell type: {}", s),
        }
    }
}

fn part_1(mut input: Manifold) -> usize {
    let mut splits = 0;

    for row in 0..input.0.len() {
        for cell in 0..input.0[row].len() {
            match input.get(row, cell).copied() {
                Some(Cell::Splitter) => {}
                Some(Cell::Beam | Cell::Start) => match input.get(row + 1, cell).copied() {
                    Some(Cell::Empty) => {
                        input.set(row + 1, cell, Cell::Beam);
                    }
                    Some(Cell::Splitter) => {
                        input.set(row + 1, cell - 1, Cell::Beam);
                        input.set(row + 1, cell + 1, Cell::Beam);
                        splits += 1;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    splits
}

fn part_2(input: Manifold) -> u64 {
    let start = input.start_pos().unwrap();

    let mut dp: HashMap<(usize, usize), u64> = HashMap::new();

    let reachable = find_reachable_positions(&input, start);

    let max_row = input.0.len();

    for row in (0..max_row).rev() {
        for col in 0..input.0.get(row).map(|r| r.len()).unwrap_or(0) {
            let pos = (row, col);

            if !reachable.contains(&pos) {
                continue;
            }

            let count = if let Some(next_cell) = input.get(row + 1, col) {
                match next_cell {
                    Cell::Empty => {
                        // Continue straight - inherit count from next position
                        *dp.get(&(row + 1, col)).unwrap_or(&1)
                    }
                    Cell::Splitter => {
                        // Split - sum counts from both branches
                        let mut total = 0;

                        if col > 0 {
                            total += *dp.get(&(row + 1, col - 1)).unwrap_or(&1);
                        }

                        total += *dp.get(&(row + 1, col + 1)).unwrap_or(&1);

                        total
                    }
                    _ => 1,
                }
            } else {
                1
            };

            dp.insert(pos, count);
        }
    }

    let result = *dp.get(&start).unwrap_or(&0);

    result
}

fn find_reachable_positions(
    manifold: &Manifold,
    start: (usize, usize),
) -> std::collections::HashSet<(usize, usize)> {
    let mut reachable = std::collections::HashSet::new();
    let mut stack = vec![start];

    while let Some(pos) = stack.pop() {
        if !reachable.insert(pos) {
            continue;
        }

        let (row, col) = pos;

        if let Some(next_cell) = manifold.get(row + 1, col) {
            match next_cell {
                Cell::Empty => {
                    stack.push((row + 1, col));
                }
                Cell::Splitter => {
                    if col > 0 {
                        stack.push((row + 1, col - 1));
                    }
                    stack.push((row + 1, col + 1));
                }
                _ => {}
            }
        }
    }

    reachable
}

fn decode(input: &str) -> Manifold {
    Manifold::from(input)
}

fn main() {
    let input = include_str!("../../../inputs/real/day07/part1.txt");

    DAY.run(1, input, decode, part_1);
    DAY.run(2, input, decode, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = include_str!("../../../inputs/test/day07/part1.txt");
    const PART2_INPUT: &str = PART1_INPUT;

    #[test]
    fn test_part_1() {
        let result = DAY.run(1, PART1_INPUT, decode, part_1);

        assert_eq!(result, 21);
    }

    #[test]
    fn test_part_2() {
        let result = DAY.run(2, PART2_INPUT, decode, part_2);

        assert_eq!(result, 40);
    }
}
