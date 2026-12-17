# Which port flows can an inventory reveal?

In the [heartbeat](heartbeat.md#one-exchange), two different labels can cross in opposite directions while a counter reports zero net crossings. Now give each site only its inventory before and after a window. Which port counters can it *avoid installing*? On a tree, every signed net transfer is recoverable from those changes. Each independent cycle needs one more measurement. Seeing a conserved total alone does not say anything moved.

```sh
cargo run --release --example port_meter -- 7
```

Change `7` (1–64) to choose how many units circulate in the hidden-flow example. The [Rust replay](../../../examples/port_meter.rs) uses one `Credit` per fixed port to split a changing number of crossing opportunities between forward and reverse directions. Every actual debit checks available inventory. The decoder gets **no** credit state, offers, shares, initial receipts or gross counts. It gets the known oriented graph, inventory *differences*, and two signed port readings. The accounting argument does not depend on the policy that generated the transfers.

The replay lists ports in order: `0→1`, `1→2`, `2→0`, `2→3`, `3→4`, `4→2`, `5→6`. Site 7 is isolated. Meter `1→2` and `3→4`, one edge of each cycle.

## Every unmetered loop hides a possible transfer

Orient each edge once. Let $f_e$ be its **net units in that direction**, and $D$ the vertex-by-edge incidence matrix: $-1$ at the tail, $+1$ at the head. If vertices are neither sources nor sinks in this window,

$$b=\text{stock}_{\rm end}-\text{stock}_{\rm start}=Df.$$

For a fixed graph with $n$ vertices, $m$ edges and $c$ connected components (isolates included), choose a spanning forest. It has $n-c$ edges. Meter the other $m-n+c$ edges and remove their signed contributions from $b$. For a leaf other than the root, only one unmeasured edge remains: the leaf's residual is the flow **into** the leaf. Convert it to the chosen orientation; add the residual to the parent and remove the leaf. This preserves the balance equations on the smaller tree. Solve in reverse discovery order until each root has zero residual; otherwise that component's observations cannot be produced by closed transfers. [Implementation](../../../examples/port_meter/forest.rs). This is the standard incidence/cycle-space result, not a new inference algorithm; see [Strang's incidence matrix and nullspace examples](https://ocw.mit.edu/courses/18-06-linear-algebra-spring-2010/4d876a9159e32543eb0d73b4d4382f4c_MIT18_06S10ZoomNotes.pdf).

Conversely, if the unmetered subgraph contains a cycle, send one additional unit around that cycle, using a minus sign on edges oriented against it. Every inventory change and every measured edge stays the same. With stock at each site this can be a physically feasible second history, not just a signed vector. Any selection of fewer than $m-n+c$ signed edge meters leaves such a cycle. This is an exact minimum for **arbitrary net flows and ordinary edge meters**, not a lower bound on all possible source codes or on special runs with known zero inventories. Each extra edge outside the forest makes a distinct cycle with its tree path; its own meter distinguishes its coefficient. The same proof covers parallel links. An unmetered self-loop is completely invisible to stock changes.

A sum over the vertices of a region cancels all its internal edge terms. That is the useful scale transition: inventory change of the region equals its signed net boundary flow. For a subtree on the residual forest there is just one boundary edge, so the sum identifies that edge. For a region with several boundary edges it gives their **sum**, not each port. No physical surface area or continuous geometric model is needed for this discrete conservation law.

### Fixed crossing or moving display?

Number sites along a path from left to right, with no transfer through its endpoints. Write $M_t(k)$ for the stock at the first $k$ fixed sites at epoch $t$. The signed rightward crossing at that cut is $M_0(k)-M_1(k)$. On a ring this difference gives the crossing **relative to the closing edge**: add its observed signed net (last site to first) to recover the crossing at $k$. Any edge can serve as the closing edge. One signed counter per window suffices; with none, a complete circulation and no motion have identical snapshots.

If the displayed cut moves from $a$ to $b$, the apparent rightward transfer is instead

$$M_0(a)-M_1(b)=\underbrace{M_0(a)-M_0(b)}_{\text{stock covered by the change of cut}}+\underbrace{M_0(b)-M_1(b)}_{\text{net across the fixed cut on a path}}.$$

In the replay, eight fixed sites hold `1,2,…,8` units. The first golden, plastic and equal-share bands end after sites 5, 3 and 4 respectively (rounded cuts $8/\phi$, $8/\rho^3$ and $8/2$). Merely changing the display from golden to plastic drops its first-band reading from 15 to 6: **nine apparent crossings, no transfer**. The replay also debits and credits the sites on opposite sides of the plastic cut and compares the inferred net with the actual signed amount. Subtracting the swept stock requires the old inventory at the new cut or an equivalent observation. Two totals labeled only “first band” cannot separate these effects. Unknown boundary inflow, changed site identities or noisy stock differences invalidate exact recovery; a balanced total does not rule them out.

## What was recovered, at what cost

On this eight-site graph each window has seven unknown net transfers. There are three components, so $7-8+3=2$ meters suffice. In the first window, changes `[0,0,5,-4,-1,-4,4,0]` and meter readings `[-5,1]` recover `[-5,-5,-5,-3,1,2,4]` in the printed edge order. All **56** reconstructed signed values over eight windows matched independent transfer receipts; total inventory stayed 2,048. A different input with overall sum zero but component sums +1 and −1 was refused.

Remove just the meter on `1→2`. Starting with 64 units everywhere, net flows `[7,7,7,0,0,0,0]` and `[0,0,0,0,0,0,0]` leave identical before/after stocks and identical remaining meter readings. Faster observations *between* individual transfers could separate these two histories; they would be more data. Even all seven **net** meters cannot distinguish seven crossings and seven returns on the isolated link `5–6` from no traffic over the same window. For gross load, identity, order or latency, instrument those properties directly.

| Known topology, one synchronized window, signed 64-bit counters | Bytes to report |
| --- | ---: |
| All stock changes available already: incremental port meters | **16** |
| Buy all eight stock changes plus two meters | 80 |
| Omit one redundant change per component, plus two meters | 56 |
| Read all seven net port counters directly | **56** |

Omitting root readings also omits the corresponding consistency checks. Field counts exclude topology, timestamps, calibration and packet framing. Constructing a forest is $O(n+m)$; decoding one window is $O(n+m)$ with reusable scratch. A tree needs no additional port meter; a ring needs one. If inventories are not already observed, direct port counters are simpler at the same independent field count. Unknown links, dropped observations, inventory creation/loss or unmatched window boundaries break the model; even zero root residuals do not certify calibration. This is a host-side diagnostic, not a reason to add graph state to the core.

## Which counter faults can pass?

**Both meter readings can be wrong and the reconstruction can still balance at every site.** Keep the stock changes fixed. Add errors $a,b$ to the readings at `1→2` and `3→4`. In the printed edge order the inferred transfers change by

$$ (a,a,a,b,b,b,0). $$

Each triangle gains a circulation, so even the individual stock changes miss it. An independent signed count at `1→2` detects every nonzero $a$ but misses $(0,1)$. Comparing the sum of all seven signed readings modulo 8 with a trusted sum detects either single unit error: the difference is $3(a+b)\bmod 8$. It misses $(1,-1)$ and $(8,0)$. A three-bit report still costs seven readings to form. Summing the reconstruction itself gives no independent check.

**If only the two reported counts can change by at most one unit each**, protect their weighted sum modulo 9 before transmission, with weights 1 and 3 respectively. The received minus protected sum gives $a+3b$ modulo 9. For $b=-1,0,1$ the possible differences fill disjoint triples from $-4$ to $4$. All nine cases are recoverable with four fixed bits, the minimum for distinguishing nine possibilities given otherwise unrestricted counts. Two separate residues modulo 3 cost the same four bits and are simpler to decode. Neither scheme saves a meter or detects a calibration fault already present when computing the tag. Outside the bound $(2,0)$ mimics $(-1,1)$ under the weighted check.

Replay `cargo test --locked --offline --example port_meter counter_faults`. In a quiet window, changing just the source by adding one unit at site 0 fails the component check. With one real crossing `0→1`, reading just the destination too early also fails it: a missing credit looks like a loss. Check the window before blaming the source. Changing just the [display boundary](#fixed-crossing-or-moving-display) instead leaves every component balanced.

## Can equal peak storage hide a longer hold?

**Yes.** Read one edge value per tick, with the target inventory changes
known and no rereading. For zero changes the extendible records have two
independent circulation values, one repeated on each triangle, and zero
on `5→6`. A triangle retains one value from its first edge to its last:
its prefix fixes a still-unread edge, so distinct values cannot share a
state. Store just these open values and compare each subsequent edge.
A fixed feasible nonzero stock change translates the same difference
space; this is a count of live state on extendible prefixes, not of
decoder scratch or error-report storage.

Number the ports `0` through `6` in their printed order. Count words
after each read, and word-ticks by summing that profile at equal tick lengths.

| Edge order | Live words after each read | Peak | Word-ticks |
| --- | --- | ---: | ---: |
| `0 1 2 3 4 5 6` | `1 1 0 1 1 0 0` | 1 | 4 |
| `0 6 1 2 3 4 5` | `1 1 1 0 1 1 0` | 1 | 5 |
| `0 3 1 2 4 5 6` | `1 2 2 1 1 0 0` | 2 | 7 |
| `0 3 1 4 2 5 6` | `1 2 2 2 1 0 0` | 2 | 8 |

Finishing each triangle before opening the other attains the minimum
peak and, without an intervening read, the minimum sum: each needs two
word-ticks. The isolated link needs no retained value but can extend an
open one. Even without that link, the two peak-two orders have different
sums. Keep the peak for a capacity limit and the sum only when holding
data for another tick has a price.

For readings modulo $m$, subtract any one flow with the prescribed stock
changes. With no stock limits, the possible differences are
$(a,a,a,b,b,b,0)$ for all $a,b\in\mathbb Z/m\mathbb Z$. At a cut with
$k$ open triangles there are exactly $m^k$ distinct sets of possible
suffixes: each open value fixes an unread coordinate, and unopened
values are free. This is the cut-state count in [*Arithmetic tensor
geometry*, Theorem A.1](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf)
for a finite abelian code or its translate, not a price for moving or
storing data. At $m=256$, grouped and alternating orders use respectively
8 and 16 peak bits, and 32 and 64 bit-ticks with unit gaps. Both still
need two independent edge measurements to recover a flow, one per
triangle. The profiles describe validating a stream of all seven
readings, not reconstructing from only the two meters.

### When is a viable prefix enough?

For the finite subgroup $C$ above, consider only prefixes $s$ that can
still complete a word. Put $F_s=\{r:(s,r)\in C\}$. For a coset, first
subtract one legal word from **both** parts. This just permutes the
prefix and suffix names. If $(s,r)$ is legal, subtracting it identifies
$F_s$ with $F_0$, with inverse addition of $r$. If two rows share $r$,
they are therefore identical. Otherwise they are disjoint.

Write $k=|F_0|$ and let $D$ count distinct nonempty rows. Count all
words once by prefix, but count remaining suffixes once per **distinct**
row: $|C|=|\pi_S C|k$ and $|\pi_R C|=Dk$. Thus
$D=|\pi_S C||\pi_R C|/|C|$. Remember the row, not the prefix: it answers
every completion query, and a suffix in one row but not another forces
different states. If an impossible prefix can arrive and rejection must
be remembered, add one empty row. After reading two edges of one
triangle, unequal readings already reject in the translated code.

For `00,01,10` the rows are `{0,1}` and `{0}`. They overlap, so the
quotient gives $4/3$ instead of two. Subtract `00` from `10` and add
`01`: the missing `11` is the failed closure check. Count the actual
rows when restrictions remove words.

The [Lean check](../../../proofs/lean/Continuations.lean) uses only
closure under $x-y+z$, the indicated cancellation laws and one legal
word. It counts duplicate-free enumerations of the words, projections
and nonempty rows, not field ranks, storage bytes or machine overflow.
From the checkout root, run
`(cd proofs/lean && lean -DwarningAsError=true Continuations.lean)`.

### How many suffix sets does a graph allow?

**Keep the required remaining inventory change, not every meter reading.**
Fix a feasible change $b$ modulo $m\ge2$. With unrestricted residues on
each edge, the number of distinct **nonempty** completion sets after
reading edges $S$, with $R$ remaining, is

$$m^{n+c-c(S)-c(R)}.$$

Count connected components ignoring orientation on all $n$ sites, including
isolates; $c$ uses all edges. To see why, let $I_S,I_R,I$ be the inventory
changes attainable on the two parts and the whole graph. A forest on $S$
has $n-c(S)$ edges. Each new leaf multiplies the number of changes by $m$:
its own change determines the last transfer, which can be subtracted
before removing the leaf. A chord adds no changes because its transfer
can follow the tree path instead. This works for composite $m$ too.

For each $s+r=b$ in $I_S\times I_R$, the suffixes giving $r$ form one
nonempty row. Different $r$ give disjoint rows. Every attainable $b$ has
the same number of splits: subtract one split and add one for the new
target. Thus the count is $|I_S||I_R|/|I|$, giving the exponent above.
An infeasible target has **no** live rows. This derives the graph case
of the [cut count](#can-equal-peak-storage-hide-a-longer-hold) without
assuming that the edge values are independent once $b$ is fixed.

On three parallel edges with zero net change, the first two readings
$(a,b')$ force the last to be $-a-b'$ modulo $m$. There are $m^2$
prefixes but only $m$ rows. Now start with $m-2$ units at the source,
none at the destination. Send $a,b'$ in order as amounts in $0,\ldots,m-1$,
then return the representative of $a+b'$ in that range. Forbid overdrafts.
Only $a+b'\le m-2$ can pass, so the live counts at $m=2,3,4$ fall from
$2,3,4$ to $1,2,3$. The topology has not changed. Check stock separately.

`Graph.completionCount` in the [same Lean replay](../../../proofs/lean/Continuations.lean)
counts the actual sets of suffixes given spanning forest certificates and
prefix and suffix maps whose images are exactly the changes generated by
their edges. In this model signed transfers add, so repeated transfers on
an edge combine into one. The proof uses a finite commutative ring, not
division by a nonzero residue. It does not verify forest discovery, Rust
word bounds or stock limits.

### Does grouping at the checker save storage?

Group at the source only if the readings can arrive in that order in
time. Suppose the alternating arrivals are fixed, one per tick, but
the checker takes the first triangle in full before the second. Even
if it can drain the buffer immediately after tick 5, it holds the
second triangle's first two bytes at the end of tick 4, in addition
to the first triangle's live byte. The buffer alone holds `0,1,1,2`
bytes over the first four unit gaps, another 32 bit-ticks. An
inconsistent second byte of the second triangle is detectable at
tick 4 in arrival order but not until tick 5 by this checker. If
rejection is due at tick 4, keep the arrival order.

Over a field, the same cut count is
$r(S)+r(E\setminus S)-r(E)$ for the incidence columns: the dimension of
the overlap of the prefix and suffix images. In
[Kashyap, *Matroid Pathwidth and Code Trellis Complexity*](https://arxiv.org/abs/0705.1384),
§2 and Corollary 3.3, trellis width minimizes the maximum cut count over
orders. Computing it is NP-hard for arbitrary linear codes over a fixed
finite field. That is not a hardness result for these triangles
or for the sum. The equality constraints here work by direct
subtraction, not field rank over the ring of residues modulo 256.
