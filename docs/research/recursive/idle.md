# What does a sleeping task own?

Run `cargo run --locked --offline --release --example idle`. A task can lose every call it could have taken, or take twice its share, even when its measured debt **since each return** is only half a unit. The distinction is between a fresh start at every wake and a fair share of all the work it was actually available for.

## One clock, two ledgers

One serial turn per tick if anyone is ready. Membership is chosen before the pick; a task's $k$th call costs the same under every rule. It costs $0\le c\le C$, not necessarily known when picked. The runnable fixtures use positive costs. Choose represented shares $p_i$ summing to one among the ready tasks, zero elsewhere. The program rounds cumulative ends to nearest/even on a total of 60; each ready task in these fixtures has positive width. An empty tick spends nothing. The proof uses exact arithmetic on the represented shares, not the weights before the cut.

- **Independent meter:** every ready task earns $c p_i$; the one that ran spends $c$. Sleep earns and spends nothing. The lifetime reading is the maximum absolute earned-minus-spent after a call. The since-return reading subtracts the reading's *signed balance at wake*, takes the absolute value after each call and reports the largest over all return episodes. Neither reading includes a transfer or forgiveness. Files that finish stop earning.
- **Scheduler balance $b_i$:** in spent units, updated by the same service increment but possibly edited on a membership change. Pick only among ready tasks, maximizing $b_i+L p_i$; break ties by lowest index. $L=C$ in the demo. This is the [bounded-cost pick](../../proofs/credit/settle.md) with eligibility enforced *before* ranking: a zero-width cell with a positive old balance is not necessarily skipped by an unrestricted pick.

| Rule | At a membership change |
|---|---|
| Freeze | Save the sleeping balance unchanged; restore it when the same identity returns. |
| Reset | Set the returning balance to zero. Everyone else's balance stays put. |
| Cap | At return clip the old balance to $[-C/4,C/4]$. No redistribution. |
| Debt | At return keep a negative balance and set a positive one to zero: the task comes back with what it owes, never with what it is owed. No redistribution. |
| HandOn | At departure zero its balance and distribute that signed amount among ready tasks by their new shares (rounded running ends); return at zero. |
| Front | Start a returning task at the largest balance of continuing ready tasks, or zero if there are none. This models a fresh position at the service front; it is **not** an implementation of weighted fair queuing. |

The frozen balances tell you how to resume, not whether you ever crossed a limit. In a [six-turn replay](../../../examples/idle/tests.rs) with six ticks per unit, none of four tasks ever exceeds one unit of error. Let task D sleep only on turn four, when its width is already zero. Now D is owed seven ticks on turn five. Both runs finish with the same balances and service counts. Keep a breach bit for a fixed limit, or the running peak if you’ll choose the limit later.

## Guarantees and their limits

Start at zero with a fixed universe of $n$ identities. Membership and shares may change on every tick; no spawning extra identities, replacing one with another, or transfers beyond the named rule. Use a fixed $0<L\le C$ and define $Q=2C-L$. These are bounds on **spent-unit error**, not time-to-next-call or a right to accrue credit while asleep.

| Rule | Continuous task: peak absolute error | One return episode: peak absolute error |
|---|---:|---:|
| Freeze | $M=Q(n-1)/2$ (in fact lifetime, including all its sleeps) | $2M$ |
| Reset | $U=Q(n-1)$ | $U$ |
| Cap | $U$ | $\min(2U,U+C/4)$ |
| Debt | $U$ | $2U$: at most $2U$ behind, at most $U$ ahead |
| HandOn, Front | No bound depending just on $C,n$ | No such bound if *others* can leave and return during this episode |

**Why Freeze is bounded.** Let $b_K$ denote the sum over a subset of size $k$. We maintain $b_K\le F(k)=Qk(n-k)/2$ for *every* subset, not just ready ones. This matters: a sleeping task may hold the largest balance in the system. The invariant is true at zero; a membership change does not edit balances. Let $m$ win the next turn. If $m\in K$, $b_K$ cannot increase. Otherwise let $J$ contain the $j$ ready members of $K$, with total share $P$, and $I=K\setminus J$. If $j=0$ nothing changes. Summing their pick inequalities gives $b_J+LP\le j(b_m+Lp_m)$. Substitute $b_m\le F(k+1)-b_K$, $b_J=b_K-b_I$ and add the actual earnings:

