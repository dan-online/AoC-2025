use aoc2025::AdventOfCode;

const DAY: AdventOfCode = AdventOfCode::new(9, 2025);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Coord(usize, usize);

fn part_1(coords: Vec<Coord>) -> usize {
    let mut largest = 0;

    for corner in &coords {
        for other_corner in &coords {
            if corner == other_corner {
                continue;
            }

            if corner.0 > other_corner.0 || corner.1 > other_corner.1 {
                continue;
            }

            let area = ((corner.0 as isize - other_corner.0 as isize).abs() + 1)
                * ((corner.1 as isize - other_corner.1 as isize).abs() + 1);

            largest = largest.max(area as usize);
        }
    }

    largest
}

fn part_2(coords: Vec<Coord>) -> usize {
    let mut largest = 0;

    for corner in &coords {
        for other_corner in &coords {
            if corner == other_corner {
                continue;
            }

            let (xmin, xmax) = if corner.0 > other_corner.0 {
                (other_corner.0, corner.0)
            } else {
                (corner.0, other_corner.0)
            };
            let (ymin, ymax) = if corner.1 > other_corner.1 {
                (other_corner.1, corner.1)
            } else {
                (corner.1, other_corner.1)
            };

            let area = (xmax + 1 - xmin) * (ymax + 1 - ymin);

            if area <= largest {
                continue;
            }

            let mut all_inside = true;

            // Check if all other coords are inside the rectangle
            for (coord_a, coord_b) in coords
                .iter()
                .zip(coords.iter().cycle().skip(1).take(coords.len()))
            {
                if coord_a.1 == coord_b.1 {
                    if !(coord_a.1 >= ymax
                        || coord_a.1 <= ymin
                        || (coord_a.0 <= xmin && coord_b.0 <= xmin)
                        || (coord_a.0 >= xmax && coord_b.0 >= xmax))
                    {
                        all_inside = false;
                    }
                } else {
                    if !(coord_a.0 >= xmax
                        || coord_a.0 <= xmin
                        || (coord_a.1 <= ymin && coord_b.1 <= ymin)
                        || (coord_a.1 >= ymax && coord_b.1 >= ymax))
                    {
                        all_inside = false;
                    }
                }
                if !all_inside {
                    break;
                }
            }

            if !all_inside {
                continue;
            }

            largest = largest.max(area);
        }
    }

    largest
}

fn decode(input: &str) -> Vec<Coord> {
    input
        .lines()
        .map(|line| {
            let mut parts = line.split(',');
            let x: usize = parts.next().unwrap().parse().unwrap();
            let y: usize = parts.next().unwrap().parse().unwrap();
            Coord(x, y)
        })
        .collect()
}

fn main() {
    let input = include_str!("../../../inputs/real/day09/part1.txt");

    DAY.run(1, input, decode, part_1);
    DAY.run(2, input, decode, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = include_str!("../../../inputs/test/day09/part1.txt");
    const PART2_INPUT: &str = PART1_INPUT;

    #[test]
    fn test_part_1() {
        let result = DAY.run(1, PART1_INPUT, decode, part_1);

        assert_eq!(result, 50);
    }

    #[test]
    fn test_part_2() {
        let result = DAY.run(2, PART2_INPUT, decode, part_2);

        assert_eq!(result, 24);
    }
}
