# Independent rates under one cap

Run `cargo run --locked --offline --release --example rates` for the generated crossover and fork. The faster branch first gets more slots at tick **5** with 16 slots and tick **4** with one. A rounded grant of zero can hide demand that would win a later slot. [Rust replay](../../../examples/rates.rs) · [allocation and movement](../../../examples/rates/allocation.rs).

## What grows, what stays fixed

The host supplies positive demand $x_i$, signed log increments $r_i$ per tick and an integer limit $B$. Advance $\log x_i$ by $r_i$; different branches need not share a rate. A fork rate adds to each descendant's log increment. Zero is a separate state: multiplication cannot start a new branch. A seed sets its initial demand in the same units as the other branches. No sensor, objective, or feedback stability follows from these numbers.

At each tick every policy gets the **same** whole demand and limit: with $S=\sum_i x_i$, issue $N=\min(B,R(S))$ slots, nearest integer, ties to even. The proportional target is $a_i=Nx_i/S$. Demand is a weight, not a hard per-branch ceiling. These runs have finite representable dials and $S,N>0$. Slots are reassigned between snapshots, not revoked from live work. For commitments see [independent capacity requests](../handbook/capacity.md).

**Controls.** Dial keeps demand upstream of the cut. Rounded instead converts last tick's integer counts back to demand units (one old slot represents $S_{old}/N_{old}$), applies the rates, and divides the same new $N$. Carry does the same but saves each branch's signed pre-cut target minus its grant. Adding that remainder back restores the pre-cut target in real arithmetic; it reconstructs the dial's weights by induction, including after a change of cap. This is extra state, not a better integer tie rule; floating-point ties can still differ. First come first served fills each positive request up to its ceiling in input order until the common pool runs out. Equal divides among active children regardless of demand. Every rule runs both flat and grouped as `((A,B),(C,D))`; the tree divides the actual integer parent grant at each fork. Equal per active fork is not necessarily equal per leaf.

## How much can the cut change a branch?

Let $c_i$ be the cumulative cut after branch $i$, $E_i=R(Nc_i)$, and $\epsilon_i=E_i-Nc_i$. Then $|\epsilon_i|\le1/2$ and the branch's width error is $\epsilon_i-\epsilon_{i-1}$: **at most one slot**, at most half a slot at an outer edge. One is sharp: with weights `[1,2,1]` and two slots the ends are `[0,2,2]`; the middle branch gets two against an ideal one. Widths telescope to $N$. This guarantee starts at the [represented cuts](../../proofs/weights.md), not before binary64 accumulation, exponentiation or normalization. The measured errors use $a_i$ computed directly from demand, not from rounded widths.

At one tree edge of conditional share $p$, the child's error against its unrounded product share is $p\,e_{parent}+e_{local}$. Induction gives a sum of local errors, each scaled by the product of shares below it. Binary forks have $|e_{local}|\le1/2$ because each child has only one rounded internal boundary. At depth two the bound is $(1+p)/2$ slots, at most one. A new tree can change owners without changing total; rounded feedback can accumulate much more error over *time* than this single-snapshot bound.

**Grouping can change who gets the only slot.** Cut cumulative shares in order A, B, C, rounding each cut to the nearest integer, ties to even. In the grouped case, first cut `(A+B, C)`, then divide the *integer* width of A+B in the ratio `2:1`. The target for each leaf is still its exact share of the original total.

| Weights | Total | Flat `(A,B,C)` | Grouped `((A,B),C)` |
| --- | ---: | --- | --- |
| `2:1:1` | 1 | `(0,1,0)` | `(1,0,0)` |
| `2:1:1` | 2 | `(1,1,0)` | `(1,1,0)` |
| `2:1:1` | 3 | `(2,0,1)` | `(1,1,1)` |
| `2:1:1` | 4 | `(2,1,1)` | `(2,1,1)` |
| `2:1:2` | 1 | `(0,1,0)` | `(1,0,0)` |
| `2:1:2` | 2 | `(1,0,1)` | `(1,0,1)` |
| `2:1:2` | 3 | `(1,1,1)` | `(1,1,1)` |
| `2:1:2` | 4 | `(2,0,2)` | `(1,1,2)` |

At one slot and `2:1:1`, the flat cut after A rounds $1/2$ to zero. The grouped parent rounds $3/4$ to one, then gives A that slot. Raising only C’s demand from one to two changes the denominator to five. At four slots the parent now gets two instead of $12/5$. A inherits $(2/3)(-2/5)=-4/15$ slots and loses another $1/3$ locally when $4/3$ rounds to one. Its total error is $-3/5$ relative to the exact target $8/5$. The flat cut gives A two, an error of $+2/5$; grouped nevertheless has smaller worst-leaf error here ($3/5$ versus $4/5$, at B in the flat cut). If the goal is to preserve the flat owners, keep the original leaf boundaries and group adjacent intervals without cutting again.

## When does a rate become visible?

