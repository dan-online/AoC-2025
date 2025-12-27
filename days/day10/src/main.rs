use aoc2025::AdventOfCode;
const DAY: AdventOfCode = AdventOfCode::new(10, 2025);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct State<D>(Vec<D>);

impl<D> State<D> {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl State<bool> {
    fn switch(&mut self, index: usize) {
        if index < self.0.len() {
            self.0[index] = !self.0[index];
        }
    }
}

// impl<N> State<N>
// where
//     N: std::ops::Add<Output = N> + Copy + From<u8>,
// {
//     fn increment(&mut self, index: usize) {
//         if index < self.0.len() {
//             self.0[index] = self.0[index] + N::from(1u8);
//         }
//     }
// }

impl<N> From<Vec<N>> for State<N> {
    fn from(vec: Vec<N>) -> Self {
        State(vec)
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Lights(State<bool>);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Joltages(State<u64>);

#[derive(Debug)]
struct Machine {
    lights_state: Lights,
    lights: Lights,
    _joltages_state: Joltages,
    joltages: Joltages,
    buttons: Vec<Vec<usize>>,
}

fn part_1(machines: Vec<Machine>) -> usize {
    let mut result = 0;

    for machine in machines {
        let mut stack = vec![(0, 0, machine.lights_state.clone())];
        let mut min_presses = usize::MAX;

        while let Some((button_index, presses, state)) = stack.pop() {
            if button_index == machine.buttons.len() {
                if state == machine.lights {
                    if presses < min_presses {
                        min_presses = presses;
                    }
                }

                continue;
            }

            // press the button
            let mut new_state = state.clone();
            for &light_index in &machine.buttons[button_index] {
                let idx = light_index as usize;
                if idx < new_state.0.len() {
                    new_state.0.switch(idx);
                }
            }

            stack.push((button_index + 1, presses + 1, new_state));

            // don't press the button
            stack.push((button_index + 1, presses, state));
        }

        result += min_presses;
    }

    result
}

fn part_2(machines: Vec<Machine>) -> usize {
    let mut result = 0;

    for machine in machines {
        let presses = solve_buttons(
            &machine
                .joltages
                .0
                .0
                .iter()
                .map(|&x| x as i64)
                .collect::<Vec<i64>>(),
            &machine
                .buttons
                .iter()
                .map(|btn| btn.iter().map(|&b| b as usize).collect())
                .collect::<Vec<Vec<usize>>>(),
        );

        result += presses.unwrap();
    }

    result
}

// I do not know linear programming, so I used Z3 to solve this part :-()
fn solve_buttons(target: &[i64], buttons: &[Vec<usize>]) -> Option<usize> {
    use z3::ast::*;
    use z3::*;

    let n = target.len();
    let m = buttons.len();

    // Convert button definitions into coefficient matrix B[i][j]
    let mut b = vec![vec![0i64; m]; n];
    for (j, btn) in buttons.iter().enumerate() {
        for &i in btn {
            b[i][j] += 1;
        }
    }

    let opt = Optimize::new();

    // Z3 integer variables: x_j = number of presses of button j
    let x: Vec<Int> = (0..m).map(|j| Int::new_const(format!("x_{}", j))).collect();

    // Variables must be nonnegative integers
    for var in &x {
        opt.assert(&var.ge(&Int::from_i64(0)));
    }

    // Constraints: B * x = target
    for i in 0..n {
        let mut constraint = Int::from_i64(0);
        for j in 0..m {
            if b[i][j] != 0 {
                constraint = constraint + Int::from_i64(b[i][j]) * &x[j];
            }
        }
        opt.assert(&constraint.eq(&Int::from_i64(target[i])));
    }

    let mut objective = Int::from_i64(0);
    for var in &x {
        objective = objective + var;
    }
    opt.minimize(&objective);

    if opt.check(&[]) != SatResult::Sat {
        panic!("No solution found");
    }

    // Extract solution
    let model = opt.get_model().unwrap();
    let solution: Vec<i64> = x
        .iter()
        .map(|var| model.eval(var, true).unwrap().as_i64().unwrap())
        .collect();

    let presses = solution.iter().sum::<i64>() as usize;

    Some(presses)
}

fn decode(input: &str) -> Vec<Machine> {
    input
        .lines()
        .map(|line| {
            let mut lights = Vec::new();
            let mut buttons = Vec::new();
            let mut joltages = Vec::new();

            for part in line.split(" ") {
                if part.starts_with("[") {
                    let light_str = part.trim_matches(|c| c == '[' || c == ']');
                    for ch in light_str.chars() {
                        lights.push(ch == '#');
                    }
                } else if part.starts_with("(") {
                    let wiring_str = part.trim_matches(|c| c == '(' || c == ')');
                    let wiring: Vec<_> = wiring_str
                        .split(',')
                        .filter_map(|s| s.parse::<_>().ok())
                        .collect();
                    buttons.push(wiring);
                } else if part.starts_with("{") {
                    let joltage_str = part.trim_matches(|c| c == '{' || c == '}');
                    // joltages.extend(joltage_str.split(",").filter_map(|s| s.parse::<u32>().ok()));
                    let joltage: Vec<u64> = joltage_str
                        .split(',')
                        .filter_map(|s| s.parse::<_>().ok())
                        .collect();

                    joltages.extend(joltage);
                }
            }

            Machine {
                lights_state: Lights(vec![false; lights.len()].into()),
                lights: Lights(lights.into()),
                _joltages_state: Joltages(vec![0; joltages.len()].into()),
                joltages: Joltages(joltages.into()),

                buttons,
            }
        })
        .collect::<Vec<Machine>>()
}

fn main() {
    let input = include_str!("../../../inputs/real/day10/part1.txt");

    DAY.run(1, input, decode, part_1);
    DAY.run(2, input, decode, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = include_str!("../../../inputs/test/day10/part1.txt");
    const PART2_INPUT: &str = PART1_INPUT;

    #[test]
    fn test_part_1() {
        let result = DAY.run(1, PART1_INPUT, decode, part_1);

        assert_eq!(result, 7);
    }

    #[test]
    fn test_part_2() {
        let result = DAY.run(2, PART2_INPUT, decode, part_2);

        assert_eq!(result, 33);
    }
}
