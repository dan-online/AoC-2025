# Advent of Code 2025

## 🎅 What's This?

My journey through [Advent of Code 2025](https://adventofcode.com/2025), solved in Rust.

## 🎁 Project Structure

```
.
├── days/
│   ├── day01/         # Each day is its own binary
│   ├── day02/
│   └── ...
├── inputs/
│   └── real/          # Hidden
│       ├── day01/
│       │   ├── part1.txt
│       │   └── part2.txt
│       └── ...
│   └── test/
│       ├── day01/
│       │   ├── part1.txt
│       │   └── part2.txt
│       └── ...
└── Cargo.toml
```

Each day lives in a `days/dayXX` directory as a separate binary. The actual puzzle inputs hide in `inputs/real/dayXX/partX.txt`.

## 🧪 Testing

Each day comes with example inputs that the puzzle provides. Run the tests with:

```bash
cargo nextest run
```

## 📊 Progress

| Day | Part 1 | Part 2 | Rust Features Abused |
|-----|--------|--------|---------------------|
| [01](days/day01)  | ⭐ | ⭐ | Simulation of circular dial (parsing + iterative state) |
| [02](days/day02)  | ⭐ | ⭐ | Brute-force numeric string checks (string manipulation) |
| [03](days/day03)  | ⭐ | ⭐ | Sliding-window + recursion for max concatenation |
| [04](days/day04)  | ⭐ | ⭐ | Grid traversal + BFS-like removal |
| [05](days/day05)  | ⭐ | ⭐ | Interval merging / range coverage |
| [06](days/day06)  | ⭐ | ⭐ | Column parsing + reduce (sum/product) |
| [07](days/day07)  | ⭐ | ⭐ | Grid simulation; DFS reachability + DP counting |

## 📜 License

Code is MIT licensed. Puzzle descriptions and inputs belong to [Advent of Code](https://adventofcode.com/) and [Eric Wastl](https://was.tl).