# Did a readiness signal earn a start?

**An early task receipt doesn't guarantee a ready worker.** It can
justify keeping one, not promising a slot. Compare missed deadlines
and the full bill through shutdown: a preview can save waiting and
still lose to starting on demand.

```sh
cargo run --locked --offline --features experimental --example readiness
```

The [replay](../../../examples/readiness.rs) applies the [task-arrival model](task-arrivals.md) to **one** eligible worker, charging separately for reads and decisions.

## Decision and clock

At minute $t$ the adviser sees readiness after eviction and only
**completed** release bins. Dispatch sees offers in $[t,t+1)$, requests a
worker for demand and serves at most one FIFO job if ready. An idle
request can retain or start one worker. A start serves no earlier than
$t+1$; charge end-of-bin backlog even during warm-up. Count actual moves,
including eviction and shutdown, not requests.

| Rule | What can trigger preparation? |
| --- | --- |
| On demand / band-1 | Both start only for work; band-1 keeps the ready worker. |
| Timeout | Start on demand. Release after `2p+2` empty minutes from the [isolated-gap calculation](task-arrivals.md#keep-the-last-worker-for-a-finite-time). |
| Gap preview | Keep after an occupied bin. From cold, scan that horizon for the last two occupied bins; prepare if their spacing predicts work next tick. |
| Oracle bound | With free foreknowledge minimize common dispatch and physical costs. At fixed time only `(held, backlog)` matters: FIFO job-minutes add without age prices. Keep the cheapest prefix per pair. This bound ignores service floors. |

Start cold with empty history and queue for isolated, burst, reversal,
delayed, empty and tick-four eviction cases. Never drop work; drain
without discretionary preparation. Stale signals silence the adviser,
not dispatch. Replacing future offers, lag and eviction after the
midpoint leaves earlier recommendations unchanged.

Price worker- and waiting job-minutes at 16, moves at 16 or 256, reads
and tests at one each. Charge the common dispatch read and test through
drain, plus freshness, each inspected bin and test, or the band's
readiness test. Require both nearest-rank p95 wait and misses (wait over
one minute) no worse than on demand, and a bill within 10% of the cheapest
causal rival in **every** block. Empty p95 and misses are zero. The replay
reports components and drain separately; these aren't CPU or subminute
latency measurements.

## Can a due task receipt qualify one ready worker at release?

**An early receipt can dispatch late; a late receipt can dispatch on
time.** Only the former can inform this release. This generated comparison
holds no real worker and supplies no live evidence or authority.

**What the pinned sources expose.** In Celery 5.5.3 the [worker strategy](https://docs.celeryq.dev/en/v5.5.3/_modules/celery/worker/strategy.html) emits `task_received` at the **parent consumer** after its initial revoke/expiry check; ETA tasks can go to a timer and rate-limit staging rather than immediately to `task_reserved`. ETA means not before, not observed dispatch. The [event-loop autoscaler](https://docs.celeryq.dev/en/v5.5.3/_modules/celery/worker/autoscale.html) compares reserved requests with pool size and checks keepalive before calling shrink. The [prefork binding](https://github.com/celery/celery/blob/v5.5.3/celery/concurrency/prefork.py) delegates the operation to its pool. [Billiard 4.2.1](https://github.com/celery/billiard/blob/v4.2.1/billiard/pool.py) `shrink` visits inactive children, where `_worker_active` checks cached job assignments; that test alone does not establish readiness. Celery's [asynchronous pool](https://github.com/celery/celery/blob/v5.5.3/celery/concurrency/asynpool.py) admits a child's input queue when the parent handles its `WORKER_UP`. A receipt does not name that child, and none of these sources measures their joined timing.

At a serialized release boundary in an isolated single-candidate pool,
observe the stock selection without intervening. Require both:

* **Worker:** match PID and start generation to ready-up and the child
  selected under the configured floor and keepalive. In that snapshot
  require ready-up received, no assigned or in-flight work and no shutdown.
* **Task:** match parent instance, queue and clock epoch. Receipt and
  visibility must both precede release strictly. The entire ETA interval
  must follow release and end by the next review, before expiry. Exclude
  cancelled or expired tasks.

Use calibrated monotonic intervals; abstain on a missing conversion,
coverage gap or straddled cutoff. Even complete silence doesn't rule out
later delivery. Score dispatch, child identity, readiness, moves and waits
afterward, never as predictors. A changed pool need not use the same child.

Nine generated openings supply the normalized times and one ready idle
candidate. Hold for one review either blindly or on timely evidence.
Charge 16 per worker-tick, waiting job-tick or move, one per read or test,
including common dispatch through shutdown. The due rule pays even for
inconclusive checks. All jobs meet the one-tick wait limit; same-tick
service differs.

| Model arm | Holds | Same-tick jobs | Reads / predicate calls | Bill |
| --- | ---: | ---: | ---: | ---: |
| Release | 0 | 0 | 55 / 55 | 1,070 |
| Blind hold | 9 | 2 | 55 / 55 | 1,086 |
| Due receipt | 2 | 1 | 64 / 64 | 1,056 |

Before nine additional checks the due rule saves 32 units against release.
At two per read/test pair it saves 14. Decline at or above $32/9$ per
pair or if a service floor fails. Prices and hit rates belong to this
fixture; real evaluation needs independent worker and receipt records,
including failed joins.
Run `cargo test --locked --offline --features experimental --example readiness due_receipt`.

## What decides a preview on longer records

`--blocks` reads one cold minute-count block per line on stdin. A
shuffled request that lands on backlog doesn't prepare anyone. Match
**effective starts**, not requests. At low move prices the cost of
scanning can erase a timing gain; at high prices compare a timestamped
[hold](hold/README.md) with on demand on light blocks and keeping one
on heavy blocks.

## HOST-COST-1: additive work, reciprocal prices

**Plain math.** On paths with compatible endpoint state, instrument, clock and units, map each tick to `w` in the nonnegative integer lattice with axes `(reads, tests, idle worker-min, warming worker-min, serving worker-min, waiting job-min, moves)`. Concatenation maps to addition by partition of the disjoint tick set. For a fixed nonnegative price covector `p`, `B(w)=Σ pᵢwᵢ`: distributivity gives `B(v+w)=B(v)+B(w)`. Changing units by a positive diagonal `D` sends components to `Dw` and dual prices to `D⁻¹p`; multiplication cancels each scale. This coordinate change is invertible over the reals, and usable in the integer implementation only if both representations fit exactly. Prices or times from different regimes must not be silently mixed.

**GA.** Embed the lattice in the grade-one space of real `Cl(7,0)` after declaring units; let `eᵢ·eⱼ=δᵢⱼ` in the initial basis. Represent prices by `P=Σ pᵢeⁱ` for the reciprocal basis and work by `W=Σ wᵢeᵢ`. The scalar part `⟨PW⟩₀=Σ pᵢwᵢ`: symmetric diagonal products give the scalar, off-diagonal blades have grade two. Replacing `eᵢ` by `eᵢ/dᵢ` multiplies its reciprocal by `dᵢ`; neither vector nor the scalar changes. No physical movement or causal effect follows from a passive transform. The [checked scorer](../../../src/experimental/readiness.rs) sums integer coordinates and returns `None` on overflow. The example independently adds two scalar bills and re-expresses seven wait-minutes as 28 quarter-minutes with a quarter price. Both computations return 352; no floating-point tolerance is involved.

## HOST-FLOOR-1: why a bill cannot certify a deadline

**Plain math.** For FIFO waits `d`, the deadline count is `#{i : dᵢ>1}`, not a function of `Σdᵢ`. In the runnable on-demand counterexample, offer bins `[0,1,3,0]` and `[0,2,1,1]` produce the *same seven counts through shutdown*, but waits `[1,1,2,3]` and `[1,2,2,2]`. Two jobs miss versus three. Thus there is no inverse from the ledger to deadline compliance; retain the per-offer clock or at least a separately computed miss count for this deadline.

**GA.** Both histories have exactly the same image in the grade-one work space of HOST-COST-1, not merely the same projection on one price vector. Every GA expression of that image alone therefore agrees on them. No choice of reciprocal prices recovers the number of misses. The replay checks this equality and the unequal counts by simulating both histories; this finite counterexample proves the obstruction, not a universal ranking of policies.

## How much can the next repair batch promise?

**Keep the lowest remaining slack at each deadline if the calendar is fixed. Keep the due dates if you might move or restore slots.** These are already identified, independent one-slot repairs, all ready before service starts. Slots are guaranteed and interchangeable; deadlines are inclusive. A promise is made before any slot runs.

Let $S(t)$ count slots through date $t$ and $D(t)$ count repairs due through $t$ on a finite calendar. Sorting repairs by due date and assigning them to the earliest slots works exactly when $D(t)\le S(t)$ at every date. If some prefix fails, its $D(t)$ repairs cannot use any slot after $t$. If every prefix passes, the $k$th slot exists and is no later than the $k$th repair's deadline. For instance, with cumulative slots $(1,2)$, two jobs due on date two can use dates one and two; with both slots moved to date two, any repair due on date one misses that first prefix.

**What is sufficient for the next batch?** Write $L=S-D$ and $H(t)=\min_{u\ge t}L(u)$. If the opening is feasible, a batch with cumulative due counts $B$ fits exactly when $B(t)\le H(t)$ for every $t$. The prefix test gives $B(u)\le L(u)$, and $B(t)\le B(u)$ for $u\ge t$; conversely $H(t)\le L(t)$. Equality is allowed. At date $t$ where two headroom curves differ, put one more job than the smaller $H(t)$ all at that deadline. The larger admits it and the smaller does not. Thus equal headroom means exactly equal batch decisions on the same dates. This describes which states must be distinguished, not their smallest byte encoding. If the opening is already infeasible, no added batch can undo that missed prefix.

**Which changes can be applied after a restart?** For a nondecreasing cumulative count $R$, either remove those slots (only where they exist) or add those ready obligations. With $M$ denoting the suffix minimum,

$$
H_{\rm new}=M(L-R)=M(H-R).
$$

Since $H\le L$, $M(H-R)\le M(L-R)$. For any $u$, choose $v\ge u$ attaining $H(u)=L(v)$. Then $L(v)-R(v)\le H(u)-R(u)$; minimizing over such $u$ in each suffix gives the reverse inequality. This law computes negative margins too: a valid calendar edit need not preserve feasibility. If an operator only accepts edits that preserve promises, refuse a negative result without changing the saved record.

**Moving a slot is not just tightening.** Under $S=(1,2)$ the cumulative due curves $(0,2)$ and $(1,2)$ both give $H=(0,0)$.

| Change | For $(0,2)$ | For $(1,2)$ |
|---|---|---|
| Move the early slot later: $S'=(0,2)$ | Feasible | Misses the first prefix |
| Add a late slot: $S'=(1,3)$ | $H'=(1,1)$ | $H'=(0,1)$ |
| Cancel one common late repair | $H'=(1,1)$ | $H'=(0,1)$ |

In the last two rows a new early repair distinguishes the openings. If **any** cumulative slot calendar may replace the old one, two different due curves differ at some date where one is smaller. Give both openings the calendar equal to that smaller-at-this-date due curve (a legal cumulative slot calendar). It meets its own obligations and fails the other at that date. Thus the due curve is sufficient for anonymous counts and cannot be merged further for unrestricted replacements. It is not enough for **named** cancellation: give jobs X and Y deadlines one and two, then swap their deadlines in the other history. Cancelling X leaves room for one more early job only in the first history. Keep the name-to-deadline association when that command is allowed.

**What the host supplies.** A hoped-for slot is not a promise: one job fits one forecast slot but misses under an allowed zero-slot outcome. To guarantee service across a known family of calendars, test each prefix against the minimum cumulative service over that family; serving ready work in due-date order as slots arrive meets all those promises. With releases, even exact prefix counts are insufficient: one job first available at date two cannot use a slot at date one, though its due date is two. These checks also differ from the [online FIFO reserve promise](../recursive/reserves.md#who-tells-daily-which-jobs-to-serve), which must honor queue position and surviving workers. The [work ledger](../../atlas/host.md#host-floor-1--a-bill-cannot-certify-a-deadline) loses timing in a different direction: equal bills do not determine which waits missed a fixed deadline.

Run `cargo test --locked --offline --test research_witnesses deadline_headroom`. On the [three-date replay](../../../tests/research_witnesses/deadline_headroom.rs) the dense checkpoint is three signed headroom bytes **or** three due-count bytes, excluding the common three calendar bytes. The replay restores either record, compares the next admission after batch and capacity changes including refusals, and uses an assignment search separate from the prefix and due-date rules. More generally, with $T$ dates a dense headroom lookup for one deadline is constant work; a dense batch check, update or rebuild scans $T$ dates. Building headroom from due counts adds a reverse minimum pass after the cumulative slack pass. Flat portions of $H$ can instead be encoded by their change dates and levels, with a lookup among the stored breaks. No memory win follows for the dense fixture, and unrestricted changes need the due record anyway. Keep due counts alone when edits are common or when one scan at admission is cheap; cache headroom only when it saves actual reads.

### Can the saved calendar answer a request with holes in it?

**Yes, if the old jobs have no holes.** Keep one limit per interval of dates. It decides even a mixed batch of new jobs with different acceptable dates, without recovering the old jobs. It need not be smaller or faster than keeping them. The calendar is fixed, all offers are known before service, and every job uses exactly one slot. Each old job can use any date in one contiguous interval; a new job can name any nonempty set of acceptable dates.

For any set of dates $U$, let $L(U)$ be the slots in $U$ minus the number of old jobs whose **entire** interval lies there. The opening is feasible, so $L(U)\ge 0$. Let $B(U)$ count the new jobs whose entire acceptable set lies in $U$. By [Hall's matching theorem](https://doi.org/10.1112/jlms/s1-10.37.26), the batch fits exactly when $B(U)\le L(U)$ for every $U$: any overfull set of dates obstructs assignment, and any deficient set of jobs has an overfull union of allowable dates. Treat each slot as a separate neighbor, including the case of a date with zero slots. Equivalently compare $B(U)$ with $K(U)=\min_{V\supseteq U}L(V)$, since $B(U)$ cannot fall on enlarging $U$. In particular, for nonempty $U$, $K(U)$ is the maximum number of identical jobs that can choose from $U$.

**What to save.** For every nonempty interval $I$, save $H(I)=\min_{J\supseteq I,\ J\ \mathrm{interval}}L(J)$. Order the dates in $U$, cut that list into consecutive nonempty groups, and charge each group $H$ of its span from first to last date. The minimum total charge over these partitions equals $K(U)$; the empty list costs zero.

- A minimizing superset $V$ is a union of disjoint maximal intervals. An old contiguous window contained in $V$ lies wholly inside one component, so the components' slacks add to $L(V)$. They group $U$ in order. Skip components meeting none of $U$: their slacks are nonnegative. Each group's saved limit is at most its component's slack.
- Conversely, choose an interval attaining each group's saved limit and take their union, which contains $U$. These intervals may overlap. The slot count is additive on individual dates, and each indicator that an old window lies wholly in a set is supermodular: containment in both sets counts twice on both sides, but their union can contain a window that neither contains alone. Thus $L(A\cup B)+L(A\cap B)\le L(A)+L(B)$. With $L(A\cap B)\ge0$, the union costs no more than the sum, even with overlapping minimizers.

If $U$ is itself an interval, its containing component pays at least $H(U)$, so $K(U)=H(U)$. If two tables differ at $I$, one more copy than the smaller $H(I)$ of a job allowed all of $I$ separates them. Thus the table distinguishes exactly what arbitrary new batches can distinguish, not necessarily in the fewest bytes. When both old and new jobs are ready on the first date, their allowable sets are prefixes. The limits of those prefixes reduce to the previous suffix minima of cumulative slack; the other entries are unnecessary for that narrower question.

**The missing Tuesday.** With one slot each on Monday, Tuesday and Wednesday, put one old job on either $\{\text{Mon},\text{Wed}\}$ or the full three-date interval. All interval limits agree. Two new jobs each allowed only Monday or Wednesday fit if the old job can use Tuesday; otherwise they do not. The slack of the disconnected set is no longer the sum of its components: the old job can be trapped in their union without being trapped in either piece. A declined batch spends no slots and leaves the saved record usable unchanged. If a batch with holes is accepted, retain its obligations for the next decision; do not just summarize the enlarged opening by interval limits again.

**Cost and replay.** For $T$ dates and $N$ old jobs, count windows by endpoint pairs, then sum counts with start at least $a$ and end at most $b$ to get the obligations inside $[a,b]$. Cumulative slots and a two-dimensional cumulative count give all interval slacks in $O(N+T^2)$ work. Propagate minima from wider to narrower intervals in another $O(T^2)$. The dense table has $T(T+1)/2$ counts versus $N$ pairs of endpoints, with the same calendar. Try every possible last group to query one ordered $k$-date set in $O(k^2)$ work. Scanning all date subsets for a mixed batch of $m$ jobs costs up to $O(2^T(m+T^2))$ with bit masks that fit one word. Keeping the jobs and matching directly avoids that subset scan; for example, with $J=N+m$ jobs, separate slots and $E$ allowed edges, ordinary augmenting paths take $O(JE)$ work once the graph is built.

Run `cargo test --locked --offline --test research_witnesses deadline_windows`. The [three-date witness](../../../tests/research_witnesses/deadline_windows.rs) uses six saved bytes versus one date-mask byte per old job (at most three), before common capacity and record framing. It forms interval slacks by scanning the fixture jobs, and checks grouped limits and mixed batches against direct assignment search, including the next admission after refusal, overlapping spans, no slots and the old window with a hole.

The query uses Morph's [cost-only ordered cover](../../../src/partition/ordered.rs).
It reads each of the $k(k+1)/2$ span charges once, as the specialized
recurrence did, without storing boundaries. Charges still use the
original date endpoints: selecting Monday and Wednesday does not make
the two dates consecutive on the calendar. The general scratch uses
one wide cost and status per selected date instead of $k+1$ byte
costs in the small specialized replay. Direct assignment keeps the
old job windows instead; it handles old windows with holes as well.

## Can a group check deviations without choosing an exemplar?

**One row is not enough.** For equal weights, `00` sees disagreements
`(0,1,1)` against both `00,01,01` and `00,01,10`. Its squared distance
to the mean is $4/9$ or $2/9$: the first fails a $1/3$ limit, the second
fits even at $2/9$. Without the other pair's comparison, withhold.

Count disagreements on the same named binary checks. This **already is**
squared distance $D_{ij}$. For positive weights $w_i$ and $W=\sum_i w_i$,
each member forms $S_i=\sum_j w_jD_{ij}$. Share $B=\sum_i w_i S_i/2$:

$$
V=B/W^2,\qquad \|x_i-m\|^2=S_i/W-V,\qquad m=\sum_i w_i x_i/W.
$$

Expand about $m$: the centered linear term vanishes. The
[squared-loss identity](../../math/bends.md#which-members-set-the-limit-for-one-moving-origin)
makes $m$ the unique mean-square minimizer, not necessarily a member or
minimax center. All three members of `00,01,10` fit within squared
distance $5/9$ of their mean; no member covers all three at that limit.
Agreement proves neither correctness nor permission.

**Bind the snapshot, roster, checks, metric and weights.** Doubling
the weight of `00` in the first group changes its deviation to $1/4$:
reuse the comparisons, not the reduction. Splitting that weight across
identical copies leaves deviations unchanged. Equal roster size alone
doesn't certify coverage.

**Prefer a known exemplar** if that is the question: one comparison
per member. Choosing one instead costs the same gather as the mean:
take the least $S_i$ (break ties by identity) and broadcast that member's
ID instead of $B$. To change exemplar without rereading, keep up to
$n-1$ comparisons per member versus one row total for mean queries.

For $n$ members, compare $n(n-1)/2$ pairs of $k$ checks (here three
pairs of two). Comparing at one endpoint costs one scalar delivery per
pair to share rows. Both reductions take $n-1$ weighted terms per row,
$n-1$ tree deliveries to gather and $n-1$ to broadcast. Neither takes
raw results. Charge any vector transport separately at $k$ bits per
vector, plus scope and framing.

**When is the reference also a sphere center?** The weighted center is
equidistant exactly when the $S_i$ are all equal. For an arbitrary
common sphere, pick a temporary algebraic anchor, not a member to use
as the reference. Its relative Gram matrix follows from the ranges:
$G_{ij}=(D_{0i}+D_{0j}-D_{ij})/2$. With $v_i=x_i-x_0$, solve
$2\langle c,v_i\rangle=D_{0i}$ in the span of the $v_i$ and check
every remaining row. A solution in that span is unique; inconsistency
means no sphere, even in a larger ambient space. Otherwise every
ambient center adds an arbitrary perpendicular displacement to that
solution, increasing the squared radius by its squared length. A
balanced planar circle has the same weighted and in-plane centers;
biased weights move the former but not the latter. A flat four-point
set can be inconsistent rather than merely nonunique in the ambient
space. None of these readings supplies an origin or handedness.

Three unit anchors $(\pm1,0,0),(0,1,0)$ and the fourth point
$(0,-1-\delta,\epsilon)$ give center height
$((1+\delta)^2+\epsilon^2-1)/(2\epsilon)$ for $\epsilon>0$. For
$0<\epsilon\le1/16$, $\delta=0$ and $\delta=\epsilon$ straddle
sphere radius $5/4$ although the midpoint of their squared-range tables
fits both under error $(4\epsilon+\epsilon^2)/2$ per entry. The
equal-weight spread changes by only $(8\epsilon+3\epsilon^2)/16$.
More generally, a per-entry squared-range error at most $e$ changes
$V$ by at most $e/2$ at fixed weights. Withhold a sphere verdict when
feasible completions disagree.

Run `cargo test --locked --offline --test research_witnesses shared_deviation`.
The [generated witness](../../../tests/research_witnesses/shared_deviation.rs)
checks the range-only decisions with independent coordinate calculations,
including a stale reduction, weight splitting, relabeling and a reflected
translation. The [sphere solve](../../../tests/research_witnesses/shared_deviation/sphere.rs)
uses integer Gram determinants and checks all defining equations before
reporting a radius; it assumes the supplied ranges are Euclidean.

## What does one withheld comparison test?

**Test the shape, not just the fit to the known pairs.** Three
noncollinear unit-circle anchors and two sites at squared distances
$5$ and $5/4$ from each anchor give nine exact ranges. Predict the
tenth before measuring it:

| Last distance (not squared) | What the ten exact ranges permit |
| --- | --- |
| $5/2$ | A common sphere in three dimensions |
| $3/2$ | Three dimensions, but no common sphere |
| $2$ | A fourth independent direction is necessary |
| Above $5/2$ | No Euclidean realization |

From squared anchor distances $a,b,c$ the area formula gives
$r^2=abc/(4ab-(a+b-c)^2)$. Both sites project to the circumcenter.
Subtract $r^2$ from their squared ranges for squared heights $h^2,k^2$.
Distinct positive heights along one normal allow only $|h-k|$ or $h+k$;
two normal directions fill that closed interval by varying the angle.
For a sphere in three dimensions with center at signed height $z$,
axial intersections solve $t^2-2zt-r^2=0$. Their product is $-r^2$,
so $hk=r^2$ and only the far endpoint fits. Agreement permits the
model, not a conclusion about how the readings arose.

**When to buy a side check.** Take two anchors distance two apart.
The other sites have squared ranges $(h^2,4+h^2)$ and $(2,2)$ for
$h\ge0$. Subtracting each pair of squared ranges fixes projections
at zero and one along the baseline. Under a planar promise, the final
squared distance can only be $1+(h-1)^2$ or $1+(h+1)^2$.
At $h=2$ these are $2$ and $10$; a reading of $6$ fits neither,
but a third direction allows it. Without the planar promise, an
intermediate value need not mean a faulty instrument.

**For a link limit alone, measure the link.** One exact range at squared
limit $2+h^2$ separates the planar pair for $h>0$ without five anchor
readings, but cannot test their consistency.

For relative side, the five readings leave both answers. One independent
cross measurement with squared-distance error bounded by $e$ guarantees
separation iff $2e<4h$: the two closed bands are then disjoint. Their
midpoint fits both at equality. Withhold on overlap; a copy with the
same unknown bias need not help. Reject the planar model if neither fits.
At $h=0$ the site on the baseline has no side.

Run `cargo test --locked --offline --test research_witnesses holdout`.
The [replay](../../../tests/research_witnesses/shared_deviation/holdout.rs)
checks both families against the completed Gram matrix above. Positive
pivots count independent directions; a negative pivot or a zero
diagonal with a nonzero remaining row rules out a Euclidean fit.
Conversely a positive semidefinite Gram matrix factors into vectors
realizing those distances. Its rank is the **minimum** affine
dimension, not a reading of ambient dimension or orientation.

## What can be issued without scheduling authority?

The [dry-run adapter](../../../examples/readiness_advisory.rs) applies the [HOST.ADV.M/G projection and version checks](../../proofs/advisory.md). It displays one valid receipt two ticks after observation and refuses missing, stale, superseded and disabled readings. It has no interface for starting or moving a worker.

## Can the worker choose its own hold boundaries?

Run `cargo run --locked --offline --features experimental --example readiness -- --gap-boundaries`.
This separate synthetic replay changes only the menu of hold lengths. One arm compares zero, the incumbent and each observed positive gap and block span. Between those boundaries, extending a positive hold cannot reduce its bill for the completed gaps: only covering a gap avoids a restart, and only spanning a block removes the age reads. Ties keep the incumbent. Three controls apply the same minimization on every first, second or third golden rung.

All arms start from the tariff’s break-even hold and learn only after an offer closes a positive gap. Each tape has nine cold 120-minute blocks. One stays at five empty minutes between scheduled offers; the other shifts to nineteen for its middle three blocks and returns to five. Boundary bursts exercise the shared FIFO drain. The output separates service and waiting from the cost of collecting evidence, updating the ledger and choosing a hold. The cheapest fit to past gaps does not by itself pay for those operations or guarantee a future deadline.

**Keep the fixed grid on these tapes.** On the steady tape, observed breakpoints and every third golden rung served the same jobs with nine deadline misses, but the total bills were 30,866 and 27,994. On shift-and-return, observed breakpoints cut the service bill from 22,266 to 21,555. Updating and selecting them raised the total from 27,196 to 29,641, and misses rose from nine to twelve. These are modeled tariff units, not CPU timings.

## How far should neighbors redistribute?

**Try the moves directly on a short menu.** Swapping two loads below
reverses the preferred step without changing spread or even the ordered
edge magnitudes. The price comparison applies **only to feasible moves**.

On a six-site cycle transfer fraction $s$ of each opening load difference
from higher to lower simultaneously. Compare holding, $1/20$ and $3/5$.
Require whole units, enough opening load for **all** outgoing transfers
without spending receipts, and room at every site afterward. The fixture
charges one per unit moved plus the change in summed squared deviations.

### Which measurement changes the recommendation?

Let $x$ be the opening loads, $\bar x$ their mean, and
$(Lx)_i=2x_i-x_{i-1}-x_{i+1}$ with cyclic indices. Define
$I=\operatorname{mean}(x_i-\bar x)^2$,
$E=\operatorname{mean}(x_i-x_{i+1})^2$ and
$F=\operatorname{mean}((Lx)_i)^2$. Every edge debits and credits the
same amount, so the mean is fixed. Expanding the squared norm after
$x'=x-sLx$ gives $I'-I=-2sE+s^2F$: the cross term becomes $E$ by
collecting the two ends of each edge. Set $d_i=x_i-x_{i+1}$. Since
$(Lx)_i=d_i-d_{i-1}$, and $x_{i-1}-x_{i+1}=d_{i-1}+d_i$,
$$
F=4E-H,\qquad H=\operatorname{mean}(x_{i-1}-x_{i+1})^2 .
$$
The second read uses the same neighboring values at the site; it is a
different comparison, not a new scale or a second sensor round.

| Opening in cycle order | $6E$ | $6F$ | Small change in squared deviation sum | Large change | Choice with transfer bill |
|---|---:|---:|---:|---:|---|
| 60, 40, 40, 60, 20, 40 | 3,200 | 9,600 | −296 | −384 | Large |
| 60, 40, 40, 20, 60, 40 | 3,200 | 11,200 | −292 | +192 | Small |

Both total 260 and move six or 72 units for the small or large step.
Even site zero's local loads agree. Only site five's two-hop square
differs (by 1,600, numbering from zero). In the first opening a cap of
45 at site two rules out the large move despite the better aggregate.
Small still fits.

### What can a caller retain?

Bind reports to source and a common opening, ordered cycle, limits
and menu. Each site sends its forward-edge magnitude and square and
locally feasible moves, then optionally the two-hop square. Forward one
hop per round even after choosing: five hops cover the oriented cycle.
Duplicates don't count. On restart keep four summary fields, two source
bitmaps and scope, not peer loads. Unknown membership, changed links or
stale scope invalidate coverage. Recheck the opening and limits before
moving; reports aren't permission.

With complete first reports but partial second reports,
$0\le F\le4E-H_{\rm seen}$, dividing the received sum by **six**.
Each feasible bill is affine in $F$. Take a common winner at both ends
(earlier choice on ties); otherwise wait or try directly. Without site
five's square the two openings still agree on all reports but need
opposite choices. With the large move barred, the first can choose small
without that square.

Both methods read neighbors and test local feasibility per enabled move.
Compare logical traffic including source and scope, not elapsed time:

| Method | Local work | Sends | Words |
| --- | --- | ---: | ---: |
| Direct, one wave | Per move: difference of squares and edge bill, plus feasibility mask | 30 | 120 for one nonzero move, 150 for two |
| Summary with both waves | Two squared comparisons per site | 60 | 240 |

Direct scoring needn't retain trial allocations. Prefer it here unless
an existing scoped summary saves a read. The [independent check](../../../tests/research_witnesses/arrangement.rs)
advances each edge and verifies the full allocations and next decision.

### When does the same summary predict later moves?

The cycle modes $e^{2\pi\mathrm{i}ki/6}$ give eigenvalues
$2-2\cos(2\pi k/6)$, namely 0, 1, 3 and 4. The zero mode is the mean.
For the powers $p_1,p_3,p_4$ in the three remaining eigenspaces,
$(I,E,F)=\sum_{\lambda\in\{1,3,4\}}p_\lambda(1,\lambda,\lambda^2)$.
The three distinct eigenvalues make this system invertible. Under
another ideal linear step only the power changes: multiply
$p_\lambda$ by $(1-s\lambda)^2$. In particular $0\le s\le1/2$ cannot
increase dispersion on this cycle. This is not an authorization to
round transfers or assume the new topology or individual positions from
old powers. The witness includes rotations that move different named
workers, rewiring that separates identical old powers, and two equal-power
openings for which rounding each edge down changes only one allocation.

Choosing the sufficient measurement is not choosing its notation. For
two equal intervals from radii 1 to 2, the sum of squared radial steps
is minimized at $r=3/2$. In the chart $u=r^2$ the step length is
$|\sqrt{u_2}-\sqrt{u_1}|$, so the same midpoint is $u=9/4$.
Charging squared steps in $u$ instead chooses $u=5/2$: a different
objective, not another reading. Discarding calibrated scale is not
an invertible chart change; proportional loads have the same
normalized moments but can straddle an absolute dispersion limit.

```sh
cargo test --locked --offline -p morph-checkout --test research_witnesses arrangement::
```
