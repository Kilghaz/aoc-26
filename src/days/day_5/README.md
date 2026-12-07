# Day 5

The input is a single line of microwave buttons, such as `[9] [*9] [/2] [1->9] [oct] [bksp]`.
The display starts at 0, and every button turns the displayed value into a new one. We want
the sum of every distinct value the display can show.

## The buttons (`button.rs`)

Every button type is its own struct implementing the `Button` trait, whose only method is
`press(&self, display) -> display`:

| button   | struct            | effect                                                  |
|----------|-------------------|---------------------------------------------------------|
| `[A]`    | `AppendButton`    | append `A`'s digits (on 0, the value becomes `A`)       |
| `[*A]`   | `MulButton`       | multiply by `A`                                         |
| `[/A]`   | `DivideButton`    | divide by `A`, rounded down                             |
| `[A->B]` | `ReplaceButton`   | replace every `A` in the digits with `B`                |
| `[oct]`  | `OctButton`       | read the octal digits as a decimal number               |
| `[bksp]` | `BackspaceButton` | drop the last digit (a single digit becomes 0)          |

`parse_button` strips the brackets and picks the struct by the button's shape. The structs
are different types, so it returns a `Box<dyn Button>`, and the parts keep the buttons in a
`Vec<Box<dyn Button>>`.

The digit buttons go through a `String` and parse the result back into a `u64`. That also
handles leading zeros: `10` with `[1->0]` gives `"00"`, which parses to 0.

## Searching the values

Trying every sequence of button presses grows like (buttons)^(presses). But what the display
can still reach depends only on its current value, not on how it got there. So `reachable`
searches over **values** instead of sequences, round by round (a breadth-first search):

- `seen` holds every value reached so far, starting with `{0}`.
- `frontier` holds the values that first appeared in the previous round.
- Each round presses every button on every frontier value. A result goes into `next` only
  if `seen.insert` says it is new, and `next` becomes the frontier of the next round.

Each value is expanded only once. Round trips like `[*9][/9]`, a `[1->9]` on a display
without a 1, and two orders that end on the same number all produce a value that is
already in `seen`, so they are dropped there.

`frontier` is only read and `seen` and `next` are only written, which is what the borrow
checker needs: a `HashSet` can't be added to while it is being iterated.

## Part 1: three presses

`reachable(&buttons, 3)` runs exactly three rounds. The answer is the sum of `seen`.

Example: the buttons above reach 22 distinct values, which sum to **4268**.

## Part 2: any number of presses

The display shows at most four digits, and a button whose result would exceed 9999 does
nothing. "Does nothing" leaves an old value, and that value is already in `seen`, so those
results are just skipped.

The search runs until a round finds no new values (`frontier` is empty). Nothing new can
appear after that. Since only the 10,000 values 0–9999 exist, this is guaranteed to happen.

Example: the same buttons reach values summing to **35332647**.
