# Does dividing by the work left keep the pool moving?

Run `cargo run --locked --offline --release --example hunt`. Dividing by the work left means moving a worker changes the next tick's weights. On two equal branches and a pool of three, dividing afresh moves 1,335 workers where either holding rule moves 7.

[The re-division study](redivide.md) replays weights that do not react to the division. Here they do.

## The setting

Branch $i$ has $l_i(t)$ units of work left when tick $t$ begins and $L(t)=\sum_i l_i(t)$. A pool of $N$ whole workers is divided as $n(t)$ with $\sum_i n_i(t)=N$; the **exact share** is $q_i(t)=N\,l_i(t)/L(t)$. A worker that starts in a branch at tick $t$ is **ready** from tick $t+w$; $w$ is the **warm-up**. When a branch gives up workers its newest go first. Each ready worker removes $K$ units from its own branch:

$$l_i(t+1)=\max\bigl(0,\ l_i(t)-K\,r_i(t)\bigr),\qquad r_i(t)\ \text{the ready workers of branch } i.$$

For nonempty work, the **capacity lower bound** is $w+\lceil L(0)/(NK)\rceil$: nothing happens during initial warm-up, and even with all workers ready the pool removes at most $NK$ units a tick. A schedule need not attain this bound. With two branches of three units each, three workers, rate two and no warm-up, it gives one tick. Each branch needs two worker-ticks and a worker cannot serve both branches in one tick, so even the fastest schedule needs two ticks.

| Rule | Division at each tick |
|---|---|
| Raw cut | the kernel's cut afresh, as it comes. A comparator: it is not promised to keep a branch strictly within one worker of its exact share |
| Remainders | afresh: whole parts first, then the largest remainders, ties to the earlier branch |
| Owed | held unless a limit forces a branch; the branch furthest behind its exact share takes, the furthest ahead gives |
| Soonest | held; the branch whose limit comes soonest takes or gives |
| Once | largest remainders at the first tick and whenever a branch runs out of work; unchanged between |

Remainders, owed and soonest keep every branch strictly within one worker of its exact share at every tick; the limits are the share rounded down and up. Once does not try to.

Counted for each run: **ticks** until no work is left; **moved**, workers started plus stopped from an empty pool, the release at the end not counted; **early**, the part of moved made at ticks that began with more than half the work left; **warming**, worker-ticks spent warming up; **outside**, ticks at which some branch was a whole worker or more from its exact share; **furthest**, the most whole workers any branch was from it.

No least over all schedules is given. In a closed loop the weights depend on the schedule, so the least of the re-division study does not carry over.

## What is proved

Statements 1 and 2 are about two branches with the same work $r$ each, an odd pool $N=2k+1$ with $k\ge1$, any rate $K\ge1$ and any warm-up $w\ge0$.

**1. Largest remainders moves the odd worker every $w+1$ ticks while both branches have more than $kK$ left.** At the start of each such tick the division is $(k+1,k)$ when $\lfloor t/(w+1)\rfloor$ is even and $(k,k+1)$ when it is odd. In a complete period after initial warm-up, while this placement law holds, there are $2k(w+1)+1$ ready worker-ticks. They remove exactly $\bigl(2k(w+1)+1\bigr)K$ units **if each branch has enough work for its ready workers on every tick of the period**.

*Proof.* Let $d=l_1-l_2$. The shares add to $2k+1$. If $d=0$ both are $k+\tfrac12$ and the tie gives the first branch $k+1$. If $d=-K$ then $q_1<k+\tfrac12<q_2$, and $q_1>k$ exactly when $(k+1)\,l_1>k\,(l_1+K)$, that is $l_1>kK$; so the whole parts are $k$ and $k$ and the second has the larger remainder: $(k,k+1)$.

Suppose a period begins with $d=0$ and the first branch's extra worker just started. At tick 0 every worker is just started. During the next $w$ ticks the branches have equal numbers ready, so $d$ stays zero. When the extra worker becomes ready, the first branch removes $K$ more, giving $d=-K$, unless it runs out. The next period gives the extra worker to the second branch. It too warms up for $w$ ticks and then restores $d=0$, provided service is not truncated. Clipping exhausts a branch, ending the placement hypothesis for subsequent ticks. After the initial period, $2k$ workers are ready throughout each such period and the odd worker on its last tick. $\blacksquare$

