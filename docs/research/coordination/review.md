# What can a review predict?

**A finding warrants a response. It doesn't tell you whether to shrink
a file.** Deleting a necessary test and removing duplication can produce
the same size change. A review records a verdict on a contract, not the
benefit of changing a particular file or the reviewer's surprise.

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

### When is a prepared edit cheap enough to preview?

**For an arbitrary edit, reuse a quote only on its exact base and
policy.** Valid complete LF-terminated UTF-8 blocks without NUL give
additive line and byte counts:
all separators are internal to their blocks, including CRLF. A structured
composer may subtract and add counts at proven disjoint block addresses.
Do not apply that rule to arbitrary Git edits. Overlapping edits can conflict;
identical insertions may merge once, and splitting a newline can change the
count at the join. A rename, same-size replacement, or changed policy or latch
does not preserve a quote.

The [historical replay](../../../checkout/tests/preview.rs) reads the four
local Git objects in chronological order:
[`0638192`](https://github.com/infimalabs/spice/blob/06381929a990aca641a31bbbb12683140f3ea5a5/windows/src/bin/windows-hosted/main.rs),
[`170f914`](https://github.com/infimalabs/spice/blob/170f9146fc752ae718d9ffb9c4aaa9627389c929/windows/src/bin/windows-hosted/main.rs),
[`ac8fbd1`](https://github.com/infimalabs/spice/blob/ac8fbd1dca1bf3b356c7566aa38df0c9e8daf574/windows/src/bin/windows-hosted/main.rs)
and [`b97c3ef`](https://github.com/infimalabs/spice/blob/b97c3ef422aa9cddc53aa9e28b887b78ab161925/windows/src/bin/windows-hosted/main.rs).
Each hypothetical order uses the original before/after pair at every step
and compares the final bytes, not just the counts. The initial clear
counterfactual uses 1,500 lines and 120,000 bytes. This is not a reconstruction
of simultaneous readiness, buildability, or historical Gate state.
All 18 merges were clean, and all six orders ended at exactly the fourth
blob. Only ACB and CAB crossed: both reached 1,507 lines and 59,230 bytes
on their second edit. Exact-base forecasts answered five steps, all below
flex; they could not identify either crossing in advance.

[Gate at `c25bf71`](https://github.com/infimalabs/spice/tree/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/gate)
checks the actual postimages with its [file parser](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/gate/src/metrics/parser/file.rs)
and [bound binding](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/gate/src/metrics/state_binding.rs).
At 1,495 lines with a clear latch and an in-bound committed image, the line
check is under flex. A prior latch holds it to 1,000. A changed measurement
inheriting an above-flex committed image is also held to base. Measurements
at equality, line-only and byte-only crossings, healing and invalid text
are distinct. Missing authority gives no prediction. No ledger is published.

Freeze the choice rule before the generated workloads: same ordered
candidates and same file check, reject a known crossing early, compose on
an unknown, and check anything selected. Count candidate bytes parsed to
prepare a forecast, an upper bound on bytes compared for identity, total
bytes passed to Git, bytes parsed after composition, compositions, rebases,
checks, invalidations and peak forecast storage. Shared fixture construction
and language/build checks are outside this file-only comparison. These are
logical counts, not elapsed times or disk reads. If preview requires the
composition itself, keep that output; at best this is the direct path.
Buy a forecast only if avoided composition and file-check work outweigh
these additional reads, comparisons and retained state. One fitting edit
or a stale base offers no savings.
The generated congested queue avoids two compositions and checks before
selecting the same third edit. Those two savings must pay for measuring
three prepared pairs and checking three base identities, including the
fitting edit, whose postimage is still checked. With stale evidence, all
three compositions, rebases and checks remain and preparation is extra.
Do not make the preview unconditional. Keep direct composition without
already available measurements or demonstrated savings.

**What can survive a change of base?** The
[structured replay](../../../checkout/tests/preview/transport.rs)
gives the editor stable, ordered slots in a versioned partition.
An edit sets one slot from a prepared body and a separate enable flag.
It names both neighboring guards. Bind the edit identity and bytes,
the path and partition revision, the old slot, the flag and both guards.
Check them again on the current snapshot before using the quote.
An independent replacement elsewhere, even of equal length, need not
invalidate those facts. Recompute the total from the **current** count
minus the old block plus the replacement. No pending trim counts.

This stronger contract catches both second-step crossings at 1,507
in six **generated** orders. It says nothing new about the historical
merges. A lower bound strictly above either active ceiling can rule
an edit out. A straddling interval cannot. Compose on missing evidence
and check the actual selected bytes. A changed rule invalidates a
verdict, not a raw count of identical bytes under the same parser.
For example, the same 1,495 lines fit 1,500 but not a latched 1,000.

Compare four ways to scan the same offers through the first fit.
The replay charges validation of complete blocks, preparation, identity
comparisons, composition, final parsing, retries and extra retained state.
The editor already supplies both snapshots and the offers. Count each
avoided composition and check against the **extra** bytes read to
predict it. On a quiet queue there is nothing to skip. On a stale
dependency the work of preparing a quote is lost. Even on a busy queue,
direct incremental counting can skip the same work without storing
an old quote. If proving independence requires composing the text,
keep those bytes and check them once.

Run the generated cases offline without any local Spice clone:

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

### Can a prepared edit wait without making the same failed attempt?

**An admissible next edit is not an admissible schedule.** With headroom
of one line and ten bytes, the deltas `(1, 10)`, `(1, -20)`, `(-1, 20)`
allow the first edit but leave neither of the others admissible. Starting
with the second and then taking the third allows all three. A bounded
scan that cannot yet name a next edit does not prove the job infeasible.
Do not lend headroom from an uncommitted reduction.

The [generated queue](../../../checkout/tests/edit_queue/main.rs)
replays §8 of *What Morph can carry through a change* (20 December 2026)
without its historical sources or simulation code. Independent generated
sections start and end at LF boundaries; each patch owns one stable
section with an exact before and after image. Their lengths add. A second
calculation composes whole files and measures literal newlines and bytes
before comparing every attempted action, ready queue and committed file.
All six priorities use 1,486 initial lines, deltas `13, -12, 8`, hard
ceiling 1,500, and (in the temporary run) advisory target 1,486 on ticks 1–3.
Preparation costs a tick; only one prepared edit may integrate per tick.

| Policy | Elapsed ticks, steady / temporary | Size checks, steady / temporary | Failed checks in each run | Probes, steady / temporary | Exposure, steady / temporary |
|---|---:|---:|---:|---:|---:|
| FIFO | 20 / 20 | 20 / 20 | 2 | 0 / 0 | 84 / 240 |
| First predicted fit | 18 / 18 | 18 / 18 | 0 | 20 / 20 | 70 / 198 |
| Trim first | 18 / 18 | 18 / 18 | 0 | 20 / 18 | 70 / 150 |
| Reserve positive lines | 18 / 30 | 18 / 18 | 0 | 28 / 42 | 0 / 49 |

Across six runs each method prepares 18 edits. Trim first also reads
36 signs in the temporary run. The pulse has two switches per run; the
replay counts changes seen before completion. Reserve has 12 ticks
with no attempted integration during the temporary run, zero steady.
Exposure charges positive **outstanding** work above target per tick.
Reserve refuses a new positive preparation above target, but never
revokes prior work: a tighter target can still expose old commitments.
If positive exposure is prohibited from the start, the steady reserve
run meets that constraint and look-ahead does not. A hard limit that
tightens below outstanding commitments needs a separate transition;
none of these policies erases the obligations.

Setup takes three generated section pairs and their size differences.
After setup the direct scan and
[`Cursor`](../../../src/search.rs) see identical rows, retain the same
rejected prefix with its reasons, and spend the same probes. A direct
scan needs no cursor construction; use it for this complete cheap
domain. Keep the reference to show what information would be needed
to use the bounded search. Ignoring setup, first-fit buys two avoided
failed checks for twenty probes in the steady run. At equal unit prices
for both kinds of check, its probe must cost strictly less than one
tenth of a failed check for the check-work saving alone. This is a file
size comparison, not a measured full Gate, wall time, build or deployment.

No ready action, pause on a probe allowance, and an exhausted scan with
retained reasons are different. After the `+13` edit and withdrawal of
`-12`, the `+8` edit waits for seven lines of committed relief or a new
authoritative limit. A blocked scan is not retried unchanged. A preference
can reorder preparation or advisory reads, but only fresh host permission,
prerequisites, unchanged input and both hard limits can admit a write.

Each section number names one edit in an immutable batch. The approved
queue image binds that batch, including before and after text and
prerequisites. A fresh holder checks the image, base, path, owner,
permission epoch and latch. To retire a pending ID after a lost
acknowledgement it matches the independent receipt’s revisions, removed
text and prerequisites, and checks the committed section itself. A
same-size substitute or a dropped prerequisite fails even if the edit
would fit. Each resumed write checks the new holder’s permit and uses
the original batch, not replacement text supplied with a section number.
The partially read preview saves one probe relative to rebuilding the
scan; the other two cuts save none. Count one image comparison and one
new fence on each successful restore, plus the receipt check if the
base advanced. The in-memory reference ledger models trusted current
checkpoint publication and fenced exclusive writes, not a disk codec
or a solution to atomic publication. The host must bind exact revisions
and candidate evidence, publish the image and commit record durably,
and ensure old holders cannot act. Equal file size supplies none of
those guarantees.

```sh
cargo test --locked --offline -p morph-checkout --test edit_queue -- --nocapture
```

### What makes a release recommendation complete?

**Two messages are not necessarily two approvals.** A recipient can
recommend only after every required, independently identified check has a
final clear report for the current scope. A current final negative can veto
early. If purportedly final reports conflict, the evidence is inconsistent;
wait rather than choosing the latest. Without a trusted coverage boundary,
silence cannot distinguish a missing report from a smaller roster.

**What must survive.** For a fixed roster of $n$ irrevocable positive
checks, every subset can occur out of order. Take two different subsets
$A,B$ and exchange them if necessary so that some $i$ belongs to $A$ but
not $B$. Deliver precisely the complement of $A$ to both recipients.
The one that had $A$ can recommend; the other still lacks $i$. Thus
$2^n$ distinguishable states require at least $n$ bits and a set of seen
members attains the bound. If the sender instead guarantees an ordered
prefix, an $n+1$-position cursor names the next missing check. A trusted
end marker can suffice for completion alone under that stronger promise.
None of these counts includes roster identity, revisions, the check
result, contradictory evidence, or a fence.

**Use after a change.** A generated report binds its check, independent
origin, dependency, exact base and path, ordered edits and proposed
bytes, prerequisites, rules, latch, debt and review epoch. A current
revision of the dependency roster can certify an unchanged check while
adding or replacing another; keep only the reports it certifies. If
the proposal changes, including to a same-size sibling, its old reports
do not move with it. A resumed recipient starts from the host's current
approved image. Publication separately requires exclusive current
authority, the exact current scope and prerequisites, and independent
composition and admission. A fence or byte count alone proves no approval.
The replay assumes trusted origin metadata and atomic host operations; it
does not supply authentication, a durable store, or atomic release.

The [replay](../../../checkout/tests/release/main.rs) compares every small
message prefix with all compatible final assignments, then attempts writes
through restart and scope changes. At equal deadlines and evidence
availability, direct checking reacquires each available result on
request. Retention issues only missing checks and charges verification,
the current dependency revision, retained scope bytes and restart
separately. Over the generated runs, direct versus retained performs
five versus two checks on repeated requests, two versus two on a quiet
request, three versus three after expiry, and five versus four after a
selective revision. The quiet and expired cases save no check and incur
retained state or recovery work. Both arms still compose and admit the
selected edit. These are logical work and storage bills, not elapsed
times or prices for a live network.

```sh
cargo test --locked --offline -p morph-checkout --test release -- --nocapture
```

### Which edit would repay a change of layout?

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

### When is the next review check worth buying?

Two pending edits can touch the same block or different blocks. In the
[generated ordered batch](../../../checkout/tests/review_reads/main.rs),
the two targets are independent fair bits. Preparing for the wrong
arrangement costs eight; waiting costs four. Either target alone leaves
the same risk. At one per target, a legal two-read policy buys the second
only after the first and prepares for the observed pair. It pays two,
versus four for stopping or the best single read and five for composing
the ordered postimage up front. If half the second replies arrive past the
deadline, its fee is still due and the resulting loss is four on those
branches. Buying both then ties stopping; stop. An already verified first
target and an already verified second target leave the same risk but
require different next checks. A duplicate reply is not another target.

The scorer sees one fixed set of legal preparation choices at a time.
The caller removes forbidden choices before building loss columns and
enumerates only offered questions under the same purse, order and
deadline. The independent control enumerates whole two-stage policies
and runs each on the declared outcomes. Neither can score a missing
mandatory clearance as a risk worth taking. The batch still binds each
approval to its own proposal and checks the common prerequisite against
both. A veto, a missing report or an equal-size payload substitution
leaves the file unchanged. A direct preview keeps the bytes it already
composed; the other arms compose only the selected route.

A restart after payment keeps the accepted scope, attempt and debit,
not permission to accept an arbitrary row. An obsolete attempt, changed
base or roster, or an expired reply cannot finish it. Expiring a paid
attempt follows the modeled timeout row without a second purchase.
Restoring a saved view never extends the review's deadline.
The fixture supplies a current accepted image, monotone review identity
and authoritative time; this is not a durable transport or write protocol.

The replay counts loss cells, choice comparisons, legal trees and their
realized branches separately from fees, losses, compositions and binding
checks. At the posted prices the adaptive rule saves three units against
direct composition before that work is priced: use it only if the extra
work costs strictly less. The plain ordered read makes the same purchases
with fewer model evaluations in that regime. At a direct composition
price of one, the chooser and direct rule both compose once and return
the same bytes; the direct rule does less decision work. The prices are
declared, not estimates of actual review or merge costs.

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
