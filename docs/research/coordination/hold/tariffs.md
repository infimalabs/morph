# Change the bill or change the decision?

**Rebilling holds the decisions fixed.** To compare controllers at a new price, let each make its decisions at that price against the same offers.

## Which counts are needed?

Keep read, test, idle, warm, serve, wait and move counts. Changing
waiting units leaves the bill unchanged: two half-minutes at 8 cost
one minute at 16. Changing its **price** to $w$ changes a within-gap
restart to $32P+16+w$, hence break-even to $\lceil(32P+16+w)/16\rceil$.
At $w=8$ it remains $2P+2$; at 32 it becomes $2P+3$.

Waiving final release needs another count: ordinary and final moves
are indistinguishable in the seven totals. Deduct $16P+2$ per final
release (move, dispatch read and test). On the [hand record](spacing.md#the-hand-record)
two releases take golden twice from 674 to 638. This changes reopening
from $32P+32$ to $16P+32$, not within-gap break-even.

## Rebill fixed paths

Store the quantities before multiplying by prices. Recompute the cheapest fixed reference under the same tariff; the identity of that reference can change even when the replayed worker follows the same path.

## Decide at the billed price

Recompute the within-gap and reopening estimates; build the ladder from the resulting break-even. Half-price waiting can change the cost of a prospective switch without changing the first whole break-even rung. A tariff change at release can instead change reopening without changing which gaps are learned within a block. Compare against rebilling the original decisions on the same tape to separate these effects.
