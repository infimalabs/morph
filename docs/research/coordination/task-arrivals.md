# Should a quiet minute prepare a worker?

**Not on the strength of the last quiet spell alone.** Starting one worker early can serve one job on arrival, but the value of that head start depends on the queue that follows. Compare rent, waiting and moves through shutdown. Keeping an **already started** worker for a bounded time is a different decision.

## The model

Each addition becomes one unit job in the [one-minute warm-up pool](../recursive/flux.md#what-is-measured), not the host's allocator. After arrivals, let $j$ be the queue, $d=\lceil j/2\rceil$, and $n$ the preceding pool size. A band of $s$ keeps up to $s$ workers above demand: $n'=\min(\max(n,d), d+s)$. A floor, when active, raises this target to at least one. Only surviving workers are ready, so the minute serves $\min(j,n,n')$. Charge every held worker (including idle and warming), each job left waiting, and each worker started or stopped. All pools start empty, drain the queue and release all workers at the same unit prices. A zero movement price does not make waiting or idle time free.

- **Band 0 / 1:** fixed throughout. Band 1 retains capacity; it does not start a spare to fill an empty pool.
- **Floor 1:** band 0 with at least one worker even before the first arrival.
- **Gap pulse:** band 0, except in an empty pool with an empty queue: prepare **once** when the empty minutes since the latest occupied minute equal the last completed gap. The next minute either uses that worker or releases it.
- **Pick minute / day:** choose the cheaper of bands 0 and 1 on the **preceding** 1,440 minutes, at each new minute or each UTC midnight. The actual pool carries its own workers and queue, not the scored pool's state.

## What a speculative start costs

At movement price $\mu$, the extra bill over band 0 is $\Delta C=\Delta r+\Delta q+\mu\,\Delta m$, where $r$ counts worker-minutes, $q$ counts waiting job-minutes and $m$ counts starts and stops ([work and prices](../../atlas/host.md#host-cost-1--work-adds-and-prices-read-it)). An isolated preparation followed by an empty minute costs one worker-minute and two moves. A hit is not its mirror image.

Let four jobs arrive together after one quiet minute, with no further arrivals. Compare band 0 starting cold with the same rule starting **one worker** in the quiet minute. Both drain the batch and shut down:

| Rule | Workers each minute, from preparation through shutdown | Jobs still waiting after service | $(r,q,m)$ |
|---|---|---|---|
| Cold | 0, 2, 2, 1, 1, 0 | 0, 4, 2, 1, 0, 0 | (6, 7, 4) |
| Prepared | 1, 2, 2, 1, 0, 0 | 0, 3, 1, 0, 0, 0 | (6, 4, 4) |

One earlier service slot saves **three waiting job-minutes**: the shorter queue carries into later minutes. Rent and moves tie. Even if this hit comes with two isolated misses, the combined difference is $(2,-3,4)$, so preparation wins below $\mu=1/4$, ties there and loses above it. Miss frequency alone cannot price the rule. To test the timing signal rather than the number of bets, compare it with blind placements of the same number of effective preparations at the same prices.

Similarly, if band 1 avoids moves relative to band 0, its bill is lower when $\mu>(\Delta r+\Delta q)/(-\Delta m)$. If their move counts tie, changing $\mu$ cannot separate them. To price a rule that switches bands, count the moves it actually makes.

## What is a readiness hint worth?

Run `cargo run --locked --offline --example flux -- --hint`. Four jobs arrive at tick 2. Every arm starts empty, uses band 0 and can start one worker in an otherwise empty minute. A pulse names that minute; it cannot make the worker ready until the next one. The optional read costs a fee **on issue**, even if nothing useful arrives. Ordinary dispatch is common to all arms.

| Read issued at tick 0 | Delivery → permitted start | Rent | Wait | Moves | Reads |
|---|---|---:|---:|---:|---:|
| No purchase (masked) | none | 6 | 7 | 4 | 0 |
| Purchased, missing | none | 6 | 7 | 4 | 1 |
| Purchased, late | 2 → 1 (expired) | 6 | 7 | 4 | 1 |
| Purchased, timely | 1 → 1 | 6 | 4 | 4 | 1 |
| Blind placement | 0 → 0 | 7 | 7 | 6 | 1 |

The blind pulse makes the same number of effective preparations at the same read price but always starts at issue, without looking at arrivals. Its worker stops at tick 1, too soon to help. This is a timing control, not another forecast. With waiting priced at one, the timely read ties no purchase at a fee of three; a missing or expired read buys no service at any fee.

Issue reads at ticks **0, 8 and 16** on the same arrivals, with the same delivery offsets. Now two timely pulses prepare for jobs that never come. Through shutdown the timely arm uses $(r,q,m,h)=(8,4,8,3)$ against $(6,7,4,0)$ for no purchase; the three blind starts use $(9,7,10,3)$. At unit rent and wait prices, move price $\mu$ and fee $f$ per read, the timely arm's extra bill is $2-3+4\mu+3f$. At $\mu=1/4$ both physical bills are 14: any positive read fee favors no purchase. The executable prices each component in quarters so both ties are exact.

These are prices for the specified arrivals and pulses, not estimates of how often a host will receive a useful hint. A [dry-run receipt](../../proofs/advisory.md) does not establish that a worker is eligible, starts, or becomes available. Holding an existing worker buys something else.

## Keep the last worker for a finite time

Preparing a new worker during silence and delaying a stop are different decisions. Keep band 0 while work is queued. Once the queue and current arrivals are empty, keep **one already started** worker for up to $H$ idle minutes, then release it. Never create one in an empty pool. Immediate release and indefinite retention differ from this rule only in the timeout.

**Derive a timeout without fitting a workload.** Start with one ready worker. Suppose there are $g\ge1$ idle minutes, then exactly one job, then shutdown. Keeping the worker costs $g+1+\mu$: rent for the gap and service, then one stop. Stopping now costs $3+3\mu$: stop, restart, stop; pay for warm-up and service, and for one waiting minute. The two tie at $H=2+2\mu$. Keeping through minute $H$ is as cheap as stopping if the one job arrives immediately afterward; if the gap exceeds $H$, the timed rule spends $H$ more than immediate release. This bounds speculative **rent**; it requires no knowledge of the next arrival. The isolated calculation is not a theorem about a queue: a returning batch waits longer behind a restart than a single job, so the same gap can favour keeping when more work returns.

[Lu and Chen, §III-C, equation (12), and §IV-A](https://arxiv.org/html/1112.0442v2)
split the offline energy problem into idle gaps under last-empty-server-first
dispatch. With fixed running power $P$, fixed stop and restart costs and
service beginning at arrival, they compare $Pg$ with the cost of one
stop–restart pair. In the one-worker case above, take unit rent, waiting
price and move price ($\mu=1$). Both choices pay for service and the final
stop. Without warm-up or waiting the gap threshold is two minutes. One
minute of paid warm-up and one minute of job waiting raise it to four:

| Idle gap (minutes) | 1 | 2 | 3 | 4 | 5 |
|---|---:|---:|---:|---:|---:|
| Keep minus release, energy only | −1 | 0 | +1 | +2 | +3 |
| Keep minus release, with warm-up and waiting | −3 | −2 | −1 | 0 | +1 |

At three minutes the energy comparison says release, but the service bill
says keep. Use the gap calculation to price one eligible spare, not the
paper's competitive ratio to bound a queue's service bill. The host still
has to establish that it can release and restore that worker.

If work always waits, the quiet-gap trigger never fires; with an inherited queue, timed hold and immediate release [tie at move price 16](../recursive/soaked.md#what-still-changes-service), and choosing a different spare still changes service.

## Testing for clumping

Do not assume independent arrivals. Partition the minute counts, silence included, into disjoint windows of widths $w=1,2,4,\ldots$ and fit the slope of $\log_2\sqrt{V(w)}$ against $\log_2 w$. Independent, identically distributed minute counts give slope $\tfrac12$, because the variance of a sum of $w$ independent counts grows as $w$. Compare the slope and the variance/mean ratio with three randomizations: whole minutes shuffled, events scattered within each actual clock hour, and events scattered within each weekly hour slot. Read gaps between occupied minutes as a tail: if it does not shrink by a constant factor per doubling, a weekly schedule misses both short bursts and long silences. Conditioning on the actual hourly total describes structure but is not a predictor, since that total is unknown until the hour ends. Separate archives with similar whole-range slopes need not share an exponent; fit the short and long ranges separately before inferring one.

### Do matched totals define a workload control?

**Only after choosing what gets equal weight.** Give queues A and B
three jobs each over three minutes with two jobs per minute. The
counts for A are $(1,1,1)$ or the six permutations of $(0,1,2)$;
B gets the complement in each minute. Uniform tables mix both queues
in every minute with probability $1/7$.

Instead number the two arrival positions within every minute and
choose uniformly which three of the six positions go to A. A table
with A-counts $x_1,x_2,x_3$ now has $\prod_j\binom{2}{x_j}$
histories. The all-mixed table has eight; each of the six others
has two. Its probability is $8/20=2/5$. Before either replay, if a
test returns one unit only on an all-mixed workload and costs $1/4$
on every attempt, buy it under the uniform history law and decline
under the uniform table law. Neither law is inferred from the margins.

Forbid A in minute one by setting that cell's cap to zero. Only
$(0,1,2)$ and $(0,2,1)$ survive, with two histories each. Forbid A in
minute two as well and no table can place its three jobs in the one
remaining minute. An empty feasible set has no uniform draw.

[Exact Uniform Sampling, Theorem 1.1](https://raw.githubusercontent.com/openai/math/d8a83e95f2784780115951f4e26343f0de305676/preprints/Exact-Uniform-Sampling-of-Contingency-Tables-with-Arbitrary-Margins-September-24-2026/main.pdf)
samples unrestricted tables with equal-total margins uniformly in
expected polynomial bit time; its bounded-time alternative controls
total variation. Its exact guarantee does not cover forbidden cells.
[Cell-Bounded Contingency Tables, Theorem 1.1](https://raw.githubusercontent.com/openai/math/d8a83e95f2784780115951f4e26343f0de305676/preprints/An-FPRAS-for-Cell-Bounded-Contingency-Tables-September-24-2026/main.pdf)
gives a relative approximation to the number of capped tables with
specified confidence, and returns zero on infeasible inputs on every
run. Section 8 derives approximate sampling separately. A count
estimate itself is not an exact sampler or a law on event histories.
For this small control, enumerate tables and labelled positions
directly; no approximation, workload replay or policy deployment is needed.

## Can a real midpoint correct the next count?

Split time into pairs of minutes. Let $x$ be the first minute's observed count and $y$ the second's hidden count; commit a nonnegative real forecast before revealing $y$. With $T$ the sum of the previous three pair totals and $D$ newest minus oldest, a three-point line predicts $u=(8T+21D)/48$ and $v=(8T+27D)/48$ for the two minutes, and gain $g$ predicts $\max(0,v+g(x-u))$. Full correction $g=1$ equals $\max(0,x+D/8)$: its extra information is the arrival count, not a replay.

**Squared loss rewards calibration, not paired wins.** On sparse counts most second minutes are zero, so zero, repeat and full correction can win most individual pairs while a least-squares line $y=a+bx$, fit on previously scored pairs only, still has the lowest mean squared error: it trades small false positives on quiet minutes for less error on the occupied ones. Choose the target loss first, then the predictor.

**Adaptive depth must earn its state.** A reader that keeps decayed squared errors of its children and follows the lowest can be stacked, and the half-lives of a level can be spaced by $(1,\rho,\phi,2)$ or evenly by $(1,4/3,5/3,2)$. Depth one has the same outermost half-life and leaves either way, so the spacings can differ only from depth two. Credit a deeper level only if it beats the level below and the same-depth evenly spaced ladder on separate workloads; a switch of child that never changes the outgoing value adds four sets of decayed errors per level and buys nothing.

### Does long-run coverage protect a short change?

[Gibbs and Candès, (2) and Proposition 4.1](https://arxiv.org/html/2106.00170)
update a miscoverage setting after the outcome arrives:
$a_{t+1}=a_t+\gamma(\alpha-e_t)$, with $e_t=1$ for a miss and zero
otherwise. For $a_1\in[0,1]$, fixed $\gamma>0$ and a nondecreasing
quantile rule extended by $-\infty$ below zero and $+\infty$ above
one, the settings stay bounded. Summing the update gives
$\bar e_T-\alpha=(a_1-a_{T+1})/(\gamma T)$. The guarantee is for
average empirical miscoverage, not coverage at a particular deadline.

**A switch can take all the misses.** Use a frozen forecast of zero,
absolute residual scores and the declared quantile $Q(p)=p$ for
$0\le p\le1$. Before seeing each outcome, issue the interval of
radius $1-a_t$. Set $\alpha=a_1=1/4$ and $\gamma=1/8$; a hit adds
$1/32$, a miss subtracts $3/32$. Give both the adaptive rule and the
fixed $a=1/4$ rule the same outcomes and feedback times: three
zeros, two ones, then three zeros. Only the two ones have deadlines
where an interval miss matters.

| Episode | Misses, either rule | Mean adaptive width | Mean fixed width |
|---|---:|---:|---:|
| Before | $0/3$ | $23/16$ | $3/2$ |
| Changed | $2/2$ | $45/32$ | $3/2$ |
| After | $0/3$ | $13/8$ | $3/2$ |

The adaptive setting returns to $1/4$. Repeating these episodes
keeps both average width and empirical coverage equal ($3/2$ and
$3/4$) while every important deadline is missed. If the changed
episode instead lasts one more tick at outcome $25/32$, the
adaptive radius has finally reached $27/32$ and covers it; the
fixed radius $3/4$ does not. The feedback can help later, not at
the two missed deadlines. Score interval width and misses by
episode before preferring adaptation; this control does not warrant
changing how a worker is started.
