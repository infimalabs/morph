# Does tuning the cut make ordered lookup faster?

The [replay](../../../examples/ordered_lookup.rs) checks every answer against `slice::partition_point`: return the number of keys strictly less than the query, including misses. Run `cargo run --locked --offline --release --example ordered_lookup`.

Keys are eight-byte big-endian windows sampled from [synthetic field records](../../../examples/support/snapshot/field-records.txt), not captured reports. The 846 equipment reports mix repeated fields with distinct tags, variable lengths, blank lines and a final line without a newline. A planted calibration checkpoint gives the priced search a known answer; a separate manual-review marker tests whether a time-based sampler retains a rare event.

Train on the first 16 KiB; serve either its first 8 KiB or the 8 KiB after training. The replay checks for matching 80-byte passages. The absent-key control samples successors not in the dictionary. The named splits use 15 fences and 17 offsets (256 bytes); the trained split halves query mass instead of key count. The first-byte index uses 257 offsets (2,056 bytes). These costs exclude shared keys.

The command times seven warm batches per method and reports build cost and measured payback separately. The batch ranges are not confidence intervals; setup excludes shared input preparation; a warm median does not measure tail latency or a rebuild under updates.

## How many histories rule out every search?

**At most $2^{q+1}$, and sometimes that many are necessary.** The
operator need not identify the key. Each possible history has a fixed
key $x$ and a nonempty closed interval of acceptable final positions.
One policy must reach an acceptable position for each history, using
only the replies to at most $q$ truthful comparisons of the form $x<g$.
Histories with equal keys always travel together.

Start at $a$ on a line. Pay distance travelled, including the last trip
to the chosen position, and a common nonnegative toll $c$ per question.
Meet the same budget $B$ on every branch. The finite set of allowed
sites $g$ stays fixed even when testing a subset of histories. Passing
a site has no effect. A failure witness is a subset on which **no**
such policy succeeds, not just the histories missed by one search.

**Free comparisons.** With all cuts between distinct keys available and
no cost constraint, a leaf serves a contiguous block whose intervals
intersect. Take the longest such prefix of whole key groups, then repeat.
This minimizes the number of blocks: deleting the first greedy prefix
from any partition leaves at most all but its first block. An impossible
single key has two disjoint intervals. Otherwise, up to $k=2^q$ blocks
fit by balanced search on their boundaries. If more are needed, each of
the first $k$ failed extensions gives two disjoint intervals forcing a
cut between their keys. Those $k$ ranges of cuts are disjoint, so these
at most $2k$ histories still require too many leaves.

**Travel.** With no reads, intersect the action intervals and
$[a-B,a+B]$. Failure needs at most two histories: the greatest lower
end exceeds the least upper end. If a single history is out of reach,
no detour helps. Otherwise a failed immediate action gives a disjoint
pair. For $q>0$, keep only first sites satisfying, for every interval $I$,

$$|a-g|+c+\operatorname{dist}(g,I)\le B.$$

Each constraint cuts out an interval by convexity. The histories with
greatest lower and least upper ends already impose the whole filter.
Those two alone suffice if no site remains and immediate action fails.

At a retained site $g$, suppose the left branch fails. Take its
inductive witness of at most $2^q$ histories using the budget left
there. Each interval meets the range immediately reachable from $g$.
Thus two intervals in the witness must be disjoint, or all would share
a reachable position. This also rules out acting without a probe.

That witness defeats **every** first site $h\ge g$. All its keys still
go left. A winning continuation from $h$ would have to split them.
Skip the initial probes with forced replies and go directly from $g$
to the first informative site $u$, necessarily $u\le g$. The shortcut
costs no more:

$$|a-g|+g-u\le |a-h|+h-u.$$

Replay the remaining policy from $u$, including the final trip. This
would win from $g$, a contradiction. Right failures likewise exclude
every smaller first site.

Scan retained sites in order, trying the left branch first. Two wins
give a policy. At the first left failure combine its witness with the
preceding right failure. No discarded site lies between those sites.
If there is no predecessor, or every site fails right, use the extreme
pair from the filter for the missing side. Each side costs at most
$2^q$ histories. The argument uses the filter: from 3 with toll 1 and
budget 3, keys 0 and 3 requiring positions 3 and 2 can be served via
site 2. Site 1 asks the same question on these keys but leaves no time
to return to 3.

