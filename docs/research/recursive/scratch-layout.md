# Can an irrational-turn layout limit damage from a scratch?

**Use the ordinary lattice on this sweep.** Both turn layouts reduce the worst loss across the nine scratch shapes compared with rows, diagonals or balanced random placement. Neither matches the tuned lattice on its 48×48 sheet. Plastic does beat that lattice at one untuned size and area, but it does not do so consistently. Neither turn passes the rule fixed before the sweep.

```sh
cargo run --locked --offline --release --example scratch_layout
```

The command prints every patch result and the summary below. It is deterministic.

## Fixed comparison

A wrapping square sheet has `N × N` cells and `N` codewords. Every codeword owns exactly `N` cells before damage. The sweep uses `N = 47, 48, 53, 64`; only 48 is the tuning size. Sizes **47, 53 and 64 are untuned transfer sizes**.

For patch areas 16 and 36, enumerate every wrapping origin of nine shapes: horizontal and vertical strips, both diagonals, a square, wide and tall slabs, and lines of slopes 2 and one half. At area 36 each sloped line spans 71 rows or columns, more than any sheet here, so it wraps past its own starting row or column; it still covers 36 distinct cells. The deciding score is the largest number of cells from any one codeword in any one patch. The diagnostic survival fraction counts patches in which every codeword loses at most two cells. It does not decide the verdict.

The layouts are:

- one codeword per row;
- diagonal labels `x + y`;
- the planning control `x + 7y`;
- a tuned integer lattice `x + cy`;
- a perfectly balanced random assignment, labeled synthetic, using SplitMix64 seed 1811;
- the two finite-grid [`plastic`](../../proofs/turn.md) coordinates, one for each axis;
- the finite-grid golden turn on `x` and the fixed odd root-two step `0xb504f333f9de6485` on `y`.

Sort the first `N` turn positions on each axis. Give each index its place in that sorted order, from 0 to `N−1`; add the two places modulo `N`. In a given row the vertical place is constant, so the row contains every codeword exactly once. The command counts every label for every layout before damage and requires exactly `N` cells per codeword. These finite ranks depend on the sheet size, but neither turn step is retuned.

Places come from sorted order, not equal-*width* phase bins. With equal-width bins several positions can share a bin and leave another empty, so a codeword need not own exactly `N` cells.

The integer coefficient is tuned only on the 48×48 sheet. Search `c = 1..47`, minimizing first the largest loss across both areas and every shape, then the sum of the two area worsts, then `c`. This chooses **`x + 2y`**. The turn keep rule was fixed before transfer scoring: a turn must be no worse than that lattice on size 48 at both areas and strictly better at both areas on every untuned size. Ties on transfer do not pass.

## Largest loss to one codeword

| Size | Area | Row | Diagonal | Balanced random | `x+7y` | Tuned `x+2y` | Plastic turn | Golden/root-two |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 47 | 16 | 16 | 16 | 5 | 2 | **2** | 3 | 3 |
| 47 | 36 | 36 | 36 | 7 | **2** | 3 | 4 | 3 |
| 48, tuned | 16 | 16 | 16 | 5 | 3 | **2** | 4 | 3 |
| 48, tuned | 36 | 36 | 36 | 6 | 6 | **3** | 4 | 4 |
| 53 | 16 | 16 | 16 | 5 | **2** | **2** | **2** | 3 |
| 53 | 36 | 36 | 36 | 7 | **2** | 3 | **2** | 4 |
| 64 | 16 | 16 | 16 | 5 | **2** | **2** | 3 | 3 |
| 64 | 36 | 36 | 36 | 7 | 5 | **3** | 4 | 4 |

Against balanced random, both turn layouts win on every size and area. That is not enough: a deterministic lattice is the relevant stronger rival.

Against `x+2y`, plastic loses six rows, ties at size 53 and area 16, and wins at size 53 and area 36. There the largest loss falls from three cells to two; the untuned `x+7y` also achieves two. Golden/root-two loses seven rows and ties at size 47 and area 36. Two of those losses rest on a wrapped sloped line alone: at area 36, plastic at size 64 and golden/root-two at size 53 lose four cells only on such a line and at most three on every other shape, which would tie `x+2y`. The verdict does not depend on them. Both turns already fail on the tuned 48×48 sheet at area 16, where no patch is longer than the sheet. The command prints `tuned_no_worse=false` and `untuned_strictly_better=false` for both.

## How many scratches a repair capacity of two survives

Each entry counts surviving shape/origin pairs; divide by the total in its row for the fraction. A codeword survives two erasures regardless of which two cells they hit. The whole sheet survives only if every codeword does.

| Size | Area | Total | Row | Diagonal | Random | `x+7y` | `x+2y` | Plastic | Golden/root-two |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 47 | 16 | 19,881 | 13,254 | 15,463 | 16,036 | 19,881 | 19,881 | 19,771 | 19,673 |
| 47 | 36 | 19,881 | 13,254 | 15,463 | 1,774 | 19,881 | 17,672 | 13,669 | 17,673 |
| 48 | 16 | 20,736 | 13,824 | 16,128 | 17,004 | 18,432 | 20,736 | 20,213 | 20,448 |
| 48 | 36 | 20,736 | 13,824 | 11,520 | 2,323 | 11,520 | 13,824 | 15,790 | 17,431 |
| 53 | 16 | 25,281 | 16,854 | 19,663 | 21,577 | 25,281 | 25,281 | 25,281 | 25,109 |
| 53 | 36 | 25,281 | 16,854 | 19,663 | 4,214 | 25,281 | 22,472 | 25,281 | 20,869 |
| 64 | 16 | 36,864 | 24,576 | 28,672 | 32,847 | 36,864 | 36,864 | 36,836 | 36,650 |
| 64 | 36 | 36,864 | 24,576 | 28,672 | 9,740 | 32,768 | 28,672 | 35,000 | 32,397 |

For example, on the tuned sheet at area 36 both turns survive more patches than `x+2y` despite losing four cells on their worst scratch instead of three. Average survival does not decide a worst-loss comparison.

## What to use

For a wrapping grid with these codeword counts and damage shapes, use an ordinary integer lattice. It has a small worst loss without retuning on the transfer sheets. There is no universal best coefficient: the fixed `x+7y` control beats `x+2y` at sizes 47 and 53 for area 36, but loses on the tuned sheet. A layout winning for one chosen sheet and scratch area is not a transfer guarantee.

This is not a storage-system result. No real erasure code, sector geometry, nonwrapping edge, burst channel, write order or decoder cost is modeled. The sweep covers four sizes, two areas and nine shapes. A different physical damage model needs its own layout test; irrational spacing alone supplies no bound for arbitrary shapes.
