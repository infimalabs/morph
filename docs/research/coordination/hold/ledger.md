# What does another look buy?

## Hold

The [fixed reference](README.md#the-measured-cost-of-never-settling)
uses hindsight. To compare against a deployable rule instead, choose
one fixed policy per price on the first half and bill both rules on
the second. Keep the same offers, opening worker and memory convention.

## Hold parts

Pair each path with its reference. Split the difference into **looking**
(reads and tests) and **service** (worker time, waiting and moves).
Reprice looks on both sides, reselecting the reference if the question
is the cheapest fixed rule at that price. A rebill cannot tell what
either controller would have done differently. In particular:

- Vary reach separately from step size: adjacent moves can stall when a
  cheaper rung is two steps away.
- Reducing learning frequency saves only the looks tied to learning.
  Watches still run. Pay for missed switches as well as saved searches.
- A block-spanning hold avoids a restart inside the block, not release
  at the end. Use the same crossing charge in estimates and bills.

## Hold nap

On sleeping blocks keep the hold; learn from gaps in waking blocks.
Restarting the worker need not erase the learner. Saving just the rung
loses the spacing, so summing restarts at its densest. Compare carrying
both with saving only the rung and with relearning both.

For equal daily reference bills, first-day excess $a$ and constant
later excess $b<5\%$, the average after $L$ days is $b+(a-b)/L$.
It clears 5% for $L\ge(a-b)/(5\%-b)$. With unequal bills pool the
numerators and denominators instead. This calculation is not evidence
that golden twice tolerates a daily reset.

## Hold slack

The [controller](../../../../src/experimental/hold.rs) defers a sum until
the incumbent could trail by more than the price of one sum times the
spacing. With $n$ rungs and one block length the sum costs $2n+3$ reads
and $2n+1$ tests. Reset spacing to one after a move; otherwise widen it
to $\max(s+1,\lceil gs\rceil)$ from spacing $s$. The growth factor $g$
need not be the ratio between rungs. See the [hand record](spacing.md#the-hand-record).
