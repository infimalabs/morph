# Forecast budgets

[Anonymous port replays](ports.md) · [Stream replays](stream.md)

## Which ports should get the expensive forecasts?

```sh
cargo test --locked --offline -p morph-viz --lib ports::attention -- --nocapture --test-threads=1
```

Every round, each port appends its receipt to its own words. Every policy below keeps the same words, so the replay counts these **observations** separately from forecast work. Before the receipts arrive, a fixed budget of whole units buys **expensive forecasts**, at most one per port. Each one is a fresh [`Adaptive`](../../src/experimental/stream/adaptive.rs) replayed over the port's newest 48 words: an exact reader of order 4, repeats and lines up to delay 8, scored on the last 32. A port can use a unit once it holds 48 words since its last missing receipt. Every other port gets persistence. No unpaid expensive forecast is ever computed.

A port's **weight** is how many of its last 32 receipts persistence missed. That error is realized for every port at no extra cost. Each round, [carried credit](../../docs/proofs/credit/grant.md) splits the budget one to three between turn units and weighted units. Turn units go cyclically to the next ports that can use one. Weighted units go one at a time by [`credit::serve`](../../docs/proofs/credit/serve.md) among ports not yet granted, in proportion to weight, or equally where every weight is zero. **Equal** spends every unit in turn. **Exhaustive** grants every port that can use a unit. Units no port can use are reported as unused. The [kernel](../../src/credit.rs) conserves the units; the fixed-roster service bound does not cover changing eligibility.

**Proved, a bounded wait.** Suppose every one of $N$ ports can use a unit in every round. Then each port is granted at least once in any $\lceil 4(N+1)/B \rceil$ rounds in a row at budget $B$. In $r$ rounds carried credit grants more than $Br/4 - 1$ turn units, and any $N$ turn units in a row reach every port. The weights play no part, so a quiet port is never starved. The bound says nothing about loss.

**Measured, constructed.** Six ports for 600 rounds at budget 2:

- a five-word cycle;
- a line;
- the same cycle, reversed in time from round 300;
- a copy of the first port;
- a level that starts a seven-word cycle at round 400;
- a level.

No port can use a unit in the first 48 rounds, so 96 units go unused. All four policies maintain the same 3,600 observations.

| Policy | Evaluations | Unused | Misses | Longest wait |
|---|---|---|---|---|
| Persistence | 0 | – | 2,596 | – |
| Equal | 1,104 | 96 | 1,807 | 2 |
| Weighted | 1,104 | 96 | 1,579 | 11 (bound 14) |
| Exhaustive | 3,312 | 0 | 228 | 0 |

Under the weighted policy, the port that starts changing receives only turn units before its change: 29 in 352 rounds, counted by a run that stops at round 400. In the 200 rounds after the change it receives 73, although no round is told where the change is. The copy is granted exactly as often as its original, 240 times. The level is granted 46 times, the floor alone, and each of those forecasts equals persistence. With every port granted every round, the time reversal costs 4 misses more than the unreversed copy. Exhaustive misses fall only in the first 48 rounds and while the contest settles on each new cycle.

**Measured, office.** Use the four raw sensor columns of the [UCI Occupancy recording](../../docs/research/occupancy.md) (CC BY 4.0), with `office` from [the port comparison](ports.md#what-does-another-port-add). Readings are in thousandths, so each port is in its own counts. Read the two files separately: no word, weight or credit crosses the break.

```sh
cat "$office/datatraining.txt" "$office/datatest2.txt" | cargo test --release --locked --offline -p morph-viz --lib attention_office -- --ignored --nocapture
```

| Policy | Budget | First file: evaluations | Misses | Later file: evaluations | Misses |
|---|---|---|---|---|---|
| Persistence | 0 | 0 | 17,468 | 0 | 21,964 |
| Equal | 1 | 8,095 | 17,545 | 9,704 | 22,108 |
| Weighted | 1 | 8,095 | 17,547 | 9,704 | 22,053 |
| Equal | 2 | 16,190 | 17,649 | 19,408 | 22,228 |
| Weighted | 2 | 16,190 | 17,676 | 19,408 | 22,179 |
| Exhaustive | 4 | 32,380 | 17,873 | 38,816 | 22,493 |

The first file holds 32,572 observations under every policy and the later one 39,008. On these minutes the 48-word contest has more absolute error than persistence on every port. It also has more misses on every port except CO2 in the first file, 7,777 against 7,783. So spending more units adds misses, and exhaustive adds the most. Weighting moves the spend toward CO2, which persistence misses on 7,783 of 8,142 minutes: at budget 1 it gets 3,440 of 8,095 units. Light, quiet at night, gets 1,018. The longest weighted wait is 15 rounds at budget 1 and 7 at budget 2, within bounds of 20 and 10.

The weight measures change, not what an expensive forecast would save. A port whose changes no forecast can follow still draws units. [One extra read](ports.md#which-port-gets-one-extra-read) weighs ports by settled savings instead. Evaluations count forecasts, not elapsed time.

## What if only the history size is known?

This is a library comparison, not a viewer setting. `experimental::stream::Growing::new(n)` tries the shortest exact law on the retained counts, reserving the last to check the fit. Order $d$ therefore needs $2d+1$ counts. After success retain at most $2d+3$ for a possible step up. Continue the tested seed, not the noisy readings. The largest absolute error of the last $d$ forecasts sets the **next** allowance. The first $d$ scores calibrate it, then exceeding it ends the run. This measures joint prediction error, not a noise bound on each part.

`cargo test --features experimental --lib stream::growing` checks a nine-tick cycle after 19 counts, where the fixed reader at order eight stays silent. A two-tick alternation keeps seven counts even with room for 48. After a clean start, offsets 3, −1, −3, 2 repeat. The first 3 exceeds the previous zero allowance. Only later predictions get three counts. A short accidental fit can delay recovery.

**Measured.** Use the [same files and pipes](ports.md#what-does-another-port-add) with `growing_rennes` and `growing_office` in place of `anonymous_rennes` and `anonymous_office`. Compare 17 slots (16 for fitting plus one check) with `Reader::new(8, 0)`. No per-channel settings. Start each file fresh, multiplying office readings by 1,000 before rounding. First and later have 8,143 and 9,752 ticks. Count only forecasts with a receipt. Exact hits are included in hits within the earlier allowance.

| Office | Growing exact / within / issued | Fixed exact / issued | Highest order held | Largest allowance |
|---|---:|---:|---:|---:|
| First temperature | 1329 / 1425 / 1621 | 1220 / 1388 | 8 | 100 |
| First humidity | 520 / 643 / 752 | 492 / 581 | 8 | 200 |
| First light | 5287 / 5291 / 5325 | 5259 / 5290 | 5 | 12000 |
| Later temperature | 1712 / 1795 / 2033 | 1562 / 1763 | 8 | 4400 |
| Later humidity | 278 / 283 / 359 | 282 / 366 | 7 | 4310 |
| Later light | 6184 / 6185 / 6233 | 6168 / 6211 | 1 | 10500 |

Neither reader issued on either CO₂ series or any of the three 5,000-count Rennes channels. More forecasts need not mean more accurate predictions. Later humidity even lost four exact hits. A large change during calibration can widen the allowance.
