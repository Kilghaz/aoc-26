# Day 4

The input is a list of barcodes, one per line. A barcode is a string of colour letters
from `roygbv` (red, orange, yellow, green, blue, violet), with `?` where the colour could
not be read. The printer repeats a list of instructions until the barcode is long enough,
so for every barcode we want the shortest instruction list that reproduces all of its
known colours. A `?` may be printed as anything.

## The question behind it

An instruction list of length `p` prints position `i` with instruction `i mod p`. So `p`
works if, for every slot `r` in `0..p`, the positions `r`, `r + p`, `r + 2p`, … never
have two **different** known colours. The answer is the smallest `p` that works.

## One bit per colour (`barcode.rs`)

`slot_mask` turns each letter into a `u8` with exactly one bit set, the bit at the
colour's position in `COLORS`:

| letter | `r` | `o` | `y` | `g` | `b` | `v` | `?` |
|--------|-----|-----|-----|-----|-----|-----|-----|
| bit    | `000001` | `000010` | `000100` | `001000` | `010000` | `100000` | `000000` |

A `?` is not in `COLORS`, so it becomes 0: no colour at all.

## Checking a length `p`

`find_pattern_length` tries `p = 1, 2, 3, …`:

1. Cut the barcode into chunks of length `p` with `chunks(p)`. Index `r` of every chunk
   is one of the positions printed by instruction `r`.
2. For each slot `r`, **OR** together index `r` of every chunk. The result holds every
   colour that has to be printed in that slot.
3. If any slot has more than one bit set (`count_ones() > 1`), two colours would need the
   same instruction, so `p` fails. Otherwise `p` is the answer.

OR is what makes `?` work as a wildcard: `r | r` is still one bit, `? | r` is just `r`, and
only `r | b` gives two bits. The last chunk can be shorter than `p`; its missing positions
count as 0, the same as `?`.

`p` equal to the barcode's length always works (every slot holds at most one position), so
the loop always ends.

## Example

`??bg?v??` needs 4 instructions:

- `p = 2`: chunks `??`, `bg`, `?v`, `??`. Slot 1 collects `g` and `v`: two bits, fail.
- `p = 3`: chunks `??b`, `g?v`, `??`. Slot 2 collects `b` and `v`: two bits, fail.
- `p = 4`: chunks `??bg`, `?v??`. The slots hold nothing, `v`, `b` and `g`: at most one
  bit each, so 4 works (for example `bvbg`).
