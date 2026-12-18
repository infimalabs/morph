# Add a new question without replacing the sensor

A carriage monitor already reports which half of its track it occupies. Tomorrow a caller needs to know whether it entered a service window. Later it asks for an exact past position. **Keep the half-track alarm as it is. Attach a band if the window matters; attach the offset inside that band if future callers must be able to change the question without measuring again.**

```sh
cargo run --locked --offline --release --example extensible_sensor
```

The [example](../../../examples/extensible_sensor.rs) uses a **synthetic** 12-bit position sensor. The three layers describe the same sampled axis, not three independent physical measurements. Its parts are existing [`Weights::ends`](../../../src/split.rs) (place integer boundaries) and [`Partition::locate` / `rank`](../../../src/partition.rs) (enter and leave an interval). No new core API.

## The extension contract

1. **Preserve the old question.** Codes `0..4096` exclude the upper endpoint. Column zero remains exactly one byte per tick: `0` below 2048, `1` otherwise. An old consumer need not open the other columns.
2. **Give each part a local frame.** In each half put eight pairs of bands. `locate(x)` gives a half and a local position; `locate(local)` in that half gives a band and an offset. An optional band byte narrows the possible original positions to an interval. An optional offset byte narrows it to one code. These fields add precision on the original axis; they do not span a new direction in the physical input space.
3. **Answer only what survived.** A window alarm is knowable when *all* positions in the interval give the same answer. Codes 1799 and 1800 produce `[0,14,7]` and `[0,14,8]` on the plastic bands. Without the offset their readings are identical, but only the second is inside `[1800,2300)`. No transform of that one archived prefix can decide between them. With both offsets available as part of their respective records, `rank` twice recovers each original code.
4. **Reconfigure a view rather than rewrite its source.** The command moves the half boundary from 2048 to 2560, changes the bands, encodes into the new frame and back, and checks exact recovery on **all 4,096 codes**. The original chart must remain known: an untagged offset is not an absolute position. This is an inverse on integer samples, not an inverse of the analog sensor or the carriage's motion. For a whole view or alarm, a partial record can suffice even when it cannot recover the full point.

## Which layer should change?

Keep the half-track division at unity (equal odds): it *is* the old alarm. Change one child only, the pair of bands covering `[0,256)`. A caller specifies the largest tolerable uncertainty on either side, measured in **number of possible codes**. Among unity, plastic and golden odds, choose the feasible boundary nearest the previous one. The odds are divided by one plus the odds and rounded to integer ends. Here that gives cuts 128, 146 and 158. A single fixed cut cannot satisfy the tight right-hand limit and the later symmetric limit.

| New maximum widths, left/right | Choice and cut | Band labels changed | Offsets changed | Best unrestricted integer cut / labels changed |
|---|---:|---:|---:|---:|
| 160 / 112 | plastic, 146 | 18 | 128 | 144 / 16 |
| 160 / 100 | golden, 158 | 12 | 110 | 156 / 12 |
| 128 / 128 | unity, 128 | 30 | 128 | 128 / 28 |

Each count is an exhaustive comparison with the previous configuration of that arm, one record at each possible code. **No half-track labels change; no complete records outside the selected pair change.** Within the pair, moving a boundary by $k$ codes necessarily relabels $k$ codes, but offsets measured from the moved boundary can change even when a label doesn't. Keeping original records and deriving a view avoids rewriting those bytes. It does not eliminate the work of computing the view.

The ordinary control clamps its previous integer cut to the feasible interval `[256 − right_max, left_max]`, so it cannot move fewer labels *on that step from that cut*. It moves 56 labels on the full route versus 60 for the named choices. The requirements are illustrative, not frequencies measured in an installation. The reusable property is a choice confined to one branch with a predictable cost, not a theorem that those three numbers minimize movement.

## Change what is retained while the carriage is moving

512 ticks of a synthetic triangular sweep, stride 83 codes. After acquisition the caller requests, for 128 ticks each: the original half alarm, a service-window alarm, exact position, then the original alarm again. At even ticks it asks about the present; at odd ticks it asks about two ticks ago (clamped to the start). The reader gets the addressed record, known chart and request, not the trajectory generator. On an ambiguous **current** record it may buy one exact read before the carriage moves. That answer does not backfill the archive. An ambiguous **departed** record is unavailable; the current position is not substituted.

