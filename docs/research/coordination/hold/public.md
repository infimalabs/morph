# What does golden twice cost on public weeks?

**With one offer per occupied minute, golden twice cost 0.56% to 2.06% more than each series’ cheapest fixed rule, pooled over four Google classes and Helios.** Errors were 0.08 to 0.30 points. The highest single-series cell was Helios at move price 1: 7.54% (1.08). Across cells the dearest fixed rule cost 3.66% to 271.71% more than the cheapest. Counting every job instead overloaded the worker on four series: in 24 of 30 cells the fixed rules were within 0.16%. Widening by plastic left every block bill unchanged in 27 of 30 occupied-minute cells. Plastic rungs cost more by over two paired errors in 24. Golden twice was never cheaper than **both** alternations by two errors. These are modeled bills on two weeks of traffic, not a new default.

```sh
root="$PWD/target/replay"
trace=$(cargo run --locked --offline --example corpus -- sync "$root" trace) &&
helios=$(cargo run --locked --offline --example corpus -- sync "$root" helios) &&
cargo run --release --locked --offline --features experimental --example readiness -- \
  --hold-panel "$trace/submits.tsv" "$helios/helios-earth.tsv"
```

The [reader](../../../../examples/readiness/panel_public.rs) takes two explicit paths: a four-column Google week and a one-column Helios week. Each row counts jobs in one minute, including zeros. The [event scorer](../../../../examples/readiness/panel_engine.rs) charges service, waits, moves and observations on the same blocks. With no arguments, `readiness` runs its generated controls without loading either file.

Each column may contain at most 10,000,000 jobs in the week. The limit keeps the modeled wait bill within the scorer's integer range even if a block ends with an outstanding queue.

## What is compared

**The weeks.** Job submissions per minute from [Google clusterdata-2011-2](https://github.com/google/cluster-data/blob/HEAD/ClusterData2011_2.md), for seven days from 21:00 EDT on Sunday 1 May 2011, one series for each scheduling class 0 to 3. Also, submissions per minute from [Helios Earth](https://github.com/S-Lab-System-Group/HeliosData) for 6 to 13 April 2020. Both are CC BY 4.0, and each series has 10,080 minutes.

| Series | Occupied minutes | Jobs | Scored blocks |
| --- | ---: | ---: | ---: |
| Google class 0 | 9,867 | 58,483 | 82 |
| Google class 1 | 9,071 | 50,865 | 82 |
| Google class 2 | 8,103 | 39,800 | 81 |
| Google class 3 | 769 | 1,183 | 80 |
| Helios Earth | 3,760 | 33,974 | 74 |

**The blocks.** Scoring starts four hours after the first offer and uses only complete two-hour blocks with at least one offer. Every block opens with no worker ready. Each series is one record, and the account carries what it learned from block to block.

For each series take the cheapest total fixed bill (ties: break-even,
on demand, keep one). Pool by summing those minima, **not** by picking
one rule for the pool or switching rules per block. Compare
[golden twice](README.md#definitions) against this sum. Each price uses
the same blocks. Four classes even share a week.

Delete one scored block at a time from all totals, reselecting that
series' reference. Keep subsequent learning intact. For $n$ deletions
giving excesses or paired differences $E_i$, the jackknife error is
$\sqrt{(n-1)\sum_i(E_i-\bar E)^2/n}$. This measures sensitivity to the
block bills, not variation across weeks.

## What counts as an offer?

**Load.** A series of $N$ jobs over $M=10{,}080$ minutes brings $\lambda=N/M$ jobs a minute to a worker that serves at most one. At $\lambda>1$ one worker cannot finish the week's jobs within that week; the queue can still empty during individual blocks. Google classes 0, 1 and 2 have $\lambda$ = 5.80, 5.05 and 3.95, and Helios 3.37. Mapping each occupied minute $(t,n)\mapsto(t,1)$ preserves idle gaps $t_{j+1}-t_j-1$ and caps arrivals at one per minute.

Counting jobs, the three fixed bills differ by at most 0.16% on those
four overloaded series at every price. This near tie says little about
idle policy. Counting occupied minutes instead was a **second** test,
chosen after seeing saturation. Now Helios favors on demand at price 1,
break-even at 2 and 4, and keep one from 8. Its price-1 excess is
7.54% (error 1.08), despite the pooled maximum of 2.06%. Golden twice
beats the fixed reference in just one cell, class 3 at price 32.

Call a change of the blockwise cheapest fixed rule a turn. Turns
account for 12.0–18.3% of pooled blocks but at most 0.29 points of
excess at any price, charging those blocks against the **whole-series**
winner. Most excess occurs between turns.

## Does alternating golden and plastic cost less than golden twice?

Vary the ladder and the growth of [check spacing](ledger.md#hold-slack)
separately. From one, successive unchanged sums give spacings 2, 4, 7
with golden growth and 2, 3, 4 with plastic. The first widening alone
cannot distinguish them.

With one offer per occupied minute, changing growth affected the bill
in only three of 30 cells. Plastic rungs with golden growth cost more
in 24 cells but less on class 3 at price 8. Counting every job there
also separates the changes: switch only growth and add 3.11 points
(error 1.16); switch only rungs and save 5.15 (1.76).

## Does the golden and plastic beat show in the bills?

At block start minute $t$, label the block by $\lfloor4\{t\delta\}\rfloor$
where $\delta$ is the [plastic-minus-golden phase gain](../../identities/turns.md#the-beat-between-the-golden-and-plastic-turns)
of 0.0060116 turn per step. One step per minute is imposed, not read
by either controller. In each quarter compare each mixed rule to golden
twice in points of the cheapest fixed bill there. The report prints `n/a`
for a quarter with no reference bill and gives a spread only when all four
quarters have one. Compare the range with a single shuffle of labels within
each series.
For instance at price 8, golden rungs with plastic growth span 1.04
points versus 0.97 shuffled; switching their roles gives 0.62 versus
2.19. Omit identically tied rows.

The phase spread exceeded the shuffled spread in 3 of 8 rows. One permutation supplies no null distribution: this comparison neither establishes nor rules out a phase effect. Counting every job, the quarter differences round to 0.00 points.

**The weekly cycle.** Stepped once an hour, a beat would last 166.35 hours, within 1% of the 168 hours of a week. One week of hourly bills could not then tell the beat from the weekly cycle. Here a step is a minute, so each series spans 60.4 beats or more. Still, each series is a single week, so each time of day meets only seven phases of the gap, one a day, and a daily pattern can fall unevenly into the quarters.
