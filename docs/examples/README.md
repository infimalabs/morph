# Run the experiments

Run from the checkout root; `cargo fetch --locked` once if needed. The examples are separate from the [library guarantees](../proofs/README.md).

**Try one packet.** A earned four grants. Can you tell a receiver when the third one happened without sending the tick? [Send the grant number instead](#send-the-address-not-the-event-log), then change only the receiver’s history. Which tick does the same packet name now?

The [tour](../../README.md#full-source-checkout) [runs selected Markdown recipes through `/bin/sh`](../../examples/tour.rs). Use a trusted checkout: `--offline` restricts Cargo, not the shell. Append `-- --list` to run the tour but only print the selectable commands, including those cited only in research.

The full tour includes measured replays; prepare the [recordings](../README.md#replay-recordings) first. A selected constructed example needs no recording.

```sh
cargo run --locked --offline --release --example tour
```

Pass part of a listed command as `-- TEXT` to replay it. Try `-- 'packet()'` for the grant. The tour exits nonzero on an empty selection, failed command or mismatched output. The [menu checks](../../examples/tour/checks.rs) cover quoted figures, not timings or unlisted variations. The tour also runs every fenced recipe on the [identity pages](../math/identities/README.md). Each entry must give exactly one status and at least one replay.

For [research pages](../../examples/tour/cited.rs), a fenced block marked `text run=N from="ANCHOR"` quotes the page’s Nth distinct recipe in order. An ordinary `cargo run` is one recipe. Use a `sh replay` fence when setup, failure checks, or cleanup must run with the command: its entire body counts as one recipe and runs together. The [packed clock replay](../research/recursive/clock/packet.md#try-it) is run 4, after three ordinary commands.

`from` names the unique first output line; optional `rows=0-2,5` selects offsets instead of consecutive lines. The tour compares each quoted row at its offset, word for word. It does not check prose, external facts or calculations on quoted figures.

`cargo test --locked --offline --example tour` checks recipe selection and matching, without rebuilding the examples or replaying their experiments. Use `cargo run` above to check the published figures against fresh output.

The default runs the recipes in parallel and reports each verdict in menu order once the recipes before it have finished. `-- --notices` delivers the same results to a local reader in batches; a failure or the end of the tour flushes the batch. [What this costs and how to compare the two deliveries](../tour.md#batching-verdicts).

**Is another measurement worth buying?** Run `cargo run --locked --offline --features experimental --example pump_entry -- --battery`. Two pump histories give the same first reading but need opposite routes. See [where the decision survives error and price changes](../math/pump.md#is-another-reading-worth-buying). The separate [forecast-to-service battery](../research/recursive/notice.md#from-a-forecast-to-eight-service-slots) follows recorded arrivals instead.

**What does a complete cell read cost?** On macOS, build the
[reader probe](../../examples/cell_work.rs) for the host, then time the
executable directly. This excludes Cargo and bypasses any configured runner:

```text
host=$(rustc -vV | sed -n 's/^host: //p')
out=${CARGO_TARGET_DIR:-target}
cargo build --locked --offline --release --features experimental \
  --target "$host" --target-dir "$out" --example cell_work &&
  /usr/bin/time -l "$out/$host/release/examples/cell_work" bent -1
```

Read `instructions retired`. Use `bent 3` for a positive curvature,
`flat` for the general disk reader, `golden` for the reader that tries the
golden neighbour gaps on supplied sites, or `sphere` for the unit sphere.
The whole process is counted, including dealing 100,000 golden sites and
consuming every radius. Compare the median of three runs of the same mode
and source at two revisions on the same machine and toolchain. The count
is not a pass threshold or a cost for the cell arithmetic alone.

## What can you still change after restart?

Run `cargo run --locked --offline --release --example tour -- '--clock-repair /dev/stdin'`
to check all three decisions below, or run the commands separately.
They share a question, not a data pipeline. The host chooses the command
menu, the last safe issue tick and the price of a miss. These policies
are examples, not guarantees of the allocation library.

```sh
cargo run --locked --offline --features experimental --example session -- --clock-repair /dev/stdin <<'CLOCK'
7 1 Q 0 1 1 4 6 ok@6 A
7 1 Q 0 1 1 4 6 ok@7 A
CLOCK
cargo run --locked --offline --example scale_tote -- --belt - <<'BELT'
gain 1 4
7 1 1 2 -3 0 0 31 1 right 8 -2 5 3 single restart
7 2 1 2 -3 0 0 31 1 right 8 -2 5 4 single restart
7 3 1 2 -3 0 0 31 1 right 8 -2 5 5 single restart
BELT
cargo run --locked --offline --features experimental --example paid_read -- --guarded-dispatch
```

1. **Repair a [clock checkpoint](session.md#can-a-warm-checkpoint-accept-a-newly-legal-command).**
   At Q the old record kept `x`, not the parities needed by the expanded
   menu. The source sealed those bits under the same checkpoint ID.
   With `ok@6`, the newly legal A runs: `reads=[(P, 2)]`. Change only
   the arrival to `ok@7`: `hold=Some(A)`. Even a late reply counts:
   **13 wire bytes versus 4 upfront** for each independent replay.
2. **Divert a [weighed tote](experiments.md#which-load-evidence-should-travel-to-the-diversion-belt).**
   Approval under limit 2 cannot certify limit 1. At delay 3 the two
   endpoint bytes arrive in time: `Bounds: Release(4) load=Safe issue=5`.
   At delay 4, `Bounds: Hold`, but packing the same endpoints gives
   `Packed: Release(4) load=Safe issue=5`. At delay 5 even `Packed: Hold`.
   The deadline is for issue, not settlement.
3. **[Limit the cost of a trial](../proofs/acquisition.md#can-that-cap-govern-more-than-one-read).**
   Compare the two guarded B/A/B runs. Before the first send, raising
   the permitted excess over never buying from 3 to 27 changes phase 0
   from `Never (prefix cap)` to `Side (buy)`. Keep credit, outstanding
   deliveries and receipts: a read can change the next phase’s first
   grant. At cap 3, summed over the declared tapes, **fixed wins**:
   `guarded=526, cheapest fixed=-288` in excess cost.

## What can one stream predict?

For the two unaided exercises, start with the [sample handout](session.md) before reading the results below.

Run `cargo run --locked --offline --release --features experimental --example session` to score generated streams. Append `-- UNIT CADENCE FILE [FILE ...]` to inspect your streams. Each file is a separate source: at most 512 fixed ticks, one signed 64-bit count per tick (`?` is missing; `0` is measured). Quantize before ingestion. Detailed mode flushes each forecast before reading its target, then reports the signed residual. Prediction (or zero on refusal) plus residual recovers the measurement, not a hidden source. Insert `--score` before `UNIT` for a summary: it loads each bounded file first, but still computes every forecast from earlier slots only.

**Frozen comparison.** IDs 0, 1 and 2 propose constant, period-two and linear-trend continuations. The [session](../../examples/session.rs) checks them with `rank::Reader` on the last eight contiguous readings; a gap resets history. `compared` counts the historical targets shared by all three: zero means no comparison, not three perfect fits. Ranked loss is not a source probability, and a lower bound on recurrence order is not a forecast. To infer an unknown exact law instead of testing this bank, use [`realign`](../../examples/realign.rs). To estimate component amplitudes, the [tone replay](../research/recursive/spectral.md#which-harmonies-does-a-sampled-beam-identify) needs declared frequencies and calibrated gains.

**What every `stream_closure` mode shares.** Each receipt names its exact
tick. A missing, skipped or expired receipt is not a zero, and a gap breaks
the transition history. Fitting and forecasting are exact; printed losses
are approximate sums in observed units. Work is counted in the units each
report names, not timed. Fitted rank and block count describe observed
support, not how many physical sources exist. The fixture laws are
declared; no golden, plastic or other named root sets them, and a fitted
period is neither a growth factor nor a new timestamp.

**Can two observed coordinates evolve as smaller parts?** Run
`cargo run --locked --offline --example stream_closure`. The replay fits
only adjacent, completed pairs and prints the next prediction before scoring
it. Watch a line acquire a second direction, the plane split into two
independently updated coordinates, a same-plane change revoke that split, and
a later line earn a smaller chart on a fresh receipt. The replay reports
support residuals separately from forecast residuals, and compares adaptive,
rank-two only, rank-one only and persistence forecasts on the same tape.

Append `-- --stdin` to supply `TICK X Y` rows with exact signed coordinate
counts and a shared tick. The example keeps at most 16 receipts. Duplicate
or older ticks are refused.
Singular or insufficient evidence does not identify an update, and arithmetic
exhaustion refuses rather than rounding. A split requires two distinct
rational invariant directions in the fitted transition; its blocks must
recompose to the joint observation and pass a fresh joint test.

**Does a bad prediction mean more rank?** Append `-- --signals` to
compare a raw forecast-miss alarm, an affine-support-exit alarm, and
admission after fresh confirmation. All three see the same declared coordinate
requests and share the same issued forecast; this compares diagnostic cues,
not independently tuned learners. In exact coordinate counts, the fixture’s
line follows `(x,y) → (x+1,0)` on `y=0`; its moving-plane law is
`(x,y) → (x+1,-y)`, with `y=±2`. An in-line shift changes the law to
`x → x+2`, not the support. The camera control changes the observation
to `(-y,x)` at a declared epoch, not the motion.

Fit at most one chart per tick on four consecutive exact pairs of coordinates
(three completed transitions). Keep a candidate only after it predicts two
later exact targets; a lift also needs both outside the last admitted support.
A true lift and one bad point initially deliver identical readings, so one
exit cannot tell them apart. A contraction needs an exact smaller fit plus
later confirmation, not a missing second coordinate. An interval can rule
out a forecast or a chart without furnishing an exact point to fit. A
contradictory bound suspends prediction; a camera change discards the old
chart. Partial and bounded receipts interrupt the fit history without
themselves establishing a new rank. The replay prints alarm and admission
delays, false lifts, error in coordinate counts and evidence work. It
does not establish error rates on naturally noisy data.

The final `Precision` rows compare three questions on the same finite readings:
are the midpoints collinear, does the old line `y=0` still fit, and does
**any** affine line fit? An exact same-tick reread costs two extra credits;
repeating the coarse read costs one and cannot narrow its deterministic band.
The [interval witness and its limits](../math/sensing/fits.md#can-bounded-marker-readings-rule-out-every-line)
explain why rejecting an old chart does not by itself certify another direction.

**When does a fragment justify another read?** Run
`cargo run --locked --offline --features experimental --example stream_closure -- --fragments`.
Calibrate the same closure model on eight complete points, then give each
policy at most two scalar reads of the current point. To forecast a named
coordinate at the next tick, carry its question back through the fitted
update. If the question is constant over all integer states consistent
with the current read, forecast without claiming to know the state.
Otherwise buy a row that varies along the unresolved direction, or
abstain. Repeating the first row does not help.

Each receipt shows its original tick, calibration, units, row and value.
A stale, differently calibrated or differently scaled read does not join
the packet. Even a fresh cross-read must be in the integer image: for
example, `x` and `x + 2y` cannot differ by an odd number. Keep the rejected
receipt rather than forcing it into the chart. The fixed echo and cross
policies have the same read grant as the adaptive policy; the no-extra
control always stops after the first read. The full-vector oracle and the
future scorer are outside the sensor budget. A final change in dynamics
refutes even a uniquely identified forecast; exact reconstruction is not
evidence that a learned transition still holds.

On the seven targets, adaptive and fixed cross both get two right, miss
the final change, and abstain four times. Adaptive buys 13 scalar reads
instead of 14: it skips the cross-read when predicting the next `x`.

**Can a second view confirm a rank change?** Run
`cargo run --locked --offline --features experimental --example stream_closure -- --confirm-rank`.
After an unexplained alert, compare three explicit hypotheses in exact counts:
the old line (`y=0`), one nonzero impulse that returns to the line next
tick, and a lifted plane with `y → −y`. All advance `x → x+1` per tick.
All receive `x`; the optional `x+2y` row can distinguish an erroneous view
from a real nonzero excursion immediately, but an impulse and a lasting
lift give identical readings at the edge, even with both coordinates.
The alternate row `2x` is an alias and leaves all three explanations open.

Every arm gets three slots with at most one optional row per slot. Fixed
wait skips the optional edge read; fixed row always buys it. The priced arm
groups the remaining hypotheses by candidate row response before buying,
using equal model weights, a charge of six units per refused next-`y`
forecast and six units of decision credit per required fresh support check.
It reports read and refusal charges separately from evidence and confirmation
lag. A forecast can agree across multiple models, but promotion requires
two later stamped targets outside the old line. A stale row is charged and
cannot count. This trial does not estimate the probability of an outlier.

Run `cargo run --locked --offline --release --example stream_closure -- --taps` to compare fitting a window backwards with inverting the forward fit. Both reconstruct the withheld predecessor on the invertible segment; neither can recover a unique predecessor after the queue clamps to zero. Rereading history cannot move an earlier forecast or its alarm. On the shift-and-return fixture every reader detects the return at tick 24. The backward reader locates it exactly but takes six ticks to issue and check a correct active forecast; the forward scan puts the edge one tick early and takes five. On the isolated outlier the backward reader avoids a temporary rank increase, at the cost of one more abstention.

**Does the forecast error carry another law?** Run
`cargo run --locked --offline --release --example stream_closure -- --tail`.
The head sees the first coordinate; the tail sees the signed error of a
forecast already issued in the original coordinates. Missing forecasts
do not deliver zero errors. When the head is revoked or replaced, or a
tick is missing, the tail discards its old evidence. Each arm uses the same
marked observations and pays separately for retained vectors and fits.
Compare no correction, the last residual, an exact rank-one residual fit,
an unsplit fit at fixed rank two, an unsplit adaptive rank, and persistence.

An alternating residual has multiplier minus one after its offset is
removed; the observed phase is not a latent source. The golden control
instead exposes both consecutive Fibonacci words: `(a,b) → (a+b,a)`
closes in two coordinates with law \(x^2-x-1\). A rank-one head on just one
word cannot close that law; lack of a head forecast is not evidence for
a tail. [Plastic's law](../math/recurrences/separation.md#can-a-mixed-beam-identify-its-own-recurrence)
needs a third lag and is outside this matched rank-two comparison.

The learned tail cut the filled error on the two oscillating streams to
49 and 61, versus 413 and 425 for the head alone. The fixed two-coordinate
chart did better over the whole stream, issuing earlier; on targets both
rank-two methods forecast, their errors were identical. The tail did
not help on a one-off shock. It reduced error when the previously quiet
residual started to oscillate, but that change was not predictable from
the shared prefix. Keep the simpler head when the tail buys nothing.

**Can one count port tell two clocks apart?** Run
`cargo run --locked --offline --release --example stream_closure -- --cadences`.
The port reports a single integer count on a paid physical tick. Compare one
periodic clock (one or two simultaneous counts), an optional second clock,
and the last paid count. Period and phase are inferred, never supplied.
Each clock obeys $(E^p-I)c=0$, where $E$ advances one physical tick;
paired counts add and obey the product of the two operators. The same law is
applied at two cadences. In this finite bank the maximum period is six,
and 24 paid receipts bound the fitting history. A candidate that fits all
receipts votes for its next count; issue only on unanimous agreement.

If an extra pulse occurs only on odd ticks, even reads cannot detect it.
Replace two even reads in each eight-tick block with two odd reads, at the
same total read budget, to give both odd phases a chance to disagree.
The sparse arms all buy four reads per eight ticks. After 24 warm-up
ticks, score every physical tick, including those a policy cannot read. The first
off-grid receipt distinguishes the planted pair, not necessarily all
other candidate rhythms; do not label unseen sources from merged counts.

The adaptive arm buys one of each pair of ticks. It uses the earliest
mark at which surviving laws predict different counts, without seeing
either count first. With no such mark it usually keeps the even read and
rotates an odd exploration slot. An even-only port cannot reach the odd
mark: all available readings still agree on the two planted histories.
The chooser's lookahead work is reported separately from forecasting
and checking the paid receipts. Compare the sparse arms before crediting
extra clocks or extra work with a real benefit.

The fixed rotation uses exactly the adaptive arm's fallback marks, including
the rotating odd slot, but ignores forecast disagreement. Both arms get the
same even-only warm-up, one read per pair and the same candidate laws. The
held-out phase slip moves a period-four pulse one tick without telling either
policy. The paired report lists actual tick substitutions and differences
in issued loss, refusals, filled loss and mixture-bank visits (including
lookahead). It calls the rotation no worse only when none of these outcomes
favors steering.
On the phase slip, both issue with zero error; steering buys two fewer
refusals and three fewer filled-loss units for 8,096 extra candidate visits.
With three arrivals every tick, no candidate fits either arm; both refuse
and the read marks and candidate work tie.

The replay reports coverage, issued error, loss with persistence filling
refusals, and work for receipt and forecast checks separately. Recovery is
dated at the first of eight consecutive correct calls after a switch; the
reader was not told when to switch. A native oscillator period is not a
read stride. See the
[block-clock aliasing controls](../math/sensing/fits.md#what-survives-another-block-cut).

`cargo run --locked --offline --release --example stream_closure -- --clock-consensus`
compares period-2 and period-4 pulses using occurrence OR, not a physical
oscillator count. A single even pulse and two alternating even-residue
pulses agree on the entire OR stream, not just paid ticks. A separately
priced phase-2 mark of period four can rule out the single pulse when
positive; a zero mark need not certify it. In contrast, a read at the
first odd residue can distinguish a new odd-residue pulse from the
unchanged phase-zero pulse. The count set reports model compatibility, while a
particular target is issued only when all surviving models agree on it.

All arms predict before buying a receipt. They get one compulsory OR
read every four ticks and five optional units every twelve ticks; off-grid
OR reads cost one and marked reads cost two. One newest receipt per residue
and port is retained for at most sixteen ticks. The single-clock,
two-clock, set-valued OR
and set-valued marked arms score every tick with last paid OR as the
fallback (zero at cold start). Confirmations are timed at the fourth
consecutive correct prediction with the true singleton count set. The replay
prints count-set changes, per-tick calls, read charges, and candidate visits.
On the birth-and-return tape, the set-valued arms miss 3 issued targets
and have filled loss 10, versus 9/16 for one clock and 17/26 for two.
They buy 45 units versus 33 and 40, and confirm birth and retirement
after 11 and 15 ticks. On the full-stream alias with the marked pulse
present, using the mark lowers filled loss from 19 to 16 and costs seven
additional units. With it absent, marked reads add twelve units without
improving any target. Both alias tapes favor the simpler one-clock
forecaster for target loss and work, even though it cannot certify count.

`cargo run --locked --offline --release --example stream_closure -- --clock-count`
compares one shared period, three separately evaluated port clocks, and
sharing only the periods that the observations support. Each labeled
binary port fits $s_{t+p}=s_t$ with one pulse per period; it retains at
most 24 completed receipts and needs two fresh receipts confirming the
same unique law. Quiet needs a complete run of 24 measured zeros before
confirmation. Two ports can share a remainder $t\bmod p$ even when their
fitted phases differ. A physical tick is common to all forecasts.

All three rules pay for the same attempted ports. A fixed invertible
chart recombines the binary streams; loss is absolute error in that
chart, with whole-vector persistence filling refusals. The comparison
reports fit visits, routing visits, phase remainder evaluations and
coverage separately. Affine support rank uses up to 24 complete observed
words; it is not the three-dimensional carrier or the number of admitted
periods. The hidden-clock pair has identical receipt histories and
different true values at unread ticks, so a third clock remains unknown.

On the mixed tape the adaptive count goes $0\to1\to2\to3\to2\to1$.
The third clock is admitted 20 ticks after the planted lift and survives
eight missing reads. It retires 21 ticks after the first quiet-regime
tick, once there is a complete measured-zero run. On the three
independent evaluations and adaptive evaluations, all 236 issue/refusal
decisions, calls and losses match. Adaptive saves 35 phase remainders but
adds 342 routing visits; that is not evidence of a lower total CPU cost.
The single shared period has lower coverage (44 versus 106 joint
forecasts) and higher filled loss (262 versus 180), so its lower issued
loss is not an improvement on matched targets.

These two reports need the [prepared Google trace](../research/recursive/replay.md#the-data).

`cargo run --locked --offline --release --example stream_closure -- --recorded` tests whether splitting improves the **next minute’s** forecasts on the four recorded Google scheduling classes. Classes 0/1 and 2/3 are fixed pairs for every arm, not inferred sources. The first day initializes the readers; the next six days score every class in its original job counts. A pair that abstains uses the last observed counts for its bill. The report separates those filled-in forecasts from forecasts the model actually issued, and compares split, unsplit and persistence on the same receipts.

On the 8,640 scored minutes, **no split was admitted**. Allowing splits and forbidding them gave identical delivered forecasts throughout. The exact model issued forecasts on only 4 minutes for classes 0/1 and 529 for classes 2/3. With persistence filling the gaps, both arms accumulated 100,489.167 jobs of absolute error, versus 100,364 for persistence alone. This test found no predictive gain from splitting these pairs; it does not establish that the arrivals lack other structure.

`cargo run --locked --offline --release --example stream_closure -- --horizons`
commits forecasts one, two, four, and eight ticks ahead. It reuses the same
recorded class pairs and adds two mixed component laws, a camera change, and
a concealed direction with an identical observed prefix. Planted directions
and edge times are scorer-only. Forecasts use the observations and chart
available at their origin, not a fit updated between origin and target.

Compare split and unsplit with persistence, the last-increment trend,
and the first validated full-rank chart held fixed. At each horizon the
report distinguishes retrospective support reconstruction, exact issued
predictions, and loss on all targets after filling abstentions with the
origin's last observation. Transition scores cover the first eight target
ticks after a planted edge. A change of basis alone cannot improve a
forecast for the same exact law.

The synthetic report also gives a ceiling: start with the generator’s native
state and advance its declared law, including any scheduled change of camera
or activation of a hidden direction. It counts forecasts issued **before**
an edge that land on or after it. This reference knows which continuation
was planted; the fitted arms do not. It enters neither model selection nor
the work comparison. The recorded Google counts have no known generator.

Both exact representations transfer to new seeds without refitting. In
the rolling comparison they issued the same forecasts at equal rank.
They both missed all eight eight-tick-ahead forecasts at the camera
switch, despite exact retrospective reconstruction whenever the plane
was identified. No split was admitted on either recorded pair at any
horizon. These results support testing for changes in the observed
dynamics, not treating a coordinate split as new predictive information.

### When a moving parent hides a change of rank

Run `cargo run --locked --offline --example stream_closure -- --rig`. A
synthetic root travels in a line and carries a marked hinge through
quarter-turns. Each receipt names its tick; the rig topology and camera
calibration are supplied, not inferred. The fit sees only past
receipts, not the phase or switch times.

Write $r$ for the root, $h$ for the hinge, $p$ for the endpoint, and
$v=h-r$ for the unit heading in the calibrated chart. Set
$J(x,y)=(-y,x)$ and $B(v)=[v,Jv]$. Read the child's local position
as $B(v)^\mathsf T(p-h)$. Predict each chart before seeing the next
receipt, then reconstruct the complete tuple with
$h'=r'+v'$ and $p'=h'+B(v')u'$. The transpose is the inverse only in
the calibrated orthonormal chart. Reread a sheared, translated camera
through its declared inverse; subtracting world positions is not
sufficient to recover a local reading. A stale hinge or hidden endpoint
cannot supply a child transition. The root can still learn from its own
fresh receipt.

The initial child location is constant even though its endpoint moves
in two world directions. In the next regimes its local differences
span a line, then a plane, then a line again. In the plane the local
transition is $(x,y)\mapsto(x+1,2y)$; after returning to a line the
translation changes sign without adding a direction. Each change is
checked on a fresh receipt. A span miss and an in-span forecast miss
are different evidence. This is neither a human-motion result nor a
proof that the same law applies at every scale.

The flat control fits one affine map on all six world coordinates at
once, with the same marked inputs, 16-tick window and suffix-probe
ceiling. Both score the whole tuple in calibrated units. A scored
abstention uses the last complete receipt for the aggregate loss only;
it never fills a gap in a learner's history. The report separates fit
probes, coordinate transport, persistent and outstanding forecast
state. A suffix fit is not a unit of CPU work across the two models.

On 81 targets, the stack issued 53 exact and 4 wrong forecasts and
abstained on 24; the flat fit issued 25 exact and 3 wrong and abstained
on 53. With abstentions filled, absolute error over all markers was
66,526 versus 132,805 calibrated units. After the lift the child
admitted rank two four ticks later; after the return it admitted rank
one three ticks later. The parent kept matching across both.
The stack tried 2,920 suffix fits versus 912 for the flat fit, so the
forecast gain is not evidence of a speedup. The two world charts gave
the same mapped-back forecasts and rank decisions.

#### Choose how many moving frames to use

Run `cargo run --locked --offline --example stream_closure -- --depth`.
The same calibrated rig now has a distal marker $q$. A flat affine
reader sees the eight world coordinates jointly. The intermediate depth
reads $u=B(v)^\mathsf T(p-h)$ and $s=B(v)^\mathsf T(q-h)$. The deepest
reader replaces $s$ with $w=B(v)^\mathsf T(q-p)$; its further frame
has origin $p$ and inherits the marked orientation $v$. Before each
unit-tick target it predicts $r,v,u$ and the chosen distal coordinates,
then reconstructs $q'=h'+B(v')s'$ or $q'=p'+B(v')w'$. It never gets
the target parent pose in advance. In this test the hinge-relative
motion cycles through three noncollinear points, whereas the distal
offset briefly obeys $w_x'-2=2(w_x-2)$ and $w_y=0$. On the plane
centered at the three-cycle's centroid, its linear transition $A$
satisfies $A^2+A+I=0$.

Selection uses completed exact world tuples. Three consecutive wins
over every shallower candidate authorize a deeper read; five consecutive
exact wins or ties authorize a shallower one. Missing markers neither
endorse a shallower depth nor supply a transition across the hole. A
stride-four subsample of 13 successive heading slots aliases the
quarter-turn to a single heading; the full window spans a plane. This
compares two reads of the same history, not independent samples. Support
rank is the dimension of the observed coordinate differences; stack
depth counts selected moving frames. Neither is the eight-coordinate
ambient dimension, the number of markers, or an estimated recurrence
order.

Every arm uses the same paid markers, one-tick targets and ceilings.
The dynamic arm pays to keep and validate all candidates, even ones
whose outputs it does not select. Selection prunes the issued model,
not physical storage. The report separates suffix probes, exact update
work, transformations and retained state from output accuracy and
world-coordinate error with a shared persistence fallback. It does
not equate one flat fit with one local fit.

On 85 targets the selector moved from flat to hinge, then distal, then
back to flat after tick 72. It issued 59 exact forecasts versus 31
for flat and 66 for always-deep. The selector tried 4,850 suffix fits;
always-deep tried 3,273 and had lower filled error. There is no case
here for replacing always-deep with the selector. The positive
result is that held-out readings support different depths at
different times; even during the missing distal read the unrelated
root and heading fits remain valid.

Changing which frame forecasts is separate from deciding when to sample it.
The fixed-topology `--rig-clocks` replay tests that second choice on
common physical targets.

A separate attachment check gives the observers two disjoint marker
pairs. The upstream observer forecasts marks at $r$ and $r+2v$; the
downstream observer forecasts $h+2v$ and $h+4v$. From those predictions
the midpoint and the two-unit extrapolation each predict the same
held-out $h$ without reading it. The deliberately mispaired downstream
trace traverses the same valid path one tick ahead. Report the
separation of the two predictions and each error against the held-out
marker. No agreement is forced by the forecast code.

The final `--depth` comparison holds the hinge and its attachment fixed.
The parent heading follows a quarter-turn $J$; the child calibration
$H(x,y)=(y,x)$ is supplied, not estimated. Once the first child mark
arrives, the transfer arm tries $H J H^{-1}$ using the parent's fitted
update. Its rival fits only the child's own transition. Both pay for the
same independent child fit so a rejected transfer can fall back without
relearning the parent. The first four forecast targets are reported
separately from the full run. Both use the same last-world-tuple fallback
and count coverage before filling. A child can traverse the same four
positions in reverse: the first wrong transported prediction revokes
sharing, not the attachment. The extra map applications are charged;
no saving from discovering a calibration or skipping a fit is assumed.

**Can the reader stop paying for an inactive fit?** Run
`cargo run --locked --offline --example stream_closure -- --cold-depth`.
The fixed-distal reader and the always-warm selector are the controls.
The cold selector uses the same candidate models and release thresholds,
but five exact forecasts from a shallower selection discard the distal
fit and its local window. A later complete tuple that contradicts the
selected forecast (or its last-tuple fallback) buys a twelve-tick trial;
the parent charts stay live. A gap cannot trigger a restart from unseen
coordinates. Compare starting empty against rereading up to three recent
complete poses. The price includes their storage, retrieval, calibration,
coordinate transforms and refits; startup predictions count even if wrong.

The four tapes change the length of a rigid dwell, the duration of deeper
motion, or the visibility of the distal marker. The runner prints the extra
base cost and retained coordinate-time saved against each control. Their
ratio is the break-even rent per rational word per tick under the stated
tariff. On the long rigid dwell, starting empty
saved 1,956 word-ticks and 120 fit probes versus keeping every fit warm,
with the same filled error (276). Backfilling three poses cost twelve
marker rereads without improving that error. On six-tick alternations the
retirement criterion never fired. **Keep fixed distal on these four tapes**:
it used at most 178 retained words, versus 436 for the selectors, and had
lower filled error on every tape. Retirement saved state over time, not
the peak capacity needed when the full selector was live.

The last `--cold-depth` panel asks a different question: must the whole-body
affine fit stay warm? **Challenge** keeps the fixed-distal predictor learning.
Only a complete pose that contradicts its issued prediction buys a whole-body
trial. A refusal or a missing wrist cannot start one. The challenger may
reread one previous complete raw pose and fit for twelve target ticks.
Two consecutive correct whole-pose predictions that beat the distal output
(including persistence) admit the flat map. It then keeps its coefficients
and latest input without fitting new suffixes. A missed or unobservable
prediction, or five correct ties with distal, releases it. There is no live
shallow-wrist chart or permanent whole-body shadow in this arm.

The four controls use one rule and the same marked receipts. The root makes
quarter-turns. In the world-affine regime the distal displacement contains
the root’s horizontal coordinate: the same local displacement can have two
different successors, although the whole tuple determines the next wrist.
Rigid motion omits that term; the gap hides its onset; the return restores
the old law. Compare wrist L1 over all 95 targets, including cold starts
and refusals, against both fixed distal and the warm selector. Peak and
word-ticks are retained rational coordinates, not reserved allocator bytes;
fit work and raw-marker rereads are reported separately.

| Wrist L1 over all targets | Fixed distal | Warm selector | Paid challenge |
| --- | ---: | ---: | ---: |
| World affine | 222 | 18 | 24 |
| Rigid | 8 | 8 | 8 |
| Gap over onset | 214 | 37 | 214 |
| Return to local law | 130 | 25 | 27 |

For example, under a cap of 256 live rational words and a wrist-error
budget of 30 on the world-affine tape, only the challenge qualifies:
it used 251 words at peak and 3,402 flat arithmetic operations, versus
378 and 347,275 for warm. Its first selected world forecast was six
ticks after the contradiction; the five intervening targets cost 15 wrist
units. It reread four markers. On return it dropped the flat model
without restarting the distal learner. On the rigid tape the raw-pose
buffer cost eight extra live words for no gain. When the gap hid the
onset, there was no complete contradicted forecast on which to open a
trial. Keep distal for the rigid case; a strict miss-triggered challenge
does not replace continuous learning if refusal itself is the only warning.

**Can paid refusals justify a trial?** The `Refusal` rows of the same replay
let five consecutive refusals from a previously successful distal predictor
buy a whole-body trial. Each refusal needs a newly delivered complete tuple.
A gap or an issued forecast breaks the count. Everything else, including
admission, is unchanged. All three arms have the same 96 flat update credits,
one prior raw tuple available for a restart, 376 delivered marker reads and
95 wrist targets. Replaying an archived tuple costs a credit and four marker
rereads. The warm arm spends all 96 credits, including gap deliveries that
clear its fit. A credit bounds the number of updates, not their arithmetic.

| After eight missing wrists | Wrist L1: strict / refusal / warm | Refusal trials / admissions | Ticks to fourth consecutive exact wrist issue: strict / refusal / warm |
| --- | --- | --- | --- |
| Hidden onset of world-affine law | 214 / 52 / 37 | 1 / 1 | none / 13 / 8 |
| Original rigid law unchanged | 24 / 24 / 28 | 0 / 0 | 6 / 6 / 8 |
| External signed wrist inputs | 169 / 169 / 165 | 4 / 0 | none / none / none |

Delay starts at the first complete post-gap tuple, not the unobserved onset.
On hidden onset the refusal policy saves 162 wrist-error units over strict.
One start, four rereads, 15 extra fit probes and 3,036 flat operations cost
3,060 at the stated unit prices; it also retains 2,730 extra word-ticks.
With word-tick rent \(r\), the trial pays when one wrist-error unit costs
more than \((3060+2730r)/162\). Warm has lower error still, but peaks at
369 words versus 237. On the external-input control, either sign is legal
after the same history; the replay scores one fixed sign tape. Both trigger
rules bought four trials and admitted none. No run of refusals identifies a
new law by itself.

#### Check transfer on measured marker motion

Prepare `motion` with the [recording guide](../README.md#replay-recordings) and use
the printed directory as `DIR` in
`cargo run --locked --offline --example stream_closure -- --human-motion DIR`.
You can also pass your own directory with all three files.

The replay does not fetch data. Use `--rig` or `--depth` for generated controls.
This compares one-step forecasts for four **measured** optical markers, not
joint positions reconstructed from the same kinematics that forecast them.
The rig's flat affine fit, local chart fits, world reconstruction and
exact-match depth selector receive the same packets as persistence and
constant velocity. Each trial resets the models; `stw1` is the calibration-side
contrast, and `stw2` is held out. No coefficients or thresholds were tuned on
`stw2`. Its online fits may use the earlier *delivered* portion of that trial.
Only the scorer sees the withheld coordinates; velocities never cross a
missing tick. The scorer reports mean planar L1 error in millimetres per
visible marker, coverage before common last-delivered fill, and the resulting
filled error. Its speed-change bin uses a change of at least 5 mm in successive
50 ms L1 displacements of the rear anchor, not a fitted gait label. The gap
stress withholds sample indices 40–43, zero-based, from every arm; it reports
those targets and the next two recovery samples separately.

The frame anchor is `RPSIS`, its heading is the nearest signed cardinal
direction of `RASIS-RPSIS` (X wins ties), and its measured separation is
forecast independently. The hinge chart expresses `RFLE` and `RFAL` from
`RASIS`; the distal chart expresses `RFAL` from `RFLE`, using the same
parent heading. Recomposition uses only forecast anchors and heading.
Cardinalization changes the local basis, not scale or marker length. These
are supplied marker correspondences and offered frames, not anatomical
discovery. The learned arm pays for all candidate fits, even when the
selector stays flat. Suffix probes on bounded histories, model/history
words, settled chart update terms and measured frame transforms are separate
units, not claims of equal work. The forecast law is an affine map fitted
to earlier point pairs and tested at the next receipt.

The replay reads `stw1.txt`, `stw2.txt` and `stw3.txt` from the supplied
directory. In the shared cache, `corpus path target/replay motion` gives
that directory. The extracts are from
[Perera, Hussain, Khant, Agape and Gouwanda, *Human Sitting to Walking
Transitions: A Motion Capture Dataset*, v4](https://doi.org/10.26180/24515092.v4)
under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). To prepare the extracts,
take `S01/Mocap/stw1.c3d`, `stw2.c3d` and `stw3.c3d` from
[S01.zip](https://ndownloader.figshare.com/files/43079680) (MD5
`4f3db78f67450e45c022b4f7a4d16567`). Keep source frames 13, 23, …, 1133
at the recorded 200 Hz. Read the C3D point data (`c3d` 0.6.0) in marker
order `RPSIS`, `RASIS`, `RFLE`, `RFAL`, with one row per frame in that grid.
Write source frame number followed by each marker's X and Z millimetres,
rounded to nearest integer (ties to even). A negative C3D residual or
nonfinite coordinate becomes `. .`. All sampled markers are present in
`stw1` and `stw2`; `stw3` starts after the first two sample times.
No trial fills gaps, aligns to future poses or rescales coordinates in
preprocessing. These planar measurements do not establish identity,
clinical condition or population effects.

On the unmasked held-out trial the flat, fixed-deep and learned arms issued
on 60 of 448 marker targets and never issued in the speed-change bin.
After common fill their ordinary/speed-change errors were 18.26/43.55 mm,
the same as persistence to two decimals. Constant velocity reached
3.63/8.88 mm. The selector never left flat yet spent 7,415 fit probes,
versus 1,350 for flat and 4,745 for fixed-deep. The four-sample mask landed
in a nearly stationary span; within the gap/recovery bin, persistence and
velocity filled errors were 0.21 and 0.25 mm, respectively. This replay
does not support spending extra fits on hierarchy.

The same command also tests a bounded-error displacement fit. Its tolerance
is the upper median one-step velocity residual on `stw1`, in planar L1 mm
per marker. Three consecutive readings are required: if successive
displacements agree within tolerance, issue their average plus the latest
position. Compare that rule in world and distal coordinates, then compare
two selectors on those same forecasts: exact packet match versus smallest
filled error at the last fully settled paid comparison (ties keep the arm).
A fitted displacement is a forecast, not evidence of a new rank.

`stw3.c3d` starts at frame 26, so write four `. .` pairs for frames 13 and
23. Those markers remain missing when scoring. The trial, mask, tolerance rule,
fit and comparison were fixed before extracting the third repetition.

**Keep constant velocity on the third walk.** With tolerance 1 mm, the
bounded flat fit issued on 244/444 measured marker targets, versus 60/444
for exact flat; filled errors were 17.245 and 17.718 mm. The error-selected
local/world arm reached 17.215 mm on 210 native issues, charging 432 fit
probes per candidate and 110 paired settlements. Velocity issued on 436
and reached 3.495 mm. All arms could fill 440 targets; the first four
had no previously delivered marker. The mask left the conclusion unchanged
(velocity 3.509 mm; error-selected 17.228 mm). More native coverage here
did not establish more directions of motion or a better predictor.

#### Learn when to read each moving frame

**Must a reacquired clock earn another forecast?** The `Readmission` rows of
`--rig-clocks` compare two forecast rules on the same purchases. Both use the
two-channel read scheduler below. After a contradiction, the immediate rule
can use the last surviving period and phase at once. The confirmation rule
waits for that candidate to predict a **later paid pulse** correctly (a later
quiet read for the silence candidate). Consensus among several survivors and
initial startup are unchanged. An incorrect prediction on an unpurchased tick
is counted by the scorer but cannot reset either reader.

Compare issued errors and coverage with whole-marker loss over *all* ticks.
Withholding uses the same last-paid-value fallback; it can delay useful
forecasts after a genuine change or return. Intermittent motion has no single
correct recovery period. The replay still charges every wrong issued forecast.

`cargo run --locked --offline --release --example stream_closure -- --rig-clocks`
keeps the marked rig but changes what the reader can buy: one complete pose
in each four-tick frame. A parent heading pulse and a child displacement
pulse can have different schedules. In each channel the reader retains
silence and all pulse trains with periods 2 through 8 and every phase
consistent with its paid readings since the last contradiction. It issues
a coordinate only when the remaining candidates agree on that tick. The
operator is the periodic shift; exact agreement identifies a rhythm only
within this finite family.

One adaptive clock chooses a read time using the less resolved channel;
two clocks vote on that same read using both channels. Both favor times
that divide surviving candidates and, after identification, check expected
pulses. Two preset calendars alternate as a control. All arms predict on
all 256 physical ticks, including ticks they skip. Absolute error uses the
last paid channel value (initially zero) wherever the reader abstains, then
reconstructs the three world markers. Coverage is reported separately.
The changing-rate run prints the proposed periods and phases, read times
around the switch and delay until both new rhythms are identified. No
switch tick, period or phase is an input to the reader.

### Scalar session controls

**Scalar session scoring.** The first 16 slots warm each reader. Score each later measurement by absolute error capped at 16; abstaining costs 8. Compare persistence and a trend that uses the last increment only when the last two increments agree (otherwise persistence). For size, encode **all** slots, including warmup and gaps. The replay decodes the model, raw64 and delta payloads and checks each against the input. Their bills include byte padding and the same modeled header (12 bytes plus the source, unit and cadence strings); that header is not serialized. A win requires strictly lower loss than both forecasting controls **and** fewer bits than both coding controls. Otherwise keep the simpler winner or report a tie.

Throughput times forecast and update, including ranking and gap resets, not setup, I/O or scoring. Lag counts ticks from a planted switch to the first correct forecast; only the scorer knows the switch locations.

On the switch-and-return control, the bank took eight ticks to recover each time and paid 118 loss units versus 480 for persistence. That win does not choose either a predictor or an encoding for a new stream. Use the [paired synthetic controls](session.md#can-the-better-forecast-take-more-bits) to see decisions that disagree.

**Optional acquisition.** The [host replay](../../examples/session/probe.rs) starts with two zero sums from the same source. Another total cannot distinguish alternating `+3,−3` from silence; at both two- and four-tick scales they coincide. A fine-slot request specifies the source, tick, unit, aggregation span, deadline and price; a matching receipt enters a separate session on the original clock. A missing reading leaves both possibilities open. At the requested slot, measured `0` selects silence, `3` selects alternation, and `7` contradicts both. Without a host, with no budget, or after expiry, the coarse evidence stands. Equal fine histories still cannot distinguish their latent generators. Neither a fitted model nor a request authorizes an external read.

**Paired meter counts and a fine-slot alarm.** Run
`cargo run --locked --offline --features experimental --example session -- --meter`
or append a file with one signed count or `?` per line, up to 65,536
slots in one epoch. Longer inputs are rejected before replay. The sender reports
the exact sum of each aligned pair. The pair alarm asks whether that sum
exceeds 8; the fine alarm asks whether a selected slot exceeds 4. The
built-in tape switches from `1,5` to `3,3` and back. Both pairs total 6,
but the second slot changes its answer. A pair of signed `i64` counts
can sometimes settle the fine alarm: intersect the word range with the
possible complements of the known sum. If both answers remain possible,
the desk asks only for the selected slot, not its sibling.

This [wire replay](../../examples/session/meter_wire.rs) sends a five-byte
epoch/slot/span address in each request, and repeats it with a one-byte
value tag in each reply. Ordinary counts and sums use eight payload bytes;
out-of-word pair sums use sixteen and missing values use none. Each
four-slot built-in phase sends 56 bytes for native readings, 28 for
totals only, or 66 for totals with both requested fine answers. The
last policy loses to native transmission at this demand rate. These
are bytes in the example's serialized packets, not network framing costs.

The host supplies the source identity, count unit, current epoch, fine-read
permission and arrival times. Before both slots have been sampled there
is no pair to send; an odd final slot can still be requested directly.
No forecast is assumed to survive an unannounced change. The receiver
starts with no reading for each address; a missed deadline, incompatible
stamp or absent sample is not a measured zero, and a reply cannot revise
an issued alarm. Replay the stamped cases with
`cargo test --locked --offline --features experimental --example session meter_`.

For a fixed menu of sum and contrast alarms, [keep the answers instead
of the counts](session.md#which-alarms-survive-after-the-meter-closes).

**What does it cost to stay ready for change?** Run `cargo run --locked --offline --release --features experimental --example session -- --recovery`. Three synthetic streams share 24 fours. The next 24 stay quiet, alternate 12 and 4, or rise from 5 to 28; the final 24 return to four. Slot 38 is missing and every policy misses the deadline at slot 54. No policy sees a change label, gets a free training prefix, or buys another reading.

Compare persistence, a zero fallback, a fixed two-tick lag, the causal trend and the existing law bank. Three switchers toggle between persistence and lag-two on a published miss: **hot** retains the second word, **restart** collects it again, and **salvage** reuses the previous persistence word when switching. Every slot pays capped absolute error or 8 for missing, late or withheld service, never twice. By default each distinct prior word retained for a decision costs another sixteenth; `--recovery 0` removes that charge without changing forecasts. The word count is not a byte or runtime measurement.

The report counts fresh observations to the first contradiction of the old continuation and to two consecutive exact, on-time predictions. These are different clocks; refusal is not recovery. It prints each phase’s excess bill over persistence, retained word-slots, quiet false switches, and the change prevalence at which keeping a second word pays. Prevalence is a sensitivity parameter, not estimated from three fixtures. A separate [36-tick handoff](../math/sensing/fits.md#when-can-a-sensor-shorten-its-forecast) checks the cost of withholding using its original tariff.

**When an action changes the next sample.** Run `cargo run --locked --offline --features experimental --example session -- --feedback`. The [paired plant](../../examples/session/feedback.rs) forks after the same three marked readings. Both policies face one two-unit actuation budget and the same unseen disturbance tape. Hold never writes; the responsive arm buys one reduction when its causal forecast reaches four. Each branch generates its own future readings. With an effect of two, the bills are **6 for hold and 4 for responsive**; copying the acted-on receipts into the hold arm falsely gives hold a bill of 2. The first conditional forecast misses by one in both arms: forecast error is not the action's payoff. With zero action effect the readings coincide and hold wins 6 to 8. A historical log with only one arm refuses comparison; the constructed plant is not a claim about real interventions.

The passive receipts `[3,5]` cannot tell the two plants apart, even if the
caller has both ticks. At budget 2, holding costs 6 in either plant, but
acting costs 4 in one and 8 in the other. Any rule using only those receipts
must make the same choice for both; neither choice is always cheapest. At
budget 1 the fee rules out acting altogether. That settles what the caller
can do, not what acting would have saved.

[Arora, Dekel and Tewari, §§2–3](https://arxiv.org/abs/1206.6400) likewise
score a comparator on its own action history in policy regret. Their
batching bound (Theorem 2) compares against constant actions. It needs
losses in $[0,1]$ and a nondecreasing regret bound against adaptive losses
for the base algorithm. A batch must exceed $m$ rounds, where each loss
depends only on the current action and the last $m$ actions. A queue with one pending job
can keep a longer memory: let an early command remove that job in one
branch, with no service in either branch for the rest of the window.
Every later action can match while the cost of the pending job still
differs. The paired replay supports its own comparison; it supplies
neither a queue memory bound nor a guarantee for batching.

## Start here: measure a file, transmit the summary, recover it

```sh
cargo build --locked --offline --release --example clock_packet --example summary_basis &&
cargo run --locked --offline --release --example relay -- examples/support/routing.txt &&
cargo run --locked --offline --release --example relay -- examples/support/routing.txt plastic
```

`relay` launches the two binaries built above. The sender encodes sums of adjacent cells of widths `10,6,10,6,10,6,10,6`; the decoder receives only `A` and `B` labels. Both clocks recover **`[599, 338, 635, 352, 671, 316, 635, 302]`** on the [synthetic input](../../examples/support/routing.txt), at their respective wire costs. Drop a label: `Negative control: Error: "invalid or unused word"`.

Try any file of at least 64 bytes. Swapping bytes inside one cell leaves its sum unchanged: the receiver recovers measurements, not bytes. Both ends need the same widths and clock. Ticks model wire cost, not elapsed time. [Packet format and controls](../research/recursive/summary-basis.md)

## Control a pool, then try to break it

```sh
cargo run --offline --release --example branch_capacity -- 30
cargo run --offline --release --example branch_capacity -- 13
cargo run --offline --release --example governor
cargo run --offline --release --example common_dial -- 2
cargo run --offline --release --example common_dial -- 8
```

1. Three branches request `[8,24,4]` while retaining `[6,6,2]`. At capacity 30 they receive `[7,20,3]`; at 13 the 14 committed slots cannot fit. Under a fixed cap two branches can exchange all four slots forever. [Admission](../research/handbook/capacity.md)
2. At 64 active slots the widths are `[32,16,16]`; at 128 they are `[111,14,3]`. Waiting to observe each move cuts overshoot from 9.7% to 1.2%. Proportional control settles faster (13 versus 33 ticks). Reverse the response and every policy reaches the wrong output of 24 against a target of 64. [Plant and scores](../research/recursive/governor.md)
3. A common scale can send `[16,4]` to `[64,16]` yet send `[2,8]` to `[8,32]` with the same measured error. Change the sensing delay from `2` to `8` and watch the critical gain fall. [Stability and uncontrollable ratios](../research/recursive/common-dial.md)

**Can two workers start with overlapping requests?** Run
`cargo run --locked --offline --example nested_slots -- --late`.
On targets with 64-bit atomics, the ten-slot split also shows
[which slots each worker wins and which it can retry](../research/handbook/capacity.md#can-both-workers-start-before-they-agree-on-the-middle).
Use `--help` instead of `--late` to choose another replay.

## Replay a real week of job arrivals

Prepare and link `trace` using the [recording guide](../README.md#replay-recordings) for the fixed-path weekly replays below.

```sh
cargo run --offline --release --example replay
```

**Does following the backlog save worker-minutes?** Replay seven days of Google arrivals, counting each job as one unit. Settings chosen the previous day still cost less on all six days, but with a three-minute warm-up waiting increases on three. A one-minute horizon with a ten-minute warm-up reverses the cost result. [Trace, fixed-pool comparator and model limits](../research/recursive/replay.md)

## Divide that week's pool among its job classes

```sh
cargo run --offline --release --example classes
```

**When is it worth moving a worker between classes?** Divide 24 workers among four queues. With immediate service, strict quota matches the undivided pool's wait. When moves require warm-up, allowing four workers of slack beats strict quota on the week; the previous day's width also wins on all six judged days at three-minute warm-up. Changing which class gives a worker can erase the gain. Too much slack or a smaller pool can make waiting worse. [Quota proof, donor rule and counterexamples](../research/recursive/classes.md)

## Split a fixed budget by forecast before the requests arrive

```sh
cargo run --locked --offline --release --features experimental --example demand_split
```

**Does forecasting beat repeating the last requests?** On sparse bursts, the forecast served 386 jobs against 244. On the Google week, sharing one method across queues served more jobs with fewer transfers than choosing separately. With 15 units, the first day's best fixed split stayed best over the next six days, but gave the fourth queue nothing. [Forecasts, transfer costs and frozen allocations](../research/recursive/demand/split.md)

## Size that week's pool and divide it, together

```sh
cargo run --offline --release --example together
```

**Does slack still help when pool size also changes?** At three-minute warm-up, width four beats every strict division on rent and wait under the carried sizing rule. Yesterday's width wins on both in all 18 trials with warm-up. Without warm-up strict quota matches undivided service. Removing sizing slack or changing the donor can erase the gain; width 16 can strand work. [Joint sizing and division](../research/recursive/matched.md#changing-size-and-division)

## Give the fixed pool the same widths and a limit on total waiting

```sh
cargo run --offline --release --example matched
```

**Does the saving survive a fairer fixed-pool comparison?** Give both sides the same choice of widths and pick the cheapest fixed pool that waited no more. The carried rule costs less at all four warm-ups but can need a higher peak. Across 16 follower settings at each warm-up, the follower costs less in 57 of 64 cases, including every horizon at least as long as warm-up. A shorter horizon can more than double the bill. Restricting only the fixed pool would overstate the wins.

Choose both settings the previous day instead: the follower costs less in all 24 trials but waits no more in only 17. [Weekly and day-ahead comparisons](../research/recursive/matched.md)

## Pick tomorrow's setting today, and see how far it lands from the best

```sh
cargo run --offline --release --example day_ahead
```

On a generated four-class week, compare yesterday's pick with today's best of 280 settings. The [recorded-week results and input recipe](../research/recursive/forecast.md#what-is-measured) are separate.

Compare [transfers](../research/recursive/forecast.md#from-the-whole-week-to-a-stream-of-another-size), [fixed settings](../research/recursive/forecast.md#one-setting-held-everywhere), [neighbouring stations](../research/recursive/forecast.md#holding-one-station-instead-of-its-neighbour) and [five-way selection](../research/recursive/forecast.md#the-five-stations-as-a-dial-with-known-ends). The [grid and tie rule](../research/recursive/forecast.md#what-is-not-shown) matter: winners can tie.

## Hold the pool back, then change its setting with the pool carried

```sh
cargo run --offline --release --example restraint
```

Compare 11 streams under 315 settings. With no warm-up, following alone starts **41,553** workers in the week; the least-cost spare band at a price of 16 worker-minutes a worker moved starts **970**. A spare band [reduced starts without capping each move](../research/recursive/restraint.md#how-far-a-pool-moves).

Carry workers and waiting jobs through a change: at price 16, never changing lands **6.9%** above the summed least cost, against **3.9%** for a zero margin. Compare [yesterday's pick with hindsight](../research/recursive/restraint.md#picked-the-day-before-by-kind), [waiting to switch](../research/recursive/restraint.md#a-setting-changed-with-the-pool-carried), [six-day totals](../research/recursive/restraint.md#leaving-a-station) and [bounding each step as well](../research/recursive/restraint.md#bounding-a-step-while-the-band-is-kept).

## Change the setting midway, take it back, or never stop changing it

Without arguments, `flux` runs a constructed worker-history comparison.
For recorded modes with fixed paths, [prepare and link only the inputs you need](../README.md#replay-recordings):
`trace`, `helios` or `nasa`. Flux never downloads inputs.

Google-only modes, including `--changes`, use `target/replay/trace/submits.tsv`.
Comparative menus can also need `helios/helios-earth.tsv` and the named July or
August weeks under `nasa/`, all relative to `target/replay`. `--unattended`,
`--unattended-facts` and `--reserves` accept an explicit one-count-per-minute path;
`--regroup seal`, `audit` and `cost` accept an explicit four-class path.

```sh
cargo run --offline --release --example flux -- --changes
```

Price each minute against a pool that always held the current band. On the [recorded week](../research/recursive/flux.md#one-change-made-midway), 11,520 changes sum to **0.189%** of the day after at a price of 16, yet 3,717 of them are a saving and one costs 10.94%. [Taking a change back](../research/recursive/flux.md#a-change-taken-back) or [splitting it into steps](../research/recursive/flux.md#one-change-split-into-steps-and-by-size) need not cost the sum of the separate moves.

Separate [how often to choose](../research/recursive/repeated-bands.md) from [how far back to look](../research/recursive/lookback.md). Four hours of history beat four-hour polling in all 16 cases when [minute-by-minute decisions were free](../research/recursive/review-clock.md).

The short report compares the chosen lookback with the best fixed station and the last minute alone:

```sh
cargo run --offline --release --example flux -- --unattended
```

The caller sets no policy numbers; the host facts are not inferred. Compare the [summed bills against three controls](../research/recursive/unattended.md#result), then inspect the **loss at long warm-up and high move price**. [Shadow maintenance and shared updates](../research/recursive/unattended.md#total-cost-beside-total-benefit) are counted separately; neither is CPU time.

```sh
cargo run --locked --offline --release --example flux -- --reserves
```

On Helios, the daily rule using reserves from 0 through 24 pays less than the lookback rule using five reserves. Give both rules the wider menu and **lookback pays less than daily**. [See which part of the saving comes from allowing reserves below seven](../research/recursive/reserves.md).

```sh
cargo run --offline --release --example flux -- --history
```

Two pools reach the same size from opposite directions. With a one-unit move fee, **six is cheapest after late growth, ten after shrinking**. Even two pools with six ready workers out of ten disagree if one cohort matures a tick earlier. Once all ten are ready, **holding costs 20 on every path**. [The two-tick bill and the memory it needs](../research/recursive/flux.md#can-the-same-headcount-remember-two-different-moves)

```sh
cargo run --offline --release --example flux -- --shapes
```

Does the throttle need all six memory lengths on oddly shaped inputs? Across 11 shapes and 16 hosts, **60, 240 and 1,440 minutes each match or beat the chooser’s worst gap**, yet **every single window loses somewhere** by at least one percentage point. [The upward step where holding is better](../research/recursive/lookback.md#does-a-spread-of-windows-buy-protection-against-odd-shapes)

```sh
cargo run --offline --release --example flux -- --depth
```

Does changing how fast a limit can change earn its keep? With a fee per change, **four levels beat three in 18 of 64 cases; five beat four in 11**. Persistent sixteenths change the whole-job count in **630 minutes**, canceling sixteenths in none. [See what reached the workers, and what it cost](../research/recursive/repeated-bands.md#does-a-fourth-or-fifth-level-earn-its-changes)

```sh
cargo run --offline --release --example flux -- --shared
```

Can a dispatcher learn anything when every pool holds? **All eight signs agree in 2/256 independent patterns, versus 256/256 aligned.** A readiness meter catches **256 common slowdowns but also rings on all 256 staggered slowdowns**. [Follow the reading, the notice and the first changed worker command](../research/recursive/repeated-bands.md#what-reaches-the-dispatcher-when-a-pool-does-not-move)

The same replay [prices dense and sparse readiness reports at the same deadline](../research/recursive/repeated-bands.md#what-can-be-omitted-without-losing-the-deadline). A zero can use fewer bytes; a missing site is not a zero.

```sh
(
  dir=$(mktemp -d) || exit
  trap 'rm -rf "$dir"' EXIT
  awk 'BEGIN { for (m = 0; m < 4320; m++) print (m < 2880 ? 20 : 60) }' > "$dir/counts.txt" &&
    cargo run --locked --offline --release --example flux -- --unattended "$dir/counts.txt"
)
```

Your own counts must mean jobs per minute. Two flat days then a tripled third: **2.70%** under the best fixed station per combination, the same as the last-minute rule in 15 of 16.

```sh
cargo run --offline --release --example flux -- --unattended-facts
```

Change one fact in the chooser's model, not in the pool that pays. Against a bill of **268782**, halving the assumed work per job adds **170167**; doubling it changes the bill by zero. [All six calibration checks and their units](../research/recursive/unattended.md#what-if-a-host-fact-is-wrong)

## Steer by surprise, and time each decision

```sh
cargo run --offline --release --example flux -- --surprise
```

Steering on arriving jobs billed **4,113,026** worker-minutes against **4,186,586** for holding. Steering on the bill itself cost **5,162,092** using raw surprise or **4,234,230** after subtracting expected bits. Comparing alternatives cost **3,806,943**, before charging for its eleven shadow pools. One recorded week, sixteen prices and warm-ups; the arrival rule beat holding in six. [Signals, timing and worst misses](../research/recursive/unattended.md#can-the-pool-steer-by-surprise-instead-of-comparing-alternatives)

```sh
cargo run --offline --release --example flux -- --exchange
```

One rate for all three signals costs **13,428,402** worker-minutes against **12,763,267** if each case gets its best tested rate afterwards. A different problem has a provable price for waiting: at a purchase price of four, drawing the purchase day cuts the worst expected cost ratio from **7/4 to 256/175**, but one unlucky draw can cost four times the ideal. [Observed exchange rates versus exact waiting odds](../research/recursive/exchange.md)

```sh
cargo run --offline --release --example flux -- --look-when
```

Use arrival surprise only to decide **when** to compare settings. The trigger used **1,773,728 shadow pool-ticks** against **1,773,904** for always comparing: restoring exact state consumed almost all the skipped work. A timer with the same number of looks and the same last look cost less in eight cases, more in four. [What catch-up costs](../research/recursive/unattended.md#can-surprise-choose-when-to-compare)

```sh
cargo run --offline --release --example flux -- --tick-time
```

A whole online decision made **zero allocations after startup**. Delaying both backlog and arrival readings by one minute raised the chooser’s bill from **3,806,943 to 3,914,907**. The command times each decision on this machine; an observed maximum is not a guaranteed deadline. [State, calls and lateness](../research/recursive/tick-time.md)

## Size a pool of real threads, then keep what helps

```sh
cargo run --offline --release --example flux -- --live
```

Real threads hash blocks; each tick waits for completion, so bills match the replay. On [two recorded days](../research/recursive/live.md#what-it-paid) the rule paid **39,045 against 38,980** for the best fixed band in hindsight. [Late readings](../research/recursive/live.md#where-it-stops-helping) cost up to **+10.87%**. `--live wall` instead measures [one host](../research/recursive/live.md#what-the-wall-clock-showed).

For the optional wall-clock trial, run `cargo run --locked --offline --release --example flux -- --hash-cap`. Does timing the hashes for every eighth job or every job change the worker cap chosen from elapsed time and completion count alone? Compare late and unserved jobs as well as cap choices. [An abstention is not a finding that no cap fits](../research/recursive/live.md#does-timing-every-hash-help-choose-a-cap). Results depend on the host.

```sh
cargo run --offline --release --example flux -- --live-facts
```

Give that rule three facts it lacked, each alone and then together, with nothing set by a caller. Told how many ticks its own starts took, it paid **42,322 against 45,084** on the slow host, the bill of the best band known afterwards. With shadow pools as late as its readings, sixteen ticks of delay cost **+5.52%** over the best band in place of +10.87%. Break it: counting the jobs due to arrive was dearer in **8 of 11 cases**, and a still input opened at exactly its arrival rate left the rule **13.69% above** a band that simply held. [Which facts were kept and what none of them repairs](../research/recursive/live/facts.md)

```sh
cargo run --offline --release --example flux -- --live-restart
```

When an external command put the pool at the right size, resetting the shadows once let it hold there: **23,040 instead of 26,195**. Replaying at every ranking tied that bill but needed **10,399,669 rather than 31,669 shadow pool-ticks**. [What the one-time reset isolates](../research/recursive/live/facts.md#does-it-help-to-restart-the-shadow-pools)

```sh
cargo run --offline --release --example flux -- --shadow-delay
```

Across six adjacent day pairs, making the shadow pools' readings as late as the real ones **cost more on four of six days at one tick**. At every delay from four through sixteen ticks it cost less on all six. The worst gaps to the best fixed band were **33.95% without aging and 24.28% with it**. [Delay sweep, including both one-tick wins](../research/recursive/live/facts.md#does-the-one-tick-loss-repeat-across-the-week)

```sh
cargo run --offline --release --example flux -- --live-kept
```

Put the four live changes worth keeping into one rule, each switchable, with nothing set by a caller. Over the eleven live cases it paid **0.82% more** than the best fixed band of each case known afterwards, where the rule as landed paid 4.97% more; over 54 cases, **3.09% against 12.08%**. Break it: on a host that begins one start a tick, with readings sixteen ticks old, it paid **62,009 against 46,593** for the same rule without the wider sizing menu, and over the 48 replayed cases taking that menu away alone saved **20,122**. [Which changes add up and which one interferes](../research/recursive/live/kept.md)

```sh
cargo run --offline --release --example flux -- --shadow-starts
```

Let each imagined pool queue its own starts. On the earlier worst case, knowing the true launch rate from the outset cut the bill from **62,009 to 48,888**. Learning the rate from completed starts instead cost **64,453**. The final estimate was right; the decisions were not the same. [What the queue explains, and why the wider menu stays optional](../research/recursive/live/kept.md#does-pricing-the-start-queue-fix-the-ranking)

```sh
cargo run --offline --release --example flux -- --three-kept
```

Measured starts, aged shadows and the reset together were **cheaper in 64 of 83 cases, tied in 13 and dearer in six** than the landed rule. All six losses came at one tick of delay; the **largest cost 295**. [All six losses, the single-change removals, and the default decision](../research/recursive/live/kept.md#should-the-three-become-the-default)

```sh
cargo run --offline --release --example flux -- --live-week
```

Run the same five rules for the whole week without a restart, on three hosts at four ages of reading. The three changes paid **1.63% more** than the cheaper alternative of each run known afterwards, the landed rule **12.26% more**, and the three were dearer in **none of the twelve runs**. With the pool emptied by an outside command each day, the reset was the one change that cost: **7,300**. [Two changes carry the week, and the reset does not](../research/recursive/live/kept.md#carry-the-pool-or-empty-it-daily)

```sh
cargo run --offline --release --example flux -- --shadow-resize
```

After an outside resize, asking the shadow pools for the new size rather than copying the real backlog **tied on all nine cold openings**. Over the week, it cost **876 less** than the full reset with daily openings at zero, but **4,349 more** at 64 workers. [Which shadow changes reached the real pool](../research/recursive/live/kept.md#ask-for-a-size-or-copy-a-state)

## Carry the rule to other streams and widen its menu

```sh
cargo run --offline --release --example flux -- --live-sizes
```

On ten streams the three changes stayed **within 2.14%** of the cheaper retrospective alternative only at about 4–15 jobs a tick. They cost **388.91% more** on the smallest stream. [Bills by size](../research/recursive/menu.md#what-each-stream-paid) · [Which spare counts ran out](../research/recursive/menu.md#the-count-each-stream-wanted).

```sh
cargo run --offline --release --example flux -- --live-measured
```

On ten streams from one recording, the **built-in counts transferred poorly**. Measuring arrivals helped in two different ways: **proportions of mean arrivals paid least overall**, but that rule **missed on the thinned stream**. Plastic powers of RMS arrivals had the **smallest worst stream gap**. [Bills by stream](../research/recursive/menu.md#bills-by-stream).

[Try a later class grouping after the minute counts are gone](../research/recursive/menu.md#keep-a-window-for-a-later-class-grouping). Seal the four recorded job counts per minute, then pick a pair of classes and recover the five rounded allowances from the archive. The walkthrough shows how to check the answers against raw data and compare what each layout costs to keep and read. This does not resize a live pool.

```sh
cargo run --offline --release --example flux -- --live-shifts
```

On streams with a step, ramp or surge, **built-in spare counts** cost most overall. Measuring **all past arrivals** helped, **the last day** helped more, and **the last 240 ticks** cost less still. That span was identified afterwards. [Bills by stream and hindsight comparator](../research/recursive/menu.md#bills-when-the-stream-changes).

```sh
cargo run --offline --release --example flux -- --live-forget
```

Across fifteen streams, ranking lookbacks on every bill cost less in total than ranking on yesterday’s bills or since the last change of lookback. On the stream with one busy day, [most daily bills tied](../research/recursive/live/kept.md#shorten-arrival-memory-not-the-bill-record), but savings offset more of the increases with measured reserves.

```sh
cargo run --offline --release --example flux -- --live-squared
```

Let the governor choose among eight whole governors the way it already chooses among bands. Ranking their last day of bills missed the retrospective alternatives by **15.82%** on its worst stream; choosing daily on all bills missed by **33.06%**. One governor measuring the last 240 ticks missed by **12.59%** at worst, and did less work. [Why the second level was dropped](../research/recursive/live/kept.md#should-one-governor-rank-whole-governors)

```sh
cargo run --offline --release --example flux -- --steady-spans
```

On the steady streams, recent arrivals gave the **lowest total bill** but a **larger worst stream gap** with plastic powers. [How both scores move on the same runs](../research/recursive/menu.md#do-hour-scale-spans-transfer-to-steady-streams).

```sh
cargo run --offline --release --example flux -- --generated-streams
```

On generated streams, the **240-tick span had the lower combined bill**, but a **day of history protected the worst single run** better. [Which recorded ranking transferred](../research/recursive/menu.md#what-carried-over).

```sh
cargo run --offline --release --example flux -- --live-stations
```

[Replacing rounded factors with exact stations](../research/recursive/live/kept.md#do-the-cubic-factors-cost-less) raised the total on the **changing streams**, **generated streams** and **steady streams**. The shift in the **worst stream gap** was small enough to pass the trial’s prespecified equivalence test.

```sh
cargo run --offline --release --example flux -- --live-hold
```

Let the governor rank a steady pool beside its bands. Sizing from the busiest hour helped on the prompting day but cost **34,148 more** over 83 cases. Ranking a size fitted to yesterday’s bill cost **36,330 more**; choosing it a day at a time cost **14,893 more**. Over the unbroken week the governor without holding was within **1.63%** of the cheaper alternative of each run known afterwards. [Compare the fits and the cost of waiting](../research/recursive/live/kept.md#when-does-holding-still-pay)

## Give the governor a work allowance and its caller's prices

```sh
cargo run --offline --release --example flux -- --allowance
```

Give optional control work a finite allowance that the caller owns. At a sixth of the full work, flat missed the unmetered Flux chooser by **1.33%** on its worst run; checking one more alternative each day missed by **79.82%**. The zero-cap arms ran no optional pool steps. In the tour, depth two tied flat at **9.09%** with 18 units; depth three, allowed to learn only from hints it paid for, missed by **27.27%**. No tested cap favored recursion. [Measured work and verdicts](../research/recursive/allowance.md)

```sh
cargo run --offline --release --example flux -- --live-prices
```

Tell the governor what its caller pays for a worker held, a job waiting and a start begun. Compared at the same prices, the informed governor paid less in **14 of 15** pairs and at least 1% less in **12**. The one increase was 0.19%. It saved **32.79%**, **34.97%** and **37.43%** where holding is cheap beside waiting and starting. Even told, it stayed **19.29%**, **28.63%** and **39.83%** above the cheapest alternatives there: the prices change which band it chooses, not which bands it can try. [What a price can and cannot move](../research/recursive/live/prices.md)

[Should the reserve counts change with those prices too?](../research/recursive/live/prices.md#should-the-prices-change-the-reserve-itself) Wider reserves helped when keeping workers was cheap. Neither square-root rule nor plain proportional sizing passed the test across prices.

## Answer late readings, slow starts, long jobs and a surge

```sh
cargo run --locked --offline --release --example flux -- --live-clearing
```

Adding startup time to reading age raised bills by **24.20%, 4.77% and 20.29%** on changing, generated and steady streams. [Fewer starts left more work waiting](../research/recursive/live/kept.md#a-stable-scalar-loop-can-cost-a-pool-more).

```sh
cargo run --offline --release --example flux -- --correct-backlog
```

Estimate today's backlog from the delayed count, expected arrivals and the workers held since. The estimate **helped in 16 of 20 cases at one tick of delay**, but with sixteen-tick-old readings in the real-thread example it **raised starts from 240 to 7,215** and increased waiting. [Costs by reading age and why the estimate stays off](../research/recursive/live/kept.md#does-subtracting-recent-capacity-correct-a-late-backlog)

```sh
cargo run --offline --release --example flux -- --start-limits
```

Limit only how fast the real pool recruits. On the work clock, queued starts cost **44,745 with the measured limit against 45,079 without it**; holding 25 workers was cheaper than either. With ordinary three-tick starts, **doubling won by 21** over leaving growth unrestricted. `--start-limits wall` instead times actual table builds and prints three rotated passes, including late ticks; its figures are not tour checks. [Why fewer starts did not reduce waiting](../research/recursive/live.md#can-limiting-new-starts-prevent-a-recruitment-spiral)

```sh
cargo run --offline --release --example flux -- --start-drift
```

When start times rose from three ticks to ten over the day, the full history paid **40,694 against 40,828** using only the last start. No tested window improved the bill on any of the seven host cases. [What a faster estimate does and does not buy](../research/recursive/live/facts.md#when-start-times-drift)

```sh
cargo run --offline --release --example flux -- --sessions
```

Let jobs keep their workers. With a mean of four ticks, the best once-sized pool beat the rule on **both fixed and uneven sessions**. The worst gap to a fixed band was **+5.10%**. The recommended measured governor did no better: on fixed sessions it paid **10.75% more** than the pool sized for day one's busiest hour. Knowing every arrival in advance, the oracle pays **32,420** for one-tick jobs, exactly, against the rule's 39,045. For fixed four-tick sessions it pays **at least 175,539** against 243,308. [What the unfinished-job count hides](../research/recursive/live.md#when-a-session-keeps-its-worker) · [what the oracle knows](../research/recursive/live.md#what-if-the-scheduler-knew-tomorrows-arrivals).

```sh
cargo run --locked --release --example flux -- --grow-shrink
```

Watch real worker threads take on a day with four times the usual arrivals, then shrink the pool when the surge ends. With no settings to enter, the measured rule held **22.0, 85.4, then 26.3 workers** on average before, during and after the surge. Its bill was **3.24% above** the cheapest comparison known afterwards; the built-in rule paid **16.58% above**. [Read the hourly chart and the bill](thread-pool.md#follow-a-surge-and-recovery) Then read [what the governor trials found](../research/recursive/governor-account.md): what held, what was dropped and which governor to use.

## Keep serving instead of emptying the queue

The [continuous-service study](../research/recursive/soaked.md) keeps work waiting, charges for refusals and leaves the final queue in place. Compare policies *within* each host; a finite pool owes different service.

```sh
cargo run --offline --release --example flux -- --soaked
```

At readiness three and movement price four, five settings tie at **5,120,896 under capped clearance and 6,002,919 under the external range**. Compare [oracle gaps](../research/recursive/soaked.md#how-far-is-each-open-host-from-the-oracle), [closing for an hour](../research/recursive/soaked.md#what-did-closing-for-an-hour-buy) and [wider class cuts](../research/recursive/soaked.md#can-branches-still-save-rent-by-following-their-queues).

```sh
cargo run --offline --release --example follow -- --soaked
```

The [file workload](../research/recursive/follow.md#what-is-measured) uses generated text. Compare rent only after matching waiting, refusals and outstanding work in open service.

```sh
cargo run --offline --release --example matched -- --soaked
```

Searching over both staffing and division, the whole-week pair pays **84,960 each** with readiness three. Yesterday's pair still matches service on only **five of six** open days.

```sh
cargo run --offline --release --example day_ahead -- --soaked
```

Each stream starts with **100,801 supplied jobs**, not measured arrivals. This run uses generated minute counts; see the [recorded-input procedure](../research/recursive/soaked.md) for the measured comparison.

```sh
cargo run --offline --release --example restraint -- --soaked
```

At movement price 16, the same next-day comparison hits **131/264 finite and 264/264 open**. An exact tie does not establish forecasting skill.

```sh
cargo run --offline --release --example restraint -- --soaked-pairs
```

The narrow grant erased distinctions even between separate growth and release limits: at readiness ten and move price sixteen, **one finite pair was cheapest and all 100 open pairs tied**.

```sh
cargo run --offline --release --example flux -- --soaked-flows
```

Immediate release costs **6,924,606**; staging can leave 222 jobs outside the service queue. A fixed peak-hour request bills **5,759,759 vs 6,002,919** for the chooser. At the recorded eight-tick opening, holding ties the least achievable jerk and bill at **zero jerk and 4,788**; that is not a whole-week optimum.

## When is a forecast worth sending?

Start with three constructed minutes: should you pay to tell a colleague the mix of jobs has changed?

```sh
cargo run --offline --release --example notice -- --guide
```

Before minute two, the forecast is **1, 13, 1 and 1 parts out of 16**. That minute costs the receiver 16.00 bits under equal shares and 2.40 under the forecast. The 13.60-bit gap is already spent. It triggers a notice before minute three at a price of 1 bit but not at 16.

Only after minute three can we compare totals. Sending at 1 bit costs **41.83 bits against 44.00 for holding**. At 16 it would cost **56.83 bits**. Append `4`: the rule sends but holding costs less. These are modeled costs, not measured traffic.

With the [prepared Google trace](../research/recursive/replay.md#the-data), follow the forecast to the desk that assigns eight service slots:

```sh
cargo run --offline --release --example notice -- --battery
```

Exchange two job labels halfway through the first recorded hour. The total cannot see it: **10 jobs either way** in the first changed minute. At 16 bits per notice, the four desks hear after **4, 5, 7 and 8 minutes**. At minute 39, the last desk assigns **3, 0, 1 and 4 slots** instead of 3, 3, 2 and 0 in the unchanged copy. The priced chain serves **324 jobs versus 293 for holding**. Let each desk learn from all past offers and the last serves **356 without notices**. Append `4096` to silence the priced chain. [What the bills leave out](../research/recursive/notice.md#from-a-forecast-to-eight-service-slots).

When a class fills its slots, completions alone cannot tell whether anyone was turned away. Run `cargo run --locked --offline --release --example notice -- --slots`. On the recorded week, directing one intake bit matched cycling and served fewer jobs than always asking about A. All three desks could freeze their grants after day one without changing service on that recording. [Why matching Fixed A on every continuation still requires timely probes](../research/recursive/notice.md#can-one-more-reading-put-a-slot-to-work).

Can each part decide when to keep a slower history?

```sh
cargo run --offline --release --example notice -- --scales
```

Eight whole jobs arrive per tick. A quarter-job shift between classes persists, cancels, or changes sides. On the returning shift the two pairs start and discard histories separately: **47 block updates versus 90 with one global switch**. But keeping only a fractional remainder serves the same **382 jobs with 78 job-ticks waiting** as the local rule, without starting any slow history. [What creating a scale cost](../research/recursive/notice.md#when-should-a-part-keep-a-slower-history).

For the full week:

```sh
cargo run --offline --release --example notice
```

With no separate threshold to tune, the loop sends when its balance reaches the notice price. On the recorded week it bills **242192** bits at a price of 1 against 300662 never sending and 250909 always, with 1006 notices for 10060 revisions. But at a price of 4096 one notice after the first day bills 259386 against the loop's 265547. This is a proxy in bits, not a measurement of any agent's surprise. [Comparisons](../research/recursive/notice.md) · [Class reversals](../research/recursive/notice.md#what-the-command-prints) · [Host and receiver bills](../research/recursive/notice.md#who-pays-less-for-a-better-forecast).

Can the receiver learn when to send? At 4096 bits a notice, following competing thresholds costs **265289 bits against 259386 for sending once**. The recorded-week receiver kept 13 shadows and changed leaders five times. [Threshold replay and bookkeeping](../research/recursive/notice.md#does-following-several-thresholds-fix-the-expensive-notice)

## Pick a number with nothing known and see how badly it can miss

```sh
cargo run --offline --release --example blind
```

The [blind comparisons](../research/recursive/blind.md) ask two different questions: **which default wins each pick**, and which has the **smallest worst miss across picks**? Excluding circle placement changes the latter answer to doubling. With unknown class order an even split protects against a bad ranking; limiting a pool to one worker per step beat scaling it by a ratio. Keeping every memory length reduced forecast error but increased updates. Starting allowance and review spacing are choices in workers and minutes, not ratios.

```sh
cargo run --offline --release --example blind -- --fickle
```

When both sources reverse every minute, holding cost less than following the reversals with one-minute-old readings. On this actuator **41:31 makes every move plastic makes**. [Change the reversal rate, the delivery speed or the direction of the second source](../research/recursive/fickle.md).

## Recommend the next job class with no rate to tune

```sh
cargo run --offline --release --example blind -- --recommend
```

On the recorded week, doubling used more bits than the best fixed rate chosen afterwards, but made fewer wrong picks than a falling rate. Track model updates alongside the [daily worst misses in bits and wrong picks](../research/recursive/recommend.md); they measure different costs.

## Choose the next reading

The [review clock](../research/recursive/review-clock.md#should-the-chooser-schedule-its-own-next-review) compares Google and Helios jobs.

At one read per minute, should a clock choose the reference count or the channel to inspect? [Phase lookup versus choosing the next reading](../research/recursive/phase-read.md) separates the two on a week of public cluster counts with generated load changes.

```sh
cargo run --offline --release --example local_probe
```

Can one follow-up locate a change? With one known fault and aligned counts, choosing the next probe distinguishes **8 signed cases** against **6 distinct fixed-pair transcripts** (only 4 uniquely identify a fault). Two fixed overlapping intervals also distinguish all 8. On the synthetic held-out mix, conditional probes located **121 of 388** signed changes in 672 reads; rotating leaf reads found **202** in 928 reads under the same three-slot cap. Neither made a false signed claim. A flat conditional rule matched the nested rule read for read. This tests what a completed window lets a reader identify, not whether past changes predict future ones.

**What if the field moves during the scan?** On a prime ring of at least five sites, [one bit from the first strip](../research/cameras/algebra-atlas.md#which-second-scan-separates-motion-of-the-pickup-from-motion-of-the-pattern) saves a pass when recovering a nonconstant binary pattern and its velocity. Only the next starting site depends on the data.

**Can a moving pickup separate a pressure step from a bad reading?** Run `cargo test --locked --offline --example local_probe paid_chamber_footprints -- --nocapture`. Two pickups sample signed pressure amplitudes at the centers of the two intervals of a periodic unit chamber. The online estimate is their width-weighted mean square; the target for the next frame is whether the true spatial mean square exceeds \(1/4\). A sustained drive \(p(x)=\cos(2\pi kx+\theta)\) gives \(1/2\); in its paired silent chamber an instrument transient supplies exactly the same two onset readings but the true energy is zero. The centers are half a period of the chamber apart, so their squared samples alias for integer harmonics. A different cut changes the sites, not the underlying field.

Each policy has the same 12 frames, at most two reads per frame and two remounts per trace. The short and long plastic cuts put their smaller cell at \(\rho^{-3}\) and \(\rho^{-5}\). Compare both fixed cuts, fixed halves, an immediate confirmation on the other cut, a two-reading hysteresis control, and the immediate rule on ordinary half/quarter cuts. A remount uses the whole next frame: both sites move and the last decision is stale. Rules and tariff are fixed before scoring five harmonics at eight phases each. No rule receives the mode or fault label. From onset onward, an incorrect next decision **or a still-indistinguishable pair** costs eight; a reading costs one per site, a reassignment two per site, a stale site one per frame, and a reversal within two frames one extra. The replay reports worst loss over harmonics and pooled loss, total resources, remounts on silence, and ticks to first correct decision after paid observations diverge (censored at the end, failures counted separately). These are synthetic costs, not microphone performance.

## Fork a file into workers and put the answers back

```sh
cargo run --locked --offline --release --example fork_views -- examples/support/routing.txt
```

Workers mark repeats in disjoint subsequences and finish in order `3,1,0,2`. All 64 bytes and 18 repeat tags return to source order. Keep only outputs and counts, and `a!` and `!a` become indistinguishable. [Routing bits and space cost](../research/recursive/fork-views.md)

## Send the address, not the event log

Both ends know the schedule: start even and issue one unit per tick. The weights A:B are `1:3` for eight ticks, `0:1` for four, then `1:0` for two. Send A’s zero-based grant number. On the wire the labels `A` and `B` mean durations of one and two ticks, not recipients.

```sh
packet() { cargo run -q --locked --offline --release --example clock_packet -- "$@"; }
meter() { cargo run -q --locked --offline --release --example grant_ticks -- "$@"; }

grant=2                              # try 0, 1, 2 or 3
word=$(packet --encode golden 2 "$grant")
printf 'on the wire: %s\n' "$word"
received=$(packet --decode golden 2 "$word")
meter "$received" 8@1:3 4@0:1 2@1:0
meter "$received" 8@3:1 4@0:1 2@1:0  # control: wrong history
packet 2 "$grant"                    # ticks to send the grant number
packet 4 12                          # ticks to send the source tick directly
```

For grant `2`, the wire carries **`ABA`**. The receiver reports **`grant 2: tick 12, prefix 2 -> 3`**. Sending the tick itself costs **seven** golden wire ticks instead of four.

**Which pieces can I reuse?** In [`grant_ticks`](../../examples/grant_ticks.rs), [`Credit::grant`](../../src/credit.rs) carries the balance across the three runs. A earns `2, 0, 2` grants, so the cumulative ends are `[2, 2, 4]`. Just as in the [empty record](../../README.md#which-record-owns-this-byte), [`Partition::prefix_len`](../../src/partition.rs) passes both ends equal to `2`. The third grant starts the last run, after twelve ticks. [How to find a grant inside any run](../research/handbook/grants.md#find-the-input-tick-of-a-past-grant).

[`clock_packet`](../../examples/clock_packet.rs) uses the same cut rule on [words that fit the deadline](../research/recursive/clock/packet.md#why-it-works). It recovers the number, not the history. Change just the first weights to `3:1` at the receiver and the identical packet reports **tick 3**. A checksum of `ABA` can’t catch that. Agree on the history or send the tick.

## Test two geometric claims: a phase wrap and a curved ball

```sh
cargo run --offline --release --example phase_leftovers
```

Near a phase wrap, subtracting raw fractions caught **1/64** shared pulses. A wrapped fraction and an exact unit vector **both caught 64/64** without delay. This exhausts the constructed panel; it is **not convincing** evidence that vectors outperform wrapped fractions. [The pole and the winding ambiguity](../research/cameras/algebra-atlas.md#can-a-unit-complex-number-carry-an-unacted-fraction).

```sh
cargo run --offline --release --example curved_ball
```

Do golden and plastic survive when the ball is curved? No. The rule that picks golden from a flat ball's skin picks **1.776467 at radius 1 and 2.354134 at radius 4**, on its way to the silver ratio. The plastic rule's bulk reaches **even odds at R = 3.352032**. [Two cuts and four laws](../research/cameras/curved-ball.md)

## Pick a question

**Can two channels have the same capacity but different deadlines?**

```sh
cargo run --offline --release --example clock_packet -- 8 65
```

On three clocks, three distinct words decode to `65` in **13, 23 and 14 ticks**. The first and last have equal limiting capacity. Changing the byte changes the word, not the deadline; elapsed time alone recovers nothing. [Enumeration](../research/recursive/clock/packet.md)

**Can you regroup frozen sensors without reopening the leaves?**

```sh
cargo run --offline --release --example recouple -- 2 -1 3 5
cargo run --offline --release --example recouple -- 3 0 4 6
```

Adding one to every level raises the total from **96 to 160**. Both rotation paths still take `[35,-18,-21]` to `[14,-42,-7]`. With these block sizes and one integer level per block, the original details suffice. With arbitrary block sums, the same details can give different answers after rotation unless you keep the [rounding phase](../research/recursive/integer-recoupling.md#run-the-comparison). Both paths match direct calculation in 50,625 signed cases.

**What comes back from a round trip?**

[Compare byte addresses, rounded counts and exact six-part quantities](returns.md). If the value comes back, can you tell a new post from a retry?

**Does undoing the scale undo the picture?**

```sh
cargo run --offline --example anchored_zoom
```

Reversing anchor order puts world position `175.3` at **225.900** or **125.900** pixels. Undo at the original anchors to restore it; inverting rounded pixel `226` instead yields **175.333333**. [Renderer](../../examples/anchored_zoom.rs)

**Does packing predicates into machine words pay for itself?**

```sh
cargo run --offline --release --example intersect_views
```

Four implementations find **22** matches between every third rank and the newest 64. If the preceding 32 ranks might also qualify, the bounds are **22 through 32**. Compare sparse and dense runs with packing charged versus cached; timings are machine-specific. [Matched controls](../../examples/intersect_views.rs)

**When should a mathematically better size ladder be rejected?**

```sh
cargo run --offline --example ladder_ranges
```

Across requests of 1–4,096 pages, Padovan leaves **1,306,919** excess pages versus **2,794,155** for doubling. At the 16 MiB top block, doubling commits one block; Padovan proposes 314 additional pages and commits **none**. A contiguous request cannot bridge two disjoint holes. [Replay](../../examples/ladder_ranges.rs)

## Experiments with a useful losing case

[One table of short experiments](experiments.md): for each, what to look for and the case in which it stops working. The tour reruns that page too.

## Closing demo: run the night shift

```sh
cargo build --offline --locked --release --example clock_packet &&
cargo run --offline --locked --release --example night
```

Run generated lines through a growth quota, learned assignments, a damaged receipt, paced retirement and a separate report decoder. Watch the cap verdict break when the cap drops after the first spawn. To use your own files, append `-- FILE [FILE ...]`. [How the stages connect and what each verdict checks](../research/recursive/night.md).