Every row pays one common acquisition per tick. Fixed arms keep their chosen detail throughout. Growing arms start with just the alarm. The most recent request sets the desired depth for *future* acquisitions: alarm → zero extra bytes, window → one, position → two. At most one field can be added or removed per tick. No warning, reset or patch to earlier records. The append-only suffix stream charges three bytes on each format change (first tick as little-endian `u16`, then depth). Initial format, end tables, tick alignment and total record count are shared; no packet headers, in-memory indices or sensor energy are priced. These byte-aligned formats are not compression bounds. The raw control appends the high then low byte of the original `u16` under exactly the same rule.

All arms answered both 128-request home epochs from the archive alone. Below, each triple is **archive answer / paid fresh read / unavailable**. All returned answers were checked against the original addressed sample.

| Retention policy | Total archive bytes | Window requests | Exact-position requests |
|---|---:|---:|---:|
| Old alarm only | 512 | 0 / 64 / 64 | 0 / 64 / 64 |
| Always append plastic band | 1,024 | 122 / 3 / 3 | 0 / 64 / 64 |
| Always append equal band | 1,024 | 121 / 3 / 4 | 0 / 64 / 64 |
| Always append plastic band + offset | 1,536 | 128 / 0 / 0 | 128 / 0 / 0 |
| Always append raw `u16` | 1,536 | 128 / 0 / 0 | 128 / 0 / 0 |
| Grow plastic detail | 909 | 120 / 4 / 4 | 126 / 1 / 1 |
| Grow equal detail | 909 | 119 / 4 / 5 | 126 / 1 / 1 |
| Grow raw bytes | 909 | 113 / 7 / 8 | 126 / 1 / 1 |

If every past position must be recoverable, **store the full sample from the start**. With an existing alarm consumer, the exact layered and raw attachments tie on storage and service. Without that compatibility constraint a raw `u16` alone takes two bytes per frame. If some missed historical answers are acceptable, the staged plastic arm serves 507/512 requests including five fresh reads, with no replacement of old records. That's a different contract, not a better lossless codec. The one additional window answer over equal bands on this sweep is not a reason to make plastic the default.

A bounded update guarantees intermediate states, not self-similarity. An actuator that reduces an error by one code each tick takes `4 → 3 → 2 → 1 → 0`; the ratio of successive gaps changes. A rule that halves the gap repeats the *same fractional update*. Here the repeated structure is more specific: every node takes a local coordinate and returns a label and another local coordinate. That describes **how to extend it safely**, not which extension to choose. An actual request or a measured tolerance supplies the direction.

## LOCAL.ADDRESS.M — what a prefix allows a caller to decide

Input is a labeled sample $p\in\{0,\ldots,4095\}$ and a frozen chart. The outer half-open span starts at $H_h$; band $b$ in that half starts at local end $E_{h,b}$. The full record is $(h,b,p-H_h-E_{h,b})$. Reject a missing cell, out-of-cell offset, invalid depth, or a visible chart/epoch mismatch **before** decoding the suffix. The chart table and fact that the sensor held the sampled point belong to the host, not to [`Partition`](../../../src/partition.rs). For its API documentation run `cargo doc --locked --no-deps --open` and select `partition::Partition`. For an inverse on a time-ordered history instead of a frozen address, see [LOCAL.JOIN.M/G](../../proofs/joining.md).

For a valid prefix $a$ let $F(a)$ be the nonempty set of points with that prefix. An exact answer to query $q$ exists from $a$ **if and only if** $q$ is constant on $F(a)$. Sufficiency: return that common value. Necessity: two points in the fiber get the same record; if their correct answers differ, any one answer is wrong on at least one of them. This is the reason to refuse the 1799/1800 window split after expiry, not a reason to refuse the old half alarm. A live read can narrow today's fiber, not yesterday's.

