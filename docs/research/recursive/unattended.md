# What does the throttle do when nobody attends it?

**On the recorded week the throttle costs 9.07% less than never moving the setting and 0.13% less than the cheapest of five fixed allowances: 7, 10, 15, 20 or 24 spare workers.** The fixed winner is chosen afterwards for each combination of worker warm-up and move price. The throttle loses to that hindsight setting in 7 of 16 combinations, by at most 0.94%. The caller chooses no policy numbers. Counts alone cannot tell the host what waiting costs or how long a worker takes to become ready.

That Google margin is against the **five named allowances**, not every integer in between or below them. Against the [fixed reserves from 0 through 24](reserves.md#what-if-the-reserve-never-changes), the original throttle instead costs 0.26% more in aggregate.

That advantage disappears in the [continuously busy replay](soaked.md): at a binding ten-worker limit, the same five stations all command ten, even before changing the clearance objective. A controller cannot improve the bill by choosing between identical actions.

```sh
cargo run --release --example flux -- --unattended
cargo run --release --example flux -- --unattended COUNTS
```

The first command uses the [prepared Google recording](../../README.md#replay-recordings). The second replays the caller's file: one whole number of jobs per line, one line per minute. That is a unit contract, not unit inference. Each prints one report. The sensitivity command below accepts the same optional file.

This adds no controller. It is a front end to [the lookback chosen from completed days](lookback.md), which is the throttle here.

## What runs

- **The pool.** A worker finishes one job a minute. The pool keeps enough workers to clear the waiting jobs in 2 minutes and a band of spare workers above that.
- **The throttle.** It moves the band among five stations: 7, 10, 15, 20 or 24 spare. It holds 15 through day one. From then on, each day, it follows the every-minute rule whose shadow pool cost least on the days before.
- **The bill.** Workers paid, jobs left waiting, and starts and stops at a price, from day two until the input ends and that pool's queue is empty. All policies face the same arrivals and drain obligation. Their drain times and remaining worker counts can differ. **Final retirement is not charged**; a host that must release every worker needs to add that cost before comparing.
- **The grid.** The report varies readiness (0, 1, 3 and 10 minutes) and move price (0, 1, 4 and 16 worker-minutes). It does not measure either. All 16 combinations assume the same input units, service quantum, worker rent and price of waiting.

## Result

Summed over the 16 combinations, in worker-minutes:

| Pool | Bill | Throttle against it | Throttle less / same / more |
|---|---:|---:|---:|
| The throttle | 3,806,943 | | |
| Starting station, never moved | 4,186,586 | −9.07% | 14 / 0 / 2 |
| Best fixed station per combination, known afterwards | 3,812,063 | −0.13% | 9 / 0 / 7 |
| Rule that re-decides on the last minute alone | 5,449,610 | −30.14% | 16 / 0 / 0 |

The first control keeps the starting allowance. The second keeps one of the five tested allowances, chosen using the scored bills; a fixed allowance still lets headcount follow the queue. The third reacts to the last minute alone.

**Worst combination:** a warm-up of 10 minutes at a price of 16. The throttle bills 296,274 against 293,502 for the best station: 2,772 more, or 0.94%.

## A second operator’s week

On the SenseTime Helios Earth trace, the throttle beat both the starting station and the best of the five fixed allowances at every tested price and warm-up. Seven spare workers won the fixed comparison throughout. The weeks differ in operator, volume and shape; the two margins are observations, not one estimate.

```sh
cargo run --locked --offline --release --example flux -- --unattended target/replay/helios/helios-earth.tsv
```

Summed bills in worker-minutes, in this order: throttle, starting station, best fixed station, shortest lookback.

> summed |  1098431 |    2113066        1172736             1160496 |
>
> throttle against start held: less in 16, the same in 0, more in 0 of 16; summed -1014635 (-48.02%)
>
> throttle against best station: less in 16, the same in 0, more in 0 of 16; summed -74305 (-6.34%)

## What do the minute counts resolve?

**Missing is not zero.** Neither trace resolves halves of a minute. For clustering, form nonoverlapping blocks from the first minute, crossing days and dropping the last partial block. Variance averages squared deviations of block totals from their mean (jobs squared). For counts $L,R$ in equal-duration halves, unevenness is $\sum|L-R|/\sum(L+R)$ when any jobs arrive. Empty blocks have no weight; equal counts everywhere give zero; a sub-minute split is unknown. Shuffling preserves the minute histogram, not necessarily the covariance term in $\operatorname{Var}(L+R)=\operatorname{Var}L+\operatorname{Var}R+2\operatorname{Cov}(L,R)$.

## A held-out public week

Both weeks above score the throttle on the arrivals they report. The [NASA study](nasa/july.md) chooses on one public week and scores on the next, using 1995 Kennedy Space Center web requests per minute. July 1–7 selects one fixed reserve from 0 through 96: the one with the smallest bill summed over the same 16 warm-up and price combinations, the smaller on a tie. July 8–14 then starts new pools at 15 spare. Each pool is scored from July 9 through its own drain, beside three adaptive rules: the throttle (five lookback), the daily rule over 0–96 (wide daily) and the lookback over 0–96 (wide lookback).

```sh
cargo run --locked --offline --release --example flux -- --nasa-holdout
```

```text run=4 from="July 1–7:" rows=0-1
July 1–7: one fixed reserve 76 selected on pooled bill 13814778.
July 8–14: restart; day one at 15 spare. Score through drain, no final retirement.
```

```text run=4 from="delay | move price" rows=0-17
delay | move price | fixed 76 | five lookback | wide daily | wide lookback | fixed updates | five updates | daily updates | lookback updates | extra vs fixed | saved vs fixed | extra vs daily | saved vs daily
0 | 0 | 818331 | 829525 | 778528 | 720949 | 0 | 110869 | 838080 | 1038137 | 1038137 | 97382 | 200057 | 57579
0 | 1 | 822655 | 852019 | 801069 | 724064 | 0 | 110869 | 838080 | 1038137 | 1038137 | 98591 | 200057 | 77005
0 | 4 | 835627 | 918514 | 825409 | 739620 | 0 | 110869 | 838080 | 1038137 | 1038137 | 96007 | 200057 | 85789
0 | 16 | 887515 | 1180886 | 895498 | 786123 | 0 | 110869 | 838080 | 1038137 | 1038137 | 101392 | 200057 | 109375
1 | 0 | 829224 | 867081 | 806909 | 726598 | 0 | 110869 | 838080 | 1038137 | 1038137 | 102626 | 200057 | 80311
1 | 1 | 834748 | 894229 | 816380 | 730137 | 0 | 110869 | 838080 | 1038137 | 1038137 | 104611 | 200057 | 86243
1 | 4 | 851320 | 975270 | 842506 | 748099 | 0 | 110869 | 838080 | 1038137 | 1038137 | 103221 | 200057 | 94407
1 | 16 | 917608 | 1294767 | 923104 | 805798 | 0 | 110869 | 838080 | 1038137 | 1038137 | 111810 | 200057 | 117306
3 | 0 | 856467 | 987983 | 846181 | 756432 | 0 | 110869 | 838080 | 1038137 | 1038137 | 100035 | 200057 | 89749
3 | 1 | 864575 | 1023705 | 854713 | 761831 | 0 | 110869 | 838080 | 1038137 | 1038137 | 102744 | 200057 | 92882
3 | 4 | 888899 | 1131021 | 883490 | 785925 | 0 | 110869 | 838080 | 1038137 | 1038137 | 102974 | 200057 | 97565
3 | 16 | 986195 | 1556148 | 1000688 | 873101 | 0 | 110869 | 838080 | 1038137 | 1038137 | 113094 | 200057 | 127587
10 | 0 | 1017552 | 1547611 | 1009656 | 907675 | 0 | 110869 | 838080 | 1038137 | 1038137 | 109877 | 200057 | 101981
10 | 1 | 1031489 | 1601897 | 1019656 | 915449 | 0 | 110869 | 838080 | 1038137 | 1038137 | 116040 | 200057 | 104207
10 | 4 | 1073300 | 1764755 | 1049622 | 951271 | 0 | 110869 | 838080 | 1038137 | 1038137 | 122029 | 200057 | 98351
10 | 16 | 1240544 | 2416187 | 1209821 | 1121937 | 0 | 110869 | 838080 | 1038137 | 1038137 | 118607 | 200057 | 87884
total | 14756049 | 19841598 | 14563230 | 13055009 | 0 | 1773904 | 13409280 | 16610192 | 16610192 | 1701040 | 3200912 | 1508221
```

Bills are in worker-minutes. Summed over the 16 combinations, the throttle bills 34.46% more than the fixed 76, while wide lookback bills 11.53% less. Wide daily bills 1.31% less.

**Changing the menu reversed the result without changing the lookback rule.** The five stations lost to fixed 76; offering every reserve from 0 through 96 won. This changes both the upper bound and the spacing, so it does not isolate the effect of raising the cap alone. To check where the narrower search stopped, run `cargo run --locked --offline --release --example flux -- --reserves --range 0-24 target/replay/nasa/nasa-july/01-07.tsv`. On the training week, the best fixed reserve in 0–24 is 24 in every combination, and so is the best single reserve:

```text run=5 from="target/replay/nasa/nasa-july/01-07.tsv | fixed 0-24 in hindsight" rows=0-1
target/replay/nasa/nasa-july/01-07.tsv | fixed 0-24 in hindsight: per-case sum 19184364, single reserve 24 bill 19184364
target/replay/nasa/nasa-july/01-07.tsv | single fixed 0-24 edge hit: upper bound (24)
```

An edge hit marks a candidate bound: the search stopped at its limit. It does not prove that a larger reserve wins. Here a wider search on the same week selected 76.

**A menu sized from the warm-up day** was then frozen and scored once on an untouched NASA week, August 5–11. It billed 30.58% less than the five stations. On the Google week it billed 0.56% more than the five stations, so the stations [were not replaced](reserves.md#can-the-menu-size-itself). Its rerun on July 8–14 is retrospective, since that week shaped the question.

**What keeping alternatives costs.** The bills count no selector work. The replay counts shadow updates instead and prints the price per extra update at which each comparison ties:

```text run=4 from="Lookback vs fixed:" rows=0-1
Lookback vs fixed: all-scenario threshold 96007/1038137 (delay 0, move price 4); pooled break-even 1701040/16610192.
Lookback vs wide daily: all-scenario threshold 57579/200057 (delay 0, move price 0); pooled break-even 1508221/3200912.
```

If an extra update is priced below about 0.092 worker-minutes, wide lookback bills less than the fixed 76 in all 16 combinations; at about 0.102 the summed bills tie. Against wide daily the two rates are about 0.288 and 0.471. These are modeled bill units under one common rate, not CPU time; the selectors need not cost the same per update on a host, which must convert its own measured overhead before comparing.

**Scope.** This is one public workload. The 16 combinations vary price and delay on one arrival stream; they are not independent weeks. Bills exclude selector computation and final retirement. Nothing here measures latency or shows a production saving. The [retention eligibility blocker](../../feedback.md#when-can-the-operator-stop-setting-a-timeout) stands: the inspected interface has no control that releases an interchangeable spare, and more arrival data cannot supply one.

## Was it the range, the spacing or the lookback?

**Replacing just 24 by 96 reversed the July result against fixed 76. Filling all the gaps below 24 did not.** These are [retrospective controls](../../../examples/flux/reserves/reach.rs) on the same recordings, not another holdout.

`cargo run --locked --offline --release --example flux -- --reserve-reach`

| July 8–14 | Service bill | Waiting, job-minutes |
| --- | ---: | ---: |
| Fixed 76, trained on July 1–7 | 14,756,049 | 2,247,320 |
| Stock 7, 10, 15, 20, 24 | 19,841,598 | 7,439,354 |
| Every integer 0–24 | 19,845,460 | 7,443,323 |
| Replace only 24 by 96 | 14,093,157 | 2,714,176 |
| Even 0, 24, 48, 72, 96 | 13,064,558 | 2,362,124 |
| Wide: every integer 0–96 | 13,055,009 | 2,416,221 |

Each row sums the same sixteen cases from day two through each pool's drain. All act at 15 spare on day one and keep the resulting workers and queue. Where 15 is unavailable the simulated window selectors start at the nearest candidate. Except for fixed 76, these rows choose a **window** each morning and a **reserve** each minute. Even costs just 9,549 more than Wide and incurs less waiting, but neither beats fixed 76 on waiting.

What if we keep one window and still choose a reserve every minute? On July 1–7, 60 minutes cost least of the six fixed windows on Wide. On July 8–14 the hour billed **12,974,816**, less than choosing the window again. Across the three August weeks it won 30 of 48 cases, tied 17 and lost one. Using both the hour and Even stayed within 0.32% of Wide on each August total but lost 33 individual cases. On Google, simplifying the menu, fixing the window, or doing both lost all sixteen cases apiece.

The [illustrative charge](nasa/august.md#cost-and-service) of 0.01 per simulated update changes the decision on Helios. Each case makes 10,079 observations. Even with the hour updates five simulated pools per observation (806,320 updates total); Wide updates 97 plus six window selectors (16,610,192). The five with the hour cost 23.95% more for service but 8.74% less after the charge. Waiting rises from 28,994 to 79,208 job-minutes. On Google they still cost more after the charge despite less waiting. These are logical updates for each policy alone, not processor timings or the cost of selecting a window offline.

Finally, **replace 72 by 1** in Even and keep the morning window choice. At unchanged reach and update count, the Helios bill falls from 540,113 to 403,498, below Wide's 439,006. The same substitution costs more on every August week. It changes both the actions available and the histories used to rank the windows. None of these replays changes the default.

## Limits of the comparison

**A fixed menu.** The Helios margin above compares only 7, 10, 15, 20 and 24 spare workers. [Trying every fixed reserve from 0 through 24](reserves.md#what-if-the-reserve-never-changes) reverses the comparison for the original throttle; giving the throttle that same wider menu puts it ahead again.

**A bill, not a recovery or thread test.** The summed bills say nothing about [service on returning visits](replay.md#does-the-order-pay). The [thread-pool demo](../../examples/thread-pool.md) instead requires live threads to match a thread-free replay at each work tick. That agreement does not measure production latency.

## Total cost beside total benefit

**Benefit.** 379,643 worker-minutes less than leaving the setting alone, across the 16 combinations. No setting is chosen by a person, before or during the week.

**Cost.**

- **Online bookkeeping, not CPU time.** Five station pools and six shadow pools alongside the acting pool would take $11\times10{,}080=110{,}880$ updates over the input minutes at one warm-up and price, before drain. The policy bills exclude this work.
- **Work actually done by the comparison command.** It builds 18 station histories once per warm-up and shares them across prices. At each price it runs another 19 pools: six shadows, two daily choosers, six fixed-lookback controls and five fixed stations. Each simulated minute, including drain, counts once per pool. At zero warm-up the shared work is 181,443 updates; the four prices add 191,532, 191,529, 191,522 and 191,522. Do not multiply the shared work by four or add it to the nominal online count. These are update counts, not measurements of elapsed time, memory or energy.
- **Break-even against hindsight.** Express the cost of choosing in the bill’s worker-minutes and sum it over the same 16 combinations. Compare it with the throttle’s margin over the best fixed station: **5,120** on this week, **74,305** on the second. At zero the whole margin stands; at exactly the margin the throttle ties the hindsight station; above it the hindsight station is cheaper. Spread evenly, 5,120 is 320 worker-minutes per combination, about 0.0029 for each of the 110,880 nominal shadow updates above. These are thresholds in modeled worker-minutes, not CPU time or a budget for one deployment; the host converts its own measured overhead into them. Against the starting station the margin is the 379,643 above.
- **A day of waiting.** It holds its starting station through day one, whatever arrives.
- **Small losses.** It bills more than that hindsight station in 7 combinations and more than the starting station in 2.
- **Numbers fixed by hand inside.** The five stations, the starting station, the six lookbacks, one pick a day and the 2-minute horizon. The caller sets none of them, but somebody did.

## When there is nothing to decide

- **A stream that ends before day two.** The report says so and prints no table.
- **A flat stream.** Twenty jobs every minute for three days: the throttle bills exactly what the last-minute rule does in all 16 combinations, because nothing tells the rules apart. Where a worker is ready at once it bills slightly more than the starting station.
- **Every pool billing the same.** The report says so in one line.

## What if a host fact is wrong?

`cargo run --locked --offline --release --example flux -- --unattended-facts [COUNTS]` (omit `[COUNTS]` for the recorded week). This uses the same chooser as `--unattended`. **Only its shadow model is miscalibrated.** Every recommended spare setting runs on the same physical arrivals, unit-service pool and real queue, from the same initial station. Every row pays the *true* prices from day two through drain, with no final retirement. This measures the cost of choosing the wrong spare setting, not the safety of feeding a false backlog directly to the actuator.

The reference is one nonzero point of the original grid: readiness 10 minutes, move price 4. The correctly calibrated chooser billed **268,782** on the recorded week. Each column is the difference from that bill when the named assumption alone is halved or doubled.

| Host fact (reference) | Where it enters the chooser | Half | Double |
|---|---|---:|---:|
| Price per start or stop (4 worker-minutes) | `Minute::cost`, multiplied by moves in both station and rule histories | +1,048 | −50 |
| Price of a queued job-minute (1) | `Minute::cost`, per job still waiting at the end of the tick | +6,960 | −2,949 |
| Rent per worker-minute (1) | `Minute::cost`, per worker held, including warm-up | +225 | +7,957 |
| Warm-up (10 minutes) | `Pool::minute` → `Crew::hold`, earliest ready tick | +7,772 | +858 |
| Work per reported job (1 worker-minute) | `Pool::minute`, one ready worker serves one work unit; the calibration converts reported jobs to shadow work units | +170,167 | 0 |
| Minutes per input bin (1) | `parse` supplies one bin per line; `requests` and `pick` use elapsed bins for history windows and day boundaries | +11,517 | +67,285 |

The [calibration replay](../../../examples/flux/facts.rs) uses integer price ratios, not rounded half-prices. Half-work carries odd half-units to the next bin (a terminal half is not a whole job). A half-minute clock combines pairs of reports; a two-minute clock puts the count at the end of each pair of shadow minutes. An action sees only completed bins. Neither clock changes the true service horizon. These are specified calibration errors, not every possible within-bin arrival pattern. A mistaken model can win by chance against this heuristic; a negative delta does not make the price estimate true.

The grid contains no hard deadline, headcount grant, or operator attention price. The two-minute clearing horizon and station list are **policy choices**, not measured facts about the host. No factor-of-two bill for an unmodeled deadline or cap exists here; permission to hire a worker cannot be inferred from the count stream.

## What if someone sizes the pool once?

`cargo run --locked --offline --release --example flux -- --set-once` compares **worker counts**, not spare-band settings. Day one supplies a peak minute, the busiest rolling 60-minute mean, and a full-day mean. Multiply each rate by 1 or 1.25, then round up to a whole worker (at least one): respectively **59/74, 25/31, 14/18**. All arms inherit the same queue, workers and readiness from holding the starting station for day one. From day two on, each fixed pool keeps its chosen headcount. Every arm serves the same jobs through drain; starts and stops count, final retirement does not.

At zero warm-up and zero move price, the peak-minute pool paid for 509,760 worker-minutes; **379,433 (74.43%)** were ready with nothing to serve. It waited only 422 job-minutes and billed 510,182. The throttle billed 199,938, with **13.91%** ready-idle but 48,547 job-minutes of waiting. Peak sizing bought less waiting at a higher total price. The day-mean arm had just **0.02%** idle and a bill of 67,622,232: high utilization can mean a queue that hardly drains.

**Where fixing the count wins.** At warm-up 10 and move price 16, holding the first day’s peak-hour count of 25 billed **282,728**, below the throttle’s **296,274** by 13,546. The same rule with 25% headroom also won there, by 6,427. Neither beat the throttle at the other 15 grid points. The cheapest constant count selected *afterwards* billed 276,257 there at size 27. This is the minimum of the stated bill, not a wait-matched pool: a fixed size `n` pays at least `8,640 × n` before drain, so a tested fixed bill gives a finite upper bound for the exhaustive search.

Ready-idle means a ready worker did no work that minute. Warming is reported separately; paid time equals serving + ready-idle + warming. The command takes no input. A set-once policy still needs a statistic and a headroom choice; the hindsight count cannot be supplied prospectively. The unattended rule retains the fixed internals and unpriced shadow work listed above. This experiment **does not measure** human tuning or maintenance time, real work or resource use per job, any cluster’s utilization, or cash that could be saved by changing Kubernetes requests.

## Does less headcount movement mean less jerk?

`cargo run --locked --offline --release --example flux -- --jitter` measures the **worker count commanded each minute**, not the spare-band setting, message traffic, or a person’s attention. If the counts are $x_t$, movement (called *jitter* here) sums $|\Delta x_t|$; ramp sums $|\Delta^2 x_t|$; jerk sums $|\Delta^3 x_t|$. A steady change in headcount adds movement without adding jerk. A few abrupt starts and stops can do the reverse: fewer moves need not make a smoother path.

To constrain just the next commanded count, use the [sampled-jerk decision](../../rust.md#sampled-jerk) with verified equal-tick observations and the host's current legal interval. This doesn't replace the full-schedule comparison below.

**Same obligation, not necessarily the same service.** Every pool starts with the day-one queue and the last three actual headcounts. Each worker is ready immediately and serves one job per tick. The host offers up to 128 workers and requires service of at least half the available queue each tick, rounded up. The bill adds rented workers, jobs still waiting, and workers started or stopped, at one unit each. `missed` counts shortfalls against the floor, not distinct jobs; `queue` is the number unfinished at cutoff. No drain, terminal stop, human time or jerk penalty is in this bill. The caller sets no numbers; the above prices, cap, service floor and the throttle’s existing internals are assumptions, not inferred facts.

Four causal arms see the current arrivals. **Hold** leaves the initial headcount alone; **follow** asks to clear the queue now; **smooth** moves halfway from current headcount to the capped follow target, rounding up. **Unattended** uses its original daily choice among lookbacks, minute-by-minute station requests and two-minute sizing horizon. Its headcount never hit a binding cap in this run. The exhaustive comparison can see the future. At each tick it considers every integer capacity from the service floor to 128, retaining one complete feasible schedule for each of three separate minima. It can discard a prefix only when it cannot improve **any** minimum: movement and jerk cannot decrease, and future rent plus waiting costs at least the remaining arrivals plus the current queue if another tick remains.

After a common day at six arrivals a minute, each eight-minute test has 48 new jobs. The steady input stays at six; the others alternate quiet and busy half-minutes (zero or six jobs each), beginning quiet. Only the sum of the two half-minutes is available when the pool acts. The period below is the **time between reversals**, not a full cycle.

| Input | Throttle movement / exact least | Throttle jerk / exact least | Throttle bill / exact least |
|---|---:|---:|---:|
| Never changes | 0 / 0 | 0 / 0 | 88 / 61 |
| Changes every 4 minutes | 5 / 4 | 8 / 1 | 102 / 71 |
| Every 2 minutes | 7 / 2 | 14 / 1 | 94 / 86 |
| Every minute | 0 / 0 | 0 / 0 | 72 / 72 |
| Every half-minute | 0 / 0 | 0 / 0 | 88 / 61 |
| First 8 recorded minutes of day two, after the real day one | 0 / 0 | 0 / 0 | 135 / 112 |

**The fastest change disappears in the measurement.** Every minute of the half-minute alternation totals six jobs; this input is indistinguishable from never changing. It does not show that the loop tracks half-minute deadlines. At four minutes, following demand takes the least possible bill, 71, but has jerk 66 against a minimum of 1. Holding still has jerk zero there only by missing 18 required service units. At two minutes the least-movement witness moves 2 with jerk 8; the least-jerk witness moves 21 with jerk 1. Neither objective stands in for the other.

**Recorded days 2–7, without hindsight search.** Of the three arms meeting the floor, fixed half smoothing billed least (191,261) but had jerk 70,227. Unattended billed 204,469 with jerk 15,462 and three jobs left, versus none left under smoothing. Fixed hold’s zero jerk comes with 2,670,147 summed shortfalls. These are observations across 8,640 minutes; only the short windows above have exact optima. They measure neither timing jitter of physical actuators nor an optimal rate of human interruption.

The [band proof](band.md) is about *minimum movement within prescribed intervals*. The [range-end proof](ends.md#what-is-proved) distinguishes the distance ends shift from the number of slots that change hands; the [restraint bounds](restraint.md) concern the largest individual step. None bounds this third difference or the bill of a pool with a queue.

## Can the pool steer by surprise instead of comparing alternatives?

**Surprise about arrivals beat holding in total; surprise about the bill did not.** The past-cost chooser still had the lowest total and the smallest worst miss. Run `cargo run --locked --offline --release --example flux -- --surprise`. The [experiment](../../../examples/flux/surprise.rs) changes only the spare-band decision. All arms hold 15 on day one; all pay worker rent, waiting and starts/stops on days 2–7 and through their own drain, without forced retirement.

| Rule | Sum over 16 warm-up/price cases (worker-minutes) | Largest excess over that case's hindsight fixed station |
| --- | ---: | ---: |
| Original chooser, using past counterfactual costs | 3,806,943 | 0.94% |
| Raw bill surprise, signed by whether the bill was above or below forecast | 5,162,092 | 92.37% |
| Centered bill surprise (observed bits minus expected bits) | 4,234,230 | 83.70% |
| Centered arrival surprise, wider on excess jobs and narrower on shortfall | 4,113,026 | 50.32% |
| Hold 15 spare | 4,186,586 | 42.70% |
| Best fixed station per case, known afterwards | 3,812,063 | — |

**What was unexpected?** Predict the next minute's integer reading $k$ (bill or arriving jobs) by a geometric distribution on $0,1,\ldots$ with mean $\mu$ equal to the preceding reading, floored at one. Seeing $k$ costs $S(k)=\log_2(1+\mu)+k\log_2(1+1/\mu)$ bits. Even an outcome at the mean costs bits unless it was certain. The forecast's expected bits are $S(\mu)$ because the score is linear in $k$. The command groups raw bits by whether the reading fell below, equaled or exceeded its forecast.

Raw bill steering banks $+S(k)$ for an expensive outcome and $-S(k)$ for a cheap one. Both centered rules bank $S(k)-S(\mu)$, applied to their own reading. Positive balance proposes one wider spare band, negative one narrower. Issue the change for the **next** minute when the balance magnitude covers the price per worker move times the difference in spare settings, then reset. An outward vote at an endpoint clears the balance without moving. This prices one bit at one worker-minute by assumption, **not** by dimensional necessity. A spare-band change need not start that many workers. No gain or threshold was fitted. With moves priced at zero, the two **bill** rules take the same steps.

**A rising bill need not call for more spare.** At warm-up 10 and price 4, the raw bill arm changed station 933 times. In 227 of those minutes an adjacent alternative or holding would have cost strictly less *that minute*; on 1,441 held minutes an adjacent move would have cost less. At minute 1,474 it chose 10 spare; 15 from the same pool state would have saved 9. These are one-step hindsight probes, not whole-trajectory optima. At warm-up zero and price one, centered bill steering made only two moves with **no** strictly better one-step alternative on its own path, yet its bill exceeded holding by 30,564.

**An arrival miss does have a direction.** More jobs than forecast vote for more spare. This rule saved 73,560 worker-minutes against holding in aggregate, though it beat holding in only 6 of 16 cases. At warm-up 10 and move prices 1 and 4 it matched the best fixed bill (262,557 and 268,746); at the same warm-up and price zero it billed 391,524 against 260,453 for the best fixed station. Using the previous minute's count is cheap, but not neutral to reversals: going from one job to two contributes +1 centered bit; going back from two to one contributes only $-\log_2(1+1/2)$. A return in demand need not undo the stored vote.

**Work and meaning.** Holding needs the acting pool only. A surprise arm needs that pool and one forecast per steering decision (8,640 here); its offline probes are counted separately. The past-cost chooser needs five station and six lookback pools alongside the acting pool; the command also prints the actual replay work for controls and drain. Those operations and logarithms have not been converted into CPU seconds or added to the service bill.

Surprise prices an observation under **one** forecast. Regret names a **comparison**: under log loss it is the sum of the predictor's surprises minus the smallest sum for a fixed forecast from a named class ([Feder & Polyanskiy, §1.1, eq. 5](https://proceedings.mlr.press/v134/feder21a/feder21a.pdf)). Here the comparator's bill is in worker-minutes, not bits. The original chooser uses past counterfactual bills; only the whole-week benchmark needs future outcomes. An arrival miss can indicate *which way demand moved* without running any shadow pool. It does not quote the worker-minutes a different setting would save.

For the cost of one complete online decision and what happens if both its arrival and backlog readings reach it late, see [the tick timing and delay replay](tick-time.md). Fewer shadow updates and lower delivery latency are different improvements.

## Can surprise choose when to compare?

**It kept 99.37% of the service saving, but skipped almost none of the simulation.** Run `cargo run --offline --release --example flux -- --look-when`. Unlike the directional trial above, surprise only opens the chooser. Every recommendation still comes from the original five station and six lookback pools. Between looks the acting pool keeps its last recommendation; on a look the shadows resume from their saved states and replay every unprocessed arrival **before** the current minute.

| When to look | Looks | Shadow pool-ticks | Service bill | With replay priced at 0.01 per pool-tick |
|---|---:|---:|---:|---:|
| Every minute | 138,240 | 1,773,904 | 3,806,943 | 3,824,682.04 |
| Never; hold 15 spare | 0 | 0 | 4,186,586 | 4,186,586.00 |
| Accumulated arrival surprise | 60,100 | 1,773,728 | 3,809,345 | 3,827,082.28 |
| Matched timer | 60,100 | 1,773,728 | 3,808,225 | 3,825,962.28 |
| Matched seeded draw | 60,100 | 1,773,728 | 3,806,817 | 3,824,554.28 |

The trigger accumulates the **magnitude** of centered arrival surprise, using the previous minute's count as the geometric mean forecast (floor one). One bit counts as one worker-minute. When the balance covers the price of a single worker move, look and reset. Price zero looks every minute. No threshold was fitted. The pool-tick tariff is an explicit scenario, not a measured compute price; to substitute a price $p$, add $p$ times the printed shadow ticks to service. Reading the signal, storing history and the act of reviewing have no separate fee here.

**Why the work doesn't disappear.** Through a last look at minute $t$, exact catch-up from the initial states needs $11t$ shadow pool-ticks, independent of how many looks preceded it. In the trigger arm 1,112,628 ticks were older than the latest observed minute at a look, including day-one startup. Only the unexamined suffix is saved. If each *look itself* cost more than $2,400.24/78,140 \approx 0.031$ worker-minutes extra, trigger would beat always in aggregate at this replay tariff. That wouldn't favor it over the timer: the two have equal counts.

**Timing control.** Afterwards, give timer and random arms the trigger's count **and last look** in each case. Place their remaining looks evenly or draw without replacement (seed 1) before that last look. None of those choices reads a future job to choose a station, but the two matched schedules cannot know their budgets live. They isolate timing, not deployability. Surprise was cheaper/tied/dearer than the timer in **4/4/8** cases and than the draw in **3/4/9**. Its worst priced gap to the cheapest other arm per case was **+0.70%**. These are sixteen scenarios on one week, including four price-zero ties, not sixteen independent traces. Nothing here establishes an advantage for surprise timing over periodic or random review.

## What a replay of recorded counts does not show

- **Jobs do not react.** A recorded job arrives when it arrived. In a live system a slow pool changes what is submitted next.
- **Every job is one worker-minute.** Real jobs differ in length.
- **One warm-up and one price are true of a live system.** The grid shows the range; it does not measure the caller's values.
- **The station pools are replayed, not observed.** The throttle ranks stations by replaying each on the arrivals seen so far. That is exact only if the pool model is.
- **Limited traffic coverage.** The two bundled cluster weeks and the NASA comparisons do not establish a result on a live worker pool. [Other streams](flux.md) are in the full flux run.
