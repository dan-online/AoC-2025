# Advent of Code 2025

## 🎅 What's This?

My journey through [Advent of Code 2025](https://adventofcode.com/2025), solved in Rust.

## 🎁 Project Structure

```
.
├── days/
│   ├── day01/         # Each day is its own bin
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

Each day lives in a `days/dayXX` directory as a separate workspace. The actual puzzle inputs hide in `inputs/real/dayXX/partX.txt`.

## 🧪 Testing

Each day comes with example inputs that the puzzle provides. Run the tests with:

```bash
$ cargo nextest run --workspace
```
```
Compiling day12 v0.1.0 (/home/dan/Desktop/Code/aoc2025/days/day12)
  Finished `test` profile [unoptimized + debuginfo] target(s) in 0.22s
    
  Starting 26 tests across 14 binaries

    PASS [   0.004s] day00::bin/day00 tests::test_part_1
    PASS [   0.004s] day00::bin/day00 tests::test_part_2
    PASS [   0.005s] day01::bin/day01 tests::test_part_1
    PASS [   0.005s] day01::bin/day01 tests::test_part_2
    PASS [   0.004s] day02::bin/day02 tests::test_part_1
    PASS [   0.004s] day02::bin/day02 tests::test_part_2
    PASS [   0.004s] day03::bin/day03 tests::test_part_1
    PASS [   0.004s] day03::bin/day03 tests::test_part_2
    PASS [   0.007s] day04::bin/day04 tests::test_part_1
    PASS [   0.004s] day04::bin/day04 tests::test_part_2
    PASS [   0.007s] day05::bin/day05 tests::test_part_1
    PASS [   0.005s] day05::bin/day05 tests::test_part_2
    PASS [   0.004s] day06::bin/day06 tests::test_part_1
    PASS [   0.005s] day06::bin/day06 tests::test_part_2
    PASS [   0.005s] day07::bin/day07 tests::test_part_1
    PASS [   0.004s] day07::bin/day07 tests::test_part_2
    PASS [   0.004s] day08::bin/day08 tests::test_part_1
    PASS [   0.005s] day08::bin/day08 tests::test_part_2
    PASS [   0.004s] day09::bin/day09 tests::test_part_1
    PASS [   0.004s] day09::bin/day09 tests::test_part_2
    PASS [   0.005s] day10::bin/day10 tests::test_part_1
    PASS [   0.023s] day10::bin/day10 tests::test_part_2
    PASS [   0.004s] day11::bin/day11 tests::test_part_1
    PASS [   0.004s] day11::bin/day11 tests::test_part_2
    PASS [   0.004s] day12::bin/day12 tests::test_part_1
    PASS [   0.004s] day12::bin/day12 tests::test_part_2

    Summary [   0.149s] 26 tests run: 26 passed, 0 skipped
```

## 📊 Progress

| Day | Part 1 | Part 2 | Solution |
|-----|--------|--------|---------------------|
| [01](days/day01)  | ⭐ | ⭐ | Simulation of circular dial (parsing + iterative state) |
| [02](days/day02)  | ⭐ | ⭐ | Brute-force numeric string checks (string manipulation) |
| [03](days/day03)  | ⭐ | ⭐ | Sliding-window + recursion for max concatenation |
| [04](days/day04)  | ⭐ | ⭐ | Grid traversal and removable-paper simulation (BFS-like) |
| [05](days/day05)  | ⭐ | ⭐ | Interval merging / range coverage |
| [06](days/day06)  | ⭐ | ⭐ | Column parsing; sum/product reductions |
| [07](days/day07)  | ⭐ | ⭐ | Grid simulation; DFS reachability + DP counting |
| [08](days/day08)  | ⭐ | ⭐ | 3D junction clustering using Union-Find (euclidean edges) |
| [09](days/day09)  | ⭐ | ⭐ | Largest axis-aligned rectangle via coordinate checks |
| [10](days/day10)  | ⭐ | ⭐ | Lights/buttons minimization; search + Z3 SMT solver |
| [11](days/day11)  | ⭐ | ⭐ | Device graph path counting with memoized DFS |
| [12](days/day12)  | ⭐ | ⭐ | Area check, no squishing required 😭 |

## 📜 License

Code is MIT licensed. Puzzle descriptions and inputs belong to [Advent of Code](https://adventofcode.com/) and [Eric Wastl](https://was.tl).