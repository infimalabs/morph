# Can one posted price fit a hard cap?

**Use an explicit allocation when the best fitting bundle has no supporting price.** With a two-slot cap, keeping a useful pair worth three beats keeping a single record worth two. But there is no common price at which the first contributor requests the pair and the second declines the single. Lowering the price can take both over the cap; raising it enough to drop the single also drops the pair. Choosing a different scale for the price cannot fill this gap.

A contributor publishes a finite menu of `(size, benefit)` choices, including `(0,0)`, and maximizes benefit minus price times size. The posted price is nonnegative and is **not** a shared multiplier on physical usage. A cap is enforced separately; the replay compares complete proposed choices before any admission. It is not a handoff protocol for already-live reservations.

## Which choices can a price support?

For each selected choice $(s,v)$ and each rival $(s',v')$ on the same menu, impose $p(s-s')\le v-v'$. A larger selected size imposes an upper bound; a smaller one imposes a lower bound. Equal sizes either impose nothing or rule out the lower-benefit choice entirely. Intersect these closed constraints with $p\ge0$ and across all contributors. A singleton interval is a tie; crossed bounds mean no price. Closed endpoints matter: for the pair and single above, requesting only the pair needs $p\le3/2$ and $p\ge2$ simultaneously. Tie allocation cannot repair that. Requesting only the single is supported on $[3/2,2]$, with a tie at either end.

A supported allocation is not necessarily safe without coordination: if the sum of the **largest** locally optimal sizes exceeds the cap, some legal simultaneous reply exceeds it. When sizes are whole units and each successive unit contributes no more benefit than its predecessor, a threshold works differently. Take increments above the threshold, reject those below it, and choose enough of the tied increments to fill the available slots, taking each contributor's increments in order. Choosing the threshold at the last needed marginal value (or zero when capacity is slack) gives a pooled optimum: no omitted increment improves a selected one. The price alone need not choose the right number of tied units. This is the one-budget case of the [classical greedy allocation result](https://doi.org/10.1287/opre.34.6.909), not a guarantee for indivisible bundles.

## What does a station change?

Use utility points per slot, with reference **2 points per slot** and quote ticks of **¼ point per slot**. Choose this scale and both five-setting menus before running the cap comparison. Multiply the same reference by the [five forward cubic factors](../handbook/scales.md#select-a-scale) at charges −2 through 2, or by the simple rational menu $(1/2,2/3,1,4/3,5/3)$. Both have five ordered settings spanning roughly half through five-thirds of the common reference, and both are rounded to the nearest tick (ties to even). The unrestricted control uses every nonnegative pairwise utility crossing and one exact representative in every open interval; the reply sets cannot change between crossings. No price rounding in that control.

| Charge | Rounded price (both menus) | Pair and single: optimal sizes `(A; B)` | Diminishing units: optimal sizes `(A; B)` |
|---:|---:|---|---|
| −2 | 1 | `2; 1` | `2; 1 or 2` |
| −1 | 5/4 | `2; 1` | `2; 1` |
| 0 | 2 | `0; 0 or 1` | `1 or 2; 0 or 1` |
| +1 | 11/4 | `0; 0` | `1; 0` |
| +2 | 13/4 | `0; 0` | `0; 0` |

In the first menu the two low settings are one action, and the two high settings are another. In the diminishing menu, A's first and second units add 3 and 2; B's add 2 and 1. The unrounded lowest cubic price is below 1, so both request two units. Rounding it to 1 makes B's second unit optional, but the maximum reply still exceeds a cap of three. At price 2 and cap two, the marginal menus permit the pooled value five, but also a three-slot reply. At cap two in the indivisible case the rounded menus miss the open interval $(3/2,2)$: the closest usable quote is 2, and the requester of the single can decline it on a tie. The unrestricted menu need not settle for that. Converting each slot to three smaller size units and dividing each price by three leaves each utility comparison unchanged.

## What survives a cut and return?

Start empty. Reveal caps 3, 2, 3 one at a time; the host and contributors see the same current cap, menus and prior commitments, not the next cap. Compare:

- **Direct:** enumerate feasible pairs and send changed choice IDs to their owners.
- **Fixed local budgets:** known equal shares of the current cap, with the odd slot going to A. Each chooses within its share; no assignment message.
- **Price alone:** require all tied replies to fit; each chooses the smallest tied size. **Price with permissions:** use the same local maximizers but send one explicit choice to each owner with a tie. Both price policies charge one broadcast when the quote changes, including the opening quote. The common cap bulletin is not charged to any arm.

Each policy maximizes its current score among permitted actions, counting one eighth of a benefit point per message and two eighths per owner changing choice. The price itself is a transfer signal, not a social cost. No prior quote or permission is silently renewed past a changed cap. The table gives actual delivered benefits, lost benefit on the cut relative to the feasible pool optimum, and total messages and owner switches over the three rounds. `Over` counts distinct over-cap replies to the held / new price at the cut **before** any permissions, not rejected work. Direct and fixed budgets submit only their cap-aware proposals, so both counts are zero.

| Menus and policy | Delivered | Lost at cut | Over at cut | Messages | Switches | Net (eighths) |
|---|---|---:|---:|---:|---:|---:|
| Indivisible: direct | 5, 3, 5 | 0 | 0 / 0 | 4 | 4 | 92 |
| Indivisible: fixed | 5, 2, 5 | 1 | 0 / 0 | 0 | 4 | 88 |
| Indivisible: unrestricted alone or with permissions | 5, 2, 5 | 1 | 1 / 0 | 3 | 4 | 85 |
| Indivisible: stations alone | 5, 0, 5 | 3 | 1 / 0 | 3 | 6 | 65 |
| Indivisible: stations with permissions | 5, 2, 5 | 1 | 1 / 0 | 4 | 4 | 84 |
| Diminishing: direct | 7, 5, 7 | 0 | 0 / 0 | 4 | 4 | 140 |
| Diminishing: fixed | 7, 5, 7 | 0 | 0 / 0 | 0 | 4 | 144 |
| Diminishing: price alone (either menu or unrestricted) | 7, 3, 7 | 2 | 1 / 0 | 3 | 6 | 121 |
| Diminishing: price with permissions (either menu or unrestricted) | 7, 5, 7 | 0 | 1 / 1 | 5 | 4 | 139 |

The price-alone choice drops both indivisible options at the cut on either station menu; permissions buy back the single but never the supported-by-no-price pair. In the diminishing case permissions buy back the two lost benefit points, but the preannounced split already achieves the same benefit with fewer messages. At these costs neither set of stations changes the recommendation: use direct allocation for the pair, and static shares for this matched diminishing case. A different cap or menu can break the share result. This comparison starts with known menus and does not price their discovery; it does not claim a practical broadcast protocol for private values.

**Replay:** `cargo test --locked --offline --test research_witnesses posted_price -- --nocapture`. The [tests](../../../tests/research_witnesses/posted_price.rs) independently enumerate local-score maxima at crossings and between them, compare interval endpoints and unit conversion, and replay the cap changes. The [common scale controller](common-dial.md) acts on quantities instead of offers; the [worker-count comparison](soaked.md#what-still-changes-service) likewise distinguishes settings only through the whole choices they change.

## When does a new price change a decision?

**Price disruption separately from permission to act.** At the same demand, a benefit of 5 with 4 units of disruption beats a benefit of 2 with no disruption below a price of 3/4. At equality the earlier offer wins. A table retaining only the winner at price 1 has already discarded the first offer. Reopen the original menu when the price leaves the winning interval, and whenever eligibility changes.

[`price::select`](../../../src/price.rs) takes the ordered menu **after** the caller checks rights and room. Include waiting explicitly if legal. The first scan finds the earliest maximum by exact scaled scores. The second intersects its price bounds against every rival. At a simultaneous crossing, the earliest index wins the tie; immediately past it the most favorable slope wins. An offer can own just one point. `price::support` answers the inverse question for any offer in one scan. `contains` permits a tie, `strict` excludes it and `wins` applies menu order. A missing measurement is not a disabled offer. Neither incomplete data nor arithmetic refusal gives a partial ranking.

The [restart comparison](../../../src/price/tests/replay.rs) changes price while keeping the same five positions. Keep the interval and a revision identifying the ordered measurements and eligibility. The first choice costs two scans rather than one. Six identical requests take those same two scans, but a preset answer with a rights check takes only one ranking. On the changing trace, the price jumps, reverses, stays put while an offer disappears and returns, then jumps again with a changed rival. Keeping the old index alone misses a forbidden choice. The interval stays exact but costs **more** rival comparisons than ranking directly. Use it for repeated quotes on stable menus, not to cache permission. The replay counts quotes read, entries visited, rival tests, interval queries, switches, mistakes and storage separately; these are not timings.

The [isolated replay](../../../checkout/tests/repair/prices.rs) uses the same forward cubic dial and quarter-point rounding as above. Moving from charge +2 to −2 changes the price from 3/2 to 1/2. Regrouping two file repairs saves two review units for two units of disruption; the slow arm stays separate. Two equal one-tick checks can save one waiting tick for one extra concurrent worker. Thus the same signal **reduces** repair children from three to two and **increases** simultaneous checks from one to two. These conversions and the separate rights are supplied by the host. The runner still owns every permit.

Starting at the high setting, count the next decision only. In eighths, one bulletin costs one, direct assignment costs one per changed identity, and each switch costs two in addition to the priced disruption. At the lower setting the net gains are 7 for the bulletin, 6 for direct assignment and 8 for a preset low choice. Moving instead to +1 changes neither action: keeping both costs nothing and beats the bulletin. The host can drop per-menu crossover logic, not its unit conversions, conflict checks or rights ledger. Direct comparison is enough if the caller needs only the current answer.

```sh
cargo test --locked --offline -p morph --lib price::tests -- --nocapture
MORPH_RUNNER_SOURCE=/path/to/checkout cargo test --locked --offline -p morph-checkout --test repair -- --ignored --nocapture
```
