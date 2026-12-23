# Morph documentation

Use the [Rust decision guide](rust.md) to choose an import or direct code. It ships with the library, along with the root README and the atlas and proof pages listed in [Cargo.toml](../Cargo.toml). This map, the runnable checkout examples and the viewer are outside the crate archive.

## What should I do next?

These are separate generated comparisons. Run the command at the linked result from the checkout root; none of these routes needs another repository or a recording.

| If this changed… | Decide before acting |
| --- | --- |
| Reports arrived, but some might repeat or conflict | [Check the release recommendation](research/coordination/review.md#what-makes-a-release-recommendation-complete). Wait if an independent final report is missing or contradictory; a current negative can veto. The caller establishes the required roster, scope and write authority. |
| The base or the size limit changed under a prepared edit | [Check the preview](research/coordination/review.md#when-is-a-prepared-edit-cheap-enough-to-preview). A strict lower bound above an active ceiling can defer the edit. Otherwise compose when the postimage is uncertain; a count of identical bytes under the same parser is not a pass under a new rule. The caller establishes the current bound and checks the actual proposed bytes. |
| The byte limit changed for a page of whole records | [Compare a streaming cut with a frozen index](research/coordination/README.md#should-an-unknown-stream-use-the-same-cut-as-an-index). Stop at the first refusal on an unseen stream; reuse cumulative ends only for the same validated view. Keep the stop reason and check the continuation separately. |
| A withdrawal leaves a prepared queue stalled | [Check what can wake the queue](research/coordination/review.md#can-a-prepared-edit-wait-without-making-the-same-failed-attempt). Keep the edits and their reasons for waiting. Retry when relevant evidence changes, not because another attempt is available. A pending reduction buys no headroom; the caller controls prerequisites and admission. |
| One check is missing and another read has a price | [Compare buying, composing and waiting](research/coordination/review.md#when-is-the-next-review-check-worth-buying). Pay only for a timely reply that can improve a legal decision enough to repay its cost. The caller supplies legal choices, the deadline and required clearance. |
| An eligibility scan paused or the candidate order changed | [Compare restarting with reusing a certified prefix](research/coordination/README.md#how-do-i-resume-an-eligibility-search). Without evidence for the old prefix, restart. A gap is not a rejection; the caller must revalidate a match before acting. |
| A new command becomes legal before the old readings settle the state | [Check the next answer across the remaining openings](research/coordination/README.md#how-do-i-decide-after-a-command-set-changes). If they disagree, wait or obtain a separating reading. The caller admits commands and binds delayed replies to their original requests. |

For a new idea, start with the [host trials](program.md#what-would-change-the-next-decision). For existing comparisons, see [runnable examples](examples/README.md) and [research by question](research.md). The [viewer](../viz/README.md) and its [scene reference](../viz/docs/views.md) illustrate particular inputs; they are not checks that a host can act.

### What did the observation leave out?

These witnesses test what the supplied observations can distinguish, not what policy a caller should adopt.

- [Can pairwise disagreements locate a large deviation without an exemplar?](research/coordination/readiness.md#can-a-group-check-deviations-without-choosing-an-exemplar)
- [Can a withheld range distinguish a wrong shape model from inconsistent measurements?](research/coordination/readiness.md#what-does-one-withheld-comparison-test)
- [When does one more local measurement change how much to redistribute?](research/coordination/readiness.md#how-far-should-neighbors-redistribute)
- [Which comparisons can two idle readers recover without reading again?](math/bends.md#what-can-two-readers-recover-after-going-idle)
- [Does restored supply recover the lost assignment, or only its total?](research/handbook/grants.md#can-supply-alone-bring-back-a-chosen-assignment)
- [Can local motion contract and rebound without a target shape?](math/bends.md#can-the-group-shrink-and-rebound-without-aiming-for-a-shape)
- [Which orientation must survive when the next read is not yet known?](math/golden/icosian.md#how-much-orientation-must-survive-for-the-next-turn)

For guarantees and their hypotheses, see [kernel proofs](proofs/README.md); for notation, see the [mathematics guide](math/README.md) and [names](math/nomenclature.md). The [references](references.md) connect results to sources.

## What can a caller rely on?

Follow the operation, not its feature flag. A proof applies under its stated hypotheses; an independent check compares answers obtained in different ways; a measurement describes the inputs actually tried. One component can have all three and still have an open question.

| Question | Evidence and limit |
| --- | --- |
| Who owns a unit or earns the next one? | [Rank and address](proofs/partition.md#address-bijection-locate-rank) agree on the same ends; rounded ends do not recover weights. [Grant error](proofs/credit/grant.md) is bounded against the represented share only with carried credit. |
| Is this the same update in new coordinates? | The [representation guide](math/representations.md) checks both the next state and its observation. Matching roots or lengths does not guarantee that a projection retains either. |
| Where will the dot go? | The [bend guide](math/bend-motions.md) separates preserved measure from distances and measured placements. A placement replay does not guarantee identical browser and native rounding. |
| Which sites bound the cell? | The [side-test replay](research/orientation.md) checks signs; the [referee](../src/experimental/fill/tests/referee.rs) independently checks reach. Neither undoes input rounding; a computed radius is not an outward bound. See [`radii`](../src/experimental/fill.rs) and [`curved_radii`](../src/experimental/fill/curved.rs). |
| Can the host act on this reading? | The [sensing guide](math/sensing.md) separates feasibility, prediction and inconclusive results. The [host trial](program.md#when-to-keep-a-primitive) compares decisions at matched cost, not across all hosts. |
| Does the picture agree with the calculation? | The [viewer checks](../viz/README.md#check) compare calls, pixels and rendered frames. Screen coverage and frame time apply only to the tested views and counts. |

Before promoting an experiment to the public API, [name the decision and check its edge cases](math/README.md#what-should-move-into-the-normal-library-surface). Keep it a composition if existing calls already answer the question.

## Who gets the boundary?

- **Assign a unit:** [Partition](proofs/partition.md#address-bijection-locate-rank) includes the left end, not the right. In the [byte example](../README.md#which-record-owns-this-byte), byte 2 belongs to the third record, not the first or the empty second.
- **Interpret a reading:** [The moving reader](research/recursive/dimension-dial.md#can-a-moving-reader-restart-from-its-last-reading) keeps both histories at the shared endpoint until a third channel distinguishes them. Equal bounds overlap only if both intervals include that point.
- **Follow a dot:** a [shared Lab center](../viz/docs/lab.md#what-does-bend-keep) can hold several arrivals. Use **Next point here** and keep the arrival number, not the center.

## What survives a rank change?

Group the inputs that give the same retained record into a *fiber*. For [Send an arrow](../viz/docs/views.md#send-an-arrow), dropping a channel settles the alarm at the endpoints but not during the mix; recombine before dropping it.

1. **Decide:** the [answer](atlas/sense.md#sensefiber--is-the-reading-enough-to-decide) must be constant within each fiber.
2. **Continue:** each allowed command must send a whole fiber to one next record, distinguishing refusal. If only certain answers matter, require those to agree at each step. In [Twin shadows](../viz/docs/views.md#twin-shadows), discarding the lift sign preserves every future Q; keeping just today's Q doesn't.
3. **Return:** restore the original only if the retained record is unique on the allowed inputs, or obtain another reading that distinguishes them.

A [collapsed boundary](research/recursive/dimension-dial.md#can-a-collapsed-boundary-tell-how-many-directions-remain) can hide different interior ranks. A labelled interior reading separates the example patches; even identical local stretches need not mean the same labels collided.

| What to keep | What that buys |
| --- | --- |
| [Lab](../viz/docs/lab.md#what-does-bend-keep): arrival and unchanged deal, Steps and Warp | Retrace a dot even when several share a center. Moving Progress back uses those labels, not an inverse of the image. |
| [Picture](math/bend-motions.md#how-do-i-continue-a-picture-halfway-through-a-bend): carried shares, including depth | Refill the same parcels. Neither the sphere’s area nor the ball’s total volume specifies their depths. |
| [Moving frame](../viz/docs/views.md#can-a-moving-frame-tell-time): calibrated length or area ratios on the corresponding nonzero mode | Recover elapsed time when volume vanishes, not the missing mode. |
| [Plastic tree](../viz/docs/views.md#plastic-split-tree): tick and one side bit for the key at ⅓ | Route its next split without reconstructing the tree. Counting such states is not measuring the dimension of the drawing. |

## What does the line represent?

**Did you add a coordinate or throw away a measurement?** Over the reals, a projective point is a line through zero. Any nonzero vector on it names the same point.

- **Change coordinates:** $[p:1]$ names $p$; a zero final coordinate has no finite point in that chart. The [shell replay](math/bend-motions.md#what-moves-a-dot-from-sphere-to-ball) keeps the fill clock because identical faces can give opposite next alarms.
- **Keep only proportions:** $(1,1)$ and $(2,2)$ are the [same cut](research/recursive/ring/refinements.md#can-the-same-clock-run-in-a-projective-view). Doubling the left leg gives $2/3$ either way; adding one gives $2/3$ or $3/5$. Keep the total for additions and the frame’s roll for the [next join](research/phase/README.md#when-the-shares-return-does-the-join-return-too).
- **Switch lenses:** a perspective pixel gives a ray, not depth. [Switch to Ortho](research/recursive/oriented-shells.md#can-i-switch-lenses-mid-trial) from scene state. Projected endpoints and midpoint calibrate a straight edge unless it is end-on.

## Where a result belongs

Give each claim one home. Put caller-visible behavior and refusal conditions on the item in `src/`, its argument and hypotheses in `docs/proofs/`, and viewer behavior in the [scene reference](../viz/docs/views.md) or [Lab controls](../viz/docs/lab.md). Keep measured comparisons and counterexamples with their inputs, controls, limits and replay commands in `docs/research/`. The executable lives in `examples/`; its menu entry links to the result rather than copying its table.

Keep a diagram with the page that explains it. Keep downloaded recordings and normalized copies outside version control. Cite the source and terms with the replay.

## Replay recordings

The checkout and crate contain no recordings. From the checkout root, use `cargo run --locked --offline --example corpus -- sync "$PWD/target/replay" NAME` to prepare a named recording in the ignored cache. It prints the verified directory. Pass the file or directory from that output to replays that take an explicit path; use `path` instead of `sync` for an already prepared recording.

A fresh `sync` needs `curl` on `PATH` to fetch the recording. It also needs
`gzip` for `trace` or `nasa`, or `unzip` for `helios`, `motion` or `occupancy`.
`path` checks the original objects in manifest order and the prepared files
without these tools. Missing or damaged entries fail without downloading or
writing anything. A `sync` that finds an entry, including one published by
another writer during preparation, applies the same checks before returning.
The returned directory is not a snapshot: keep it unchanged while reading it.
`faults` only reopens a cache. `occupancy` and `conceal` can also prepare one
when explicitly given `--fetch`; otherwise they read the supplied directory.

Some recorded modes and ignored tests name a fixed path under `target/replay/`. For those, once per fresh cache, link the printed directory at the name the recipe reads. For example, to prepare the default Google week:

```sh
root="$PWD/target/replay"
dir=$(cargo run --locked --offline --example corpus -- sync "$root" trace) &&
ln -s "$dir" "$root/trace"
```

Use the same two commands with `helios` or `nasa` when a recipe also needs those fixed paths. The replay never downloads data.

| Name | Prepared files | Source and terms |
| --- | --- | --- |
| `trace` | `submits.tsv` | [Google cluster job submissions](research/recursive/replay.md#the-data), CC BY 4.0 |
| `helios` | `helios-earth.tsv` | [SenseTime Helios Earth](https://doi.org/10.1145/3458817.3476223), CC BY 4.0 |
| `nasa` | `nasa-july/*.tsv`, `nasa-august/*.tsv` | [July](research/recursive/nasa/july.md) and [August](research/recursive/nasa/august.md) Kennedy Space Center logs, freely redistributable |
| `seattle` | `2024-01.txt`, `2024-04.txt`, `2024-07.txt`, `2024-10.txt` | [Fremont Bridge crossings](examples/seattle.md), public domain |
| `motion` | `stw1.txt`, `stw2.txt`, `stw3.txt` | [Perera et al. marker motion](examples/README.md#check-transfer-on-measured-marker-motion), CC BY 4.0 |

The [corpus manifest](../examples/support/corpus/manifest.rs) lists upstream objects and terms, including the other optional sources.
