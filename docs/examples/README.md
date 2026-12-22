# Run a comparison

From the [prepared checkout](../../README.md#full-source-checkout), run the generated grant-packet example. It needs no recording or optional Cargo feature. Before running it, predict what happens when only the receiver's grant history changes.

```text
cargo run --locked --offline --release --example tour -- 'packet()'
```

The tour checks both histories. [Read the packet recipe, its result and the wrong-history control](#send-the-address-not-the-event-log). Use a trusted checkout: the tour runs recipes through `/bin/sh`; Cargo's `--offline` does not restrict the shell.

Choose a shipped operation in the [Rust decision guide](../rust.md), or a generated comparison in the [checkout map](../README.md). For more runs, replace `-- 'packet()'` with `-- --list`, then pass part of a listed command. An empty selection, failed recipe or mismatched quote exits nonzero. Running without a filter also checks [recorded replays](../README.md#replay-recordings), which need separate setup. [Recipe and quote rules](../tour.md#write-a-checked-recipe).

For another domain, see the [scalar handout](session.md), [pool comparisons](thread-pool.md), [geometry](../math/README.md), or [coordination studies](../research/coordination/review.md#when-is-the-next-review-check-worth-buying). The [pump trial](../math/pump.md#is-another-reading-worth-buying) prices measurements for that plant, not for arbitrary reviews.

## What does a complete cell read cost?

On macOS, build the [reader probe](../../examples/cell_work.rs) for the host and time the executable directly, excluding Cargo and any configured runner:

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

Select `-- '--clock-repair /dev/stdin'` in the tour to check all three independent decisions. The host supplies the command menu, issue deadline and price of a miss.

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

1. [Clock checkpoint](session.md#can-a-warm-checkpoint-accept-a-newly-legal-command): the saved word lacks parities now needed by A. `ok@6` gives `reads=[(P, 2)]`; push the same receipt to `ok@7` and get `hold=Some(A)`. Each replay costs **13 wire bytes versus 4 upfront**, late or not.
2. [Weighed tote](experiments.md#which-load-evidence-should-travel-to-the-diversion-belt): approval at limit 2 does not prove limit 1. At delay 3, `Bounds: Release(4) load=Safe issue=5`; at 4, `Bounds: Hold` but `Packed: Release(4) load=Safe issue=5`; at 5, even `Packed: Hold`. The deadline is for issue, not settlement.
3. [Guarded trial](../proofs/acquisition.md#can-that-cap-govern-more-than-one-read): on B/A/B, raising cap 3 to 27 changes phase 0 from `Never (prefix cap)` to `Side (buy)`. Carry credit, outstanding deliveries and receipts into the next grant. At cap 3 the fixed rule wins on the declared tapes: `guarded=526, cheapest fixed=-288`.

## What can one stream predict?

Use the [independent handout](session.md) for scalar counts. To test when two coordinates need a joint model, run `cargo run --locked --offline --example stream_closure`. Watch a line acquire a direction, split into independently updated coordinates, lose that split while remaining in the same plane, then earn a smaller chart on fresh data. Compare adaptive, rank-two, rank-one and persistence on the same tape; support error and forecast error answer different questions.

Append `-- --stdin` to supply exact signed `TICK X Y` counts (at most 16 retained receipts). Only adjacent completed pairs fit a transition. Older or duplicate ticks are refused; missing, skipped or expired receipts are not zeros. Insufficient, singular or exhausted arithmetic refuses rather than rounding. Splitting requires distinct rational invariant directions, recomposition in observed coordinates and a fresh joint check. Fitted rank and blocks describe observed support, not physical sources. The declared laws do not depend on a named numerical root. Reported work is counted, not timed.

### Which fresh observation changes the forecast?

- **Support exit or changed law?** Append `-- --signals`. The raw miss also alarms on an in-line change of law; an affine exit alarms on both the true lift and a single impulse. Fit on four consecutive exact pairs; require two later correct targets, both outside old support for a lift. An exact smaller fit needs later confirmation too. `(-y,x)` changes the camera, not the motion; missing coordinates break the fit, and a contradictory bound suspends prediction. The precision comparison separates midpoint collinearity, rejection of the old line, and rejection of *every* affine line. A same-tick exact reread costs two; paying one to repeat the same deterministic band cannot narrow it. [Interval witness](../math/sensing/fits.md#can-bounded-marker-readings-rule-out-every-line).
- **Another row or another tick?** `cargo run --locked --offline --features experimental --example stream_closure -- --confirm-rank` gives each arm three slots, at most one optional row per slot. With `x` compulsory, `x+2y` distinguishes a real excursion from the old line, but an impulse and a lift coincide at the edge; `2x` is an alias. Compare fixed wait, fixed purchase and the priced choice (equal model weights, six per refused next-`y` forecast and six of decision credit per required support check). Charge stale reads but require two fresh out-of-line targets for promotion. No outlier frequency is inferred.
- **Another coordinate or just the requested target?** `cargo run --locked --offline --features experimental --example stream_closure -- --fragments` calibrates on eight complete points and allows at most two scalar reads per point. Pull the next-coordinate question back through the fitted law; buy a cross-row only if it can distinguish unresolved answers. Reject mismatched stamps or units and impossible integer pairs (`x`, `x+2y` cannot differ by an odd number). Adaptive and fixed-cross both hit two targets, miss the final law change and abstain four times; skipping a redundant cross-read for next `x` costs 13 instead of 14 reads. Fixed echo and stop get the same rights; the full-vector oracle and future scorer do not use the sensor budget.

### Does a better description help on the next tick?

- `cargo run --locked --offline --release --example stream_closure -- --taps` compares a backwards fit with inverting a forward fit. Both recover a withheld predecessor on the invertible segment, neither after a clamp to zero. Both detect the return at tick 24; the backwards fit locates it at 24 rather than 23, but takes six ticks to reacquire instead of five. On an isolated outlier it avoids a false lift at the cost of one more abstention. Rereading cannot revise an issued alarm.
- `cargo run --locked --offline --release --example stream_closure -- --tail` fits the actual signed error after issuing a head forecast. A gap or replacement head clears the tail; no forecast does not mean zero error. After its offset, the alternating residual has multiplier −1. Filled error drops from 413/425 to 49/61; fixed rank two still wins overall by issuing earlier and ties on common targets. A shock gives no tail benefit. Consecutive Fibonacci words close jointly by `(a,b) → (a+b,a)` but one word cannot close at rank one; [plastic requires a third lag](../math/recurrences/separation.md#can-a-mixed-beam-identify-its-own-recurrence). The replay also compares persistence, last residual and unsplit adaptive rank with separate retention and fit counts.

### Can this port distinguish the clocks?

- `cargo run --locked --offline --release --example stream_closure -- --cadences`: under $(E^p-I)c=0$, counts add but even reads cannot see an odd pulse. With period at most six and 24 retained receipts, four reads per eight ticks can reach both odd phases. Issue only on candidate agreement; the first off-grid mark need not identify the whole law. Adaptive targets a disagreement or falls back to fixed rotation. After even-only warm-up, on a held-out phase slip both issue without error; steering saves two refusals and three units of filled loss for 8,096 extra visits including lookahead. Three arrivals every tick make both refuse and tie. Recovery is the first of eight correct calls. [Block-clock aliasing](../math/sensing/fits.md#what-survives-another-block-cut).
- `cargo run --locked --offline --release --example stream_closure -- --clock-consensus`: OR hides the difference between one even pulse and two alternating even pulses on *every* tick. A positive phase-2 mark can reject one pulse; a zero need not certify it. An off-grid OR can instead detect a new odd pulse. Each arm predicts before reading, with one compulsory OR every four ticks and five optional units per twelve; off-grid OR costs one, marked reads two. Keep the newest per residue and port for sixteen ticks. On birth/return, set-valued arms miss 3 issued targets, filled loss 10, versus 9/16 and 17/26 for fixed one/two-clock arms; they pay 45 versus 33/40 and confirm after 11/15 ticks (four correct predictions with the true singleton). On the alias, a present mark cuts filled loss 19 to 16 for seven extra units; when absent, twelve extra units buy nothing. One clock wins on target loss and work on both aliases, without certifying count.
- `cargo run --locked --offline --release --example stream_closure -- --clock-count`: sharing a period remainder is not sharing phase. Give three labeled binary ports the same attempts and at most 24 retained receipts each; two fresh confirmations admit a unique law, 24 measured zeros confirm quiet. An unread hidden clock remains unknown despite identical observed receipts. Independent and adaptive calls agree on all 236 targets; adaptive saves 35 remainder evaluations and adds 342 routing visits. The third clock takes 20 ticks to admit, survives eight misses and takes 21 ticks from quiet to retire. One shared period issues 44 versus 106 joint calls and loses 262 versus 180 with persistence filling refusals; smaller issued loss alone would select the wrong rival.

### Does the result transfer to future targets?

The next two runs need the [prepared Google trace](../research/recursive/replay.md#the-data). Fixed class pairs 0/1 and 2/3 are not inferred sources.

- `cargo run --locked --offline --release --example stream_closure -- --recorded`: after one warm-up day, score 8,640 minutes. No split is admitted; split and unsplit match (only 4 and 529 issued minutes on the two pairs). With persistence filling refusals, both lose 100,489.167 jobs versus 100,364 for persistence alone.
- `cargo run --locked --offline --release --example stream_closure -- --horizons`: fix predictions at their origin for 1, 2, 4 and 8 ticks; compare persistence, last trend and the first validated full chart. The synthetic native-state oracle knows planted changes and new seeds; it neither selects a fit nor counts as comparable work. Exact split and unsplit laws transfer to new seeds and agree at equal rank, yet both miss all eight eight-tick forecasts crossing the camera change despite retrospective reconstruction. No split is admitted at any recorded horizon; no generator is assumed for those data.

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

Run the [scalar session controls](session.md#scalar-session-controls) for changed forecasts, unequal acquisition, stale meter replies, restart and action-dependent readings.

## Recover cell sums without the original bytes

```sh
cargo build --locked --offline --release --example clock_packet --example summary_basis &&
cargo run --locked --offline --release --example relay -- examples/support/routing.txt &&
cargo run --locked --offline --release --example relay -- examples/support/routing.txt plastic
```

`relay` launches the two binaries built above. The sender encodes sums of adjacent cells of widths `10,6,10,6,10,6,10,6`; the decoder receives only `A` and `B` labels. Both clocks recover **`[599, 338, 635, 352, 671, 316, 635, 302]`** on the [synthetic input](../../examples/support/routing.txt), at their respective wire costs. Drop a label: `Negative control: Error: "invalid or unused word"`.

Try any file of at least 64 bytes. Swapping bytes inside one cell leaves its sum unchanged: the receiver recovers measurements, not bytes. Both ends need the same widths and clock. Ticks model wire cost, not elapsed time. [Packet format and controls](../research/recursive/summary-basis.md)

## Control a pool, then try to break it

Use the [pool guide](thread-pool.md#control-a-pool-then-try-to-break-it) to check admission, control and delay on generated inputs before trying a recording.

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

For a live executor replay use the [thread-pool surge and recovery](thread-pool.md#follow-a-surge-and-recovery).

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

With no separate threshold to tune, the loop sends when its balance reaches the notice price. On the recorded week it bills **242192** bits at a price of 1 against 300662 never sending and 250909 always, with 1006 notices for 10060 revisions. This is a proxy in bits, not a measurement of any agent's surprise. [Class reversals](../research/recursive/notice.md#what-the-command-prints) · [Host and receiver bills](../research/recursive/notice.md#who-pays-less-for-a-better-forecast).

[Can several thresholds beat sending once when notices are expensive?](../research/recursive/notice.md#does-following-several-thresholds-fix-the-expensive-notice) The replay checks the fixed rival and the extra bookkeeping as well as the threshold bill.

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
