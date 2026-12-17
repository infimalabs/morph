# What joins eight Leech coordinates to the other sixteen?

Choose an octad (the support of a weight-eight Golay codeword). The vectors supported **only** on it form $\sqrt2 E_8$. The orthogonal section supported only on its complement is the Barnes–Wall lattice $BW_{16}$. Their direct sum sits **inside** Leech with index 256. Thus the missing datum is which cosets on opposite sides of the cut fit together. It is not another scale multiplier.

## One coordinate convention

Write the physical vector as $x/\sqrt8$, $x\in\mathbb Z^{24}$. In the [Golay construction](https://webspace.maths.qmul.ac.uk/r.a.wilson/talks_files/Leech.pdf) membership requires all three conditions:

1. Every $x_i$ has the same parity $m$ (0 or 1).
2. The bits $(x_i-m)/2\bmod 2$ form a word of the extended binary Golay code $G$.
3. $\sum_i x_i\equiv 4m\pmod 8$.

The [Rust predicate](../../../src/experimental/leech/golay.rs) uses cyclic generator $X^{11}+X^9+X^7+X^6+X^5+X+1$ in positions 0–22 plus the parity bit in position 23. Multiplication by this monic polynomial injects twelve message bits into 23 bits without wraparound. Of the 4,096 extended words exactly 1, 759, 2,576, 759, 1 have weights 0, 8, 12, 16, 24. In particular $G$ is doubly even, self-orthogonal by polarization, and self-dual since its dimension is 12.

The minimum squared length is 4. With even coordinates, a nonzero residue word costs at least $8\cdot2^2/8=4$. At zero residue write $x=4z$; the sum condition forces even $\sum z_i$, ruling out a lone $\pm4$. With odd coordinates the only candidates below 4 have all entries $\pm1$ (squared length 3). Their number of minus signs would be a codeword weight, hence divisible by four; their sum is then 0 mod 8, not 4. A pair of entries $4,-4$ attains the minimum, as does the odd vector $(-3,1,\ldots,1)$.

## How many states does a bit reader need?

**Reading the same code in a different order cuts the peak from 4,096
states to 512.** At a fixed cut, count viable prefixes by their sets of
legal suffixes. Different sets need different states: some continuation
would otherwise get the wrong answer. Count a rejection state separately.

Let $a$ and $b$ be the dimensions of the subcodes supported entirely
before and after the cut. The $2^{12-b}$ possible prefixes fall into
classes of size $2^a$: two prefixes share a suffix exactly when their
difference extends by zero, in which case they share every suffix.
Thus the state needs $12-a-b$ bits. By self-duality, the projection on
the first $t$ positions has dimension $t-a$, so the same count is $t-2a$.
Bounding the two subcode dimensions by the best possible at distance
eight gives [Muder’s bound](https://doi.org/10.1109/18.21228), as applied
in [MIT 6.451, problem 7.6](https://ocw.mit.edu/courses/6-451-principles-of-digital-communication-ii-spring-2005/057008d81a76b0c8e0b937c3b3143e7c_ps7solns_2.pdf).

In cyclic order, parity last, no nonzero word fits the first twelve
positions: the only possible nonzero multiple of degree at most eleven
is the generator itself, which needs the parity bit. Thus all twelve
bits matter. Instead, start with positions 0–3. Each fifth position
completes this four-set to a unique octad: distinct octads cannot share
five positions by minimum distance eight, and
$759\binom85=\binom{24}5$. Removing the original four from these
octads thus partitions the other twenty into five groups of four.
Any two of the six groups unite to an octad, by binary addition.
Read groups consecutively, in increasing order of their least position,
with each group in increasing order.

Replay with [`golay_words`](../../../src/experimental/leech/golay.rs):
at each cut $0\le t\le24$, group words by their seen bits and count
distinct sets of unseen bits across groups. For the grouped order the
first half, in bits including both endpoints, is
$$
0,1,2,3,4,5,6,7,6,7,8,9,8.
$$
The second half mirrors it. No ordering beats nine bits at cut eleven:
two independent words supported there would give three nonzero words
of total weight at least 24, but each coordinate contributes at most
two. At the first octad the **64** states concern binary continuations,
not the **256** lattice classes below. Use the grouping only when the
host can choose observation order. Buffering a fixed stream costs space
and can postpone rejection.

## Shorten the code, then impose the sum

In either proper section the missing entries are zero, so $m=0$. Write $x=2y$: in the retained $d$ coordinates the section consists of $y/\sqrt2$ with $y\bmod 2$ in the shortened code **and** $\sum y_i=0\bmod4$. The octad supports just the zero word and itself. On the complement the shortened dimension is 5: restriction of $G$ to the octad has rank $8-1=7$, because the orthogonal complement of that image is the set of dual words supported on the octad. The kernel thus has dimension $12-7=5$.

For shortened dimension $k$, lifting the allowed parity words gives index $2^{d-k}$ in $\mathbb Z^d$. The sum is already even; adding $2e_i$ preserves the word and toggles the sum modulo 4, giving a further index 2. Scaling by $1/\sqrt2$ gives **covolume** $2^{1+d/2-k}$. For $(d,k)=(8,1),(16,5)$ this is 16, so each **Gram determinant** is $16^2=256$. On eight coordinates $x/\sqrt8=\sqrt2(y/2)$: the two words put $y/2$ in the integer or half-integer coset of $D_8^+=E_8$. The identification of the complementary section with $BW_{16}$ is classical (Conway–Sloane, *Sphere Packings, Lattices and Groups*; [Barnes–Wall section of Leech](https://errorcorrectionzoo.org/c/lambda16)), not implied by its determinant or kissing number alone.

In all 24 coordinates the even part has covolume $2^{1+12-12}=2$. The odd part is one translate, e.g. by $(-3,1,\ldots,1)/\sqrt8$, so Leech has covolume 1. The orthogonal direct sum of the two sections has covolume $16\cdot16=256$, hence index 256. Take $4e_i-4e_j$ with $i$ in the octad and $j$ outside. It is allowed as one vector, while neither projection is allowed in its section. This single example distinguishes **dropping a block** from **requiring it to vanish**.

As an independent minimum-shell check, either section contains $4\binom d2$ signed pairs of fours, and $2^7$ signings of twos per supported octad (an even number of minus signs). The complement contains 30 octads; the counts are 240 and 4,320. These numbers agree with the [three-block energy readout](shell.md), which uses a different frame. Three $E_8$ coordinate blocks with glue can describe Leech; three independent $E_8$ lattices cannot, since a lone root would have squared length 2. The [two rank-16 unimodular lattices](../rank-sixteen.md) also have such roots, and therefore neither is this section. No dimension-changing evolution follows from these static inclusions.

## Which cuts leave 23 or 21 directions?

Mark four disjoint shortest vectors
$l_i=4(e_{2i}+e_{2i+1})/\sqrt8$, $0\le i<4$. Read the first $k$ inner
products with these vectors. **Every integer output occurs.** The Golay
generator has constant term one, so its low eight output bits are a
triangular function of the first eight message bits with ones on the
diagonal. Choose a word $c_j$ whose first eight bits are $e_{2j}$.
Then $m_j=2c_j/\sqrt8$ is in Leech (the weight is divisible by four)
and $(l_i,m_j)=\delta_{ij}$.

Thus the kernel $K_k$ has rank $24-k$. The marked span has Gram $4I_k$
and reads exactly $4\mathbb Z^k$. Its orthogonal sum with $K_k$ therefore
has index $4^k$ in Leech. Squaring the index gives
$4^k\det K_k=4^{2k}$. One contact leaves **rank 23, determinant 4**;
three leave **rank 21, determinant 64**. Both still have minimum square
four: an unused signed pair of fours survives. These are perpendicular
sections, not projections or invariant spaces for an unspecified clock.

### Can the eight even coordinates coexist with Leech?

Yes, if the marked copy may move. Adjoin **negative** $E_8$ to Leech,
giving signature $(24,8)$. The vectors $n_i=(l_i,2e_i)$ are mutually
orthogonal and null, since $2e_i$ has square four in positive $E_8$.
Keep the same mates $m_i$ with negative coordinates zero. For their Gram
$G$ put
$$d_i=m_i-\tfrac12G_{ii}n_i-\sum_{j<i}G_{ij}n_j.$$
The diagonal is even. Now $(d_i,d_j)=0$ and $(n_i,d_j)=\delta_{ij}$,
so these eight vectors span four hyperbolic planes $U^4$. They split
off integrally: subtract $\sum_i((x,d_i)n_i+(x,n_i)d_i)$ from any
vector to leave its orthogonal remainder. This realizes the
[even coordinates of the four-dimensional frame](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes):
reverse one mate's sign for the scalar and volume pair.

The split clock extends by the identity on the remainder. But **no
expanding isometry can preserve the original Leech copy** here: it
would preserve its negative definite complement too, hence a positive
metric obtained by reversing that sign. In contrast, in
$\Lambda_{24}\oplus U^4$ the same clock can fix Leech pointwise.
Both spaces have rank 32. What matters is where the negative directions sit.

The shortest length two is not a ceiling on motion. Rescaling all lengths
changes it without changing any eigenvalue. Two is the limiting stretch
for [three growing arms](../ladder/star.md), whereas
[three joined ends](../ladder/lattice.md#what-crosses-when-a-reflection-chain-actually-joins-the-ends)
already stretch by more than $2.044$. The Golay replay below checks all
four contact prefixes and the eight-vector Gram.

## A trio reads the whole census

**A signed permutation matches the vectors, not just the counts.** In each of [Wilson's three blocks](shell.md) take doubled $L$ coordinates $(r,u_0,\ldots,u_6)$, real first. In the corresponding row of the [Turyn marking of `Trio::first`](../plastic/two-and-three.md#do-golden-and-plastic-read-together-modulo-two-reach-24), put
$$ (u_0,u_6,u_5,u_4,u_3,u_2,u_1,-r). $$
These are the numerators $x$ for $x/\sqrt8$: Wilson's half sum of block squares becomes $\sum x_i^2/8$. Thus [`Trio::read`](../../../src/experimental/leech/golay.rs) preserves each energy separately, including for [icosian inputs](../ladder/lattice.md#glue-three-blocks-do-not-just-stack-them) converted to Wilson coordinates.

The [basis check](../../../examples/pump_entry/hermitian_corner/half_product.rs) sends a Wilson basis of Gram determinant one into the cyclic Golay lattice. Equal covolumes give equality. Reversing the hours exchanges the two reciprocal codes. Omit it and $(w,-w,0)$ fails for $w=i_0+i_3+i_5+i_6$. Negating the real part makes the numerator sum for a total $ys\in Ls$ equal to $4\langle s,ys\rangle=8\operatorname{Re}y$. Omit it and $(s^2,s,s)$ fails the sum test.

Independently, over all 196,560 shortest vectors the first trio gives the [Wilson counts](shell.md) for every full and partial reading: 240, 3,840 and 61,440 per exceptional position.

Replay: `cargo test --locked --offline --features experimental --example pump_entry signed_wilson_blocks` and `cargo test --locked --offline --features experimental --lib leech::golay`.

## Which pairs have the same distance but different centres?

**Proved.** Use a marked upper half-space of curvature $-1$, with metric
$(|dx|^2+dh^2)/h^2$. A lattice vector labels an ideal point $(x,0)$,
not an interior state. At common height $h>0$ put $c=|x-y|>0$.
The geodesic is a semicircle normal to the boundary, with centre
$m=(x+y)/2$ on the boundary and radius $H=\sqrt{h^2+c^2/4}$.
Reflection in the perpendicular bisector exchanges the two points, so
their hyperbolic midpoint is $(m,H)$. Along the circle parameterized by
height $H\cos t$, arc length from its top is
$\int_0^t\sec s\,ds=\operatorname{arsinh}(\tan t)$. Thus

$$\sinh(D/2)=\frac{c}{2h},\qquad 2h=c\,\operatorname{csch}(D/2).$$

Choose two coordinate axes in the octad. Compare these pairs in the
two lattices' own minimum-length conventions:

| Pair | Squared length of each | Inner product | $c^2$ | $m$ |
|---|---:|---:|---:|---|
| $E_8$: $u=e_0-e_1$ and $-u$ | 2 | $-2$ | 8 | $0$ |
| Leech: $\sqrt2(e_0+e_1)$ and $\sqrt2(e_0-e_1)$ | 4 | 0 | 8 | $\sqrt2 e_0$ |

The roots are in the even-sum integer part of $E_8$. The Leech entries
before division by $\sqrt8$ are signed fours, so they pass all three
membership tests above. The nonzero midpoint label itself fails the sum
test: it has a lone four. In both cases $2h=2\sqrt2\,\operatorname{csch}(D/2)$.
As $h$ decreases to zero, $D$ diverges but the midpoint tends to
$(m,\sqrt2)$, never a zero vector. In particular the horizontal mean can
vanish without the effective point vanishing.

This limit uses the chosen height convention. On the **same** circle,
parameterize the complete geodesic by signed arc length from its top.
Taking points at $-s$ and $s+a$ as $s$ tends to infinity leaves the
same ideal endpoints but puts the midpoint at $a/2$ for any fixed $a$.
The two ideals alone do not select a point. Translating the chart changes
$m$; scaling all lengths including $h$ leaves $D$ unchanged. Normalizing
the shells separately to unit radius gives chords $2$ and $\sqrt2$,
no longer equal. The shared number supplies no glue between lattices.

### Three and seven forward phases

On $n=3$ or $7$ of the octad axes, in cyclic order, take
$u_j=e_j-e_{j+1}$ with indices local to the cycle, and $v_j=\sqrt2 u_j$
in Leech. Both sums telescope to zero. These are positive equal weights;
no phase has to run backward. A relation among the $u_j$ forces successive
coefficients equal by comparing coordinates. Their span has dimension
$n-1$. For three, each angle is $120^\circ$: the chords are $\sqrt6$
and $2\sqrt3$, **not** the shared chord above. For seven those are still
the adjacent chords, but nonneighbors are orthogonal. The other 14 pairs
have chord $2$ in $E_8$ and $2\sqrt2$ in Leech.

The seven are not a planar regular heptagon. The cyclic shift on their
span has three real rotation planes: the real and imaginary parts of
the Fourier modes $1,2,3$ modulo seven. Projecting onto one gives a
regular heptagon, but discards the other two. In fact no regular heptagon
lies in either integral lattice: the cosine between successive edges would
be a ratio of integers, whereas $2\cos(2\pi/7)$ solves
$t^3+t^2-2t-1=0$ (sum the seventh roots of unity), with no rational root.

**Checked.** The seven-cycle even extends to a symmetry of the whole
Leech lattice. In the coordinates above use the permutation

$$ (0\,1\,5\,6\,7\,9\,11)(3\,18\,20\,10\,14\,4\,19)(8\,15\,22\,16\,21\,13\,17). $$

The first cycle and coordinate 23 form the generator octad. The other
cycles matter: the first alone fails to preserve the code. The
[chord replay](../../../src/experimental/leech/chords.rs) checks the
permutation on all 4,096 words. A coordinate permutation already preserves
parity and the sum. Run `cargo test --locked --offline --features experimental --lib leech::chords`.

### Do all 21 distances identify the seven-cycle?

**No.** Number the first seven octad axes locally from 0. Replace
$(0\,1\,2\,3\,4\,5\,6)$ by $(0\,1\,2)(3\,4\,5\,6)$ in the construction
$e_i-e_{\mathrm{next}(i)}$. Now each cycle sums to zero separately.
Both sets have seven long pairs and fourteen short ones. Even the list
seen from **each** point is unchanged: two long and four short.
But in the split set a triple has all three chords long. In the
seven-cycle none does. Keep the endpoints of the long chords and count
triangles. At common height the same test works on hyperbolic distances
since $2\operatorname{arsinh}(c/(2h))$ increases strictly with $c$.

**Proved.** These are the only two shapes up to orthogonal motion.
Write $r^2=2$ for the roots or $4$ for the minima. For seven distinct
vectors of length $r$, join pairs at squared distance $3r^2$ and leave
those at $2r^2$ unjoined. Their inner products are respectively $-r^2/2$
and zero. In fact the histogram already forces balance:
$|\sum u_i|^2=7r^2-7r^2=0$. Taking the inner product of this sum with
each vector gives degree two. A simple graph of degree two consists of
cycles of length at least three, so only $7$ and $3+4$ fit.

The graph fixes the Gram matrix, hence the shape: matching corresponding
linear combinations preserves their squared lengths, including zero.
In our witnesses the coefficients of a relation are constant on each
cycle. Thus the ranks are **six and five**. Neither a rigid motion nor
a lattice symmetry takes one set to the other. The split witness uses
two cycles of labels, not one orbit of length seven.

### What does a complex twist change?

In a boundary plane write $z=x_1+i x_2$. The screw
$(z,h)\mapsto(q e^{i\theta}z,qh)$, $0<q<1$, preserves the metric.
Forward iterates approach zero, not the repelling ideal at infinity.
Conjugation can move the attracting endpoint to a chosen label. No finite
iterate reaches it. This is real hyperbolic three-space in complex
coordinates; the screw need not preserve a lattice.

One common screw preserves $c/h$ and carries the midpoint with it.
Two separate screws with opposite twists and the same contraction are
different. For initial radii $r_1,r_2$ and phase difference $\phi$,

$$\frac{c_k^2}{q^{2k}}=r_1^2+r_2^2-2r_1r_2\cos(\phi+2k\theta).$$

The height also scales by $q^k$. Distance can therefore oscillate even
as both points approach the same pole. For equal radii the horizontal
midpoint vanishes exactly at opposition, not whenever the twists have
opposite signs. At coincidence $D=0$; use the sinh form, not its reciprocal.
