# Day 6

The input describes a square grid of lights. Each line is a light's ID, a dash, and some of
the lights it is wired to: `5-7,6,2`. Every light is wired to its orthogonal neighbours,
so it has 2 connections in a corner, 3 on an edge and 4 inside the grid.

## Parsing (`light.rs`)

Every wire appears only **once** in the input: `7-8` is there, `8-7` is not. Some lights
never even start a line. So `parse_lights` adds every wire in both directions:

```rust
lights.entry(id).or_default().push(other);
lights.entry(other).or_default().push(id);
```

The result is a `LightMap` (`HashMap<u64, Vec<u64>>`): light ID → IDs of its neighbours.
Then `connections.len()` really is the number of connections.

## Part 1: the middle light

The middle light is the one farthest from the border. `find_center` peels the grid like an
onion:

1. Remove every light with fewer than 4 connections. That is exactly the outer ring.
2. Remove the removed lights from the neighbour lists of the remaining ones. Now the next
   ring has fewer than 4 connections, so it is the new border.
3. Repeat until one light is left.

![Peeling the grid ring by ring](img/peeling.svg)

Step 2 copies the remaining IDs into a `HashSet` first, and only then filters the lists:
`current` can't be read (`contains_key`) while its values are being changed
(`values_mut`).

Example: the 3 × 3 grid from the puzzle loses its 8 border lights in the first round, and
**6** is left.

## Part 2: coordinates of a light

Lights 1, 2 and 3 have fixed target coordinates, and those fix how the grid is rotated,
flipped and placed. We want the coordinates of light 2026. It works in three steps:

1. Lay out the grid in **any** orientation.
2. Find the rotation or flip that puts 1, 2 and 3 the right way round.
3. Shift the result to the target coordinates.

### Laying out the grid (`layout_lights`)

`layout_lights` gives every light a position (`LightGrid`: ID → `Vector2i`):

- **First row:** start at a corner (2 connections) at `(0,0)` and walk `Right` along an edge.
  The next light is always the unplaced neighbour with fewer than 4 connections, so the walk
  never goes back and never turns inward. It stops at the next corner.
- **Every further row:** for a light in the finished row, the neighbours to the left, right
  and below are already placed. Its **only** unplaced neighbour is the one above, so the
  next row is built light by light from the row below (`Up`), in the same order.

![Laying out the grid row by row](img/layout.svg)

At the start corner both neighbours are edge lights, and the walk takes either one. That
only mirrors the layout, and the next step fixes the orientation anyway.

### Finding the orientation (`find_orientation`)

A square can be placed in 8 ways: 4 rotations, each optionally flipped. `ORIENTATIONS` has
them as plain function pointers (`fn(Vector2i) -> Vector2i`), from `(x, y)` to `(-y, -x)`.

The targets are in a different place than the layout. In the example, light 1 goes to
`(11,20)` while the layout starts at `(0,0)`. So positions can't be compared directly, but
**differences** can: a shift doesn't change the vector from light 1 to light 2, only
rotating and flipping do. `find_orientation` picks the orientation `t` for which

- `t(p1) − t(p2) == ref1 − ref2`, and
- `t(p1) − t(p3) == ref1 − ref3`

where `p` is a position in the layout and `ref` its target. One vector alone could fit
both a rotation and its mirror image; the second one decides. Exactly one orientation
matches.

### The shift and the answer

With `t` found, the shift is whatever moves light 1 onto its target, and the same shift
applies to every other light:

```rust
let shift = reference[&1] - orientation(grid[&1]);
let answer = orientation(grid[&2026]) + shift;
```

![Matching the vectors from light 1 to lights 2 and 3](img/orientation.svg)

Example: in the layout above, light 1 → 2 is `(2, 1)` and 1 → 3 is `(0, −1)`. The
orientation `(x, y) → (−y, x)` turns them into `(−1, 2)` and `(1, 0)`, which are the
reference vectors. The shift is `(11,20) − t(0,1) = (12,20)`, so light 7 at `(2,0)` ends up at
`t(2,0) + (12,20) = `**`(12,22)`**, as the puzzle says.
