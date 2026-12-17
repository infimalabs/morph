# What does hiding one block of the Leech lattice hide?

Fix the three octonion blocks of [Wilson, *Octonions and the Leech lattice*, §§3–4](https://webspace.maths.qmul.ac.uk/r.a.wilson/pubs_files/octoLeech1rev.pdf), each in a copy of the $E_8$ coordinate lattice. His [conditions on the pair sums and the total](#when-can-a-leech-product-be-halved) make the allowed triples **not** the direct sum $E_8^3$. In his normalization $N=(|x|^2+|y|^2+|z|^2)/2$ each block's energy includes the factor $1/2$. Here the input is promised to be one of the 196,560 shortest vectors, all of squared length four.

Wilson’s §3 constructs the families before counting them. For a root $\lambda$ of $L$ and signed units $j,k$, start with $(\lambda s,\lambda,-\lambda)$. Right-multiply blocks 1 and 3 by $j$, then blocks 2 and 3 by $k$, to get $((\lambda s)j,\lambda k,-(\lambda j)k)$. The other families are $(2\lambda,0,0)$ and $(w,wj,0)$ with $w=\lambda\bar s$ in the pair-sum lattice. In each family put the exceptional block in each of the three positions. Section 4 identifies the lattice and excludes shorter vectors; just multiplying the parameter counts does not check membership.

| Exceptional energy | Other two energies | Shortest vectors per exceptional position | All positions |
|---:|---:|---:|---:|
| 4 | 0, 0 | 240 | 720 |
| 0 | 2, 2 | $240\cdot16$ | 11,520 |
| 2 | 1, 1 | $240\cdot16^2$ | 184,320 |

Take the third block as the sensor. A fixed root with one nonzero block has that block at the sensor once in three positions. With two nonzero blocks the sensor sees either the zero or one of two twos. With three it sees either the two or one of two ones. Thus:

| Reading | Compatible shortest vectors |
|---:|---:|
| 0 | $2\cdot240+3,840=4,320$ |
| 1 | $2\cdot61,440=122,880$ |
| 2 | $2\cdot3,840+61,440=69,120$ |
| 4 | $240$ |

**Section versus projection.** Requiring $z=0$ leaves a sixteen-dimensional section with 4,320 shortest Leech vectors. This is a count, not a proof of a lattice isometry. Dropping $z$ instead yields a read $(x,y)$ on *all* inputs. Even the full read $(0,0)$ leaves 240 compatible vectors $(0,0,2\lambda)$, one for each root $\lambda$. Their third energy is four, not zero. Outside the shortest-shell promise the same read admits arbitrarily large multiples. Conversely, two nonzero block energies do not give their directions or certify a proposed lattice point.

[`leech::shortest_completions`](../../../src/experimental/leech.rs) counts matches of any partial energy triple from the three families. It uses Wilson's classification; it does not independently enumerate the lattice or assume a uniform prior. The [fiber card](../../atlas/sense.md#sensefiber--is-the-reading-enough-to-decide) records what the projection forgets. The counts do not derive Leech from a plastic delay, and dropping a block is not the golden fold of the $E_8$ root shell.

Replay the zero-reading checks with `cargo test --locked --offline --features experimental --lib leech::tests`. Replace `leech::tests` with `a_trio_reads_the_census_counted_for_wilsons_blocks` for the independent Golay enumeration: it compares all $6^3$ partial energy reads with the three-family count, not just the shell total.

For an explicit vector crossing an eight/sixteen cut whose two projections are **not** allowed section vectors, see [the Golay octad and its 256 glue classes](octad.md).

At squared length $2n$, the [shell count modulo 23](../plastic/two-and-three.md#what-does-a-leech-shell-count-modulo-23) equals the number of integer solutions of $2x^2+xy+3y^2=n$, also taken modulo 23.

## When can we stop looking for shortest vectors?

**At 196,560 distinct verified vectors.** There is an independent
upper bound that uses only dimension 24, integrality and minimum
squared length four. Pick one representative $v$ per antipodal pair.
On any other shortest line, $t=\langle v,x\rangle$ at either shortest
vector is an integer with $|t|\le2$: both $v+x$ and $v-x$ are nonzero,
so $8\pm2t\ge4$. Thus the homogeneous quintic

$$P_v(x)=t(t^2-\|x\|^2/4)(t^2-\|x\|^2)$$

vanishes there and takes value $4\cdot15\cdot12=720$ at $v$.
Evaluation on the representatives proves independence. There are
only $\binom{28}{5}=98{,}280$ degree-five monomials in 24 variables.
The [shell replay](../../../examples/pump_entry/hermitian_corner/walk_repairs.rs)
checks membership and squared length after removing duplicates. Reaching
twice that dimension certifies completeness, not the block counts.

**What else does equality buy?** Any real reading with $f(-v)=-f(v)$
extends to a unique homogeneous quintic: sum $f(v)P_v/720$ over the
representatives. This changes coordinates, not storage. Even allowing
all degrees through four cannot do this for every odd reading. Taking
the odd part leaves linear and cubic terms; multiply the linear terms
by $\|x\|^2/4$ on the shell to get just $\binom{26}{3}=2{,}600$
available coefficients.

**Why not use a packing bound?** In OpenAI’s *Ten proofs*,
[`SpherePacking.lean`](https://raw.githubusercontent.com/openai/ten-proofs/94bc0feb6a9ff12c7d31d6de640a725c9d43d2b6/SpherePacking.lean)
studies the Cohn–Elkies density bound, not the
number of contacts. For example, in its unit-separation convention take
$g(x)=(1-\|x\|^2)e^{-13\|x\|^2}$ in dimension 24. It is nonpositive
outside the unit ball. With Fourier phase $-2\pi i x\cdot\xi$,
differentiating the Gaussian transform gives

$$\widehat g(\xi)=(\pi/13)^{12}e^{-\pi^2\|\xi\|^2/13}
\left(1/13+\pi^2\|\xi\|^2/169\right)>0.$$

So this trial gives a density ceiling of
$\frac{\pi^{12}}{2^{24}12!}\frac{g(0)}{\widehat g(0)}
=13^{13}/(2^{24}12!)$. The Leech density $\pi^{12}/12!$ is below
it; neither number tells us how many balls touch one ball.

Normalizing the vectors to unit length does give
a spherical code with inner products at most $1/2$, but
[`MetricCodes.lean`](https://raw.githubusercontent.com/openai/ten-proofs/94bc0feb6a9ff12c7d31d6de640a725c9d43d2b6/MetricCodes.lean)
(`main_general`) bounds size only for sufficiently large dimension.
Its eventual kissing bound cannot hold here: $2^{0.39661\cdot24}<735$.

In lattice coordinates
[`EhrhartVolumeInequality.lean`](https://raw.githubusercontent.com/openai/ten-proofs/94bc0feb6a9ff12c7d31d6de640a725c9d43d2b6/EhrhartVolumeInequality.lean)
(`ehrhart_volume_inequality_for_sets`) does apply to the closed ball
of Wilson radius two. It is compact, convex, full-dimensional, centred
at zero and contains only zero as an interior lattice point. But the
same volume bound $25^{24}/24!$ applies at every smaller positive
radius, where the boundary contains **no** lattice points. The shell
itself is not a convex body.

## When can a Leech product be halved?

**One shortest input decides this for a whole family of left multipliers.**
For the product below, try $(s^2,s,s)$, of block energies $(2,1,1)$.
If the halved product lands in the lattice on that input, it does so on
every input. Of the 240 choices $(2\lambda,0,0)$ with $\lambda$ a root,
112 pass. The choice matters even though all 240 have the same three energies.

**Conventions and cited result.** Use the basis $e_0=1,e_1,\ldots,e_7$ and
oriented triples $(1,2,4)$ and their translates modulo seven on the imaginary
indices. The lattice $L$ consists of integer coordinates of even sum or
half-odd coordinates of odd sum. Put
$$s=(-1+e_1+\cdots+e_7)/2,\qquad A=Ls,\qquad B=L\bar s.$$
Wilson requires each block in $L$, each pair sum in $B$ and the total in $A$.
Here $A+B=L$ and $A\cap B=2L$. [Köplinger, §§2–4, Theorem 1.1 and
Remark 1.3](https://arxiv.org/html/2611.28058v1#S1.Thmtheorem1) gives closure
under a **full** bilinear product, not closure of the shortest shell. His raw
squared lengths are twice the ones here. Keep the two right products defining
$A,B$ unchanged. For the left action swap indices 1 and 2 by $\sigma$ and put
$T_\lambda x=\sigma((\sigma\lambda)(\sigma x))$. By the block routing in
[Definition 3.3](https://arxiv.org/html/2611.28058v1#S3.Thmtheorem3),
$$\tfrac12(2\lambda,0,0)\star(x,y,z)
   =(T_\lambda x,T_\lambda z,T_\lambda y).$$
The extra division is the question here.

**Parity test, proved by a finite calculation.** For any $\lambda\in L$ the
map works exactly when
$$\lambda\cdot(e_1+e_4+e_5+e_6)\in2\mathbb Z.$$
Indeed the block swap is harmless. It suffices for $T_\lambda$ to carry
$L,A,B$ into themselves, and this is necessary. Apply it to $(a,a,a)$
for $a\in A$: the total gives $3T_\lambda a\in A$, and the first block
gives $2T_\lambda a\in2L\subset A$. Apply it to $(b,-b,0)$ for $b\in B$:
the pair with zero gives $T_\lambda b\in B$. The two sublattices span $L$.

Use the basis $s,d_1,\ldots,d_6,2e_7$ of $L$, where $d_i=e_i-e_{i+1}$.
The last seven span the even-sum integer slice with first coordinate zero,
and $s$ steps that coordinate by a half. Add $d_1$ to $d_3$ and $d_6$,
then double $d_1$. This gives a basis for the even-pairing subgroup:
all columns pass and the index is two. For each new column as $\lambda$,
the [integer replay](../../../examples/pump_entry/hermitian_corner/half_product.rs)
checks the three inclusions on the original basis and its right products
by $s,\bar s$. The test for $L$ is integral pairing with its basis by
self-duality; for $A,B$ it is **even** pairing with their respective bases
since right multiplication doubles the Gram matrix.

For the other coset take $\lambda=1+e_1$. Since $s^2=-s-2$, the test
triple has pair sums $-2,2s$ in $B$ and total $s-2=(s+2)s$ in $A$.
But $w=T_\lambda(s-2)=(-3,-2,1,0,0,1,0,1)$ is not in $A$:
$w\bar s$ starts with real coordinate 2 and has $e_2$ coordinate 1,
impossible in $2L$. By additivity, adding any passing multiplier cannot
repair this failure. This proves the single-input test.

**Why 112?** Split the *multiplier* coordinates into $(0,2,3,7)$ and
$(1,4,5,6)$. On integers the parity test and even total require an
even sum in each block: $D_4\oplus D_4$. Subtracting $s$ from any
passing half-odd vector leaves just such an integer vector, and adding
it back always works. These are the only two cosets.

Negate coordinate zero so that $s$ has all entries $1/2$. On each
block apply the orthogonal Walsh matrix
$$\frac12\begin{pmatrix}
1&1&1&1\\1&-1&1&-1\\1&1&-1&-1\\1&-1&-1&1
\end{pmatrix}.$$
Every even-sum integer input gives four integers of sum twice the
first input. The matrix is its own inverse, so it preserves $D_4$
onto itself. It sends the four halves to $(1,0,0,0)$. Thus the second
coset becomes odd-sum in both blocks. Together the two give exactly
$D_8$, the integer vectors of even total. Its roots have two nonzero
entries, each $\pm1$. There are $2\binom42\cdot4=48$ within one block
and $4\cdot4\cdot4=64$ across blocks. This identifies the allowable
parameters, not a decomposition of the Leech lattice.

**Counted.** `cargo test --locked --offline --features experimental --example pump_entry half_product`
also checks the inclusions separately on all roots. The 48 integral and
64 half-integral successes include $1+e_j$ precisely for $j=2,3,7$.
All 128 failures are at the total alone. For every successful root the
octonion norm law doubles squared lengths, so the image has index
$2^{24/2}=4096$ and shortest squared length eight, not four.

**Which inputs pass a rejected multiplier?** Precisely those whose
total $t=x+y+z$ lies in $2L$. It suffices to use $\lambda=1+e_1$:
adding a good multiplier changes the output by a lattice vector.
This representative preserves $L$ and $B$, so the only test left is
the map
$$A/2L\longrightarrow L/A,\qquad t\longmapsto T_\lambda t\bmod A.$$
Both sides have sixteen elements since multiplication by $s$ doubles
squared lengths in eight dimensions. The map is well defined because
$T_\lambda(2L)\subseteq 2L$. It has **rank four** over the binary field.
For a small certificate take $a_i$ to be the first four basis vectors
of $L$ above, each multiplied on the right by $s$. Pair the output
with those same $a_i$ modulo two; this ignores $A$ since its Gram is
even entry by entry. On the four inputs $a_i$ the bit patterns are
$1110,0001,1001,0101$ (first pairing at the right). Their sixteen
sums are distinct, so they distinguish every class. The replay checks
all sixteen sums.

Because every pair sum lies in $B$, each block equals $t$ modulo $B$.
Thus $t\in A\cap B=2L$ exactly when all three blocks lie in $B$.
A zero block suffices; a block of energy one rules it out because
$B=L\bar s$ has only even energies. Hence every rejected multiplier
still admits **all 720** inputs of type $(4,0,0)$ and **all 11,520**
of type $(2,2,0)$, but **none** of the 184,320 of type $(2,1,1)$,
including permutations. Compare $(2s,0,0)$ with $(s^2,s,s)$ above.

## When does a stretch return the additive lattice?

**Every 14th plastic tick or every sixth padded golden tick**, in the
following marking. Reuse the axes $H=(e_1,e_2,e_4)$, $D=e_3$ and
$HD=(e_7,e_5,-e_6)$, but now label $D$ by the **real** diagonal
$(1,-1)$ of [the split product](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes).
In each block the change of coordinates and its inverse are
$$r+hH+dD+kHD\longleftrightarrow (a,u,f,b)=(r+d,k-h,k+h,r-d),$$
$$2(r,h,d,k)=(a+b,f-u,a-b,f+u).$$
This identifies vectors, not products: $D^2$ changes from $-1$ to $+1$.

Fix $a,b$ and transport the triples by $W,W^{-\mathsf T}$, with
plastic $T(x,y,z)=(y,z,x+y)$ and padded golden $G(x,y,z)=(y,x+y,-z)$.
Write words in **time order**, left to right. Each tick preserves the split
product and its indefinite norm. Undo the chart **after** the whole word.
The same blockwise criterion above applies: preserve $L,A,B$. Inclusion
is equality by determinant one. Thus returning powers form a subgroup
of the integers, including the inverse ticks.

Here is the [exact certificate](../../../examples/pump_entry/hermitian_corner/split.rs).
Write $m=7$ for plastic or $3$ for padded golden. In each lattice, pair
each **quadrupled** output basis vector against each **doubled** basis
vector of that lattice. The required divisors are 8 for $L$ and 16 for
$A,B$ by duality. Through tick $2m$, $L,B$ pass precisely at multiples
of $m$, but $A$ only at multiples of $2m$. In fact the same input
$s^2\in A$ rules out both maximal proper divisors: at tick two pairing
against $s^2$ leaves 12 modulo 16, and at tick $m$ pairing against
$(e_1-e_2)s$ leaves 8, with the stated scalings. At $2m$ even though
the lattice returns, the shortest vector $(2s,0,0)$ grows longer.
This is not a symmetry of the shortest shell or the positive Leech metric.

**After a known switch history, at most fourteen more forward ticks
restore the lattice.** This bound is sharp, not a price for undoing the
matrix. The first nonempty returns are `GGGGGG` and `GGTGGT` only.
The mixed one takes $(2s,0,0)$ from squared length 4 to 28.

Let $\mathcal H$ be the stabilizer of the marking. It suffices to know
$W\bmod4$: a change by multiples of four changes both transported integral
triples by $4p,4q$, since the dual uses cofactors. The block changes by
$2(q-p,q+p)$ on the $H,HD$ axes, in $2L$ since the half-change has even
sum. This lies in both $A$ and $B$. Every determinant-one residue lifts
to an integral determinant-one matrix: reduce by row additions and
signed swaps, since every odd pivot is $\pm1$ modulo four.

Modulo four, $\mathcal H=K\sqcup JK$, where $J$ is `GGTTTGTTTGGG` and
$$K=\{I+2X:X=X^{\mathsf T},\ X\mathbf1=0\text{ over }\mathbb F_2\}.$$
The three off-diagonal bits determine the diagonal and force trace zero
for $X$. The replay checks these sixteen residues on all three bases.
Only $I$ has no entry congruent to two, ruling out every other signed
permutation. Thus only the identity matrix keeps the positive metric
as well: on a block the ordinary square is
$(a^2+b^2+|u|^2+|f|^2)/2$, so an integral isometry requires orthogonal $W$.

Search backwards from home by left multiplication by $T^{-1},G^{-1}$.
For each new $W$ mark the sixteen residues $W\mathcal H$ at once: they
give the same lattice image. Only the home representative passes the
basis test. The **2,688** disjoint sets exhaust the group: modulo two
there are $7\cdot6\cdot4$ ordered bases, each with $2^8$ lifts since
fixing determinant modulo four imposes one linear bit. So the first
distance found is the shortest forward repair. After `T` it is eight
(`GGTTGGTG`); seventeen positions need fourteen, including `TGTGTTTG`.

Reaching a chosen position and coming home costs at most **27** ticks,
not 28. Run the same search forwards and add the two distances **at
each position**. `GGGTGTTGTTTGT` needs 13 out and 14 back;
`TTTTGGTTTGGTTT` needs 14 out and 13 back. These are lattice trips,
not [identity words](../recurrences/steps.md#what-can-forward-switches-undo).

| Ticks | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Reach | 1 | 2 | 4 | 8 | 16 | 32 | 61 | 114 | 200 | 344 | 524 | 638 | 513 | 211 | 20 |
| Repair | 1 | 2 | 4 | 8 | 15 | 30 | 58 | 111 | 207 | 339 | 522 | 638 | 531 | 205 | 17 |

**Tracking return takes twelve bits.** To answer “home?” after any
further word, store the current position, not the matrix. Each tick
permutes the positions, so a suffix can send only one of them home.
A shortest repair therefore distinguishes its starting position from
every other one. This includes the empty word at home. All 2,688
positions are reachable, so a deterministic tracker needs that many
states: eleven bits fail and twelve suffice.

With only $h$ ticks left to ask, each position at repair distance
$\le h$ still needs its own state. All farther positions give the same
answer to every allowed suffix: no. At 13 ticks those 17 positions share
one state, leaving $2\,688-17+1=2\,672$ distinguishable cases. At 14
ticks every pair can be distinguished. Replay the distances with
`cargo test --locked --offline --features experimental --example pump_entry fourteen_forward_ticks`.

**Which [plane probe](../sensing.md#how-much-more-does-it-cost-to-identify-the-plane)
keeps the marking?** Apply $C_p(X)=(pX)p$ in every split block for an
integral $p$ of norm one. The trace-two choice
$$p_*=(0,(4,3,2),(4,-3,-4),2)$$
passes the same basis test, with inverse $C_{\bar p_*}$. So does every
such $p\equiv p_*\pmod4$: the action is integral polynomial and the
inverse chart sends $4\mathbb Z^8$ into $2L$. To keep a moved lattice,
conjugate the probe by the known paired prefix. The original probe
fails after `T` and after either six-reading prefix `TTTTTT` or
`TTGTGG`. Their lattice repairs cost eight and ten more ticks respectively.

No **finite-order** probe of this kind can finish every identification.
Modulo two the split image of $L$ is a totally singular four-space
$\mathcal C$ excluding the unit, with $\operatorname{tr}s=1\bmod2$
(checked on the basis sums). Since
$C_p(s)=\operatorname{tr}(ps)p-\bar s$ by alternativity, preservation
forces $\operatorname{tr}(ps)p\equiv1\bmod\mathcal C$. Thus $p=1+c$
modulo two with $c\in\mathcal C$; $1=N(1+c)=1+\operatorname{tr}c$
forces even trace. Finite order gives $p^{2n}=1$ by acting on the unit.
The equation $p^2-(\operatorname{tr}p)p+1=0$ leaves only scalars at
trace $\pm2$ (a nonzero square-zero part would grow), or trace zero.
In both cases the [volume readings](../recurrences/steps.md#can-seven-volume-readings-recover-the-marked-plane)
of the left marker $E$ and right marker $F$ tie:
$\|pE\|^2=\|Fp\|^2$. Every paired prefix fixes both. Allowing the
inverse command rather than requiring periodicity removes that restriction.

**Keeping every position without tracking it.** An integral norm-one
$p$ preserves every moved lattice **exactly when $p\equiv\pm1\pmod4$**.
Indeed $C_p$ is then identity modulo four
even after conjugation by any paired word. For necessity the replay
enumerates the $4^8$ residues, retaining $N(p)=1\bmod4$. On the home
lattice and its first five plastic images, test $C_{W^{-1}p}$ on the
three bases, where $W$ acts by the paired rule. This is the pullback
because paired words preserve the product. Only $\pm1$ pass all six
tests; both lift to actual units. No lifting assumption on rejected
classes is needed.

For example take $p=(5,4v,4g,-3)$ with $g^tv=-1$. This entire family
works and can still separate any finite list: in the
[moving-list argument](../sensing.md#how-much-more-does-it-cost-to-identify-the-plane)
the scalar half-sum and half-difference are $1,4$, both nonzero, and
the sphere becomes $|X|^2=16+|Y|^2$. The choice depends on the surviving
planes and hands, not on the position of the lattice.

## Can opposite turns reach the same Leech vectors?

**Yes.** Drop the final block swap and apply $X=T_{e_2}$, $Y=T_{e_3}$,
$J=T_{e_7}$ on all three blocks. Each preserves the lattice: subtract
identity from the corresponding successful half step above. The operators
square to $-I$ and anticommute in pairs, by polarizing the left alternative
law on orthogonal imaginary units. Thus each is onto, with inverse its negative.

Put $F_\pm=I\pm X$. Since $F_-=F_+(-X)$, the two images are **the same**
sublattice of index $4096$. And $F_+F_-=F_-F_+=2I$, while $F_\pm^2=\pm2X$.
Any two steps therefore reach exactly $2\Lambda$. At one step the quotient
is $(\mathbb Z/2)^{12}$, and even knowing the whole image does not tell
which sign was used.

**The turn acts on operators.** Compose rightmost first and set $Z=XY$.
These are linear maps, so regrouping compositions is legitimate.
For $B(a,b,c)=aX+bY+cZ$, the quaternion rules give
$$F_+ B(a,b,c) F_+^{-1}= B(a,-c,b).$$
Indeed $F_+$ commutes with $X$, $F_+Y=ZF_+$ and $F_+Z=-YF_+$.
Conjugation by $F_-$ reverses this quarter turn. Its scale cancels.
For [the marked clocks](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes)
$G(a,b,c)=(b,a+b,-c)$ and $P(a,b,c)=(b,c,a+b)$, we get an identity
without division on the lattice for every integer triple $w$:
$$B(Pw)F_+=F_+B(Gw).$$
This relates **outputs on the same input**, not orbits. The outputs have
equal length after one tick, but the next tick receives different coordinates.
Neither expanding clock acts here as a Leech isometry.

**Why not just use $J$ for the third axis?** The signed product
$\Omega=XYJ$ commutes with all three operators. In each block the marked
table gives $-1$ on coordinates $0,2,3,7$ and $+1$ on $1,4,5,6$.
Since $Z=-\Omega J$, using $J$ in place of $Z$ turns the second group
the wrong way. These are two real twelve-dimensional spaces, not an
integral splitting: projecting the block $s$ of $(s^2,s,s)$ onto either
group mixes zero and half-odd coordinates, outside $L$.
The `half_product` replay checks both signs on the eight coordinate
directions per block and all three input axes.

## What changes if we read the sign between turns?

**Two uninterrupted half steps reverse the sign. An intervening sign
measurement makes the final result a fair split**, under the following
extra assumptions. Use complex unit amplitudes on the 24 real axes,
the usual Hermitian inner product, and the Born rule: a sign projector
$P$ has probability $\|P\psi\|^2$, and a recorded branch continues
from the normalized projection. If the record is discarded, sum the
branch probabilities, not the amplitudes. None of these measurement
rules follows from lattice membership.

The real signed rotations are orthogonal and square to $-I$. Hence
$A_X=iX,A_Y=iY,A_J=iJ$ are Hermitian involutions, with product
$-i\Omega$. Each $\Omega$ sign $\omega$ has complex dimension twelve.
Within it $A_X$ exchanges the two $A_Y$ signs, giving six dimensions
each. Pair each positive basis vector $\psi$ with $A_X\psi$. In this
ordered pair $A_X$ swaps the entries, $A_Y=\operatorname{diag}(1,-1)$
and $A_J=\omega\left(\begin{smallmatrix}0&-i\\ i&0\end{smallmatrix}\right)$
by the product identity. Thus each handed sector contains six copies
of a two-dimensional Pauli action.

On either sector take $U=(I+X)/\sqrt2$. It is unitary since
$X^*=-X$, and $U^2=X$. For $A_Y\psi=\psi$, the terms of
$U\psi=(\psi+X\psi)/\sqrt2$ have opposite signs and equal weight.
Without an intermediate read the next step gives $X\psi$, certainly
negative. With $P_\pm=(I\pm A_Y)/2$ inserted, the two unnormalized
outputs $UP_\pm U\psi$ are $(\psi+X\psi)/2$ and $(X\psi-\psi)/2$.
Their positive parts cancel coherently; measured separately each of
the four sign histories has probability $1/4$. The
[integer replay](../../../examples/pump_entry/hermitian_corner/half_product.rs)
clears denominators on all eight axes of the repeated block.

This compares two protocols, not two reductions modulo two. The
normalized $U$ does not even preserve the rational lattice coordinates.
Classical complex waves can exhibit the same cancellation; the calculation
does not establish a physical measurement law or a quantum advantage.

## How much does the signed split share with a half step?

**Six of twelve parity checks.** Let $S_-,S_+$ be the intersections of
$\Lambda$ with the two sign spaces of $\Omega$, and $S=S_-\oplus S_+$.
Both $S$ and $F\Lambda$ for $F=I+X$ have index $2^{12}$, but satisfying
both costs eighteen independent bits, not twelve or twenty-four.

**Recover the sections.** Keep only the four coordinates of one sign in
each block. The zeros rule out half-odd blocks. Here are the restricted
tests on four integers, with sums taken modulo four:

| Lattice | Condition |
|---|---|
| $L$ | Even sum |
| $B$ | All even |
| $A$ | All even with sum 0, or all odd with sum 2 on the minus side and 0 on the plus side |

The [half-product replay](../../../examples/pump_entry/hermitian_corner/half_product.rs)
checks all $4^4$ residues against each right-product basis, enough since
$4\mathbb Z^8\subset 2L=A\cap B$. Pair sums in $B$ force the three
blocks to agree in parity at each position. Their total in $A$ therefore
forces one parity across all twelve entries, with exactly the indicated
sum test on the twelve. Conversely those conditions suffice.

Dividing the entries by two gives the even-sum integers $D_{12}$ and
one translate by a vector of halves. Take all positive halves on the plus
side and negate the first on the minus side. This is $D_{12}^+$ up to
that sign. It is unimodular: $D_{12}$ has index two in $\mathbb Z^{12}$,
the translate doubles its density, and the translating vector has
integral pairings with $D_{12}$ and square three. Wilson's metric thus
gives $S_\pm\cong\sqrt2 D_{12}^+$. Each Gram determinant is $2^{12}$.
Each has $4\binom{12}2=264$ shortest vectors, with two entries $\pm2$
before division. Odd entries cost at least six in squared length.

**Compare the two tests.** The product of the determinants gives
$[\Lambda:S]=2^{12}$ by unimodularity. Also $2\Lambda\subset S$ since
$I\pm\Omega$ land in the sections. Either section alone represents all
of $S/2\Lambda$: the kernel is its double (halving does not change
support), so its image already has the required $2^{12}$ elements.

Now $v\in F\Lambda$ exactly when $Fv\in2\Lambda$, since $F^2=2X$ and
$X$ is an automorphism. On either section $F$ scales lengths by $\sqrt2$,
so its determinant has magnitude $2^6$. Its image contains the double
of the section, again by $F^2=2X$. Thus on the twelve bits of
$S/2\Lambda$ it has rank six and kernel dimension six. That kernel is
$(S\cap F\Lambda)/2\Lambda$. The replay counts its 64 classes using
each section separately and tests membership by Wilson's three conditions.

For example $(2(e_0+e_3),0,0)$ belongs to $S_-$, but its only preimage
under $F$ starts with $e_0+e_3-e_2-e_7$, outside $B$. Conversely put
$w=e_1+e_4+e_6+e_7=-(1+e_1)\bar s\in B$. Then $(w,-w,0)\in\Lambda$,
but its image under $F$ has minus part starting with $e_7-e_3$,
again outside $B$ when paired with the zero block. This vector lies
in $F\Lambda$ but not $S$.

## How many of the four binary tests are independent?

**Three directions, not four.** Work in $V=\Lambda/2\Lambda$ and write
$x=1+X,\ y=1+Y,\ z=1+J,\ w=1+\Omega$. The signs disappear, so these
operators commute and square to zero. The first three give the half-step
images. The fourth has kernel $S/2\Lambda$: indeed $v+\Omega v\in2\Lambda$
exactly when both signed projections are integral. Its image is the same
space, by inclusion and dimension.

| Images required | Dimension of their intersection in $V$ | Dimension after composing |
|---|---:|---:|
| Any one | 12 | 12 |
| Any two distinct | 6 | 6 |
| Any three distinct | 3 | 3 |
| All four | 3 | 0 |

**Three surviving bits.** Since $1+w=(1+x)(1+y)(1+z)$, we have
$xyz=xyw$. Thus it suffices to apply $H=(I+X)(I+Y)$ to the plus
section, which represents the image of $w$. In the divided coordinates
of $D_{12}^+$ above, each block in order $1,4,5,6$ has matrix
$$H=\begin{pmatrix}
1&-1&1&1\\
1&1&1&-1\\
-1&-1&1&-1\\
-1&1&1&1
\end{pmatrix}.$$
We reduce modulo $2D_{12}^+$, not coordinate by coordinate: membership
requires one parity throughout and total sum divisible by four. The
differences across the two successive block boundaries give outputs
with block parities $110$ and $011$. Every nonzero combination has
mixed parity. The all-half vector gives $(1,1,-1,1)$ in each block,
all odd but of total sum six. It supplies a third independent class.
The replay checks the kernel on each signed section: 512 of 4096
classes, hence rank three.

**Why this suffices.** Choose three vectors whose $xyz$ images are
independent. Their translates by the eight square-free monomials in
$x,y,z$ are independent too. In any relation take a term of least
degree and multiply by the variables missing from it. Only its own
monomial survives, contradicting independence of the three images.
This accounts for all 24 dimensions: three free copies of
$\mathbb F_2[x,y,z]/(x^2,y^2,z^2)$.

Intersecting the first three images keeps exactly the monomials
containing all required variables. The same count works for any
selection of up to three: exchanging $x$ and $w$ while fixing $y,z$
is an involution by the product identity, and likewise for the other
variables. Every triple product equals $xyz$, so the fourth requirement
removes nothing. But the fourth **operation** kills the result. Even
before reduction, on the image of $I+\Omega$ we have $J=-XY$, giving
$$H(I+J)(I+\Omega)=2(I+Y)(I+\Omega).$$
The `half_product` replay checks this identity on each block axis.

## Can a closed walk reveal the entire starting state?

**Yes, with three fixed readings at eight instants, even modulo any
power of two.** Work with the marked turns above, not the half steps.
Read the lattice inner products with these three shortest vectors:

$$
(s^2,s,s),\quad (w,-w,0),\quad (0,w,-w),\qquad w=e_1+e_4+e_6+e_7.
$$

Read once before moving, then after each turn of
$X,Y,X,J,X,Y,X$ in time order: the word `1213121` of the
[split scan](../representations.md#can-one-scalar-read-the-whole-split-state-without-a-reset)
with letters $X,Y,J$. Finish with $-J$ to return. Indeed
$XYX=Y$ and $YJY=J$, so the first seven turns together are just $J$.
Replacing those seven by their composite preserves the destination
but discards six intermediate readings per probe.

**Why eight?** Up to sign the prefixes visit every ordered monomial
$X^iY^jJ^k$ with $i,j,k\in\{0,1\}$ once: their exponent triples are
$000,100,110,010,011,111,101,001$, the reflected Gray order of the
[ordinary scan](../representations.md#what-does-the-same-word-read-on-ordinary-octonions).
Any longer word in these signed
turns still gives at most eight independent linear readings per probe,
by anticommutation and the three squares. Thus two fixed probes never
suffice. With three, a closed walk needs at least eight ticks since
the final read repeats the initial one. These bounds also follow modulo
two by counting distinguishable states. The prefix order does not
require identifying ordinary multiplication with split multiplication.

**Which precisions work?** Pull each probe back by the inverse prefix.
The [exact replay](../../../examples/pump_entry/hermitian_corner/half_product.rs)
checks the lattice conditions, squared length four, and return on each
axis. The Gram determinant of the 24 rows (ordinary doubled-coordinate
dot products divided by eight) is $3969^2$. Since the lattice is
unimodular the reading map has absolute determinant $3969=3^4 7^2$.
In particular it distinguishes integral states given exact readings;
not every integral list can occur.

For the individual factors use the doubled block rows. Compared with
an integral lattice basis their coordinate change has absolute determinant
$8^{12}$ by the same Gram normalization. Thus their Smith factors agree
at every odd prime with those of the readings; the latter have no factor
of two. At odd primes each row and its signed $\Omega$ mate split by
sum and difference. Thus use the first four prefixes $I,X,YX,Y$ up
to sign on each section separately. The plus section contributes four
factors of 3, the minus section two of 7, and no other odd factors.
Combining in divisibility order gives twenty ones followed by
$3,3,21,21$. Hence modulo $m>1$ each attainable list has exactly
$\gcd(m,3)^2\gcd(m,21)^2$ preimages in $\Lambda/m\Lambda$.
For $m$ coprime to 21, invert the reading matrix in a lattice basis
modulo $m$. Modulo 3 four directions disappear; modulo 7 two disappear.
More turns with these probes cannot repair either loss.

**Change four readings or add four?** Either buys an integer left inverse
without changing the walk. Fewer cannot: the original rank modulo three
is 20 and one row can raise it by at most one.
Call the original probes $p,q,r$ in order.

**Keep 24 readings.** At instants 6 and 7 keep $p$ but replace $q,r$ by
$(a,-\mu,0),(0,\mu,-\nu)$, where
$$
a=e_0+e_1+e_2+e_4,\qquad b=-e_0+e_1-e_2+e_4,\qquad
c=-e_3+e_5+e_6+e_7.
$$
Use the same pair $(\mu,\nu)$ at both instants. Both probes move by a shortest vector.
Together the replacements preserve the instantaneous Gram matrix (twice
the $A_3$ Cartan matrix). The full reading determinant then has magnitude one.
The four choices $(\mu,\nu)=(a,b),(b,a),(b,c),(c,b)$ cost respectively
$6128,7216,18540,23256$ in expected squared reconstruction error,
against $704/21$ for the original real inverse. Here reading errors
have mean zero and identity covariance, and state error uses the Wilson norm.

**Keep all the old readings.** Read the extra shortest probe
$$ f=(e_5-e_6,\ e_0-e_4-e_6-e_7,\ e_5-e_6) $$
once from each $\Omega$ pair $\{0,5\},\{1,4\},\{2,7\},\{3,6\}$.
Among the 70 four-instant subsets, 16 meet all pairs, 48 miss one
and 6 miss two. For $f$ each missed pair leaves one Smith factor 3;
all other factors are one. Thus $0,1,2,3$ works but $0,1,4,5$ leaves
two missing directions modulo three.

For another lattice probe $m$ read on any such transversal, the test is
as follows. Let $W$ have the undoubled lattice basis as columns and
$A$ be the original reading matrix in that basis, three rows per instant.
Take entries $1,2,4,5$ (zero-based) of $21(m^\mathsf{T}W/2)A^{-1}$
as $(\alpha,\beta,\gamma,\delta)$: the coefficients on $q$ and $r$ at
instants 0 and 1. The factor 21 clears denominators by the Smith form.
The four rows must generate the missing quotient
$\mathbb F_3^4\oplus\mathbb F_7^2$: the tests are
$\alpha\delta-\beta\gamma\ne0\bmod3$ and $(\alpha,\gamma)\ne(0,0)\bmod7$, respectively.

To check the test for **any** lattice probe, reduce the rows of
$21A^{-1}$ modulo each prime. They span the possible classes because
the lattice is unimodular. Row reduction on columns $1,2,4,5$ at three
and $1,4$ at seven gives respectively four and two pivots. Apply the
prefixes as signed permutations of the old rows to each of the $3^4$
and $7^2$ combinations of the reduced basis rows. The first four images
have full rank exactly under the respective tests above. Switching to a
mate changes at most a sign on each component by the $\Omega$ splitting.

**Which shortest probe is quietest?** Write the added probe in the old
rows, $m=\sum_iu_ip_i$. Then $\Gamma u=\rho$, where $\Gamma$ is the old
row Gram and $\rho_i=\langle p_i,m\rangle$ are the old readings of $m$.
Each prefix permutes the old rows up to sign, preserving both the
ordinary coefficient norm and $\Gamma^{-1}$. Between distinct pairs the
relative monomial has one or two letters, so it squares to $-I$ and is
skew for both forms. Thus on any transversal the four **coefficient
vectors** have Gram $hI$ and $\Gamma^{-1}$-Gram $kI$, with $h=|u|^2$ and
$k=u^\mathsf{T}\Gamma^{-1}u$. The 28-reading real error is then
$704/21-4k/(1+h)$. Both $21u$ and $441\Gamma^{-1}$ are integral, so the
whole shortest shell can be scored exactly. Read at $0,1,2,3$,
110,976 of the 196,560 shortest probes repair both primes, 1,776 only
three, 80,400 only seven and 3,408 neither. Among those repairing both,
$k/(1+h)$ peaks at $9812/2065$ on exactly 144 probes. All have block
energies $(1,2,1)$, and $f$ is one of them, so its $12848/885$ is
optimal. To pick out the 144, start with the 192 shortest probes
$(x,y,x)$ with $x$ a $D_4$ root on $I_+=\{1,4,5,6\}$, $y$ of squared
length two on $I_+$ and on its complement, and $x\cdot y=1$. For each
of the 24 roots $x$, all eight such $y$ are equally quiet and repair
seven. Keep the six that also repair three.

**Equally quiet is not equally repairing.** The real error sees only $h$
and $k$. Exact repair sees the classes of $21u$ modulo 3 and 7 at the
four instants. For $x=-e_1-e_4$ the middles $y=e_0-e_1-e_5-e_7$ and
$y=e_0-e_1+e_5+e_7$ give equal $h$ and equal $k$. The first probe's
four ternary classes span all four missing directions. The second's
span only two, so two directions stay lost modulo three.

**What is one more reading worth?** Allow just the extra $f$ readings
at $0,1,2,3$. Each lowers the real least-squares error by exactly
$9812/2065$, regardless of which of the other three we keep. Indeed,
stack the chosen coefficient vectors as rows of $U$. Fitting the old
readings together with the new ones gives the fitted old readings
covariance $(I+U^\mathsf{T}U)^{-1}=I-U^\mathsf{T}U/(1+h)$, since
$UU^\mathsf{T}=hI$. Taking the trace against $\Gamma^{-1}$ subtracts
$k/(1+h)$ per row. With a flat charge in squared-error units below
that saving, take all four; above it, take none. At equality every
subset ties on that bill, but only all four restore an integer left
inverse. This comparison assumes the stated noise and no other cost.

With a hard cap of 24 and only the original and four replacements
above on offer, keep the original for real error alone. If every
integral record must have an integral preimage, choose $(a,b)$.
Its unchanged instantaneous Gram does not protect the full inverse.

**Same readings, different decoders.** With $f$ the 28-reading real
least-squares error falls to $12848/885$, the optimum above. The integer
left inverse is **not** that real decoder.
The integer error is at least 96 for any number of readings:
an integer left inverse has rank 24, hence at least 24 nonzero columns.
Each is a lattice state of squared length at least four. Under the same
noise assumption their squared lengths sum to the error, at least 96.
Equality requires exactly 24 shortest columns, so the corresponding
24 readings must already form a unimodular map.

The [repair replay](../../../examples/pump_entry/hermitian_corner/walk_repairs.rs)
checks the four replacements, all 70 Smith profiles for $f$, the
exact errors (extra readings at $0,1,2,3$) and the shell scores. It lists
the shell from Wilson's three energy patterns, checks each vector
against the lattice conditions, and takes completeness from the count
196,560. At instants $0,1,2,3$ it checks the signed row permutations
behind $hI$ and $kI$, and it confirms the transversal test against the
rank of the classes on every shortest probe. It uses the row Gram's 24
nonzero eigenvalues: the sum of their reciprocals is the ratio of
elementary symmetric functions $e_{23}/e_{24}$. Run [the Wilson tests](../identities/frames.md#recover-a-wilson-state-from-a-closed-walk).

**Which symmetry saves a score?** For the fixed instants and old rows, negating a probe negates $u$ and every repair row but leaves both quadratic forms and both ranks unchanged. Thus 98,280 antipodal representatives suffice to score this shell, not to recover a signed reading. The replay expands both signs into the [independent Golay census](octad.md#a-trio-reads-the-whole-census) and checks both scores. Dropping one sign fails; replacing it by the equally quiet probe above keeps the count and energies but fails both the signed census and the ternary repair comparison.

**Which generators preserve exact repair?** Fix both the old 24 rows and
the four extra instants $0,1,2,3$. The extra rows for probe $v$ are
$v,-Xv,XYv,-Yv$. Applying $X$ or $Y$ to the probe right-multiplies this
operator list and permutes it up to sign, since $X^2=Y^2=-I$ and
$XY=-YX$. This leaves the added span, and hence its gain over the old
span, unchanged modulo both 3 and 7. The [marked turns](#can-opposite-turns-reach-the-same-leech-vectors)
are integral isometries, so they permute the shortest vectors. Negation
is already $X^2$. The resulting order-eight group has no nonidentity
element fixing a nonzero vector: each such element is $-I$ or squares to
$-I$. Thus 24,570 representatives suffice for the **rank comparison**,
with no claim that one representative preserves the sign of a reading.

The two equally quiet probes remain in different orbits: the first
raises rank from 20 to 24 modulo 3, the second from 20 to 22; both raise
rank from 22 to 24 modulo 7. This rules out grouping just by block energy
or noise score. For a different set of extra instants, check the signed
permutation again instead of assuming the group still works. Replay
`cargo test --locked --offline --features experimental --example pump_entry wilson_turns_preserve_the_fixed_repair_span`.

## Which readings can a replacement probe repair?

**Even if we choose the three fixed lattice probes, the least finite
index is nine. Two readings must change to get an integer inverse.**
Both bounds are sharp: replace
$r$ by the shortest vector $u=(ls,l,l)$ with $l=e_1-e_0$. The reading
matrix $M$ of $p,q,u$ has $|\det M|=9$ and Smith factors $1^{22},3,3$.
Changing its middle readings at instants 0 and 3 works, as shown below.

**Why nine?** The original index $3969$ is odd, so the 24 original rows
form a basis over the rationals with odd denominators. Group the eight
actions as $1,X,Y,XY$ and their $\Omega$ mates, up to sign. The first
four act as quaternion units. Expanding three new probes in this basis
therefore gives two $3\times3$ quaternion matrices $C,D$, one per half.
On the two sign sections the coefficient changes are $C_\pm=C\pm D$:
a row of quaternion coefficients $a$ on the new probes becomes $aC_\pm$
on the old ones.

Write $n$ for the complex determinant using blocks
$\left(\begin{smallmatrix}z&w\\-\bar w&\bar z\end{smallmatrix}\right)$
for $z+wj$. It is nonnegative (quaternion elimination gives a product
of squared lengths; block swaps have positive sign). The real determinant
is its square. Thus the new index is $(63\,n(C_+)n(C_-))^2$.
Its rational square root is an integer. The two determinants agree
modulo two. If even, the root is divisible by four. If odd, the inverse
of $C_-$ still has odd denominators. Write $C_+C_-^{-1}=I+2K$. Then
$$ n(I+2K)\equiv1+2\operatorname{tr}_{\mathbb C}K\equiv1\pmod4 $$
since each diagonal block has trace twice its real part. Thus the two
determinants agree modulo four and their product is an odd square
modulo four. The root is $3\bmod4$ in this case. Either way a positive
root is at least three.

**Why not change just one row?** At an odd prime of rank loss the
quotient by the row span cannot have dimension one: the induced $X,Y$
are invertible and anticommute. At two, the [free module above](#how-many-of-the-four-binary-tests-are-independent)
identifies the span with the image of a three-by-three matrix over
$R=\mathbb F_2[x,y,z]/(x^2,y^2,z^2)$. Eliminate unit pivots. Two or
more remaining rows lose at least two dimensions even modulo $(x,y,z)$.
A single remaining nonunit squares to zero, so its multiplication has
rank at most four out of eight. Thus some prime always loses at least
two directions, and one replacement restores at most one.

**Which two?** For the modified triple, only middle readings at two
instants that are not mates.
Write $Q_t$ for the row reading $q$ at instant $t$. Write $g(t)=i+2j+4k$ for the address of
$P_t=\pm X^iY^jJ^k$; it equals $t\oplus\lfloor t/2\rfloor$. Mates are the
$\Omega$ pairs $\{0,5\},\{1,4\},\{2,7\},\{3,6\}$ above: since $\Omega=XYJ$
has address 7, their addresses differ by 7.

**The tetracode obstruction.** Modulo 3 the left kernel of $M$ is
two-dimensional. It is spanned by relations among the $Q_t$ alone:
$$c_1=(-1,1,0,-1,1,1,1,0),\qquad c_2=(1,1,1,0,1,-1,0,1),\qquad \textstyle\sum_t c_{i,t}Q_t\in3\Lambda.$$
Replace any two readings by any lattice probes. If a nonzero kernel
vector vanishes on both replaced rows, it remains a relation, and 3
still divides the determinant. Each column $(c_{1,t},c_{2,t})$ is a point of
the projective line over $\mathbb F_3$. Mates give the same point, and
the four pairs give all four points. So the determinant can be prime to 3
only when $Q_t,Q_{t'}$ are replaced at non-mate instants: 24 of the 28
pairs. On instants $0$–$3$, $c_2$ and $-c_1-c_2$ are $(1,1,1,0)$ and
$(0,1,-1,1)$. These are the tetracode generators of the $E_8$ row in the
[θ-adic tower](../ladder/lattice.md#do-the-rank-12-and-rank-24-lattices-fold-the-same-way).

The loss sits in these rows. They have norm 4 in the reading pairing,
mates pair to $\pm2$, and all other pairs are orthogonal. That is
$(\sqrt2A_2)^4$, with Gram determinant $12^4$. They lie in the plane
$\{(x,-x,0)\}$, where Wilson's tests reduce to $x\in B$. So $\Lambda$
meets the plane in a $\sqrt2E_8$ of determinant $2^8$, and there the rows
span a sublattice of index $\sqrt{12^4/2^8}=9$.

**A fixed probe works at 8 pairs.** Let $Z$ contain the eight readings of
$z=(0,0,2(e_0+e_1))$ in the same lattice basis as $M$. The Smith factors
make $F=3ZM^{-1}$ integral. Replace $Q_t,Q_{t'}$ by $Z_t,Z_{t'}$ to get
$N$. Then $NM^{-1}$ is the identity except at rows $3t+1,3t'+1$ (from
zero), where it has the corresponding rows of $F/3$. Expanding along
the unchanged rows cancels the two denominators against $|\det M|=9$:
$$|\det N|=\left|\det F_{\{t,t'\},\{3t+1,3t'+1\}}\right|.$$

This depends only on $d=g(t)\oplus g(t')$. Indeed
$X,Y,J$ anticommute and square to $-I$, so for any monomial $h$ the
product $P_th$ is $\pm P_{t''}$ with $g(t'')=g(t)\oplus g(h)$.
Substituting $hv$ for the state permutes and signs the rows, with each
probe staying in its slot. Since $h$ preserves $\Lambda$, $|\det N|$ is
unchanged. Taking $h=\pm P_t$ moves the pair to addresses $\{0,d\}$:

| $d$ | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---:|---:|---:|---:|---:|---:|---:|
| absolute determinant | 2 | 1 | 5 | 17 | 1 | 2 | 0 |

For mates ($d=7$) the matrix is singular: the index is infinite. Otherwise
the absolute determinant is the index. Each $d$ labels four pairs, so $z$
repairs exactly the 8 pairs with $d\in\{2,5\}$.

**Ternary reduction repairs all 24.** For non-mates let $H$ hold the
columns of $(c_1;c_2)$ at $t,t'$. Center the rows of $H^{-1}(c_1;c_2)$
modulo 3 to get $D$, which has the identity at $t,t'$. Then $T=DQ/3$ is
integral. Subtracting combinations of the kept rows from $3T$ recovers
$Q_t,Q_{t'}$. So replacing
$Q_t,Q_{t'}$ by $T$ divides the determinant by 9, giving index 1. The
live probes $P_tT_1$ and $P_{t'}T_2$ are shortest. The replay finds
only three, $m_k=(2e_k,-2e_k,0)$, with $k=1$ for $d\in\{2,5\}$, $k=4$ for
$d\in\{3,4\}$ and $k=6$ for $d\in\{1,6\}$. A causal version, adding one
reading at a time, is the [prefix rule](../sensing.md#which-reading-replaces-one-that-loses-integer-information).

The [replacement replay](../../../examples/pump_entry/hermitian_corner/replacement.rs)
checks $M$ and its Smith factors, and all 252 placements of $z$ at two
instants. Outside the two middle slots, 3 always divides the determinant.
It also checks the Gram matrix, saturation and code of the $Q_t$, and all
24 reductions. Run [the Wilson tests](../identities/frames.md#recover-a-wilson-state-from-a-closed-walk).

## Which paired octonion rotations also keep the Leech lattice?

**The choice of axes matters.** Use the [Zorn product](../../atlas/frame.md)
with both triples turned by the same integral rotation. There are 24
choices: the columns are signed coordinate vectors and the determinant
must be one. They preserve both real forms: the dot and cross products
are unchanged or turn with the axes, and the rotation commutes with
complex conjugation. In ordinary octonion coordinates fix $1,D=e_3$ and
act identically on the two ordered triples
$$H=(e_1,e_2,e_4),\qquad HD=(e_7,e_5,-e_6).$$
The minus sign comes from $e_4e_3=-e_6$. Call this action $R$.
Changing to the swapped multiplication $x*y=\sigma((\sigma x)(\sigma y))$
transports it to $\sigma R\sigma$. **Do not swap the lattice tests.**

Apply the same map in all three blocks. Here are the counts out of 24
for each requirement separately, then for the full lattice:

| Map | ordinary product | swapped product | $L$ | $A$ | $B$ | Leech |
|---|---:|---:|---:|---:|---:|---:|
| $R$ | 24 | 4 | 24 | 1 | 24 | 1 |
| $\sigma R\sigma$ | 4 | 24 | 24 | 4 | 8 | 2 |

The two in the last entry come from the identity and
$\operatorname{diag}(1,-1,-1)$. The latter **before** transport sends
$2s^2$ to $(-3,-1,1,-1,1,1,1,-1)$, whose dot product with $2d_1s$ is
4 instead of a multiple of 8. Thus it fails on the total lattice $A$.
After transport it preserves the lattice and the swapped product, not
ordinary multiplication. Only the identity passes all three requirements.

**Change the marking.** With $D=e_7$ instead, $HD=(-e_3,-e_6,-e_5)$.
The cyclic permutation of $H$ now acts on imaginary labels by doubling
modulo seven. It preserves the oriented triples and fixes $s$, so it
preserves $L,Ls,L\bar s$. This is a genuine shared third turn, not an
expanding symmetry of a positive lattice.

**Exhaustion by basis tests.** The [rotation replay](../../../examples/pump_entry/hermitian_corner/rotations.rs)
also removes the restriction to a paired frame. A signed-axis automorphism
is determined by the images of $e_1,e_2,e_3$: choose two different
imaginary axes, then a third outside their quaternion algebra, with any
signs. Products force the remaining columns. All $7\cdot6\cdot4\cdot8=1344$
choices pass the 64 basis products. Test each column of the three bases
above by dual pairing, as for the half steps; inclusion implies equality
by orthogonality. Exactly **21** keep the lattice: on imaginary labels
they are $i\mapsto ai+b\bmod7$ with $a=1,2,4$, all signs positive.
For swapped multiplication conjugate the candidates by $\sigma$ first.
Exactly **six** keep the lattice, generated by conjugating the following
list of images of $e_1,\ldots,e_7$ by $\sigma$:
$$ (e_3,e_6,-e_7,-e_4,-e_2,e_5,-e_1). $$
This classifies signed axes acting alike on each block, not arbitrary
real frames or automorphisms of the full 24-dimensional product.

## Which moves between Hopf fibres keep the glue?

Use $R_j$, $\Gamma_j=R_1R_2R_j$ and $\Phi$ from the [marked bridge](../ladder/lattice.md#glue-three-blocks-do-not-just-stack-them).
The [quaternionic Hopf reading](../golden/reflections.md)
$(\langle x,\Gamma_jx\rangle)_{j=3}^7/|x|^2$ sends the 240 roots of $L$ to
the ten signed axes $\pm e_3,\ldots,\pm e_7$, 24 over each: the
[discrete Hopf fibration of $E_8$](https://doi.org/10.1016/0022-3093(93)90351-W).
Replay: `cargo test --locked --offline --features experimental --example pump_entry half_product::transport`.

**Six nearest roots; the first signed step picks one.** Let $x$ lie over
$w$ and let $d\perp w$. Over $d$ the direction nearest to $x$ is
$x+\Gamma_dx$, a vector of $L$ of squared length four. The roots over $d$
nearest to $x$ are the six
$$\tfrac12(I+T)(I+\Gamma_d)x,\qquad T=\pm R_1,\pm R_2,\pm R_1R_2,$$
each at pairing one. Exactly one of them is also nearest to $-R_1x$,
namely $U_{wd}x$ with
$$U_{wd}=\tfrac12(I-R_1)(I+\Gamma_d\Gamma_w).$$
This $U_{wd}$ is orthogonal, permutes the roots and carries $\Gamma_w$ to
$\Gamma_d$.

**A return is not an inverse.** The same rule back gives
$U_{dw}U_{wd}=-R_1$: the fibre returns with the root turned by the first
signed step. Order matters too. From $e_0-e_1$ over $e_4$, the loops
$(4,3,5,4)$ then $(4,3,6,4)$ end at $e_1+e_4$; the other order ends at
$e_0+e_4$. The moves generate 7680 maps, all reached by paths that follow
the current label. The 768 that return over $e_4$ act on its 24 roots as
96 permutations, transitively.

**Which keep the glue.** A map applied to all three blocks keeps Wilson's
lattice exactly when it preserves $L$, $A$ and $B$, by the argument of the
[parity test](#when-can-a-leech-product-be-halved). Each $U_{wd}$ preserves
$B$; none preserves $A$. The images of $A/2L$ are all 64 complements of
$B/2L$ in $L/2L$ on which $|x|^2/2$ is even: the graphs of the $2^6$
alternating maps between the two. They meet $A/2L$ in dimension 4, 2 or 0
for 1, 35 and 28 of them. So $7680/64=120$ of the maps keep the glue, and
Wilson's $\tfrac12(R_3-R_4)(R_4-R_j)$, $j=5,6,7$, generate them.

**One signed root identifies the move.** Decode the image of $e_7-e_0$
(the icosian $1$) as $u$. On a basis the replay checks that each
generator acts by $x\mapsto xu$, not $ux$, with $N(u)=1$. Thus the 120
maps exhaust the [120 norm-one right multipliers](../ladder/lattice.md#glue-three-blocks-do-not-just-stack-them).
In the conjugate tick chart use $y\mapsto\bar u y$.

**Golden up to exchange.** Commuting with these maps implies commuting
with $\Phi$: the list contains $u,\bar u$ with $u+\bar u=\phi$. On each
eigenspace, commuting with right $i,j,k$ means acting by left multiplication
by the image of $1$. Symmetry makes that quaternion real, giving exactly
$\mathbb RI+\mathbb R\Phi$. Mapping $L$ into itself forces integral coefficients:
$(aI+b\Phi)(e_0-e_1)=(a+b)(e_0-e_1)+b(e_6-e_7)$ has zero coordinates, and
a vector of $L$ with a zero coordinate is integral. Since
$\Phi^2=\Phi+I$, this ring is $\mathbb Z[\phi]$, whose units are
$\pm\phi^k$. So the least self-adjoint lattice unit expanding one
eigenspace of $\Phi$ by a positive factor is $\Phi$, by $\phi$; the other
eigenspace gives $I-\Phi$. The marking and the common-block restriction
both enter: nothing here singles out a golden map on an unmarked Leech
lattice.

## Which Leech vectors does the turn of order 23 fix?

A plane lattice whose squared lengths are $2(2x^2+xy+3y^2)$. Every other vector lies in an orbit of 23, and that proves the congruence above from the Golay code alone.

Use the [Golay frame](octad.md#one-coordinate-convention), vectors $x/\sqrt8$ of squared length $\sum x_i^2/8$ whose $x_i$ share a parity $\epsilon$: on places 0 to 22 the bits $(x_i-\epsilon)/2\bmod2$ are the coefficients of a word of the cyclic code, and place 23 holds its parity. The **turn** moves each of places 0 to 22 up one, the last to place 0, and fixes place 23.

**The turn keeps the lattice. Proved.** A word of the cyclic code times $X$ is again a word, with the same parity, so the turn keeps the code. Membership asks for a common parity, a code word and a sum, and a permutation of the coordinates that keeps the code keeps all three. The turn also keeps squared lengths, so it permutes the vectors of each squared length. Its order 23 is prime, so a vector is either fixed or one of an orbit of exactly 23.

**The fixed vectors are a plane lattice. Proved for any turn that keeps the code and has two cycles of odd lengths $m+n=24$.** A fixed vector is $a$ on the $m$ places and $b$ on the $n$, with $a$ and $b$ of one parity $\epsilon$. Its bits $(x_i-\epsilon)/2\bmod2$ form a word of weight 0, $m$, $n$ or 24. A code word has weight 0, 8, 12, 16 or 24, so the bit of $a$ equals the bit of $b$: $a\equiv b\pmod4$. Write $b=a+4k$. The sum $24a+4nk$ must be $4\epsilon$ modulo 8, so $k\equiv a\pmod2$. The two conditions together say $b\equiv5a\pmod8$, and nothing else is asked. Put

$$u=(1^m,(-3)^n),\qquad v=(1^m,5^n).$$

Then $xu+yv$ has $a=x+y$ and $b=-3x+5y$, and conversely $x=(5a-b)/8$ and $y=(3a+b)/8$ are whole numbers exactly when $b\equiv5a\pmod8$. So the fixed vectors are exactly the whole-number combinations of $u$ and $v$. Their constants $(a,b)$ fill a sublattice of index eight in $\mathbb Z^2$, so under the form $\operatorname{diag}(m,n)/8$ the plane has determinant $mn$, the product of the orbit sizes. For the turn of 23, $(m,n)=(23,1)$: $u\cdot u=4$, $u\cdot v=1$ and $v\cdot v=6$, so the squared length of $xu+yv$ is

$$4x^2+2xy+6y^2=2(2x^2+xy+3y^2),$$

of determinant 23: twice the nonprincipal form of discriminant $-23$.

**The count. Proved from the orbits.** Write $N(2n)$ for the number of Leech vectors of squared length $2n$ and $r(n)$ for the number of integer pairs solving $2x^2+xy+3y^2=n$. The fixed vectors of squared length $2n$ number $r(n)$ and the others fall into orbits of 23, so $N(2n)\equiv r(n)\pmod{23}$ for every $n$. This is the [congruence proved from modular forms](../plastic/two-and-three.md#what-does-a-leech-shell-count-modulo-23), and this second proof uses no modular form: no theta series, no Eisenstein series and no class sum. It also shows more than a congruence of counts, because the plane lattice lies inside the Leech lattice. At squared length four the plane holds only $\pm u$, and $196560=2+23\cdot8546$.

**Where the plane degenerates.** $8(2x^2+xy+3y^2)=(4x+y)^2+23y^2$, so $2x^2+xy+3y^2\equiv2(x+6y)^2\pmod{23}$: modulo 23 the form has rank one. Since $2\equiv5^2$, it takes only squares there. When $n$ is not a square modulo 23, therefore, $r(n)=0$ and 23 divides $N(2n)$. The first case is $n=5$, where the [cited theta series](../plastic/two-and-three.md#what-does-a-leech-shell-count-modulo-23) gives $N(10)=4{,}629{,}381{,}120=23\cdot201{,}277{,}440$.

**What is not shown.** The turn is a symmetry of order 23 that permutes coordinates. It is not plastic's step, which stretches by $\rho$ and never returns. The plane carries a form of discriminant $-23$, the discriminant of plastic's law $x^3-x-1$, but no map from plastic's cubic field to the lattice is given, and golden plays no part.

**Proved here or cited?** The fixed plane and the count are proved above and need no source. The classification of Höhn and Mason lists the same lattice as number 227: rank two, discriminant group of order 23, fixed by a whole Mathieu group $M_{23}$ of order 10,200,960, and the lattice fixed by an element of order 23 of the Conway group ([*The 290 fixed-point sublattices of the Leech lattice*, Table 1 and the list by conjugacy class](https://arxiv.org/abs/1505.06420)).

**Counted.** `cargo test --features experimental --lib turn_of_order_23` checks that the turn keeps the code and sends each of the 196,560 shortest vectors to a shortest vector, that exactly $\pm u$ are fixed and the rest form 8,546 orbits of 23, that a vector $(a,\ldots,a,b)$ with $|a|\le15$ and $|b|\le70$ is in the lattice exactly when $b\equiv5a\pmod8$, that the fixed vectors of squared length $2n$ number $r(n)$ for every $n\le300$, and the reduction modulo 23. `cargo test --locked --offline --features experimental --example two_and_three leech_shells` checks that 23 divides the cited $N(2n)$ at every non-square $n\le400$.

### Does the turn of order 23 lift through the plastic clock?

**One residue decides, modulo 599 rather than 23.** Use the [rank-30 section test](../ladder/lattice.md#when-does-the-leech-quotient-lift-to-an-invariant-copy) with this permutation $J$. The plastic triple advances by $Pw+Ax$ while the Leech numerator advances by $Jx$. Write $a_i$ for the rows of $A$ and $F(X)=X^3-X-1$. An invariant copy exists exactly when $b=a_1(J^2-1)+a_2J+a_3$ is an integral row times $F(J)$.

**Why 599?** The eigenvalues of $J$ are all 23rd roots of unity plus one extra 1. For the three roots $r$ of $F$,

$$|\det F(J)|=\left|\prod_r(r^{23}-1)\right|
=\left|\sum_r r^{23}-\sum_r r^{-23}\right|=644-45=599.$$

Indeed $|F(1)|=1$ and $\prod r=1$. The two traces start at $(3,0,2)$ and $(3,-1,1)$ and follow $u_{n+3}=u_{n+1}+u_n$ and $v_{n+3}=v_n-v_{n+2}$. The index is prime, so the row quotient is cyclic.

**Test one column.** Modulo 599 take $z=323$: $z^2=103$, $z^3=z+1$, $z^{23}=1$. Put $v_i=z^{-i}$ on the cyclic labels and $v_{23}=0$. This column satisfies $Jv=zv$. Numerator coordinates work modulo 599 because the lattice contains $8\mathbb Z^{24}$, so its index in $\mathbb Z^{24}$ is a power of two. Thus $bv=0$ tests the whole obstruction: it kills the row lattice of $F(J)$, and the row reading $x_0$ gives 1 on $v$.

**See the defect move.** Put $Ax=(0,0,x_{23})$. The graph $w=(-x_{23},-x_{23},-x_{23})$ is integral. Replace $x_{23}$ by $x_0$ in the coupling and the lift fails. More generally each failure leaves a bounded lattice of **index 599** in the quotient. The first graph row $h_1=bF(J)^{-1}$ has denominator 599, and $599h_1$ modulo 599 lies in the one-dimensional left kernel of $F(J)$. This is the row

$$d(x)=\sum_{i=0}^{22} z^i x_i$$

up to a nonzero factor, since $d(Jx)=z\,d(x)$. The other two graph rows are $h_1J,h_1J^2$ up to integral rows. Hence the integral graph projects exactly onto $\ker d$, of determinant $599^2$. Every nonzero defect returns in 23 ticks, never at zero. For the coupling through $x_0$, start the triple at zero: pairing its value after 23 ticks with the left eigenvector $(1,z^2,z)$ gives $d(x)$ modulo 599 by summing the inputs. `cargo test --locked --features experimental --lib turn_of_order_23_section` replays both couplings on a shortest vector.

## What does plastic's law say about the vectors the turn fixes?

At each prime length it decides which of the two lattices built on the Golay code holds one.

**The lattice with roots. Proved.** Take the whole-number vectors $x\in\mathbb Z^{24}$ whose parities $x_i\bmod2$ form a Golay code word, as $x/\sqrt2$, so the squared length is $\sum x_i^2/2$. A vector of squared length two has $\sum x_i^2=4$: one entry $\pm2$, or four entries $\pm1$, and no code word has weight four. So it holds 48 vectors of squared length two, where the Leech lattice holds none. It is the even unimodular lattice of rank 24 with root system $A_1^{24}$, whose glue code is the Golay code (cited: Conway and Sloane, *Sphere Packings, Lattices and Groups*, [ch. 16, Table 16.1](https://link.springer.com/chapter/10.1007/978-1-4757-2016-7_16)).

**Its fixed vectors. Proved.** The turn keeps the code, so it keeps this lattice too. A fixed vector is $(a,\ldots,a,b)$, and its parity word has weight 0, 1, 23 or 24, so $a\equiv b\pmod2$ and nothing else is asked. With $b=a+2k$ the squared length is

$$\frac{23a^2+b^2}{2}=12a^2+2ak+2k^2=2(k^2+ka+6a^2).$$

The fixed vectors are a plane lattice whose form is twice the **principal** form $x^2+xy+6y^2$ of discriminant $-23$, at $(x,y)=(k,a)$. One code therefore carries both kinds of class of that discriminant: the lattice with roots holds the principal form and the Leech lattice the nonprincipal one. The third class, $2x^2-xy+3y^2$, is the mirror image $y\mapsto-y$ of the second and takes the same values.

**Cited, primes.** For a prime $p\ne23$, the principal form represents $p$ exactly when $x^3-x-1$ has three roots modulo $p$, and $2x^2+xy+3y^2$ represents $p$ exactly when it has none. With one root neither form does. This is class field theory for $\mathbb Q(\sqrt{-23})$; the [prime replay](../../research/phase/station-primes.md#counting-the-roots-of-a-known-prime) checks every unramified prime below 2000.

The [theta difference](../plastic/two-and-three.md#what-does-a-leech-shell-count-modulo-23) gives the principal representation count minus the nonprincipal count as twice the number of roots minus two. Thus in the three-root case the principal form gives four representations and the nonprincipal form none; in the zero-root case only the nonprincipal form represents $p$, twice.

**The rule. Derived.** For a prime $p\ne23$, count the vectors of squared length $2p$ that the turn fixes:

| Roots of $x^3-x-1$ modulo $p$ | In the Leech lattice | In the lattice with roots | First primes |
|---:|---:|---:|---|
| 0 | 2 | 0 | 2, 3, 13, 29, 31 |
| 1 | 0 | 0 | 5, 7, 11, 17, 19 |
| 3 | 0 | 4 | 59, 101, 167, 173 |

So the turn fixes a Leech vector of squared length $2p$ exactly when plastic's law has no root modulo $p$. At $p=2$ these are $\pm u$ and at $p=3$ they are $\pm v$. At 23 the law is $(x-3)(x-10)^2$ with two roots, and only the lattice with roots holds fixed vectors of squared length 46, two of them.

**What is still not shown.** The rule counts the vectors one symmetry fixes. No map from plastic's cubic field into either lattice is given, and nothing here says that plastic's step acts on them.

**Counted.** `cargo test --features experimental --lib turn_of_order_23_reads` finds the fixed vectors of both lattices by membership, compares them with the solutions of the two forms at every $n\le400$, and checks the table at the 77 primes below 400 other than 23: 27 with no root, 40 with one and 10 with three.

## Which Leech vectors does a turn of 21 fix?

A plane lattice with squared lengths $6(x^2-xy+2y^2)$: discriminant $-7$, and three times the squared lengths of the plane the [turn of seven fixes in $E_8$](#which-vectors-of-e_8-does-a-turn-of-order-7-fix).

**Proved by the [two-cycle criterion](#which-leech-vectors-does-the-turn-of-order-23-fix).** Write the lattice on the [21 points and three added points](../plastic/two-and-three.md#do-golden-and-plastic-read-together-modulo-two-reach-24) of the plane that golden and plastic make modulo two, with the code its blocks span. The turn moves the 21 points one hour and the three added points in a cycle. It carries blocks to blocks, so it keeps the code and the lattice. At $(m,n)=(21,3)$ a fixed vector is $s$ on the 21 points and $t$ on the three with $t\equiv5s\pmod8$, and $u\cdot u=6$, $u\cdot v=-3$, $v\cdot v=12$ give the form, of determinant $63=3\cdot21$.

**The factor three. Proved, for the two planes only.** The $E_8$ plane holds the vectors with $a$ seven times and $b$ once, of squared length $7a^2+b^2$. Sending such a vector to $s=(5a-b)/2$, $t=-(7a+5b)/2$ matches the two integer bases, with the second $E_8$ coefficient negated, and $(7s^2+t^2)/8=7a^2+b^2$. The Leech squared length is $(21s^2+3t^2)/8$, so orbits of 21 and 3 in place of 7 and 1 give the three. No embedding of $E_8$ in the Leech lattice is given.

**Limits.** No shortest vector is fixed, and because 21 is not prime no congruence of shell counts follows from the turn alone. The $-7$ is the discriminant of the quadratic field $\mathbb Q(\sqrt{-7})$ inside the seventh roots of one, not of the heptagon's cubic, whose discriminant is 49 (see *What do two clocks share with the prime 7?* [below](#which-vectors-does-a-turn-of-order-31-fix-at-rank-32)). No map from either field to the lattice is given. `cargo test --locked --offline --features experimental --lib leech::plane` checks the coordinate permutation, the rule and the squared lengths for every $|s|\le15$ and $|t|\le70$.

### What moves when plastic advances six hours?

**Eighteen directions move, six stay fixed.** On the [plane of 21](../plastic/two-and-three.md#do-golden-and-plastic-read-together-modulo-two-reach-24), multiplication by plastic's binary root $b$ advances six hours. It cycles three sevens and fixes the three added points. Each seven contributes one constant and six differences. This turn has order seven, unlike the expanding real step.

Average the seven powers of $b$ to project a [Leech numerator](octad.md#one-coordinate-convention) onto its fixed part $p$. Both parts belong to Leech exactly when **the sum on each seven vanishes modulo seven**. Then the means are integers, and $7p$ already belongs, so $49p\equiv p\pmod8$ passes the membership test. Put $4$ at one place in a seven and $-4$ at an added point: this shortest vector fails to split. Choosing the seven gives three independent residues, so the two lattices together have index $7^3$.

Both Gram determinants are $7^3$. To see this directly:

* **Fixed.** Write $s_i$ on each seven and $t_i$ at its added point. All six numbers have one parity $m$. The three octads give every choice of the three cycle bits in a fixed Golay word, and the other three bits are forced since no word has weight one to three. Thus $t_i=s_i+4d_i$ and the sum test says $\sum d_i\equiv m\bmod 2$. The index in the six integer coordinates is $2^2\cdot4^3\cdot2=2^9$. With metric $\operatorname{diag}(7,7,7,1,1,1)/8$ this gives $7^3$.
* **Moving.** The three added coordinates vanish and each seven sums to zero. Write the vector as $y/\sqrt2$. Before the code test, $y$ lies in three copies of the sum-zero integer lattice on seven places, each of determinant seven. Its possible parity words have dimension 18. The Golay words zero at the three added places have dimension $12-3=9$ by the three octads, and are even on each seven by orthogonality to those octads. The index $2^9$ exactly cancels the scaling in the determinant.

**Which way does the clock run?** On the even-parity subspace of each seven the shift has characteristic polynomial $1+X+\cdots+X^6=(X^3+X+1)(X^3+X^2+1)$ over the binary field. Each irreducible factor gives a three-dimensional kernel. But among the $2^9$ allowed parity words the [plane replay](../../../src/experimental/leech/plane.rs) counts $2^6$ killed by plastic's polynomial and $2^3$ by its reciprocal. Reversing the turn exchanges them.

## Does the same turn exist at rank 8 and rank 32?

Yes. At rank 8 a turn of order 7 fixes a plane of discriminant $-7$, and at rank 32 a turn of order 31 fixes a plane of discriminant $-31$, the discriminant of supergolden's law $x^3=x^2+1$. In each rank every other vector lies in an orbit of the turn's length, so the shell counts read the plane modulo the rank minus one.

| Rank | Turn | Lattice | Fixed plane, squared lengths | Discriminant | Law of that discriminant |
|---:|---:|---|---|---:|---|
| 8 | 7 | $E_8$ | $2(x^2+xy+2y^2)$ | $-7$ | none; 7 is the two-clock law's prime |
| 24 | 23 | Leech | $2(2x^2+xy+3y^2)$ | $-23$ | plastic, $x^3=x+1$ |
| 24 | 23 | with 48 roots | $2(x^2+xy+6y^2)$ | $-23$ | plastic |
| 32 | 31 | without roots | $2(2x^2+xy+4y^2)$ | $-31$ | supergolden, $x^3=x^2+1$ |
| 32 | 31 | with 64 roots | $2(x^2+xy+8y^2)$ | $-31$ | supergolden |

### Which vectors of $E_8$ does a turn of order 7 fix?

A plane lattice whose squared lengths are $2(x^2+xy+2y^2)$.

Take $E_8$ as the vectors with eight coordinates, all whole or all half-odd, whose sum is even; the squared length is $\sum x_i^2$. The **turn** moves each of the first seven coordinates up one place, the seventh to the first, and leaves the eighth alone.

**The turn keeps the lattice. Proved.** Both conditions are unchanged by any permutation of the coordinates. The turn keeps squared lengths, and its order 7 is prime, so a vector is either fixed or one of an orbit of exactly seven.

**The fixed vectors are a plane lattice. Proved.** A fixed vector is $(a,\ldots,a,b)$. Membership asks that $2a$ is whole, that $b-a$ is whole, and that $7a+b=8a+(b-a)$ is even. Since $8a$ is even whenever $2a$ is whole, the last condition says that $b-a$ is even, which includes the second. Put

$$u=\left(\tfrac12,\ldots,\tfrac12,\tfrac12\right),\qquad v=(0,\ldots,0,2).$$

Then $xu+yv=(a,\ldots,a,b)$ with $a=x/2$ and $b=x/2+2y$, and conversely $x=2a$ and $y=(b-a)/2$ are whole exactly under those conditions. Since $u\cdot u=2$, $u\cdot v=1$ and $v\cdot v=4$, the squared length of $xu+yv$ is

$$2x^2+2xy+4y^2=2(x^2+xy+2y^2).$$

The plane lattice has determinant $2\cdot4-1=7$, and $x^2+xy+2y^2$ is the only reduced form of discriminant $-7$.

**The count. Proved from the orbits.** Write $N(2n)$ for the number of $E_8$ vectors of squared length $2n$ and $r(n)$ for the number of integer pairs solving $x^2+xy+2y^2=n$. Then $N(2n)\equiv r(n)\pmod7$ for every $n$. The first four shells are $240=2+7\cdot34$, $2160=4+7\cdot308$, $6720=7\cdot960$ and $17520=6+7\cdot2502$.

**Second proof, from cited formulas.** The theta series of $E_8$ is the Eisenstein series of weight four, so $N(2n)=240\sigma_3(n)$ (cited: Serre, *A Course in Arithmetic*, [ch. VII, §6](https://link.springer.com/book/10.1007/978-1-4684-9884-4); the [coefficient list](https://oeis.org/A004009) uses the same indexing). Discriminant $-7$ has one class of forms with two units, so $r(n)=2\sum_{d\mid n}\chi(d)$ with $\chi(d)=(d/7)$ (cited: [Granville, *Binary quadratic forms*, §4.4, (4.4.2)](https://dms.umontreal.ca/~andrew/Courses/Chapter4.pdf)). Euler's criterion gives $d^3\equiv\chi(d)\pmod7$, including zero at multiples of 7, and $240\equiv2$. Hence $N(2n)\equiv r(n)$.

**Where the plane degenerates.** $4(x^2+xy+2y^2)=(2x+y)^2+7y^2$ and 4 is a square, so the form takes only squares modulo 7. When $n$ is 3, 5 or 6 modulo 7, therefore, $r(n)=0$ and 7 divides $N(2n)$; the first case is $N(6)=6720$.

**Counted.** `cargo test --locked --offline --features experimental --test rank_minus_one e8_shells` checks the congruence, the class sum and the zero at non-residues for every $n\le400$. `cargo test --locked --offline --features experimental --test rank_minus_one turn_of_order_7` replays the turn on the library's own $E_8$, in root coordinates with no half-odd numbers: the turn is the product of the reflections in nodes 1 to 6 of `Cartan::e_series(8)`, a chain of six. It checks that the seventh power returns every root coordinate, grows the four shells above to their full sizes from sums of unjoined roots and from twice a root, finds 2, 4, 0 and 6 fixed vectors with the rest in orbits of seven, and checks that the fixed vectors are the whole-number combinations of two of them with squared lengths 2 and 4 and inner product 1.

### Which vectors does a turn of order 31 fix at rank 32?

On one code, the lattice with roots holds the principal plane $2(x^2+xy+8y^2)$ and the lattice without roots holds $2(2x^2+xy+4y^2)$.

**The code. Counted.** Take 32 places. Place $i\le30$ of the first word holds a one exactly when $i$ is a nonzero square modulo 31, and place 31 holds a one, making 16 ones. The code is spanned by that word and its 30 shifts, where a **shift** moves places 0 to 30 up one, the last of them to place 0, and leaves place 31 alone. It has $2^{16}$ words; any two share an even number of ones, so with half the length as its dimension it is its own dual; and its weights are 0, 8, 12, 16, 20, 24 and 32, with 620 words of weight 8. A shift of a shift is a shift, so the shift keeps the code.

**The lattice with roots. Proved.** Take the vectors $x/\sqrt8$ with $x\in\mathbb Z^{32}$ even and the parities of $x_i/2$ forming a code word; the squared length is $\sum x_i^2/8$. Write $x=2c+4z$ with $c$ a code word. Then $\sum x_i^2/8=\operatorname{wt}(c)/2+2\sum z_i(c_i+z_i)$ is even because every weight is a multiple of four, and two such vectors have a whole inner product because two words share an even number of ones. The lattice holds $(4\mathbb Z)^{32}/\sqrt8$, of determinant $2^{32}$, with index $2^{16}$, so its determinant is one: it is even and unimodular. A vector of squared length two has $\sum x_i^2=16$: one entry $\pm4$, or four entries $\pm2$, and no word has weight four. So it has 64 roots.

**The lattice without roots. Proved.** For an even $x$ above, $\sum x_i=2\operatorname{wt}(c)+4\sum z_i$ is a multiple of four. Keep the half $L_0$ where it is a multiple of eight, and add the vector $h=(1,\ldots,1)/\sqrt8$. Since the all-ones word is in the code and $64$ is a multiple of eight, $2h$ lies in $L_0$. Since $h\cdot h=4$ and $h\cdot y=\sum y_i/8$ is whole on $L_0$, the vectors $L_0\cup(L_0+h)$ form an even lattice, again of determinant one. Its odd vectors are the $x$ with every entry odd, the bits $(x_i-1)/2\bmod2$ a code word, and $\sum x_i$ a multiple of eight. It has no root: the even vectors with $\sum x_i^2=16$ are a single $\pm4$, whose sum is not a multiple of eight, and an odd vector has $\sum x_i^2\ge32$. Its shortest vectors have squared length four and number 146,880 (counted).

In [`experimental::rank32`](../../../src/experimental/rank32.rs), `words()` lists the extended code, `contains_with_roots` and `contains_without_roots` test the integer numerators $x$, and `shortest_without_roots()` lists its 146,880 minimal numerators without storing the shell. This construction does not identify the rootless lattice up to isometry among the rank-32 lattices of minimum four.

**The turn** is the shift, applied to coordinates. It keeps the code, the parities and the sums, so it keeps both lattices and each squared length, and its order 31 is prime.

**The fixed vectors. Proved.** A fixed vector is $(a,\ldots,a,b)$. Its word of bits is constant on the 31 turned places, so it has weight 0, 1, 31 or 32, and only 0 and 32 are weights of the code.

- With roots: $a=2s$ and $b=2s+4k$, nothing else asked, and the squared length is $(31a^2+b^2)/8=2(k^2+ks+8s^2)$. This is twice the **principal** form of discriminant $-31$.
- Without roots: the bits agree, so $a\equiv b\pmod4$, and the sum $31a+b\equiv b-a$ must be a multiple of eight. So $b=a+8t$, which includes the first condition, and the squared length is $(31a^2+b^2)/8=2(2a^2+at+4t^2)$. This is twice the **nonprincipal** form. The plane is spanned by $(1,\ldots,1,1)$ and $(0,\ldots,0,8)$, of squared lengths 4 and 8 and inner product 1.

Both planes have determinant 31.

**The counts. Proved from the orbits.** Write $r_A(n)$ and $r_B(n)$ for the numbers of integer pairs solving $x^2+xy+8y^2=n$ and $2x^2+xy+4y^2=n$. The lattice with roots has $r_A(n)$ fixed vectors of squared length $2n$ and the lattice without roots has $r_B(n)$; the rest fall into orbits of 31. The first shells are $64=2+31\cdot2$ and $160704=31\cdot5184$ with roots, and $0$ and $146880=2+31\cdot4738$ without.

**Every lattice of this rank. Proved from one cited fact.** The theta series of an even unimodular lattice of rank 32 is a modular form of weight 16 for the full modular group, and the cusp forms of that weight are the multiples of one form, $\Delta E_4=q+216q^2-3348q^3+13888q^4-\cdots$ (cited: Serre, *A Course in Arithmetic*, [ch. VII, §3 for the dimension and §6 for the theta series](https://link.springer.com/book/10.1007/978-1-4684-9884-4)). Two such series have the same constant term, so they differ by a cusp form, and that one-dimensional space is the bound that makes the comparison finite: the coefficient of $q$, the number of roots, decides it. The two lattices above differ by $64\,\Delta E_4$, and $64\equiv2\pmod{31}$, so

$$\Delta E_4\equiv\tfrac12\bigl(\Theta_A-\Theta_B\bigr)\pmod{31},$$

where $\Theta_A$ and $\Theta_B$ are the theta series of the two forms; the half is whole because each count is even. A lattice with $N$ roots differs from the one without roots by $N\,\Delta E_4$. Hence for **every** even unimodular lattice of rank 32 with $N$ roots, and every $n$,

$$N(2n)\equiv r_B(n)+\frac N2\bigl(r_A(n)-r_B(n)\bigr)\pmod{31}.$$

No congruence between modular forms was cited: the cusp half comes from two lattices that are built here.

**Why the rank minus one. Proved from cited formulas, as a second check.** The series is $E_{16}+(N-16320/3617)\Delta E_4$ with $E_{16}=1+(16320/3617)\sum\sigma_{15}(n)q^n$ (cited: Serre, ch. VII, §4, with $B_{16}=-3617/510$). Euler's criterion at $31=32-1$ gives $d^{15}\equiv(d/31)$, and the class sum for the three classes of discriminant $-31$ gives $r_A(n)+2r_B(n)=2\sum_{d\mid n}(d/31)$ (cited: Granville, as above). With $16320/3617\equiv2/3\pmod{31}$ this is $E_{16}\equiv(\Theta_A+2\Theta_B)/3$, and putting that and the cusp half into the series gives the formula above again. The exponent in Euler's criterion is half the rank less one, which is why the prime is the rank less one, at rank 8, 24 and 32 alike.

**Where the planes degenerate.** $4(x^2+xy+8y^2)=(2x+y)^2+31y^2$ and $8(2x^2+xy+4y^2)=(4x+y)^2+31y^2$, and 4 and 8 are squares modulo 31. So neither form takes a non-residue, and 31 divides $N(2n)$ for every such lattice whenever $n$ is not a square modulo 31. The first case is $n=3$: the two lattices above have 64,543,488 and 64,757,760 vectors of squared length six.

**What does supergolden's law say here? Cited, then derived.** Half the difference $\tfrac12(\Theta_A-\Theta_B)=q-q^2-q^5-q^7+q^8+\cdots$ is the weight-one form [31.1.b.a](https://www.lmfdb.org/ModularForm/GL2/Q/holomorphic/31/1/b/a/). Its coefficients are rational; the field cut out by its Artin representation is the splitting field of $x^3-x^2-1$. Its coefficient at a prime $p\ne31$ is the number of roots of $x^3=x^2+1$ modulo $p$, less one; this is the [class field rule](../../research/phase/station-primes.md#counting-the-roots-of-a-known-prime) for discriminant $-31$, and it is plastic's rule at 23 with the product $\eta(z)\eta(23z)$ in the same place. So for a prime $p\ne31$:

| Roots of $x^3=x^2+1$ modulo $p$ | $r_A(p)$ | $r_B(p)$ | $N(2p)$ modulo 31, with $N$ roots | Without roots | With 64 roots | First primes |
|---:|---:|---:|---:|---:|---:|---|
| 0 | 0 | 2 | $2-N$ | 2 | 0 | 2, 5, 7, 19, 41 |
| 1 | 0 | 0 | 0 | 0 | 0 | 3, 11, 13, 17, 23 |
| 3 | 4 | 0 | $2N$ | 0 | 4 | 47, 67, 131, 149 |

At 31 the law has a double root and a single one, and $r_A(31)=2$, $r_B(31)=0$: the coefficient is again the number of distinct roots less one.

**What do two clocks share with the prime 7?** The two-clock law $x^3+x^2-2x-1$ has discriminant $49=7^2$, and 7 is the only prime in it, as it is the only prime in the plane's discriminant. Its roots $2\cos(2\pi k/7)$ and the plane's $\sqrt{-7}$ both lie in the field of seventh roots of unity. The real cubic and the imaginary quadratic fields intersect only in $\mathbb Q$. For plastic and supergolden it is the **splitting field**, not the cubic field generated by one root, that lies over the quadratic field of the plane and distinguishes the classes of forms. Discriminant $-7$ has one class, so there is nothing for such an extension to tell apart. The two rules at a prime $p\ne7$ are different questions about $p$ modulo 7:

| $p$ modulo 7 | $r(p)$ for $x^2+xy+2y^2$ | Roots of the two-clock law modulo $p$ |
|---|---:|---:|
| 1 | 4 | 3 |
| 2, 4 | 4 | 0 |
| 3, 5 | 0 | 0 |
| 6 | 0 | 3 |

**Where does the parallel stop?** An even unimodular lattice has rank a multiple of eight (cited: Serre, ch. VII, §6), so the prime must be 7 modulo 8: 7, 23, 31, 47, 71 and on. Supersilver's 59 is 3 modulo 8 and has no such rank, since 60 is not a multiple of eight; golden's 5 fails the same way. At 47 the rank is 48 and the cusp forms of weight 24 have dimension two, so one root count no longer fixes the series. [The next section](#how-far-does-the-rule-go-past-rank-32) takes ranks 48, 72 and 80.

**What is not shown.** As at rank 24, the turns permute coordinates and are not a law's step, and no map from a cubic field into a lattice is given.

**Counted.** `cargo test --locked --offline --features experimental --test rank_minus_one one_code` builds the code and checks the facts stated for it, checks membership of every $(a,\ldots,a,b)$ with $|a|\le13$ and $|b|\le70$ in both lattices against the two conditions, compares the fixed vectors with the solutions of the two forms at every $n\le300$, and counts the whole shells of squared length 2, 4, 6 and 8 of both lattices from the weights of the code, against the cited series and against the planes modulo 31. `cargo test --locked --offline --features experimental --test rank_minus_one rank_32` checks the two halves and the formula for 0, 64, 960 and 1,984 roots at every $n\le400$, the zero at non-residues, and the table at the 78 primes to 400: 27 with no root, 40 with one, 10 with three, and 31 itself. The `e8_shells` test also checks the two-clock table at the 77 primes below 400 other than 7.

## How far does the rule go past rank 32?

It holds at rank 48 and at rank 72, and it [stops at rank 80](#why-does-the-rule-stop-at-rank-80), where the count at six enters through a cusp form no plane form gives.

The proof for **all** even unimodular lattices checks each congruence to a cited bound. For two particular lattices at each of 47 and 71 there is also a direct proof: count orbits of a coordinate permutation.

### Which planes can one coordinate turn build?

**Construction.** Let $p$ be one of the five primes below. On the first $p$ places take the indicator of the nonzero squares modulo $p$ and all its cyclic shifts. Append one parity bit to each row; let $C$ be their binary span. At 7 this gives the extended Hamming code, at 23 the extended Golay code (up to reversing the cycle), and at 31 the [rank-32 code](../../../src/experimental/rank32.rs). Row reduction at all five primes gives dimension $(p+1)/2$, orthogonal basis rows of weight divisible by four, and the all-ones word in the span (**counted**). Thus $C=C^\perp$, and every word has weight divisible by four: adding a row subtracts twice an even overlap from the sum of the weights.

**Proved.** Use integer numerators $x$ for vectors $x/\sqrt8$. The lattice $L$ takes $x=2z$ with $z\bmod2\in C$. Its squared lengths $z\cdot z/2$ are even by the weight condition. The allowed $z$ have index $2^{(p+1)/2}$ in the integer lattice; scaling by $1/\sqrt2$ cancels this in the covolume, so the Gram determinant is one.

For the neighbour use $g=(1,\ldots,1,d)$ from the table, still in numerator units. Keep $K=\{x\in L:x\cdot g=0\bmod8\}$, writing $x\in L$ here for numerator membership. The product $x\cdot g$ is always a multiple of four since $g$ is odd and $z$ has even weight. The numerator $4e_1$ gives product four, so $K$ has index two. Adjoin $g$ to $K$: $2g$ belongs to $K$ because its half has all-ones parity and $p+d^2$ is divisible by 16. The new coset is odd and disjoint. Hence $K\cup(g+K)$ again has covolume one; it is even because $g$ has even squared length $(p+d^2)/8$ and integral pairing with $K$.

The turn cycles the first $p$ places. It preserves the generating shifts, fixes $g$, and therefore preserves both lattices. Its fixed space consists exactly of pairs $(a,b)$ denoting $(a,\ldots,a,b)$. In $L$, $a,b$ are even and $b\equiv a\bmod4$: a constant bit on the first $p$ places can extend only to the zero or all-ones word, by the weight condition. The basis $(0,4),(2,2)$ gives squared length twice $[1,1,(p+1)/4]$. In $K$ the extra condition $pa+db\equiv0\bmod8$ reduces to $b\equiv a\bmod8$ for even $a$. Adding $g$ thus gives **all** pairs $b\equiv da\bmod8$, of either parity. Evaluating $(pa^2+b^2)/16$ on this plane gives the last column:

| $p$ | Last entry $d$ of glue | Half the fixed squared length in $L$ | Half the fixed squared length in the neighbour |
|---:|---:|---|---|
| 7 | $-3$ | $[1,1,2]$ | $[1,1,2]$ |
| 23 | $-3$ | $[1,1,6]$ | $[2,1,3]$ |
| 31 | $1$ | $[1,1,8]$ | $[2,1,4]$ |
| 47 | $1$ | $[1,1,12]$ | $[3,1,4]$ |
| 71 | $-3$ | $[1,1,18]$ | $[4,3,5]$ |

At 47 use $(1,1),(0,8)$; at 71 use $(0,-8),(1,-3)$. Both determinants have absolute value eight, the index of the congruence on $(a,b)$, so neither basis misses a fixed vector. Nonfixed vectors have prime orbit length $p$. Each shell count therefore reduces to the representation count of its plane. This builds the first and last forms, **not** the intermediate forms $[2,1,6]$ at 47 or $[2,1,9],[3,1,6]$ at 71: an orbit proof for those would need turns with those integral fixed lattices, not just congruent shell counts.

**Rank 48 short shells.** The syndromes of all four-place subsets are distinct (**counted**). Any word of weight four or eight could be split as the symmetric difference of two such subsets, contradicting that check. Thus below squared length six an even numerator has no entries equal to two modulo four: their support would be a code word of weight at most eight. Odd numerators already cost at least $48/8=6$. At squared length two there are just the $96$ single signed fours in $L$, none in $K$. At four, the $4\binom{48}{2}=4512$ pairs of signed fours belong to both. In the formula below $N_4/2=2256=48\cdot47$ on both sides, while $N_2/2$ is $48\equiv1$ or zero. This gives exactly $r_1$ or $r_*$, respectively. The neighbour has minimum **four**, not the minimum-six extremal series.

**Replay.** `cargo test --locked --offline --features experimental --test rank_minus_one residue_planes` checks the code certificates, both lattice membership tests against the two plane bases on $|a|\le16,\ |b|\le80$ at 47 and 71, and both rank-48 short-shell counts. It does not enumerate the large codes.

### Which plane forms are there at 47, 71 and 79?

**Counted.** Write $[a,b,c]$ for $ax^2+bxy+cy^2$. A class of forms and its inverse take the same values, so one reduced form stands for both.

| Prime | Rank | Classes | Reduced forms |
|---:|---:|---:|---|
| 47 | 48 | 5 | $[1,1,12]$, $[2,1,6]$, $[3,1,4]$ |
| 71 | 72 | 7 | $[1,1,18]$, $[2,1,9]$, $[3,1,6]$, $[4,3,5]$ |
| 79 | 80 | 5 | $[1,1,20]$, $[2,1,10]$, $[4,1,5]$ |

Write $r_a(n)$ for the number of integer pairs at which the form starting with $a$ takes the value $n$, and $\Theta_a=\sum_nr_a(n)q^n$ for its series. Write $r_*$ and $\Theta_*$ for the last form in its row. Each form takes its first number twice and nothing smaller.

### What are the counts at rank 48 and rank 72?

**Proved from cited bounds and a finite count.** Let $N_2$, $N_4$ and $N_6$ be the numbers of vectors of squared length two, four and six in an even unimodular lattice. They are even, since $v$ and $-v$ come together. At rank $p+1$ with $(p,d)=(47,2)$ or $(71,3)$, for every $n$,
$$N(2n)\equiv r_*(n)+\sum_{i=1}^{d}\frac{N_{2i}}{2}\bigl(r_i(n)-r_*(n)\bigr)\pmod p.$$

*Step 1, the series.* Put $m=(p+1)/8$. The theta series of the lattice is a modular form of weight $4m$ for the full modular group, and those forms are the combinations of the $d+1$ products $\Delta^jE_4^{m-3j}$ with $0\le j\le d$ (cited: Serre, ch. VII, §3 and §6). The product with $j$ has whole coefficients and starts at $q^j$. So whole combinations of them give one series $X=1+O(q^{d+1})$ and cusp forms $g_i=q^i+O(q^{d+1})$ for $1\le i\le d$, and the theta series is exactly $X+\sum_iN_{2i}\,g_i$.

*Step 2, what has to hold.* The formula says
$$X\equiv\Theta_*,\qquad g_i\equiv\tfrac12(\Theta_i-\Theta_*)\pmod p.$$

*Step 3, a finite check is enough.* Let $F$ be a left side and $G$ the right side beside it.

- $G$ is a modular form of weight one on $\Gamma_0(p)$ with the quadratic character of $-p$ (cited: Zagier, [*Elliptic Modular Forms and Their Applications*](https://people.mpim-bonn.mpg.de/zagier/files/doi/10.1007/978-3-540-74119-0_1/fulltext.pdf), §3, the theorem of Hecke and Schoeneberg). So $G^2$ has weight two and no character.
- The Eisenstein series $E_{p-1}=1-\frac{2(p-1)}{B_{p-1}}\sum_n\sigma_{p-2}(n)q^n$ is $1$ modulo $p$, because $p$ divides the denominator of the Bernoulli number $B_{p-1}$ and not its numerator (cited: Serre, ch. VII, §4, for the series; the theorem of von Staudt and Clausen, in Ireland and Rosen, [*A Classical Introduction to Modern Number Theory*](https://link.springer.com/book/10.1007/978-1-4757-2103-4), ch. 15, for the denominator).
- So $F^2$ and $G^2E_{p-1}$ are both forms of weight $p+1$ on $\Gamma_0(p)$, a subgroup of index $p+1$, and the second is $G^2$ modulo $p$.
- Two such forms that agree modulo $p$ through $q^{(p+1)^2/12}$ agree at every power (cited: Sturm's bound, in Stein, [*Modular Forms: A Computational Approach*](https://wstein.org/books/modform/modform/newforms.html), §9.4). The bound is 192 at 47 and 432 at 71.

The test checks $F\equiv G$ through that power. Then $F^2\equiv G^2$ through it, hence at every power. Power series modulo a prime have no zero divisors, so $F\equiv G$ or $F\equiv-G$, and $F$ and $G$ have the same first term.

**Every cusp form.** A cusp form of weight 24 or 36 with whole coefficients is a whole combination of the $g_i$, by its terms up to $q^d$. So modulo 47 or 71 it is a combination of the halved differences $\tfrac12(\Theta_i-\Theta_*)$, and each halved difference is one of the $g_i$. The last of them are $g_2=\Delta^2$ at 47 and $g_3=\Delta^3$ at 71, where the congruence reads $\Delta^2\equiv\eta(z)\eta(47z)$ and $\Delta^3\equiv\eta(z)\eta(71z)$: the [eta pairs](../plastic/two-and-three.md#what-does-a-zero-eta-coefficient-say-at-level-47), which also follow from $(1-q^n)^p\equiv1-q^{pn}$.

**Lattices with the fewest short vectors. Counted, with cited lattices.** With $N_2=N_4=0$ at rank 48 the series is $X$, and every count is $r_*(n)$ modulo 47. With $N_2=N_4=N_6=0$ at rank 72 every count is $r_*(n)$ modulo 71. The first counts of the two series $X$ are $52{,}416{,}000=2+47\cdot1{,}115{,}234$ and $6{,}218{,}175{,}600=2+71\cdot87{,}579{,}938$. Lattices with these series exist (cited: $P_{48q}$ in the [catalogue of lattices](https://www.math.rwth-aachen.de/~Gabriele.Nebe/LATTICES/P48q.html); Nebe, [*An even unimodular 72-dimensional lattice of minimum 8*](https://arxiv.org/abs/1008.2862)). The same holds one step down: 240 for $E_8$, 196,560 for the Leech lattice and 146,880 for the rank-32 lattice without roots. So in each of the five ranks the shortest vectors of such a lattice number 2 modulo the rank less one, because the last plane form takes its least value twice.

**Cited.** Skoruppa, §1 of the paper cited [below](#which-part-survives-rank-80), lists these five congruences, for $[1,1,2]$, $[2,1,3]$, $[2,1,4]$, $[3,1,4]$ and $[4,3,5]$, as examples of his theorem, and notes that the level-one form in each is the series with no short vectors at its weight. They are known; they were not found here.

**A sum of copies of $E_8$. Counted.** $E_8$ summed six times has $N_2=1440$ and $N_4=876{,}960$. Summed nine times it has $2160$, $2{,}093{,}040$ and $1{,}198{,}601{,}280$. Its series is $E_4^m$, and the test compares it with the formula at every $n\le400$.

### Which numbers do golden and the two-clock law share with 47 and 71?

The roots of $x^2+x-1$ at 47 and of the two-clock law $x^3+x^2-2x-1$ at 71, as values of characters and in no other way.

**Cited and counted.** The classes of forms of discriminant $-47$ form a group of order $h=5$, and those of $-71$ a group of order $h=7$. Take $g$ to be the class of the form starting with 2. In the order $1,g,g^2,g^3$ the forms are $[1,1,12],[2,1,6],[3,1,4]$ at 47 and $[1,1,18],[2,1,9],[4,3,5],[3,1,6]$ at 71. For each $m$ from 1 to $(h-1)/2$ the series
$$f_m=\tfrac12\Theta_{1}+\sum_{j=1}^{(h-1)/2}\cos(2\pi mj/h)\,\Theta_{g^j}$$
is a weight-one form whose coefficients multiply over indices with no common factor (cited: Hecke's construction, as [used at level 47](../plastic/two-and-three.md#what-does-a-zero-eta-coefficient-say-at-level-47)). Its coefficient at a prime other than $p$ is 0 when no form takes the prime, 2 when the first form does, and $2\cos(2\pi mj/h)$ when the class $g^j$ does. For $h=5$ those are $1/\varphi$ and $-\varphi$, the roots of $x^2+x-1$. For $h=7$ they are $2\cos(2\pi k/7)$, the three roots of the two-clock law. The test checks the multiplying, which holds only for the right order of the classes, and the value at every prime below 400.

**What is shared.** At 71 the numbers are exactly the two-clock law's roots. At 47 they are golden's $1/\varphi$ and $-\varphi$, and $x^2+x-1$ is golden's law $x^2=x+1$ with the sign of $x$ changed.

**What is not shared.**

- The shell counts modulo 47 and 71 are whole numbers read from the plane forms $\Theta_a$. The $f_m$ combine the plane forms with these weights; the shell counts do not use them.
- The numbers come from the count of classes. A character of a group of order five or seven takes fifth or seventh roots of one, and a class and its inverse add to $2\cos$. They are not the roots of a law counted modulo a prime. At 23 and 31 there are three classes and the same sums are $-1$. The link to plastic and supergolden there is of another kind: at an unramified prime, **half the difference** of the principal and nonprincipal representation counts is the number of roots of the cubic modulo that prime **minus one**. At 47 the law playing that part is the Weber quintic on the linked page, not golden's law, and at 71 no such law is written here.
- The two-clock law's own prime is 7, where rank 8 has [one class and nothing to tell apart](#does-the-same-turn-exist-at-rank-8-and-rank-32). Its roots turn up at 71 because 71 has seven classes.

### Why does the rule stop at rank 80?

**Counted.** The cusp forms of weight $(p+1)/2$ number $\lfloor(p+1)/24\rfloor$ (cited: Serre, ch. VII, §3). The halved differences of plane forms number one fewer than the reduced forms.

| Prime | 7 | 23 | 31 | 47 | 71 | 79 | 103 | 127 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Cusp forms | 0 | 1 | 1 | 2 | 3 | 3 | 4 | 5 |
| Differences of plane forms | 0 | 1 | 1 | 2 | 3 | 2 | 2 | 2 |

Through 71 the two rows match. The differences are independent there: their first nonzero terms have distinct powers of $q$. Starting at 79, the displayed dimensions leave some cusp forms outside their span.

**Proved the same way, with the bound 533.** At 79 there are three cusp forms $g_1,g_2,g_3$ of weight 40 and two differences. The finite check gives $X\equiv\Theta_*$, $g_1\equiv\tfrac12(\Theta_1-\Theta_*)$ and $g_2\equiv\tfrac12(\Theta_2-\Theta_*)$ modulo 79, with $\Theta_*$ the series of $[4,1,5]$. The third cusp form $g_3=q^3+O(q^4)$ is not congruent to any combination of differences of plane forms. The two halved differences start $q$ and $q^2$, so a combination with neither term is zero, and $g_3$ is not zero. Hence at rank 80 the sum stops at $i=2$, and the $i=3$ term, which would need a reduced form starting with 3, becomes $N_6\,c(n)$, with $c(n)$ the coefficient of $q^n$ in $g_3$:
$$N(2n)\equiv r_*(n)+\sum_{i=1}^{2}\frac{N_{2i}}{2}\bigl(r_i(n)-r_*(n)\bigr)+N_6\,c(n)\pmod{79}.$$

**A statement about series, not about two lattices.** A rank-80 theta series lies in the span of the plane series modulo 79 exactly when 79 divides $N_6$. $E_8$ summed ten times has $N_6=1{,}705{,}603{,}200$, not a multiple of 79, so its series leaves that span. The one series with no term below $q^4$ has $N_2=N_4=N_6=0$ and still reduces to the last form; its first count is $1{,}250{,}172{,}000=2+79\cdot15{,}824{,}962$. No rank-80 lattice with that series is built here; three are cited [below](#which-lattices-with-no-short-vectors-have-the-turn).

**What is not shown.** These modular-form identities require no lattice construction or prime-order symmetry. The coordinate turns at 47 and 71 construct only the first and last plane forms. Whether two rank-80 lattices with the same counts at two and four can differ at six is not examined.

**Counted.** `cargo test --locked --offline --test rank_48_72_80 weight_24_and_36` lists the reduced forms and checks the congruences of Step 2 through $q^{192}$ and $q^{432}$. `cargo test --locked --offline --test rank_48_72_80 rank_48_and_72` computes the exact first counts of the sums of $E_8$ and of the two series $X$, and compares $E_4^6$ and $E_4^9$ with the formulas at every $n\le400$. `cargo test --locked --offline --test rank_48_72_80 class_characters` checks that each $f_m$ multiplies over indices below 400 and takes 0, 2 or a root of its law at every prime below 400: at 47, 40 primes are taken by no form, 4 by the first and 33 by a later one; at 71 the counts are 41, 2 and 34. `cargo test --locked --offline --test rank_48_72_80 rank_80` checks the table, the three congruences through $q^{533}$, the first terms of $g_3$ and of the halved differences, the formula with $N_6\,c(n)$ on $E_4^{10}$ through $n=533$, and the first count of the series with no term below $q^4$.

### Which part survives rank 80?

Three things hold together through rank 72, and they stop at different ranks.

- Never stops: at every rank $p+1$ with $p$ a prime that is 7 modulo 8, each plane form of discriminant $-p$ is, modulo $p$, a form of the shell's weight for the full modular group.
- Stops at rank 80: the plane forms account for every cusp form. At ranks 80, 104 and 128 some cusp form is left over.
- Stops at rank 104: the first count of the series with no short vectors is 2 modulo the rank less one. It is 2 at every rank in the table through 80, and 21 at rank 104.

**Cited: every plane series still lifts.** Skoruppa, [*Reduction mod ℓ of Theta Series of Level ℓⁿ*](https://arxiv.org/html/0807.4694v2), §1, Main Theorem and the binary example immediately following it: for a prime $p\ge5$, the theta series of an even lattice of $p$-power level is congruent modulo $p$ to an integral level-one form of weight half the sum of its elementary divisors. For $[a,b,c]$ of discriminant $-p$, the Gram matrix has diagonal $2a,2c$, off-diagonal $b$, and determinant $p$. Its elementary divisors are $1,p$, and $p$ times its inverse is integral with even diagonal. The lift therefore has exactly the shell weight $(p+1)/2$.

**Proved: inclusion does not stop.** For every prime $p\equiv7\bmod8$, a difference of two plane series has constant term zero. Its level-one lift has constant term divisible by $p$; subtract that constant times $E_4^{(p+1)/8}$ to get a cusp form without changing the reduction. Halving is allowed modulo this odd prime. Thus the plane differences **always lie inside** the reduced cusp forms. Through rank 72 the independent differences also fill that space. Rank 80 is the first failure of **spanning**, not of lifting.

**Proved from the cited lift: a separate criterion for the first shell.** Put $d=\lfloor(p+1)/24\rfloor$. The level-one basis above starts in degrees $0,1,\ldots,d$, with leading coefficients one. So its first $d+1$ coefficients determine a form even modulo $p$. If a reduced plane form has least value $a\ge d+1$, its level-one lift agrees with the extremal series $X=1+O(q^{d+1})$ through degree $d$ modulo $p$, hence everywhere modulo $p$, and so does its theta series.

**Counted.** Here $a_{\max}$ is the largest least value of a reduced form, and the last row is the coefficient of $q^{d+1}$ in $X$, reduced modulo $p$. The columns exhaust primes $p\equiv7\bmod8$ below 200.

| $p$ | 7 | 23 | 31 | 47 | 71 | 79 | 103 | 127 | 151 | 167 | 191 | 199 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| $d+1$ | 1 | 2 | 2 | 3 | 4 | 4 | 5 | 6 | 7 | 8 | 9 | 9 |
| $a_{\max}$ | 1 | 2 | 2 | 3 | 4 | 4 | 4 | 4 | 5 | 6 | 6 | 7 |
| First coefficient mod $p$ | 2 | 2 | 2 | 2 | 2 | 2 | 21 | 27 | 1 | 24 | 63 | 198 |

At rank 80 the last plane still starts at $d+1$ and takes that value twice. **Rank 104 is the first failure of the residue two:** the coefficient of $q^5$ is $91{,}508{,}901{,}120\equiv21\bmod103$. At rank 128 the coefficient of $q^6$ is $6{,}445{,}658{,}419{,}200\equiv27\bmod127$. These are coefficients of modular forms; they do not assert the existence of lattices with those series. Replay: `cargo test --locked --offline --test rank_48_72_80 extremal_residues`.

The plane-minimum criterion cannot return at a larger prime: reduction gives $3a^2\le p$, and for $p>192$ this implies $a<p/24<d+1$. This does not rule out a later coefficient being two modulo $p$ for another reason.

### Which lattices with no short vectors have the turn?

Here $p$ is a prime that is 7 modulo 8. Call an even unimodular lattice of rank $p+1$ a lattice **with no short vectors** when it has nothing of squared length below $2(d+1)$, with $d=\lfloor(p+1)/24\rfloor$ as above; its series is then $X$. The **turn** is a symmetry of the lattice of order $p$, the rank less one.

- Rank 8 and rank 24: there is one such lattice at each rank, and it has the turn.
- Rank 32: at least ten million such lattices exist. The one built above has the turn, and some others do not.
- Rank 48: four are known. One has the turn, and any other, known or not, has none.
- Rank 72: one is known. It has no turn, and no such lattice can have one.
- Rank 80: three are cited here. One has the turn, one has none, and the third is not settled here.
- Past rank 80: no such lattice can have the turn.

At ranks 32, 48, 72 and 80 the extremal series is congruent to the last plane form modulo $p$, whether or not the lattice has the turn. At rank 72 **no** extremal lattice has the turn, so the congruence cannot come from counting its orbits. The exclusion of turns past rank 80 does not extend this congruence: at $p=103$ every plane form already represents a positive number below the first nonconstant term $q^5$ of the extremal series.

**Cited: the turn rule in general.** Skoruppa, §2, Theorem 1 of the paper cited [above](#which-part-survives-rank-80): if an even lattice has a symmetry whose order is a power of a prime $\ell$, its series is congruent modulo $\ell$ to the series of its sublattice of fixed vectors. He calls the statement well known, names no earlier source, and proves it by the orbit count used on this page.

**Proved from a cited fact: a turn on such a lattice fixes the last plane form.** Let $\sigma$ be a symmetry of prime order $p\ge5$ of an even unimodular lattice $L$ of rank $p+1$. Let $F$ be its fixed vectors, of rank $f$, and $Z$ the vectors of $L$ orthogonal to all of them. Cited (Nebe, [*Automorphisms of extremal unimodular lattices in dimension 72*](https://arxiv.org/abs/1409.8473), §3, the paragraph before Definition 3.1, and Remark 3.2(a)): $Z$ has rank $z(p-1)$ for a whole number $z$; the sum $F\oplus Z$ has index $p^s$ in $L$; and $s\le\min(z,f)$ with $s\equiv z\bmod2$. Here $f+z(p-1)=p+1$ and $z\ge1$ leave only $z=1$ and $f=2$, so $s=1$. Now $F$ is all of $L$ inside its plane, so a whole-number-valued linear function on $F$ extends to $L$, and since $L$ is unimodular it is the product with some vector of $L$. So projecting $L$ onto the plane of $F$ gives the dual of $F$, with kernel $Z$, and the index $p$ is the determinant of $F$. Thus $F$ is an even lattice of rank two and determinant $p$: its squared lengths are $2(ax^2+bxy+cy^2)$ for a reduced form of discriminant $-p$, and its shortest vectors have squared length $2a\le2a_{\max}$. If $L$ has no short vectors, neither has $F$, so $a\ge d+1$. By the table above and the bound under it, that leaves $p=7$, 23, 31, 47, 71 and 79, and there $a=d+1$ picks out the last form. Hence past rank 80 no lattice with no short vectors has the turn, and through rank 80 a turn on one fixes the last plane form.

**Cited: which known lattices have it.** Each source below was read at the source. The turn exists exactly when the rank less one divides the order.

| Rank | Lattice with no short vectors | Order of its symmetry group | Turn |
|---:|---|---|---|
| 8 | $E_8$ | $696{,}729{,}600=2^{14}\,3^5\,5^2\,7$ | yes, built [above](#does-the-same-turn-exist-at-rank-8-and-rank-32) |
| 24 | Leech | $8{,}315{,}553{,}613{,}086{,}720{,}000$ | yes, built above |
| 32 | the lattice without roots built above | not determined here | yes, built above |
| 32 | $\Lambda(\mathrm{RM})$ | $2^{31}\,3^5\,5^2\,7\cdot17\cdot31$ | yes |
| 32 | $\Lambda(G)$ | $2^{25}\,3^2\,5$ | no |
| 48 | $P_{48p}$ | $72{,}864=2^5\,3^2\,11\cdot23$ | no |
| 48 | $P_{48q}$ | $103{,}776=2^5\,3\cdot23\cdot47$ | yes |
| 48 | $P_{48n}$ | $524{,}160=2^7\,3^2\,5\cdot7\cdot13$ | no |
| 48 | $P_{48m}$ | $1{,}200=2^4\,3\cdot5^2$ | no |
| 72 | $\Gamma_{72}$ | $5{,}241{,}600=2^8\,3^2\,5^2\,7\cdot13$ | no |
| 80 | $L_{80}$ | $2^{12}\,3^4\,5^2\,7^2\,11$ | no |
| 80 | $N_{80}$ | has a subgroup of order $492{,}960=79\cdot6{,}240$ | yes |

- **Rank 8. Proved from a cited formula.** King, [*A mass formula for unimodular lattices with no roots*](https://arxiv.org/abs/math/0012231), §2, states the Minkowski–Siegel formula: over the even unimodular lattices of rank $8k$, the sum of one over the order of the symmetry group is $\frac{|B_{4k}|}{8k}\prod_{j=1}^{4k-1}\frac{|B_{2j}|}{4j}$. At rank 8 that is $1/(240\cdot24\cdot240\cdot504)=1/696{,}729{,}600$. The group of $E_8$ has that order (cited: the same section, and the [catalogue entry](https://www.math.rwth-aachen.de/~Gabriele.Nebe/LATTICES/E8.html)). So $E_8$ fills the sum alone: it is the only even unimodular lattice of rank 8.
- **Rank 24. Cited.** Nebe, §1 of the rank-72 paper above: the Leech lattice is the only lattice of rank 24 with no short vectors. The [catalogue](https://www.math.rwth-aachen.de/~Gabriele.Nebe/LATTICES/Leech.b.html) gives its full group order.
- **Rank 32. Cited.** King, Corollary 5: at least 10,000,000 even unimodular lattices of rank 32 have no roots. Skoruppa, §1, names $\Lambda(\mathrm{RM})$. The catalogue gives minimum four and full group orders for both [$\Lambda(\mathrm{RM})$](https://www.math.rwth-aachen.de/~Gabriele.Nebe/LATTICES/KV32RM.html) and [$\Lambda(G)$](https://www.math.rwth-aachen.de/~Gabriele.Nebe/LATTICES/KV32G.html). Only the first order is divisible by 31. Neither conclusion requires identifying the lattice built above with a catalogue entry.
- **Rank 48. Cited.** Nebe, [*On automorphisms of extremal even unimodular lattices of dimension 48*](https://arxiv.org/abs/1212.0865), Theorem 3.6, gives the first three groups with their orders. The printed name of the first, $(SL_2(23)\times S_3):2$, multiplies out to twice the printed order; 47 divides neither. The catalogue entry for [$P_{48m}$](https://www.math.rwth-aachen.de/~Gabriele.Nebe/LATTICES/P48m.html) gives 1,200 and names Nebe, [*A fourth extremal even unimodular lattice of dimension 48*](https://arxiv.org/abs/1312.3780). Theorem 1.1 of the first paper: a lattice of rank 48 with no short vectors and a symmetry of order 47 is $P_{48q}$. The neighbour built [above](#which-planes-can-one-coordinate-turn-build) at 47 has the turn and the last plane form, but it has 4,512 vectors of squared length four, so it is not $P_{48q}$.
- **Rank 72. Cited, with one step proved.** Theorem 6.2 of the same paper: the group of $\Gamma_{72}$ is $(SL_2(25)\times PSL_2(7)):2$, of order $15{,}600\cdot168\cdot2=5{,}241{,}600$ (counted). Theorem 3.3 of Nebe's rank-72 paper above: a lattice of rank $24m$ with no short vectors and a symmetry of prime order with $z=1$ is the Leech lattice with $p=23$ or $P_{48q}$ with $p=47$. A turn has $z=1$, so no lattice of rank 72 with no short vectors has one. The step proved above does not give this, since at 71 the last form does have $a=d+1$; the cited proof ends with a machine search. Skoruppa, §1, reports 55,475 even unimodular lattices of rank 72 with a symmetry of order 71. By the theorem each of them has a vector of squared length below eight, and so do the two lattices built above at 71.
- **Rank 80. Cited.** Stehlé and Watkins, [*On the extremality of an 80-dimensional lattice*](https://perso.ens-lyon.fr/damien.stehle/downloads/DIM80.pdf), abstract, §1 and §5.1: their lattice $N_{80}$ has nothing below squared length eight, has 1,250,172,000 vectors at eight, and has a symmetry group containing $SL_2(79)$; a symmetry of order 79 fixes a plane with no roots. By the step proved above that plane is the last form, $2[4,1,5]$. The catalogue entry for [$L_{80}$](https://www.math.rwth-aachen.de/~Gabriele.Nebe/LATTICES/L80.html) gives shortest squared length eight, the same 1,250,172,000, and the order in the table. The entry for [$M_{80}$](https://www.math.rwth-aachen.de/~Gabriele.Nebe/LATTICES/M80.html) gives only a subgroup, so whether $M_{80}$ has the turn is not settled here.

**Counted.** `cargo test --locked --offline --test rank_48_72_80 cited_symmetry_orders` multiplies out the rank-8 sum and each order in the table from its group or its factors, and checks which orders the rank less one divides.
