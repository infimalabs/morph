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

## How do I use the control library?

Use `morph-control` to propose a next start, not to grant a permit. This
experimental API comes from the [source checkout](../README.md#full-source-checkout),
not crates.io or the kernel archive. Pin the revision you tested; there is
no stable API or ABI promise. Use Rust and Cargo 1.97.1 or later.
The library uses neither `std` nor an allocator. Keep `control/` and the
kernel sources from the same checkout. The retry and menu planners use
Morph with default features off. This recipe needs no registry dependency, build
script, or checkout lockfile.
Keep the [Apache-2.0 license](../LICENSE) with distributed copies.

In a new project next to the `morph` checkout, put this in `Cargo.toml`
and the next block in `src/main.rs`. Run `cargo run --offline` there.

```toml
[package]
name = "control-caller"
version = "0.1.0"
edition = "2024"

[dependencies]
morph-control = { path = "../morph/control" }
morph = { path = "../morph", default-features = false }
```

```rust
use morph_control::{Constraint, Offer, Room, Window, choose};
use morph::partition::ordered::Cut;
use morph_control::partition::{Estimate, Refusal, partition};
use morph::menu::{self, Error, Table};

fn admit(window: &mut Window, menu: &[Offer]) -> Option<Constraint> {
    let proposal = choose(*window, menu);
    if let Some(index) = proposal.selected {
        // This caller owns the ledger and admits synchronously.
        let total = window.active.checked_add(menu[index].starts).unwrap();
        assert!(total <= window.ceiling);
        window.active = total;
    }
    proposal.first
}

fn main() {
    let mut window = Window { ceiling: 3, active: 1, room: Room::Fresh(1), progress: false };
    let small = Offer { starts: 1, demand: 1, saving: 4, transition: 1 };
    let large = Offer { starts: 2, demand: 2, saving: 9, transition: 1 };
    let menu = [small, large];
    let first = admit(&mut window, &menu);
    println!("start {} {first:?}", window.active);
    window.room = Room::Stale;
    let next = admit(&mut window, &menu);
    println!("stale {} {next:?}", window.active);
    window.ceiling = 1;
    let refused = admit(&mut window, &menu);
    println!("drain {} {refused:?}", window.active);

    type Menus = Table<2, 4>;
    let wait = Some(menu::Offer::default());
    let quote = |o: Offer| Some(menu::Offer {
        spend: o.starts, demand: o.demand, saving: o.saving, transition: o.transition,
    });
    let left = Menus::leaf(0, 0, &[wait, quote(small)]).unwrap();
    let right = Menus::leaf(1, 0, &[wait, quote(large)]).unwrap();
    let joint = left.join(&right).unwrap();
    let pick = joint.select(2, 0, |o| o.demand <= 2).unwrap();
    println!("join {:?}", pick.plan.selected);
    assert!(matches!(left.join(&left), Err(Error::Overlap)));

    let items = [
        Estimate { ticks: Some(2), retries: 0 },
        Estimate { ticks: Some(2), retries: 3 },
    ];
    let mut scratch = [Cut::default(); 2];
    assert!(matches!(partition(&items, 4, 5, &mut scratch[..1]), Err(Refusal::Storage)));
    let mut cuts = partition(&items, 4, 5, &mut scratch).unwrap();
    println!("cuts {:?}", [cuts.next(), cuts.next()]);
    assert_eq!(cuts.next(), None);
}
```

- [`choose`](../control/src/lib.rs): `room` observes **additional** load;
  missing, stale and measured zero are distinct. Only explicit idle
  progress can override the room test for one profitable start.
  `ceiling` is hard permission; `active` counts existing commitments
  including reservations. The example starts one job (net saving 3),
  starts none on stale evidence, and keeps both commitments when the
  ceiling falls to one. `first` names a constraint encountered, not
  necessarily a refusal of the selected offer. A concurrent host must
  recheck eligibility and reserve against the live ledger. A new
  limit or observation never releases an existing grant.
- [`menu::Table`](../src/menu.rs): keep leaf IDs, option positions
  and coupling domains stable. Disable an option with `None`, without
  shifting the menu. Join only disjoint, independent menus whose
  charges add. Price overlapping work as one joint menu. Each leaf must
  choose; include an explicit wait if legal. Only the larger start fits
  at the best net saving here. A room change just reselects at the root;
  eligibility changes rebuild the affected path. On `TableFull`, supply
  more rows per node or price a smaller legal problem, not a partial plan.
- [`partition`](../control/src/partition.rs): the host owns canonical order,
  item identity, proof compatibility and actual deadlines. Charge the
  dispatch tariff and repeated prefix work in the same ticks over the same
  window. One group costs 4 plus 6 in the example; two groups cost 8.
  On `Storage`, provide one reusable scratch slot per item. Missing
  duration is not zero; on unknown or oversize, get evidence or use a
  legal host fallback, not a partial cut list.

The [pinned dispatcher replay](research/recursive/governor-account.md)
uses the same dependency in a disposable consumer. The import can replace
its width calculation, not measurement-to-room mapping, action grouping,
fences or live reservation. Keep a direct fixed-width rule when the host
only allows serial execution: there is no width choice to price.

## How do I resume an eligibility search?

Use [`morph::search`](../src/search.rs) when a valid witness suffices but
inspection can stop before the domain is covered. Keep the ordered view
and the eligibility rule with the cursor. If either changes, restart or
revalidate; the same ordinal no longer certifies the same prefix.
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
