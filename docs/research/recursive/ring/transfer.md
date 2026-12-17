# What moves through a ring?

In [one exchange](../heartbeat.md#one-exchange), B goes out and C comes back. A net counter reads zero, but both core words change. A [closed route through three balls](../heartbeat.md#what-a-third-ball-reveals) can do the opposite: restore every word while a unit circulates.

The three plastic rings can mark a real transfer if a source changes what a receiver can subsequently read. A static point seen by two cameras supplies paired observations. A transfer experiment also needs a state update, a payload, and a way to decode it. Two particularly direct models give the ball different jobs. A weighted baker transformation moves a ring label between two registers. A harmonic field makes a boundary measurement determine interior values. Each admits an inverse with a measurable scope.

## What a literal fluid model would require

In a fixed ball let a material with constant density have a smooth, incompressible, rotationally symmetric velocity $J=v(r)\hat r$. The divergence theorem on each interior sphere gives $4\pi r^2v(r)=0$ because the enclosed divergence is zero. Hence $v(r)=0$ throughout. A uniformly inward heartbeat in this model requires a new physical ingredient such as compressibility, a central sink, or a moving boundary. Exchanging material with a neighbor through separate patches already supplies a preferred direction.

For a controlled positive example, extend the fluid through the neighboring space and set $J(x,t)=U\cos(\omega t)e_z$. Material on one side enters while material on the other leaves. The net outward flux through the sphere is zero. Each tracer moves by $(U/\omega)\sin(\omega t)e_z$ from its initial position, so the full external tracer state returns in one period. Observing only the contents of the fixed ball can lose the identities of outgoing tracers. Neither the time law nor the outside reservoir is specified by the two morphic ratios. A computational exchange can instead use a discrete clock and keep its residual registers, as below.

## A reversible stroke between two neighbors

Let the ordered source regions have masses $p=(\rho^{-3},\rho^{-4},\rho^{-5})$, named $A,B,C$. Let $s_i=\sum_{j<i}p_j$. In the face-on disk, $x=r^2$ is a uniform area percentile. The half-open interval $[s_i,s_i+p_i)$ is precisely the set of percentiles in ring $i$. The receiver has a previously stored percentile $y$ and positive widths $q_i$ summing to one in the same label order, with offsets $t_i=\sum_{j<i}q_j$.

One stroke reads the source label $i$, leaves the source's position inside that piece, and writes its label at the front of the receiver's existing address. Its update is

$$
(x,y)\longmapsto(x',y')=
\left(\frac{x-s_i}{p_i},\ t_i+q_i y\right).
$$

The receiver's new percentile identifies $i$. The reverse stroke is

$$
x=s_i+p_i x',\qquad y=\frac{y'-t_i}{q_i}.
$$

