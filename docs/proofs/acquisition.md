## Should an age-sensitive review buy one more reading?

First ask whether the host permits the read and the action is still
open. Then ask two different questions: can a reply
[settle the action](#sensefiberm), and will buying it reduce expected
loss? Neither answer implies the other.

[`morph::paid_read::price_read`](../../src/paid_read.rs) needs no feature. It quotes a read from joint losses **before** acquisition; it neither grants permission nor establishes which replies are possible. The [queue replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read.rs) also uses the experimental support-set reader: run `cargo run --locked --offline --features experimental --example paid_read`. It checks 240 outcomes against all eight reply-to-action maps.

### What must survive a fee change?

Use [`prepare_read`](../../src/paid_read.rs) when the caller will act on
the quote. Save the stop column, one column per modeled reply, two loss
numerators and total mass, along with the host's model identity. The
first minimizing column wins ties. A fee change only reprices: stop on
equality and don't invoke the read. Buying still needs host permission;
act only on a verified reply index. A modeled timeout has a row; an
unmodeled reply supplies no action.

Rebuild an unissued plan if the joint losses, total mass, ordered action
identities, or reply meanings or order change. A restart checks the
identity before restoring; matching scalar risks do not establish matching
action maps.

**After a verified reply, don't price the read again.** If only the
legal set shrinks, with the surviving losses and tie order unchanged,
the old first minimizer, if still legal, precedes every remaining
competitor in the same loss and tie order. If it was removed, minimize
over the surviving entries of the original reply row. The saved winner
and loss totals don't in general encode the runner-up: the [paid-read
comparison](../rust.md#paid-read) has equal checkpoints with opposite
fallbacks. Withhold if the reply cannot be bound to its issuing model
or no action remains legal.

With \(R\) replies and \(A\) actions, preparation visits \(RA\) loss
cells, using \(A\) temporary column totals. The saved model state is
three `u64`s and \(R+1\) action indices, not \(RA\) losses; also keep the
map length and host model ID. Restoration checks \(R+1\) indices.
Repricing uses one checked multiplication and a comparison; acting
uses the stop column or one indexed lookup. If the caller only needs a
single quote, `price_read` stores no action map. If a valid reply
already settles the action there is no need to save a plan at all.

The [independent consumer](https://github.com/infimalabs/morph/blob/HEAD/tests/paid_read_plan.rs) in the [matching checkout](../../README.md#full-source-checkout) checks steady
fees, a rise to the stop tie, and a return after restart. It swaps
columns without changing either scalar risk; the saved reply action
would now pick the wrong column. The calibration and battery examples
keep their own reply checks and use the same planner. Replay with
`cargo test --locked --offline -p morph-checkout --no-default-features --test paid_read_plan`.

### What if the reply row will be unavailable?

For one verified reply, bind the saved record to the issuing model and
the roster of \(A\ge1\) stable actions. Order that row by loss, breaking
ties in the original action order. If at most \(k<A\) actions can be
withdrawn, save the first \(k+1\) identities. Choose the first still
legal; at least one survives, and no action later in the order can beat
it. Do not buy or verify another reply to recover that order.

These prefixes are exactly the distinguishable cases. Equal prefixes
give the same answer after every allowed withdrawal. Two different
prefixes first disagree after a common start of length at most \(k\).
Withdraw just that start: each order now chooses its own next action.
Thus there are \(A!/(A-k-1)!\) classes, or
\((A-1)!/(A-k-1)!\) additional classes when the winner is already
known. For \(C\) classes the minimum fixed-width encoding uses
\(\lceil\log_2 C\rceil\) bits given the roster and the bound; the class
count is not a word count. If the prefix reaches the last member of
the roster, infer that member from the others.

The [packaged comparison](../rust.md#paid-read) keeps two identities
for three actions and one possible withdrawal. Resume checks at most
two candidates in order without loading losses, instead of checking
the three actions and comparing their surviving loss entries. This
counts reads after preparation, not the cost of finding the prefix. If
the verified loss row can be rescanned, no additional order is needed.

The binding must establish unchanged losses and tie order for every
surviving action. For example, rows \((0,1,2)\) and \((0,1,4)\) have
the same order; withdraw action 0 and add 2 to action 1, and the
winners are now action 2 and action 1 respectively. Without a
verified row, withhold if the binding fails, the withdrawal bound
is exceeded, or the roster changes. A pruned joint table is not
this record: it may never have kept the surviving alternative. A
fallback identity does not authorize the action.

### Which one of several observations should I buy?

**Buy the cheapest way to settle the action, not necessarily the exact
address.** In the checkout’s [two generated readers](https://github.com/infimalabs/morph/blob/HEAD/tests/paid_read_plan/locations.rs)
the old cell says that one unknown byte or target is in `2..6`. This
is not a request for four bytes. Repacking puts it in `1..7`, at offsets
`1..5`. A child boundary at offset three asks whether the original rank
is below four. A timely answer selects a whole frame or retry group, but
does not establish an exact offset. Move that boundary to offset two
and the lower reply still straddles it. Defer rather than guess.

Use [`ReadMenu`](../../src/paid_read/menu.rs) with one immutable model.
The host binds the prior, loss unit, mass scale, deadline, ordered actions
and meanings of replies. Preparation checks that **every** action has
the same total loss across replies in every channel. Equal minima alone
are insufficient. For channel \(i\) with informed numerator \(I_i\),
fee \(f_i\), common mass \(M\) and stop numerator \(S\), choose the first
permitted, affordable maximum of \(S-I_i-Mf_i\) if positive. Otherwise
stop. This is one purchase, not a rule for a sequence of questions.

The replay gives each position equal weight, charges eight for deferral
and forty for a wrong group. The cheap cut arrives late half the time;
the exact index is timely. At the initial boundary their losses before
fees are four and zero against eight for stopping. Fees `(1, 6)` buy
the cut, `(3, 6)` the index, and `(4, 8)` neither. These are chosen
prices. The fee budget is separate from the final frame read or retry.
Recheck authority before issue, pay once even on timeout, and reject
stale, unknown or contradictory evidence. Verify the remaining positions
before acting. An equal-sized rewrite, reordered domain or changed unit
invalidates the hint; a changed loss model requires new plans.

Both channels together cost 21 loss cells to prepare, versus 21 per
fully priced decision for two direct `price_read` calls. Repricing scans
two offers without touching the cells or asking either source. The menu
keeps a shared stop decision and one bounded action map and informed
loss per channel. Direct pricing avoids retaining maps for a one-off
quote. The host still translates evidence, checks identity and performs
the action. If the exact byte address is already known, skip both
lookups. Choosing a frame alone need not settle the byte offset.
In either case, charge the whole frame before decoding it.

Replay the checkout’s [enumerated decisions](https://github.com/infimalabs/morph/blob/HEAD/tests/paid_read_plan/choices.rs),
storage and accesses with
`cargo test --locked --offline -p morph-checkout --no-default-features --test paid_read_plan -- --nocapture`.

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
Every six ticks, express A and ordinary A/B arrive together. Flight takes two
ticks; express, tight and loose deadlines are +2, +3, +5. A is tight twice,
B four times, A four times. Express precedes half-share ties. `Fifo` uses time
and ID; `Earliest` sees deadlines. `Side` and `Shared` buy a binding lane reply
for the next tick only when the last miss penalty exceeds the fee.
At 12, `Side` buys and sends express 6; the reply puts 8 ahead of 7, saving 10 against
`Half`. `Shared` spends the slot and adds three waiting ticks. Reusing `Side`'s
on-time labels would suppress `Shared`'s next purchase. The [restart and literal ledger](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/dispatch_tests.rs)
check full traffic (`cargo test --locked --offline --features experimental --example paid_read dispatch::`).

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
[two-port replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/joint_margins.rs), take the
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

The [literal check](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/joint_margin_tests.rs)
enumerates both orders and every contingent guess, includes a separately
authorized direct scan, and runs with the `joint::` filter above.

### What does a paired audit actually identify?

**Cancel priority only if every possible reply leaves the required
answer unchanged.** Age runs from opening to +1, priority from +1 to
close. Joint delivery is certain with two fresh replies and impossible
if either fails. Failed age rules out review but says nothing about priority.
A fresh empty age rules out review and joint nonempty success, not
joint delivery. `ask` still issues priority then. Neither cancellation
nor an early read measures priority at +1.

Run `cargo run --locked --offline --features experimental --example paid_read -- --paired-audit`
or append `CAP FILE` (`-` for stdin). Use joint rows without training
or direct port, wait at least two. Each `run` names `skip`, `age`,
`ask` (after fresh age), `pair` (unconditional) or `early` (both at opening).

Even credit grants half of three attempts per row under a hard cap.
Reserve the order; refund only unissued slots. Review on equal nonempty
positions. At eight per mistake, identical age logs hide `ask` bills
of 28 versus 44 on eight synchronized versus disjoint snapshots; skip costs 32.

#### Can settled pairs change the next order?

Append `tune [[CAP] FILE|-]` (default 132): two ticks, both fees, no
direct port. `run` IDs name snapshots. The quote counts **nonempty**
successes at the same cuts on separate `train` pairs and live surveys.
Assume one old and one urgent job, uniform placements independent of
delivery, known half-rate marginals. Only count two is checked before
issue. At unit fees buy above joint rate \(3/8\); independence predicts
\(1/4\). Survey twice per eight requests while bounds leave a choice;
use the last four settled pairs by issue. Hold/change/return costs 406
(100 attempts, 22 audits, four switches) versus trained 403 (131 attempts)
and no read 384. On unchanged traffic training wins 339 to 358. Restart
keeps credit, cap, reservations and pending audit IDs; drain cannot revise verdicts.

#### What must the next price quote remember?

**Four settled labels need 11 states for one quote, 73 through four
FIFO expirations.** For a window of \(W\ge1\) labels `0`, `F` (first
only), `J` (both), write \(F\) for the count with a first success
including joints, and \(J\) for the joint count. Buy strictly when
\(4J>Wu+Fv\) at nonnegative rational fees \(u,v\). Positive \(J\) exposes
both axis intercepts, \(4J/W\) and \(4J/F\), including refusal at equality.
All \(J=0\) windows always refuse. Thus one quote profile needs only the
two counts (or a zero-joint sentinel): \(1+W(W+1)/2\) classes.

Through \(L>0\) expirations retain the first \(L\) labels in order and the
three multiplicities of the remaining \(W-L\). When \(J=0\), merge the
oldest `0` and `F`: today both refuse and that label expires before the
next quote. Update by removing the oldest, adding the new label to the
suffix counts and decrementing the horizon. Conversely append `J` at
each step. Then every subsequent quote reveals both counts; their
differences identify positions 2 through \(L\), and the final counts
recover the original suffix multiplicities after subtracting the \(L\)
appended successes. Today's quote recovers the oldest label unless it
is the zero-joint merge. The exact count is
\(3^L\binom{W-L+2}{2}-2^{L-1}(W-L+1)\), subtracting one for each
zero-joint prefix tail and zero-joint suffix count.

This comparison holds \(W\) fixed and expires exactly one oldest label
per settlement. It does not price the actual integer fee menu, the
marginal guard, reordered pending audit IDs or priority availability
alone. The literal price replay sweeps every four-label window and
continuation, testing axis prices including ties.

#### Must the survey pay for both readings?

**Not for age-first quotes.** `Matched` reserves both slots but uses
`ask` and withholds refunds from future admissions. Thus the same
first/joint labels and the same spendable balance reproduce `Causal`
admissions by induction. `Reuse` spends refunds. The replay reports
the first changed issue, admission and verdict. Supply `tune 3 -` and:

```text
desk tight 20 2 1 1 -
run a - 1 - 16:normal 20:urgent
run b 1 1 - 16:normal 20:urgent
```

Neither snapshot needs review. Reusing the canceled slot on `a` buys
two reads and an audit on `b`: through drain the bills are 3 compulsory,
2 matched, 5 reuse, 0 no read. This is an admission control, not a rate
estimate. Check both tapes and the independent ledgers with
`cargo test --locked --offline --features experimental --example paid_read paired_`.

### When can requests share one field read?

**Add the savings of separate decisions, not of claims on the same
slot.** If each action is independent, minimizing total loss after a
reply is the same as minimizing each recipient's conditional loss
using only its authorized, timely evidence. Sum those reductions,
then charge once for acquisition and once per attempted delivery. A
reply to a denied, stale or late request cannot improve its action.

Run `cargo run --locked --offline --features experimental --example paid_read -- --shared-queue`.
In the [batch replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/shared.rs), two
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

Reserve \(U=S+\sum_g\max_{y\in Y_g}\sum_{i\in g}\delta_i(y)\) for
settled excess \(S\) and pending excess \(\delta_i(y)\) against no probe,
fees included. Group only verified common truths in compatible sets
\(Y_g\); independent groups make the bound sharp. Include timeouts
before buying. Matching receipts settle increments and narrow \(Y_g\);
no other receipt or revoked right releases reserve.

At cap 11 a probe with excess \((11,-5)\) fits but two independent
ones need 22 until a saving settles. Pair it with \((-7,9)\) on one
certified incident and the cap is 4; on distinct incidents it is 20.

```sh
cargo run --quiet --locked --offline --features experimental --example paid_read -- --headroom
cargo test --locked --offline --features experimental --example paid_read headroom_
```

Never, uncapped and capped share urgent → routine → urgent and a quiet
control. Separate offline missed gains from headroom. Hosts supply prices,
rights and evidence; changing the queue invalidates the snapshot quote.

### Can you cap a trial that changes the queue?

**Replay two queues, not two actions on one queue.** Settle due flights, admit
ingress and receipts, choose and issue. Charge 12 per late delivery (even without ACK),
2 per read and 1 per tick waiting to send. An unbought read owes no reply; a send
remains outstanding until delivery. A shared read makes a two-byte job due at 2 late:
borrowing its queue quotes 2 instead of \(2+1+12=15\). A side read cannot help here.

Relative bills compose as \((e_1,p_1)(e_2,p_2)=(e_1+e_2,\max(p_1,e_1+p_2))\):
final excess adds, and the second peak starts at the first endpoint. Include zero
and charge fees before counting later savings. Add current excess and maximize
through drain over compatible worlds; empty support refuses. Prices cannot replace
credit or owed packet identities. Check the [literal replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/dispatch_paired_tests.rs)
with `cargo test --locked --offline --features experimental --example paid_read paired_dispatch`.

#### Can that cap govern more than one read?

At drain the [guard](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/dispatch_guarded.rs)
infers both credits and excess from the opening, action and ordered treatment
word. Quiet has one job; tails release at 2; the lost ACK never arrives.
An early probe or the second ordinary ACK’s late flag separates A and B.
Unprobed tails coincide but settle identically. After a side read on A,
holding on A versus B leaves equal credits but adds −12 versus +12:
drop the late flag and inference fails.

With fixed rights and independent uniform tapes, past multiplicity cancels.
Count every tape matching ingress. Before review (1) or purchase (2), cap
both the window peak and final excess plus the worst no-read continuation.
Buy only for net gain after review. For ambiguous outcomes, sum weights and
keep maximum excess per pair; pending packets or correlated menus can
require more state.

Restart and revocation do not erase the credit mismatch. Over 216 tapes at cap 3,
last-phase-only costs −288 against never, re-quoting +526, and the exact
causal table ignoring reviews −360. At 27 the guard buys earlier on
B/A/B, avoiding three misses, but covers a rival with two later misses.

Run `cargo run --locked --offline --features experimental --example paid_read -- --guarded-dispatch`
or `cargo test --locked --offline --features experimental --example paid_read guarded_dispatch`.

#### Can one matching send also restore the ordinary credit?

**Reserve 4 for \(n\ge2\) bursts three ticks apart** with projected settlement.
Pay 2 to force the first tight lane. At tick 3 pay 1 to compare and 1
to bind B for either new deadline. First A changed only credit; first B left
different packets. Project tick-4 deliveries without seeing receipts: sending B
aligns queues, flights and credit, not past bills. This fails for surviving
mismatches, deferred ACKs or receipt-driven choices. Without repair opposite
credits persist: each tie leaves different last flights blocking the next exact
seal, and each later deadline can favor the comparator by 12. First B saves 12
before those losses; first A saves nothing, so A→B already forces repair.

| Right or control | Worst reserve for \(n\ge2\) |
|---|---:|
| Compare at seal with permission | \(\max(4,2+12(n-2))\) |
| Permission can be denied | \(2+12(n-1)\) |
| Shift later releases one tick for both queues | \(4\) |

At three bursts the exact seal can require 14; the projected one still
requires 4. On B the old 12-point saving is not settled at the projected
seal (peak 4), but by a shifted seal it is (peak 2 on B). Shifting delays
completion; shifting only live adds wait and a miss without aligning
flights. Never buying wins on agreeing A; B→A without repair saves 22.
Advisory can ignore agreeing A (two-burst cap 2). On the separate drained
bridge, rejoining quotes the next read at 7 versus 17 (missing reply:
actual 7 versus 14). On B repair saves 5 versus 10 from a fixed last read.
Lone heads, denial, surviving mismatches and overpriced tickets refuse.

`cargo run --locked --offline --features experimental --example paid_read -- --dispatch-rejoin`
prints the quotes. `cargo test --locked --offline --features experimental --example paid_read dispatch_rejoin`
checks restart and both bills against an independent FIFO and bit toggle.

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
[grant walk](https://github.com/infimalabs/morph/blob/HEAD/docs/research/handbook/checkpoints.md#how-many-damaged-winner-reports-can-identify-the-opening):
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

[Replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/starts.rs) actual binary words,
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
not lower bounds against feedback. The [replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/destinations.rs)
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

Try the [carousel](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/carousel.rs) with the six-bin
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

Choose one legal scan **before** branching on its reply. Debit each
disagreeing rank. Empty branches are free; live ones must respect any
public rank floor. Minimize worst reads, then gap. Hold declines the
job; empty initial support flags inconsistency. The [small-ring referee](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/ring_oracle.rs)
is independent of the 128-bin sweep.

The [handoff](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/carousel_frame.rs) assumes a
trusted sender and intact transport. The five-byte context gives format,
epoch, head, ticks and prefix length. Journal entries cost one byte each;
exact masks cost two. Fresh keeps only whether a lie remains possible,
without moving the head or resetting time. Both handoffs count physical
continuations by compatible rank and damage tick through the deadline.
Damage after an early route changes nothing; totals are not expectations.

#### What if the next shift changes the chute map?

All three histories settle `AAAA`. On `ABCD`, spent-lie supports
\(\{0,1\}\) and \(\{1,2\}\) need different reads (1 or 3 versus 0);
the third settles rank 0. **Two labels suffice within one tick** across
`AAAA`, `ABCD`, `ABBA`: join the rank-0 history with \(\{0,1\}\).
With identical motion, head and deadline, keep each rank's largest
allowance across private histories sharing the label: it admits all
their suffixes. Test the whole group on every map; three spent
singletons cannot share, though each pair can.

**Three labels preserve each history's fastest worst-case finish.**
Rank 0 must route immediately on `ABCD`, so cannot share with either
unsettled history. In the two-label policy it pays one extra read.
This stricter obligation is a score, not a signaled deadline; both
arms use the same public one-tick header and seal before the map.
For \(n\) independent ordered occurrences the message counts are
exactly \(2^n\) and \(3^n\). At the first differing coordinate of two
words the same earlier histories, maps and replies can reach `ABCD`;
its two incompatible cases need different first commands. For the
two-label lower bound use only the two unsettled histories. Per-record
labels attain both counts. Tight block payloads cost \(n\) and
\(\lceil n\log_2 3\rceil\) bits, not necessarily \(2n\) for three labels.

Three packed labels of either width fit in one byte, so both blocks cost
7 bytes with context and count; exact masks cost 9. Individually framed
labels and tight masks both cost 6 bytes. A direct rank also fits in 6
but requires a separate paid acquisition. The old verdict routes only
on `AAAA`; stale frames and undeclared maps are refused.
Run `cargo run --locked --offline --features experimental --example paid_read -- --carousel menu split`
(also `old`, `join`) and check the [literal replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/carousel_menu_tests.rs):
`cargo test --locked --offline --features experimental --example paid_read carousel_menu`.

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

The [replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/residual_interval_tests.rs)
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

The [replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/zone.rs) checks all cuts and lie placements through
twelve bins and $t=2$; the referee tries all starts through six bins up
to rotation. On eight bins one five-read trace rejects both 7 and 0
for $[7,1)$ with one possible lie. It cannot locate the mark.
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

The [replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/late_chute.rs) checks every map and up to two lies through
twelve bins, including a false last bit. The referee permits disclosure
only where **every** map has a winning suffix. On four honest bins one
read per known map suffices, but one blind read with no suffix fails.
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

The [handoff replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/carousel_handoff.rs)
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

On \(n\) cyclic ranks, a width-\(w\) target (\(2\le w\le n/2\)) arrives after
sealing. The receiver gets only the label, target and later scans.
Labels, starts, widths, replies, stop and exact verdict are public.
Each transcript needs \(k\) possible ranks. Each rank admits a truthful
private prefix and both stages share \(t\ge1\) lies.

**Widths \(w\) through \(n-w\): exactly \(2t+1\) scans for \(2\le k\le w\).**
Opposite ranks can match replies when their combined lies cover the
slots (charge only on disagreements). At \(2t\), no other rank retains
\(t\) lies on truthful \(x\)'s label. A singleton fails. Rotate \(x\)'s nearest
supported predecessor \(y\) to 0, so \(x=d\). If \(d\ge w\), a target ending
at \(x\) isolates it. Else target \(1,\ldots,w\). A scan separating \(y,x\),
oriented toward \(x\) by complementing if needed, starts in \(1,\ldots,d\)
and covers every supported insider. Follow truthful \(y\) through \(t\)
separations; \(x\) can imitate, but no other insider can match all \(t\).
Finish truthfully at \(x\); its inside verdict exposes it.

A constant label and \(2t+1\) target repetitions preserve the winning
side; the inside verdict forbids \(k>w\). Knowing the map and rank
before sealing permits a membership bit with no fresh scans.
The former argument forced the first separation using \(t-1\) lies on
other ranks. With target `01` and scan `30`, ranks 0 and 3 can agree:
three repeats distinguish residual budgets 2 and 0, not 2 and 1.

**Widths \(1\) through \(n-w\): \(t+1\) slots iff \(w\ge1+(k-1)(t+1)\).**
Opposite ranks cannot be separated in \(t\) slots on a truthful \(x\)'s
label; at \(t+1\) all its competitors must be spent. Choose a target
containing \(x\) but not a supported \(y\). Truthful \(y\) must differ
from \(x\) on all \(t+1\) scans, else \(x\) can imitate. Switching from
\(y\) to truthful \(x\) at each position gives \(t+1\) distinct inside
transcripts, each needing \(k-1\) other insiders. A spent rank can
follow only one, so at least \(1+(k-1)(t+1)\) insiders are needed.

Repeat each start \(2t+1\) times privately to recover rank \(r\) and
the lying positions. Emit \(r\), or if all lies are spent, \(r\) plus
the first lying start modulo \(n\). All \(t\) lies at any chosen start
can produce any label; only its namesake \(x\) retains lies. Query
nested arcs growing through \(x\) in its target side (complement if
needed). Add at least \(k-1\) ranks each time, covering the side by
query \(t+1\). At first yes, \(x\) and the newly added ranks fit; all-no
fits the other side. This costs \(n(2t+1)\) private scans and at most
\(t+2\) public transcripts per label and target. For \(t=1\) the
two-versus-three threshold is \(2k-1\); no intermediate optimum is
claimed for larger \(t\).

The [literal replay](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/public_half.rs) checks
physical starts, widths, lies and verdicts:
`cargo test --locked --offline --features experimental --example paid_read public_half`.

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
[replays](https://github.com/infimalabs/morph/blob/HEAD/examples/paid_read/routes.rs) all $128(35+1)$ paths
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

### How many answer bits must survive a restart?

Fix a contract on a nonempty finite set of possible histories. Its **answer profile** is what a resumed caller must be able to return. If it may choose any query after saving, the profile gives an answer to every permitted query. If a deterministic decision tree is fixed before saving, independently of the history, the profile is just the required transcript on its reachable path. Include observable refusals and intermediate outputs. If only the final answer is owed, count only those answers, even when different paths reach them.

Let $k$ be the number of distinct attainable profiles. With no fresh reads or other history-dependent information after restart, a fixed-width record can answer the contract **only if the observation at save determines the profile**. Two histories with the same observation but different required answers must write the same record. Even when the observation suffices, two different profiles cannot share a record: some permitted query or required transcript distinguishes them. Thus $b$ bits must satisfy $2^b\ge k$. Conversely, compute the profile from the observation and store its index in a fixed table of the $k$ profiles. Decoding the index suffices. The minimum is $\lceil\log_2 k\rceil$ bits, zero when $k=1$. This counts rewritable answer bits, not the shared binding, codebook, computation or cost of acquiring observations.

### Which comparisons need to survive?

Let $n$ participants carry unconstrained binary assignments that stay fixed across restart. In a fixed observation graph with $c$ components, an edge gives the XOR of its endpoints. XOR along a path cancels all interior bits. An odd cycle sum contradicts the observations; when all cycle sums vanish, choosing a root bit per component and propagating along a spanning forest gives all $2^c$ compatible assignments. Flipping an observed component preserves every observation but changes any comparison across its boundary. A late pair menu $Q$ is therefore answerable exactly when each requested pair is connected in the observed graph, assuming the readings are consistent.

Count the components $c(Q)$ of the graph of **requested** pairs, including isolated participants. Take a spanning forest and derive its labels from the observation paths. Their $n-c(Q)$ bits give every requested XOR. Every forest labeling occurs: choose root bits and propagate to obtain a continuing assignment, then take its observations. Two different labelings disagree on a forest edge in the menu itself. Hence there are $2^{n-c(Q)}$ profiles and the forest attains the minimum. With all pairs requested the cost is $n-1$ bits if all are observable; if they are not, saving the forest of observed components instead answers only the connected pairs.

For a perfect depth-$d$ binary tree, let each internal node test a different participant against a common reference. If all comparisons are known at save and independent, all $2^d$ paths occur, so replaying every branch reply along the fixed path costs $d$ bits. If the caller may instead ask about any one node after saving, all $2^{(2^d-1)}$ assignments of node replies occur: the late menu costs $2^d-1$ bits. Restricted inputs can make paths unreachable, and a final-only contract can merge reachable paths. Neither the number of nodes nor the worst path length replaces counting required profiles.

### When can the label also update itself?

Answering a fixed contract need not leave a usable label for the next command.

Fix a domain of starts closed under commands, including state-changing
refusals. For each command, equal labels must agree on whether it is permitted,
on any required output, and on the label of the successor if there is one.
Necessity follows by asking the label machine that one command. For sufficiency,
use the common result to implement the command on labels; induction gives
the same legality, outputs and labels at every step as the original.
A refusal that changes state needs a successor label as well as a refusal tag.

Parity on $\{0,1,2,3\}$ answers “odd?” and can be updated after rotation
modulo four. For saturating decrement, 0 and 2 both read even but go to
0 and 1. If decrement at 0 instead refuses, the same two starts disagree
even on whether it is allowed. A finite check must cover the closed
domain; dropping start 2 from the tested rows does not repair the rule.
In [`witnessed_decoder`](../../src/experimental/evidence.rs), an observed
`None` answer makes an entry. A missing key means no witness. Replay both
failed commands and the rotating control with
`cargo test --locked --offline --features experimental --example round_trip witnessed_decoder_predicts_parity_only_for_the_closed_command`.

**Parity at two deadlines.** On the same saturation machine, ask only for
parity after a caller-chosen word of rotations and decrements; an empty
word asks now. Ignore the machine's separate zero-before-step output.
Exhaust lengths zero through two:

| Commands still allowed | Starts sharing a key | Fixed-width bits |
|---|---|---:|
| 0 | `{0,2}`, `{1,3}` | 1 |
| At most 1 | `{0}`, `{2}`, `{1,3}` | 2 |
| At most 2 | `{0}`, `{1}`, `{2}`, `{3}` | 2 |

One decrement splits 0 from 2; two decrements split 1 from 3.
At depth one, three profiles suffice even though a fixed-width binary
record costs as many bits as the original state. At depth two, keeping
the state itself suffices for any longer deadline. If only rotation
is allowed, parity suffices at every depth.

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

One fixed projection needs one accumulated squared sum. For any later two-record combination the three entries are independent: the two individual energies and $\|x+y\|^2$ give the cross term by subtraction and division by two. With three records, the three individual and three pair-sum energies recover the six symmetric entries by the same polarization, and every such entry affects some query. Positive definite Grams contain an open set of symmetric matrices, so arbitrary three-record queries cannot discard a linear coordinate of that space.

Quadratic tracks restrict the probes. Write a track as $F(t)=f_0+t f_1+t^2 f_2$ and its coefficient Gram as $M$. The marginal $\|F(t)\|^2$ is a quartic with coefficients $M_{00},2M_{01},M_{11}+2M_{02},2M_{12},M_{22}$. The marginal map has rank five (five distinct exact ticks suffice by polynomial interpolation); its one-dimensional kernel has paired evaluation proportional to $(s-t)^2$. In particular $A(t)=(t^2-1,2t)$ and $B(t)=(t^2+1,0)$ give the same squared magnitude at every tick, but $A(s)\cdot A(t)-B(s)\cdot B(t)=-2(s-t)^2$. One correctly paired distinct read observes the missing coordinate; a second marginal does not.

As successive unit-tick accelerations at $0$ and $1$, the two records have energies $1$ and $4$ in both histories. Their differences have squared norms $5$ and $1$; the sums have squared norms $5$ and $9$. The [archived projection control](../clients/budget-caller/tests/paired_projection.rs) also takes third differences directly on four signed positions and distinguishes the histories at squared limit $3$. It does not recover interpolation, a continuous jerk bound or a window peak.

### Ordered steps and signed fit

For a verified block $z_0,\ldots,z_{n-1}$ of planar pairs, put $d_i=z_{i+1}-z_i$. The ordered summary keeps $M=\sum_i d_i d_i^\mathsf{T}$, the maximum $\|d_i\|^2$ (absent if there is no step), and $S=\sum_i\det(z_i,z_{i+1})$ over the open path. A late direction reads $u^\mathsf{T}Mu$; normalization uses the same checked comparison as for raw pair energy. Neither maximum nor sum identifies where a step happened. If the rows are accelerations, squared steps are squared sampled jerk only for unit ticks in the stated units.

For consecutive nonempty blocks $L,R$, let $r$ be the last pair of $L$, $s$ the first of $R$, and $d=s-r$. The combined edges consist exactly of the left edges, $(r,s)$ and the right edges. Thus add $dd^\mathsf{T}$ to the sum of the two matrices, take the maximum over both peaks and $\|d\|^2$, and add $\det(r,s)$ to the two sweeps. Retain the outer endpoints; a verified empty block adds no edge. This partitions the same edges under any successful grouping, though checked signed arithmetic can refuse a different grouping. Both scans read $2n$ input scalars. For a single known query, retain only the previous pair and the relevant running value. The ordered summary retains nine numeric slots per nonempty block (four endpoint coordinates, three matrix entries, one peak and one sweep, with absence represented separately) plus the binding; join reads only the two summaries.

With $z=x+iy$, $\operatorname{Im}(\bar z_i z_{i+1})=\det(z_i,z_{i+1})$. Let $R_\pm$ rotate by $\pm90^\circ$ about the calibrated origin and $E_\pm=\sum_i\|z_{i+1}-R_\pm z_i\|^2$. Expanding each square gives $E_- - E_+=4S$: positive $S$ favors $+90^\circ$, negative favors $-90^\circ$, zero is a tie. This only compares two specified fits to the observed steps. Adding the same vector $h$ to every coordinate adds $\det(h,z_{n-1}-z_0)$ to $S$ by telescoping; moving the origin by $h$ subtracts that term. Reversal negates $S$ and leaves the difference Gram and peak unchanged.

In the [packaged replay](../clients/budget-caller/tests/paired_projection.rs), $a=(1,2), b=(2,1)$ give open orders $(a,-a,b,-b)$ and $(a,b,-a,-b)$ with the same endpoints and raw Gram, but squared change totals $58,22$ and peaks $20,18$. For the first order the two raw residuals are $24,36$; reversal swaps them. Adding $(2,0)$ to the first order changes $S$ from $3$ to $-3$ without changing a difference. Adding the last-to-first edge instead erases this particular open signal, not every signed sweep. No uncalibrated direction, winding, between-tick bound or forecast follows.

## Selection boundary

A silent reversal of age labels fools both the directed read and the ordinary tree. If the label is late, use the timeout only with a delivery model: `[0,1]` young/old means review, `[1,1]` declines, and `[0,0]` is `EmptySupport`. Absence from a sample does not rule out a reply. Price the attainable replies and timeout against the ordinary reader before buying.

## Preview two possible answers: fork the belief, not the instrument

To choose which single port to buy, a caller can score each candidate by the error mass it would leave. For a port with possible replies 0 and 1, that mass is the sum, over replies, of the smaller old/young mass consistent with the reply. A direct tree adds the four joint masses. A fork zeros the inconsistent weights, evaluates the child, then restores the four original weights before the next branch. Both compute the same sum from the same prior, so they agree on every purchase, final action and bill; previews cost **zero external reads**. Only the winning real port may update the final belief, and predicting the hidden draw from a hypothetical branch would be leakage. A [forecast under known future commands](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/pump/clearing.md) needs no real read. Rewinding an evaluator is one correct implementation, not an information advantage over the direct calculation.
