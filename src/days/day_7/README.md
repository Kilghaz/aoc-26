# Day 7

The input is a list of rules, one per line, that describe where named locations are:

| line                     | meaning                                     |
|--------------------------|---------------------------------------------|
| `A is at 10606,13707`    | A has fixed coordinates                     |
| `B is +17,-161 from A`   | B is A's position plus an offset            |
| `D is between E and B`   | D is the midpoint of E and B                |

Many rules are unrelated noise: some names are defined two or three times, and many names
are referenced but never defined at all.

## Parsing (`location.rs`)

Each line matches one of three regular expressions (`AT`, `OFFSET`, `BETWEEN`) and becomes a
`Rule`:

```rust
pub enum Rule {
    At(Vector2i),
    Offset(Vector2i, String),
    Between(String, String),
}
```

The regexes are compiled once, on first use, through `LazyLock`. `parse_locations` collects
everything into `Locations` (`HashMap<String, Vec<Rule>>`): name → **all** of its rules, so
duplicate definitions are kept, not overwritten.

## Part 1: following the rules

The rules for `SHOVEL` form a tree that ends in fixed coordinates. `find_position` matches on
the location's first rule and calls itself for the locations it depends on:

- `At(p)` → `p`
- `Offset(d, from)` → position of `from` + `d`
- `Between(a, b)` → (position of `a` + position of `b`) / 2

Example: `SHOVEL` is between `F` and `C`, `C` is an offset from `D`, `D` is between `E` and
`B`, `B` is an offset from `A`. Following that down gives **`10185,13797`**.

## Part 2: solving the rules as equations

`X` can't be found that way. Its own rule is `X is between WPFVPJ and WQRH`, and neither of
those names is ever defined. What pins `X` down are other rules: another name with the same
midpoint rule, a name that is the same offset from two different locations, rules that have
to be read backwards (`Y is d from X` also means `X = Y − d`), and so on. Following rules
forwards and backwards still doesn't reach `X`.

So `equation.rs` treats **every** rule as a linear equation, and x and y separately with the
same coefficients:

| rule                   | equation        |
|------------------------|-----------------|
| `X is at a,b`          | `X = (a, b)`    |
| `Y is dx,dy from X`    | `Y − X = (dx, dy)` |
| `Z is between X and Y` | `2Z − X − Y = 0` |

An `Equation` stores its coefficients (`HashMap<String, f64>`, name → coefficient) and one
`Vector2f` constant for both axes. `to_system` turns all rules into a `System`
(`Vec<Equation>`), one equation per input line.

### Gaussian elimination (`solve`)

`solve` works on a copy of the system and handles one equation after the other:

1. **Pick a pivot:** any variable `v` that is still left in the equation. Empty equations are
   skipped.
2. **Normalise:** divide the coefficients and the constant by `v`'s coefficient, so `v` has
   coefficient 1.
3. **Eliminate:** for every other equation that contains `v` with coefficient `k`, subtract
   `k ×` this equation. That is the same as plugging in what this equation says about `v`.
   Afterwards `v` appears in no other equation.

Example of step 3, with the pivot equation `A = (10606, 13707)`:

```
  B − A                  = (17, −161)
− (−1) · A               = (−1) · (10606, 13707)
───────────────────────────────────────────────
  B                      = (10623, 13546)
```

At the end, a location is known when there is an equation with that location as its **only**
variable. Its constant is the position. Otherwise its position depends on unknowns and
`solve` returns `None`.

The system has 784 equations and 885 names. Most names stay unknown, but `X` is fully
determined.

### Rounding

The coefficients are `f64`, and midpoints bring in halves. Subtracting can leave tiny
leftovers like `1e-16` instead of an exact `0`. Those would look like extra variables, and
no equation would ever contain `X` alone. So after each subtraction, every coefficient
below `1e-9` is removed (`retain`), and the final position is converted back to whole
numbers.

The same system also determines `SHOVEL`, so `solve(&system, "SHOVEL")` is a good check
against part 1.
