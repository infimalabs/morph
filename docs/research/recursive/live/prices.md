# Does the governor decide better when told what its caller pays?

Yes, in this replay. When the prices differed from the default, the governor that knew them paid less than the one that did not in **14 of 15** pairs of prices and stream set. **12 of 15** saved at least 1%; the only increase was 0.19%. The largest savings came when holding a worker was cheap beside waiting and starting: **32.79%**, **34.97%** and **37.43%** on the three stream sets. Even then its bills were **19.29%**, **28.63%** and **39.83%** above the cheapest alternatives known afterwards. Telling it the prices changes which of its five bands it picks, not which ones are available.

```sh
cargo run --locked --offline --release --example flux -- --live-prices
```

## What the prices control

The [governor](../governor-account.md#the-governor) ranks five bands of pool sizes by the bills of their shadow pools. A parked worker can occupy memory while using little processor time. If starting a worker is expensive by comparison, does the host benefit from telling the governor?

[`Prices`](../../../../examples/flux/live_rule.rs) assigns whole-number costs to a worker held for one tick (ready or starting), a job left waiting for one tick and a start begun (in addition to warm-up rent). Only the ratios affect the ranking. The default, **even prices**, is 1, 1 and 0. Stops carry no charge.

The [ranking trial](../../../../examples/flux/prices.rs) changes only the shadow tariff, not [spare counts](../governor-account.md#the-governor) or arrival measurements. The winning band and trusted lookback can both change. Fixed-size variants fit at even prices; the recommended governor does not hold one size.

## What was run

Run the [recommended governor](../governor-account.md#which-governor-to-use) with the stated prices (**told**) and with even prices (**untold**). Score both at the stated prices.

| Prices | A worker held a tick | A job waiting a tick | A start begun |
|---|---:|---:|---:|
| Even | 1 | 1 | 0 |
| Waiting four times dearer | 1 | 4 | 0 |
| Holding four times dearer | 4 | 1 | 0 |
| A start costs four worker-ticks | 1 | 1 | 4 |
| A start costs sixteen worker-ticks | 1 | 1 | 16 |
| Holding cheap | 1 | 16 | 16 |

The six were chosen by hand before the run; none was fitted to a host.

The [three stream sets](../menu.md#what-was-run) contain six changing-size, twelve generated and ten steady streams, each run once at each of twelve host-and-age combinations, days two to seven billed.

Each run is judged against the cheapest of three kinds of alternative known afterwards. Each was run in full and billed at the same prices:

- the ten fixed bands;
- a pool sized once, at every size up to 256;
- a backlog band at every spare count up to 160.

A stream’s gap is its twelve bills summed, divided by the sum of the twelve cheapest alternatives, minus one. The changing-size and generated trials also compared with the cheapest spare count on each separate day. No single alternative ran that schedule. Excluding it here reduces the largest stream gaps at even prices for those sets.

## The test, fixed before the run

Compare the five non-even tariffs on each of the three stream sets. The input earns its place if at least eight of the fifteen pairs save **at least 1%** against the untold bill and none costs more than 1% extra. The trial sets these thresholds and tests integer bills, not rounded percentages.

## What was found

Each cell gives the gap of the set's bills added to its cheapest alternatives added, then the largest gap on one stream.

| Set | Prices | Untold | Told | Told against untold |
|---|---|---:|---:|---:|
| Change size | Even | −13.05%, +3.52% | the same | 0 |
| | Waiting four times dearer | +0.63%, +26.09% | −12.07%, +11.73% | −12.62% |
| | Holding four times dearer | −7.62%, +7.34% | −11.80%, +2.06% | −4.53% |
| | A start costs four | −16.72%, +2.60% | −17.16%, +1.92% | −0.53% |
| | A start costs sixteen | −18.50%, +5.70% | −20.48%, +3.17% | −2.42% |
| | Holding cheap | +77.49%, +149.75% | +19.29%, +86.00% | **−32.79%** |
| Generated | Even | −0.02%, +25.26% | the same | 0 |
| | Waiting four times dearer | +15.49%, +95.34% | −0.82%, +82.39% | −14.12% |
| | Holding four times dearer | +11.02%, +50.74% | +7.96%, +46.52% | −2.75% |
| | A start costs four | +0.70%, +25.96% | +0.89%, +25.67% | +0.19% |
| | A start costs sixteen | +12.95%, +65.05% | +7.34%, +48.53% | −4.97% |
| | Holding cheap | +97.79%, +395.00% | +28.63%, +344.03% | **−34.97%** |
| Steady | Even | +2.84%, +6.75% | the same | 0 |
| | Waiting four times dearer | +21.99%, +34.23% | +5.32%, +17.40% | −13.66% |
| | Holding four times dearer | +7.93%, +13.35% | +2.98%, +7.61% | −4.58% |
| | A start costs four | +2.31%, +14.95% | +1.92%, +6.93% | −0.39% |
| | A start costs sixteen | +6.22%, +92.59% | +2.98%, +23.61% | −3.05% |
| | Holding cheap | +123.47%, +206.89% | +39.83%, +74.07% | **−37.43%** |

A negative gap of the sum means the governor paid less than the cheapest alternatives added. It can, because each alternative holds one setting all week and the governor moves.

**The test.** Twelve pairs saved at least 1%; none cost more than 1% extra. By this test the caller's prices are worth an input.

The three pairs that missed the savings threshold all priced a start at four worker-ticks. Bills fell by 0.53% on the changing-size streams and 0.39% on the steady streams; on the generated streams they rose by 0.19%.

### How prices changed the work

Across all three sets, told against untold:

| Prices | Worker-ticks held | Job-ticks waited | Starts begun |
|---|---:|---:|---:|
| Waiting four times dearer | +20.14% | −43.11% | −49.91% |
| Holding four times dearer | −8.20% | +58.27% | +37.39% |
| A start costs four worker-ticks | +4.55% | −13.43% | −14.82% |
| A start costs sixteen worker-ticks | +16.46% | −31.31% | −53.60% |
| Holding cheap | +26.30% | −46.60% | −66.34% |

Each row moves the way its prices point. Where waiting or starting is dear the told governor holds more workers, leaves fewer jobs waiting and starts less often. Where holding is dear it does the reverse.

### What the five bands could not reach

The alternative that was cheapest changed with the prices. At even prices a pool sized once was the cheapest of the three kinds in 2 of 72 runs, 38 of 144 and 15 of 120. At "holding cheap" it was the cheapest in 15, 78 and 59.

**A cheaper set can hide a dearer run.** At prices $(1,16,16)$ the generated set saved 34.97%. In [one simulation](../../../../examples/flux/prices.rs), arrivals stepped from 2 jobs a tick for three days to 32 for four. Starts ran in parallel and took three ticks; readings were one tick old. From day two through drain the untold governor paid **609,790** and the told governor **1,498,664**. For the last 5,734 arrival ticks the told pool had 32 ready workers, none starting and 14 jobs waiting after service.

**The last choice.** Number the high ticks from zero. At 78 and 79 the told pool holds 32 and sees 46 jobs, so each backlog band starts at 23. The one-tick-old reading reports arrivals through tick $t-2$. The last 240 reports therefore include 77 high counts at 78 and 78 at 79. The narrowest spare allowance, $7/15$ of the root mean square rounded to a worker, rises from 8 to 9. At 78 that band alone asks for 31. At 79 all five keep 32. As long as 32 jobs arrive and 32 leave, the reading stays at 46 and no band narrows. Reranking cannot clear the queue. The drain breaks that balance.

**Change what the bands count.** At 79 the same reading lets `Due` count another 32 arrivals toward the two-tick target, lifting the lower edge to $(46+32)/2=39$. That tick was picked in hindsight. Running `Due` **from the start**, with the same prices, host, five bands and six lookbacks, cost **222,718** through drain. This is one simulated step, not a choice for every stream at these prices. Replay with `cargo test --locked --offline --example flux telling_the_prices_can_cost_more_on_the_even_step_up`.

**Which queues persist?** With 32 ready, none starting, steady arrivals of 32 and a full window of matching reports, let $q$ jobs remain after service. For $1\le q\le32$ each [backlog band](../../../../examples/flux/live_rule.rs) starts at $\lceil(32+q)/2\rceil$, between 17 and 32. Even the narrowest adds 15 places, so all keep 32. Raising their upper edges cannot help. The queue length persists, not the same jobs. At $q=0$ the narrowest cuts to 31; at $q=33$ all ask for 33.

## Even-price control

At even prices both rules give the same total bills as the [rounded-factor control](kept.md#do-the-cubic-factors-cost-less): 29,624,183, 46,031,441 and 25,699,024 in table order.

## What this does not show

These are replay measurements, not guarantees. The inputs are one recorded week split and scaled, twelve generated streams and six hand-picked constant tariffs. The trial neither estimates a host’s prices nor varies them during a run. It tests no stop fee and no tariffs between the six listed.

## Should the prices change the reserve itself?

**Not by any of the three rules tested.** When waiting and starting each cost sixteen worker-ticks, widening the reserve by the square root of the wait-to-hold price ratio saved 20.34% to 22.86% beyond ranking alone. But when holding cost four times as much as waiting, that same rule made the changing-size set 6.43% dearer and the steady set 7.34% dearer. Keep the unscaled menu for this comparison.

```sh
cargo run --locked --offline --release --example flux -- --price-reserve
```

In the [reserve trial](../../../../examples/flux/price_reserve.rs) all four governors know the three prices. They run on the same streams, three hosts and four reading ages as `--live-prices`, with the same three families of hindsight alternatives. Each distinct menu runs to drain with its own queue, workers and rankings. The host limits the applied pool to 256 workers; a ranking shadow models the band request, not that host cap. Only the multiplier on the five *unrounded* reserve counts varies, for both the decision and its shadows.

Let $h,w,s$ price a held worker-tick, a waiting job-tick and a start, respectively. A reason to **try** a square root: if a reserve of width $S$ has a holding term proportional to $hS$ and a shortage term proportional to $(w+s/t)/S$, minimizing their sum makes the preferred width proportional to $\sqrt{(w+s/t)/h}$. Neither dependence was measured. Here $t$ is two ticks to clear the queue plus the host’s stated startup time: five ticks on either three-tick host, two on the instant host. It is not the actual delay of a waiting job. The simpler square root ignores the start fee *when setting width*; it still charges for starts when ranking and billing.

| Reserve multiplier | Pairs cheaper than unscaled | Pairs saving strictly over 1% | Pairs costing strictly over 1% more |
|---|---:|---:|---:|
| $\sqrt{w/h}$ | 7 | 6 | 2 |
| $\sqrt{(w+s/t)/h}$ | 7 | 6 | 8 |
| $w/h$ | 4 | 3 | 5 |

The test named before scoring required at least eight savings strictly over 1% and no increase strictly over 1% in the fifteen non-even pairs. Integer bills decide. Charging the start fee in the width helped slightly on the cheap-holding, changing-size set (20.59% saved instead of 20.34%), but made all six start-fee-only comparisons more than 1% dearer. The proportional rule saved 13.97% on cheap-holding generated streams and cost 45.84% extra on steady streams with dear holding. None passed.

**What gap remains where holding is cheap?** Below, the gap is the set’s summed bills against the sum of each run’s cheapest hindsight alternative. Negative means the governor paid less than those fixed choices, not less than every possible schedule.

| Reserve | Changing size | Generated | Steady |
|---|---:|---:|---:|
| Unscaled (`current` in the replay) | +19.29% | +28.63% | +39.83% |
| Wait root | −4.98% | +0.17% | +7.87% |
| Wait + start root | −5.28% | +1.19% | +9.07% |
| Proportional | +14.29% | +10.66% | +41.41% |

The generated set’s +0.17% hides a worst *stream* gap of +228.85%. This tests six fixed price sets in replay, not a tariff inferred from a live host.

**Rounding matters.** For arrivals `[0,0,0,1]` the middle band’s RMS is exactly one half. With $(h,w,s)=(1,1,4)$ and $t=2$, multiply by $\sqrt 3$ first: $\sqrt 3/2$ rounds to one worker. Rounding the half up first would give two workers after scaling. The experiment applies the squared factor inside the integer RMS calculation and rounds only the final count, halves up. At even prices every multiplier is one and all four reproduce the [even-price control](#even-price-control).
