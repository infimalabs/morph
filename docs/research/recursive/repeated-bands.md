# Repeated band changes: random, held or chosen from the past?

Prepare the [Google recording](../../README.md#replay-recordings) and run `cargo run --offline --locked --release --example flux -- --changes` for the random and past-only plans. The [carried-pool model and stitched reference](flux.md#what-is-measured) define the bills. Each replay starts with the same 150,331 arrivals; the 16 seeds are not independent weeks. The middle-band control below has a separate command.

### At random

Every plan starts at 15 spare. Outside a burst, each minute after the first begins an event with probability one over the stated gap. The four equally likely event types are a step to a neighbouring station, a jump to one at least two away, a return to the previous station (a step if none), and a three-step burst. The next two burst minutes take steps without drawing another event. The gap parameter is not the mean spacing of the resulting changes. The program prints all 16 seeds separately, including each plan's four signed prices, change count, largest step and peak queue, before summing them. At each warm-up those seeds make 1,003, 4,040, 15,671, 43,952 and 161,264 changes at gap settings 240, 60, 15, 5 and 1: the same plans are replayed at every warm-up.

In all 20 rows the plans moved more workers than the baseline and waited more, and every single seed moved more. They paid less in 18 rows.

| Gap parameter (minutes) | Price of the changes, least to most | Workers moved above the baseline, warm-up 0 to 10 | Over the best station |
| ---: | --- | --- | --- |
| 240 | −0.71% to 1.45% | 2,368 to 5,158 | 4.68% to 74.03% |
| 60 | −1.66% to 3.96% | 6,712 to 13,748 | 3.80% to 74.44% |
| 15 | −3.08% to 12.03% | 18,983 to 40,660 | 2.74% to 88.15% |
| 5 | −4.11% to 21.87% | 32,185 to 71,312 | 1.47% to 105.28% |
| 1 | −4.70% to 36.13% | 55,515 to 115,495 | 0.74% to 127.17% |

The least price in every row of gap is at no warm-up and a price of 0, and the most at a warm-up of 10 and a price of 16. `Over the best station` is the summed cost against the least-cost station held all week, known only afterwards.

The price is negative only where a move is priced low. At gap setting one with no warm-up the pools moved 55,515 more workers, paid 444,661 fewer worker-minutes and waited 261,268 more job-minutes; that sums to −4.70% at a price of 0, −3.20% at 1, 0.90% at 4 and 12.94% at 16. With a warm-up of 10 the same plans cost 22.64% to 36.13% more.

The pool stays in hand. With no warm-up the largest change of the pool in one minute is 37 workers and the most jobs waiting 67, at every gap, the same as the most among the held stations. With a warm-up of 10 they reach 65 and 459 against 53 and 433 held.

### Can one intermediate band stand in for rapid switches?

Run `cargo run --offline --locked --release --example flux -- --surrogate`. Hold **15** spare, the median of the five candidate bands, chosen without arrivals, prices or trial outcomes. This comparator is neither the stitched reference above nor the best station in hindsight. The [replay](../../../examples/flux/surrogate.rs) runs the same recorded arrivals and the same 16 gap-one seeds from empty pools through their individual final drains. Differences are **switching minus fixed**, summed across the 16 repeated runs of this one week.

| Warm-up | Paid | Waited | Moved | Bill at 0 | At 1 | At 4 | At 16 |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | −330,846 | +316,456 | +82,233 | −14,390 | +67,843 | +314,542 | +1,301,338 |
| 1 | −270,734 | +410,430 | +96,845 | +139,696 | +236,541 | +527,076 | +1,689,216 |
| 3 | −127,820 | +683,091 | +123,437 | +555,271 | +678,708 | +1,049,019 | +2,530,263 |
| 10 | +385,680 | +1,737,981 | +158,670 | +2,123,661 | +2,282,331 | +2,758,341 | +4,662,381 |

Seed 13, no warm-up, free movement: fixed costs **233,126** and switching **233,147** (21 more, under 0.01%). Yet switching saves 20,659 paid minutes, adds 20,680 waiting minutes and moves 5,053 extra workers. End-of-minute pool sizes differ in **8,592** minutes and queues in **5,382**. At price 16 the same paths differ by **80,869**. Similar spending at one price is not evidence of a similar service trajectory; the intermediate band cost less in aggregate at 15 of the 16 warm-up/price combinations.

### Chosen again from the minutes just past

Every station is run beside the pool on the jobs seen so far. At each gap the pool takes the station whose run cost least over the gap just ended, the first on a tie. Two marks, both known only afterwards: the **best station**, the least-cost station held all week; and the **best of each gap**, the least any station's held run cost in each gap, summed. No pool could run the second, which is charged nothing where one gap's station gives way to the next.

| Gap | Price of the changes | Over the best station | Over the best of each gap | Over the best station by less than the random plans |
| ---: | --- | --- | --- | ---: |
| 1,440 | −0.01% to 0.28% | −0.36% to 2.87% | 0.00% to 3.02% | not run at random |
| 240 | −0.59% to 0.68% | −0.55% to 3.64% | 2.03% to 6.45% | 16 of 16 rows |
| 60 | −0.76% to 0.74% | −0.72% to 8.83% | 3.26% to 16.49% | 16 of 16 |
| 15 | −1.11% to 8.35% | 0.58% to 29.51% | 7.40% to 47.23% | 16 of 16 |
| 5 | 0.07% to 57.64% | −0.04% to 65.86% | 11.70% to 95.93% | 15 of 16 |
| 1 | 10.71% to 131.98% | 0.26% to 128.91% | 16.92% to 184.64% | 1 of 16 |

Each range is over the 16 rows of warm-up and price. Chosen once a day the plan makes 0 to 5 changes in the week.

**What switch fee can the chooser afford?** Let $B$ be the full-week bill of the best held station in hindsight, $C$ the bill of the past-only plan, and $k$ its number of actual setting changes. The chooser wins if $C+kf<B$, where $f\ge0$ is a fee in worker-minutes per switch. Ignore initial placement in both arms. Re-evaluating and keeping the same setting is not a switch. This prices the existing plans; they do not anticipate the fee or change their decisions.

| Decision gap (minutes) | 1,440 | 240 | 60 | 15 | 5 | 1 |
|---|---:|---:|---:|---:|---:|---:|
| Of 16 plans, ahead before fees | 1 | 3 | 3 | 0 | 1 | 0 |
| Tied for every switch fee | 2 | 0 | 0 | 0 | 0 | 0 |
| Behind even at zero fee | 13 | 13 | 13 | 16 | 15 | 16 |

Only eight of 96 plans have a positive switch budget. The command prints the exact threshold $(B-C)/k$ for each. At gap 5, no warm-up and free worker moves, a saving of 101 spread over 1,383 setting changes gives a tie at **101/1,383 worker-minutes per switch**. At gap 1,440, no warm-up and move price 1, the saving is 863 on **one** switch. Two other daily plans (warm-up 1, move price 0 or 1) never leave the starting station and have $B=C$: their difference is $0+0f=0$, not a division by zero. A separate fee $e$ for each of $n$ evaluations consumes $ne$ of the margin even when $k=0$. This comparison asks whether retuning beats **holding**; the next asks whether restraining the retuner beats **the unrestrained retuner**.

For a whole worker-minute fee, the `plan` and `held` columns give $C$ and $B$ before fees. `whole` is the first integer $f$ for which $C+kf\ge B$: zero if $C\ge B$, otherwise $\lceil(B-C)/k\rceil$ when $k>0$, or `none` if a cheaper plan never switches. Thus the five-minute example first favors holding at a whole fee of **1**, not zero; the daily example first ties at **863**.

### What changes if only the chosen bill arrives?

**A setting can change without moving a worker, and vice versa.**
Start with eight workers and seven spare allowed. For four ticks the
required minima are 1, 1, 9, 9. Keep the current size inside the band,
otherwise move to its nearest end. With either seven or fifteen spare
the sizes are 8, 8, 9, 9. A switch on tick two moves nobody; tick
three starts one worker without a switch.

Give the settings separate posted fees, not inferred service costs.
Seven costs ½ per tick. Start there, then decide once after tick one.
Project observed fees over the remaining ticks; change only if the
saving exceeds the unit switch fee. With only the chosen fee, keep
seven rather than guess the missing one. Compare both on each fixed
fee sequence, excluding the identical worker bill:

| Fees for fifteen | Chosen fee only | Both fees | Best fixed |
|---|---:|---:|---:|
| 0, 0, 0, 0 | 2 | 1½ | 0 |
| 1, 1, 1, 1 | 2 | 2 | 2 |
| 0, 1, 1, 1 | 2 | 4½ | 2 |

The first two worlds give the same chosen receipts throughout.
On the first, the extra first reading pays only below ½ including
decision work. Shorten the run to three ticks and even a free reading
leaves a tie. The last row defeats extrapolation, not access: seeing
both fees does not oblige the chooser to switch. Replay
`cargo test --locked --offline --example flux the_switch_fee_depends`.

[Dekel et al., §1, (1) and Theorem 1](https://arxiv.org/abs/1310.2997)
fix all losses in $[0,1]$ in advance. With only the played loss revealed
after each choice, every randomized strategy faces some sequence with
expected regret $\tilde\Omega(k^{1/3}T^{2/3})$ against the best fixed
action for $2\le k\le T$. They charge a unit even for the first
placement, unlike this table; add one to either player's bill, not
the comparator, for their convention. With all losses revealed they
report minimax regret $\Theta(\sqrt{T\log k})$. Neither rate predicts
a week of queue bills: the fixed stations run on their own histories,
not on the state reached by the switching pool.

### Can a queue log price a different sequence of starts?

**Only if it retains the decision state and covers the target's
actions there.** Try two ticks with one initial job. `Serve` completes
one job if present, `wait` completes none. Between ticks a fair coin
$u$ adds one job on heads. Count completions, undiscounted and with no
prices. The logger independently flips a fair coin to choose either
action at each tick. The fixed target serves whenever there is work.
It always completes the first job and then completes $u$, for value $3/2$.

[Jiang and Li, §§3.2–4.2, Eq. (10) and Theorem 1](https://proceedings.mlr.press/v48/jiang16.pdf)
use the logged behavior probabilities and a fixed target and value
model independent of the evaluation samples. With $\rho_t$ the
target probability divided by the logger probability on the recorded
state and action, work backward from $D_3=0$:
$D_t=\hat V_t+\rho_t(r_t+D_{t+1}-\hat Q_t)$, where $\hat V_t$ is the
target average of $\hat Q_t$. This *doubly robust* estimate uses the
model as a correction, not as another observed reply. Taking
$\hat Q=0$ gives stepwise importance sampling.

Here every action–arrival–action triple has probability $1/8$. For
the exact model the two first-tick action values (serve, wait) are
$(3/2,1)$; for the deliberately short-sighted model they are $(1,0)$.
Both models use the true second-tick action values. These exhaust
the paths (an “either” row counts twice):

| First action | $u$ | Second action | Importance only | Short-sighted model | Exact model |
|---|---:|---|---:|---:|---:|
| wait | 0 | either | 0 | 1 | 3/2 |
| wait | 1 | either | 0 | 1 | 3/2 |
| serve | 0 | either | 2 | 1 | 1/2 |
| serve | 1 | wait | 2 | 3 | 5/2 |
| serve | 1 | serve | 6 | 3 | 5/2 |

All three means are $3/2$. By Theorem 1's variance recursion,
the initial state and conditional rewards add no variance. The
first action contributes $9/4$, $1/4$, or zero, respectively.
On first-tick serve the second state contributes $1/4$ in all
three cases; the second action adds $1/2$ only without a model.
Multiply these second-tick terms by
$\Pr(\text{first serve})\,\rho_1^2=(1/2)4=2$.
The resulting variances match the table: $15/4$, $3/4$, $1/2$.
Even a perfect model does not remove the arrival coin's contribution.

Hide the second queue count (and its arrival): `serve, wait` with
rewards $(1,0)$ then hides whether the target would have waited
or served. The second ratio on that record could be 2 or 0. Instead
keep the count but log only `wait` at count 1 on the second tick.
Changing the untried `serve` there to complete nothing leaves every
logged outcome unchanged but changes the target value to 1. No
probability correction restores that missing branch. Keep direct
enumeration when the transition is known and this small; neither a
hidden state nor a missing action justifies a deployment estimate.

## Does a fourth or fifth level earn its changes?

```sh
cargo run --locked --offline --release --example flux -- --depth
```

**Sometimes, even on a whole-job change.** In 64 matched cases, a fourth level was cheaper than three in 38 cases before charging for changes of settings, but only 18 after. A fifth was cheaper than four in 24 before fees and 11 after. There is no single depth at which the benefit peaks across regimes. These counts concern the *next* level, not whether the resulting stack beats holding.

| Depth | Decision allowed at this depth (lower decisions remain) |
|---:|---|
| 0 | Hold 20 workers, even as demand changes. |
| 1 | Size the pool from its queue inside a band with 15 spare workers. |
| 2 | Ask for the spare setting whose fixed reference pool had the lowest bill in the last completed minute. The five candidates are 7, 10, 15, 20 and 24; ties take the first. |
| 3 | Limit how far the spare setting may move this minute. |
| 4 | Limit how far the level-three allowance may move this minute. |
| 5 | Limit how far the level-four allowance may move this minute. |

The rule for every allowance is the same: read the magnitude of the **unfilled** change requested by the level immediately below on the previous tick; ask for that much room now, with a floor of one. Start at one with no residual. Apply grants from top to bottom. For example, if the spare target was 24 and the applied spare only reached 19, the next request for room is five. Its parent can grant less. This is feedback: the next request depends on what the previous grant actually let through. No extra level gets new demand information. A requested station and an applied spare can differ; the latter can occupy integer positions between stations.

The first comparison was fixed before scoring: seven days flat at 20 jobs/minute, an 8→32 step halfway through, an 8/32 square wave of period 30, and the unchanged recorded week. Cross each with warm-ups of 0, 1, 3 and 10 minutes and worker-move prices of 0, 1, 4 and 16. Each plant starts empty and shares the same 256-worker limit (also sufficient for all five reference pools). A worker serves one job per ready minute. Charge rent, waiting and starts/stops from the first minute to an empty queue; after the input, hold upper settings and let the lower pool drain. No free copy of a reference pool's workers, no final retirement. This uses the [past-only minute selector](#chosen-again-from-the-minutes-just-past), **not** the daily lookback chooser. No caller settings or wall-clock timing.

### What another level bought

The fee in the last column is **one worker-minute per upper-setting alteration**, irrespective of size or direction. It prices an interruption; it is not a measurement of CPU time. The same actions are repriced, not retrained. The command prints each case at both prices, including its gap to the held pool, its per-level up/down counts, the number of input minutes the extra level changed headcount, and how often its top allowance actually bound its child's request. All service bills include the drain; headcount differences are compared only on the common input interval.

| Added level | Cheaper / tied / dearer vs one fewer, service only | Cheaper / tied / dearer, including fee |
|---:|---:|---:|
| 1 | 59 / 0 / 5 | 59 / 0 / 5 |
| 2 | 25 / 0 / 39 | 24 / 0 / 40 |
| 3 | 38 / 10 / 16 | 25 / 0 / 39 |
| 4 | 38 / 14 / 12 | 18 / 0 / 46 |
| 5 | 24 / 32 / 8 | 11 / 0 / 53 |

With fees, the fourth improved 0/16 flat, 7/16 step, 1/16 square and 10/16 recorded cases. The fifth improved 0/16, 1/16, 0/16 and 10/16 respectively. Three examples explain why a single average would be misleading:

- **A coarse change was enough.** On the upward step at warm-up 1 and move price 1, the fourth level bound its child just four times. Headcount differed on 32 input minutes, and cumulative waiting fell from 160,714 to 5,373 job-minutes. The priced bill fell from 372,511 to 217,176, saving **155,335**. The fifth changed its own setting twice, never changed the headcount path, and cost three more units across the stack.
- **A saving can taper without changing the preferred policy.** On the recorded week at warm-up 3 and price 4, depths three, four and five billed 349,989, 345,183 and 343,573 including fees. The fourth saved 4,806 and the fifth another 1,610, yet depth one cost only 285,359. Relative improvement does not make depth five the best design.
- **Activity need not reach a worker.** The fourth and fifth settings each changed at least once in all 64 cases; neither was literally dormant over a full run. Nonetheless the fourth did not change a single input-minute headcount in 14 cases; the fifth in 32. On the square wave at warm-up 10 and price 16 both did reach the workers and **increased** the priced bills, by 7,262 and 7,715. Acting, affecting service, and paying for the intervention are three different tests.

Could a simpler rule have done as well? Each `held menu` line reports the cheapest **unchanging reserve** known afterwards, first among the five stations, then among all 18 whole reserves from 7 to 24. In 34/64 cases the bills tie; in 30 the finer menu reduces the bill. On the upward step at warm-up 1 and price 1, holding reserve 15 costs 222,158, holding 16 costs 212,067, and four levels cost 217,176. The fourth level beats the third by a lot, yet loses to that single well-chosen reserve by 5,109. The host did not know which reserve would win beforehand. This comparison measures the price of a coarse **fixed** menu; it does not bound what a schedule that changes reserve could save.

### What if the signal is smaller than one slot?

The second comparison changes only the **measurement** fed to the station references. The exact sensor accumulates sixteenths before emitting whole counts; the other rounds each rate to the nearest whole count first. The action at minute $t$ only uses reference bills through $t-1$. Both plants serve the **same realized integer jobs** from the exact accumulator and see their own actual queues. All depths, including the shallow controls, get the same sensor within an arm. A worker cannot serve a fractional job here.

Each trace is seven days, centered on 20, with 201,600 jobs and initial remainder zero:

| Rate offset | Whole-job minutes that differ from a flat 20 | What reached the choice |
|---|---:|---|
| Alternate +1/16 and −1/16 | 0 | The fluctuations cancel before a single extra job arrives. All matched sensor paths agree. |
| +1/16 for 16 ticks, then −1/16 for 16 | 630 | An extra job accumulates and is later offset. The station choices still agree in all 16 hosts, so the upper levels have no distinguishing request to act on. |
| Triangle from −7/16 to +7/16 and back, period 28 | 2,160 | Station requests differ between sensors in 13/16 hosts. At depth two, headcounts differ in seven. With warm-up 1 and price 4, the shallow exact sensor already saves 14 units (215,615 vs 215,629 with fees). |

At warm-up 3 and price 4 on the triangle, the station requests differ on one minute but headcounts do not differ at either depth four or five. Across the triangle's 16 hosts the fourth pays over the third **once with either sensor**; the fifth pays over the fourth **zero times with either sensor**. Neither extra level pays on the other two fractional traces after fees. This separates three claims: a fraction can accumulate, the receiver can sometimes use it, and another feedback level might earn its cost. None implies the next. This tests sub-slot **input**, not an exhaustive search across actuator resolutions.

### Why five and seven show up for the unit ball

For unit radius, let $d$ denote the dimension of the **solid**, not its boundary. Its volume coefficient continued to real $d>0$ is $V_d=\pi^{d/2}/\Gamma(1+d/2)$ and its boundary measure is $S_d=dV_d=2\pi V_{d-2}$ for $d>2$. The latter identity shifts the peak by exactly two. Solving $(\log V_d)'=(\log\pi-\psi(1+d/2))/2=0$ gives volume maximum **5.25695** and boundary maximum **7.25695**; $\psi$ is the log derivative of the gamma function. Among integer dimensions the maxima are 5 and 7.

“Balance” has several possible meanings. The midpoint is **6.25695**. Nearby, at **$2\pi\approx6.28319$**, the two-step ratios $V_d/V_{d-2}$ and $S_{d+2}/S_d$ are both exactly one: each equals $2\pi/d$. If balance means equal and opposite **relative slopes**, the product $V_d S_d$ peaks at **6.33509**, where $2(\log V_d)' + 1/d=0$. These are different questions. Equality of scalar measures is not a one-to-one mapping of points, or a definition of freedom. [The dimension dial](dimension-dial.md#one-plane-two-missing-coordinates) explains the radius convention. Controller depth counts decisions, not spatial dimensions; the resemblance motivates measuring a turnover, not expecting one at the same number.

## What reaches the dispatcher when a pool does not move?

Run `cargo run --offline --release --example flux -- --shared`. The measurement has a carrier: each pool sends **one signed number per tick**. The dispatcher sums across sites and over eight completed ticks, then takes the magnitude. Only a later tick can act on a notice. Sending just the rounded number, just “held”, or nothing at all gives the receiver three different views. There is no shared physical start queue or hidden global clock signal in this model.

**A passive measurement.** Start eight steady pools with zero carried fraction. Give each a single +⅛ or −⅛ job reading. No site crosses the one-job boundary. From the eight hold bits alone, independent signs and perfectly aligned signs look identical. Send the signed leftovers instead: their sum reaches ±1 job in **2 of 256** equally likely independent sign patterns, versus **256 of 256** when all share one fair sign. Agreement is evidence about alignment, not proof of its cause: a shared sensor error could produce the same report. Eight reads bought a distinction, not a single extra job served. No reads would have bought neither.

**Can that distinction help on noisier pools?** Each of eight pools has a grant of 32 workers. An alternating 8/28-job baseline and independent integer jitter exercise the plant; it takes three ticks to start a worker. The rule and prices are fixed, with zero caller settings. For each of 32 held-out noise backgrounds, rotate the disturbance through eight onsets. Compare all sites starting together with the same starts staggered across sites: each site's distribution of complete input traces is unchanged. On the first pair the focal site has identical readings, jobs, warm-up, reserve and workers; the pooled rate first differs at tick 32. That site alone cannot identify alignment. These are constructed panels, not 256 independent production traces.

The threshold for each meter allows at most two alarming panels out of 32 **separate quiet calibration panels**. It is not a bound on false alarms in the later trials. Only the first warning counts; the scoring window is the 16 ticks from onset (including for the one-tick pulse). Compare signed rate deviations from the known baseline, integer arrivals, shortfalls from nominal readiness, and changes at the head and four settings of the existing governor. The fixed-reserve head control uses the same jobs, grant, delay and timing without the upper governors. All meters use the same span; different fields do not carry the same information.

| Disturbance | What the dispatcher learned | What it did not learn |
|---|---|---|
| +⅛ job per site for 16 ticks | Timely warnings in 29/256 panels from the pooled rate, 2 from one site's rate, 9 after rounding each rate before sending, 27 from pooled whole arrivals | The exact-rate rule also warned in 72/256 staggered panels. None of the five governor settings gave a timely warning on the aligned rise. |
| +⅛ for one tick | The first panel's exact pooled reading differs from quiet; every job, worker and the 59,633-unit cut bill stay the same | The nine timely pooled rate alarms out of 256 also occur with the rounded sensor, which **cannot see** this pulse. A coincident warning is not attribution. Alternating ±⅛ cancels locally too. |
| New starts take four ticks instead of three | Expected minus actual readiness caught 256/256 common slowdowns, three ticks after onset. The fixed-reserve head caught 248; none of the five governor settings caught one on time. | The readiness meter **also fired in all 256 staggered slowdowns**. It detects a late start somewhere, not necessarily a common cause. It uses the host's readiness model, not depth alone. |

**Who pays?** Each site pays for a reading; the dispatcher receives one report per reading. Cutting the extra meter costs no reads and yields no diagnostic. Metering alone leaves the plant on its cut path; notification alone adds a message but changes no worker. On the acting arm a notice raises the two-tick headcount floor by one for the next 16 ticks inside each site's grant. Only the first actual divergence from the cut commands incurs the dispatcher's one-time setup. Workers started or stopped, headcount rent and end-of-tick waiting each cost one unit in the service comparison. Every arm ends at tick 128; the output reports outstanding work, not a fictitious free drain.

In the first common slowdown the dispatcher warned after tick 35; the first different worker command was at tick 40. Across the 256 slowdowns the intervention bought 33,265 fewer waiting job-ticks for 3,537 more worker-ticks, with the same movement count and unfinished jobs. That's 29,728 units available **before charging for the instrument**. At one unit per notice and per effective setup, 29,216 remain for 262,144 reads and as many reports. If transport is free, reading must cost less than **0.11145 units per site-tick** to beat the cut; a transport price uses the same allowance. These are break-even model prices, not timings or a price of knowledge. The ledger does not charge for underlying control computation, calibration or instrument construction.

A weak signal need not be nonlocal. When only one site received a persistent +⅛, local carry reduced waiting by 1,792 job-ticks for 216 extra worker-ticks and no extra moves, before charging its reads. And a shallow meter can be enough: on the slowdowns it was readiness, not a fifth setting, that made the change visible.

### Does aligning weak reports identify a shared change?

The original trial above already detected late readiness without distinguishing common from staggered starts. A matched extension uses the **same** eight generated pool records, reads only the existing signed rate residual, and removes actuation. Compare three one-shot alarms: the magnitude of the sum over the eight most recent capture epochs, the maximum of the eight local window magnitudes, and a pooled sum after deliberately offsetting each site's playhead by 0–21 ticks. The last arm is a negative alignment control, not a new capture or a detector that can see the future. Each sum is divided by the square root of the number of reports it contains, not by the number that would have arrived in a perfect link.

A dispatcher can first read tick $t$ at decision $t+1$; transport adds its own delay. Repeat with two of the eight streams lost and others delayed by zero, two or four ticks. A missing report contributes neither value nor sample count; a report arriving after its capture epoch leaves the window cannot change a prior decision. Each trial buys **1,024 captures** regardless of delivery. The complete and degraded arms deliver at most 1,016 and 750 reports, respectively, in time for the run. This prices captures, not computation or an actual network.

Fit each method and link on the same 32 quiet panels with a fixed allowance of at most two first alarms per 32 panels. Then freeze those thresholds. Score first warnings from tick 32, with a timely band of the first 16 ticks from onset. Split holdout by disjoint noise blocks (seeds 256–383 and 384–511), each with both an early and a late onset band. Those are synthetic time and pool-noise controls, not independent hosts measured in production. Report first alerts, early alarms, timely alarms and mean delay among timely alarms; a low delay with few hits is not an advantage by itself. The negative cases are quiet, a shift at one pool, an ordered stagger, and a common collector bias.

All three arms produced zero alarms on the 32 calibration panels per link, with tied maxima counted as no crossing. That did **not** guarantee the quiet false-alert budget on holdout. These are totals over the 256 held-out panels per case:

| Link | Method | Quiet first alarms | Local first alarms | Staggered first alarms | Timely shared rises | Mean delay, timely only |
|---|---|---:|---:|---:|---:|---:|
| Complete | Aligned sum | 24 | 26 | 16 | 16 | 8.88 |
| Complete | Any local | 56 | 56 | 64 | 14 | 5.79 |
| Complete | Shuffled epochs | 0 | 0 | 3 | 3 | 12.33 |
| Degraded | Aligned sum | 32 | 32 | 33 | 18 | 10.11 |
| Degraded | Any local | 16 | 16 | 29 | 10 | 6.40 |
| Degraded | Shuffled epochs | 0 | 0 | 10 | 0 | — |

The aligned sum found more timely rises than either control, but it did not act sooner than the local alarm among hits, and none meets a joint requirement of reliable detection and the stated quiet false-alert budget. The degraded link uses newly calibrated thresholds; its two extra timely aligned hits are **not** evidence that dropping reports helps.

The last control makes the identification limit exact. Leave all pools quiet but add the same $1/8$ job increment to the collector reports during the rise interval. This produces **the same complete tape** as the true shared rise. Drop, delay, or shuffle the same reports in both worlds and every first alert still ties. More alignment may help detect a change in a report stream, but cannot establish that the pools caused it. That requires a read outside the shared error path.

Replay `cargo test --locked --offline --features experimental --example flux matched_shared_change_alarms -- --nocapture` for the matched scores by block and the exact delivery/alias controls.

### What extra receipt can attribute an ambiguous alert?

At one fixed capture epoch, compare a total derived from the collector's reports with a total measured at the sources **before** the common collector. Charge one additional receipt at the same epoch and deadline in each arm. The derived total is a function of the colliding tape, so it cannot separate the worlds even without read error.

For the independent receipt let the calibrated source-side change be $\Delta$ above a known reference, with gain in $[g_-,g_+]$, $0\le g_-\le g_+$, and additive error in $[-\epsilon,\epsilon]$. The bias-only world leaves the source at its reference. The receipt bands are $[\min(g_-\Delta,g_+\Delta)-\epsilon,\max(g_-\Delta,g_+\Delta)+\epsilon]$ and $[-\epsilon,\epsilon]$. They are disjoint exactly when $g_-|\Delta|>2\epsilon$. Equality leaves a common endpoint. For a particular receipt, name a cause only when exactly one band contains it; neither band is a model violation, not evidence for the other cause.

In the paired replay the reference is supplied by the matched quiet trial, not estimated from a live host. Each of eight pools contributes one extra eighth of a job, so $\Delta=8$ in eighth-job units. Gains 2–3 and error at most 3 give receipt bands $[13,27]$ versus $[-3,3]$. Purchase at onset plus two ticks and close at onset plus four: **one** extra capture per arm, with at most **two** ticks to deliver it. A missing, stale or late receipt does not license a cause. If the extra instrument inherits the same bias, both bands coincide again. The independence here is an assumption about error paths, not something that timing agreement demonstrates. This is a synthetic attribution bound, not a new alarm or a guarantee about production sensors.

Replay `cargo test --locked --offline --features experimental --example flux independent_pool_receipt` for collision, endpoints, signs, common-mode failure and receipt timing.

### What can be omitted without losing the deadline?

The same `--shared` run compares dense and sparse readiness reports on quiet, common-delay and staggered-delay panels. The replay assigns each sample a common logical tick and gives the dispatcher the frames that arrived by the end of that tick. It does not establish clock alignment between independent hosts or price acquiring it. Each site sends its own length-framed site-and-tick record. Dense includes a signed shortfall byte on every record. Sparse leaves that byte out when the site measured zero, but still sends the three-byte progress record. Neither needs a concentrator or a separate progress channel.

At the deadline the receiver closes the tick, marking it unknown unless all eight sites are accounted for. A missing exception **or** a missing zero record makes each affected trailing eight-tick window unknown; a late record cannot revise a closed tick or license a command. A complete all-zero window is a measured zero. On timely input both encodings recover the original signed sums and use the same alarm, next eligible command and tick-128 service accounting.

Read counts and message counts do not fall. At one unit per message plus one per encoded byte, sparse saves one unit per confirmed zero and ties when there are no zeros. If messages alone are priced, the two tie. This prices the modeled frames, not CPU, a live network, or a production alert.
