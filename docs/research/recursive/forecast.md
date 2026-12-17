# How far a setting picked beforehand lands from the best

**Choose tomorrow’s pool setting from yesterday’s arrivals.** Score each day from an empty pool through its last completion, charging one worker-minute per worker held and, in the primary comparison, one per job-minute waited. Across six judged days, eleven streams and four warm-ups, yesterday’s winner cost **1.1% more in sum** than picking the best of 280 settings separately for each day in hindsight. Its worst case cost **101.9% more**. All streams come from one recorded week: a small aggregate gap is neither a per-day guarantee nor a test on a second week.

```sh
cargo run --locked --offline --release --example day_ahead
cargo test --locked --offline --example day_ahead
```

These commands use generated counts. To reproduce the recorded results, prepare `trace` under `target/replay` with [corpus](../../README.md#replay-recordings), then run:

```sh
cargo run --locked --offline --release --example day_ahead -- target/replay/trace/submits.tsv
cargo test --locked --offline --release --example day_ahead -- --ignored
```

The recorded tests check the spare tie and whole-week totals against the [joint study](matched.md#changing-size-and-division).

Caller files need seven days of four nonnegative minute counts. Before each judged day, cumulative demand must be nonzero and the largest station's rounded spare must fit the 0–48 grid.

## What is measured

Serve each of these eleven streams separately under the [cold-day rules](replay.md#the-model):

| Stream | Jobs | How it is taken |
| --- | ---: | --- |
| whole | 150,331 | every job |
| every 4th, 16th, 64th | 37,582, 9,395, 2,348 | every k-th job counted from the first minute |
| 1 in 4, 16, 64 | 37,207, 9,457, 2,386 | each job kept or not by a repeatable lot |
| class 0, 1, 2, 3 | 58,483, 50,865, 39,800, 1,183 | one job class alone |

Every $k$-th job keeps the cumulative count within one job of the original count divided by $k$. The lots and classes need not preserve that count trajectory, but all eleven streams still come from the same week.

For $B$ jobs waiting and each horizon $h=1,2,4,8,16$, try every slack from 0 to 48 and seven release rules. Instead of clamping the previous size $n$ into the spare band, a release rule sets

$$n'=\max(\lceil B/h\rceil,\lfloor n/\hat m\rfloor).$$

Round the positive root of $m^3=1+qm$ to the nearest multiple of $2^{-20}$ for $\hat m$, with $q=1/32,1/16,1/8,1/4,1/2,1,2$ (last two plastic and golden). The floor can release the last worker at zero demand.

Charge rent plus wait priced at 1/4, 1 or 4, without movement fees. A case is a stream, a day from 2 to 7 and a warm-up: 264 cases, 240 excluding the full trace. Compare today’s cost $C$ with today’s least $L$ among $5(49+7)=280$ settings. Excess is $C/L-1$; aggregate excess divides sums, not an average of daily percentages.

## A stream's own past

At a price of 1, over 264 cases. *Best* counts cases at the least cost; each later column includes the ones before; *over* compares the summed cost with the summed least cost.

| Pick: least cost on the stream's own | Best | Within 5% | Within 10% | Within 25% | Further | Over | Worst case |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| last 90 minutes | 120 | 222 | 242 | 260 | 4 | 3.2% | 75.8%, class 3, warm-up 3, day 5 |
| last 360 minutes | 156 | 250 | 258 | 263 | 1 | 1.8% | 101.9%, class 3, warm-up 10, day 6 |
| day before | 168 | 255 | 258 | 262 | 2 | 1.1% | 101.9%, class 3, warm-up 10, day 6 |

A longer look back lowered summed cost here, not necessarily the worst loss. The 90-minute pick was within 5% in fewer cases than the day-before pick (222 versus 255), but its worst miss was smaller. The two cases beyond 25% for the day-before pick were on class 3 and every 16th job at a 10-minute warm-up. By stream the day-before pick was 0.0% to 2.3% over in sum, except for class 3 at 4.8%.

## From the whole week to a stream of another size

The whole week's day before picks a horizon of 1 with no spare at no warm-up, 4 or 5 spare at 1 minute, a horizon of 2 with 15 to 20 spare at 3 minutes and 19 to 25 at 10 minutes. That spare setting is then given to each other stream, over 240 cases at a price of 1.

| Pick | Best | Within 5% | Further than 25% | Over | Worst case |
| --- | ---: | ---: | ---: | ---: | --- |
| spare unchanged | 67 | 73 | 143 | 71.0% | 4,416.3%, class 3, warm-up 1, day 6 |
| spare times the stream's share of earlier jobs, nearest | 101 | 174 | 22 | 5.3% | 178.7%, 1 in 64, warm-up 10, day 2 |
| the same, rounded up | 97 | 184 | 25 | 3.4% | 825.0%, class 3, warm-up 1, day 6 |
| spare times the square root of the share | 75 | 108 | 89 | 20.6% | 753.0%, class 3, warm-up 3, day 6 |
| station of least cost, times the stream's own jobs a minute | 72 | 144 | 45 | 8.9% | 178.7%, 1 in 64, warm-up 10, day 2 |
| release rate unchanged | 12 | 53 | 104 | 49.2% | 266.7%, every 16th, warm-up 10, day 7 |

On these ten smaller streams, scaling by job share beat both an unchanged spare count and square-root scaling in summed cost. That ordering did not hold on every stream: for every 64th job, nearest share scaling cost 51.6% above the minimum versus 45.7% unchanged. All 22 cases where nearest share scaling landed more than 25% above minimum had a 10-minute warm-up. In 16 of them the scaled spare rounded to zero. Rounding up lowered summed cost on both 1-in-64 streams but raised it on class 3, whose worst miss then reached 825.0% at a 1-minute warm-up. Carrying a release rate unchanged cost 49.2% extra in sum.

Case by case the share-scaled spare costs less than the stream's own day before in 25 cases of 240, the same in 104 and more in 111. A stream's own past is the better guide where there is one.

## The five stations as a dial with known ends

Multiply all earlier days’ mean rate by 0.453, 0.682, 1, 1.325 or 1.618 (factors shown rounded); round to a whole spare worker. At unit price, take the least-cost spare setting, shortest horizon then smallest spare on ties. Its spare lies inside the station range in 170 of 264 cases, not necessarily **at** a station. At zero warm-up 36 of 66 fall below the range; at ten minutes 29 exceed it.

Choosing yesterday’s best of five stations and five horizons attains the minimum in 95 cases, lands within 5% in 188 and misses by more than 25% in 41. The worst miss is 148.5% on 1 in 64, warm-up 10, day 2. Summed excess rises from 1.1% to 6.2%.

## One setting held everywhere

At unit wait price, hold a horizon and rule across all streams and days, scaling a spare factor by each stream’s own rate. With no warm-up, horizon 1 without spare wins but costs 208.7% extra at ten minutes. The golden spare at horizon 2 wins there but costs 87.4% extra with instant starts.

The plastic spare at horizon 2 wins at none of the four warm-ups (69.9%, 6.6%, 2.1%, 10.2% extra). Across 264 cases it hits the minimum 56 times and misses by more than 25% in 77. Its summed excess is 15.8%. Of 17 tested charges, 3/4 did best (15.7%); those from 1/4 to 5/4 stayed within one percentage point.

## Holding one station instead of its neighbour

Each station sets the spare policy for a separate replay from an empty pool. At horizon 2 (the best tested horizon in sum for each charge), the last columns subtract the current policy's displayed excess cost from its neighbour's, in percentage points. No replay starts at one station and then changes to another.

| Charge $q$ | Factor $m$ | $dm/dq$ | Excess cost | Below minus here (points) | Above minus here (points) |
| ---: | ---: | ---: | ---: | ---: | ---: |
| −2 | 0.453 | 0.173 | 46.8% | | −16.5 |
| −1 | 0.682 | 0.285 | 30.3% | +16.5 | −11.8 |
| 0 | 1.000 | 0.333 | 18.5% | +11.8 | −2.7 |
| 1 | 1.325 | 0.311 | 15.8% | +2.7 | +5.3 |
| 2 | 1.618 | 0.276 | 21.1% | −5.3 | |

Switching the order of subtraction just reverses the sign. These differences do not measure the work of entering or leaving a station. The third column is a rounded value of the real factor's sensitivity: differentiating $m^3 = 1 + q\,m$ gives

$$\frac{dm}{dq} = \frac{m}{3m^2 - q},$$

which the test checks by finite differences. The derivative describes the unquantized scale; it neither prices a worker move nor predicts the excess cost in the fourth column.

## Other prices

Summed cost over summed least cost, and cases further than 25%.

| Pick | Price 1/4 | Price 1 | Price 4 |
| --- | ---: | ---: | ---: |
| own day before | 0.9%, 0 | 1.1%, 2 | 1.5%, 1 |
| own stations | 4.5%, 3 | 6.2%, 41 | 13.4%, 68 |
| whole's spare by share | 1.8%, 2 | 5.3%, 22 | 14.0%, 47 |
| whole's spare by share, up | 4.4%, 38 | 3.4%, 25 | 4.5%, 12 |

At a price of 4 the share-scaled spare's worst case is 549.7% above, on every 64th job at a 10-minute warm-up. The program prints every pick at every price.

## What is not shown

- Only the daily picks precede the scored day. All choices of grids, prices, streams, rounding and lot used this one week. The history windows tested were 90, 360 and 1,440 minutes.
- The least cost is the best among 280 settings. Among spare policies, the largest count selected by the tie rule was 30; including all equally good minimizers, the largest was 48, the grid edge. For example, on class 3's final 90 minutes of day 1 at warm-up 3 and wait price 4, horizon 2 with either 1 or 48 spares paid 64 worker-minutes and waited 4 job-minutes. Both cost 80; the selector chose 1. Nothing here certifies that searching beyond 48 could never help.
- The classes and lots provide alternatives to regular thinning, not independent weeks or independent replications. In particular, the three lots use the same job hash with nested divisibility tests.
- Scaling a spare divides no fixed total. Only the station and release factors come from the kernel. [Restraint](restraint.md) charges movement across days; [flux](flux.md) prices changes within a run.
