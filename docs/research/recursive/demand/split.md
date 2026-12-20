# Split a fixed budget before requests arrive

Does recognising structure split a budget better than reacting to the last requests? On sparse bursts, yes. On a [week of cluster submissions](../replay.md#the-data), even the best fixed split after the first day was hard to improve on without moving units. The [example](../../../../examples/demand_split.rs) reports jobs served and units moved separately.

This report uses the [prepared Google trace](../replay.md#the-data); the stdin study below does not.

```sh
cargo run --locked --offline --release --features experimental --example demand_split
```

For anonymous counts on stdin, see [eight slots per activity window](../../coordination/activity-counts.md#which-queue-should-get-the-next-slot), including a gap and a change that reverses which rule serves more.

## When delivered counts hide demand

```sh
cargo run --quiet --locked --offline --features experimental --example demand_split -- --censored
```

One unit per queue delivers `(1,1)` on both `(3,1)` and `(1,3)` requests.
When the next budget rises from two to four, those persistent demands
favor opposite splits. A saturated queue reports a lower bound, not an
exact count; allocating zero yields no demand information. At four units,
if `(2,2)` already delivers all four, holding is optimal for total service
throughout the compatible box, even though the backlog is still unknown.

The dispatcher bills a separate rejected-count read only when allowed and
its quoted benefit strictly exceeds its fee, in eighths of a job. An
attempt pays even if late.
A reply must belong to the settled issue and arrive before the next issue;
duplicates do not settle it again. On restart, `(1,1)` with last exact
demand `(3,1)` still issues `(3,1)` at the higher budget. A timely counter
for that same issue reports two rejects from the second queue, changing
the new split to `(1,3)`. A late counter cannot change the issued split.

The quote enumerates next-issue *persistence*, not a promise of future
arrivals. It assigns one vote to each demand compatible with the last
service, plus the weight of that whole box to the last measured exact
count if still compatible. It prices a counter as if it arrived in time:
an upper bound on its benefit under this model, not a guarantee. Neither
the box nor a guessed point trains the forecast. The host chooses the
request bound, budget schedule, measurement rights, fee, deadline and
whether persistence is an appropriate model at all.

Each queue offers service for zero through the whole budget. The value
of its next unit is the weight of worlds still needing that unit.
The extra vote goes to the same point in both marginals; multiplying
the marginals would change the model. Only the perfect-information
bound needs a joint demand sum. [Join the menus](../../../../src/menu.rs)
and require exact spend. Ties prefer the cut closest to the previous
split scaled to the new budget, then the lower cut.

The replay uses generated quiet, surge and return legs and an interleaving
with the same requests at each budget. It reruns decisions at each fee.
Compare equal division, prefix-trained fixed weights, last service counts,
and the boxed decision with and without counters or memory. Zero fees do
not make extra decision work disappear: holding serves the same quiet
requests without reading a counter. For budget $b$, `work` counts one
visit per compatible world, $2(b+1)$ menu entries and $(b+1)^2$ joined
pairs. It omits tie ordering and table searches; it is not elapsed
time. With one possible world a direct scan needs just $b+1$ cuts and
no tables. `recovery` is the first high-budget tick matching the direct
service bound within that leg. Moves exclude capacity added or removed.
On the free-counter tape, exploration serves 24 surge requests versus
20 for holding, loses one job on the return (15 versus 16), and ties at
16 in the quiet leg while making four extra reads. Interleaving the
same low/high-budget pairs erases the gain in jobs served.
Requests here expire after the issue. A queue that carries work has a
different next-state law; a rejected count in this replay is not such a
queue's continuing backlog.

`cargo test --locked --offline --features experimental --example demand_split censored:: -- --nocapture`
replays the settlements and compares both budgets in both directions
with literal enumeration. It prints work and storage per table; the
join needs two leaves and a result.

## Which forecast should divide the budget?

Each queue has its own [adaptive reader](../../../../src/experimental/stream/adaptive.rs), which sees only that queue's counts. Before each tick the forecasts split a fixed whole budget by `IntegerWeights`, ties to even in queue order. Negative forecasts weigh zero. If every weight is zero, including before the first receipt, the budget is split equally. A unit serves one request of its own queue in its own tick. Nothing carries over. The bound is the smaller of budget and demand each tick, summed over ticks. Loss is the shortfall against that bound, excluding unavoidable shortage and spare.

**Forecast** lets each queue choose by absolute error on signed forecasts. **Count** and **Service** instead choose one method across all queues. Each method issues one split before demand arrives, using the previous count wherever it cannot predict. Score every split, chosen or not. For the next tick Count minimizes total absolute error of the nonnegative weights, while Service maximizes jobs served. Both use the same preceding window and break ties by trying repeats from shortest to longest delay, then lines in the same order, then the recurrence.

**Local** uses Count's weights, fallback, ties and window, but minimizes each queue's error separately before splitting the budget. Only Local versus Count isolates the effect of sharing. Forecast also excludes currently silent methods and prefers fewer past silences on ties.

With 12 units over 240 ticks and a 16-tick window, sparse bursts give 244 jobs served by repeating the last tick, 386 by Forecast, 374 by Local, 498 by Count and 502 by Service. Count switches seven times and Service once. They issue different splits five times, but a single tick accounts for all four extra jobs. Sharing gains 124 jobs over Local here. It costs 21 on periodic queues (1,889 against 1,910) and 41 when queues exchange patterns halfway (1,847 against 1,888). All match the last tick on a level switch and a slow drift.

**Changing the score alone usually cost jobs on the recorded Google week.** Service beats Forecast in all nine comparisons but beats Count only at 15 units and 256 receipts. Count beats the last minute twice, by 108 and 2 jobs. Service only ties it once, at 8 units and 256 receipts, serving more in 2,437 minutes and fewer in 2,475. Each triple gives jobs served in window order 16 / 64 / 256.

| Budget a minute | Most any split serves | Equal | Last minute | Forecast | Local | Count | Service |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 8 | 73,896 | 52,000 | 62,279 | 61,079 / 61,550 / 61,829 | 61,018 / 61,550 / 61,833 | 62,197 / 62,387 / 62,281 | 61,917 / 62,130 / 62,279 |
| 15 | 115,530 | 84,392 | 93,636 | 90,975 / 91,738 / 92,214 | 90,853 / 91,738 / 92,199 | 93,060 / 93,418 / 93,158 | 92,654 / 93,178 / 93,432 |
| 30 | 145,089 | 124,395 | 121,802 | 118,446 / 119,428 / 119,841 | 118,208 / 119,429 / 119,825 | 120,714 / 121,302 / 121,149 | 119,358 / 120,370 / 121,051 |

**Sharing served more and moved less in all nine settings.** Count served 448 to 2,506 more jobs than Local while reassigning 2,439 to 10,327 fewer units. Even at 256 receipts, where Local missed the counts by less (116,034 against 116,501), it served fewer jobs at every budget. Try a common method first on this feed, but keep separate choices in the comparison when queues have distinct periods.

After initial placement, the minimum number of reassignments is the sum of increases in queue allocations: every increase needs a transfer, and decreases exactly cover them. This counts moves, not their price. On exchanged patterns Local served 41 more jobs with 20 fewer moves; on sparse bursts Count's gain took 26 more moves.

At 8 units and 256 receipts, Local differs from Forecast on 66 splits and from Count on 8,595. Count switches 574 times and Service 763. They disagree on the method in 7,837 minutes, but 404 of those give the same whole split. Only 4,383 minutes differ in jobs served. The replay prints these counts for every setting. The order 6, delays through 8, windows and budgets were not tuned to the week. `cargo test --locked --offline --features experimental --example demand_split` checks conservation, unchanged issues through a changed receipt, transfers and service.

### Can bin totals preserve service when requests expire inside the bin?

**No.** Put two requests on one of two queues each tick. Compare `ABABABAB`
with `ABBAABBA`. Both give each queue two requests in every aligned
two-tick interval. At each bin start, Equal, Last and Forecast issue two
units per tick and hold that split for the bin. They receive its counts on
completion, but requests still expire at the original tick. Enumerate the
three fixed splits in each bin for the feasible hindsight comparator;
there is no charge for changing a split at a boundary.

With one-tick bins, hindsight can serve all 16 in either order. Last
serves 1 and 7. With two-tick bins starting at tick 0, even hindsight
serves only 8: either half of each window needs the other queue. All three
rules tie the bound and issue the same splits on both orders. Aggregated
service would incorrectly count all 16.

Move the two-tick grid to tick 1, keeping the short first and last bins.
Hindsight now serves 10 and 16, while Last serves 8 and 1. On the reordered
tape the first completed receipt is all A, so at tick 1 Last gives both
units to A for two B ticks: it serves none of four feasible jobs. Its
first different issuance across the two tapes is at tick 3, after seeing
a balanced receipt on the first tape but only B on the second. Merely
changing the grid has changed the observation and when service can move;
this is not a count-error comparison or a rule for choosing a grid on
unknown traffic.

The replay prints both splits at the first divergence and the first
shortfall after a receipt for each rule, including Forecast:

```sh
cargo test --locked --offline --features experimental --example demand_split demand_bins_hide_order_without_moving_service_deadlines -- --nocapture
```

## Which queues should choose together?

**Freeze the groups, not the forecasts.** The [group replay](../../../../examples/demand_split/groups.rs) tries all 15 partitions of four queues. Each digit names a group, in queue order. For example `0012` lets the first two queues pick one method and the others pick separately. Each group sums the same per-queue absolute errors over 16 receipts. The offers, fallback and tie order are Count's. Combine the winning weights in one division of the budget, not one per group. The replay checks `0000` against Count and `0123` against Local at every tick.

Choose the partition serving the most jobs on the prefix, naming groups in order of first appearance and taking the lexicographically first label on a tie. Keep the same four readers running for all partitions. Charge each partition's moves from its own last prefix split. The last two columns count later ticks on which a partition differs from the chosen one in any method or any whole allocation.

| Feed | Groups | Prefix jobs | Later jobs | Moves | Methods differ | Splits differ |
|---|---|---:|---:|---:|---:|---:|
| Google | `0000` chosen | 12,947 | 80,113 | 39,970 | 0 | 0 |
| Google | `0001` | 12,818 | 79,497 | 39,891 | 7,287 | 2,030 |
| Google | `0123` | 12,617 | 78,236 | 44,519 | 8,578 | 7,904 |
| Exchange | `0000` | 2,299 | 2,305 | 2,190 | 240 | 13 |
| Exchange | `0012` chosen | 2,339 | 2,326 | 2,188 | 0 | 0 |
| Exchange | `0101` | 2,299 | 2,330 | 2,194 | 240 | 5 |
| Exchange | `0123` | 2,339 | 2,326 | 2,188 | 237 | 0 |

With 15 units a minute, sharing across all four queues won the first Google day and served the most over the remaining six. Letting just the fourth queue choose independently saved 79 moves but cost 616 jobs. This compares ways of choosing forecasts, not all possible allocations.

With 12 units, the first two queues repeat `(9,0,0)` one tick apart and the other two repeat `(0,2,4,6)` one tick apart. After 240 ticks exchange the middle queues for another 240. The new pairs `0101` serve four more jobs than the frozen choice, with six more moves. But `0012`, `0120` and `0123` give identical whole splits throughout the second half despite different methods. The first pair sharing a choice on the prefix is not evidence that it still shares a rhythm.

## Which methods does Count actually need?

**Measured.** Before each prefix tick, the [shortlist replay](../../../../examples/demand_split/shortlist.rs) records a mask: the methods among the 17 whose offers give exactly the whole split Count issued. Any set meeting every mask could have offered each of those splits. The replay finds the smallest such set, preferring earlier columns among sets of one size, as Count does. A set misses a mask exactly when the mask lies inside its complement. Marking every superset of each mask once therefore decides all $2^{17}$ sets without rescanning the feed. Each member is printed with the first prefix tick on which no other member offered Count's split. *Forced* means some prefix split came from that method alone, so every covering set needs it. A test checks the search against exhaustive enumeration on constructed ties and on the sparse-burst prefix.

Freeze the set at the middle tick. Afterwards the **shortlist** applies Count's rule to its members alone: least absolute miss over the same 16 receipts, earlier column on ties. It uses the scores every method keeps, chosen or not. Each later tick is one of three cases, separating representation from reproduction. The shortlist chose Count's split. A member offered that split but the shortlist chose another. Or no member offered it.

| Feed, budget | Shortlist | Later ticks | Same split | Offered, not chosen | Not offered | Jobs: Count / shortlist / last tick |
|---|---|---:|---:|---:|---:|---:|
| Google week, 15 | repeats at delays 1–8, all forced | 5,040 | 5,036 | 3 | 1 | 45,591 / 45,587 / 45,844 |
| Constant `(5,4,3)`, 12 | repeat at delay 1 | 120 | 120 | 0 | 0 | 1,440 / 1,440 / 1,440 |
| Exchanged, 12 | repeat at delay 3, line at delay 1, recurrence; all forced | 120 | 120 | 0 | 0 | 918 / 918 / 595 |

On the first half of the week, lines and the recurrence were never needed: some repeat also offered every split Count took from them. Each of the four later misses changed service. The shortlist gained 2 jobs and lost 6. Its first different split came at minute 6,416, and its only unavailable split at minute 9,438. On this half the last minute served more than either. The exchanged prefix ends at the exchange, yet the frozen three reproduced every later split. Inferred: exchanging queues moves rhythms between queues without changing which shared methods read them. A test checks that changing receipts after the cut leaves the masks and the shortlist unchanged while the later counts change. Fewer methods need computing, but no runtime was measured.

## Can the reader choose when to share?

The same command feeds **Local jobs served minus Count jobs served** back to `Adaptive`, one signed count after each decision. Both proposed splits come from the same queue readers and `IntegerWeights`. Last gain repeats the previous difference, Read gain forecasts it, and Corrected adds another reader's forecast of Read gain's signed error. Positive picks Local, negative picks Count. Zero (including before the first reading) picks the cheaper move from the split actually used last tick, then stays, starting with Count. Moves only always uses this tie rule.

Each cell is jobs served / units reassigned. The 16-tick readers run without resets or labels across periodic, sparse and exchanged queues (240 ticks each, budget 12), then start afresh for the recorded week (budget 15). The segment totals therefore need not match separate runs.

| Feed | Count | Local | Last gain | Read gain | Corrected | Moves only |
|---|---:|---:|---:|---:|---:|---:|
| Changing queues | 4,219 / 4,171 | 4,172 / 4,150 | 4,248 / 3,791 | 4,249 / 3,995 | 4,214 / 4,016 | 4,232 / 3,629 |
| Recorded week | 93,060 / 47,038 | 90,853 / 52,038 | 92,806 / 44,671 | 92,683 / 45,090 | 92,340 / 48,053 | 94,333 / 36,435 |

Read gain forecast zero on 603 of 720 ticks. After sparse bursts began it switched at offset 9 but first predicted a strict advantage with the right sign at 31. On entering exchanged queues those offsets were 1 and 5. Its one extra job over Last gain cost 204 more moves across the run. The extra correction increased absolute prediction error on both feeds (642 to 1,012 and 25,130 to 39,525) and served fewer jobs.

**On this week, keep the two adaptive proposals and try the cheaper move first.** Even repeating last demand served 697 fewer jobs. The movement comparison was added after seeing the frequent ties, not independently validated. From Read gain's previous allocation, forecasting the moves to Count and Local with two more readers missed by 31,208 and 30,900 units in total absolute error. Both costs were already known exactly before demand arrived.

## How much of the previous split is worth keeping?

**Measured.** On the same exploratory week, the best of these policies moved only 200 units. It missed the alternating queues in a separate trial. Run `demand_split` as above for both tables.

Start equal. From each policy's **own** last allocation, aim at the nearer of Count and Local. If equally far, keep the previous proposal's method, initially Count. One transfer removes a surplus unit and fills a deficit. The number needed, $d$, is the sum of the deficits. No move precedes the first receipt.

The $k$th unit of a queue adds one job exactly when at least $k$ requests arrive. Rank spare units by fewest such hits on the last 16 receipts, missing units by most. Pair them in rank order. Ties go by queue, removing from the top and filling from the bottom. Every prefix conserves the budget and shortens the remaining route by its length.

Give each unit's sequence of zeros and ones to the same `Adaptive` reader as the counts. Clip its forecast to zero or one. For a prefix of $j$ transfers, sum the receivers' forecasts minus the donors' to get $G_j$. Maximize $3G_j-j$: a job pays for three moves. **Equality keeps the shorter prefix.** Binary tries only $0,d$. Every tries all lengths. Plastic adds two middle choices to Binary: the first two ends of `IntegerWeights::of(&PLASTIC).unwrap().ends(d)`. These are the cumulative preset weights over $2^{64}$ times $d$, rounded nearest, ties to even. Repeated boundaries give the same allocation. At distance 12 the choices are 0, 5, 9 and 12. A new receipt can stop the move or send units back next tick. Nothing commits the remaining groups.

| Week, 15 units | Jobs | Moves | Ticks moving only part |
|---|---:|---:|---:|
| Stay equal | 84,392 | 0 | 0 |
| Whole, always take the nearer proposal | 94,333 | 36,435 | 0 |
| Binary | 96,979 | 10,163 | 0 |
| Every | 99,864 | 9,285 | 2,792 |
| Plastic | 99,629 | 9,659 | 2,465 |
| Free, Plastic without a move price | 99,212 | 12,581 | 2,819 |
| Recent, Plastic using hit fractions instead of forecasts | 103,048 | 200 | 137 |

Keeping some units helped here. Grouping did not beat checking every length. Recent used the same order and price, comparing hit sums without rounding the fractions. The experiment reads every queue's demand even where no units were sent. It costs one extra reader per queue per budget unit, suitable for these small pools.

**Separate schedule fixed before measurement.** Twelve units, five runs of 96 ticks, no reset or change signal. Jobs / moves:

| Requests | Stay | Whole, Binary, Every, Plastic and Free | Recent |
|---|---:|---:|---:|
| 4, 4, 4 | 1,152 / 0 | 1,152 / 0 | 1,152 / 0 |
| 12, 0, 0 | 384 / 0 | 1,144 / 8 | 1,064 / 8 |
| Alternate 12, 0, 0 and 0, 12, 0 | 384 / 0 | 1,128 / 1,116 | 576 / 0 |
| 0, 0, 12 | 384 / 0 | 1,128 / 36 | 1,044 / 12 |
| 4, 4, 4 | 1,152 / 0 | 1,144 / 8 | 1,064 / 8 |

Here the adaptive scores chose no partial moves. They shifted eight units one tick after the first change, against eleven ticks for Recent. Recent kept all twelve on the first queue through alternation. On the final return to equal demand, not having moved at all won. The week suggests trying recent marginal hits before forecasting each unit, not that the same shortcut follows a changing rhythm.

## Can the dispatcher freeze the allocation after one day?

**Measured, exploratory.** With 15 units, day one alone chose `(6,5,4,0)`. The best fixed split computed from the *next six days* chose exactly the same vector. Recomputing from all earlier receipts every minute never changed it. This maximizes total service among fixed splits, not fairness: the fourth queue gets nothing.

**Why it works.** Count how often each queue requested at least one unit, at least two, and so on up to the budget. The counts in each queue never increase down this list. Give the next unit to the largest exposed count, breaking ties by queue order, then expose that queue's next count. This takes the largest counts across all queues without skipping any unit. Their sum is exactly the number of jobs a fixed split would have served on the rows counted. No other fixed split can take a larger sum.

Freeze the **units**, not a shortlist of forecasting methods: even one fixed method can change its allocation every minute. `demand_split` compares Frozen with the best fixed split in hindsight, updating on all earlier receipts (Cumulative), updating on the last 16 (Rolling), and continuing Plastic and Recent without resets. Moves include the first transfer from the last training allocation. Frozen and Hindsight start from Cumulative's last issued split. Gap is hindsight jobs minus jobs served, so a negative gap beats the best fixed split. The last two columns count ticks relative to Frozen.

| Later 8,640 minutes | Jobs / moves | Gap | Same units | Other units, equal jobs |
|---|---:|---:|---:|---:|
| Frozen, Hindsight and Cumulative | 88,258 / 0 | 0 | 8,640 | 0 |
| Rolling | 88,885 / 3,086 | −627 | 944 | 3,952 |
| Plastic | 85,928 / 8,108 | 2,330 | 460 | 3,533 |
| Recent | 88,709 / 173 | −451 | 1,775 | 3,637 |

Recent gained 451 jobs in 173 transfers. Few transfers did **not** mean it usually issued the frozen split. Rolling gained another 176 jobs at the cost of 2,913 more transfers.

**Changing queues, specified before measurement.** Train with 12 units on 120 ticks of `(9,2,1)`. Then score three runs without resetting:

1. Request `(1,2,9)` for 120 ticks.
2. Cycle through `(9,2,1)`, `(1,9,2)` and `(2,1,9)`, one tick each, for 40 cycles (120 ticks).
3. Request `(9,2,1)` for the last 120 ticks.

Frozen kept `(9,2,1)` and hindsight chose `(8,2,2)`. Here Plastic served all but 48 jobs. There were no ties in service with Frozen on differing allocations in this run.

| Later 360 ticks | Jobs / moves | Gap | Same units |
|---|---:|---:|---:|
| Frozen | 2,720 / 0 | 40 | 360 |
| Hindsight | 2,760 / 1 | 0 | 0 |
| Cumulative | 2,718 / 4 | 42 | 204 |
| Rolling | 3,424 / 646 | −664 | 125 |
| Plastic | 4,272 / 976 | −1,512 | 160 |
| Recent | 3,537 / 16 | −777 | 122 |

## What does it cost to serve every queue that asks?

**Measured on the same six days.** Frozen and Recent served none of the fourth
queue's 1,036 requests. Reserve one unit for **each** queue before spending the
rest by the same day-one hit counts, starting at the second unit of each stack.
This changes `(6,5,4,0)` to `(6,5,3,1)`. The fourth queue gains 660 jobs and the
third loses 3,942. Net cost: **3,282 jobs and one transfer**.

Each queue column gives jobs served / longest run of minutes when it requested
work but got **no** service. Either a quiet minute or any service ends a run.
Queue order says nothing about importance.

| Split | Jobs / moves | 50,620 requested | 43,675 | 34,996 | 1,036 |
|---|---:|---:|---:|---:|---:|
| Frozen | 88,258 / 0 | 38,847 / 0 | 27,595 / 0 | 21,816 / 0 | 0 / 5 |
| Reserved | 84,976 / 1 | 38,847 / 0 | 27,595 / 0 | 17,874 / 0 | 660 / 0 |
| Recent | 88,709 / 173 | 39,183 / 0 | 26,175 / 0 | 23,351 / 0 | 0 / 5 |
| Plastic | 85,928 / 8,108 | 37,773 / 6 | 25,843 / 10 | 22,204 / 7 | 108 / 4 |

The reserve guarantees at least one job for each queue with positive demand
on that tick, not that every request is served. Nothing carries over. If there
are fewer units than queues the replay refuses the reserve.

**Two controls.** Train four units on 32 ticks of `(4,0)`. Frozen keeps `(4,0)`;
Reserved takes `(3,1)`. Score four more ticks, including the first move.

| Requests | Frozen | Reserved | Recent | Plastic |
|---|---:|---:|---:|---:|
| `(2,4), (2,0), (2,4), (2,4)` | 8 / 0 | 11 / 1 | 8 / 0 | 12 / 2 |
| `(4,0)` throughout | 16 / 0 | 12 / 1 | 16 / 0 | 16 / 0 |

In the burst, the reserve serves three extra jobs with otherwise idle capacity.
Plastic serves four extra but misses the first burst. With no burst the reserve
displaces four jobs and serves none in their place.
