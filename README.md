# 🎄 Advent of Code 2026

Solutions for [Advent of Code](https://adventofcode.com/).

<!--- benchmarking table --->

---

## Layout

| Path             | Contents                                             |
| ---------------- | ---------------------------------------------------- |
| `data/inputs/`   | Puzzle inputs, `<day>.txt` (git-ignored)             |
| `data/examples/` | Example inputs, `<day>.txt` or `<day>-<part>.txt`    |
| `data/puzzles/`  | Puzzle descriptions, `<day>.md` (git-ignored)        |
| `src/bin/`       | Rust solutions, one binary per day (`<day>.rs`)      |
| `src/template/`  | Rust harness (CLI, runner, benchmarks)               |

Days are zero-padded (`01`..`25`). The `data/` directory is language-agnostic.

## Rust

Requires the [Rust toolchain](https://www.rust-lang.org/tools/install). All commands are cargo aliases defined in `.cargo/config.toml`.

| Command                               | What it does                                                               |
| ------------------------------------- | -------------------------------------------------------------------------- |
| `cargo scaffold <day>`                | Create `src/bin/<day>.rs` and empty input/example files                    |
| `cargo scaffold <day> --download`     | Scaffold, then download input and puzzle [^aoc]                            |
| `cargo scaffold <day> --overwrite`    | Scaffold, replacing an existing solution file                              |
| `cargo download <day>`                | Download input and puzzle description [^aoc]                               |
| `cargo read <day>`                    | Print the puzzle description [^aoc]                                        |
| `cargo today`                         | Scaffold, download and read the current day (December only) [^aoc]         |
| `cargo solve <day>`                   | Run a solution against its real input                                      |
| `cargo solve <day> --release`         | Same, optimized build                                                      |
| `cargo solve <day> --submit <part>`   | Run and submit the answer for part `1` or `2` [^aoc]                       |
| `cargo solve <day> --dhat`            | Run with heap profiling, writes `dhat-heap.json`                           |
| `cargo all [--release]`               | Run every solution in order                                                |
| `cargo time`                          | Benchmark solutions that have no stored timing yet                         |
| `cargo time <day>`                    | Benchmark one solution                                                     |
| `cargo time --all`                    | Benchmark every solution                                                   |
| `cargo time ... --store`              | Also write timings to `data/timings.json` and the benchmark table above    |
| `cargo test`                          | Run all tests                                                              |
| `cargo test --bin <day> [part_one]`   | Run tests for one day, optionally one part                                 |

[^aoc]: Requires [aoc-cli](#aoc-cli).

### Solution files

Each solution exposes `part_one` and `part_two`, wired up by the `advent_of_code::solution!(<day>)` macro. Pass a second argument (`1` or `2`) to run only one part.

Tests read from `data/examples/` via `advent_of_code::template::read_file("examples", DAY)`. For a day with several examples, name them `<day>-<n>.txt` and use `read_file_part("examples", DAY, <n>)`.

### aoc-cli

`download`, `read`, `today` and `--submit` shell out to [aoc-cli](https://github.com/scarvalhojr/aoc-cli/):

1.  Install it: `cargo install aoc-cli --version 0.12.0`
2.  Put your session cookie in `$HOME/.adventofcode.session`. Find it under _Cookies_ in the browser developer tools on adventofcode.com; it is the value of `session`. It expires after about a month.

The year comes from `AOC_YEAR` in `.cargo/config.toml`.

## Credits

The Rust harness is derived from [fspoettel/advent-of-code-rust](https://github.com/fspoettel/advent-of-code-rust) (MIT).
