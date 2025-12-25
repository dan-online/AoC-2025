use std::collections::{HashMap, HashSet, VecDeque};

use aoc2025::AdventOfCode;

const DAY: AdventOfCode = AdventOfCode::new(4, 2025);

const DIRECTIONS: [(isize, isize); 8] = [
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
    (-1, -1),
    (-1, 1),
    (1, -1),
    (1, 1),
];

#[derive(Clone, Hash, PartialEq, Eq)]
enum Tile {
    Paper,
    Empty,
}

struct Floor {
    pub grid: Vec<Vec<Tile>>,
    pub map: HashMap<Tile, HashSet<(usize, usize)>>,
}

impl Floor {
    fn count_accessible_papers(&self) -> usize {
        let mut count = 0;

        for tile in self.map.get(&Tile::Paper).unwrap_or(&HashSet::new()) {
            let (x, y) = *tile;

            let removable = self.removable(x, y);

            if removable {
                count += 1;
            }
        }

        count
    }

    fn count_max_removable(&self) -> usize {
        let mut paper_weights: HashMap<(usize, usize), usize> = HashMap::new();

        let papers = self
            .map
            .get(&Tile::Paper)
            .unwrap_or(&HashSet::new())
            .clone();

        for &pos in &papers {
            let (x, y) = pos;

            paper_weights.insert(pos, self.access(x, y));
        }

        let mut paper_queue: VecDeque<(usize, usize)> = VecDeque::new();
        for (&paper_pos, &paper_weight) in &paper_weights {
            if paper_weight < 4 {
                paper_queue.push_back(paper_pos);
            }
        }

        let mut removed: HashSet<(usize, usize)> = HashSet::new();

        while let Some(pos) = paper_queue.pop_front() {
            if !removed.insert(pos) {
                continue;
            }

            let (x, y) = pos;

            for (dx, dy) in &DIRECTIONS {
                let go_x = x as isize + dx;
                let go_y = y as isize + dy;

                if go_x < 0 || go_y < 0 {
                    continue;
                }

                let go_pos = (go_x as usize, go_y as usize);

                if !papers.contains(&go_pos) || removed.contains(&go_pos) {
                    continue;
                }

                if let Some(dn) = paper_weights.get_mut(&go_pos) {
                    *dn = dn.saturating_sub(1);

                    if *dn < 4 {
                        paper_queue.push_back(go_pos);
                    }
                }
            }
        }

        removed.len()
    }

    fn from(grid: Vec<Vec<Tile>>) -> Self {
        let mut map: HashMap<Tile, HashSet<(usize, usize)>> = HashMap::new();

        for (row_idx, row) in grid.iter().enumerate() {
            for (col_idx, tile) in row.iter().enumerate() {
                map.entry(tile.clone())
                    .or_insert_with(HashSet::new)
                    .insert((row_idx, col_idx));
            }
        }

        Self { grid, map }
    }

    fn access(&self, x: usize, y: usize) -> usize {
        let mut adjacent_papers = 0;

        for (dx, dy) in DIRECTIONS.iter() {
            if let Some(adj_tile) = self.at(x as isize + dx, y as isize + dy) {
                if *adj_tile == Tile::Paper {
                    adjacent_papers += 1;
                }

                // if adjacent_papers >= 4 {
                //     return adjacent_papers;
                // }
            }
        }

        adjacent_papers
    }

    fn removable(&self, x: usize, y: usize) -> bool {
        self.access(x, y) < 4
    }

    fn at(&self, x: isize, y: isize) -> Option<&Tile> {
        if x < 0 || y < 0 {
            return None;
        }

        let x = x as usize;
        let y = y as usize;

        self.grid.get(x).and_then(|row| row.get(y))
    }

    fn _log(&self) {
        for row in &self.grid {
            for tile in row {
                let c = match tile {
                    Tile::Paper => '@',
                    Tile::Empty => '.',
                };

                print!("{}", c);
            }
            println!();
        }
    }
}

fn part_1(floor: Floor) -> usize {
    floor.count_accessible_papers()
}

fn part_2(floor: Floor) -> usize {
    floor.count_max_removable()
}

fn decode(input: &str) -> Floor {
    let grid = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '@' => Tile::Paper,
                    '.' => Tile::Empty,
                    _ => panic!("Invalid character in input: {}", c),
                })
                .collect::<Vec<Tile>>()
        })
        .collect::<Vec<Vec<Tile>>>();

    Floor::from(grid)
}

fn main() {
    let input = include_str!("../../../inputs/real/day04/part1.txt");

    DAY.run(1, input, decode, part_1);
    DAY.run(2, input, decode, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = include_str!("../../../inputs/test/day04/part1.txt");
    const PART2_INPUT: &str = PART1_INPUT;

    #[test]
    fn test_part_1() {
        let result = DAY.run(1, PART1_INPUT, decode, part_1);

        assert_eq!(result, 13);
    }

    #[test]
    fn test_part_2() {
        let result = DAY.run(2, PART2_INPUT, decode, part_2);

        assert_eq!(result, 43);
    }
}
