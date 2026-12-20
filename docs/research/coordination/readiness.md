# Did a readiness signal earn a start?

**Pay for the signal, not just the timing gain.** Compare one worker starting on demand, fixed retention and a gap preview. A preview can save waiting while costing more than starting on demand. The bill through shutdown and the number of missed deadlines are separate checks.

```sh
cargo run --locked --offline --features experimental --example readiness
```

The [replay](../../../examples/readiness.rs) applies the [task-arrival model](task-arrivals.md) to **one** eligible worker, charging separately for reads and decisions.

## Decision and clock

At a minute opening the optional adviser sees modeled readiness after any external eviction and release counts from **completed** minutes strictly before the opening. A bin covers `[t,t+1)`; an offer in the bin is not a forecast feature at `t`. Reactive dispatch subsequently sees that bin's offers, serves up to one FIFO job if a worker was ready, and must request a worker when there is demand. An idle request may start or retain one worker; a new start cannot serve until the next tick. End-of-bin backlog is charged even during warm-up. Moves count actual starts and stops on the modeled path, including external removal and final shutdown, not the number of recommendations. This is an assumed service at discrete times, not a measured latency within a minute.

Six generated workloads start cold with empty history and queue: isolated offer, burst, reversal, delayed feed, empty, and external removal before service at tick 4. Drain with no discretionary preparation. In the delayed case the signal-dependent policies abstain on a stale marker; dispatch still sees actual offers. No policy may drop an offer. Empty blocks have zero misses and report p95 as zero by convention.

