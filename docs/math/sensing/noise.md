# Detection in noise and changes in gain

[Sensing](../sensing.md) · [Math index](../README.md) · [Tags G, U, M, I](../sensing.md#which-advantage-comes-from-where)

Detecting a known shape in recorded noise and measuring how a response changes when you drive an input are different experiments. The first needs a noise model; the second needs a synchronized input and a known switch time.

## Matched read and the cost of noise

**G.** For a known nonzero shape $s$ added to centered noise of positive-definite covariance $C$, the normalized read $T=s^\top C^{-1}y/\sqrt{s^\top C^{-1}s}$ has variance 1 **under that covariance**, and mean shift $d=\sqrt{s^\top C^{-1}s}$. White noise of standard deviation $\sigma$ gives $d=\|s\|/\sigma$. Imposing exact rejection is a different problem: on five words the row $(1,0,-1,-1,1)$ returns the oldest golden value for *all* golden seeds while cancelling *all* plastic seeds. It has squared norm 4 and response 1 on $(1,1,2,3,5)$, itself of squared norm 40. At equal gain on the unit-energy shape its white-noise variance is $4\cdot40=160$ times the matched read's: variance, not amplitude, and not a universal noise floor.
**Check (em electrode motion, 16 words).** Covariance and thresholds were estimated on the first minute. The best shape from each law gains 33–36 dB over the white model; alternating signs gain 35.5 and a constant loses 11.8. On the next minute, the frozen plastic detector fires on 14 of 1,350 disjoint unmodified blocks, versus 1,342 for an aligned digital injection of 3 counts RMS. At the same full-template amplitude, reversing the shape gives 9 triggers, delaying one tick gives 2; mismatch does not mean zero triggers. The alternating control goes from 16 unmodified to 1,343 aligned. Naming instead of detecting the best shape costs a modeled 2.1 dB for unity, 3.2 for plastic and 15.9 for the golden cubic against its nearest rival. [Detection and negative controls](../../proofs/frame/waveform.md#does-the-sixth-tick-prediction-hold-on-a-measured-waveform) · [replay](../../../examples/frame_rulers/interval/whiten.rs).
**Limit.** The depth comes from the noise spectrum, not the law. This is a digital replay under a fitted model, not a physical detection.

At half that amplitude, 1.5 counts RMS, the alternating and plastic detectors, each against its own injected shape, trigger on 1,061 and 738 of 1,350 blocks; the uninjected controls are the 16 and 14 above. This compares two signals under one calibration rule, not two detectors finding the same signal.

## Inject a background to read a change

Suppose the instrument measures $y_t=B_t+\beta p_t+\mathbf1_{t\ge11}(a+g p_t)$ at ticks 0–12. The nuisance $B$ is an unknown [quartet history](../recurrences/separation.md#separate-four-added-histories); the input $p$ is chosen and synchronized. At the **known** boundary, $a$ is an additive step and $g$ a change in coupling to the input. Eleven is the number of initial counts, not eleven sinusoidal tones. This models instantaneous coupling, not an unknown plant with memory.

Apply the quartet check to the two overlapping windows, obtaining $r_0,r_1$. Define $U(y)=r_0,\ V(y)=r_1+5r_0$. These are just the two observed counts minus the forecasts from the first eleven: the last two check weights are $-5,1$. They cancel $B$ without learning its sources. Their difference is

$$V(y)-U(y)=\beta[V(p)-U(p)]+g(p_{12}-p_{11}).$$

Two drive choices at peak one, both ending in $(-1,+1)$, illustrate the cost of the question. Unlisted ticks have zero drive.

| Quantity wanted | Negative pulses | Positive pulse | What the read gives |
|---|---|---|---|
| Gain change only | 3, 11 | 12 | $U(p)=V(p)=-2$. Differencing cancels the unknown steady gain $\beta$: $g=(V-U)/2$. Offset remains confounded with $\beta$. |
| Gain change **and** offset step | 1, 5, 6, 11 | 12 | $U(p)=V(p)=0$: the drive itself is a quartet history on this segment. The same difference gives $g$; the half-sum gives $a$. |

These conditions are necessary for unrestricted gains: the first eleven samples fit an arbitrary quartet background, so all remaining information is the pair $(U,V)$. An unknown offset moves it along $(1,1)$; the unknown steady gain moves it along $(U(p),V(p))$. To recover $g$ the latter must be parallel to the former or zero; to recover both $g$ and $a$ it must be zero. In experimental-design terms these are two measurements left after removing eleven nuisance coordinates, not an extra sensor channel.

At full two-count swing the costs (three and five nonzero ticks) are minimal over ternary drives on this **finite** frame: fix the final pair by sign and check all $3^{11}$ prefixes. A constant drive confounds offset with gain. A disturbance that changes *in proportion to the pilot* is indistinguishable from coupling on one exposure. Reversing the pilot on a repeat can reject a repeatable additive disturbance; it costs a second synchronized trial with the same background.

**Precision costs.** The checks share eleven samples. Expanding $V-U$ on the thirteen raw counts gives absolute weight sum 116 and squared weight sum 1788. At swing two the sharp peak error on $g$ is $58e$ for sample errors bounded by $e$; its variance is $447\sigma^2$ for independent errors of variance $\sigma^2$. If the two baseline predictions are independently known without error, direct subtraction and the same half-difference cost only $e$. With a continued lawful pilot and a permanent step the check returns to zero once its window is wholly past the change: it reports the transition, not the new steady level. [Signed replay, pulse search and ambiguity control](../../../examples/frame_rulers/coupling.rs).

## Buy three fresh marks to check a turn

An unknown planar sensor maps each mark to $Ax+b$ during one held exposure.
The trusted marks $0,e_1,e_2$ get replies $o,u,v$. The sign of
$\det(u-o,v-o)$ is the handedness of the sensor. The sign of
$\det(r-o,s-o)$ is the turn of the received scene marks $r,s$. Matching
nonzero signs mean the original turn was counterclockwise; opposite signs
mean clockwise. A positive gain and a shear do not reverse it; a reflection
does. No inverse is needed for this decision.

Two collinear pilots do not suffice: a reflection across their line keeps
those pilots fixed and turns opposite scenes into the same received marks.
Require all three pilots from the matching exposure and authorized source
by the decision deadline. For coordinate errors bounded by $e$, each
difference coordinate is within $2e$ of its measured value. The determinant
takes its extrema at corners of the resulting box, since it is affine in
each entry separately. Require both boxes to exclude zero. This test is
conservative: it ignores the shared error in the measured origin.

In the [synthetic replay](../../../examples/paid_read/calibration.rs), each
handedness is equally likely and the fresh pilot bundle is late in half
the cases, equally for either sign. A wrong turn costs 8, holding costs 2.
Stopping costs 2; buying cuts expected decision loss to 1 before the fee.
Buy below a fee of 1 and stop at the tie. With matching pilots already
delivered by the deadline, the same scene counts give opposite turns
under the two charts. Neither needs another purchase, even at zero fee.
Missing, stale, late or unauthorized pilots leave the original purchase
decision in place. This price is for the stated joint reply table, not
a gain estimate or a device result.

Run `cargo run --locked --offline --features experimental --example paid_read -- --calibration`.

### When is it worth changing the pilot schedule?

Run `cargo run --locked --offline --features experimental --example paid_read -- --drift`.
The [replay](../../../examples/paid_read/drift.rs) keeps the same received
scene while reflecting the chart and reversing the physical turn together.
The scene alone cannot reveal either change. The exposure number pairs
marks, not regimes. Only a matching bundle by tick 4 certifies this frame.
Without a purchase the host risks its last certified turn, initially
counterclockwise. A late purchase instead tells it to hold.

The host quotes both signs equally, with three timely replies per late
one for either sign. Expected saving before fees is 1½, so an attempt
at price 1 clears that test. This is a planning assumption, not a
conditional frequency for a particular schedule. Frame numbers start
at zero. The instrument closes on frame 4 of every eight; an attempt
on frame 2 of every four arrives one tick late. Each run permits nine
attempts in all. A change of period, including starting from off, costs 1.
One unit of credit input per frame at share $1/p$ requests a bundle every
$p$ frames from opening bits zero. Carry the remainder across changes;
a request denied by the instrument or cap lapses, without a fee or refund.

Compare keeping the initial guess, a fixed period trained on a separate
16 ordinary frames, and the same period shortened to one after a settled
wrong turn. Two settled correct purchases clear the alarm. Independent
truth for even and odd actions arrives three and one frames later,
respectively, before that frame's decision. Bill the original action once,
even when the answer arrives after the last frame. Restart needs the
outstanding actions, cached guess, alarm, schedule, remaining permissions
and credit, not just the count of marks.

On a steady chart keeping the guess costs nothing. On the reflection
and return, the fixed schedule waits seven wrong turns at each change;
the alarm cuts that to two. It also pays for two expired purchases.
This compares schedules for the same deadlines and prices, not a guarantee
that a change will persist until the next receipt.

## Can delayed audits tell when to add an independent report?

**Agreement is not validation when both reads share a fault.** In
`cargo run --locked --offline --features experimental --example paid_read -- --audit`,
two bench readers deliver the same alternating bit in every phase. The
correct service action reverses in the middle 16 frames and then returns.
Only the fixture knows those change times. The desk can keep trusting
the bench, follow a fixed choice trained on a separate quiet prefix,
trust bench agreement, or respond to audits. An always-direct reader
buys on the same open frames and faces the same deadline.

Each arm gets the same independent audit opportunities. An opening
credit of zero and share $3/8$ of one opportunity per frame allocate at
most 18 audits. The separate witness reports truth one or five frames
later, possibly out of order. Only matching action IDs from the witness
settle; an older audit cannot displace newer evidence. Restart carries
the audit credit, remaining allowance, current mode, newest evidence,
and issued actions still awaiting truth. Labels never rewrite a billable
decision or settle the same action twice.

After an audited mismatch, the desk quotes equal odds on whether the
bench is right. It assumes five timely direct replies per two late
replies on open frames for either case. Wrong service costs 8 and
abstaining costs 2. Buying then saves $10/7$ before the fee, so fee 1
buys and fee 2 stops. Late or unavailable reads leave the desk without
a certified answer in that mode. The fixture charges each attempt and
every change of read mode; after draining it prints audit, read and
switch charges, wrong actions, abstentions, missed and false service,
and frames to the first correct action in each phase.

Independent truth cuts the number of wrong actions on the changed tape
but arrives too late for some decisions. Agreement-only acts like hold
throughout. On the quiet tape the hold arm beats buying on every open
frame; the causal arm ties hold. These results compare the same rights
and prices on a generated tape, not measured source reliability. The
[reference replay](../../../examples/paid_read/audit_tests.rs) checks the
next allocation, decisions and phase bills without the controller's
credit update or quote.

## Decide a tote weight limit from scale counts

**Pass only if every compatible mass is at or below the limit.** With this
table, the scale could be $y=2m$ and the tote could weigh 2 mass units.
The same count bands also admit $y=2m-1$ and a tote weighing 3.
At a limit of 2, put the tote on hold rather than passing it on one fit.

```text
grid 0 4 2
ref 7 3 0 -1 1
ref 7 3 4 7 9
tote 7 3 4 5
```

`grid` gives the inclusive integer mass bounds and the limit, all in the
same caller-chosen mass unit. Each `ref` row gives exposure, configuration,
certified mass and inclusive signed ADC counts. `tote` gives exposure,
configuration and counts only. Supply 2–16 references at strictly increasing
masses with strictly separated increasing count bands. The example rejects
mixed stamps, reversed intervals and grids wider than 256 values.

The host must be authorized to use the references and tote reading from
one settled exposure and configuration. It supplies the grid and count
error bands and assumes one positive affine response for them all. First
check that the reference bands admit such a response. Then try each mass
with the tote band at that mass. If every surviving mass is above the
limit, reject; if neither calibration nor tote has support, report
the inconsistency separately. The printed mass bounds are conditional
on those assumptions, not a scale qualification or a forecast.

Run `cargo run --locked --offline --example scale_tote -- counts.txt` with
the table, pass `-` for stdin, or omit the path for the same synthetic
table. The independent exact check enumerates intersections of the
gain/offset constraints in `cargo test --locked --offline --example scale_tote`.
