# The Morph program

Start with the [next grant after a restart](../README.md#who-gets-the-next-unit-after-a-restart). Both histories display `0.25`. Who gets paid first under the same rules? With the same requests, the library pays `AB` from an exact quarter of saved credit and `BA` from one encoded unit less. Now try the [clock checkpoint](examples/README.md#what-can-you-still-change-after-restart). The host expands the command menu; the old checkpoint omitted both parities. Can the restarted caller issue the newly legal A? In this model, `ok@6` supplies the missing parities by the host’s cutoff; `ok@7` is just as valid but arrives too late, so A is held.

**Now predict a different read.** Two readers keep one bit each and discard a tag. They print `00` or `11` equally often, with or without a sign correction. Instead of reading the bits directly, each reader can add or subtract the contributions from the two possible bit values (the X setting). Will their results always agree? [Try the four amplitudes](research/phase/after-discard.md) before looking at the answer.

Without the correction they agree half the time; with it they always agree at two sites. Opposite contributions cancel when added before squaring. Squaring each path first would hide the sign. Check both in `cargo test --locked --offline --test research_witnesses ordered_binary_tags`.

Next, follow [how an interaction prepares the state](research/phase/after-discard.md#can-one-pair-rule-prepare-the-state-at-both-resolutions), [what a hidden cut can rule out](research/phase/after-discard.md#can-a-network-predict-the-missing-cut) or [what two copies actually measure](math/ladder/reader-shares.md#can-one-paired-measurement-decide-the-entropy-inequality). The model supplies the coherent interaction and the measurement rule; arithmetic does not derive them. Classical waves can make fringes, and fitting a graph to cut readings does not establish a physical theory.

[Follow one patch and one job](research/response.md) to see which changes reach a sensor and which only change coordinates. For feedback control, ask [when an operator can stop setting a timeout](feedback.md#when-can-the-operator-stop-setting-a-timeout). Can the host still meet its obligation through a change, with less cost and less intervention? If not, keep the existing rule.

## How to trace information flow

Before scoring an experiment, ask **which two situations must the caller tell apart, and what can it read by the decision deadline?**

1. Name the physical inputs, carried state, clock and sensor. Specify the frame, units and scales. Keep hidden truth on the scorer’s side.
2. Follow the change through both the update and the readout. For a smooth map, geometric algebra can track two independent input displacements and their *wedge*, the directed area they span. If the [projected patch](research/response.md#follow-one-patch) has zero area, the two directions are no longer independently visible **to first order**. A finite change can still register, as in the [signed pump](research/response.md#follow-a-pump-update). For thresholds, rounding or a [paid queue read](research/response.md#follow-a-job-instead-of-a-patch), compare exact cases on either side of the decision.
3. Show two distinct inputs with the same reading or give an inverse. Check the result by ordinary arithmetic. If the reading hides a distinction, does keeping a discarded component or buying another measurement change the decision enough to pay for it?

Rotate [two sensors](research/response.md#can-aperture-counts-predict-directional-response) a quarter turn about their midpoint. Every centered circular opening still contains the same count, yet a wave that canceled at the pair can now arrive in phase. Changing the objective can also reverse a choice: with the same volume and boundary circle, the [gentlest cut](research/cameras/optimal-profile.md#does-the-gentlest-cut-also-minimize-interface-area) can have the larger interface area.

**To claim adaptation, change something the caller cannot know in advance.** Compare against both a fixed rule and a simple rule allowed to react, on the same information, clock and budget. Test steady conditions, an [unannounced surge and a return](research/recursive/two/splits.md#what-reaches-a-receiver-when-the-cut-changes) without resetting memory or clearing unfinished work. Score the transitions as well as settled behavior. To test whether order helps, compare held-out decisions against raw features and shuffled histories, charging for measurement and coordination.

## When to keep a primitive

**Keep a useful construction even if another parameter wins a fixed trial.** Ask three separate questions:

- **Adequacy:** does the intended caller get the right decision within its budget, including during a change and return? State which misses or delays are acceptable; don't choose that threshold from the winner's score.
- **Cost of a different decision:** can the caller add a reading, change one branch, combine outputs, or undo a transform without breaking existing readers? Count the unaffected records as well as changed labels, rewritten bytes, extra observations and past questions that can no longer be answered.
- **Credit for a particular scale:** repeat with an ordinary cut, retained raw inputs or a direct implementation with the same rights. A tie can establish a reusable recipe. It does not establish a preferred constant or justify a new core abstraction.

In the [layered position sensor](research/recursive/extensible-sensor.md), a half-track alarm continues to work as the caller adds a band and then the within-band offset. The second field answers most new window questions; the third permits an exact change of coordinates and rollback. Tightening uncertainty in one child selects plastic, then golden, then unity on return, without changing its siblings. A freely placed integer cut moves fewer labels. Keep the local extension and its inverse; let the caller choose the cut.

**Can the caller tell that you changed coordinates?** Let $B$ convert the old state to the new one. For every allowed state and command, stepping then converting must agree with converting then stepping: $BT=T'B$. At every point where the caller can read, including between a step and its inverse, require $M'B=M$. The primes denote the new update and readout. Check refusals on both sides at the same word width.

Try copying all six slots unchanged between [two plastic steps](../src/experimental/frame.rs). Start both triples at `(1,0,0)`. `SixRegister::plastic_step` multiplies both by ρ, giving `(0,1,0)` twice. `FrameStep::Plastic` sends the vector through $(a,b,c)\mapsto(b,c,a+b)$ and its reader through the inverse transpose, giving `(0,0,1)` and `(-1,0,1)`. Both dot products are 1 here. Each inverse restores the starting slots. But read the first entry of the second triple **before** undoing: `0` versus `−1`.

Run `cargo test --locked --offline --features experimental --lib plastic_steps_disagree_between_step_and_undo`. [FRAME.EXT](atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) checks the frame through a clock switch against independently formed minors.

Compare the first marked reading after restart and what survives refusal at the same signed width. The [phase replay](../examples/unity_clock.rs) saves the ordered bank and the next command index. When it switches from `FromGolden(1)` to `FromUnity(2)`, the golden trace at phase zero is `(-6,-17)`. A separate `i64` overflow at the last update leaves every slot unchanged.

Repeating a plastic trace on a stationary [six-part register](research/recursive/six/parts.md#readings-taken-while-it-moves) cannot reveal the missing coefficients. Instead, take traces $u,v$ of the same register before and after one golden step. The [integer inverse](proofs/frame/README.md#framereg--what-a-known-move-can-reveal) requires $v\equiv 3u\pmod{5}$. Propose a [stronger guarantee](math/README.md#what-should-move-into-the-normal-library-surface) only for a decision the [existing calls](README.md#what-can-a-caller-rely-on) cannot support.

## What the host supplies

The [Rust core](../src/lib.rs) composes positive scales by adding log factors and inverts one by negation. The renderer also needs the anchors and their order. In the [zoom example](../examples/anchored_zoom.rs), swapping two zooms leaves the final scale unchanged but moves the test point by 100 pixels. Reversing the zooms at the original anchors restores the unrounded point.

For allocation, [split the remaining budget](research/handbook/scales.md#move-divide-or-observe) at the caller's odds; the caller owns whole slots and work already spent. For growth control, a file, its directory and its tree can all grow because of one edit. Measure disjoint scopes and ask whether the signal predicts an independently observed maintenance cost. [Growth controls](research/handbook/hosts.md#does-repeated-growth-identify-what-to-trim)

**How many crates to show:** rank the crates first, then choose the whole-crate prefix that minimizes the larger of display cost and missed touches. Measure future coverage on unused events. [Ranking, cut and worked example](research/cameras/extension-boundaries.md#which-crates-would-a-shortlist-have-covered)

**Which replies may be combined?** [Pass a latency curve through two parallel choices](proofs/cut.md#which-replies-may-be-combined). Race copies of each shard, or race complete replicas. The same four reads give different deadlines. A common delay erases the gain.

**What can a worker do by the deadline?** Changing a promised deadline changes the task. Changing a polling interval trades delay for checks. Compare with a fixed interval on the same information and charge for deciding when to poll. An extra wake can help a ready waiter whose notice is late, not one whose condition is false. Count useful completions, delay and redundant wakes; task births alone reveal none of them.

A [licensed standby](research/recursive/counterflow.md#a-transfer-price-cannot-buy-a-license-or-a-ready-worker) can cost rent while warming up. Compare preparing early, waiting and making no transfer. A headcount says neither who holds the license nor who is ready.

**Does a round trip restore both ends?** For [an exchange](research/recursive/heartbeat.md), count payload bits and receipt storage. Specify how to recover prior contents and handle refusals, retries and duplicates. Keep source, frame and time with a reading. A relayed letter is not a new observation. Even if each link reverses exactly, [three links in a loop](research/recursive/heartbeat.md#what-a-third-ball-reveals) can return a different letter.

### When may a host skip a transition?

**Skip only the work the caller cannot observe.** The [rim example](../examples/rim_return.rs) can skip laps when the caller wants only a mark’s final rank under repeated `ABC → CBA`. For `N` slots, the actual integer endpoints must satisfy `0 < e1 < e2 < N` and `e2 = 2(N − e1)`. Check again when the cuts change. Neither the name “golden” nor a return to the starting rank justifies skipping intermediate contacts or distance traveled. Keep this shortcut in the example, not the partition API. [Proof, rounding counterexample, timing and replay command](research/phase/reciprocal-rims.md#can-the-exact-return-save-computation)

On the [traffic ring](research/recursive/ring/traffic-shift.md), separated cars let the next occupancy row be read as a shift. Pull one car back and that shift can get the next contact wrong. A gap scan gives the exact wait until the shortcut is safe again.

With [moving cuts](research/recursive/ring/refinements.md#move-the-cuts-while-a-mark-is-traveling), two schedules give the same total flow through each branch but carry rank 69 to 63 and 60. Totals alone cannot locate the mark. [`Partition::locate` and `rank`](../src/partition.rs) exchange a rank for a `(cell, offset)` pair and back only on the same ordered ends.

## Which reading should the host buy?

**For one missing depth, send depth if the source can read it.** The best sensor can change with the missing coordinates, bit budget and noise; golden and plastic widths cancel in this comparison. Keep sensor choice in the host. [Equal-budget trial and reproduction](research/recursive/view-heartbeat.md#equal-budget-trial) · [Success rate versus position error on 72 roots](research/cameras/center-roots.md)

**Can two means replace a contrast?** A mean plus a contrast can recover both children. Two means need different weights on the *same* children; nearly equal weights amplify measurement error. [Measured amplification, residual encodings and round trips](research/recursive/coupling.md)

Before adding a sensor, compare a direct residual and a second weighted view against independently measured child values on held-out data. Record units, calibration, source IDs, error covariance and the costs of acquisition and encoding. Score changed inputs separately from repeats.

## Two different jobs for a summary

**Find records.** A summary plus a rank within its group can identify the original record. Start with an ordinary index; consider packing when a stable summary and storage matter. [Encoding](research/recursive/coupling.md#build-a-new-value-and-still-be-able-to-take-it-apart) · [SQLite size and lookup comparison](research/recursive/index-benchmark.md)

**Combine reports.** Overlapping reports cannot be added as disjoint totals. Keep job IDs and membership to count a shared job once and reopen either report. A rank within a group assumes those positions are already known.

## Why the three-letter frequencies differ

Counting addresses gives one AAA and one CCC. Sampling points instead weights those addresses by their widths at each cut. The measure, not recursion itself, supplies the bias. [Golden, plastic and equal-thirds comparison](research/cameras/center-roots.md#counting-the-same-points-at-three-depths)

## Where to check a claim

Find comparisons in the [host studies](research/handbook/hosts.md#hosts) and [research map](research.md). The [contribution ledger](contributions.md) distinguishes Morph’s work from prior results.
