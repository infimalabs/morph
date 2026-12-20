# What can unnamed marks tell us about a hidden loop?

Before there is a test, “nothing” and “one undivided whole” both give
an empty record. That does not identify an empty set with a singleton.
Presence, timed silence, or a clock would already be a test. With no
such test, even processing the record with independent coins cannot
separate the descriptions. Now supply a nonempty finite set of marks
and a test of whether two marks are the same. A singleton gives one
possible answer to that comparison, not zero underlying marks.

## When is a third mark forced?

Give a rule three interchangeable slots. Every two entries, even two
equal ones, must have exactly one completion. Renaming all marks by
any permutation must leave the rule unchanged. **The only possibilities
are one mark, or three marks with legal triples all equal or all
distinct.** Equal inputs cannot produce an unlike output.

To see why, sort the triples by equality pattern. Each pattern is
accepted in full or not at all. If exactly two equal were legal, a
pair of different marks could be completed by repeating either one.
That gives two answers, so this pattern is forbidden. An equal pair
must now complete by repeating its mark. A distinct pair can only
complete with a third mark. All remaining marks are interchangeable,
so there must be exactly one of them. The one-mark case has only the
all-equal triple.

This is the three-point [Steiner quasigroup](https://arxiv.org/abs/1411.5194):
write $x*y$ for the completion. The extra hypothesis here is invariance
under **every** renaming, not just the algebra's own symmetries. Once
one mark is chosen as $0$, assign the others $1,2$ in either order.
Then the triple equation is $x+y+z=0\pmod 3$, and the usual addition
is $x+y=0*(x*y)$. Choosing the origin makes addition possible in
these coordinates; it leaves the sign of the unit arbitrary. Changing
both choices gives $x\mapsto\pm x+c$, all six renamings. None of this
assumes the [coherent regrouping law](after-discard.md#what-can-an-exchange-reveal-about-a-repeated-split).
In fact, completion itself need not associate: $(0*0)*1=2$ but
$0*(0*1)=1$.

**Change just one assumption.** At two marks, drop invariance under
global renaming: the anchored even-parity triple completes any pair
uniquely, but exchanging the two marks sends `000` to the illegal
`111`. Keep invariance and change arity instead. Two slots can require
opposite marks. Four slots can work on either two or four marks:
permit four equal or two pairs on both alphabets, and also four distinct
on the four-mark alphabet. Three equal complete with that mark; a
pair and a singleton complete with the singleton. With three distinct
on the four-mark alphabet, only the missing mark completes the word.
The third mark is forced by the original hypotheses, not by a binary
choice, by symmetry alone, or by a physical process.

## Which boundary reading can expose the loop?

**Predict before seeing the third port.** Join triples by requiring the
same mark at both ends of each wire. Compare one triple with three
leaves against a triangle with one leaf per vertex. Sample uniformly
over complete legal assignments, including the hidden wires. The
boundary observer knows the port names but can only compare marks.
Every two-port reading has the same law in both setups. Can exactly
two of the three marks agree?

**On the triangle, yes, with probability $2/3$; on the star, never.**
In fact the named two-port marginals would both be uniform, even if
names for the marks were supplied. The star has nine legal boundary
words, each with one filling. Any two marks force the third. The
triangle has all 27 boundary words, each with one filling, including the
18 words with exactly two equal. An observed repeated pair with a
different third mark rules out the star under this sampling rule; the
absence of that pattern on a finite sample does not rule out the triangle.

**What wiring changes.** Let $v$ be the number of trivalent vertices
and $e$ the number of internal wires. The internal graph is connected;
there is at least one leaf. Write $b$ for the sum of leaf marks
incident to each vertex and $u$ for the vector of wire marks. Over
$\mathbb F_3$ the equations are $Iu=-b$, where the unsigned incidence
matrix $I$ has a column with a one at each endpoint (two at the same
vertex if a wire uses two slots there). Use the usual
[unsigned incidence rank argument](https://www.cs.cmu.edu/afs/cs/user/glmiller/public/Scientific-Computing/F-07/RelatedWork/GodsilRoyle163-179.pdf)
(Godsil and Royle, §8.2), here over the three-element field: a row
multiplier in the left kernel must change sign across every wire.
In a connected bipartite graph only one scalar is free. An odd cycle
requires that scalar to be its own negative, hence zero here. This
gives the entire boundary law:

| Interior | Legal boundary words | Fillings per legal word |
| --- | --- | ---: |
| Bipartite | Sum of leaf marks on one side equals the sum on the other | $3^{e-v+1}$ |
| Contains an odd cycle | All words | $3^{e-v}$ |

The left-kernel condition is sufficient as well as necessary by rank;
all nonempty solution sets are translates of the same kernel. The
bipartite condition uses the signed leaf sum modulo three, not selected
mark names: any global renaming preserves the local equations. If there
are $\ell$ leaves, there are $3^{\ell-1}$ legal words in the bipartite
case (one leaf is determined by the others), and $3^\ell$ in the odd case.
Each case is uniform on its support. This counts **fillings**, not
weights assigned by the observer, and assumes no dynamics of sampling.

**A loop that no boundary reading exposes.** Give a square one leaf
per vertex, with ports $1,2,3,4$ in cyclic order. Compare a tree of
two joined triples with ports $1,3$ at one and $2,4$ at the other.
Both impose $b_1+b_3=b_2+b_4\pmod 3$ on the four leaf marks.
The square has three fillings where the tree has one. Normalization
removes that factor, so even the full named boundary table ties, and
therefore every equality-only reading ties too. Changing how whole
assignments are sampled would be a different model.

**Binary control, same wiring.** With the anchored even-parity triple,
plus and minus coincide over $\mathbb F_2$. The left kernel is the
constant row for *every* connected interior. The boundary has even
parity and there are $2^{e-v+1}$ fillings for each legal word. The star
and triangle now give the same four even boundary words with probabilities
$1/4$ each, despite the triangle having two fillings per word and the
star one. The loop distinction relied on the rule, not the drawing.

Run `cargo test --locked --offline --test research_witnesses unnamed_marks`.
The [exact replay](../../../tests/research_witnesses/unnamed_marks.rs)
enumerates relations by equality patterns, then independently counts
all assignments on the four wirings using literal local tests. The
finite replay checks the examples; the sign-change argument covers the
stated family. No geometry or physical emergence is inferred.

## When does a repair bill measure distance?

**The square costs two; the joined tree costs zero.** Start from any
legal filling and change ports $1$ and $3$ by opposite nonzero amounts
modulo three. Keep the naming of the marks fixed between readings. The
only new report is the smallest number of internal wires whose final
marks differ, or “impossible.” Leaf changes are prescribed and free.
The two networks still tie on every passive boundary reading.

**On a bipartite interior, test compatibility first.** Write $s_v=\pm1$
for the two sides, and let $a,b$ be the attachments of the edited leaves.
The changes $\delta_a,\delta_b$ must satisfy
$s_a\delta_a+s_b\delta_b=0$: opposite changes on the same side, equal
changes across sides. Subtract the opening equations from the closing
ones. Multiplying each vertex equation by $s_v$ cancels every changed
wire when summed within any connected component of changed wires,
including isolated vertices. For distinct $a,b$, the nonzero leaf
changes must therefore lie in the same component. That component
contains an $a$–$b$ path, so the bill is at least their graph distance.

To attain the bound, add $-\delta_a$ to the first wire of a shortest
path and alternate its sign along the path. At each intermediate
vertex the changes cancel. The last wire cancels $\delta_b$ exactly
when the compatibility check passes. This repairs any opening; no
ordering of edits or legal intermediate state is required. If both
leaves attach to one vertex, opposite changes already cancel there
and the bill is zero. Equal nonzero changes there are impossible in a
bipartite interior. A global renaming $x\mapsto\pm x+c$ multiplies both
changes by the same sign and leaves the set of changed wires unchanged.

**The whole bill table need not reveal the wiring.** Cut one edge of
$K_{3,3}$ and one edge of the cube, leaving a port at each cut endpoint.
The remaining graphs have six and eight vertices, respectively, but
both give just the three equally likely words with the two marks
equal. In both graphs the attachments are on opposite sides and now
three wires apart: there is a four-cycle through the removed edge,
and a shorter route after removing it is impossible. Both bills are
three for equal nonzero changes and infeasible for unequal changes.
Knowing every allowed two-port minimum and the full passive law still
cannot separate these interiors.

**An odd cycle can absorb an edit without sending it to the other
port.** The unsigned wire matrix is the all-negative case of
[signed incidence](https://people.math.binghamton.edu/zaslav/Tpapers/mts.pdf)
(Zaslavsky, §IV, Theorem IV.1). In a changed component with just one
edited leaf, the same cancellation argument rules out a bipartite
support. A triangle can absorb a leaf change $\delta$ at one corner:
add $\delta$ to its two incident wires and $-\delta$ to the third.
At the corner the total change is $3\delta=0$, and at the other two
vertices the wire changes cancel. This costs three on the triangle;
a smaller changed component there would be bipartite.

Join two triangles by a five-wire path, with one fixed leaf at each
intermediate vertex. Put the edited port on each triangle one edge
away from the path endpoint; put a fixed leaf at each remaining
corner. The edited ports attach seven wires apart. Equal nonzero leaf
changes can be repaired along that seven-wire route, but repairing
each triangle separately costs only six. Any support joining the
attachments costs at least seven. A support keeping them apart needs
an odd cycle in each of their components, hence at least six. The same
six-wire minimum holds for any longer connecting path and either
choice of nonzero changes. The bill counts all changed wires, not
how far anything moved: the minimizing repair need not even connect
the edited ports.

Run `cargo test --locked --offline --test research_witnesses unnamed_marks`.
The [replay](../../../tests/research_witnesses/unnamed_marks.rs)
minimizes over literal legal closing fillings, counting unequal wires
against each opening on the small bipartite examples. It also checks
the two-port boundary tables, the one-edit triangle and the two edits
on the seven-wire separation. These are finite controls; conservation
and the explicit repairs give the family claims.

## Can one comparison reveal routes and bottlenecks?

**At a fixed test rate, the changed-boundary pass probability divided by
the unchanged-boundary pass probability is a connectivity probability.**
At the two ends of the rate range, different powers reveal the shortest
route length and the smallest number of wires that can separate the ports.
Neither power tells the reader where those wires are.

Use a finite connected bipartite interior with three slots per vertex.
Prepare two independent uniform legal fillings with fixed compatible
boundary words. In the baseline both words are the same. In the other
arm change just two leaf marks in copy two, nontrivially but with no
change to the signed sum. Call their attachment vertices $s,t$. Use the
same mark frame for both copies. Independently test each internal wire
for equality across copies with probability $1-w$. Keep one bit per
trial: did every tested wire agree? Include trials with no tests. Write
$G_0$ for the baseline pass probability and $G$ for the edited one.

### Why independent tests do not give independent links

Sign the vertex equations by the two colors, turning the unsigned
incidence matrix into an oriented one. The difference of the two
fillings is uniform on the solutions with zero demand in the baseline
or opposite nonzero demands at $s,t$ in the edited arm. Indeed, every
solution difference translates the first set of fillings bijectively to
the second. Both arms have $K=3^{m-n+1}$ possible differences for $n$
vertices and $m$ internal wires.

Let $A$ be the untested wires and $k(A)$ the number of components of
$(V,A)$, **including isolated vertices**. All differences must vanish
outside $A$ to pass. On $A$ they have $3^{|A|-n+k(A)}$ solutions if the
demands sum to zero on each component, and none otherwise: orient a
spanning forest, and all nonforest values are free while the forest
values are determined by working in from its leaves. Zero demands
always qualify. The opposite nonzero demands qualify exactly when
$s,t$ are connected; for coincident attachments they cancel without any
untested wire.

So, although $A$ is an independent sample *before* the comparison,
conditioning on a baseline pass reweights it by its number of allowed
differences divided by $K$. In the quotient $R=G/G_0$, the common
normalization cancels. The weights of $A$ are proportional to
$(3w)^{|A|}(1-w)^{m-|A|}3^{k(A)}$, the finite free-boundary
[random-cluster law](https://arxiv.org/abs/1412.2522) with
$q=3$ and $p=3w/(1+2w)$. Thus $R_{st}=\Pr(s\leftrightarrow t)$
in that law.

For $0<w<1$ the full and empty edge sets have positive probability:
$0<R_{st}<1$ for distinct vertices. Connectivity is symmetric.
For edge sets $A,B$, graphic rank $n-k$ is submodular (it is the
rank of the selected incidence columns). Thus $k$ is supermodular,
the product edge factors cancel in the lattice inequality, and
$3^{k(A)}$ satisfies it. The finite FKG inequality gives positive
association of the increasing events $s\leftrightarrow t$ and
$t\leftrightarrow u$. Their intersection implies $s\leftrightarrow u$,
so $R_{su}\ge R_{st}R_{tu}$. Hence $-\log R$ is a metric on the
attachment vertices, but only a pseudometric on ports that can share a
vertex.

### What changes at the two ends?

Keep the number of marks fixed. At $w=0$ the empty mask dominates.
The first untested masks that connect $s,t$ are precisely the shortest
paths, with $d$ edges and one allowed zero-demand difference each.
If there are $L$ such paths, $R=Lw^d+O(w^{d+1})$.
At $w=1$ the full mask dominates. Write $\lambda$ for the minimum
number of removed edges separating $s,t$ and $C$ for the number of
such edge sets. Each minimum deletion leaves exactly two components:
restoring any one removed edge must reconnect $s,t$, so every removed
edge joins those two components. Relative to the full mask the number
of differences falls by the factor $3^{1-\lambda}$. Thus
$1-R=C\,3^{1-\lambda}(1-w)^\lambda+O((1-w)^{\lambda+1})$.
The slopes see only direct edges at zero and separating bridges at one;
a zero slope does not give the higher exponent, much less its
multiplicity.

On a tree each mask has one allowed baseline difference, so $G_0=1$
and $R=w^d$. Use this to calibrate a rival in which edges are
independently open with probability $w$, without refitting on a loop.
On the square the two opposite paths each need two edges. The
independent rival gives $2w^2-w^4$; only the full square has a cycle
and receives an additional weight of $2w^4$. The square with a bridge
from one corner to a new attachment gives another factor $w$: the
bridge changes connectivity but never the number of free cycle values.
In the table the bridged pair runs from the new attachment to the
opposite corner.

| Attachments | $(d,L)$ | $(\lambda,C)$ | $G_0$ at $w=1/2$ | $G$ at $w=1/2$ | $R$ at $w=1/2$ | Independent rival |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ends of a two-wire tree | $(2,1)$ | $(1,2)$ | $1$ | $1/4$ | $1/4$ | $1/4$ |
| Opposite square corners | $(2,2)$ | $(2,4)$ | $3/8$ | $3/16$ | $1/2$ | $7/16$ |
| Bridged square | $(3,2)$ | $(1,1)$ | $3/8$ | $3/32$ | $1/4$ | $7/32$ |

[Grimmett's flow expansion](https://arxiv.org/abs/math/0509127) expresses
Potts correlations through flows on Poissonized graphs. Here the
operation is a pass-rate comparison on a fixed finite graph using
difference demands and a Bernoulli test mask. [Meng et al.](https://doi.org/10.1038/s41467-026-72587-2)
also use random-cluster connectivity to link routes and cuts, with
coupled, possibly heterogeneous limits as $q\to0$: their shortest-path
regime sets $p_e=q^{1+\ell_e}$, the cut regime uses
$p_e=1-q^{c_e}$ and the effective connectivity $\nu$, and their resistance
regime has $p_e\propto\sqrt q$. The fixed-$q=3$ powers here use just the
unweighted graph and $w$; they are not an effective-resistance result.

### When is it worth making the comparison?

Keep both denominators, including all failures. For the square, give
the rival the same baseline $G_0$ and predeclare the midpoint ratio
$r=15/32$ between $7/16$ and $1/2$. With $N$ independent trials in
each arm, pair trial indices for the analysis only. If $X_i$ is the
baseline pass bit and $Y_i$ the edited bit, the mean of $Y_i-rX_i$
estimates $G-rG_0$. Hoeffding's inequality for the range $[-r,1]$
gives a two-sided 95% half-width
$(1+r)\sqrt{\log(40)/(2N)}$. Pick the higher prediction only if the
interval is strictly positive, the lower only if strictly negative;
otherwise abstain. This decides between the two preregistered
predictions, not among arbitrary graphs or meters. If sampling,
preparation or alignment is not verified, the rule does not apply.

For example, choose $N=51{,}200$ per arm. With $19{,}200$ baseline
passes, $9{,}600$ edited passes give $+3/256$, $8{,}400$ give $-3/256$,
and $9{,}000$ give zero; the half-width is less than $0.009$.
These are synthetic counts, not measurements. They cost $204{,}800$
independent conditional fillings and, on the square, an expected
$204{,}800$ wire comparisons if all selected tests are performed.
This does not price any rejection used to prepare legal fillings.
At complete testing $G_0=1/K$; for small $w$ the edited arm can be
rarer by order $w^d$. A pass of probability $G$ takes $1/G$ trials
in expectation even to see once. Near $w=1$ the cut term is a small
difference between two pass rates near one. Exact endpoint powers do
not guarantee useful finite-sample estimates at either end.

Passive boundary tables already tie for the square and the joined
triples above, even with named marks; ports 1 and 3 are opposite in
one and coincident in the other. Without cross-copy alignment, even
the new test can be uninformative: an independent uniform renaming
of the second reading at each wire gives agreement with probability
$1/3$ on every tested wire, regardless of the actual pair. Conditional
on the mask the pass probability then depends only on the number of
tests, not on the edits. A single common renaming of both copies is
harmless. The inference needs the controlled boundary edit and the
common comparison frame; it neither reconstructs an unrestricted
interior nor infers physical space.

Run `cargo test --locked --offline --test research_witnesses random_cluster`.
The [exact replay](../../../tests/research_witnesses/random_cluster.rs)
counts legal filling pairs and passing test masks directly, then
checks those counts against components, independently enumerated
simple paths and edge cuts, and the frozen independent rival.

## What does closing an odd cycle reveal?

**Read $a\cdot b$ and $b\cdot c$ from the same preparation.** Two
populations can give those signed overlaps exactly the same joint law.
Read $c\cdot a$ without losing the alignment: a negative product of the
three overlaps rules out one population, but a positive product alone
does not rule out either. This is a statement about complete distributions,
not just expected pair and triangle measurements.

**Prepare a fixed number $n\ge3$ of unit arrows.** For independent
uniform arrows in whole ambient dimension $d\ge2$, the angle density is
proportional to $\sin^{d-2}\theta$ on $(0,\pi)$
([Cai, Fan and Jiang, Eq. (5)](https://jmlr.org/papers/v14/cai13a.html)).
With $t=|\cos\theta|$, a change of variables gives
$t^2\sim\operatorname{Beta}(1/2,(d-1)/2)$. Continue **just this law** to
a parameter $D>1$ and draw one shared $t$ for each preparation.

Start with the matrix $G(c)=(1-c)I+c\mathbf 1\mathbf 1^\top$. Its
diagonal entries are one; every overlap off the diagonal is $c$.
Population A uses $c=t$. Population B uses $c=-t$ when
$0<t<1/(n-1)$ and $c=t$ otherwise. In both cases, choose independent
fair vertex signs $s_i$ and use overlaps $c s_i s_j$.
This conjugation preserves the eigenvalues: $1-c$ on the complement of
$\mathbf 1$ and $1+(n-1)c$ on its span, before conjugation. Nonnegative
eigenvalues let us factor the matrix as a Gram matrix of unit arrows in
ordinary $\mathbb R^n$. The negative choice is feasible through the
boundary $t=1/(n-1)$, where it has rank $n-1$, and infeasible above it.
The construction uses the positive branch at equality, a null event.
At $t=0$ both matrices are the identity; at $t=1$ only the positive
branch is feasible and has rank one. The arrows are not independent,
and the rule is for a fixed size, not a consistent process across sizes.

**Before closing.** Draw the observed pairs as edges on the same named
arrows. Conditional on $t>0$, each edge magnitude is $t$. On a forest,
choose one vertex sign per component; every prescribed edge sign
determines the next vertex sign as you walk the tree. Thus every
edge-sign word has the same number of completions, in either population.
In particular all pairs have the continued angle law, and every two
distinct overlaps have the same joint distribution between populations,
whether or not they share an endpoint. Their magnitudes are not
independent. On any bipartite observation graph, flipping every vertex
sign on one side maps the positive branch's table bijectively to the
negative branch's table; even a closed square cannot separate them.

**After closing.** On a cycle every vertex sign occurs twice. The
product has sign $\operatorname{sgn}(c)^\ell$ for cycle length $\ell$.
The first odd cycle suffices: a triangle already gives a negative
product with probability $\Pr(0<t<1/(n-1))>0$ in B and never in A.
For $n=3$, at a fixed $0<t<1/2$, each opening sign pair has
probability $1/4$. The last sign equals their product in A and its
negative in B. At $D=3$, $t$ is uniform and an aligned triangle in B
gives a negative product on half the preparations. Missing it on $m$
independent preparations has probability $2^{-m}$ in that control, not
zero. If the observed magnitude is also known to lie strictly inside
the negative-branch range, a positive product rules out B at that
magnitude; a positive sign alone, without such a magnitude reading,
is inconclusive.

**What to retain.** Keep the preparation and endpoint identities and
the two opening signs (or their product) until the closing read.
Reopening one edge on a fresh preparation makes its sign fair
conditional on the old readings, even if its magnitude happens to
match. A zero overlap or an error interval containing zero cannot
certify the product's sign. If the meter cannot bring three aligned
signs clear of zero, leave the pair of explanations unresolved.

The simpler planar-versus-shared-magnitude rivals in *How many
directions fit?*, p. 6, already differ at two aligned magnitudes:
the shared model makes them always equal, while the continuous
planar model gives equality probability zero. Both populations here
share the same magnitude by construction. Like
[matching apertures](../cameras/fractional-shadows.md), matching
readings do not certify the source, much less a physical space of
fractional dimension.

Run `cargo test --locked --offline --test research_witnesses overlap_cycles`.
The [exact replay](../../../tests/research_witnesses/overlap_cycles.rs)
uses principal minors of scaled integer Gram matrices and enumerates
literal vertex signs on three to five arrows. It compares the opening,
aligned closing and fresh-preparation closing tables. The finite
replay checks these controls; the change of variables and sign
bijections establish the continuous laws.
