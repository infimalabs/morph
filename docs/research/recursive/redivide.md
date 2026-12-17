# How should a moving cap be re-divided among branches?

Run `cargo run --locked --offline --release --example redivide`. Dividing a pool afresh can take a worker from one branch even as the whole pool grows. With fixed weights, **soonest** starts or stops only as many workers as the cap adds or removes, from an empty or previously reached division. With changing weights the five rules still respect quotas, but none is guaranteed to minimize movement.

## The setting

Branches $i=1,\dots,B$ have whole-number weights $w_i\ge0$ with total $W>0$, and the cap is a whole number $N$. Branch $i$'s **exact share** is $q_i=Nw_i/W$. A **division** is whole numbers $n_i$ with $\sum_i n_i=N$ and each branch strictly within one worker of its exact share:

$$|n_i-q_i|<1\quad\Longleftrightarrow\quad\lfloor q_i\rfloor\le n_i\le\lceil q_i\rceil .$$

These two whole numbers are the branch's **limits**. Each tick $t=1,\dots,T$ brings weights and a cap $N_t$; the start $n_{\cdot,0}$ is given and $N_0$ is its sum. A **schedule** is a division for every tick. A **rule** fixes the division of tick $t$ from the start and the ticks up to $t$. The cost is workers **moved**, started plus stopped:

$$\sum_{t}\sum_i |n_{i,t}-n_{i,t-1}| .$$

The cap itself moves $C=\sum_t|N_t-N_{t-1}|$ workers; with fixed weights, moved beyond $C$ is **needless**.

| rule | how it divides at a tick |
|---|---|
| cut | divide afresh by the kernel's running ends if the counts satisfy exact quota; otherwise round the exact running ends with all half ties upward |
| remainders | afresh: $\lfloor q_i\rfloor$ each, then one more to the largest remainders |
| first | hold: each branch to its nearest limit if outside; then the first branch with room takes or gives, one worker at a time |
| owed | hold; the branch with the greatest $q_i-n_i$ takes, the least gives |
| soonest | hold; the cap is first walked one worker at a time: a step up to cap $c$ goes to the least $(n_i+1)/w_i$ among branches with $n_i<cw_i/W$, a step down to the greatest $(n_i-1)/w_i$ among branches with $n_i>cw_i/W$ |

After any cap walk, all three holding rules bring outlying counts to their nearest limits, then add or remove one worker at a time until the counts sum to the new cap.

