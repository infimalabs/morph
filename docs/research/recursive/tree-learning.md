# Should a team learn one priority per option, or one per fork?

```sh
cargo run --offline --locked --release --example tree_learn
```

Sixty-four options fit either in one list or in a four-way tree three decisions deep. Both [learners](../../../examples/tree_learn.rs) get **256 whole attempts per round**. After 160 rounds in the hostile layout, the flat learner put a majority on the best option in all five runs; the nested learner never did. No work was lost in subdivision. What was lost was visibility: the parent was asked for the average result of its branch, not the best result inside it.

A time-only forecaster has a similar blind spot. Once frozen, no spacing of sinusoidal features can distinguish two days at the same minute. With 2 and 8 arrivals, a common prediction $p$ costs $((p-2)^2+(p-8)^2)/2=(p-5)^2+9$. The per-minute mean minimizes training error, not necessarily held-out error. Fit on training days only and freeze both predictors: the ladder shares information across minutes, the table does not.

## What the learners are allowed to know

The log weight of a child with $s$ successes from $n>0$ attempts changes by $0.30(s/n-1/2)$ per round. In ordinary weights this multiplies by $\exp(0.30(s/n-1/2))$. `LogScale::compose` adds that step. No observation means no update. This is a specified learning rule, not a likelihood ratio, calibrated confidence or a bound on excess loss against a fixed alternative. In particular a success from one attempt and the same success fraction from many have the same immediate effect. The flat learner normalizes weights over the 64 leaves. The nested learner repeats **the same rule** at all 21 forks, pooling actual successes and attempts below each child. A leaf's discretionary share is the product of its three conditional shares.

Freeze the leaf allocations for one round. Sum the attempts and successes back up the tree before updating any sibling weights for the next round.

Both learners give each leaf one unit of *target* exploration mass and distribute the other 192 by learned weights. They use the same order and `Weights::ends(256)` on the resulting leaf masses. A parent owns the contiguous range from its first leaf's start to its last leaf's end. Every round the program checks the root total and reconciles internal boundaries with the running leaf counts. Even splitting gives four attempts to each option. The hindsight comparator devotes all 256 to the **same** single leaf in every round, choosing that leaf after seeing all results. It does not pay the learners' exploration floor and is not a deployable policy.

For each world and seed, draw a table before assigning attempts: entry $(t,i,j)$ says whether the $j$-th attempt at leaf $i$ in round $t$ succeeds. All policies use prefixes of the **same** rows. The learner sees only the outcomes it bought, not the table or the hidden rates. Majority means the first round with **more than 128** attempts on leaf zero, the unique highest-probability option. It does not imply a permanent majority.

## What grouping changed

Leaf zero succeeds with probability 0.93 in every world. In the clustered world the other leaves in each root branch have base probabilities 0.74, 0.51, 0.32, 0.15, plus 0 through 0.03 by position modulo four. For the scattered world a separate seeded shuffle permutes the 63 nonchampions: same histogram, no grouping supplied by quality. In the hostile world the corresponding bases are 0.03, 0.65, 0.51, 0.49. The exceptional leaf sits among 15 poor siblings. These are stationary synthetic worlds, not measurements of workers.

Successes out of 40,960, ranges across seeds 1–5. Majority rounds in parentheses; “none” is through round 160.

| World | Flat | Nested | Even | Best fixed in hindsight |
| --- | --- | --- | --- | --- |
| Clustered | 30,372–30,529 (66–72) | 30,378–30,497 (67–72) | 18,222–18,531 (none) | 38,057–38,100 |
| Scattered | 30,355–30,538 (66–71) | 29,870–30,733 (57–92) | 18,154–18,439 (none) | 38,057–38,100 |
| Best in worst branch | 30,350–30,530 (48–50) | 24,224–24,440 (none) | 18,280–18,529 (none) | 38,057–38,100 |

Clustering did **not** establish a reliable advantage for nesting on this budget. Scattering changed the sign of the paired comparison: the nested policy won on seeds 1, 2 and 4 and lost on 3 and 5. A leaf can win its own fork and still receive almost no discretionary work if an ancestor loses. The flat learner can retain the distinction between a promising exception and the branch it belongs to. Five seeds establish the behavior of these fixtures, not the distribution of gains in other teams.

## Rounding the same intentions two ways

The [grid replay](../../../examples/tree_learn/grid.rs) takes **every nested learner target**, already including exploration. It compares frozen ends on one root grid against granting a whole amount to each parent and independently rounding that amount among its children. This shadow replay changes no learning history. Maximum absolute errors in whole units over all rounds and seeds, relative to the same normalized floating-point masses:

| World | Root grid: depths 1 / 2 / 3 | Per fork: depths 1 / 2 / 3 |
| --- | --- | --- |
| Clustered | 0.9454 / 0.9817 / 0.9955 | 0.9454 / 1.0411 / 1.1529 |
| Scattered | 0.9839 / 0.9959 / 0.9997 | 0.9839 / 1.3139 / 1.2754 |
| Best in worst branch | 0.9689 / 0.9940 / 0.9980 | 0.9689 / 1.1104 / 1.1963 |

