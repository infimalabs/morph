# What can a review predict?

**The same 1,495 lines can pass a 1,500-line check or fail a latched
1,000-line limit.** Keep the [measurement](#when-is-a-prepared-edit-cheap-enough-to-preview),
not the verdict. A finding warrants a response, not necessarily a cut:
deleting a necessary test and removing duplication can save the same space.

**A lower bound on prediction errors.** Group reviews by the input
available at prediction time. A deterministic rule gives one verdict
per group, so even the best hindsight rule misses at least the sum of
the minority counts. Two clean verdicts and one finding on identical
inputs force at least one error. More context can lower this in-sample
floor without improving accuracy on future reviews.

## What to carry between scales

Take a file of 50 lines and 150 lines in its siblings. Its share is one quarter. These three observations require different responses:

| Next observation (file, siblings) | File movement | Whole movement | File share |
| --- | ---: | ---: | ---: |
| (50, 150) | unchanged | unchanged | 1/4 |
| (60, 180) | up 20% | up 20% | 1/4 |
| (50, 100) | unchanged | down 25% | 1/3 |

A policy that sees only shares cannot distinguish holding still from uniform growth. A policy that acts whenever the file's share increases would act on an unchanged file in the third row. Repeating both measurements at every level does not fix this if every level drops absolute size. Conversely, looking only at a file cannot tell whether it grew alone or along with its environment. Compare it to its **siblings excluding itself**; using its parent as independent confirmation would partly count it twice.

Even absolute endpoints lose history. A file going `50 → 60 → 50` and one staying at 50 finish with the same scale. One made 20 lines of absolute movement; the other made none. Neither number tells us whether the edits bought understanding. Keep accepted revision identity, order and actual cost separately from accumulated scale. New, deleted and renamed units need their own events; do not manufacture finite log growth out of a zero baseline. Likewise, under a latched flex contract, the same value above base could mean temporary headroom or continuing latched debt: the bound rule depends on latch state and applicability. The state is not recoverable from the current value alone.

## When does the observation become available?

Predict the first verdict at handoff. Suppose clean is the majority.
Copying the previous first verdict differs from always guessing clean
only after a finding. If the conditional chance of another finding is
$p$, copying costs $1-p$ errors against $p$. Clustering above the base
rate does not justify switching labels until $p>1/2$ at equal costs.
A daily check cannot predict rework completed before the first check.

Use the first review, not the final clean verdict after repairs.
Reentering implementation after completion is a proxy for reopening;
waking from deferral isn't. Successful landings don't enumerate refused
attempts. Attribute declines or friction reports only when the task is
identified, not to whoever happens to hold a claim.

To compare inspection queues, freeze the rule before a later period,
group retries, give raw size and ordered growth the same review budget
and include unflagged files in blinded assessment. Price inspection
time and identify behavior a proposed change must preserve. A different
queue alone doesn't establish better findings.

## Will splitting this file save a retry?

**Move the point of contention, not just the module root.** Two
contributions to separate modules can still append to the same list.
Conversely two changes far apart in one function can merge cleanly.
This is a decision about *future edit sites*, not permission to remove
an existing check.

### What actually changed?

Count regular tracked `.rs` paths at the opening of 64 first-parent
transitions. Keep the opening cohort above 1,000 lines fixed. Count
a path once per transition, including additions and deletions in
the whole population. These are accepted trees, **not** conflicting
attempts, refused changes or measurements of delay.

| Opening → closing tree | Rust paths | Above 1,000 | Opening large paths touched / touched twice or more | Touches on opening large paths |
|---|---:|---:|---:|---:|
| Morph `79b8130d` → `51b79dc` | 1,580 → 1,614 | 23 → 23 | 1 / 1 | 24 |
| Consumer `d409e4d4` → `558b1af` | 1,825 → 1,848 | 161 → 162 | 68 / 35 | 132 |

| Rust path changes | Added / modified / removed | Registration only | Body signal | Other or unknown |
|---|---:|---:|---:|---:|
| Morph | 36 / 100 / 2 | 28 (25) | 102 (70) | 8 (3) |
| Consumer | 23 / 423 / 0 | 2 (2) | 272 (68) | 172 (50) |

Parentheses count test paths, not test logic inside other files.
All 24 touches of Morph's large files added one path attribute and
one module declaration to `tests/research_witnesses.rs` (1,439 → 1,487).
The consumer's 132 split into 1 registration, 73 body signals and
58 other. Neither log has an exact rename. At Git's 50% similarity,
both Morph removals look like edited moves into `examples/support`
(`ordered_receiver.rs` and `sha512.rs`); the table keeps both ends.
Do not infer that remaining additions are independent new work.

Replay with each local history at the stated end, `tip`:

```sh
git ls-tree -r "$tip~64"
git log --first-parent --diff-merges=first-parent --reverse --format=@%H \
  --raw --no-abbrev -M100% "$tip~64..$tip"
git log --first-parent --diff-merges=first-parent --reverse --format=@%H \
  --patch --diff-algorithm=myers -U0 --no-renames --no-color --no-ext-diff \
  --no-textconv "$tip~64..$tip" -- '*.rs'
```

Read blobs by ID with `git cat-file --batch`, count UTF-8 splitlines
and raw bytes, apply the raw deltas, and compare closing path/blob
pairs with `git ls-tree -r "$tip"`. On trimmed nonblank added and
removed hunk lines use these tests in order:

1. All lines match `^(#\\[path = .*\\]|(pub(\\([^)]*\\))? )?mod \\w+;)$`.
2. Any starts with `let `, `if `, `while `, `for `, `match `, the word
   `return`, or `assert!(`, `assert_eq!(` or `assert_ne!(`.
3. Otherwise unknown, including an empty edit. Test paths match
   `(^|/)tests?/|tests?\\.rs$`. These lexical signals do not parse macros
   or distinguish tests from helpers.

**Reconcile before judging.** The consumer's `gate/defaults/spice.toml`
at `558b1af` gives file lines/bytes 1,000/80,000 and routine lines/CCN
80/20 with 1.5 flex. Both tracked policies select `.rs` and neither
adds a path-specific limit here. No changed Rust postimage exceeded
1,500 lines or even 80,000 bytes. Morph added an example and enabled
three example tests; the consumer added four supplemental reach rules
and changed selection code. A change in selected work need not be a
change in any size limit. Morph's configured workspace and the
consumer's source command are distinct selection paths.

The raw scan matches the line and byte rulers, **not** an admission.
For a verdict require the selected tree, applicable scope, baseline,
resolved bound including any ratchet, parser and path-qualified key,
actor and live ledger (`gate/src/metrics/acquire/bounds.rs` and
`gate/src/state/bound.rs` at that pin). History alone lacks that join;
no historical breach count follows.

### Hold out actual merges

Run the [disposable replay](../../../examples/file_headroom/edits.rs)
with the pinned Morph commit available, `tar`, Git and a prepared
offline Cargo checkout. No host history is needed for this half.

```sh
cargo test --locked --offline --example file_headroom edits::parallel_edits -- --ignored --exact --nocapture
```

Freeze this rule **before** the controlled trials. For two planned
edit pairs of the same kind, predict a retry for two different inserts
at one end or edits to one line, none for disjoint paths or separated
hunks. Pay one per setup path written, one per extra rebuilt unit and
four per avoided retry as its value, including rereading the winning
file. Switch only on strict savings, preferring fewer moved declarations
on ties. These are example prices, not a fit to the histories. Unknown
future mix gives no basis to force a change.

Withhold `traffic_pairs` and either `anonymous_cycle` or `traffic_shift`.
Append both from one base, then reverse order from that same base.
Keep the test target and all external module and body paths. The
adjacent root moves 33 declarations beside their sources, removing
the attributes and including the original body. The partitioned
root includes two lists split before `n` without adding a namespace.
Use Git's three-way file merge on a shared path. On conflict read the
winner again and retry the other edit once. Compare the complete test
list and seven exact test verdicts, not just a nonempty filter.

The second experiment edits two arms of a one-line dispatch and two
distant operations in a 100-line function. Check every output on
`0..100`, split each into two helpers and recombine. Under the consumer's
Rust grammar (`gate/src/metrics/parser/complexity.rs`), 24 cases plus
default give CCN 26 even when formatted on separate lines. The long
straight-line body has CCN 1. Formatting changes one kind of interference
without changing that complexity.

| Two orders from fresh bases | Conflicts / retries | Setup paths from original |
|---|---:|---:|
| Original or adjacent, either pair | 2 / 2 | 0 or 3 |
| Partitioned, different halves | 0 / 0 | 5 |
| Partitioned, same half | 2 / 2 | 5 |
| One-line dispatch | 2 / 2 | 0 |
| Formatted dispatch or helpers | 0 / 0 | 1 |
| Long body, together or split | 0 / 0 | 0 or 1 |

The two orders test symmetry, not two independent historical arrivals.
Each retry reread the winner once: 55,241–55,245 bytes originally,
672–674 beside the modules, 391 within a partition, 361 for the
dispatch. Moving the list alone thus helps if rereading bytes costs
enough, despite saving no retries. After the cold build each change
of layout and each integrated pair dirtied one Cargo unit, never
the `ratio_record` nonuser. Exclude fixture resets and initial creation
of the routine target. These counts are not agent reading times,
nor a guarantee that a conflict-free edit is correct.

**Decision.** Against deleting the size check and leaving the source
alone, pay setup $S$ only if the number of future *avoidable* collisions
times the retry price exceeds $S$. With one additional build per layout
change, partitioning costs six, formatting two. At four per retry two
cross-half pairs save two net; one saves too little. Two same-half pairs
save nothing. Splitting on first conflict pays the first retry plus six
even when the second pair still collides. Formatting on first conflict
costs four plus two versus eight unchanged or two if done in advance.
With no further conflict, staying put wins. If the forecast switches
from cross-half to same-half, the partition loses its entire setup cost.

Under fresh, unclaimed flex the original file and both routines exceed
a base but not an elastic ceiling. With no committed ratchet they can
enter claim arbitration, not automatic repair. An inherited latch
instead holds its owner to base: formatting leaves CCN high and even
the stripped body exceeds 1,000 lines. The helper layouts put the
respective routines below both bases, buying no retries on the long one.
Redirecting a peer is not healing. Do not count a blocked edit as a
successful zero-cost intervention.

This supports removing **size alone as a reason to order a split**,
not replacing it with an automatic rewrite or claiming a production win.
At a separately authorized cutover inventory old path and routine
keys, historical policy revisions, rename chains, ratchets, owners,
expiry and sweep coverage. Resolve each outstanding obligation under
its recorded rule or explicitly retire it with provenance. Missing or
partial observations cannot discharge it; publish changes only on
accepted reconciliation. Preserve explicit caller limits and all
integrity, selection and verification rules. Without independently
observed repeated costs, prefer no new advisory rule.

## When is a prepared edit cheap enough to preview?

**Compose once and keep the bytes unless a cheaper check can rule an
edit out.** Reject early only if a lower bound strictly exceeds an active
line or byte ceiling. Equality doesn't exclude a fit. Compose on overlap
or missing evidence; check the actual selected bytes.

| What changed? | What still counts? |
| --- | --- |
| Rule or latch only | Reuse a raw count for identical bytes and parser. Apply the current rule; missing authority gives no verdict. |
| Arbitrary text edit | A quote requires the exact base, path, edit and policy. A rename or same-size substitution is no proof. Insertions can coalesce, edits conflict and newline counts change at a join. |
| Independent block elsewhere | With the proof below, use **current** total minus old block plus replacement. Never credit a pending trim. |
| Slot, dependency, boundary or partition changed or unverified | Discard the affected quote. Check directly. |

**When counts add.** The [structured replay](../../../checkout/tests/preview/transport.rs)
uses stable ordered slots of complete LF-terminated UTF-8 blocks without
NUL. Even CRLF stays inside one block. Revalidate the path, partition
revision, edit identity and bytes, old slot, separate enable flag and
both neighboring guards. An equal-length edit outside that footprint
can leave the quote valid. In six **generated** orders this predicts
both second-step crossings at 1,507 lines. Direct incremental counting
skips the same work without saving the old quote.

**What a clean merge doesn't prove.** Exact-base forecasts gave no
answer at either crossing in the separate [historical replay](../../../checkout/tests/preview.rs).
The four local Git objects in order are
[`0638192`](https://github.com/infimalabs/spice/blob/06381929a990aca641a31bbbb12683140f3ea5a5/windows/src/bin/windows-hosted/main.rs),
[`170f914`](https://github.com/infimalabs/spice/blob/170f9146fc752ae718d9ffb9c4aaa9627389c929/windows/src/bin/windows-hosted/main.rs),
[`ac8fbd1`](https://github.com/infimalabs/spice/blob/ac8fbd1dca1bf3b356c7566aa38df0c9e8daf574/windows/src/bin/windows-hosted/main.rs)
and [`b97c3ef`](https://github.com/infimalabs/spice/blob/b97c3ef422aa9cddc53aa9e28b887b78ab161925/windows/src/bin/windows-hosted/main.rs).
All six hypothetical orders apply each original before/after pair.
All 18 merges were clean; every order reproduced the fourth blob byte
for byte. With an initially clear latch and limits of 1,500 lines and
120,000 bytes, only ACB and CAB crossed, both at the second edit
(1,507 lines, 59,230 bytes). All five available forecasts fell below
flex. This tests neither historical readiness nor buildability nor the
actual latch at the time.

[Gate at `c25bf71`](https://github.com/infimalabs/spice/tree/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/gate)
checks the actual postimages with its [file parser](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/gate/src/metrics/parser/file.rs)
and [bound binding](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/gate/src/metrics/state_binding.rs).
The opening example assumes a clear latch and in-bound committed image
for flex. A prior latch or a changed measurement inheriting an above-flex
image imposes the base limit. Controls distinguish equality, line-only
and byte-only crossings, healing and invalid text. Nothing is published.

**What has to pay.** Scan identical ordered offers through the first
fit. In the congested generated queue, skipping two compositions and
file checks must pay for measuring three prepared pairs and checking
three base identities. The third edit still needs checking. One fitting
offer saves nothing; stale evidence adds preparation to all three
compositions, rebases and checks.

The four structured methods start with the same snapshots and offers.
Charge block validation, preparation, identity comparisons, peak storage
and retries against work avoided. Count bytes parsed before and after
composition, an upper bound on identity bytes compared, bytes sent to Git
where applicable, compositions, rebases, checks and invalidations.
These are logical counts, not disk reads or elapsed time; shared fixture
construction and language/build checks are excluded.

Generated controls need no consumer checkout:

```sh
cargo test --locked --offline -p morph-checkout --test preview -- --nocapture
```

For the opt-in replay, `MORPH_RUNNER_SOURCE` names a read-only Spice Git
repository that already has all five pins. Cache its Rust dependencies or
set `MORPH_RUNNER_VENDOR` to its prepared offline vendor directory. Nothing
is fetched by the replay or stored in Morph except generated test code.

```sh
cargo test --locked --offline -p morph-checkout --test preview -- --ignored --nocapture
```

## Can a prepared edit wait without making the same failed attempt?

**An admissible next edit is not an admissible schedule.** With headroom
of one line and ten bytes, the deltas `(1, 10)`, `(1, -20)`, `(-1, 20)`
allow the first edit but leave neither of the others admissible. Starting
with the second and then taking the third allows all three.

**Wait for the fact that can change the answer.** Start at 1,486 lines
with a hard cap of 1,500. Commit `+13` and withdraw `−12`: `+8` now
needs seven lines of committed relief or a new authoritative limit.
Changing preference doesn't help. Distinguish nothing ready, a scan
paused for more probes and an exhausted scan with reasons to wait.
A pause doesn't prove infeasibility; don't repeat a blocked scan unchanged.

The [generated queue](../../../checkout/tests/edit_queue/main.rs)
tests these three changes in all six priority orders (*What Morph can
carry through a change*, §8, 20 December 2026). Each edit replaces an
exact independent LF-bounded section. The control composes whole files,
counts newlines and bytes and compares every attempt, ready queue and
commit. Preparation takes a tick; at most one edit integrates per tick.
The temporary advisory target is 1,486 on ticks 1–3.

| Policy | Elapsed ticks, steady / temporary | Size checks, steady / temporary | Failed checks in each run | Probes, steady / temporary | Exposure, steady / temporary |
|---|---:|---:|---:|---:|---:|
| FIFO | 20 / 20 | 20 / 20 | 2 | 0 / 0 | 84 / 240 |
| First predicted fit | 18 / 18 | 18 / 18 | 0 | 20 / 20 | 70 / 198 |
| Trim first | 18 / 18 | 18 / 18 | 0 | 20 / 18 | 70 / 150 |
| Reserve positive lines | 18 / 30 | 18 / 18 | 0 | 28 / 42 | 0 / 49 |

Each policy prepares 18 edits per column. Trim first reads 36 extra
signs under the temporary target. Count only switches seen before
completion (two per full pulse). Exposure sums positive outstanding
work above target each tick. Reserve blocks new positive preparations
above target, at the cost of 12 ticks without an integration attempt
under the pulse versus none steady. Only steady reserve avoids exposure
throughout. Tightening below existing commitments needs a separate
transition; no policy revokes them.

**Use a direct scan for this small, complete queue.** It retains the
same rejected prefix and reasons and spends the same probes as
[`Cursor`](../../../src/search.rs) without constructing one. After
preparing three section pairs and their deltas, steady first-fit saves
two failed size checks for twenty probes. For those checks alone a
probe must cost less than a tenth of a failure. This excludes build,
deployment and other admission work; ticks aren't elapsed time.

**After restart**, bind the approved image to the immutable batch:
section IDs, before and after text and prerequisites. Check base, path,
holder, permit epoch and latch. After a lost acknowledgement retire a
pending edit only if an independent receipt matches revisions, removed
text and prerequisites **and** the committed section matches. Neither
an equal-size replacement nor a missing prerequisite passes. Each write
uses the original edit and checks current exclusive permission, inputs,
prerequisites and both hard limits.

Only the partially read preview saves a probe; two other restart cuts
save none. Each successful restore costs an image comparison and fresh
fence, plus a receipt check if the base advanced. The in-memory ledger
assumes the host durably publishes the current checkpoint and commit
record, binds candidate evidence and excludes old writers.

```sh
cargo test --locked --offline -p morph-checkout --test edit_queue -- --nocapture
```

## What makes a release recommendation complete?

**A and B both clear is different from A clearing twice.** Require a
trusted roster and one current final clearance per independent obligation.
Silence cannot close an unknown roster. A final negative can veto early;
conflicting finals mean inconsistent evidence, not “latest wins”. Wait
for resolution.

**What must survive.** Apply the [decision test](../../proofs/acquisition.md#sensefiberm)
to every possible continuation. For a fixed roster of $n$ irrevocable
positive checks, every subset can occur out of order. Take two different subsets
$A,B$ and exchange them if necessary so that some $i$ belongs to $A$ but
not $B$. Deliver precisely the complement of $A$ to both recipients.
The one that had $A$ can recommend; the other still lacks $i$. Thus
$2^n$ distinguishable states require at least $n$ bits and a set of seen
members attains the bound. If the sender instead guarantees an ordered
prefix, an $n+1$-position cursor names the next missing check. A trusted
end marker can suffice for completion alone under that stronger promise.
None of these counts includes roster identity, revisions, the check
result, contradictory evidence, or a fence.

**What survives a change?** Bind each report to its check, independent
origin, dependency, base, path, ordered edits, proposed bytes,
prerequisites, rules, latch, debt and review epoch. Keep only reports
the current roster revision certifies as unaffected. A different
proposal, even a same-size sibling, needs fresh reports. Resume only
from the host's current approved image.

**Recommendation is not publication.** Both arms independently compose
and admit the selected edit under current exclusive authority, scope
and prerequisites. The [generated replay](../../../checkout/tests/release/main.rs)
checks every small message prefix against all compatible final answers,
then attempts writes across restarts and scope changes. It assumes
trusted origins and atomic host operations, not a storage or authentication
scheme.

At equal deadlines and availability, reacquiring available results versus
requesting only missing checks costs **5 vs 2 checks** on repeat requests
and **5 vs 4** after selective revision. Check directly on quiet (2 vs 2)
or expired (3 vs 3) requests: retention saves nothing to pay for
verification, roster revision, scope storage or recovery. These bills
measure work, not network latency.

```sh
cargo test --locked --offline -p morph-checkout --test release -- --nocapture
```

## Which edit would repay a change of layout?

[`interference::advise`](../../../checkout/tests/support/interference_policy.rs) compares
the same ordered pair on legal layouts. Bind each arm to its transformed
tree and both edits to one ancestor and site generation. Save the arm and
its ordered outcomes together. A retry needs a previous content overlap;
a publish race needs a new baseline, not a charge for editing the file.
Keep scope refusals, failed admission and incomplete measurements out of
the price comparison. They cannot discharge an inherited obligation.

For each layout measure the retry count, bytes read again and all dirty
compiler units, including nonusers. If the measured cost falls by $d>0$
per pair, the first strict saving after setup $S$ comes at
$\lfloor S/d\rfloor+1$ pairs. This projects the *same* traffic, not a
frequency learned from successful commits. Changing the byte price can
justify a move even when every collision remains.

Can the caller afford to ask which list the next edits will hit?
The disposable caller gives both lists of measured bills (stay or split)
to [`morph::paid_read`](../../../src/paid_read.rs). Assume equal chances
of two cross-list pairs or two same-list pairs. Charge four per retry,
one per setup path or dirty unit, nothing per byte and one for the reply.
A perfect answer is worth buying. When half the replies in each case
arrive too late, the saving just covers the price: skip the measurement.
The caller supplies those chances and the deadline, not the Git log.

In both landing orders the generated registration split costs six
instead of ten for cross-list traffic, fourteen instead of ten for
same-list traffic. Formatting the short dispatch costs four instead of
ten. Dividing the long disjoint body costs four instead of two. These
are projected bills at the example prices, not measured elapsed times.

Run the [paired trial](../../../checkout/tests/interference.rs) with
`MORPH_RUNNER_SOURCE` pointing to a local consumer repository containing
`558b1af`. It compiles that revision's merge and footprint checks in a
disposable project. The admission check is a local build, not publication.

```sh
cargo test --locked --offline -p morph-checkout --test interference -- --ignored --nocapture
```

## When is the next review check worth buying?

**Knowing just the first target or just the second leaves the same
risk but calls for opposite next reads.** Buy the missing one, not a
duplicate. In the [generated batch](../../../checkout/tests/review_reads/main.rs)
two edits independently choose between two blocks with equal probability.
Prepare for shared or separate blocks. A wrong choice costs eight;
waiting costs four. Neither target alone changes the odds.

| Offered evidence | Decision at the example prices |
| --- | --- |
| Two timely reads at one each, direct composition at five | Buy both in order. Two beats stopping at four. Fixed order buys the same evidence with fewer evaluations than adaptive choice. |
| Half the second replies arrive late | Both fees remain due. Expected cost $2+4/2=4$ ties waiting; stop. |
| Composition at one | Compose once and keep the bytes. The chooser gets the same bytes but does more work. |
| Missing mandatory approval | Withhold the write at **any** price. |

Build loss columns only for legal choices at each observed history,
under the same purse, order and deadline. An independent control
enumerates complete two-stage policies and plays out their branches.
Count loss cells, comparisons, trees and branches separately from fees,
losses, compositions and scope checks. Against the five-unit direct route,
extra work must cost **less than three**; these are assumptions, not
measured savings.

Bind each approval to its proposal and check the shared prerequisite
against both. A veto, missing report or equal-size substitution leaves
the file untouched. Compose only the selected route unless already composed.

Restore the accepted scope, attempt and debit, **not** a fresh deadline.
An obsolete or unverified reply cannot complete a purchase; changed base
or roster invalidates it. Expiry follows the modeled timeout without a
second debit. The host supplies the current accepted image, monotone
review identity and authoritative time.

```sh
cargo test --locked --offline -p morph-checkout --test review_reads -- --nocapture
```

## Should the next edit carry a repair?

**Keep the file and slow-check preview.** In a [generated comparison](../../../checkout/tests/repair.rs)
two repairs in different files can share a build the next edit already
needs. A third repair in the first file needs a different build. Grouping
by that reach and reserving one review for a registry split does as well
as searching all compatible schedules. Both lose when the writers return
to the same half. A slow check's median says nothing about whether its
work delays that edit.

Three of four reviews are free now. The next wave clears all remaining
obligations. Charge two per visit, four per build, two per child, two per
review, one per reread, one per regrouped fingerprint and two per deferred
repair. Two competing splits touch the same hunk; either costs four plus
its review. Additional observations cost one each for reach or priority,
interference and expected reuse. These are example prices, not seconds.
Predict three retries avoided by splitting on the first field of a key.
Then try three pairs of appends from a common base in both orders, changing
which field distinguishes the writers. Each stale offset costs five plus a
reread. Compare with deferring everything, file order, highest excess first
and grouping by reach alone.

At those prices file order costs 48 either way. The joint plan and the
direct rule (take the profitable split first, then fill by reach) both
cost 44 when the split saves all three retries and 62 when it saves none.
So the gain is four, the loss fourteen. Against file order the forecast
must be right more than $7/9$ of the time on this two-outcome mix. The
comparison gives no estimate of that probability.

```sh
cargo test --locked --offline -p morph-checkout --test repair -- --nocapture
MORPH_RUNNER_SOURCE=/path/to/checkout cargo test --locked --offline -p morph-checkout --test repair -- --ignored --nocapture
```

The second trial builds the consumer's grouping code at `558b1af` twice
in one disposable executable, with typed rows instead of rendered messages.
One branch replaces grouping by path with the [joint choice](../../../src/menu.rs).
Both preserve first observations, pending covers and the dedicated child
for each slow check. Optional work cannot cover debt or grant a peer pass.
An accepted preview would need to bind commitments and the observation
window, not just the median. The preview runs no tests. A separate explicit
measurement request exercises stable Rust's refusal to produce a per-test
report. Neither branch can publish anything.

## Does moving file allowances pay on later revisions?

**Size transferred; chasing recent growth did not.** Among equal,
size, growth and sticky grants, the rule picked on early JSON revisions
was also cheapest on both later samples. On net demand, growth covered 411 more lasting
bytes than size on Bytes, but moved 315,730 more quota bytes. The small
gain over size from *permuting* historical weights on Bytes went the
other way on JSON. Neither history warrants adding a predictor.

The [replay](../../../examples/file_headroom/measured.rs) uses local Git
histories of [Serde JSON](https://github.com/serde-rs/json/tree/762783414e6c4f8d670c9d87eb04913efb80d3be)
(MIT or Apache-2.0) and [Tokio Bytes](https://github.com/tokio-rs/bytes/tree/19d1427c971f6b619356966163459e43f797de2f)
(MIT). To prepare fresh directories and then compare offline:

```sh
git clone --bare --single-branch --branch v1.0.140 --depth 129 https://github.com/serde-rs/json.git target/replay/json-7627834.git
git clone --bare --single-branch --branch v1.10.1 --depth 129 https://github.com/tokio-rs/bytes.git target/replay/bytes-19d1427.git
cargo run --locked --offline --example file_headroom -- target/replay/json-7627834.git target/replay/bytes-19d1427.git
```

**What was available?** Start with the complete tree 128 first-parent
steps before each pinned commit. Count regular `.rs` files under `src`,
`examples` and `tests`, excluding `vendor`, `generated`, `fixtures` and
`target` components. Keep exact Git renames, not edited moves. Check
every path and size against `ls-tree` at all 129 snapshots. The opening
inventories have 70 and 30 files; across snapshots 8,786 and 3,874 entries
qualify and 2,853 and 1,751 do not. Missing history is an error.

Warm up for 16 transitions. In the next 48 on JSON, pick the cheapest
simple rule on net demand for the first 40, reserving eight so no
persistence score uses a later observation. Freeze that choice. Score
the next 56 on both histories, using the final eight only to finish
the windows. Keep every transition, including 8 and 7 with no eligible
edit. Before each change allocate the [usual extra bytes and birth
reserve](../handbook/hosts.md#should-a-file-earn-room-to-grow-from-its-existing-foundation).
Use the full extra for 16 scored steps, halve it rounding down for 24,
then restore it for 16. Recompute the reserve from that amount. Never
restart the grants at a boundary.

**Who gets the room?** Split by cumulative integer cuts in path-component
order. Equal uses unit weights. Size, growth and support add one to,
respectively, current bytes, positive change over four steps, and the
minimum size now and four and sixteen steps ago (absent means zero).
Permuted rotates support weights within each directory and binary size
band. Nested repeats the support rule on group totals at each fork.
Sticky starts equal, keeps surviving grants, divides any surplus equally
and cuts proportionally only when necessary. It minimizes movement, not
shortfall. Pool commits a single pot for existing files. It takes requests
at admission, not before the edit, and covers as many bytes as possible
without knowing which will last. Both that pot and the separate birth
reserve prorate shortages by request size in file identity order.

Gross counts positive increases. Net spreads positive tree growth over
those increases; a deletion can hide an unrelated birth. Lasting demand
is the charged increase still above the parent size eight transitions
**after** the edit, capped at the charge. Credit served bytes to lasting
first. This scores endpoints, not continuous survival or line identity.

| 56 steps | No demand | Demand | Lasting | Size short: lasting / temporary | Pool short: lasting / temporary |
| --- | ---: | ---: | ---: | ---: | ---: |
| JSON net | 33 | 12,756 | 8,799 | 1,660 / 1,940 | 0 / 0 |
| JSON gross | 32 | 12,767 | 8,810 | 1,660 / 1,940 | 0 / 0 |
| Bytes net | 26 | 48,850 | 47,491 | 33,156 / 506 | 3,749 / 377 |
| Bytes gross | 24 | 49,610 | 48,179 | 33,746 / 508 | 3,749 / 377 |

**When is pooling worth asking for?** In sixteenths charge 64 per
lasting byte short, 16 per temporary byte short, one per absolute byte
change in each grant (including reserves, births from zero and retirements
to zero), one per current file and one per historical size lookup.
Charge $p=16$ per positive centralized file request, including births.
These are example prices, not measured time. Unused allowances expire:
even the 593,356 unused byte-steps under size on Bytes net cannot cover
a request at a different file or time.

At these prices size costs 176,491 and 2,147,603 on net demand.
Against size the pool saves $137662-30p$ and $1884326-44p$ respectively;
on gross demand the savings are $137662-31p$ and $1922118-46p$.
Above each break-even ratio size wins. Changing this price cannot
reorder the simple rules: all make the same birth requests. Pooling
removed the entire shortfall only on JSON. It needs coordination the
other policies avoid. These accepted edits cannot tell us what a real
limit would have delayed, prevented or improved.

## What does delaying a notice save?

One delivery counts as one interruption. Its first acknowledgment is
observable, not the time spent reading. Two requests batched at the
second arrival save a delivery but add the entire interarrival gap
to the first acknowledgment if response lags stay fixed. Shift dependent
proposals with delivery, holding service lifetimes fixed. Integrate
admitted tasks until observed termination; leave unresolved work open
and count tasks waiting outside any admission cap separately.

One control posts a price each second: mean dispatch-to-acknowledgment
delay among **already answered** deliveries times tasks open at that
second's start, rounded up; zero before any answer. Accumulate one
item-second per queued item. When accumulated wait reaches the current
price send that recipient's batch and clear its balance. Admission has
its own balance. These units
are chosen, not a measured cost of attention.

For an optional information dependency, freeze the price when both
tasks have a phase. Release on settlement or expiration of that many
seconds, whichever comes first. A result arriving one second later
cannot have informed that decision. Hard prerequisites never expire
under this rule. See the separate [notice comparison](../recursive/notice.md)
for priced job signals.