Counts, quota checks and limits use whole-number arithmetic. The [kernel's raw cut](../../proofs/weights.md) rounds each **represented** cumulative boundary to the nearest whole worker, ties to even. It conserves the cap, but it is not a strict-quota rule for the exact weights. Two witnesses separate the causes:

- At weights `[1,2,1]`, cap 2, the internal boundaries are exactly 0.5 and 1.5. They round in opposite directions: `[0,2,0]` gives the middle branch 2 rather than its exact quota of 1.
- At weights $[2^{54},2]$, cap $2^{54}+2$, binary64 addition drops the second weight from the total. Both raw ends equal the cap, so the second branch gets 0 rather than 2. The kernel's half-unit boundary guarantee is not a one-worker bound against the original integer quotas.

**Why the scored cut is feasible.** Keep the raw counts only if every branch passes $|n_i W-Nw_i|<W$. Otherwise use $R(x)=\lfloor x+1/2\rfloor$ on every exact cumulative share. A branch with quota $q$ that begins at $x$ gets $R(x+q)-R(x)$. Monotonicity and $R(x+j)=R(x)+j$ for integer $j$ sandwich that difference between $\lfloor q\rfloor$ and $\lceil q\rceil$; an integer quota is exact. The ends telescope from 0 to $N$. The implementation rounds prefix weight $p$ by integer division of $Np+\lfloor W/2\rfloor$ by $W$, which fits `u128` for `u64` cap and total. The two witnesses become `[1,1,0]` and $[2^{54},2]$. This is an allocation policy in the example, not a change to the kernel.

**Numerical scope.** The cap, the starting pool and the sum of weights each fit in `u64`. Temporary sums need not: at cap $N=2^{64}-1$, start from $(h,h,N-2h)$ with $h=\lfloor N/6\rfloor+1$ and switch to weights $(1,1,4)$. Clamping the third branch brings the sum to $N+1$. Giving up one worker from either of the first two restores the cap; the transfer costs two moves. The program uses `u128` for the temporary sum, movement totals and the lower bound. Each tick starts at most $N_{\max}=2^{64}-1$ workers and stops at most as many; a Rust slice of ticks on a 64-bit target has fewer than $2^{63}$ entries. Even moving the entire pool between branches at full cap therefore counts both ends of the transfer exactly. This is an arithmetic bound, not a speed promise: soonest walks a cap change one worker at a time.

The kernel's [`serve`](../../proofs/credit/serve.md) answers a different question: a unit once given is never taken back. Here workers can be taken back, and that movement is what we count.

## What is proved

**1. Holding moves the fewest workers its tick allows.** From the counts held, let $U$ be the workers the new lower limits demand and $D$ those the new upper limits forbid. Any division of the tick moves at least

$$U+D+|N_t-N_{t-1}+D-U|$$

from them: the forced moves, then whatever the sum still lacks. First and owed move exactly that by construction. Soonest does when the cap moves by at most one: a branch below its lower limit has its next worker's $(n_i+1)/w_i$ at most $N_t/W$ and every other branch's is beyond it, so the single step up goes to a forced branch if there is one; the step down mirrors it. For jumps under changed weights the tests find soonest at this figure on 400 made-up cases; that is observed, not proved. Dividing afresh has no such property.

**2. A lower limit for every schedule.** Take one branch alone. Its limits at each tick are an interval of whole numbers. Let it begin where the schedule begins and move to the nearer end of the interval only when outside; in all it starts $S_i$ workers and stops $D_i$. Every schedule starts at least $S_i$ and stops at least $D_i$ workers of that branch. This is [the first statement of the tolerance study](band.md#what-is-proved), whose argument uses only that the allowed sizes at each tick form an interval: with $g$ the lazy counts, $o$ the schedule's and $S(t)$ the workers started through tick $t$, the claim $S_g(t)+\max(o_t-g_t,0)\le S_o(t)$ holds at the start and survives every tick, and stops are the mirror image.

Let a schedule start $A$ workers and stop $Z$ in all, over all branches. Then $A\ge S=\sum_iS_i$, $Z\ge D=\sum_iD_i$ and $A-Z=N_T-N_0=\Delta$, so it moves $A+Z=2A-\Delta=2Z+\Delta$. Each tick also moves at least $|N_t-N_{t-1}|$. Hence, for every schedule,

$$\text{moved}\ \ge\ \max(2S-\Delta,\ 2D+\Delta,\ C).$$

The limit need not be attainable: the small-case totals below give a lower bound of 4,319 and an exhaustive least of 4,527.

**3. With fixed weights, soonest never moves a worker the cap did not move.** Hypotheses: the weights are the same whole numbers at every tick; the start is the empty division at cap 0, or a division soonest itself reached from there under these weights; the caps are any whole numbers. Then at every tick soonest's counts are a division and it moves exactly $|N_t-N_{t-1}|$ workers.

*Windows.* For $w_i>0$ give the $k$-th worker of branch $i$ a **release** $r=(k-1)W/w_i$ and a **deadline** $d=kW/w_i$. Holding $n_i$ workers means holding the first $n_i$. At cap $N$ the limits say exactly this: every worker with $d\le N$ is held and no worker with $r\ge N$ is.

*Counting.* For $a\le b$ at most $b-a$ workers have $r\ge a$ and $d\le b$: branch $i$ has at most $(b-a)w_i/W$ of them.

Call a division at cap $N$ **safe** when, for every whole $b>N$, at most $b-N$ workers not held have $d\le b$; and, for every whole $0\le a<N$, at most $N-a$ workers held have $r\ge a$. The empty division at cap 0 is safe by the counting.

*A step up keeps a safe division safe.* The step to $N+1$ takes the worker $j$ of least deadline among those not held with $r<N+1$; one exists because $\sum_in_i=N<\sum_i(N+1)w_i/W$. Safety at $b=N+1$ says at most one worker not held has $d\le N+1$, and if there is one it is $j$. So afterwards every worker with $d\le N+1$ is held, none with $r\ge N+1$ is, and one worker moved. For whole $b>N+1$: if $d_j\le b$ the workers not held with $d\le b$ are one fewer, at most $b-N-1$; otherwise each of them has $r\ge N+1$, since $j$ had the least deadline among the rest, and the counting gives at most $b-N-1$. For whole $a<N$ the held workers with $r\ge a$ are at most one more, $N+1-a$; and for $a=N$ no worker held before had $r\ge N$, so there is at most one.

*A step down* is the mirror image, with release and deadline exchanged: it gives up the held worker of greatest release among those with $d>N-1$.

*A jump* is made as its single steps, because the rule walks the cap before it looks at the limits; after a safe walk the limits ask nothing more. $\blacksquare$

The step up alone, from empty, is [Balinski and Young's quota method](https://www.jstor.org/stable/2318729). The two-sided notion of safe is what lets the cap come back down. A safe start at any cap is one call away: soonest's own division from empty. The walk matters: taking a jump's workers at once by the limits of the final cap alone is not covered. On weights 3 3 1 1 1 1 a jump from 12 to 14 would hand both workers to the heavy branches, and a cap of 13 would then take both back and start a third.

**4. Changing weights can force a deterministic rule to pay at least twice the optimum asymptotically.** Consider three branches, cap 3, starting at $(1,1,1)$. Weights 11 2 2 allow $(2,1,0)$, $(2,0,1)$, $(3,0,0)$; weights 18 11 1 allow $(2,1,0)$, $(1,1,1)$, $(1,2,0)$; weights 18 1 11 allow $(2,0,1)$, $(1,1,1)$, $(1,0,2)$. No division belongs to all three sets. Present a list that excludes the rule's last division: it moves at least 2 workers each tick, at least $2T$ in all. The oracle can hold one division for each consecutive pair of ticks: the three pairwise intersections supply choices which are at most 2 moves from each other and from the start. It moves at most $2\lceil T/2\rceil$. Thus no deterministic rule can promise a factor below two, even allowing a fixed additive constant. This does not rule out a finite competitive factor of two or more.

## What is measured

**Fixed weights, cap walked up and back one worker a tick, from empty.** At weights `1 1 1 6 6` the cap goes to 15 and back. The checked cut and remainders each move 42, first 46, owed 34 and soonest 30.

Every list of 5 weights from 1 to 8 in rising order, 792 lists, with the cap walked from 0 up to every turning point from 1 to the sum of the weights and back: 17,820 runs.

| rule | runs with a needless move | needless moves | ticks not strictly within one |
|---|---:|---:|---:|
| cut | 16,897 | 363,216 | 0 |
| remainders | 6,628 | 42,504 | 0 |
| first | 9,403 | 63,460 | 0 |
| owed | 33 | 112 | 0 |
| soonest | 0 | 0 | 0 |

The tests repeat the soonest row on every list of 2, 3, 4, 5 and 6 weights up to a heaviest of 12, 9, 7, 6 and 5, and on four lists under caps that wander by up to 1, 3 and 9 a tick for 2,000 ticks.

**Changing weights: 1,000 small made-up cases.** Two to four branches; four, six or eight ticks; weights wandering by up to two and the cap by up to one. Summed over the cases the cap moves 2,403, the limit is 4,319 and the least over every schedule 4,527.

| rule | moved | over the least | cases at the least | most over in one case | ticks not strictly within one |
|---|---:|---:|---:|---:|---:|
| cut | 7,499 | 2,972 | 323 | 16 | 0 |
| remainders | 6,825 | 2,298 | 409 | 18 | 0 |
| first | 4,965 | 438 | 808 | 6 | 0 |
| owed | 4,809 | 282 | 873 | 6 | 0 |
| soonest | 4,839 | 312 | 860 | 4 | 0 |

The raw kernel proposal failed exact quota on 26 ticks in the small cases and 2,835 ticks in the fixed-weight walks. Those proposals are diagnostics, not schedules scored against the feasible optimum. All five scored rules had zero ticks outside quota.

**Weights built against each rule** as in statement 4, 300 ticks: each of the five moves 600 workers on its own input. For first and soonest, $(2,1,0)$ is allowed throughout and costs 2 moves from the start. For cut, remainders and owed, all three lists appear; no division is allowed throughout. The oracle can move 2 workers on the first tick and then 2 to return to $(1,1,1)$, which is allowed on every remaining tick. The exhaustive least is 4.

## Where each rule loses, and what is outside

- **Cut** respects quota, but a one-worker increase in the cap can re-round several running ends: 16,897 of 17,820 fixed-weight walks incurred needless moves. Its advantage is that it needs no previous division.
- **Remainders** can take a worker from a branch when the cap grows: 12 needless moves on the `1 1 1 6 6` walk.
- **First** has no reason to pick well: 16 needless moves on 1 1 1 6 6, more than dividing afresh.
- **Owed** is nearly safe but not safe: needless moves in 33 of the 17,820 walks, 4 on `1 1 1 6 6`. Under drift it is slightly ahead of soonest: 282 against 312 over the least on the small cases.
- **Soonest** is exact only under statement 3's hypotheses. A division it did not reach itself, or one left by a change of weights, is not covered; and under drift it is 312 over the least on the small cases, at most 4 in any one of them.
- **Every holding rule** needs the division held. Two parties must hold the same counts to agree, where dividing afresh follows from the weights and the cap alone.
- **No rule here looks ahead.** Statement 4 gives a lower bound applying to every deterministic rule; the 600-move runs measure these five rules, not all possible policies.
- **Outside:** which workers move, not only how many; unequal costs of starting and stopping; a tolerance wider than one worker; a start not agreed in advance.
