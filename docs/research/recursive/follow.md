# Can a pool follow its backlog unattended?

Run `cargo run --locked --offline --release --example follow` to compare a pool following its backlog with the cheapest fixed pool that waits no more. A horizon shorter than warm-up can demand workers who cannot arrive in time.

The pool [holds its size](band.md), [divides the workers](redivide.md) and [charges warm-up](hunt.md). The new feedback is that the work still waiting determines the next demand.

## The setting

Work $a_i(t)$ reaches branch $i$ when tick $t$ begins, and $B(t)$ is the work waiting in all branches after those arrivals. One ready worker removes up to $K$ units from its own branch in a tick. For a **horizon** of $H\ge1$ ticks the **demand** is

$$d(t)=\left\lceil\frac{B(t)}{K\,H}\right\rceil,$$

the number of ready workers whose combined capacity over $H$ ticks first covers the backlog. This count ignores branch boundaries and warm-up, so it does not promise clearance by tick $H$. The pool has $n(t)$ whole workers and $n(-1)=0$. **Following** with **slack** $v\ge0$ keeps the size while $d(t)\le n(t-1)\le d(t)+v$ and otherwise moves it to the nearer of those two ends:

$$n(t)=\min\bigl(\max(n(t-1),\,d(t)),\ d(t)+v\bigr).$$

The size is not held below demand. A **cap** $C$ replaces both ends by their minimum with $C$. A **growth limit** $g\ge1$ then lowers the result to at most $\max\bigl(n(t-1)+1,\lceil g\,n(t-1)\rceil\bigr)$ and a **shrink limit** $s\ge1$ raises it to at least $\lfloor n(t-1)/s\rfloor$. A limit can leave the size below demand or more than the slack above it.

