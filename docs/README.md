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

Import only `morph`. Use Rust and Cargo 1.97.1 or later and a prepared,
unpacked [library archive](../README.md#check-a-change) named `morph-0.1.0`
next to a new project. No registry dependency or source checkout is needed
to build the caller. This is a source dependency, not a crates.io release
or an ABI promise. Keep the [Apache-2.0 license](../LICENSE).

Put this in `Cargo.toml`:

```toml
[package]
name = "budget-caller"
version = "0.1.0"
edition = "2024"

[dependencies]
morph = { path = "../morph-0.1.0", default-features = false }
```

In `src/lib.rs`, group three ordered jobs into launchable ranges. Each
item adds one seat to the batch; either range may explicitly wait.

```rust
#![no_std]
use morph::menu::{Error, Offer, Table};
use morph::partition::ordered::{Cut, Span, minimize};

pub type Range = (usize, usize);

pub fn ranges() -> [Range; 2] {
    let mut scratch = [Cut::default(); 3];
    let plan = minimize(3, &mut scratch, |start| move |end| {
        let n = (end - start) as u128;
        if n <= 2 { Span::Cost(3 + n * n) } else { Span::End }
    }).unwrap();
    let mut ranges = plan.ranges();
    core::array::from_fn(|_| {
        let r = ranges.next().unwrap();
        (r.start, r.end)
    })
}

pub fn propose(
    ranges: [Range; 2], live: Option<Range>, ceiling: usize, fresh: bool, tariff: u32,
) -> Result<[Option<usize>; 2], Error> {
    let held = live.map_or(0, |(a, b)| b - a);
    let offer = |i: usize, saving, units: u64| {
        let (a, b) = ranges[i];
        // Stale readings and already committed ranges allow no new start.
        (fresh && live != Some(ranges[i])).then_some(Offer {
            spend: b - a, saving, transition: units * u64::from(tariff), ..Offer::default()
        })
    };
    let wait = Some(Offer::default());
    let first = Table::<2, 4>::leaf(0, 0, &[wait, offer(0, 8, 2), offer(0, 5, 0)])?;
    let second = Table::leaf(1, 0, &[wait, offer(1, 5, 1)])?;
    Ok(first.join(&second)?.select(ceiling, held, |_| true)?.plan.selected)
}
```

In `src/main.rs`, let the first invocation record the selected range
before lowering its ceiling. Run `cargo run --offline -- start` once in
a fresh directory, then `cargo run --offline -- resume` there.

```rust
use budget_caller::{propose, ranges};
use std::{env, fs, io::Write};

fn main() {
    let ranges = ranges();
    if env::args().nth(1).as_deref() == Some("start") {
        let pick = propose(ranges, None, 2, true, 1).unwrap();
        let i = pick.iter().position(|&id| id != Some(0)).unwrap();
        let (a, b) = ranges[i];
        let mut receipt = fs::File::create_new("commitment").unwrap();
        writeln!(receipt, "1 {a} {b} {}", pick[i].unwrap()).unwrap();
        println!("start {pick:?}: {a}..{b}");
    } else {
        let receipt = fs::read_to_string("commitment").unwrap();
        let mut saved = receipt.split_whitespace().map(|n| n.parse::<usize>().unwrap());
        let stamp = saved.next().unwrap();
        let live = (saved.next().unwrap(), saved.next().unwrap());
        let option = saved.next().unwrap(); // stable within this range's menu
        assert!(ranges.contains(&live));
        println!("reopened {a}..{b} option {option}", a = live.0, b = live.1);
        println!("drain {:?}", propose(ranges, Some(live), 1, false, 1));
        // Restarted at epoch 2. The old reading is stale; the grant is not.
        let stale = propose(ranges, Some(live), 3, stamp == 2, 1).unwrap();
        println!("stale {stale:?}");
        let next = propose(ranges, Some(live), 3, true, 1).unwrap();
        println!("fresh {next:?}");
        // Separate quote on an idle account at a new tariff, not a release.
        let repriced = propose(ranges, None, 2, true, 4).unwrap();
        println!("repriced {repriced:?}");
    }
}
```

The two-seat start uses option 1. At ceiling one, the live range exceeds
the ceiling by one; no new grant is made. Restart keeps the exact range
and option, not just the total committed. Only fresh evidence admits the
other range.
At tariff four, option 2 wins in the first menu. It uses the same seats as
option 1 and disappeared from the table at tariff one: reprice the original
offers, not the retained rows. With identical prices and eligibility, a
ceiling change can query the retained table without reconstructing it.

Keep roster order, range and option identities, tariffs, observation
epochs and commitments in host state. A previous reading is not a permit
or a release. The sample has one writer and a generated ledger; a real
host must revalidate and commit before dispatch and attest each release.
[`minimize`](../src/partition/ordered.rs) needs a scratch slot per item;
unknown work is not free and a failed cover is not a partial plan.
[`Table`](../src/menu.rs) needs a row per attainable resource pair at each
node. Refused joins need disjoint menus or one jointly priced menu, not
separate permits. Where only a single batch can start, use
[`menu::single`](../src/menu.rs) or direct code if there is nothing to rank.
The [pinned dispatcher comparison](research/recursive/governor-account.md)
is checkout research; its host policies are not in the archive.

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
process and resumes in another. Its generated dispatcher uses the
[host-ranked offer order](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/board/src/next.rs#L526-L556);
its generated room scan finds the first owed row of a
[validated snapshot](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/spice/src/rooms/catch_up.rs#L87-L139).
Neither simulation replaces ranking, source validation or delivery.

The dispatcher spends six prefix comparisons and two new probes
after the append, versus eight probes from zero. The room checks all
four ordering edges in either arm, then spends five prefix comparisons
and one new probe instead of five probes after a suffix replacement.
With these same cuts, direct continuation spends the same probes.
The library replaces the caller’s minimum, stable gap filter and
shape rebuild with one transfer call; it does not remove prefix
certification. `First` needs no gap storage. `Any` saves one ordinal
per pending gap; the replay’s two-gap text image is 15 bytes, not an
ABI. Transfer uses constant scratch, visits at most the saved gaps,
and visits none when the old frontier survives. The replay builds the
consumer once and uses two process starts. Setup and validation can
outweigh saved probes when the predicate is cheap; keep a plain scan
for that case.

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
