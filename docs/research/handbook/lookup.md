# Does tuning the cut make ordered lookup faster?

The [replay](../../../examples/ordered_lookup.rs) checks every answer against `slice::partition_point`: return the number of keys strictly less than the query, including misses. Run `cargo run --locked --offline --release --example ordered_lookup`.

Keys are eight-byte big-endian windows sampled from [synthetic field records](../../../examples/support/snapshot/field-records.txt), not captured reports. The 846 equipment reports mix repeated fields with distinct tags, variable lengths, blank lines and a final line without a newline. A planted calibration checkpoint gives the priced search a known answer; a separate manual-review marker tests whether a time-based sampler retains a rare event.

Train on the first 16 KiB; serve either its first 8 KiB or the 8 KiB after training. The replay checks for matching 80-byte passages. The absent-key control samples successors not in the dictionary. The named splits use 15 fences and 17 offsets (256 bytes); the trained split halves query mass instead of key count. The first-byte index uses 257 offsets (2,056 bytes). These costs exclude shared keys.

The command times seven warm batches per method and reports build cost and measured payback separately. The batch ranges are not confidence intervals; setup excludes shared input preparation; a warm median does not measure tail latency or a rebuild under updates.

## How many histories rule out every search?

**At most $2^{q+1}$ with a common probe toll and terminal motion on a
line**, and sometimes every one is necessary. Each history has a key
$x$ and a nonempty closed interval of acceptable actions. One policy
gets at most $q$ truthful probes $x<g$ at fixed sites with nonnegative
fees. Pay distance, including the last leg, and fees within budget $B$
on each path. Equal keys give identical replies and must share an action.
A witness rules out every policy on its subset with the same finite menu.

**Which first sites share a witness?** At head $a$ write
$c(g)=|a-g|+\operatorname{fee}(g)$. Scan the affordable sites in ordered
chains on which $c(g)+g$ is nondecreasing and $c(g)-g$ nonincreasing.
Equal fees always give a chain; if probe travel is free, use equal
fees without the distance test. Recompute from the new head at each
reply, keeping the entire menu and its original tariffs.

A failed left child at $g$ supplies a witness all of whose keys are
below $g$. It still goes left at each later chain site $h$. If there
were a winning continuation there, skip its forced probes and go
directly from $g$ to its first informative site $u\le g$. The bill
through arrival there satisfies $c(g)+g-u\le c(h)+h-u$; the fee at
$u$ and the rest of the policy are unchanged. Skipping cannot add
reads or fees. Thus the left witness excludes the later tail. A failed
right child at $h$ excludes the earlier tail by $c(h)-h\le c(g)-g$.
With free probe travel the shortcut uses only the equal first fee.

**Terminal motion.** At any head intersect the action intervals with
the reachable interval. A single unreachable row rules out even a
detour; otherwise a failed direct action has a disjoint extreme pair.
For a first site $g$, intersect each row with
$[g-(B-c(g)),g+(B-c(g))]$. The greatest lower and least upper action
ends give the entire individual reachability filter. The two ends of
the reachable interval move monotonically along a chain, so surviving
sites are consecutive within it. On any surviving site a failed child
cannot have a common action: if it did, its intersection would meet
the reachable interval, since each row does. The same holds for its
retained witness. A winning continuation must therefore split that
witness, justifying the shortcut even with a paid final leg.

**Free terminal actions.** Stop whenever a common action exists. Any
failed child witness has no common action and must split. On the last
probe all affordable sites form one group, regardless of fees: a
failing reply contains a leaf obstruction, which still gives that
reply at every site in its tail and cannot be split again.

**Pack the tails.** Try the left child first. Two wins give a policy.
At the first left failure keep its witness and the preceding right
failure; if there is no left failure, keep the last right failure.
With terminal motion, use the extreme pair for a missing tail (or
when the filter removes the whole chain). With two retained tails,
no filtered site lies between their endpoints. With at most $r$
chains this multiplies the child bound by at most $2r$ and still
rules out stopping. Sites too expensive to visit stay unaffordable
after deleting rows. At depth zero or with no affordable sites,
keep only a direct-action obstruction.