The pool is then divided among the branches by the work each has waiting, every branch strictly within one worker of its exact share: **afresh** by largest remainders every tick, or **held**, where a branch keeps its count until a limit forces a change and the branch whose limit comes soonest absorbs it. With nothing waiting the pool keeps its shape. Warm-up $w$ and newest-first release are [as in division](hunt.md#the-setting). A tick runs in this order: arrivals, size, division, removal.

**Ticks** end when all arrivals are served. **Paid** and **warming** count worker-ticks. **Waited** sums the end-of-tick backlog in byte-ticks, not elapsed time or the largest queue. **Moved** counts branch starts plus stops, excluding final release. **Peak** counts workers.

Each following row is paired with the cheapest **fixed pool** whose waited total is no greater. All sizes 1–256 run both divisions and pay until completion. Ties prefer less waiting, then smaller size, then afresh. Percentages round down. Run `cargo run --locked --offline --release --example follow -- --fixed` to inspect all six meters for every candidate.

```text run=2 from="warm-up 0" rows=1030-1031,1106-1107
warm-up 3
                                    ticks   paid  warming    waited  moved  peak
  fixed  38  afresh                   106   4028      250    524650    144    38
  fixed  38  held                     106   4028      226    513259    122    38
```

## What is proved

**1. A floor on what is paid.** If $W$ units arrive in all, every run, following or fixed and under either division, has

$$\text{paid}\ \ge\ \left\lceil\frac{W}{K}\right\rceil+\text{warming}.$$

*Proof.* A paid worker-tick is spent warming, ready or unplaced. A ready one removes at most $K$ units and all $W$ are removed by the end, so there are at least $W/K$ ready worker-ticks, and their number is whole. $\blacksquare$

This is a lower bound. No run here is shown to reach it.

**2. The size reached during the first warm-up.** Let the same total $a>0$ arrive at each of ticks $0,\dots,w$, split among any number of branches in any way, with nothing waiting before and an empty pool. Let the size follow with any slack, no cap and no rate limit. Then under either division

$$n(t)=\left\lceil\frac{(t+1)\,a}{K\,H}\right\rceil\qquad\text{for } t=0,\dots,w.$$

*Proof.* A worker that starts at tick $s\ge0$ is not ready before tick $s+w\ge w$, so nothing is removed at any tick before $w$, and the size of a tick is set before that tick's removal. Hence $B(t)=(t+1)a$ and $d(t)=\lceil(t+1)a/(KH)\rceil$ for $t\le w$, which does not fall as $t$ grows. By induction the size held coming into tick $t$ is $d(t-1)\le d(t)$, starting from $n(-1)=0\le d(0)$, so the nearer end of the allowed range is $d(t)$ itself. $\blacksquare$

At the end of its first warm-up a pool following at a horizon of one tick therefore holds $\lceil(w+1)a/K\rceil$ workers. When $K$ divides $a$ that is $w+1$ times the $a/K$ that keep up with the arrivals: on every tick it waited for workers to become ready it counted the same work again, with what had come since. At a horizon of $w+1$ it holds $\lceil a/K\rceil$. The statement stops at tick $w$. What the size does after that is measured below.

**3. A steady state with just enough workers repeats, with at most $H-1$ ticks of arrivals left waiting.** One branch; $a=mK$ arrives every tick for a whole $m\ge1$; the size follows with any slack, no cap and no rate limit. Suppose a tick begins with exactly $m$ workers, all ready, and after its arrival $(m-1)KH<B\le mKH$. Then the next tick with an arrival begins the same way, nobody starts or stops, and the work left when each tick ends is the same number every time, at most $(H-1)\,a$.

*Proof.* The demand is $\lceil B/(KH)\rceil=m$, and $m$ is inside $[m,m+v]$, so the size stays; with one branch nobody moves. The $m$ ready workers remove $\min(B,mK)$. If $B\ge mK$ then $B-mK\le(H-1)mK$ is left and the next tick has $B$ waiting again. If $B<mK$ nothing is left and the next tick has $mK$ waiting, which is inside the range: $B<mK$ with $B>(m-1)KH$ gives $(m-1)KH<mK\le mKH$. From there the first case applies with $B=mK$, and again nothing is left. $\blacksquare$

The horizon is paid for in work that stands. Once the pool has just enough workers nothing in the rule draws the backlog down, and up to $H-1$ ticks of arrivals wait at the end of every tick. The statement does not say that such a state is reached.

**4. For the demands a run saw, no size schedule in the same ranges starts or stops fewer workers.** Without a cap or a rate limit the sizes are those of the nearest rule of [the tolerance study](band.md#what-is-proved), with nothing allowed below demand and $v$ above. By its first statement, any sequence $x$ with $x(-1)=0$ and $d(t)\le x(t)\le d(t)+v$ at every tick has $\sum_t|x(t)-x(t-1)|$ at least that of the run.

That is a statement about the demands the run saw. A different size sequence leaves different work waiting and so meets different demands. Nothing here says the run's sizes cost the plant the least.

The [tests](../../../examples/follow/tests.rs) check the floor, startup formula and conditional steady state. They replay file demands through the band rule and an exhaustive size-schedule search; neither sees counterfactual backlogs.

## What is measured

Each generated text file is a branch. Its next eight lines arrive every tick; a ready worker removes 64 bytes per tick. The run compares fresh and held divisions, horizons, slack, rate limits and hard caps. Each row reports worker-ticks, warming, accumulated waiting and peak workers; the fixed comparator need not finish sooner or peak lower.

With `--soaked`, both requests face the same grant. A matching fixed request must also refuse no more and leave no more work outstanding.

**Steady arrivals.** One branch, $m$ workers' worth arriving every tick for 400 ticks, no slack, rates 1 and 64, warm-ups 0, 1, 3 and 8. For $m$ of 1, 2, 5, 12 and 40 the largest size is exactly $(w+1)\,m$ at a horizon of one tick, at most $\lceil 3m/2\rceil$ at a horizon of $w+1$, and at most $m+1$ at a horizon of $2(w+1)$. For $m$ of 1, 2, 5 and 12 and horizons 1, 2, 4 and 9, every run reaches a state of statement 3 within the 400 ticks. These are observations on those grids.

## Where it loses

- **A horizon shorter than the warm-up.** A worker asked for now removes nothing for $w$ ticks. A horizon shorter than $w+1$ asks for work to be gone before the new worker can help.
- **Limits change the comparison.** Growth and shrink limits can leave demand outside the band; a hard cap bounds peak size, not waiting. Total waiting and finish time are separate metrics.
- **Steady arrivals.** With one branch, no initial backlog and $a=mK$ arriving each tick, $m$ already-ready workers leave zero waiting. Starting those same workers cold leaves $wa$ waiting after warm-up: they now remove only the new arrivals' worth. At 8 bytes/tick and $w=3$, the tested backlog is 8, 16, then 24 bytes until arrivals stop.
- **The peak.** Worker-ticks price occupancy time, not the largest size.
- **Hindsight.** The fixed column is the best qualifying choice on this grid, not a size known in advance.
- **One set of files, one rate, eight lines a tick.** Work is divisible, any number of workers can work in a branch, every start costs the same warm-up, stopping is free and takes effect at once. The demand counts all the work waiting, including what warming workers are about to take; no rule here subtracts that.
