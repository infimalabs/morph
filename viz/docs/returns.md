# Return replays

[Stream replays](stream.md) · [The proofs](../../docs/research/phase/two-tones.md)

These replays read when a whole-number feed nearly repeats, from its samples alone. Run the commands from the project root.

## Do two tones return more slowly than one?

[Proved on the research page](../../docs/research/phase/two-tones.md): over delays up to $Q$, one tone's best return is at most a constant over $Q$. Plastic's two tones have matching upper and lower rates of $1/\sqrt Q$. **Measured** by `cargo test --release -p morph-viz --lib two_tones_return_slower_than_one -- --ignored --nocapture`. Each control is 8,192 rounded samples, amplitudes 1,000 and 700. The replay is given no rate, period or tone count. It prints every record delay up to 4,096 (a return closer than every shorter delay's, over all pairs) and the slope of log distance against log delay. The slope uses records at least twice the least one, and needs four of them. A slope to −.75 answers one rotation, to −.4 two. Without a slope, four records near the least means **cleaner**, otherwise **longer**.

| Control | Answer | Slope | Records used / all |
|---|---|---:|---:|
| One tone at $(\sqrt5-1)/4$ | one | −1.019 | 5 / 6 |
| Same, harmonics 2 and 3 | one | −.988 | 5 / 6 |
| Plastic's two turns | two | −.446 | 10 / 12 |
| Plastic's rounder pair | two | −.441 | 13 / 16 |
| One tone, noise ±1 / ±10 / ±100 | one / one / cleaner | −1.014 / −1.007 / — | 5, 4, 2 of 6, 6, 7 |
| Two tones, noise ±1 / ±10 / ±100 | two / two / two | −.446 / −.446 / −.416 | 10, 10, 7 of 12 |
| One tone whose turn rises steadily by a thousandth over the record | longer | — | 2 / 4 |

The rate separates one tone from two through noise ±10. At ±100 one tone's records reach the dirt by delay 55, and two tones' slope nears the −.4 cut. The drifting tone is answered wrongly: its returns stop at 42 because the rate moved, which the reading cannot tell from a short record. Every reading is the same backwards.

**Three wires**, `cargo test --release -p morph-viz --lib three_wires_of_one_tone -- --ignored --nocapture`. $A$, $B$, $C$ are a third of a turn apart. Each wire reads as one rotation, and the replay names $B$ as running 329 ticks ahead of $A$ and $C$ 658 ahead. Read backwards, $A$ runs 329 ticks ahead of $B$. When $C$ halves or drops at tick 4,096, $C$ alone answers longer, and $C$'s match to $A$ and to $B$ breaks at tick 4,096. The first quarter fixes the lead and the allowance, twice its largest miss. The break is the first of three present ticks in a row beyond it: a missing tick ends a run, and the last three paired ticks can break.

**Measured, Rennes**, `rennes_returns -- --ignored --nocapture` with the V1–V3 CSV from [the Rennes recipe](stream.md#channel-order-and-interleaving) on stdin, delays up to 2,500: V1, V2 and V3 each have records at 1 and 2,001 only, so each answers **longer**. Two and a half cycles hold one return, and no rate can be read. The wires repeat one another: V3 runs 666 ticks ahead of V1, V1 665 ahead of V2 and V2 670 ahead of V3. They match at 11,358 to 18,156 counts, far from V1's own return of 1,729 at 2,001, and no break is found.

## When does the sweep change sign?

**Measured, Rennes, both directions.** With `dir` from [the Rennes recipe](stream.md#channel-order-and-interleaving) and the [signed sweep](sweeps.md#which-way-does-the-feed-turn):

```sh
cargo test --locked --offline -p morph-viz --lib rennes_reversed_voltages -- --ignored --nocapture < "$dir/Grid_volt_3ph_2025-10-08.csv"
```

At full precision, lags 1 and 500 sweep forwards on all 4,999 and 4,500 pairs. Lag 1,500, about three quarters of a cycle, sweeps backwards on all 3,500: sampling every 1,500th row reverses the apparent direction. Lag 1,000 splits 1,283 backwards to 2,717 forwards. At 2,000, all 3,000 sweep backwards. No ties. The replay checks reversal, exchange and both. Independent readers on V1, V2, V3 and their sum withhold all 5,000 forecasts either way. A sweep tells direction only when the column order is known and the rows are under half a cycle apart; reading backwards needs the finished record.

**Measured return.** Replace `rennes_reversed_voltages` above with `cycle_bracket` and `--ignored` with `--include-ignored`. Sum the sweeps at each lag from one, using integers alone. The first negative sum follows lag 1,000. The first positive after that brackets the return between **2,001 and 2,002 rows**. At 2,001, 106 of 2,999 pairs oppose the negative sum. At 2,002 all 2,998 agree.

**Conditional.** On one uniform forward turn the sign at each lag is that of the sine of lag times angular step. The replay refuses a record too short to hold the return, and signs one forward turn cannot give: a first lag not forwards, or a return not at twice the half-turn. A sign crossing is measured, not one source proved: harmonics and aliasing can mislead. Only with the stated 10 µs per row does the bracket give $100000/2002$ to $100000/2001$ Hz (about 49.950–49.975).

## Which lag predicts the next reading?

**Measured, Rennes.** Run the [blind interleave replay](stream.md#channel-order-and-interleaving). Repeat the word from 1 to 12 places back. Before each receipt choose the lag with least total absolute error on the preceding 60 receipts, taking the shortest on ties. Start after 72 words so every lag and the choice face the same unseen words. The replay prints the loss and selection count for each lag. Totals below are in recorded counts, not volts; lag 1 is persistence.

| Input | Scored | Lag 1 loss | Chosen loss | Lags chosen |
|---|---:|---:|---:|---|
| In order | 14,928 | 35,711,298,153 | 63,384,692 | 3 every time |
| Sum | 4,928 | 4,822,259 | 4,822,259 | 1 every time |
| Shuffled within rows | 14,928 | 31,757,824,266 | 23,237,815,942 | Every lag from 2 to 12 |

No choice tied. Shuffling preserved each sum and erased the stable winning lag, **not** the advantage over persistence. A lag identifies a useful repeat, not a number of sources. Run `cargo test -p morph-viz --lib blind_delays` for five interleaved counters (lag 5), a constant (all tied) and a pulse whose return to zero cannot inform its own forecast.

## Does repeating the signed error help?

**Measured.** Run `cargo test -p morph-viz --lib blind_correction -- --nocapture` for controls. Add `--include-ignored --test-threads=1` after `--` and pipe the [verified Rennes CSV](stream.md#channel-order-and-interleaving) on stdin for the recording. The replay prints both lag histograms and tie counts.

Run the same 1–12 contest twice, always taking the shortest tied lag. After 72 words the first winner starts making predictions. Its signed errors (receipt minus prediction) feed the second contest. Withhold for another 72 errors. A gap starts both waits over. From word 145 compare three predictions on every receipt: the first alone (zero correction), plus the second's predicted error, or plus that error **only if** correction saved absolute loss over the last 60 settled comparisons. Until all 60 exist, or on equal loss, use zero. Keep scoring the unused correction so it can come back.

| Input | Scored | Zero correction | Always correct | Prior savings only | Times used |
|---|---:|---:|---:|---:|---:|
| Rennes in order | 14,856 | 63,071,149 | 9,769,109 | 9,996,554 | 14,796 |
| Row sum | 4,856 | 4,755,584 | 5,990,577 | 4,803,372 | 284 |
| Shuffled within rows | 14,856 | 23,123,237,068 | 35,978,149,470 | 23,129,019,858 | 13 |
| Five rising counters | 156 | 156 | 0 | 60 | 96 |
| Constant | 156 | 0 | 0 | 0 | 0 |
| Seeded walk | 4,856 | 39,148 | 51,583 | 39,246 | 30 |

Losses are sums of absolute errors in counts. On the ordered voltages the first lag is always 3, the second 3, 6, 9 or 12, without ties. This can just extrapolate slope: lag 3 twice predicts $2x_{t-3}-x_{t-6}$. On the counters lag 5 always misses by one; all twelve corrections tie and repeating the last error fixes every miss. No extra source was needed. Recent savings prevent most of the harm on the sum, shuffle and walk, but still lose to zero correction on all three.

## Do the record delays obey a law?

**Measured** by `cargo test --release -p morph-viz --lib record_delays_read_as_a_feed -- --ignored --nocapture`; the Rennes rows come from `rennes_returns` above. Each control's record delays are a feed for `rank::infer` up to order three, learning from the first ten as `Stream` learns from twice its order and four more. A reader holding only that law then forecasts the later delays. Tones are at amplitude $10^6$: at 1,000, golden's return at 2,584 is .77 counts, within the one count rounding can move it.

| Control, samples | Records | Law from the first ten | Later delays forecast |
|---|---|---|---:|
| One tone at $(3-\sqrt5)/2$, 8,192 | 17, Fibonacci to 2,584 | $x^2=x+1$ | 7 of 7 |
| One tone at $\sqrt2-1$, 68,000 | 13, from 1 to 33,461 | $x^2=2x+1$ | 3 of 3 |
| One tone at $\ln2$, 68,000 | 13 | none | — |
| One tone at $3/7$, 8,192 | 4, exact at 7 | too few | — |
| Plastic's two turns, 8,192 | 18 | none | — |
| Seven's two turns, 68,000 | 15 | none | — |
| Rennes V1, V2, V3 | 2 each, 1 and 2,001 | too few | — |

Fitting each whole list with four delays checked finds no law for $\ln2$ through order 4, seven's pair through 5 or plastic's through 7. Every plastic record is on [its list of gaps](../../docs/research/phase/flat/turns.md#which-gaps-a-closest-pair-can-have), but the records skip the gaps 5, 7, 21, 28, 86, 265, 351, 816 and 1,081, so the list's law $z_{k+3}=z_{k+1}+z_k$ is not read back. The reading stops at the second level for the golden and $\sqrt2-1$ tones: each law is irreducible and zero on every window of its delays, so a third level reads only zeros. It stops at the second for $\ln2$ and both pairs, with no law, and at the first for $3/7$ and Rennes.

**Proved: the same search run again on a record list finds only lag one.** Treat a complete, strictly increasing list of $m \ge 2$ delays $d_1 < \dots < d_m$ as a feed and search it for near returns as above. The only record is lag one, whatever law the list obeys. Write $g_j = d_{j+1} - d_j > 0$ for the gaps. For $2 \le q \le m-1$, a $q$-step difference is $g_i + \dots + g_{i+q-1}$. Every cross term in its square is positive, so its square is more than $g_i^2 + \dots + g_{i+q-1}^2$. Each gap lies in at least one of the $m-q$ windows, so the squared $q$-step differences sum to more than the $m-1$ squared gaps. Dividing by fewer pairs, $m-q < m-1$, keeps the mean strictly above lag one's. Lags of $m$ or more have no pair. A single delay has no pair and so no record. A list that is not increasing can return later, and a law's residual over the list (the third level above) is a separate test that this result does not touch. The default test `a_second_return_search_on_record_delays_has_only_lag_one` runs `records` on the Fibonacci, Pell and plastic lists and on 50 seeded increasing lists of 2 to 41 delays, and checks the single delay and a non-increasing list with a record at lag two.

## Do absolute differences find returns that squares miss?

**Measured.** The default test `absolute_differences_find_the_day_repeat_that_surges_hide` runs the tide controls. `tone_returns_under_three_measures -- --ignored --nocapture` runs the tones. `battery_under_three_measures` and `rennes_under_three_measures` take the [tide](tide.md) and [Rennes](stream.md#channel-order-and-interleaving) CSVs on stdin, one test per run. Each feed is split in half. On the first half only, records are listed up to a quarter of the feed under three measures: mean squared difference (the records above), mean absolute difference, and mean absolute difference without the largest tenth of the pairs (**trimmed**). Each list's last record is frozen. On the second half, exact hits and total absolute error are counted for each frozen delay, persistence and the blind chooser of lags 1 to 12 from [above](#which-lag-predicts-the-next-reading).

| Feed, held-out samples | Records: squared / absolute and trimmed | Frozen squared | Frozen absolute and trimmed | Persistence | Blind 1–12 |
|---|---|---:|---:|---:|---:|
| Five sines, 2,172 | 1, 12, 25 / same | 16, 116,302 | 16, 116,302 | 1, 481,249 | 2, 348,872 |
| Five sines and surges, 2,172 | 1 / 1, 12, 25 | 1, 481,851 | 16, **293,974** | 1, 481,851 | 1, 384,656 |
| The Battery, 2,172 | 1 / 1, 12, 25 | 2, 466,599 | 10, **217,432** | 2, 466,599 | 4, 414,589 |
| Rennes V1, 2,500 | 1 / 1 | 1, 10,594,407 | the same | the same | 1, 10,594,962 |

The five sines are [the tide control](tide.md#prediction-on-the-second-half). The surges add eight 48-hour raised cosines of 1,200 mm, four in each half. They are slow beside the tide, so lag one barely moves (RMS 251.8 mm). On the surged prefix the 25-hour mean absolute difference is 137.2 mm against lag one's 220.9; trimmed, it is 56.6 against 198.8. The Battery gives 192.1 against 214.8, and trimmed 148.5 against 188.2. On both feeds where the lists differ, the absolute and trimmed lists agree, and their frozen 25 hours beat persistence and the blind chooser. Rennes V2 and V3 behave as V1. Rennes's return at 2,001 rows lies beyond the 1,250 a half prefix reaches.

The lists agree exactly on the tone controls: one tone, its harmonics, plastic's two turns, and one or two tones with noise of ±10 or ±100. They freeze 987, 987, 1,897, 987, 1,897, 233 and 1,897, and on every control the frozen delay beats persistence and the chooser. With one tone and no noise it gets 954 exact and 3,702 total against 0 and 4,303,611 for persistence. The second-stage law check reads the same lists there, so it gives the same answers. The bounded noise here has no rare large departures for squares to weigh.

**Inferred.** Squares hide a repeat when slow, rare departures, such as surges, inflate its pairs. The proofs on this page and in [the two-tone note](../../docs/research/phase/two-tones.md) concern mean squared difference only.

## Can short leads predict a longer return?

**Rennes.** Fit on rows 1–2,500. For each directed wire pair minimize squared error on the first 1,250 pairs over shifts 0–1,250. Choose the cheaper cycle direction by total error. Withhold on missing training data, tied direction or winning edge, or zero lag sum.

V1→V2→V3→V1 gives **665 + 670 + 666 = 2,001 rows** without a sample rate. Direct search (budget 3,750, feasible lags 1–2,499) agrees on just 499 pairs per wire. Linking buys support, **not lower loss**: $6\times1,251$ shifts versus $3\times2,499$. Restricting those direct scores to 1–1,250 picks persistence. Harmonics can tie; no physical period is proved.

**Earlier fit.** Freeze at 1,666 rows. With 833 pairs and shifts through 833, the links are unchanged. Direct through 1,665 picks persistence on all wires. The return still needs row 2,002 to start.

**Deadline.** On every target $t=2501,\ldots,5000$ compare the earlier fit's $x_{t-2001}$ with the local line $x_{t-h}+h(x_{t-h}-x_{t-h-1})$. Both use actuals available at issue: even at lead 835, $2501-835=1666$. Total absolute errors in counts (hits in parentheses):

| Wire | Persistence | Return | Line at 1 | Last line win: lead / line loss | First return win: lead / line loss |
|---|---:|---:|---:|---:|---:|
| V1 | 10,594,407 (1) | 3,450,356 (0) | 1,586,791 | 2 / 2,640,425 | 3 / 3,788,215 |
| V2 | 9,691,084 (1) | 3,924,832 (0) | 1,599,775 | 3 / 3,847,411 | 4 / 4,974,977 |
| V3 | 11,405,622 (0) | 4,263,091 (0) | 1,825,156 | 2 / 3,071,532 | 3 / 4,366,802 |

No ties or reversals over leads 1–835. At 30 µs the line still wins V2; from 40 µs through 8.35 ms the return wins all three. Reusing one recording describes these crossings, not an independent test of a deadline chosen here.

Run `cargo test --locked --offline -p morph-viz --lib returns::linked -- --include-ignored --nocapture` with the [verified CSV](stream.md#channel-order-and-interleaving) on stdin. Controls reverse a known shift, permute each row without changing its sum, remove samples and replace the future.
