use aoc2025::AdventOfCode;

use std::collections::HashMap;

const DAY: AdventOfCode = AdventOfCode::new(8, 2025);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Coord(usize, usize, usize);

impl Coord {
    fn x(&self) -> usize {
        self.0
    }
    fn y(&self) -> usize {
        self.1
    }
    fn z(&self) -> usize {
        self.2
    }

    fn euclidean_distance(&self, other: &Coord) -> f64 {
        let dx = (self.x() as isize - other.x() as isize) as f64;
        let dy = (self.y() as isize - other.y() as isize) as f64;
        let dz = (self.z() as isize - other.z() as isize) as f64;

        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

// Union-Find (Disjoint Set Union) data structure
struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<u8>,
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            rank: vec![0; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]);
        }
        self.parent[x]
    }

    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return;
        }

        if self.rank[ra] < self.rank[rb] {
            self.parent[ra] = rb;
        } else {
            self.parent[rb] = ra;
            if self.rank[ra] == self.rank[rb] {
                self.rank[ra] += 1;
            }
        }
    }
}

fn part_1(junctions: Vec<Coord>) -> usize {
    let mut uf = UnionFind::new(junctions.len());

    let junctions_count = junctions.len();
    let mut edges: Vec<(f64, usize, usize)> = Vec::new();

    for junction_i in 0..junctions_count {
        for junction_k in (junction_i + 1)..junctions_count {
            let dist = junctions[junction_i].euclidean_distance(&junctions[junction_k]);

            edges.push((dist, junction_i, junction_k));
        }
    }

    edges.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

    let take = match junctions.len() {
        20 => 10,
        _ => 1000,
    };

    for (_, i, j) in edges.iter().take(take) {
        uf.union(*i, *j);
    }

    let mut circuits_junction_counts: HashMap<usize, usize> = HashMap::new();

    for i in 0..junctions_count {
        let root = uf.find(i);
        *circuits_junction_counts.entry(root).or_insert(0) += 1;
    }

    let mut sizes: Vec<usize> = circuits_junction_counts.values().cloned().collect();

    sizes.sort_by(|a, b| b.cmp(a));

    sizes.iter().take(3).product()
}

fn part_2(junctions: Vec<Coord>) -> usize {
    let mut uf = UnionFind::new(junctions.len());

    let junctions_count = junctions.len();

    let mut edges: Vec<(f64, usize, usize)> =
        Vec::with_capacity(junctions_count.saturating_mul(junctions_count.saturating_sub(1)) / 2);

    for i in 0..junctions_count {
        for j in (i + 1)..junctions_count {
            let dist = junctions[i].euclidean_distance(&junctions[j]);

            edges.push((dist, i, j));
        }
    }

    edges.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut components = junctions_count;

    for &(_, i, j) in &edges {
        if uf.find(i) != uf.find(j) {
            uf.union(i, j);
            components -= 1;

            if components == 1 {
                return junctions[i].x() * junctions[j].x();
            }
        }
    }

    panic!("Could not connect all junctions");
}

fn decode(input: &str) -> Vec<Coord> {
    input
        .lines()
        .map(|line| {
            let mut parts = line.split(',');
            let x = parts.next().unwrap().parse().unwrap();
            let y = parts.next().unwrap().parse().unwrap();
            let z = parts.next().unwrap().parse().unwrap();

            Coord(x, y, z)
        })
        .collect::<Vec<Coord>>()
}

fn main() {
    let input = include_str!("../../../inputs/real/day08/part1.txt");

    DAY.run(1, input, decode, part_1);
    DAY.run(2, input, decode, part_2);
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_INPUT: &str = include_str!("../../../inputs/test/day08/part1.txt");
    const PART2_INPUT: &str = PART1_INPUT;

    #[test]
    fn test_part_1() {
        let result = DAY.run(1, PART1_INPUT, decode, part_1);

        assert_eq!(result, 40);
    }

    #[test]
    fn test_part_2() {
        let result = DAY.run(2, PART2_INPUT, decode, part_2);

        assert_eq!(result, 25272);
    }
}
