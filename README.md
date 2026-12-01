# Advent of Code 2026

Scaffold a day, paste your puzzle input into `src/day-1/input.txt`, and fill in
`solve` in `src/day-1/part1.rs` or `src/day-1/part2.rs`.

```sh
./aoc setup --day 1
./aoc run --day 1
```

Run a day to print both answers with `part-1:` and `part-2:` labels. Add
`--part 1` or `--part 2` to print just that answer.

Each solution implements `pub fn solve(input: &str) -> String`. It receives the
full UTF-8 text from `input.txt`, including any trailing newline. Parse it
inside the function and return the answer as a string.

Setup creates missing files and preserves existing work. Cargo discovers the
part files automatically on the next run. Git ignores the puzzle inputs.

Each new part includes a unit test in the same file. Replace the sample input
and expected answer, then remove the `#[ignore = "..."]` line once `solve` is
ready. Run `cargo test --bin aoc day_1_part_2` to test Day 1, Part 2.

## Shared helpers

Add reusable functions to `src/helpers.rs` and mark them `pub`. Import them in
any part file with `use aoc::helpers::your_function;`.