These formulas are an exact bijection of $[0,1)^2$ with the named half-open conventions. For $q=p$ the Jacobian determinant is one on every strip and the map preserves ordinary area. The ternary choice instantiates the standard baker transformation that stretches a strip in one direction and compresses it in the other. Its piecewise rule is a clocked update. Continuous interpolation or physical fluid velocity would add a separate model. [Bose and Murray on generalized baker transformations](https://web.uvic.ca/~math-statistics/emeritus/cbose/Publications/Preprints/2011-2012/generalized_bakers_2012.pdf)

For a concrete stroke take ring $B$, source position $0.36$ of the way through it, old receiver $0.8$, and $q=p$. The register pair starts at $(0.547058174,0.8)$ and finishes at $(0.36,0.689934075)$ to displayed precision. The latter receiver value lies between $0.430159709$ and $0.754877666$ and so reads back as $B$. Removing that interval's offset and scale restores $0.8$. The new source position distinguishes every fine position that traveled under the same label. The receiver alone recovers the label and its own former state. Recovering the entire sender also takes $x'$.

For independent $X,Y$ with uniform $X$, the source residual $X'$ is uniform and independent of the sent label $J$. Meanwhile $J$ can be read exactly from $Y'$, with conditional mutual information $I(J;Y'\mid Y)=H(p)=-\sum_i p_i\ln p_i=1.072765866$ nats. A controlled test holds the old receiver and the within-cell source position fixed, changes only the sent label, and reads back which of the three intervals now holds the receiver. This intervention distinguishes writing a state from viewing a shared input. Positive time-lagged correlation alone can also arise from shared history. [Schreiber, *Measuring Information Transfer*](https://doi.org/10.1103/PhysRevLett.85.461)

### Can I pause a split and still undo it?

**At release, read the receiver. During a stroke, keep the branch.** Take the
[Lab tree](../../../../viz/docs/sources.md#which-plastic-leaf-owns-one-third)
with $r_k=\rho^{-k}$. Short (`S`) gives delays $(2,3)$; Long (`L`) gives
$(1,5)$. For either pair $(a,b)$, $r_a+r_b=1$. Cut the source at $p=r_a$.
The left child owns $[0,p)$, the right $[p,1)$. A cell crossing $p$ splits
there; never send the entire cell by its midpoint.

Write $c=0$ on the left, $1$ on the right, and $d$ for that child's delay.
The stroke above with matching widths expands the source distance from $c$
by $\rho^d$ and contracts the receiver distance by the same factor.
Require **the same scale rule on every subinterval of equal duration**.
Then a continuous positive scale satisfies $g(s+t)=g(s)g(t)$,
$g(d)=\rho^d$. Its log is additive, hence linear. At elapsed time $t$:

$$
(x_t,y_t)=(c+\rho^t(x-c),\ c+\rho^{-t}(y-c)),\qquad 0\le t\le d.
$$

The product $(x_t-c)(y_t-c)$ stays fixed: generally a hyperbola, not a
line. Each rectangle keeps its area. Move both limits with the **same**
branch, even when the excluded upper limit is the next child's cut.
The endpoint map alone does not prescribe a clock.

**A whole rectangle can hide its origin.** For `S`, start these two cells
together. Stop both after one tick, then let each finish its own stroke.

| Start | At tick 1 | At release |
|---|---|---|
| $[r_4,p)\times[r_4,1)$ | $[r_3,r_1)\times[r_5,r_1)$ | tick 2: $[p,1)\times[r_6,p)$ |
| $[p,1-r_6)\times[0,1-r_4)$ | $[r_3,r_1)\times[r_5,r_1)$ | tick 3: $[0,p)\times[p,1-r_7)$ |

The overlap has positive area; changing which end is open cannot fix it.
Given the rule and elapsed time, one bit selects the inverse and the
remaining motion; without it keep both answers. At release the receiver
interval supplies the bit. Swap registers, apply the same split, swap
back. Undo a sequence in reverse rule order. Forgetting the rule fails:
$(1/3,0)$ could come from $(r_2/3,0)$ under `S` or $(r_1/3,0)$ under `L`.
Individual paths are continuous, but the source at release jumps from
the limit 1 to 0 at the cut. No jointly continuous motion on the bare
square can have that endpoint map.

**Does a product buy another dimension?** For linear readout of both
shares and both corner products, four features are necessary and
sufficient: $1,x,y,xy$. Indeed the products are $xy$ and $1-x-y+xy$,
so the requested readings span all four, independent on any open box.
Each known branch updates them linearly: the new shares are affine in
their respective old shares, so multiplying them brings in no higher
powers. If the caller can multiply at read time, two shares still suffice.

Even the conserved value need not reveal the branch. Inside the overlap,
$(r_2,r_3)$ has product $r_5$ about **either** corner since $r_2+r_3=1$.
One more tick takes it to $(r_1,r_4)$ on the left but $(r_3,r_2)$ on
the right. No feature of the paused coordinates can replace that lost bit.

### Can both sides repeat inside a box I choose?

**Yes, densely, not at every prescribed pair.** One side names the next
choices; the other records the previous ones, newest first. With a fixed
rule, $n$ decisions on either side narrow its interval to width
$r_{\sum d_i}\le r_n$. For desired source and receiver prefixes $U,V$,
repeat the word $U\,0\,\operatorname{reverse}(V)$ in both directions,
starting just before $U$. The extra left step `0` rules out the excluded
all-right tail. To compute either repeating share, prepend one period
to zero in its reading order: if the resulting offset is $h$ and the
period takes $D$ ticks, the repeat solves $z=h+r_D z$.

Thus every pair of prefix cells contains an exact return. Any open box
contains such cells by refinement. Translate by integers for the real
line, or use the two independent shares for real and imaginary parts.
These are not two embeddings of one algebraic integer. Finite words give
only countably many returns; arbitrarily fine addresses need increasing
precision, not just more iterations on rounded numbers.

**Why the old receiver matters.** Starting the source at ⅓, six `S`
or nine `L` strokes return it at tick 13. The words are `010000` and
`000100000`. The sole right step writes $r_2$ or $r_1$ before eight or
five more left ticks. So the receiver becomes $r_{10}+r_{13}y$ or
$r_6+r_{13}y$. Starting it at zero does **not** close the loop. Starting
it at $r_{10}/(1-r_{13})$ or $r_6/(1-r_{13})$ respectively closes both.

**Which clock costs least for the whole trip?** Keep the route, its
branch maps and a deadline $T$. Price the squared rate of log stretch
of the source cell, not speed in the picture. Over delays $d_i$ totaling
$D$, cumulative log stretch $u$ increases by $D\log\rho$. For any
absolutely continuous retiming, put $v=D\log\rho/T$. Then

$$
\int_0^T (u')^2\,dt = Tv^2+\int_0^T(u'-v)^2\,dt .
$$

So give each split $T d_i/D$ time. Joining two legs or subdividing one
does not change the rate. Counting reciprocal contraction too doubles
the cost, not the optimal times. Both return routes above attain the same
minimum. Giving each of $n$ splits equal time instead costs an extra
$(n\sum_i d_i^2-D^2)(\log\rho)^2/T$ even at constant rate within each
split: the multiplier is 5 for `S`, 128 for `L`.

Replay the [exact cuts, pause and returns](../../../../viz/src/scene/tree/exchange.rs)
with `cargo test --locked --offline -p morph-viz --lib scene::tree::exchange`.
The finite check covers all pairs of three-decision cells under each rule;
the word construction covers arbitrary depth.

### Two readings and a clock

Traversing either decision tree, reading the complete leaf, and applying the stroke above gives the same update. If individual binary decisions themselves trigger strokes, the update changes. Prepending the bits of a word to a receiver writes that word in reverse order. Suppose the first reading has codes $A=0,B=10,C=11$, with the second decision interpreted locally in its cell. Its received prefixes become $0,01,11$. The received prefix $0$ can begin a complete $A$ or a reversed $B$.

In address notation, take any infinite tails $u,v$. The distinct inputs $(0u,1v)$ and $(10u,v)$ both become $(u,01v)$ when the apparatus stops after a single codeword. Each individual shift was reversible. The number of shifts was lost at the stop. This counterexample works for the symbolic register update at any full-support digit weights. A complete ternary label, a retained number of strokes, or a code decodable at the receiving end resolves the ambiguity. An experiment claiming “identical after one split” should say which event completes the split.

### A golden receiver for a plastic source

With $q\ne p$, the same update is invertible and its branch determinant is $q_i/p_i$. An initially uniform ensemble in the unit square arrives with density $p_i/q_i$ on output strip $i$. A receiver calibrated to uniform golden area will see that bias. In a single binary split with small share $p=\rho^{-3}$ in volume and $q=\phi^{-2}$ on the exterior, the mean log determinant is

$$
\sum_i p_i\ln(q_i/p_i)=-D(p\Vert q)=-0.004849888
$$

in nats per stroke, using the two binary probability vectors in this sum. This quantity compares volume elements for the chosen coordinate measures. It has no energy units.

Repeated independent plastic choices written in golden intervals generate a stationary receiver measure. Its mass on an address cylinder is the product of the $p_i$ along that word, while the cylinder length is the product of the corresponding $q_i$. The disjoint interval interiors satisfy the open set condition. The measure's dimension is

$$
d=\frac{-\sum_i p_i\ln p_i}{-\sum_i p_i\ln q_i}
=\frac{H(p)}{H(p)+D(p\Vert q)}
=0.99295289279\ldots .
$$

The label is written faithfully while its spatial sizes change. Lebesgue-typical golden addresses and plastic-typical addresses have different limiting frequencies, so this stationary measure is singular. Adding an independent uniform longitude gives dimension $1+d$ in a regular surface chart. This is exactly the latitude dimension in the [existing address camera](../../../morph.md), because both encode the same digit probabilities with the same surface widths. Here the receiver's *old state* is an additional explicit variable. After $n$ strokes its position is scaled by $\prod_{j=1}^n q_{i_j}$, so a fixed absolute readout error is magnified by the reciprocal product when recovering that prior state. [Feng and Hu on the dimension of iterated function systems](https://arxiv.org/abs/1002.2036)

The ternary grouping preserves that dimension under a specific common choice of three widths. Write $a=1-p$ and $b=1-q$. Use $(p,a^2,ap)$ for source masses and $(q,b^2,bq)$ for receiver widths. The binary tree takes one decision always and a second decision with probability $a$. Direct expansion multiplies both the entropy numerator and the cross-entropy denominator by $1+a$, so their ratio is unchanged. Replacing the local receiver weights changes the test.

## A sharp limit for preserving both marginals

Suppose the sender must look uniform by volume and the receiver must look uniform on its surface. Can *any* coupling keep the same surface and bulk child label? Given required label laws $P,Q$, each matched label has mass at most $\min(P_i,Q_i)$. Assign that much on the diagonal, then pair unmatched surplus with unmatched deficit. This attains the bound. Thus the largest possible agreement is $\sum_i\min(P_i,Q_i)=1-\mathrm{TV}(P,Q)$.

For the two original child labels the minimum possible disagreement in the first decision is exactly $\rho^{-3}-\phi^{-2}=0.048193698\ldots$. At depth $n$ apply the same argument to the entire word. For Bernoulli split laws the exact best agreement is

$$
\sum_{k=0}^n {n\choose k}
\min\left(p^k(1-p)^{n-k},q^k(1-q)^{n-k}\right).
$$

It is $0.695458$ at 64 bits and $0.432284$ at 256. The bound tends to zero. Indeed the event that the frequency of the small child lies closer to $p$ than to $q$ acquires probability one on the volume side and zero on the surface side. These bounds allow every coupling, including ones chosen fresh at each target depth. Retaining auxiliary state can recover the original label after recoding. It cannot make the two reported label marginals equal.

More generally, let a receiver observe a deterministic code $E(s)$ and seek a particular payload $h(s)$. A decoder recovering it for every admissible $s$ exists exactly when $h$ is constant on every fiber of $E$. In that case define the decoder at each attained code by the common value. If two messages of interest collapse to one code, the receiver cannot distinguish them. For a stochastic finite channel and zero-error decoding, output supports for distinct payload values must be disjoint. For example a receiver with two available states cannot recover three unconstrained ring labels in one observation. Distinct local continuous coordinates can support an increasing reversible conversion $F_T^{-1}\circ F_S$ when both source and target cumulative distributions are continuous and strictly increasing. That conversion preserves percentile. Physical distance, neighborhood relations in other coordinates, and timing need their own agreements.

## When the ball earns its boundary

For a uniform point in the unit ball, $r^3$, $(1-\cos\theta)/2$ and longitude divided by $2\pi$ are independent uniform coordinates. Two of them can host the pair of registers above, away from polar and center ambiguities. A square already hosts the identical computation. No positive volume of an ordinary measure-preserving update can land on the geometrical surface at one instant, because that surface has volume zero. A boundary flux accumulated over time, a separate boundary register, and a picture projected onto the boundary are three different measurements.

Rotation symmetry also limits a point camera. A rotation-equivariant map from the whole ball to its sphere would have to send the center to a direction fixed by all rotations. There is no such direction. On the punctured ball a continuous equivariant map to the sphere sends each point either to its outward or inward unit direction, since the rotations fixing that point fix precisely those two directions on the sphere. Continuity and connectedness fix the sign. Such a direction reading loses radius. The address camera instead chooses an axis, a layout, a prior and an increasing amount of address precision.

### A field the surface actually determines

Let a continuous boundary signal $f$ prescribe a static field $h$ with $\Delta h=0$ in the ball. The unique harmonic extension obeys

$$
h(x)=\frac{1}{4\pi}\int_{S^2}\frac{1-|x|^2}{|x-\omega|^3}\, f(\omega)\,dS(\omega).
$$

At the center this reads the spherical average. A spherical harmonic of degree $\ell$ on the exterior has amplitude $r^\ell$ times its exterior value on a shell of radius $r$. Knowing the full concentric shell with infinite precision determines the harmonic boundary field for every $0<r<1$. Recovering degree $L$ amplifies that mode's absolute error by $r^{-L}$. At half radius, degree ten is attenuated by $1/1024$. If the host allows arbitrary interior fields, the distinct profiles $0$ and $1-r^2$ have the same zero boundary reading. This model makes a round shell meaningful when the payload obeys a field equation. Actual propagation time would require a dynamical law. [Axler and Ramey, *Harmonic Polynomials and Dirichlet-Type Problems*](https://www.axler.net/HarmonicPolynomials.pdf)

### A unique smooth correction from golden surface to plastic bulk

Every regular harmonic field on the closed ball has the same mean on every concentric sphere, by the mean-value theorem. Integrating over radii gives the same mean throughout the volume. An exterior mean $q=\phi^{-2}$ and a bulk mean $p=\rho^{-3}$ differ, so a harmonic field alone cannot realize these two means.

Among all fields with these two means, a separate variational question has an exact answer. Choose the field with least mean squared spatial gradient, using ordinary isotropic Euclidean volume. Put $\delta=p-q$. On the unit three-ball the unique minimizer is

$$
h_*(r)=q+\tfrac52\delta(1-r^2),\qquad
-\Delta h_*=15\delta,\qquad
\frac{1}{|B|}\int_B|\nabla h_*|^2\,dV=15\delta^2.
$$

It has boundary value $0.381966011$, center value $0.502450256$ and normalized gradient cost $0.034839488$. It stays in the range of a probability. For the proof, the uniform bulk mean of $r^2$ is $3/5$, so the means match. Any smooth competitor is $h_*+w$ with both surface and bulk integrals of $w$ zero. Integration by parts gives

$$
\int_B\nabla h_*\cdot\nabla w\,dV=
-\int_B(\Delta h_*) w\,dV+\int_{S^2}(\partial_n h_*) w\,dS=0.
$$

Both coefficients multiplying $w$ are constant. Thus every competitor increases the cost by exactly the mean squared gradient of $w$. Equality makes $w$ constant and its zero bulk mean makes it zero. The argument extends to fields with square-integrable weak gradient via the trace and integration by parts. This is a statement about a scalar field or shell coverage. Literal sharp interfaces of a region require a separate objective.

The calculation gives an independent reason for one profile already studied in Morph. The [original affine radial profile](../../cameras/optimal-profile.md) minimizes the largest radial slope under the shares here. The quadratic test profile in that study minimizes the total squared spatial gradient under the two mean constraints. In an integer-dimensional unit $d$-ball, the uniform mean of $r^2$ is $d/(d+2)$, the quadratic coefficient is $(d+2)\delta/2$ and the normalized minimum cost is $d(d+2)\delta^2$. A measured boundary, Euclidean isotropy and an agreed smoothness cost earn this model a role. The golden and plastic means supply its data. The formulas work for other means, subject to the range required of a coverage field.
