# Three-phase contrast replays

[Stream replays](stream.md) · [Anonymous port replays](ports.md)

Run from the project root. For the measured checks set `dir` to the [verified Rennes recording](../../README.md#recorded-inputs) of Pierre Haessig's transformer voltages (CC BY 4.0).

## Joining the three channels

**Proved.** Put $\omega^2+\omega+1=0$. One frame gives a sum $s=A+B+C$ and an Eisenstein integer

$$z=A+B\omega+C\omega^2=u+v\omega,\qquad (u,v)=(A-C,B-C).$$

Keeping $C,u,v$ instead is an integer change of coordinates with determinant one. Replacing $C$ by $s=3C+u+v$ makes the determinant three. Over the integers a sum and a contrast join **exactly when** $s-u-v$ is divisible by three: recover $C$ by dividing that difference by three, then add $u,v$ to get $A,B$. Over the rationals the division always works. The ring $\mathbb Z[\omega]$ is not a field; its fraction field $\mathbb Q(\omega)$ has two rational coordinates. This change of coordinates alone does not lower the rank or prove a shorter recurrence.

The coefficient of $\omega$ in $\overline{z_i}z_j$ is $u_i v_j-v_i u_j$. Subtracting $v$ from $u$ leaves this determinant unchanged and gives the [signed sweep](sweeps.md#which-way-does-the-feed-turn) of $(A-B,B-C)$.

**Measured.** With the verified CSV:

```sh
cargo test --locked --offline -p morph-viz --lib rennes_eisenstein_join -- --ignored --nocapture < "$dir/Grid_volt_3ph_2025-10-08.csv"
```

All 5,000 frames reassemble and all 4,999 sweeps agree. Keep the current contrast but delay the sum by one tick: one input is missing, 3,391 joins are impossible, 1,607 give a wrong integer frame and **one** is exact. A compatible error shifts all channels equally. This tests whether histories fit together, not whether we can forecast the contrast.

## Does one ratio predict the next contrast?

**Exact check.** From consecutive nonzero contrasts $a,b$, predict $b^2/a$ in the field: the next receipt $c$ must satisfy $ac=b^2$. Compare repeating $b$ on those same receipts. A missing tick clears history; a measured zero can miss, then prevents two forecasts. The ratio $b/a$ is integral if both coefficients of $\bar a b$ are divisible by $N(a)=a\bar a$, and a unit if also $N(b)=N(a)$.

`cargo test -p morph-viz --lib contrast_ratio` checks two nine-row turns both ways. The six-tick wave has a unit step. Starting instead at $(3+\omega^2)^8$, the step $(3+\omega)/(3+\omega^2)=(8+5\omega)/7$ has norm one but is **not integral**. All seven forecasts hit for each; repetition hits none. Both coordinates need rational order two (laws $x^2-x+1$ and $7x^2-11x+7$ respectively), yet each contrast needs field order one. Switching direction costs the first prediction across the turn. This forecasts no common offset.

**Measured.** Replace `rennes_eisenstein_join` with `rennes_contrast_ratio` above. In each direction two rows lack history, and **none of 4,998** predictions hit for either method. Not one observed step was integral or of norm one. Reducing exact order on a constructed turn does not make this a noise-tolerant predictor.

**Which tick shows a reversal?** On the six-tick control the forward step is $1+\omega$, the reverse its conjugate $-\omega$. Their sum and product are both one, so either direction has the same rational law $x^2-x+1$. Learn the ratio from rows 0 and 1, check it on 2, then test both it and its conjugate. Reverse at the shared site 6 (zero-based). Row 7 raises the first alarm but could be a single damaged receipt. Row 8 completes two opposite steps, ruling out that substitution: two forward steps and two backward steps end at different sites. A common offset raises no alarm. Mixing twice the forward wave with the reverse still obeys the quadratic but no single field ratio works.

This uses a [marked third turn](../../docs/math/ladder/lattice.md#one-third-turn-gives-four-complex-coordinates), not a universal rank change. There $C^{10}$ supplies it at rank eight; the rank-seven third turn has a fixed vector. Here the contrast removes the fixed common direction. Neither construction gives a field law for arbitrary ports.

**Measured, Rennes, same commands.** On the same 4,998 receipts compare the ratio, repeating $b$ and a straight line $2b-a$. The ratio costs $N(ac-b^2)/N(a)$, not the numerator alone. Compare all three at that denominator using integers; sum the normalized errors in binary64. Lower is better. Totals in millions of squared counts:

| Direction | Ratio | Repeat | Line | Outright wins in that order |
|---|---:|---:|---:|---|
| Forward | 9,815.68 | 539,689.54 | 9,818.21 | 2,526 / 0 / 2,472 |
| Backward | 9,815.26 | 539,705.33 | 9,818.21 | 2,510 / 0 / 2,488 |

No ties. No single receipt contributes even 0.2% of a total. The ratio barely improves on the line. For three counters wrapping every 7, 11 and 13 ticks, it loses to both: 20 / 259 / 0 wins and 714 ties over 993 forecasts. A small divisor can be worse: on contrasts 2, 100, 100 the ratio predicts 5,000 instead of 100.

## Which signs survive rounding?

**Measured.** With the verified CSV on stdin run `cargo test --locked --offline -p morph-viz --lib rennes_sweep_precision -- --ignored --nocapture`. Round to the nearest count, ties away from zero. Each cell gives positive / zero / negative sweeps of rounded rows, then **touch / both**: how many can reach zero alone or take either sign under independent closed half-count errors in the six readings, the bound for unknown rounding. The other signs are strict and agree with the original; knowing the rule adds every touch (proof beside `away_sweep`).

| Counts per volt | 1 tick | 10 ticks | 1,000 ticks |
|---:|---:|---:|---:|
| 1 | 612 / 4387 / 0 (0 / 4999) | 4108 / 882 / 0 (249 / 4741) | 502 / 3291 / 207 (2 / 3998) |
| 10 | 4223 / 763 / 13 (167 / 4832) | 4990 / 0 / 0 (0 / 0) | 2522 / 135 / 1343 (442 / 2795) |
| 100 | 4999 / 0 / 0 (0 / 0) | 4990 / 0 / 0 (0 / 0) | 2720 / 2 / 1278 (2 / 441) |
| 100,000 | 4999 / 0 / 0 (0 / 0) | 4990 / 0 / 0 (0 / 0) | 2717 / 0 / 1283 (0 / 0) |

**Exact test.** For differences $X=(A-B,B-C)$ and $Y$ on the next chosen row, set $W(x,y)=(x,y,-x-y)$. The sweep $d=\det(X,Y)$ keeps a strict sign just when

$$|d|>\max_j(|W_j(X)|+|W_j(Y)|).$$

A tie means both error cells meet one line through zero. A normal $(a,b)$ projects the three raw errors with coefficients $a,b-a,-b$, so their half-count box fills an interval of radius $\max(|a|,|b|,|b-a|)$. For $d\ne0$ choose a nonzero normal with projections $u,v$ on $X,Y$, scaled so $\max(|u|,|v|)=1$. Both cells meet the line iff the radius reaches one. Solving gives $d(a,b)=(uY_2-vX_2,vX_1-uY_1)$. Maximizing each absolute coordinate and their difference over the square in $u,v$ gives exactly the threshold above. If $d=0$ the centres already tie.

The determinant is affine in each raw error separately: check all 64 corners for extrema. The earlier sufficient test (two linear error bounds plus their cross term) refuses exactly **one** extra pair here. At tenths, rows 3349 and 4349 (zero-based) sweep 630 against 630 by that bound but 629 by the exact test. At this lag **685** signs are strictly positive, **78** strictly negative and **3,237** unresolved; the known rule leaves **1,021**, **184** and **2,795**.

At tenths the first pair permits both signs; at hundredths it is positive. Lag ten resolves every sweep at tenths but can alias direction. [Can adjacent pairs all tie together?](#can-all-the-sweeps-tie)

**Summed sweeps near the half-turn and the return. Proved, then measured.** At one lag a row meets only rows one lag away, so the rows a lag apart form disjoint paths and the summed sweep is linear in each row. Put every count anywhere within half a count of its record. Each extremum then sits at one of each row's six contrast corners, chosen jointly along each path; the cube's two diagonal corners change no difference. Dynamic programming along the paths finds both, exactly in integers. Adding each pair's own extrema instead moves a shared row two ways at once. On five hand rows at lag 1 the joint range is 76..292 (×4) against 72..296 paired, and all $8^5$ corners confirm the joint one. Run `cargo test --release --locked --offline -p morph-viz --lib rennes_lag_signs_under_rounding -- --ignored --nocapture` with the CSV on stdin. At the record's 100,000 counts/V and at 100, every rounding keeps lags 1,000 and 2,002 forwards and 1,001 and 2,001 backwards. At 10 counts/V only lag 1,000 keeps its sign, and only by the joint bound; the paired bound keeps none. Each lag's range spans its own roundings: one rounding need not reach all four extremes at once. These are signs at four fixed lags, not a certified first crossing, which would need every lag between.

## Does the orbit bend, or only turn about zero?

**Proved.** The turn about zero at lag $k$ is the sweep from contrast $z_t$ to $z_{t+k}$. The bend is the sweep from $z_t-z_{t-k}$ to $z_{t+k}-z_t$: twice the oriented area of three points, known once frame $t+k$ arrives. It is a sum of three sweeps, each linear in each row, so its extremes over every half-count rounding lie on the rows' contrast hexagons. A sign is **kept** when every rounding keeps it. A change runs from the last index of one sign to the first of the other. Zeros between them form a plateau, and a reading that needs a missing frame breaks the run. Reversing the tape negates every sign at the mirrored index; both replays assert this.

**Synthetic controls.** Run `cargo test --release -p morph-viz --lib a_bend_changes -- --nocapture`.

- A line off zero turns one way and never bends.
- On $y=(t-60)^3$ the bend at lag $k$ is exactly $6k^3(t-60)$. The change runs from 59 to 61 with a zero at 60, and is reported at frame $61+k$. At lag 10 it is kept. At lag 1, rounding of the steep cubic keeps no change. Without frame 60, lag 10 reports no change.
- A rounded circle of radius 100 centred 300 from zero turns back and forth about zero four times in two turns: kept changes at 30–33, 77–80, 150–153 and 197–200 at lag 10, and wider at lag 1. It never bends the other way at lag 10. At lag 1, rounding makes 127 apparent changes of bend and none is kept.

**Measured, Rennes.** Run `cargo test --release --locked --offline -p morph-viz --lib rennes_bends_and_turns -- --ignored --nocapture` with the CSV on stdin. At lags 1, 10, 50 and 100 the turn about zero never changes sign. The bend changes 3,497, 592, 38 and 0 times, of which 3,491, 590, 38 and 0 are kept. So the wiggles are in the recorded counts, not the rounding, yet none survives to lag 100, where the orbit bends one way throughout. This counts discrete signs and proves neither continuous curvature nor a fault.

## Can all the sweeps tie?

**Proved for one fixed chart.** Choose a channel order in which $x=A-B$ stays positive throughout every closed half-count box in the run. Write $y=B-C$. The possible slopes $y/x$ fill a closed interval: the cell is connected, and a ratio with positive denominator on a segment stays between its endpoint values. Take the extremes at the six vertices, adding $(1,0),(0,1),(-1,1)$ and their negatives to $(x,y)$. Compare by cross multiplication.

All adjacent sweeps can vanish together exactly when these intervals share a slope. Each row can realize that slope independently, but must use **the same reading** on both sides. If an earlier upper bound is below a later lower bound, some intervening slope increases. Since the sweep is the slope change times both positive denominators, at least one sweep is positive in this order. Exchanging two channels reverses the sign. The check tries all six orders; no valid order means unknown. A missing row breaks the run.

**Control.** For contrasts $(4,0),(4,1),(4,3)$ either adjacent pair can tie, but the first slope is at most $1/3$ and the last at least $2/5$. Change the last contrast to $(4,2)$ and all three can be $(4,1)$: add $(1,1,-1)/2$ to the first raw triple, leave the middle alone and subtract the same offset from the last.

**Without a chart.** With normal $(p,q)$, the line through zero meets the cell at $(x,y)$ iff $|px+qy|\le\max(|p|,|q|,|p-q|)$. Feasible lines form an arc ending at vertex lines; those suffice. A box holding zero may read zero, tying both neighbours and freeing the lines either side. Proved: with a chart both tests agree. Measured: all 40 runs of eleven readings 100 rows apart (half a turn) refuse a chart; each forces motion.

**Measured.** At ten counts per volt every adjacent Rennes pair permits a tie. Yet each of the 4,990 overlapping runs of eleven rows forces at least one positive sweep. It locates no step and identifies no source. With the verified CSV:

```sh
cargo test --locked --offline -p morph-viz --lib joint_sweeps -- --include-ignored --nocapture < "$dir/Grid_volt_3ph_2025-10-08.csv"
```

## When does curvature beat a straight line?

**Proved.** Take three contrasts $a,b,c$ spaced $k$ ticks apart. From nonzero $a,b$, forecast $c$ by repeating $b$, extending the line $2b-a$, or adding $h=(b-a)^2/a$ to that line. The last forecast is exactly $b^2/a$. Write $r=c-(2b-a)$ for the observed bend. The ratio saves

$$N(r)-N(r-h)=2\operatorname{Re}(\bar r h)-N(h)$$

over the line, so the cross term must exceed the squared correction. Equality is a tie. Multiply by $N(a)$ to compare integers: with $q=(b-a)^2$, subtract $N(q)$ from twice the real part of $\overline{ar}q$. For $u+v\omega$ that doubled real part is $2u-v$.

```sh
cargo test --locked --offline -p morph-viz --lib curvature -- --include-ignored --nocapture < "$dir/Grid_volt_3ph_2025-10-08.csv"
```

**Measured.** Fix five horizons, using only rows $t-2k,t-k$ to predict each target $t=2000,\ldots,4999$. The first forecast needs $2k$ elapsed ticks; each predicts $k$ ticks ahead. Score all offsets, not just every $k$th row. Use the contrast $(A-C)+(B-C)\omega$. Withhold all three forecasts together for a zero input contrast; a zero target is scored.

Mean squared errors in counts² and outright wins are in **ratio / repeat / line** order. Last column: root mean square correction divided by root mean square bend. A large correction need not point the right way.

| Feed, lag | Mean squared errors | Wins | Ties | Correction / bend |
|---|---|---|---:|---:|
| Rennes, 1 | 2.01736e6 / 1.080e8 / 2.01791e6 | 1501 / 0 / 1499 | 0 | 0.024 |
| 10 | 3.134e7 / 1.071e10 / 3.877e7 | 1767 / 0 / 1233 | 0 | 0.543 |
| 100 | 7.397e10 / 1.053e12 / 1.592e11 | 1942 / 0 / 1058 | 0 | 0.832 |
| 500 | 1.763e11 / 2.103e13 / 4.200e13 | 3000 / 0 / 0 | 0 | 1.004 |
| 1000 | 1.125e9 / 4.213e13 / 1.685e14 | 3000 / 0 / 0 | 0 | 1.000 |

Over each of four consecutive 750-target blocks, the correction lowers total loss at every Rennes lag. These are overlapping histories, not independent trials. At one tick (10 µs) the ratio beats the line on 383, 378, 376 and **364** targets respectively. It wins every comparison at 500 and 1,000 ticks (5 and 10 ms), where even repetition beats the line on average. This is a change in relative performance, not a choice of forecast horizon or a frequency estimate. The smallest $N(a)$ exceeds $9\times10^{12}$.

### Can an older step help at a one-tick deadline?

**Measured, same command and targets.** Keep the horizon at one tick. For age $k$, take $a=z_{t-1-k}$, $d=z_{t-k}$ and $b=z_{t-1}$. Transfer the old ratio to forecast $bd/a$, or add the old step to forecast $b+(d-a)$. At age one these are the ordinary ratio and line. Also try **subtracting** the step, $b-(d-a)$, as a control for opposite motion. All ages are fixed, not chosen from the results.

The first issue needs $k+1$ consecutive readings, including after a gap. Compare all methods on the same targets, withholding together if either input pair or the latest value contains a zero contrast. No target here was withheld. The six-tick rotating control hits every target by ratio transfer. One substituted reading costs three hits at age one, four at each other age: once as target and then as each distinct input.

Mean squared errors in counts². Wins compare the transferred ratio with the **ordinary ratio**, not with the best method. The last column counts 750-target blocks where the transfer lowers total loss against that same baseline.

| Feed, age | Ratio transfer | Add step | Subtract step | Wins / 3000 | Blocks / 4 |
|---|---:|---:|---:|---:|---:|
| Rennes, 1 | 2,017,364 | 2,017,906 | 429,943,817 | all tied | 0 |
| 10 | 2,027,745 | 2,101,642 | 429,842,009 | 1512 | 3 |
| 100 | 12,129,376 | 20,280,112 | 411,560,235 | 278 | 0 |
| 500 | 17,146,511 | 215,858,829 | 216,225,453 | 233 | 0 |
| 1000 | 1,775,886 | 430,203,957 | 1,763,844 | 1646 | 4 |

Repeating costs 107,985,580 on Rennes. The 500-tick forecast won every time above, but using a step that old for the **next** tick loses badly. At age 1,000 the ratio helps in all four blocks, yet subtracting the old step does slightly better overall without division.

### Can the reader choose the sign and age?

**Measured, same targets.** Persistence competes with adding or subtracting a change at every age up to a memory ceiling. Before each target `stream::lead` chooses on the last 60 squared errors. A short history pays persistence's loss but cannot win. Gaps reset the pool. No refusals on these 3,000 targets. Means in counts²:

On Rennes, increasing the ceiling from one to ten lowers mean cost from **2,017,906** to **1,985,889**, but ceiling 100 raises it to **2,009,096**. Ceiling 1,000 reaches **1,907,268**, still losing to the fixed subtraction at age 1,000 (**1,763,844**). A chosen age need not be a period.

Slow six ticks per turn to nine at tick 1,000. The choice through that tick is unchanged: subtract the change three back. Adding nine back stays exact from 1,070 (ten new inputs plus 60 scores). A gap restarts discovery.

**Freeze after 2,000**, ceiling 100. The `curvature` replay prints losses on shared targets and refusals separately. Discovery scores 201 candidates per update; fixing age $k$ needs only the latest contrast and $k$ changes. A gap clears those, not the rule.

On Rennes, fixing the rule to add the change two ticks back beats discovery even with row 3,500 missing. At six ticks subtract three back. Slow to nine: last 930 ticks cost 393,390 fixed vs zero live. First 70 back: 2,799 vs 23,151. [When to restart discovery](fees.md#when-to-restart-discovery).

