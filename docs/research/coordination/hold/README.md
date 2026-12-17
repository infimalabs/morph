# How long should one worker stay warm?

**Choose the hold ladder and the check clock separately.** A smaller ladder reduces work per sum; longer spacing between sums can miss changes in demand. Compare both costs on the same offers and tariff.

## Definitions

After the last offer, keep the worker for a **hold** of $h$ minutes.
The worker starts absent each two-hour block, warms for a minute,
serves at most one job per minute and drains outstanding work before
final release. The learner keeps its memory across blocks of a record.
Holding is not [starting before an offer](warned.md).

At move price $P$ a read or test costs 1, a move $16P$, and each idle,
warming, serving or job-waiting minute 16. Releasing and restarting
inside an isolated gap costs two moves, one warm minute and one wait.
The first whole idle duration costing that much is
$h=\lceil(32P+16+16)/16\rceil=2P+2$. This gives 4, 6, 10, 18, 34 and
66 minutes for $P=1,2,4,8,16,32$. Backlog can change the wait.

The **ladder** offers zero, break-even, shorter holds and longer holds
through the first spanning a block. Golden adds the previous two rungs;
**golden twice** takes every second one from break-even. At price 8
that leaves 0, 3, 7, 18, 47, 123. The [slack account](ledger.md#hold-slack)
groups completed gaps by the rungs they outlast. At a sum it picks the
cheapest hold, keeping the incumbent on ties. Between sums that hold
need not be cheapest.

## The measured cost of never settling

For record $i$, let $F_i$ be the least of **on demand, keep one and
break-even** after billing each fixed rule on the whole record. For
bill $B_i$, a cell reports $100\sum_i(B_i-F_i)/\sum_i F_i$ at one
price on one family. An adaptive rule can go below zero. Choosing a
fixed rule once per family cannot beat this sum of individual minima.
The margin includes service differences; it does not isolate the cost
of continued learning. For an [online comparison](ledger.md#hold),
choose the fixed rule before scoring.

Use a paired comparison: bill each rule on the same offers, and report the denominator as well as the excess. Sensitivity to deleting a block is not variation across workloads.

| Question | Comparison |
|---|---|
| How often to reconsider? | [Rung spacing versus check spacing](spacing.md) |
| Which holds matter? | [Equal counts, opposite halves and adding break-even](twins.md) |
| Did the controller know the prices? | [Rebilling versus deciding](tariffs.md) |
| Must we poll? | [Charge each timer through fire or cancellation](timer.md) |
| Does it depend on the arrival unit? | [Public weeks](public.md): job counts and occupied minutes give different obligations |
| Can we start early? | [Exact warnings](warned.md) versus [predicting the last gap](echo.md) |

## Golden and plastic are independent

Exact powers share only 1. A common power of $\varphi$ and $\rho$
lies in fields of degrees two and three, hence has degree one. A rational
$\varphi^a$ equals its conjugate $(-1/\varphi)^a$, forcing $a=0$.
Whole-minute ladders can still share rungs: both start at the same
break-even hold. A bill comparison must use the actual rounded choices.
