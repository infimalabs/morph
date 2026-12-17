# What changes when another point is added?

Two points suffice to alternate; three suffice to distinguish a turn from its reverse. Neither operation forces a fourth point. There are three different constructions here: permuting labels, measuring a configuration, and making a birational map act on a surface without indeterminacy. Only the last can require a new point to be blown up.

## Swapping neighbours: a clock with no stretch

On the zero-sphere $S^0=\{-1,+1\}$ the mirror exchanges the two points. Identity and swap exhaust the permutations; both are their own inverses. By a *turn* here we mean a cycle distinguishable from going round it backwards, not alternation and not a claim about continuous motion. Three labels are necessary and sufficient: $(123)\ne(132)$.

Choose $n\ge2$ labels in order. Apply the adjacent swaps $(1\,2)(2\,3)\cdots(n-1\;n)$, rightmost first. Each $i<n$ goes to $i+1$ and $n$ goes to 1. Thus a full lap shifts a delay line by one place. On all label coordinates the characteristic polynomial is $x^n-1$ (the orbit of one basis vector is a basis). Remove the constant line: the differences $e_i-e_{i+1}$ span the sum-zero space and their ordinary dot products give the Cartan matrix of a path. Its law is

$$[n]=(x^n-1)/(x-1)=1+x+\cdots+x^{n-1}.$$

This ruler is positive definite for every $n$. No path is affine or stretching: $n$ laps are exactly identity, not a shear with spectrum on the circle. More labels alone never change that conclusion.

