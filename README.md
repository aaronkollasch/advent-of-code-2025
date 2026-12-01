# Advent of Code 2025 in Rust

My [Advent of Code 2025](https://adventofcode.com/2025) solutions in the Rust programming language.

Three years ago I solved every problem in Advent of Code 2022 in under a second:
https://github.com/aaronkollasch/advent-of-code-2022, inspired by Tim Visee's blog:
https://timvisee.com/blog/solving-aoc-2020-in-under-a-second/.

## Timings

| Day | Part A    | Part B    |
|-----|----------:|----------:|
| 1   | 17.56 µs  | 26.83 μs  |
| 2   | 566.4 ns  | 1.309 μs  |
| 3   | 21.72 μs  | 57.78 μs  |
| 4   | 95.53 μs  | 303.1 μs  |
| 5   | 86.67 μs  | 9.139 μs  |
| 6   | 20.11 μs  | 19.28 µs  |
| 7   | 12.19 μs  | 16.23 μs  |
| 8   | 777.2 μs  | 818.3 μs  |
| 9   | 10.97 μs  | 99.72 μs  |
| 10  | 643.6 µs  | 2.634 ms  |
| 11  | 43.98 μs  | 487.2 µs  |
| 12  | 27.79 μs  |           |

Total runtime: 5.69 ms

Benchmarked using Criterion.rs, on an M1 Pro.
Other timing code modified from https://github.com/timvisee/advent-of-code-2022

## How to Run

First copy the input text files into the `inputs/` directory, and name them by day, e.g. `day01.txt`.

To run an individual solution in debug mode:
```shell
cargo +nightly run --bin day01a
```

To run everything in parallel:
```shell
cargo +nightly run --release --bin runner-par
```

To benchmark every day:
```shell
cargo +nightly run --release --bin bench
```

or using criterion:
```shell
cargo +nightly bench --bench all-days
```

To run tests:
```shell
cargo +nightly test --lib
```

## Other years

- [2025](https://github.com/aaronkollasch/advent-of-code-2025) _(current)_
- [2022](https://github.com/aaronkollasch/advent-of-code-2022)

## License
This project is released under the GNU GPL-3.0 license. Check out the [LICENSE](LICENSE) file for more information.
