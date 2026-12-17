# Raw counts across lost transmissions

Keep each difference at its original tick. The surviving runs guarantee a unique **level** for every pattern of at most $b$ bad samples exactly when their distance $D$ exceeds $2b$. Even then, fault positions can tie.

## Correct a raw count across lost transmissions

**Proved.** In the [sensor model](repair.md#what-if-the-sensor-not-the-transmission-is-wrong), trust the mark, clock, law and every received difference. Sample $k$ reads $x_k+e_k$, with $e_0=0$. Receipt $k$ joins samples $k-1$ and $k$; each loss breaks the run. From a run's start $s$ to $k$, the differences sum to $(x_s+e_s)-(x_k+e_k)$. Subtract the prediction at trial level $L$ to get $r_k(L)=r_k(0)-c_k L$, where $c_k$ sums the step sensitivities over that interval. At the true level this leaves $e_s-e_k$.

- On the run that holds the mark, $e_s=0$. So sample $k$ is wrong exactly when $r_k(L)\ne0$.
- On later runs $e_s$ is free. Choosing a most common residual minimizes faults: the run's size minus the largest class of equal residuals.

**Search.** Within one later run, two residuals with different slopes agree at one rational level. Equal slopes give either identical rows or no meeting. The same cases apply when comparing a marked residual to zero. Away from the finitely many isolated integer meetings, every level has the same **generic** cost. Meetings can only lower that cost. If it is within budget, every level fits. Otherwise only the integer meetings can fit, so scoring them finds every fit without guessing a search interval.

Count each meeting without evaluating the candidate tape. For each row, count identical earlier rows and group the remaining earlier rows by the integer level where they meet it. The last row of each class sees every other member. At a given level only the **largest** class in a run counts: two different offsets cannot both be chosen. Credit its excess over the largest identical class. Credits add across runs, since their offsets are independent. On the marked run each nonconstant row meeting zero saves one fault.

**Distance.** Two levels $L\ne L'$ give $r_k(L)-r_k(L')=c_k(L'-L)$. Samples correct under both fits have $c_k=0$ on the marked run and share one sensitivity per later run. Thus the fault sets satisfy $|F|+|F'|\ge D$, where

$$D=\#\{\text{marked }k: c_k\ne0\}+\sum_{\text{later runs}}\big(\text{size}-\text{largest class of equal }c_k\big).$$

This bound is sharp. On each later run shift one clean tape by a constant to match the other on a largest class of equal sensitivities. This preserves every received difference and leaves exactly $D$ disagreements overall. If $D\le2b$, split those positions into two sets of size at most $b$. Taking one tape's values on the first set and the other's on the second gives receipts consistent with both levels.

An isolated sample or a run of blind steps contributes zero. With no losses, $D$ counts the nonzero partial sums.

**Position.** On a later run of two samples with different residuals, either sample can be at fault even when the level is unique.

**Checked.** See [`correct_split_counts` and `split_distance`](../../../src/experimental/rank/level/split.rs). Use plastic after level 14 with differences $(-6,-3)$. Its partial sums are $-1,-1,-2,-3,\ldots$.

- **A gap ties two levels; a later receipt separates them.** Sample 20 instead of 19 gives receipts $-6,-5,-8$. Lose the $-5$. Now $D=2$, and levels 14 and 15 each need one fault. The next receipt, $-11$, raises $D$ to 3 and blames sample 1.
- **A unique level with a tied fault.** Three receipts are clean, the fourth is lost, and sample 5 reads one high. Level 14 is unique, but samples 4 and 5 tie for the fault. A sixth receipt that agrees with sample 4 blames sample 5.
- **A blind run.** Lose receipts 1 and 3. Samples 1 and 2 are then joined only by the blind second step, and $D=1$.
- **Exhaustive replay.** For each pattern of lost receipts through seven ticks, try every single sample error from $-20$ to $20$. At least one trial ties levels exactly when $D\le2$. Direct replay over levels $-40$ through $70$ agrees on uniqueness.
- **No losses.** Use `correct_counts` directly. It checks the received sum and replays only a unique winner. On a doubling tape of zeros, one sample reading 3 at tick 1 casts a losing vote for level 3. Extending that vote to tick 126 would overflow even though the true history is recoverable.
- **One gap.** Lose receipt 3 on that same doubling tape. The first sample still votes for 3. Counting meetings on the later run, rather than extending the losing vote, recovers level 0 and locates the fault at sample 1.
- **No silent exclusion.** If the meeting level lies beyond `i64`, the method refuses rather than excluding it. Each run sums receipts and predicted baselines separately before subtraction. Even when their difference fits, an overflowing sum is not evidence against a level.

Run `cargo test --features experimental --lib rank::level::split`.

## Which difference should be sent again?

For **one request**, choose a missing tick that raises $D$ most. For one bad sample the target is $D\ge3$.
[`retransmission_gains`](../../../src/experimental/rank/level/split/gains.rs)
returns every missing delay and its gain, including zeros and ties, without using receipt values.

**Proved.** Sum sensitivities from the mark, even across gaps. This translates
each run's local sums by a constant, preserving multiplicities but putting
neighboring runs on the same scale. Let $M(A)$ be the largest multiplicity
in run $A$ and $Z(A)$ its number of zeros. Retrieving an edge joins only its
two runs. Subtracting their old distance contributions from the new one gives

- $M(B)-Z(B)$ if the edge connects $B$ to the mark;
- $M(A)+M(B)-M(A\cup B)$ for two unmarked runs.

**Checked.** Under $X^4+1$ four equal initial counts $L$ become four copies
of $-L$. The four cumulative sensitivities are all 2. Lose only the first
difference and its return raises $D$ from 0 to 4. Lose the first two and
their separate gains are 1 and 0. After retrieving the first, the second
gains 3 despite being blind by itself. Gains cannot be added across requests.

For doubling from level 1 the first three differences are $-1,-2,-4$.
With only the middle one received, the others both gain 1. A tie in
protection says nothing about equality of the values to be sent.

### Can the best first request cost the guarantee?

**Yes.** With two requests, try each missing tick first, mark it received
and price the second again. Joins on disjoint runs add because they change
separate terms of $D$. If the joins share a run, the second joins a larger
run and must use its new multiplicities. Even a zero first gain can matter.

Take five equal counts $L$ under $X^5+1$. The next five counts are $-L$,
then the next two are $L$. Lose differences 1, 2 and 6. The cumulative
sensitivities on the three unmarked runs are $(2)$, $(2,2,2,2)$ and $(0,0)$,
so $D=0$. The single gains are 1, 0 and 2 respectively.

| Requests | Final $D$ | Reason |
|---|---:|---|
| 6 and 1 | 3 | Joining the last two runs gains 2; anchoring the first gains 1. |
| 6 and 2 | 2 | In the single unmarked run, five of seven sums agree. |
| 1 and 2 | 5 | All five nonzero sums are anchored. |

Only the last pair guarantees a unique level against two bad samples.
At level 0, sample $-2$ then six zeros. At level 1, sample seven copies
of $-1$: only the last two are wrong. Both send 2 at tick 1 and zeros
from tick 3 on. The greedy pair leaves both fits. Tick 2 sends $-2$ on
the first tape and 0 on the second. Retrieving 1 and 2 on the first tape
recovers five initial zeros and locates the fault at sample 1.

**Checked.** Run `cargo test --locked --offline --features experimental --lib rank::level::split::gains`.
The replay compares both orders of every pair with directly shifted tapes.
A gain of zero is not a refusal: a common-origin gain can fit even when
the local baseline in `split_distance` cannot be negated. Neither mask
calculation certifies that correction of the actual receipts fits.