$$(j+1)b'_K\le F(k-j)+jF(k+1)+jL(P+p_m)+(j+1)(c-L)P.$$

The last two terms are at most $jL+(j+1)(C-L)\le jQ$. For this quadratic, $(j+1)F(k)-F(k-j)-jF(k+1)=Qj(j+1)/2\ge jQ$. This closes the induction. The sum over all tasks is zero, so the lower bound follows from the upper bound on the complement. In particular $|b_i|\le M$. Freeze never edits the meter: lifetime lag is $b_i$ and a wake episode measures the difference between two such balances.

**Before locking a grant.** Four owners have earned one unit each. Holdings `0,0,2,2` meet the [current limits](../handbook/grants.md#can-moving-only-the-queued-grants-meet-a-target) of zero to two each. On thirds the balances are `3,3,−3,−3` ticks. If only A and B are ready for the next unit, with widths `1,2`, their scores are 4 and 5. Whichever wins, the other is owed more than a unit. Move one unlocked unit from C to B first: `3,0,0,−3` has the same peak, but Freeze can now keep every balance within one unit for **any sequence of unit turns**.

**Which ledgers can keep a promise?** Count in ticks, $W\ge2$ per unit. Start from any zero-sum integer balances $B_i$ on the same $n$ identities. Each turn divides $W$ ticks among any nonempty ready set, allowing zero widths. Pick one ready task irrevocably. Its cost can be any integer from 1 through a fixed integer cap $C\ge1$; a cancellation costs zero and changes nothing. Keep sleepers' balances. Assume arithmetic fits.

An absolute limit of $H$ whole ticks, including the opening balances, is achievable against every continuation exactly when, for $S=CW-1$,

$$\left|\sum_{i\in K}B_i\right|\le F(k)=kH-Sk(k-1)/2\qquad\text{for every set of }k\text{ identities}.$$

Sort once and check the sums from both ends. In the example $H=3$ allows a pair at most 4 ticks together; moving the unit cuts the largest pair sum from 6 to 3. The original ledger needs $H=4$.

Starting level, $F(k)\ge0$ for all $k$ exactly when $H\ge\lceil(CW-1)(n-1)/2\rceil$. If every cost is **fixed** at $C$, scale the unit-cost result instead: $C\lceil(W-1)(n-1)/2\rceil$. For three tasks on halves a fixed cost of two needs two ticks, but allowing one or two needs three. One identity stays level. At $W=1$ the opening peak suffices: always pick the sole positive width. These are worst cases over free choices of readiness, not necessarily sharp on a restricted schedule.

For example, on sevenths let the ready pairs be BC, AC, BC with widths `3:4`, `2:5`, `3:4`. With ties in alphabetic order, C, A, B win, leaving balances `−5, −1, 6`. C's $6/7$ exceeds the [full-roster limit](../../proofs/credit/serve.md) of $5/6$: on turn two, B would have won on old credit alone if ready. [Replay the picks](../../../examples/idle/tests.rs) with `cargo test --locked --offline --example idle`.

**Why reserving the cap works.** [Reserve $C$ and settle the actual cost](../../proofs/credit/settle.md). By complementation the test is two upper bounds on each subset sum, $G(k)=F(k)$ and $G(k)=F(n-k)$. In the Freeze inequality above, $L=C$ and the cost terms in ticks total at most $jCW$. For either quadratic,

$$(j+1)G(k)-G(k-j)-jG(k+1)=Sj(j+1)/2\ge jS.$$

So the new sum is at most $G(k)+j/(j+1)$, hence at most $G(k)$ by integrality.

**Why no picker can save a failing set.** Wake only pairs inside it, preserving its sum. Push any pair with absolute gap below $S$ to at least $S$. The host needs only past picks and can announce each cost before the choice.

- For $C=1$ and gap $d$, give the lower balance $\lfloor(W+d)/2\rfloor$ ticks and the higher the rest. Scores differ by at most one, so either pick suffices.
- For $C>1$ write $d=x-y$ **with sign**. Offer widths `1, W−1` at cost $C-1$. Picking the first decreases $d$ by $2(C-1)(W-1)$. Picking the second adds $2(C-1)$; if still inside $(-S,S)$, reverse the widths at cost $C$. The result is $d-2$ or $d+2S>S$ relative to the original $d$. Repeat: every round that stays inside strictly decreases the signed gap.

Each completed separation increases the sum of squares since the pair's sum is fixed. Inside a finite limit this must stop. But then the set's sorted balances are spaced by at least $S$, so even packing them down from $H$ gives sum at most $F(k)$, and packing up from $-H$ gives at least $-F(k)$. This contradicts the opening sum.

**What must survive a restart?** When $2H=(n-1)S$ and no later observation identifies the opening, the checkpoint must distinguish any two distinct viable ledgers by identity. Otherwise even a new picker must make the same choices for both. Their coordinatewise maximum receives the same increments and must also stay within the limit. Its sum is positive: it dominates either zero-sum ledger strictly somewhere. Yet separating its pairs as above forces the sum to be at most $F(n)=0$.

On thirds with $C=H=1$, offer A and B widths `1:2`. From `(0,0)` only B keeps the promise, leaving `(1,−1)`; A would leave `(−2,2)`. From `(1,−1)` only A works, leaving `(−1,1)`; B would leave `(2,−2)`.

**Why Reset and Cap stay bounded without a conserved balance sum.** Return to a level start and balances in spent units. Take $F(k)=Qk(2n-1-k)/2$ and maintain $-F(k)\le b_K\le F(k)$. This quadratic has the same curvature as Freeze's $Qk(n-k)/2$ and is nondecreasing for $0\le k\le n$. Replacing a coordinate by zero leaves each affected subset with an old sum from a set of size $k-1$, admissible since $F(k-1)\le F(k)$. Moving a coordinate partway toward zero also preserves the interval. Thus any sequence of resets or clips preserves the invariant. For each service step the upper proof above still works, including $k=n$ where the whole sum cannot increase.

For the lower bound, only a set containing $m$ can fall. Let $J$ now be the $j$ ready tasks *outside* $K$, of share $P$. For $j=0$ the set loses nothing. Otherwise $b_J+LP\le j(b_m+Lp_m)$, $b_K+b_J\ge-F(k+j)$ and $b_K-b_m\ge-F(k-1)$. Substitution gives

$$(j+1)b'_K\ge -jF(k-1)-F(k+j)-jL(P+p_m)-(j+1)(c-L)P.$$

The subtracted cost terms sum to at most $jQ$ as before, and $(j+1)F(k)-jF(k-1)-F(k+j)=Qj(j+1)/2$. This proves the lower invariant and $|b_i|\le U$. A continuous task never had its balance edited, so this bounds its lifetime reading. Within any return episode, the meter change is exactly the scheduler change. Reset starts it at zero; Cap starts it at magnitude at most $C/4$ and at most $U$. Debt also only moves a balance toward zero, so the same invariant holds, and it starts an episode between $-U$ and zero. These statements do **not** promise that the sum of many forgiven episodes is bounded.

**A two-task counterexample.** Unit costs, equal weights, A always ready. B is ready on every even tick and asleep on every odd tick. In each two-tick cycle, HandOn starts both tasks at zero: the first tie goes to A, leaving A at $-1/2$, B at $+1/2$; B's departure transfers that half back to A. A's solo call has no effect on lag. Front also starts each contest at a tie, this time by copying A's current balance to B. The independent meter does not forgive the half. After $h$ cycles A has taken **all $2h$ calls** and spent $h/2$ too much. B's since-return peak is only $1/2$: a short episode can hide complete starvation. To make the *since-return* error unbounded as well, prepend one solo tick for A, one for B, and then let A return for the entire pattern. With both balances initially zero the same drift now occurs inside A's single return episode. These are clock schedules, not adversaries that wait for a particular pick.

**Which task is robbed is an accident of listing order.** Ties go to the lowest index. List B first and B wins every contest instead: it takes $h$ of the $2h$ calls where its share is $h/2$, and A is the one $h/2$ behind. The size of the error is the same in both orders; only its sign and its victim change.

**Conservation is not a wait bound.** After $h$ two-tick cycles both
orders spend $2h$ and the two independent balances sum to zero. Count
wait as the longest run of missed eligible calls, skipping asleep ticks
and resetting only on service. Report the balances as earned minus
spent, with names rather than listing positions:

| Eligibility and tie order | Calls (A, B) | Longest eligible wait (A, B) | Ending balances (A, B) |
|---|---:|---:|---:|
| B on even ticks, A first | $(2h,0)$ | $(0,h)$ | $(-h/2,h/2)$ |
| B on even ticks, B first | $(h,h)$ | $(1,0)$ | $(h/2,-h/2)$ |
| Both always ready, either order | $(h,h)$ | $(1,1)$ | $(0,0)$ |

With fixed eligibility there is nothing to hand on. The first winner
leaves the other half a unit ahead, so they alternate; the lifetime
peak is $1/2$, not zero. With B first and changing eligibility, A misses
only one eligible call at a time but falls arbitrarily far behind.
Keep the balance across eligibility changes when the promise is about
lifetime service; conservation or a one-call wait limit cannot certify
it. Replay the comparison with
`cargo test --locked --offline --example idle handing_on_conserves_calls_without_bounding_service_debt`.

## Can asking sooner save readings?

**One reading every two turns on average, versus two in three if you wait until forced.** These are the least worst-case rates for a restricted game. Three tasks start level. Each turn any pair can wake and split entitlement equally. The cost $c$ is **1 or 3**, the same for either pick. In half-unit ticks the winner loses $c$, its peer gains $c$ and the sleeper keeps its balance. A deterministic picker must keep every balance within ±4 forever. It sees the pair, decides whether to buy an exact cost reading, then picks. Settlement reveals the cost for free.

After a cheap first turn, wake the pair at `−1,+1` again. Either blind pick is safe but can leave `−2,0,2`. Read first and serve `+1` at cost 1 or `−1` at cost 3. That leaves all zeros or `−4,0,4`. Accepting a larger imbalance can save questions: from either destination the next pick needs no reading, whereas at `−2,0,2` the two lower tasks require opposite winners at the two costs.

**Which balances are safe?** Sort the absolute balances. Of the nine possible triples, `224` loses when the two equal balances compete at cost 3; `112` can be forced to `224` the same way. The other seven admit indefinite play. Here are two potentials $h$ on them:

| When allowed to ask | 000 | 011 | 022 | 033 | 044 | 123 | 134 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Any turn | 0 | 1 | 3 | 1 | 0 | 2 | 1 |
| Only without a common safe pick | 0 | 2 | 4 | 2 | 0 | 3 | 1 |

Score a turn by the next potential plus $r$ per reading, with $r=2,3$ respectively. Exiting the seven types costs infinity. For each pair, skipping means choosing the winner with the smaller worst score across costs. With a reading, choose the better winner for each cost and take the worse score. Take the cheaper permitted option. The [finite check](../../../examples/idle/tests.rs) gives **exactly $h+r-1$** for the worst pair at every safe ledger.

Sum over $t$ turns. Intermediate potentials cancel, so the picker can keep $r\,\text{reads}+h_{\rm end}-h_{\rm start}\le(r-1)t$, and the host can force the reverse inequality. The potentials stay bounded and start at zero, proving both rates. A rate is not a calendar: forbid a reading on turn three and even allowing all other readings cannot guarantee five turns.

**What if the order comes before the roster?** The picker still sees the pair before choosing. One free bit at order time preserves the half rate: **is the sleeper’s balance odd?** Both ready balances flip parity regardless of who wins, so the sender can track parity from rosters alone. Using the first row, skip at $h=0$; otherwise buy for an odd sleeper at `123` and an even sleeper elsewhere. The same check bounds this choice’s score by $h+1$ for every pair. Even seeing the full pair earlier could do no better.

Asking **is A awake?** for free leaves the worst-case rate at **one reading per turn**, as with no bit. To force this, wake A at cost 1. Up to reversing all signs, A now holds $+1$. Let it sleep at cost 3 and, if that gives `134`, again at cost 1. The others now hold $+2,-3$. Pair A with $-3$ at cost 3 to reach this cycle:

1. A holds $-2$ against $0,+2$. Pair it with zero. Costs 1 and 3 require opposite picks to avoid `112` or leaving the box. Use cost 1: A reaches $-3$ against $+1,+2$.
2. A is awake and *could* face $+2$, again requiring opposite picks. The picker must buy. Pair A with $+1$ instead at cost 1: avoiding `224` forces a return to step 1.

Reading every turn suffices because the picker still sees the pair in time to choose.

**Restore cost 2.** Even reading every turn loses by turn five. For a promise ending after four turns, reading on turn two alone suffices; reading on every turn *except* the second fails. The same check works backward from all in-limit endings, requiring one common winner on unread turns and a winner per cost on read turns.

## Measurements and decision

The program prints the meter's definition, then each fixture: 200 ticks of the two-task pattern in both listing orders, and the unequal-share control with weights `3:2:1`, costs `1..8` and the third task awake seven ticks of every twelve.

```text run=1 from="Meter:" rows=0-3,6,8-9,13,15-17,19-20
Meter: entitlement on actual spending over ready tasks, less own cost; peak absolute distance after every call in numerator units over 60. Since-return starts at zero on each return; other tasks keep lifetime history.
Alternating availability: 200 clock ticks, largest turn 1, returning task 1 (zero-based)
Freeze: spent=200 calls=[150, 50] lifetime peaks=[30, 30]/60 since-return peak=30/60 returns=99
Reset: spent=200 calls=[150, 50] lifetime peaks=[30, 30]/60 since-return peak=30/60 returns=99
HandOn: spent=200 calls=[200, 0] lifetime peaks=[3000, 3000]/60 since-return peak=30/60 returns=99
Alternating availability, the two tasks listed the other way: 200 clock ticks, largest turn 1, returning task 0 (zero-based)
Freeze: spent=200 calls=[50, 150] lifetime peaks=[30, 30]/60 since-return peak=30/60 returns=99
HandOn: spent=200 calls=[100, 100] lifetime peaks=[3000, 3000]/60 since-return peak=30/60 returns=99
Variable costs, unequal base shares: 180 clock ticks, largest turn 8, returning task 2 (zero-based)
Freeze: spent=810 calls=[98, 65, 17] lifetime peaks=[330, 308, 310]/60 since-return peak=400/60 returns=14
Reset: spent=810 calls=[98, 65, 17] lifetime peaks=[324, 304, 300]/60 since-return peak=280/60 returns=14
Debt: spent=804 calls=[98, 66, 16] lifetime peaks=[384, 392, 460]/60 since-return peak=340/60 returns=14
HandOn: spent=810 calls=[96, 64, 20] lifetime peaks=[528, 392, 650]/60 since-return peak=270/60 returns=14
```

In the two-task pattern Freeze, Reset, Cap and Debt give the always-ready task three quarters of the calls and keep every error at half a unit, in either listing order. HandOn and Front give every contest to whichever task is listed first: all the calls with A first, an even split with B first, and a lifetime peak a hundred times larger both times, while the since-return peak still reads half a unit. In the unequal-share control Debt spends less than the other rules. Freeze does not win every measure: Reset is ahead of it on both the continuously ready tasks' worst lifetime peak and the third task's since-return peak.

The generated-file replay pauses the field records during ticks $[20,80)$. Each line costs its full bytes, including any terminator. Compare lifetime and since-return peaks separately.

**Decision.** Where the contract is fairness over the work each task was available for, keep a sleeping task's balance and leave it out of the pick. Freeze needs one saved balance per identity; if an identity is permanently destroyed or its rights intentionally expire, that is a different contract. The bounds assume a fixed universe, not an unbounded stream of new names.

**The kernel needs no change, and the host must filter.** The program compares each [`serve` and `settle`](../../../src/credit.rs) pick and balance against the Freeze ledger. Handed only ready tasks, it agrees at both look-aheads. Handed sleeping balances as well, it first differs at tick 43 in the unequal-share control with one unit of look-ahead. The [budget experiment](budget.md) shows a stopped task picked a thousand times in a row even at full look-ahead. Only the host knows who can run.

## In the budget and throttle experiments

Both experiments use Freeze: a task with nothing to do, or a finished file, is left out of the pick and keeps its balance. Each prints its idle rows again with the balance handed on to the tasks still working. The [budget note](budget.md) gives its own rows; these are the [throttle](throttle.md) rows from `cargo run --offline --locked --release --example throttle`, both treatments on the same calls and idle ticks. Discarded and held allowance are equal under both in every row.

```text run=2 from="a task with nothing to do keeps" rows=0-11,13
a task with nothing to do keeps its balance until it has work again in every table here.
Beside it, the same calls and idle ticks with that balance handed on to the tasks still working.
Proved with the balance kept, for the three arrangements with one allowance, any calls up to
64 and any idle ticks: no task is ever more than 444.5 units behind or ahead. Nothing of the
kind is proved for handing on, or across separate allowances.
  behind / ahead: the most any task was behind and ahead of its share of what was spent
  while it had work, in spent units; wait: the longest wait of any task, in ticks
                                                     kept                                      handed on
                      behind / ahead  discarded   held   wait      behind / ahead  discarded   held   wait
the largest share has nothing to do from tick 2500 to 5000
  reserve             61.5 /    55.3          0     63     54      61.5 /    55.3          0     63     51
  debt                61.5 /    55.7          0      0     54      77.7 /    55.7          0      0     52
  separate            62.7 /   173.6      97553    514     48      62.7 /   173.6      97553    514     48
```

**When everyone pauses together.** All eight tasks have work only on ticks 9 and 10 of every 20. During the pause there is no ready task to inherit a balance; both host policies leave it untouched. When all return together, the same tasks have the same balances and shares. Their subsequent picks match, and over the 10,000 ticks the two treatments agree on every figure; a wait counts only ticks with work.

```text run=2 from="a task with nothing to do keeps" rows=7-8,14-15,17-19
                                                     kept                                      handed on
                      behind / ahead  discarded   held   wait      behind / ahead  discarded   held   wait
all tasks have work only on ticks 9 and 10 of every 20; no task can inherit during the pause
  reserve             56.1 /    51.9          0     63     46      56.1 /    51.9          0     63     46
  fixed window        61.5 /    55.5          0      0      5      61.5 /    55.5          0      0      5
  separate         24400.3 / 10861.0          0    436      6   24400.3 / 10861.0          0    436      6
  reserve, wide       61.5 /    55.5          0     63      6      61.5 /    55.5          0     63      6
```

Zero in the discard column does not mean the busy bursts used the full allowance: overflow following a tick when nobody had work is excluded. With one shared allowance, the 444.5-unit bound below covers spent-unit error, not wait. Separate allowances have no such global guarantee.

The *pausing pair* is the two-task counterexample above under a throttle: two even tasks, unit calls, one unit of allowance a tick for 2,000 ticks, the second with work on even ticks only. Two teams repeat the throttle note's idle spell for a whole team:

```text run=2 from="a task with nothing to do keeps" rows=7-8,20-27,29-30
                                                     kept                                      handed on
                      behind / ahead  discarded   held   wait      behind / ahead  discarded   held   wait
one of two even tasks has work on even ticks only, for 2000 ticks; calls of 1 unit, 1 unit
of allowance a tick. Proved with the balance kept: never more than 0.5 units behind or ahead
  reserve              0.5 /     0.5          0      0      2     500.0 /   500.0          0      0   1000
  debt                 0.5 /     0.5          0      0      2     500.0 /   500.0          0      0   1000
  fixed window         0.5 /     0.5          0      0     10       0.5 /     0.5          0      0     10
two teams, the small one with nothing to do from tick 2500 to 5000
  reserve             47.4 /    54.3          0     63     13      48.6 /    54.3          0     63     13
  debt                48.9 /    54.4          0      0     13      44.6 /    68.3          0      0     13
  team reserve        55.1 /    58.5      62476    152     14      55.1 /    58.5      62476    152     14
  team debt           63.2 /    67.1      62415     89     14      63.2 /    67.1      62415     89     14
```

Handed on, the intermittent task is not called once, waits through every one of its ticks with work and falls a quarter unit further behind every tick. Its fixed-window row stays level under both treatments, because a window makes several calls in one tick.

**The limit that applies.** Under one allowance, admission decides when a call is made, not whose, so the Freeze bound holds with $L=1$: $(2C-1)(n-1)/2$ is 444.5 units for eight tasks and 0.5 for the pair, where it is reached. It assumes a fixed set of tasks starting level, shares summing to one over the tasks with work, and no call above $C$. Split allowances pick only among tasks whose own allowance can start a call, which the proof does not cover.

**Keeping is not better on every measure.** With one long idle spell the longest wait is longer with the balance kept, and under two-team debt the most any task falls behind is larger.

[Implementation](../../../examples/idle/ledger.rs) · [Tests](../../../examples/idle/tests.rs): exhaustive reachable frozen states for three equal base weights, all seven nonempty ready sets and costs 1 and 2; exact subset inequalities for Reset, Cap and Debt on 4,096 deterministic changing-share ticks; exact wake-up losses and both listing orders at three cycle counts; kernel agreement and disagreement according to eligibility. The proofs cover arbitrary histories under their hypotheses.