Placement does not imply full service on the tick a branch drains. With $r=9$, $N=3$, $K=2$, $w=0$, tick 2 begins at $(3,3)$ and assigns $(2,1)$ as predicted. It ends at $(0,1)$: five units removed, not six.

**2. A holding rule moves nobody until half the work is done.** Let $r\ge2NK$ and let the rule start from an empty pool. After its first division it changes nothing at any tick that begins with more than half the work left, and it must change at the first tick that begins with half or less.

*Proof.* At tick 0 both shares are $k+\tfrac12$, so the first division gives some branch $a$ the count $k+1$ and the other, $b$, the count $k$. A holding rule changes a count only when a limit forces one. While the division stands, after $s$ ticks with the workers ready, $l_a=r-(k+1)Ks$ and $l_b=r-kKs$. The share $q_a$ only falls, so the one limit that can bind is $q_a>k$, which reads $(k+1)\,l_a>k\,l_b$, that is $r>NKs$: less than half of $2r$ has been removed. At the first tick with $NKs\ge r$ the share is at most $k$ and the count $k+1$ is no longer allowed. Since $r\ge2NK$, branch $a$ still has work then. $\blacksquare$

After startup, an interior period costs remainders one stop and one start per $w+1$ ticks. With no service clipped, its mean throughput is the work of $N-w/(w+1)$ ready workers. During the first half governed by statement 2, holding keeps all $N$ ready after the initial warm-up. Neither rate predicts the last partial tick.

**3. Shares move slowly until the work runs low.** For any division, any number of branches and any tick that leaves work, if $A\le NK$ units are removed in tick $t$ then

$$|q_i(t+1)-q_i(t)|\ \le\ \frac{N\,A}{L(t+1)}\ \le\ \frac{N^2K}{L(t+1)}.$$

*Proof.* Let $a_i$ be the work removed from branch $i$. Then $q_i(t+1)-q_i(t)=N\,\dfrac{l_iA-a_iL}{L\,(L-A)}$ with $l_i,L$ taken at tick $t$; both products are at most $AL$ and neither is negative. $\blacksquare$

A held count $n$ stays allowed while its share is strictly between $n-1$ and $n+1$. If each tick in a stretch leaves more than $mN^2K$ units, a share moves less than $1/m$ per tick and needs more than $m$ ticks to travel one whole worker. That is a bound on share drift, not a minimum time between changes to the pool. A share already near its limit may cross it on the very next tick; another branch may move to absorb the change.

## What is measured

**Generated files.** Each file is a branch with one unit of work per byte. The report compares finish times and moves at pool 16, then sweeps pools 2 to 32. The sweep rate is $\max(1,\lfloor\text{total bytes}/(125N)\rfloor)$; its capacity bound is not a measured optimum.

**Equal branches.** Each branch starts with 1,000 units and shares three unit-rate workers. Statement 1 predicts an average of $2+1/(w+1)$ units per tick while both branches can use their ready capacity.

```text run=1 from="two branches" rows=0-2,4-5,7-9,11-12,15-16,18-19,21
two branches with 1000 units each; pool 3, 1 unit a worker-tick
  warm-up 0: no division finishes before tick 667
  rule        ticks  moved       early  warming  outside  furthest  branches done at
  remainders    667   1335         669        0        0         0  667 667
  owed          667      7           3        0        0         0  666 667
  once          667      7           3        0      166         1  500 667
  warm-up 1: no division finishes before tick 668
  rule        ticks  moved       early  warming  outside  furthest  branches done at
  remainders    801    803         403      403        0         0  801 801
  owed          669      7           3        5        0         0  667 669
  warm-up 3: no division finishes before tick 670
  rule        ticks  moved       early  warming  outside  furthest  branches done at
  remainders    892    447         225      675        0         0  892 892
  owed          672      7           3       15        0         0  669 672
  once          672      7           3       15      166         1  503 672
```

The raw cut matches remainders here. Once moves as little as the holding rules, with one branch done near the middle and the other at the end.

## Where it loses

- **Few moves do not certify fast completion.** Compare finish ticks with the capacity bound, not just the movement column. Redividing only on completion can let a branch leave its share band.
- **A holding rule needs the division it holds**, and soonest reaches a new cap one worker at a time, so the first tick costs a step for each worker in the pool.
- **The work model is divisible.** Each ready worker removes the same amount, each start costs the same warm-up, and each branch can use any number of workers. Statements 1 and 2 cover two equal branches under an odd pool.
