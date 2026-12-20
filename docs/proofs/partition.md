# Partition: exact addresses on a frozen view

[`Partition`](../../src/partition.rs) needs only ordered exclusive ends in one unit. They may come from measured record lengths or from [quantized weights](weights.md). No floating-point arithmetic enters navigation. Throughout, $E_0=0$ is implicit; $E_{i+1}$ is the supplied end of Rust cell $i$, for $0\le i<n$.

**Card `CORE.PARTITION`.** [`Partition`](../../src/partition.rs) borrows `u64` ends; the caller supplies their order, unit and snapshot identity. `range` takes a `usize` cell index. `prefix_len` takes a `u64` limit and counts the whole cells that fit. `locate` takes a `u64` absolute unit offset and returns the cell index plus offset within the cell as `(usize, u64)`. `rank` takes that pair and returns the absolute unit offset. A partition can also supply widths for [service accounting](credit/serve.md); locating a cell does not select a recipient to serve.

## Ranges and whole-cell admission: `from_ends`, `total`, `range`, `prefix_len`

### Statement

`from_ends` accepts every nondecreasing slice of `u64` ends and rejects a descending pair. `total()` is $N=E_n$, zero for an empty slice. `range(i)` is $[E_i,E_{i+1})$ for a present cell, `None` otherwise. `prefix_len(L)` counts the longest prefix of **whole cells** whose total width does not exceed $L$. It includes all empty cells at the cut and returns $n$ if $L\ge N$.

### Proof

The constructor compares neighboring ends; nonnegativity is supplied by the `u64` type. The ranges are adjacent half-open intervals and have nonnegative widths, so they partition the $N$ integer offsets in $[0,N)$. Equal neighbors give a valid range of width zero. The first $k$ cells cost $\sum_{i=0}^{k-1}(E_{i+1}-E_i)=E_k$. Hence the largest admissible $k$ equals the number of **supplied** ends at most $L$. Sorted order makes `end <= limit` a true prefix; `partition_point` returns its length, including all repetitions of $L$. Construction borrows storage and takes at most linear time; `total` and `range` use constant time, `prefix_len` logarithmic comparisons. None allocate.

### What it does not say

