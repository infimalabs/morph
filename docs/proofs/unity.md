# FRAME.CLOCK — can one scalar reader tell unity from a hidden change?

**Yes, on a specified six-coordinate state with a known mixed clock. No, without an origin.** Here unity is the field element 1, not the number displayed by the sensor. The unnormalized total trace displays **6** for 1. The target decision is exact equality of the entry state to 1, not detection of arbitrary physical change.

## Measurement contract

Use the integer basis `1, ρ, ρ², φ, φρ, φρ²` from [FRAME.REG](frame/README.md#framereg--what-a-known-move-can-reveal), where `φ²=φ+1` and `ρ³=ρ+1`. Their compositum $K$ has degree six: its degree is divisible by both field degrees and at most their product. Fix a version, entry time, signed stride $k\ne0$ and generator $g$ (golden, plastic or their product). At the times $0,k,2k,\ldots,5k$ a restricted port measures

$$y_j=\operatorname{Tr}_{K/\mathbb Q}(g^{jk}x).$$

These are six scalar acquisitions, separated by $5|k|$ elementary clock ticks in total. The mixed tick applies **both** multipliers. The price does not include resetting a physical instrument; returning it by the inverse path would double the tick count. Computing six projections from a retained register is zero new acquisitions and supplies no evidence that a live source still has that state. Ordinary control: read the six basis coefficients directly, if exposed; those six components recover the state without advancing a clock.

## Ordinary proof: which differences survive?

For basis element $e=\phi^a\rho^b$, the $j$th reader coefficient is $L_{a+p j k}P_{b+s j k}$, where $(p,s)$ is $(1,0)$, $(0,1)$ or $(1,1)$. The conjugate sums $L_n=\sum\phi_i^n$ and $P_n=\sum\rho_i^n$ satisfy their quadratic and cubic recurrences in both directions. For example, $L_0=2,L_1=1$, $P_0=3,P_1=0,P_2=2$. This also gives the field trace as a product on each basis monomial. Stack the six rows into $M$. An entry difference $d$ is undetectable exactly when $Md=0$.

At entry the six weights are `(6,0,4,3,0,2)`. Thus `SixRegister::total_trace` fits `i128` for every `i64` register: its magnitude is at most $15\cdot 2^{63}$. The two partial readings keep `i64` coefficients and can **both** refuse. For $t=2^{62}+1$, rows $(t,0,-t)$ and $(0,0,-t)$ give golden coefficients $(t,-2t)$ and plastic coefficients $(2t,0,-3t)$. The total is zero, just as for the zero register. Keep the rows: one plastic tick changes the first total to $-9t$ and leaves the second at zero.

For any nonzero integer stride, the rank is $[\mathbb Q(g^k):\mathbb Q]$: the six consecutive powers starting at 1 span that subfield, and the trace pairing on $K$ is nondegenerate (for nonzero $a$, pair it with $1/a$). The pure clocks have ranks **2** and **3**. A power of either unit cannot be rational: a rational algebraic-integer unit is ±1, but the positive real root has modulus greater than 1. Its field of powers therefore still has the original prime degree. In particular, all three conjugates of $\rho^k$ are distinct.

**The mixed clock has rank six at every nonzero integer stride, not just at powers eight and nine.** The conjugates of $g=\phi\rho$ have four modulus classes: the products of $\{\phi,1/\phi\}$ with $\{\rho,1/\sqrt\rho\}$. They are distinct since $\phi^2>2>\rho^{3/2}$ (use $\rho^3=1+\rho<3$). Nonzero powers preserve distinctions between positive moduli. Within each of the two doubled classes the golden conjugate is fixed, and the two nonreal plastic conjugates have distinct $k$th powers by the preceding argument. Hence $g^k$ has six distinct images and generates $K$. Raising the clock changes the reader rows, not the size of the field.

## Which six moves expose the missing residue?

Keep the entry mark and `total_trace` reader fixed. Read **before** each move
of the [returning loop](../research/probes.md#through-a-port-that-returns-only-one-integer):
$\times\rho,\times\rho,\times\phi,\div\rho,\div\rho,\div\phi$.
Modulo seven the second read separates zero from $d=(3,0,1\mid-1,-2,1)$:
it gives 0 versus 5. The mixed unit clock gives $d$ the tape
$(21,0,0,42,0,98)$. Every later residue is zero too:
[$\theta=\phi\rho$ satisfies](../math/frames.md#one-product-basis-where-the-seven-comes-from)
$\theta^6=1-\theta-\theta^2+4\theta^3+3\theta^4$, so the same integer
recurrence holds after multiplying by $\theta^j d$ and taking the trace.

For basis elements $e_i$ put $G_{ij}=\operatorname{Tr}(e_i e_j)$.
The conjugate sums above give

$$G=\begin{pmatrix}2&1\\1&3\end{pmatrix}\otimes
\begin{pmatrix}3&0&2\\0&2&3\\2&3&2\end{pmatrix},
\qquad \det G=5^3(-23)^2=66\,125.$$

The loop visits the basis with its last three elements reversed, so its
read matrix has determinant $-66\,125$. For the mixed clock, put the
coordinates of $1,\theta,\ldots,\theta^5$ in the columns of $P$. Its
read matrix is $P^\top G$, not $P$. The power-basis index seven
raises the absolute determinant to $462\,875$. Both have rational rank
six. Modulo seven the loop still has rank six and the mixed clock has
rank five: losing two directions would give two factors of seven in the
determinant by integer row reduction. In fact $Gd\equiv(0,-2,-4,1,0,4)^\top$
is exactly the covector testing the power lattice.

Both buy six scalars. The loop takes five single-ruler moves to the last
read and one more to return. The mixed clock takes five **paired** ticks
and another five to retrace them. A device with a native paired tick need
not price it as two moves. Neither comparison changes the origin or
assumes that the caller can read the coefficients directly.

**How many residues can a noisy tape still distinguish?** Fix the
seven candidates $td$, $t=0,\ldots,6$. Store each read modulo seven in
three bits. Each read can be wrong by up to $e$ integer steps in either
direction around the residue circle.
The loop reads $t(0,5,3,4,0,1)$. For any nonzero change in $t$, one of
the coefficients $5,3,1$ makes the circular difference exactly three:
up to sign they cover all three nonzero magnitudes. Thus visits 2, 3
and 6 alone separate all seven candidates at $e=1$, using nine bits
before any compression and still going as far as visit 6. Two visits
cannot do that: each nonzero coefficient separates only one of the
three difference magnitudes at this error. At $e=2$ every pair has
overlapping error sets even with all six reads. The mixed clock gives
one tape modulo seven even at $e=0$.

With six bits per read modulo 49, the same mixed tape already separates
these seven candidates at $e=1$: its entry is $21t$, whose seven possible
residues are seven steps apart or more. This does not prove an inverse
on all states modulo 49. Count these finite choices by elimination and
error-set overlap, not by [adelic height](../research/phase/README.md#when-do-two-maps-with-the-same-ranks-need-different-records).
The [plastic multiplier is a unit](../research/cameras/cubic-meanings.md#what-a-cubic-local-field-would-assert):
its finite absolute values are one, even though a *reader* can lose a residue.

The [replay](../../examples/unity_clock.rs) builds both matrices from basis
runs and gives `IntegerImage` the **unwrapped** tape. For the loop,
$(55,65,69,122,125,80)$ lifts to $(3,1,4\mid1,5,9)$; three inverse mixed
ticks from that entry give $2(122-125)-3(69-65)=-18$ since
$\theta^{-3}=(2\phi-3)(\rho^2-\rho)$. Adding one to the last read gives
`NotInImage`. By contrast, `Overflow` leaves membership undecided even
for a large determinant multiple of a unit vector, which has an integer
preimage by the adjugate identity. A successful lift checks consistency
with the declared schedule, not the identity of the source.

## Which lenses pass every coordinate?

**Read the constant coefficient before each move of the same loop.**
For $X=(a,b,c\mid d,e,f)$ the six answers are $(a,c,b,e,f,d)$.
No division, even on wrapped words. This changes the sensor: it cannot
repair a trace already taken. It also spends all the redundancy. Changing
one answer by one now describes another valid entry.

Write $C$ for that coefficient. A linear lens is another mixed mark $u$:
read $C(uX)$. Indeed the basis dual to the displayed one under this
pairing is
$$
1,\ \rho^2,\ \rho,\ \phi,\ \phi\rho^2,\ \phi\rho .
$$
Multiply out using $\rho^3=1+\rho$ and $\phi^2=1+\phi$: each dual mark
selects just its corresponding slot. So any six integer weights specify
exactly one $u$, by weighting this dual list. The loop gives back $uX$
up to the same permutation. It has an **integer inverse exactly when $u$
is a unit**: recovering a preimage of 1 already supplies its inverse.
Equivalently the determinant of multiplication by $u$ is $\pm1$; modulo
$m$ it need only be coprime to $m$. All six single slots work. Total trace
uses $u=(2+\phi)(3+2\rho)$, with the index $5^3·23^2$ above. This loses
information modulo 5 or 23, not on exact, undamaged integer inputs.

**Now let the lens move too.** At a visit where the state has become $vX$
and the lens $wu$, only $vw$ matters. Starting at $u=1$:

* Undo each state move on the lens. All six reads hold the same $a$.
* Follow every move. The six products $v^2$ still form an integer basis:
  $\phi^2=1+\phi$ and $(1,\rho^2,\rho^4)=(1,\rho^2,\rho^2+\rho)$.
* Follow twice per move. The cubes have index eight: $1,\rho^3,\rho^6$
  still form an integer basis of the cubic ring, but $\phi^3=1+2\phi$.
  Modulo two the entire second row disappears.

The host pays for those lens moves. Even if both walks return, **switching
between holding and following can make a coordinate disappear**. In each
block of three reads, order the visits by increasing plastic exponent
(reverse the second block). The two exponent gaps are 1 for hold and 2
for follow. After factoring out a common unit, the three powers span the
cubic ring for gaps $(1,1),(2,2),(2,1)$, but $(1,2)$ gives only
$1,\rho,\rho^3=1+\rho$. The two blocks contribute independently because
the golden step contributes either $\phi$ or $\phi^2$, both complementary
to 1. Each bad block therefore costs exactly one direction.

For instance hold then follow on both plastic legs in **time** order,
holding on golden. Zero and $\rho$ give the same six zeros. After return,
two plastic moves with a fixed lens give 0 versus 1. If the host chooses
from previous answers, tied histories make the same choices; the test
applies to the realized path. The [replay](../../examples/unity_clock.rs)
checks every closed hold-or-follow schedule on the six basis inputs.

**Repair just the bad blocks.** After return take one inverse plastic
step. Its multiplier $\rho^{-1}=\rho^2-1$ gives the missing third direction
in the first block. For the second, advance from there by the same effective
golden exponent (one or two). Read only for a bad block, then undo the
extra moves if another return is required. Replace each dependent third
read in increasing exponent order. This costs one scalar per lost direction,
the minimum: even adaptively, any shorter realized path leaves a nonzero
integer kernel. Adding a kernel vector leaves every answer and hence every
choice unchanged. The repaired matrices have determinant $\pm1$.
For a zero test on the example above, stop on any nonzero answer.
Only the all-zero branch needs the extra inverse step and scalar read.

### What if both marks are unknown?

**Keep the product, not the factors**, if the only commands multiply each
mark by known units and the only observation is $C(uX)$. Equal products
stay equal after every such command, even with feedback. Conversely, the
fixed-lens loop separates any two different products. Thus six scalars
are both sufficient and necessary for unrestricted products, not twelve.
Modulo $m$ there are exactly $m^6$ possibilities (set $u=1$); the same
loop achieves the counting bound. These claims assume exact or modular
arithmetic, not a side channel reporting which factor overflowed.

Changing the allowed moves changes the answer. Add $X$ to $u$ and the
next product is $uX+X^2$. Exchanging roles likewise exposes $u^2$.
The three products suffice for any further linear mixing by expansion.
Over the field they determine the pair up to simultaneous sign: choose
the sign of one nonzero square root and divide the cross term by it.
No homogeneous linear move followed by a pair reading can settle that sign.
Adding a **known unit** $o$ instead gives $oX$ by subtraction, hence $X$
without dividing by an unknown. Repeat on the other side to recover $u$.

### Can a moving lens tell which way it went?

**Twelve scalar readings suffice, and eleven can tie.** Let the unknown
nonzero mark $X$ advance by $g^\sigma$ and the unknown nonzero lens $u$
by $g^{-\sigma}$, with $g=\phi\rho$ and one fixed, hidden sign $\sigma$.
The whole product $P=uX$ stands still. Saving every $C(P)$ cannot reveal
the direction. Two different instruments can:

| One scalar at each tick $t$, starting at zero | What moves |
|---|---|
| Apply the live lens twice: $C(u_t^2X_t)$ | $u_0P$ by $g^{-\sigma t}$ |
| Keep a copy of the opening lens: $C(u_0X_t)$ | $P$ by $g^{\sigma t}$ |

The second trades a cubic measurement for memory of a **factor**, not
its last reading. With just one of these streams, test
$$y_{j+6}=y_j-y_{j+1}-y_{j+2}+4y_{j+3}+3y_{j+4}$$
in both orders. Reject a direction at the first failed window. The
[mixed law](../math/frames.md#one-product-basis-where-the-seven-comes-from)
is irreducible of degree six and differs from its reciprocal. If twelve
samples fit both ways, both extensions agree forever: their difference
obeys the product law of degree twelve. Coprimality then forces the
common stream to be zero. This is impossible: six consecutive powers
span the field and the pairing is nondegenerate. Zero inputs really do
hide the sign. This is exact arithmetic, not a guarantee after wrapping,
overflow or an unannounced reversal.

**Last tie.** Choose $v=(203,577,341\mid-391,-269,-252)$.
It solves the five homogeneous equations $C((g^j-g^{-j})v)=0$ for
$1\le j\le5$. Set $(X_5,u_5)=(v,1)$ and rewind five ticks in either
direction. Both histories keep $P=v$. The live cubic agrees through
tick ten by reflection about tick five, then gives $1323$ versus
$-2002$. The same tapes are possible for the held lens alone: start
the mark at $g^{5\sigma}v$, hold 1 and advance by $g^{-\sigma}$.

**If $P$ is already known**, predict $C(g^{\pm j}P)$ before measuring.
Hold the opening lens until the first unequal predictions and read once.
This costs at most six ticks: equality through six would give a tie
from $-6$ through $6$. The same $v$ needs all six. Conversely, take
$g=\rho+\phi\rho^2$. Golden conjugation sends it to its inverse. With
$P=1$, opening lenses $1$ and $\phi^2$ and opposite directions, the
live cubics agree forever by [$C(\bar Y)=C(\phi^2Y)$](#does-preserving-every-pair-preserve-a-third-input).
The held lens separates them at tick two: $C(g^2)=0$, $C(g^{-2})=2$.
The order of a measurement alone does not tell us what it can see.

[Replay both instruments](../../examples/unity_clock.rs):
`cargo test --locked --offline --features experimental --example unity_clock moving_lens`.

## Can the six axes hold a conformal point?

**Yes, with the constant-coefficient pairing** $B(X,Y)=C(XY)$.
This is not the [trace form on the blind plane](frame/README.md#framenull--exact-split-signature-optional-real-chart).
Choose the following signed moves from unity:
$$
o=\rho,\quad i=-\rho^2,\qquad
(e_1,e_2,e_3)=(1,\phi\rho^3,-\phi/\rho),\qquad n=\phi/\rho^2.
$$
The dual list above gives $o^2_B=i^2_B=0$, $B(o,i)=-1$, three
orthogonal positive unit axes and one negative unit normal $n$; all
other cross terms vanish. The Gram determinant is a unit, so this is
an **integer basis**. Null means $C(o^2)=0$, not $o^2=0$ in the field.
The host labels origin and infinity; the pairing alone permits their swap.

Set the normal coordinate to zero. In this $(4,1)$ slice put
$$
P(p)=o+\sum p_j e_j+\tfrac12|p|^2i,\qquad
B(P(p),P(q))=-\tfrac12|p-q|^2.
$$
Thus $P$ is null and $-B(P,i)=1$ fixes its sign and scale. For odd
integer squared length keep $2P$ and its scale, not a rounded half.
Over the rationals **five slots are minimal for this bilinear distance
read**: the points at zero, the three coordinate units and the negative
first unit span the slice (the opposite pair supplies $i$), so their
distance matrix has rank five. Three plain coordinates suffice if the
reader can compute the squares itself.

This normalization need not resolve a wrapped ambiguity. Modulo four
$P(0)=o$ and $P(2,0,0)=o+2-2\rho^2$ have equal field squares modulo four.
Use two copies of either point: even the three products above tie.
Add the same known $o$ to one leg and the constant reads become 0 and 2.

`SixRegister::from_point([x,y,z])` stores $2P(p)$ for integer coordinates.
The constant term of the product of two such registers is $-2|p-q|^2$.
`to_point()` accepts exactly that scale and chart. Undo any clock moves
before decoding; membership does not authenticate a movement history.

**Which motions preserve it?** Multiplication by a unit $g$ on both
arguments needs a moving lens $g^{-2}$: $C(g^{-2}(gX)(gY))=B(X,Y)$.
With the lens fixed, even $\rho i$ has square reading 1. In fact the
perfect pairing forces $g^2=1$ for a fixed-lens isometry on the whole
ring. The five-slot slice cannot support unrestricted arithmetic: it
contains 1, so closing under the two multipliers restores all six slots.

By contrast a translation fixes $i,n$, sends $o$ to $P(t)$, and sends
a spatial vector $v$ to $v+(v\cdot t)i$. Substitution preserves $B$ and
sends $P(p)$ to $P(p+t)$. These maps compose by adding $t$. They are
integral exactly on the even-sum lattice $D_3$: $P(t)$ requires integral
$t$ and even $|t|^2$. A single coordinate unit fails; two together work.

This **subgroup**, not the odd six-lattice, extends to the
[rank-ten lattice](../math/ladder/lattice.md). Use the same null pair
and pad $t$ with five zeros in $E_8=D_8\cup(h+D_8)$, where $D_j$ means
even-sum integer vectors and $h=(1/2,\ldots,1/2)$. The dot with $h$
is integral precisely because the sum is even. The same formula thus
acts on all of $U\oplus E_8$. Joining $D_3\oplus D_5$ alone misses
three cosets: $2h$ adds the odd-odd integer class, $h$ and $3h$ the two
half-integer classes. This identifies translations, not the plastic tick
with an exceptional lattice isometry.

### Which ranges can the dots check for themselves?

**For eight dots off the anchor sphere, eleven adaptive requests recover all 28 ranges despite one false reply. A fixed list needs twelve.** Each unordered pair is available once. The host supplies trusted readings to four anchors and among them. With fixed unknown positive gains (anchors included), read $D_{ij}=g_i g_j|p_i-p_j|^2$, i.e. $-2B$ on $g_iP(p_i)$. No coordinates needed.

For invertible anchor matrix $A$ and anchor readings $v_i$, put
$$H_{ij}=v_i^T A^{-1}v_j,\qquad D_{ij}=H_{ij}-s_i s_j,\qquad s_i^2=H_{ii}.$$
Projection gives $H$: two anchors sum to a negative direction for $B$, leaving one positive line perpendicular to the span. Its contribution to $-2B$ is the negative product; $D_{ii}=0$ fixes magnitude. Skip $H_{ii}=0$: all ranges known, no sign to relay. These dots lie on the anchor sphere or plane, since the omitted coordinate is linear in $1,p_1,p_2,p_3,|p|^2$.

On the remaining $n$ dots, $D_{ij}>H_{ij}$ iff signs differ. Use $\sqrt{H_{ii}H_{jj}}$ (18 and 72 give 36) to avoid irrational intermediate roots. A tree suffices without lies. Disconnected components can flip independently: inversion about the radius-three sphere sends $p\ne0$ to $9p/|p|^2$ and gain $g$ to $g|p|^2/9$, preserving all anchor readings. Thus each cube corner $(\pm1,\pm1,\pm1)$ at gain $3g$ or its triple at gain $g$ realizes either sign.

**One lie, $n\ge4$.** The adaptive minimum is $n-1+r$ for least $r$ with $n+r\le2^r$. Each of $2^{n-1}$ sign patterns up to global flip needs $t+1$ transcripts of length $t$ (pad shorter paths; lie nowhere or once). Even numeric replies can mimic the other legal value, so $2^{n-1}(t+1)\le2^t$. Conversely thresholding introduces at most one wrong bit.

1. Fix dot zero positive. Extend a path from the last certified dot through as many as $2^{r-1}-1$ fresh dots, then compare the last with zero. Agreement certifies the block since a single flip cannot cancel. Decrease $r$ and repeat: $\sum_{j=1}^{r-1}(2^j-1)=2^r-r-1$ fresh dots fit.
2. On disagreement the lie is spent. Binary-search the first wrong path label, including “none” for a bad closing edge, in at most $r-1$ tests. Flip the affected suffix and read remaining dots against zero. Test midpoints against zero except dot one and the closing dot (used edges). The first block has at least three fresh dots: test an interior one first, certifying one endpoint label or its negation before testing the other against it. Later blocks already know dot one's sign.

**Fixed lists.** Flipping a subset changes exactly its cut edges. Correcting one lie requires every nontrivial cut to have size ≥3, hence at least $\lceil3n/2\rceil$ edges by degree. A cycle plus links $i\to i+\lfloor n/2\rfloor$ for $0\le i<\lceil n/2\rceil$ attains it: a two-edge cycle cut leaves a shorter or equal arc with no internal added link but every vertex incident to one. With two or three dots even all pairs fail; below two no request is needed. These are exact tests, not stability near the sphere.

**Two lies, $n=2m$, odd $m\ge5$.** The minima are $3m+3$ adaptive and $5m$ fixed. For ten dots transcript counting alone allows 17 ($2^9(1+t+\binom t2)\le2^t$); pair queries require 18.

Follow honest replies until minimum degree first reaches three (otherwise flipping one dot hides behind two lies). Reverse that last answer. The original world has one spare lie. Flipping a degree-three endpoint gives another world with both lies spent on its other edges. At $3m$ requests both endpoints qualify: two more bits cannot fit three transcripts for the original plus one per alternative. Later at least one qualifies, still requiring two more replies because of the spare lie.

Arrange two circular rows of $m$ dots. Read the outer ring by ones, inner by twos and matching spokes. For a fixed list add both missing rings. Each split row costs four crossing edges, plus a spoke if just one splits; separating rows costs $m$. This attains distance five at the degree bound.

With only the initial $3m$ edges, cuts of size ≤4 isolate one vertex or two neighbours. One split row leaves at most two crossing spokes and any isolated pair must be consecutive. If both split, each costs two and no spoke crosses. A common interval in both orders must be a singleton or complement: a run with at least two indices inside and outside crosses four step-two edges.

* An exact fit is unique. A one-edge repair is correct with one lie left or an endpoint must flip with lies spent (only singleton cuts have size three). Test each endpoint against a fresh nonmatching opposite-row dot. At first disagreement retest that endpoint against another such dot and stop: flip only on two disagreements.
* If minimum repair costs two, alternatives differ by flipping neighbours across a four-edge cut. Three repairs would require two adjacent pairs differing by another adjacent pair, a triangle, impossible here. One fresh cross-row test from a differing dot separates two repairs; both lies are spent.

**Linear scan.** Label along the outer path and spokes. Check the outer lap and each inner edge with its two spokes and two outer edges. This checks all non-tree edges. Each edge belongs to a distinct nonempty set of five-edge checks, so one or two flips fail some such check. Exactly one error is on it; try its five edges in turn against the list. The [replay](../../examples/unity_clock/chart.rs) packs up to 62 labels in one word and exhibits ten-dot inputs agreeing through request 17 but not 18:

`cargo test --locked --offline --features experimental --example unity_clock uncalibrated_ranges`

### What if only three anchors remain?

**With truthful answers a cycle of $n$ links is generically optimal for
$n\ge3$ dots, but even one missing link can matter on special inputs.**
Use the same $A,v,H$ with three anchors and invertible $A$. Discard zero
residuals as before. The complement is now a positive plane for $B$:
$H_{ij}-D_{ij}=u_i\cdot u_j$ for plane vectors of known squared lengths
$h_i=H_{ii}$. These are all the constraints. Any such completion restores
null vectors with the original anchor projections and time orientation
(pair against the sum of two anchors). A common null direction at infinity
avoiding these finitely many rays puts them in a finite chart with positive
gains. No physical bearings or gains are supplied.

Each cycle link gives the cosine $c=(H_{ij}-D_{ij})/\sqrt{h_i h_j}$.
Try both unit factors $c\pm i\sqrt{1-c^2}$, identifying equal choices.
Keep just words with product one. **Every range is determined iff one
word remains up to simultaneous conjugation.** Partial products place
the unit directions from a common start, and equal Gram matrices differ
only by an orthogonal map. A second word flips a subset of the factors;
its product still closes exactly when that subset's product was real.
For generic directions no nonempty proper subset is real: its angle sum
has a nonzero coefficient at a boundary vertex, so a small turn there
breaks the equality. This test may enumerate exponentially many words.

Fewer than $n$ links leave a disconnected graph or a tree. Rotate one
component or reflect a leaf in its neighbour's line to change an unasked
range generically. This applies even to a graph chosen from the answers.
Yet on a tree with no parallel neighbours every infinitesimal angular
velocity must agree across each edge by differentiating its cosine.
Local rigidity does not rule out the leaf flip.

**Four dots.** For a missing diagonal $ij$, a path through $k$ with
residual dots $u,v$ on its two links predicts
$$
H_{ij}-D_{ij}=\frac{uv\pm\sqrt{(h_i h_k-u^2)(h_j h_k-v^2)}}{h_k}
$$
by resolving along and across the middle direction. Intersect both
paths' predictions: each common value works, since the endpoints can
be aligned by an orthogonal map. The [same replay](../../examples/unity_clock/chart.rs)
settles both diagonals on one cycle. On another, dots 0 and 2 have the
same residual direction. Reflecting dot 3 leaves even diagonal 02 intact
but changes 13 from 112 to 752. Buy 13, not 02.

**Without genericity**, any fixed list omitting $ij$ can fail: align
all other residuals on one line and reflect just $i$ across it, with
$i,j$ off the line. Adaptively, promote any dot to fourth anchor. Its
nonzero residual ensures independence. Pay $n-1$ links to it, then at
most $n-2$ for the [sign tree](#which-ranges-can-the-dots-check-for-themselves)
on the remaining nonzero projections. This costs linear decoding work
for the signs, before listing the answers. A fresh independent external
anchor instead needs three anchor links and $n$ dot links before the
at most $n-1$ tree links, if none is prepaid.

## Which basis keeps a product small?

For one fold, allow **independent** entries of magnitude at most one on
the 36 ordered pairs of axes. Replace each pair by its product and sum.
The worst output coordinate is the largest absolute row sum of that map.
Reordering or signing axes cannot change it. **Shifting every axis by
$\rho^{-1}$ can: the bound falls from 15 to 12.**

Keep $(1,\phi)$ and reorder the shifted cubic basis as $(1,\rho,s)$
with $s=\rho^{-1}=\rho^2-1$. Convert each old row $(a,b,c)$ to
$(a+c,b,c)$. The golden row sums are $(2,3)$. The old cubic sums are
$(3,5,4)$; the new ones are $(4,3,4)$ since $\rho^2=1+s$, $\rho s=1$
and $s^2=\rho-s$. Mixed sums multiply. Both maxima are attained even
by squaring an all-ones input in the respective basis.

**Sharp among products of integral quadratic and cubic bases.** In degree
$d$ each of the $d^2$ axis products costs at least one nonzero integer.
If every row cost at most $d$, each product would be a signed axis.
Each axis multiplier would then be a signed permutation by injectivity,
hence of finite order. Only $\pm1$ qualify in a real field, impossible
for a basis of degree greater than one. The two factors therefore cost
at least 3 and 4. This is not a lower bound for arbitrary coupled bases
or for circuits restricted to factored inputs.

Both grids already attain the minimal worst row sum two for each single
generator or its inverse: the updates copy or add/subtract two slots,
and a bound of one would force a signed permutation. Keep the ordinary
grid for some workloads: the **same** $(1+\rho+\rho^2)^2$ has coordinates
$(3,5,4)$ there but $(7,5,4)$ after centering. The [chart replay](../../examples/unity_clock/chart.rs)
checks the basis, distances, moving lens and both multiplication tables.

## What does the near return at 29 hide?

Subtract 3480 times the starting register from its value after 29 plastic
steps. **Over the integers this loses nothing. Modulo $59^k$ it loses four
base-59 digits, not four whole coordinates**, for every $k\ge1$.

Iterating $(a,b,c)\mapsto(c,a+c,b)$ from unity gives
$x=\rho^{29}=616+1081\rho+816\rho^2$. Reduce products by $\rho^3=1+\rho$:
$$
D=x-3480=x^{-1}+x^{-2},\qquad D(x^2-1)=3481=59^2.
$$
The small positive real difference is thus an exact multiplier. Modulo 59
the cubic splits at $4,13,42$. Evaluation there is invertible (the roots
are distinct), and $x$ evaluates to $(1,-1,-1)$. So $(1+x)/2=D/2$
keeps just the value at 4 in each cubic row; $(1-x)/2$ keeps the other
two. The same calculation shows that $B=(x^2-1)/59$ has integer
coefficients. Since $BD=59$, **an integer output $Y$ is possible exactly
when $BY$ is divisible by 59**, and then $X=BY/59$. The denominator cannot
be removed: $D$ is singular modulo 59.

For a wrapped output write $59^k=59h$. Compute $BY$ modulo $59h$ before
dividing by 59 to recover $X$ modulo $h$. Call that low part $Z$. The
remaining high digit in each slot is a residue modulo 59. The reading
$(Y-DZ)/h$ fixes just $a+4b+16c$ in each row of high digits $(a,b,c)$:
take half its value at 4. Keep $b,c$ from each row to recover $a$. All
$59^4$ choices give exactly the same wrapped output, so no smaller
correction works for arbitrary later reads. No correction is needed if
the host only asks for the surviving projections.

For instance $h\phi(\rho^2-16)$ and zero tie. One mixed step sends their
constant coefficients to $h$ and zero. The [replay](../../examples/unity_clock.rs)
uses `SixRegister::checked_mul` on bounded inputs at the first three
precisions; it does not assume that a checked product wraps on overflow.

## Which scale keeps the pairing cheap?

**Order the slots however you like. Scale the reader inversely to the mark.**
Write $E$ for the [two rows of powers](../math/frames.md#keep-the-whole-state-two-commuting-integer-steps).
In a grid $uE$ the same six words $X$ mean $uX$, with $u$ a unit.
This leaves both generator matrices unchanged. But with grids $uE,vE$
the fixed scalar is $C(uvXY)$, not $C(XY)$. For example, two copies of
the word for 1 still pair to 1 in reciprocal grids. In two grids scaled
by $\rho$ they give $C(\rho^2)=0$.

When is the pairing still **six signed products of individual slots**?
Exactly when $uv=\pm1$. Its matrix is the original pairing (swap the
last two slots in each row) times the matrix multiplying by $uv$.
With only six nonzeros a unimodular matrix
must be a signed permutation. So multiplication by $uv$ has finite order,
and the only real roots of unity are $\pm1$. The converse is immediate.
Thus if both inputs must use the **same** grid, only the original scale
works up to sign. This prices direct wiring, not all bilinear algorithms.

For a product tree, multiply the scale labels at each join. In output
grid $wE$ the words must represent $(uv/w)XY$. Choosing $w=uv$ leaves
`checked_mul` unchanged. To read a physical product $wZ$ with lens $L$,
call `checked_pairing` on $Z$ and $wL$. No adjustment is needed if
the labels cancel, as for $\rho,\phi,(\phi\rho)^{-1}$ across three inputs.
This can save an overflow: $(2^{63}-1)+\rho^2$ fits, but materializing its first
$\rho$ step does not. The host must know those labels; they cannot be
inferred from the words.

**When one pair overflows, move the step to the lens.** To read
$C(XYZ)$, `triple` in the replay tries to store one of $XY,YZ,ZX$,
then pairs it with the remaining input. Stop at the first fitting pair:
changing the order cannot rescue an out-of-range scalar. For the large
mark above with $\rho,\rho^2$, only $\rho\cdot\rho^2$ fits, giving
$2^{63}$ on the wide scalar port. Failure to store **any** pair leaves
the answer undecided: $M,M\rho,M\rho$ with $M=2^{63}-1$ have constant
coefficient zero in their product but no pair fits.

### Does preserving every pair preserve a third input?

**No.** Replace $(1,\rho,\rho^2)$ in just the first row by
$(1+2\rho,\rho,\rho^2-2-2\rho)$. This integer shear preserves every
$C(XY)$ by direct multiplication. Yet three copies of the first axis
give $C((1+2\rho)^3)=9$ instead of 1.

In fact **only the identity** applied to all three inputs preserves
$C(XYZ)$ on the integer register. Allow three independent invertible
integer maps $U,V,W$ first. Compare $(X,Y,Z)$ with $(XY,1,Z)$.
Since $WZ$ runs over the whole register and the pairing is perfect,
$$
U(X)V(Y)=U(XY)V(1).
$$
Put $u=U(1),v=V(1),w=W(1)$. Setting $X=1$ and exchanging roles shows
that $U/u,V/v,W/w$ are the same multiplicative map $\sigma$ over the
rationals. This field automorphism fixes $\rho$ (only one real root)
and either fixes $\phi$ or sends it to $1-\phi$. Both preserve the
integer ring, so $u,v,w$ are units. The exact test is

$$
uvw=1\quad(\sigma=\mathrm{id}),\qquad
uvw=\phi^2\quad(\sigma=\text{golden conjugation}).
$$

Indeed $C(\bar X)=C(\phi^2 X)$, so these suffice, and perfection forces
them. For a common map, $u^3=1$ forces $u=1$. The alternative $u^3=\phi^2$
is impossible: substitute $\rho=6,\phi=5$ modulo 19. Both laws hold,
but $\phi^2=6$ has sixth power 11, whereas every nonzero cube has sixth
power 1.

This separates geometric symmetry from preserving a multiplication table.
Even with independent maps, an order-three action fixing the input roles
must have trivial $\sigma$, leaving $u^3=v^3=w^3=1$ and hence the
identity. Even the group generated by two adjacent simple reflections
of $E_6$ cannot act faithfully this way: their product cycles the two
roots and minus their sum. Permuting the
three **roles** cyclically does work. These limits fix the scalar and the
integer lattice; they do not forbid a larger representation or a change
of sensor. [Replay](../../examples/unity_clock.rs):
`cargo test --locked --offline --features experimental --example unity_clock pairing_grid`.

## Which integer turns can both norms miss?

**One reversible step generates them all. One signed slot tells how far it
went.** Start at 1 in $R=\mathbb Z[\phi,\rho]$. Let $P$ multiply the two
conjugates fixing plastic, $G$ the three fixing golden. A sixth-degree
norm multiplies all six; either relative norm already determines it.
With $P(X)=G(X)=1$ the exact possibilities are
$$
X=W^n,\quad n\in\mathbb Z,\qquad
W=5+2\rho+4\phi(\rho+\rho^2).
$$
Over the reals with all embeddings treated as coordinates, one complex
value $z\ne0$ remains free: the other complex value is $1/z$ and the
real pair is $|z|^{-2},|z|^2$. A circle of phases and an unbounded
log-radius. **On the integer lattice they cannot be dialled separately.**

To read the signed exponent, take $f(X)=C(\phi\rho X)$, the last slot.
The unshifted $C$ reads 5 on both $W$ and $W^{-1}$; $f$ reads $4,-4$.
Indeed the inverse is golden conjugation, negating the entire second
row. Forward from 1 the coefficients are nonnegative and each grows
at least fivefold once positive, by the constant 5 in $W$. Thus $f$
is strictly increasing in $n$. Compare against successive powers in
the indicated direction. Earlier powers fit whenever the target fits:
for negative steps their rows are $(A+B,-B)$ from the positive $(A,B)$.
Without the norm promise, compare **all six** slots at the match.
Modulo two even the complete register misses every step since $W=1$
there. This reads net motion, not the order of moves.

### Why is there no smaller step?

Put $D=\rho(\phi-\rho)$. Direct reduction gives
$P(D)=-1,\ G(D)=\phi,\ D^3 W=\phi$, so $W$ passes both tests.
For any joint solution $U$, its real value $u$ is positive since
$u|z|^2=1$. Its golden conjugate is $U^{-1}$. Write the sum of the
three embeddings fixing golden as $t=u+2\Re z\in\mathbb Z[\phi]$.
The conjugate sum uses $1/u,1/z,1/\bar z$. For $u>1$,
$$
0<t-t'=(u-1)(1+1/u-2\Re z)<4(u-1).
$$
The middle factor is $|1-z|^2$ and the difference is a multiple of
$\sqrt5$. The same bound applies to the ratio of any two distinct
solutions in decreasing order. Thus the logarithms have a positive
minimum spacing; the least step above 1 generates the group by division
with remainder.

Write $W=U^k$ for that step. At $\rho=6,\phi=5$ modulo 19, $W=2$,
neither a square nor a cube. Thus $k$ is coprime to 6. If $k>1$ then
$k\ge5$ and $u<2$ since $W<32$ (use $\rho<4/3,\phi<5/3$).
Modulo two the register is the field of 64 elements: the irreducible
quadratic and cubic have coprime degrees. The two norm powers are 9
and 21, so $U^3=1$ there. Since $U^k=W=1$ there too, $U=1$ modulo two.
Now $t-t'$ is a multiple of $2\sqrt5$, impossible below 4. Hence $k=1$.

### Do the three familiar steps reach every unit?

**Yes, up to sign.** Take a positive unit $X$. The
[quadratic minimum](../research/recursive/six/parts.md#a-third-step-that-comes-back-exactly)
and [cubic unit bound](../research/recursive/six/parts.md#which-unit-keeps-long-products-small)
give $G(X)=\phi^g$ and $P(X)=\pm\rho^j$. The sign is $(-1)^g$ by
taking the full norm both ways. At $\rho=2,\phi=3$ modulo five the
golden conjugates coincide. So $P(X)$ is a nonzero square there.
Since $-1$ is a square but 2 is not, $j=2p$. Divide by $D^g\rho^p$
to leave exactly $W^n$. The two norms fix $g,p$ and the signed slot
then fixes $n$. Since $W=\phi/D^3$ and $D=\rho(\phi-\rho)$, this is
equivalently a unique word in powers of $\phi,\rho,\phi-\rho$ up to
order. This classifies units, not arbitrary nonzero inputs. Forming
the norms or clearing the factors may exceed machine width.

[Replay](../../examples/unity_clock.rs) every signed kernel step that fits:
`cargo test --locked --offline --features experimental --example unity_clock norm_kernel`.

## How large a single error can six reads correct?

**Up to 14 on the returning loop, 114 on the mixed unit clock.** Keep the
same marked origin, signed integer readings and move costs above. At most
one read has an additive integer error; its position and sign are unknown.
No seventh acquisition is needed inside the bound. The mixed clock loses
a direction modulo seven but wins here: the question is how close two
valid tapes can come when only two positions may differ.

For each schedule take the following remainders as a key. Every valid
tape has key zero, so a damaged tape has the key of the error alone.

**Loop.** Write the six reads as two rows, reversing the last three back
into basis order. Take $(1,-2)$ down each column modulo 5 and $(7,10,1)$
across each row modulo 23. These annihilate the corresponding factors of
$G$. They impose three independent conditions at 5 and two at 23, hence
index $5^3·23^2=|\det G|$. Their joint kernel is exactly the tape lattice.

Two errors of magnitude at most 14 with equal keys must occupy the same
row: a nonzero error always shows there modulo 23. In one position equal
keys require equal amounts modulo 115. In different columns both amounts
must be multiples of 5. After dividing by 5 the possible nonzero products
modulo 23 are $\pm\{7,14\},\pm\{10,20\},\pm\{1,2\}$ respectively,
all distinct. But **15 in the second slot** looks like **5 in the first**:
$15·10\equiv5·7\pmod{23}$. Their difference is a valid tape whose first
reading, repeated after the return, is $-5$ instead of zero.

**Mixed.** Apply each polynomial below to every consecutive window it
fits, constant coefficient first. The trace modulo a prime sums the
conjugate contributions with multiplicity, so only the distinct surviving
products need be roots of the check polynomial.

- Modulo 5 both golden roots become 3. Scaling the plastic cubic by
  that root gives $X^3+X-2$.
- Modulo 23 the plastic roots are $3,10,10$. The two scaled golden
  quadratics give $(X^2-3X-9)(X^2-10X-100)$, with coefficients
  $(3,-1,-10,10,1)$ modulo 23.
- Modulo 7 use $(-4,-1,1,1,-2,1)$ from the
  [power expression for seven times golden](../math/frames.md#one-product-basis-where-the-seven-comes-from).

The shifted checks at each prime are independent by their leading terms.
Their combined index $5^3·23^2·7$ again equals the absolute determinant.
At 5 the six check columns have different nonempty supports; at 23 their
slopes are $0,-3,7,-1,10,\infty$, all different. Therefore equal keys in
different positions require **both** amounts divisible by 5 and 23.
Within one position the difference must be divisible by 805 since every
column also shows at 7. This separates zero and all errors through 114.
At 115 the third and fourth slots have equal keys, including at 7.
Their difference gives a valid tape $(0,0,115,-115,0,0)$ whose next mixed
read is $-575$ by the sextic, not zero.

The determinant argument covers unrestricted integer entries. The
`one_signed_trace_error` replay checks all keys inside each bound, lifts
corrected **unwrapped** tapes and runs both sources at each collision
through the actual register. The extra read there witnesses different
futures, not successful six-read correction. A checked overflow is not
evidence against a source. Outside the model even a valid correction
can name the wrong entry.

## GA proof and inverse

Use a coefficient frame in Euclidean $\mathrm{Cl}(6,0)$ over $\mathbb Q$, not a claim that its geometric product equals field multiplication. Encode the state as a grade-one vector of dimensionless field coefficients and each trace row by its dual vector. The scalar part of their product is the readout $y_j$. The sixfold wedge of the reader covectors is $\det M$ times the ordered dual volume blade. Its vanishing says the reader directions fail to span; its nonvanishing is the exact observability certificate. Under a passive rebase $x'=Sx$, use $M'=MS^{-1}$, so $M'x'=Mx$. A new basis alone buys no independent reading. Even a nonzero difference may be null under an indefinite metric; testing a squared length is not this rank test.

For mixed reads the unique rational solution is $M^{-1}y$. Accept an integer entry only if **every** coefficient is integral. The index of the attainable observations in the integer observation lattice is $|\det M|$; it is not a signal-to-noise ratio or a guarantee against tampering. Pure readers cannot distinguish 1 from $1+(2\phi-1)\rho$: both appropriate partial traces of the difference vanish. At mixed stride 1 the corresponding readouts are `(6,0,6,12,14,55)` and `(6,10,21,32,89,180)`. The edited packet `(6,0,6,12,14,56)` has no integer preimage.

**Alignment limit.** At unknown initial phase $h$, the port sees $g^{h+jk}x$. The pairs $(x,h)=(1,0)$ and $(g^{-1},1)$ produce identical readings for *every* $j$ and stride. Here $g^{-1}=(\phi-1)(\rho^2-1)$ is an allowed integer register, not an artificial real perturbation. No number of later same-clock samples recovers that missing origin. A known reset, phase receipt or independent reference that separates these two entries is necessary. A checksum can reject some inconsistent packets; it cannot authenticate a consistent wrong phase.

**Controlled forgetting.** Retain only the first five mixed unit-stride samples. Since the six rows are independent, the remaining rational ambiguity has dimension exactly one. For example, entry `(-32,-126,38,46,92,-46)` and unity both give `(6,0,6,12,14)`. Their sixth readings are **860** and **55**. Saving that scalar as a receipt makes discarding the full register lossless on the image; actually discarding it makes the projection many-to-one. A new aligned sixth reading from the same trajectory resolves the distinction again. Recalculating on the five retained values cannot. The alternative comes from clearing the denominators of the last column of the inverse matrix, not from searching for a lucky collision.

**Supervisory use.** A downstream consumer can discard details if its decision is constant on each resulting fiber. If two compatible entries would call for different advice (for instance, simplify versus run more tests), the reduced signal does not license either choice. Keep the prior mode, ask for a distinguishing observation, or explicitly apply a policy for uncertainty. Hysteresis requires that retained prior mode and a switching rule. These linear reads do not establish that a controller will settle at φ or ρ, nor do they authorize a code change or a test run.

## Can three contenders share one plastic step?

**Yes for a frozen entry modulo seven.** The coefficient field $K_7=\mathbb F_7[\phi]$ is quadratic (5 is nonsquare). The plastic cubic splits there with distinct roots $5,2\phi,2-2\phi$. Project onto each evaluation by multiplying by
$$e_t=\frac{\rho^2+t\rho+t^2-1}{3t^2-1}.$$
The numerator is the cubic divided by $X-t$; the denominator is its value at $t$. Thus $e_t$ evaluates to one at $t$ and zero at the other roots. These projectors sum to one, are trace-orthogonal by zero products and commute with both steps. Each gives a $K_7$ line, a plane over $\mathbb F_7$. Common invariant subspaces are closed under the projectors and $K_7$ scalars, so any nonzero projection supplies its entire plane. Three disjoint summands are maximal; the rational register instead is a field.

**One contribution per name per epoch.** Publish the immutable input $x$ and assignments before sharing a fresh [64-bit word](../../examples/support/receipt.rs). A relaxed `fetch_or` returns the preceding post and withdrawal sets $P,W$; OR in the event for the next snapshot. In either, live actors $S=P\setminus W$ give
$$x+(\rho-1)\sum_{i\in S}e_{t_i}x.$$
All three give $\rho x$. The bitsets alone give the atomic receipt; the projectors split the move. A live bit alone lets post, clear, retry give $1,0,1$ instead of $1,0,0$. Withdrawal also blocks late posts. Keep old events out of new epochs. This orders only that word, not deadlines, winners or external effects.

At $x=4$ actor three adds $4(\rho-1)e_{2-2\phi}=(3,0,1\mid-1,-2,1)$ modulo seven. The [mixed recurrence](#which-six-moves-expose-the-missing-residue) never sees it; one golden step changes the trace difference from zero to one. The [replay](../../examples/unity_clock.rs) checks projections on each basis vector and, with 64-bit atomics, both snapshots at every prefix of all $6!$ event orders including retries of prior events.

### Which history can I discard?

**Keep two actors for mixed traces, three if a golden probe may follow.** Start at 4. Probe a copy; equate histories iff readings agree now and after every common event sequence including retries.

| What the caller can ask for | Distinct histories needed | Minimum grow-only bits |
| --- | ---: | ---: |
| Total trace at any mixed tick | 9 | 4 |
| Also the total trace after one golden step | 27 | 6 |
| Both original event sets | 64 | 6 |

By linearity only actors seen by some permitted probe matter. The first changes the initial trace by 4; the second changes it by zero but the next mixed trace by 5. Only the golden option exposes the third.

Withdraw the others: live now differs from fresh and withdrawn, and posting separates those last two. These three states suffice since withdrawal wins forever. Raw receipts also distinguish withdrawal alone from both events. Hence $3^2,3^3,4^3$ respectively. Five rewritable bits index 27 states, but successively posting and withdrawing each visible actor requires two new grow-only bits per actor; the paired sets attain this.

The replay partitions 64 receipts by readings, then splits whenever one of six events separates successor classes. Stability gives agreement for every continuation by induction.

## Can I withdraw a displacement after someone else advances the clock?

**Yes for launch coordinates.** Let $P$ multiply by $\rho$ on the [integer lattice](../../src/ring.rs). Give actor $i$ signed ticks $k_i$ and displacement $d_i$ at the origin. For the [live set](#can-three-contenders-share-one-plastic-step) $S$ keep

$$k=\sum_{i\in S} k_i,\qquad x=P^k\left(x_0+\sum_{i\in S}d_i\right).$$

No live change means no motion. For a join ($s=1$) or departure ($s=-1$), distribute the new power:

$$k'=k+s k_i,\qquad x'=P^{s k_i}x+s P^{k'}d_i.$$

Subtract at the **surviving clock**. From 1, posts $(1,1),(2,0)$ in either order give $2\rho^3$. Withdrawing the first gives $\rho^2$, not $2\rho^2-1$. In reverse order current-coordinate commands $x\mapsto P^{k_i}(x+d_i)$ give $\rho^3+\rho$ instead.

Names matter: from zero, shifts $\rho^3,1,\rho$ with no ticks give the same point for actor one alone or the other two together, since $\rho^3=1+\rho$. Withdrawing one leaves zero versus $1+\rho$. Even a live mask misses prior withdrawal on a late post.

All $4^m$ flag patterns occur, so exact snapshots need $2m$ bits besides the table (32 names per word). Each event costs one `fetch_or`. Rebuilding sums live moves and takes $|k|$ steps. Transport from the preceding point takes $|k_i|+|k'|$ on change, not necessarily cheaper. Neither writes back a point or retracts earlier reads.

The [bounded replay](../../examples/unity_clock/launch.rs) admits signed eight-bit ticks. Before sharing, require $2^K(\|x_0\|+\sum_i\|d_i\|)\le2^{127}-1$ with $K=\sum_i|k_i|$ and maximum coefficient norm. Each step either way at most doubles the norm. Intermediate exponents lie between subset sums, hence within $\pm K$; the final sum or difference is itself a subset result. This suffices, not necessarily sharply. With 64-bit atomics all six events from every one of 64 patterns agree with reconstruction, covering retries and orderings by induction.

## Replay and scope

`cargo test --locked --offline --features experimental --example unity_clock` checks six basis columns on three clocks at strides ±1 through ±9, the pure collision, five-read ambiguity and a packet with no integer preimage. Ranks 2, 3 and 6 modulo $2^{61}-1$ bound rational ranks from below. Mixed strides 1, 8 and 9 cost 5, 40 and 45 ticks for the same rank. Prefer five here. A live advantage needs restricted access, alignment and measured precision and costs, not just these checked `i64` fixtures.

The special charged cubics at [−3 and +3](pump/pi.md) concern a different operation. Their Cardano product has unit magnitude at both charges, while the two auxiliary factors themselves have unit magnitude only at +3. Neither identity supplies a timestamp or an additional read here. The result is a test of unity **relative to a model and an aligned reference**, not a universal detector or an allocator.
