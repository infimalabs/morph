# Do the four kept changes add up in one rule?

Three of them do, on the cases tried. The fourth, a wider menu of ways to size the pool, helps where starts are instant and does harm where starts queue and readings are old.

One rule carrying all four, with nothing set by a caller, was run on 54 cases. Add its bills and it paid **3.09%** more than the best fixed band of each case, a band nobody could pick until the case was over. The rule as landed paid **12.08%** more. But in its worst single case the rule with all four paid **62,009 against 46,593** for the same rule without the wider menu.

```sh
cargo run --locked --offline --release --example flux -- --live-kept
```

## The four changes

The [live run](../live.md) put the unattended rule in charge of a pool of real threads. It uses the band whose [shadow pool](../governor-account.md#the-governor) has paid least.

Four later trials each changed one thing in that rule and judged the change alone. Each was worth keeping somewhere.

- **Measured starts.** The shadow pools use the host's count of the ticks the rule's own starts took, in place of a figure told once. [Its trial](facts.md#measured-starts-kept)
- **Aged shadows.** When the rule's readings come late, its shadow pools get readings just as old. [Its trial](facts.md#aged-shadows-kept-with-a-cost)
- **Both ways of sizing.** Each band is offered twice: sized to clear the backlog alone, and sized to clear the backlog and the arrivals due, taken to be the last tick's again. That makes ten candidates in place of five. [Its trial](facts.md#can-the-rule-choose-how-to-size)
- **Reset when moved from outside.** When something other than the rule sets the pool's size, the shadow pools are set once to the real pool's size and backlog. [Its trial](facts.md#does-it-help-to-restart-the-shadow-pools)

Changes that were tried and rejected stay out: forcing the arrivals forecast on every band, restarting the shadow pools at every ranking, and a cap on growth.

Nobody tells the rule when something outside it has moved the pool. It remembers the size it last asked for, and when the pool it is handed is some other size, it takes that as a move from outside.

## Is it still the same rule?

The rule and its four switches are one piece of code, `examples/flux/live_rule.rs`.

- With every change off, it asks for the same pool size as the landed rule at every tick. The landed rule is separate code, and the command checks this on every case, without threads, before it bills anything.
- With one change on alone, it is the rule of that change's own trial, because those trials run this same code with that change alone. The tour still checks the figures each of them published.

So one rule in place of four adds no behaviour of its own. Every difference below comes from combining the changes.

## Eleven live cases

The cases, real threads, work clock and bill are the [three-facts trial's](facts.md#what-each-paid).

| Case | Best of ten fixed bands, known afterwards | As landed | All four |
|---|---:|---:|---:|
| On time, starts take 3 ticks | 38,980 | 39,045 | 39,045 |
| Instant starts, rule told so | 32,944 | 36,143 | 32,944 |
| Instant starts, rule told 3 | 32,944 | 36,164 | 32,944 |
| Host begins one start a tick | 42,322 | 45,084 | 42,322 |
| Too fast: 0 and 32 jobs on alternate ticks | 34,576 | 34,576 | 34,576 |
| Every reading 1 tick old | 39,610 | 39,696 | 39,991 |
| 4 ticks old | 40,956 | 41,994 | 41,166 |
| 16 ticks old | 44,964 | 49,851 | 47,447 |
| Still input, billed day opens with 0 workers | 26,366 | 26,665 | 26,366 |
| Still, opens with 16 | 23,040 | 26,195 | 23,040 |
| Still, opens with 64 | 25,966 | 26,265 | 25,966 |
| All eleven added | 382,668 | 401,678 | 385,807 |

Added together, the rule with all four paid **0.82%** more than the best bands and the landed rule 4.97% more. Its worst case was 5.52% above, with readings sixteen ticks old; the landed rule's was 13.69%. It paid exactly the best band's bill in seven cases.

It was dearer than the landed rule in one case: 39,991 against 39,696 with readings one tick old. That is the cost of aged shadows at one tick, already known from their own trial.

It also looks harder. On the on-time case it advanced 46,064 shadow pool-ticks against 31,669: sixteen imagined pools for each reading in place of eleven. That work is counted, not priced, and is not in any bill here.

### What each change does beside the other three

Take one change away, keep the other three, and run the eleven cases again.

| Change taken away | Eleven bills added | Against all four | Worst gap to a case's best band |
|---|---:|---:|---:|
| None | 385,807 | | +5.52% |
| Measured starts | 391,789 | +5,982 | +9.77% |
| Aged shadows | 388,744 | +2,937 | +10.87% |
| Both ways of sizing | 392,070 | +6,263 | +9.71% |
| Reset when moved from outside | 389,560 | +3,753 | +13.69% |

Every change does work here: taking any one away raises the eleven bills. The two instant-start cases need the wider menu, and the one where the rule is told three ticks needs measured starts as well. The cases with readings 4 and 16 ticks old need aged shadows, the still cases need the reset, and the host that begins one start a tick needs measured starts.

Two changes also cost a little in one case each. Aged shadows cost 295 with readings one tick old, and the wider menu cost 135 with readings four ticks old.

## A wider set

Eleven cases on two recorded days are few. The same rules were run on 48 more, without threads, by the replay the live runs are checked against: each adjacent pair of the seven recorded days, on two hosts, with readings 0, 1, 4 and 16 ticks old. On one host starts take three ticks. The other begins only one start a tick, so a worker asked for behind others waits its turn. The rule is told three ticks on both. Nothing outside the rule moves the pool in these cases.

| Rule | 48 bills added | Against the best bands added (2,041,369) | Worst gap to a case's best band |
|---|---:|---:|---:|
| As landed | 2,299,146 | +12.63% | +69.92% |
| All four | 2,109,939 | +3.36% | +37.02% |
| All but measured starts | 2,132,076 | +4.44% | +23.41% |
| All but aged shadows | 2,146,943 | +5.17% | +31.55% |
| All but both ways of sizing | 2,089,817 | +2.37% | +18.84% |
| All but reset when moved from outside | 2,109,939 | +3.36% | +37.02% |

The rule with all four was cheaper than the landed rule in 36 cases, the same in 1 and dearer in 11.

Measured starts and aged shadows do work here as well: taking either away raises the 48 bills, by 22,137 and 37,004. The reset has nothing to do, because nothing moves the pool from outside, and it changes no bill.

### The wider menu does harm here

Taking away both ways of sizing, alone, *lowers* the 48 bills added by **20,122** and brings the worst gap from 37.02% to 18.84%.

The worst case of the rule with all four is the host that begins one start a tick, scored day 2, with readings sixteen ticks old. The best fixed band there, 24 spare sized on the backlog, paid 45,256.

| Rule | Bill | Workers ready | Workers not yet ready | Jobs waiting | Billed ticks on a band sized with the arrivals due | Ticks its starts took, mean |
|---|---:|---:|---:|---:|---:|---:|
| As landed | 55,031 | 31,437 | 5,079 | 18,515 | 0 | 11.04 |
| All four | 62,009 | 34,767 | 7,236 | 20,006 | 122 | 12.55 |
| All but measured starts | 48,896 | 35,532 | 3,012 | 10,352 | 0 | 11.46 |
| All but aged shadows | 49,484 | 34,001 | 3,290 | 12,193 | 0 | 11.19 |
| All but both ways of sizing | 46,593 | 35,045 | 2,309 | 9,239 | 0 | 10.97 |

**What was measured.** Take away any one of measured starts, aged shadows and the wider menu, and the rule paid 48,896, 49,484 or 46,593. With all three it paid 62,009, with or without the reset. Only with all three did the rule move to a band sized with the arrivals due in this case, for 122 billed ticks. Against the same rule without the menu it then paid three times as much for workers not yet ready and twice as much for jobs waiting, and its starts took longer.

**What is guessed.** Why the shadow pools favoured that band is not tested. A shadow pool treats every start as taking the same number of ticks, however many workers are asked for at once. On a host that begins one start a tick, a start takes longer the more are queued ahead of it, and that depends on what the rule asks for. The measured mean comes from the band in force and is then applied to every candidate, including ones that ask for more at once. If that is the cause, shadow pools under-price exactly the candidates the wider menu adds. A trial that gives the shadow pools the host's queue would test it.

The harm is not uniform. On the same host with readings sixteen ticks old, the rule with the menu was cheaper on scored day 3, 49,147 against 53,772, and on scored day 7, 42,526 against 43,552.

## Is it ready to be the default?

The bar is: close in aggregate, with nothing configured.

Five of the 48 replayed cases are live cases too. Counting each case once gives 54, and the best fixed bands of those cases add to 2,217,205.

| Rule | 54 bills added | Against the best bands added | Worst gap to a case's best band |
|---|---:|---:|---:|
| As landed | 2,485,154 | +12.08% | +69.92% |
| All four | 2,285,775 | +3.09% | +37.02% |
| All but both ways of sizing | 2,272,051 | +2.47% | +18.84% |

**In aggregate, yes.** With or without the menu, the rule is within about three percent of a comparison no rule could use, because the best band is chosen separately for each case after the case is over. Nothing is configured. The landed rule is twelve percent above.

**Case by case, no.** The rule with all four has one case 37.02% above its best band. Every case where it is more than 10% above has readings sixteen ticks old. Without the menu it is at most 18.84% above on the replayed cases and 9.71% above on the live instant-start case, where the menu is what closes the gap.

So this trial does not name one default. Measured starts, aged shadows and the reset each did work beside the others and belong together. The wider menu won 6,263 on the eleven live cases and lost 20,122 on the 48 replayed ones, and should not join them until the cause of that loss is known.

## What is checked

Every figure is taken on the work clock or in a thread-free replay. No decision uses wall time or machine load. Each live arm must complete the same jobs by count and combined hash, and must match its replay in the size asked for at every tick and in the bill split three ways. The equality with the landed rule is asserted on all 59 runs.

## What this does not show

- One recorded week. The 48 replayed cases reuse six overlapping pairs of its days and are not independent.
- The original 48 replayed cases had no instant-start host or outside command, and only tested removing one change from four. The [three-change shakedown](#should-the-three-become-the-default) below tests these separately.
- Shadow work is counted and not priced. A host that pays for it has to set sixteen pools against eleven itself.
- The [three-facts trial's limits](facts.md#what-this-does-not-show) apply: fixed bands short of the best schedule, and jobs of one tick.

## Does pricing the start queue fix the ranking?

**It explains part of the original loss, but knowing the queue and learning it are not interchangeable.** On the original worst case, giving each shadow the true launcher from the first tick removed the wider menu's penalty against the narrow menu under that same model. Learning the launcher from completed starts did not. Neither result justifies adding the wider menu to the default.

```sh
cargo run --offline --release --example flux -- --shadow-starts
```

The only change is how a shadow prices starts. Previously, ten workers requested together all began immediately and each took the same measured time. Now a shadow pays for every requested worker immediately, but begins only as many starts per tick as its launcher allows. Build time starts at launch; a cut cancels the newest requests, including unbegun ones, first. Each of the ten candidates and six lookback rules has its own queue. The real host, readings, ranking windows and reset rule are unchanged. No caller supplies a number.

The **inferred** launcher reads only completed starts: their cumulative count and elapsed ticks, and the duration of the last one. While durations agree it keeps the measured-mean model: identical durations do not prove unlimited capacity. When durations differ, it uses the largest observed batch of completions in one delivered tick as its launch rate and the shortest observed last duration as its build time. With constant build time, a completion batch is a launch batch shifted in time, less any cancellations. Without enough demand to exercise the limit, this estimates only a lower bound on throughput; changing build time could also look like queueing. The **known** control gets the actual rate and build time of the queued host from tick zero. Parallel starts require no queue, so that control keeps the original measured timing there too.

### The case that prompted the test

Day 2, one start begun per tick, readings sixteen ticks old. The best of ten fixed bands cost 45,256. The last column counts scored ticks on a band that included forecast arrivals.

| Menu and start price | Bill | Ready worker-ticks | Not-ready worker-ticks | Waiting job-ticks | Forecast ticks |
|---|---:|---:|---:|---:|---:|
| Wide, mean | 62,009 | 34,767 | 7,236 | 20,006 | 122 |
| Wide, inferred queue | 64,453 | 34,613 | 8,132 | 21,708 | 149 |
| Wide, known queue | 48,888 | 35,532 | 3,004 | 10,352 | 0 |
| Narrow, mean | 46,593 | 35,045 | 2,309 | 9,239 | 0 |
| Narrow, inferred or known queue | 48,888 | 35,532 | 3,004 | 10,352 | 0 |

The inferred launcher first saw unequal durations at tick 36; its final estimate was one start per tick and three ticks to build, the true values. Yet its wide rule used the forecast for 149 ticks, versus zero with the known queue. Later evidence changes future launches; it does not rewind the shadow queues, bills or lookback rankings accumulated before the evidence arrived.

### Does that result travel?

| Start price | 11 live: wide / narrow bills added | 48 replay: wide / narrow bills added | 48 replay: worst wide / narrow gap |
|---|---:|---:|---:|
| Measured mean | 385,807 / 392,070 | 2,109,939 / 2,089,817 | 37.02% / 18.84% |
| Inferred queue | 385,807 / 392,070 | 2,130,595 / 2,091,181 | 42.42% / 18.84% |
| Known queue | 385,807 / 392,070 | 2,108,041 / 2,098,534 | 33.88% / 33.05% |

On the eleven live cases the wide menu's worst gap was 5.52% with every price. The 48 replay cases include delayed readings on the crowded host. Even pricing the true queue from the outset leaves the wide menu 9,507 dearer in total than the narrow menu under the same price. Its remaining worst gap is 33.88% on day 7 with readings sixteen ticks old. The inferred wide rule's worst is still day 2 at that age, now 42.42%. The two sets overlap; their totals should not be added.

**Verdict:** the known-queue intervention confirms that queue pricing can remove the menu penalty in the original case. It refutes queue mispricing as a sufficient explanation across the week. One candidate for the remaining loss is that even accurate past costs rank candidates too late when observations are stale. That is not established here. On every parallel-start case the command asserts identical requested sizes tick for tick within each menu. Each of the six live arms also matches the independent replay in every size and bill component and completes the same work by count and hash. These are service bills on one reused week, not a price for the extra shadow computation.

## Should the three become the default?

**Keep the landed rule as the general default. Prefer the three changes together on the tested queued host.** They cut its bill on all 24 day/age pairs. All six regressions were at one tick of delay, including after an outside command; none exceeded 295 units. Their frequency in one week is not a deployment probability. The [unbroken week](#carry-the-pool-or-empty-it-daily) separates the gains from the reset.

```sh
cargo run --offline --release --example flux -- --three-kept
```

The five policies were the landed rule, measured starts plus aged shadows plus the self-triggered reset, and the same rule with each change removed separately. All five rank **five backlog bands**, not the wider menu. The comparator is the cheapest of ten fixed bands for that case, chosen afterwards. The eleven original work-clock cases check job count, checksum, each requested size and the three bill components against thread-free replay. The 48 original replays keep their two hosts, six adjacent day pairs and ages 0, 1, 4 and 16. Another 24 use the same pairs and ages on an honestly reported instant-start host. Six more issue an outside command with late readings. Six replay rows repeat live cases; each counts only once below.

| Policy | Service bill, 83 distinct cases | Change from the three | Worst gap to best fixed | Cheaper / tied / dearer than landed | Shadow pool-ticks |
|---|---:|---:|---:|---:|---:|
| Landed | 3,787,989 | +431,693 | 99.75% | 0 / 83 / 0 | 2,624,336 |
| Three | 3,356,296 | — | 23.42% | 64 / 13 / 6 | 2,624,050 |
| Remove measured starts | 3,390,839 | +34,543 | 23.42% | 57 / 20 / 6 | 2,624,072 |
| Remove aged shadows | 3,580,874 | +224,578 | 68.93% | 32 / 49 / 2 | 2,624,215 |
| Remove self-triggered reset | 3,360,180 | +3,884 | 23.42% | 61 / 16 / 6 | 2,624,050 |

The best fixed bills sum to 3,261,955. The three finished **2.89% above** that sum versus **16.13%** for landed. Removing any one change increased the total; that does not mean it helped on every case. No policy number was set by a caller. Each eligible delivered reading advances eleven shadow pools; counts include training and stop at each arm's own drain. They do not price the work of retaining delayed frames, measuring starts or copying state.

**Every distinct regression** was on recorded arrivals at age one. “No override” means the rule controlled the opening:

| Host | Scored day | Opening | Landed | Three | Extra cost |
|---|---:|---|---:|---:|---:|
| Parallel, 3 ticks | 2 | No override | 39,696 | 39,991 | 295 |
| Parallel, 3 ticks | 3 | No override | 40,039 | 40,136 | 97 |
| Parallel, 3 ticks | 4 | No override | 39,329 | 39,368 | 39 |
| Parallel, 3 ticks | 7 | No override | 33,515 | 33,544 | 29 |
| Instant | 6 | No override | 34,208 | 34,209 | 1 |
| Parallel, 3 ticks | 2 | Set to 0 | 40,059 | 40,227 | 168 |

On the 24 instant-start cases the three won 17, tied six and lost one. The largest remaining gap to a fixed band was **23.42%**: instant starts, scored day 7, age 16. The three paid 49,988, landed 63,910 and the best fixed band 40,503. Removing aging brought the bill back to 63,910. The other two removals left it unchanged. That isolates what helped against landed on this case, not why the best band still did better.

**Outside commands and old readings.** At the opening of day two, override every arm, including the fixed bands. The rule still receives its normal current headcount and delayed pre-service backlog, not a flag naming the override. These measurements describe different ticks; the reset cannot reconstruct the current queue from the old backlog.

| Input and outside command | Reading age | Best fixed | Landed | Three | Three without reset |
|---|---:|---:|---:|---:|---:|
| Still 16 jobs/tick; set to 16 | 1 | 23,040 | 37,531 | 23,040 | 23,040 |
| Same | 4 | 23,040 | 39,063 | 23,040 | 23,040 |
| Same | 16 | 23,040 | 46,022 | 23,040 | 23,040 |
| Recorded arrivals; set to 0 | 1 | 40,029 | 40,059 | 40,227 | 40,354 |
| Same | 4 | 41,415 | 42,622 | 41,659 | 41,659 |
| Same | 16 | 46,627 | 52,463 | 49,021 | 49,025 |

On the still, late cases the three reached the service floor, but removing the reset **also** reached it. The reset gets no separate credit for those wins. On the recorded one-tick case the reset saved 127 next to its other two changes, yet the combination was still 168 dearer than landed. A guess that fresh backlog would help after a move is not a measured result: no arm received it. These results cover one-tick jobs and fixed reading delays on declared hosts, not a fleet with unknown or changing delays.

## Does subtracting recent capacity correct a late backlog?

**Reject this estimate as a general change.** With sixteen-tick-old readings on the real pool it made the problem it was meant to solve worse: the governor started 7,215 workers instead of 240, and jobs waited longer. With one-tick-old readings it often helped, but not on every input. The switch is off by default.

```sh
cargo run --offline --release --example flux -- --correct-backlog
```

The estimate starts with the delivered backlog, adds the last reported arrival count for each unseen tick (zero if unavailable), subtracts one unit for each worker held in each intervening tick, and floors the result at zero. It counts the size actually applied, even when an outside command overrode the request. Each simulated pool uses its own size history to make the same estimate. The reset still sees the original reading. The caller supplies no number.

| Reading age (ticks) | Three changes | With backlog estimate | Best fixed alternative per case, summed | Estimate cheaper / tied / dearer |
|---:|---:|---:|---:|---:|
| 0 | 831,400 | 831,400 | 803,421 | 0 / 23 / 0 |
| 1 | 768,000 | 759,003 | 754,395 | 16 / 0 / 4 |
| 4 | 812,562 | 869,295 | 798,992 | 3 / 1 / 16 |
| 16 | 944,334 | 1,506,232 | 857,461 | 2 / 0 / 18 |
| All 83 distinct cases | 3,356,296 | 3,965,930 | 3,214,269 | 21 / 24 / 38 |

The fixed alternative is the cheaper of ten bands and every once-sized pool from 1 to 256, chosen after seeing the case. It is not the least bill of a changing schedule. The corrected rule's worst gap was **+261.84%** on the queued host, day 3, age 16; it cost 162,103 against 44,800 for 26 held workers. Without the correction the worst gap was +23.42%, on the instant host, day 7 at the same age. On all 23 current-reading cases the command compares every requested size, not just the final bills.

On recorded day 2, with three-tick starts and readings sixteen ticks late, real workers reproduced the replay: the three-change rule paid 47,447 (37,302 ready, 720 warming, 9,425 waiting); the corrected rule paid 50,790 (33,394 ready, 7,657 warming, 9,739 waiting). Every arm finished the same 43,775 jobs across both days. Held capacity is not completed service: a warming or idle worker counts fully in the estimate. Repeating the last arrival count can also overshoot or undershoot. The experiment tests those assumptions together; it does not establish which one caused the loss or what an actual completion meter would do.

## Carry the pool or empty it daily

```sh
cargo run --locked --offline --release --example flux -- --live-week
```

The [three changes](#should-the-three-become-the-default) cost 2,973,867 against 3,285,112 for landed over the unbroken week. Three hosts (parallel three-tick starts, one start begun per tick, instant) each see readings aged 0, 1, 4 or 16 ticks. Day one trains; days two to seven and the drain are charged. The comparison is the cheaper of ten fixed bands and a pool sized once (try 1–256), chosen after each run. Shadow work is counted, not priced.

| One week, 12 runs per column | Carried | Empty every arm at each billed day's opening |
|---|---:|---:|
| Landed | 3,285,112 | 3,513,037 |
| Three | 2,973,867 | 3,215,203 |
| Without measured starts | 2,992,751 | 3,244,025 |
| Without aged shadows | 3,176,637 | 3,393,700 |
| Without reset | 2,973,867 | 3,207,903 |

Without daily emptying, the three are 1.63% above the cheaper alternatives versus 12.26% for landed, and win 10 runs and tie two. The reset has nothing to do. Emptying daily makes it cost 7,300 net (four wins, eight losses); the other two changes still beat or tie landed in all twelve. The worst remaining gap at age 16 rises from 3.49% pooled across the three hosts to 7.19% after daily emptying. The parallel age-16 case completed the same jobs and hash on threads and matched each arm's requested size in replay. This is one recorded week, not twelve independent workloads.

### Ask for a size or copy a state?

```sh
cargo run --locked --offline --release --example flux -- --shadow-resize
```

The real headcount differs from the last request. At the next delivered count, the **full reset** copies the observed headcount and delayed pre-service backlog, treats workers as ready, then lets the band choose. **Size request** keeps its own waiting jobs, adds delivered arrivals once, and asks for the observed headcount under its own startup rules. Neither alters accumulated rankings. No reset leaves each shadow alone. The comparison changes three things together: queued jobs, readiness and the command on the reset tick.

| Openings, billed through drain | No reset | Full reset | Size request |
|---|---:|---:|---:|
| Nine cold two-day cases | 279,283 | 275,399 | 275,399 |
| Week, untouched | 2,973,867 | 2,973,867 | 2,973,867 |
| Week, open daily at zero | 3,207,903 | 3,215,203 | 3,214,327 |
| Week, open daily at 64 | 2,976,174 | 2,974,686 | 2,979,035 |

Do not replace one with the other: at zero a size request saves 876 over a reset, but no reset is cheaper; at 64 the full reset wins. On threads with 16 held and two jobs waiting, the reset makes the first shadow request 15 ready with one waiting; the size request leaves 16 ready and two waiting. Both nevertheless send the same commands and pay 23,040 versus 26,195 with no reset, matching replay and completing 46,080 jobs each. Different shadow state need not imply a different real decision.

## When does holding still pay?

```sh
cargo run --locked --offline --release --example flux -- --live-hold
```

In the 83 cold cases, fit a steady size from the last delivered day and refresh hourly, first available after an hour. Compare the cheapest steady size on those arrivals, or the peak mean over any sliding hour; rank either beside the bands. A third arm chooses a whole day of holding from yesterday's shadow bill. All compare against the cheaper fixed band or fixed pool chosen afterwards, not a runtime oracle.

| Hold policy | Change from no hold, 83 cases |
|---|---:|
| Cheapest steady size ranked | +36,330 |
| Cheapest steady size chosen daily | +14,893 |
| Busiest hour ranked | +34,148 |

On the prompting threaded case at age 16, ranking the busiest-hour size paid 47,130 versus 47,447 without holding and 52,343 with the cheapest-size ranker. Holding 25 throughout paid 42,544; nobody could know that would win beforehand. The busiest-hour arm still spent more waiting, and all three hold arms lost in aggregate across the twenty age-16 cases. In twelve carried weeks no hold cost 2,973,867 versus 2,979,789 for daily holding. Holding is off by default. In the cold cases the least-bill fits replayed 13,646,880 steady pool-ticks and the busiest-hour fit scanned 4,242,960 arrival ticks. That work is not in the service bill. This rejects the three fits, not holding as an available action.

## A stable scalar loop can cost a pool more

```sh
cargo run --locked --offline --release --example flux -- --live-clearing
```

For the fixed integer delay $d\ge0$ recurrence $x_{t+1}=x_t-gx_{t-d}$, every initial history decays exactly when $0<g<2\sin(\pi/(4d+2))$. See [Levin and May (1976)](https://doi.org/10.1016/0040-5809%2876%2990043-5) and [Kaewong, Lenbury and Niamsup (2005), Theorem 1.1, one lag](https://eudml.org/doc/52001). A mode satisfies $z^d(z-1)=-g$. On the unit circle, the first crossing satisfies $(d+1/2)\theta+\pi/2=\pi$; [all crossings go outward](../common-dial.md#safe-gain-for-this-plant-not-for-every-plant). At equality an oscillation persists. The clearing horizon $H$ with $g=1/H$ must strictly exceed the reciprocal boundary: at $d=1$ choose 2, not 1. At $d=2$ the critical horizon is golden (the gain is inverse golden); at $d=4$ it is $1+2\cos(\pi/9)$, not the charge-3 root alone. At $d=3$ the horizon's charge lies strictly between 4 and 5. The constant-history sweep at delay two finds decay at 0.617 and growth at 0.619; it does not prove stability.

The pool instead sees a nonnegative queue and corrects with integer capacity, a grant and warming workers. Hold the five bands, menu, ranking and bill fixed and change only the sizing target. Infer constant age from the first reading: ages 0, 1, 2, 4 and 16 give horizons 1, 2, 2, 3 and 11. Over 45 cases (three streams and hosts at five ages), the age-only law costs 10,418,560 versus 9,602,118 for fixed 2 and 12,805,759 for age plus one. It wins against fixed 2 on the step down (1,808,173 vs 1,869,009) but fails the declared test: beat the cheapest single fixed horizon in total and cost no more than fixed 2 on any stream. Initial age does not measure intermittent delivery.

Adding the completed-start mean to the delay fails the second test: cost no more than 1% above fixed 2 on every set and over 1% below on one. Across 336 cases the set bills rise 24.20% (six changing streams), 4.77% (twelve generated) and 20.29% (ten steady), despite a local 5.33% saving on generated inputs at age 0. At age 16 on the changing streams, it cuts starts from 22,023 to 2,023 but leaves 6,110,544 waiting job-ticks instead of 1,521,975. The pool pays for the queue, not for asymptotic decay of signed error. Keep fixed 2 on this comparison.

## Shorten arrival memory, not the bill record

```sh
cargo run --locked --offline --release --example flux -- --live-forget
```

On 15 streams from one recorded week, three hosts and four reading ages, hold each menu fixed and change only the daily election of a lookback: all bills, last day, or since the election last changed. Through day one keep the starting band; the scores first differ at the end of day two. The measured menu uses RMS of the last 1440 delivered ticks. Comparators hold a band or pool fixed or, on changing streams only, sum daily best spare-count bills (a hindsight splice).

| Menu | All bills | Last day | Since change |
|---|---:|---:|---:|
| Built-in counts | 104,146,320 | 104,918,436 | 104,713,619 |
| Measured counts | 54,364,989 | 54,415,560 | 54,417,951 |

Last-day ranking on measured counts wins seven streams and loses eight; a ramp down helps the reset window and a ramp up hurts it. On the fourfold busy-day stream, the two schedules can choose different lookbacks while most paired daily bills tie (48 of 72 built-in; 42 of 72 measured). A shorter span of *arrivals* helps [size reserves after shifts](../menu.md#bills-when-the-stream-changes); a shorter record of *bills* did not lower the total. No result for midday shifts or elections more often than once a day.

### Should one governor rank whole governors?

```sh
cargo run --locked --offline --release --example flux -- --live-squared
```

The parent prices eight competing governors' saved band recommendations only when the corresponding arrivals are delivered. Each has its own imagined pool and measured-start input. A switch applies the saved band to the real pool's current state, not the winner's imagined workers or waiting jobs. After day one, rank daily on all bills or tick by tick at one of six lookbacks. The panel uses twelve runs each of ten steady and six changing streams from one week; the recorded total is in both. Add the best single candidate across a stream to the earlier fixed and daily hindsight comparators.

| Policy | Worst stream gap | Total bill |
|---|---:|---:|
| Parent, daily on all bills | 33.06% | 57,791,521 |
| Parent, each tick on the last day | 15.82% | 55,799,738 |
| Single 240-tick governor | 12.59% | 55,323,207 |

The parent narrowed the spread of worst-stream gaps (125.45 vs 602.49 points across scores vs single candidates), but neither prespecified parent beat the single governor on its worst stream. Last-day ranking advanced 185,680,032 shadow pool-ticks vs 21,275,903 for the single rule; that work is not in the service bill. The worst parent runs had prompt readings and queued starts, so solving reading delay alone is not enough. This rejects carrying a second ranking level here, not workload self-similarity.

### Do the cubic factors cost less?

```sh
cargo run --locked --offline --release --example flux -- --live-stations
```

Keep the recommended controller and 240-tick RMS input. Compare the five factors from [`cubic`](../../../../src/cubic.rs), represented to 32 binary places, with the five [rounded counts divided by 15](../governor-account.md#where-the-five-proportions-come-from). Round the final product to a worker, halves up. The [three stream sets](../menu.md#what-was-run) have six changing-size, twelve generated and ten steady streams; each uses twelve runs. The changing and generated sets include daily hindsight, the steady set does not.

| Set | Rounded factors | Cubic factors | Change in worst stream gap |
|---|---:|---:|---:|
| Changing size | 29,624,183 | 29,679,458 (+0.19%) | +0.52 points |
| Generated | 46,031,441 | 46,100,775 (+0.15%) | −0.24 points |
| Steady | 25,699,024 | 25,722,154 (+0.09%) | +0.01 points |

The declared test requires less than 1% change in the total and less than one point in the worst stream gap on every set; all three pass. All totals rose. On the even generated step down a single stream's gap moves from 8.32% to 10.18%, outside one point: set agreement does not bound each stream. This supports dropping the reference count 15 when the stated tolerance is acceptable, not choosing the exact factors on cost alone or claiming a CPU saving.

