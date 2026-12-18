## Should an age-sensitive review buy one more reading?

First ask whether the host permits the read and the action is still
open. Then ask two different questions: can a reply
[settle the action](#sensefiberm), and will buying it reduce expected
loss? Neither answer implies the other.

[`morph::paid_read::price_read`](../../src/paid_read.rs) needs no feature. It quotes a read from joint losses **before** acquisition; it neither grants permission nor establishes which replies are possible. The [queue replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read.rs) also uses the experimental support-set reader: run `cargo run --locked --offline --features experimental --example paid_read`. It checks 240 outcomes against all eight reply-to-action maps.

### Is a reference worth more than a copy?

Run `cargo run --locked --offline --features experimental --example paid_read -- --stamped`.
The primary reads $x+b=1$ for a binary signal $x$ and binary offset $b$.
Repeating that sum does not decide $x$. A reference reading of $b$
from the same calibration does; a separate meter can read $x$ directly.
Match the requested channel, sample, epoch, source and deadline before
using a reply. A failed attempt still costs its fee.

For this quote only, assign $x=0,1$ weights 2 and 1, each with three
timely deliveries per timeout. The two possible worlds alone do **not**
supply those weights. A wrong answer costs 18 and abstaining costs 4.
Without a read, even guessing zero costs 6 on average. With a reference
or direct reading, expected loss before fees drops from 4 to 1. Stop
at a fee of 3; below that, prefer the cheaper available instrument.

That price assumes honest delivery. If a single source can replace any
of its values, discard each possible bad source in turn and take the
union of the surviving worlds. The primary, copy and reference share a
source. They can agree and still leave the signal open. Two independent
meters agreeing on the bit settle it even then. An empty union signals
incompatible reports, not permission to act. Replay the support and
fee checks with `cargo test --locked --offline --features experimental --example paid_read stamped::`.

### Replay a queue review from job stamps

```sh
cargo run --quiet --locked --offline --features experimental --example paid_read -- --queue
```

The two opening requests both see one job in oldest-age band `0` (ages
0–7). One job arrived two ticks ago and the other four ticks ago. A paid
age reply distinguishes them; the desk does not see their job stamps.
It seals the action two ticks after issue, then receives a separate score
from a literal scan of the jobs that were present at issue. Excerpts:

```text
decide 1 at 16 no-review evidence=Value(0)
decide 2 at 21 review evidence=Value(1)
settle 2 at 21 review direct=review loss=0
settle 1 at 22 no-review direct=no-review loss=0
desk: 9 settled, 7 paid attempts, fees=7, loss=28, bill=35
direct (all job stamps available): 9 scans, no paid reads, loss=0
```

At the quoted fee of four the desk declines the tie. A denied read costs
nothing; a purchased late, missing, stale, unsupported or conflicting
reply can leave the desk without an answer and still costs the fee. The
fixture charges four for abstaining and 65 for a wrong decision. Denying
every purchase on the same tape costs 36, rather than 35. Counting logical
attempts does not measure sensor latency. If job stamps are already
available, scan them directly rather than buying an age or priority proxy.

Pass `--queue FILE` or `--queue -` (standard input) to supply a tape. Ticks
must be nondecreasing; `DELAY` is in ticks after sampling, or `-` for no
arrival. Lines beginning with `#` are comments.

```text
submit T JOB urgent|normal
cancel T JOB
audit T age|priority DELAY
ask T REQUEST age|priority FEE allow|deny DELAY
reply T REQUEST SAMPLED_TICK VALUE
settle T REQUEST
restart T
```

Job and request IDs are integers. `audit` describes an independent past
inspection; it enters calibration after two ticks. `reply` injects an
arrival, e.g. to replay a conflicting value. Value `1` reports at least one
old job or at least one urgent job, depending on the requested tap. Only
the referee can check whether the **same** queued job was both old and
urgent. `settle` scores an issued request at or after its deadline; the
replay drains outstanding requests at end of input. `restart` rebuilds the
desk from its retained journal without inspecting the queue again.
The last 16 audits for the same coarse report and tap are a calibration
window, not proof that unobserved outcomes cannot occur.

### What if the read takes a dispatch slot?

Run `cargo run --quiet --locked --offline --features experimental --example paid_read -- --dispatch`.
Unlike the snapshot review, the answer changes which bytes actually
leave the queue. Each six-tick burst brings an express job and a second
job in lane zero, plus one job in lane one. The receiver accepts a sent
job two ticks later. Express is due at tick two of the burst. Of the
other two, one is due at three and the other at five. The tighter
deadline belongs to lane zero for two bursts, then lane one for four,
then lane zero again. The dispatcher doesn't get those phase labels.

Without a reply, serve express first, then use `Credit` at half share
when both lanes compete. `Side` and `Shared` quote one miss penalty if
any acceptance in the previous burst was late, zero otherwise. They
buy only if that quote exceeds the fee.
The answer one tick later selects the earlier ordinary job's lane for
one grant, without skipping a FIFO head or changing a committed send.
`Side` uses a separate sensor; `Shared` spends the send slot on the
request. `Earliest` has stronger rights: both head deadlines are visible
for free. `Fifo` uses only submission time and ID.

Each miss costs 12, a read costs two, and each tick waiting to send
costs one. Count requests, answers, sends and acknowledgements as
messages; `sends` counts actual service moves. At tick 12 `Side` sends
job 6 while requesting the tighter deadline. The answer at 13 sends
job 8 before 7; `Half` would have sent 7. Job 8 is accepted at 15,
just in time. When the half-share grant would miss the tighter
deadline, a separate read can
save ten. The same read on the shared link leaves only one send before
the two early deadlines and adds three waiting ticks. Reusing the
separate channel's on-time labels would also suppress the shared
channel's next purchase. These are chosen prices and logical slots,
not measured network latency. Replay the [ledger and restart checks](../../examples/paid_read/dispatch_tests.rs)
with `cargo test --locked --offline --features experimental --example paid_read dispatch::`.

### When does a first read buy access to a useful second read?

Run `cargo run --quiet --locked --offline --features experimental --example paid_read -- --joint-queue`.
The desk sees the number of queued jobs. An age port can return the
position of the old job, and the priority port the position of the urgent
job, or either can report an empty field. Review iff a job is both.
On the four equally weighted two-job snapshots with one of each, stopping
or taking the best single-read policy costs **4** in expectation at mistake
loss 8. A single position does not change those odds. Two unit-fee reads
cost **2** and settle the action. On a branch where the age field is
empty the desk skips the second purchase; if the full plan ties the
cost of stopping, it holds. If the host permits the direct question, the
desk can pay for the eligible-job scan instead.

The second request starts only after the first reply, on the same
deadline. An attempt is billed even if nothing usable arrives. The
example holds each port's on-time rate at one half but changes whether
they arrive together or on disjoint snapshots. Buying is cheaper when
they arrive together (expected bill 3½), but not when knowing one arrived
means the other cannot. A short deadline can rule out both joint plans.
Old-epoch receipts do not contribute field values. The replay reports
the best-priced action separately from whether the fresh evidence
settles it; uncertainty is not itself a no-review recommendation.
A receipt outside the calibrated reply support leaves no priced action;
the demo bills that withheld decision at the mistake loss.

Pass `--joint-queue FILE` or `--joint-queue -` to supply snapshots:

```text
desk NAME EPOCH WAIT AGE_FEE PRIORITY_FEE DIRECT_FEE|-
train MASS AGE_LAG PRIORITY_LAG DIRECT_LAG SUBMITTED:urgent|normal ...
run ID AGE_LAG PRIORITY_LAG DIRECT_LAG SUBMITTED:urgent|normal ...
```

List training snapshots before that desk's runs. A lag is a positive
delay after issue, `-` for missing, or `DELAY@SAMPLED_EPOCH` for an
explicit stamp. With no explicit stamp the port describes the desk
epoch. List jobs in stable position order, at most one old and one urgent.
The support for a quote includes only training snapshots with the same
public count, weighted by their integer masses. This is a held snapshot
replay, not a claim that real delivery outcomes are independent or that
the calibration remains valid after the queue changes.

`cargo test --locked --offline --features experimental --example paid_read joint::`
compares the plan against literal enumeration of contingent policies.
One-step quotations are valid at the last purchase, not a sound pruning
rule for a first read that changes which second purchase pays.

#### Can separate delivery counts justify buying?

**Sometimes, without knowing which replies arrived together.** In the
[two-port replay](../../examples/paid_read/joint_margins.rs), take the
four uniform placements above, no direct port, and delivery independent
of placement. A timely reply takes one tick; otherwise the deadline
expires. For a fixed order let $r,s$ be the on-time fractions at the
first issue tick and the planned second issue tick, on the same held
jobs. Write $j$ for the fraction timely at both. Relative to stopping,
the best policy **starting with that purchase** saves

$$
\max(0,4j-r f_2)-f_1,\qquad
\max(0,r+s-1)\le j\le\min(r,s).
$$

The first reply alone leaves expected loss four. On a timely first
reply the second purchase avoids that loss only on joint delivery;
charge its fee even on timeout. Skip it when it cannot pay. The four
cell fractions $j,r-j,s-j,1-r-s+j$ realize every allowed overlap
on the count grid. Thus the two endpoints give tight price bounds.
A positive lower bound justifies buying both in sequence, a nonpositive
upper bound keeps stop (including ties), otherwise the counts do not
settle it. With unit fees and $r=s=1/2$, the range is $[-1,1/2]$;
buy only above $j=3/8$ if the overlap becomes known. Compare legal
orders at **their own** lags: if priority opens at 21 and closing is
22, age at 20 can precede priority, not vice versa.

**Even a paired arrival count can fail when delivery selects the jobs.**
Let each port answer on exactly two of the four placements, chosen
arbitrarily but deterministically. If age answers only for old slot
zero and priority only for urgent slot zero, the overlap is one in
four. After a timely first reply, the second reply *or its absence*
identifies the other slot. Expected bill: $1+1/2+2=7/2$. Instead let
age answer exactly on matches. The overlap is unchanged, but the first
attempt alone now settles the gamble for one. Neither timeout supplies
a certified field value.

These are sharp extremes **given the table**. Unless each port selects
by its own slot, some port's two delivered placements give different
slots, so its answer identifies the placement when timely. Even guessing
on timeout costs at most three in expectation with the fee. Yet **before**
knowing which of the 36 tables holds, stopping at four is minimax.
A uniform mixture of the tables has independent deliveries with
$j=1/4$ independent of the jobs, so every first purchase loses at least
half a unit on average, hence on some table. To price that gamble log
both ports at the intended times, including failed attempts, linked to
the same exposure and settled review truth. A skipped read is not a
timeout. These are finite cohort statements, not forecasts.

The [literal check](../../examples/paid_read/joint_margin_tests.rs)
enumerates both orders and every contingent guess, includes a separately
authorized direct scan, and runs with the `joint::` filter above.

### What does a paired audit actually identify?

An age timeout rules out two timely replies on that request. It says
nothing about whether a priority request **would** have worked. To
measure both rates on the same snapshots the desk can authorize a pair:
issue age at the epoch and priority one tick later, even after a timeout.
Age must be fresh by that second issue; priority may arrive exactly at
the final deadline. Sending both at the opening instead can improve
today's decision but does not measure priority at the later issue time.

Run `cargo run --locked --offline --features experimental --example paid_read -- --paired-audit`
or append `CAP FILE` (`-` for standard input). Use the joint format above
without training, with wait at least two and `-` for the unused direct
port. Each desk starts a new allowance. Rows are independent sealed
snapshots numbered in order; the ID column now specifies the permitted
plan: `skip`, `age`, `ask` (priority only after fresh age), `pair` or
`early` (both at opening).

```text
desk sample 20 3 1 1 -
run age 1 2 - 16:urgent 20:normal
run pair - 2 - 16:normal 20:urgent
run ask 1 2 - 16:urgent 20:normal
```

The [meter](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/paired.rs)
grants half of three attempt slots per row with carried even credit.
Unused slots accumulate, subject to the separate hard cap. Reserve the
whole order or skip it; refund only an unissued second attempt. A stale,
late or missing reply still costs its fee. The desk reviews only matching
nonempty positions, choosing no review when it lacks that evidence. An
independent scan charges eight for a mistake. The printed lower and upper
counts give known successes and successes still possible, not a forecast.
A pair is possible unless at least one relevant slot is known to have
failed; it is certain only after both succeed.

On the uniform two-job control, age-only logs coincide for synchronized
and disjoint half-rate ports. The contingent order costs 28 versus 44
over the respective eight snapshots; skipping costs 32 on either.
Check the two streams, reservations and restart with
`cargo test --locked --offline --features experimental --example paid_read paired_`.

#### Can settled pairs change the next order?

Run `cargo run --locked --offline --features experimental --example paid_read -- --paired-audit tune`.
For caller input append `FILE` or `-`, optionally preceded by an attempt
cap (default 132); use the same joint format with
a two-tick deadline, both inspection fees and no direct port. `train`
rows are already acquired paired receipts from a separate prefix;
`run` IDs name held snapshots and do not select policies. The priced
family has two jobs, exactly one old and one urgent, uniform
placements, known half-rate marginals at the specified issue times,
and no relation between job placement and timely delivery. The desk
refuses a different public count; it cannot certify the other family
conditions from unopened fields.

One port finishing on time half the time does not make a second
purchase valuable. With unit fees the same marginals support a gain
of half a unit at joint rate \(1/2\) and a loss of one at rate zero.
Above joint rate \(3/8\), contingency beats stopping under this
model. An independence plug-in prices rate \(1/4\), so it skips a
profitable synchronized pair. The learner instead uses the last four
**settled pairs, ordered by issue**, not the last four requests.
It buys two scheduled audit opportunities per eight requests only
while the marginal quote by itself is undecided. Those attempts
reserve both slots and remain paid even if one times out. An
unissued priority inspection produces no label.

The replay compares no read, age alone, the prefix-trained order,
fixed patrol, and causal retuning, with marginal-only and independence
controls. The test profiles keep or change the hidden pairing and
permute the same exposures to separate ordering from marginals.
Read fees, a processing charge per accepted audit, a fee per changed
order, and literal missed decisions all count. Outstanding probe
arrivals and audit redeliveries are accounted for, but cannot change a
closed verdict. Carried credit, the hard attempt cap, reserved
second slots and pending audit IDs survive a restart. This is a
priced comparison on held jobs, not a bound on future gain. If rates
stay stable, paying to refresh a good fixed order can lose; an
observed reversal does not make the next one predictable.

At the example's cap of 132 attempts over 96 snapshots, the
hold/change/return replay spends 100 attempts with retuning rather than
131 with the trained order, but its four switches and 22 processed
audits leave a bill of 406 versus 403. No read wins at 384. On the
unchanged profile, the trained order wins at 339 versus 358 for
retuning. Lower read count is not lower cost. Check the independent
issue and job ledger with `cargo test --locked --offline --features experimental --example paid_read paired_tune`.

#### Must the survey pay for both readings?

**No, if the question stays age first.** Replace a scheduled pair by
the contingent order, still reserving both slots. Publish two facts at
the original audit time: did age identify a job by its cutoff, and did
both identify jobs by theirs? If age times out, the second fact is
already false. The unissued priority outcome is **unknown**, not late.
Otherwise both orders issue priority at the same tick and see the same
reply. This uses held snapshots with no effect of reading on the next
job, and the two-job placement assumptions above.

In `--paired-audit tune`, `Matched` returns each unissued slot but
withholds that allowance from later orders. Subtracting the withheld
count from both the bank and remaining cap leaves exactly the compulsory
`Causal` balances. By induction, each next reservation succeeds or
fails identically. The same audit IDs settle at the same times with
the same first and joint counts, so quotes, switches and review verdicts
match. The entire saving is one priority fee per canceled **survey**.
`Reuse` makes the refund spendable instead. Its first changed admission
can change the later history, not just the bill. The replay reports the
first changed priority attempt, admission and verdict separately.

For a tight example, pass `3 -` after `tune` and supply:

```text
desk tight 20 2 1 1 -
run a - 1 - 16:normal 20:urgent
run b 1 1 - 16:normal 20:urgent
```

Neither snapshot needs review: the old job is not the urgent one.
On `a`, canceling saves one fee. Spending that slot on `b` together
with the next grant buys two reads and another audit to process.
Through drain the bills are 3 compulsory, 2 matched, 5 with reuse
and 0 without reading. This is an admission example, not an estimate
of the joint rate.

There is no such guarantee for learning priority availability alone.
A missing age reply can hide either a timely or a missing priority
reply. The two contingent logs coincide even though an unconditional
priority purchase would distinguish the desks. This comparison does
not learn a new priority-first price from censored observations.

Run `cargo test --locked --offline --features experimental --example paid_read paired_tune`.

### When can requests share one field read?

**Add the savings of separate decisions, not of claims on the same
slot.** If each action is independent, minimizing total loss after a
reply is the same as minimizing each recipient's conditional loss
using only its authorized, timely evidence. Sum those reductions,
then charge once for acquisition and once per attempted delivery. A
reply to a denied, stale or late request cannot improve its action.

Run `cargo run --locked --offline --features experimental --example paid_read -- --shared-queue`.
In the [batch replay](../../examples/paid_read/shared.rs), two
consumers face the same frozen one-job snapshot. A wrong review
decision costs eight for one and ten for the other. The four
calibration worlds give the same-snapshot young and old cases equal
weight, and vary a second snapshot independently. Stopping costs nine
in expectation. Neither individual saving (four or five) pays the
read fee of six; together one age read plus two deliveries costs eight
and removes all loss. Both callers change to review on the old reply.
The receipt is three bytes: epoch, sampled tick and age bit. The
fixed arrival time is an input, not a performance measurement.

With only one review slot, the best feasible old action still misses
one review. Its expected remaining loss is four, so the same purchase
costs twelve and stopping wins. A fee tie stops too. A late attempted
delivery is charged but cannot revise a decision; a denied or
different-snapshot request is not sent that reply. At fee two the
distinct-snapshot control pays six for two separate reads and
deliveries, versus eight for sharing one read and leaving the second
consumer without its answer. A copy of an already held authorized
reply saves no mistakes and still costs delivery.

The command prints integer loss numerators, their common mass, and
actual per-world reads, serialized bytes, actions and refusals.
`cargo test --locked --offline --features experimental --example paid_read shared_queue`
checks feasible contingent decisions against direct action enumeration.
The experiment neither grants shared authorization nor implements a
live scheduler.

### When should the desk inspect more often?

**A quarter-rate patrol can discover a burst that a silent desk cannot.**
In this separate binary decision, each request presents one job aged
less than eight ticks. A review is needed if that job is old **and**
urgent. The desk can buy a priority bit. Without a timely positive
it takes no action; that is a default, not evidence of youth. The host
charges eight per miss, two per unnecessary review, one per attempt
and two per change of the effort setting after startup.

```sh
cargo run --quiet --locked --offline --features experimental --example paid_read -- --effort
cargo run --quiet --locked --offline --features experimental --example paid_read -- --effort '........++++++++........'
```

Edit the 24 snapshots: `.` old normal, `+` old urgent, `?` young
urgent, `x` old urgent with a late priority reply if bought. Each new
job replaces the last. The coarse count and age band never distinguish
them. Four previously audited timely jobs `...+` supply the same fixed
quote to all policies: always skipping would cost eight, always reviewing
six, buying four. The priority bit settled the action on that prefix;
`?` breaks that association. Never use an unbought reply for calibration.

Compare no reads, the prefix choice, a quarter-rate patrol and a tuner.
The tuner starts on patrol, asks every time after a positive settled
label, and returns to patrol after a negative one. The newest labelled
**request** wins: odd IDs settle three requests later and even IDs one
later. Compare independent labels on every request with labels only on
attempts. The scorer scans every job in both cases. There is no charge
for these host-provided labels. `Credit` carries fractional effort; a
separate cap stops purchases after twelve attempts, including exploration.
Settings still cost money to change. Neither state resets at phase changes.
The review desk settles each request once; redelivery after restart
does not change the next inspection or the settled bill.

On the return tape above with attempt-only labels, patrol finds job 10.
That receipt raises effort at 11. Job 18 lowers it at 19. Compared with
never buying, seven saved misses pay for two switches and twelve probes:
the realized bill falls from 64 to 24. **Holding this schedule fixed**,
the break-even price per probe is $(7·8-2·2)/12=13/3$; the quote itself
can decline a purchase sooner. With no audits the quiet and return tapes
look identical. On quiet input patrol costs six and saves nothing.
Permuting the same return jobs by stride five also makes tuning lose
to never buying.

The [replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/effort.rs)
reports each eight-request phase after draining its outstanding scores.
Delay counts requests before the final uninterrupted correct suffix,
or `None` if fewer than two consecutive correct answers close the phase.
It is not an estimate of the next change. Run
`cargo test --locked --offline --features experimental --example paid_read effort`.

### Can the desk guarantee an audit deadline?

**A domain with reply lag $L$ and a $D$-tick detection window needs
an audit at least every $D-L$ ticks.** Treat tick 0 as independently
known clean. A fault starts before tick $t$ and must be detected by
the end of tick $t+D-1$, counting the onset tick. The worst onset is
just after an audit. With gap $g$, the next audit arrives $g+L-1$
ticks after that onset, so $g+L\le D$ is necessary and sufficient.
There is no schedule if $D\le L$. This guarantee assumes a
persistent discrepancy on every audit of that domain, a trusted
reference, and a reply at the stated lag.

One audit per tick does not make the sum of rates a feasibility test.
Gaps $(2,3,12)$ require only $1/2+1/3+1/12=11/12$ units per tick,
but every visit to the third domain must have the first domain on
both adjacent ticks. The second domain then has a gap of at least
four across those three slots. In contrast, $(2,4,4)$ works with
the repeating tape $A,B,A,C$. Starting each domain's credit
balance at zero and giving shares $(2,1,1)$ repeats $A,B,C,A$:
the right number of visits but a three-tick gap for $A$.

The finite oracle tracks time since each domain's last audit.
A move resets one age and increments the others; reaching a
domain's gap limit without auditing it rejects the move. An
unbounded schedule exists exactly when a cycle is reachable from
the opening. Idle slots cannot make an infeasible bank feasible:
replacing an idle slot by any audit does not increase any age.

```sh
cargo run --locked --offline --features experimental --example paid_read -- --audit-cadence
cargo test --locked --offline --features experimental --example paid_read audit_cadence
```

For lags $(2,1,3)$ and deadlines $(4,5,7)$, the replay checks
every onset phase. In the tight third-domain case, a first-tick
fault is sampled at tick 4 and detected at tick 7. One extra
tick of lag, a missing receipt, or a fault that lies only off
audit each defeats that deadline. The host supplies the audit
authority, reference and lag contract; neither credit nor a
finite replay supplies them.

### How much loss can the desk leave unsettled?

A cap on settled loss alone does not bound the desk's exposure. At
each prefix, freeze the action the no-probe rule would have taken on
each exogenous request. For trial $i$, let $\delta_i(y)$ be the
trial's loss and actual fees minus that baseline's loss **and fees**,
given truth $y$. Group pending trials only when they have verified
common truth. With settled excess $S$ and compatible truth sets $Y_g$,
the certificate is

$$
U=S+\sum_g\max_{y\in Y_g}\;\sum_{i\text{ pending in }g}\delta_i(y).
$$

The actual excess at that prefix is at most $U$: each group's actual
truth is one of the maximized cases. Equality is attainable when
groups may vary independently. Before buying, account for all possible
replies including timeout, and require the resulting upper bound to be
at most the cap. The actual reply can only narrow that quote. A
compatible settled receipt moves its actual increment into $S$ and
restricts its group; neither step increases the bound. An unmatched,
repeated or permanently absent receipt cannot itself release the reserve.
Revoking purchase authority stops new experiments, not existing exposure.

In the replay, one probe can cost 11 more than the baseline, or save 5.
At cap 11 the first can issue but a second independent probe must wait:
two unresolved attempts can cost 22. A delivered saving can fund a
later probe. Two **opposing** trials on one certified incident have
vectors $(11,-5)$ and $(-7,9)$, so their committed joint upper bound
is 4. With distinct incidents the same vectors can cost 20, so grouping
for convenience can invalidate the guarantee.

```sh
cargo run --quiet --locked --offline --features experimental --example paid_read -- --headroom
cargo test --locked --offline --features experimental --example paid_read headroom_
```

The generated replay compares never buying, an unrestricted adaptive
desk, and the same desk with a cap. It starts with old urgent work,
switches to old routine work, then returns to urgent; the quiet control
is routine throughout. It reports missed gains from an offline job scan
separately from the certificate and remaining headroom. The host
supplies the cap, loss prices, acquisition authority,
and what counts as independent or compatible audit evidence. A
dispatch can change which jobs remain at the next tick. In that case
applying the baseline action to the treated queue is not the baseline
replay; the paired-snapshot certificate is refused.

### Can you cap a trial that changes the queue?

**Replay two queues, not two actions on one queue.** Declare a finite
public family of exogenous releases, deadlines and receipt schedules,
the no-trial comparator, and the treatment commitment: this read now
and the specified fallback thereafter, through the last delivery.
For each common tape \(w\), the two policies run separately, with their
own FIFO queues, grant credit, sends and outstanding receipts. Score
actual sends and delivery in each world; a lost acknowledgment is
not a lost payload. Let \(E_w(s)\) be treatment bill minus comparator
bill through prefix \(s\). At prefix \(k\), keep only tapes \(W_k\)
whose treatment action and delivered evidence history agree with the
observed one. The smallest uniform remaining-prefix cap is

$$
U_k = \max_{w\in W_k}\ \max_{k\le s\le \mathrm{drain}} E_w(s).
$$

Include the current balance and the tail even if no more reads are
allowed. Every actual remaining prefix is represented in the maximum.
Conversely, a compatible tape attaining the maximum is indistinguishable
at issue, so any smaller cap can fail. A receipt can narrow compatible
tapes but cannot change an already issued action. With no compatible
tape, refuse the certificate rather than assuming zero exposure.
The bound depends on the stated support, prices, transport and fixed
commitment; it is not an expected return or a right to change policy
without requoting.

The minimal collision has one two-byte job due at tick 2 and two
ticks of delivery lag. The baseline sends it at tick 0. A shared-slot
read takes that opportunity, leaving the fallback to send at tick 1,
so the delivery is late at tick 3. Restarting the *baseline comparison*
on that waiting queue wrongly charges both arms the same wait and
miss: it quotes just the read fee 2 against a true excess of 15.
Returning to the same scheduling rule at tick 1 does not undo the
lost slot or its pending liability. A side read leaves that slot
intact and fits cap 2 exactly; in the burst where it delivers the
urgent lane at tick 1, it can avert a miss, but on the quiet single
job it only adds the fee.

The [paired dispatch replay](../../examples/paid_read/dispatch_paired_tests.rs)
independently rebuilds literal send and delivery histories on short
tapes and accounts for attempted reads, displaced slots, bytes, wait
at send, and misses at delivery through drain. It includes late,
absent, repeated and reordered receipts and resumes with live work
and the retained set of compatible schedules.
Run `cargo test --locked --offline --features experimental --example paid_read paired_dispatch`.

#### Can that cap govern more than one read?

```sh
cargo run --locked --offline --features experimental --example paid_read -- --guarded-dispatch
cargo test --locked --offline --features experimental --example paid_read guarded_dispatch
```

The [guarded dispatch replay](../../examples/paid_read/dispatch_guarded.rs)
gives each arm the same arrivals and separately runs its FIFO lanes,
credit and receipt queue. A phase permits one request before the first
send. Its later read may select the other lane, arrive too late, or
never arrive. The phases join only after delivery and acknowledgments
drain; credit and cumulative exposure cross that boundary. Within a
phase the receiver restarts with outstanding deliveries and receipts
intact. Job IDs are local to the phase; the wire trace identifies both.

At issue, condition on the delivered ingress count and earlier wire
histories, not the hidden choice of tight lane or the comparator's
actual bill. Price the proposed read against holding on each
compatible tape with equal weight. It must repay both the two-unit
acquisition fee and one unit of review effort. The shield first
checks whether review and fallback fit; it then checks the maximum
paired prefix loss with the proposed read and no more acquisitions
through the last drain. A new decision may replace this commitment
only after a new check against the original comparator. A revoked
port does not forgive exposure. An unsupported wire history stops
the replay rather than clearing the cap.

Equal cost this phase need not mean equal fallback cost: a forced
grant can leave different credit, changing the first ordinary
delivery in the next phase. The shield can therefore decline a read
even when its own phase alone fits the cap.

A side read can redirect a packet without consuming a send slot; a
shared read cannot. A single waiting job has no lane choice to
improve. The replay compares the same local quote without the cap,
never buying, and the cheapest safe precommitted schedule. The
separate exhaustive decision table groups equal observed histories
before choosing an action. It reports a reference for exact decisions
on this finite support without repeated model-review charges, not
a promise about timing, fees or safety outside the declared tapes.

At cap 3 the fixed **last-phase read** is cheaper than re-quoting
at every phase: over the 216 equally weighted tapes, its summed
excess over never buying is −288, against +526 for the guarded
rule. The exhaustive causal table gives −360 before review
charges. At cap 27 the guarded rule can act earlier; on the
hidden B/A/B change it replaces the first ordinary A send with B
and prevents three missed deadlines. Cap 27 allows for a different
tape where the first read only changes credit and the fallback
misses the next two deadlines.

#### Can one matching send also restore the ordinary credit?

Run `cargo run --locked --offline --features experimental --example paid_read -- --dispatch-rejoin`.
First buy the side read when its reported head is the ordinary winner.
The forced endpoint share sends the same bytes but keeps its credit;
the ordinary one-unit half share toggles between the two credit words
`0` and `2^63`. Starting from one of these words, any further common
half or endpoint shares preserve the difference between the words.

At a later ordinary tie, the baseline sends A from `2^63` or B from `0`.
An authorized endpoint share can send that same head without changing
the live credit. This aligns the credit exactly when the live word is
the baseline's successor. Require the same FIFO descriptors and matching
flights and pending receipts in every compatible comparator, and consensus
on the packet and successor. A lone eligible head does not toggle the
baseline. A similar next packet with a different queue or flight does
not prove rejoin. The host saves the instruction with the sender's
credit and in-flight express packet before executing it after restart.

The replay starts from the paid fork, not a claim that it would have
been safe to buy that first read under this cap. With cap 7, paying 1
each for override and comparison permits a later side read. The later
trial's worst projected prefix excess is 7 including both reads and
both comparisons. Without override the quoted trial needs 17, so it
is refused. On the A-tight tape with a missing reply the unrepaired
fallback actually peaks at 14; the repaired run stays at 7.
The charges stay on the ledger. On the B-tight tape, rejoin saves
5 relative to ordinary dispatch, but the fixed last-phase trial
from the ordinary opening saves 10. Denied, one-head and expensive controls
preserve the distinction between a possible repair and a permitted,
affordable one. No direct phase refresh is authorized in this fixture.
These are prices of the finite replay and a binary, single-unit credit
test, not a guarantee for arbitrary shares, rights or arrival models.

`cargo test --locked --offline --features experimental --example paid_read dispatch_rejoin`
compares the actual paired sender and receiver with a literal FIFO and
bit toggle, including the next ordinary tie and its deliveries.

### Compare the quote with a direct calculation

Suppose an occupied queue is equally likely to be young or old. Review
only the old queue. A wrong decision costs eight, so stopping costs
four on average.

- A truthful age band always settles the decision. Decline at a fee
  of five, or even four (a tie).
- At **one per attempt**, a truthful band arriving independently only
  one time in eight costs $1+4(7/8)=4.5$ on average. Decline. A late
  band counts as missing for this decision.
- At the **same fee**, an on-time band wrong one time in four in
  each state never settles the decision. Following it costs
  $1+8/4=3$. Buy if permitted and mistakes are allowed. A host that
  requires certainty cannot use that rule.

At one timely reply in four the truthful reader breaks even **if
delivery is independent**. If instead all timely replies come from
young queues, choose old on timeout. Only a quarter of all cases are
then mistakes, and buying costs three. The [delivery table](#is-a-separating-read-still-worth-buying-if-it-can-arrive-late)
below gives the general test.

### What would you pay to know the next recipient?

In the [restart example](../../README.md#who-gets-the-next-unit-after-a-restart), the two histories show the same balance and the same pair totals, but one pays A next and the other B. Give the histories equal weight for this comparison. Naming the wrong recipient costs four; a prediction costs one per attempt and does not authorize a payment.

Use joint loss rows in [`price_read`](../../src/paid_read.rs). The first two columns name A and B. Stopping picks one column for every row; buying lets the caller pick the cheapest action for each reply. Divide both losses by the same total mass, then add the fee only to the cost of buying.

| Available replies and actions | Joint loss rows | Mass | Stop | Buy, including fee |
|---|---|---:|---:|---:|
| Truthful and timely | `[0,4]`, `[4,0]` | 2 | 2 | 1 |
| May also abstain at cost one | `[0,4,1]`, `[4,0,1]` | 2 | 1 | 1 |
| Half time out independently | `[0,4]`, `[4,0]`, `[4,4]` | 4 | 2 | 2 |

Buy only in the first case, if permitted. Declining to name either improves the decision without a reply; a timeout makes the paid reply less useful. Neither tie justifies the fee. Reading the pair total again gives the same reply in both histories, so it saves nothing.

### Why can the saving never be negative before fees?

In each row the least loss is at most the loss of any fixed action. Sum that inequality over **any prefix** of replies. Since every row offers the same nonempty set of actions, the sum of row minima (`informed`) is at most **every** column total, including the smallest (`stop`). With `[[1,3],[2,4]]` the first action wins both rows: `stop = informed = 3`.

This also explains the [integer arithmetic](../../src/paid_read.rs). Before adding each row minimum, `price_read` checks the new column totals. Since the entries are nonnegative, `informed += best` fits in `u64` and `stop - informed` cannot underflow. For positive mass, buying costs less exactly when `stop - informed > fee * mass`. A tie declines; overflow of a column or the fee product returns `None`, not a decline.

`cargo test --locked --offline --lib paid_read::tests` compares all nine reply rules on each of $3^6=729$ two-reply, three-action tables with entries from $\{0,5,10\}$. The constant rules supply the stopping comparison. The tests check overflow separately. The caller still has to model which replies arrive by the deadline.

### Does the better reading always save more?

**A perfect bit can simulate a noisy bit, not the reverse.** Compare
finite experiments before charging for them. By [Blackwell’s comparison](https://doi.org/10.1214/aoms/1177729032),
one reader has no higher minimum expected loss for every prior and
loss table exactly when its replies can simulate the other’s by the
same random rule in every state. Any decision after that simulation is available to the
original reader.

Put true bits in rows and reported bits in columns. The perfect reader
has matrix $I$. Flipping its reply independently with probability ¼ gives

$$I K=K,\qquad K=\tfrac14\begin{pmatrix}3&1\\1&3\end{pmatrix}.$$

Each row of $K$ is a probability distribution. With fair odds and unit
mistake cost, the four rules for the noisy bit (copy, invert, always 0,
always 1) cost ¼, ¾, ½, ½. No random mixture reaches the perfect bit’s
zero loss, so no reverse simulation exists.

**One tie can hide a difference.** Suppose a truthful bit arrives on
time independently half the time. Replacing each timeout with a fair
coin gives exactly $K$. At fair odds both readers have minimum error
probability ¼. But if bit 1 occurs with probability ⅛, even a noisy 1
favours state 0 (joint masses $7/32$ versus $3/32$). The best rule
for the noisy bit always guesses 0 and costs ⅛. The timely labels
still settle half the cases, so guessing 0 only on timeout costs 1/16.
That difference is lost if the host discards the timeout flag.

### When does a second noisy reply repay its fee?

Suppose two readers each report a hidden bit correctly with probability
$3/4$ in **each** state. Take the probability $p$ of state 1 to be anywhere
in $[3/8,1/2]$. A wrong guess costs eight and each attempt costs $1/2$.
Both readers are allowed and the action is still open. Either single
reader cuts the mistake probability from $p$ to $1/4$: copying the reply
is optimal throughout this prior range, and neither reply identifies
the state. One read therefore pays for itself even at the lowest prior.

The two marginals do not price the pair. In state $s$, let $x_s$ be the
chance both reads are wrong. Each $x_s$ can range from 0 to $1/4$.
The chances of both right and of either particular disagreement are
$1/2+x_s$ and $1/4-x_s$. With the table known, copy unanimous replies
and take the cheaper action on disagreement. The resulting mistake
probability is
$$
E=(1-p)x_0+p x_1+2\min\{(1-p)(1/4-x_0),p(1/4-x_1)\}.
$$
It lies between $p/4$ and $1/4$. The minimum is at a corner because
$E$ is concave; evaluating the four corners gives $p/4$ at
$x_0=0,\ x_1=1/4$. Copying the first reply bounds the loss above, with
equality for duplicated replies. Thus the sharp gross saving versus
no read is $8(p-1/4)$ to $6p$. Against the best single read it is **zero
to $2(1-p)$**; subtract another $1/2$ for the second attempt. Without the
joint table, stopping after one read guarantees the better bill against
duplication. This compares two fixed purchases, not a policy that can buy
the second reply conditionally on the first.

Even two replies need not settle the state. At $p=1/2$ take
$(x_0,x_1)=(1/32,7/32)$: all reply pairs remain possible in both states,
yet the extra gross saving is $3/4$. If the second reader is timely
independently with probability $s$, fall back to the first reply when
late. The saving is $3s/4$: at $s=2/3$ decline on the fee tie. If the
action is already committed, no reply lowers its current loss.

Replay the map enumeration and deadline controls with
`cargo test --locked --offline --features experimental --example paid_read second_noisy_reply`.

### Is a separating read still worth buying if it can arrive late?

Two routes require opposite actions, with known probabilities $p$ and $1-p$. A wrong route costs $C>0$; the better fixed action costs $Cu$ on average, where $u=\min(p,1-p)$. An authorized probe costs $f$ on **every attempt**. It names the right route if it arrives by the deadline (probability $s$); otherwise the host sees a timeout and must act. A timeout after an attempt is a possible reply, not an observation available before buying.

If delivery is independent of the route, a timeout leaves the prior unchanged. The read saves $Csu$ before its fee. For a four-unit mistake, even odds and a one-unit fee, **buy only when more than half the replies arrive on time**. At exactly half, stop on the tie. Even a perfectly punctual probe only breaks even when the rarer route has probability $1/4$.

**Which routes time out?** Knowing the average delivery rate does not establish independence. Write $t=1-s$ and call the less likely route rare (choose either on a tie). If $x$ is the probability of a rare route **and** a timeout, every possible joint table has this form:

| True route | Truthful reply in time | Timeout |
|---|---:|---:|
| Rare | $u-x$ | $x$ |
| Common | $1-u-t+x$ | $t-x$ |

All cells are nonnegative exactly when $\max(0,u-s)\le x\le\min(u,t)$. Knowing the table, follow each timely label and choose the more likely route on timeout. The remaining mistake probability is $\min(x,t-x)$. The sharp range of savings before fees is

$$C\max(0,u-(1-s)/2)\quad\text{to}\quad C\min(u,s).$$

For the **least saving**, take $x=\min(u,t/2)$. This makes the smaller timeout cell as large as possible: it cannot exceed either the rare route’s probability or half the missing mass. For the **greatest saving**, take $x=\max(0,u-s)$. Neither timeout cell can be smaller since each route has mass at least $u$ and at most $s$ arrives on time.

Both choices are feasible and at most $t/2$. Mix the two tables in any proportion. The margins stay fixed and the error stays equal to $x$, so the saving varies linearly between the endpoints. This works even at the boundaries: a certain route or no timely replies give zero saving; certain delivery gives $Cu$.

Buy only when the saving exceeds the fee. Below the lower endpoint every calibrated caller buys; at or above the upper endpoint every caller stops. In between, the margins alone cannot decide.

For even odds, half on time, a four-unit mistake and a one-unit fee: independent delivery ties stopping at two. If only L delivers, timeout identifies R and buying costs one with that fallback or three if the policy guesses L. No single fallback beats stopping in both laws.

**What can you guarantee without the table?** For a fixed timeout choice, the worst case puts as many misses as possible on the opposite route. If its probability is $v$, that costs $C\min(v,t)$ in mistakes: fill that timeout cell first. Choosing the prior majority therefore guarantees $C[u-\min(u,t)]$ in savings, best among deterministic fallbacks.

If a private coin is allowed, guess fairly on timeout when $t/2<u$ and choose the prior majority otherwise. The coin costs $Ct/2$ in mistakes for every table. This fixed rule guarantees the calibrated lower endpoint, and the least-saving table proves no rule can guarantee more.

Replay both decisions and the sharp endpoints with `cargo test --locked --offline --features experimental --example paid_read delivery`.

#### Can nearby test histories hide a missed deadline?

Take all eight three-bit prefixes, written with position-specific
letters `(a/A, b/B, c/C)`. Append `T` for a timely reply to each;
also admit one late reply, `abcL`. The fixed deadline and reply value
are the same in every case. At the deadline, follow `T` and use the
fallback on `L`. A rule that always uses the eventual reply agrees on
all eight timely histories and fails on the late one if the reply
and fallback prescribe different actions.

Use ordinary edit distance, with insertion, deletion and substitution
each costing one. This is a metric by reversing and concatenating edit
scripts. On these nine words, it counts unequal positions: substitutions
attain that count, and an unequal original symbol cannot survive unedited
at any other position. Compare suites of two actual histories using the
sum of distances from all nine histories to their nearest retained one.

* `abcT` and `ABCT` cost **7**: the seven omitted histories each cost one,
  so no pair costs less. Neither representative tests the fallback.
* Keep `abcL` and choose the other representative to minimize cost.
  A timely representative whose prefix differs from `abc` in 0, 1, 2
  or 3 places gives total cost 12, 12, 10 or 10, respectively. For a
  timely prefix $x$ and representative prefix $y$ the contribution is
  $\min(d(x,y),1+d(x,abc))$. The best pair covering both actions costs **10**.

[Metric k-median, Theorem 1.1](https://raw.githubusercontent.com/openai/math/d8a83e95f2784780115951f4e26343f0de305676/preprints/The-Approximation-Threshold-for-Metric-k-Median-September-24-2026/main.pdf)
approximates total nearest-facility distance on finite rational metrics
with specified facilities and a fixed facility budget. It does not
preserve every action, even when the distance optimum is found exactly.
[Edit Distance in ℓ₁, Theorem 1.1](https://raw.githubusercontent.com/openai/math/d8a83e95f2784780115951f4e26343f0de305676/preprints/Edit-Distance-in-l1-Matching-Bounds-up-to-Constants-in-the-Exponent-September-27-2026/paper.pdf)
bounds the best geometric distortion for length-capped unit-cost edit
distance, not the error of a deadline decision. Here the distances are
already exact. Keep the late history explicitly, and use all nine as
the reference; do not use a distance-only suite to check the deadline.

### If today's prediction is sealed, why pay to look?

**One future use says stop. Two say buy.** Each tick offers one slot:
read a fresh fair bit (the cue), inspect whether to copy or invert it
(the sign), or skip. No free labels or scores. Yesterday's sign is known.
Today's prediction is already committed without using the slot.
An inspection costs 3; a mistake costs 64. Commit to using one chosen
sign with the next $n$ cues, paying the same cue fees either way.

Suppose the sign flips independently each tick with probability $1/32$.
Only a flip today changes the chosen sign. Each subsequent step multiplies
the difference between even and odd flip probabilities by $1-2/32=15/16$.
So the gross saving is $2\sum_{j=1}^n(15/16)^j$: **0, 1.875, 3.6328125**
for zero, one and two uses. The [replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read.rs)
checks this against `price_read` by enumerating flip histories. This prices
one opportunity, not a schedule.

**A deadline asks a different question.** Drop the rate assumption.
The sign begins known and may reverse once, before a tick's reading,
and stay reversed. A deadline of $d>0$ means detection by tick $s+d-1$
for a reversal at tick $s$. Only a sign inspection reports the sign,
and it does so in time to declare the reversal on that tick.

Fix any cue tape and any private coins of a policy on an unchanged
run. If a full window $[s,s+d-1]$ contains no inspection, replay with
only the sign reversed from tick $s$. Inductively the policy sees
the same receipts and makes the same choices through the deadline.
An alarm then would also sound on the unchanged run. Across the
unchecked reversed ticks, the two runs' mistake counts sum to the
number of ticks: they issue the same predictions against opposite
correct bits. More cues cannot certify that nothing changed.

Conversely, an inspection in every full window detects a permanent
reversal by its deadline. On $N$ unchanged ticks the disjoint windows
$[1,d],[d+1,2d],\ldots$ force at least $\lfloor N/d\rfloor$ checks;
inspection at $d,2d,\ldots$ hits the sliding windows as well. If $N<d$
there is no deadline due yet, not a guarantee that the sign stayed
unchanged. Continue the schedule beyond $N$ if the service continues.
Each inspection replaces a one-unit cue and forces a guess on a fair
bit: **$3-1+64/2=34$ extra units in expectation** against always
buying cues and using the known sign on an unchanged run.

Replay both tests: `cargo test --locked --offline --features experimental --example paid_read inspection`.

### How many arcs locate one misplaced unit?

**On 128 ranks: 192 fixed, 26 with one pause, 11 fully adaptive.** One stationary mark,
known cyclic order. Pay one per yes/no membership test of a contiguous
arc, repetitions allowed. Any one reply can be false, even the last.
These are minimum worst-case bills. A pause lets the host see all
first replies before committing to the entire second list.
The [clock fit](https://github.com/infimalabs/morph/blob/HEAD/docs/math/plastic/counters.md#reading-gain-and-lag-on-a-wrapping-clock)
needs 255 fixed or 12 fully adaptive. Its low-bit prefixes can pick
alternating ranks but cannot slide a half-window one rank at a time.

**The last fixed list.** Keep the live ranks (at most one mismatch)
and mark the clean ones (none). Stop on one survivor. Otherwise,
with $c$ clean and $d$ once wrong, pay exactly
$$\left\lceil(3c+d)/2\right\rceil.$$
Write $e_i=1$ for clean and zero otherwise. Two ranks need Hamming
distance at least $1+e_i+e_j$ on this list, exactly the condition that
their possible replies cannot meet. Sum over consecutive live pairs,
including both gaps for two survivors. Each arc changes answer at most
twice, so at least $3c+d$ arc ends are needed.

Put that many ends in the gaps, $1+e_i+e_j$ just before the next live
rank of each pair. If odd, add one more end anywhere in the last gap.
Pair opposite ends in cyclic order and ask the arc between each pair.
For any two ranks, the shorter route in **number of ends** meets
distinct pairs, so its length is their Hamming distance. Either route
has at least one gap and counts both endpoint flags, as required.
With no first list this gives $\lceil3n/2\rceil$ for $n\ge2$.

**One pause.** Ask $k$ arcs, then at most $b$. For $k,b\ge2$,
$$5n\le4kb\le(k+b)^2.$$
Split the ring into $s$ maximal runs of equal first replies, lengths
$a_i$. On receiving run $i$'s truthful word we have at least $a_i$
clean ranks. Thus $3a_i\le2b$ even if that branch is a singleton.
For $s\le2$ this already gives the bound.

Otherwise each neighboring run across a **single** flip also counts,
once wrong. Sum these lower bounds on ends over the $s$ replies
(count repeated words per run). With only single flips the sum is
$5n$: each rank counts three at home and one on each side. Each
multi-flip boundary omits at most $a_i+a_{i+1}\le4b/3$. But each also
spends at least one extra first end, so there are at most $2k-s$.
Hence $5n\le2bs+(2k-s)4b/3\le4kb$. No equal lengths or distinct cuts
were assumed.

For $n\ge2$ an empty batch leaves the fixed problem. If $b=1$, all
first words need distance at least two: equal words leave two clean
ranks; one difference leaves a clean and a spent rank on an honest
reply. Thus $k\ge n$ by counting ends. If $k=1$, the two replies
exchange clean and spent sets; adding their costs gives $b\ge n$.
At two ranks both splits work: ask the same singleton three times.

**Construction.** Take $2k$ consecutive nonempty runs of at most $a$
ranks each, $k\ge2$. Ask the $k$ arcs from run $i$ up to but excluding
run $i+k$, $0\le i<k$. Run words differ in exactly their shorter cyclic
distance: the ends flip in order twice. A clean word leaves its run
and the two neighbors, costing at most $\lceil5a/2\rceil$. A word
with no clean match leaves only spent ranks. Their distinct runs must
be pairwise distance two, hence at most three (fix one and look two
steps either way). The same budget works; the two masks suffice to
restart.

For $n=20h^2$ take $k=b=5h$, $a=2h$, attaining the bound. At 128,
$25^2<640$ rules out 25; 32 runs of four cost **16 then 10**.
Even 26 runs of four or five work for **13 then 13**.

**Adaptive, $n=2^k$.** Buy the least $t$ with $n(t+1)\le2^t$.
Each rank needs distinct transcripts for truth and each lie position:
the first differing answer separates two such runs even with feedback.
Pad early stops. To attain the bound, keep only the live ranks and
those still clean (no mismatch). For the side $S$ matching a reply,
update simultaneously:

$$L'=(L\cap S)\cup C,\qquad C'=C\cap S.$$

For the first $k$ calls, bisect both the clean and once-wrong ranks.
Slide a window containing half the live ranks until it reaches its
complement. Its clean count changes by at most one per live rank
exchanged, so somewhere it hits half. Include any intervening dead
ranks. This works because after $i$ calls the two counts are
$2^{k-i}$ and $i\,2^{k-i}$ by the update, both even before each cut.

Now one clean rank and $d=k$ others remain. With $r=t-k$ calls left
we have $r+1+d\le2^r$. Start just after the clean rank and take the
first $\min(d,2^{r-1}-1)$ others. A yes retains those ranks **plus
the clean rank** (a false yes). All have spent the lie, so ordinary
halving finishes. A no leaves the clean rank and at most
$\max(0,d+1-2^{r-1})$ others, preserving the inequality with one fewer
call. At 16 ranks the last three calls start with one clean and four
others: asking for all four would leave five after yes and only four
transcripts. Stop on a singleton. The two masks, ring size
and remaining budget suffice to restart; the counts alone do not
locate the next cut.

Replay [actual arcs, including every possible false answer](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read.rs):
`cargo test --locked --offline --features experimental --example paid_read ring_inspections`.

### Is a reset worth another starting position?

**One false report on 128 ranks costs 255 reads in one chain, 254
with unlimited resets at the same gap, or 192 with free starts.**
Here the mark stays still. Before seeing any answers, choose up to
$k\ge1$ nonempty walks, each starting at any of $g\ge1$ authorized
gaps on the $N\ge2$ ranks. The same start can be reused. Pay one per
edge $a\to b$ for membership in the clockwise arc $[a,b)$. No setup
charge, step limit, fixed width or return. This generalizes the
[grant walk](../research/handbook/checkpoints.md#how-many-damaged-winner-reports-can-identify-the-opening):
an actual issuer cannot restart at another cut without that initialization
right. A sliding head cannot jump between arbitrary cuts either.

For minimum pairwise Hamming distance $d$, the exact edge count is

$$
L(2t)=tN,\qquad
L(2t+1)=(t+1)N-\min\{\lfloor N/2\rfloor,k,\lfloor(k+g)/2\rfloor,g(t+1)\},
\qquad t\ge1.
$$

**Lower bound.** Two ranks disagree exactly on edges crossing the
interval of gaps between them. In particular every degree is at least
$d$. For even distance this suffices as a bound, attained by $t$
circuits through all gaps in one walk. Access buys nothing.

For odd distance write $s=(t+1)N-L$, $D=2t+2$. Let $u$ gaps have
degree $D-1$, and let $X$ count degree units above $D$. Summation
gives $u=2s+X$. Each of these $u$ odd gaps must host a start or end.
Thus $u\le N$, $u\le2k$, and $u\le g+k$ since outside the authorized
set only ends are possible. If $v$ of them are authorized, at least
$u-v$ walks end outside. Their starts use distinct edge incidences
inside, of which there are at most $gD-v+X$. Hence $2s\le gD$ too.

**Attainment.** Take $s$ equal to the displayed minimum. Choose
$2s$ endpoints, designating $h=\min(g,s)$ authorized ones as hubs;
call the rest sinks. Pair them in their circular order as follows:

- For $h=s$, pair opposites.
- For $h<s$, some opposite pair consists of two sinks. Use that chord
  as a pivot. Pair across its two open sides, matching hubs to sinks
  first. Each side has $s-1$ endpoints and there are at most $s-1$
  hubs in total, so no two hubs need pair. Every other chord crosses
  the pivot.

Subdivide any chord by all unchosen gaps, giving $s$ paths with
$N-s$ edges. Every proper nonempty circular interval cuts a path:
otherwise it and its complement would each contain whole paths only.
No chord inside could cross one outside, but the crossing graph is
connected in both constructions. Add $t$ Hamiltonian cycles (two
parallel edges for $N=2$). Each contributes at least two crossings
to every cut. Only orientations and walk starts remain.

Orient hub-sink paths out of the hub and like pairs either way.
Each sink-sink tail needs two extra incoming edges net to become an
end. For $h<s$ there are $s-h\le th$ such tails. Assign at most one
per hub per cycle. For $h=s$ there are as many sink-sink paths as
hub-hub paths: assign their tails to the heads of the hub-hub paths
in one cycle. Each such head needs two extra outgoing edges net.

In each assigned cycle alternate its distinct donor hubs and recipient
tails, directing both arcs away from each donor toward adjacent tails.
Insert remaining gaps along those arcs. Orient unused cycles consistently.
Now each sink has one excess arrival, each hub has excess departures,
and all other gaps balance. Add a dummy vertex with edges from sinks
and as many edges to each hub as its excess. The connected balanced
graph admits a directed Euler tour. Cutting out the dummy leaves
$2s-h\le k$ nonempty authorized walks of the required total length.

**Distance one depends on placement.** On four ranks with two walks
and two starts, two reads must match all gaps. Only the crossing
matching separates every interval. Starts $\{0,1\}$ work; $\{0,2\}$
miss one chord, so use a three-edge spanning path instead. For an
exact small solver, maximize the number of parts in a partition of
the gaps into at most $k$ parts, each containing a start and at least
two gaps, with no proper nonempty interval a union of parts. Any
valid walks give such connected components and cost at least $N$
minus their count. Conversely span each part by a path from its
authorized gap, meeting that bound.

[Replay](../../examples/paid_read/starts.rs) actual binary words,
including a shortest-list search through four ranks:
`cargo test --locked --offline --features experimental --example paid_read ring_inspections_authorized_starts`.

### What if the arc can slide only one rank per tick?

**One false reply costs just three extra ticks with feedback.** On
$2m$ ranks, $m\ge2$, ask about $[g,g+m)$ modulo $2m$. Start at gap
zero; every next tick move one gap either way or hold, and read.
The exact worst cases are **$m$ honest, $m+3$ with one lie, $3m$
with one lie and a fixed route**. At $m=1$ use one honest read or
three for majority.

Gaps $g$ and $g+m$ give complementary bits. Only this separator
distinguishes ranks $g-1,g$. A fixed route must visit every separator
three times to keep one-lie words apart; repeat each stop of the
honest sweep $0,\ldots,m-1$ three times. That sweep works because
across $0,\ldots,m$ the true bit changes exactly once, and its direction
and location name the mark. Supply the bit at $m$ by inverting bit zero.

**Verify only the apparent change.** Sweep until the first change,
using that virtual final bit if necessary. Check both ends of this
one-step change a second time, first holding at the current gap,
then moving to the other end. For a virtual change hold at $m-1$,
then move to $m$. Two agreements certify the mark.

At a disagreement, hold once more for majority. The lie is spent.
If it was on the repeat, the change stands. At the virtual end all
separators are now known, even if the first reply lied. Otherwise:

- If the new bit lied, the two holds corrected it. Finish the honest
  sweep forward.
- If the preceding bit lied, correcting it locates the change one
  step earlier, **unless that bit was at zero**. Then we read
  $0,1,1,0,0$; sweep backwards from zero over the $m-2$ missing
  separators.

This costs at most $m+3$. To restart, keep the two masks **and the
physical gap**. Sweep forward while several ranks are clean. With one
clean rank, use its boundary that splits the live ranks, preferring
a hold. With none, hold if that splits them, else step to the neighboring
split. On six ranks, yes at gaps $0,0,1,1$ or $0,1,1,0$ leaves just
1 and 2, both clean. With three ticks left the next gap must be 2 or
5 respectively. The [replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read.rs) checks every
lie and rank through 128 ranks and searches shorter routes through 14:
`cargo test --locked --offline --features experimental --example paid_read ring_inspections`.

**Why not $m+2$?** Answer yes for $m-1$ ticks. The head has covered
a contiguous span of at most $m-1$ gaps, so at least two ranks remain
clean. This also proves the honest bound. A repeated gap leaves at
least three clean. Otherwise each immediate neighbor outside the
intersection missed just one reply. Three more ticks would need at
least $2(3+1)+2=10$ transcripts, but supply eight. Even with free
jumps four ranks need five ticks since $4(4+1)>2^4$.

#### What if the head has to come home?

**Returning to physical gap zero costs $2m-1$ reads honest or $2m+1$
with one lie** ($m\ge2$, counting the first read). The latter ties
the unreturned $m+3$ at four ranks only. A separator names two
complementary questions, not a head position: arriving at $m$ with
the bit inverted does not put the head at zero.

Sweep $0,\ldots,m-1$ and retrace to zero. Honest replies need no hold.
Against one lie, read $m-1$ twice at the turn so each gap has an
outward and a return reply. On disagreement hold there once for
majority, even if the disagreement came at home. There can be only
one. The return journey does almost all the verification.

With at most $2m$ reads a closed path has fewer than a lap of moves.
Lift it to a line: its span $s$ costs at least $2s$ moves, so
$s\le m-1$. Follow all yes. The common intersection has $m-s$
ranks, forcing $s=m-1$ even honestly. This gives the honest bound.
With one lie each extreme needs two visits: the neighbor just outside
the intersection misses only that extreme. After $2m-2$ moves there
is at most one hold. The minimum walk visits each extreme just once
unless it starts there, so it must start at one extreme and hold at
the other. Now answer **no** on the second far visit. Both the
intersection rank and its neighbor excluded only there fit, each
with its lie spent. The remaining $m-1$ moves are forced straight
home; none reads that separator again. Thus $2m$ cannot suffice.

#### What if several bins share a destination?

**With a fixed list and free jumps, buy $d=2t+1$ reads per distinct
destination boundary modulo $m$**, for up to $t$ false replies anywhere.
A boundary is the gap before a bin whose destination differs from its
predecessor's, including the wrap. Its opposite gap buys the complementary
bit. A constant destination needs no read, even with a return requirement.

Two unlike destinations need true words at distance at least $d$:
otherwise split the differences into two lists of at most $t$ lies.
Adjacent unlike bins force the stated multiplicity at their separator.
Conversely, the shorter arc between any unlike bins crosses a boundary
and cannot also cross its opposite, even on a half-lap. Each copy of
that separator distinguishes the pair. This works for repeated,
disconnected labels and for either parity of the boundary count.

**With sliding, charge for travel but use return reads as copies.**
Start with the read at physical zero. Sort the required nonzero
residues in $1,\ldots,m-1$. Cut the list anywhere, including either
end. Reach the prefix clockwise and the suffix counterclockwise, each
from zero up to its farthest required gap. An empty arm has length zero.
For each cut:

1. Count zero once and each outward step once. Add holds to bring
   every required separator to $d$ visits.
2. Retracing an arm repeats each gap from just inside its tip through
   zero. Charge one per repeat, **less one saved hold** at each required
   repeated gap if $t>0$. Even if both arms repeat zero, $d\ge3$ then
   supplies enough holds. With no faults charge all repeats.
3. Retrace the cheaper arm first and finish on the other arm, or
   retrace both to come home. Pick the cheapest cut. Place remaining
   holds at the first visit to their separator.

This takes linear time in bins plus emitted reads: arm lengths come
from the two stops beside the cut, and each nonempty retrace repeats
all required stops on its arm except the tip, plus zero if required.

To see optimality, lift the walk from zero to integer gaps. On a span
shorter than $m$ all residues are distinct. Keep only the straight
paths from zero to the first extreme reached, then the other, then
back to zero if required. These occur as a subsequence. Deleting any
read can cost at most one replacement hold provided its separator is
still covered. Trim unused tips to the last required stop on each side.
The remaining arms give one of the cuts above.

For a wider span, stop at the first span of $m-1$ steps: all residues
are covered. For a closed walk ending at lifted zero retain also a
straight return from that point, again a subsequence. If it ends at
a **nonzero** multiple of $2m$, a full physical lap already occurred.
Its visits dominate those of $0,\ldots,m-1,\ldots,0$ residue by
residue. Replace the lap and fill deficits with holds as before.
Ending at the complementary gap $m$ would not be a physical return.

With one lie, `AAAABBBB` needs three reads under all three rights.
`BBAAAABB` has the same two transitions, but needs three jumping,
five sliding and seven sliding home. `BAAAAAAA` also has two transitions
but they are not opposite: six in each case. Alternating `ABABABAB`
costs twelve, just like eight distinct labels. These are fixed routes,
not lower bounds against feedback. The [replay](../../examples/paid_read/destinations.rs)
checks physical words, including last-read lies, and searches ordered
routes independently for binary labels through six bins:
`cargo test --locked --offline --features experimental --example paid_read ring_inspections_destination -- --nocapture`.

#### Can the next shift route the parcel?

Save the **physical gap and the remaining chance of a false reply for
each possible bin**. A single survivor list can understate the time
needed. On four bins, three yes replies at gap zero leave 0 and 1 clean.
Yes, no, yes at that same gap leaves the same bins, but each explanation
has spent the lie. One read at gap one now separates them. With the
clean pair even two reads cannot guarantee the answer: each bin needs
three transcripts (neither, first or second reply wrong) but only four
transcripts exist in total.

Try the [carousel](../../examples/paid_read/carousel.rs) with the six-bin
head conflict above. No parcel location or damage index is an input.

```sh
cargo run --locked --offline --features experimental --example paid_read -- --carousel 7 ABCDEF slide 3 0+ 0+ 1+ 1+
cargo test --locked --offline --features experimental --example paid_read carousel
```

The epoch names a job with a public chute letter or digit per bin
(2, 4, 6 or 8 bins). Give the motion right, remaining reads (0–8),
then 1–32 gap/reply pairs from gap zero; `+` means inside. Change the
last three pairs to `1+ 1+ 0+` and the first command changes from 2
to 5. `jump` permits any gap. `home` slides but requires a finish at
zero: three reads can no longer guarantee a route. Use `ABBCDE` with
`slide` instead and both histories route to B **without another read**.

At each legal gap try both replies. Ignore impossible branches; every
other branch must finish. Minimize worst remaining reads, breaking ties
by smaller gap. A hold declines the job, not a stationary read. Empty
support instead flags inconsistent evidence. The small search is not
used for the 128-bin sweep.

The [handoff](../../examples/paid_read/carousel_frame.rs) assumes a
trusted sender and intact transport. Five bytes carry format, epoch,
gap, ticks left and prefix length. One byte per observation beats two
one-byte masks after one read, ties after two and loses thereafter.
Fresh restart forgets bins, retaining only whether a lie is still
possible in the format tag. It does not reset time or move the head.
The referee counts one continuation per compatible bin and damage tick
through the deadline, plus no damage if compatible. Damage scheduled
after early routing has no effect. Totals count suffix moves, stationary
reads, routes and misses across those cases, not expected costs. Only
the receiver's first such run is traced.

#### What if the next shift changes the chute map?

Three four-bin histories all certify chute A in the old `AAAA` map.
After the switch to `ABCD`, two have one read left and need different
first reads: the spent-lie candidates \(\{0,1\}\) need gap 1 or 3
(the replay picks 1), while \(\{1,2\}\) need gap 0. Their union
cannot reach three chutes on two branches. But the third history leaves
only rank 0, and can share a label with \(\{0,1\}\). **Two labels
are necessary and sufficient** for this public family and the menu
`AAAA`, `ABCD`, `ABBA`. Sharing a label can add a read on the
already-settled rank 0; the label certifies a common continuation,
not that every member takes its own fastest path.

For histories at the same head and deadline, take the unions of
their live masks and their clean masks separately. Each next sensor
result filters the union exactly as filtering the individual histories
and then taking their union. Thus a policy on that union works for
every member, and any common policy must work on the union. Test each
candidate group for **every** allowed map before minimizing the
partition. Pairwise checks do not suffice: any pair of spent
singletons from ranks 0, 1 and 2 can answer `ABCD` in one read,
while all three together cannot.

Run `cargo run --locked --offline --features experimental --example paid_read -- --carousel menu split`
(or `old` or `join`). The [replay](../../examples/paid_read/carousel_menu.rs)
enumerates actual routes, moves, stationary reads and holds on every
compatible damage location. A verdict alone still serves the old map;
at a new map it holds if the old journal is no longer available. A
stale stamp or an undeclared map is refused. Journals, exact masks
and the menu code all use the same trusted handoff context. With that
context amortized over three ordered records, the one-bit labels use
7 bytes versus 9 for byte-packed exact masks. Each separately framed
label and tightly packed mask instead costs 6 bytes. A trusted direct
rank fits in the same 6 bytes and settles every map, but needs a
separate paid acquisition right. The small partition check is for
this public menu and support, not arbitrary unknown histories.
Check the literal decoder enumeration with `cargo test --locked --offline --features experimental --example paid_read carousel_menu`.

#### Can two ordered probes handle a remaining false reply?

**A failure has a witness of at most eight histories**, even with a
mix of spent and still possible false replies. Here the stationary
openings are ordered on a line, not a ring. Each permits a closed
interval of final actions. Fixed threshold sites may be sparse and
may be read twice. Pay a constant fee per probe plus distance moved
from the known head; the final action is free. Keep the same budget,
site menu and residual allowance of zero or one per history when
removing histories from a witness.

Only pairs with disjoint action intervals matter: at a leaf,
pairwise overlap gives a common action. Two such histories that
can both still lie defeat any two probes. On the first differing
probe, give one history's true reply; on the next difference give the
other's. Both remain possible. For a spent/unspent pair with disjoint
intervals, the first probe **must** separate them. Otherwise the
unspent history can use its lie to match the last reply. On the
spent history's first reply, both are now possible with no lie left,
so the second probe must separate the pair again. A spent/spent pair
needs a second separation only if the first sent both to the same
branch. These conditions suffice: they exclude every disjoint pair
from every final leaf, including after a false final reply.

Intersect the first-cut gaps required by mixed pairs. Two extremal
pairs pin the intersection, and any mixed pair also requires time
for two fees. Intersect with sites the head can afford as a first
probe (including those two fees when required; not yet the second
move). The resulting first sites are consecutive in menu order.
With no mixed conflict only one fee is required in this filter.
Each reply now has its own intersection of separating gaps for the
second probe. Choose any reachable site in it, or act immediately if
there is no pair obligation. A failed suffix is certified by the two
pairs pinning its extreme gaps.

A failed left suffix at a viable first cut rules out **every site to
its right** on its retained witness. Mixed pairs alone could always
repeat that first cut at no extra travel, so at least one pinning
pair is spent/spent and wholly left. It forces the second site to
stay strictly left of the original first site. At a later first
site, either a retained mixed pair is no longer separated, which
already loses, or the same retained second-cut constraints apply.
Travel to any permitted left second cut cannot decrease when the
first cut moves farther right: $|a-g|+g-s$ is nondecreasing in the
first cut $g$ for a fixed left second cut $s$. The right case is the
mirror. The argument also applies when there are no mixed conflicts:
unspent histories then overlap every interval and do not obstruct
any common action of the spent histories.

If the first losing left suffix has a predecessor in the viable
sites, keep its witness and the losing right suffix at the
predecessor. Their tails cover the whole menu, even outside the
filter; there are no skipped sites between the two adjacent viable
ones. At an extreme keep one suffix witness and the at-most-four
histories pinning the first filter. An empty filter needs only
those pins, or any disjoint pair if even one probe is unaffordable.
Each case uses at most eight histories. For sharpness with slack
travel and all lies spent, take four successive pairs of intervals
$[i-1,i], [i+1,i+2]$ for $i=1,\ldots,4$. All four internal gaps
must be cut, but two probes allow only four leaf blocks. Remove
either member of any pair and the other three internal cuts suffice:
the neighboring ends and the surviving interval share a point in
the merged block.

On two singleton actions, a checkpoint with both lies spent can
route after one comparison. Keep the exact same ranks and allow one
of them to lie: the other history's reply now forces a repeat.
Forbid repeats or subtract one tick from a budget that just pays
for the trip and both probes, and the repair fails. This is not a
greater-depth rule: with more probes a misleading but geometrically
redundant observation can spend a lie and change the remaining
policy. State-dependent travel is likewise outside the tail proof.

The [replay](../../examples/paid_read/residual_interval_tests.rs)
checks the policy and reduced failures against literal reply trees
and enumerated terminal actions. It replays no fault and each
permitted fault slot, including the last.
Run `cargo test --locked --offline --features experimental --example paid_read residual_interval`.

### What if a half-window can jump?

**Eleven reads suffice at 128 ranks, against 67 sliding.** Keep the
stationary mark and one possible false reply, even on the last read.
Only motion changes: choose any gap before each read. Ten cannot work:
$128(10+1)>2^{10}$ by the [transcript count](#how-many-arcs-locate-one-misplaced-unit).

With $r$ reads left, keep the live and clean masks as before. Their
weight is $W=|L|+r|C|$. Try gaps $0,\ldots,m-1$ (the other half just
exchanges the answers). Choose the least absolute difference between
the two updated weights at $r-1$, breaking ties by smallest gap.
At 128 the [physical replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/jumping.rs)
locates every rank on all $128(11+1)$ paths, padding early decisions.
This is **not** a general optimality result for balancing.

**Why a short search works.** With a clean rank after at least three
replies, lift each matching half-window to the integer interval containing
that rank. Sort their starts $s_1\le\cdots\le s_k$. Intersecting all,
or all but one, gives respectively

$$C=[s_k,s_1+m),\qquad L=[s_{k-1},s_2+m).$$

Only dropping an extreme can enlarge the intersection. The live width
is at most $m$, so every question splits the ordered **spent, clean,
spent** runs at a single cut, and every cut is legal. Keep the physical
start too, to name the gap and the answer. Try each prefix; both children
must fit the remaining transcript count and themselves admit a solution.
Mismatching clean ranks become spent, mismatching spent ranks disappear.
With no clean rank, the live set may have holes. Slide to the complement:
the live count inside changes by at most one per step, so ordinary
halving works from the live mask alone.

- **16 ranks:** seven reads fit free arcs but not half-windows.
  Since $16(7+1)=2^7$, every split must halve weight. Rotate to gap
  zero and follow yes. Up to complement the next gap must be 4:
  its eight ranks need four clean and four spent. Follow yes again.
  Of gaps 0 through 7 only 6 takes clean and spent counts $c,d$
  satisfying $4c+d=12$. After yes the live ranks 4 through 11 have
  runs $(2,2,4)$. No prefix or suffix has $3c+d=6$ as required.
  Balancing succeeds in eight.
- **256 ranks:** balancing for twelve reads gives the same replies
  for rank 66 telling the truth and 67 lying on read ten. Instead,
  balance the first three reads and use the run search above.
  It succeeds on all $256(12+1)$ paths; eleven fail by counting.

Replay both the free and fixed widths with
`cargo test --locked --offline --features experimental --example paid_read ring_inspections`.

**General upper bound.** Take $q$ with $2m(q+1)\le2^{q-1}$. With $r$
calls left and $c$ clean, $d$ spent, the weight is $(r+1)c+d$. The two child weights sum
to this; the yes child weighs $c$ plus $r-1$ per clean and one per spent
rank inside. Slide the semicircle to its complement **before** asking.
Each exchange changes this weight by at most $\max(r-1,1)$, so take
the nearer side of the halfway crossing. The final weight is below two:

$$\frac{2m(q+1)}{2^q}+\sum_{r=1}^q\frac{\max(r-1,1)}{2^r}
<\tfrac12+\tfrac32.$$

Thus a single rank remains. This argument buys no free motion on
the sliding instrument.

#### Does the mark fall in the reject zone?

**One pause is as good as full feedback for a contiguous zone.**
With free jumps of a half-window and up to $t$ false replies, the
sharp worst costs on $2m$ bins are:

| Zone | Fixed | One pause or full feedback |
|---|---:|---:|
| Empty or full | 0 | 0 |
| Exactly half | $2t+1$ | $2t+1$ |
| Every other cyclic interval | $4t+2$ | $3t+2$ |

For half, repeat the question for majority. With only $2t$ reads,
pick one bin on each side and alternate whose truthful answer to
give. Both remain possible. This covers every nonconstant decision
on two bins.

Otherwise take the shorter side, complementing the decision if
necessary. For this nonempty arc $[a,b)$ ask at $a$ and $b+m$
modulo $2m$. The intersection of these halves is exactly the arc,
so only `11` is inside. The [fixed rule](#what-if-several-bins-share-a-destination)
needs both separators at full multiplicity.

**Pause after $2t+1$ reads:** ask the first question $t+1$ times
and the second $t$ times. More than $t$ negatives rule out `11`.
Otherwise `00` is impossible, and exactly one of `01` and `10`
fits: their words are complementary on this odd list. Complete the
question on which that rival differs from `11` to $2t+1$ copies,
adding at most $t+1$ reads. Its majority decides, even if the last
reply is false. With full feedback one can instead settle one bit at
a time: stop at $t+1$ agreeing votes, then deduct the $j$ opposing
votes from the remaining fault allowance. If a second bit is needed,
the two cost at most $(t+1+j)+(2(t-j)+1)\le3t+2$.

**Why not fewer?** Fix one mark inside the short arc. Together with
the two immediately exterior neighbors the span is at most $m$ steps,
even for a singleton or a wrapping zone. A scan cannot separate the
mark from both neighbors: the intervening gaps contain at most one
of its antipodal boundaries. Answer truthfully for the mark for
$2t+1$ reads. One neighbor disagrees at most $t$ times. For the next
$t$ reads answer truthfully for that neighbor. Both explanations
still fit, so even a fully adaptive reader needs another read. An
earlier stop would fail on the same prefix.

The [replay](../../examples/paid_read/zone.rs) tries all cuts through
twelve bins and all lie placements through $t=2$. An independent strategy
search tries even nonboundary scans through six bins, up to rotation.
On eight bins the same five-read trace rejects both 7 and 0 for the
zone $[7,1)$ with one possible lie. It cannot locate the mark.
Run `cargo test --locked --offline --features experimental --example paid_read ring_inspections_zone`.

#### How late can the operator choose the chute?

**On four bins with one false reply, three reads after the choice need
no advance reads. Two need two; one needs four; none needs five.** Keep
one stationary parcel on $2m$ bins. Each paid read tests a half-window
that may jump to any gap. After at most $k$ reads, the operator names
any one half-window as the routing map. The reader has at most $s$ more
reads to decide membership. Up to $t$ replies can be false across both
stages, including the last. The prefix does not know the map. Counts
are read slots, not transmitted bits or head travel.

For $m\ge2$ and $t\ge1$, write $h=\lceil\log_2(2m)\rceil$.
The exact adaptive prefix costs at $s=2t+1,2t,2t-1$ are $0,h,h+2$.
For a fixed prefix followed by the same adaptive suffix, the exact
cost at every $s$ is $m\max(0,2t+1-s)$.

**Lower bounds.** Two adjacent bins differ only on the half-window
starting at their separating gap or its antipode, which complements
the answer. If two bins fit the same prefix, with mismatch counts
$e_1,e_2\le t$, a map separating them still cannot be decided in
$s\le 2t-e_1-e_2$ slots. On a separating question, answer truthfully
for one bin, spending one of the other's remaining lies; on any other
question give their common reply. Both explanations survive.

For $s\le 2t$, this forces distinct leaves for the $2m$ truthful
paths. At $s=2t-1$, along the truthful path of any bin, each adjacent
separator must have been visited at least twice; otherwise the
neighbor has at most one mismatch. The two separator classes are
distinct for $m\ge2$. A repeated visit to a class cannot branch the
truthful tree: all remaining truthful bins already agree on its
answer. Suppress such nonbranching nodes. Every path loses at least
two reads, so $2m\le 2^{k-2}$.

For a fixed prefix, let $c$ be the number of visits to an adjacent
separator class. If $c<2t+1-s$, give a common prefix transcript to the
two neighbors by splitting its $c$ mismatches between them, at most
$t$ each. The same suffix obstruction applies. The $m$ separator
classes are disjoint, so these required visits add.

**Attain the bounds.** With $s\ge 2t+1$, simply repeat the disclosed
half until it has $2t+1$ votes. For $s=2t$, bisect the clean interval as
if each reply were honest. The first read halves the ring; after that
a half-window starting at the midpoint cuts the remaining interval
into its two parts. In at most $h$ reads at most one clean bin remains.
Any pair on opposite sides now has total prefix mismatch at least
one. Repeating the disclosed half $2t$ times excludes one of them.

At $s=2t-1$ also revisit the two adjacent separators of the clean
candidate. Both were used to isolate it. Every other bin differs
on at least one: the two halves oriented to contain the candidate
intersect in that bin alone. Thus every opposite-side pair has
total prefix mismatch at least two, even if a recheck empties the
clean set. Repeating the disclosed half $2t-1$ times suffices.
For the fixed prefix, visit each class $\max(0,2t+1-s)$ times.
Any pair of distinct bins differs on at least one class. Adding $s$
copies of the target separates each opposite-side pair by at least
$2t+1$ replies; keep all bins with at most $t$ mismatches.

On two bins there is only one separator: both prefix costs are
$\max(0,2t+1-s)$. With honest replies one suffix read suffices;
with no suffix the adaptive minimum is $h$ and the fixed minimum $m$.
For any fault budget, zero suffix requires full localization, since
some map separates every pair. On four bins with one fault, four reads
cannot locate the parcel ($4(4+1)>2^4$). Read each of the two
independent half bits twice and break a disagreement with one more
read. Only one pair can disagree.

The [replay](../../examples/paid_read/late_chute.rs) tries every map
and all placements of up to two false replies through twelve bins
for the stated strategies. A separate tiny tree search tries every
physical question on either side of disclosure and checks the four-bin
contour, including the zero-suffix control. The last reply can send the
wrong bit without changing the certified chute.
Run `cargo test --locked --offline --features experimental --example paid_read ring_inspections_late_chute`.

#### What has to cross the belt after nine inspections?

**129 symbols suffice for 128 bins with one possible lie, nine reads
before handoff and one after.** Use the nine-read prefix above:
seven bisections followed by the two border rechecks. Send the rank if
it is the sole survivor, even if it has spent the lie. When several
survive, none is clean: the lie is already spent. Send one common
sentinel then ask the disclosed half-window once and trust that reply.
An impossible prefix sends no routing code. A rank code needs no fresh
reply; a sentinel without a fresh slot holds. The sender knows neither
the late map nor whether that slot will open.

**No smaller alphabet works.** On a truthful prefix each rank can
still lie on the final read. If two distinct truthful ranks share a
code, choose a map that separates them. The receiver gets the same
code and can be given the same final answer, whichever legal read it
chooses. Thus truthful ranks need 128 distinct codes. A history with
two surviving ranks cannot share any of them: choose a possible rank
different from the truthful rank and a map separating those two.
The truthful rank can imitate that possible rank's final reply even
if the latter has spent its lie. This uses only the transmitted code;
there is no side channel in handoff length or timing.

An ambiguous history must exist with nine **or ten** prefix reads.
Even adaptive questions give $q+1$ distinct transcripts per rank for
no lie or one lie at one of $q$ positions: the first different lie
position gives a different answer to the same question. Pad early
stops to $q$ slots. Since $128(q+1)>2^q$ at both budgets, the rank
transcript sets overlap. Eleven jumping reads [locate the rank](#what-if-a-half-window-can-jump)
and permit the smaller alphabet with no fresh slot.

The [handoff replay](../../examples/paid_read/carousel_handoff.rs)
takes nine editable binary replies, or eleven for the full rank
reader, and then a late half-window start. The ninth-read sender can
instead transmit a nine-bit journal: it reveals enough support to
skip the final read when all survivors share the requested chute,
but costs a wider payload. With no record, one fresh bit with one
possible lie cannot certify the chute.

```sh
cargo run --locked --offline --features experimental --example paid_read -- --carousel late-half
cargo run --locked --offline --features experimental --example paid_read -- --carousel late-half 7 3 000000010 1 -
cargo test --locked --offline --features experimental --example paid_read half_handoff
```

Arguments after `late-half` are epoch, window, reply bits, requested
start and final reply (`0`, `1`, or `-` for no slot). Independent
literal half scans check every map and lie position, including a false
last reply when the code already identifies the rank. The frame is
an example encoding: its stamp is checked, not a proof of sender
authenticity. The guarantee assumes at most one false **sensor** reply.

Separately framed, a rank and a sentinel-capable code each use one
payload byte. Pack eight in a common context and the rank payload
falls to seven bytes versus eight; both have the same four-byte
header. At one per scan and one per byte the worst-case batch prices
are 99 for full location versus 92 for the sentinel-capable code.
At ten per byte they are 198 versus 200. The full rank record needs
eleven reads **before** handoff; the other needs nine before and at
most one after. The cheaper arm is useful only if its slots are legal.

#### Can the public handoff keep the rank ambiguous?

**One possible lie costs three fresh scans, however much the sender
already knows.** More generally the exact worst case is $2t+1$ for
$t\ge1$ under the following fault rule. There are $2m$ stationary ranks,
$m\ge2$. Every rank admits a truthful prefix. Allow at most $t$ false replies
across both stages. First cap prefix faults at one; below we remove
even that cap. The prefix can be private; its public label precedes
the choice of any one target half. The receiver only knows that label,
the request and the subsequent public history. Its scan starts on the
physical ring, replies, stopping
time and exact verdict are all visible. Every possible transcript must
still fit at least two distinct ranks, not just two fault placements.
This says nothing about their probabilities.

**Why $2t$ scans fail.** For two ranks needing different verdicts, if their
remaining lie allowances sum to at least the remaining slots, they can
give identical replies throughout. Match a common bit for free; on a
disagreement charge one lie to a rank that still has one. The next
question is the same on both paths, even for an adaptive reader.

Take a public label possible on a truthful prefix at rank $x$. Let $S$
contain all ranks that can emit it. The same rank may emit several
labels. Within this one, keep each rank's **largest** remaining allowance:
smaller ones add no possible public suffix. No other rank in $S$ can
retain $t$ lies, since some request separates it from $x$. Thus every
other rank has exactly $t-1$ left. A singleton already fails.

Request a half $H$ containing $x$ with the fewest ranks of $S$. Some
rank lies outside it, since a half through $x$ can exclude any other
rank. Make $x$ lie on the first $t$ fresh scans. To see why this path
exists, suppose it has lied $r<t$ times and **all** outsiders have
answered honestly. The reader cannot stop. Its next scan must separate
$x$ from *every* outsider: a common honest bit with even one leaves
$(t-r)+(t-1)$ lies between them for at most $2t-r-1$ further slots.
The side of this scan containing $x$ is itself a half. On $S$ it is a
subset of $H$, hence by minimality contains exactly $H\cap S$.
So the false bit for $x$ is truthful for every outsider, continuing the
induction. This argument orients a half for the proof; it does not
conceal which physical start was used.

After these $t$ replies every other insider has spent one lie too many.
Finish truthfully at $x$. The required inside verdict excludes every
outsider and the public record identifies $x$.

**Attainment and limits.** Send one constant label, spend no prefix
scans and pay for all $2t+1$ reads of the requested half. Majority is
exact and every rank on the winning side fits the same replies. This
requires the right to jump and repeat; a strictly moving head need not
have those slots. On two ranks the verdict alone discloses the rank.
If the map is known before sealing and the sender knows the rank, it
can send just membership and spend no fresh scans. A hidden rank lookup
after sealing would likewise change the receiver's rights.

The prefix cap matters to the **first-probe argument**. With $t=2$, target $\{0,1\}$
on four ranks and first scan $\{3,0\}$, ranks 0 and 3 can both say yes.
If they retain two and zero lies, three repetitions of the target
separate them; with two and one they can still tie. This breaks the
forced first separation, not the privacy bound by itself.

**Allow all $t$ lies before handoff.** The bound still holds. With
$2t$ slots, $x$ is still the only rank in $S$ with all $t$ lies left.
Let $y$ be its nearest preceding rank in $S$. Rotate so $y=0$ and
$x=d>0$. If $d\ge m$, the half ending at $x$ already isolates it.
Otherwise request ranks $1,\ldots,m$. A scan separating $x$ from $y$,
oriented toward $x$, starts in $1,\ldots,d$. It therefore contains
**every possible insider**, since no rank of $S$ lies strictly between
0 and $d$.

Follow the truthful replies of $y$, counting only scans that separate
it from $x$. Stopping before the count exceeds $t$ cannot be exact:
$x$ can imitate this path at one lie per separation. Thus on a putative
winning tree we can follow $y$ up to the $t$-th separation, regardless
of intervening scans. Every insider disagrees on all $t$ of those
replies. Only $x$ can still be inside. Switch to truthful replies for
$x$; its verdict exposes the rank. Unlike the first proof this needs
no lower bound on the lies left to outsiders.

The [replay](../../examples/paid_read/public_half.rs) tries every
label support admitting a fresh rank on four and six bins, with
one or two lies and all residual levels.
It checks the constant-label strategy with one and two lies by grouping
actual replies by the ranks producing them.
Run `cargo test --locked --offline --features experimental --example paid_read public_half`.

#### When do five opening histories block a two-scan route?

With two half-window scans left, a stationary rank on an even ring,
and at most one remaining false reply per opening, **five opening
histories can be necessary and always suffice to certify failure in
the mixed case below.** The target is chute A or B, and the terminal
command for that chute is legal at every head. All remaining openings
that can lie require A; at least one such opening and one spent B are
present. A spent opening has no lie left. This compares one common
causal policy, not a separate policy for each pair of openings.

If an unspent A and a spent B have the same truthful first reply,
the A can copy the B's last reply. The first half must therefore
separate every such pair. Orient its two replies so the half contains
the B openings and excludes the unspent A openings. The A-side reply
is decisive. On the B-side, an unspent A could have lied and must now
reply truthfully. Orient the second half in the same way. Both halves
must contain every B and every antipode of an unspent A; their
intersection must exclude every spent A. These conditions are also
sufficient. Actual starts and physical reply polarities remain part of
the command and of the host's legal second-start menu.

To bound a certificate, first require the B-oriented starting half
to cover the common cluster of B ranks and unspent A antipodes. If
there is no such start, fix one B rank and order the half starts that
cover it. Each other point keeps a prefix or suffix of that interval;
at most two more points force emptiness. Retain an unspent A as well
if none was used. If a half does cover the cluster, unwrap the cluster
in that half. Its two extremes fix exactly the admissible starts:
any half containing both must traverse the short arc between them.
Preserve one opening of a missing role if needed; at most three
openings retain the full admissible interval and both roles.

For a spent A, at least one of the two selected starts must exclude
it. This requires that the smaller start lie in a prefix or the
larger in a suffix of the same interval. An empty exclusion already
certifies failure. Otherwise keep just the tightest prefix and
tightest suffix. At most two more openings then preserve precisely
the allowed pairs. This proves the five bound even for fixed
start-dependent motion and acquisition rights on the two probes:
removing the other openings must not change those rights. Two
opposite unspent openings need only a pair to prove failure: they
can match a two-reply transcript with one lie each. With all faults
spent the first reply may require a different follow-up on each
branch; that case is not the mixed-case five theorem.

On 12 ranks, take B at 0 and 2, unspent A at 7, spent A at 3 and 11.
The B-oriented starts must be in 9, 10, 11, 0 in that circular order,
and excluding both spent A openings forces 9 and 0. Forbidding this
pair of lift classes makes the full support fail; every single deletion
works. With the head at 2, the unrestricted physical route 3 then 0
needs four motion edges, and each single deletion needs at most
three. Restrict to the B-oriented physical starts and four no longer
suffice. Require a return to 2 and the route needs at least six motion
edges: any closed walk through the two lift classes covers their
separation of three twice. Chute identification alone is not a license
to route from the wrong head.

With both physical lifts legal, no terminal travel, and one fixed
toll per scan, price on the quotient ring of half the size. For a fixed
order, let the first chart start lie in the low band and the second
in the high band, or exchange the two. At any first start \(s\), choose
the closest point in the second band, comparing the two circular
directions. The objective is distance from the head to \(s\) plus
distance from \(s\) to that band. As \(s\) moves in the first band,
either distance may switch to the wrap path. Away from the head and
the ends of the second band, each distance has only downward slope
breaks (on the integer sites, nonincreasing first differences).
Their sum takes its minimum at one of those split points or at a
first-band endpoint. Both physical lifts have identical information,
so choose a closest physical lift at each step; that attains the
quotient price. This shortcut cannot delete a missing physical lift,
an answer-dependent permission, or the travel to an actuator.

```sh
cargo run --locked --offline --features experimental --example paid_read -- --carousel two-scan
cargo test --locked --offline --features experimental --example paid_read two_scan
```

The replay prints a physical route and terminal actions. Its literal
policy-tree referee walks half-windows and spends lies on actual
replies; it neither constructs the oriented chart nor uses the
endpoint price rule. The finite sweep checks those implementations,
not the certificate proof. A next question is how the obstruction
changes when the useful actuator moves with the head.

#### How much does one pause save with jumping halves?

**On 128 ranks, 35 reads instead of 192 fixed.** Free-width arcs
need only 26 with the same pause. Ask the 16 half-windows starting
at $0,4,\ldots,60$. The 32 runs of four have word distances equal
to their shorter cyclic separation, since each separator flips in
turn twice around the ring.

A clean match leaves four clean between two spent runs of four.
Within this stretch each half-window can cut only one internal gap.
Ask at each gap once plus once per clean endpoint: $3\cdot3$ inside
the clean run, $2\cdot2$ at its edges and $2\cdot3$ inside the
spent runs, **19** in all. Distances add along the stretch, meeting
the last-list condition for every pair. Without a clean match,
distinct surviving runs must be pairwise two steps apart, hence at
most two on this 32-cycle. Both fit within a half and all are spent;
cut once between each pair of successive survivors, at most seven.

**Why not 34?** Let $k$ be the first list length, $b$ the second
budget. An empty list leaves the fixed problem (three visits per
separator). Otherwise $s$ distinct first separator pairs give $2s$
runs, repeating in length after $s$. With a truthful first word,
each internal gap of its length-$c$ run needs three second cuts, so
$c\le\lfloor b/3\rfloor+1$. This rules out $s\le2$: even four runs
of 12 cannot cover 128.

For $s\ge3$ the run and both neighbors fit in 64 ranks. A neighbor
of length $a$ across a single-use separator survives spent. It
costs $a-1$ internal cuts **and two at the transition**. Thus
$$b\ge3(c-1)+\sum_{\text{single-use sides}}(a+1).$$
Sum over the $2s$ truthful runs. With every side present the right
side sums to $5\cdot128-2s$. Each repeated separator pair deletes
four side terms, each at most $\lfloor b/3\rfloor+2$, and consumes
at least one extra first read. Hence
$$640\le2s(b+1)+4(k-s)(\lfloor b/3\rfloor+2).$$
For $b\ge9$ this is at most $2k(b+1)\le35^2/2$ if $k+b\le34$;
for $b\le8$ it is at most $34\max(18,16)=612$. Both contradict 640.

`cargo test --locked --offline --features experimental --example paid_read ring_inspections`
[replays](../../examples/paid_read/routes.rs) all $128(35+1)$ paths
with padding, checks closed sweeps through $m=16$ and at 64, and
searches both closed deadlines and one read less through $m=7$.

### Does a wider window help with two marks?

**Not if the head must slide.** Put two distinct stationary marks on
$n=2m\ge4$ ranks. Fix width $w$ for the whole run. The honest bit at
gap $g$ says whether **either** mark lies in $[g,g+w)$ modulo $n$.
Start at zero. Moving at most one gap per tick, even with full feedback,
the exact worst-case bills are the same as for a fixed route:

| Width | Ticks to name the unordered pair |
|---|---:|
| $1$ | $n-1$ |
| $2\le w<m$ | $n$ |
| $m\le w\le n$ | impossible |

At half a turn or wider every antipodal pair gives only yes. Below
half, each mark ends a run of $w$ positive gaps before taking the union.
If two runs remain, read their last gaps. If they touch or overlap,
read the last gap of the merged run and the $w$th gap from its start.
There is always a negative gap to orient the run. For points, infer the
last unasked bit from the known count. Answering yes once and then no
on fresh ranks leaves two choices for the second mark after $n-2$ reads.

**Why must a wider working window finish the lap?** Answer a constant
bit until the head has visited $k$ distinct gaps. They are consecutive
and the head is at one end. Number them $0,\ldots,k-1$ towards that
end. Choose the longer of these two prefixes:

- $k=n-w-2$ answers **no**: the positive run can start at $k$ and
  have length $w+1$ or $w+2$ (marks one or two apart).
- $k=2w-1$ answers **yes**: the positive run can end at $k-1$ and
  have length $2w-1$ or $2w$ (marks $w-1$ or $w$ apart).

Both alternatives in the chosen row are real, in either orientation,
and differ **only at gap $n-1$**. Since $k\ge m$ (use the first row
through $w=m-2$, the second at $m-1$), even the shorter route there
takes $n-k$ more ticks. Reversals or holds cannot save a tick.

**Let the same window jump.** At $n=2^b\ge16$, width $w=n/4$ now
costs exactly **$2b$ adaptive reads**. Inspect the four quarters.
Cut the ring at an empty quarter. Find the first mark in the first
positive quarter and the last in the last positive quarter, possibly
the same quarter. Bisect each in $b-2$ reads: extend a prefix backwards
or a suffix forwards into its empty neighbor to keep width $w$.
A first no leaves $\binom{3w}{2}>4w^2=2^{2b-2}$ pairs, ruling out
$2b-1$ reads. A fixed list still needs every gap: rotate the first
row's two runs to make any omitted gap the only difference.

Replay [both instruments](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read.rs) with
`cargo test --locked --offline --features experimental --example paid_read pooled_marks`.

## SENSE.FIBER.M

**An attainable reading fixes a unique answer exactly when every admissible world with that reading agrees.** Equal readings must receive the same answer; if all compatible worlds agree, use their common answer. An unattainable reading has no compatible world, so it supplies neither a negative nor a default answer.

Here the admissible worlds are `S={empty, young-A, young-B, old-A, old-B}`; A/B are distinct owners. Review iff an eligible item is aged two or more fixture ticks. Each opportunity holds zero or one eligible item, and the fixture supplies its age band, not its exact age. The reading need only determine whether to review, not the hidden owner. At a partial record with feasible set `F`, return the common answer on a nonempty unanimous set; refuse an empty set as inconsistent or a mixed set as unresolved. A changed epoch invalidates the intersection, even if it left one apparently certain action.

For a binary acquisition with mask `A`, the two potential next sets are `F∩A` and `F\A`. Recommend a purchase on a mixed `F` only if at least one nonempty child resolves the action and the caller grants the opportunity. That is a possibility certificate, not expected utility. A negative age receipt is an observation; a missing age receipt is **not** a negative. `{young-A,old-A}` sharing the same nonempty reading proves a refusal when no further informative read is available. An age receipt leaves a unique action even though it generally leaves two possible owners.

The caller treats `Contradiction` as a reason to investigate the readings or model. `Insufficient` means possible worlds still disagree and no available reply settles the action. Neither licenses acting or buying. `Stale` takes precedence: reacquire a current record before interpreting its feasible set.

**Combine reports only within one version.** Intersect the masks of received outcomes (yes: $A$; no: $S\setminus A$). Absence contributes $S$ unless the protocol assigns timeout its own mask. Repetition and order do not change the result. Missing age after occupancy leaves the action unresolved; “not old” resolves it. Opposite labels on the same version contradict; across versions, reject stale first. The caller checks each receipt: [`evidence::decide`](../../src/experimental/evidence.rs) checks only the assembled set's epoch. The [Atlas replay](https://github.com/infimalabs/morph/blob/HEAD/examples/atlas/sense.rs) checks commuting, idempotent masks; the `decide` doctest covers empty support and stale precedence.

**A decision label is not necessarily a state.** Fix a domain of starts
that contains every successor of a legal command. For each command, ask
every start with the same label whether it permits that command. If all
permit it, compare the labels of their successors. A label can stand
in for the state exactly when both answers are constant on each fiber,
for every command. Necessity follows by asking the label machine that
one command. For sufficiency, define its command result to be the common
refusal or successor label; induction then gives the same legality and
labels at every step as the original. Include any other required output
in the same comparison. A refusal that changes state needs a successor
label as well as the refusal tag.

Parity on $\{0,1,2,3\}$ answers “odd?” and can be updated after rotation
modulo four. For saturating decrement, 0 and 2 both read even but go to
0 and 1. If decrement at 0 instead refuses, the same two starts disagree
even on whether it is allowed. A finite check must cover the closed
domain; dropping start 2 from the tested rows does not repair the rule.
In [`witnessed_decoder`](../../src/experimental/evidence.rs), an observed
`None` answer makes an entry. A missing key means no witness. Replay both
failed commands and the rotating control with
`cargo test --locked --offline --features experimental --example round_trip witnessed_decoder_predicts_parity_only_for_the_closed_command`.

**The cheapest key depends on the deadline.** On the same saturation
machine, ask only for parity after a caller-chosen word of rotations and
decrements; an empty word asks now. Ignore the machine's separate
zero-before-step output. Exhaust lengths zero through two:

| Commands still allowed | Starts sharing a key | Fixed-width bits |
|---|---|---:|
| 0 | `{0,2}`, `{1,3}` | 1 |
| At most 1 | `{0}`, `{2}`, `{1,3}` | 2 |
| At most 2 | `{0}`, `{1}`, `{2}`, `{3}` | 2 |

One decrement splits 0 from 2; two decrements split 1 from 3.
Each pair of distinct classes has a separating word, and each merged
pair agrees on every permitted word, so no smaller key can answer all
of them. At depth one, three labels suffice even though a fixed-width
binary record costs as many bits as the original state. At depth two,
keeping the state itself suffices for any longer deadline. If only
rotation is allowed, parity suffices at every depth.

In the separate partial decision table, key 0 records abstention, key 1
records `false`, and key 3 has no entry. The absence supplies no
decision. Run
`cargo test --locked --offline --features experimental --example round_trip parity_decision_needs_a_finer_key_at_each_of_two_deadlines`.

## SENSE.FIBER.G

In `Cl(5,0;ℝ)`, each world is an orthonormal basis vector. Support is a set, not a probability. The grade-one projection `P_A(v)=Σ_{s∈A}(v·e_s)e_s` keeps coordinates in `A`; it is not multiplication by a multivector. Thus `P_A P_B=P_(A∩B)` and `P_A²=P_A`: reprocessing a receipt cannot split its fiber. The Rust caller checks all 1,024 feasible-set/available-port pairs against ordinary enumeration. Its mask width is not a physical dimension.

The following are the policy-specific instances of both cards. Every row uses the same prior, Boolean target, epoch check and rights; no basis change generates a receipt.

| Instance | Ordinary map / corresponding GA action on existing support | Loss or refusal |
|---|---|---|
| No buy (`SENSE.FIBER.BASE`) | Condition once on empty/nonempty / project to that subset. | Nonempty alone aliases young and old. |
| Recompute (`.COPY`) | Apply the old mask twice / idempotence. | Another computation, zero additional reads; cannot split the fiber. |
| Repeat live (`.REPEAT`) | Pay for occupancy again / compose the two *received* projectors. | Same-time unchanged occupancy gives the same answer; different epochs forbid intersection. |
| Fixed age (`.FIXED`) | Always purchase age / intersect with its received label. | Unnecessary on empty; missing receipt applies the identity. |
| Directed (`.BUY`) | Examine possible child fibers before deciding whether to buy / test supports of the two prospective projections, apply only the one actually received. | Neither hypothetical result is evidence. Known staleness refuses even after purchase. |
| Ordinary tree (`.TREE`) | If empty, no review; if nonempty and age observed, use that band; otherwise refuse. | Same cells and decisions as `.BUY` here. A silent shared calibration error fools both. |

## SENSE.ALIGN.M and SENSE.ALIGN.G

For synchronized signed sample pairs `(xᵢ,yᵢ)`, the Gram `G=Σ [xᵢ,yᵢ]ᵀ[xᵢ,yᵢ]` retains the energy of every later linear projection: `uᵀGu`. On an orthonormal time basis, the scalar part of `XY` is `Σxᵢyᵢ`; `scalar((X+Y)²)` is the same answer for `u=(1,1)`. Marginal energies omit the cross term: `x=y=(1,−1)` gives 8; pairing the samples in opposite order gives 0. Mismatched timestamps must be refused: no projection repairs a missing common clock.

## Selection boundary

A silent reversal of age labels fools both the directed read and the ordinary tree. If the label is late, use the timeout only with a delivery model: `[0,1]` young/old means review, `[1,1]` declines, and `[0,0]` is `EmptySupport`. Absence from a sample does not rule out a reply. Price the attainable replies and timeout against the ordinary reader before buying.

## Preview two possible answers: fork the belief, not the instrument

To choose which single port to buy, a caller can score each candidate by the error mass it would leave. For a port with possible replies 0 and 1, that mass is the sum, over replies, of the smaller old/young mass consistent with the reply. A direct tree adds the four joint masses. A fork zeros the inconsistent weights, evaluates the child, then restores the four original weights before the next branch. Both compute the same sum from the same prior, so they agree on every purchase, final action and bill; previews cost **zero external reads**. Only the winning real port may update the final belief, and predicting the hidden draw from a hypothetical branch would be leakage. A [forecast under known future commands](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/pump/clearing.md) needs no real read. Rewinding an evaluator is one correct implementation, not an information advantage over the direct calculation.
