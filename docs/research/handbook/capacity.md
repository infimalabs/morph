# Independent growth under one capacity limit

One slot is one simultaneous commitment in a decision window. In fixed branch order, supply live floors $c_i$, hard request ceilings $t_i$ and pool capacity $B$. Drop a floor only after known release. The allocator admits a snapshot, not dispatch or recovery; [grant balances](grants.md) and [feedback](../../feedback.md) answer different questions.

## Conservation includes the unused part

Refuse the snapshot if any ceiling falls below its live commitment ($t_i<c_i$) or if the commitments together exceed global capacity ($C=\sum_i c_i>B$). Neither refusal releases a slot or grants a new one.

Reserve $C=\sum_i c_i$, let $d_i=t_i-c_i$ and $D=\sum_i d_i$. Pay every request if $D\le B-C$. Otherwise give the zero-based $i$th branch $c_i+E_{i+1}-E_i$, where $E_j=\lfloor K s_j/D+1/2\rfloor$, $K=B-C$, and $s_j$ sums the first $j$ demands. This is half up, not `Weights::ends` ties to even. The [replay](../../../examples/branch_capacity.rs) starts the remainder at $\lfloor D/2\rfloor$ and carries the quotient of each $K d_i$ in turn, comparing to $D-r$ before adding a remainder $r$ to avoid overflow. It never forms $K s_j$.

The edges increase by at most $d_i$ since $K d_i/D\le d_i$, and $E_N=K$. Thus floors and ceilings hold and $B=\sum_i x_i+\text{unused}$. A second check counts $K$ equally spaced midpoints among the $D$ request ranks, giving a midpoint exactly on an edge to its left. It agrees on 704 small cases; separate checks exercise totals above `u64::MAX`. Conservation does not promise fairness between snapshots.

## What the controls distinguish

The common-rate control scales **previous** sizes to the spent total. The fill control pays floors and splits all room by extra requests when there are any. Only the bounded policy enforces hard ceilings.

| Before → request | Capacity | Bounded | Losing or tying control |
| --- | ---: | --- | --- |
| `[8,8,4]` → `[16,12,4]`, floors `[4,4,2]` | 40 | `[16,12,4]`, eight unused | Common rate `[13,13,6]`; fill `[20,15,5]` exceeds all requests |
| `[16,12,4]` → `[8,24,4]`, floors `[6,6,2]` | 30 | `[7,20,3]` | Fill ties; common rate `[15,11,4]` exceeds the first request |
| Same request and floors, lower capacity | 13 | Refuse; 14 already live | No rescaling releases a commitment |

`cargo run --locked --offline --example branch_capacity -- 30` prints the comparison; rerun at `13`. Proportional doubling without floors ties at `[16,16,8]`; with zero extras leave all surplus unused. A parent may safely pass discretionary capacity to children, but grouping changes ties: one slot and three equal requests give `[0,1,0]` flat or `[1,0,0]` with `(A,B)` first. Two branches under cap four can request each other's last grant and alternate forever.

## One split operation at the root and its children

`cargo run --locked --offline --example nested_slots` assigns eight slots `1:1` at the root and passes each child **its width**. Inherited halves give ends `[2,4,6,8]`; override the right child to `3:1` for `[2,4,7,8]`. Proposing local ends `[4,8]` fails on the four-slot grant.

Flatten actual child ends by adding parent starts, or `locate` twice and invert with two `rank` calls. A leaf ID alone loses the offset. Multiplying ideal shares first need not agree: at total two, rounded halves followed by rounded halves give `[0,1,1,2]`; once-rounded quarters give `[0,1,2,2]`. For the `3:1` override both methods shift ends by `[4,8,14,16]` when growing by 16; even shifts preserve ties-to-even, so testing residues suffices. Inherited halves disagree at residues `1,2,6,7` modulo 8. This is integer rounding, not drift.

## Which check wave should get the next slot?

**Carry the alternatives, not just the last winner.** Suppose a live
check and one mandatory new check already need two slots. With room
for two more, start an indivisible pair worth three rather than a
single worth two. Ranking by saving per slot starts the single first
and strands a slot. Neither a [posted price](../recursive/posted-price.md)
nor rounding shares at more levels solves this example.

