# What the governor trials found

**The governor chooses a reserve, not a clock or a price.** It ranks five bands of pool sizes on past bills. The [surge replay](../../examples/thread-pool.md#follow-a-surge-and-recovery) shows when measuring arrivals helped; [long jobs](#how-close-it-comes) show when sizing the pool once worked better.

**What can start now?** The [dispatcher fixture](../../../checkout/tests/support/admission.rs) translates host constraints into offers for [`morph::menu::single`](../../../src/menu.rs). It keeps hard root limits separate from estimated spare capacity. A caller that must finish a batch can allow one profitable start from idle without a fresh estimate. That does not make the estimate reliable, grant a permit or bound descendant work.

For the [dispatcher comparison](../../../checkout/tests/dispatcher.rs), supply a local Git checkout containing consumer revision `558b1af`:

```sh
MORPH_RUNNER_SOURCE=/path/to/checkout cargo test --locked --offline -p morph-checkout --test dispatcher -- --ignored --nocapture
```

The replay builds the pinned scheduling code in temporary Cargo packages, not the full application. It drives real worker callbacks with a generated clock. Compare the original, serial, no load governor, one estimated free unit per root, and two ways to price the children too. Each has the same two root rights. The report separates waiting, excess demand and width changes, not inferred build time. Direct builds see only the fixture; imported builds see the fixture and Morph with default features off. They compile just the policy source exercised in that fixture, not a second library containing unrelated experiments. The replay checks the resolved paths; compile-unit counts and timings are diagnostics, not thresholds.

The imported package closure goes from three packages (fixture, adapter,
kernel) to two (fixture and Morph). The single-unit proof uses just the
admission source; the nested proof also needs child accounting, and the
ordinary import adds permits. Previously the adapter crate reached eight
policy modules even for the single-unit case. The call-site change still
has to map observations to room and admit or refuse each proposal. The
separate wake and retention fixtures need no Morph dependency because
their evaluated host rules do not call the kernel.

All six policies complete the same eleven actions on each generated trace. With the steady reading, charging one unit per root cuts total queue wait from 33 to 17 action-ticks, exactly matching dispatch without a load governor. Keep the reading but raise background demand and the number of children per root: the same choice now incurs 15 excess demand-ticks against the original’s zero. During a burst, the original and one-unit rules both incur 10, against 16 without a governor. With no reading, the one-unit rule runs serially and waits 33 against 17 for the original. These counts include a two-tick prebuild once, not once per test group.

### When does a child count change the next start?

With eight units and an inclusive load of three, two roots with one child each fit; two with two children each do not. [Fold a completed attempt](../../../checkout/tests/support/nested_load.rs) by counting distinct overlapping children, not summing durations. Charge each homogeneous root one plus that peak. Reserve the larger of inclusive load and estimated active demand, not their sum. Divide what remains by the per-root charge. The host supplies comparable observations by phase, expires them and checks permits. Missing or stale readings allow only one profitable start from idle; a fully observed empty attempt costs one unit per root.

The last completed sample avoids the misleading trace’s overload **if the prior already saw the heavier children**. Reverse the demand without warning and the first pair still overlaps. Only a subsequent dispatch can benefit. The direct division and the imported decision give the same results throughout, including cold starts, warm empty observations and stale samples. Neither beats simply opening the steady queue. Keep the existing default; children are neither CPU usage nor a resource guarantee.

The [ordinary replay](../../../checkout/tests/dispatcher/ordinary_main.rs) pairs four cold Cargo checks on private targets with a second pass on the same targets. Compare plain and instrumented cold passes at identical width; the warm passes include any change of width. Successful wrapper returns supply one interval each. The report separates elapsed work, collection, trace payload and largest per-root record buffer. The caller retains one peak between batches, not every interval. Host timings and compiler probes vary; the generated comparisons, not those timings, check the decision.

## When can a card stop measuring wider layouts?

**Keep the existing height trigger; do not import the selector for this decision.** A card can stop without missing a later height or shape record once the measured row count reaches the three-row floor and the measured shape penalty reaches zero. The records can come from different widths. Before both floors are reached, a plateau does not show that the next width is useless. The direct check and the imported selector buy the same reads.

Two generated height sequences read 320 pixels at each of the first two widths. Neither sets a new record on the second read. One stays at 320 pixels; the other falls to 170 at the third width. The floor test pays for all five widths on the first card, where reading only the base wins, and three on the second, where all five would recover the same choices. At 220 pixels the old trigger reads only the base and misses a later height record. None of these decisions assumes that text height decreases with width. When there is no proof, the trial purchases another reading rather than predicting its value.

The trial uses the [actual consumer plane at `558b1af`](https://github.com/infimalabs/spice/blob/558b1af6255e423fd98383be15fa2d9896adc1c3/app/src/browser/watchband/mosaic_view.rs), not a second renderer. The host still supplies the legal widths, batches the DOM reads, remeasures a latched span if needed, and decides whether seeing a possible improvement is worth one read. The full-width sweep is a separate, paid control and supplies an oracle only after the choices. The [jitter contract](https://github.com/infimalabs/spice/blob/558b1af6255e423fd98383be15fa2d9896adc1c3/docs/loops.md#the-jitter-contract) governs visible motion, not the number of internal layout passes.

In the six-card Chromium replay, the old trigger bought 18 reads at first paint, never widened bought 6, and the full sweep, direct rule and imported rule each bought 30. The old trigger produced the same visible wide placement as the full sweep. Never widening made the long card taller and narrower (height/width 2.781 rather than 0.757). Shrinking the host took 12 reads for every rule; returning to the previous width needed none. The browser reported 8 layout passes at first paint for the original, full sweep, direct and imported rules, and 4 without widening. These are fixture observations, not timing guarantees. A rerender, live label change, receipt change and opening or closing the action drawer changed neither committed positions nor probe counts. The narrow plane owned its own overflow, and return restored the wide positions.

Removing the 230-pixel trigger requires a shared gate for the next width and admission of strict records from the reads already purchased. The trial keeps the height list and one frontier length to separate normal probes from a mandatory latched-span read. The imported path adds the Morph package and translates the floor predicate to a one-read offer; the direct path needs only the predicate. The builder reports both debug Wasm sizes and build times; the latter depend on the build order and cache.

Run the [fixture builder](../../../checkout/tests/mosaic.rs) with a local consumer Git checkout containing the pin, populated offline Cargo dependencies for both projects, `wasm32-unknown-unknown`, Trunk, and `wasm-bindgen` CLI 0.2.126. The builder creates a new disposable directory and never writes the source checkout.

```sh
scratch=$(mktemp -d)
MORPH_RUNNER_SOURCE=/path/to/consumer MORPH_MOSAIC_OUTPUT="$scratch/replay" \
  cargo test --locked --offline -p morph-checkout --test mosaic -- --ignored --nocapture
python3 -m http.server 8000 --bind 127.0.0.1 --directory "$scratch/replay/imported"
```

Run the [browser checks](../../../checkout/tests/mosaic/browser.mjs) in an owned Chromium tab at a viewport of at least 1800 × 750. Import the default function as `exercise`, then call `exercise(tab, "http://127.0.0.1:8000/")` for measured calls, browser layout events, placements and card aspect ratios for each policy. The fixture supplies its own messages and controls and uses no resident connection.

## Can ordinary builds borrow an idle right?

**Borrow a fenced right, not an idle CPU.** The pinned consumer makes
two different decisions. The aggregate proof dispatcher admits
compatible waves and drains a wave before the next barrier. The
ordinary `cargo_budget.rs` gives each invocation up to three roots
and warns when its sequential phase peak exceeds a nominal fourth of
host capacity. The warning does not reserve anything. Four independent
local observations still cannot make one shared permit pool.

The [ordinary replay](../../../checkout/tests/dispatcher/ordinary.rs)
replaces that slice and its four-lane advisory calculation in the
disposable build. Both old and new builds compile the actual ordinary
budget, root permit scheduler and canonical policy scheduler from the
pin. The actual policy-before-test branch runs with generated callbacks;
its mandatory inputs, serial staging, error cutoff and result order are
not choices offered to Morph. The test and build limits inside a root
remain host policy. No live leases, journal, selection store or release
proof is opened. This is a caller replay, not a release validation.

The host must know which rights are in the same pool, which generation
owns each committed right (including starts not yet observed) and which
returns are confirmed after fencing. Alternatively, it can give each
caller disjoint rights up front. The ordinary import offers a width only
within those rights; the `WorkerScheduler` still enforces it. One trial
fixes the host at six rights, with two already fenced away. The original
uses three ordinary roots; the import can use four. Four is not a safe
default for every ordinary invocation on a six-CPU host.

The opt-in run reports active roots and overlapping `rustc` children
of generated Cargo jobs for ordinary execution; the proof trace still
counts generated nested demand. The system `time` tool records
user/system CPU time and maximum resident size for both caller replays,
with separate ordinary serial, policy and test samples. Neither actual
CPU time nor maximum RSS is a simultaneous aggregate resource bound.
The ordinary policy and test samples run in sequence, so the configured
slot commitment is their **maximum**, not their sum. Nor may a proof wave
reuse those same rights while ordinary work owns them. Cold build units,
binary size and wall time are printed; only the units are an invariant.

### What can a reservation buy?

At tick zero two ordinary jobs need four ticks each, with two rights
available. Starting both ends them at tick four. If a one-tick urgent
job arrives at tick one due at two, the earliest eager completion
for it is tick five. Hold one right to tick one instead: if the urgent
job arrives it ends at two and the second ordinary job ends at six;
if not, that ordinary job ends at five. Fixed disjoint one-right slices
also protect the urgent lane but finish the second ordinary job at eight
in either case. EDF can order *arrived* work; it cannot undo the eager
starts.

A promise of arrival supports a reservation when the deadline is
binding. A paid hint can be wrong in both directions. If a missed urgent
deadline costs $M$, an urgent wait-tick $U$ and an ordinary wait-tick $W$,
reservation instead of eagerness saves $M+3U-2W$ on an arrival and costs
$W$ without one. Charge the hint fee and any independently priced idle
right as well. With no promise, only a declared prior or urgency budget
can price that choice; there is no signal in the common prefix.

The [generated traces](../../../checkout/tests/dispatcher/rights.rs)
count queue wait, reserved idle ticks, deadline misses, completions
and root-width changes. They compare fixed fenced slices, eager permits,
reservation-aware EDF and the import at identical rights and evidence.
The import ties the simple reservation-aware pool on both branches
and held-out bursts. On the nine-job burst the fenced slices wait
20 task-ticks, versus 3 for either pooled rule. Holding one right for
one tick changes the pool from one deadline miss to none, with four
width changes instead of three.

### Which slots can be spent again?

A [pool snapshot](../../../checkout/tests/support/permits.rs) carries outstanding slots
and the last accepted generation. Pending starts, reservations, running
work and observed failures all count against capacity. Shrinking below
that count reports the exact excess and admits nothing; a confirmed
return drains it. The same reading supplies a direct free count and the
chooser's window. No load sample can stand in for a return.

Generations are allocated in order within a never-reused pool identity.
Two readers can propose different intents at the same generation; only
one can be accepted. Retrying that exact request reports its current
state, not a second grant. A missing entry at or below the persisted
watermark is retired, not new. Neither reusing a slot nor losing the
reply changes that rule. The host must retain the original request,
serialize acceptance, persist the updated state before replying, fence
former owners and verify return receipts. It must not relabel an
accepted intent as a new request. Independent observations of one
pool cannot be added; independently governed grants can be added only
after checking that the rights are disjoint. Exhaustion never wraps.

The [bounded replay](../../../checkout/tests/permits.rs) compares histories
with sets of outstanding and retired requests, then tries the next grant
after restoring pending starts and draining below a tighter limit. The
private slot ledger and its separate free-capacity calculation are gone.
The replacement scans at most the slot array for a new admission or
reading, uses one indexed lookup per receipt, and checks uniqueness on
restore. It stores one entry per possible slot plus the pool header,
independent of the number of retired requests.

The [pinned caller](../../../checkout/tests/dispatcher/ordinary_pool.rs)
holds real `WorkerScheduler` permits for two consumers of one declared
two-slot pool. Each must finish the same five jobs. Fixed one-slot
slices finish them at ticks 2, 3, 4, 2, 3; direct pooling and the fold
both finish at 2, 1, 2, 3, 3. Pooling helps the burst and delays its
competitor's first job. The replay prints the pool and receipt sizes
and counts 18 inspected slots for the fold; direct counting uses two
owner counts and no slot scan. For these equally priced starts, direct
pooling wins on accounting work. It does not retain enough information
to recognize a stale receipt after restart. No live scheduler has gained
shared authority or a durable fence from this trial.

**Do not adopt the extra chooser here.** If the host establishes a
coordinated ordinary pool, remove the fixed ratio and its advisory
branch; greedily fill the legally available rights unless the caller
commits a reservation. The caller still chooses deadlines and evidence,
and the added compiled dependency does not improve any matched start.
Do not remove the upstream per-invocation cap until the replacement
authority actually exists.

## When should a vacant lane take another job?

**Keep the resident's wake rule.** The private [wake calculation](../../../checkout/tests/support/wake.rs)
can price a new worker from an interval of supported times for service by
an existing worker. The pinned resident does have a [durable READY origin][wake-ready],
derived from the task transition and release facts rather than the first
scan. It tells how long this row has been eligible. It does not say when
an occupied worker will take it. A lease renewal extends possession, not
a service forecast or a job deadline. Measure past READY-to-claim
intervals if the matching facts are available; samples do not certify
the endpoints for the next obligation.

The replay builds the exact `drain_from_selected` fold, resolver, ranking and
retry code from consumer `558b1af`. A second copy of the fold replaces only
its ordinary arm and calls the calculation. For a row already eligible
for reservation, a successful launch excludes the incumbent during
startup. It can therefore make work start later if that worker would
have become available before startup finished. If the host waits,
incumbent service through the hard deadline takes precedence; for later
service, value the delay at a start at the deadline plus startup. Charge
the full launch price now, without assuming a later refund or a second
purchase. This prices one decision, not the lifetime bill.

The difference in delay cost increases with the incumbent's service
time, so the two supported endpoints give the full break-even range. A
launch must pay strictly at both endpoints. If it pays at neither, wait;
if it pays only at the late end, the result is ambiguous. Unknown, stale
or contradictory observations supply no service bound; the immediate
case and the late case still bound the price. The replay waits on
ambiguity, without choosing a worst-case winner. At an observation
boundary or the durable deadline, reconsider. The deadline hands off
to host progress, not to a new forecast. Rescans, a different selected
row, and restart do not postpone the same READY obligation. The clock
uses whole seconds; this is not a completion guarantee through outage
or reservation refusal.

The control alternatives are the pinned 3-second settle and 180-second
starvation branches, immediate ordinary wake, one 60-second wait from
READY (shortened by a supplied latest start), and a direct break-even
check on the same facts. All policies preserve the first member's
settle, the existing peer-first deadline and urgent handoffs. The host still
handles ownership, selection, parking, pending operator input, held-claim
recovery and serialized reservations. Recovery can resume the exact claim
without buying another seat; it is not an offer. The pinned resolver checks
the trigger order and retry deadlines. Generated callbacks check changed
selection, reservation refusal and an unstarted seat's release. They do
not exercise the live claim transaction, launch a supervisor or write
journal facts.

The synthetic bill charges eight units per launch, one per idle second,
one per second when the extra seat overlaps the busy incumbent, and one
per second from READY to useful work. A refusal or moved selection costs
one unit, as does a scan of the work decision. Startup takes two seconds.
The replay counts maximum delay, paid launches with no delay gain and
duplicate useful starts separately. The reservation callbacks never
price another worker for an already owned seat.

For one job and a reliably busy incumbent, immediate and priced wake reach
useful work after 2 seconds instead of the original's 120. In the short
gap, the original and priced policies use the existing worker after
1 second without launching; an immediate wake pays for a new seat and
reaches useful work after 2. When the service reading is missing and the
incumbent stays busy, the 60-second rival gets to useful work at 62 against
182 for the priced policy. On the burst the priced policy saves six total
seconds of queueing against the original without changing its 45-second
maximum or launching more workers, and scans three rather than six times.
The two reversal controls keep the same admitted interval [1, 42].
With the earlier endpoint the priced policy costs 110 against the
original's 85; with the later endpoint it costs 275 against 185. A
bound on one availability is not reused after the incumbent takes a
job. These are generated prices and times, not host measurements or
recommended settings.

The experiment can remove the two-row gate when independent service is
known; it does not earn deletion in the pinned host. The finite protection
and first-seat settle remain host obligations, as do peer and retry
deadlines. Moving an estimate or a timer into a library is not a saving.
The trial adapter projects an existing READY time and eligibility
deadline and maps its result back into the same resolver. The direct
check produces the same actions and scan bills, but returns no
break-even interval or explicit ambiguity. The isolated replay compiles
the wake calculation as a local module with no package dependencies.
It does not change the live consumer. Verify separately:

```sh
cargo test --locked --offline -p morph-checkout --test wake_choice
MORPH_RUNNER_SOURCE=/path/to/checkout cargo test --locked --offline -p morph-checkout --test wake -- --ignored --nocapture
```

[wake-ready]: https://github.com/infimalabs/spice/blob/558b1af6255e423fd98383be15fa2d9896adc1c3/spice/src/resident/lifecycle/materialization.rs#L265-L280

## What should run again?

**Price a retry only after seeing it run.** The
[retry record](../../../checkout/tests/support/retry.rs) keeps the latest completed
success per target and counts when an actual same-input retry reaches its
failed target again. The ordered run and retry group must match exactly.
An interruption can leave evidence from a completed prefix, but no
duration for the interrupted child or unseen suffix. A receipt proves a
group; it supplies no clocks. In the [partition replay](../../../checkout/tests/partition.rs),
one package has twelve required targets. Its first takes 70 ticks, and
its third fails after two ticks. Closing a group just before the third
saves 72 ticks on retry for three ticks of extra dispatch. Edit a
shared file instead and every group in that package needs a new receipt,
however small. A second package across a serial boundary keeps its receipt.

The [retry adapter](../../../checkout/tests/support/retry_partition.rs) prices each
extension in constant work, and Morph's
[ordered cover](../../../src/partition/ordered.rs) chooses the cheapest
contiguous groups. A test can spend the last tick, but the next test
needs time left to start even if its estimate is zero. The deadline
ends all longer spans from that start. This is a serial bill, not
parallel elapsed time. A changed input or missing duration leaves the
host's existing plan in place. Freeze the boundaries before dispatch;
local clock readings are neither proof inputs nor worker agreement.

```sh
cargo test --locked --offline -p morph-checkout --test partition
MORPH_RUNNER_SOURCE=/path/to/checkout cargo test --locked --offline -p morph-checkout --test partition -- --ignored --nocapture
```

The second command builds a disposable Cargo consumer from the pinned
source-weighted planner, coverage check and package input selector.
It runs generated test children, including a transient failure and
retry against unchanged inputs. Launch-to-exit time includes process
overhead, not the shared prebuild or lease wait. Independent workers
price the same observations; incomplete or divergent observations
do not authorize new boundaries. Nothing writes to the live proof store.

The deterministic bill compares source-size groups, a whole compatible
run, singletons, a cut at the last observed retry, and priced boundaries.
It prices calibration separately, then holds out stable and alternating
stops. It reports child ticks, restarted prefix, dispatch, prebuilds,
changed group membership and retained payload and scratch separately.
The candidate ties the direct cut. Both beat a whole run when the early
stop repeats. Singletons beat the cut in the alternating control, and the whole
run beats the cut when only the late stop repeats. **Keep the existing
rule** absent a repeatable gain over the direct cut and sufficient
observations on the exact inputs.

On a fixed input, the ordered cover returns the bill and replayable
ranges. Saving only the winning ends is enough to replay, not to
change the price. The [price reversal](../../../src/partition/ordered_checks.rs)
reuses scratch and compares each quote with a fresh solve. Keeping the
outlier separate wins at the lower price; one group wins at the higher
price. Direct grouping reads only its chosen spans and is cheaper when
it already answers the question. The shared solver retains one suffix
cost, status and end per item. It visits at most $n(n+1)/2$ spans and
stops at the same deadline barriers as the specialized retry recurrence.

### What if the number of groups is limited?

**Keep the cheapest cuts for each exact group count.** A fee sweep can
miss the only choice you need. With three items, charge zero for each
singleton, six for either pair and ten for the whole. Two groups win at
zero fee under a cap of two. Without the cap, beating or tying both
neighbors requires a fee at most four and at least six.

[`ordered::by_count`](../../../src/partition/ordered.rs) reads each span
once per preparation, stopping at the same barriers as `minimize`.
For a suffix and a remaining count, try each legal first cut and look up
the suffix with one fewer group. Nothing earlier affects that bill.
At equal cost take the longest first group. With $n$ items and horizon
$k \le n$, the table takes $nk$ cut slots and at most $kn(n+1)/2$
additions. A count costs one lookup; recover one end per group.
Keep `minimize` for one unconstrained quote: the same reads, less
arithmetic and only $n$ slots. A known sufficient fixed cut is cheaper still.

With a common fee, every cover at a given count pays the same surcharge.
Join [independent runs](../../../src/menu.rs) by total count and base
cost, reserving previously issued groups **once**, outside the menus.
Keep every count that might fit. Rank the feasible totals by
[price](../../../src/price.rs), preferring fewer groups on a tie, then
lexicographically smaller run counts. For example, let two runs cost
$(9,8,0)$ and $(6,0)$ starting at one group. At fees two and four their
individual winners stay at three and two. With four free groups the
joint winner switches from $(3,1)$ to $(1,2)$: the bills change from
14 versus 15 to 22 versus 21. At fee three the latter owns the tie.

A fee change inside the winning interval needs no new ranking. A changed
allowance needs a new feasible menu, not new span reads. Rebuild a changed
run and its ancestor joins from source. Reconsider the decomposition if
legality crosses a run boundary or a tariff distinguishes plans at the
same count. Saving the winning ends with the named inputs, commitments,
ceiling and fee lets the host replay that proposal, not authorize it or
recover discarded alternatives.

The [local consumers](../../../checkout/tests/partition/choices/replay.rs)
retry a failed output on the same targets and read generated records from
bounded blocks. The latter bill counts excess bytes decoded for one lookup
per record. Each compares every small joint choice with boundary enumeration
and a fresh solve. The replay reports span visits, joins, rankings, retained
storage and reconstruction work, not elapsed time or live dispatch savings.

```sh
cargo test --locked --offline -p morph-checkout --no-default-features --test partition choices:: -- --nocapture
```

## Can a merge and a proof planner share the next choice?

**Keep both scans.** A tournament picks the same turn, compaction and
proof shard with fewer comparisons on the larger generated workloads.
It does not remove enough caller code to pay even for importing it.
This is a [checkout experiment](../../../checkout/tests/frontier.rs), not
a library operation or a change to the runner.

The [pinned comparison](../../../checkout/tests/frontier/pinned.rs) builds
two disposable Rust programs from the [session merges](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/spice/src/session_command/dataset/aggregate.rs)
and the [proof planner](https://github.com/infimalabs/spice/blob/c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6/gate/src/workspace_tests.rs).
Generated inputs start at decoded records and package inventories, not
transcript parsing or Cargo discovery. Compare every winning ordinal, read,
filter, delivery, refusal and final group, not just the set of targets.
The original picks the first minimum. Only its stream can refill or its
shard gain weight and possibly fill. A shared deadline or changing the
target order is not part of this choice.

The [tree](../../../checkout/tests/frontier/tree.rs) borrows the entries
exclusively. Each internal match keeps one winning ordinal or an empty
marker. Equal keys favor the smaller ordinal, not the left child. Building
or recovering from the current entries plays $n-1$ matches for $n>0$,
using that many caller words. Empty input needs none. Short storage or
overflow of twice the count refuses before reading keys. Editing one
entry marks its path dirty before handing it out. The next query or edit
repairs at most $\\lceil\\log_2 n\\rceil$ matches. The caller must keep the
ordering and eligibility rules fixed and not mutate keys through aliases.
Drop and rebuild for a different rule, membership or order. Saving only
the previous winner loses the runner-up when that winner disappears.

Before comparing, require exact agreement, less caller code in **both**
crates and strictly fewer comparisons than both rivals at 17 and 64
entries for dense and uneven merges and full proof runs. Allow one
scratch word per entry, no copied keys retained and no per-choice
allocation. [Charge](../../../checkout/tests/frontier/cost.rs) the initial
build and a rebuild halfway through. Each arm advances only the chosen
entry. These are complete key comparisons on generated inputs, not timings:

| 64 entries | Scan | Binary heap | Tournament |
| --- | ---: | ---: | ---: |
| 32 rows per stream | 127008 | 20473 | 12184 |
| Uneven streams | 43709 | 9234 | 5663 |
| 8 targets per shard | 30240 | 4680 | 3053 |

The heap caches two-word keys and ordinals. On the dense run it copies
2111 keys into that storage but probes entries just 2175 times against
26673 for the tree. With two dense streams the direct scan ties the tree
at 63 comparisons with 130 rather than 194 probes and no scratch. With
one live stream among 64, nobody needs a key comparison.

Count non-whitespace bytes of the complete affected functions before
trace instrumentation, including scratch and grouping adapters. Session
goes from 1136 to 1133, gate from 1370 to 1364. Even granting the shared
implementation for free, declaring its module once in each separate
crate costs eight more bytes apiece. Neither shrinks. Reconsider if a
caller already owns a ranking it can keep across reads, or measured
comparison cost rather than removing repeated code drives the choice.

```sh
cargo test --locked --offline -p morph-checkout --test frontier -- --nocapture
MORPH_RUNNER_SOURCE=/path/to/spice cargo test --locked --offline -p morph-checkout --test frontier -- --ignored --nocapture
```

The second command reads Git objects at `c25bf71e88ebf659222fbf8ebaeed2cf8ffb00d6`
without using the consumer worktree or running any proof actions.

## What should stay when evidence storage is full?

**Keep the existing defaults.** The [retention replay](../../../checkout/tests/retention.rs)
compares complete output captures before studying build units. At one
9-byte allowance, the priced choice and largest-first eviction serve both
held-out rereads of the hot capture; oldest-first serves neither. At
11 bytes the priced choice still keeps the hot capture. Reverse the
held-out requests at that same allowance without changing the training
reads: oldest-first serves both, the priced choice neither. Raise that
allowance to 13 bytes and the priced choice serves both again. If everything
fits after hard cleanup, keep it all. A rerun cannot recover the exact
bytes of an earlier command; a missing capture is an unavailable result,
not an estimate of the cost of running the command again.

The replay extracts the [pinned capture publisher][capture-publisher] and
inventory. It replaces the oldest-first loop only in the disposable
variant. The directory lock still covers publication and pruning; an
identical publication refreshes its age, and the complete current file is
protected even when empty or larger than the allowance. Hard expiry and
empty predecessor cleanup are separate from the preference. Actual reread
bytes price optional retention; observed reread order determines the
recency rival. Neither sees the held-out reads. An unobserved entry stays.
Publication still succeeds when protected bytes alone exceed the allowance
or search exhausts its budget. An 82-entry inventory fits in one planner
scan with no scratch and no search; tighten the allowance by one byte
beyond what fits and a zero-work refusal leaves every file untouched.
Retry with a larger work budget to remove only the lower-priced predecessor.
The replay prints logical retained and removed bytes, temporary peak,
removal count and misses. These are not filesystem release receipts.

For [pinned build units][build-reclaimer], the lease, cooldown, recent-use
check, lock acquisition and removal still run on generated profiles. An actual small
Rust rebuild supplies the earlier service sample; the later request
counts rebuilds caused by each policy. The price-based choice avoids one
rebuild that oldest-first incurs in this fixture. It also pays for
inventory and revalidation. It refuses a changed inventory before
deletion and checks each victim again under its locks. A hard-linked object
and a nested profile/cache are refusal controls, not independent releases.
In the 80-profile replay, the first removal succeeds and the second is
refused under its locks. A new pass after cooldown measures the changed
inventory and plans again rather than reusing the old victim list. The
separate after-walk counts accounted allocation, not unique physical
extents: removing a file may release less space or none at all.

[`prepare`](../../../checkout/tests/support/retention_policy.rs) validates the inventory and
checks the mandatory floor before searching. Its exact all-fit answer
needs neither a preference comparison nor caller scratch. Otherwise,
entries from the same independent accounting must already be in stable
identity order. The search maximizes the avoided loss plus movement charge
and keeps the earlier entry at the first differing exact tie. Complete
subset enumeration checks small inputs; the search can still be
exponential. Cap its work and supply scratch for searchable entries and
output flags for the inventory. No partial victim list is returned on
refusal. The replay prints scan count, scratch and charged branch/copy
work separately from host inventory and rebuild observations. The host
chooses identities, eligibility, prices and accounting; it still owns
age, ownership, locking, cooldown and confirmation of release. No change
to a live capture store or build cache:

```sh
cargo test --locked --offline -p morph-checkout --test retention
MORPH_RUNNER_SOURCE=/path/to/checkout cargo test --locked --offline -p morph-checkout --test retention -- --ignored --nocapture
```

[capture-publisher]: https://github.com/infimalabs/spice/blob/558b1af6255e423fd98383be15fa2d9896adc1c3/spice/src/gate_command/output.rs#L515-L589
[build-reclaimer]: https://github.com/infimalabs/spice/blob/558b1af6255e423fd98383be15fa2d9896adc1c3/spice/src/cargo_output.rs#L220-L444

## The job

Each tick the governor requests a worker count before it knows future demand. That request is not a receipt. To audit a bill, keep timestamps, prices, requests and actual outcomes.

In the [reserve comparisons](menu.md#what-was-run), jobs take one tick. Each tick costs one unit per worker held, ready or starting, plus one per job left waiting. The [long-session trial](live.md#when-a-session-keeps-its-worker) instead charged for every unfinished job, including one already occupying a worker. Adding another worker cannot finish that job sooner.

A run’s *gap* is its excess bill relative to the cheapest comparison. A host can use any fixed setting from the start; it cannot know from past readings alone which will win.

## The governor

It offers five *bands*. A band is a range of pool sizes that keeps some number of workers spare beyond the backlog.

For each band it runs a *shadow pool*: an imagined pool fed the same arrivals as the real one and billed the same way. It follows the band whose shadow pool has paid least over a lookback.

It does not know how far to look back either. So it keeps one more shadow pool for each of six lookbacks, from one tick to one day, and at each day's end follows the lookback whose shadow pool has paid least.

That is one idea used twice: try every choice in imagination, and follow the one that has paid least. [The rule on a recorded week](unattended.md) and [the rule on real threads](live.md) introduce it.

The host defines tick duration (1,440 ticks at 2.5 ms span 3.6 seconds), arrivals and backlog. Report **held**, not just ready workers: otherwise a pending start can look like an external resize to the reset rule. With measurement enabled, [`choose`](../../../examples/flux/live_rule.rs) rounds the mean completed start delay to ticks, halves up; before any completion or without measurement it uses the host estimate. `Prices::EVEN` charges one per worker held and job waiting per tick, no extra start fee. A [fixed tariff](live/prices.md) can price starts, not stops.

## What held

- **Real threads, two clocks.** On the work clock the bill matched the thread-free replay exactly, 0.17% above the best fixed band. On the wall clock, machine load could reverse the ranking. [What ended a tick](live.md#the-clock-is-an-input)
- **Measured starts and aged shadows survived the week.** The [carried and emptied trials](live/kept.md#carry-the-pool-or-empty-it-daily) separate those gains from what the reset costs.
- **Reserve size does not transfer unchanged.** [Measured arrivals](menu.md#bills-by-stream) replace the fitted counts, but the span that [helps after a change](menu.md#bills-when-the-stream-changes) does not always help a [steady stream](menu.md#do-hour-scale-spans-transfer-to-steady-streams) or the [worst generated run](menu.md#what-carried-over).
- **A real pool grows and shrinks with it.** Through a day of four times the usual arrivals, real worker threads held 85.4 workers on average, and 26.3 the day after. Both pools in the demo finished all 216,211 jobs. The measured rule paid 346,639 and the built-in rule 391,435, against 335,771 for the cheapest comparison known afterwards. [The surge and recovery demo](../../examples/thread-pool.md#follow-a-surge-and-recovery)

## What was tried and dropped

- **Rank whole governors.** It adds shadow work and fails to beat a single span on its worst stream. [Second-level comparison](live/kept.md#should-one-governor-rank-whole-governors)
- **Forget old bills.** Ranking lookbacks on recent bills does less than sizing reserves from recent arrivals. [Two uses of history](live/kept.md#shorten-arrival-memory-not-the-bill-record)
- **Fit a pool and hold it.** Three past-only fits lose overall even though a steady pool can win in hindsight. [Holding comparison](live/kept.md#when-does-holding-still-pay)
- **Ask shadows for a new size rather than copying state.** The two tie on the cold starts; the order reverses across repeated openings. [Reset comparison](live/kept.md#ask-for-a-size-or-copy-a-state)
- **Widen the sizing menu.** This helps where starts are instant and does harm where starts queue and readings are old. [Kept changes together](live/kept.md)

## Which governor to use

**For the even-price trials, use the rule with the three changes and the root mean square of arrivals over the last 240 ticks.** The [surge and recovery demo](../../examples/thread-pool.md#follow-a-surge-and-recovery) runs it. When waiting is expensive, [what the bands count can matter more than their ranking](live/prices.md#what-the-five-bands-could-not-reach). When jobs keep their worker for several ticks, [a pool sized once beat it](#how-close-it-comes).

The rule chooses a band and a lookback. It does not choose the menu or the measurement span:

- **Five proportions.** Multiply the measured arrival rate by each of 7, 10, 15, 20 and 24 divided by 15. [Round each product once](menu.md#what-a-measured-menu-is), halves up.
- **One span: the last 240 ticks.** It sets spare counts. The experimenters [selected it afterwards](menu.md#bills-when-the-stream-changes); the governor does not learn it.
- **Six lookbacks: 1440, 240, 60, 15, 5 and 1 delivered ticks.** Each ranks bands on a different length of history. The daily election prices that choice on [bills, not arrival size](live/kept.md#shorten-arrival-memory-not-the-bill-record).
- **A 2-tick clearing target.** The floor tries to clear the observed backlog in two ticks, not meet a job deadline. Tying it to reading age plus startup [raised the bill on all three sets](live/kept.md#a-stable-scalar-loop-can-cost-a-pool-more).
- **The middle band through day one.** The starting choice is a band; its spare count [already changes with the measured load](menu.md#what-a-measured-menu-is).

### Where the five proportions come from

They are the five stations of the kernel's cubic family. At integer charges `q` from −2 to 2, [`cubic`](../../../src/cubic.rs) takes the positive root of `r³ = 1 + q r`: about 0.453, 0.682, 1, 1.325 and 1.618. [The five stations as a dial](forecast.md#the-five-stations-as-a-dial-with-known-ends)

Times fifteen and rounded, those factors are the built-in counts 7, 10, 15, 20 and 24. [The throttle's stations](unattended.md#what-runs) A test in [`examples/flux/tests.rs`](../../../examples/flux/tests.rs) derives the five counts from the kernel, so the two cannot drift apart unnoticed.

Fifteen is the chosen middle count, close to the recorded stream's 14.91 jobs per tick; it is not a prediction of the cubic. The fixed counts and the ratios made from them need not solve the cubic at decision time. Using the [direct factors](live/kept.md#do-the-cubic-factors-cost-less) met the trial's equivalence tolerance on the three sets; it raised every total bill.

The lookbacks, the span and the clearing target do not come from the family. They are lengths of time set by hand.

A host that cares more about its worst steady stream than its total can use more history. No ladder won on every stream, and the 240-tick span that ranked best on [generated total cost](menu.md#what-carried-over) did not protect the worst single run.

The recommended governor is not the library's default; each trial replays the rule it ran, so its figures reproduce.

## How close it comes

Compare policies within one [set and score](menu.md#what-was-run): a lower combined bill does not bound the worst stream, and a low stream gap does not bound the worst single run. The benchmarks include choices unavailable before the arrivals.

**On long or mixed-length jobs a pool sized once beats it.** When a job keeps its worker for four ticks on average, the recommended governor paid 10.75% more than a pool sized once for day one's busiest hour, using the host's declared mean length. On a mix of one- and 25-tick jobs with the same mean it paid 10.45% more. On both it left far more jobs queued. It paid only slightly less than the rule as first landed, and its reset never changed a request. Its shadows bill an occupied job as if one more worker could finish it on the next tick. [When a session keeps its worker](live.md#does-the-recommended-governor-change-the-ranking)

## What changed on a live pool?

A host can measure completed jobs per busy worker-second, while a count of live workers alone does not reveal throughput. Neither reading reveals the next arrival. To compare policies, measure reserved worker-seconds and waiting job-seconds separately before assigning prices.

## What is still untested

- **Transfer of the measured bands.** The changing and steady streams reuse [one recorded week](replay.md#the-data). Generated streams are not another recording. The [Google and Helios comparison](reserves.md) tests fixed reserve menus, not the 240-tick sizing rule.
- **An agent system's own arrivals.** That is the use this was built for, and no trial ran on one.
- **Production timing.** [Sampled executor times](../../examples/thread-pool.md#follow-a-surge-and-recovery) are not a latency bound.
- **Stop fees or changing prices.** The [price trial](live/prices.md) holds the tariff fixed throughout a run. Stating it changes the ranking, not the bands. [Three ways of scaling the bands](live/prices.md#should-the-prices-change-the-reserve-itself) failed their test. An [earlier rule](unattended.md#what-if-a-host-fact-is-wrong) also tested the cost of misstating prices and timing.
- **A rule that learns its own span.** Choosing among whole governors failed its test. Other ways of learning the span were not tried.
- **Governing something other than one pool.** The intended use is to set how fast a whole system grows or contracts. Every trial here sized one pool of workers.

## Run it

```sh
cargo run --locked --release --example flux -- --grow-shrink
```

It draws a week of real worker threads through a surge and back, hour by hour, and prints both bills. The [examples menu](../../examples/README.md) lists the command for every trial named above.
