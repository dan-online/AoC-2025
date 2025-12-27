use std::collections::HashMap;

use aoc2025::AdventOfCode;

const DAY: AdventOfCode = AdventOfCode::new(11, 2025);

struct Devices(HashMap<String, Device>);

impl Devices {
    fn get(&self, name: &str) -> &Device {
        self.0.get(name).unwrap()
    }
}

struct Device {
    outputs: Vec<String>,
}

fn count_paths(
    devices: &Devices,
    from: &str,
    to: &str,
    memo: &mut HashMap<String, usize>,
) -> usize {
    let mut paths = 0;

    for output in &devices.get(from).outputs {
        if output == to {
            paths += 1;
            continue;
        }

        if let Some(cached) = memo.get(output) {
            paths += cached;
        } else {
            paths += count_paths(devices, output, to, memo);
        }
    }

    memo.insert(from.to_string(), paths);

    paths
}

fn part_1(devices: Devices) -> usize {
    count_paths(&devices, "you", "out", &mut HashMap::new())
}

fn part_2(devices: Devices) -> usize {
    let svr_dac = count_paths(&devices, "svr", "dac", &mut HashMap::new());
    let svr_fft = count_paths(&devices, "svr", "fft", &mut HashMap::new());
    let dac_fft = count_paths(&devices, "dac", "fft", &mut HashMap::new());
    let fft_dac = count_paths(&devices, "fft", "dac", &mut HashMap::new());
    let fft_out = count_paths(&devices, "fft", "out", &mut HashMap::new());
    let dac_out = count_paths(&devices, "dac", "out", &mut HashMap::new());

    svr_dac * dac_fft * fft_out + svr_fft * fft_dac * dac_out
}

fn decode(input: &str) -> Devices {
    let mut devices = input
        .lines()
        .map(|line| {
            let mut parts = line.split(":");

            let name = parts.next().unwrap().trim().to_string();
            let outputs = parts
                .next()
                .unwrap_or("")
                .split(' ')
                .filter_map(|s| {
                    let s = s.trim();
                    if s.is_empty() {
                        None
                    } else {
                        Some(s.to_string())
                    }
                })
                .collect::<Vec<String>>();

            (name, Device { outputs })
        })
        .collect::<HashMap<String, Device>>();

    devices.insert("out".to_string(), Device { outputs: vec![] });

    Devices(devices)
}

fn main() {
    let input = include_str!("../../../inputs/real/day11/part1.txt");

    DAY.run(1, input, decode, part_1);
    DAY.run(2, input, decode, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = include_str!("../../../inputs/test/day11/part1.txt");
    const PART2_INPUT: &str = include_str!("../../../inputs/test/day11/part2.txt");

    #[test]
    fn test_part_1() {
        let result = DAY.run(1, PART1_INPUT, decode, part_1);

        assert_eq!(result, 5);
    }

    #[test]
    fn test_part_2() {
        let result = DAY.run(2, PART2_INPUT, decode, part_2);

        assert_eq!(result, 2);
    }
}
