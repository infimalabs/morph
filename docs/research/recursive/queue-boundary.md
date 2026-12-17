# A saved queue interval replays exactly; geometry does not price a switch

## Mechanism: an exact interval summary (scoped)

Write `P[t]` for the prefix sums of `a - c` over an interval and `r[t] = max(0, -min P)` for
the running maximum of the reflection. From any incoming backlog `q0` the queue is
`q[t] = P[t] + max(q0, r[t])`. Three consequences follow, all ordinary queue algebra (Lindley
recursion, Skorokhod reflection, record lows of the net-input walk); Morph has no part in
them.

- The queue at the end is `max(q0 + S, S + r[n])`. Two integers carry it for every backlog,
  and two intervals compose as `(S1 + S2, max(r1, r2 - S1))`.
- The summed wait is `W(q0) = W(0) + sum of max(0, q0 - r[t])`, convex and piecewise linear in
  `q0`. Its breakpoints are the distinct record lows, so one binary search answers any
  backlog.
- Concatenation is exact: `W12(q0) = W1(q0) + W2(final1(q0))`, and the second breakpoint list
  maps through `v -> max(r1, v - S1)`.

Since `r[t] = max(r[t−1], −P[t])`, substitution gives `q[t] = max(0, q[t−1] + a[t] − c[t])`. The summary and direct replay agree at every tick from the same initial backlog.

## How many old counters buy a safe clearing order?

**One look at tick six beats both a full reconstruction and no look.**
Start empty. Over eight ticks three jobs arrive, at most one per tick.
A worker can serve one job at ticks 1, 4 and 6, after arrivals. How many
slots must we reserve to clear the remainder now? If we know completions,
subtract them. Opportunities alone do not count: arrivals at 1, 4, 6 leave
nothing; moving the first arrival to 2 leaves one job. Even the cumulative
arrival counts at 2, 4 and 6 agree.

Allow any historical prefix count at two units per read. Charge three per
unused slot and forbid shortfalls. Read the count through tick 6 and reserve
the number arriving afterwards **plus one**. At most one job can remain
just after tick 6. The worst bill is five. Exact clearing needs three reads
(1, 4, 6), costing six. Without reading, reserve two, also costing six.
At read prices one and three respectively, exact clearing and no look
attain the minimum. These prices are examples; the service times come
from the [flow clock](../../../examples/flow.rs) at phase 192 and rate 96 over 256.

**The general rule.** Let every integer increment of the net walk $P$
between $-c_i$ and $b_i$ be possible, independently except for the known
total $S$. Here $c_i$ is ready service and $b_i\ge0$ is the arrival cap
less service. Write $C_t,B_t$ for their prefix sums. The backlog is the
largest suffix excess $S-P_t$ or $L=\max(0,q_0+S)$, whichever is larger.
To allow at most $e$ idle slots:

1. Visit only times $t$ with $\min(S+C_t,B_n-B_t)>L+e$. Else even the
   deepest possible dip cannot matter.
2. For each such $t$ we need a reading $u$ with $P_u-P_t\le e$ guaranteed
   by the slopes: $C_t-C_u\le e$ on the left or $B_u-B_t\le e$ on the right.
   If the last read doesn't cover $t$, take the latest such $u$. These
   intervals have ordered ends. Moving a hit on the first interval to its
   right end loses no later hit, proving minimality among covers.
3. Reserve $e$ plus the largest of $L$ and the sampled suffix excesses.
   Coverage guarantees enough slots, and each term before adding $e$ is a
   lower bound. Minimize read fees plus the price of $e$ idle slots over
   integer $e$ through the first no-read plan.

**Why even adaptive reads cannot beat that bill in the worst case.**
Consider the single path $P_j=\max(S-L,-C_j,S-B_n+B_j)$. It respects both
slope bounds and endpoints and leaves exactly $L$. If a qualifying $t$
has no hit, lower the path by taking its pointwise minimum with the cone
of height $S-L-e-1$ at $t$, rising by $C_t-C_j$ to the left and $B_j-B_t$
to the right. Max and min preserve the slope bounds. Qualification keeps
the cone above both endpoint constraints, and outside the missed interval
it also lies at least as high as $S-L$. Thus every bought answer is unchanged,
yet clearing needs at least $L+e+1$. Taking $e$ to be the actual waste on
the first path forces the cover for that waste. This prices guaranteed
clearance, not average performance or future demand.

`cargo test --locked --offline --example flow paid_prefixes` compares the
cover with every useful adaptive split on the eight-tick clock and on five
ticks with service one and arrivals zero through two, grouped by total.

## What if one counter reply can be false?

**A contradiction is a reason to buy more readings.** On the same eight ticks,
charge one per read and three per unused slot. Read through tick 6 twice.
If both counts agree, reserve later arrivals plus one. If they disagree,
the lie is spent: read 1, 4 and 6 afresh and reserve exactly the largest
sampled suffix excess or zero. Either branch costs at most **five**.
The best budget charging separately for a fixed read limit and a fixed
idle allowance is **six**. At two per read, even an adaptive plan cannot
beat reserving two slots without looking.

The history, total, opening backlog and ready opportunities are still
fixed. At most one **individual** reply can be arbitrary, not a persistent
counter fault. A trusted completed-service total would settle the order by
subtraction; an opportunity count still cannot.

**For a fixed idle cap** let $k$ be the number of hits in the greedy cover
above. With no hits, buy nothing. Otherwise the sharp worst-case counts are
$3k$ reads if all queries are set in advance and $2k+1$ if adaptive:

- Three copies of each hit give a majority. Adaptively, ask twice until
  the first mismatch, then ask that question again and all remaining ones
  just once. Even a lie on the last repeat costs only one extra read.
- The $k$ intervals which caused the greedy hits are disjoint. For each,
  the flat path and its corresponding dip differ only inside that interval
  and cannot share a safe order within the cap. Two prearranged reads
  there cannot suffice: split the differing answers between the two paths,
  one false reply apiece.
- Follow the adaptive plan on truthful flat replies. Each interval needs
  two visits or the dip could hide behind a single lie. If there are only
  $2k$ reads, answer the last one from its dip instead. This transcript
  fits the flat path with one lie at the end and the dip with at most one
  lie on the earlier visit. Another read is necessary.

Here $k=3,1,0$ for caps $0,1,2$. At fee one the corresponding guaranteed
budgets are $7,6,6$ if paying for the cap and the read limit together.
The five-unit plan never needs both maxima on the same branch. To see
that even a variable allowance cannot cost four, take truthful flat
replies. Wasting one slot requires two reads, and wasting none requires
six. At fee two the same argument rules out five. The `paid_prefixes`
replay also searches the decision tree directly, keeping histories with
zero or one mismatched reply and charging for the actual remaining spread.

## Price sets the boundary, not geometry

For each legal switch time, add service, waiting and transition charges. A minimum of that bill need not coincide with a crossing of arrival and capacity curves: increasing the transition fee alone can make never switching cheaper.

## What a causal detector sees in time

Two tapes can agree through the current tick and diverge afterwards. A causal detector must take the same action on that prefix; the oracle may choose two different actions.
