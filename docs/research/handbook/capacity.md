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

### Choose a capacity whose children are capacities too

`cargo run --locked --offline --example branch_capacity -- --families` walks all ranks at $F_{14}$ and exercises every combination of three plastic rules to depth three from $P_{20}$. Carry the index or the two current widths and the local rank, subtracting left widths as you descend. Fibonacci closes under $F_{n-1}+F_{n-2}$; the Padovan rule $P_n=P_{n-2}+P_{n-3}$ also gives $P_{n-1}+P_{n-5}$ and $P_{n-3}+P_{n-4}+P_{n-5}$ when all indices exist. The triple expands only the first branch of the long split. Stop at base indices; unrepresentable indices and out-of-range ranks refuse. A family is not a promise of closure under the other family's splits.

Exact finite widths can differ from the limiting irrational ratios. A recurrence size buys exact integer subdivision, not fewer moved ranks than ordinary [local refinement](#when-a-third-owner-arrives-late). The command compares both error and movement. For $t=1/\rho$, the real mode cancels in $P_{n-k}-t^kP_n$; the conjugate pair of $X^3-X-1$ leaves a damped rotation of radius $\sqrt t$. The replay checks the signs for five shares at indices 5–24. That floating-point diagnostic does not select ranks.
