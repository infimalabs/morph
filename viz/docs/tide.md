# Does a near return predict the tide?

[Stream replays](stream.md#does-stream-hear-the-tide) · [Return replays](returns.md)

The record and clock are those of [the tide replay](stream.md#does-stream-hear-the-tide): the 4,344 verified hourly heights at The Battery, January through June 2023, read in millimetres. A missing, out-of-order or flagged hour stops the replay. The tests are in viz/src/scene/stream/tide/returns.rs. Run them from the project root:

```sh
cargo test --locked --offline -p morph-viz --lib tide_returns -- --nocapture
dir=$(cargo run --quiet --locked --offline --example corpus -- path ROOT battery) &&
cargo test --locked --offline -p morph-viz --lib battery_returns -- --ignored --nocapture < "$dir/8518750-2023H1.csv"
```

## Discovery on the first half

Discovery reads the first 2,172 hours only. It tries every delay from 1 to 1,086 hours, so each delay keeps at least 1,086 pairs, half the prefix. A **record** is a delay whose mean squared difference is below that of every shorter delay, as in [the return replays](returns.md). The record delays are then read as a feed by the [second-stage law check](returns.md#do-the-record-delays-obey-a-law) used for tones, which learns from the first ten delays. The delay list is not searched again for returns: the same page proves that such a search finds only lag one.

The last record, the closest return, is frozen as the **frozen return**. The replay also freezes the delay from 2 to 1,086 with the least mean squared difference as the **next-best return**, a near repeat that need not beat lag one. No station speed, date or period enters discovery.

## Prediction on the second half

Every prediction for hour $t$ of the last 2,172 hours uses heights before $t$ only:
- the frozen return $x_{t-L}$;
- the next-best return;
- the last reading;
- repeats at 12 and at 24 hours;
- the [blind chooser](returns.md#does-repeating-the-signed-error-help) of lags 1 to 12. It reads the whole record from the first hour, picks the lag with the least absolute error over its last 60 settled hours, and updates after each height.

`tide_returns_freeze_on_the_prefix` negates every height from hour 2,272 on. Every prediction issued before that hour is unchanged.

**Measured.** The control is five sines at the published amplitudes and speeds of M2, S2, N2, K1 and O1 about 800 mm, rounded to millimetres. The speeds only make the feed. Its records are 1, 12 and 25 hours; three records are too few for the law check. The Battery has a single record, lag one (RMS 250.2 mm over 2,171 pairs), so its frozen return is the last reading. Its next-best return is 25 hours at 257.4 mm.

| Predictor, 2,172 hours | Five sines: exact | Five sines: total mm | Battery: exact | Battery: total mm |
|---|---:|---:|---:|---:|
| Frozen return | 16 | 116,302 | 2 | 466,599 |
| Next-best return | 16 | 116,302 | 10 | **217,432** |
| Blind lags 1–12 | 2 | 348,872 | 4 | 414,589 |
| Last reading | 1 | 481,249 | 2 | 466,599 |
| 12 hours | 3 | 348,987 | 7 | 430,132 |
| 24 hours | 4 | 412,820 | 1 | 422,517 |

**Measured: a negative result for records.** The record search found no tidal delay at The Battery. Over the prefix the mean squared difference at 25 hours is slightly above lag one's, while the mean absolute difference is lower: 192 against 214 mm. On the second half the 25-hour repeat misses by 100 mm per hour on average, under half of persistence's 215. The near repeat was there, but a test on squares ranked it behind the last reading. [Records on absolute differences](returns.md#do-absolute-differences-find-returns-that-squares-miss) of the same prefix list 1, 12 and 25 hours, and freezing 25 gives the 217,432 above.

## Risks

- **Drift against the grid.** Computed from M2's published speed of 28.984 degrees per hour, its period is about 12.42 hours, so no whole number of hours repeats it. Twelve hours lag the semidiurnal tide by about 0.42 h and 24 by 0.84 h; 25 hours lead it by 0.16 h.
- Squares weigh rare large departures, such as storm surges, heavily. A few rough hours in the prefix can hide a delay that is better most of the time. **Measured:** at 25 hours the prefix's mean absolute difference, 192 mm, is nearly twice the second half's 100. At lag one both halves give about 214 mm. Eight slow surges added to the five sines [hide 12 and 25 hours from squares](returns.md#do-absolute-differences-find-returns-that-squares-miss) in the same way.
- One station, one half-year and one split. A frozen lag cannot follow a change of season or the spring–neap cycle. The blind chooser never sees delays past 12 hours.
- Three records on the control and one on The Battery are too few for the law check, so the second stage reports an absence, not a refutation.