For full reads, decoding by adding the two origins and the offset is the inverse of encoding, because each level partitions its parent's integer ranks. Thus for charts $A,B$ on the same domain and unit, $B\circ A^{-1}$ has inverse $A\circ B^{-1}$. It preserves the point, **not necessarily the bytes**. With less than full detail an exact target address exists only if its requested fields are constant on the source fiber. Returning to an old chart restores an address, not the fact that someone already saw a publication. The [GA card](#localaddressg--the-same-read-in-local-coordinates) and [versioned public replay](../../../examples/extensible_sensor/versioned.rs) use these preconditions.

## LOCAL.ADDRESS.G — the same read in local coordinates

In the rational line $\mathrm{Cl}_{\mathbb Q}(1,0)$ with oriented $e^2=1$, encode $p$ as grade-one $pe$ in sample-code units. Its scalar reader is $\langle(pe)e\rangle_0=p$. Enter half $h$ by subtracting $H_he$, enter band $b$ by subtracting $E_{h,b}e$, and accept an offset only in the corresponding half-open width. Reading after translation gives exactly the two subtractions in [LOCAL.ADDRESS.M](#localaddressm--what-a-prefix-allows-a-caller-to-decide). Adding the same origins reverses both translations. Forgetting the offset collapses every lattice point in that band to one label: no rotor, translation, or change of units separates those points. Forming the ends by nearest-even rounding of represented weights, choosing a branch, identifying an epoch, and publishing an event are external operations. See [CORE.WEIGHTS](../../proofs/weights.md) and [CORE.PARTITION](../../proofs/partition.md).

`cargo run --locked --offline --release --example extensible_sensor` checks two A→B→A cycles. The first band's exact ties are 127.5 and 130.5 codes: nearest-even produces 128 and 130; the adjacent band's complementary width is 128 or 126. An independent width-subtracting walk checks both encoders and round trips for all 4,096 inputs, including both sides of every boundary. No address at or beyond code 256 changes in this trial.

Run `cargo run --locked --offline --example extensible_sensor` for the [versioned Rust caller](../../../examples/extensible_sensor/versioned.rs): 1,799 and 1,800 have the same half and band but lie on opposite sides of the alarm window. Adding the saved offset restores the point; dropping it cannot preserve this decision.

**From the first tick, same rights for bands and raw bytes:** ten synthetic arrivals per arm; an expired query never sees the scorer's input. Each arm answers ten legacy alarms, answers four additional queries from storage, buys four fresh reads, and leaves two expired queries unanswered. Four separate wrong-tag attempts refuse before suffix access; zero wrong answers. The first archived exact answer is on tick three, not the earlier fresh window read. Neither path rewrites history. Each cycle discards one private view, recomputes it from complete retained detail, publishes it, reads that publication, and appends a compensating return. The old prefixes and the first publication still match byte-for-byte.

Per arm: **66 header / 56 payload bytes read**, **42 / 34 appended and retained**, four derived/compensating events, zero unrelated records changed. These are logical wire bytes, not RAM sizes or timing. Each header stores one byte each for source tick, chart version and depth. Reads include checking the private candidate; writes count the immutable record and publication logs, not temporary computation (each discarded candidate also materializes 3 header + 3 payload bytes). Shared calibration tables, scorer checks and transport framing are outside the bill. This short trial is separate from the 512-frame segment budget above. Keep the chart as a caller recipe when legacy alarms must survive or partial fields suffice; with equal retention this trial ties the raw side channel. It does not justify a new kernel operation or make raw historical state available to the recurrence-window caller.

## Named views of one sealed sample

The example command above also runs the versioned caller’s `Named views` replay. Golden and plastic are choices for the **instrument-owned band split**, not units or new observations. Each chart covers the same integer codes `[0,4096)` and keeps the legacy half boundary at 2048. In a 256-code pair, the first integer end is 158 for golden and 146 for plastic. The original revisions are still readable: revision 0 has unity’s cut of 128; revision 1 keeps the caller’s cut of 130 in the first pair and 128 elsewhere. Changing view never rescales caller-supplied widths, prices or access rights.

The row header is `[source tick, chart revision, retained depth]`. A request identifies the expected tick and revision, the target revision and the desired prefix depth. The caller’s entitlement caps both the input fields that may be read and the output depth. A mismatched tag refuses before payload access. For permitted fields the reader computes the interval of possible original codes. A target prefix is determined exactly when its half-open cell contains that entire interval: the golden band `[0,158)` identifies the plastic half but straddles its band cut at 146; `[158,256)` identifies plastic band one without any offset. An expired ambiguous record stays unavailable.

An independent width walk checks the two named addresses and the return for every code. The publication witness acquires code 150 once. Golden `[0,0,150]` converts directly to plastic `[0,1,4]`. Going through unity `[0,1,22]` produces the same plastic bytes and source tick. The histories differ: direct publication and return append two events; publishing unity first appends three. Returning appends the original golden address without retracting either earlier publication. None of these conversions measures the carriage again.

## Is a timely offset worth buying?

Keep the half and band bytes, the sample epoch and the chart revision.
The [staged replay](../../../examples/extensible_sensor/staged.rs)
uses the equal band `[1792,1920)`. An alarm for that band is settled
already; the new window `[1856,1920)` splits it in half. A reply must
be the offset of **that sample under that chart**, by tick 1. A later
sample, another chart or a late response cannot close the archived
alarm. Changing the view grants no acquisition rights.

For the split alarm, price all 128 compatible codes and both arrival
ticks (1 and 2) equally. The host charges 8 for no answer and 24 for a
wrong alarm. The loss table for
[`price_read`](../../../src/paid_read.rs) groups timely offsets by their
answer and keeps late replies in the no-detail row. Holding costs 8
in expectation; requesting costs 4 before the fee, because half the
replies miss the deadline. Buy at fee 3, hold at fee 4 (a tie) or more.
Even a late reply is charged. The pricing model and deadline belong
to the caller; no trajectory or delivery rate is learned here.

The example runs both queries on the same code and arrival table for
all three policies. The full policy requests the sealed offset on
every frame, under the same deadline; it does not get a faster path.
At fee 3:

| Policy | Prefix bytes | Request bytes | Offset reply bytes | Attempts | Misses | Fees |
|---|---:|---:|---:|---:|---:|---:|
| Coarse only | 2048 | 0 | 0 | 0 | 256 | 0 |
| Always full | 2048 | 1024 | 1536 | 512 | 128 | 1536 |
| Staged | 2048 | 512 | 768 | 256 | 128 | 768 |

Prefix records carry the two tags and two address bytes; requests
carry the tags, and replies add one offset byte. Counts include
late replies through drain and exclude shared calibration and transport
framing. At fee 4 the staged policy makes no attempts and matches
holding; always-full costs more even counting the misses it avoids.
These are example inputs and wire bytes, not estimates of a deployed sensor.

`cargo test --locked --offline --example extensible_sensor staged_alarm`
checks the fee boundary against all contingent action maps and checks
timely, late, expired and mismatched receipts against the held sample.

## Can the coarse mode notice a faster offset channel?

**Not without an offset request.** Use the same held positions,
coarse bytes and split alarm in two worlds. In one, a bought
suffix would arrive by the alarm deadline; in the other, it would
arrive one tick late. Holding gives identical receipts, answers and
losses in both. At fee 3 and miss charge 8, buying a timely reply
beats holding on the split window; buying a late one costs 3
without closing the alarm. An aligned window already answers
from the prefix, so holding beats auditing there even with
a fast channel.

With $b$ instantaneous audits over $T$ ticks including the last
tick, the smallest worst delay to sample a persistent change is
$\lceil T/b\rceil-1$ ticks. Include tick zero as the start of
the first gap. The $b$ gaps sum to $T$; the adversary starts
just after the largest gap's left endpoint. Audit at
$\lceil jT/b\rceil$ for $1\le j\le b$: the gaps differ by at most
one, attaining the bound. A change can begin and end strictly
inside a gap instead. With fixed reply lag $L$, receipt delay adds
$L$ to the sampled-change bound; this can extend beyond tick $T$.

```sh
cargo run --locked --offline --example extensible_sensor -- --refinement-audit
cargo test --locked --offline --example extensible_sensor refinement_audit
```

On each tape hold, full and the [staged alarm](#is-a-timely-offset-worth-buying)
use the same access, prices and deadline as the audited arm. The
audited arm asks at ticks 4, 8 and 12 even when the alarm does not
need detail. It enables the ordinary staged decision only after
a delivered audit confirms timely detail. A late audit can teach
future decisions but cannot repair its own closed alarm. A
timely channel starting at tick 5 is first sampled at 8 and
settled at 9; a timely spell limited to ticks 5 and 6 leaves the
same trace as an always-late channel. The budget and audit
interpretation are host settings, not inferred rights to purchase
or guarantees that the next reply will match the last one.

## When should the archive retain the offset?

Run `cargo run --locked --offline --example extensible_sensor -- --tune-archive`.
The [replay](../../../examples/extensible_sensor/archive_tune.rs) decides
how much of the **next** position to retain. Each capture writes a four-byte
header (two-byte source slot, format epoch, depth) and either a five-bit band
address or that address plus an eight-bit offset. The payload rounds to one
or two bytes respectively. An ambiguous current alarm can ask for the
held sample's offset: the three-byte request names its slot and epoch;
the four-byte reply adds its offset. Later archive requests have no
permission to reopen the source.

The same capture and delivery schedule drives all policies. A new window
alarm and exact archive requests arrive without warning, then the original
band query returns. Each archive lookup reads the row captured two ticks
earlier at the retained and authorized depth; a format change neither
rewrites it nor invalidates a pending reply for its original slot and
epoch. A stale or late reply cannot settle the current alarm; silence is
not a zero offset. The independent literal scorer charges both unavailable
and wrong answers. Late bytes and probe fees stay with the phase that
issued the request even when they settle during the next phase or drain.

Compare held band depth, fixed depth selected on a disjoint training
tape, and a one-request depth step. Two other policies use the same
bounded pressure from delivered archive requests and misses. One
uses a review period selected on the training tape; the other shortens
the period after a depth switch and lengthens it on an unchanged review.
No future request or unbought reply goes into either policy. The
phase-constant hindsight arm sees the phase boundaries and is not an
online competitor. The replay prints byte, probe, review, switch and
decision-loss bills per phase. With these prices, changing the review
clock saves 35 overall on the changed tape (663 versus 698) but costs
36 more in the transition (390 versus 354). Trained fixed fine depth
costs 468 on that tape and beats every causal tuning arm. On the quiet
tape, holding costs 360 versus 384 for the adaptive clock, with no
missed answers under either policy.

[Development criterion](../../program.md#when-to-keep-a-primitive) · [Regroup stored integer readings without reopening the sensors](integer-recoupling.md) · [When a second physical observation is necessary](coupling.md#can-two-averages-replace-the-contrast)

## Buy a reading about where the carriage will be

Run `cargo run --locked --offline --example extensible_sensor -- --carriage`.
The [replay](../../../examples/extensible_sensor/carriage.rs) predicts the
sample at tick 2 and decides by tick 1. It asks about occupancy at that tick,
not whether the carriage ever touched the window. The host supplies the
starting range, a finite menu of signed velocities, and the tick at which
a reversal may occur. The tracker advances each feasible path before
filtering by receipts from that sample tick. It keeps gaps in the feasible
set and ignores replies arriving after the deadline; disagreement between
possible paths is not a guarantee.

At position 2047 both directions give the same exact address, but velocities
of −2 and +2 land outside and inside `[2048,2054)` respectively unless a
reversal is allowed. Without reversal, a tick-1 half read distinguishes
those paths for one unit; another tick-0 field cannot. If the tick-1 read
arrives at tick 2, even the fixed reader pays for a late reply but cannot
use it. For the separate narrow-window case with velocity already known
and two possible starts, the timely offset instead settles the alarm.
A request for a new offset after its sample has departed is refused, not
turned into a reading of a later position.

Hold, fixed next-tick half reads, and contingent choice share one optional
read per replay, the same availability and deadline, and fees of 1 for
the half or 2 for the band or offset. The contingent reader prices complete
feasible paths equally: wrong actions cost 16, holding costs 4, and an
expected saving must strictly beat the fee. These are fixture assumptions,
not measured frequencies, speeds, or latency. The direct position-and-
velocity control needs no additional read on a constant-velocity path;
it does not learn whether a permitted future reversal will happen. The
default command still runs the original archive and legacy half alarm.

The fixed and contingent readers tie on the quiet and crossing examples.
On the brief reversal they still hold after a half read, so the no-read
policy pays one unit less on that realized trace. In the return from below,
the same half read rules out every in-window path.

Check the finite motion and deadline controls with
`cargo test --locked --offline --example extensible_sensor carriage::`.

## Can the belt still issue the diversion?

At tick 1 a half reading can settle the direction and still leave no
time to divert the load. Run
`cargo run --locked --offline --example extensible_sensor -- --route-carriage`.
The [belt](../../../examples/extensible_sensor/route.rs) starts at 2047.
Two steps of −2 or +2 would leave it at 2043 or 2051. To reach
`[2047,2048)` at tick 2 it must issue +4 or −4 at tick 1. The command
takes one tick; the displacement changes the sampled endpoint.

An order placed at tick 0 samples the half at tick 1 and normally answers
before issue. A new tick-1 scan returns the same bit immediately. On a
separate channel either works; on a shared channel the new scan occupies
the only command slot. A tick-2 reply, a lost reply and a stale tick-0
sample all leave the load undiverted. The direct instrument grants both
position and velocity at tick 1, but even it cannot promise a route if
the belt may reverse on the next step. The controller issues only a
move that works for every remaining path.

Each trial starts neutral. The example charges 1 per half read even on
failure, 2 for the direct instrument, 1 per command plus 1 to switch
from neutral, 4 for abstaining and 16 for an incorrect committed route.
Thus prepaid costs 3 on either steady moving run, versus 5 for the shared
last-slot read and 4 for no read. `dx=Some(0)` means no movement is needed,
not abstention (`None`): on a known stationary belt the no-read arm pays
nothing. Check the literal movement referee with
`cargo test --locked --offline --example extensible_sensor route_`.

## When can the next scan wait?

Run `cargo run --locked --offline --example extensible_sensor -- --schedule safe`
or replace `safe` with `empirical`. The [monitor](../../../examples/extensible_sensor/schedule.rs)
must intervene by tick $s+1$ for every step from $x_{s-1}\le2048$ to
$x_s>2048$. Touching the boundary does not count. The host permits one
exact chart scan per tick, including a mandatory timely opening scan.
Receipts arrive before scheduling, normally one tick after the scan.
A scan of tick $s$ therefore has to start by $s+1-1=s$.

With boundary $H$ and maximum step $v=3$, from a sample at $p$ below
or on the boundary the first possible entry is
$p+\lceil(H+1-x_p)/v\rceil$. From above, the first possible exit is
$p+\lceil(x_p-H)/v\rceil$ and entry needs one further step. Maximum
steps followed by the remaining distance attain these bounds. `safe`
scans by the first possible **side change**, including exits. Thus no
skipped tick can change sides. If a scheduled message is one tick late,
intervene whenever entry is possible, scan again immediately, and use
the delayed side at the following deadline. This protects against misses,
not false interventions. The carriage path is exogenous: intervention
does not brake it.

`empirical` buys the magnitude of the latest one-tick displacement
from a separate speed sensor with each subsequent scan. Only when it
arrives does that magnitude, clipped to 1–3, set the working speed for
scheduling. The hard limit still governs possible entry at a scan.
No scan means no intervention. On the generated reversal, the settled
speed of 1 at sample 22 schedules 24. Both positions are 2047; the
crossing at 23 is missed. The faster report at 24 changes the next
scan, not the verdict at 23. Quiet motion far from the gate needs fewer
scans even under the hard bound.

The controls scan every tick, every third tick, or every tick for three
ticks after an observed side change and every third otherwise. All pay
3 per scan, 1 per rank between consecutive scan positions, 1 per speed
check, speed setting change or late message, 4 per uncertain intervention,
8 per false intervention and 32 per miss. These are chosen logical
charges, including late traffic through drain, not instrument timings.
The scorer compares every adjacent pair, not just scanned positions.

If scans must be two ticks apart, after the required opening at $H$
neither a dip to $H-1$ nor an excursion to $H+1$ followed by a return
to $H$ is distinguishable by the entry deadline. Even the later speed
magnitudes agree. No exact detector can promise both zero misses and
zero false interventions under that capacity.

Replay: `cargo test --locked --offline --example extensible_sensor schedule_`.
