# Which rounded cut can I keep through `u64::MAX`?

**Round the smaller side and subtract.** At the six [all-size ratios](cost-cut.md#rounding-the-share-exact-at-the-stations-and-where-that-ends), the following rule minimizes both worst cost and the sum over equally likely targets for every `u64` size. It need not reproduce the real share’s choice among equally good cuts. This is a [checkout calculation](../../../examples/cost_cut/precision.rs), not a change to `Weights::ends`.

Order the two positive, fixed integer prices cheap first and divide by their gcd. Every interior split must be legal. Halve at equal prices. Otherwise select the row once and use it at **every remaining size** $n\ge2$. Give the dear answer the count `e` and the cheap answer `n - e`, restoring answer order. Stop at one candidate.

```rust
// n and m are u64. Round the dear share m / 2^65 half up.
let e = (((u128::from(m) * u128::from(n) + (1 << 64)) >> 65) as u64).max(1);
```

| Reduced prices | Dear multiplier `m` (hex) | Least fractional bits | Budgets checked |
|---|---|---:|---:|
| 1:2 | `c3910c8d016b07d4` | 63 | 92 |
| 1:3 | `a2a5ee1ad076686c` | 63 | 116 |
| 1:4 | `8d0f63d3c170a73c` | 63 | 137 |
| 1:5 | `7d80acadfab39ae1` | 65 | 157 |
| 2:3 | `dc3de4b470c309c6` | 64 | 157 |

The common denominator is $2^{65}$ even where fewer bits suffice. The dear share is below half, so its numerator fits in 64 bits and rounding cannot empty the cheap side. Even $(2^{64}-1)^2+2^{64}<2^{128}$. For other ratios or a new quote, use the [joint integer interval](cost-cut.md#which-cut-minimizes-both-bills) unless a rule is certified for the new range.

## Why checking only the ends works

Let $C(t)$ be the [capacity](cost-cut.md#which-cut-minimizes-both-bills) at budget $t$: one below the dear price $b$, then $C(t-a)+C(t-b)$ for cheap price $a$. Walk budgets from $b$ through the first with $C(t)\ge H$, where $H$ is the largest supported size. At each full size $n=C(t)\le H$ the cheap count is forced: $L=U=C(t-a)$. If the last row overshoots, use $n=H$ and

$$L=\max(C(t-1-a),n-C(t-b)),\qquad U=\min(C(t-a),n-C(t-1-b)).$$

These are exactly the bounds from taking all cheaper prefixes before any last-price ties. Both child counts under a fixed rounded share with consistent half-up rounding and clamping to $1,\ldots,n-1$ are nondecreasing: a unit increase adds one to exactly one side. Between checked rows each child therefore lies between its previous and new capacities, including in the last partial block. This gives a legal joint cut at every size. Induction on the remaining size gives both optimum bills. Repeated capacities need no special treatment.

A cheap proportion $q$ passes the necessary **closed** test at one row if

$$q\ge (2L-1)/(2n)\quad(L>1),\qquad q\le (2U+1)/(2n)\quad(U<n-1).$$

Omit the indicated endpoints when clamping can repair an outward miss. Strict inequalities suffice regardless of tie direction. To certify the table substitute dear bounds $n-U,n-L$ for $L,U$. For each active endpoint $x/y$, compute floor and ceiling of $2^{65}x/y$ by starting with quotient and remainder of $x/y$, doubling both 65 times and carrying one whenever the remainder reaches $y$. No product wider than `u128` is needed: $y\le 2H$, the remainder stays below $y$ after each carry and the final quotient is at most $2^{65}$.

Intersect the lower ceilings and upper floors to get a closed integer interval. The replay checks the listed multiplier strictly above each lower floor and below each upper ceiling. At the claimed depth $f$ it is a multiple of $2^{65-f}$, but the closed interval contains **no** multiple of $2^{66-f}$. Every shallower dyadic grid is nested in that excluded one. The minimum is for one rounded, clamped dyadic share, not for all possible search programs.

## When does more precision stop helping?

At **1:2**, take the binary64 cheap share with bits `0x3fe3c6ef372fe950`. At 14,472,334,024,676,221 candidates the only joint cheap count is 8,944,394,323,791,464. `Weights::ends` correctly rounds the exact product with that represented share to **one more**. The table gives the forced count. Exact multiplication cannot recover a share lost on input.

At **2:5**, the real cheap share itself fails. The increasing difference $p^5-(1-p)^2$ changes sign between $155/240$ and $157/240$. Thus $120p$ rounds to 78; the full row at budget 25 forces 79. The same sign test at earlier full rows finds no miss. Yet rounding $335n/512$ half up attains both optima through **428**. At 429 the forced count is 280, requiring $q\le561/858=17/26$, strictly below the $157/240$ required at 120. No fixed share survives, even with favorable ties. This is a [whole-horizon conflict](search-horizon.md), not just a bad multiplier.

The fitted rule gives 281 at 429. Against exhaustive first-cut minimization its worst bill is 32 instead of 31 and its total is 12,342 instead of 12,341: one more tick in total, only $1/429$ more in the mean. The cut error alone does not price a switch.

Replay: `cargo test --locked --offline --example cost_cut precision`. The tests also compare the final partial intervals with an independent count of affordable prefixes grouped by number of dear answers.
