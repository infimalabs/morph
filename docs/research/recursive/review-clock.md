# When to review a spare-worker setting

These experiments keep the [carried pool, service rule and movement prices](flux.md#what-is-measured) fixed while changing how the host chooses its setting. The [matched-gap control](repeated-bands.md#chosen-again-from-the-minutes-just-past) changes scoring memory and polling interval together. After [preparing the recordings](../../README.md#replay-recordings), run `cargo run --release --example flux -- --changes` for the full-week controls; the two prospective experiments below give their own commands.

If the host grant makes all the spare settings issue the same command, these review choices cannot save service costs. The [continuous-service replay](soaked.md#when-five-choices-become-one) checks that case; polling and recomputation are still distinct costs.

## Decide every minute without judging on just one minute

The preceding comparison changes two things together: how often to decide and how much history to use. Fix the clock at $g$ minutes and score each station on $[\max(0,t-L),t)$ at decision $t$. No arrival or charge from minute $t$ enters the score. Use the available prefix rather than delaying the first decision until $L$ minutes have passed. Start at 15 spare, use the first station on a tie and carry the same pool through the last job. Only the ranking window changes.

| Lookback $L$ at a one-minute clock | Total bill across 16 cases | Difference from best held, summed | Cases cheaper than deciding and looking back every 240 minutes |
|---:|---:|---:|---:|
| 1 | 6,262,884 | +1,878,240 | 1 |
| 5 | 5,491,575 | +1,106,931 | 1 |
| 15 | 4,878,252 | +493,608 | 2 |
| 60 | 4,497,108 | +112,464 | 6 |
| 240 | **4,380,078** | **−4,566** | **16** |
| 1,440 | 4,388,874 | +4,230 | 14 |

On this week, **short memory, not frequent decisions alone, caused the large bill**. With the same 240-minute memory, changing the clock from 240 minutes to one cut the summed bill from 4,434,512 to 4,380,078. All 16 paired cases improved. These are sums of worker-minute bills, not sums of rounded percentages or a claim that the scenarios occur equally often in production. Each case has its own hindsight held comparator; their bills sum to 4,384,644.

The 240-minute window is the best **tested** one-minute-clock window in aggregate, not an inferred default for future weeks. In 11 cases it was the first minimum; in five a full day was. No fee for selection or changing a setting is included. The mean saving per additional decision at matched 240-minute memory is only $54{,}434/[16(10{,}079-41)]$, about 0.34 worker-minutes. Greater polling cost alone would reverse the aggregate comparison. The `flux` command prints changes, bills and both hindsight comparisons for clocks of 1, 5, 15 and 60 minutes and every tested lookback at least as long as the clock. Equal windows use the original chosen-again table.

### Can equal arrival counts justify keeping the last choice?

**Equal arrival counts hid a different choice at 42 reviews without saving any shadow simulation.** Across the 16 scenarios on the same week, the check skipped 6,640 of 161,264 rankings. It tied the service bill in ten scenarios and cost more in six (60 worker-minutes more in total). With three minutes of warm-up and a move price of 16 it skipped 415 rankings without missing a choice. At zero warm-up and a move price of 4 it skipped the same 415 but missed twice and ran up 20 extra worker-minutes.

In the same `flux` run, the `quiet` rows keep the 240-minute history and check every minute. Rank normally until the window first slides. Afterwards, if the entering and expiring arrival counts agree, keep the allowance without ranking; otherwise rerank. The check uses only completed minutes. Equal counts preserve the window total, not its ordered demand or what each station paid: the same arrival can land on different waiting queues and ready crews. `missed-minutes` counts skipped reviews where the full ranking would have picked a different allowance, not missed jobs or distinct changes; `first-miss` gives the first such minute. The working pool in each arm still drains its own queue. No fee is charged merely because the oracle wanted another setting; the consequence is the resulting difference in the paid time, waiting and movement bill.

Both arms need five shadow steps per completed minute used by the last ranking if they keep the scores current throughout. The cheap test alone does not erase those updates. For each `quiet` row let $n$ be `checks`, $r$ be `ranks`, and $D$ be `delta` (gated minus always service). At fee $g$ per check and $e$ per ranking, use the gate only if $D+ng-(n-r)e<0$. A common charge for the same `shadow-steps` cancels; give actual allowance switches a separate fee if the host pays it. The count of simulated steps is not CPU time, and the comparison does not justify changing the host on an untested week.

Across these scenarios, at zero check and switch fees, a ranking must cost more than $60/6640$ worker-minutes for the gate to beat ranking every minute. A simpler alternative is to rank every five minutes: at the same 240-minute history its service bill was 4,380,661, against 4,380,078 at one minute. At the same ranking price and no check fee, the gated one-minute clock beats both periodic clocks only for $60/6640 < e < 523/122384$—an empty interval. The comparison does not favor the gate over the simpler choice of clock at any such price.

### Can the cheaper week lose most days?

**Yes: the narrow band costs 60 instead of 81, loses four of seven
days, and misses a one-minute wait limit.** Use seven seven-minute
days, with one job at minutes 1 and 6 (zero-based) of each of the first
four days and one at the last minute of the week. Start both pools
empty and carry workers, readiness and FIFO jobs across every midnight.
Hold zero spare or freeze the cheaper of zero and one spare on the
separate training tape `(1,0,0,0,1,0)`. Both use the same two-minute
clearing band, one minute to hire, and prices of one per worker-minute
or job-minute waited and two per worker started or stopped.

Training at zero spare costs 14 including release. The alternative
scores 14 and 11 in its two simulated pools, so it freezes one spare
before the week. Charge both arms the actual training bill of 14 and
the trained arm one more unit per simulated minute (14 in all, including
the two simulated releases). No alternatives run during scoring.

| Spare workers | Daily bills, including drain and release on day seven | Week | With training and simulations | Longest arrival-to-service wait |
| --- | --- | ---: | ---: | ---: |
| 0 | 11, 8, 8, 8, 3, 0, 8 | 46 | 60 | 2 minutes |
| 1 | 9, 7, 7, 7, 7, 7, 9 | 53 | 81 | 1 minute |

The first different action comes at minute 3 of day one: zero spare
releases the ready worker and one spare retains it. Demand carrying
past midnight does not start a new pool. With the final minute's
reading delayed one minute, each rule holds its last headcount; the
next fresh snapshot supersedes the late one. The waiting job in the
narrow pool is served two minutes after it arrived, then the worker
is released. Make that report timely and the narrow week costs 45
with longest wait one: the wait promise no longer reverses the choice.
This is a generated counterexample, not a forecast of which policy
wins on a different week or prices.

The [replay](../../../examples/flux/tests.rs) compares every command
and minute's rent, waiting and movement with the stepwise run. It may
skip a physical update only with no jobs waiting or arriving, no
warming workers and no headcount change. It still books the rent and
checks each new reply; a silent tick with a new job is not quiet.
`cargo test --locked --offline --example flux a_cheaper_week_can_lose_most_days_and_miss_the_wait_limit`

### Does training a timeout pay through a reversal?

**Not at one unit per simulated minute.** A fixed timeout trained on
earlier jobs saves 14 units against a last-gap rule on new jobs, but
training it costs 38. On steady sparse work, release immediately instead.
These are generated jobs for one interchangeable worker, not a live trial.

Use the [hold comparison’s four-minute timeout](../coordination/hold/README.md#definitions)
at move price one. Here the timeout counts **idle minutes after service**.
Take a job before deciding whether to release. Starting cold takes a
minute. Pay 16 per worker-minute, job-minute waited, start or stop, plus
two per tick to read demand and check the target. The last-gap rule pays
two more per arrival to read and test the preceding arrival time. It
allows one idle minute if that gap was at most two minutes, otherwise
none, including at the first job.

Every arm pays 248 for training-day service under the existing timeout:
jobs at minutes 0, 2, 4 and 6 of twelve. Only the fitted arm simulates
timeouts 0, 1 and 4 (bills 216, 200 and 248). Charge 36 simulation ticks
and two comparisons, not three more physical pools. Freeze the cheapest
timeout, breaking ties toward shorter holds. Start the test empty.

On days 1 and 3 offer one job at minute 0. On days 2 and 4 offer one
every even minute. On day 5 offer one only at minute 11. Carry state
across days. Bill the last job's service and final release to day 5.

| Rule | Daily bills | All in | Starts / late jobs | Idle minutes | Unused holds |
| --- | --- | ---: | ---: | ---: | ---: |
| Immediate | 104, 312, 104, 312, 108 | 1,188 | 9 / 9 | 0 | 0 |
| Existing four | 168, 248, 120, 248, 172 | 1,204 | 4 / 4 | 21 | 3 |
| Trained one | 120, 248, 72, 248, 124 | 1,098 | 4 / 4 | 12 | 3 |
| Last gap | 106, 260, 74, 260, 126 | 1,074 | 4 / 4 | 11 | 2 |

The deadline is same-minute service. Every rule misses it at least once;
worst wait is one minute. Count a false hold once when an idle spell
ends in release without reuse. For recovery, time the first new job
from arrival through its service tick: on days 2–4 the delays are
1, 0, 1 minutes except for immediate release (1, 1, 1). This does not
promise sustained service. No rule requests operator time (zero modeled
minutes, no measured saving).

At a simulation price of $(14-2)/36=1/3$ the fitted rule ties the
last-gap rule; keep the simpler fixed setting at that tie. On five
copies of day 1, immediate release costs 104 per day and last gap 106
for identical service. Replay `cargo test --locked --offline --example flux a_frozen_timeout`.

## Should the chooser schedule its own next review?

`cargo run --locked --offline --release --example flux -- --review-clock` uses days 1–3 to select a fixed review gap from 1, 5, 15, 60 and 240 minutes and, separately, a fixed spare band from the five stations. Selection minimizes the training bill through drain and release; ties take the first listed. Days 4–7 are the untouched scoring interval, not a second independent cluster. Every test arm receives the **same** workers, warm-up state and queue from running 15 spare through day 3. Jobs and worker state carry across subsequent reviews. All jobs must finish; the last worker release is charged. There is no individual deadline in this workload.

Both timed arms use the same inner chooser: at a review, rank the five station histories by their cost over the preceding 240 minutes. The adaptive clock reviews again in one minute if that choice changes the live band; otherwise it doubles its previous gap, starting at one and capping at 240. It cannot interrupt a scheduled wait on seeing a future arrival. Neither held control reviews. One keeps 15; the other installs the training-selected band at entry and counts that switch if needed.

**Fewer decisions can beat a fixed interval without beating a fixed allowance.** On Google at unit waiting cost and zero overhead, adaptive reviews cost less than the trained interval in 2 of 16 warm-up and move-price combinations and less than the trained allowance in 6 of 16. Neither comparison had ties.

Take immediate starts and charge the same nonnegative fee $e$ in worker-minutes for each allowance decision (`inner`) and timing decision (`outer`). Use `choose-wait=1`. Subtract the alternative’s `bill-at-1` from the adaptive bill, then add $e$ times the difference in decision counts. A negative result favours adaptive reviews.

| Move price | Trained alternative | Adaptive minus alternative | Adaptive costs less when |
|---:|---|---:|---|
| 0 | Every minute | $597-5362e$ | $e>597/5362$ |
| 0 | Hold 10 spare | $335+398e$ | Never |
| 1 | Every five minutes | $-189-878e$ | Always |
| 1 | Hold 15 spare | $-1535+274e$ | $e<1535/274$ |

For example, with free moves `backoff` makes 199 decisions of each kind against 5,760 allowance decisions for `fixed`. That saves 5,362 fees. But `trained-hold` makes neither decision during scoring. A fee high enough to reverse the first loss only deepens the second.

These comparisons keep the policies fixed. For separate fees, add $iI+oO+sK$ to each service bill for inner decisions, outer decisions and setting changes. Training and the five simulated pool updates per minute that both timed policies need are separate costs. The held allowance needs no such updates.

**What if waiting gets more expensive after training?** Keep immediate starts, free moves and the same Google runs (`choose-wait=1`). Charge $w$ per job-minute of waiting. Relative to `fixed`, `backoff` pays for 46 fewer worker-minutes but waits 643 job-minutes longer. Relative to `trained-hold` it pays for 4,314 more worker-minutes but saves 3,979 job-minutes of waiting. It beats both exactly when

$$
4314 + 398e < 3979w
\quad\text{and}\quad
643w < 46 + 5362e.
$$

At $w=2$ and $e=1/4$ it saves 100½ worker-minutes against the fixed interval and 3,544½ against the fixed allowance. Check `bill-at-2` plus the decision fees. Selecting the `choose-wait=2` rows instead would change the decisions, not just their price.

### What if I keep the first choice?

**On Google, reviewing again cut the service bill in 12 of 16 cases but increased waiting in all 16.** The `once` row of `--review-clock` makes the same first decision as `backoff` at the opening of day 4. It ranks only the preceding four hours, unlike `trained-hold`. It keeps the allowance, **not** the headcount. Both pools resize each minute, drain the queue and release every worker.

With immediate readiness and free moves, deciding once cost 131,630 including 23,026 job-minutes of waiting. Reviewing again cost 129,804 including 31,874 waiting. That saves 1,826 at the expense of 8,848 extra job-minutes in queue. It also takes 199 reserve decisions instead of one, 199 scheduling decisions instead of none, and continued updates to five comparison pools. None of that review work is in the bill.

Compare matching warm-up and move rows. `choose-wait` prices a job-minute **when ranking reserves**. `bill-at-1` and `bill-at-2` price the **same completed run**. `first` is the opening allowance; `trained-gap` applies only to `fixed`.

| Waiting price at selection → at settlement | Google: adaptive cheaper than once | Helios Earth |
|---|---:|---:|
| 1 → 1 | 12 of 16 | 16 ties |
| 1 → 2 | 0 of 16 | 16 ties |
| 2 → 2 | 10 of 16 | 16 ties |

On Helios both policies keep seven spares throughout scoring. There is no service saving to pay for another review. These are retrospective comparisons on two particular weeks and the same five reserves, not evidence that switching prices will improve service elsewhere.

## When should a review start from the live queue?

An uninterrupted comparison pool can price its own past, but it cannot
promise what the live crew will finish next. In the two-minute warm-up
control, both live pools hold 15, have none ready, and have nothing
queued. At minute 2 one pool's crew comes due and the other's does not.
On 24 arrivals they leave nine and 24 waiting, respectively; identical
headcounts and the same spare setting do not imply identical service.

`cargo run --locked --offline --example flux -- --retune-spares [PATH]`
compares hold, prefix-trained hold, past-only shadow backoff, and a
review that starts each candidate from the **same** live pool. Without
a file it generates steady, surge, return, quiet and ongoing-release
episodes. Or supply 4–10 lines, each a whole arrival count from 0 to 64,
with optional `#` comment lines. The first three minutes are training
and opening-state preparation. Every arm starts scoring from that same
pool, so its waiting jobs, ready workers and pending start dates agree.
For example, use counts `64, 0, 0, 0, 0, 24, 0, 0` on separate lines
to review during a drawdown. Starts warm for zero or two minutes; worker
stops take effect immediately, including cancellations of pending starts.

At a physical review the scenario repeats the last **settled** arrival
count for three minutes, then clears waiting work and releases the crew.
It keeps only the chosen spare allowance; the actual next arrival enters
the original pool. Both review clocks double their gap when they keep
the setting and reset it to one when they change it. Resuming the
physical rule keeps the last arrival, due minute, backoff gap, allowance,
queue and crew, including pending dates. The shadow arm updates and
charges its five separate hypothetical histories; none are installed.

The bill counts worker-minutes, three units per job-minute waited, and
the shown price per start and per stop. Each comparison minute (including
training and simulated drain/release) and each review adds one unit.
The table shows same-minute deadline misses for arrivals in the scored
window, the first review and the largest complete episode bill. The
offline optimum sees the actual suffix and can choose at every minute;
it is a service-only lower bound, not a deployable reviewer. On the
warm-up-two return trace the live review reduced misses from the held
rule's 134 to 128 and its service bill from 1467 to 1428. Charging its
111 comparison minutes and four reviews brings it to 1543: buy those
reviews only if the service gains justify the overhead. Holding also
wins on the quiet workload, where neither reviewer can finish more jobs.
No fee is a measured runtime.

A two-setting work function with known exogenous losses and symmetric
move cost $c$ can instead keep an absolute bill and clip the post-move
gap to $[-c,c]$ after adding the loss difference. That compression does
not replace the pending-date state in this pool. The
[focused replay](../../../examples/flux/clock_retune_test.rs) compares
the offline score with all legal short schedules and checks the first
review after a checkpoint:
`cargo test --locked --offline --example flux retune`.

## Put the same restraint on the setting itself

The worker controller keeps an integer pool size near the size requested by demand. What if its **setting** also resists change? Start each pool empty with 15 spare allowed. Every 1 or 240 minutes, the same past-only selector requests a station $t$. Four hosts act on that identical request:

- **Raw:** set the allowance to $t$.
- **Reserve:** keep the previous allowance if it lies in $[t,\min(t+2,24)]$; otherwise move it to the nearer end.
- **Step:** move at most one spare unit toward $t$ per decision.
- **Both:** project into the reserve interval, then move at most one spare unit toward that projection.

The reserve of two and the step of one are fixed controls, not inferred optima. A repeated request still gets a step. One step per **decision** bounds the allowance, not starts or stops per **minute**. All arms see the same arrivals, finish every job, and pay through drain. The `flux` command prints worker-minutes, waiting, starts plus stops, evaluations and actual setting changes for all 128 rows. This comparison uses **total bills**, not the stitched reference.

| Decision interval | Control | Wins / ties / losses vs raw | Wins / ties / losses vs best held station |
|---|---|---:|---:|
| 1 minute | Reserve | 16 / 0 / 0 | 1 / 0 / 15 |
| 1 minute | Step | 16 / 0 / 0 | 2 / 0 / 14 |
| 1 minute | Both | 16 / 0 / 0 | 3 / 0 / 13 |
| 240 minutes | Reserve | 13 / 0 / 3 | 3 / 0 / 13 |
| 240 minutes | Step | 13 / 0 / 3 | 7 / 0 / 9 |
| 240 minutes | Both | 12 / 0 / 4 | 5 / 0 / 11 |

Each row spans four warm-ups and four move prices. The best held station is picked **after** the week and never retunes. The combined rule helps against an overreacting selector without generally beating that fixed reference. At 240 minutes, warm-up 3 and move price 4, it costs **1,536 more than raw** before charging to evaluate it.

**More setting changes, fewer workers moved.** At one minute, warm-up 10, move price 16, raw made 4,014 setting changes and 18,397 worker moves. Both made 6,040 setting changes but only 9,099 worker moves. Paid time fell from 252,102 to 232,749; waiting fell from 220,974 to 119,326. The total fell from 767,428 to 497,659, still 162,400 above the best held station. If $e$ is the extra cost of evaluating level two and $f$ a common fee per actual setting change, both in worker-minutes, the combined rule beats raw here exactly when $10{,}079e + 2{,}026f < 269{,}769$. With no evaluation fee the switch fee must be below about 133.15; with no switch fee the extra evaluation must cost below about 26.77. These are break-even prices, not measured CPU costs. The common first-level selection cost cancels **against raw**, not against a fixed station. Stop adding levels unless a new one earns its own overhead on independent demand; this single week does not establish that.

## Which settings are worth choosing again tomorrow?

Run `cargo run --locked --offline --release --example flux -- --daily-knobs`. The [six one-setting comparisons](../../../examples/flux/knobs.rs) change a single host choice at a time. Each morning on days 2–7, select the candidate whose uninterrupted shadow pool cost least **yesterday**. Ties go to the first listed candidate, the fixed control. The working pool starts day 1 on that control and carries its own queue and warming workers across changes; it never takes over a shadow pool. Both bills exclude day 1 and include clearing the final queue, without a forced retirement.

| Setting (fixed first, then alternatives) | Daily selection: cheaper / tied / dearer | Selected minus fixed, range over 16 bills |
|---|---:|---:|
| Clearance horizon, minutes: 2, 1, 4, 8, 16 | 1 / 12 / 3 | −10,241 to +8,956 |
| Spare allowance, workers: 15, 7, 10, 20, 24 | 11 / 2 / 3 | −125,320 to +464 |
| Growth limit: none, ×1, ×1.25, ×1.5, ×2 | 6 / 2 / 8 | −40,298 to +746 |
| Release limit: none, ÷1, ÷1.25, ÷1.5, ÷2 | 13 / 0 / 3 | −5,882 to +43 |
| Interval between spare decisions, minutes: 1, 5, 15, 60, 240 | 3 / 0 / 13 | −320 to +3,646 |
| Scoring history, minutes: 240, 1, 5, 15, 60, 1,440 | 3 / 0 / 13 | −355 to +2,608 |

**What stays fixed.** For the first four trials the reference is horizon 2, spare 15 and no rate limits. A growth factor of 1 permits adding one worker per minute; a release factor of 1 prevents shrinking. For the clock trials the reference polls every minute on the previous 240 minutes, choosing among the five spare allowances at horizon 2 with no rate limits. A poll at minute $t$ uses the uninterrupted station bills through $t-1$, over the available history at startup. Changing the interval does not change the scoring window, or vice versa. These are explicit reference policies from the earlier comparisons, not six universal defaults. The 1,440-minute outer clock, candidate menus, first-on-tie rule and day-1 fallback are fixed **experiment choices**; this trial does not learn them. The other numerical grids in the single-change and random plans are stimuli, not runtime settings in this comparison.

**What is not a knob.** The 10,080 minutes and 150,331 arrivals are trace data. One job per ready worker per minute, warm-up (0, 1, 3 or 10), service order and the price per worker moved (0, 1, 4 or 16) are plant and accounting assumptions held equal between policies. No guessed CPU price is folded into a worker bill. The output shows the number of daily scores, additional shadow worker-minutes **simulated** as minute steps (not paid capacity), inner polls on those shadows, polls of the selected clock and actual changes of the selected setting. A five-candidate chooser examines 30 day bills and runs 34,560 extra shadow steps beyond its fixed comparator on days 1–6. The six-memory chooser examines 36 bills and runs 43,200 extra steps. Each inner poll scores five stations; both clock controls also need the same five station histories (50,400 minute steps for the week).

**Decision.** Keep horizon, growth limit and both clocks fixed as defaults: daily selection did not win most cases. Test automatic spare and release selection on another week before replacing their fixed controls. They show the strongest evidence here but both lose in some cases, before paying for selection. At warm-up 10 and move price 16, daily spare selection cuts the bill from 418,822 to 293,502; daily memory selection raises its own clock control’s bill from 294,672 to 296,280. The winner against one fixed reference need not be the best fixed choice, let alone the best possible controller. No new caller settings or kernel defaults follow from one week.

## What is another settlement wake worth?

Count actual starts, including idle inspections, not timer expirations. One inspector busy for 1.4 ms cannot start every millisecond. These are synthetic deadlines, not rescaled worker minutes.

On the same FIFO arrivals and dispatch rules, compare policies meeting the same service floor. With base bills $b_i$, wake counts $n_i$ and wake price $w$, the bills $b_i+wn_i$ cross at $(b_2-b_1)/(n_1-n_2)$ for unequal counts. Only nonnegative crossings matter for a fee. Equal counts leave the original difference at every price.