For one stream of admissible offers use [`single`](../../../src/menu.rs).
For several independent waves use [`Table`](../../../src/menu.rs).
Offer only legal transitions. Give waiting the first menu position
and zero charges where permitted; mark an ineligible position `None`.
A required minimum belongs in every enabled alternative, not also in
the reserved count. Count outstanding starts as reserved until released.
Preserve leaf and option positions across changes.

For each attainable pair of additional starts and demand, retain
the least cost (transition minus saving in common units). To combine
tables, try every pair of child rows, adding resource counts and
charges separately. At each exact resource total keep the cheapest
split, breaking ties by the lexicographically first vector of menu
positions **in leaf order**. A better row at the same total improves
every independent completion; substituting a tied earlier vector also
wins with the same outside leaves. Induction therefore gives the flat
answer under any regrouping that preserves the legal product and
additive bills. Apply the room test at the root. The idle exception
admits one profitable start; a required loss still needs room.
The winner first fits at reserved plus its spend. Its last ceiling is one
below the first total admitting a preferred row, or the largest
representable ceiling. This interval assumes an unchanged reading,
eligibility, commitments and prices. It is not an interval of load.

The [replay](../../../checkout/tests/plan.rs) compares all enabled
tuples with three groupings at every ceiling and fresh reading from
zero through seven. A and C can each start two checks saving four
points; B can start one saving three. Each wave costs one point to
start, including the compulsory fourth wave. At ceiling four with
four units of spare load the optional pair goes to C on the stable tie.
Giving C its own ceiling of one rules that out: it changes the problem.
When C becomes ineligible, A replaces it. This changes two owners'
instructions; authorization to start A does not follow from a change
in C's menu. With C still disabled, changing the ceiling from four
to three, four, seven and back to four changes the winner every time.
The retained table answers without a join. Reinstating C restores the
original tie, not the replacement winner.

| Extra slots and spare load after floors | Best optional net | Greedy by density | Equal division, first leaves get remainder |
|---|---:|---:|---:|
| 2 | 3 | 2 | 2 |
| 3 | 5 | 5 | 2 |

The compulsory start consumes no additional measured load here.
With three slots greedy ties without storing tables. Flat exhaustive
search scores eight legal tuples initially, four after the change.
Caching `(A,B)` and `(C,D)` takes seven tables including leaves and
root. Initially inspect seven menu entries and try 14 row pairs.
Replace C, its parent and root: two menu entries and five pairs
instead of seven entries and nine pairs for a full rebuild. A direct
search can still be cheaper at this size. These counts exclude the
host's cost of measuring savings and preparing menus; no elapsed-time
advantage or replacement of the [single dispatcher](../recursive/governor-account.md)
follows.

For `N` leaf positions and `K` inline rows per table, initialization
costs $O(NK)$, each menu item or pair costs $O(N+K)$, and a join
tries at most $K^2$ pairs. A ceiling query scans at most twice with
$O(N)$ tie comparisons per row. Space is $O(NK)$ per cached node;
the replay prints its byte size. Size the stack accordingly. Missing
rows due to storage bounds, or unrepresentable sums, mean **unknown**,
not a cheaper plan. A ceiling below live work reports the live excess
first. Otherwise the planner reports the least additional ceiling for
an eligible plan or that the reading admits none.

**Where the rule stops.** Two consumers can each rebuild privately
for two or use the same artifact costing three. Pruning locally would
choose both private builds and pay four. Declare the shared dependency
on both menus before pruning; the join refuses. Offer their four joint
choices as one menu, charging each artifact identity once, and the
shared build wins. If measuring elapsed ticks with parallel private
builders, the two private builds finish in two instead. The caller
must expose such dependencies; no independence test can infer them
from the amounts. Equally priced alternatives today can have different
eligibility tomorrow, so retain the source menus outside the table.