**Depth two** was the first observed per-fork error above one; depth three was not necessarily worse. For one frozen root grid, each represented endpoint has error at most $1/2$ relative to its exact product with the budget. Subtracting two ends gives error at most one for *any contiguous block*, irrespective of depth. For per-fork rounding, let a child have conditional fraction $p$, parent error $e$, and local rounding error $r$. In exact share arithmetic its error against the original root target is $pe+r$, not just $r$. Errors can reinforce or cancel. The proof about [represented cuts](../../proofs/weights.md) is distinct from the table's binary64 estimates of ideal masses.

**Decision.** Use pooling only when branch-average utility answers the caller's decision. If the goal is finding individual exceptions, preserve a flat signal or test a model that explicitly represents uncertainty inside a branch. In either case there is no reason to round repeatedly when all final shares and the root grid are already known. Neither the learner nor its tree belongs in the kernel.

## Can the host choose how much evidence to pool?

`cargo run --locked --offline --release --example tree_learn -- --adaptive`
compares six policies on the same five seeded opportunity tapes. Each spends
256 attempts per round, with at least one at every leaf. Only outcomes from its
own grants reach a learner. Compare even, the original flat and nested rules,
a learner that selects pooling depth and update size, that same learner frozen
after round 40, and a fixed-memory control.

For each leaf, three estimates compete: its own success rate, that of its
four-leaf group, and that of its sixteen-leaf group. Before updating, score
each estimate on the leaf’s newly purchased successes and failures by mean
squared error. For the next round choose its lowest cumulative loss (broader
pool on a tie). Split discretionary attempts among the leaves with the
highest selected rate. This differs from the flat and nested rules in **both**
estimation and allocation; they are service comparators, not a pooling ablation.

Each pool starts with rate $p=1/2$ and weight $w=2$. For $n$ grants at
observed success fraction $y$, set $z=(ny+1)/(n+2)$, $v=z(1-z)/n$ and
$d=(y-p)^2$. Retain all old weight if $d\le v$; otherwise retain the
fraction $k=v/d$. With $k=1$ in the first case, set $w'=kw+n$ and
$p'=p+(n/w')(y-p)$. More surprising receipts give old observations less
weight. This is not a change detector with a calibrated false-alarm rate.

The fixed-memory comparator uses the same depth and allocation rules but
updates by $p'=r p+(1-r)y$, with $r=1/\phi$ and $1-r=r^2$. At constant
input its error satisfies $e'=r e$: the **multiplier** obeys $r^2+r-1=0$,
but the update is not a two-lag Fibonacci law. Plastic and the other cubic
clock laws do not determine this filter or the integer grid.

The sparse fixture has one leaf at 25% and the others below 1%. The return
fixture swaps the two halves of the clustered layout, then restores them;
neither boundary is sent to a learner. Compare total successes with the
minimum successes at any leaf. Lag is rounds to the first unique largest
grant on the actual best leaf in each regime (zero includes a lucky prior
choice), not time to permanent identification. The work columns count node
updates, pre-update loss scores and depth comparisons, not CPU time.

Each cell gives **total successes / fewest successes at any one leaf in
any one run**. The first number sums five seeds (204,800 attempts); the
second is a minimum, not a sum or a rate.

| Tape | Even | Flat .30 | Nested .30 | Adaptive | Frozen at 40 | Inverse-golden retention |
|---|---:|---:|---:|---:|---:|---:|
| Clustered | 91,822 / 83 | 152,120 / 20 | 152,088 / 20 | 162,004 / 18 | 154,492 / 18 | 159,620 / 18 |
| Scattered | 91,624 / 77 | 152,146 / 16 | 151,981 / 15 | 163,175 / 14 | 164,197 / 14 | 148,247 / 14 |
| Sparse | 1,512 / 0 | 24,647 / 0 | 23,527 / 0 | 38,075 / 0 | 38,122 / 0 | 33,527 / 0 |
| Shift and return | 91,642 / 149 | 121,139 / 37 | 121,289 / 37 | 150,080 / 36 | 126,042 / 35 | 145,462 / 35 |

Continuing to learn after round 40 bought 7,512 successes on the stationary
clustered tape and 24,038 on the changing tape. It lost 1,022 on the
scattered tape and 47 on the sparse tape. Its worst leaf did **no better
than flat or nested on any tape**. Even routing did much better on that
measure except on the sparse tape, where every arm had a leaf with no successes.

On the changing tape, how soon did each policy give the true best leaf a
unique plurality? Entries give **seeds reaching it out of five; round lag
among those seeds**. A zero lag after return can mean a frozen choice
became right again. Work is per seed over all 160 rounds: node updates /
per-leaf loss scores / depth comparisons; allocating the grants costs
additional work common to the trial and is not included here.

| Policy | After shift | After return | Work |
|---|---:|---:|---:|
| Even | 0; — | 0; — | 0 / 0 / 0 |
| Flat .30 | 1; 49 | 5; 1–6 | 10,240 / 0 / 0 |
| Nested .30 | 1; 51 | 5; 0–3 | 13,440 / 0 / 0 |
| Adaptive | 4; 1–29 | 2; 2–11 | 13,440 / 30,720 / 20,480 |
| Frozen at 40 | 0; — | 4; 0 | 3,360 / 7,680 / 5,248 |
| Inverse-golden retention | 2; 2–17 | 2; 2–5 | 13,440 / 30,720 / 20,480 |
