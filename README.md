# [Advent of Code 2026](https://adventofcode.com/2026)

## Setting up a day

```bash
cargo run --bin generate        # every day unlocked so far
cargo run --bin generate -- 3   # a specific day
```

This creates `src/days/day_N/part_{1,2}.rs`, registers the day in `src/days/mod.rs`,
downloads the input to `inputs/input-N.txt`, creates an empty `inputs/input-N-test.txt`
for the example, and adds RustRover run configurations to `.run/`.

The input download needs your session cookie: it is read from the `session` file or the
`AOC_SESSION` variable, and asked for on the first run otherwise.

## Running the code

```bash
cargo run -- <day> <part> [test]
cargo run --release -- <day> <part>
```

Inputs are not committed, as [asked by Advent of Code](https://adventofcode.com/about#faq_copying).
