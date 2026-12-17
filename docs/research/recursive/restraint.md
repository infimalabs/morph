# What restraint on a pool's movement is worth

**A spare band reduces how often workers move; it does not bound the next move.** With instant starts and a fee of 16 worker-minutes per start or stop, the cheapest band in hindsight started **970** workers over the week versus **41,553** for following demand immediately at horizon one. Both pay rent and waiting with one pool carried across midnight. Starts count events, not distinct people. The [cold forecast](forecast.md) instead starts empty and prices no movement.

The week reports use the [prepared Google trace](replay.md#the-data). The default tests and `--time-sizing` do not require it.

```sh
cargo run --offline --release --example restraint
cargo test --offline --release --example restraint
```

Use `--directional` for [growth versus release](#does-growth-need-the-same-limit-as-release). Tests check movement costs by hand, match the [divided pool](matched.md#changing-size-and-division) minute by minute and check the two-way step bound. The [station bound](#leaving-a-station) follows from the rule; costs are measured on this week.

For four settings the test compares both pool models after **every minute**, including the drain after the last arrival. It compares cumulative paid, waiting and movement at each prefix, so a discrepancy on one minute cannot be cancelled by the next. It also checks that both pools finish on the same minute.

## What is measured

Use the [same 11 streams](forecast.md#what-is-measured): full trace, regular and random thinning, and individual classes.

For [demand](replay.md#the-model) $d$ and previous size $n$, the pool moves to one of

$$n' = \min(\max(n, d),\ d + s), \qquad n' = \max(d,\ \lfloor n / m \rfloor), \qquad n' = \max\bigl(\min(d,\ \max(\lceil n\,m \rceil,\ n + 1)),\ \lfloor n / m \rfloor\bigr).$$

| Kind | What holds the pool back | Settings at each horizon |
| --- | --- | ---: |
| spare | up to $s$ spare workers are kept, and the pool does not move while $d \le n \le d + s$ | 49, every $s$ from 0 to 48 |
| release | no spare; the pool goes no lower in a minute than $\lfloor n / m \rfloor$, so one worker may fall to none | 7 |
| both ways | that limit, and no higher than $\lceil n\,m \rceil$ or $n + 1$, whichever is greater | 7 |

The factor $m$ is the forward factor of a charge $q$ of 1/32, 1/16, 1/8, 1/4, 1/2, 1 or 2 in $m^3 = 1 + q\,m$, rounded to one part in 1,048,576. That is 315 settings. A new worker is ready after a warm-up of 0, 1, 3 or 10 minutes and a ready worker finishes one job a minute, which is a model and not a measurement.

Each stream is replayed once from an empty pool. Workers and waiting jobs pass from each day into the next, and the minutes after the last arrival until no job is left belong to the last day. Workers still held when the last job is done are not counted as stopped. With $P$ worker-minutes paid, $W$ job-minutes waited, and $U$ and $D$ workers started and stopped,

$$\text{cost} = P + W + \mu\,(U + D), \qquad \mu \in \{0, 1, 4, 16\}.$$

A case is one stream on one of days 2 to 7 at one warm-up: 264 cases.

To price a change from A to B, carry the workers and waiting jobs from A into the new day. Subtract that day's cost under B held all week, with its own workers and backlog.

## How far a pool moves

The whole week as one stream, one setting held throughout. Each row is the spare setting whose cost over the week is least; no row has a tie. The last three columns are the cost of following alone at a horizon of 1 with no spare, and of the least-cost release and both-ways settings, above the least cost of any kind.

| Price $\mu$ | Warm-up | Horizon | Spare | Cost | Started | Largest change | Following alone | Release | Both ways |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 0 | 1 | 0 | 150,331 | 41,553 | 90 | +0.0% | +8.0% | +19.2% |
| 0 | 1 | 1 | 5 | 232,597 | 28,132 | 83 | +2.3% | +0.0% | +5.7% |
| 0 | 3 | 2 | 17 | 258,448 | 2,208 | 39 | +46.4% | +17.7% | +23.7% |
| 0 | 10 | 2 | 21 | 296,120 | 1,722 | 39 | +205.3% | +48.2% | +48.8% |
| 1 | 0 | 1 | 4 | 230,464 | 29,565 | 86 | +1.3% | +0.2% | +2.0% |
| 1 | 1 | 2 | 15 | 245,983 | 2,520 | 29 | +31.8% | +15.3% | +18.8% |
| 1 | 3 | 2 | 18 | 262,488 | 1,876 | 40 | +78.9% | +26.3% | +28.1% |
| 1 | 10 | 2 | 22 | 299,360 | 1,488 | 38 | +238.2% | +56.5% | +50.5% |
| 4 | 0 | 2 | 16 | 250,182 | 1,858 | 28 | +92.9% | +25.2% | +25.6% |
| 4 | 1 | 2 | 17 | 258,427 | 1,826 | 29 | +126.4% | +31.0% | +29.2% |
| 4 | 3 | 2 | 19 | 273,092 | 1,601 | 41 | +172.0% | +43.2% | +34.9% |
| 4 | 10 | 4 | 25 | 304,730 | 273 | 14 | +338.9% | +81.9% | +57.5% |
| 16 | 0 | 2 | 20 | 281,243 | 970 | 27 | +426.2% | +76.3% | +54.4% |
| 16 | 1 | 2 | 21 | 287,928 | 930 | 29 | +465.5% | +81.8% | +57.3% |
| 16 | 3 | 4 | 23 | 297,420 | 299 | 13 | +517.2% | +95.7% | +63.3% |
| 16 | 10 | 4 | 25 | 310,982 | 273 | 14 | +748.1% | +149.2% | +92.2% |

Following alone starts 41,553 workers in the week with no warm-up and 54,172 with a warm-up of 10; the pool stops as many, less those it still holds at the end. The least-cost spare setting at a price of 16 starts 970 and 273.

A spare setting is the least of any kind in 15 of the 16 rows. In the other, a price of 0 and a warm-up of 1, a release limit at the golden factor 1.618 costs 231,936 and the least-cost spare is 0.3% above it.

Where restraint costs more than it saves:

- With no warm-up and no price on movement the least-cost setting keeps nothing, and the limits cost 8.0% and 19.2% more.
- A limit both ways costs more than the spare band in every row, from 2.0% to 92.2% above the least.
- The spare band does not bound a single step. Where the least-cost spare setting keeps any spare, the pool still changes by 13 to 86 workers in one minute. At a price of 16 the least-cost limit both ways is the smallest factor run, 1.010, and it never changes the pool by more than one worker a minute; it costs 54.4% to 92.2% more than the band.

## Picked the day before, by kind

Every setting is held all week. The pick is the setting of least cost on the day before among one kind, judged on the day against the least cost of any setting. `Reaches` counts the cases where some setting of the kind reaches that least cost, a tie counting for each kind.

| Price $\mu$ | Kind | At the best | Within 5% | 10% | 25% | Further | Reaches | Summed cost over summed least | Worst |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 0 | any | 173 | 251 | 257 | 262 | 2 | 264 | 1.4% | 89.0%, class 3, warm-up 10, day 6 |
| 0 | spare | 165 | 251 | 257 | 262 | 2 | 246 | 1.4% | 89.0%, the same case |
| 0 | release | 32 | 78 | 112 | 165 | 99 | 41 | 36.2% | 216.5%, 1 in 16, warm-up 10, day 2 |
| 0 | both ways | 14 | 34 | 64 | 136 | 128 | 16 | 40.7% | 210.6%, the same case |
| 1 | any | 151 | 247 | 260 | 262 | 2 | 264 | 1.5% | 76.5%, class 3, warm-up 10, day 6 |
| 1 | release | 26 | 75 | 91 | 128 | 136 | 38 | 43.6% | 209.0%, 1 in 16, warm-up 10, day 2 |
| 1 | both ways | 13 | 55 | 80 | 125 | 139 | 17 | 40.9% | 208.7%, the same case |
| 4 | any | 134 | 242 | 256 | 262 | 2 | 264 | 1.7% | 47.4%, class 3, warm-up 10, day 6 |
| 4 | release | 8 | 17 | 17 | 21 | 243 | 16 | 75.4% | 241.9%, 1 in 16, warm-up 10, day 2 |
| 4 | both ways | 2 | 16 | 17 | 24 | 240 | 5 | 62.0% | 241.7%, the same case |
| 16 | any | 131 | 223 | 247 | 260 | 4 | 264 | 3.3% | 38.6%, every 16th, warm-up 3, day 2 |
| 16 | release | 3 | 6 | 6 | 8 | 256 | 6 | 175.9% | 738.6%, every 64th, warm-up 0, day 2 |
| 16 | both ways | 3 | 6 | 6 | 8 | 256 | 6 | 143.9% | 736.4%, the same case |

At prices of 1, 4 and 16 the spare setting picked the day before attains the minimum in **151, 135 and 131** of 264 cases. With hindsight, **some** spare setting attains it in 259, 263 and 264 cases. The day-before spare pick costs 1.5%, 1.7% and 3.3% more than the summed minimum. The pick limited both ways costs more than the spare pick in 246, 242, 259 and 258 cases at the four prices and less in 4, 9, 4 and 3.

Over the 1,056 cases and prices the most spare in a first setting of least cost is 27, of the 48 run. In 252 of them a spare of 48 reaches the least cost too; in 250 of those the first setting of least cost starts and stops no worker on the day.

## A setting changed with the pool carried

Day one is a calibration replay: each pool runs the setting chosen using the **whole first day**. Its surviving workers and waiting jobs are the starting state for day two, not a state chosen in advance of day one. At each later day boundary it changes to yesterday's best only when the held setting exceeded the stated margin on yesterday's costs, measured with both settings held all week. A zero margin changes only for a strict improvement; `never` keeps the first day's setting. Each of days 2 to 7 is judged against the least cost on that day of any setting held all week. In the program's carried table `best` counts days **at or below** this benchmark; `below` is the strictly cheaper subset.

| Price $\mu$ | Margin | Changes | Within 5% | Further than 25% | Below | Summed cost over summed least | Days of a change, above the same setting held | Most moved on entry | Worst |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 0% | 78 | 250 | 2 | 8 | +1.5% | +0.2% | 10 | +89.0% |
| 0 | 5% | 8 | 251 | 3 | 0 | +1.7% | +0.4% | 1 | +87.8% |
| 0 | 10% | 5 | 251 | 3 | 0 | +1.6% | +1.4% | 1 | +87.8% |
| 0 | 25% | 2 | 250 | 2 | 0 | +1.5% | +4.1% | 1 | +87.8% |
| 0 | never | 0 | 248 | 3 | 0 | +1.5% | | | +87.8% |
| 1 | 0% | 92 | 247 | 2 | 7 | +1.6% | +0.2% | 8 | +76.5% |
| 1 | 5% | 15 | 243 | 2 | 0 | +1.8% | +1.1% | 1 | +75.1% |
| 1 | 10% | 4 | 246 | 2 | 0 | +1.8% | +0.2% | 1 | +75.1% |
| 1 | 25% | 1 | 246 | 1 | 0 | +1.6% | +0.1% | 1 | +75.1% |
| 1 | never | 0 | 245 | 2 | 0 | +1.6% | | | +75.1% |
| 4 | 0% | 108 | 238 | 2 | 13 | +1.9% | +0.2% | 2 | +47.4% |
| 4 | 5% | 18 | 235 | 1 | 4 | +2.3% | +0.9% | 2 | +45.7% |
| 4 | 10% | 11 | 234 | 2 | 1 | +2.7% | -0.1% | 1 | +134.6% |
| 4 | 25% | 4 | 234 | 4 | 0 | +2.7% | +0.1% | 1 | +134.6% |
| 4 | never | 0 | 234 | 4 | 0 | +2.7% | | | +45.7% |
| 16 | 0% | 113 | 212 | 4 | 9 | +3.9% | +1.0% | 2 | +38.6% |
| 16 | 5% | 39 | 207 | 7 | 6 | +4.3% | +1.0% | 1 | +38.6% |
| 16 | 10% | 21 | 189 | 8 | 1 | +5.1% | +3.0% | 1 | +38.6% |
| 16 | 25% | 6 | 193 | 8 | 0 | +5.6% | +3.9% | 0 | +38.6% |
| 16 | never | 0 | 186 | 8 | 0 | +6.9% | | | +50.9% |

`Changes` counts the days a pool changed, of days 3 to 7 on every stream and warm-up. `Days of a change` is the cost of those days with the pool carried, above the cost of the same days under the same setting held all week, so it is measured on runs that make the change.

- Changing every day, the days of a change cost 0.2% more than the same setting held all week at prices of 0, 1 and 4, and 1.0% more at a price of 16. The most workers moved in the first minute of such a day is 10.
- Holding back the change lands no closer in sum at a price of 4 or 16. At 16 a margin of 5%, 10% or 25% lands 4.3%, 5.1% and 5.6% above the summed least cost against 3.9% for changing every day, and never changing lands 6.9% above. At a price of 0 the five rows are between 1.5% and 1.7%, and at 1 between 1.6% and 1.8%.
- At a price of 4 the worst case under a margin of 10% or 25% is 134.6% above its least, class 3 at a warm-up of 3 on day 6, against 47.4% for changing every day.

## Leaving a station

The [forecast](forecast.md) prices standing at stations, not leaving them. Here the full stream switches at a day boundary with workers and queue intact. At horizon 2 use 7, 10, 15, 20 or 24 spare (rounded rate times the five factors). Each cell sums six differences for days 2–7: the switch day’s bill less that day’s bill under the destination held all week, in worker-minutes at move price 16. The program prints all four warm-ups; these are the extremes.

| Warm-up | From spare | To 7 | To 10 | To 15 | To 20 | To 24 |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 7 | 0 | +251 | +411 | +314 | +228 |
| 0 | 10 | -247 | 0 | +339 | +522 | +460 |
| 0 | 15 | -380 | +43 | 0 | +237 | +116 |
| 0 | 20 | -241 | +128 | -181 | 0 | -134 |
| 0 | 24 | +141 | +613 | +224 | +41 | 0 |
| 10 | 7 | 0 | -757 | +1,010 | +3,300 | +4,126 |
| 10 | 10 | +609 | 0 | +802 | +2,841 | +4,229 |
| 10 | 15 | +3,090 | +663 | 0 | +2,534 | +3,507 |
| 10 | 20 | +3,747 | +286 | -1,857 | 0 | +1,092 |
| 10 | 24 | +5,342 | +2,234 | -1,511 | -712 | 0 |

Over the 80 cells between two different stations, as a part of the cost of the six days under the station entered held all week:

| Price $\mu$ | Adds the most | Worker-minutes | Change | Adds the least | Worker-minutes | Change |
| ---: | ---: | ---: | --- | ---: | ---: | --- |
| 0 | +0.9% | +2,334 | 7 to 24, warm-up 10 | -0.3% | -913 | 20 to 15, warm-up 10 |
| 1 | +0.9% | +2,446 | 7 to 24, warm-up 10 | -0.3% | -972 | 20 to 15, warm-up 10 |
| 4 | +1.0% | +2,789 | 10 to 24, warm-up 10 | -0.4% | -1,149 | 20 to 15, warm-up 10 |
| 16 | +1.4% | +4,229 | 10 to 24, warm-up 10 | -0.4% | -1,857 | 20 to 15, warm-up 10 |

The largest ratio is selected before rounding: 10 to 24 at warm-up 10 and price 16 adds 4,229 worker-minutes, about 1.4% of the six-day cost under the station entered. This compares sums over the six days, not the largest cost on any one day. Some changes save cost; leaving 24 for 20 under those same conditions saves 712 worker-minutes. The most workers started or stopped in the first minute of a change day is 11.

What follows from the rule: at the same horizon, a change to more spare moves the pool in its first minute no further than staying would have. The pool moves by its distance to the interval from $d$ to $d + s$, and the interval for more spare contains the one for less.

## Bounding a step while the band is kept

The band does not bound a step, and the limit alone costs more in every row of the week table, so the two are run together on the whole week as one stream. With $b$ the size the band gives, the pool goes to

$$n' = \min\bigl(\max(b,\ \lfloor n/m \rfloor),\ \max(\lceil n\,m \rceil,\ n + 1)\bigr),$$

with $m$ rounded as above. Each of 245 bands, a horizon and 0 to 48 spare workers, is run with no limit and at each of the seven factors. Tests pin a limited band against a case worked by hand and check that it never passes its limit by more than one worker.

Chosen in hindsight over the week: the cost of the least-cost band under each limit above the least-cost band with no limit, and in brackets the most workers started or stopped in one minute. The program prints the prices of 1 and 4 and the three factors left out here. No row has a tie.

| price | warm-up | no limit | 1.010 | 1.083 | 1.325 | 1.618 |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 0 | (90) | +72.8% (1) | +56.3% (6) | +31.8% (28) | +19.2% (55) |
| 0 | 1 | (83) | +15.9% (1) | +8.8% (7) | +3.1% (37) | +1.5% (76) |
| 0 | 3 | (39) | +9.1% (1) | +4.7% (7) | +0.9% (28) | +0.2% (34) |
| 0 | 10 | (39) | +2.8% (1) | +1.6% (10) | +0.6% (32) | +0.1% (38) |
| 16 | 0 | (27) | +1.4% (1) | +0.0% (6) | −0.5% (14) | −0.2% (17) |
| 16 | 1 | (29) | +0.6% (1) | +0.1% (6) | +0.1% (19) | −0.1% (23) |
| 16 | 3 | (13) | +0.1% (1) | +0.9% (6) | +0.0% (13) | +0.0% (13) |
| 16 | 10 | (14) | +0.8% (1) | +0.2% (4) | +0.2% (14) | +0.1% (14) |

Picked the day before under each limit, on days 2 to 7 at each warm-up, 24 cases: the summed cost of the picks above the summed least cost of any setting run on each day, the 315 above and every band under every limit, and in brackets the most workers started or stopped in one minute on the judged days.

| limit | price 0 | price 1 | price 4 | price 16 |
|---:|---:|---:|---:|---:|
| none | +1.2% (90) | +1.8% (86) | +1.9% (41) | +4.4% (28) |
| 1.010 | +21.0% (1) | +10.4% (1) | +8.3% (1) | +3.9% (1) |
| 1.021 | +21.0% (2) | +10.4% (2) | +8.3% (2) | +3.9% (2) |
| 1.042 | +19.0% (4) | +9.4% (4) | +6.2% (4) | +3.1% (3) |
| 1.083 | +15.0% (10) | +6.3% (10) | +4.0% (10) | +3.0% (6) |
| 1.165 | +11.4% (23) | +4.1% (23) | +3.0% (17) | +3.2% (14) |
| 1.325 | +7.7% (37) | +2.1% (31) | +1.9% (30) | +4.0% (18) |
| 1.618 | +5.0% (76) | +1.5% (55) | +1.8% (36) | +4.2% (23) |

Compared before rounding, the pick that lands closest is under no limit at a price of 0, under 1.618 at 1 and 4, and under 1.083 at 16. The worst case at a price of 16 is 28.1% above for the band with no limit, at a warm-up of 10 on day 2, and 8.7% for the band held to 1.010, at a warm-up of 10 on day 5. At a price of 0 the worst for 1.010 is 90.1%, with no warm-up on day 6.

Where a change is dear the bound is close to free. At a price of 16 a band held to 1.010, which here never changes by more than one worker a minute, costs 0.1% to 1.4% more over the week than the least-cost band with no limit, where the same limit with no band costs 54.4% to 92.2% more than the least-cost setting. Picked the day before it lands 3.9% above the least, against 4.4% for the band with no limit. Where a change is free the bound is dear: at a price of 0 it lands 21.0% above, and with no warm-up it costs 72.8% more over the week, where the least-cost band with no limit is following alone. Between the two a wider limit buys part of the bound: at 1.325 the pick lands 7.7%, 2.1%, 1.9% and 4.0% above at the four prices, and the largest change in a minute on the judged days is 37, 31, 30 and 18 workers where the band with no limit shows 90, 86, 41 and 28.

### Does growth need the same limit as release?

The best mixed pair beat the best matched pair in **3 of 16** warm-up/price combinations, tied in 3 and lost in 10. Only one of its three wins also beat leaving the band’s changes unlimited. This is hindsight on the same week, not a test of choosing tomorrow’s limits.

Run `cargo run --release --example restraint -- --directional`. The command tries all 245 horizon/spare bands separately under no limit and under `P/P`, `G/G`, `P/G`, `G/P`. The first letter is the **growth multiplier**, the second the **release divisor**. Write `P` for plastic and `G` for golden; each forward factor is rounded to the nearest multiple of $2^{-20}$ once. From size $n$, clip the band’s request between $\lfloor n/m_{\rm release}\rfloor$ and $\max(n+1,\lceil n m_{\rm grow}\rceil)$. Use the reciprocal of the **represented divisor**; do not negate the charge. From ten workers, `P/G` permits sizes 6 through 14; `G/P` permits 7 through 17. From zero either may start one worker. Warm-up, arrivals, drain and cost are unchanged. Each printed row gives the minimizing band, component costs, largest one-minute change and number tied; ties choose shorter horizon then smaller spare.

Weekly bill of the better mixed pair **minus** the better matched pair (negative favors mixing):

| Warm-up | Price 0 | Price 1 | Price 4 | Price 16 |
|---:|---:|---:|---:|---:|
| 0 | +3,727 | +347 | +184 | −44 |
| 1 | +726 | −35 | −33 | +88 |
| 3 | +347 | +198 | +32 | 0 |
| 10 | +257 | +94 | 0 | 0 |

With no warm-up and price 16, `P/G` and `P/P` both pick horizon 2 and spare 20, and both move 1,791 workers counting starts and stops. The faster release saves 52 paid worker-minutes but adds eight job-minutes waiting: **279,870 vs 279,914**, with the largest jump rising from 14 to 16. No limit costs 281,243. At one minute of warm-up `G/P` wins the other two comparisons, but no limit is cheaper than either winner there. A small advantage in the total bill is not evidence of gentler individual transitions.

### Do the plastic and golden limits hold on days they were not chosen from?

**No. With the band picked the day before, no pairing with both limits from P and G has the least cost in any of the 16 cases; another pairing costs less in all 16.** Run `cargo run --release --example restraint -- --picked`. Growth and release limits are swept apart over ten options: none, 1.010, 1.125, 1.250, P, 1.500, G, 1.750, 2.000 and 3.000. That is 100 pairings and 45 families of two limits. Under each pairing all 245 bands are held all week. Each of days 2 to 7 is billed under the band that cost least the day before, the first on a tie. The bill leaves out any price for changing band between days. The program prints all 100 cells of each case.

`Above` is the cost of the best of the four P and G pairings over the least. `Chosen` is the cost over the least when the pairing is picked the day before along with the band, among all 24,500, with its rank among the 100 fixed pairings.

| Price | Warm-up | Least: grow/release | Cost | Best of P and G | Above | Rank of 100 | Family of 45 | Chosen |
|---:|---:|:--|---:|:--|---:|---:|---:|---:|
| 0 | 0 | none/none | 130,327 | G/G | 25,608 | 30 | 31 | 0 (1) |
| 0 | 1 | none/1.500 | 200,952 | G/G | 6,047 | 31 | 32 | 88 (3) |
| 0 | 3 | none/1.750 | 224,220 | G/G | 214 | 29 | 31 | 371 (36) |
| 0 | 10 | 1.500/P | 260,915 | G/G | 249 | 12 | 14 | 2,585 (82) |
| 1 | 0 | 1.750/1.500 | 198,760 | G/G | 450 | 10 | 19 | 274 (7) |
| 1 | 1 | none/P | 213,332 | G/P | 360 | 23 | 26 | 1,574 (55) |
| 1 | 3 | 2.000/1.250 | 227,940 | G/G | 861 | 39 | 32 | 854 (35) |
| 1 | 10 | G/1.250 | 262,758 | G/P | 658 | 9 | 9 | 2,444 (74) |
| 4 | 0 | 1.500/1.125 | 217,390 | G/G | 232 | 13 | 15 | 897 (57) |
| 4 | 1 | 1.750/none | 224,342 | G/G | 72 | 10 | 13 | 690 (52) |
| 4 | 3 | 2.000/1.125 | 237,678 | G/P | 145 | 6 | 6 | 523 (53) |
| 4 | 10 | 1.500/P | 266,469 | G/P | 3 | 2 | 2 | 4,290 (91) |
| 16 | 0 | P/1.125 | 242,474 | P/G | 409 | 2 | 2 | 949 (18) |
| 16 | 1 | 1.250/1.250 | 251,790 | G/G | 2,993 | 71 | 45 | 4,561 (100) |
| 16 | 3 | 1.010/1.010 | 261,729 | P/P, P/G | 3,013 | 18 | 17 | 3,595 (83) |
| 16 | 10 | 1.125/1.125 | 267,824 | P/P, P/G | 11,894 | 39 | 31 | 14,717 (101) |

The least is shared by 2 pairings at price 0 with warm-up 3 and at price 1 with warm-up 1, and by 4 at price 4 with warm-up 1; the first in sweep order is named. All of this is observed on one week:

- **P and G are ordinary here.** The rank of their best pairing sums to 344 over the 16 cases and the rank of their family to 325, where the middle of 45 is 23. The family is second twice and last once. P or G is one limit of the least pairing in 5 cases, beside an ordinary factor or none; 32 of the 100 pairings hold exactly one of them.
- **The margins are small except at the corners.** The best P and G pairing is at most 861 above the least in 11 cases. It prints as 1.2% above at price 16 with warm-up 1 and 3, 3.0% at price 0 with warm-up 1, 4.4% at price 16 with warm-up 10, and 19.6% at price 0 with no warm-up, where no limit is the least.
- **Neighbouring factors do not order smoothly.** At price 16 and warm-up 10 with no release limit, growth 1.010 costs 274,850, 1.125 costs 267,854 and 1.250 costs 279,740. Six picked days make each cell.
- **Picking the pairing the day before along with the band is not a way out.** Its rank sums to 848, and in 10 cases at least 51 of the 100 fixed pairings cost less. It costs less than no limit in 3 cases, the same in 1 and more in 12, and at price 16 with warm-up 10 it costs more than every fixed pairing.
- **Two least pairings sit on the edge of the sweep**: no limit either way at price 0 with no warm-up, and 1.010 both ways at price 16 with warm-up 3.

## How long does a sizing decision take?

Run `cargo run --locked --offline --release --example restraint -- --time-sizing`. This [microbenchmark](../../../examples/restraint/timing.rs) calls the replay’s checked `pool::sized` and a direct integer implementation of the **same** decision (horizon 2, 16 spare, uncapped). With the limit enabled both use the same quantized plastic factor for growth and release. Each decision consumes the size returned by the previous one. All 4,096 sizes match step by step on every workload before timing.

Median nanoseconds per decision in one release run, Apple M4 Pro arm64, Rust 1.97.1. Each cell is **checked / direct**.

| Synthetic backlog below | Band only | Band + plastic limit |
|---:|---:|---:|
| 64 | 3.46 / 0.69 | 9.90 / 5.07 |
| 4,096 | 3.53 / 0.69 | 9.84 / 4.70 |
| 1,048,576 | 3.60 / 0.68 | 9.98 / 4.69 |

Eight backlogs per 32 are zero; the others follow the same seeded pattern rescaled to each range. Seven timed batches alternate which implementation runs first after warm-up. Each batch repeats the sequence 64 times, starting each sequence empty. The direct rule assumes these bounded inputs; the general path checks the configuration and accepts a wider backlog. It was slower in every cell. The measurements exclude generating inputs, selecting settings, computing the factor, queue service and dispatch. They establish neither a live scheduler deadline nor an advantage in allocation quality.

## Reading

The spare band holds the pool still while demand stays inside it. At a price of 16 with no warm-up, the least-cost band cuts starts from 41,553 to 970 over the week. In the original three-rule comparison, limiting both directions without keeping spare workers costs more in every row. That result does not extend to a limit combined with a spare band: in the same price and warm-up case, factor 1.325 costs 0.5% less than the best unlimited band.

Without a margin, switch days cost 0.2% to 1.0% extra in sum, up to 1.4% across six-day station totals. Staying put can cost more: [one fixed setting](forecast.md#one-setting-held-everywhere) lost to adapting between days. A margin brings no improvement at price 4 or 16 and moves the sum by at most 0.2 points at 0 or 1.

## What is not shown

- One week of one trace. The settings, prices and margins were chosen on it. The initial carried state uses the first day's winner in hindsight; only picks for days 2 to 7 are made beforehand.
- **Not convincing.** The [case count](#does-growth-need-the-same-limit-as-release) and [cost gap](#do-the-plastic-and-golden-limits-hold-on-days-they-were-not-chosen-from) replay the same week at 16 price and warm-up combinations, not 16 independent cases.
- The bands limited both ways are run on the whole week as one stream only, where the pool is tens of workers. The classes and the thinned streams are not run under them, and no carried change of a limited band is run.
- The limit is a share of the pool's size, so a larger pool may take a larger step; a bound of a fixed number of workers is not run. The limited picks that land closest at prices of 1 and 4 are at the largest factor run.
- The least-cost limits sit at the ends of the factors run in several rows the program prints: the largest, 1.618, at a price of 0 with a warm-up of 0 or 1 and at a price of 1 with none, and the smallest, 1.010, for the limit both ways at every warm-up at a price of 16. A larger factor moves toward following alone, whose row is printed; a smaller one is not run.
- Setting changes here occur at day boundaries. [Flux](flux.md) prices single, reversed and repeated intraday changes at a fixed horizon on this whole stream; it does not repeat that experiment with class-specific pools or step-limited bands.
- Movement has a flat price per worker. The experiment caps what the controller can request under the limited policies; it does not measure how large a one-minute change a real system can withstand.
- The daily picks use each setting's cost as held all week, not its cost as carried into the day.
- The sweep of pairings judges the plastic and golden factors only as limits on this pool's step, on six days a case. It says nothing of them as the kernel's cut, and a pairing picked from more than one day before is not run.
- The station changes are the whole stream at a horizon of 2. In the other tables the stations appear only as the two largest rate-limit factors.
- The kernel's part here is the forward factor of a charge. Nothing is divided among several, so its cut is not used.
- Why a cell of the station table is above or below zero is not explained; only its size is measured.