For a line with a common toll there is one chain per turn and the
leaf bound is two, giving $2^{q+1}$. From 3 with toll 1 and budget 3,
keys 0 and 3 needing positions 3 and 2 can be served via site 2.
Site 1 induces the same split but leaves too little time to return
to 3. Without travel and with all cuts available, take longest
compatible prefixes of whole key groups. These minimize the number
of leaves: deleting the first greedy prefix leaves at most all but
the first block of any partition. Balance their boundaries if at
most $2^q$ leaves suffice; an incompatible key tie cannot be split.

**Sharpness.** Put $k=2^q$. Give successive distinct keys the pairs of intervals
$[i-1,i],[i+1,i+2]$ for $i=1,\ldots,k$, with all separating cuts and
ample travel budget. Every pair needs its own internal cut. Delete
either member of pair $i$ and cut only inside the other pairs. In the
block containing the survivor, the preceding right interval and following
left interval both contain $i$ and $i+1$ when present. Choose the one
the survivor accepts. All other blocks also intersect, so $k$ leaves
suffice.

The [replay](../../../tests/research_witnesses/ordered_trip.rs) checks
each returned policy on every key and tries sites and terminal positions
independently on each failed subset. Run
`cargo test --locked --offline --test research_witnesses ordered_trip`.

### When do safe terminal actions need more than pairs?

**With free convex terminal actions in $\mathbb R^m$, the sharp bound
is $(m+1)2^q$.** Helly's theorem gives a leaf obstruction of at most
$m+1$, including for sparse fixed sites with common line travel and a
constant toll. The tails proof uses that whole obstruction, not an
incompatible pair. A complex correction with its conjugate forced
has two real coordinates, so triples can be necessary. This uses
continuous convex actions, not a lattice or a charged final trip.

**Sharpness in every dimension.** For $k=2^q$, order $k$ blocks of
$m+1$ halfspaces in coordinates $(x,y)$, where $y$ has $m-1$ entries.
Block $i$ starts with $x\le mi$, followed by the $m$ constraints
$x+L_j(y)\ge mi+1$ for the forms
$(L_1,\ldots,L_m)=(y_1,\ldots,y_{m-1},-\sum_j y_j)$.
Their sum forces $x\ge mi+1$, so every intact block forces its own
internal cut. The $k$ cuts cannot fit into $k$ leaf blocks.
Delete one member of block $i$ and cut after the leading halfspace of
each other block. A normal block between cuts can take $x=mj+1$,
$y=0$ for the lower constraints of block $j$ and the next cap.
The merged block around the deletion can take $x=mi+1$, $y=0$ if its
cap was removed. If a lower constraint was removed, take $x=mi$ and
assign its missing form $-(m-1)$ and the others $1$. Those values sum
to zero and are realized by the given forms. The preceding block's
lower constraints and next cap still hold when present. Thus every
one-history deletion succeeds at the original depth; for motion,
post those cuts and allow enough budget for every run of that depth.

The planar family can use **equal-radius disks**. Scale $y$ by
$3/4$, giving unit inward normals $(-1,0)$ and $(3/5,\pm4/5)$.
Relax the three bounds by $1/10$ in unit-normal coordinates. An
intact block still requires $x\le2i+1/10$ and $x\ge2i+5/6$.
For each relaxed halfspace $n\cdot p\ge b$, place its disk center at
$(b+R)n$. It stays inside the relaxed halfspace, and contains a
strict feasible point $p$ whenever

$$R\ge\frac{\|p-bn\|^2}{2(n\cdot p-b)}.$$

Choose one radius above the maximum over the finitely many
point/constraint pairs used in the deletion argument. Each intact
triple stays impossible and the same deletion plans still work.

The [referee](../../../tests/research_witnesses/ordered_convex.rs)
tries affordable sites and both truthful replies without the tail
argument. For disks it checks centers and pairwise circle intersections,
not the exhibited deletion points. Run
`cargo test --locked --offline --test research_witnesses ordered_convex`.

### Can the final move defeat every small failure witness?