**What does the fourth mark measure?** If the labels are instead *located* on a real or complex projective line, a unique projectivity sends three distinct ordered marks $(a,b,c)$ to $(\infty,0,1)$. In finite coordinates it is $z\mapsto (z-b)(c-a)/((z-a)(c-b))$; at infinity take the projective value. This formula gives existence; a projectivity fixing $\infty,0,1$ is identity, giving uniqueness. The coordinate of a distinct fourth mark $d$ is therefore the [cross-ratio](https://en.wikipedia.org/wiki/Cross-ratio), a complete invariant of the **ordered** quadruple. In this chart $d=2$ and $d=3$ cannot represent the same marked configuration. A harmonic partner is the *chosen* value $-1$, not a fourth point forced by the triple. This observation adds no eigenvalue to a permutation clock.

## When do the mirrors return a point?

At the [rank-ten cusp](star.md#when-do-two-lattice-spheres-touch),
**two touching mirrors give a translation, not a
return**. Several such pairs touching at the same point return every
state exactly when their directed center differences sum to zero.

Each lattice site \(c\in E_8\) gives a sphere inversion \(I_c\) of
radius \(\sqrt2\). Take two distinct sites \(c,d\), with midpoint
\(p\) and squared gap \(D=|c-d|^2\).
The mirrors pair to \(g=2-D/2\). Multiplying their two reflections on
the span of the normals gives determinant one and trace \(g^2-2\);
both fix its orthogonal complement pointwise.

| Squared gap \(D\) | \(I_d I_c\), rightmost first |
| --- | --- |
| 2, 4, 6 | Intersecting spheres: orders 3, 2, 3 respectively. At 2 the cycle is \(\infty\to c\to d\to\infty\). |
| 8 | Tangent: one fixed boundary point, the midpoint \(p\). |
| 10 or more | Disjoint: two null eigenlines in the indefinite span. At 10 the trace is 7 and the stretch is \((7+3\sqrt5)/2=\phi^4\). |

These exhaust the nonzero gaps by evenness. The last row gives a
quadratic boost, not the degree-ten Salem motion of the native sweep.

**Which points can never be reached?** For disjoint spheres mark the
line of centers by \(x=p+t(d-c)/2\), with \(p=(c+d)/2\). Thus the sites
read \(-1,1\); **zero is a choice of origin**. Put \(b=\sqrt{1-8/D}\).
The fixed points are \(\pm b\). In the coordinate \(H(t)=(t-b)/(t+b)\),
each inversion \(t\mapsto\pm1+(4/D)/(t\mp1)\) sends \(H\) to
\((1\mp b)/((1\pm b)H)\). Hence one lap multiplies \(H\) by
\(\lambda^{-1}=((1-b)/(1+b))^2\), where \(\lambda+\lambda^{-1}=g^2-2\).

The midpoint and infinity start at \(H=-1,+1\): they are harmonic
conjugates relative to the fixed points. At lap \(n\ne0\) their
respective coordinates are

\[
 b\,\frac{\lambda^n-1}{\lambda^n+1},\qquad
 b\,\frac{\lambda^n+1}{\lambda^n-1}.
\]

Their product stays \(b^2\). They approach \(+b\) from opposite sides
forward and \(-b\) backward, never meeting. It is the **limits**, not
the sites, that no rational launch reaches: for \(k=D/2\ge5\),
\((kb)^2=(k-2)^2-4\) lies strictly between consecutive squares, and
both reflections preserve rational lifts. This pairing uses the marked
[infinity, not a center selected by two endpoints alone](../../research/phase/salem/exchange.md#do-two-or-three-ideal-directions-determine-a-centre).

**Why does touching give a translation?** At \(D=8\) use the
[inverted chart](../../research/phase/salem/exchange.md#how-does-inversion-carry-a-translation-to-the-other-chart)
\(y=2(x-p)/|x-p|^2\), the centers \(p\pm r\), \(|r|^2=2\), give
parallel mirrors \(r\cdot y=\pm1\). Reflecting first at \(-1\), then
at \(+1\), adds \(2r=d-c\). This proves the return test, even when
the chart change is only real. Reading just the fixed contact misses
all the drift.

**Three pairs or four?** Exclude opposite steps, which simply undo
one another. At a lattice contact, adjacent simple roots \(a,b\) give
the shortest balance: \(r=a,b,-a-b\). Reversing the last pair instead
leaves drift \(4(a+b)\). The six centers cannot all pass even one
common [icosian residue test](lattice.md#glue-three-blocks-do-not-just-stack-them):
cross-pair gaps have square 2 or 6, whereas multiplication by \(h\)
or \(\bar h\) doubles an even square.

Off the lattice every step \(d-c\) is congruent to \(2p\ne0\bmod 2E_8\),
so an odd number cannot balance. Four suffice in this example: take
mutually perpendicular simple roots \(a,b,c,d\) at nodes \(0,2,4,6\)
and set \(2p=a+b+c+d\). Use the four steps
\(a+b\pm(c+d)\) and \(-a-b\pm(c-d)\). Each has square eight and the
required residue, so the endpoints \(p\pm\text{step}/2\) are integral.
The steps sum to zero with no opposite pair. Three is therefore not a
maximum. These returns are neutral: an initial error returns unchanged,
and any residual translation accumulates on repetition.

### Can two positions tell the lap without a ruler?

At \(D\ge8\) hide the sites but mark their midpoint. Read distances
\(P_n,Q_n\) from it after \(n>0\) laps, launching from the midpoint
and infinity respectively. With a common unknown gain **one snapshot
can confuse two laps with one**. One more reading \(Q_{n+1}\) at the
same gain recovers both the lap and the squared gap.

Indeed, put \(w=\tfrac12\log\lambda\) for disjoint mirrors, so
\(\cosh w=D/4-1\). In half-gap units the two positions above are
\(b\tanh(nw), b\coth(nw)\). Thus \(R=P_n/Q_n=\tanh^2(nw)\).
Take a root \(a\), midpoint \(a/2\) and gaps \(3a,7a\): all four
sites are integral on the **same line**. For \(D=18,98\) the two
values of \(\cosh w\) are \(7/2,47/2\), and the second is the double-angle
value of the first. Laps 2 and 1 therefore give the same \(R=2205/2209\).
With the half-gap visible, the product of the two normalized positions
would already give \(b^2\).

Read \(K=Q_{n+1}/Q_n\). The two numbers \(\sqrt R,\sqrt R/K\)
are the hyperbolic tangents at \(nw,(n+1)w\). Subtract their inverse
hyperbolic tangents to get \(w\), then divide the first argument \(nw\)
by \(w\). Equivalently the gap check uses only rational operations:

\[
 (D/4-1)^2=\frac{(K-R)^2}{(1-R)(K^2-R)}.
\]

At contact \(R=0\) singles out \(D=8\). Inverting the translation
\(y=2nr\) back gives \(x=p+r/(2n)\), so \(K=n/(n+1)\) still dates
the lap. Now the opposite-time images of infinity are harmonic partners
relative to the midpoint and infinity. Independent gains between frames
would erase \(K\).

The inverse-time estimate is not uniformly accurate in **relative** error
if the centers move continuously off the lattice toward contact. In
half-gap units the ratio of the outer position to \(1/(2n)\) is
\((2b/w)(nw)\coth(nw)\). Since \(b=\tanh(w/2)\), the ratio tends to
one when \(nw\to0\), but to \(u\coth u>1\) when \(nw\to u>0\).

Replay: `cargo test --locked --offline --features experimental --example pump_entry lattice_spheres`.

## One reflection that is not a swap

Keep the swaps of $n=q+r$ marked points and distinguish the first $q$ as coordinate vertices in $\mathbb P^{q-1}$. In addition to swapping, allow standard Cremona inversion. On the torus of nonzero homogeneous coordinates it sends each $X_i$ to $1/X_i$. The extra mirror meets just the swap across the cut between $q$ and $q+1$: the other adjacent swaps preserve the set of distinguished vertices. In the root diagram that swap is the hub. The new reflection is its one-node arm; along the swap path there are $q-1$ nodes on one side and $r-1$ on the other. Thus the inclusive arm counts $(2,q,r)$ mean `Star::new(1, q-1, r-1)` for $q,r\ge2$. The first 2 counts a mirror **and the hub**, not two extra points. The star has $q+r$ nodes; the original swap path had one fewer.

**What the geometric model proves.** In [Mukai, Theorem 1, preprint pp. 1–2](https://www.kurims.kyoto-u.ac.jp/preprint/file/RIMS1372.pdf), take one projective factor ($p=2$) and interchange his $q,r$ to use the convention above. For dimension at least two the blowup at $q+r$ general marked points realizes the root system in the orthogonal complement of the anticanonical class in its Picard lattice. A reflection can change the marking and the configuration: a map between blowups that is an isomorphism in codimension one need not be a regular self-map. [Dolgachev–Ortland, ch. VI §1, Lemma 1, pp. 84–85](https://www.numdam.org/item/AST_1988__165__1_0.pdf) give the coordinate transformation and its resolution by blowing up coordinate subspaces.

The distinction matters already in three dimensions. The homogeneous entries are $\prod_{j\ne i}X_j$: **all** vanish exactly when at least two coordinates vanish. In the plane these are precisely the three vertices. In three-space they form the six coordinate lines, not just their four vertices. On a line inversion extends everywhere as $[X:Y]\mapsto[Y:X]$; blowing up a point on a smooth curve adds no exceptional divisor class. The $q=2$ diagram still makes sense, but the line does not acquire a new Cremona mirror this way.

## When can the added mirror stretch?

Eliminate the three path arms from the Cartan matrix. A path of $j-1$ nodes has determinant $j$ (the tip expansion is $d_k=2d_{k-1}-d_{k-2}$ with $d_0=1,d_1=2$). It is positive definite and its inverse at the attached end is $(j-1)/j$ by the cofactor formula. The one remaining diagonal entry at the hub is therefore

$$2-\sum_{j\in(2,q,r)}(j-1)/j=1/2+1/q+1/r-1.$$

Positive gives a finite reflection group, zero the affine floor (one null direction), and negative one negative direction and a stretching Coxeter lap; see the [star regime and law](star.md#readout-card-rotate-lock-or-grow). Here *flat* refers to that null direction, not to the dimension of the projective space.

| Space | $q$ | Flat rung | First stretching rung | Limit as $r$ grows |
|---|---:|---|---|---|
| Line (diagram only) | 2 | none | none | no stretch |
| Plane | 3 | $r=6$: 9 points | $r=7$: 10 points | plastic, $x^3-x-1=0$ |
| Three-space | 4 | $r=4$: 8 points | $r=5$: 9 points | $x^3-x^2-1=0$ |
| Four-space | 5 | none ($r=10/3$ is not integral) | $r=4$: 9 points | $x^5-x^3-x^2-x-1=0$ |

To see where the last column comes from, use the [finite junction equation](observation.md#what-gets-back-to-the-center). At an expanding root $x>1$ it says $1+1/x=L_2+L_q+L_r$, with $L_j=[j-1]/[j]$. Extending a connected arm strictly increases the adjacency Perron root (extend its positive eigenvector by zero and apply the Rayleigh principle; the extension cannot be a maximizing eigenvector). Above the affine floor this increases $x$, since the two-colour clock gives adjacency root $\sqrt{x}+1/\sqrt{x}$. The adjacency row sums are at most three, so the increasing stretches have a finite limit. For $q>2$ large $r$ stretches, hence the limit exceeds one. Since $L_r=(1-x^{1-r})/(x-x^{1-r})\to1/x$ uniformly away from one on compact intervals in $x>1$, the limiting equation is

$$1=1/(x+1)+[q-1]/[q].$$

Each load $L_j=1-1/(1+x^{-1}+\cdots+x^{1-j})$ decreases strictly with $x$ and increases strictly with $j$. At $x=1$ the right side is $1/2+(q-1)/q$; at infinity it vanishes. This gives no root above one at $q=2$ and exactly one for each $q>2$. Clearing denominators gives $x^q-[q-1]=0$; at $q=4$ cancel $x+1$ to get the cubic in the table. The roots increase strictly with $q$. They are bounded by the solution of $1=1/(x+1)+1/x$ because each finite $L_q<1/x$; passing to the limit as before gives equality there, hence golden. So the plane is the first stretching dimension **of this construction**, and plastic its least expanding *limit*, not its least finite stretch.

## When does a map actually require another point?

In the plane the standard quadratic flip contracts each side of its base triangle to a point. To lift the map to an automorphism one must also account for the images of the contracted sides: an automorphism cannot collapse a curve. In [McMullen, *Dynamics on blowups of the projective plane*, §11, Theorem 11.1, manuscript pp. 37–38](https://people.math.harvard.edu/~ctm/papers/home/text/papers/blowup/blowup.pdf), the standard Coxeter element has the normalized model $f(x,y)=(a,b)+(y,y/x)$. Two images are already triangle vertices; the third is $p_4=(a,b)$. The next centers are $p_{4+i}=f^i(p_4)$. The theorem's stopping condition is that $p_4,\ldots,p_n$ avoid the three triangle sides and $p_{n+1}=p_1$, a base point. At $n=3$ the intermediate list is empty and $p_4=p_1$. This closes the exceptional orbit **on the blowup**; it does not say $p_1$ starts an ordinary periodic orbit of the plane map, which is undefined there. The parameters select the rung. Arbitrary lists of nine or ten points do not satisfy that condition just by their length.

If the successive required centers remain distinct without reaching the base point, no finite list closes *this chain*. The limit of the stretches follows from the junction equation, not from assuming a surface obtained by infinitely many blowups. In higher dimensions [Perroni–Zhang, Theorem 1.1, §1](https://arxiv.org/html/1111.3546v2#S1.Thmthm1) realize stretching stars by **pseudo**-automorphisms on particular blowups with centers on a cuspidal curve. That is an existence theorem, not the plane's orbit criterion in every dimension.

## When does a share mean area?

For bare labels, invariance under every swap forces equal point weights: a subset's share is its count divided by $n$. An ordered cut is an index; moving it or exchanging its two sides needs neither a plane nor a three-cycle. In the kernel, scale and split place a cut in an ordered budget, flipping the ends exchanges complementary shares, and turn advances a cyclic address.

If the layout is a round sphere and *all* rotations must preserve the weights, normalized surface area is the unique rotation-invariant Borel probability. Indeed the sphere is the homogeneous space $SO(3)/SO(2)$; both groups are compact, and invariant measure on this quotient is unique up to scale ([Vogan, *Invariant measures on homogeneous spaces*, Theorem 6, pp. 2–3](https://math.mit.edu/~dav/integration.pdf)). Ordinary area has the required invariance, so it is that measure. An area-preserving [bend](../bend-motions.md) respects this choice; uniqueness of the measure neither chooses a unique chart nor requires area before rotations are specified.

Replay: `cargo test --locked --offline --features experimental --test point_ladder`. The integer checks cover the cycle law and adjacent differences for $2\le n\le12$, the star regimes for $2\le q\le7$, $2\le r\le12$, and the limit polynomials for $3\le q\le24$. The stretch comparisons are floating-point checks: at $q=24$ the computed limit is within $10^{-5}$ of golden. Convergence follows from the limiting equation above, not from that tolerance. The geometric realization and measure statements are cited theorems.
