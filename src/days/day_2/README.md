# Day 2

The input is a program: a string of colour letters from the wheel `roygbv`
(red, orange, yellow, green, blue, violet). A robot starts on red and, for each letter,
turns the wheel to that colour. The answer is how many steps it turns in total.

## The wheel (`robot.rs`)

The wheel only turns one way, so the robot always moves forward through `roygbv` and wraps
around from violet back to red.

`distance_between(a, b)` gives the steps from colour `a` to colour `b`:

- if `b` comes later on the wheel, it is just the difference in position (`r → y` is 2);
- if `b` comes earlier, the robot goes round past violet (`y → r` is 6 − 2 = 4);
- if `b` is the same colour, the robot does a full turn: 6 steps.

## Part 1: run the program

`run_robot` puts an `r` in front of the program (the starting position), looks at every
pair of neighbouring letters and adds up the distance between them.

Example: `roygbv` costs 6 (`r → r`, a full turn) + 1 + 1 + 1 + 1 + 1 = 11.

## Part 2: rearrange for the longest run

The letters may be put in any order, and we want the order that makes the robot turn the
most. `rearrange.rs` builds that order greedily:

1. Count how many of each colour the program has.
2. Starting on red, pick the available colour that is **farthest** away on the wheel. A
   repeat of the current colour is the farthest of all (a full turn), so the robot uses up
   a colour before moving on.
3. Use up one of that colour, move there, and repeat until no letters are left.

The rearranged program is then run with the same `run_robot` from part 1.

Example: `rybryb` becomes `rrbbyy`, which takes 32 steps instead of 16.
