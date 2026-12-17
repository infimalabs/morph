# How much past does the next move need?

**A longer memory cannot recover a missing reading.** The pairs of half-minute demands `(4,4)` and `(2,6)` both report eight jobs per minute, indefinitely. A seven-point history makes them no more distinguishable than a three-point history. Reading halfway through distinguishes them immediately; whether to *act* on the difference is a separate question.

The comparison includes the [prepared Google trace](replay.md#the-data).

```sh
cargo run --offline --release --example response
```

## Count observations separately from predictions

Yesterday, today and a prediction for tomorrow span two intervals, but only the first two are observations. Three actual samples give one second difference (a **bend**); four give a third difference (here called a **cliff**). A jump can already be visible with two samples. Four are needed to *measure that third difference*, not to notice every jump. For example, `0,0,1` has bend one. Appending `2` or `3` gives third difference −1 or 0. Neither future is known from the shared prefix.

The command scores 3, 4, 5 and 7 completed minute observations. Each arm projects a straight line from the equally spaced samples, using both their mean and their slope. These are fixed linear weights for each length, not parameters trained on the week. The resulting forecasts target the centres of the next two half-minutes. The midpoint variant uses the same three observations for its initial predictions, then adds the first half's observed forecast error to the second prediction. No arm reads the second half before its second command. At the full minute the completed total enters the history. Last-value and two-point straight-line arms provide simple controls.

**Budget and bill.** All policies start at a flat history and size 8 in doubled half-bin units. They get two decision slots a minute and may change size by at most 6 units in a slot. Three, five and seven grades offer different spacing with the same endpoints: `0, ±6`; `0, ±3, ±6`; or `0, ±2, ±4, ±6`. They need not nest: seven grades cannot issue a change of three. Choose the next nonnegative size nearest the forecast, preferring least movement on a tie. Bill = capacity + twice unmet demand + absolute movement; unmet demand expires. Report movement, largest absolute second and third differences of the **issued sizes**, and mean absolute forecast error separately. The work columns count sensor readings, sample contributions to forecasts, and candidate commands scored. They are not elapsed time or equal-priced operations. The hold control spends none of that work.

## What the extra points and grades bought

The six constructed inputs last 32 minutes: constant four jobs each half; a ramp adding one per minute; a step to ten at minute eight; a single such spike; alternating two and six by minute; and alternating them by half-minute. The recorded week contains **only minute totals**. The command keeps each total and tries two allocations consistent with it: split as evenly as possible (odd job late), or put every job in the second half. Neither is observed subminute traffic. In each input the comparison is to the least bill of the same 30 listed sensor/grade combinations, known afterwards, not to a globally optimal action sequence. No caller numbers are set; the stated setup, prices, inputs and grids are experiment choices.

| Five response grades: service bill | 3 points | 4 | 5 | 7 | 3 + midpoint | Hold |
|---|---:|---:|---:|---:|---:|---:|
| Steady | 512 | 512 | 512 | 512 | 512 | 512 |
| Ramp | 2,613 | 2,613 | 2,622 | 2,626 | 2,621 | 4,480 |
| Step | 1,166 | 1,166 | 1,178 | 1,181 | 1,142 | 1,664 |
| Half-minute alternation | 768 | 768 | 768 | 768 | 1,053 | 768 |
| Recorded, balanced halves | 553,742 | 542,517 | 530,427 | 500,300 | 517,692 | **467,020** |
| Same totals, all jobs late | 712,128 | 700,417 | 689,755 | 668,536 | 746,415 | **605,080** |

A short history is enough on the ramp: at seven grades the two-point line ties the lowest bill. On the lasting step, last-value ties for least at every grade count. Seven points smooth the recorded balanced input: at five grades they save 30,127 over five points at the price of 20,160 extra sample contributions. Adding a midpoint to three points saves 36,050 in balanced halves at 10,080 extra reads **and** 10,080 extra contributions; on the equally admissible late halves it **adds** 34,287 before any work charge. Neither beats holding on the week. Without a price for reads and arithmetic, these are break-even comparisons, not compute savings.

The [two-minute replay](../coordination/task-arrivals.md#can-a-real-midpoint-correct-the-next-count) uses observed adjacent minute counts instead of inventing half-minute arrivals. Full correction improved on the uncorrected line in both records, but a line fitted only on earlier minute pairs predicted the next count better. That replay scores forecasts, not the actuator bill above.

Seven points with five grades have the smallest worst bill gap across these eight inputs, **11.25%**, compared with 12.86% at three grades and 13.57% at seven. At seven points, five to seven grades saves 572 on balanced halves but adds 204 when all jobs arrive late; either change costs 40,320 additional candidate scores. That gives a reason to try five on *this* actuator, not a universal rating scale or a proof that seven points are complete. See the command for all intermediate cases, including the largest bend and cliff; [the pool jerk study](unattended.md#does-less-headcount-movement-mean-less-jerk) uses those differences for a different service obligation.

## Does the cubic chain transport only what has settled?

No. The literal golden recurrence predicts the next reading from the last two summed; the plastic recurrence sums the **second and third** most recent. Both use observed inputs at every tick, not their own forecasts fed back recursively. A flat input of 8 therefore predicts 16 in both: these are growth recurrences, not calibrated level predictors. Starting from that baseline, a single input spike of +12 gives forecast excesses `0,12,12,0,0,0` and `0,0,12,12,0,0`. A lasting +12 gives `0,12,24,24,24,24` and `0,0,12,24,24,24`. The cubic chain carries the stray spike in full, one minute later; it did not test whether it was stable. Different weighting or normalization would be a different rule.

## Half a time step is not half a size step

An exact positive half golden step would multiply by $s=\sqrt{\phi}$, so that applying it twice multiplies by $\phi$. It is **not in the [six-part field](six/parts.md)** $E=\mathbb Q(\phi,\rho)$. The two golden roots have product −1 and $[E:\mathbb Q(\phi)]=3$, so $N_{E/\mathbb Q}(\phi)=(-1)^3=-1$. A square in $E$ has a rational-square norm, never −1. Adjoining $s$ therefore doubles the dimension to twelve over the rationals. One exact representation is $A+sB$ with two six-part blocks: a half-step sends it to $\phi B+sA$. Twice gives $\phi A+s\phi B$. It doubles the coefficient slots, not the range of any fixed-width integer. Sampling at a half-minute requires a timely reading; none of that field extension is needed to do it.

If the first half-minute is actually sampled, its count can correct a forecast for the second half. Splitting a known minute total into two predicted counts adds no observation. Reversing which half gets a burst leaves the minute total unchanged.