**A plan is not a set of permissions.** At each aligned stage, add
live spend to the sum over groups of their largest still-exercisable
additional spend, including temporary overlap. The positive excess
over capacity is [`shortfall`](../../../src/menu.rs).
This is exact for independent groups choosing one profile each:
at any offending stage each can pick its maximizing profile there.
Two opposite staggers can both fit while their union allows a
simultaneous peak. Charge concurrent old and new uses separately,
not as alternatives. The host retains per-slot owner and generation,
fences starts and attests release. The replay reverses a partial
transfer over restart while another sibling continues, rejecting
duplicate receipts even after the original owner returns. See the
[dated handoff](#when-can-a-temporary-slot-change-hands).

Run `cargo test --locked --offline -p morph-checkout --test plan -- --nocapture`.

## Fold a transition without erasing either bill

`cargo run --locked --offline --release --example nested_slots -- --rejoin` carries one origin, signed differences and separate incurred bills. A common increment moves just the origin; parity can tie until a signed pickup arrives. Until delivery the parent cannot know whether to open its left child; a missing pickup is not zero. Only reset makes old differences irrelevant. A tight capacity must also pay for old and replacement state at handoff; count refusals separately from completed moves.

## When two edits leave both margins unchanged

`cargo run --locked --offline --release --example nested_slots -- --joint` changes `[[1,1],[1,1]]` to `[[2,0],[0,2]]`. Rank rises from one to two and two owners change, but both margins stay `(2,2)` under joint visibility. A marked top-left read detects the change: fixed margins leave one degree of freedom, a multiple of $\left(\begin{smallmatrix}1&-1\\-1&1\end{smallmatrix}\right)$. Publishing one edit first instead shows column margins `(3,1)` or `(1,3)`; the replay checks both orders, not a distributed commit protocol.

## When a third owner arrives late

At ten slots A owns `[0,6)` and B `[6,10)`. Split **B's grant** to give C `[8,10)`: two ranks move. Global widths `[4,4,2]` place C identically but also move `[4,6)` from A to B. Any new owner of $k$ occupied slots needs at least $k$ moves; local refinement attains that if its parent can supply the grant. [`owner_changes`](../../../src/partition.rs) counts ranges, not bytes or time. Reopen a saved `(cell, offset)` on the old ends to recover its rank before using new ends; valid indices can change meaning.

With `[PLASTIC[0]+PLASTIC[1],PLASTIC[2]]`, the [grouping proof](../../proofs/weights.md#grouping-and-order) preserves the second rounded end. Insert the first original end later to make `[A,C,B]`. Re-rounding the ideal $t^3:t^4$ inside A also only moves C's ranks but misses the original end at 1, 10 and $2^{64}-1$. Appending C and splitting all slots again can move A/B too. Run `cargo run --locked --offline --example nested_slots -- --late` for the comparison or use `--third` for the ten-slot example. The late checks cover budgets 0–4096 and the top 64.

### Can both workers start before they agree on the middle?

At ten slots the left asks for `0..8`, the right for `4..10`. They can use partial grants: each gets its outside range; the first gets all of `4..8`. If the host can preassign the middle, fixed `0..8` and `8..10` save the race.

On targets with 64-bit atomics, `nested_slots --late` runs the [one-word race](../../../examples/nested_slots/race.rs). `fetch_or(request)` returns the prior occupancy: `request & !old` is the one-use win and `request & old` the retry. Final occupancy is full either way. Return consumes the win and calls `fetch_and(!won)`. If the left returns then the right retries and gets the middle, returning the right's original win frees only `8..10`. Clearing its request or replaying the left's stale return would erase the fresh middle grant.

Relaxed atomics suffice for occupancy alone; the word provides no payload ordering, fairness, lost-receipt recovery or multiword guarantee. If returns can repeat, record immutable issued and retired `(rank, acquisition)` pairs; occupancy means at least one unretired acquisition. This makes duplicates harmless, but merging histories cannot choose between conflicting grants already acted on.

On a circle a third worker can claim `C+A` across rank zero, the symmetric difference of the first requests. Any two claims cover all ranks; the last wins nothing without returns. Keeping the rank set distinguishes an empty arc from a full lap. `cargo test --locked --offline --example nested_slots late::race` checks both orders against a per-rank ledger and races two threads without fixing the winner.

### Could these winners have come from one race?

With fixed requests, free ranks, one claim each and no returns, the first bidder at a rank must win it. Reports `AB→A`, `BC→B`, `CA→C` force `AB` before `CA` before `BC` before `AB`: no order works. Drop the C report and `BC, AB, CA` works, with BC winning C too; feasibility does not establish history.

Draw edges from each reported winner to all other bidders there. Any topological order is sufficient and a cycle is impossible to replay. For intervals on a line, a shortest cycle of length at least three would have distinct witness ranks and no bidder from a third cycle member at any witness, since its edge would shorten the cycle. Each interval must then contain its two witnesses as adjacent ranks in sorted witness order. The leftmost witness cannot have two neighbors. So on a line a pair suffices to witness a contradiction, not across the seam.

On the three-cell circle, six of eight whole-cell assignments replay. The other two are opposite three-cycles; drop any single report to restore feasibility. The race tests also compare all valid partial reports on three ranks against the six claim orders.

### What does changing owners write?

`cargo run --locked --offline --example nested_slots -- --files` reopens temporary shards of 96 generated variable-width records. Intersect old and new intervals on the same frozen rank order, then turn the extents into bytes via the length index. Rebuild copies all payload; patch copies changed owners only and leaves obsolete payload; indirection keeps immutable data and rewrites just routing. An unchanged layout reads the map but writes nothing.

The [file replay](../../../examples/nested_slots/files.rs) checks ID, owner and bytes after reopening, separately billing payload and metadata reads/writes. It excludes directories, unlink, caching, block traffic, crash recovery and time.

### When can a temporary slot change hands?

**Withdraw a dated right, not all of its owner's work.** Before either
owner has copied, a 10-block peak allows one of them to copy per tick.
If both can still choose tick 2, a tighter number in the controller
cannot keep them from reaching 12.

The replay uses two actual byte buffers. Each holds two matching
halves: four blocks before the move, six while the original overlaps
its separate two-block replacement, and two after verification and
retirement. The model offers ticks \(1,\ldots,m\), with verification
and release by the end of the chosen tick; both replacements are due
by \(m+1\). A missed deadline leaves the original live. The clock is
aligned and no new tick starts while a copy from the previous one is
still live. One good replacement writes two blocks and compares it
with four blocks of original, with no payload-sized checking scratch.
The measured budget is payload only: the replay uses eight-byte
blocks, one clock and one slot record per date plus two buffer handles
per owner, and carries a fixed-size receipt per outstanding move.
It does not include heap headers, message encoding or crash I/O.

While both originals are live and no start is fixed, tick menus \(A,B\)
are independently safe exactly when \(A\cap B=\varnothing\). Distinct
dates give a peak of at most ten. A common date lets both owners reach
six before either can release. When a start is fixed, use the remaining
choices including that commitment; after verified retirement, the
other copy only raises the total to eight. A pending reduction is not
an observed retirement. Grants issued at cap twelve may still authorize
both starts on the same date, even if no copy is in flight at the moment
of the lower-cap request. The lower guarantee cannot take effect while
such a pair remains exercisable.

Replacing \(A,B\) with another safe pair \(C,D\) via independent notices
is safe in either order exactly when \(A\cap D=C\cap B=\varnothing\)
on still-exercisable dates. With \(A=\{1,2\},B=\{3\}\) and
\(C=\{1\},D=\{2,3\}\), B hearing first can collide with A at tick 2.
Instead, withdraw A's tick 2, fence its generation against further
starts, and wait for any old copy on that date to settle. Only the
matching release receipt permits issue to B at a new generation.
Another date held by either owner need not wait. A duplicate cannot
move a slot twice; an old generation cannot finish a newer transfer.
The runner can reopen the same metadata and buffers after fencing and
before confirmation. This restart assumes that the fence and pending
move survive; it is not crash recovery. Missing confirmation leaves
the date unavailable to the new owner, even over restart. A receipt
after the date does not make a missed start possible.

Before execution, maximal allocations assign every date to one owner.
If \(m=2\), swapping the two singleton menus cannot keep both nonempty
by moving one date at a time. If \(m\ge3\), whenever moves remain in
both directions, one donor still has at least two dates. Move one
of its wrongly assigned dates; its other date stays available even
while the first is fenced. If only one direction remains, the target
leaves the donor at least one date, so the next move is still safe.
This reaches any other nonempty maximal allocation without an empty
menu, provided receipts arrive before the dates matter. It says
nothing about progress under missing confirmation.

The [bounded counter](https://arxiv.org/abs/1503.09052) likewise moves
existing rights rather than assuming global unused capacity is local
permission. Here rights are dated, expire, and must exclude a copy
overlap; this replay does not implement replication or counter merge.
On mismatched halves, verification discards the replacement and
preserves the exact original. If independent identity and rollback
are not required, checking the halves first and shortening the same
buffer can avoid the overlap (logical live length falls from four to
two). Returning backing allocation to the allocator is separate; a
truncated length alone does not prove it.

#### How many public instructions cover every safe pair?

A fixed public instruction offers a rectangle \(A\times B\) of
independent choices. All safe requests form the off-diagonal of the
\(m\)-by-\(m\) table. Extend each safe rectangle to a bipartition by
assigning unused dates to a side. For \(k\) instructions give each
date the subset of instructions that put it on A's side. To admit
both ordered pairs of any distinct dates, neither subset may contain
the other. Conversely any such antichain gives safe rectangles that
cover all pairs. The largest antichain uses the middle layer: a
uniformly ordered chain of subsets from a random permutation hits
a subset of size \(r\) with probability \(1/\binom{k}{r}\), and can
hit at most one member. Taking all middle-layer subsets attains the
bound. Thus the minimum is the least \(k\) with
\(\binom{k}{\lfloor k/2\rfloor}\ge m\), as in [de Caen, Gregory and
Pullman, summarized by Parnas, §5.3, Corollary 19](https://arxiv.org/html/2601.13900v1#Thmtheorem19).
Four dates need four instructions; so do six. This counts available
instructions, not the work to learn which pair to serve, select an
instruction and get the same one to both owners in time.

For a matched comparison let A request tick 1 or 2 and B request
tick 1 or 3. Try all four ordered requests, with no reschedule.
The fixed stagger assigns 1 and 3. The dated policy assigns
\(\{1,2\}\) and \(\{3\}\). The untimed permit starts with A, transfers
only after the preceding copy drains (or before A starts), and gives
A priority on the simultaneous request. Count post-setup handoffs
and denied owner starts, not just denied pairs:

| Policy | Pairs both keep (of 4) | Handoffs across 4 runs | Denied starts across 4 runs | Final payload per run |
| --- | ---: | ---: | ---: | --- |
| Fixed stagger | 1 | 0 | 4 | 4, 6 or 8 blocks |
| Dated rights | 2 | 0 | 2 | 4 or 6 blocks |
| One transferable permit | 3 | 4 | 1 | 4 or 6 blocks |

A dated reallocation additionally pays for a withdrawal notice, its
confirmation and the new grant; the table uses the given dated menu
without reallocating it. The permit handoffs above assume prompt
delivery, not recovery from loss. Every completed pair ends with four
blocks, and every run peaks at most at ten. If \((1,3)\) is already
known, use the fixed stagger: it ties dated rights on payload and
runtime coordination without needing a choice of dates. If the parties
need more pairs without additional per-run coordination, dated rights
retain two; the permit trades local choice for coordination to cover
the third.

Run `cargo test --locked --offline --test research_witnesses dated_headroom`.
The [replay](../../../tests/research_witnesses/dated_headroom.rs) checks
live bytes and fences; its [independent menu search](../../../tests/research_witnesses/dated_headroom/menus.rs)
enumerates mixed notice states, nonempty paths, and covers of the
ordered request table directly for two through six dates.

### Choose a capacity whose children are capacities too

`cargo run --locked --offline --example branch_capacity -- --families` walks all ranks at $F_{14}$ and exercises every combination of three plastic rules to depth three from $P_{20}$. Carry the index or the two current widths and the local rank, subtracting left widths as you descend. Fibonacci closes under $F_{n-1}+F_{n-2}$; the Padovan rule $P_n=P_{n-2}+P_{n-3}$ also gives $P_{n-1}+P_{n-5}$ and $P_{n-3}+P_{n-4}+P_{n-5}$ when all indices exist. The triple expands only the first branch of the long split. Stop at base indices; unrepresentable indices and out-of-range ranks refuse. A family is not a promise of closure under the other family's splits.

Exact finite widths can differ from the limiting irrational ratios. A recurrence size buys exact integer subdivision, not fewer moved ranks than ordinary [local refinement](#when-a-third-owner-arrives-late). The command compares both error and movement. For $t=1/\rho$, the real mode cancels in $P_{n-k}-t^kP_n$; the conjugate pair of $X^3-X-1$ leaves a damped rotation of radius $\sqrt t$. The replay checks the signs for five shares at indices 5–24. That floating-point diagnostic does not select ranks.
