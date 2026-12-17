# What a change of setting costs midway, taken back, split or never ending

**How much does changing a setting cost, apart from running at that setting?** Carry one pool through the week. In each minute subtract what a pool that had always held the current band paid for workers, waiting and moves. This stitched reference is an accounting comparison, not a schedule. At 16 worker-minutes per worker moved, the 11,520 single changes added **0.189%** of the summed reference cost in the day following each change; **3,717** cost less than their reference. Arrivals were recorded, not setting changes. The random plans use fixed seeds; the adaptive plans choose from past minutes only. [Restraint](restraint.md) measures daily decisions and limits on individual moves instead.

Prepare the [Google recording](../../README.md#replay-recordings) for the setting-change tables. The generated tests do not need it.

```sh
cargo run --offline --release --example flux -- --changes
cargo test --offline --release --example flux
```

The first command prints the setting-change tables. The [deferred-work comparison](#release-deferred-work-in-a-lull) has a separate command. Tests cover hand-worked changes, a zero-price constant plan, early stopping versus 970 full runs, seeded plans, the empty stream and releasing the last deferred batch.

The [stopping argument](#when-the-sum-may-stop) uses the model alone. The recorded comparisons use this week only.

Compare [scoring windows and terminal charges](replay.md#the-model).

## Can the same headcount remember two different moves?

Run `cargo run --offline --release --example flux -- --history`. This is a constructed two-tick comparison using the same [worker actuator](../../../examples/hunt/shop.rs), not another measured week. All paths start empty, hire or release over four ticks without jobs, and reach ten workers. Each then faces ten jobs per tick and may choose one size from 6, 8, 10, 12 or 14, held for both ticks. Workers warm for three ticks; on release, the newest leave first. Charge one per worker-tick, three per job left waiting each tick and a fee per worker moved. Earlier bills are sunk. There is no terminal drain and no credit for readiness beyond the window.

| Path at ticks 0–3 | Ready at tick 4 / next tick if held | Best size, move fee 1 | Two-tick bill | Final queue |
|---|---|---:|---:|---:|
| 6, 6, 6, 10 | 6 / 6 | 6 | 52 | 8 |
| 14, 14, 14, 10 | 10 / 10 | 10 | 20 | 0 |
| 6, 6, 10, 10 | 6 / 10 | 10 | 44 | 4 |

The middle row has the same headcount as the first, but its ten workers can already serve. In the first row the extra four cannot work in either scored tick. Releasing them saves eight worker-ticks of rent and costs four moves. Whether kept or released, the queues end the ticks at four and eight: the release bill is `12 + 3 × (4 + 8) + 4 = 52`. Raise the fee to two: sizes six, eight and ten tie at 56. Remove the fee: six still wins at 48. The physical difference is not a switching charge in disguise.

Even **size plus ready count** loses information: in the last row the same four warming workers will be ready *one tick sooner*. Retaining them now costs less than releasing them. For this two-tick commitment, knowing how many of the warming workers are due next tick suffices in addition to size, current readiness and queue: later cohorts cannot serve and the newest are retired first. For a longer replay the actuator carries counts by due tick, not the entire movement history.

**Control:** hold ten until tick six before presenting the same two ticks of work. Every cohort has now matured. Every candidate bill agrees across all three histories at every tested fee; holding ten costs 20. What survived compaction was the remaining warm-up, not a lasting preference for whichever direction the pool last moved. A longer service obligation could value late hires that this window does not.

## What is measured

Use the [whole recorded week](forecast.md#what-is-measured). With $w$ jobs waiting the pool needs $d = \lceil w / 2 \rceil$ workers, and from $n$ held it moves to

$$n' = \min(\max(n, d),\ d + s)$$

for a band of $s$ spare workers. Every $s$ from 7 to 24 is run; 7, 10, 15, 20 and 24 are the **stations**. A new worker is ready $r \in \{0, 1, 3, 10\}$ minutes after it starts, a ready worker finishes one job a minute, and the newest workers stop first. That is a model, not a measurement.

A **plan** is a list of minutes and the band entered at each. One pool is carried through the plan: its workers, ready and warming, and its waiting jobs pass across every change. In minute $t$ a run holds $n_t$ workers, leaves $w_t$ jobs waiting and starts or stops $m_t$ workers. At a price $\mu \in \{0, 1, 4, 16\}$ on a worker moved, that minute costs $c_t = n_t + w_t + \mu\,m_t$.

Let $s(t)$ be the band the plan has in force in minute $t$, and $c_t^{[s]}$ the cost of minute $t$ in the run that held band $s$ from the first minute of the week. The **stitched baseline** takes each minute from the held run of the band then in force, and the price of the plan is its cost above that:

$$\text{price} = \sum_t \bigl(c_t^{\text{plan}} - c_t^{[s(t)]}\bigr).$$

- A plan that never changes has price 0 at every $\mu$: its run is the held run.
- The baseline is not a run any pool could make. Where the band changes, its size passes from one held run to another and nothing is charged. The plan's pool is charged for every worker it moves.
- So the price is all that the changes add, in workers paid, jobs waited and workers moved, to a pool that had always held the band in force. A negative price is a saving against that baseline. It does not say the plan costs less than holding a station; cost against held stations is reported separately.

A change is **felt** from its minute through the last minute in which the plan's $(n_t, w_t, m_t)$ differs from the entered band's held run.
An **open** change lacks the rejoin certificate below when observation ends. Its reported duration includes only observed differences: if the last minute matches, that minute does not increase the duration, even if there are too few matches to certify rejoin.

**Recorded and placed.** The jobs and their minutes are recorded. The trace records no change of setting; every change here is placed by the study. Changes made midway, taken back, split and sized sit on a fixed grid of hours, all of it run. Random plans come from seeds 1 to 16 of a fixed generator, every seed counted. Plans chosen again are computed from the recorded minutes before each decision, with no seed.

## When the sum may stop

**After billing, keep the queue and how many workers could serve at each of the next $r$ ticks if nobody left.** For fixed warm-up $r>0$ and newest hires released first, these counts are suffix minima of the issued sizes, padded with zeros before startup:

$$F_j=\min_{t-r+j\le i\le t} n_i,\qquad 1\le j\le r.$$

Number workers oldest first. Position $k$ has survived since minute $t-r+j$ exactly when every size since then was at least $k$. Those survivors can serve at $t+j$. With next command $x$, charge the move from $F_r=n_t$ to $x$, let $\min(x,F_1)$ workers serve, and replace the list by $(\min(x,F_2),\ldots,\min(x,F_r),x)$. At zero delay keep size and queue; all $x$ serve immediately. Thus equal records give identical future receipts on common arrivals and commands, including commands chosen by the same band. This says nothing about two selectors with different scores.

**Why keep every distinction?** With arbitrary size commands, commanding zero exposes the queue and the old size through waiting and moves. At fixed size $H$, hold it and offer $H$ jobs per tick: successive queue changes reveal every $F_j$. Every nondecreasing list ending at $H$ is reachable by issuing that list from empty without jobs. So at fixed queue zero and size $H$ there are exactly $\binom{H+r-1}{r-1}$ distinguishable lists for $r>0$. A restricted menu need not distinguish them all.

For $r=3$, compare `1111` with `0111` (one size per minute). Only the first worker is ready now, yet both serve next minute. Conversely, `0011` and `0001` both have one worker, none ready, and agree through one more service. Only the first can serve the tick after that.

The program uses a conservative test: $r+1$ consecutive matching $(n,w,m)$ receipts after the last change imply equal records. It pays the joining minute first. On the [single changes below](#one-change-made-midway), this examines 615,276 minutes and leaves 38 changes open. Comparing whole pools takes 566,084 minutes; comparing queue and $F$ takes 565,768 and leaves 35 open. Count through the first match while both runs are live, otherwise through the longer drain. Extra state comparisons need not save CPU. Replay `cargo test --locked --offline --release --example flux post_bill -- --ignored --nocapture`.

**Silence need not bring the pools together.** Start with 30 jobs, delay three and ten spare. After five more minutes of zero arrivals, the queue is empty and ten workers remain. Allow seven spare for one minute: three releases are owed even though the pool now matches the always-seven run. Restore ten spare. Each further recorded zero costs seven in rent instead of ten: at zero demand the rule keeps $\min(n,s)$ forever. End the input instead and neither empty queue incurs another bill.

### What must stay in hire order after a restart?

**Keep the queue and one date per worker.** After billing tick $t$, write each date as $\max(1,\text{due}-t)$: a worker already ready and one due next tick can first affect the next bill at the same time. The list length gives the old size. When later hires can finish starting sooner, the retirement rule decides which order matters:

- The [thread-free host](../../../examples/flux/live.rs) drops the newest hires first. Keep all dates in hire order.
- [Crew](../../../examples/hunt/shop.rs) protects ready workers, then keeps the oldest among those still warming. Move the ones to the front, preserving hire order among **all other dates**. Workers due next tick mature before the cut.

For example, hire two at tick 2 and two at tick 3. Let the pairs be due at ticks 5 and 6 respectively, or 6 and 5. Either way, holding four gives `0, 2, 4, 4` ready from tick 4. **Cut to two at tick 4** and hold: both rules give `0, 2, 2, 2` in the first history but `0, 0, 2, 2` in the second. Neither pair is ready at the cut. Sorting the warming dates loses the answer.

**Why sufficient?** Assume one job per ready worker per tick, all requested starts begun at once, and common future arrivals, size commands within grant and start delays fixed when each hire begins. Next tick retain the requested prefix or hire the shortfall. The retained ones and any instant hires can serve. Charge for the new size, moves and jobs left waiting. Subtract one from retained dates, append new delays, clamp to at least one and apply the same ordering rule. This gives the next record, so the argument repeats through any cuts and regrowth.

**Why necessary?** Command zero with no arrivals: waiting and moves reveal the old queue and size. For equal sizes and queues, suppose the lists first differ at position $k$. Command $k$ next tick and hold, offering $k$ jobs each tick. The first $k-1$ dates contribute equally. At the earlier of the two dates at $k$, the queues differ. These probes require arbitrary commands, not just one band’s choices.

With fixed positive delay, dates already occur in increasing order allowing ties. Both lists then amount to the counts $F_j$ above: count dates at most $j$, or recover the dates by successive differences. At zero delay every date is one. This is a record for **future service and bills**, not earlier readiness, start reports or the selector. A worker hired at tick 0 or 1 and due at tick 2 gives the same date after tick 1 but reports a two-tick or one-tick start. Past scores can also change which command is issued.

**Which lists can occur?** Start empty. Choose the first three sizes and all four delays independently from 0 through 4, ending at size four. Each tick’s hires share a delay. Group adjacent equal dates into runs. With $m$ runs, their dates must satisfy

$$1\le d_i\le 4-m+i,\qquad 1\le i\le m.$$

For the host, each later run needs a later hire tick. A worker hired $a$ ticks before the last bill has date at most $\max(1,4-a)$. For Crew, the same argument applies to dates above one: they still occur in hire order, and ones can occur only at the front. **These conditions suffice.** Hire one run at a time over the last $m$ ticks, without cuts. Give run $i$ delay $d_i+m-i$, at most four. Thus even histories with cuts add no new lists.

Without a cut we see only the multiset of dates. Every sorted list meets the bound, since each later run needs a strictly larger date. That gives $\binom{7}{4}=35$ multisets. With cuts, choose the $m-1$ run boundaries in the three gaps between workers. For each run choose a date up to its bound, excluding the previous date. For instance, three runs give $2\times2\times3$ choices, or $1\times1\times2$ if ones are forbidden. Crew allows either no ones or a single leading run of ones; removing that run leaves the same bounds on the rest.

| Runs $m$ | 1 | 2 | 3 | 4 |
|---|---:|---:|---:|---:|
| Choices of boundaries | 1 | 3 | 3 | 1 |
| Host date sequences | 4 | 9 | 12 | 6 |
| Date sequences without ones | 3 | 4 | 2 | 0 |
| Crew date sequences | 4 | 7 | 6 | 2 |

Multiplying by boundary choices and summing gives **73** host lists and **45** Crew lists. The [restart test](../../../examples/flux/restart_order.rs) independently counts distinct responses. For all $5^7=78{,}125$ histories it checks both records against actual ready counts for each next size 1 through 4 held for four ticks, by which time every survivor is ready.

### What if only one worker can leave per tick?

**A worker’s position matters only if a cut can reach it before it matures.** Let $L_j$ be the known cap on newest-first departures on tick $j$ after restart. Write $C_j=\sum_{t=1}^j L_t$, with $C_0=0$. Keep the queue and the multiset of dates as for no cuts. Mark the date $d_i$ at its original position $i$ (oldest is 1, size is $H$) exactly when

$$C_{d_i-1}\ge H-i+1.$$

Only departures **strictly before** maturity count. A constant limit $L$ gives $C_{d_i-1}=L(d_i-1)$. After $j$ ticks the old survivors form a prefix whose length is the smallest size commanded since restart, including the opening. From the no-cut capacity at $j$ subtract the workers outside that prefix due by $j$. Every unmarked worker outside it is already due: removing it took at least $H-i+1$ departures. Treat later hires separately by their known dates; regrowth cannot restore an old worker.

Conversely, hold $H$ to recover the multiset. Whenever $C_j\ge H-i+1$, cut as fast as allowed to $i$ or to $i-1$ and hold. Subtract the two capacities at tick $j$ to learn whether worker $i$ was due. A zero followed eventually by a one reveals a marked date; an unmarked worker is already due at the first possible comparison, if any. Offering $H$ jobs per tick exposes capacity from queue changes. This proves exactness at fixed opening size and queue, with unrestricted arrivals and no other limits on cuts.

**The same total can buy different cuts.** With caps `[1,3]` over the next two ticks, `[1,1,2,1]` and `[1,2,1,1]` are interchangeable: the second departure must wait until the slow worker matures. With `[2,2]`, cut to two immediately with two arrivals. The first pool serves both, the second leaves one waiting. With no more arrivals the zero-spare rule commands **zero versus one** next tick.

The test compares records with actual responses for all 64 schedules allowing zero to three departures on each of the first three ticks. Later cuts cannot distinguish order: all four original workers are due by tick four. For constant caps:

| Maximum departures per tick | 0 | 1 | 2 | 3 or more |
|---|---:|---:|---:|---:|
| Distinct host responses on the four-worker family | 35 | 56 | 66 | 73 |
| Most responses given one ready-first record | 1 | 3 | 4 | 5 |
| Extra fixed-width bits given that record | 0 | 2 | 2 | 3 |

**Changing the retirement rule costs more than subtracting record widths suggests.** Hand the *same surviving workers* from Crew to the host. Their original order is not necessarily the order the host would have kept from the beginning. The test constructs each reachable order without earlier cuts and groups the host responses by Crew record. Within each group send the index of the response; the largest group sets the worst-case width.

Without a limit, 73 host records need seven bits and 45 Crew records need six. Yet `[1,1,2,2]` alone admits five hire orders: all interleavings except `[2,1,2,1]`, which violates the first run’s bound. **One extra bit cannot recover five answers.** Save the index before discarding order, or save the seven-bit host record directly; moving its ones to the front also recovers the Crew record.

```sh
cargo test --locked --offline --release --example flux restart_order -- --nocapture
```

## One change made midway

Every ordered pair of the five stations, at each hour of days 2 to 7 and each warm-up: 11,520 changes, each by a pool that had held the first band since the week began.

In sum the changed pools paid 702,211 fewer worker-minutes, waited 676,278 more job-minutes and moved 79,352 more workers than the entered bands. Change by change, the pool moved more workers than the entered band in 8,514 changes, as many in 429 and fewer in 2,577.

| Price | Summed price | Of the day after | A cost | Nothing | A saving |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | −25,933 | −0.006% | 5,481 | 419 | 5,620 |
| 1 | 53,419 | 0.012% | 6,071 | 233 | 5,216 |
| 4 | 291,475 | 0.058% | 6,789 | 184 | 4,547 |
| 16 | 1,243,699 | 0.189% | 7,649 | 154 | 3,717 |

The percent is the summed price against the entered band's held cost over the 1,440 minutes after each change, or to the end of its run. One change can be far from the sum: the dearest at a price of 16 is 5,436, which is 10.94% of its day after, from 7 to 24 spare at hour 3 of day 6 with a warm-up of 10. The largest saving at a price of 0 is 2,521, which is 6.74%, from 10 to 24 at hour 9 of day 6 with a warm-up of 1.

**When it is made.** Hours are counted from the start of the trace's day and each holds 480 changes.

| Hour | Jobs arriving, six days | Price at 0 | at 1 | at 4 | at 16 | Felt, mean minutes |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 9, fewest jobs | 4,325 | −55,840 | −51,348 | −37,872 | 16,032 | 97.3 |
| 3, most jobs | 7,903 | 28,623 | 32,323 | 43,423 | 87,823 | 24.7 |
| 23 | 5,827 | 18,477 | 22,985 | 36,509 | 90,605 | 43.1 |

Hour 9 is the cheapest hour at every price. Hour 3 is the dearest at 0, 1 and 4, and hour 23 at 16. Sorting all 11,520 changes by the jobs arriving in the hour that follows:

| Hour that follows | Changes | Price at 0 | at 1 | at 4 | at 16 | Felt, mean minutes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| fewer than 876 jobs | 5,760 | −256,136 | −212,342 | −80,960 | 444,568 | 65.2 |
| at least 876 jobs | 5,760 | 230,203 | 265,761 | 372,435 | 799,131 | 32.6 |

A change made before a quieter hour cost less at every price and was felt for about twice as long.

**How long it is felt.** The mean is 48.9 minutes. A change is felt for at most 15 minutes in 4,067 cases, at most 60 in 9,414 and at most 240 in 11,072; 448 are felt longer. The longest is 936 minutes, from 7 to 24 spare at hour 8 of day 7 with no warm-up. 38 are open, all made at hour 22 or 23.

### Release deferred work in a lull

**Smoothing a batch saved pool costs but usually cost the jobs more than it saved.** Run `cargo run --offline --release --example flux -- --lull-release`. This [replay](../../../examples/flux/lull.rs) changes *when jobs enter the queue*, not the spare setting. It compares submitting each job on arrival with holding every fourth arrival during hours marked busy. At each hour boundary compare the last two **completed** hours of original arrivals: a rise marks busy, a fall marks quiet, equality retains the label. The first two hours are unmarked. A busy-to-quiet transition releases the pending batch; an end-of-trace release is counted separately. No future low traffic is guaranteed.

Across 49 detected lulls, batches contained 146 to 1,447 jobs (19,104 total). Another 222 had to be released after the trace. For a batch of $b$ jobs over $s$ minutes, admit $\lceil ib/s\rceil$ cumulatively after the $i$th minute. All five schedules finish the same 150,331 jobs with horizon 2 and 15 spare. They share a 10,144-minute scoring window, drain any remaining queue, and pay to retire the last workers. The pool bill includes held workers, waiting *inside* the queue and worker moves. Total cost also includes one job-minute for each minute between original arrival and release: moving the queue outside the pool does not make it free.

| Release span | Job-minutes before release | Pool bill vs one-minute batch: wins / ties / losses | Total vs one-minute batch: wins / ties / losses |
|---:|---:|---:|---:|
| 1 minute | 1,341,040 | 0 / 16 / 0 | 0 / 16 / 0 |
| 4 minutes | 1,369,981 | 15 / 0 / 1 | 4 / 0 / 12 |
| 16 minutes | 1,485,671 | 16 / 0 / 0 | 4 / 0 / 12 |
| 64 minutes | 1,948,319 | 16 / 0 / 0 | 0 / 0 / 16 |

**Serving on arrival had the lowest total in all 16 warm-up/price combinations.** With ten minutes of warm-up and move price 16, spreading over 64 minutes cut the pool bill from 975,034 to 494,007. Counting deferred waiting reversed that comparison: 2,442,326 total instead of 2,316,074. Serving on arrival cost 471,458. This rejects the tested hold-and-release rule on this week. It does not determine how many eligible workers to wake or whether to admit an existing backlog all at once.

## A change taken back

The band changes and, after a gap, changes back. `alone` is the price of the first change made alone plus the price of the return made alone by a pool that had held the other band all week. 480 cases a cell, at a price of 16, as taken back / alone:

| Bands | Gap 1 | 5 | 15 | 60 | 240 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 10, 15, 10 | 12,732 / 63,807 | 47,018 / 74,367 | 72,465 / 90,229 | 52,723 / 51,321 | 51,713 / 51,713 |
| 15, 10, 15 | −9,193 / 40,320 | 19,500 / 18,817 | −3,105 / −1,181 | 51,233 / 53,276 | 53,946 / 53,946 |
| 7, 24, 7 | 28,443 / 272,219 | 98,295 / 217,094 | 196,233 / 211,039 | 249,774 / 238,235 | 239,596 / 232,208 |
| 24, 7, 24 | 51,545 / 212,331 | 203,524 / 184,425 | 91,793 / 125,552 | 235,041 / 239,118 | 242,628 / 243,044 |

The pair is not the sum of its halves. Taken back after one minute it is 10.4% to 24.3% of the sum in three of the pairs and a saving in the fourth. It is above the sum in some cells and below in others. Between 10 and 15 spare the pair equals the sum exactly at 240 minutes, at every price and in both orders; between 7 and 24 at a price of 16 it is 103.2% and 99.8% of the sum.

By the statement above, the pair equals the sum in any case where the first change has stopped being felt, by $r + 1$ minutes, before the return.

## One change split into steps, and by size

The band goes from 8 to 24 spare or back, at once or in 2, 4, 8 or 16 equal steps across 16, 64 or 256 minutes. `steps alone` adds the price of each step made alone at its own minute by a pool that had held that step's band all week. 120 cases a row; 12 splits at 4 prices is 48 rows each way.

| Way | Whole below its steps alone | Equal | Above | Whole below the change made at once |
| --- | ---: | ---: | ---: | ---: |
| up | 25 | 4 | 19 | 48 of 48 |
| down | 17 | 4 | 27 | 48 of 48 |

- **The whole is not the sum of its steps.** The four equal rows each way are the split with the steps farthest apart, 2 steps across 256 minutes, at each price.
- **Spread over steps, the change added less than made at once, in all 96 rows.** At a price of 16 the change up costs 37,463 at once, between 2,591 and 36,668 split; the change down costs 19,799 at once, and every split is a saving, from 689 to 15,974.
- **No rule in the number of steps or the span.** At 16 the change up across 64 minutes costs 9,557, 2,591, 9,127 and 8,792 in 2, 4, 8 and 16 steps.

A single change by size, 576 changes a row, at a price of 16:

| Spare workers changed | 1 | 2 | 4 | 8 | 16 |
| --- | ---: | ---: | ---: | ---: | ---: |
| up from 8 | 15,343 | 45,345 | 91,409 | 194,742 | 223,812 |
| down from 24 | 9,431 | 2,211 | 1,644 | −7,998 | 25,152 |

Going up, a change costs 295.5%, 201.6%, 213.0% and 114.9% of the change half as large. Going down, the price changes sign. Neither is a power of the size.

### Does geometric spacing help?

**Not consistently.** Keep the same 8→24 or 24→8 band sequence, 4 or 8 steps, and 64- or 256-minute nominal span $S$. With $n$ steps the original final change is at $T=(n-1)S/n$, not at $S$. Keep that endpoint. Space the $n-1$ gaps in proportion to $1,r,\ldots,r^{n-2}$, rounding cumulative offsets to nearest minute (halves up). This bunches changes early; reflecting the realized offsets about $T/2$ bunches them late. All nine integer schedules per case were distinct, with no coincident steps.

Rows cheaper than the matched control, **out of 32** (two directions × two spans × two step counts × four move prices). Each price sums the same 30 starts and four warm-ups. No paired prices tied.

| Gap ratio | Early vs even (64 + 256) | Late vs even (64 + 256) | Early vs 5/4, 3/2 | Late vs 5/4, 3/2 |
|---|---:|---:|---|---|
| 5/4 | 21 (9 + 12) | 7 (0 + 7) | — | — |
| plastic | 14 (6 + 8) | 4 (0 + 4) | 13, 20 | 12, 16 |
| 3/2 | 16 (8 + 8) | 9 (0 + 9) | — | — |
| golden | 17 (9 + 8) | 13 (0 + 13) | 11, 13 | 12, 13 |

At move price 16, four steps up across 64 minutes cost **2,591** above the stitched baseline at offsets `[0,16,32,48]`, **10,123** at plastic `[0,12,27,48]` and **13,629** at golden `[0,9,24,48]`. The `spacing` rows of `flux` print every signed price and realized cut. These are prices of a disturbance relative to its own sequence of held settings, **not** rankings of whole-week service bills or physical energy.

## A band that never stops changing

The [random, fixed-middle and past-only comparisons](repeated-bands.md) distinguish the price of a path from the cost of spending a week at its settings. A small difference in the bill can conceal different queues for much of the week.


The [review-clock study](review-clock.md) separates how often to decide from how much history to use. It also compares a clock that schedules its next review, restraint on the setting itself, and choosing individual settings from yesterday’s work.

## Trying another rule

A rule is a function that returns a plan: a list of `(minute, spare)` in rising minutes, the first at minute 0. `always::weigh` carries one pool through it and returns its price against the stitched baseline, its changes, its largest step and its most jobs waiting; `best_held` and `best_local` are the two marks. `always::drawn` and `always::chosen` are the two rules run here, and a third is one more function printed by the same loop. A rule that looks ahead of the minute it decides at is not a rule of this kind: `chosen` reads only the runs of the stations up to that minute.

## Reading

| Idea tested | On this week | Evidence |
| --- | --- | --- |
| Every change has a cost | In sum, in workers moved: yes. Change by change on this accounting: no | 79,352 more workers moved, and more in all 20 random rows and every seed; but 2,577 single changes moved fewer and 3,717 are a saving at a price of 16 |
| A change is an interval whose price is the sum of its parts | No, unless the parts are far apart | taken back and split tables; exact at 240 minutes between 10 and 15, and for 2 steps across 256 minutes |
| Spreading a change over an interval costs less than making it at once | Yes | 96 of 96 rows |
| The price grows as a power of the size | No | by-size table |
| Change in the lull | Setting changes cost less in aggregate before retrospectively classified quieter hours | the separate past-only lull trial deferred *jobs*, not settings; it lost to serving on arrival |
| The setting may change constantly | Only where a move is priced low and the warm-up short, or changes are hours apart | random table |
| With no foresight, land near both the best station and the best of each gap | With lookback equal to the gap: yes at four hours and a day; no at 15 minutes or less | chosen-again table; longer lookback changes the result |
| Deciding from the last minute beats changing at random | No | over the best by more in 15 of 16 rows |

## What is not shown

- **A measured fee for changing settings.** The base bills charge for workers held, jobs waiting and worker moves. The switch-fee comparison gives break-even prices for fixed plans, not a measured administrative fee or the behavior of a chooser that takes that fee into account.
- **Ramp-up and eligibility.** Here, a new worker serves no jobs during warm-up and then works at full capacity. A [separate two-worker test](counterflow.md#a-transfer-price-cannot-buy-a-license-or-a-ready-worker) models a slower first shift and forbidden assignments, not the effects of those constraints on this week.
- **Limits from outside.** No ceiling on the pool is imposed or lifted, and no worker is removed by anything but the rule.
- **Other settings and streams.** The one-setting trial changes horizons and limits but does not optimize them jointly. All comparisons here use one recorded week, and no result between tested prices is established.
- **Choosing the memory.** [Yesterday’s choice](review-clock.md#which-settings-are-worth-choosing-again-tomorrow) and [a pick from all completed days](lookback.md) are tested prospectively. Neither establishes an appropriate lookback for a different stream.
- **Causes.** The tables say what each change added, not why. The lull is cheaper on this week; nothing here shows it must be.