**Sharpness.** Give successive distinct keys the pairs of intervals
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

**With $q$ truthful ordered probes and convex legal actions in
$\mathbb{R}^m$, failure can require $(m+1)2^q$ histories.** That is also
an upper bound. Every final branch needs one action in the intersection
of its histories' sets. Helly's theorem bounds a witness to an empty
intersection by $m+1$ histories. A complex correction with its conjugate
forced has two real coordinates, so triples, not pairs, are the general
bound for one branch. These are continuous actions, not a lattice or a
nonconvex menu.

With freely chosen cuts, take longest compatible prefixes. If the next
history makes an intersection empty, at most $m+1$ histories certify
the need for a cut in their rank span. Those spans are disjoint across
failed extensions. A policy of depth $q$ has at most $2^q$ terminal
blocks, and any partition into that many consecutive compatible blocks
can be implemented by a balanced tree of cuts. If even the greedy
partition needs more, keep the first $2^q$ certified spans. This
argument starts with nonempty action sets; an empty set alone witnesses
failure.

The bound also holds with sparse fixed sites, common line travel and a
constant nonnegative probe toll, **without terminal travel**. Stop if
one action works. Otherwise apply the leaf bound at depth zero or if
there are no affordable first sites. At greater depth scan affordable
first sites in order using the same left-then-right test as above. A
failed left child at $g$ supplies at most $(m+1)2^{q-1}$ histories.
They all still go left at any later first site $h$, and no direct
action works on them. A winning continuation there would therefore
have a first informative cut $u\le g$. Prune the forced replies before
$u$ and shortcut to it from $g$. The inequality above bounds travel,
and pruning never increases the toll or read count. Thus the child
witness excludes every later first site. Right witnesses exclude the
opposite tail. The two adjacent failed tails cover the affordable
sites; if one failure is at an end, one tail suffices. A subset
cannot make an unaffordable first site cheaper. No reachable terminal
region has been added to the convex intersection in this argument.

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

**With $q\ge1$ truthful probes and $r\ge1$ distinct site prices, any
failure on a line has a witness of at most $4(2r)^{q-1}$ histories.**
Keep the original cut sites, prices, line start and budget when removing
histories. Charge the distance moved and the posted fee; a common
terminal action may be taken immediately at no travel cost. Each
history permits an interval of actions. This is a sufficient bound,
not a sharp exponent. With no affordable first site, two incompatible
histories witness failure.

With one read, each pair with disjoint action intervals forces a cut
strictly after the earlier rank and at or before the later one. Those
cut constraints suffice: each resulting side has pairwise intersecting
intervals, hence a common action. The latest lower bound and earliest
upper bound are certified by two pairs. If no affordable site meets both
bounds, retain those pairs. If there are no disjoint intervals, act
without a read.

With more reads, group the affordable first sites by fee, in physical
order within each group. Fix two sites $g_1<g_2$ of the same fee. If
the left reply at $g_2$ has a winning continuation, restrict its
policy to the smaller support left of $g_1$. Omit forced tests before
the first still-informative cut $u$: both replies there are possible
only for $u<g_1$. If none remains, act immediately. The shortcut costs
no more in travel: from the starting head $a$,
$|a-g_1|+g_1-u\le |a-g_2|+g_2-u$, and omitted tests had nonnegative
fees. The rest of the policy uses its original sites. Thus a losing
left reply at a site certifies the entire later tail of its price
group, even if the witness removes other histories. A losing right
reply certifies the earlier tail by the mirror argument.

In a losing group, find the first site with a losing left reply. Keep
a recursive witness for that reply and for the losing right reply at
the previous site, when present. If every left reply wins, keep just
the losing right reply at the last site. These at most two witnesses
cover the group, even when other-priced sites fall between them.
Recursive policies still have the entire original site menu, not just
the parent's fee group. The calls decrease the remaining read count;
their union has at most $2r$ times the previous bound and still
rules out immediate action, since each child witness retains an
incompatible pair. This gives the stated bound from the one-read
case.

Linear growth in $r$ really is needed at depth two: the preceding
minimal failure has $n$ price levels and requires all $2n+2$ histories.
Grouping unlike prices is not sound: in the deletion of $L_1$ the
same right reply is feasible after $g_1$ but not after $g_2$ at
budget $n$. Setting the two sites to equal prices is a different
problem; with all prices one and no travel, two tests suffice.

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
