# Stream replays

[Stream controls](views.md#stream) · [Run the viewer](../README.md) · [Return replays](returns.md) · [Tones without a short law](tones.md) · [Signed sweeps](sweeps.md) · [Words without a law](words.md) · [Forecast budgets](attention.md)

These checks compare what can be predicted from a scalar feed with what is visible only when the channels are kept apart. Run the commands from the project root.

## Channel order and interleaving

**Synthetic check.** `cargo test -p morph-viz --lib ordered -- --nocapture` runs three Stream readers on a six-tick wave delayed by 0, 2 and 4 ticks. They learn the same law in either order. Swapping B and C reverses the signed area swept by consecutive $(A-B,B-C)$ readings, invisible on A alone or sampling every third tick. This distinguishes order, not sources. The replay scores forecasts before each receipt through gain, dirt, measured zeros, a missing tick (laws kept, alignment restarted) and return.

**Two rhythms on B.** `cargo test -p morph-viz --lib ordered::dirt -- --nocapture` also runs `experimental::stream::Reader` on B alone (order ceiling 8, error 0). It gets no clock or change markers. The original Stream scores the sum; this reader forecasts its parts. After 48 clean and 48 doubled readings, add `((17t+3) mod 5) − 2` to the original wave for 48 ticks. The old forecast misses once. Sixteen readings fit $x^6+x^4+x^3+x^2+1$. The 17th tests the split. From the 18th, both contributions predict one tick ahead: $x^2-x+1$ gives the wave, $x^4+x^3+x^2+x+1$ the disturbance. All 31 pairs match separately and sum to B.

Shuffle those same 48 offsets. From scratch there is no split. After admission, the first mismatch suspends the parts; five readings starting there rule out both single-part changes. This separates a second recurrence, not random noise.

**Blind interleave.** `cargo test -p morph-viz --lib blind_strides -- --nocapture` compares Stream with strides 1, 2, 3 and 6. Each predicts from its last 20 words on the due strand (order at most eight). Take the smallest stride tied for most hits minus misses over the previous 60 receipts, withholding below 45. On three interleaved nine-tick waves stride 3 earns forecasts where stride 1 cannot. A single wave and a balanced sum (silence) need no split. This chooses a predictor, not a wire count. The replay reports hits, misses and withheld forecasts through dirt, a stuck channel, repair and a lost word.

[What if only one strand breaks?](ports.md#when-one-strand-breaks)

**Measured, Rennes.** Use the [recording and offline verification](../../README.md#recorded-inputs) of Pierre Haessig's transformer voltages (CC BY 4.0). With `dir` from that recipe:

```sh
cargo test --locked --offline -p morph-viz --lib rennes_blind_interleave -- --ignored --nocapture < "$dir/Grid_volt_3ph_2025-10-08.csv"
```

Keep all five decimal places (100,000 counts per volt). At each of 5,000 ticks, 10 µs apart, send V1, V2, V3 as consecutive words. Compare fresh runs on the sum alone and on a new shuffle of the three columns at each tick, preserving every sum. Only the scorer knows the boundaries. The blind choice withholds throughout on **all three** feeds. The replay also counts exact hits and misses when silence repeats the previous scalar, leaving the first word unpredicted. This failure to find a short exact law in 50 ms does not rule out phase order or measure drift.

[Which lag minimizes the next error on these same readings?](returns.md#which-lag-predicts-the-next-reading)

[Which way does the feed turn, and does the sign of a sweep predict?](sweeps.md) · [When does the sweep change sign?](returns.md#when-does-the-sweep-change-sign) · [Which signs survive rounding?](contrast.md#which-signs-survive-rounding)

## When can a disturbance help Stream recover?

**Synthetic check.** Run `cargo test -p morph-viz --lib sampled_recovery -- --nocapture` at 12 frames per cycle and amplitude 10. Number samples from zero: 48–59 are the intervention, 60 onwards the same 1,200 clean words in each comparison. A wrong point forecast restarts the reader. Only **step up** or **neither** asks it to learn, not a miss itself or several fitting laws.

- A, allowance 2: at 48 the clean reader predicts 5 for the next 6. Repeated restarts leave the original three laws and **0** tail hits. Ten-count noise instead gives **neither** at 48. At 77, **neither** lets it learn $x^6+1$ and predict −2, the first of **1,182** consecutive hits. Zeroing A instead gives several fits at 51 and no recovery.
- Half A in the sum, allowance 1: the clean reader predicts −3 correctly at 48, then −2 for the next −5. Only **100** isolated tail hits. Noise gives **neither** at 48. Zeroing A instead predicts −4 for −6, restarts at 49 and reaches **neither** at 51. Both learn $x^4-x^2+1$ at 75 and predict −4, the first of **1,184** consecutive hits.

The order-eight fit on the newest 20 words drops two or four leading zero coefficients, excusing the last two or four disturbed words. The disturbance changed **when Stream tried to learn**, not what the clean signal contained. With no allowance, both clean feeds learn those same laws at sample 19 and hit all **1,200** tail words.

[Locating damage by reading backwards](tones.md#can-a-backward-reading-place-the-damage) · [Order with synchronized frames](tones.md#how-much-does-a-synchronized-frame-save)

## Does Stream hear the tide?

Use NOAA/NOS CO-OPS station 8518750, The Battery, New York. [Verified hourly heights](https://api.tidesandcurrents.noaa.gov/api/prod/) from January through June 2023, GMT, metres relative to mean lower low water. [Public domain](https://www.tidesandcurrents.noaa.gov/disclaimers.html); the analysis is not an official NOAA product. Choose `ROOT` outside the checkout. Only `sync` downloads. A revised CSV fails the size or digest check.

```sh
cargo run --locked --offline --example corpus -- sync ROOT battery
dir=$(cargo run --quiet --locked --offline --example corpus -- path ROOT battery) &&
cargo test --locked --offline -p morph-viz --lib battery_tide -- --ignored --nocapture < "$dir/8518750-2023H1.csv"
```

**Measured.** Stream received 4,344 consecutive millimetre counts, without dates or frequencies. The replay refuses missing, out-of-order or [flagged](https://api.tidesandcurrents.noaa.gov/api/prod/responseHelp.html) hours. With default laws and learning, **no new law, no forecast issued or kept**. None of the station's 34 nonzero [published constituents](https://api.tidesandcurrents.noaa.gov/mdapi/prod/webapi/stations/8518750/harcon.json?units=metric) was recovered. The quarter turn is already a candidate at the speed of S6; that is not detection.

As a check **after** reading, subtract the mean and take twice the magnitude of the average against a unit turn at each listed speed. In mm, station amplitude → measured projection: M2 671→646, S2 128→129, N2 156→112, K1 103→109, O1 51→59. The signal has power at these speeds despite the abstentions. These separate projections share a finite window, not NOAA's multi-year fit. They cannot identify which constituents produced the observations or show that Stream found any.

[Near returns](tide.md) find a 25-hour repeat that predicts the second half better than persistence, though records rank it behind lag one.

## When may a job inform the next forecast?

Only after it ends. At each start, feed durations in finish order, excluding even a finish at that instant. In the [synthetic replay](../src/scene/stream/jobs.rs), delaying a job and changing its verdict leaves forecasts through its original finish unchanged.

Alternate 3 and 5 seconds and withhold one verdict. Stream drops its forecast, not the learned law: three fresh durations suffice to resume. Repeating the last duration predicts through the gap but misses 38 of 39 scored jobs. Run `cargo test --locked --offline -p morph-viz --lib scene::stream::jobs`.

## Can Stream predict its own misses?

**Measured.** Give each new level seven ticks. Stream misses the change, withholds twice, then hits four times. A second Stream learns this rhythm without seeing a level or its duration. It calls all 168 changes of outcome on the second half. Shuffle those same receipts and it calls none.

Both readers start with the constant and quarter turn and can learn. Before each word arrives the second forecasts the first reader's outcome: 0 withheld, 1 missed, 2 hit. Only that outcome goes up, nothing goes back. A gap restarts both readers and both comparisons. Score the second half without resetting. Compare repeating the last outcome and taking the most frequent so far, smaller code on ties.

| Feed | Ticks / outcome changes | Law changes, including silence | Second right/wrong/withheld | On changes | Last right, all/changes | Most frequent right, all/changes |
|---|---:|---:|---:|---:|---:|---:|
| Seven ticks per level | 392 / 168 | 112 | 392/0/0 | 168/0/0 | 224/0 | 224/56 |
| Same second half shuffled | 392 / 216 | 155 | 0/2/390 | 0/1/215 | 176/0 | 224/92 |
| Six-tick turn and noise, 48 ticks each in turn | 576 / 18 | 12 | 576/0/0 | 18/0/0 | 558/0 | 330/6 |
| Noise alone | 576 / 0 | 0 | 0/0/576 | — | 576/0 | 576/0 |
| Rennes V1 | 2500 / 0 | 0 | 0/0/2500 | — | 2500/0 | 2500/0 |

On the last two feeds every receipt is zero. Several laws fit, so the second reader withholds. A repeat in predictability need not identify a physical cause. With `dir` from the Rennes recipe above:

```sh
cargo test --locked --offline -p morph-viz --lib strides::receipts -- --include-ignored --nocapture < "$dir/Grid_volt_3ph_2025-10-08.csv"
```

**What is a warning worth?** The same replay suppresses a pending forecast when the upper reader predicts 1. Both readers still see every result. Charge one per forwarded miss or suppressed hit. Silence is free. Settle is the first saved miss after the last wrong action in that row, counting from zero. A dash means none.

| Second half | Silent | Saved/misses | False/hits | Costs all/none/warnings | Settle |
|---|---:|---:|---:|---:|---:|
| Seven | 112 | 56/56 | 0/224 | 56/224/0 | 0 |
| First step one tick late, then on time | 112 | 52/56 | 1/224 | 56/224/5 | 28 |
| Seven before change | 36 | 18/18 | 0/72 | 18/72/0 | 0 |
| Nine | 28 | 1/14 | 14/84 | 14/84/27 | — |
| Seven again | 36 | 17/18 | 0/72 | 18/72/1 | 7 |
| Turn and noise | 330 | 6/6 | 0/240 | 6/240/0 | 48 |

The late step turns the same warning from a saved miss into a lost hit. The three change rows run together without a marker after 378 warmup ticks at seven. At nine, warnings cost 13 more than forwarding all.

**When to stop acting.** Forward on ties. Suppress only if that saved more than it cost on the last two actionable warnings, counting even those ignored. At seven, nine and seven again this saves 18, 1 and 15 misses and costs 0, 1 and 0 hits. Authority lapses from offset 8 at nine and returns from offset 15 back at seven. Total cost falls from 28 to 17. But one late step also withdraws authority, from offset 1 until 36, losing two useful warnings and raising cost from 5 to 7.

## Can signed errors repair the forecast?

**Measured:** `cargo test -p morph-viz --lib signed_errors -- --nocapture`. Infer $x^2-x+1$ on 20 clean counts of A (six ticks, amplitude 100). From tick 20 add repeating 2,1,0,−1,−2. Run `rank::Reader` with Slide, allowance 2. Add Stream's correction if issued, then score and feed it actual minus base. Errors 3,−3,1,0,−1 teach $x^4+x^3+x^2+x+1$ without phase labels.

Ticks 60–119: hits/misses/withheld and total absolute error on issued words.

| Offset | Base | Corrected | Error |
|---|---|---|---|
| Repeats | 12/48/0 | 60/0/0 | 96→0 |
| Never added | 60/0/0 | 60/0/0 | 0→0 |
| Removed at 60 | 58/2/0 | 58/2/0 | 3→4 |
| Shuffled from 60 | 9/51/0 | 10/50/0 | 122→118 |
| Tick 90 missing | 11/45/3 | 40/16/3 | 89→32 |

A gap clears both windows. Without a base forecast the error stream breaks. Corrections resume at 114, after three words and 20 errors.