**Yes, even with one truthful probe and a constant toll.** Keep the
ordered sites and starting head on a line, but put the legal terminal
actions in a plane and charge Euclidean distance to the action.
Unlike [terminal motion on a line](#how-many-histories-rule-out-every-search)
or planar actions with a free final move, the witness size at an exact
budget is unbounded.

For $n\ge1$, start at $(0,0)$ and post sites $(i,0)$ for $1\le i\le n$.
Site $i$ separates ranks below $i$ from the rest. Set $B=4n+4$ and
total budget $B+t$ for constant toll $t\ge0$. Rank $0$ permits only
the origin, rank $j$ for $1\le j\le n$ permits $x+By\le2j-1$, and
rank $n+1$ permits $y\ge1$.

Rank $0$ and rank $n+1$ rule out direct action. After querying $i$,
its upper reply includes $i$ and $n+1$, so $y\ge1$ and
$x\le2i-1-B$. The final displacement has horizontal magnitude at
least $B-i+1$ and nonzero vertical magnitude. The entire trip
therefore costs strictly more than $B+t+1$, even along the best route.

* Delete rank $0$: go straight to $(1-B,1)$. It serves every
  remaining rank and lies within distance $B$.
* Delete rank $n+1$: act at the origin.
* Delete rank $i$ in $1,\ldots,n$: query site $i$. Return to the
  origin on the lower reply, at total cost $2i+t\le B+t$. On the upper
  reply go to $(2i+1-B,1)$. This serves all surviving upper ranks and
  the last leg has length $\sqrt{(B-i-1)^2+1}\le B-i$.

The menu and budget never change. All $n+2$ histories are necessary.
With no terminal charge the full set wins at site 1, serving the
lower reply at the origin and the upper reply at $(1-B,1)$.

**At nonzero relative slack, nearby sites share witnesses.** Let
$T>0$ be the total budget, $0<\varepsilon<1$, and let each history
permit a convex terminal set in $\mathbb R^m$. Assume the full support
fails even at $(1+\varepsilon)T$. Keep the fixed truthful sites
ordered by their line coordinates, so lower supports grow and upper
supports shrink along the line. Cover the sites affordable to visit at
$T$ by consecutive groups of diameter at most $\varepsilon T/2$.
They lie within distance $T$ of the start, so at most
$\lceil4/\varepsilon\rceil$ groups suffice.

In each group find the first site with a losing lower reply at the
enlarged budget. Its lower branch contains a witness of at most $m+1$
histories by Helly, applied to the terminal constraints and the
remaining travel ball. That witness still goes lower at every
later site in the group. A winning action there at $T$ would also
have fit at the witness site with slack: shifting the probe by
distance $s$ adds at most $s$ to each travel leg and leaves the toll
unchanged. This contradicts the witness. The preceding site, if any,
has a winning lower reply and hence a losing upper reply. Its
upper witness rules out every earlier site by the same argument.
If there is no losing lower reply, use only the upper witness at
the last site. Keep one more Helly witness for direct action, using
the ball at the start. Their union rules out the full unchanged
menu at $T$ with at most $(m+1)(1+2\lceil4/\varepsilon\rceil)$
histories. Sites unaffordable to visit at $T$ cannot become cheaper
when histories are removed.

For the planar family at zero toll, take $\varepsilon=1/B$. The
enlarged budget still fails and $n+2$ is of order $1/\varepsilon$.
This matches the dependence on slack, not a claim of sharp dependence
on dimension. The argument does not cover nonmonotone site order
or more than one probe.

The [exact replay](../../../tests/research_witnesses/planar_trip.rs)
enumerates all first sites and both replies, comparing squared
Euclidean distances to the terminal regions. It checks both budgets
on the full support, all single deletions, an inclusive deadline, and
the extracted subset with the original menu and budget. Run
`cargo test --locked --offline --test research_witnesses planar_trip`.

## How many fences earn their reads?

Run `cargo run --locked --offline --release --example ordered_lookup -- --adaptive-fences`. After each 256-query block, use its served ranks to choose whether to keep the fences, drop one or add one beside a rank quartile, including the extremes. Start empty; keep at most 15 fences, fetch one new key per review, and favor fewer fences on ties. Score the next block without seeing it first.

A fence ending at $e$ is below the query exactly when $e\le\operatorname{lower\_bound}(q)$, even with duplicate keys. This lets the review price historical comparisons from the saved ranks without rebuilding each candidate. Lookup still compares keys; named roots choose fixed splits, not adaptive fences. Bill fence and lookup comparisons, build reads, and review work separately; peak storage includes both fence arrays during rebuild and the retained ranks.

On the generated 4,096-key edge switch the adaptive arm saves 80,823 comparisons net of two build reads, but does 328,594 analysis operations. Break-even requires less than 0.246 lookup-comparison equivalents per analysis operation. These are operation counts, not timings.

## Do the third charges buy a better lookup?

**Keep the shipped range.** Run `cargo run --locked --offline --release --example ordered_lookup -- --endpoints`. With 256 training queries, choose the cheapest directory and break ties in favor of the earlier action (unity first, old actions before new). Bill each candidate for all 15 loaded fences and its calibration comparisons; bill only the installed cut on future queries. Compare old, add −3, add +3, and add both, at the same four sizes. In addition to the text and missing-key streams, train and serve low, train and serve high, or train low then serve high. These edge streams cycle over an end 1/64 of the keys. The best cut in hindsight is a reference, not a chooser. Do not infer elapsed time from reads.

Five integer charges in two orientations give nine named actions after merging unity. Adding either endpoint gives eleven; adding both gives thirteen. They are menu counts, not the full range of real actions. On $r>0$, $Q(r)=r^2-1/r$ increases strictly onto the reals and $Q(1/r)=-Q(r)/r$. At +3, $r=2\cos(\pi/9)$, so $1/r$ has the already-supported charge $-3/r$. Opposite orientation at that charge reproduced both +3 directories at all four sizes; it need not give identical binary64 logs. At −3 the factors are about 0.322185 and 3.103803, outside the old range $[0.453398\ldots,2.205569\ldots]$. Only −3 adds a real action. See [other meanings of three](../cameras/algebra-atlas.md#what-could-the-missing-3-and-3-mean).


On 4,096 keys trained and served low, the negative endpoint saves 14,603 future reads for 6,830 extra setup reads. With the same training and a switch to high keys it adds 24,453 total reads. These edge controls are grounds for a specialist with persistent edge traffic, not a general extension of the menu.

### Why eight outer-wing steps suffice in real arithmetic

The [example projection](../../../examples/ordered_lookup/extended.rs) tries finite charges in $[-3,3]$. It delegates $[-2,2]$ bit for bit to the [library constructor](../../../src/cubic.rs), which accepts only that interval. The [library bound](../../proofs/cubic.md) uses the seed $1+q/3$, zero at −3, and does not extend to the wings.

Substituting in $Q$ gives $1/4<R<1/2$ on $[-3,-2)$, and $8/5<R<2$ on $(2,3]$. Start at the right endpoint $x_0$ of each bracket. For $f(x)=x^3-qx-1$ and $R\le x\le x_0$,

$$N(x)-R=(x-R)^2\frac{2x+R}{3x^2-q}.$$

The denominator is at least 2 on the negative wing and greater than 5 on the positive wing: at the root it is $2R^2+1/R$ and it increases to the right. The positive error multiplier is at most $3/4$ and $6/5$, respectively. Since $f(x)\ge0$, Newton steps stay above $R$ and do not increase $x$. With $e_0<2/5$, $e_8\le(5/6)(12/25)^{256}<2^{-256}$ in **exact arithmetic**, not a binary64 error bound.

### What was checked after rounding?

The reference was computed independently of Morph. For each nonzero binary64 charge $q$, bisect $r^3-qr-1$ with exact dyadic arithmetic on $[1/4,2]$ until the bracket is at most $\min(1,|q|)\,2^{-128}$ wide. Evaluate $\ln r$ at both endpoints in 420-digit decimal arithmetic. Round each endpoint's log, factor and reciprocal to binary64 and keep the row only if they agree. For either signed zero charge, use the same signed zero for the log and one for both factors.

Run `cargo test --locked --offline --test ordered_lookup_scale -- --nocapture`. The 30 [independent reference rows](../../../examples/ordered_lookup/scale_reference.txt) cover both orientations, endpoint neighbors on both sides of the old limits, the new ends and their inward neighbors, fractional wings, signed zeros and tiny normal and subnormal charges. The worst observed difference is one binary64 step each for log and factor, on both the shipped range and the wings (test allowance: eight steps). The test also checks the old log bits across 4,097 grid points and rejects the first values outside ±3, infinities and NaN. This is not an all-input rounding or monotonicity guarantee.

On the old interval the solver takes `ln_1p` of the displacement: at $10^{-300}$ the log survives though the factor rounds to one, while at the smallest nonzero binary64 charge even the log vanishes. On the wings the computed root is far enough from one to take its log directly. Reciprocation negates that same log exactly; two independently rounded factors need not multiply to one.

## Can prices hide every small failure?

**Yes. Two truthful comparisons can fail on $2n+2$ histories and succeed
on every proper subset**, for any $n\ge1$. Only the price changes from
site to site. After the comparisons, choose one integer action legal for
every history still possible. Minimize the largest bill over all replies;
the second comparison is optional and may depend on the first.

Order the histories $P,L_1,\ldots,L_n,C,R_1,\ldots,R_n$. The only tests
ask whether the hidden rank is at or beyond a posted cut.

| History | Legal actions | Cut just before it | Fee |
| --- | --- | --- | --- |
| $P$ | $-1$ only | — | — |
| $L_i$ | $[-1,i-1]$ | $g_i$ | $i$ |
| $C$ | $[0,n]$ | — | — |
| $R_j$ | $[j,n]$ | $s_j$ | $n+1-j$ |

**Follow the replies of $C$.** The pairs $(P,C)$ and $(L_h,R_h)$ for
$1\le h\le n$ each have disjoint action sets. Until a comparison splits a
pair, both members give the same replies as $C$, which lies between them
or is an endpoint. Thus this *one path* must split every intact pair.
A $g_i$ splits the first pair and the $i-1$ pairs with $h<i$; an $s_j$
splits only the $n+1-j$ pairs with $h\ge j$. Neither can discharge more
obligations than its fee. This works in either order, even with more
comparisons. If $C$ is absent, follow its hypothetical replies up to a
leaf or the first empty branch: no intact unsplit pair can remain there.
Up to and including that last comparison a real history incurs the bill.

The exact price is **$n+1$**: use $g_i,s_i$ in either order, stopping on
the outer branch. Left, middle and right admit $-1,i-1,n$ respectively.
Delete any one row **without moving or repricing any cut**. Exactly one
obligation disappears and price **$n$** suffices:

* Without $P$ or $C$, use $s_1$. The left accepts $0$ or $-1$ respectively,
  and the right accepts $n$.
* Without $L_i$ or $R_i$, use $g_i$ and, on its right, $s_{i+1}$.
  The middle now accepts $i$ or $i-1$ respectively. At $i=n$ omit the
  second test; that middle extends to the end.

So a budget of $n$ fails only on the full set. At $n=3$ without $L_1$,
$g_1$ and $g_2$ even induce the **same split**. On the right both need
at least the price of $s_2$, namely two. The totals are three and four:
moving the first cut right can lose a feasible right branch. At a flat
unit fee both totals are two.

**Charge for travel too.** Start at rank zero ($P$), put each cut at
its row's original rank, pay one per edge and multiply every fee by
$M=2n+2$. The terminal action is still free. Each deletion policy above
moves only forward, at most $M-1$ edges, so budget $Mn+M-1$ suffices.
The full set needs at least $M(n+1)$ in fees alone. Its cheapest trip
visits $g_1$ then $s_1$, reaching rank $n+2$, the first possible right
cut. Reversing those tests adds $n+1$ edges on the middle branch.

The [policy replay](../../../tests/research_witnesses/probe_tariff.rs)
tries every first cut, independent continuations and immediate action:
`cargo test --locked --offline --test research_witnesses probe_tariff`.

### What if only a few probe prices occur?

**For interval actions with no terminal charge, $r$ fee tiers suffice
for a bound of $4(2r)^{q-1}$ when $q\ge1$.** The last read uses one
group and a pair per tail. Earlier turns need at most $r$ chains
each; with no affordable site, an incompatible pair suffices. With
other free actions replace the leaf pair by their actual obstruction
bound (for convex sets, $m+1$). With terminal motion the last read
still needs the reachability filter and its ordinary chain count.

The effective chain count can be smaller than $r$. From 0 post
sites $g=1,\ldots,9$ at fee $10-g$, so every first site costs 10:
at depth two the bound is eight rather than 72. Ten distinct
singleton actions fail, and the replay checks the smaller subset
against every legal policy. But from 0
with sites $(1,0),(2,1),(4,1)$ (position, fee), keys $0,3,4$ with
distinct required actions cost five via 1 and six via 2. The right
reply is identical; moving its failure at site 2 to site 1 would
be wrong, precisely because $c(g)-g$ increases. With free probe
travel the arbitrary-price deletion family above needs all $2n+2$
histories at depth two with $n$ fees.

The [replay](../../../tests/research_witnesses/probe_price_levels.rs)
compares extracted witnesses and winning decisions against the
unpruned tariff policy search. It checks sparse and noncontiguous
price groups and a trip that needs a different fee on its second
test. Run `cargo test --locked --offline --test research_witnesses probe_price_levels`.

### How many histories prove an overspend beyond tolerance?

**For two probes, order $1/\varepsilon$ is necessary and sufficient.**
If every policy costs **more** than $(1+\varepsilon)B$, some subset
already costs more than $B$, with that many histories in the worst
case. Here $B>0$, $0<\varepsilon<1$, and the same line, sites, starting
head and free terminal action apply to every subset.

Drop fees above $(1+\varepsilon)B$ and round the rest **down** to
multiples of $\varepsilon B/2$, including zero. Keep travel exact.

* A rounded win at $B$ gives the same actions on the same replies at
  true cost at most $(1+\varepsilon)B$: at most two fees increase,
  each by less than a step. An immediate action still costs zero.
* A rounded loss at $B$ gives a witness losing at $B$ with the original
  fees too. No dropped site could help there. Only
  $1+\lfloor 2/\varepsilon\rfloor$ rounded prices can start within
  budget. The preceding bound uses at most eight histories per price
  (two incompatible rows suffice if no site can start).

In fact only **first** fees need rounding. Use step $\varepsilon B$
there and exact prices for the second test. The same shortcut applies
within each first-price group, and the one-read proof needs only the
set of affordable continuations, not equal prices. This gives the
smaller bound $8(1+\lfloor 1/\varepsilon\rfloor)$.

For the reverse bound, the priced trip above has budget
$B=2(n+1)^2-1$ and full cost $B+n+3$. Since $2n(n+3)>B$, taking
$n=\lfloor 1/(2\varepsilon)\rfloor$ for $\varepsilon\le1/2$ forces a
loss even with slack, yet every single deletion fits $B$. For larger
tolerances even a pair of incompatible rows with no cut needs both.
Nearly equal fees alone give no such guarantee at **exact** budget:
add $K$ to each fee in the travel-free example and $2K$ to budget $n$.
The full middle path must pay for at least two tests and still exceeds
budget. Every deletion uses at most two. The price ratio
$(K+n)/(K+1)$ can approach one for any chosen $n$.

**Inside the gap either outcome is possible.** Start at 0 with ranks
0, 2, 4 needing different actions. Post cuts at 2 and 4, both priced
11. Travel costs four on the cheapest two-test route. With $B=20$ and
$\varepsilon=2/5$ the rounded bill is 20, but the true bill is 26.
Raise the second fee to 13: the rounded bill now fails at 24, yet the
true bill 28 fits the enlarged budget exactly.
[Replay both bills and the physical deletions](../../../tests/research_witnesses/probe_slack.rs):
`cargo test --locked --offline --test research_witnesses probe_slack`.
