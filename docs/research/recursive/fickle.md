# When does following a change pay?

**Follow a change that lasts. Leave the setting alone when the next change is likely to undo the last one.** That prediction worked for the golden movement limit on this replay. The stronger prediction did not: faster reversals did **not** steadily favor golden, plastic and silver over ordinary ratios. In fact a small fraction can make every decision that each of the three makes on this host, including on inputs we did not replay.

```sh
cargo run --offline --release --example blind -- --fickle
```

Two sources each ask for 8 or 20 units. Two receivers each provide service for the sum, from 16 to 40 units. Each receiver knows the initial demand and then hears old news. The bill per receiver-minute is one per unit provided, two per unit of unmet service, and one per unit added or removed. Unserved demand expires; this is **not** the unattended queue. A cheap bill here does not establish a deadline or a production speedup.

## Change one thing: when the sources reverse

The [prepared Google trace](replay.md#the-data) supplies 10,080 minute counts. The two source sizes are its lower and upper quartiles. Rank the 10,079 minute boundaries by absolute change in the recorded total; break ties by the fixed SplitMix64 finalizer on the minute index. Flip a two-state source at the first $k$ ranked boundaries. Raising $k$ adds reversals without displacing any earlier reversal. This preserves the timing of the selected jumps, not the original job counts. Each trace is run with both starting polarities; across that pair the total requested work is identical at every rate. Each rule sees the same prefix and cannot read the rank or the next event.

When sources agree and both receivers hear the previous minute, here is the saving over keeping the initial size. Positive saves. The last column subtracts the best plain ratio's worst miss from the best recurrence ratio's worst miss in percentage points; **negative favors the recurrence**. Each group's best is chosen afterwards, not proposed as a live rule.

| Flips out of 10,079 | Golden: units saved | Unlimited follower: units saved | Recurrence minus plain (pp) |
|---:|---:|---:|---:|
| 0 | 0 | 0 | 0.00 |
| 157 | 350,602 | 349,824 | −0.05 |
| 629 | 381,868 | 372,288 | −0.03 |
| 2,519 | 68,912 | 5,184 | +0.58 |
| 5,039 | −276,026 | −479,040 | +1.53 |
| 10,079 | −544,392 | −1,451,232 | −11.09 |

**Plastic's largest relative win here is still an absolute loss.** Under strict alternation it beats the best of the four plain ratios on worst miss by 11.09 points; its bill is 1,915,358, versus 1,612,800 for holding. The predictors are not given the flip schedule. Alternation is *predictable*, not independent noise: a rule told the period could time it, though it would still pay to move. The separate deterministic noise control uses high bits of the same counter mixer instead of ranked boundaries. It flips 5,116 times; the recurrence group **loses** by 2.19 points. Applying the week’s own above-median indicator, instead of generating a schedule, gives 4,138 flips and a loss by 2.35 points. This calibrates a two-level signal, not the reversal rate of all systems.

**Different delivery speeds change which decisions pay.** With ages one and four rather than one and one, at 2,519 flips the unlimited follower switches from saving 5,184 to losing 58,704. Golden still saves 8,664. When the second source is shifted by half the week rather than copying the first, at 5,039 flips and mixed ages the recurrence group loses by 2.57 points. When the second source does the *opposite*, the total is 28 every minute: every nonpredicting arm ties holding even if both sources change every minute. A busy part does not imply a busy whole.

### Why these numbers do not single out an algebraic ratio

The seven [blind defaults](blind.md) limit the next size from $n$ to the interval from $\lfloor n/r\rfloor$ to $\max(n+1,\lfloor nr\rfloor)$, clipped to the host's bounds. The arm takes the point in that interval nearest the last reading. The command checks both ends of each interval at **every reachable integer size**, not just the observed trajectories. Plastic matches **41:31**, golden **21:13**, and silver **12:5**. From the same starting size these plain fractions take the same next step on any reading and hence stay identical by induction. This is a property of the integer actuator on 16 through 40, not an equality of real numbers. Even where plastic wins against the four originally listed plain fractions, its algebraic origin is unnecessary for that win.

**Which real ratios make exactly these moves?** As $r$ grows, $\lfloor n/r\rfloor$ never rises and $\lfloor nr\rfloor$ never falls; each changes only where $r$ reaches some $n/k$ or $k/n$. The clips hide every change below 16 and above 40. Forced growth to $n+1$ never binds once $r\ge17/16$. On sizes 16 through 40 exactly these real ratios share every bound with the actual ladder ratio:

| Arm | Ratios with identical moves | Excluded end: size, bound, arm → end |
|---|---|---|
| plastic | strictly between 37/28 and 4/3 | 37/28: size 37, floor 27 → 28; 4/3: size 18, ceiling 23 → 24 |
| golden | strictly between 29/18 and 34/21 | 29/18: size 29, floor 17 → 18; 34/21: size 21, ceiling 33 → 34 |
| silver | from 19/8 inclusive to 39/16 exclusive | 39/16: size 16, ceiling 38 → 39 |

Silver's included end gives ceiling $16\cdot19/8=38$ at size 16, as silver does, and every smaller ratio gives at most 37. A ratio beyond an end also differs there, because each bound moves one way. Each switch point has denominator at most 40, so between two adjacent ones lies their mediant, with denominator at most 80. Hence the fraction check below cannot miss a band. The fraction it prints is the smallest-denominator member of its band.

**What larger host first tells them apart?** Keep the floor at 16 and raise only the ceiling. Plastic and 41:31 first differ at ceiling 41: from size 41, a reading of 30 or less moves plastic to 30 but 41:31 to $41\cdot31/41=31$. Golden and 21:13 first differ at ceiling 42: from size 42, a reading of 25 or less moves golden to 25 but 21:13 to $42\cdot13/21=26$. Silver and 12:5 also first differ at ceiling 41: from size 17, a reading of 41 or more moves silver to $\lfloor17\cdot2.414\ldots\rfloor=41$ but 12:5 to $\lfloor40.8\rfloor=40$. These are allowed starting sizes and readings on the larger host. The recorded replay is not shown to reach them, and no difference in the bill is claimed. [Band and ceiling checks](../../../examples/blind/tests.rs): `cargo test --locked --offline --example blind`.

### What is priced and what was set

- The command prints each arm's total bill over both polarities, its signed gain against holding, and its worst daily percentage gap to two comparators. The first comparator is the cheapest of the ten listed rules that day. The second is a freely initialized constant size chosen in hindsight: a daily median minimizes the tracking error because rent plus twice missing service equals demand plus absolute error. A causal arm carries its state across days. Neither comparator predicts tomorrow.
- Three recurrence ratios: plastic, golden, silver. Four other fixed ratios: 5:4, 3:2, doubling, tripling. Controls: hold the entry size; follow the latest delivered reading without a movement limit; or extrapolate the last delivered difference by its age and clip to the same range. The last gets one forecast per tick and pays one extra unit for it, even if it chooses not to move. That is 40,320 extra units over two receivers and two weeks of opposite polarity. Ordinary decision arithmetic is not separately timed. This is one budgeted predictor, not a bound on all forecasting.
- Set for the experiment, not by the caller: two sources and two receivers; quartiles at indices $N/4, N/2, 3N/4$ rounded down; rate numerators 0, 1, 4, 16, 32, 64 over 64 (round the flip count down); both polarities; identical, half-week-shifted or opposing sources; delay pairs (1,1) and (1,4); same three unit prices above and forecast fee; one-day scoring windows. The mixer and its fixed constants are in [the command](../../../examples/blind/fickle.rs); there is no fitted seed. The fraction check tries denominators up to twice the upper capacity and numerators between one and three times the denominator. Neither offline trace construction nor the retrospective comparisons are charged as controller work.

## Does a message need memory to travel intact?

Send a unit pulse into a line of quiet hosts for one tick, then return the input to zero. Read the eighth host for 32 ticks. All hosts read yesterday's neighbours simultaneously; the far boundary cannot affect the observation. These are separate transport rules, not changes to the staffing score.

| Rule at a host | First seen | Peak (tick) | Nonzero ticks observed |
|---|---:|---:|---:|
| Mean of the two neighbours now | 8 | 0.014786 (20) | 13; still visible at 32 |
| Sum of the neighbours now minus the host's own previous value | 8 | 1 (8) | 1 |
| Copy the upstream neighbour now | 8 | 1 (8) | 1 |

The two-time rule transports this pulse whole, whereas the undirected average spreads it out. **A known direction alone suffices**: copying the upstream neighbour carries the same pulse without the extra past sample. The comparison establishes neither that memory is necessary for every relay nor that real agents obey a wave equation.
