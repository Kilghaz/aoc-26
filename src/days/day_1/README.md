# Day 1

The input is a list of numbers (IDs), one per line. Some IDs show up many times, some only a few.

## Shared step: counting

`parse.rs` reads every number and counts how often each ID appears, using a `HashMap` from
ID to count. The result is a list of `(id, count)` pairs.

For the example input this gives `57 → 6`, `43 → 5`, `76 → 4`, `78 → 3`, `45 → 2`,
`55 → 1`.

## Part 1: the most common IDs

Sort the pairs by count, highest first, take the first three and multiply their IDs together.

## Part 2: the rarest IDs

The same, but sorted lowest count first: take the three least common IDs and multiply them.

## Why it is fast

Counting walks the input once, and sorting only touches the distinct IDs, which are far
fewer than the lines in the input.
