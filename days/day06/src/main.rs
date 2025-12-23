use aoc2025::AdventOfCode;

const DAY: AdventOfCode = AdventOfCode::new(6, 2025);

#[derive(Clone, Debug)]
enum Op {
    Add,
    Mul,
    // Div,
    // Sub,
}

impl Op {
    fn from_str(s: &str) -> Self {
        match s {
            "+" => Op::Add,
            "*" => Op::Mul,
            // "/" => Op::Div,
            // "-" => Op::Sub,
            _ => panic!("Unknown operation"),
        }
    }

    fn try_from_str(s: &str) -> Result<Self, ()> {
        match s {
            "+" => Ok(Op::Add),
            "*" => Ok(Op::Mul),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Debug)]
struct Problem {
    ops: Vec<usize>,
    op: Op,
}

impl Problem {
    fn solve(&self) -> usize {
        match self.op {
            Op::Add => self.ops.iter().sum(),
            Op::Mul => self.ops.iter().product(),
        }
    }
}

fn part_1(problems: Vec<Problem>) -> usize {
    problems.iter().map(|p| p.solve()).sum()
}

fn part_2(problems: Vec<Problem>) -> usize {
    problems.iter().map(|p| p.solve()).sum()
}

fn decode(input: &str) -> Vec<Problem> {
    let grid: Vec<Vec<String>> = input
        .lines()
        .map(|line| line.split_whitespace().map(|s| s.to_string()).collect())
        .collect();

    let mut problems = Vec::new();

    for col in 0..grid[0].len() {
        let mut ops = Vec::new();

        for row in 0..(grid.len() - 1) {
            ops.push(grid[row][col].parse::<usize>().unwrap());
        }

        let op = Op::from_str(&grid[grid.len() - 1][col]);

        problems.push(Problem { ops, op });
    }

    problems
}

fn decode_part_2(input: &str) -> Vec<Problem> {
    let mut lines: Vec<&str> = input.lines().collect();

    let last = lines.pop().unwrap();

    let grid: Vec<Vec<Option<usize>>> = lines
        .into_iter()
        .map(|line| {
            line.chars()
                .map(|c| c.to_digit(10).map(|d| d as usize))
                .collect()
        })
        .collect();

    let operators: Vec<Option<Op>> = last
        .chars()
        .map(|c| Op::try_from_str(&c.to_string()).ok())
        .collect();

    let mut current_problem: Option<Problem> = None;
    let mut new_problems: Vec<Problem> = vec![];

    for (col, operator) in operators.iter().enumerate() {
        if let Some(op) = operator {
            if let Some(problem) = current_problem {
                new_problems.push(problem);
            }

            current_problem = Some(Problem {
                ops: vec![],
                op: op.clone(),
            });
        }

        let mut value_opt: Option<usize> = None;
        for row in &grid {
            if let Some(d) = row[col] {
                value_opt = Some(value_opt.unwrap_or(0) * 10 + d);
            }
        }

        if let Some(v) = value_opt {
            current_problem.as_mut().unwrap().ops.push(v);
        }
    }

    if let Some(problem) = current_problem {
        new_problems.push(problem);
    }

    new_problems
}

fn main() {
    let input = include_str!("../../../inputs/real/day06/part1.txt");

    DAY.run(1, input, decode, part_1);
    DAY.run(2, input, decode_part_2, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = include_str!("../../../inputs/test/day06/part1.txt");
    const PART2_INPUT: &str = PART1_INPUT;

    #[test]
    fn test_part_1() {
        let result = DAY.run(1, PART1_INPUT, decode, part_1);

        assert_eq!(result, 4277556);
    }

    #[test]
    fn test_part_2() {
        let result = DAY.run(2, PART2_INPUT, decode_part_2, part_2);

        assert_eq!(result, 3263827);
    }
}
