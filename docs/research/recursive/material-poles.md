# Can the boundary return while two poles trade places?

**Yes, even when the entire velocity field returns.** In the shear below, the volume near the boundary has the same leading law as for flat strips. Its normalized spatial distribution has the same limit too. But two poles of the distance integral exchange places in one period. Reading the final field again cannot tell which pole continued from which starting point.

For the leading law, counting flat strips suffices. For a label, keep an initial choice and follow the separated pair along the path. This is like [following an inverse cubic root](../phase/README.md#which-singularity), with an extra obligation: a moving denominator zero has to survive in the **measured integral**. These are not stability eigenvalues of the fluid.

## When a change of coordinates cannot do it

Start with a fixed finite family of increasing affine contractions $S_i$ of the unit interval, with disjoint image intervals spanning the hull, ratios $r_i$, and primary gaps $(a_j,b_j)$ of lengths $g_j$. Write $\sum_i r_i^D=1$. Sum the $s$ powers of all gap lengths **after** applying an increasing $C^{k+1}$ map $\Phi$ with $\inf\Phi'>0$, $k\ge1$. The secant keeps both ends of a gap in the calculation (compare [Chazal and Maume-Deschamps, Proposition 2.2](https://dmtcs.episciences.org/articles/329/download#page=12)):

$$
A_s(u,v)=\left(\int_0^1\Phi'((1-\theta)u+\theta v)\,d\theta\right)^s,
\qquad L_s f(u,v)=\sum_i r_i^s f(S_i u,S_i v).
$$

Every gap is a word applied to a primary gap. Summing first over word length gives $\sum_j g_j^s R_s(a_j,b_j)$ with $R_s=(I-L_s)^{-1}A_s$ for $\Re s>D$. The inverse here is the geometric series; $A_s$ is entire in $s$ with values in $C^k$ on the square.

Polynomials of total degree below $k$ are invariant. Modulo these polynomials the maximum norm of the order-$k$ derivatives is a complete norm: subtract the Taylor polynomial at the origin to control all lower derivatives. By the chain rule the quotient operator has norm at most $\sum_i r_i^{\Re s+k}<1$ for $\Re s>D-k$. Solve there by the geometric series, lift by Taylor subtraction, then solve the remaining finite triangular system. In degree $l<k$ the diagonal of $I-L_s$ is

$$1-\sum_i r_i^{s+l}.$$

Thus only the [original scale denominator](spectral.md#the-phase-of-a-scale-measurement) and its integer shifts can supply poles. For smooth maps the list is locally finite: on any compact set sufficiently large shifts have sum of moduli below one. A continuous pole path in this list is constant. A numerator can still cancel a candidate. Even $\Phi(x)=cx$, $c>0$, changes the residue at $D$ by $c^D$ without changing any location.

## A different distance, in a periodic shear

Use flat periods $(2\pi,1,1)$ with volume $dm=dx\,dy\,dz/(2\pi)$. In this frame set $\Omega_t=\{u_3>0\}$ and measure

$$Z_t(s)=\int_{\Omega_t} d(P,\partial\Omega_t)^{s-3}\,dm(P).$$

This is an inner [relative distance zeta function](https://arxiv.org/abs/1603.00946). We build the geometry into the initial data. The [Euler shear](https://arxiv.org/abs/0906.2029) moves it at constant pressure:

$$u=(U(y),0,W_0(x-tU(y),y)).$$

The divergence vanishes and the third component satisfies $(\partial_t+U\partial_x)u_3=0$, so the sign region is material.

In each of the $2^{n-1}$ middle-third gaps of generation $n\ge1$ in $y$, let $a$ be its left endpoint, $\ell=3^{-n-1}$ one third of its length, $X=x/\ell$, $Y=(y-a)/\ell$. Set

$$U=\ell B(Y)/n,\qquad W_0=\ell^3 H(Y-1-f_n(X))H(2+g_n(X)-Y).$$

Here $H$ is smooth, zero up to zero, positive thereafter and one from $1/8$ on. The smooth cutoff $B$ is supported in $(0,3)$ and equals zero and one respectively within $1/4$ of 1 and 2. The two profiles have mean zero, period $2\pi$, amplitude below $1/16$ and vanishing $C^2$ norms as $n$ grows. Take only multiples of $n$ as frequencies of $g_n$. Extend by zero on the Cantor set. The bounds $U'=O(1/n)$ and $\nabla W_0=O(\ell^2)$ give a $C^1$ field across the accumulation set. Only the two plateaus see any $x$ dependence. The walls are now

$$Y=1+f_n(X),\qquad Y=2+g_n(X-t/n).$$

Both the walls and the field return at $2\pi$; individual particles need not.

**What a coarse read misses.** The inner layer of radius $e$ has volume asymptotic to

$$\sum_{n\ge1}2^{n-1}\min(2e,\ell).$$

Indeed vertical distance to each graph bounds the true distance above and, divided by $\sqrt{1+\|f_n'\|_\infty^2}$ or its upper analogue, below. Width divided by $\ell$ tends uniformly to one. These bounds sandwich the layer in each fine gap at every $x$ to relative error tending to zero, including at saturation. Coarse levels cost $O(e)$; splitting the sum at $\ell=2e$ gives order $e^{1-\log_3 2}$ with the flat log-periodic modulation, not constant content. Thus the inner dimension is $2+\log_3 2$. Each fixed Cantor prefix receives its fair share of every finer generation. Shrinking the prefix intervals and using the uniform bounds in $x$ gives the weak limit of normalized layers: uniform in $x,z$, fair Cantor probability in $y$.

## What shortest distance adds

Translate the scaled walls to $f,1+g$ with the time shift included. Write $\sigma=s-2$, $\delta=\|f\|_{C^2}+\|g\|_{C^2}$ and use angle brackets for period averages. Let $F_n$ be the integral of scaled distance to power $\sigma-1$ per unit horizontal length. Each component sees its own boundary: a path out must cross it first.

At a fixed horizontal coordinate $X$, the inward front at distance $r$ from the bottom has foot $q$ given by

$$X=q-r f'(q)/\sqrt{1+f'(q)^2}.$$

For small $\delta$ and $0\le r\le3/4$ the map has derivative $1+O(r\delta)>0$, so there is just one foot on the periodic lift. By then the two fronts have met everywhere. Substituting $q-X=r f'(X)+O(r\delta^2)$ in $f(q)+r/\sqrt{1+f'(q)^2}$ gives $f(X)+r+r f'(X)^2/2+O(r\delta^3)$. Reflect the upper wall. The area still farther than $r$ per unit length is therefore

$$\langle(A-Br)_+\rangle+O(r\delta^3),\qquad A=1+g-f,\quad B=2+(f'^2+g'^2)/2.$$

Taking the positive part preserves the error even where the fronts first touch. Integrate the **difference** of the two tails by parts against $(\sigma-1)r^{\sigma-2}$: the extra $r$ makes the error holomorphic and $O_K(\delta^3)$ on compact subsets of $\Re\sigma>0$. The comparison moment is $\langle B^{1-\sigma} A^\sigma\rangle/\sigma$. Expanding it gives

$$
F_n=\frac{2^{1-\sigma}}{\sigma}\left[1+\frac{\sigma(\sigma-1)}2\langle(g-f)^2\rangle
+\frac{1-\sigma}4\langle f'^2+g'^2\rangle\right]+O_K(\delta^3).
$$

Equal ripples $f=g$ leave vertical thickness exactly one but still change the distance moment through the slope term.

For a local check, parallel walls $y=mx$ and $y=mx+1$ give perpendicular distances equal to vertical distances divided by $\sqrt{1+m^2}$. Per unit projected horizontal length the normalized moment is the flat value times $(1+m^2)^{(1-\sigma)/2}$. At $m=3/4$, $\sigma=2$ the moment is $1/5$ rather than the vertical result $1/4$; at $\sigma=1$ both give $1$.

## How to put the exchange in the walls

Choose $c=0.77i$, $b=0.01$, $\rho=0.9$ and set

$$Q_t(w)=(1-cw)^2-b^2 e^{it}w^2,\qquad 1/Q_t(w)=\sum_{n\ge0}h_n(t)w^n.$$

The reciprocal roots $\lambda_\pm=c\pm b e^{it/2}$ exchange after one turn. We need real walls producing this series without an uncontrolled second series from their slopes.

Write $2\Re h_n=c_0+\sum_{j\ge1}(a_j\cos jt+b_j\sin jt)$ and $d_j=\sqrt{a_j^2+b_j^2}$. For each nonzero mode use the following terms in the lower and initial upper profiles respectively:

$$\sqrt{d_j}\cos(njX),\qquad
\frac{-a_j\cos(njX)+b_j\sin(njX)}{\sqrt{d_j}}.$$

The shift by $t/n$ turns $-2\langle fg\rangle$ into the desired nonconstant part. Before that cross term, the mean squares sum to $A_n=\sum d_j$ and the derivative squares to $B_n=\sum(nj)^2d_j$. Add two lower-only cosines at $L=3n^2$, $H=4n^2$ with amplitudes $\sqrt{2x},\sqrt{2y}$, solving

$$x+y=\rho^{2n}+c_0-A_n,\qquad L^2x+H^2y=12.5n^4\rho^{2n}-B_n.$$

The time degree is at most $n$ by the reciprocal recurrence. Multiplying the two geometric series bounds $|h_n|\le(n+1)0.79^n$. Thus $|c_0|+A_n+B_n/n^4=o(\rho^{2n})$. The ratio of the second right side to the first, divided by $n^4$, tends to $12.5$, strictly between 9 and 16. Both energies are positive eventually. Each amplitude is $O(\rho^n)$, so $\delta=O(n^5\rho^n)$. Flatten finitely many initial levels to meet the size and slope conditions. On the tail the two moments are exactly

$$\langle(g-f)^2\rangle=\rho^{2n}+2\Re h_n(t),\qquad
\langle f'^2+g'^2\rangle=12.5n^4\rho^{2n}.$$

The same construction works for $Q_t=\prod_{j=1}^k(1-\lambda_j w)$ with roots $\lambda_j$ in $|\lambda-0.77i|<0.02$ and coefficients of trigonometric degree $M$. Replace $n+1$ by $\binom{n+k-1}{k-1}$, time degree by $Mn$, and the two frequency multipliers by $M+2,M+3$, using the midpoint of their squares for the slope target.

## Which poles survive summation?

Put $w=2\cdot3^{-\sigma}$, $v=\rho^2w$. Multiplicity times $\ell^\sigma$ gives $Z_t=3^{-\sigma}\sum_{n\ge1} w^n F_n/2$ initially for $\Re s>2+\log_3 2$. Remove the factor $3^{-\sigma}2^{-\sigma}/\sigma$. Up to holomorphic terms the result is

$$
\frac{w}{1-w}+\frac{\sigma(\sigma-1)}2\left[\frac{v}{1-v}+\frac1{Q_t(w)}+\frac1{\overline{Q_t(\bar w)}}\right]
+\frac{1-\sigma}{4}\,12.5(v\partial_v)^4\frac{v}{1-v}.
$$

Indeed, missing coefficients change only a polynomial in $w$ with holomorphic multipliers. The errors sum locally normally by $\sum n^{15}(|w|\rho^3)^n$ for $|w|\rho^3<1$, $\Re\sigma>0$. Now

$$0.729=\rho^3<0.75<|\lambda_\pm|<0.79<\rho^2=0.81<1.$$

So $s_\pm=2+\operatorname{Log}(2\lambda_\pm)/\log 3$ lie inside the continuation region, away from both static families. In $0<\Im s<\pi/\log 3$ the conjugate term has no poles. Neither the prefactor, $\sigma(\sigma-1)$ nor $dw/ds$ vanishes there. Hence the poles are genuine, with their orders intact. The principal log is injective on the upper half-plane, so the labels exchange. Replacing $e^{it}$ by $1+e^{it}$ keeps the same strict margins but gives a **double pole** at $t=\pi$, where simple labels cease to be defined. Flat strips have only the flat term; truncating to finitely many strips gives no such poles at all. A finite calculation cannot establish this continuation.

**What to carry.** For this simple exchange keep the last labeled pole and its time in the same frame. How far could it move before the next reading? Its speed is at most $b/(2\cdot0.76\log3)$ by differentiating the log. The separation is at least $2b/(0.78\log3)$: along the chord between the poles, the inverse map $s\mapsto 3^{s-2}/2$ has derivative of modulus at most $0.78\log3$. If twice the possible motion is below that separation, the nearer pole is the continuation by the triangle inequality. The replay’s step $2\pi/16$ passes. With uncertain positions add both read errors to the motion bound before doubling. Without clearance, subdivide or leave the label unresolved. After a whole turn, nearest alone picks the wrong label with **zero** apparent motion.

## Which assumptions can change?

**Changing the generators.** Fixed dimension, retained length and entropy are weaker than fixed ratios. Expand $(1-6x)(1+x+2x^2)^2(1+x)^3=1-\sum_{j=1}^8 n_j x^j$ with positive multiplicities $n_j$. Use $n_j$ copies of ratio $r_j=p_j^2$, $p_j=6^{-j}$ and gaps of equal length between successive images. The denominator $1-\sum n_j p_j^{2s}$ has a double root at $s_*=-\operatorname{Log}(x_*)/\log36$, $x_*=(-1-i\sqrt7)/4$. The gap numerator is a nonzero multiple of a single exponential.

Near this seed, hold $\sum n_j p_j=1$, $\sum n_j p_j^2$ and $-\sum n_jp_j\log p_j$ fixed. Prescribe $p_8=(6^8+1/L)^{-1}$ for sufficiently large integer $L$. The two complex coefficients of the local monic quadratic from Weierstrass preparation are free: at a double zero their differentials are an invertible triangular combination of the denominator and its $s$-derivative variations. After column scaling by multiplicities and row operations the seven rows for $j=1,\ldots,7$ are $1,j,6^{-j}$ and $j^l(6x_*)^j$ and their conjugates for $l=0,1$. A null vector gives a polynomial of degree at most seven vanishing at zero, twice at one, at $1/6$, and twice at each of $6x_*,6\bar x_*$. Thus the real implicit function theorem allows a sufficiently small loop with roots $s_*\pm b' e^{it/2}$.

The perturbed systems are nonlattice: if $p_j=t^{m_j}$ for positive integers $m_j$, normalization makes $1/t$ an algebraic integer. Then $(1/t)^{m_8}=6^8+1/L$ would be a rational algebraic integer but not an integer. Among these systems the [nonlattice Minkowski content](https://doi.org/10.1016/j.aim.2012.04.023) is fixed: for $D=1/2$ it is $2^{1-D}\sum g_j^D/[D(1-D)\sum_i r_i^D\log(1/r_i)]$, counting each branch separately. The gaps and denominator here are fixed by the constraints. Different address probabilities are nevertheless mutually singular by limiting letter frequencies.

To move the addresses materially one can prescribe a **forced** planar flow. For branches $x\mapsto b_i+r_i x$ use the stream function $y[\dot b_i+(\dot r_i/r_i)(x-b_i)]$ near each child with velocity $(\partial_y,-\partial_x)$ applied to it. Cut off inside disjoint buffers; nest translated copies with velocity scaled by parent length. Buffers fit by strict separation, using a slightly enlarged parent rectangle. On the axis the parent contributions telescope to the desired address velocities. Level speeds decay geometrically, gradients are bounded per level, giving a log-Lipschitz sum. In material acceleration the parent translation cancels the moving origin of each copy; the remaining scale rates and accumulated gradients cost at most a factor linear in depth, still summable. Taking this acceleration as body force permits constant pressure. A bi-Lipschitz map could not track these addresses: on $i^n$ the length ratio is $(r_i(t)/r_i(0))^n$.

**Smoother shear.** Instead take $U=y$ on $[0,1]$ extended smoothly to a circle of length two, amplitude $\exp(-1/\ell)$ in $W_0$, and frequencies $j,3n,4n$ with slope target $12.5n^2\rho^{2n}$. Exponential flatness beats every derivative cost. After removing the common lower translation the wall abscissas are $\xi+t f(\xi)$ and $\xi+t+t g(\xi)$. On compact time intervals the fine walls remain graphs; their heights differ from simple translates in $C^1$ by $O_t(\delta^2)$ and their means remain exact since $\int f f'=\int g g'=0$. This changes the quadratic moments only by $O_t(\delta^3)$. The static derivative order becomes two and the volume normalization changes, but the same moving cluster repeats. Finite coarse walls stay smooth even if no longer graphs. No return of the whole smooth field follows.

## Replay

`cargo test --locked --offline --features experimental --example harmonic_read material_poles`

The [finite checks](../../../examples/harmonic_read/material_poles.rs) follow the closest pole through one circuit and compare the reciprocal recurrence with the odd binomial expansion of $[(c+b e^{it/2})^{n+1}-(c-b e^{it/2})^{n+1}]/(2b e^{it/2})$. They rotate the actual wall coefficients and sum their squares independently. These chosen levels test Fourier algebra, not the cutoff for small curvature.

For a separate distance check take $f=e\cos 2X$, $g=e(0.65\cos(2X-0.46)+0.31\sin 3X+0.28\cos 4X)$ and $\sigma=0.393102+1.417980i$. Solve both normal feet and their first meeting at each $X$. Integrate the closing speed against $r^{\sigma-1}$ up to that meeting. At fixed $X$ the vertical speed of each front is the reciprocal of the vertical component of its unit normal, in magnitude. Subtract the actual initial sum $\sqrt{1+f'^2}+\sqrt{1+g'^2}$ and integrate it exactly. The remaining speed is $O(r)$; subtracting the flat value 2 instead leaves an endpoint singularity in the integrand.

For $e$ halving from $0.04$ to $0.005$, the corrected error is below a tenth of either the flat or the vertical-only error. Doubling the horizontal and radial resolutions changes the result by less than one percent of the corrected error. This tests the metric correction, not recovery of a pole from a finite movie.
