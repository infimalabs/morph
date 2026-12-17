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

## What can be issued without scheduling authority?

The [dry-run adapter](../../../examples/readiness_advisory.rs) applies the [HOST.ADV.M/G projection and version checks](../../proofs/advisory.md). It displays one valid receipt two ticks after observation and refuses missing, stale, superseded and disabled readings. It has no interface for starting or moving a worker.

## Can the worker choose its own hold boundaries?

Run `cargo run --locked --offline --features experimental --example readiness -- --gap-boundaries`.
This separate synthetic replay changes only the menu of hold lengths. One arm compares zero, the incumbent and each observed positive gap and block span. Between those boundaries, extending a positive hold cannot reduce its bill for the completed gaps: only covering a gap avoids a restart, and only spanning a block removes the age reads. Ties keep the incumbent. Three controls apply the same minimization on every first, second or third golden rung.

All arms start from the tariff’s break-even hold and learn only after an offer closes a positive gap. Each tape has nine cold 120-minute blocks. One stays at five empty minutes between scheduled offers; the other shifts to nineteen for its middle three blocks and returns to five. Boundary bursts exercise the shared FIFO drain. The output separates service and waiting from the cost of collecting evidence, updating the ledger and choosing a hold. The cheapest fit to past gaps does not by itself pay for those operations or guarantee a future deadline.

**Keep the fixed grid on these tapes.** On the steady tape, observed breakpoints and every third golden rung served the same jobs with nine deadline misses, but the total bills were 30,866 and 27,994. On shift-and-return, observed breakpoints cut the service bill from 22,266 to 21,555. Updating and selecting them raised the total from 27,196 to 29,641, and misses rose from nine to twelve. These are modeled tariff units, not CPU timings.
