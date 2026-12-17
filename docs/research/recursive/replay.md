# Following on a week of real job submissions

**Following the queue can cut rent without saving peak capacity.** On this job trace with ten minutes of delay, trying to clear the backlog in one minute costs up to 166% of the rent of the cheapest fixed pool that waits no more.

Prepare the trace from the checkout root before running the replay. The default tests use constructed counts.

```sh
cargo run --offline --release --example replay
cargo test --offline --release --example replay
```

The [order comparison](#does-the-order-pay) uses the same arrivals but charges for movement and carries workers across days.

## The data

`target/replay/trace/submits.tsv` holds four class counts per minute for seven days. The examples never download data.

- Source: the `clusterdata-2011-2` trace, by John Wilkes and Charles Reiss of Google, made available under CC-BY 4.0 ([description](https://github.com/google/cluster-data/blob/HEAD/ClusterData2011_2.md)).
- Reduction: rows of the job-events table whose event type is SUBMIT and whose missing-info field is empty, counted by minute and scheduling class, for the seven days from 21:00 EDT on Sunday 1 May 2011.
- Size: 150,331 submissions. One job identifier is submitted twice in the window and both rows are counted.

Prepare and link `trace` as shown in the [recording guide](../../README.md#replay-recordings).

The [corpus manifest](../../../examples/support/corpus/manifest.rs) pins the source parts. To run a test marked as requiring this trace, add `-- --ignored` to its Cargo test command after preparation.

The busiest minute had 94 submissions (day 2); the daily totals ranged from 18,110 to 23,771.

## Does a staffing buffer transfer across time scales?

Changing roster length changes the target: the peak of a block of minutes is not its average. A buffer fitted to one-minute forecast errors need not cover the maximum over an hour. Learn the allowance at the roster length being scored; scaling job counts is a different experiment.

### What does a two-minute total forget?

Zero-based minutes 30–31 contain **10, 10** jobs; 48–49 contain **7, 13**. Both total 20. Suppose the decision is to rent slots for the next minute at the previous peak. The next loads are 5 and 19. At one unit per rented slot and two per unfinished job, renting 10 and 13 costs 10 and 25, respectively. Exchanging the decisions costs three more in each case. Renting the rounded-up mean buys 10 in both cases and loses on the second. This is a selected pair from the recorded arrivals under a stated bill, not a logged staffing decision or a forecast of savings.

| Keep from the window | What you can read back |
| --- | --- |
| Grand total | Total only |
| Ordered minute totals | Total, peak, and which minute was busier, including ties |
| Reduced ratio of the two class totals (`0:0` if empty) | Which class led overall, including ties |
| First minute's class counts, or final $b$ from $b=0$, updating $b\gets\max(0,b+A-B)$ each minute | None of those answers or the class order in general |

Here A is class 0 and B pools the other three. For a **constructed** control, take class pairs `(2,0),(0,1)`. Swap the minutes: same ratio and peak, different busier minute and class order. Swap the classes instead: same ordered minute totals, opposite overall leader and class order. Neither swap is a measurement from the trace. The [revision balance](../../../examples/revision/balance.rs) tracks settled excess, not arrivals. On the class counts, `(0,0),(0,1)` and `(0,0),(0,0)` have the same floored balance and first minute but disagree on all five answers.

```sh
cargo test --locked --offline --example replay equal_two_minute_totals_need_not_buy_the_same_capacity
```

The [cost balance](trial-interfaces.md#the-part-both-callers-use) can resume from zero after no observations, discarded savings or a commitment. Distinguishing those histories requires signed observations and commits; additions must fit `i128`. Similarly [grant credit](../../proofs/credit/grant.md) buys continuation, not a log of winners. For [variable costs](../../proofs/credit/settle.md) the host must retain the pick, partition, reservation and actual cost and settle once. A refusal leaves the reservation in place.

## The model

For `replay`, [fixed classes](classes.md#the-model), [joint sizing and division](matched.md) and the [next-day forecast](forecast.md), a tick is one minute:

1. Add the arrivals to the queue. With $B$ waiting and horizon $h$, the follower needs $d=\lceil B/h\rceil$ workers. Clamp the previous size to $[d,d+s]$ for slack $s$. The sweep crosses $h=1,2,4,8,16$ with $s=0,4,16$.
2. A worker new to a class warms for $w=0,1,3$ or 10 minutes. A ready worker finishes one job a minute. **Paid** sums workers held, including those warming. **Waited** sums jobs left at minute ends, not deadlines missed. **Peak** counts simultaneous workers, not starts.
3. Charge through the last completion, including the drain after arrivals stop. The whole week carries queues and workers across midnight. A **cold day** instead starts empty at the trace’s 21:00 boundary and admits only its own 1,440 minutes before draining. Judging yesterday’s setting on days 2–7 gives six comparisons, not six independent weeks.

`replay` holds a strict class split (soonest limit). Its **share** is rent divided by the cheapest rent among fixed sizes 1–128, divided afresh or held, with **no greater total wait**. The denominator uses hindsight; the printed percentage rounds down. Giving both sides more [division choices](matched.md#all-64-rows) can reverse the verdict.

Other clocks answer different questions. [Open service](soaked.md) charges refusals without a final drain; [immediate requests](demand/split.md) do not queue. [Switching](flux.md#one-change-made-midway) measures excess to rejoin or run end against the next day’s reference bill. [Lookbacks](lookback.md#result) share day one at 15 spare and pay through drain, not forced release. The [causal review trial](review-clock.md#should-the-chooser-schedule-its-own-next-review) charges release too. Shadow steps measure computation counts, not capacity rented or CPU seconds.

## The whole week as one stretch

The smallest and largest share among the fifteen settings at each warm-up:

| warm-up | smallest share | at | largest share | at |
| ---: | ---: | --- | ---: | --- |
| 0 | 15% | horizon 1, slack 0 | 87% | horizon 16, slack 16 |
| 1 | 66% | horizon 1, slack 4 | 88% | horizon 16, slack 16 |
| 3 | 75% | horizon 2 or 4, slack 4 | 92% | horizon 1, slack 0 |
| 10 | 81% | horizon 4, slack 4 | 166% | horizon 1, slack 0 |

At zero delay and $(h,s)=(1,0)$ the follower pays exactly one worker-minute per job. A fixed pool with zero wait must cover the busiest minute: $94\times10{,}080=947{,}520$ worker-minutes against 150,331. The 15% reflects burstiness.

## A setting chosen on one day, judged on the next

Run yesterday’s lowest-share swept setting on a cold day. Compare it both to today’s best share and to **yesterday’s fixed pool**, which need not meet today’s waiting limit.

| Warm-up | Matched today’s minimum share | Chosen share | Waited less / same / more than yesterday’s fixed pool |
|---:|---:|---:|---:|
| 0 | 6/6 | 16–23% | 3 / 3 / 0 |
| 1 | 1/6 | 57–82% | 2 / 0 / 4 |
| 3 | 3/6 | 67–87% | 3 / 0 / 3 |
| 10 | 1/6 | 71–94% | 3 / 0 / 3 |

At positive delays the choice matched today’s best in only 5 of 18 cases. The largest misses were at most four printed points at delays 1 and 3, nine at 10. Against yesterday’s fixed pool it saved rent in all 24 but waited longer in ten. On day 7 at delay 3 it paid 26,533 versus 46,112 and waited 28,166 versus 18,493.

## The week read as an input

On **arrivals alone**, exact one-minute staffing travels 83,084 workers in 6,504 one-way runs, the longest moving 90. Holding within 8 saves 42,486 against an [upper bound](stateless.md) of 45,144; within 16 saves 65,222 against 69,437. Applied to backlog instead, slack 4 beat zero on printed share at all five horizons at delays 1 and 3; slack 16 lost to 4 in nine of ten.

## Where following loses on this week

At $w=10,h=1$, the three slacks cost 166%, 135% and 112% of fixed rent. The first pays 653,505 against 393,237 and peaks at 454 workers against 39: the backlog grows while the new workers warm. Even at $w=3$, zero slack with that horizon saves rent (92%) but peaks at 229 against 33. A host priced on peak would choose differently.

## What an offline replay of submission times cannot show

Real jobs vary in length, starts can fail and users can react to waiting. None does here. One week, one cut into days and a finite menu do not establish a staffing default.

## Does the order pay?

**Four hours of memory lost part of its lead over one hour when minutes were shuffled, yet both bills fell.** A relative win is not evidence that preserving order lowers a bill.

```sh
cargo run --locked --offline --release --example flux -- --order-utility
```

Shuffle minutes within consecutive blocks including day one, starting afresh from the recording for each block length and SplitMix64 seed 1–16. Blocks divide a day; their totals and order stay fixed. These are synthetic permutations, not new workloads. Permuting whole visits to a returning load likewise keeps their internal order; shuffling ticks within visits does not. Only the scorer may see visit labels. Judge recovery by fresh service, not a restored roster.

After a common first day per input and host, charge every acting pool rent, wait and movement through its own drain. Sum equally over the four start delays and prices 0, 1, 4, 16 per start or stop. The [halfway rule](unattended.md#does-less-headcount-movement-mean-less-jerk) moves halfway toward the queue capped at 128, rounding up. It now pays the same delays as the others; its earlier instant-start, last-arrival cutoff is a separate control.

The **plain bill** sums each host’s cheapest of halfway, holding 15 spare and its best fixed station in hindsight. On the recording that was 3,750,159 worker-minutes; [unattended](unattended.md#what-runs) cost 3,806,943 and freezing its first pick 3,808,500. Recompute the denominator on each shuffle. Fixed stations can get cheaper without changing setting; halfway and the one-minute rule cost more on every day shuffle.

For adjacent [lookbacks](lookback.md), compare longer/shorter at these block lengths (minutes): 5/1 at 5, 15/5 at 8, 60/15 at 60, 240/60 at 240 and 1,440/240 at 1,440. Also compare daily reselection with freezing at 1,440. Require a cheaper long rule on the recording, a higher own bill on **every** shuffle, and a minimum loss of lead greater than the full seed range of that paired loss. No contrast passed.

At 240 versus 60 the recorded lead was 100,611. It shrank by 55,313–91,140 across seeds, always more than the spread of 35,827, but the longer rule itself got cheaper. For reselection the loss of lead ranged from −7,517 to 6,194. This tests sensitivity, not confidence or the price of computing the rankings.

## Which staffing decision changed first?

Keeping two workers saved **6** worker-minutes at the first different action.
Taking that action alone **cost 6 more** by the time the queue emptied.
Following the entire schedule chosen from ordered observations instead
saved **1,837**. These are three different comparisons on the same arrivals.

```sh
cargo test --locked --offline --example flux first_staffing_change_from_order -- --ignored --nocapture
```

To isolate order, change the decision clock for this test. One host takes
three minutes to start a worker and charges four for each start or stop.
All pools use 15 spare on day one. From day two, every four hours choose
one of 7, 10, 15, 20 or 24 spare, breaking ties toward fewer. The **frozen**
prior stays at 15. Both learners rank five continuously running fixed
stations by the bill in the previous complete four-hour block:

* **Counts** keeps the histogram of per-minute arrivals in each block.
  Expand in ascending order, then apply the same shuffle as above with
  seed 0, advancing the generator across blocks. This gives one possible
  order, not an average over orders. Sorting alone would group bursts.
* **Ordered** uses the minutes as they arrived. Neither learner needs
  observations from the current block to choose its spare allowance.

Only the station simulations see reconstructed arrivals. On each input
every acting pool sees that input in full, sizes every minute on its own
queue, carries its own starting workers and holds its last allowance
through drain. Rent and waiting each cost one per worker or job per minute.
On the [Google week](#the-data)
the bills from day two were **248,197 frozen, 238,449 counts, 236,612 ordered**.

At minute 2,880 (zero-based) the learners first requested different
allowances, 20 and 24. Neither changed the headcount relative to the other
until 2,907. Both had 27 workers and ten jobs to serve, so the two-minute
target was five. Counts cut to 25, paying $25+2\cdot4=33$; ordered kept
27 and paid 27. Use 24 spare for just that minute and return to the counts
schedule. Through minute 2,912 the successive bill differences are
$-6,+5,+1,+1,+1,+4$. Both pools now have 24 ready workers and no queue.

On the 16 **synthetic** four-hour shuffles the counts schedule cannot
change, but its bill can. Ordered beat it on eight; taking only the first
different action beat it on four. Neither comparison tied. Keep this as
a timing check, not a reason to retain every minute: the reconstruction
rule is only one alternative, computation is unpriced, and these are not
the minute-by-minute 60 and 240 lookbacks above.
