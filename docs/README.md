# Morph documentation

Start with the [library examples](../README.md). Use this index to find an operation, its guarantees, or the evidence behind it.

| If you want to… | Start here |
| --- | --- |
| Use the crate | [Crate API](../src/lib.rs) (`cargo doc --no-deps`). [`Credit::grant`](../src/credit.rs), [`Partition::locate`](../src/partition.rs) and [`price_read`](../src/paid_read.rs) need neither `std` nor an allocator. |
| Run a kernel example | [Change the shares mid-run](research/handbook/grants.md#fair-grants-when-priorities-change-midstream), [find which record owns a byte](../README.md#which-record-owns-this-byte), or [restart an account](proofs/recipes.md#corerecipeentitle--resume-an-account-after-demand-changes). |
| Check a guarantee | [Kernel proofs](proofs/README.md), [an example with changed weights](proofs/weights.md#who-owns-unit-7), and [what each kind of evidence supports](#what-can-a-caller-rely-on). |
| Find an operation or a term | [Atlas toolbox](atlas/toolbox.md), [mathematics guide](math/README.md), and [local and standard names](math/nomenclature.md). |
| Inspect a picture | [Run the viewer](../viz/README.md) or look up a control in the [scene reference](../viz/docs/views.md). |
| Repeat an experiment | [Runnable examples](examples/README.md), [research by question](research.md), and [research decisions](program.md). |
| Trace a result to its source | [Contributions](contributions.md) and [references](references.md). |

Only the atlas and proof files named in [Cargo.toml](../Cargo.toml) ship from `docs/` in the library package. The `examples/` directory and viewer require the full checkout. See [recording sources and terms](#replay-recordings) for the replay data.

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

## How do I revise a budgeted decision in Rust?

Use the [executable Rust decision guide](rust.md) shipped with the crate. Its budgeted restart recipe carries the exact range, option and commitment; its other recipes show which state to keep and when to withhold an action.

The [pinned dispatcher comparison](research/recursive/governor-account.md) tests host policies in the checkout, separately from the shipped guide.

## How do I decide after a command set changes?

[`morph::machine`](../src/machine.rs) requires `std`, not `experimental`.
Compile complete finite deterministic tables, using one row per
underlying state and one column per modeled command. A command either
succeeds and produces the next row's reading, or refuses without a
transition. Label the same domain with the same ID only when both tables
use the same underlying rows in the same order. Bind saved classes and
command columns to the exact table that issued them.

`migrate`'s separating word refutes interchangeability; it neither
identifies the actual state nor grants permission to run the word.
`old.carry(saved, &target, limit)` keeps every compatible opening and
its current class. `predict(Probe::Command(column))` gives a common
reading or refusal, or two outcomes that disagree. Equal readings need
not imply equal successor classes. Only apply an admitted observation
with `observe`; `retain_openings` filters a verified delayed reply by
the original row, not the advanced class. Contradiction leaves the
set unchanged. Missing or stale replies are not observations. Keep
request identity, source, ordering, host guards and authorization
outside the model. Distinct refusal reasons are not represented here.

The [session receiver](examples/session.md#can-useful-commands-run-while-repair-is-in-flight)
keeps its wire and timing rules. The [standalone workflow preflight](../checkout/tests/support/workflow_preflight.rs)
uses generated flows and the adjacent-phase and final-phase rules from
[Spice `c25bf71`](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/board/src/phase.rs#L29-L87),
not the live board or its claim checks. Each workflow table has 13
readings and class indices, with 13 old or 52 expanded destinations.
Compilation has two temporary index arrays and at most 13 refinement
rounds per table. Reopening scans the old class indices at most twice
and stores two words per compatible opening (three pairs before the
first issue). Forecast and application visit at most the surviving
pairs once each; a late opening reply takes one more pass without
replaying the prefix. If the exact flow and phase are known, use direct
adjacency and final-phase tests instead; no retained set or compilation
is needed. The session's direct parity rule is cheaper for its fixed menu.

The [ring election replay](research/recursive/ring/election.md) keeps
compatible openings whose infinite readings agree but whose roles differ.
It checks whether another observation could settle the local role.

```sh
cargo test --locked --offline -p morph --lib machine::
cargo test --locked --offline -p morph-checkout --features experimental --example session clock_repair
cargo test --locked --offline -p morph-checkout --test checkout_consumer documented_consumer_builds_from_the_archive -- --ignored
```

## How do I resume an eligibility search?

Use [`morph::search`](../src/search.rs) when a valid witness suffices but
inspection can stop before the domain is covered. Keep the ordered view
and rule with the cursor. Ordinary inspection refuses a different scope.
For a new view, either restart or attest the unchanged prefix as described
below; the same ordinal does not certify the same coverage.
`First` stops at an unresolved predecessor. `Any` can defer unresolved
slots and take a later witness; its caller chooses how many gaps to
retain. If it runs out of slots, the unknown at the cursor has not been
excluded. Recheck after new evidence arrives; only complete rejection
proves absence. The returned witness is not permission to act on it.

The [phase exchange](../examples/phase_read/fixture.rs) supplies the
channel-first onset order and transfers the donor's actual count. The
[Salem tap](../examples/pump_entry/salem/carrier.rs) supplies predictions
in offer order; the witness carries both predictions to the one extra
read. Both callers drop their local first-match traversal. The search
does not plant a deficit without a donor, buy a tap with equal
predictions, or turn a contradictory reply into a match.

For the [generated sparse scan](../src/search/tests.rs), a witness at
slot 16 takes 17 inspections with restart at every two-probe boundary.
Replaying the prefix at those boundaries takes 89. Forgetting the
position spends 18 and still has no answer. Reusing the same witness
takes no further probe; changing the rule to reject all slots takes 17,
and reversing the view puts the witness first. These are predicate-call
counts, not runtime measurements. Uninterrupted `find` takes the same
17 without a checkpoint. If every indexed slot is already known
eligible, direct indexing needs no eligibility probe, even at a billion
and one slots.
On the ARM64 replay, the inline cursor without gaps occupies 56 bytes and
the witness with one ordinal as evidence occupies 40. Those are native
Rust sizes, not a persisted format. An uninterrupted scan retains no
checkpoint; prefix replay needs its retry boundary but no evidence.

```sh
cargo test --locked --offline -p morph --lib search::tests -- --nocapture
```

### What can I keep when the candidate list changes?

Save the scope, order, `position()` and `deferred()` in its returned
order. Use `Cursor::restore` in the next process to check the image’s
shape, not its authenticity or the validity of past rejections. Bind that
image to the ordered view and eligibility evidence in your own durable
envelope; do not spend a stale checkpoint or an old witness.

When the host can certify an `UnchangedPrefix`, pass it to
[`Cursor::transfer`](../src/search.rs). It binds the source, destination
and search order and keeps at most the already covered prefix. Earlier
unknowns remain in FIFO recheck order; anything at or beyond the cut is
unvisited in the new view. Invalid bounds or source leave the old cursor
untouched. A successful transfer neither probes nor grants permission.
Check the new scope again when resuming and revalidate before acting.

Certify slot identities, traversal and continuing validity of prior
rejections. Same length, bytes or candidate IDs alone are not enough:
actor, rule, time and eligibility evidence can change which candidates
pass. An authenticated edit boundary can avoid comparing an unchanged
prefix; the replay instead charges literal row comparisons and refuses
to reuse coverage across changed authority. If the caller cannot prove
a prefix, start from zero. `First` still requires every predecessor to
be ruled out; `Any` may return a later confirmed match, never absence
while any unresolved slot remains.

The [standalone replay](../checkout/tests/search_transfer.rs) builds
with only `morph`, default features off. It saves First and Any in one
process and resumes in another. The save process sends the generated
images separately to the runner, which retains them and supplies the
approved bytes to each new process. Exact comparison comes before shape
and scope checks; no probes run until all images are accepted. Replacing
a valid Any image by one with the same scope and frontier but different
gaps, or a valid First image by one with less coverage in the same scope,
is refused. With the rightful Any images, gap queue `[1, 0]` leaves
an unresolved candidate while `[0]` returns absence. The rightful
First images probe different next slots. This trusts the runner’s
separate channel and publication, not
the file's name or directory; it is not an authentication protocol.

The generated dispatcher uses the
[host-ranked offer order](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/board/src/next.rs#L526-L556);
its generated room scan finds the first owed row of a
[validated snapshot](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/spice/src/rooms/catch_up.rs#L87-L139).
Neither simulation replaces ranking, source validation or delivery.

The dispatcher spends six prefix comparisons and two new probes
after the append, versus eight probes from zero. The room checks all
four ordering edges in either arm, then spends five prefix comparisons
and one new probe instead of five probes after a suffix replacement.
With the same certified cuts, direct repair gives the same answers and
probe counts. Both arms use `certify` to check authority and ordered rows,
and `image::save`, `image::open` and `image::decode` to save, compare and
check the image. The shared envelope moves one approved copy per saved
scan through the runner; it compares the entire file on success. A
two-gap text image is 15 bytes, not an ABI. The replay builds the consumer
once and starts one save and three resume processes, two of which are
substitution controls. That setup is not charged to either repair arm.

After those shared checks, [`repair_direct`](../checkout/tests/search_transfer/host.rs)
has seven nonbrace body lines: clamp the frontier, reserve fixed gap
scratch, track its length, filter in FIFO order, write and count the kept
gaps, and call checked restore. The transfer arm is one call and needs
constant extra scratch. Count only nonblank, non-comment, nonbrace lines
inside the repair body or at its transfer call site; exclude cloning for
the comparison and subsequent probes. `First` needs no gap storage. In
`Any`, direct repair checks both saved gaps and rebuilds the retained one;
transfer checks both and keeps that one in place. When the old frontier
survives, transfer does not walk the saved gaps. Setup and validation can
outweigh saved probes when the predicate is cheap; keep a plain scan for
that case.

```sh
cargo test --locked --offline -p morph-checkout --test search_transfer -- --nocapture
```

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