* Fixed bands: on-demand starts only for work; band-1 retains an existing ready worker and never starts a spare. Timeout adds hysteresis: start on demand, release when no offer falls in the last `2p+2` minutes. The horizon comes from the [isolated-gap derivation](task-arrivals.md#keep-the-last-worker-for-a-finite-time), not the held-out bill.
* Candidate: retain when the previous bin was occupied; from cold, inspect up to the same horizon for the last two occupied bins. Prepare if repeating their separation would predict an occupied bin **next tick**. Scanning past counts has a price.
* The oracle bound minimizes the common dispatch and physical costs over both permitted choices at every opening, with free foreknowledge. Dynamic programming keeps the cheapest prefix per `(held, backlog)` at a fixed time: futures have the same options, FIFO job-minutes add, and the bill has no age-specific weight. At drain, only mandatory service/release remains. This is not a causal contender or a floor-constrained optimum.
* Price one worker-minute or waiting job-minute at 16 ledger units, a movement at 16 or 256, and each modeled read and decision test at one. These are posted prices, not CPU measurements. All policies pay one common read/test per tick through drain; signal rules pay for their freshness decision and each inspected bin/test; the fixed band pays one readiness test. The gate requires p95 wait (nearest rank) and count waiting longer than one minute no worse than on-demand, **and** a bill within 10% of the cheapest causal rival in every block. Replacing every future bin after the midpoint with more offers, a different eviction and lag leaves all earlier recommendations identical in the executable.

Per-block output gives component totals through drain, the drain portion of the bill, wait tail and misses. To interpret a real readiness signal, join a timestamped eligible worker and preparation action to its ready-by-deadline receipt and actual use.

## Can a due task receipt qualify one ready worker at release?

**Live evidence: NOT RUN.** The test below is a deterministic shadow replay, not a Celery recording. It does not connect to a worker, alter shrink decisions, retain a child or authorize a paired live trial.

**What the pinned sources expose.** In Celery 5.5.3 the [worker strategy](https://docs.celeryq.dev/en/v5.5.3/_modules/celery/worker/strategy.html) emits `task_received` at the **parent consumer** after its initial revoke/expiry check; ETA tasks can go to a timer and rate-limit staging rather than immediately to `task_reserved`. ETA means not before, not observed dispatch. The [event-loop autoscaler](https://docs.celeryq.dev/en/v5.5.3/_modules/celery/worker/autoscale.html) compares reserved requests with pool size and checks keepalive before calling shrink. The [prefork binding](https://github.com/celery/celery/blob/v5.5.3/celery/concurrency/prefork.py) delegates the operation to its pool. [Billiard 4.2.1](https://github.com/celery/billiard/blob/v4.2.1/billiard/pool.py) `shrink` visits inactive children, where `_worker_active` checks cached job assignments; that test alone does not establish readiness. Celery's [asynchronous pool](https://github.com/celery/celery/blob/v5.5.3/celery/concurrency/asynpool.py) admits a child's input queue when the parent handles its `WORKER_UP`. A receipt does not name that child, and none of these sources measures their joined timing.

**Recorder contract at a serialized release boundary.** Record the stock would-stop candidate without changing the selected child or issuing any command. Use only an isolated single-candidate pool for this join: match parent instance, queue and clock epoch on the consumer receipt; match PID **and start generation** on ready-up and the selected child. In the same snapshot independently require ready-up received, no assigned/in-flight work, no shutdown, and the actual stock shrink selection under the configured floor and keepalive. Do not infer those facts from an inactive PID or from a pool total. Capture the current and next review marks, nominal ETA and expiry, any observed revoke, receipt intake and coverage, and subsequent dispatch, child identity, readiness, starts/stops and waits. Producer deadlines need a calibrated conversion into the recorder's monotonic clock with uncertainty intervals; a missing conversion or a journal gap is unknown. The fixture takes those normalized intervals and the snapshot as inputs; it is not a collector or clock calibrator.

A receipt is timely only when it is visible and known received **strictly before** the boundary, and its ETA interval falls entirely after it and no later than the next review, with expiry strictly after the latest ETA. Cancelled and expired receipts cannot qualify. Timestamps straddling a cutoff abstain. A receipt read only after release is a *late* receipt in retrospective scoring; it contributes no information to the earlier decision. Silence is admissible only with complete coverage and does not rule out a task delivered later. A qualified receipt still need not dispatch at ETA or to the same process if the pool configuration changes.

**Model only.** Fork the existing single-worker ledger at the same one-ready, idle release opening in each of nine trials. Charge one worker-tick, waiting job-tick and move at 16 units each; a read and predicate at one each. All arms pay common dispatch work through shutdown. The due arm pays one extra joined read and classifier invocation at each eligible opening, even when it gets no evidence. The blind arm always holds for the same one-review window on that eligibility, not on inactive/unready children. The arrivals include an on-time receipt whose actual dispatch is late and a late receipt whose dispatch is on time. The service floor is all jobs served and none waiting more than one tick. It is met in all three arms; stricter same-tick service would distinguish them.

| Model arm | Holds | Same-tick jobs | Reads / predicate calls | Bill |
| --- | ---: | ---: | ---: | ---: |
| Release | 0 | 0 | 55 / 55 | 1,070 |
| Blind hold | 9 | 2 | 55 / 55 | 1,086 |
| Due receipt | 2 | 1 | 64 / 64 | 1,056 |

The 14-unit improvement over release buys no license to change policy: both hit rates and prices are fixture inputs. Excluding the priced observation, the due arm saves 32 units against release, so at nine eligible boundaries it ties when the extra read/decision pair costs \(32/9\) units; decline on a tie or if a service floor fails. Real qualification needs the matched pre-boundary receipt **and** the independent ready/idle selection on an authorized capture, including negative and failed joins. Replay: `cargo test --locked --offline --features experimental --example readiness due_receipt`.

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

## What can be issued without scheduling authority?

The [dry-run adapter](../../../examples/readiness_advisory.rs) applies the [HOST.ADV.M/G projection and version checks](../../proofs/advisory.md). It displays one valid receipt two ticks after observation and refuses missing, stale, superseded and disabled readings. It has no interface for starting or moving a worker.

## Can the worker choose its own hold boundaries?

Run `cargo run --locked --offline --features experimental --example readiness -- --gap-boundaries`.
This separate synthetic replay changes only the menu of hold lengths. One arm compares zero, the incumbent and each observed positive gap and block span. Between those boundaries, extending a positive hold cannot reduce its bill for the completed gaps: only covering a gap avoids a restart, and only spanning a block removes the age reads. Ties keep the incumbent. Three controls apply the same minimization on every first, second or third golden rung.

All arms start from the tariff’s break-even hold and learn only after an offer closes a positive gap. Each tape has nine cold 120-minute blocks. One stays at five empty minutes between scheduled offers; the other shifts to nineteen for its middle three blocks and returns to five. Boundary bursts exercise the shared FIFO drain. The output separates service and waiting from the cost of collecting evidence, updating the ledger and choosing a hold. The cheapest fit to past gaps does not by itself pay for those operations or guarantee a future deadline.

**Keep the fixed grid on these tapes.** On the steady tape, observed breakpoints and every third golden rung served the same jobs with nine deadline misses, but the total bills were 30,866 and 27,994. On shift-and-return, observed breakpoints cut the service bill from 22,266 to 21,555. Updating and selecting them raised the total from 27,196 to 29,641, and misses rose from nine to twelve. These are modeled tariff units, not CPU timings.
