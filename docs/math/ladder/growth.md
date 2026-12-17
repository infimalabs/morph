# Computing an expanding rung's growth

For the [native three-arm ladder](star.md#balance-the-dual-pair-rotation-unity-salem), let $F=x^3-x-1$, $R=x^3+x^2-1$ and let $\rho$ be plastic's positive root. Rung $n$ is $E_n$, the star $T(1,2,n-4)$, with $(x-1)E_n=x^{n-2}F+R$.

Rank and growth rate are different quantities. As one arm lengthens, the rank has no finite ceiling, but the expanding multiplier tends to the positive root of the **unchanged** forward cubic: $F(\lambda_n)=-R(\lambda_n)/\lambda_n^{n-2}$. The right-hand side tends to zero since $\lambda_{10}\le\lambda_n<\rho$ and $\lambda_{10}>1$. For the Coxeter spectral bounds see [McMullen (2002), §7](https://doi.org/10.1007/s102400200001); for the Salem factor in this indefinite family Gross–Hironaka–McMullen cite A'Campo, *Sur les valeurs propres de la transformation de Coxeter* (1976).

**What does one more dimension buy?** Compare the roots near $\rho$ of $F(x)+\epsilon x^{-k}R(x)=0$. The ladder uses $\epsilon=+1,\ k=n-2$; the opposite sign with $k=n$ is a different polynomial. Since $\rho^3=\rho+1$, we have $R(\rho)=\rho^2+\rho=\rho^4$ and $F'(\rho)=3\rho^2-1>0$. Consequently

$$x-\rho=-\epsilon\,\frac{\rho^{4-k}}{3\rho^2-1}\bigl(1+O(k\rho^{-k})\bigr).$$

To see the error order, bracket the root by $\rho\pm K\rho^{-k}$ for any fixed $K>R(\rho)/F'(\rho)$. Uniformly on that interval, $x^{-k}=\rho^{-k}(1+O(k\rho^{-k}))$ and $R(x)=R(\rho)+O(\rho^{-k})$. Taylor expansion of $F$ gives opposite signs at the endpoints for all sufficiently large $k$; substitution at the root gives the displayed formula. The derivative there tends uniformly to $F'(\rho)$, so the nearby root is unique. Since $R(x)>0$ and $F$ increases for $x>1$, the positive-sign root lies **below** $\rho$, and the negative-sign root **above**.

Thus the rank-$n$ ladder gap is asymptotic to $\rho^{6-n}/(3\rho^2-1)$; for $x^n F-R$ it is $\rho^{4-n}/(3\rho^2-1)$. Each additional delay multiplies either gap by a factor tending to $1/\rho$, not exactly $1/\rho$ at finite rank. This rate is an elementary expansion of the classical limit construction (Salem, *Power series with integral coefficients*, 1945; McMullen and Gross–Hironaka–McMullen above). The bisection test `both_delayed_filters_approach_plastic_at_the_cubic_rate` checks both signs at every $10\le n\le30$; both leading estimates are within 1% at $n=30$.

**Can Newton's method overshoot a growing rung?** Not in exact arithmetic when started above its growth. For $n\ge10$ the outer root $\lambda_n$ is real and simple. All other roots $r$ (counted with multiplicity) have $\Re r<\lambda_n$. Thus for real $x>\lambda_n$,
$$\frac{E_n'(x)}{E_n(x)}=\frac1{x-\lambda_n}+\sum_{r\ne\lambda_n}\frac{x-\Re r}{|x-r|^2}>\frac1{x-\lambda_n}.$$
The sum is real because conjugates pair. Therefore $0<E_n/E_n'<x-\lambda_n$: the Newton step decreases $x$ strictly and leaves it strictly above $\lambda_n$. A decreasing sequence bounded below has a limit. Any limit strictly above $\lambda_n$ would still have a positive continuous step there, so the limit must be $\lambda_n$. This argument uses the *whole rung's* roots, not the [cubic pump's Newton geometry](../pump/unified.md).

At rank nine write $E_9=(x-1)^2Q$ with $Q(1)\ne0$. For $e=x-1$ the next error divided by $e$ is $1-Q(x)/(2Q(x)+eQ'(x))\to1/2$: the double root gives linear convergence. Replay `cargo test --locked --offline --features experimental --example pump_entry newton_above_the_expanding_rung` for ranks 10–30 from 2, with an exact lower bracket and a separate ladder bisection. Binary64 can stagnate; the exact monotonicity proof is not a rounding-error guarantee.

For an explicit error interval on the lower branch, take $k=n-2\ge18$, $L=\rho^{4-k}/F'(\rho)$ and $b=\rho-2L$. Then
$$\frac{R(b)}{R(\rho)}\ \le\ \frac{\rho-\lambda_n}{L}\ \le\ \frac{F'(\rho)}{F'(b)(1-2kL/\rho)}.$$
Indeed $L$ and $kL$ decrease for $k\ge18$; at 18 they are below $0.005$ and $0.09$, respectively (already $1.324<\rho<1.325$ suffices). Thus $b>1.31$ and the right bound is less than 2. Bernoulli gives $(b/\rho)^k\ge1-2kL/\rho$, so $R(b)b^{-k}<2LF'(b)\le-F(b)$: the root lies between $b$ and $\rho$. Apply the mean value theorem to $-F(\lambda_n)$ there and use monotonicity of $R,F'$ to obtain both bounds. This proves a relative error $O(k\rho^{-k})$, not merely a fit. The same test checks the interval through rank 60.

**How long can a finite rung stand in for plastic?** Start the two expanding modes at amplitude one. After $t$ whole ticks read the rung amplitude in units of the plastic amplitude: $A_n(t)=(\lambda_n/\rho)^t$. At fixed $t$, increasing the rank sends this reading to **one**. At fixed finite $n\ge10$, waiting sends it to **zero**. Shifting either clock by a fixed number of ticks multiplies the reading by a constant; it does not change the per-tick ratio. Even agreement at a chosen tick does not imply agreement one tick later.

For a tolerated relative shortfall $0\le\epsilon<1$, the last tick with $A_n(t)\ge1-\epsilon$ is
$$T_n(\epsilon)=\left\lfloor\frac{\log(1-\epsilon)}{\log(\lambda_n/\rho)}\right\rfloor.$$
Zero tolerance admits only the launch. For fixed $0<\epsilon<1$, put $\Delta_n=\rho-\lambda_n$. Since $\log(1-\Delta_n/\rho)\sim-\Delta_n/\rho$, the horizon is asymptotic to $-\log(1-\epsilon)\rho/\Delta_n$: each added rung extends it by a factor tending to $\rho$. At the crossover, $t_n\Delta_n/\rho\to\tau$ gives $A_n(t_n)\to e^{-\tau}$. In particular $t_n=\lfloor s\rho^{n-5}\rfloor$ gives $e^{-s/F'(\rho)}$ for fixed $s\ge0$. This compares uncoupled scalar clocks.

## What leaks out of the leading pair as a rung is coupled in?

Keep the larger coordinate space and turn the last edge from weight zero (old rung plus an isolated reflection) to one. At each frozen weight $w$, the leading adjacency singular mode gives a two-color invariant plane for the lap $C(w)$. Write $P(w)$ for the Euclidean orthogonal projection onto that plane. A prepared state leaks on changing the setting to $v$ by
$$[I-P(v)]C(w)P(w)=[P(w)-P(v)]C(w)P(w).$$
This is the source from the part in the old plane, not the whole update once a sweep has already leaked. Read leakage as the norm of the off-plane part divided by the norm of the actual state, on the fixed larger set of coordinates. At 9→10 the initial plane has a unity shear; keep the two-dimensional cluster even though it has only one eigenline there. At 10→11 both lines are already separated.

**Bound the whole sweep, not just new leakage.** For lap \(C_i\) let \(P_i,P_{i+1}\) be the input and output projections on their prepared planes and \(Q_i=I-P_i\). Define

$$
B_i=\begin{pmatrix}
\|P_{i+1}C_iP_i\|&\|P_{i+1}C_iQ_i\|\\
\|Q_{i+1}C_iP_i\|&\|Q_{i+1}C_iQ_i\|
\end{pmatrix}.
$$

Each norm can be replaced by an upper bound such as its Frobenius norm. By the triangle inequality, multiplying these nonnegative matrices **in lap order** bounds the two component norms. To keep the bound focused on leakage, also run the projected path \(y_{i+1}=P_{i+1}C_i y_i\). For the actual path \(x_{i+1}=C_i x_i\), let \((e_i,q_i)\) bound \((\|P_ix_i-y_i\|,\|Q_ix_i\|)\). Start at \((0,0)\) for \(x_0=y_0\) prepared, and propagate

$$
\binom{e_{i+1}}{q_{i+1}} =
B_i\binom{e_i}{q_i}+\binom{0}{\|Q_{i+1}C_i y_i\|}.
$$

The upper right entry accounts for leaked state returning to the prepared plane; omitting it can invalidate an error bound on that plane. The lower right entry carries the previous leakage onward. To bound the *fraction* outside, use \(\|x_i\|\ge\|P_i x_i\|\ge\|y_i\|-e_i\); report \(q_i/(\|y_i\|-e_i)\) only when it is less than one with a positive denominator, otherwise the trivial bound one. A loose enclosure can give one even when the actual leakage is small. With no change of plane and an invariant prepared start, the source vanishes and both errors stay zero. This does not rule out gain within the plane.

Run `cargo test --locked --offline --features experimental --example pump_entry salem::ramp -- --nocapture`. It checks the envelope against the unprojected trajectory at every step in 9→10 and 10→11, including a small move, no move, an order swap at identical frozen gain, and the stable-setting switch below. The bound is an exact real-arithmetic inequality; the replay checks it in floating point with tolerance, not directed rounding.

**Can two stable settings amplify when switched?** Yes, even on two sites. At coupling $w$, reflect $b\gets wa-b$ then $a\gets wb-a$ using the new $b$. The lap has determinant one, trace $w^2-2$, and preserves $H_w=a^2+b^2-wab$. At $w=1/2$ and $w=1$ this form is positive and both multipliers have modulus one. But four half-strength laps followed by one full-strength lap have trace $33/16$ and determinant one, hence an expanding multiplier $(33+\sqrt{65})/32$ **per five laps**. A state on that line grows each period; a state on the reciprocal line shrinks.

The growth is not free. Holding the coordinates fixed while switching from $u$ to $w$ changes $H$ by $(u-w)ab$; the reflections between switches do not change it. Returning to the initial setting makes the accumulated switch work directly comparable to the net gain. Run `cargo test --features experimental --example pump_entry a_switched_reflection_pair -- --nocapture` for the energy ledger beside the fixed-setting control.

## When does the sweep envelope certify leakage?

The ordered envelope above gives a certified upper bound if its inputs are enclosed, rather than evaluated at the midpoint of an uncertain spectrum.

**When is the computed envelope a certificate?** In ranks 9→10 and 10→11, let \(t_j\) be the edge weight from path site \(j\) to its parent. Eliminate from each tip toward the hub by \(r_j=t_j/(\sigma-t_{j+1}r_{j+1})\), taking the absent next term as zero. The hub residual is \(\sum_{\rm arms}t_1r_1-\sigma\). All arm adjacency eigenvalues are strictly below 2 for these finite paths with weights in \([0,1]\). Above their poles the hub response is decreasing (each arm contributes \(t_1^2((\sigma I-A_{\rm arm})^{-1})_{11}\)), so a signed bracket picks the leading root. The old rung at zero new coupling has leading value at least 2; adding nonnegative edges cannot lower it, and the maximum row sum is 3. Thus \([2,3]\) is a bracket independently of the reflection replay, including the unity endpoint.

The `directed_sweep` witness uses binary64 round-to-nearest with adjacent representable endpoints expanded outward after each elementary operation (including square root; gradual underflow assumed). Move a bisection endpoint only on a resolved hub residual sign, and require bracket width below \(2\cdot10^{-12}\). Propagate the bracket through the path ratios, the two color profiles and their Euclidean projectors. Accumulating squares on ambient basis columns encloses all four Frobenius norms; their upper endpoints bound the corresponding operator norms. Use those bounds and the upper source norm in the ordered recurrence above. Divide only with a positive lower bound on \(\|y_i\|-e_i\) and an upper fraction strictly below one. An unresolved precision or a nonpositive lower norm does not produce a nontrivial certificate.

For the two-lap schedule \((0,1/32)\), round the certified upper fractions upward to \(9.46\cdot10^{-4}\) at 9→10 and \(4.86\cdot10^{-4}\) at 10→11. Both adjacency brackets have width below \(1.82\cdot10^{-12}\); the independently propagated actual leakage intervals have widths below \(1.20\cdot10^{-12}\) and \(2.19\cdot10^{-12}\), respectively. Fixed zero coupling gives a bound below \(10^{-8}\), consistent with exact invariance; at 9→10 the chosen state drifts within the unity plane. Permuting the two middle settings of \((0,1/32,1/16,1/8)\) at 9→10 gives disjoint final leakage intervals. The witness compares the unprojected path against the nominal Cartan-row sweep. It uses finite dyadic schedules and a fixed Euclidean norm, not an arbitrary perturbation or slow-ramp guarantee.

The certificate need not sweep every coordinate basis vector. Let \(V,W\) contain the two normalized color profiles before and after a lap \(C\). Set \(F=\|C\|_F^2,\ L=\|C^TW\|_F^2,\ R=\|CV\|_F^2,\ K=\|W^TCV\|_F^2\). Orthogonal decomposition on the input and output gives the four **squared** block norms in row order: \(K,L-K,R-K,F-L-R+K\). With weighted adjacency block \(B\) from color 1 to color 0, the lap has rows of blocks \((BB^T-I,-B)\) and \((B^T,-I)\). Sum the squared incident weights before squaring each diagonal entry; each off-diagonal entry of \(BB^T\) comes from one two-edge path through color 1. There is no second path between the same endpoints on a tree.

One pass over these entries accumulates \(F,CV,C^TW\); the remaining products have two columns. For ranks 10, 20 and 40 the pass visits 36, 76 and 156 entries respectively, counting zero-weight slots too. In general there are \(N+2(N-1)\) diagonal and directed edge slots, plus two per pair of neighbors of a color-1 site. Bounded degree makes the certificate kernel linear in rank in both work and storage; the independent Cartan-row reference is not part of that bound. Subtract **intervals**, not upper endpoints. If a squared norm's interval straddles zero, intersect it with the nonnegative axis before taking its root: a small positive upper endpoint is not proof of leakage. Exact invariance at fixed weight comes from the invariant color plane; refusal on a vacuous final fraction is unchanged.

Run `cargo test --locked --offline --features experimental --example pump_entry directed_sweep -- --nocapture`.

## How fast does the reciprocal trace cross 2?

Use the [real-delay branch](star.md#what-moves-smoothly-through-a-fractional-rank), with unit charge and rank parameter $s$. Put $x=e^t$ and $y=x+x^{-1}$. Although the two multipliers meet at **1**, their trace meets at **2**. The reciprocal blend, normalized by $x^{-s/2}$, is even and analytic in $t$ near zero, hence analytic in $y-2=t^2+O(t^4)$.

At $x=1$ the blend gives $E_s(1)=9-s$. At $s=9$ the exact factorization is $E_9=(x-1)^2\Phi_2\Phi_3\Phi_5$. Since $(x-1)^2=x(y-2)$, the coefficient of $y-2$ in the normalized law is $\Phi_2(1)\Phi_3(1)\Phi_5(1)=2\cdot3\cdot5=30$. Implicit differentiation now gives $dy/ds=1/30$ at rank nine. Below it, $y=2\cos\theta$ gives $\theta\sim\sqrt{(9-s)/30}$; above it, $y=2\cosh(\log\lambda)$ gives $\log\lambda\sim\sqrt{(s-9)/30}$. The denominator equals the finite $E_8$ Coxeter number: its Coxeter polynomial is $\Phi_{30}$, so its Coxeter element has order 30 (see the [rank classification](star.md#balance-the-dual-pair-rotation-unity-salem); Humphreys, *Reflection Groups and Coxeter Groups*, Table 3.1). The derivative follows from the blend, not from naming that number.

For a different unweighted star family the same calculation gives **minus the derivative of the unity value divided by the residual factor at unity**, not necessarily the reciprocal Coxeter number. Keep arms $(1,3)$ fixed and increase the third arm length $c$ through 3. Its unity value is $8-2(c+1)$ from the [hub determinant](star.md#the-determinant); its affine law is $(x-1)^2\Phi_2^2\Phi_3\Phi_4$. The normalized trace slope is therefore $2/(4\cdot3\cdot2)=1/12$, not $1/18$ (finite $E_7$ has Coxeter number 18). Both slopes are per added long-arm site; changing the parameter changes the derivative. Replay `cargo test --locked --offline --features experimental --example pump_entry weighted_rank_fractional_trace` for the two-sided numerical check and the independent second-family polynomial.

## What does one mean in the reflection ladder?

Keep the marked mirrors separate from their ordered product $C$. The mirrors act on the root space $V$ with its Cartan form; their chambers in the **dual** root space tile the Tits cone. The chamber type below uses [Coxeter and Moser's reflection classification](https://doi.org/10.1007/978-3-662-21943-0) and [McMullen, §3](https://doi.org/10.1007/s102400200001); the signatures are those of the [native Cartan form](star.md#why-three-regimes-the-lattice-the-blend-keeps). For $n\ge4$ the star is $T_{2,3,n-3}$, counting the hub in the arm parameters; rank three is the finite $A_2\times A_1$ start, not a star with a zero-length parameter.

| Rank $n$ | Cartan inertia (positive, negative, zero) | Reflection chamber | What unity reads from the tick |
| --- | --- | --- | --- |
| 3–8 | $(n,0,0)$ | Spherical simplex in $S^{n-1}$; the Tits cone is all of $V^*$ | Every eigenvalue has modulus one and $C$ has finite order, but $1$ is not an eigenvalue. |
| 9 | $(8,0,1)$ | Affine $E_8$: Euclidean simplex in the slice $f(\delta)=1$ | A single $(x-1)^2$ block: one fixed line and one direction that drifts along it. |
| 10 | $(9,1,0)$ | Hyperbolic simplex in $\mathbb H^9$, **noncompact of finite volume**, with [one ideal vertex](star.md#where-is-the-first-hyperbolic-cusp) | A reciprocal pair $\lambda_{10}^{\pm1}$ straddles one; neither member is one. |
| $\ge11$ | $(n-1,1,0)$ | Hyperbolic chamber in $\mathbb H^{n-1}$, **noncompact of infinite volume** | The same reciprocal reading, with $\lambda_n$ approaching plastic from below, not one. |

The rank-nine Tits cone has half-space closure, not an extra compact spherical dimension. The fixed vector is the primitive Cartan null root $\delta=(2,4,6,5,4,3,2,1;3)$, with the branch last and $\delta^2=0$. The exact [thirty-tick shear](#what-do-the-first-shear-and-boost-move) gives the displacement on the original lattice. From rank ten onward there is **no** eigenvalue one: $E_n(1)=9-n\ne0$. Unity instead gives the geometric mean of the two rates (or the midpoint of their log rates). The null eigenlines on the boost plane are fixed as *rays*, not as vectors.

In the hyperbolic rows take the sheet containing the positive Perron vector of the adjacency matrix and use the half-spaces $(v,\alpha_i)\le0$. With independent normals the chamber is the intersection of the projective simplex of these inequalities with the Klein ball. For $n\ge11$, delete the long tip. The other $n-1$ normals have signature $(n-2,1)$, so their orthogonal line is spacelike: the corresponding simplex corner lies outside the ball. The chamber cuts an open set of the ideal boundary and has infinite volume. Thus “Lorentzian” is not “finite covolume,” and no rung of this family has a **compact hyperbolic** chamber. This uses the simplex criterion of [Vinberg](https://doi.org/10.1070/RM1985v040n01ABEH003527), as cited in the cusp calculation.

On the **root** side, sweep the nonnegative simple-root combinations $v$ satisfying $(v,\alpha_i)\le0$ by $W$. This imaginary cone ([Kac, Ch. 5](https://www.cambridge.org/core/books/infinitedimensional-lie-algebras/053FE77E6E9B35C56B5AEF7336FE7306); [Dyer, §§3, 5](https://arxiv.org/html/1210.5206v2)) is zero in finite type and $\mathbb R_{\ge0}\delta$ in affine type. At rank nine the Kac–Moody algebra is already infinite-dimensional, with all imaginary roots on one line. In Lorentzian type the cone has interior: the positive Perron vector pairs strictly negatively with every simple root. Its closure is dual to the closed Tits cone, not determined by one tick's two eigenlines.

Letting rank grow instead gives the algebraic direct limit of the nested marked reflection groups: each finite word occurs on a finite rung and the forms agree on shared roots.

Exact replay: `cargo test --locked --offline --features experimental --example pump_entry the_unity_rung_is_one_shear`. It checks the inertia and both multiplicities of $1$ at every rank 3–14, including the primitive null eigenvector and the size-two block at nine.

### Does the nested Gram form carry the same clock?

Let $\iota_n$ include the old simple roots of $E_n$ into $E_{n+1}$,
moving the branch label to the last slot and assigning zero to the new
long-arm tip, at slot $n-1$. For $n=8,9$ the Cartan form pulls back:
$\iota_n^\mathsf{T} A_{n+1}\iota_n=A_n$. Let $F$ be the old ordered
reflection word evaluated using $A_{n+1}$. Then $F\iota_n=\iota_n C_n$.
The new tip reflection commutes with the branch reflection, so the native
larger lap is $C_{n+1}=F s_{n-1}$, with the new tip acting first. In
zero-based simple-root coordinates the exact one-lap residual is

$$
(C_{n+1}\iota_n-\iota_n C_n)x
  = x_{n-2} F\alpha_{n-1}
  = x_{n-2}(1,\ldots,1;0).
$$

There is a $1$ at every chain node (including the new tip) and a $0$ at
the branch. Thus precisely the states with $x_{n-2}=0$ stay in the old
range **on this lap**, and for them the two laps agree. This kernel
does not certify agreement on subsequent laps. The full native clock
does not restrict to the old one at either inclusion.

The inherited Cartan form is positive at eight, has radical
$\mathbb R\delta$ at nine, and has signature $(9,1)$ at ten. Separately,
the actual nine tick has a nontrivial unity Jordan block and the ten
tick has the reciprocal Salem pair [described below](#what-do-the-first-shear-and-boost-move).
Neither full tick can preserve *any* positive-definite Hermitian form:
the nonzero shear has unbounded powers, and the expanding Salem line
already has unbounded powers by itself. Metric nesting therefore gives
neither a unitary clock identification nor a multiplication law.

Replay: `cargo test --locked --offline --features experimental --example pump_entry nested_ladder_metric -- --nocapture`.

### When does a marked hub first detect the new tip?

Take one adjacency step as the clock, without Perron normalization. Write $H$ for the old unweighted tree adjacency, $u$ for the marked vertex and $v$ for the attachment. Couple one new leaf to $v$ with weight $w$. With $G=(zI-H)^{-1}$, elimination of the new leaf subtracts $(w^2/z)e_ve_v^\mathsf T$ from the old block $zI-H$. Inverting this rank-one update gives the rational identity

$$G'_{uu}-G_{uu}=\frac{w^2 G_{uv}^2}{z-w^2G_{vv}}.$$

The coefficient of $z^{-k-1}$ in $G_{uu}$ counts length-$k$ returns to $u$. To change a return it must cross the new edge and come back. At $d=\operatorname{dist}(u,v)$, the first possible length is $2(d+1)$, and there is exactly one such walk: along the unique path, over the new edge, then back. Its weight is $w^2$. At the hub of arms $(1,2,5)$ this is step twelve; if $w=0$ no return changes at any length.

This is a delay in a *local adjacency observation*, not agreement of reflection laps: the [one-lap residual above](#does-the-nested-gram-form-carry-the-same-clock) already detects an old-tip component. Replay: `cargo test --locked --offline --features experimental --test two_shears marked_hub`.

### Can one vertex split while every walker keeps its clock?

**Not on the unweighted move from arms $(1,2,6)$ to $(1,2,7)$.** Here a tick is a step to a neighbor, not a Coxeter lap. For symmetric adjacency $A$, let $Av=\sigma v$ with $v>0$. The transition probability $K_{ij}=A_{ij}v_j/(\sigma v_i)$ sums to one along each row. Its stationary mass is $\pi_i=v_i^2/\sum_j v_j^2$: the flow $\pi_i K_{ij}$ is symmetric. Any map $f$ from the new vertices onto the old conserves total probability by adding masses in each fiber. That does not say that the pushed stationary masses equal the old ones, much less that a walker keeps its next-step law.

For *every* initial distribution to keep the tick, test each point start: $\sum_{j:f(j)=b} K^{\rm new}_{ij}=K^{\rm old}_{f(i),b}$ for all $i,b$. These two ranks differ by one, so exactly one fiber contains two vertices. They cannot be adjacent: the old walk has no self-loop. All their neighbors are therefore singleton fibers. To push to the same row they must have identical neighbor sets, since every edge has positive transition probability. In a tree, two distinct vertices sharing two neighbors would make a cycle. The merged vertices must be leaves of the same parent. The longer star has three leaves with three different parents. This rejects every relabeling, independently of numerical eigenvector accuracy.

**A split that works.** Give a two-leaf star edge weights $(5,5)$ and replace one leaf by two of weights $(3,4)$. For a weighted star with edge weights $a_j$, the Perron root is $\sigma=\sqrt{\sum a_j^2}$, with vector $(\sigma,a_1,\ldots,a_m)$. From the hub the probabilities are $a_j^2/\sigma^2$; every leaf returns to the hub. Since $9+16=25$, merging the two new leaves restores every transition row. Their stationary masses $9/100$ and $16/100$ also restore the old leaf's $1/4$. The split works because we specified both the parent and the new weights.

The [star ladder's two successive hub readings](star.md) preserve a different clock on a **retuned two-dimensional plane**, not this walk for all vertex starts. Replay `cargo test --features experimental --test class_lift vertex_split`.

## What do the first shear and boost move?

**One two-coordinate law distinguishes a rotation, a shear and a boost.**
On a reciprocal block let $z$ denote the tick, with $z^2-tz+1=0$.
In coordinates $(1,z)$ it sends $(a,b)$ to $(-b,a+tb)$. Put $u=2z-t$;
then $u^2=t^2-4$ and conjugation sends $u$ to $-u$. The norm in the
$(1,u)$ basis is $a^2-(t^2-4)b^2$. Multiplication by $z$ preserves it
because $z\bar z=1$.

| Rung and clock | Trace and algebra | Field and scope |
| --- | --- | --- |
| Eight, ten laps | $t=-1$: positive definite norm; complex rotation | A rational root and its third-turn image span the plane. |
| Nine, one lap | $t=2$: degenerate norm $a^2$; dual-number shear | Filtering out the other factors leaves two independent vectors $v,Cv$, so the repeated root is not the identity. |
| Ten, one lap | $t=\lambda+\lambda^{-1}>2$: indefinite norm; split-complex boost | Use the real embedding of the trace quintic with $t>2$. The native rational law is irreducible: there is **no rational invariant boost plane**. |

At ten the two-coordinate companion over $\mathbb Q(t)$ has ten rational
coordinates. Matching the ten iterates of a cyclic vector and the next
closing relation identifies that rational action with the native tick.
Choosing a real embedding selects one block. Replay `cargo test --locked --offline --features experimental --example pump_entry quadratic_blocks -- --nocapture`.

**Unity, $n=9$: one $2\times2$ block on a thirty-tick clock.** Multiplying out gives $(x-1)^2(x+1)(x^2+x+1)(x^4+x^3+x^2+x+1)=x^9+x^8-x^6-x^5-x^4-x^3+x+1=E_9$, so $E_9=\Phi_1^2\Phi_2\Phi_3\Phi_5$. The null root $\delta=(2,4,6,5,4,3,2,1;3)$ spans the radical of the kept form and every reflection fixes it. Over the rationals the tick splits as $C=S(I+M)$, with $S$ semisimple, $M$ nilpotent and the two commuting. $S$ is annihilated by the squarefree $\Phi_1\Phi_2\Phi_3\Phi_5$, so $S^k=I$ exactly when $30\mid k$, $E_8$'s Coxeter number; on the $E_8$ quotient the tick has order 30. On $\mathbb Z^9$, $C-I$ has rank 8 and $(C-I)^2$ has rank 7, so the eigenvalue 1 has the single eigenline $\mathbb Q\delta$ and one $2\times2$ Jordan block, and the minimal polynomial is all of $E_9$. Since $M^2=0$, $C^{30}=I+30M=I+N$ with $N(v)=(v,w)\delta$, $w=(3,4,3,0,-2,-3,-3,-2;0)$ and $(w,w)=30$. As $(\delta,w)=0$, $C^{30m}v=v+m(v,w)\delta$. A state in $\ker N$ returns in a period dividing 30; $\delta$ is fixed even after one tick. Other states drift linearly in coordinates without changing their squared norm: $w$ advances by $30\delta$ per 30 ticks. So 30 is the period of the quotient, not a universal orbit period. The affine interpretation is classical (Kac, *Infinite-Dimensional Lie Algebras*, ch. 6); [`the_unity_rung_steps_once_along_its_null_root_every_thirty_ticks`](../../../examples/pump_entry/salem/lattice.rs) checks the displacement. Two other places read the same collision:
- The double root has trace $1+1/1=2$. That is the carrier's parabolic wall $y=2$, which the Salem rungs' trace $\lambda+1/\lambda>2$ never reaches. [The carrier's GA card](../pump.md#can-one-running-pump-choose-the-mode-of-a-carrier) says it: "the difference is fixed and accumulates as a shear".
- The [lattice determinant](star.md#unity-reads-the-lattice-determinant) $9-n$ is zero.
- The same factors are the [projective line and the icosahedron](trees.md#what-does-an-affine-floor-factor-into): $(x-1)^2$ is the Kronecker pair's law, and $\Phi_2\Phi_3\Phi_5=[2][3][5]$ are the laws of $E_8$'s three arms.

**First Salem rung, $n=10$: two lattice blocks, but no invariant rational splitting.** In the integer basis $\alpha_0,\dots,\alpha_6,\alpha_9,\delta,\delta+\alpha_8$ the kept form is $E_8\oplus U$: the $E_8$ Cartan matrix and the hyperbolic plane $\left(\begin{smallmatrix}0&-1\\-1&0\end{smallmatrix}\right)$, orthogonal to one another. This decomposition of $\mathrm{II}_{9,1}$ is classical. Only $\alpha_6$ among the eight simple $E_8$ vectors leaks into the plane, onto $\delta$. The tick sends $\delta$ to $\delta+(\delta+\alpha_8)$ minus $(1,3,5,4,3,2,1,3)$ in $E_8$ coordinates, and $\delta+\alpha_8$ to $\delta$. Irreducibility of Lehmer's polynomial rules out nonzero proper invariant **rational subspaces**. It does not rule out full-rank invariant sublattices such as $2L$. Test: `the_first_salem_rung_couples_an_e8_block_to_a_hyperbolic_plane`.

**Can two groups of six or three groups of four run the same twelve-slot tick?**
Yes, with signed reads across the cuts. Keep the marked simple roots in their
native order, numbered 0–11. Each group applies its diagonal block to its
own old coordinates. The following additional values, also read **before**
the tick, suffice for all other groups:

| Group sizes | Distinct values sent by each group, left to right |
| --- | --- |
| 6 + 6 | $(x_5,x_2)$; $(-x_{10}-x_{11},-x_{10})$ |
| 4 + 4 + 4 | $(x_3,x_2)$; $x_7$; $(-x_{10}-x_{11},-x_{10})$ |

For example, in the three-group layout, $-x_{10}$ is added to outputs
3 through 7: one read serves two receiving groups. These four or five
broadcasts are minimal **among linear scalar reads from each sender**:
restrict the other groups' output rows to that sender's coordinates.
The distinct nonzero rows listed above are independent; fewer reads
would lose a required output. Neither layout runs as independent clocks.
Repacking the same twelve marks takes no clock tick. [Replay both layouts](../../../examples/pump_entry/salem/block_reads.rs)
with `cargo test --locked --offline --features experimental --example pump_entry packing_the_native_tick -- --nocapture`.

### Can every pair return while the four mirrors stretch?

**Yes. Even six pair periods of three leave four possible lap laws.** To decide whether the lap closes, multiply the signs of the three pairings around each triangle. All positive gives period five. Any negative triangle gives a Salem stretch. Here a lap uses each of four distinct mirrors once, not the ten simple reflections of the native tick.

In the $E_8\oplus U$ chart above put $m=\delta+\alpha_8$, $Z(c)=m+c+\|c\|^2\delta/2$ and $r_c=Z(c)-\delta$ for a lattice center $c$. Reflection in $r_c$ acts on the null rays $Z(x)$ by inversion of radius $\sqrt2$ about $c$: substitute in $v\mapsto v-(v,r_c)r_c$ and rescale to unit $m$ coefficient. The Gram entries are
$$g_{ij}=(r_i,r_j)=2-\|c_i-c_j\|^2/2.$$
Pair order three means $g_{ij}=\pm1$ (the two-reflection trace on their span is $g_{ij}^2-2$). The period loses the distinction between squared gaps 2 and 6. Reversing a mirror normal changes no reflection and no triangle product.

**What the null line records.** On a negative triangle choose signs so all three pairings are $-1$. The sum of its normals $s=r_1+r_2+r_3$ spans the radical of their span: it pairs to zero with all three. Each reflection fixes $s$, yet two laps in order $1,2,3$ take $r_1$ to $r_1-3s$. For three squared gaps of 6 the original normals already give $s=3Z((c_1+c_2+c_3)/3)$: the spheres have a common point without any pair being tangent. The fourth pairing $(s,r_4)$ is a sum of three signs, never zero. The fourth mirror moves that line.

**What replaces it.** Let $h$ count negative triangles and $p=g_{12}g_{23}g_{34}g_{41}$ in firing order. Write $t$ for the lap trace on the four normals and $y=X+X^{-1}$. The characteristic polynomial divided by $X^2$ is:

| $h$ | $p$ | $\det G$ | $t$ | Law in $y$ |
|---:|---:|---:|---:|---|
| 0 | 1 | 5 | −1 | $y^2+y-1$ |
| 2 | −1 | −3 | 1 | $y^2-y-5$ |
| 2 | 1 | −3 | 3 | $y^2-3y-1$ |
| 4 | 1 | −27 | 7 | $y^2-7y-17$ |

Each edge occurs twice in the four triangles, so $h$ is even. Up to signing and relabeling the normals the three Gram tables have respectively no negative edges, one, or all six: make the first row positive and the remaining edges are the three triangle signs through that vertex. This gives the displayed determinants and proves independence. Expanding the four reflections gives $t=4-8+6-(4-2h)+p$: a term with two or more normals traces to the product of pairings around that cycle, with sign from the number chosen. The law is reciprocal by isometry and determinant one. Its value at $X=1$ is $\det G$ by the [triangular split](star.md#unity-reads-the-lattice-determinant), so in $y$ it is $y^2-ty+\det G-4+2t$.

The first row gives $\Phi_5$. Each other quadratic is irreducible with one root above 2 and one in $(-2,2)$. Thus $y^2-4$ cannot be a square in the real quadratic field (its conjugate is negative), giving an irreducible Salem quartic. The expanding and contracting eigenlines are both null by isometry. The lap preserves these lines, not the nonzero vectors on them. It fixes the orthogonal complement of the four normals pointwise.

**Matched centers.** Start at zero and append three vectors below, padding with zeros in the even-sum integer part of $E_8$:

- $h=0$: $e_1-e_2,e_1-e_3,e_1-e_4$.
- $h=2$: replace the last by $e_3-e_2$. The sole negative edge joins the last two. Swap the middle two centers to change $p$ and hence the stretch without changing any sphere.
- $h=4$: $(2,1,1,0),(1,2,-1,0),(1,1,0,2)$.

### Can the mirrors reach a harmonic partner?

**With two negative triangles, always. With four, never.** In both cases each rational null ray in the four-normal span has a rational partner opposite it across the Salem axis. Repeating the lap never takes one to the other. The difference is what becomes possible if the caller can fire the same mirrors in **any** order, with repetitions.

**Compute the partner.** Let $C$ be the lap and $\Delta$ the discriminant of its quadratic in $y$ above. One forward and one backward lap suffice:
$$J=2(C+C^{-1})-tI,\qquad J^2=\Delta I.$$
Indeed $C+C^{-1}$ acts by the larger trace on the boost plane and the smaller on the rotation plane. Thus $J/\sqrt\Delta$ keeps the boost component $B$ and negates the rotating component $R$. It sends $x=B+R$ to $B-R$. On the boundary circle through $x$ and the two fixed rays these are harmonic partners: put the fixed rays at zero and infinity and the half-turn sends the circle coordinate to its negative. Use $Jx$ for rational coordinates, not as a lattice isometry.

Neither component vanishes for a nonzero rational $x$, since its orbit spans all four dimensions by irreducibility. For null $x$, $B^2=-R^2<0$. The equally scaled partners average to $B$, a moving timelike center, not the zero vector. Both null components of $B$ are nonzero. They scale by $\lambda^n,\lambda^{-n}$ for expanding root $\lambda$, so the two rays approach the same pole forward and the other backward, reaching neither. No nonzero lap count can even restore their ratio, as reaching the partner would require.

**Reduce to a contact.** Use primitive integer coordinates in the mirror basis, not in the ambient lattice. For $h=4$ sign the normals to give all pairings $-1$ off the diagonal. For $h=2$ label the sole negative edge $34$ and use
$$r_2-r_1,\quad -r_2,\quad r_3,\quad r_4.$$
This changes neither lattice nor reflection group: reflecting the first normal in the second exchanges the old and new first mirrors. The last three now form a negative triangle, with the first joined only to the second by a $-1$ pairing. This basis change is for the orbit test, not a change of lap.

In either basis every proper principal form is positive semidefinite, singular only on a triangle with all three edges $-1$, where its kernel is the constant vector. Hence null coordinates cannot have mixed signs: the positive and negative parts would contribute nonnegative squares and a nonnegative cross term, and cannot both contain triangles. Choose the nonnegative lift. Whenever a basis normal pairs positively with it, fire that mirror. This decreases the coordinate sum and keeps the lift nonnegative since only one entry changes and a null vector needs more than one. At a stop every occupied normal pairs to zero (sum the pairings weighted by the coordinates). Thus the support is singular and the primitive lift is three ones and a zero. For $h=2$ there is only one such contact; reversing the second descent connects any two rational rays.

**Four distinct contacts.** For $h=4$ write $S=\sum x_i$ in firing order. Nullity gives $S^2=3\sum x_i^2$, so $3\mid S$. A reflection replaces $x_i$ by $S-2x_i$, keeping every residue modulo three. The location of the zero residue therefore decides the orbit exactly. In these coordinates the partner map simplifies to
$$K=J/3=\begin{pmatrix}
1&4&2&-2\\
2&-1&2&0\\
0&2&-1&2\\
-2&2&4&1
\end{pmatrix},\qquad K^2=13I.$$
The rows follow by firing in both orders. Modulo three, $Kx$ shifts the entries by two places since $S=0$ there. Making $Kx$ primitive divides by at most a factor of 13, which does not change the residues. For example $(1,1,1,0)$ has partner $(7,3,1,4)$; firing $1,4,2$ reduces it to $(1,0,1,1)$. The missing mirror has changed. No word in these four mirrors can bridge that gap.

[Replay the reflections](../../../examples/pump_entry/salem/conformal_chart.rs): `cargo test --locked --offline --features experimental --example pump_entry four_mirrors`.

### Which zeros of Salem time let the lattice run backward?

**The old cusp works. Moving it can cost integrality.** For the native rank-ten lap $C=s_0\cdots s_9$, every future-preserving lattice isometry reversing the lap is
$$C^kJ,\qquad J(C^j\delta)=C^{-j}\delta,\qquad k\in\mathbb Z.$$
Unlike taking a harmonic partner while keeping the ends fixed, this map exchanges the Salem ends. Measure time in laps along their axis from the projection of $\delta$. Then $J$ fixes that origin and reverses direction, so $C^kJ$ reads $t\mapsto k-t$. The possible centers are exactly the half ticks, even though **none** is a lattice point. A nonzero rational vector on the axis plane would have its whole orbit there, contradicting [irreducibility](#what-do-the-first-shear-and-boost-move).

**Test a replacement mark.** For any nonzero rational future null $v$, let $F,B$ have rows $(C^jv)^{\mathsf T},(C^{-j}v)^{\mathsf T}$ respectively, $0\le j<10$. Both are bases over $\mathbb Q$. The unique reversal fixing $v$ acts on rows by $F^{-1}B$: the reciprocal law continues the match in both directions, and the two Gram matrices agree since pairings depend only on absolute lag. It squares to identity and preserves the future because it fixes $v$. At $v=\delta$ the forward determinant has magnitude one (exact replay below), giving $J$. For any other mark it suffices to check that **one row** $\delta^{\mathsf T} F^{-1}B$ is integral: its backward iterates are the images of an integer basis.

**Why no finer spacing?** Composing any reversal with $J$ gives an integral isometry commuting with $C$. It scales the expanding ray by $u>0$, the contracting ray by $1/u$, and rotates each of the four distinct circular planes. Multiply by a power of $C$ and invert if necessary to get $1\le u\le\sqrt\lambda$, where $\lambda$ is Lehmer's root. Call this reduced map $A$. If $A$ has eigenvalue $1$ or $-1$, the corresponding rational kernel is $C$-invariant, forcing $A=I$ or $-I$; only $I$ preserves the future.

Otherwise $z=u+1/u$ satisfies $0<z-2<1/120$ since $\lambda<6/5$ (evaluate the law at $1,6/5$). With $t_i$ the four rotation traces,
$$1\le|\det(I-A)|=(z-2)\prod_i(2-t_i).$$
The mean of $2-t_i$ therefore exceeds $120^{1/4}>3.3$. The mean of $2+t_i$ is below $0.7$, giving $0<\det(I+A)<(4+1/120)\,0.7^4<1$, impossible. Undoing the reduction gives only powers of $C$.

**Where the mark lands.** Write $v=P(C)\delta$. Projecting onto the Salem plane scales the two components of the old projection by $P(\lambda),P(1/\lambda)$, both positive. The [logarithmic coordinate](../../research/phase/salem/exchange.md#do-two-or-three-ideal-directions-determine-a-centre) is therefore
$$t(v)=\tfrac12\log_\lambda\!\big(P(\lambda)/P(1/\lambda)\big).$$
The projection is timelike, not the null mark itself. It is fixed by the reversal about $v$. Conversely if $2t(v)=k$ is integral then $P(\lambda)=\lambda^kP(1/\lambda)$; the minimal polynomial gives the same identity on $C$, so $C^kJ$ fixes $v$.

For example take $P(x)=-x^{-1}+2+2x$. The three consecutive cusp lifts pair to $-1$ off the diagonal, so this mark is null. Yet $1<t(v)<3/2$: for $1<x<6/5$,
$$0<P(x)-x^2P(1/x)=(x-1)^3(x+1)/x<(x-1)x^2P(1/x).$$
The mark's own orbit reverses exactly, but the old cusp acquires a denominator. [Replay](../../../examples/pump_entry/salem/quadratic_blocks.rs): `cargo test --locked --offline --features experimental --example pump_entry marked_cusp_reversal`.

### Where does a pushed tick rest?

Add a constant push $g$ to every tick, $v\mapsto Cv+g$. A rest point, or center, is a state with $c=Cc+g$. Order the roots so that $C=s_0s_1\cdots s_{n-1}$ and split the Cartan matrix as $A=U+L$ into its upper and lower unitriangular halves. Then $C=-U^{-1}L$, as for the [lattice determinant](star.md#unity-reads-the-lattice-determinant), so $I-C=U^{-1}A$ and the center solves

$$A\,c=U\,g.$$

So $\det(I-C)=\det A=9-n$ sorts the rungs.

- **Below nine** $A$ is positive definite and there is one center. The state circles it: $v_k-c=C^k(v_0-c)$ with $C$ of finite order and no eigenvalue one, so the powers of $C$ over one period sum to zero and the center is the mean of the orbit. At rank eight every pushed orbit closes in thirty ticks. The unit push on root 0 has center $(4,7,10,8,6,4,2;5)$, that root's fundamental weight.
- **At nine** $A\delta=0$, so $Ac=Ug$ needs $\delta^{\mathsf T}Ug=0$. That reading is the pairing with the drift vector $w$ above: $\delta^{\mathsf T}U=(Aw)^{\mathsf T}=(2,2,2,-1,-1,-1,-1,-1;-3)$, so the condition is $(g,w)=0$. Because $A$ has rank eight, the pushes with a center are exactly these, and then every point of the line $c+\mathbb R\delta$ rests. A push with $(g,w)\ne0$ has **no rest point**. The tick keeps $(v,w)$, so the push adds $(g,w)$ to it every tick. From zero, the state after $30m$ ticks is $m$ times the state after thirty, moved along $\delta$ by $\tfrac{m(m-1)}2\,(v_{30},w)$: the reading grows linearly and the place along $\delta$ quadratically. This is free motion. The reading $(v,w)$ is a momentum that nothing restores, the place along $\delta$ is the position it carries, and a push that reads nonzero is a constant force. Projectively the center has gone to infinity, as for a translation of the plane, which fixes no finite point.
- **Above nine** $\det A\ne0$ again and every push has exactly one center, but the state does not circle it: $v_k-c=C^k(v_0-c)$ grows at the rung's stretch whenever $v_0-c$ has a part along the expanding line. At rank ten Lehmer's polynomial is irreducible, so every nonzero whole difference has one, and a state one unit from its center is about $1.1\times10^7\approx\lambda^{100}$ times farther after each hundred ticks.

**One drift law.** At nine the reading gains $(g,w)$ each tick and $C^{30}=I+N$ adds $(v,w)\delta$ each thirty, so $v_{k+60}-2v_{k+30}+v_k=30\,(g,w)\,\delta$ from any start. The second difference over periods of thirty ticks is thirty times the push's reading, along $\delta$. The unit push on root 0 reads 2 and gives $60\delta$.

**A held node is a push.** Attach one further node, leave its mirror out of every lap and hold its value at $k$. Each neighbour's reflection then adds $k$ to that neighbour's own coordinate, so the lap of the other nodes is the pushed tick with $Ug=kf$, where $f$ marks the held node's neighbours. Its center solves $Ac=kf$: this is the [frozen node](star.md#one-rung-up-or-down-which-way-does-a-state-point) of the step between rungs. At nine it reads $(g,w)=\delta^{\mathsf T}Ug=k\,\delta^{\mathsf T}f$, which is $k$ times the null root's coefficients on those neighbours. A tip held at 1 touches only the old tip, where $\delta$ is 1, and gives the $30\delta$ found there. A single node held at a nonzero value never has a center at nine, because $\delta$ is positive on every node.

**Can the lower clock read the held value back?** Yes, if the attachment and lap order are known and two consecutive full lower states are observed. Subtract the unpushed prediction: $g=v_{t+1}-Cv_t$. Form $Ug$ and read **any neighbour** of the held node: there $f_i=1$, so $(Ug)_i=k$. For the observations to fit this fold, the whole vector must equal $kf$. Insert $k$ at the omitted label of $v_t$ to recover the higher state at tick $t$. No inverse of $A$ is used. The same reading works on each rung, including nine even when there is no center.

One snapshot cannot do this. Start with every lower coordinate zero and hold the new tip at either 0 or 1. The same lower snapshot represents both starts; their next snapshots differ by $U^{-1}f\ne0$. The held coordinate is still pushing the neighbours. Erasing it and running the *unpushed* lower clock from zero would give two identical tapes instead. Replay: `cargo test --locked --offline --features experimental --test two_shears two_lower_states`.

At ranks eight and ten $\det A=\pm1$, so $A^{-1}$ is whole and every whole push has a whole center. Replay `cargo test --locked --offline --features experimental --test two_shears a_pushed_tick`.

#### How many centers can one held tip hide?

On rank thirteen, work modulo eight and hold the next tip at four.
Four states rest. Every pairing with a lower root agrees on all four.
Even the hub coordinate, read as often as you like, gives only two answers.
Release the tip for **one lap** and it reads $1,3,5$ or $7$, telling you
which state you had. Hold it at five instead and none rests.

**Which mirror is worth reading?** Start with
[`experimental::rank::Residues::all(8)`](../../../src/experimental/rank/residues.rs).
The hold gives `observe(-4, 4)`, leaving the odd numbers. A hub reading
`observe(6, 2)` leaves 3 and 7. Skip the first coordinate: `affine(2, 0)`
already gives 6 either way. In fact every even multiple now agrees;
any odd multiple, including the release, separates the two. Each of
these three readings halves the possibilities. If you can read the
release straight away and only want the center, do that instead.

For $n\ge9$, continue the ninth rung's null root down the chain:

$$z=(2,4,6,5,4,3,2,1,0,-1,\ldots,10-n;\,3),\qquad
A_n z=(9-n)e_{\rm tip}.$$

Stop at $10-n$; the last $3$ is the branch. With the next tip held at $k$,
the centers and the first reading after release are exactly

$$c=t z,\qquad (9-n)t=k,\qquad c_{\rm tip}-k=(10-n)t-k=t.$$

Indeed, give the ninth rung's tip value $t$. The inner eight equations
have a unique solution even modulo a composite number, since $\det A_8=1$.
Each next chain value is twice the last minus the preceding one, right
through the held value. On release the [new mirror](star.md#one-rung-up-or-down-which-way-does-a-state-point)
subtracts its held value from its neighbour's coordinate before that
neighbour moves. If the lower tip is accessible, just read it and subtract
$k$ without disturbing the state.

Modulo $M$ this gives $d=\gcd(n-9,M)$ centers if $d$ divides $k$, none
otherwise. Their hub readings $6t$ leave $\gcd(6,d)$ candidates apiece;
their pairings all use the same $A_nc=k e_{\rm tip}$. For any push the
same count holds with $z^{\mathsf T}Ug$ in place of $k$ in the divisibility
test: the image of $A_n$ has index $d$ by the zero-push count, and this
one necessary test already cuts out index $d$ since $z$ contains a one.

For phases modulo one, a zero held tip gives a whole circle at nine.
Above nine every held phase has exactly $n-9$ centers, the
[phase slope at zero](trees.md#where-do-the-stretch-and-the-spiral-of-plastic-go-on-a-rung).
That gives four, eleven and twenty-three at ranks 13, 20 and 32.
On a grid of 23 phases only the last of those three retains a choice.
Counting centers needs no choice of [sign for $\sqrt{-23}$](../plastic/reflections.md#can-the-salem-roots-specify-plastics-turn-without-supplying-a-root).

**Do we know it rests?** If not, keep $k$ fixed. Between laps read the
last active node minus $k$. If only the outside tip is accessible,
reflect it, read it and reflect it back before anything else moves.
That costs two extra reflections per sample and leaves the clock untouched.

If $d$ does not divide $k$, refuse without sampling. Otherwise save the
first reading $t$. Reject rest if $(9-n)t\ne k$ or if any reading changes.
After $j$ consecutive matching readings, $1\le j\le n$, exactly $M^{n-j}$
starts still fit. Only one rests. **Wait for the $n$th before saying yes.**
In the example, twelve ones could still be followed by any residue modulo eight.

To see why, add one at node 1 and one at the branch. Differences follow
the unpushed lap. In order (node 0, node 1, branch), the changes start
$(0,1,1)$, $(-1,-1,-1)$, $(1,0,1)$. The hub stays silent until lap three,
when it reads $-1$. That first pulse moves one edge per lap down the
$n-4$ edges to the last active node. Counting the start, only sample $n$
sees it. Advance this perturbation by $0,\ldots,n-1$ laps and use the
resulting starts as columns. Their $n$ readings form a triangular matrix
after reversing the columns, with diagonal $-1$. Thus all $n$-word records
occur exactly once, even modulo composite $M$.

Even choosing sample times as you go cannot shorten a successful check
for $M>1$. On a resting run, fewer than $n$ such reads leave a nonzero
kernel on differences. Add one of those differences: every answer, hence
every chosen time, stays the same. It cannot be another center since one
reading distinguishes centers.

Replay: `cargo test --locked --offline --features experimental --test two_shears a_pushed_tick`.

#### Can one reading separate several centers?

Join the long tips of ranks 13, 20 and 32 to **one** node held at zero.
Work modulo $1012=4\cdot11\cdot23$. Reflect that node, read it and
reflect it right back before anything else moves. One reading identifies
all three centers. Add a rank-nine copy and **every** reading now fits
1,012 starts. Waiting won't tell them apart. Reading the rank-nine tip
will: subtract it and the original three are separate again.

This assumes independently marked copies **known to be at rest**, not
[arbitrary motion on a shared wall](tips.md). Hold the node at $k$ modulo
$M$. Each copy needs $d_i=\gcd(n_i-9,M)$ to divide $k$. Its tip reads
$k+t_i$, so the common mirror reads $\sum_i(k+t_i)-k$. Subtract the
reading for any one known solution. What remains is

$$s=\sum_i x_i,\qquad x_i=t_i-t_i^{(0)}\in (M/d_i)\mathbb Z/M\mathbb Z.$$

**Ask for the answer you need.** Can you compute $\sum_i a_i x_i$ from
$s$? Exactly when each pair of weights agrees modulo $g=\gcd(d_i,d_j)$.
Then the Chinese remainder theorem gives one multiplier $a\equiv a_i\bmod d_i$
for every $i$. Return $as$. Otherwise add $M/g$ to one of the pair and
subtract it from the other. The answer changes but the sum doesn't. The
difference rests on each copy and cancels at the common node, so **every
mirror fixes it**. No sequence of those reflections can separate the two
starts at that node.

For all the centers, take the weights one coordinate at a time. One sum
suffices precisely for pairwise coprime orders. To count what's left,
start each copy at $(d_i,1)$: possible readings, starts per reading.
Merge $(L,F)$ and $(R,G)$ in any order to get
$(\operatorname{lcm}(L,R),FG\gcd(L,R))$. The sum of two cyclic subgroups
has the first order; their intersection gives the choices for moving a
contribution from one side to the other.

**Which second reading?** At ranks 15, 19 and 24 modulo 30, call the
three offsets $u,v,w$. Their orders divide 6, 10 and 15 respectively.
Even with 30 starts per sum, $3u+5v=15s$ needs no further reading.
No one extra tip recovers the triple: the other two always share a prime.
But one difference $q=w-u$ does. Since $2s+q=u+2v+3w$,
$u=-5(2s+q)$, then $w=u+q$ and $v=s-u-w$. That's one extra output only
if the instrument subtracts **before** billing. Otherwise just read two tips.

In general the fewest modular linear readings for full recovery is the
largest number of orders $d_i$ sharing a prime (zero if all are one).
On shifts of order dividing $p$, each reading gives at most $p$ answers.
Conversely, work modulo each prime power in $M$. Only copies whose orders
contain that prime can contribute. Keep the common sum and read all but
one of those copies separately; subtraction gives the last. Combine the
weights for each reading across prime powers by Chinese remaindering,
padding unused readings with zero.

Replay: `cargo test --locked --offline --features experimental --test two_shears shared_tip`.

### What does a full start buy?

Run `cargo run --locked --offline --features experimental --example pump_entry -- --calibration`.
The same marked scalar ports, read budget and hidden tapes face three readers:
start full and discard incompatible states, open one tier per origin and
replay its acquired prefix, or keep ticking all candidates even after
contradiction. For the native comparison the reader knows a lift from E9
to E10 could occur at origin 10 or 22, but not whether it does.
An action names the current model and the
signed output only when every still-possible state agrees. A read that
does not separate the null pair cannot turn into permission to act.

The replay separates the three native rungs from a genuine divisor chain
inside E9. On the latter tapes, the fixed/full arms use the degree-nine
companion even for states satisfying a smaller law. The staged arm opens
degrees two, five and nine; the action names the scalar law, not a change
of lattice rank. Both comparisons bill preparation, replay, live coordinate
updates, lift writes, comparisons and acquired scalar reads. First action
and recovery carry both an origin index and a cumulative bill. Word counts
describe live state, not total memory; these are synthetic work units, not
latency or CPU measurements.

In this battery, the full start never acts earlier on the native rungs.
On the hidden lift at origin 10, all three act again at 11. Full-first
spends 726 units by then, staged 724, and fixed full 1,197. Without a
signed port, all 36 origins of the null pair are withheld by every arm.
On the degree-two divisor tape, full-first acts one origin sooner, but
spends 191 units to the first action against staged's 82. That tradeoff
does not identify a best policy without a price for delay.

### What if the interior is flipped or stretched at a fixed attachment?

In the same integer basis, take the isolated native $E_8$ lap $F$ (identity
on $U$) and define the boundary update $B=F^{-1}C$, so the unmodified
system applies $B$ first and $F$ second. Mount a local input $v$ as $Dv$:
scale the Cartan normal $\alpha_6$ by $s=1,-1,3$ while fixing its
orthogonal complement and both exterior coordinates. A passive rechart uses
$DCD^{-1}$ and transports the meters too. In the original units it gives
exactly the original trace. A physical remount uses $(DFD^{-1})B$:
the same boundary and meters stay in the lab.

On the first lap the two exterior coordinates from local $\alpha_5$ are
$(0,0),(1,0),(-1,0)$ for the three mounts. A nonzero read where the old
one vanished cannot be a uniform output gain. Local $\alpha_0$ instead
gives zero on that lap under every mount; local $\alpha_6$ gives $(s,0)$,
which alone would not distinguish coupling from gain. The reflection is
an integral isometry. The stretch has determinant three, maps the root
lattice into an index-three sublattice, and takes $\alpha_6$'s squared
length from 2 to 18 in the original units.

Replay: `cargo test --locked --offline --features experimental --example pump_entry exterior_impulse -- --nocapture`.

### Can the exterior reach the interior before a marked turn?

Start at zero. At ticks 0 and 1 one sender may add $-b$, $0$ or $+b$,
where $a=\delta$ and $b=\delta+\alpha_8$. At every later tick there is
no input. Read through tick 8, on the native $E_{10}$ lap, without
resetting. The receiver is the eight lattice coordinates; the internal
meter reads their **first two** and the boundary meter reads the
coefficients of $(a,b)$. Call the first nonzero determinant of two
successive internal readings a **marked turn**. This definition measures
a change of direction in that projection, not the angle of a Salem eigenmode.

For a single $+b$ at tick 0, the signed impulse coefficients are:

| Tick | Internal pair | Boundary pair |
| --- | --- | --- |
| 0 | (0, 0) | (0, 1) |
| 1 | (0, 0) | (1, 0) |
| 2 | (−1, −3) | (1, 1) |
| 3 | (−1, −2) | (1, 1) |
| 4 | (−1, −2) | (1, 1) |
| 5 | (0, −1) | (1, 1) |
| 6 | (0, 0) | (1, 1) |
| 7 | (1, 1) | (1, 1) |
| 8 | (0, −1) | (2, 1) |

The pre-turn read is nonzero at tick 2; the first turn has determinant
$-1$ at tick 3. A blind read at tick 6 does not mean that the interior
has emptied: its other six coordinates are all $-1$. If $h_t$ denotes
the single-pulse response, every legal drive has response
$u_0h_t+u_1h_{t-1}$ ($h_{-1}=0$). Thus at the same tick 3 the attainable
pairs are exactly $u_0(-1,-2)+u_1(-1,-3)$ with $u_0,u_1\in\{-1,0,1\}$:
nine distinct targets, including $(-2,-5)$ for two positive launches.
Reversing both inputs reverses the readings, not the turn determinant.

Cut both off-diagonal blocks of the lap in the marked $E_8\oplus U$
basis and **all nine drives** leave the interior zero. The cut is a
different update, not asserted to be an isometry. Merely using the
simple-root basis, with the input and both meters transported, instead
reproduces every full state after decoding. The drive and physical
coupling, not extra measurement rights, opened the targets.

Replay: `cargo test --locked --offline --features experimental --example pump_entry exterior_impulse -- --nocapture`.

**Can we wait for a lower-rank sheet to come back?** Compare the two native clocks every 30 ticks. Every rank-eight state returns on its own clock. Embed it in nine by setting the new tip to zero. In the old simple-root order (branch last), the signed drift in one checkpoint is the integer
\[
d=2v_0+2v_1+2v_2-v_3-v_4-v_5-v_6-3v_7.
\]
This is \((v,w)\) from the shear above, restricted to the old nodes. After \(m\) checkpoints the larger clock gives \(v+md\delta\). The new tip of \(\delta\) is one: the state is on the original sheet again exactly when \(d=0\), for \(m>0\). That one constraint leaves a rank-seven integer lattice, not all eight directions. The coefficient of \(v_3\) is \(-1\), so even a *single* unit of drift occurs. Ignoring the null displacement preserves pairings but loses the checkpoint state; retaining its signed tip coordinate lets you put it back. Agreement at a checkpoint does not assert equal paths between checkpoints.

**Does a conserved golden exchange leave a five-beat trace at nine?**

Label the two piece ledgers separately. Give A the piece at exponent 3 and take its golden children at exponents 4 and 5; give B the opposite exchange. Their signed tapes are \(D=x^3-x^4-x^5\) and \(-D\). At \(t=1/\phi\), \(1=t+t^2\) so **each** charge difference is zero. Instead mark exponent \(k\) as the \(k\)-th future read of the **same** seed \(v\), then combine readings with the signed coefficients. In the native simple-root chart this is \(D(C)v\), with \(C\) the fixed Coxeter tick above. It is a chosen exponent-to-tick encoding, not a piece exchange performed by \(C\).

The three reads do not agree:

| Read | Ledger A | Ledger B | Pooled |
| --- | --- | --- | --- |
| Inverse golden, \(x=t\) | \(0\) | \(0\) | \(0\) |
| Five-beat quotient, modulo \(\Phi_5\) | \(x+x^2+2x^3\) | \(-x-x^2-2x^3\) | \(0\) |
| Affine quotient, modulo \((x-1)^2\) | \(-1-6(x-1)\) | \(1+6(x-1)\) | \(0\) |

Choose an integer affine seed \(u=-(E_9/(x-1)^2)(C)e_3\), with node numbering from zero in the marked simple-root chart. Then \((C-I)u=\delta\) and \(C\delta=\delta\). The replay checks these directions using the actual tick, not just the residue. A's affine output starts at \(-u-6\delta\), then after \(k\) further ticks it is \(-u-(6+k)\delta\). On the marked tip where \(\delta_7=1\), the displacement relative to the output's first read is \(-k\), not \(-6k\): \(D'(1)=-6\) sets the intercept along the null root and \(D(1)=-1\) sets the slope. B gives the opposite; no exchange gives zero. On a nonzero seed in the \(\Phi_5\) subspace the corresponding output instead has exact period five. The pooled tape erases both although labelled taps keep them.

There is **no nonzero rational linear same-tick intertwiner** from the two-state golden recurrence to \(E_9\), or back. The golden law \(x^2-x-1\) and \(E_9\) are coprime: the former has neither root on the unit circle, while all roots of the latter lie there. An intertwiner's image would be annihilated by both laws, hence by their Bézout combination \(1\). A periodic five-beat read is not an embedded Fibonacci state. Signed null displacement is an integer; interpreting it as a distributed binary bit would additionally require a declared encoding, carry rule and bit-read model.

Replay: `cargo test --locked --offline --features experimental --example pump_entry golden_exchange`.

**Does an exterior pulse leave a rotation after the link opens?** Start both sides at zero. For ten native rank-ten Coxeter laps, offer a signed unit pulse to the new long tip (index 8) before each update. Compare the intact Cartan edge with the same reflection order and that edge cut. Detach after lap ten, discard the exterior coordinate, and run the retained nine words on their own rank-nine clock. Read the old long tip (index 7). Applying the integer filter \(E_9/\Phi_5\) to successive readings rejects the affine drift and all other factors; the five-beat output is formed entirely from *post-disconnection* measurements.

The ten possible launch times give columns of a finite input/output map. Their rational rank measures how many independent directions can be prepared in this **read**, not the number of states reachable with one pulse or the index of an integer lattice. The cut control cannot prepare any; a local actuator restricted to the null root cannot either. Repeated forcing adds signed columns; it does not change the law. The interface and the later change of clock matter: under one fixed Salem update \(C\), a spectral projector \(P\) commutes with \(C\), so \(Pv=0\) implies \(PC^n v=0\) forever. This experiment does not turn a pure expanding eigenvector into a rotation under free evolution. The [golden exchange](../../research/recursive/rewrite-cost-controls.md) instead concerns a strict gain in legal forward piece rewrites; the donor changes too.

Replay: `cargo test --locked --offline --features experimental --example pump_entry exterior_drive -- --nocapture`.