A cell may fit *partly* without belonging to the admitted prefix. Regrouping adjacent cells by taking differences of the **same root ends** conserves every leaf interval; dividing a newly rounded parent budget among its children need not. See the [regrouping law and counterexample](../research/handbook/scales.md#regroup-a-frozen-integer-budget-without-moving-its-leaves).

### Pinned by

The [`Partition` doctest](../../src/partition.rs) contrasts prefix admission and byte ownership on `[2,2,7]`. [`partition_skips_empty_cells_without_losing_their_places`](../../src/tests.rs) exercises leading, interior and trailing empty cells, an unsorted input and an empty slice.

### When the caller supplies integer weights

For weights `[2^53, 1]` sharing `2^53 + 1` units, the [exact integer boundaries](weights.md#integer-weights) put the last unit in cell 1 at offset 0. The [binary64 path](weights.md#normalization-of-cuts) puts it in cell 0 at offset `2^53`: both weights are representable, but their sum rounds down before normalization. **Both routes conserve the budget.** The difference is in making the ends, not in looking up a rank.

Run `cargo run --locked --example budgeted_view` to see the two addresses. The [example tests](../../examples/budgeted_view.rs) also check `rank(locate(r)) = r` on every address of every small integer view. Neither result promises fairness across repeated grants.

## Address bijection: `locate`, `rank`

### Statement

On the same ordered boundaries and in the same unit, `locate` maps an absolute unit offset $r$ in $[0,N)$ to a cell index $i$ plus offset $o$ within that cell. A valid pair has $0\le i<n$ and $0\le o<E_{i+1}-E_i$. `rank` maps it back to $r$. Both calls return `None` outside their respective domains. An empty cell keeps its index but owns no unit. The terminal end $N$ is excluded.

### Proof

For $r<N$, the final end exceeds $r$, so a first supplied end greater than $r$ exists. Its cell index $i$ equals `prefix_len(r)` and obeys $E_i\le r<E_{i+1}$. This strict upper inequality skips all empty cells on the boundary. Subtracting $E_i$ produces a valid offset $o=r-E_i$. If $r\ge N$, there is no greater end; `locate` returns `None`.

Conversely, `rank` first rejects a missing cell or any $o\ge E_{i+1}-E_i$. Otherwise $r=E_i+o<E_{i+1}\le\texttt{u64::MAX}$, so the addition cannot overflow. The ranges are disjoint, hence `locate` must choose that same $i$ and recover $(E_i+o)-E_i=o$. Starting with an absolute offset recovers $E_i+(r-E_i)=r$. Thus `locate` costs one logarithmic search plus subtraction; `rank` costs a constant number of indexed reads and integer operations.

### What it does not say

A cell index alone is not an address: two units in the same cell have different offsets. Nor does a saved pair necessarily identify the same unit after a reorder or a change of measure. Retain the view identity or a stable source ID when that distinction matters. A byte address need not be a character boundary.

Forgetting the offset leaves the possible absolute offsets $\{E_i,\ldots,E_{i+1}-1\}$. A cell index specifies exactly one unit **if and only if** its width is one. Changing units, reordering cells (including empty ones), or using a stale snapshot breaks the precondition even when every integer remains in range.

### Pinned by

[`partition_skips_empty_cells_without_losing_their_places` and `adjacent_integer_ranks_remain_distinct_above_float_precision`](../../src/tests.rs) cover repeated ends, out-of-range offsets, neighboring ranks at the top of `u64`, and the excluded terminal end. The [font example](../../examples/font_offsets.rs) checks the same law against native glyph offsets on supplied font files; a finite format comparison, not the basis of the bijection.

In the full checkout, [replay two compositions](../../examples/budgeted_view.rs)
with `cargo test --locked --offline --example budgeted_view partition_composition`.
The timer saves enough for the next waits `(1, 2)` without saving the job.
The block prefix tells which record owns the code before the last two bits
arrive; code `2` is padding, while code `4` gives byte `2`. Rounding each record
up to whole blocks takes four bits here, one more than an ordinary byte offset.

### Carry a partial address through new boundaries

Keep the nonempty interval of possible ranks, **not the destination cell**.
`Partition::point` starts from a complete local address. With fewer fields,
use `RankSpan::new(total, start..end)` after validating the source and unit.
EOF stays separate. The host must bind the same ordered contents and generation
to every view; even an exact size match cannot authenticate them.

`RankSpan::locate` checks the total, then finds the first cell end $c$ strictly
above `start`. If `end` exceeds $c$, both $c-1$ and $c$ remain possible, in
different cells. Otherwise subtract the cell origin from **both** endpoints.
Their difference is unchanged: the offset is exact only for width one.
The resulting span lives on the cell width, ready for the next partition.
`lift` adds the origin back after checking that width. Neither sum can exceed
the parent's cell end. Thus lifting after descent restores both endpoints,
and going via another view gives the direct answer, even after restart.
Publishing only the cell can break that law.

For instance, carry `1..3` on five units into a first cell `0..4`.
After a new cut at one, both retained ranks go right. Reopening just the cell
leaves zero possible too, so the same question now requires another reading.
The [sensor](../research/recursive/extensible-sensor.md#named-views-of-one-sealed-sample)
cannot buy back an expired offset. The [byte replay](../research/recursive/flow.md#resume-the-same-bytes-after-repacking)
checks actual contents; an absolute cursor wins there when a local address
is unnecessary.

The span carries three `u64` words including the domain size. With size
supplied separately at restart, save two endpoints or one exact rank.
Each descent uses one binary search rather than locating two endpoints;
lifting takes constant work. A direct conversion between known views costs
one lift and one descent. Replaying $k$ previous successful conversions from
the original record adds $k$ such pairs and needs the previous views.
Neither route avoids verifying the source. Compare with literal width walks:
`cargo test --locked --offline -p morph --lib partition_checks::span`.

### Machine-checked address model

The [Lean list walk](../../proofs/lean/PartitionAddress.lean) proves both
inverses and `locate` success exactly below the total on nondecreasing
natural-number ends. `rank` succeeds exactly when the cell exists and
the offset fits its width; that domain lemma needs no ordering premise.
The model checks neither Rust word bounds nor the identity of a saved view.

With [Elan](https://github.com/leanprover/elan) installed, run from the
checkout root:

```sh
(cd proofs/lean && lean -DwarningAsError=true PartitionAddress.lean)
```

The command prints the axioms of the two inverse and two refusal theorems:
only Lean's standard `propext`, `Quot.sound`, and `Classical.choice` are used.
Elan reads the [Lean 4.24.0 pin](../../proofs/lean/lean-toolchain) from
the working directory, not from the proof’s path. The subshell leaves
you at the checkout root for subsequent Cargo commands. Cargo does not
run Lean.

#### Does the interval lemma need its own module?

No. Both inverses share `locate_iff_rank_from`. Moving the head-cell
equivalence into a second module changed neither the four statements
nor their axioms. Removing that module broke the build. Assuming its
lemma instead let the parent compile, but `#print axioms` exposed the
assumption in both inverses and neither refusal theorem. A parent without
`sorry` can depend on an unproved import. [Chen et al., §§3.2–3.3 and 4.2–4.4](https://arxiv.org/html/2608.28433v2)
likewise distinguish an audited statement from a conditional proof sketch.

#### Can a correct proof check the wrong address law?

Yes. Strictly increasing ends can pass the same axiom check but exclude
`[2,2,7]`, where rank 2 must give `(2,0)` and `(1,0)` is invalid.
Compare the exported type with the intended domain **before** trusting
the proof ([Lean FRO and Mathlib audit, criteria 1–4](https://raw.githubusercontent.com/leanprover-community/blog/c2159b0fe99825f2cc9599caa8bec76b4bfb8e3d/docs/posts/riemann-hypothesis/index.md)).
Build with `lean -o` and replay the `.olean` declarations with
`Lean.Environment.replay` in a fresh environment importing `Init` and
`Init.Omega`. This checks proof terms without re-elaborating source,
but trusts the same kernel and imports.

#### What would a Rust extraction audit add?

[Ho and Protzenko, §§2, 3.1, 4.3 and 5](https://arxiv.org/html/2206.07185)
translate a subset of safe Rust through a value-based borrow calculus
into pure functions with fallible arithmetic. **No local extraction was
run.** This checkout has no pinned Charon/Aeneas setup.

The slice is read-only. The missing proof is that Rust's
`partition_point` on sorted ends counts exactly the ends `<= r`,
and that the implementation guards indexing, subtraction and addition.
In `[2,2,7]`, rank 7 must refuse. In `[u64::MAX - 1, u64::MAX]`, the
last cell must reject offset `u64::MAX` **before** adding its start.
Admitted sums are strictly below the end. Keep the native checks:
assuming opaque slice calls correct or extracting another list walk
would not verify the search. A pinned extraction needs checked bodies
or justified contracts for those calls.

## Can the cheapest transfer leave the old seam unused?

**Keep one signed shift, not a matching of all the units.** Take two
partitions of the same budget $N$ on the same ordered ring of bins.
Units are interchangeable. The host sets a positive toll $t_i$ per
adjacent hop in either direction and a limit $b_i$ on **total** crossings
of the edge after bin $i$ (use $N$ if unrestricted). Empty bins still
count as stops. There is no limit on temporary storage.

Subtract the new ends from the old: $d_i=E_{i+1}-E'_{i+1}$. In particular
$d_{n-1}=0$ at the old seam. Compute

$$L=\max_i(d_i-b_i),\qquad U=\min_i(d_i+b_i).$$

If $L>U$, the two attaining edges certify impossibility. Otherwise
take an integer median of the $d_i$ weighted by toll, clipped to
$[L,U]$. Call it $c$. Send $d_i-c$ units clockwise across each edge, reversing
negative amounts. The minimum bill is $\sum_i t_i|d_i-c|$.

* **Necessity.** Outgoing minus incoming net flow equals the old width
  minus the new. Consecutive net flows therefore
  differ just as the $d_i$ do. Only a common circulation is free.
  Gross crossings cannot be less than the absolute net.
* **Realization.** Repeat both partitions along a line, increasing
  rank by $N$ per lap. Send old rank $r$ to the bin of new rank $r-c$
  on that line. At edge $i$ the old ranks on its left end at $E_{i+1}$
  exclusive, the new ones at $E'_{i+1}+c$. Only their difference crosses,
  all one way. Project one period back to the ring: the shift is a
  bijection of slots and attains every bound simultaneously. Keep the
  lap until the path is known. At budget zero do nothing.
* **Price.** Increasing $c$ by one adds the toll weight at $d_i\le c$
  and subtracts the rest. Hence the weighted median rule. Pinning any
  edge $i$ unused forces $c=d_i$: check feasibility, then compare bills.
  For the old seam this is simply $c=0$. Without limits some cheapest
  plan always leaves an edge unused. With limits there need not be one.

For example, move two units from the first to the last of four bins
at unit toll. The line costs six hops, the ring two. The shifts zero
and two give the **same rank pairing modulo two** but opposite routes.
Limit every edge to one crossing: only shift one fits, costing four,
with no unused edge. Now close the seam too and no plan fits.

Nor is a changed quota a changed rank. From widths `[2,1,1,0]` to
`[1,1,1,1]` three ranks change owner, yet one unit across the seam
suffices. To `[1,1,2,0]` the same one unit changes bins but needs two
hops, and keeping the seam is optimal.

The [four-bin replay](../../examples/budgeted_view.rs) uses actual
integer ends and compares the shifted paths with all assignments by
simple paths. Run `cargo test --locked --offline --example budgeted_view ring`.

### Can a closed cycle bring every rank home?

**Restoring the quotas can cost less than restoring the ranks.** Announce
all changes in advance, ending at the starting view, with possibly
different tolls and finite crossing caps each time. Use actual caps:
the one-step shortcut of limiting an unrestricted edge to $N$ need not
price a prescribed winding. Require each match to preserve order on
the repeated line. An increasing bijection of integer
ranks cannot skip a slot, so it is exactly a shift. For $N>0$ these
shifts add to $C$:

| Required return | Allowed $C$ |
|---|---|
| Same quotas | Any |
| Same slot labels | Multiples of $N$ |
| Same labels on the original lap | Zero |

First check each change as above. Every integer from $\sum L$ to
$\sum U$ is attainable, since each shift can increase one at a time.
If the required set misses this interval, return is impossible.

Start every shift at its lower limit. Merge the lists of **extra toll
per increment** from the one-step price rule, cheapest first. They are
nondecreasing within each change, so a prefix is legal (take ties in
local order). For a requested total take the first $C-\sum L$
increments: even ignoring local order no other selection costs less.
Keep runs rather than individual increments; each edge changes the
price only once. The bill falls until the negative prices run out and
never falls afterwards. For slot return test only the multiples of $N$
bracketing this minimum, discarding infeasible totals.

For example, start four units together in bin zero. Each intermediate
view leaves one there while a quota of three advances around four bins
in four changes. Charge
one per hop, allowing four crossings per edge per change. Local optima
cost **12** and give $C=-3$: the moving group crosses the seam once.
One more clockwise circuit costs four, restoring every slot at **16**
but one lap ahead. To restore the original lap, reroute three forward
hops the long way for **18**. Open only the advancing edge at each
change and $-3$ is forced: even slot return fails.

Without the order requirement the same three labelled travellers can
return to their slots for 12. But restoring **each original lap** still
costs 18. In general this forces zero total net seam crossings even for
arbitrary paths, so the $C=0$ bound still applies and the ordered plan
attains it. `ring_return_prices_the_lap_that_slot_labels_hide` in the
[same replay](../../examples/budgeted_view.rs) walks small lifted
assignments and checks every attainable total against the merged prices.

## Measured-line model: local origin and half-open clipping

For a cell starting at $s$ with width $w$, subtract $s$ to switch from global to local coordinates. Accept the offset exactly when $0\le p-s<w$. Adding $s$ takes it back to $p$. For instance, byte 4 in `[2, 2, 7]` has offset 2 from the start of the third record. The second record has the same start but width zero, so it cannot own that byte.

**Optional geometric interpretation.** On a fixed oriented line write $j(p)=p e$, with $e^2=1$ in the integer Clifford algebra. The scalar part of $j(p)e$ reads back $p$. Translation gives $j(p)-j(s)=j(p-s)$ and the same half-open test on its coefficient. Reading the endpoints recovers `range`; counting supplied ends at most $L$, including repetitions, gives `prefix_len`. Neither translation nor clipping recovers an offset from a cell label.

### Pinned by

The [offline Rust checks](../../src/partition_checks.rs) compare all four operations with a width walk for every list of at most five cells and total at most five. The [two-ruler recipe](recipes.md#corerecipenavigate--read-a-byte-without-admitting-a-partial-title) checks the distinction between admission and addressing and maps the address back to a source ID.
