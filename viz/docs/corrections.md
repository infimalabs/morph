# How much of a correction to use?

[Anonymous port replays](ports.md) · [Switching fees](fees.md)

The [residual replay](ports.md#can-another-port-correct-the-local-forecast) prints three weights for the same external advice. Run `residual_ports`, `residual_rennes` and `residual_office` as there. This comparison charges absolute error, **no switch fee**. The four proposals stay fixed. Hard takes the full external correction only if it won outright on both earlier partitions. The graded rules can use even a rejected correction, but see only settled errors.

The two recorded runs check the parsed sensor values before fitting. They compare the six costs in the [constant-fraction](#does-timing-beat-a-constant-fraction) and [ladder](#can-the-window-choose-itself) tables and both [outer windows](#did-switching-windows-pay) at the precision shown, and check that both delayed fractions still save error on Rennes 1 and CO₂. Round once from the accumulated cost, not from a rounded display.

Before each forecast, compare total absolute error over each available suffix of 1, 2, 3, 4, 5, 7, 9, 12, 16, 21, 28, 37 and 49 receipts. These are the distinct plastic lengths from $(x,y,z)=(1,1,1)$, advancing to $(y,z,x+y)$ within the same 60-receipt budget. The printed masks add 1 for the uncorrected forecast, 2 for mean error, 4 for another own reading and 8 for the external port, including every tied winner. Each length splits twelve units equally among winners. Mask 9 gives the external port six. Nested lengths reuse observations; they are not independent votes.

**Average** applies the external fraction of all units. **Zone** applies zero up to $1-ρ^{-2}$, the same fraction in the middle and the full correction above $ρ^{-1}$, using the plastic turn's integer ranks. Both start at zero, also after a gap and eight fresh rows. Neither changes the proposals being scored.

**Amount** compares the external correction only with leaving the forecast alone. On each of those same lengths, total the absolute error saved on wins ($G$) and added on misses ($L$). Average $G/(G+L)$ across lengths with a nonzero denominator. With no such length, including after a gap, leave the forecast alone. A common change of units cancels. Charge the issued value, not a fraction of each proposal's error: a quarter of the way from 4 to 8 predicts 5 exactly, even though the weighted errors on 5 average 1.5.

Four wins of one followed by a loss of 100 give Amount less than .02 on the next forecast. Exchange the sizes but keep the same win signs and the weight exceeds .79. Average also notices the sizes because it ranks cumulative losses. Its weights here are zero and .8.

**Measured.** Total absolute error on identical receipts. Last column gives mean applied fractions for Average, Zone and Amount.

| Target | Uncorrected | Hard | Average | Zone | Amount | Fractions |
|---|---:|---:|---:|---:|---:|---:|
| Hidden change | 248 | 128 | 16.87 | 12.08 | 16.92 | .657 / .650 / .657 |
| Rennes 1 | 1,545,635 | 1,545,635 | 1,541,997 | 1,543,895 | 1,544,745 | .216 / .116 / .481 |
| Rennes 2 | 1,566,395 | 1,560,699 | 1,566,136 | 1,568,580 | 1,563,074 | .355 / .285 / .513 |
| Rennes 3 | 1,761,597 | 1,761,597 | 1,772,214 | 1,778,422 | 1,759,737 | .342 / .264 / .484 |
| Temperature | 175.84 | 175.84 | 176.16 | 175.87 | 178.76 | .020 / .002 / .192 |
| Humidity | 741.94 | 741.94 | 745.30 | 743.73 | 750.00 | .147 / .092 / .315 |
| Light | 36,655.97 | 36,655.97 | 37,008.14 | 36,843.24 | 37,490.92 | .067 / .046 / .113 |
| CO₂ | 55,920.72 | 55,920.72 | 55,921.85 | 55,921.97 | 55,921.65 | .411 / .346 / .484 |

Two alternating levels take signed steps announced one tick ahead. At test row 128 (from zero) the levels stop taking the steps; at 256 they resume. The other port keeps sending throughout. Zone first backs off at 130 and starts returning at 260. Of 376 scored rows it uses zero on 127, a fraction on 11 and full correction on 238. Changing everything from 128 on preserves forecasts through 128.

All three graded choices beat Hard on the hidden change and Rennes 1. Only Amount beats Hard on Rennes 3, even though the full external correction there costs [1,784,319](ports.md#can-another-port-correct-the-local-forecast), worse than leaving it out. None beats Hard on Rennes 2 or any office target. All methods made 2,492 forecasts per Rennes target and 9,744 per office target.

## Does timing beat a constant fraction?

The same replay issues three more forecasts: half the external adjustment, a fraction chosen once on the earlier check partition, and **Rolling**, the same fit redone before every forecast on the last 60 complete receipts. For comparison only, **Hindsight** finds the best single fraction on the later receipts after the replay ends.

**Proved.** Let $d$ be the signed adjustment and $r$ the actual reading minus the base forecast. The error at fraction $w$ is $|r-wd|$. For $d=0$ it is constant. Otherwise it is $|d|$ times the distance to $r/d$. Moving right decreases total error until at least half the weight lies at or to the left. The first such breakpoint minimizes error. Clip it to $[0,1]$ and use zero if every adjustment vanishes. Negative adjustments need no separate rule.

**Measured.** Same absolute errors and coverage as above. Parentheses give the chosen fraction, or Rolling's mean.

| Target | Half | Frozen on check | Hindsight | Amount | Rolling |
|---|---:|---:|---:|---:|---:|
| Hidden change | 188 | 128 (1) | 128 (1) | 16.92 | 62 (.654) |
| Rennes 1 | 1,536,877 | 1,538,844 (.2232) | 1,536,620 (.4289) | 1,544,745 | **1,535,167** (.415) |
| Rennes 2 | 1,560,675 | 1,560,364 (.5661) | 1,560,135 (.6934) | 1,563,074 | 1,563,435 (.615) |
| Rennes 3 | 1,753,459 | 1,761,597 (0) | 1,752,379 (.4054) | 1,759,737 | 1,763,094 (.422) |
| Temperature | 184.41 | 175.84 (0) | 175.84 (0) | 178.76 | 175.84 (.000) |
| Humidity | 758.19 | 741.94 (0) | 741.94 (0) | 750.00 | 743.19 (.071) |
| Light | 48,175.62 | 36,655.97 (0) | 36,655.97 (0) | 37,490.92 | 36,704.93 (.042) |
| CO₂ | 55,922.92 | 55,920.72 (0) | 55,920.72 (0) | 55,921.65 | **55,918.18** (.383) |

Half beats Hard and all three graded rules on all three Rennes targets. Amount's gain over both endpoints on Rennes 3 therefore does not show an advantage from timing. Half loses on every office target. There the check partition and the later readings agree on no correction.

On the hidden change, Amount beats **every** constant fraction. A second control proposes adding four to the last reading. When the true steps are +4, −4 and +4 for 128 ticks each, Amount costs 579.69 against a best constant cost of 1,024. When every step is +1, both endpoints miss and Amount costs 384. The quarter correction learned on an earlier step of +1 predicts all 384 readings exactly.

## Can the fraction be refitted as it goes?

**Rolling** applies the proof above to the last 60 complete receipts, the graded rules' ceiling. It starts at zero and empties its window at a gap. Each forecast uses only settled receipts, so neither a changed future nor a lost reading alters an earlier one; `residual_ports_refit` replays both.

**Measured, synthetic.** The same proposal of four per tick:

- **Steps of +1.** Rolling misses only its first forecast, costing 1. Frozen costs nothing and Amount 384.
- **Steps of +1, then +1.5 from tick 192.** Leaving the forecast alone still wins every receipt, so Amount stays at zero. Only the interior optimum moves, from 1/4 to 3/8. Rolling moves on the 31st new receipt, once new receipts carry more than half of the window's adjustment; here all adjustments are equal. It costs 16.5. Frozen and the best constant cost 96, Half 288 and Amount 480.
- **Steps of ±4.** Rolling costs 760, between Amount's 579.69 and the best constant's 1,024.
- **One proposal of 400 at a step of one.** It outweighs the window's other 59 proposals together (236) and holds Rolling at 1/400 for exactly the 60 receipts it stays. A zero proposal costs the same at every fraction and casts no vote, yet occupies a slot. While any vote remains, the fraction stands. Sixty zeros in a row return it to zero, costing one more miss when proposals resume. With both on the +1 steps, Rolling costs 220.4, Frozen 159, Amount 384 and Half 582.

**Measured, recorded.** Among the methods above, Rolling costs least on Rennes 1 and CO₂, below even the best constant in hindsight. On CO₂ it alone beats leaving the forecast unchanged. It loses to Frozen on Rennes 2, to leaving the forecast alone on Rennes 3, humidity and light, and to all three graded rules on the hidden change. A recent window follows a moving optimum, and noise too.

## Can the window choose itself?

**Ladder** keeps three Rolling fits on the last 15, 60 and 240 complete receipts, all fed the same settled receipts. Before each forecast it issues the fraction of the tier whose own forecasts have cost least since the last gap, the shortest on ties. The choice has no window or constant of its own. A gap empties every tier and forgets every cost. `residual_ports_ladder` checks that forecasts after a gap match a replay starting there. `residual_ports_refit` checks that a changed future or a lost reading alters no earlier forecast.

**Measured.** Same absolute errors and coverage as above. Parentheses count how often the 15-, 60- and 240-receipt tiers were chosen. Bold beats both Frozen and Rolling.

| Target | Frozen on check | Rolling | Ladder (15 / 60 / 240) |
|---|---:|---:|---:|
| Hidden change | 128 | 62 | **17** (376 / 0 / 0) |
| Rennes 1 | 1,538,844 | 1,535,167 | **1,533,362** (24 / 138 / 2,330) |
| Rennes 2 | 1,560,364 | 1,563,435 | 1,566,533 (322 / 1,550 / 620) |
| Rennes 3 | 1,761,597 | 1,763,094 | **1,757,664** (120 / 35 / 2,337) |
| Temperature | 175.84 | 175.84 | 175.84 (1,330 / 8,414 / 0) |
| Humidity | 741.94 | 743.19 | 742.47 (55 / 612 / 9,077) |
| Light | 36,655.97 | 36,704.93 | 36,698.05 (1,083 / 34 / 8,627) |
| CO₂ | 55,920.72 | 55,918.18 | 55,918.70 (701 / 8,507 / 536) |

On temperature the ladder costs .003 more than both, below the printed precision. It loses to Frozen on Rennes 2, humidity and light, and to Rolling on Rennes 2 and CO₂. On Rennes 1 and 3 it mostly follows the 240-receipt tier, not the freshest. It beats the best constant in hindsight on Rennes 1, not on Rennes 3, where Half still costs less.

**Measured, synthetic.** The controls above:

- **Steps of +1.** The ladder costs 1, like Rolling. Frozen costs 0.
- **Steps of +1, then +1.5.** It stays on the 15-receipt tier, which moves on the 8th new receipt: one initial miss and eight half-unit misses cost 5. Rolling costs 16.5 and Frozen 96.
- **Steps of ±4.** It costs 580, against Rolling's 760, Frozen's 1,408 ($256\cdot3+128\cdot5$), Amount's 579.69 and the best constant's 1,024.
- **One proposal of 400.** It costs 161.98, against Rolling's 220.4 and Frozen's 159.

### Did switching windows pay?

**No on these recordings.** On Rennes 1 and 3 the 240-receipt fit
alone improved on Rolling by 2,372 and 7,095 counts. Choosing live
gave back 568 and 1,665. Each tier still refits its fraction. Only
the window length is fixed.

The `windows` line charges every tier its own issued prediction on
the same scored rows. **Best fixed** chooses one window after the run.
**By segment** adds the best fixed cost in each uninterrupted scored
segment. Neither is a live forecast. Each recording has one scored
segment, so the two agree. Excess is live minus the latter, rounded
after subtraction.

| Target | 15 | 60 | 240 | Best fixed | By segment | Live | Excess |
|---|---:|---:|---:|---:|---:|---:|---:|
| Rennes 1 | 1,550,117 | 1,535,167 | 1,532,795 | 1,532,795 | 1,532,795 | 1,533,362 | 568 |
| Rennes 2 | 1,566,121 | 1,563,435 | 1,563,861 | 1,563,435 | 1,563,435 | 1,566,533 | 3,098 |
| Rennes 3 | 1,772,958 | 1,763,094 | 1,755,999 | 1,755,999 | 1,755,999 | 1,757,664 | 1,665 |
| Temperature | 175.96 | 175.84 | 175.84 | 175.84 | 175.84 | 175.84 | .003 |
| Humidity | 743.88 | 743.19 | 742.42 | 742.42 | 742.42 | 742.47 | .05 |
| Light | 36,866.61 | 36,704.93 | 36,671.54 | 36,671.54 | 36,671.54 | 36,698.05 | 26.52 |
| CO₂ | 55,921.40 | 55,918.18 | 55,919.51 | 55,918.18 | 55,918.18 | 55,918.70 | .52 |

**Where the excess comes from.** Let $C_t(i)$ be tier $i$'s cumulative
cost after receipt $t$ in one segment and $m_t$ the minimum. The
preselected leader $i_t$ had cost $m_{t-1}$. Its new loss is therefore
$$C_t(i_t)-m_{t-1}=(m_t-m_{t-1})+(C_t(i_t)-m_t).$$
Costs start at zero after each warmup. Summing the first term gives
the best fixed cost in that segment. The second term is nonnegative:
Ladder pays extra exactly when its pick falls behind on settlement.
There is no switching fee. If scoring started later, the first sum
would instead be the change in minimum from the carried scores, not
the best cost on the scored suffix.

**Tie and gap control.** Propose +1 each time. Eight zero steps then
eight ones cost every tier eight. The short median now predicts +1,
the others zero. Shortest wins the tie before the next step, zero:
the final costs are 9, 8, 8 and live pays 9. After a missing target
and eight new warmup rows repeat with only the last step changed to
+1. Costs restart and finish at 8, 9, 9. Across the 34 scored targets
all fixed windows and live cost 17, but choosing separately in
hindsight costs 16. Replay `residual_ports_ladder` for both controls.

## What does a late fraction cost?

In the same replays, the `timing` line holds both proposals fixed at the forecast tick. Apply the fraction issued **one or 60 complete receipts earlier**, using zero until ready and starting over after a gap. Positive savings mean less total absolute error than Hindsight on the same targets. A lead over Hindsight is not an upper bound on the cost of applying the right fraction late.

On the interior step from +1 to +1.5, a delay of $d$ costs $1+d$ initial misses of one and $31+d$ misses of half a unit after the change. The totals are 16.5, 18 and 106.5 for delays 0, 1 and 60. Waiting a whole window turns the win over the best constant (96) into a loss.

Three **retrospective controls**, not forecasts, use each uninterrupted run separately. Apply its mean fraction throughout, reverse its fractions, or rotate them left by half the run length rounded down. The last two keep every fraction exactly once; only its pairing with the proposal and target changes. They can use future weights. No control feeds the fit.

**Measured.** Both leads over the best constant survive both delays. These are absolute errors on the same 2,492 Rennes and 9,744 office targets as above.

| Target | On time | One late | 60 late | Mean | Reverse | Rotate |
|---|---:|---:|---:|---:|---:|---:|
| Rennes 1 | 1,535,167 | 1,534,952 | 1,532,705 | 1,536,632 | 1,534,551 | 1,551,080 |
| CO₂ | 55,918.18 | 55,919.28 | 55,918.91 | 55,922.39 | 55,924.66 | 55,926.69 |

On Rennes 1, even reversing the fractions costs less than applying them on time. A delay of 60 saves 3,915 counts against the best constant, up from 1,453. On CO₂ the on-time saving of 2.54 falls to 1.43 or 1.81. Neither recording shows that the freshest fraction is necessary. The other five targets show no gain over the best constant at any of these three delays.