An uncapped scalar with integer state $k$ is unchanged by feedback $R(kq)$ whenever $k|q-1|<1/2$; at equality it stays if $k$ is even. Under a full cap the other branches matter. If the first of two branches holds $k$ out of $B$ slots, grows by $q$ and the other holds still, the pre-cut change of the first is

$$\Delta=\frac{Bkq}{B-k+kq}-k=\frac{k(B-k)(q-1)}{B+k(q-1)}.$$

The exact same half-slot test now applies to $|\Delta|$. For $B=64,q=9/8$ the small-branch frozen range is **0 through 4**; 5 becomes 6. The replay checks all 65 integer states against the integer comparison $2k(64-k)$ versus $512+k$. Frozen means forever under these unchanged inputs. It does not mean that four units of *unrounded demand* have stopped growing.

For positive demands $x_f<x_s$ and constant rates $r_f>r_s$, the log ratio at tick $t$ is $\log(x_f/x_s)+t(r_f-r_s)$. The first **strict** real overtake is $1+\lfloor\log(x_s/x_f)/(r_f-r_s)\rfloor$. Check exact powers rather than computing a floor near a floating-point integer: start slow at 16, fast at 1; fast doubles and slow stays fixed. They tie at tick 4 and cross at tick 5. At cap 16 the grants at ticks 3, 4, 5 are `11:5`, `8:8`, `5:11`. At cap **one**, they appear to cross at tick **4**: the first cut rounds 0.5 to even zero. Neither published rank is an inverse measurement of the continuous rates.

### Can a zero grant hide growing demand?

**Yes.** Start at `[1,3]`, give out one slot, then double only the first demand each tick. Its ideal shares of the slot are $1/4,2/5,4/7$ at ticks 0, 1 and 2. Keeping demand gives it the slot at tick **2**. Reusing the previous grants gives it zero at every tick: a finite rate multiplies zero to zero, so as long as the other branch has positive weight no cut can give the first branch a slot. A genuine zero demand also needs a new seed, but a rounded zero never meant the demand was absent.

Saving the signed remainder distinguishes the two: at tick 0 the first branch has grant 0 and remainder $1/4$; absent demand would leave both zero. For each branch, $(\text{grant}+\text{remainder})S_{\rm old}/N_{\rm old}$ restores the old demand in exact arithmetic **before** applying the next rate and cap. If the cap changes to 2 at tick 1, the restored weights `[2,3]` yield first target $4/5$, grant 1 and remainder $-1/5$. Those restore demand 2 with the scale $5/2$. Reusing only yesterday’s counts still gives the first branch zero. If all reconstructed weights vanish, there is no proportional cut to make.

## Who must move?

For an old dense row and a new one, let $I_i,J_i$ be the rank intervals of the same owner and let $M$ be the larger total. Count an opening or release as one change. With ranks fixed the exact number of changed positions is $M-\sum_i |I_i\cap J_i|$: precisely the intersections survive. With free placement the minimum is $M-\sum_i\min(|I_i|,|J_i|)$. No more of any owner can survive; keep exactly those units and assign the rest to shortages or release them, attaining the bound. This counts owner transitions, not copy instructions or CPU time. Transfer one slot from the first to the last of 32 branches, all middle widths one: **31** positions change in the row, **one** with free placement.

## What the replays show

The synthetic forks swap growth and contraction after six ticks, D is explicitly seeded at tick 5, and the cap drops from 32 to 17 at tick 8. All ten rule/layout combinations account for every slot at every snapshot. `peak` is the largest absolute branch error in slots through that tick, not accumulated service debt.

| Rule | Peak: list / tree |
| --- | ---: |
| Demand dial | 0.721 / 0.655 |
| Rounded feedback | 2.155 / 3.621 |
| With remainder | 0.721 / 0.655 |
| First come | 9.621 / 9.621 |
| Equal | 11.003 / 11.228 |

**Concentration is allowed.** One branch asking for 1,024 against three asking for one gets all 32 slots. Reserve a minimum of one each before distributing the remaining 28 and the result becomes `[1,1,1,29]`. Four such floors need at least four slots. A floor changes the objective; the dial alone promises no survival guarantee.

**Supply byte counts.** Append `-- SAMPLE_FILE` to replay a file with one label and four unsigned byte counts per line, in observation order. The label is not interpreted. A tick is one observation, not a fixed amount of time. One KiB gives one demand unit, capped at 1,024 slots. A zero count removes a branch; its next positive count seeds it.

The comparison stops if a rule loses all its weights. Start with 1,024 bytes and one byte, then remove the first branch and grow the second to 1,024 bytes. Rounded feedback gave the survivor no slots, so multiplying its previous grant still gives zero. There is one slot to place and no positive weight to place it by.

**Decision:** keep the rate state in the host and use the existing `LogScale` and `Weights::ends`. Keeping a capped integer grant as the only state loses information; no more elaborate allocator can reconstruct a discarded demand from that grant alone.

For the cost of moving incumbents when a team grows inside a shrinking pool, see [When a team should grow as the pool shrinks](counterflow.md). A cut of today's demand and a least-cost sequence of cuts need not agree.
