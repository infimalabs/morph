# Scale and its limits

[Mathematical handbook](../../morph.md)

<a id="kernel"></a>
## The smallest useful calculus

### Select a scale

`CubicStep` selects the positive factor $r$ at charge $q\in[-2,2]$ and returns $r$ or $1/r$ according to orientation. [Proof and finite-precision boundary](../../proofs/cubic.md#proof)

| $q$ | Forward factor | Reciprocal factor | Forward name |
| ---: | ---: | ---: | --- |
| −2 | 0.453397652 | 2.205569430 | Inverse supersilver |
| −1 | 0.682327804 | 1.465571232 | Inverse supergolden |
| 0 | 1 | 1 | Unity |
| +1 | 1.324717957 | 0.754877666 | Plastic |
| +2 | 1.618033989 | 0.618033989 | Golden |

Ten labels give nine scalar actions; only unity coincides. A forward-only inverse needs $q'=-q/r$, which can be out of range. Flipping orientation keeps the charge. The contractions at $q=-1,-2$ give $1=r+r^3$ and $1=2r+r^3$ respectively; the latter counts two copies of $r$.

### Beyond cubic stations: a chart, not another scalar action

For $r^p=1+qr$ with fixed real order $p>1$, the inverse charge $Q_p(r)=r^{p-1}-1/r$ increases from $-\infty$ to $+\infty$ on $r>0$, since $Q_p'(r)=(p-1)r^{p-2}+r^{-2}>0$. Sender and receiver must agree on $p$.

| Order $p$ | Log movement at fixed $q=1$ | Charge for $r=5/4$ | Charge for $r=4/5$ |
| ---: | ---: | ---: | ---: |
| 2 | 0.481212 | 0.45 | −0.45 |
| 3 | 0.281200 | 0.7625 | −0.61 |
| 4 | 0.199461 | 1.153125 | −0.738 |

At **fixed charge**, order changes movement; at unity $d\log r/dq=1/p$. At **fixed factor**, the three charges for $r=5/4$ give the same scalar action, not the same calibration or inverse charge $Q_p(1/r)=-Q_p(r)/r^{p-2}$. With known $q$ and $r\ne1$, recover $p=\log(1+qr)/\log r$; at unity every order gives zero charge.

At $p=1$ the range ends at 1, excluded. At $p=1/2$, $q=2/9$ gives two factors, $9/4$ and $9$, so the selector would need a branch policy. Near unity evaluate with `expm1((p-1)*x) - expm1(-x)` for $x=\log r$: at $p=3,q=10^{-20}$ the log is nonzero although the binary64 factor is one.

Keep `LogScale` for the action and $p,q$ for its calibration. The extended chart neither lifts the public cubic bound nor establishes [integer-power closure](../phase/morphic-numbers.md).

#### Integer ladders: when do exact splits buy legal blocks?

For binary, Fibonacci and Padovan start with one, two or three ones and use $L_n=L_{n-i}+L_{n-j}$ for $(i,j)=(1,1),(1,2),(2,3)$. Splitting the first child gives three integer blocks of sizes $L_{n-2i},L_{n-i-j},L_{n-j}$. Rejoining needs their actual boundaries, not just equal capacity.

`cargo run --locked --offline --example ladder_ranges` replays the shapes from [Linux `rust/kernel/gpu/buddy.rs`](https://github.com/torvalds/linux/blob/b6a9fa34ce4187cb69d3c588a4bbffc31ce5db8f/rust/kernel/gpu/buddy.rs#L11-L215), not kernel execution. The top of a 1-GiB arena admits an aligned 16-MiB block. In a separate 16-MiB range with $[0,4)$ and $[8,12)$ occupied, two 4-MiB blocks fit but a contiguous 8-MiB block does not. Page size is 4 KiB.

| Result on the same requested shapes | Binary | Fibonacci | Padovan | Root `Weights::ends` |
| --- | ---: | ---: | ---: | ---: |
| 16 MiB at top (4,096 pages) | 1 block | refuse (+85 pages proposed) | refuse (+314) | 1 block |
| 8 MiB scattered (2,048 pages) | 2 blocks | refuse (+1,146) | refuse (+114) | 2 blocks |
| 8 MiB contiguous in the same holes | refuse | refuse | refuse | refuse |

A success commits exactly the request; a refusal commits zero. All arms get the same intervals, block minimum and highest-end hint. The root cut supplies a partition, not a hole search. Smaller rungs cannot rescue the rejects because each required extent is already the minimum block.

Without placement constraints, rounding requests of 1–4,096 pages up to a size class costs 2,794,155 excess pages for binary, 2,057,664 for Fibonacci and 1,306,919 for Padovan. Finer spacing saves waste on that workload, but a 1,081-page proposal cannot fit a 1,024-page hole. No allocator timing or general placement advantage follows.

#### Which intervals can you recover after an unknown stop?

Give each schedule six live counters: widths `1,2,4,8,16,32`, `1,2,3,5,8,13` and `1,2,3,4,5,7`. Width $w$ starts at multiples of $w$ and seals only on completion. At stop $H>0$ this costs $6H$ updates and $\sum_w\lceil H/w\rceil$ starts, including the initial six. A retrospective query needs access to sealed blocks; storage and retrieval are unpriced.

For $[a,b)$ set $d(a)=0$; $d(t)$ is the minimum of $1+d(t-w)$ over available $w\mid t$ with $t-w\ge a$. This enumerates all legal last pieces. For length $n$ and largest width $W$, the count lies between $\lceil n/W\rceil$ and $\min(n,\lfloor n/W\rfloor+2(W-1))$, using complete $W$-blocks and unit ends.

| Aligned schedule | Most pieces at stops 31 / 64 / 129 | Starts including retargets |
| --- | ---: | ---: |
| Dyadic | 8 / 10 / 12 | 62 / 126 / 258 |
| Fibonacci | 9 / 13 / 18 | 72 / 144 / 290 |
| Padovan | 9 / 13 / 22 | 78 / 157 / 315 |

Dyadic wins the tested worst cases, but $[0,3)$ needs 2 / 1 / 1 pieces. The [independent interior-cut enumeration](../../../examples/atlas/interval_cover.rs) checks the optimum at stops 7, 11 and 13. Run `cargo test --locked --offline --features experimental --example atlas aligned_interval_covers_at_unknown_stop -- --nocapture`.

#### How many independent reports correct a damaged interval?

**For one query, the smallest separating cut must cross at least
$2t+1$ independently acquired reports to correct $t$ arbitrary
replacements.** Fix the epoch and interval identities first. Write each
report as a difference of prefix sums. Subtract known fixed-cell
contributions and identify the boundaries on either side of each fixed
cell. An interval with coincident contracted endpoints is already known.
For the necessity claim, the remaining cells vary independently and each
admits some consecutive integer pair.

By the edge form of Menger's theorem, the cut condition gives $2t+1$
edge-disjoint paths between the query boundaries. Sum each path with signs
for traversal direction. At most $t$ paths can use a replaced report;
the majority equals the unknown part of the target. Add its known offset.
For all intervals, require the global minimum cut on the contracted graph
to be at least $2t+1$ (unless there is only one vertex).

Conversely, label the vertices on one side of a separating cut by one,
and the others by zero. Add these labels to the prefix values, up to
an irrelevant common translation. The resulting cell changes are
$-1,0,+1$. Choose the first world's cell independently at the high end
of an admitted consecutive pair for a decrease, or the low end for an
increase. The changed world is then feasible too. The truths differ by
one on the query and differ on exactly the crossing report positions.
If at most $2t$ cross, split those positions in two sets of size at most
$t$, taking the received value from one truth on one set and from the
other truth on the other. Either truth explains that same received word.

With holes, a small cut need not imply ambiguity. For independent cells
in $\{0,2\}$ and $\{0,1\}$, three independent whole-interval acquisitions
correct one replacement and their majority recovers both cells by binary
digits. Even with a single acquisition of each cell added, the cut
isolating the middle boundary crosses only two reports.

A corrected target need not locate a fault. The replay fixes one cell
and uses a direct report and two detours. Changing a cell outside the
query changes both reports on one detour, not the target. Taking one
detour report from each truth makes either position a possible fault.
When every interval is reconstructed, compare its true sum against
each received copy to identify changed values, not invisible failures
that returned the correct value. Fetching the same sealed receipt
again cannot add a position. Neither path count nor cut size prices
retrieval; for shared failures count [sources](#can-several-reports-share-one-failure).

The [replay](../../../examples/atlas/report_faults.rs) compares the
two- and three-path cases with direct cell sums.
Run `cargo test --locked --offline --features experimental --example atlas report_faults`.

#### When is an enclosing report worth reading?

**At stop 8, a signed retrieval of the dyadic interval $[1,7)$
costs $\min(4,c+2)$**, where $c$ is the fee for the full $[0,8)$
report and every other read costs one. Both arms have the same bank:
widths and acquisition work do not change. The disjoint cover uses
four reports of widths 1, 2, 2 and 1. Alternatively, read $[0,8)$,
then subtract the sealed units $[0,1)$ and $[7,8)$.

View a sealed total as an edge from its earlier to its later prefix
boundary. A reverse traversal subtracts the report. The sum along
any path telescopes; minimum nonnegative retrieval fee is a shortest
path, breaking fee ties here by fewer reads. Without the wide edge,
the halves meet only at boundary 4 and each target endpoint is two
edges from it. With the wide edge, at least one read at each target
endpoint is still needed. At $c=2$ three signed reads tie the fee
of four disjoint reads; above it the four-piece control wins.

At stop 7, the wide report and far-right unit are not sealed. The
same four disjoint reports still answer the query. At stop 8, a host
forbidding reports outside the query also forces the four-report
answer. Filter time and permission **before** path selection;
arithmetic gives no authority to fetch a report. These are additive
model fees and retrieval counts, not acquisition, storage or latency.

The [signed-tape replay](../../../examples/atlas/signed_retrieval.rs)
checks direct cell sums and exhaustively enumerates simple walks for
every query on the generated bank, varying stop, deadline, fee and
authorization. Raw cells are only an acquisition input and a
referee, not a fallback report.

```sh
cargo test --locked --offline --features experimental --example atlas signed_retrieval -- --nocapture
```

#### What is the cheapest bank that can correct one replacement?

**Buy three edge-disjoint signed paths together**, not the three cheapest
paths in succession. This is for a fixed simultaneous purchase with additive
fees, known seal and delivery times, independently replaceable acquisitions,
and unrestricted unknown integer cells. Filter by permission, seal, epoch
and deadline before optimizing. Contract fixed cells, subtract their known
contribution from each receipt, and restore it on the answer. A fixed-cell
loop gives no information about the remaining query.

Every separating cut needs three acquisitions, by the
[replacement bound](#how-many-independent-reports-correct-a-damaged-interval).
The unit-capacity min-cost flow sends three units from one query boundary to
the other. Give each acquisition two opposite directed arcs, each priced
$(\text{fee},1)$ in lexicographic order. Using both directions of one receipt
cancels one unit at each endpoint, preserving conservation and delivered flow
while strictly reducing the packet count at equal or lower fee. The same
argument removes cycles. Thus an integral optimum decomposes into three paths
sharing no acquisition. Conversely, any feasible bank has three such paths
by the unit-capacity cut bound; buying just those paths costs no more than the
bank. Residual cancellation lets a later augmentation undo an earlier choice.
At most one of the three signed path sums is wrong, so the middle value
recovers the query. A refetched receipt is still one position; grouped source
failures need the [distinct-source bound](#can-several-reports-share-one-failure)
instead.

The [Atlas replay](../../../examples/atlas/report_bank.rs) buys five packets
for fee 10; freezing each shortest path before the next costs the same fee
but six packets. Denying one receipt raises the optimum to fee 11. Denying
the trusted direct read leaves no cheaper trusted fallback: when allowed it
answers for fee 8 and one packet, and when fewer than three independent paths
remain the buyer holds. The tests enumerate subsets and cuts on the original
boundaries, and check corrected totals against literal cell sums.

```sh
cargo run --locked --offline --features experimental --example atlas -- --report-bank
cargo test --locked --offline --features experimental --example atlas report_bank
```

#### Can several reports share one failure?

**Count sources across a separating cut, not reports along separate
paths.** Each interval report joins its two prefix boundaries. Its value
is the later prefix minus the earlier one. Read reports from one sampling
epoch and give each acquisition a source label. A bad source may change
any subset of its reports; asking twice for one receipt does not add an
independent source.

For unrestricted integer cell sums, a query survives up to $t$ bad
sources exactly when every cut separating its endpoints crosses reports
from at least $2t+1$ distinct sources. If two explanations differ on the
target, delete the union of their disputed source sets. At most $2t$
sources are gone, and surviving reports agree in both explanations.
A surviving path then forces the same target, a contradiction. Conversely,
shift the prefix values by one on one side of a smaller cut. These are
again valid cell sums, and only reports crossing that cut change.
Divide their sources between the two explanations to produce one received
bank consistent with either target.

For one possible bad source, try keeping all reports and then omitting
each source in turn. Reject a candidate if any retained cycle fails to
close. Report **inconsistent** if no candidate fits; **unresolved** if a
fitting candidate disconnects the endpoints or if two fitted targets
differ. Otherwise report the common target. This recovers a value, not
the identity of the bad source.

The [replay](../../../examples/atlas/source_faults.rs) compares two and three
independent paths on the same cell sums. One shared source can change two
of three path sums, defeating report-majority. The converse also fails:
take ten branches, one for each triple of five sources, with three
reports per branch. Any two branches share a source, but after deleting
any two sources the complementary triple still gives a path. One bad
source is correctable without a source-disjoint majority. Four sources
and all their triples instead admit a two-source cut and two distinct
truths with the same received bank.

An old split `1 + 1` and a new total `2` close the same arithmetic
cycle even after the current split becomes `0 + 2`. Reject the mixed
epoch before testing any cycles. Arithmetic cannot recover a stamp.
Run `cargo test --locked --offline --features experimental --example atlas source_faults`.

#### Can the desk settle a charge without knowing the total?

**Yes.** The meter's possible increments are $(x,7,p,0,b)$, with
$x,b\in\{0,1\}$ and $p\in\{0,2\}$. After reading $[2,3)$, the desk
must decide whether $[1,5)$ reached nine. The total is $7+p+b$.
Only the pulse $p$ matters for this charge.

Buy $[0,3)$ and $[1,4)$ from two more independent sources. Each of
$p$, $x+7+p$ and $7+p$ distinguishes the two pulses. With one possible
bad source the replies `(0,10,9)` leave totals **nine and ten**.
Charge at nine, but hold if the tariff changes to ten. No report saw
$b$. Copying a route or missing the last reply can leave even the
first decision open.

For any finite support and fixed delivered reports, compare worlds
with **different actions**. Count the sources on which their honest
payload vectors differ. The action survives $t$ arbitrary source
replacements exactly when every such pair differs on more than $2t$
sources. Otherwise split their differing sources into two sets of at
most $t$ each and take one world's replies on each set: either world
could have sent the result. Conversely, two explanations of the same
replies agree outside their combined fault sets. For a particular
delivery, keep all fitting totals after each allowed source omission.
No fits means inconsistent evidence; conflicting actions mean hold.

The [meter replay](../../../examples/atlas/report_bank/tariff.rs)
uses seven bytes per receipt: meter, epoch, acquisition, source, start,
stop and sum. Only the last byte can be wrong. The desk trusts the
other fields and its arrival clock. The opening arrives at tick six;
follow-ups must arrive by eight. All requests pay the bank fee even
if late. The three receipts cost four and 21 bytes. The exact bank
reuses the opening and buys the rest of its signed paths. When permitted,
the desk can instead prepay eight for one trusted window before learning
the threshold. That beats a hold costing twelve at the tighter tariff.
With a hold cost of one, keeping just the opening costs three including
the hold. Bytes are reported separately, not priced as fees.

```sh
cargo run --locked --offline --features experimental --example atlas -- --report-bank
cargo test --locked --offline --features experimental --example atlas report_bank_tariff
```

#### Can checking a source today settle yesterday's disputed bill?

**Yes, if the same fault budget applies to both windows.** The old counter
window contains either zero or one unit. A and B disagree, and the exact
old bill is held. When A says 1 and B says 0, the explanations are
$(0,\text{A bad})$ and $(1,\text{B bad})$. Swapping the reports swaps which
source goes with each total. The two histories give identical sets of
totals and suspects if stored separately.

Old acquisition then closes. For a new tariff charging at one unit, buy
A's report of a different window independently known to total zero. A
nonzero authenticated reply from the **same fault epoch** excludes every
explanation in which A is honest. The swapped old histories now give
opposite bills even though they received the same check. A zero reply does
not clear A: a faulty source can tell the truth. A late check or a fresh
fault epoch cannot exclude an old explanation. If two sources may be
faulty, disproving A's honesty does not verify B's old reading.

In the [Atlas replay](../../../examples/atlas/report_bank/fault_epoch.rs),
the trusted archive transfers an eight-bit incidence table: two possible
old totals for each of no fault, A, B and an optional third source. Four
more bytes bind it to meter, epoch and old interval. This is an example
format, not a way to authenticate arbitrary bytes. With the new tariff and
timely check, carrying the table costs five in report fees and 12 bytes
including the check. Carrying raw old receipts and buying the same check
costs five and 21 bytes; buying a third independent old receipt before
expiry and carrying its table costs 15 and five bytes, with no check.
A trusted direct reading, where allowed, costs eight and seven bytes.
At one per byte that direct read wins at 15 against 17 for carry and
check. If a hold costs one, buy neither. The late check still pays its
fee and bytes; its arrival moves the drain time, not the tariff decision.
At a threshold of two, neither old total crosses it, so the compact
receiver waives without ordering the check.

```sh
cargo run --locked --offline --features experimental --example atlas -- --report-bank
cargo test --locked --offline --features experimental --example atlas fault_epoch
```

#### Does a complete receipt have to wait for the rest of its frame?

**Only if the host publishes the whole frame at once.** In the serial
[tariff replay](../../../examples/atlas/report_bank/receipt_wire.rs),
each source reports the pulse that decides the charge. Agreement from
two independent sources certifies the band under one bad source.
Disagreement requires another independent receipt. Two routes with
the same source identity cannot create that agreement: a faulty A
can send `(0,0)` twice while the sole independent source reports 2.

The link sends one byte per tick. A frame adds three bytes to its
seven bytes per receipt and publishes receipts only at its closing
byte. A three-receipt bundle takes 24 bytes; two separately published
receipts take 20. Two equal receipts can therefore settle at a cutoff
of 20 while the full bundle still has no eligible receipt. But the
simpler two-receipt opening frame takes only 17 bytes and also settles
on agreement. On disagreement it needs 27 bytes for the additional
receipt, not 30 as with three separate frames. At cutoff 24 only the
prepaid full bundle of these report schedules can settle that path.

At two per report and one per byte the timely clean pair costs 21,
against 24 for two separate frames. On the disputed trace at cutoff
30, the full bundle costs 30, the pair followed by one costs 33,
and three separate frames cost 36. A link cut at byte nine admits
nothing but charges one attempted report with single-receipt frames,
two with a paired opening frame, and three with the full bundle. A
cut at byte 23 leaves a staged pair already admitted but charges the
failed third attempt too. A trusted direct total costs 18 when
permitted; with a hold price of one, use neither purchase.

The result assumes trusted framing, authentic stamps and corruption
limited to a source's payload. A marker byte is not authentication.
The host needs independent publication of each promised complete frame,
source identities that survive packing or copying, and an actual issue
opportunity after admission; the example adds no latency at that boundary.

```sh
cargo run --locked --offline --features experimental --example atlas -- --report-bank
cargo test --locked --offline --features experimental --example atlas receipt_wire
```

#### Can another source still authorize a timely tariff?

**Count separating sources along a feasible policy, not reports in
its eventual transcript.** Fix two frozen meter worlds that require
different actions. A delivered transcript is compatible with a world
if at most \(t\) distinct source domains disagree with one or more of
its payloads. An honest source must match every delivered payload; a
damaged one can replace each independently. Stamps are immutable,
trusted reads cannot disagree, and erasure does not count as a
payload replacement.

To keep both worlds possible against an adaptive buyer, wait until a
source first receives a request whose truthful results differ across
the two worlds. Assign that source to answer according to one of the
worlds. Allocate up to \(t\) separating sources to each world. All
earlier requests to that source had equal truths, so the assignment
does not contradict an earlier reply; every later reply from it
follows the same world. Neither possible world needs more than \(t\)
damaged sources while at most \(2t\) separating domains have been
used. The buyer sees the same replies and therefore chooses the same
requests in both worlds. It cannot issue either exact action on this
branch. This is a worst-path lower bound, not a claim that every
transcript with few sources is ambiguous. For the same pair, a fixed
bank of \(2t+1\) separating domains delivered before a legal issue
slot suffices: each listed domain must disagree with at least one
world, so both cannot fit. With more than two worlds the bank must
separate every pair requiring different actions.

The [Atlas replay](../../../examples/atlas/report_bank/source_action.rs)
opens with two seven-byte stamped receipts. An agreeing pair costs
18 at two per attempt and one per byte. On the disputed trace,
source A reports 0 and B reports 2. Buying a separate C makes the
charge safe at the cutoff, for 27. The same C one turn later gives
the same evidence through drain, but no timely charge. Sending the
issue crew to collect C arrives on time and also proves the charge,
but spends the only issue opportunity. A second route from A can
repeat 0 and preserve the dispute; if A changes its reply to 2,
that particular trace proves the high band without a third domain.
These cases have the same three paid attempts and 21 sent bytes.
The three failed purchases cost 59 including a hold loss of 32.
The policy that skips the known-useless field purchase holds for 50
on disagreement; a trusted direct read, when permitted up front,
costs 22 and beats the report policy's worst bill while losing to
its clean pair. Holding immediately costs 32 without any read.

With independent per-receipt replacements, the same argument counts
receipts rather than sources; the extra receipt now carries another
unit of fault protection. Removing the cutoff repairs the late
remote route but not the spent crew right. Starting a new source
epoch with a fresh fault budget changes the compatibility calculation:
one mismatch in each epoch need not contradict either world. Keep
the source epoch and issue right in the next model; do not apply a
fixed-bank verdict to an actuator selected from a completed transcript.

```sh
cargo run --locked --offline --features experimental --example atlas -- --report-bank
cargo test --locked --offline --features experimental --example atlas source_action
```

#### Can a second order save a receipt when the sources are shared?

**Five receipts suffice in two waves; six are necessary up front.**
Take two independent [loop signs](../../math/readouts.md#which-phase-survives-a-faulty-source)
\(x,y\): two disjoint copies of the six-ray example realize all four
possibilities. Issue their product. Each of A, B and C sells each sign
once. One source may replace either or both payloads; its identity
stays fixed. An order names the whole wave before any of it returns.

Buy \(x\) from A and B. If they agree, buy \(y\) from all three and
take its majority. If they disagree on valid signs, C is honest:
buy both signs from C. If C has just **one** slot in the second wave,
order \(x_C,y_A,y_B\) together. Use the \(y\) from the source whose
\(x\) matches C. Preselecting just A or just B for \(y\) fails when
that source proves faulty: the same reply can hide either product.
If a first reply is not even a sign, its sender is the faulty one;
buy only \(y\) from the other opening source.

For a fixed order, flipping either sign changes the product. Each
coordinate therefore needs three separating sources, by the
[two-world argument](#can-another-source-still-authorize-a-timely-tariff).
Even with feedback, a clean path needs two readings of each coordinate:
otherwise a changed sign with its sole source damaged could mimic it.
Suppose four receipts suffice. Invert the last reading that brings a
coordinate to two. Orders through that reading are unchanged. Either
value fits by damaging one of its two sources and leaving that source's
other payload truthful. No fifth order is possible, so the product
cannot be issued reliably.

The [replay](../../../examples/atlas/report_bank/phase_purchase_tests.rs)
encodes negative as one. Orders at turns 6 and 7 release complete
seven-byte receipts in parallel one turn later, before the next
decision. Turn 9 is reserved for output. A first frame released at 8
misses the second order; a necessary last reply arriving after output
cannot change the decision even when the final evidence is identical.
At the prices above, five attempts cost 45 against 54 for six. A trusted
direct product, if authorized, costs 22; holding immediately costs 32
but delivers no answer. Erasing a necessary reply after five attempts
costs 77 including the hold. The comparison counts receipts, not an
assumed serial link with enough time to carry them.

```sh
cargo test --locked --offline --features experimental --example atlas phase_purchase
```

#### Which first wave spends the fault budget best?

**For two signs, staggered orders match the fully sequential
minimum \(3t+2\) in two waves.** At \(t=3\), four complete vectors
can need 12 receipts, but a staggered opening guarantees 11.
These counts use \(2t+1\) distinct sources supplying each of \(d\)
independent signs once, with up to \(t\) sources free to change any
of their own replies. For \(d\ge1\), preset orders need \((2t+1)d\);
fully sequential orders need \((t+1)d+t\).

The preset lower bound flips one coordinate and splices its replies
across two possible sets of \(t\) bad sources; every other coordinate
can remain truthful. Sequentially, keep the remaining fault budget
\(r\). Read a coordinate until a sign occurs \(r+1\) times among distinct
not-yet-excluded sources. Its value is then certain. Exclude each
disagreeing source and subtract it once from \(r\).
If a coordinate excludes \(b\) sources it costs \(r+1+b\), with \(r\)
measured before those exclusions. Summing gives the claimed upper
bound. For the lower bound, a clean terminal trace needs at least
\(t+1\) receipts per coordinate: otherwise the changed sign can hide
in at most \(t\) domains. Stop on the clean trace just before the last
coordinate gets its \((t+1)\)st receipt. At least \((t+1)d-1\) orders
have already been placed. Give that coordinate the opposite sign on its
next \(t\) receipts and leave all other replies truthful. Both values
remain possible: one blames the old \(t\) sources, the other the new
ones. More orders of other coordinates cannot settle this collision.
The next receipt of the disputed coordinate brings the total to at
least \((t+1)d+t\). For \(t=1\), two waves already suffice for all
\(d\): buy two complete vectors. If their products agree, act; otherwise
read one coordinate they differ on from the third source, which
must be honest, and use the vector it confirms.

With \(t+1\) complete vectors in the first wave, only vectors seen
in that wave can still be true. For a candidate \(i\) seen \(c_i\)
times, the other \(t+1-c_i\) sources are already implicated and
\(c_i-1\) further sources could be faulty. For each pair \(i,j\)
with different products, the second order must separate their
vectors at \(c_i+c_j-1\) distinct fresh sources. A source separates
the pair if bought on any differing coordinate. Fewer separating
sources can split their replies between the two remaining budgets;
enough to exceed the sum must falsify one candidate.

Partial openings change which domains count as fresh. Let \(B_i\)
contain the sources that already contradict \(i\). For each feasible
pair of opposite products, count only second-wave separating sources
**outside** \(B_i\cup B_j\) and require more than
\((t-|B_i|)+(t-|B_j|)\). In the union a source can reply honestly for
the candidate that has not yet blamed it. Outside the union, any
separating source must contradict at least one candidate. Splitting
those sources between the budgets constructs one common reply when
the inequality fails, so the check is both necessary and sufficient.

For two coordinates, buy \(x\) from \(t+1\) sources and \(y\) from
the other \(t\). Let \(v,u\) count the minority \(x,y\) replies.
If \(v>u\), reversing the \(y\) majority would contradict at least
\(t-u+v>t\) sources, so \(y\) is settled. Buy \(t-2u\) copies
of \(x\) from sources that reported the \(y\) majority. Both possible
\(x\) values together implicate all \(t+1\) initial \(x\) sources
and twice the \(u\) minority \(y\) sources in their fault budgets,
leaving a combined budget \(t-1-2u\).
If \(v\le u\), reversing the \(x\) majority would contradict at least
\(t+1-v+u>t\) sources. Buy \(t+1-2v\) copies of \(y\) from
sources that reported the \(x\) majority, exceeding the combined
remaining budget \(t-2v\). In each case the chosen sources are
fresh for the disputed sign and outside both forced-bad sets.
There are enough agreeing sources for the order, and its size
is at most \(t+1\).

With two coordinates every pair of opposite products differs in
one coordinate. The [checker](../../../examples/atlas/report_bank/phase_rounds_tests.rs)
therefore minimizes each second-wave coordinate order separately.
It enumerates first orders up to source permutation, every feasible
first reply, and actual subsets of still-eligible sources.
At \(t=3\) the optimum over 120 shapes is 11. The complete-vector
opener loses at `00, 00, 10, 01`: each single flip of `00` needs
two fresh observations on its coordinate, hence four more receipts.
At \(t=2\) both opening policies guarantee eight; the complete-vector
reply `00, 10, 01` needs two more receipts. A separate referee
enumerates literal faulty subsets and delivered suffixes, including
every staggered first reply for \(0\le t\le3\).

The replay uses the same seven-byte stamp and separate issue turn as
the five-receipt experiment. A clean staggered path can still need
its full order. If a necessary reply misses the cutoff, the product
can be known through drain but too late to issue. Identical counts
of zeros and ones on each coordinate do not determine the product:
swapping the two \(y\) replies between A and B can change the only
legal action.

#### When does limiting feedback to one turnaround cost a receipt?

**For three independent signs and \(t\ge1\) faulty sources, two
atomic orders need exactly**
\[
4t+3+\left\lfloor\frac{2(t-1)}5\right\rfloor
\]
**receipts in the worst case.** Under the [same fixed fault
budget](#which-first-wave-spends-the-fault-budget-best), each of the
\(2t+1\) sources sells each binary sign once. Preset costs \(6t+3\);
sequential costs \(4t+3\). At zero faults all three bills are three.
At four faults they are 27, 20 and 19 respectively. These are receipt
counts; the second order uses the first replies and actuation still
needs its own turn.

**Which order to place.** Put \(p=\lceil t/5\rceil\). Buy \(xy\)
at \(t+p\) sources and \(z\) at the remaining \(t+1-p\). Only when
\(t=5p\), also buy one \(x\) at a \(z\) source. That extra purchase
saves one receipt overall and beats every disjoint split of this
form. For instance at five faults, spend 18 then at most six instead
of 17 then up to eight.

First ignore the extra \(x\). For any \(1\le p\le t\) the split
costs \(3t+1+p\) up front. Let \(v\) count reports outside a most
frequent \(xy\) answer and \(u\) the minority count on \(z\).
Feasibility requires \(v+u\le t\).

- If \(v<p+u\), any other \(xy\) costs at least \(t+p-v+u>t\)
  faults. Buy \(\max(0,t+p-2v)\) further \(z\) at sources agreeing
  on \(xy\): the two \(z\) alternatives together blame the entire
  \(z\) bank and twice the \(v\) dissenters. Clean replies require
  all \(t+p\).
- Otherwise reversing \(z\) costs \(t+1-p-u+v>t\). A viable \(xy\)
  must occur at least \(p+u\) times. Opposite products now differ on
  one axis. For an edge of the two-bit square with viable endpoint
  counts \(a,b\), the remaining budgets are \(a-p-u,b-p-u\).
  Buy the differing sign at \(a+b+1-2(p+u)\) sources agreeing on
  \(z\), taking the maximum per axis. Each fits: at most
  \(t+1-p-2u\) are needed. If both axes need orders the maximizing
  edges meet at a corner of count \(c\le t-p-2u\), since both
  neighbors survive. Summing counts on the two edges counts that
  corner twice, so the total is at most
  \(t+p+c+2-4(p+u)\le 2t-4p+2-6u\).

Thus the split's exact bill is
\(\max(4t+1+2p,5t+3-3p)\). When the second term strictly dominates,
\(t\ge3p\), and counts \(t-p,p,p,0\) at a corner, its two neighbors
and its opposite with unanimous \(z\) require both full edge orders.
A smaller \(xy\) bank of at most \(t\) already loses on clean replies;
buying \(xy\) everywhere still needs every \(z\) on that path.

**Why prepay one sign?** At \(t=5p\) the last order must fall from
\(6p+2\) to \(6p\), not merely save one. Only two-axis orders with
unanimous \(z\) can exceed \(6p\). Include the prepaid source in the
planned \(x\) order whenever it agrees on \(z\), never buying the
stamp twice. This suffices one below the peak. At the peak equality
forces the corner counts just given. Both neighbors have spent all
their faults and predict different \(x\) at the prepaid source.
Discard the contradicted neighbor and its entire edge order. The
other needs at most \(3p+1\). On a split \(z\) reply the prepaid
source may already be blamed: do not count a minority voter as fresh.

**Why no other opening wins.** Sort the three initial bank sizes
as \(t+a\ge t+b\ge t+c\), allowing negative excesses. Against
all-zero truth, return zeros except for the stated flips. Every
single-sign rival requires its own axis order by the
[two-budget test](#which-first-wave-spends-the-fault-budget-best).
If \(b\le0\), clean replies force at least two banks to reach
\(2t+1\) and the third at least \(t+1\), costing at least \(5t+3\).
Otherwise put \(s=a+b\ge2\). We show the worst bill is at least
\[
\max\big(4t+1+s,\;5t+3-s-\lfloor s/2\rfloor\big).
\]

The first term follows by forcing the smallest bank to reach
\(2t+1\). If not already full, flip \(\max(c,0)\) of its replies:
both values fit and together blame precisely that bank. When
\(s>t\) the first term dominates. For \(s\le t\) consider two cases.

1. If \(c\le-b\), flip \(b\) replies on the middle bank. Zero
   blames \(b\) sources, the middle rival \(t\), the smallest
   rival at most \(t+c+b\). The two demands add at least
   \(t+1-b\) and \(t+1-c-2b\) to the opening, giving
   \(5t+2+a-2b\) or more, enough since \(a\ge b\ge1\).
2. Otherwise \(c\ge1-b\). If every pair of banks covers every
   source, each source sold at least two signs, so
   \(s+\lfloor s/2\rfloor\ge s+c\ge t+2\) and the first term
   suffices. Else take a pair missing a source, with excesses
   \(i\ge j\). They share at least \(i+j\ge1\) sources. Flip
   \(i\) on the first, \(\max(j,0)\) on the second, using distinct
   sources and putting **at least** \(i+j\) flips in the overlap.
   For positive \(j\) put all there; otherwise at most \(-j\)
   first-bank flips lie outside the second. Each single rival
   therefore blames at most \(t\), zero at most \(s\). Each axis
   needs at least \(t+1-s\) more receipts. This gives
   \(5t+2+c-s\ge5t+3-s-\lfloor s/2\rfloor\).

For \(t=5k+r\), \(0\le r<5\), take \(s=2k+1\) for \(r=0\)
and \(s=2k+2\) otherwise. Substitution gives the displayed optimum:
decreasing \(s\) by one puts the second term at least that high,
increasing it by one does the same for the first. For \(r=0\) both
neighbors cost one more. Since even \(s=2p\) gives exactly the
symmetric bill, only this residue needs the prepaid order.

The [opening referee](../../../examples/atlas/report_bank/phase_three_tests.rs)
checks the corruptions through six faults up to source permutation.
At four it also minimizes over actual unused masks on each axis and
checks every block reply. Four `000` and three `111` leave one fault
between two opposite worlds: buying two bits at the eighth source
cannot replace separating them across the eighth and ninth. A late
frame can resolve the product through drain but miss actuation.
The [block replay](../../../examples/atlas/report_bank/phase_block_tests.rs)
enumerates vote counts through eleven faults, distinguishing the
prepaid source, checks the resulting masks against opposite-product
pairs, and enumerates literal fixed faults on the five-fault boundary:
`cargo test --locked --offline --features experimental --example atlas phase_purchase`.

##### Can three orders match the sequential receipt bill?

**Three orders match the sequential bill \(4t+3\) for every fault
budget.** The [two-order minimum](#when-does-limiting-feedback-to-one-turnaround-cost-a-receipt)
makes the third necessary exactly when \(t\ge4\). No supplier loses
the right to sell its remaining signs between orders.

Buy \(xy\) at \(t+1\) suppliers. A corner of the \(xy\) square seen
\(n\) times can spend only \(n-1\) more faults; unseen corners are
impossible. Flip signs and swap axes for the calculation so that a
most frequent corner is `00` and its more frequent neighbor is `10`.
In \(xy\) order write the counts
\[
00:a,\qquad 10:b,\qquad 01:e,\qquad 11:d.
\]
Break ties arbitrarily. Thus \(a\ge b\ge e,\ a\ge d\) and the sum
is \(t+1\).

**Spread the middle order.** Among the untouched \(t\) suppliers
buy \(x\) from the first \(X\) and \(z\) from the last \(Z\), where
\[
u=\max(1,d,e),\qquad X=\max(0,b+e-1),\qquad Z=\min(t,a+u-1).
\]
This maximizes the number of distinct suppliers consulted, allowing
overlap if necessary.

Two different corners of counts \(n,m\) cannot both survive
\(n+m-1\) middle suppliers queried on a sign where their predictions
differ. Each such supplier spends a fault in at least one world.
In particular `10` and `01` cannot coexist, by the \(x\) order.
If two worlds disagree on \(z\), they must have **the same** \(xy\):

- For different corners agreeing on \(x\), the possible count sums
  are \(a+e,b+d\). The \(z\) order covers either sum minus one.
- For corners differing on \(x\), the union of the two orders counts.
  It has at least \(a+\max(b,d)-1\) suppliers: this fits in \(t\)
  when the second corner exists, \(Z\) alone covers \(a+d-1\),
  and \(X+Z\) covers \(a+b-1\). The floor \(u\ge1\) matters when
  only `00` and `10` occur.

**Finish only the disputes left.** For each opposite-product pair
buy one more than its combined remaining fault budget on its differing
axis. There is at most one pair per axis. If the two already blamed
sets are \(B,C\), at least \(2t+1-|B|-|C|\) suppliers remain outside
both. None sold that axis yet, or one world would have blamed it.

If both \(z\) values survive only one corner remains, so at most
\(2a-1-Z\) further \(z\) suffice. Including the middle order costs
at most \(X+2a-1\le2t+1\). Otherwise \(z\) is fixed. Without a
neighbor the product is known. With a neighbor, \(b>0\), so
\(X=b+e-1\) and \(Z=a+u-1\). The third order has these upper bounds:

| Surviving neighbor | More \(x\) | More \(y\) |
| --- | ---: | ---: |
| `10` | \(a+b-1-X=a-e\) | \(b+d-1\) |
| `01` | \(\max(0,d+e-1-X)=\max(0,d-b)\) | \(a+e-1\) |

For each edge subtract the middle suppliers that already distinguish
its endpoints. The remaining allowance \(2t+1-X-Z=a+b+2d+e+1-u\)
covers either row since \(u\le d+e+1\) and \(b\ge e\). Adding the
first \(2(t+1)\) receipts proves the bill.

**Why the placement matters.** With both neighbors but no diagonal,
one can also buy \(Z'=a+b-1\) and nest all \(X\) purchases there:
the longer \(z\) order separates every cross-corner \(z\) dispute.
Only one neighbor can remain, so the final order needs at most
\(\max(a-e,a+e-1,a-b)\), within \(2t+1-X-Z'=a+e+1\).
Simply nesting inside the shorter order can fail.

Take counts \(t-2,2,1,0\). At \(t=8\), six unanimous \(z\) alone
leave demands of seven \(x\) and six \(y\), with only eleven receipts
left. Adding \(xy\) at two of those six still fails. Let one of the
two report `10` with the majority \(z=0\), the other `00` with the
only \(z=1\). Truth `000` blames five suppliers; `100` and `001`
each blame eight. Four more \(x\) and four more \(z\) are needed,
but only seven receipts remain. At \(t=10\), omit the two middle
\(y\) purchases and keep the same pattern: the demands are six
each, with eleven left. Moving the two \(x\) purchases to the
untouched end of the bank fixes it at the same price.

The [corner replay](../../../examples/atlas/report_bank/phase_corner_tests.rs)
checks every normalized first histogram through eight faults and
every feasible middle reply, enumerates final deliveries under one
fixed set of faulty domains per world, and minimizes actual axis
orders on the losing branches. Run it with `cargo test --locked --offline --features experimental --example atlas phase_purchase`.

**A simpler four-fault schedule.** At \(t=4\) one can instead spend
19 receipts without buying any \(x\) in the middle. With counts
\(3,1,1,0\), one dissenting \(z\) and honest extra \(x\), this
uses 15 rather than 16 receipts. Start by asking five suppliers for \(xy\), without
ordering any \(z\). Let \(a\) be the largest \(xy\) multiplicity.
If \(a=5\), \(xy\) is known: order nine \(z\) receipts and stop.
Otherwise the middle order buys \(z\) from \(a\) of the other four
suppliers. This leaves up to \(9-a\) receipts for a final order.

When the middle replies agree, reversing \(z\) would cost at least
\((5-a)+a=5\) faults. For two surviving \(xy\) values of opposite
parity with counts \(m,n\), read their differing bit from \(m+n-1\)
suppliers outside the first five. These suppliers have not been
charged in either world. Take the largest requirement per axis.
One axis needs at most four receipts; with two axes, the two
maximizing edges meet at a corner of count \(c\le a\), so the sum
is at most \(c+3\). This fits \(9-a\) for \(a\le3\); at \(a=4\)
there are only two distinct \(xy\) values. The \(3,1,1\) split into
a corner and its two neighbors can require all six remaining receipts.

When the middle replies split, any \(xy\) singleton is ruled out:
it spends four faults on \(xy\) and at least one on \(z\).

- At \(a=4\) only the modal \(xy\) survives. Three more \(z\) reads
  from that modal group exceed the two remaining fault budgets combined.
- At \(a=3\) that group can have either \(z\); a runner-up of count
  two can have only the two-vote \(z\). Read \(z\) from one modal
  \(xy\) supplier and the wholly unused supplier. These separate the
  two values of \(z\) at the modal corner. If the runner-up is an
  adjacent corner, also read the differing \(xy\) bit from the two
  suppliers in the \(z\) majority. If it is the opposite corner,
  its only opposite-parity rival differs on all three axes. Their
  charged sets cover every supplier except the unused one, so that
  supplier's \(z\) read already separates them. Two \(z\) reads
  confined to the modal \(xy\) group cannot substitute for it.
- At \(a=2\) the \(z\) split spends one fault in every surviving
  world. Each surviving \(xy\) value occurred twice, so every world
  has spent all four faults. Buy all three signs at one wholly unused
  supplier; it must answer truthfully regardless of which world holds.

The [three-order replay](../../../examples/atlas/report_bank/phase_three_waves_tests.rs)
checks every feasible prefix against all opposite-product pairs and
uses literal fixed-source reply enumeration on tight and antipodal
branches. With delivery one turn after each order, spending 19
instead of 20 needs the additional order and actuation one turn
later than the two-order deadline. A deciding frame arriving only
through drain does not authorize that actuation.
`cargo test --locked --offline --features experimental --example atlas phase_purchase`.

##### Can one lost supplier right still fit the nineteen-receipt bill?

**Yes, with a different first order.** Keep nine suppliers, three signs
and at most four fixed faulty suppliers. After the second order, at most
one supplier may lose its right to sell any further sign. The dispatcher
learns which one before choosing the third order. Its delivered replies
still count, and loss costs neither world a fault.

For two feasible words of opposite product, let \(B_1,B_2\) be the
suppliers already contradicted by the delivered replies in the two worlds.
The final order must reach at least \(1+(4-|B_1|)+(4-|B_2|)\) distinct
still-authorized suppliers **outside both sets**, on an as-yet unread
coordinate where the words differ. Several such coordinates at one
supplier count once. Below that number, assign each distinguishing
supplier's entire reply to match one world and charge the other, splitting
the charges within their remaining budgets. Suppliers already charged in
one world can match the other at no further cost. This constructs a
common transcript; exceeding the bound for every opposite pair excludes
all such collisions.

In the previous order's antipodal branch, only the wholly unused supplier
is outside both charged sets. Losing that supplier defeats the branch even
if every remaining right is used. There is also an opening constraint:
after two honest orders, a coordinate with at most four receipts still
admits a single flip. Revoke a supplier not yet read on that coordinate.
Even buying all the remaining receipts reaches at most eight suppliers
there, not the nine needed to separate that pair on every suffix.

**Buy all three signs at five suppliers first.** A possible word reported
at \(m\) of them has \(m-1\) faults left. Stop whenever the product is
already settled. With two words of opposite product, read a differing
sign from all four untouched suppliers in the second order, before rights
change. With five words, all are singletons with no faults left: one
untouched supplier can report the full word.

With three words, choose two coordinates that distinguish them; with four
words, choose any two. Buy those two signs at **one** untouched supplier.
A singleton survives only if it matches both signs. With three words of
multiplicities \(3,1,1\), at most one singleton survives, and that reply
charges the mode one fault. With \(2,2,1\), if the singleton survives, both
modes spend their last fault; otherwise the two modes cannot both match.
With four words of multiplicities \(2,1,1,1\), at most two singletons can
share the requested two signs. If two survive, the mode cannot match
those signs as well; it spends its last fault.

Thus with two remaining words of opposite product, their combined
remaining fault budget is at most one. Read a differing sign from up to
two untouched suppliers. If three words remain, all have spent their
fault budgets; two distinguishing signs at one untouched supplier
suffice. Three suppliers were untouched before the loss, so at least
two are still available. The largest bill is \(15+2+2=19\), and the
[sequential lower bound](#which-first-wave-spends-the-fault-budget-best)
still applies because the adversary may leave all rights intact.

The [outage replay](../../../examples/atlas/report_bank/phase_outage_tests.rs)
checks every feasible delivered prefix against every loss mask, then
checks selected collisions against suffixes enumerated from fixed faulty
sets. The prior 19-receipt policy works with intact rights. The
[20-receipt policy](#when-does-limiting-feedback-to-one-turnaround-cost-a-receipt)
settles before the loss but costs another receipt on its worst path.
In either case, a purchased reply arriving during drain is billed but
cannot authorize the scheduled actuation; a revoked right cannot be
purchased at all.

#### How much backup does a pipelined product need?

**One reserved backup can verify a whole source, not just one sign.**
Let \(d\ge1\) independent stationary signs be sold once each by A, B
and C. At most one source can change payloads; source and coordinate
stamps are fixed. C can sell at most \(c\) receipts per run. Issue at
most one per slot; a receipt from slot \(s\) can guide slot
\(s+w+1\). Measure the worst last issue \(T\), then allow \(w\) more
slots to decode, just as for [delayed coordinate reads](../../math/recurrences/repair.md#can-a-pending-reply-redirect-the-last-read).

No policy works for \(c=0\). For \(1\le c\le d\), the minimum \(T\) is
the least of the following candidates:

| Honest-path doubles \(r\) | Last issue |
| --- | --- |
| \(r=0\), available only at \(c=d\) | \(3d\) |
| \(\max(1,d-c)\le r\le d\) | \(\max(3d-r,\,2r+w+1)\) |

For the lower bound, follow honest replies at an opening where every
one-sign flip changes the target. Every sign needs two distinct
sources: otherwise a flipped sign can hide behind its sole reporter.
If \(r\) signs have just two, the rest buy C and cost three apiece.
The latest second issue among the \(r\) doubles is at or after slot
\(2r\), even with idles. Flip that reply. Until it is visible the
orders are unchanged. With no third acquisition of that sign, either
value fits the split by blaming a different source, which need not
change any of its other payloads. So a third issue needs at least
slot \(2r+w+1\).

To attain the bound, issue A and B on the \(r\) pairs first. Buy
triples for the rest, except reserve the final C issue. If the
returned pairs agree, complete the last triple (or send nothing if
\(r=d\)); use majority on triples. If a pair disagrees, order C
there instead. One of A and B is faulty, so C is honest. Use the
**entire** vector from the source matching C, including the sign
whose C was diverted. This uses at most \(\max(1,d-r)\) C issues.
If a payload is not a sign, it cannot outvote two signs or match
an honest C. If C is just a copy of one opening source, the argument
fails: two matching payloads may have only one stamp. If a source
changes two signs, fixing the first split and trusting that source
for the second can give the wrong product.

A preset needs \(3d\) issues and \(c=d\): any fixed two-source sign
admits the same split. With a full wait before one optional second
wave, the optimal genuine two-wave schedule uses \(2d+w+1\) slots:
buy all A/B pairs, then buy one C if needed. Any such policy has a
path with at least \(2d+1\) issues by the lower bound without lag; a
longest path issues the second wave and pays the wait. A policy
allowed to choose preset instead takes the better available bound.
For \(d=3,w=4\), raising \(c\) from one to two moves the issue limit
from nine to eight with the same fault allowance. Both reach the
product after the same four-slot drain; the best genuine two-wave
schedule issues through eleven, while preset needs nine and three
C rights. The [stamped replay](../../../examples/atlas/report_bank/phase_pipeline_tests.rs)
checks actual issues and deliveries, including multiple replacements
from one stamp and the receipt that just meets the cutoff.

```sh
cargo test --locked --offline --features experimental --example atlas phase_purchase
```

#### How many receipts can the product decision make public?

**Four with binary replacements, only three if a bad source can send
a non-sign.** Keep the three-sign pipeline above with lag four, two C
rights and one opening pair. Each slot and source/sign stamp is public,
as is the exact product. Before starting, mark which stamps also expose
their payload. Maximize the **minimum** number exposed on any run,
requiring at least two distinct possible openings after each public
observation. Count openings, not possible fault assignments. It suffices
to check completed histories: each prefix has a completion, which can
only narrow its support. This is not a bound on posterior probabilities.

Publishing **all** native readings fails even on an honest run. For
any exact product policy tolerating \(t\) bad sources, each sign then
needs at least \(t+1\) distinct reporters. Otherwise flip that sign and
have its reporters reproduce the old stream: the controller makes all
the same choices and gets the product wrong. Thus no different opening
can explain the fully published honest history. Conversely, hide all
payloads and route only by equality within each sign. Flipping any even
set of signs in both the opening and all their binary replies preserves
the product, every comparison and the bad source set. Leave non-signs
alone. This gives exactly \(2^{d-1}\) openings for \(d\) signs.

**The itinerary is a reading.** Buy `xA xB yA yB yC zA zB`, then `xC`
on disagreement of the first pair, `zC` otherwise. Issue eight arrives
at twelve. Publish just the three \(y\) replies: flipping \(x,z\) together
always works. But if slots six and seven reverse order when `xA` is one,
the same purchases at the same cost can disclose everything. `xA` is
ready by five. On a clean `zC` path its value is now public and the
route proves agreement with `xB`, so it is true. The \(y\) majority and
product fix the rest.

With the original order and binary replies, publish `xA xB yA zA`.
Always posit A faulty, use `xB` for \(x\), and take either compatible
pair \(y,z\). This reproduces the route as well as the four payloads.
Also publish `xC` and the clean histories still pass, but a split with
`xA = xC` identifies B as faulty. Now all A readings are true.

For the upper bound follow an honest `zC` path. Any second opening
flips two signs. All their published replies must come from at most
one common source. If either \(x\) reply is exposed, the route certifies
its value, so only \(y,z\) can flip. At most four replies are public;
at equality both \(x\) replies and one each of \(y,z\) are public,
the latter from a common source D. Allow non-signs and invalidate an
\(x\) reply from A or B other than D. This identifies the fault and
redirects C to \(x\). If D is A or B, both its other signs are now
known. If D is C, `zC` disappears; keeping four publications requires
`xC`, which with `yC` again fixes two true signs. Parity fixes the third.
If neither \(x\) reply is public, four or more require a full triple
and one singleton among \(y,z\). Flip one triple reply from a source
other than the singleton's. Even a binary split identifies the fault
while preserving the route, so the singleton and the triple majority
are true. Again the product leaves one opening.

**Preset comparison.** Buy each sign from the same \(2t+1\) sources,
with binary replacements at up to \(t\) sources. For two signs exactly
\(2t+2\) payloads must stay private: on a clean path both signs must
be flippable together, so their public sources have union of size at
most \(t\). Publishing both at the same \(t\) sources works: blame them all.

For three signs the minimum private count is \(3t+2\). Expose all three
at \(t\) sources and one sign at one more. Blame the first \(t\), fix
the extra sign and either compatible pair still works. Suppose instead
at least \(3t+2\) are public. A clean run needs a flippable pair \(x,y\)
with public source union \(U\) of size at most \(t\). Write \(Z\) for
the \(2t+1-\delta\) public sources of \(z\). Each of \(x,y\) has at
least \(\delta+1\) public sources, so \(\delta<t\). Flip just \(z\)
at \(t\) sources \(E\subset Z\), leaving some \(u\in U\) outside \(E\)
and including every other member of \(U\cap Z\). This is possible since
\(|Z|>t\). Changing only \(x,y\) now needs all of \(E\) and \(u\).
Changing \(z\) and either other sign needs the \(t+1-\delta\) sources
in \(Z\setminus E\) plus at least \(\delta\) more: only \(u\) can overlap.
Neither alternative fits.

The [public-history replay](../../../examples/atlas/report_bank/phase_visibility_tests.rs)
tries every mask and one-source payload tape, using one representative
non-sign since only one source can emit it. It keeps command times even
when the payload is private. Run
`cargo test --locked --offline --features experimental --example atlas phase_purchase_public`.

#### How late can a publication flag bind?

**Four guaranteed public payloads need two slots of deferral.**
Keep the same eight commands, lag four, exact product, and one
source allowed non-signs. For an issue at slot \(s\), bind its
public/private flag at or before \(s+k\), using only earlier slots.
Flags are visible even when they say private. The payload, if exposed,
still arrives at \(s+4\). The upper bound of four on the honest route
holds even if flags are chosen adaptively: ignoring the information in
the flags cannot reduce the observer's candidate set.

**Two slots suffice using public inputs only.** Always expose `xA`
and `xB`. `xA` arrives at five, just before the slot-six decision
for `yB`. If `xA` is a sign, also expose `yB,zB`; otherwise expose
`zA,xC` and no \(y\) replies. In the first case the observer can
posit B faulty, \(x=\texttt{xA}\), and either pair \(y,z\) compatible
with the product. In the second case A is faulty, the route buys
`xC`, and the observer uses `xB` for \(x\) and either compatible pair.
In both cases the hypothesized source can reproduce the published
payloads and the equality test routing the last order. All flags
depend only on the public `xA` and the actual issued stamps, so both
openings reproduce their times as well.

**One slot fails even with private inputs.** Fix a clean run. We can
ignore the flags as evidence when ruling out masks on another run;
if its released payloads, itinerary and product already give a
singleton, adding flag evidence cannot help. A change that has not
arrived before binding cannot change the choice, even with a fixed
private coin tape. There are three cases:

- **Both \(x\) replies exposed.** Four on the clean route requires
  `yD,zD` from a common D. The `yA,yB` flags bind before either
  \(x\) delivery, and `yC` binds at six without `xB`. Invalidate
  `xB` if D is A or C, and `xA` if D is B. The exposed `yD` is
  still committed. The non-sign identifies the bad source, the
  remaining exposed \(x\) and `yD` are true, and the product fixes
  \(z\). Routing to `xC` cannot help. Just one \(x\) reply on
  the clean route cannot reach four: the route certifies \(x\),
  so at most one reply from each of \(y,z\) may be exposed, from
  the same source.
- **No \(x\), full \(z\) triple.** Four requires one exposed
  \(y\) reply. Flip a \(z\) reply from a different source than
  that singleton. All flags bind before any \(z\) delivery, so the
  triple identifies the bad source and both \(y,z\) become known.
- **No \(x\), full \(y\) triple.** All \(y\) flags bind before any
  \(y\) delivery, and the `zA,zB` flags bind before `yB`. If either
  `zA` or `zB` is exposed on the clean run, flip `yC`; the
  exposed \(z\) reply stays exposed and is true. Otherwise flip
  `yB`. It is still too late to expose `zA` or `zB`, so four
  requires `zC`, which is true. In either case the triple's
  majority gives \(y\) and parity gives \(x\).

These cases exhaust clean masks with four releases and two openings.
Earlier binding only removes information. The
[causal replay](../../../examples/atlas/report_bank/phase_publication_tests.rs)
checks all small source tapes, groups public prefixes by issue slots,
flags and delivered values, and independently finds a fault defeating
every eligible clean mask at one slot. It also shows why access to
a private reply is not innocuous: an off flag for `zA` alone can
reveal a privately held `xA` on the agreement route.
Run `cargo test --locked --offline --features experimental --example atlas phase_purchase_public`.

#### When does a carried sign buy a fifth public receipt?

**Three slots suffice, and two do not, when a public certificate
links the old \(x\) to the current epoch.** Require four publications
on agreement and five on a split, with at least two possible current
openings after every public prefix. Both other signs can change
independently; the eight orders and four-slot delivery lag do not
change. Expose `xA`, `xB`, and `xC` if bought. Expose both \(y,z\)
from A if `xA` disagrees with the certified \(x\) (including a
non-sign), and from B otherwise. The first relevant flag is for
`yA`, issued at three. With three slots of deferral it binds at six,
after `xA` arrives at five.

On a split, the selected source must be faulty. On agreement,
B need not be faulty, but the observer can posit that it is:
`xA,xB` still agree and B can reproduce either released payload.
In both cases flipping \(y,z\) together preserves the product,
orders, and every public flag and payload. Conversely once \(x\)
is known, two openings with the same product must differ in both
\(y,z\). On a split the culprit is forced by the three \(x\) replies
if exposed, or by either of the two early \(x\) replies and the
known \(x\). Five publications must include an early \(x\) reply:
without any early \(x\) reply at least four \(y,z\) receipts would
need to come from the alternative world's single faulty source.
Thus five requires all three \(x\) replies and just the culprit's
two other replies. Opposite culprits and the same certified \(x\)
require opposite `yA` flags, but with two slots that flag binds
before either \(x\) delivery. The four-on-every-route rule above
still works as a rival; it does not buy the fifth.

**A public fault identity can bind flags at issue**, if it still
identifies the only source allowed to misreport in the new epoch.
Publish the same \(x\) replies plus \(y,z\) from that source, even
on agreement (the agreement route buys both for C as well).
Flipping \(y,z\) preserves the whole transcript with this fixed
identity. Merely carrying a past diagnosis is insufficient:
if the fault moves from A to B and B flips `xB`, releasing A's
\(y,z\) and all three \(x\) replies identifies the opening.

**Without either guarantee, even four slots cannot buy the fifth
on every split.** Compare two runs with `xA=1,xB=0`, identical
\(y,z\), and opposite true \(x\): A is faulty when \(x=0\), B
when \(x=1\). All flags bind before `xC` arrives at twelve, so the
runs share a mask even if private deliveries inform flags and
flags may bind earlier. If the shared mask publishes `xC`, then
\(x\) is known. Five requires all \(x\) replies plus the culprit's
\(y,z\), which cannot be the same choice on both runs. If `xC`
is withheld, at least one early \(x\) reply must be public (all
five \(y,z\) replies would identify both signs). With three or
more \(y,z\) payloads, an alternative must change \(x\), thereby
swapping the culprit and flipping exactly one of \(y,z\).
At least one of the two axes has multiple exposed replies, so
both alternatives must flip the other axis. A reply on that axis
would have to come from opposite culprits on the two runs. Thus
the only shared mask has `xA,xB` and the whole \(y\) triple,
with \(z\) entirely private.

On the B-fault run replace `yB` with a non-sign. Its flag binds
at eight before that delivery can be used, and the earlier `yA`
and \(x\) flags are also unchanged. The observer now identifies
B and obtains true \(x,y\) from A; the product gives \(z\). This
rules out the last shared mask even ignoring other flag evidence.
A retired certificate whose old value happens to match the new \(x\)
in one run gives no right to exclude the other. The
[replay](../../../examples/atlas/report_bank/phase_carry_tests.rs)
checks every small source tape, including the reset and the non-sign,
with actual issue times, flag deadlines and the drain:
`cargo test --locked --offline --features experimental --example atlas phase_purchase_publication`.

#### When does adaptive reading lower the worst fee?

**For \(n\ge1\) independently varying cells, unit-fee singleton
receipts and \(t\) arbitrary replacements, the sharp worst fees are
\((2t+1)n\) fixed and \((t+1)n+t\) adaptive.** Each cell admits at
least two distinct values and has at least \(2t+1\) independently
acquired copies available. There must be time to choose the next
receipt after the previous one arrives. The requested answer is the
exact total on the same frozen cells.

A fixed bank needs \(2t+1\) copies of each cell: changing that cell
alone changes the answer, and at most \(2t\) differing positions
can be split between two explanations. Majority on each cell suffices.
An adaptive buyer finishes one cell at a time. With \(u\) faults still
possible, stop when a value occurs \(u+1\) times. It must be true; the
\(b\) disagreeing values are now verified replacements. That cell
cost \(u+1+b\) reads and the next budget is \(u-b\). Summing gives at
most \((t+1)n+t\). For one cell and one fault, two agreeing replies
cost two, disagreement costs three, and the worst fee ties prebuying.

For the adaptive lower bound, follow any clean transcript. Each cell
needs at least \(t+1\) reads there, since another value at that cell
alone could otherwise explain the same transcript with at most \(t\)
replacements. At the last cell to reach that milestone, the buyer
has already used at least \((t+1)n-1\) reads. Before the milestone
reply, this cell has shown its opening value \(t\) times. Give an
alternate value for its next \(t\) replies, leaving all other cells
unchanged. Through those replies both openings remain possible,
with at most \(t\) replacements on either. The buyer needs at least
one more read of that cell. This gives \((t+1)n+t\), even if it
interleaves other cells.

**A correlated support can make the gap wider.** Let the only cell
words be \((0,0,0),(0,1,0),(2,0,0),(2,0,1)\) with one replacement.
Each of the three cells is the sole difference of some target-changing
pair, so fixed still needs nine singleton acquisitions. Adaptively
read the first cell twice. On agreement, use up to three reads of the
only other unresolved cell. On disagreement the replacement is spent:
a third first-cell reply resolves the branch and one more read
resolves its total. Five is sharp: restrict corruption to flipping a
binary receipt, using the two values of that receipt's alphabet.
A tree of depth four, padded after any early stop, must have a distinct
leaf for each truth and its five transcripts (clean or one flip).
That needs 20 binary leaves, but four reads allow only 16.

For the [bounded replay](../../../examples/atlas/report_adaptive.rs),
enumerate literal cell sums and every admitted faulty receipt word.
All values outside one receipt's honest alphabet are equivalent:
each is a replacement in every compatible truth. For a fixed bank,
check each subset against those words. For an adaptive bank, minimize
the next fee plus the worst continuation among possible delivered
replies, stopping only when all surviving truths give the same total.
The asymmetric-fee signed-overlap fixture also prices a failed late
fetch. With only one batch before cutoff, the buyer must commit all
receipt identities before seeing a value, eliminating the contingent
saving without changing the available bank. These checks do not price
shared-source failures or prove optimality on arbitrary interval menus.
Run `cargo test --locked --offline --features experimental --example atlas report_adaptive -- --nocapture`.

#### When do tight interval bounds certify a compatible total?

**Contiguous integer cell ranges and exact interval sums admit tight
bounds from shortest paths.** Let $P_i$ be the sum before boundary $i$.
A cell range puts upper and lower bounds on $P_{i+1}-P_i$; an exact
interval total sets both bounds to its reported value. Write each bound
$P_b-P_a\le u$ as an edge $a\to b$ of weight $u$. A negative cycle
rules out every assignment. Otherwise the tight bounds on the sum
from $a$ to $b$ are $-d(b,a)$ and $d(a,b)$: the shortest-distance
potentials from $b$ and $a$, respectively, attain them and are integral.
The finite cell bounds connect both ways, so these distances are finite.

For four binary cells, totals of one on $[0,2)$, $[1,3)$ and $[2,4)$
force the total to two but leave the first cell undecided. Changing just
the middle total from zero to one when both outer totals are zero is
inconsistent. The [replay](../../../examples/atlas/report_compatibility.rs)
compares all three-report tuples and query intervals against all 16
cell assignments.

This argument needs contiguous support, not just bounds. For cells in
$\{0,2\}$ and $\{0,1\}$ the total determines both cells: its high and
low bits are their respective choices. One read still needs four
distinguishable words. Relaxing the first cell to $[0,2]$ invents a
second fit for total one.

Rectangles can instead require a lattice-image test. Put unknowns
$a,b,c$ at $(0,0),(1,2),(2,1)$ of a zero-filled $3\times3$ grid. Three
rectangles spanning the pairs give $(a+b,b+c,c+a)$. Every real triple
has a unique preimage, but the reports must sum to an even number for
an integer preimage: each cell is half the difference between the sum
of its two incident reports and the third. The replay uses `IntegerImage`
to reject $(1,1,1)$ although it fits three halves. Over an even wrapping
modulus, adding half the modulus to each cell leaves every report
unchanged; that collision is not a source fault. Neither arithmetic
check can tell whether separately acquired reports share an epoch.
Run `cargo test --locked --offline --features experimental --example atlas report_compatibility`.

#### Which cube sums keep small report errors small?

**One corner value and a tree of edge sums recover a binary $d$-cube
with worst-cell error $d+1$ for unit report errors.** The same $2^d$
reports in an anchored box bank can amplify those errors by $2^d$.
Here each delivered sum may have its own bounded additive error. No
distribution, cancellation in expectation, or independence of physical
noise sources is assumed.

Index vertices by their sets of one-bits. The anchored bank takes
$y_S=\sum_{v\subseteq S}x_v$, the tensor product of the one-axis
map $(x_0,x_1)\mapsto(x_0,x_0+x_1)$. Subtract along each axis to invert
it. The inverse at $v$ has $2^{|v|}$ entries with signs
$(-1)^{|v|-|S|}$. For the tree, read $r_0=x_0$ and
$r_v=x_v+x_{p(v)}$, where $p(v)$ clears one set bit. Read back
$x_v=r_v-x_{p(v)}$ in increasing vertex order. Its inverse row
alternates signs on $|v|+1$ reports along the path to the root.
Both inverses use subtraction without division, so they recover every
integer or wrapping word exactly in the absence of error.

Adding $(-1)^{|S|}$ to each anchored report and $(-1)^{|v|}$ to each
tree report attains both row bounds everywhere. Take the all-ones cell
for the worst case. The banks tie at $d=1$. Any tree of cube edges from
zero to all ones must have at least $d$ edges, since each changes only
one bit. Direct cell reads give gain one when every singleton is allowed.
The anchored bank requires all its specified boxes and touches $3^d$
cells counted with multiplicity; the tree requires just the corner and
chosen edges and touches $2^{d+1}-1$; direct reads touch $2^d$. These
counts are not prices or latency bounds.

If only the zero-corner singleton is allowed, **even extra box reports
cannot improve $d+1$**. Set $\delta_v=(-1)^{|v|}(1+|v|)$. On the
allowed singleton the sum is $1$; on every edge it is $\pm1$; on
boxes with at least two free axes the alternating sum of this affine
weight is zero. Both $\delta$ and $-\delta$ can produce an all-zero
received bank with unit report errors, even with exact larger boxes.
They differ by $2(d+1)$ at all ones. If no singleton is allowed, the
simpler field $(-1)^{|v|}$ is invisible to every nonsingleton box even
without error.

Unlike the [three rectangle-pair sums](#when-do-tight-interval-bounds-certify-a-compatible-total),
both complete banks fit every integer report word and recover every
wrapping word. That exact invertibility does not predict their error gains.

The [direct-sum replay](../../../examples/atlas/cube_reports.rs) scans
cell membership independently of the inverse, checks all monotone parent
banks through dimension three on basis vectors, and tests signed and
wrapping cases through dimension five. Run
`cargo test --locked --offline --features experimental --example atlas cube_reports`.
[AlphaEvolve](https://arxiv.org/abs/2506.13131) §3.1 provides a comparison:
it searches for matrix multiplication decompositions and rounds candidate
coefficients to integers or half-integers to test exactness, rather than
accepting small numerical reconstruction error. The cube replay uses no
model; the finite enumeration checks the implementations and the inverse
and two-field arguments establish the general bounds.

### Move, divide, or observe

A factor $m$ can move a quantity, $x\mapsto mx$, or specify odds for dividing a fixed budget. With odds 2:1, twelve hours split into eight and four; doubling both amounts preserves odds but doubles the budget. [Scale and undo](../../proofs/ratio.md) compose moves in log coordinates; [split](../../proofs/split.md#proof) normalizes positive odds. Demand, grant and actual spend remain different inputs.

Quartering the charge label, using the quarter charge in the cubic, taking $m^{1/4}$, and reading a centered share are four different operations. Only $m^{1/4}$ preserves the four-step endpoint of the original factor.

#### Where did the two halves come from?

The [two-power identities](arithmetic.md#how-many-ways-can-two-powers-make-one) write the larger and smaller shares as $(\phi^{-1},\phi^{-2})$ or $(\rho^{-2},\rho^{-3})$. For general positive odds the centered share is half the [signed margin](../../proofs/split.md#proof). In split-complex coordinates with $j^2=1$, $x+jy$ has components $x+y,x-y$ in the idempotents $(1\pm j)/2$. For $x>|y|$, normalizing gives centered share $y/(2x)$; conjugation swaps the components and multiplying multiplies their odds. Normalization loses scale. At $x=0$ the sum vanishes; at $|x|=|y|$ a component is zero, so the positive finite-odds inverse does not apply.

#### Reading and composing a centered split

`cargo run --locked --offline --release --example quantity_return -- --centered` compares [the same legal endpoints](../../../examples/quantity_return/centered.rs) in left-anchored, half-centered and full-centered charts. Centered charts pick the nearer center on a tie, then the left site; doubling both distances never changes the result. The kernel rounds the **represented** cut to even on a tie.

The [ordered golden and plastic triples](../recursive/oriented-shells.md#keep-the-labels-fixed) share a $2^{20}$ weight grid across arms; the first two weights are rounded and the last is the remainder. Over $N=0,\ldots,4096$ those triples and thirds have no interior ties at nonzero budgets, and all three conventions commute with reversal. The difference of two endpoint errors can exceed half a slot even though each cut is nearest.

At $N=2$ and weights $(1,2,1)$, even ties return $(0,2,0)$ and centered ties $(1,0,1)$: both are symmetric. Equal halves at odd $N$ cannot be symmetric under any deterministic placement of the odd slot. Away from the center, nearer-center ties commute with reversal; parity can flip under reversal at odd $N$.

Actual charge $q=1/2$ returns 3,515 of the counts 1–4,096 after nearest-even forward and reciprocal legs; relabeling $q=2$ as $1/2$ leaves its 2,531 returns unchanged. The command checks both legs against the cubic at half-integer boundaries. The other real roots change at $4q^3=27$; the positive branch stays simple.

**Compose the split itself.** Write $u=(a-b)/2=(m-1)/(2(m+1))$. Reciprocation swaps $a$ and $b$, giving exactly $-u$. For two positive factors, multiplying their odds gives

$$u\star v=\frac{u+v}{1+4uv}.$$

For $|u|,|v|<1/2$, $1\pm2(u\star v)=(1\pm2u)(1\pm2v)/(1+4uv)>0$. So finite positive odds compose inside the interval. A binary64 endpoint may already be saturated: retain log odds if undo matters.

The centered replay exposes two different losses: at display spacing $1/16$, both orientations at charges $-1/4,0,+1/4$ show zero; at two slots the largest indistinguishable group among 153 splits is 35 under even ties and 45 under centered ties. The display reads a setting, not the grant or its [next-request service bill](#does-a-centered-tie-buy-anything-on-the-next-request).

#### Does a centered tie buy anything on the next request?

`cargo run --locked --offline --release --example quantity_return -- --future` starts empty, hires two middle workers and serves two jobs. Then keep the even cut, move to the centered cut, or release. Only a worker in the requested lane can serve; jobs expire that tick, transfer is instant, and all arms finish empty. Charge 1 per worker-tick, start, move or stop, and 4 per miss. Each cut evaluates two endpoints once. These are prices, not measured time or energy.

| Next requests on the 1:2:1 split | End-even: served / bill | Center: served / bill | Release: served / bill |
|---|---:|---:|---:|
| Two outside | 2 / 16 | 4 / 10 | 2 / 14 |
| Two middle | 4 / 8 | 2 / 18 | 2 / 14 |
| Outside then middle | 4 / 18 | 4 / 20 | 2 / 22 |
| Two quiet ticks | 2 / 10 | 2 / 12 | 2 / 6 |

Totals include the two common jobs. At one busy future tick, center minus even costs $10-16p$ for outside probability $p$; center wins only for $p>5/8$ (or $(10+h)/16$ with extra cost $h$). Golden and plastic controls give both rules $(1,1,0)$, four jobs and bill 19. No forecast or transfer delay was measured.

Swapping the two busy ticks leaves the bill and final state but changes when service occurs. For 153 three-lane weights summing to 16, capacity zero merges every request; capacity two gives six outputs under either rule but 2,078 versus 2,460 colliding pairs. All 153 requests are distinct at capacity 16. Identification counts alone do not rank service bills.

### Track a conserved quantity through a tree

Multiply shares along an address; sum over its descendants to recover its mass. Regrouping changes local decisions: with equal forks, A gets $1/2$ in `A|(B,C)` and $1/4$ in `(A,B)|C`. Dependency edges, address order and budget ownership are not interchangeable. In a multi-parent graph, summing work items over paths can count one item twice; the host must name the conserved object.

#### Regroup a frozen integer budget without moving its leaves

One pixel, three ordered widths in the ratio **2:1:2**. Round in the root frame: cumulative target boundaries $2/5$ and $3/5$ become 0 and 1. **B gets the pixel.** Instead round separately at each fork: `(A,B),C` gives the pixel to the pair and then to A; `A,(B,C)` gives it to the pair and then to C. No half ties, changed weights or floating-point error. Three leaves and one unit suffice; two ordered leaves have no alternative binary grouping.

Store root endpoints $e_i=\operatorname{roundEven}(Bs_i)$ from the ordered cumulative shares. Splitting $[e_i,e_j)$ at $e_k$ telescopes, so regrouping contiguous leaves keeps both capacity and addresses. Endpoint errors give a one-unit interval error bound relative to the **supplied** cuts. Reuse [`Weights::ends`](../../../src/split.rs) with [`Partition`](../../../src/partition.rs); a noncontiguous group needs a union of ranges.

This is not an online grant: increasing the pixel budget above from one to two takes the middle leaf from one to zero. To count binary groupings that agree, recurse over the first split with the locally rounded child budgets, multiply the compatible child counts and sum; at a leaf require the root-frame allocation. At budget 17, weights $(2,1,2,4,1,4,2,1)$ give all $C_7=429$ groupings, not a workload frequency.

#### Can a live word carry its own address?

**One extra bit can serve the whole collection.** Keep ordered ends and each mark's leaf ID. All marks follow the same binary grouping of at least two leaves, with nonempty children and an actual grant using the [relative cut](checkpoints.md#can-this-checkpoint-outlast-its-promise) at each fork. With $D=2^{64}$, a mark originally at $s+x$ in a leaf of width $w$ finishes at $x$ or $D-w+x$: each fork translates its children to opposite word ends, canceling earlier origins. If $w\le D/2$ the high bit gives the end. Subtract its origin and [rank the offset](../../proofs/partition.md#address-bijection-locate-rank) at the original leaf. `CreditRange::rebase` translates between equal widths; it cannot recover payment history.

Only one leaf can be wider than half. Its end is known if it is outer; otherwise both ends are possible exactly when all its live words lie in $[D-w,w)$. Group earlier and later leaves as L and R: `L|(M,R)` and `(L,M)|R` change only M's end. With widths $1,D/2+1,1$, live marks $D/2-1,D/2$ tie even if both outer marks are known. A cut after M's first word distinguishes their different opening offsets; one bit naming M's end resolves both. Moving the lower mark down one word rules out the top.

If the writer still knows the ends, plain offsets suffice to retain opening ranks alone. Preserving both live words and opening offsets for $m$ labeled marks in an interior leaf gives $2w^m$ possibilities with repeats; one wide mark needs more than a word. Pair it with a mark in any second leaf of width $v\le w$, $v+w\le D$. Encode offsets $x,y$ and the two end bits in binary order as

$$ (x,y),\quad (w+y,x),\quad (v+x,w+y),\quad (y,v+x). $$

The four rectangles tile the square of side $w+v$ except $[v,w)^2$. Locate the rectangle, subtract its origin and undo the swap. The decoded wide end serves every other mark in that leaf. This packs a message, not a ledger update.

[Replay](../../../tests/credit/exchange.rs) with
`cargo test --locked --offline --no-default-features --features experimental-grants --test credit_handbook exchange::`.
The nested case starts with $37^{12}$ positions and regroups a
$16:12:9$ row at each level, checking rank and the next payment at each join.

#### Who can own this unit if the weights are uncertain?

One pixel with independent weights in $[1,2],[0,0],[1,2]$ can go to either outer cell, never the middle. Two separate bounds on the middle endpoints would invent a pixel between two copies of the **same** moving edge.

For total $N>0$, rank $0\le r<N$, and before/at/after weights $A,B,C$, compare both real boundaries to $r+1/2$ under nearest-even rounding. Exclude all-zero weights. With $t=2r+1$, $s=2N-t$ and $D=sA-tC$, the cell owns $r$ precisely when

| Parity of $r$ | Admissible $D$ |
| --- | --- |
| Even | $-sB < D \le tB$ |
| Odd | $-sB \le D < tB$ |

Use the upper endpoint of $B$: it widens the band, and a zero upper endpoint precludes ownership. For independently variable continuous weights the attainable $D$ fill $[sA_{\min}-tC_{\max},sA_{\max}-tC_{\min}]$. Intersect this interval with the band; the owning cell is definite only if it is the sole possibility. Coupling the outer weights in the example instead forces ownership by the last cell. This is exact normalization, not interval arithmetic for binary64 `Weights::ends`; the latter rounds the represented boundary.

#### Index the *possible* owners, not a nominal partition

For repeated queries with unchanged bounds, put $b=B_{\max}>0$ and let $R$ round to nearest, ties to even. Store the smallest start and largest exclusive end:

$$L_i=R\!\left(N\frac{A_{\min}}{A_{\min}+b+C_{\max}}\right),\qquad
U_i=R\!\left(N\frac{A_{\max}+b}{A_{\max}+b+C_{\min}}\right).$$

Cell $i$ is possible iff $L_i\le r<U_i$. The two extrema need not occur together: fixing $B=b$, the inequalities say exactly that the closed attainable interval of $D$ reaches both sides of the parity-dependent band. Continuity gives a feasible realization. Drop zero weights and empty intervals first.

The surviving starts and stops are each nondecreasing, so two upper bounds give `ids[upper_bound(stops,r) : upper_bound(starts,r)]`, where `upper_bound` finds the first entry greater than $r$. This costs $O(n)$ setup and up to three integers per cell; report $k$ owners in $O(\log n+k)$. A one-off query can scan; changing budget, bounds or order invalidates the index.

For one pixel and $A\in[1,4], B=1/10,C=2$, both boundaries lie below $1/2$ at $A=1$ and above it at $A=4$. At $A=2$ they are $20/41$ and $21/41$: corner enumeration misses the middle owner. See [probability boxes](https://arxiv.org/abs/0808.2747) and [interval stabbing](https://courses.csail.mit.edu/6.851/spring10/scribe/lec04b.pdf); the result here is feasibility, not probability.

<a id="maps"></a>
## Which extension earns its place?

Match the operation to what must survive. Log movement needs a positive factor; allocation also needs a budget and order; neither supplies labels, a shape or a sensor. A [tree count](arithmetic.md#what-the-two-measurements-remember) can retain depth and forget order. A [camera](cameras.md#camera-model) adds a physical projection and readout; algebraic invertibility alone does not survive finite resolution. A [worker decision](hosts.md) further needs outcomes, calibrated costs and authority. Those extra inputs are not consequences of the split.

<a id="pisot"></a>
## Genuine boundaries for golden and plastic

A Pisot number is a real algebraic integer greater than one whose other conjugates lie strictly inside the unit disk. The least is plastic ([Siegel, 1944](https://doi.org/10.1215/S0012-7094-44-01152-X)); the least limit of **distinct** Pisot numbers is golden ([Dufresnoy and Pisot, 1953, pp. 107, 117–133](https://www.numdam.org/articles/10.24033/asens.1008/)). The [plastic star ladder](../../math/ladder/star.md#balance-the-dual-pair-rotation-unity-salem) approaches plastic from below with Salem rungs, which have conjugates *on* the circle. This is not Pisot accumulation. Among [real quadratic units](../recursive/six/parts.md) the minimum above one is instead golden.

### What actually repeats below golden?

Let $P'$ denote the limits of sequences of **distinct** members of $P$, and $S$ the Salem set. [Salem (1944)](https://doi.org/10.1215/S0012-7094-44-01111-7) proved $P$ is closed; his [1945 construction, §6](https://doi.org/10.1215/S0012-7094-45-01213-0) gives $P\subseteq S'$, not the reverse inclusion. [Dufresnoy and Pisot (1955), pp. 70 and 91–92](https://www.numdam.org/item/ASENS_1955_3_72_1_69_0/) classify all the Pisot numbers below golden and identify golden as isolated in $P'$. [Grandet-Hugot (1965)](https://www.numdam.org/item/ASENS_1965_3_82_1_1_0/) gives $\min P''=2$; [Amara (1966), p. 230](https://www.numdam.org/item/ASENS_1966_3_83_3_215_0/) recovers that minimum by describing the first-derived set below 2. Plastic is an isolated Pisot number but a Salem limit; golden is the first Pisot limit but not a limit of Pisot limits.

Put $Q=x^2-x-1$. Siegel's lower ladders are $A_n=x^nQ+(x^2-1)$ and $B_n=x^nQ+1$; reverse just the sign of the tail for the corresponding upper ladders. Indices start at $n=1$. The lower $B_1=(x-1)^2(x+1)$ has no growing root; $A_1$ and the noncyclotomic part of $B_2$ both give plastic. $B_3=(x^2-1)(x^3-x^2-1)$ gives supergolden, which is also the [limit of the one-arm star $T_{2,4,k}$](../phase/salem/ladders.md#which-law-does-a-marked-end-repeat).

**Root certificate.** On the unit circle $|Q(e^{it})|^2=1+4\sin^2t$, so each tail $H\in\{x^2-1,1\}$ satisfies $|H|\le |Q|$. Apply Rouché to $x^nQ\pm uH$ for $0\le u<1$ and take $u\uparrow1$: at most one root lies strictly outside the disk. Equality on the circle is possible only at $\pm1$ for the constant tail; discard these factors exactly. A sign change above 1 then gives the unique exterior root $r_n$, except for lower $B_1$. The remaining polynomial is a monic integer unit with one exterior root and all others strictly inside. It is irreducible: any other monic factor would have a nonzero integer constant with modulus below 1.

At $r_n$, the next raw polynomial evaluates to $\pm(1-r_n)H(r_n)$. Thus the lower rungs increase and the upper rungs decrease, and none equals $\phi$. Writing $Q=(x-\phi)(x+\phi-1)$ gives the same limit from either side:
$$r_n-\phi=\frac{\mp H(r_n)}{r_n^n(r_n+\phi-1)}.$$
The gap tends to zero exponentially; in particular $\phi^n(r_n-\phi)\to\mp H(\phi)/\sqrt5$. This is convergence of one rate, not convergence of the full state or law.

| Rank in $P$ | Rate (rounded) | Lower golden ladder membership |
| ---: | ---: | --- |
| 1 | 1.324718 | $A_1$, $B_2$ (plastic) |
| 2 | 1.380278 | $A_2$ |
| 3 | 1.443269 | $A_3$ |
| 4 | 1.465571 | $B_3$ (supergolden) |
| 5 | 1.501595 | $A_4$ |
| 6 | 1.534158 | $B_4$ |
| 7 | 1.545216 | $A_5$ |
| 8 | 1.561752 | Neither: $x^3(x^3-2x^2+x-1)+(x-1)(x^2+1)$ |
| 9 | 1.570147 | $B_5$ |
| 10 | 1.573679 | $A_6$ |

The [Rust certificate](../../../examples/pump_entry/pisot_ladders.rs) checks the root-count and order conditions through $n=40$, and uses exact polynomial division for membership. Both lower eighth rungs exceed $8/5$, which is above all ten listed numbers and excludes later matches. Supersilver is on neither golden ladder: it exceeds 2, and both upper ladders are below 2 from $n=2$ on; neither first rung is supersilver. It instead has [its own Salem ladder](../phase/salem/ladders.md#which-ladder-can-reach-supersilver). Silver $1+\sqrt2$ exceeds $9/4$, above all four golden ladders as defined here. Run `cargo test --locked --offline --features experimental --example pump_entry golden_pisot_ladders`.

**For a mixed-rank beam:** use these ladders as a bounded generator of candidate laws, indexed by degree and exact coefficients, not a rule that snaps to the closest growth rate. Near an accumulation point a noisy or short record can admit several distinct laws. Require a recurrence residual and an independent held-out prediction; report ambiguity or no match when the data warrant it. A star, a Pisot recurrence and an observed beam can share a growth rate without sharing an operator. Golden is the first accumulation point in one particular set, not a universal generator.

These are number-theoretic minima, not [typical frequencies or decision cutoffs](arithmetic.md#the-maxima-and-the-boundary-in-the-path-counts).

### How many times can a Pisot limit be a limit?

Golden is the first limit of Pisot numbers; $2$ is the first limit of those limits. The process continues through **every finite level**. [Boyd and Mauldin, *The order type of the set of Pisot numbers* (1996)](https://doi.org/10.1016/0166-8641(95)00029-1) give the real-line order of $P$ as the ordered sum $\sum_{n=0}^{\infty} a_n$, where
$$a_0=1,\qquad a_{n+1}=a_n\cdot\omega+1+(a_n\cdot\omega)^*.$$
Here $a_n\cdot\omega$ means consecutive copies of the previous block, indexed by the nonnegative integers. They approach a single center from below; the star reverses that whole order on the upper side. The upper golden ladder already gives a strictly decreasing sequence, impossible in an ordinal. So the order type is **not** $\omega^\omega$. Its Cantor–Bendixson **rank** is $\omega$: taking limits of distinct points leaves $P^{(n)}$ nonempty for every finite $n$, but $P^{(\omega)}=\bigcap_n P^{(n)}$ is empty. This differs from [tree stretches](../../math/ladder/trees.md#above-golden-every-number-is-a-limit), which retain a whole interval after two steps.

**Approach 2 from above with limits, not just numbers.** From below, the [multinacci ceilings](../../math/ladder/star.md#the-law) increase to $2$. From above, let $P_m=x^m(x-2)-1$, $m\ge2$. Its exterior root $c_m$ satisfies $c_m-2=c_m^{-m}<2^{-m}$; increasing $m$ strictly decreases $c_m$, since $x^m(x-2)$ increases with both $x>2$ and $m$. The first three centers are supersilver, $2.10692\ldots$ and $2.05597\ldots$. The [forked-spine trees](../../math/ladder/trees.md#which-tree-reaches-every-reading-at-charge-minus-two) approach these same values by Salem rungs. To show that each is in $P'$, the rungs must instead be **Pisot**.

Choose $H_m=x^{m-1}+1$. The identity that makes both sides work is
$$|P_m(z)|^2-|H_m(z)|^2=|(z-1)(z^m+1)|^2,\qquad |z|=1.$$
First, $z^m(z-2)-t$ has one exterior root for $0\le t<1$ by Rouché, since $|z-2|\ge1$. At $t=1$ equality is possible only at $z=1$, which is not a root. Now use $x^nP_m\pm tH_m$: for $t<1$ it too has one exterior root. Passing to $t=1$ cannot create another strictly exterior root by continuity. Any unit-circle roots at equality have $z=1$ or $z^m=-1$; these are roots of unity, not conjugates of an exterior root. For $n\ge m$ each monic rung is negative at $2$ and positive at $3$. Its one exterior root is therefore real and Pisot.

At that root $r$, $P_m(r)=\mp H_m(r)/r^n$, so the plus rung lies below $c_m$ and the minus rung above it. The next rung evaluates there to $\pm(1-r)H_m(r)$: the lower roots rise strictly and the upper roots fall strictly. Both converge to $c_m$, since $2<r<3$ bounds $H_m(r)$ for fixed $m$ while $r^n$ grows. This proves the two-sided approach for all $m\ge2$, not just three plotted centers. Replay the coefficient identity and sign certificates for $2\le m\le8$, $m\le n\le40$ with `cargo test --locked --offline --features experimental --example pump_entry pisot_limits_above_two`.
