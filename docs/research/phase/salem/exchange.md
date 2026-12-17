# A phase survives; does it move bulk?

Yes as a **port address**, no as an expanding mode of a closed positive linear transfer. Those are different uses of the same algebraic number. Try `cargo run --release --example salem_exchange -- 16`; change the number of ports from 1 to 256. The [integer map](../../../../examples/salem_exchange/algebra.rs) and the [two-neighbor exchange](../../../../examples/salem_exchange.rs) have separate checks and separate conservation laws.

## What is exact

For a monic polynomial $F(X)=X^d+\sum_{j<d}a_j X^j$ with $a_0=\pm1$, store a signed integer vector as the coefficients of $v(X)$ modulo $F$. Multiply by $X$: the last coefficient $h$ moves to $-a_0h$ at coordinate zero, and each other coordinate becomes $v_{j-1}-a_j h$. From the first output recover $h$, then undo each shift. The determinant is $(-1)^d a_0$, equal to **+1** for both polynomials below. This proves an integer bijection and preservation of volume in coefficient space. The example takes every basis vector 128 steps forward and 128 back using checked `i128` arithmetic. Unbounded iteration would require larger integers; no floating inverse was used.

The plastic polynomial is $P=X^3-X-1$, with growing root $\rho$. Its conjugates have modulus $\rho^{-1/2}$. Lehmer's polynomial is

$$L=X^{10}+X^9-X^7-X^6-X^5-X^4-X^3+X+1.$$

Its real root $\lambda=1.176280818\ldots$ is the **smallest known** Salem number, not a proven minimum. See [Smyth, *Seventy years of Salem numbers*](https://arxiv.org/html/1408.0195v3) for the classical irreducible example and construction. Put $y=X+X^{-1}$. Then $X^{-5}L=y^5+y^4-5y^3-5y^2+4y+3$. Substitution brackets five sign changes: $(-2,-3/2),(-3/2,-1),(-1,-1/2),(0,1),(2,5/2)$. Degree five leaves no further roots. The first four give pairs $e^{\pm i\theta_j}$ with $\theta_j=\arccos(y_j/2)$; the last gives $\lambda$ and $1/\lambda$. A nonzero component in one of those four complex coordinates rotates without damping. Its projection on one real axis can still pass very close to zero.

## What the integer trace sees

The trace $T_n=\sum_\alpha\alpha^n$ sums all conjugates and is integral by Newton's identities. The program computes it by applying the trace to the exact coefficients of $X^n\bmod F$. The part outside the leading direction has the following **real** values (not generally integers):

$$T_n-\rho^n=2\rho^{-n/2}\cos(n\arg\beta),\qquad T_n-\lambda^n=\lambda^{-n}+2\sum_{j=1}^4\cos(n\theta_j),$$

where $\beta$ is one nonreal plastic conjugate. For the vector representing $1$, each conjugate starts at 1; these amplitudes are not a claim about every initial vector or every sensor. At 128 steps the plastic trace is **4,283,494,371,512,410** and its correction is about $-1.62\times10^{-8}$; the Lehmer trace is **1,060,254,001** and its correction is about $+3.138$. The executable evaluates the corrections from the bounded conjugates, not by subtracting two nearly equal large binary64 values. It also prints distance to the nearest integer and the nearest nonnegative power to each trace. Those are different distances: the integer trace need not be the nearest integer to a Salem power. Angles, roots and displayed distances are numerical; the modulus-one result is algebraic. No randomness, spacing bound or lack of cancellations follows from it.

## A family approaching plastic

Write $P^*(X)=X^3P(1/X)=1-X^2-X^3$. For $m\ge2$, $F_m=X^mP+P^*$ has a real root $s_m$ strictly between $\rho$ and 2 by its signs there. On $|X|=1$, $|P^*|=|P|\ne0$. For $0\le t<1$, Rouché's theorem gives $X^mP+tP^*$ exactly one root outside the circle. Continuity of roots therefore allows at most one strictly outside at $t=1$. Reciprocity forces its inverse inside; all remaining roots are on the circle. The irreducible factor containing $s_m$ has unit constant term up to sign, so must contain $s_m^{-1}$ as well. It is not quadratic: $2<s_m+s_m^{-1}<5/2$ is not an integer. Thus $s_m$ is Salem; the **whole polynomial** need not be irreducible. At $s_m$, $F_{m+1}(s_m)>0$, so the roots decrease. For any fixed $x>\rho$, eventually $x^mP(x)$ dominates $P^*(x)$; hence $s_m\downarrow\rho$. The measured excesses for $m=2,16,64$ were $0.39737$, $0.00743$, and $1.10\times10^{-8}$. The integer $m$ chooses a different polynomial, not a continuously adjustable physical time step.

The [Salem ladders](ladders.md) give the lower plastic construction, its Lehmer rung, and common factors with the golden ladders.

## Do two points meet at the stereographic pole?

Not in any finite number of ticks. Start two labelled points at $z=+1,-1$ in the complex plane. Take the planar spin and dilation from the [shared quartic](ladders.md#a-shared-quartic-that-spins-and-scales-a-point): $z\mapsto s e^{i\theta}z$, with $s\approx1.722084$ and $\theta\approx130.646319^\circ$. This couples a scale and a turn in one **chosen point map**; it is not the full four-coordinate Salem recurrence. The recurrence does act this way on the null rays of its own invariant form, in a chart with its two fixed rays at $0$ and $\infty$, up to the sign of the turn: see [the Lorentz screw](ladders.md#which-lorentz-screw-does-the-integer-rule-itself-carry). At tick $n$ the labels are opposite points at radius $r=s^n$. They separate by $2r$. A return to the starting state would require $r=1$ again.

| Where the same forward orbit is drawn | What its closure adds | What happens to the two labels at the same tick |
|---|---|---|
| Ordinary plane | Nothing: the orbit leaves every bounded set | Distance grows without bound. |
| Stereographic sphere | One north pole | The points approach one another on the sphere; neither reaches the pole. |
| Closed disk, using $z/(1+\lvert z\rvert)$ | The whole boundary circle of approach directions | Opposite bearings remain distinct; disk distance tends to 2. |
| Real projective plane, using $[x:y:1]$ | The whole line at infinity $[u:v:0]$ | Finite points remain distinct; opposite directions name the same point at infinity. Reading **only** $[x:y]$ ties the two labels immediately. |

For the disk and projective rows, $e^{i\theta}$ is a conjugate of $s>1$. If it were a root of unity, its irreducible polynomial would divide $X^k-1$ for some $k$, forcing $s^k=1$. Thus the bearings are dense on the circle. A boundary point belongs to the closure when a subsequence approaches it; this does **not** mean the moving point ever visits it.

The inverse stereographic coordinates on the unit sphere are $(2x,2y,r^2-1)/(1+r^2)$. Opposite planar points at equal radius have the same height, so their spherical chord is exactly $4/(r+1/r)$. A meter that calls chords below **0.01** close first does so at tick **12**: the threshold is $r+1/r>400$. For an integer-power check, $1.7220<s<1.7221$ gives $(1.7221)^{11}<399$ and $(1.7220)^{12}>400$. This tolerance is in units of sphere radius, not physical distance. Outside the equator the program uses $1/r$ so it can read the bearing even when binary64 rounds the height to one. In reverse time these seeds approach the south pole, not the north. As a true-return control, a quarter-turn at unit scale brings the point itself back after four ticks.

Replay the three distances: `cargo run --locked --offline --example salem_exchange -- --closure`. The ordinary numeric argument still runs the neighbor experiment below.

## Can a prescribed rotation keep reciprocal stretch bounded?

Use two **positive** readings \(x,y\) and move their log deviations \(u=(\log x,\log y)\). Reuse the [shared Salem quartic](ladders.md#a-shared-quartic-that-spins-and-scales-a-point) to choose the expanding gain \(g>1\) and positive turn \(\theta\). Write \(a=g+g^{-1}\), \(b=2\cos\theta\); the quartic gives \(a+b=1\) and \(ab=-3\). Define the new coupling \(M=R_\theta\operatorname{diag}(g,g^{-1})\). This stretches the two log coordinates reciprocally **before** rotating them, rather than uniformly dilating a point.

$$\det M=1,\qquad \operatorname{tr}M=a\cos\theta=ab/2=-3/2.$$

Let \(M=\left(\begin{smallmatrix}A&B\\ C&D\end{smallmatrix}\right)\). The signed area of \(u\) and \(Mu\) gives the invariant quadratic form
$$q(u)=\det[u,Mu]=u^\mathsf{T}\begin{pmatrix}C&(D-A)/2\\(D-A)/2&-B\end{pmatrix}u.$$
The area is unchanged by applying \(M\) to both columns. Here \(C=g\sin\theta>0\) and the form has determinant \(1-(\operatorname{tr}M)^2/4=7/16>0\). Every nonzero trajectory stays on an ellipse. In the corresponding metric this is a neutral turn with cosine \(-3/4\), not the original \(\cos\theta\). The same form measures the difference between two log states, so a disturbance persists as faithfully as a signal. There is no attraction to unity or implication for the native Newton pumps.

**Switching control.** Write \(M(h)=R_\theta\operatorname{diag}(h,h^{-1})\). The two-step trace for \(M(h)M(g)\) is
$$\cos^2\theta\,(hg+(hg)^{-1})-\sin^2\theta\,(h/g+g/h).$$
A reciprocal switch \(h=g^{-1}\) gives \(5/4-a\), still in \((-2,2)\). The unequal reversed stretch \(h=g^{-2}\) instead gives \(-3/2-a/4<-2\), using \(a^2=a+3\). That product has one expanding and one contracting negative multiplier. The second step alone is already hyperbolic: its trace is \(-3(a+1)/(2a)<-2\). This is a counterexample to stability under arbitrary gain changes, not evidence that switching two individually elliptic steps produces the growth.

Replay `cargo test --locked --offline --features experimental --example pump_entry salem_rotation_stretch`: one million steps each from three starts, checking the form throughout, and a growing switched trajectory checked against its exact-trace multiplier.

## The actual neighbor experiment

Use the conjugate from the first bracket. Store its angle divided by one turn on a `u64` grid. [`turn::rank`](../../../../src/turn.rs) maps the wrapped multiple at each tick to one of the ports. Each port holds one nonnegative integer on each neighbor; a contact swaps those two items only. The physical multiset is invariant under **each swap**, regardless of who selected the port. Reversing the contact sequence restores the starting neighbors; the two sides need the same step, port order and tick history. Replay the stored word, not an independently rounded angle. This finite approximation is periodic and is not the irrational rotation itself.

With 16 ports the phase-driven rule touched **10** distinct ports in the first 16 contacts and took **38** contacts to reach all 16. A cyclic schedule of identical single-port swaps needed exactly **16**, the minimum. Both conserved bulk 496 and exactly reversed 256 contacts. The phase schedule additionally requires a stored step and a grid projection. Its possible use is coupling contacts to an already measured phase, **not** improving guaranteed coverage. One port removes even the scheduling difference. Neither contact order reveals a neighbor's unseen contents without an observation.

Finally, a supposedly direct bulk interpretation fails on the very first step: the last Lehmer basis vector has sum one and maps to a signed vector with sum two, including negative entries. More generally, for a nonnegative linear transfer $A$ conserving $c^Tx$ for every input with positive weights $c$, the matrix $\operatorname{diag}(c)A\operatorname{diag}(c)^{-1}$ is column-stochastic. Its induced 1-norm is one; it and $A$ have no eigenvalue of modulus greater than one. Thus a Salem eigenvalue cannot drive expansion of closed positive bulk **in that model**. Preserved phase-space volume, preserved physical inventory, and preserved information are distinct guarantees. No Salem-specific kernel operation is needed.

## One clock for a whole budget

**What moves?** Reading an arc moves nothing. An offer makes its share an entitlement; a grant records service. Moving an item between neighbors requires a [contact and swap](#the-actual-neighbor-experiment).

Partition the material circle once. Each label's width in turns is its baseline $f$. Advance all labels by a common phase $\phi$, then measure widths in a **fixed frame** after mapping each endpoint by
$$ B_a(z)=\frac{z+a}{1+az},\qquad |z|=1,\quad -1<a<1. $$
The lab tick $H=B_aR_\theta B_{-a}$ undoes the warp, rotates and reapplies it. Since $B_{-a}=B_a^{-1}$, reversing retraces the arcs but does not recall grants. With no warp widths stay fixed. With known warp, width and signed step, [two readings](#what-can-two-consecutive-shares-tell-us) can distinguish reflected midpoints.

For the [shared quartic](ladders.md#a-shared-quartic-that-spins-and-scales-a-point) choose $a=(s-1)/(s+1)$ from its positive stretch $s$ and $\theta$ from its unit conjugate. Neither the polynomial nor Newton's laws prescribe this coupling or meter. Try widths $1/2,1/3,1/6$. Any gain exactly matches the others' combined loss: the arcs still tile the circle in order, without clipping or renormalization.

**How cold can a label get?** The angle lift $L(t)=t-2\arg(1+ae^{it})$ has derivative $(1-a^2)/(1+2a\cos t+a^2)$ in $[1/K,K]$, where $K=(1+|a|)/(1-|a|)$ (here $K=s$). The floor $f/K$ holds at every tick since $H^n=B_a R_{n\theta}B_{-a}$. For $0<f<1$ the **sharp** range over phases is
$$ \frac{2}{\pi}\arctan\!\left(K^{-1}\tan\frac{\pi f}{2}\right)
\ \leq\ \text{share}\ \leq\
\frac{2}{\pi}\arctan\!\left(K\tan\frac{\pi f}{2}\right). $$
For $a>0$ the angular density is even and increases from $0$ to $\pi$ in angle. Sliding an arc changes its width by the difference of densities at its endpoints, so extrema occur when its midpoint is on one of these two axes. There $\tan(L(t)/2)=\tan(t/2)/K$ gives the two displayed values (swap axes for $a<0$). A full-circle label keeps the entire budget.

**What survives over time?** With $D(t)=L(t)-t$ periodic, the share $f+[D(t+2\pi f)-D(t)]/(2\pi)$ averages to $f$ under uniform phase by translation. The quartic turn is irrational (its conjugate $s>1$ rules out roots of unity), hence equidistributed. Each label averages **exactly its baseline** and approaches both bounds. A reversible quarter-turn visits only four phases. Arbitrary steps at fixed warp keep the floor; selective pauses can change the mean.

Replay `cargo run --locked --offline --features experimental --example salem_exchange -- --shares`. The [Rust primitive](../../../../src/experimental/arc.rs) reads an oriented arc without subtracting nearly equal endpoint angles; the [GA card](../../../atlas/harm.md#harmsalem--a-number-that-stretches-and-turns-at-once) gives the half-angle construction. Real positivity is not a guarantee of representable binary64 distinctions, a minimum *integer* grant, timely work, or useful priorities. This experiment specifies shares, not a demand model.

**Other clocks, same budget.** Supergolden and supersilver use $T_p(x,y,z)=(y,z,x+pz)$, $p=1,2$, with inverse $(z-py,x,y)$; the [coefficient frame](../../../math/frames.md#replace-the-two-factors-a-nine-coefficient-mirror-frame) changes basis. Write $r>1,\beta,\bar\beta$ for the roots of $X^3-pX^2-1$. Then $1/r$ solves $X^3+pX-1=0$, $|\beta|^2=1/r$ and $\beta+\bar\beta=p-r=-1/r^2$. The forward mode damps by $1/\sqrt r$ at $\cos\theta=-1/(2r^{3/2})$; its inverse grows by $\sqrt r$ at $-\theta$. Unlike Salem we **normalize** to $\omega=\beta/|\beta|$. Irreducibility gives an automorphism taking $\beta$ to $r$ and $\bar\beta$ to a nonreal root. Thus $\eta=\omega^2=\beta/\bar\beta$ has a conjugate of modulus $R=r^{3/2}>1$, excluding periodicity. Reversing retraces the shares; both directions keep the floor and mean.

### What can two consecutive shares tell us?

A single share can hide which way its value will move. At warp $a=1/2$, label width $f=1/2$, place the midpoint at either $+1/4$ or $-1/4$ turn. Both labels occupy **half the measured circle** now. Advance both clocks by the same signed eighth-turn: one share rises and the other falls. The ambiguity is the **side of the initial midpoint**, not the sign of the imposed clock step.

Let $t$ be the initial material **midpoint angle** in radians, and $r$ the measured fraction in turns. In the [half-angle chart](../../../atlas/harm.md#harmsalem--a-number-that-stretches-and-turns-at-once), stretch the unit endpoint vectors at angles $t/2\pm\pi f/2$ by $\operatorname{diag}(1+a,1-a)$. Their oriented area and dot product are respectively
$$ W=(1-a^2)\sin(\pi f),\qquad D=(1+a^2)\cos(\pi f)+2a\cos t. $$
Then $r=\operatorname{atan2}(W,D)/\pi$. For $0<f<1$, $W>0$, so this is strictly monotone in $\cos t$ whenever $0<|a|<1$, even for arcs wider than half the circle. Keep the quadrant: $D$ can be negative. A calibrated reading recovers
$$ c_0=\cos t=\frac{W\cot(\pi r)-(1+a^2)\cos(\pi f)}{2a}. $$
Read again after a **known signed** step $\theta$, giving $c_1=\cos(t+\theta)$. When $\sin\theta\ne0$, recover $\sin t=(c_0\cos\theta-c_1)/\sin\theta$ and hence the bearing modulo one turn. Predict the third share **before** reading it: use $c_2=2\cos\theta\,c_1-c_0$ in $D$. In the eighth-turn example the third shares are $1-\arctan(3/4)/\pi$ and $\arctan(3/4)/\pi$. If only the *magnitude* of the step is known, reflecting both $t$ and $\theta$ preserves the entire share sequence; prediction survives, absolute handedness does not.

A frozen clock has $c_1=c_0$; a half-turn has $c_1=-c_0$. Neither separates the reflected bearings, though future shares are constant or alternate. With $a=0$ or $f=1$ the share never depends on phase. Near these limits, or for a tiny $|\sin\theta|$, inverting an uncertain share as if it were exact can invent a direction. Instead pull each measurement interval back to its two reflected midpoint intervals. Shift the second pair **back** one step and intersect with the first on the circle. If both sides remain possible, report no direction; an empty intersection means the readings do not fit the calibration. A surviving interval is a range, not an exact phase. The [bounded replay](../../../../examples/salem_exchange/share_readout.rs) uses binary64 with interior bins and margin for rounding, not a certified interval library. `--shares` predicts from the two bins without access to the hidden midpoint, then compares the next actual reading. This is an angular-width measurement, not the algebraic [reciprocal-trace echo](ladders.md#when-does-a-repeated-reading-mean-a-return).

[`arc::midpoint_interval`](../../../../src/experimental/arc.rs) takes only the calibration and the two measured bins. It reports the initial midpoint in signed turns, declining if the surviving interval touches zero or the half-turn seam. For example, the replay gives an interior share a margin of $10^{-12}$ on either side; that is a measurement assumption for this example, not a universal error bound.

### How far from baseline can an arc get before the mean settles?

**Less than 0.26 of one unit, over any number of ticks**, for the shared quartic and its matched warp. This is a bound on *total* excess or shortfall, not a per-tick tolerance. The assumptions matter: offer one divisible unit each tick, keep the material arc and warp fixed, and rotate by the same exact unit conjugate (or its inverse). A phase chosen after seeing demand, unequal offers, and indefinite binary64 replay do not inherit this result.

Let $f$ be the baseline fraction and $t$ the starting angle. Above, the one-tick excess is $[D(t+2\pi f)-D(t)]/(2\pi)$, with $D(t)=-2\operatorname{Im}\log(1+a e^{it})$. In its absolutely convergent sine series, harmonic $k$ has amplitude $2|a|^k/k$. Differencing the two endpoints contributes $2|\sin(\pi kf)|$. Summing harmonic $k$ for $N$ ticks multiplies it by a geometric sum of magnitude $|1-\omega^{kN}|/|1-\omega^k|\le 2/|1-\omega^k|$, where $\omega=e^{i\theta}$. Dividing by $2\pi$ gives the following bound for every $t,f,N$, including any contiguous block started later:

$$ |\mathrm{total}-Nf|\le \frac4\pi\sum_{k\ge1}\frac{|a|^k}{k\,|1-\omega^k|}. $$

**When is the ceiling finite?** For a fixed algebraic unit-circle
$\omega$ that is not a root of unity, **every** $|a|<1$ works.
[Bilu, Proposition 2.7, (2.9)](https://arxiv.org/abs/2501.16290v2)
gives an alternative, not unconditional separation. For nonzero
$\alpha,\lambda$ in a number field at a fixed place $v$ and integer
$k\ge2$, either $\alpha\lambda^k=1$ or
$|\alpha\lambda^k-1|_v\ge k^{-C(h(\alpha)+1)}$. Here take the complex
absolute value, $\lambda=\omega$, $\alpha=1$ of height zero. The
equality case is excluded by nonperiodicity; check $k=1$ directly.
The resulting majorant $\sum |a|^k k^{C-1}$ converges by the ratio
test. The exponent is effective but this argument supplies no useful
rounding tolerance. For a root of unity, use one lap below instead.

For any irrational turn let $L_\omega=\liminf_k |1-\omega^k|^{1/k}$. For $|a|<L_\omega$ the series converges by the root test. For $|a|>L_\omega$ no bound uniform in $t,f,N$ exists. Choose $kf=1/2$ and, by density, $N$ with $|1-\omega^{kN}|\ge1$. The $k$th complex Fourier coefficient in $t$ has magnitude half the block's harmonic amplitude, hence at least $|a|^k/(\pi k|1-\omega^k|)$. This grows without bound along a subsequence, yet cannot exceed the maximum absolute error. The test does not decide equality.

Even a fixed half-circle can fail. Take $\theta/(2\pi)=\sum_{j\ge1}1/q_j$ with $q_1=3,\ q_{j+1}=q_j^{q_j}$. For $k=q_j$ the distance of $k\theta/(2\pi)$ to an integer lies strictly between zero and $2k^{1-k}$ by divisibility and the tail sum. Thus the turn is irrational, $L_\omega=0$, and these odd $k$ still give $|\sin(\pi k/2)|=1$. Every nonzero warp has unbounded block error despite the correct mean.

**Why the algebraic family matters.** Take a Salem number $s$ of degree $2d$, with two real conjugates $s,1/s$ and $d-1$ unit pairs. The product of $1-\alpha^k$ over its conjugates $\alpha$ is a nonzero integer: it is the algebraic norm of $1-s^k$. No conjugate is a root of unity. The two real factors have absolute product $(s^{k/2}-s^{-k/2})^2$; the selected unit pair contributes $|1-\omega^k|^2$, and each of the other $d-2$ pairs contributes at most four. Consequently
$$ \frac1{|1-\omega^k|}\le 2^{d-2}(s^{k/2}-s^{-k/2}). $$
Summing the two log series gives the ceiling
$$ B=2^{d-2}\frac4\pi\log\frac{1-|a|/\sqrt{s}}{1-|a|\sqrt{s}},\qquad |a|\sqrt{s}<1. $$
This stronger restriction on the warp buys a numerical bound.

| Clock and warp | What the bound covers | Ceiling |
|---|---|---:|
| Shared quartic, $s=1.722084\ldots$, $a=(s-1)/(s+1)$ | Either direction on its unit plane | $B\approx0.2572573<0.26$ |
| Lehmer $E_{10}$, $s=1.176281\ldots$, its own matched warp | Either direction on **each** of four unit planes | $B\approx0.1459682<0.15$ |
| Same Lehmer clocks, but keep the **quartic's** warp | Same four planes at the original share distortion | $B\approx0.59862<0.61$ |

The second row changes the warp too. For rational upper bounds take $(A,H)\ge(|a|,\sqrt{s})$ coordinatewise: $(0.266,1.313)$, $(0.082,1.085)$, $(0.266,1.085)$ in order. Polynomial signs and uniqueness bracket the expanding roots in $(1.7220,1.7221)$ and $(1.1762,1.1763)$. Each log term increases in both parameters. Sum $[(AH)^k-(A/H)^k]/k$ for $k=1,\dots,8$, add $(AH)^9/[9(1-AH)]$ for the tail and multiply by $4\cdot2^{d-2}/3.14$ since $\pi>3.14$. This gives bounds below $0.259$, $0.149$ and $0.605$, not optima.

**The two super clocks: an integer norm without a Salem pair.** For the roots $x_i=r,\beta,\bar\beta$ above, $r\beta\bar\beta=1$. Clearing denominators for $k\ge1$ gives

$$ \prod_{i\ne j}\Bigl(1-(x_i/x_j)^k\Bigr)=\prod_{i\ne j}\bigl(x_j^k-x_i^k\bigr). $$

The right side is minus the discriminant on the powered roots, an integer by symmetry and integrality. It is nonzero by the unequal radii and nonperiodicity of $\eta$. The left side is the norm of $1-\eta^k$ to the power $6/\deg\eta$: complex conjugation swaps the nonreal pair, so transitivity gives all six permutations.

The pair $\eta,\bar\eta$ contributes $|1-\eta^k|^2$; the other four ratios have moduli $R,R,1/R,1/R$. Bounding their factors by $1+R^{\pm k}$ gives $1/|1-\eta^k|\le(1+R^k)(1+R^{-k})$. Since $1-\eta^k=(1-\omega^k)(1+\omega^k)$, at most twice this bounds $1/|1-\omega^k|$. Summing the three log series gives on every block

$$ \lvert\mathrm{total}-Nf\rvert\le\frac8\pi\Bigl[L(\lvert a\rvert R)+2L(\lvert a\rvert)+L(\lvert a\rvert/R)\Bigr],\qquad L(x)=-\log(1-x),\qquad \lvert a\rvert R<1. $$

Reversal preserves $|1-\omega^k|$. In either direction $1/R$ is about $0.5636$ for supergolden and $0.3053$ for supersilver.

| Clock at the shared warp $a=1/20$ | Ceiling | Certified |
|---|---:|---:|
| Supergolden, $r=1.465571\ldots$ | $0.570585$ | $<0.572$ |
| Supersilver, $r=2.205569\ldots$ | $0.755867$ | $<0.758$ |

*Rational enclosure.* Polynomial signs give $1.4655<r<1.4656$ and $2.2055<r<2.2056$. Squaring gives $R\le1.775$ and $R\le3.28$ from above, and $R\ge1.77$ and $R\ge3.27$ from below. $L(aR)$ increases with $R$ and $L(a/R)$ decreases. Bound each $L$ by eight series terms plus the tail $x^9/[9(1-x)]$, in exact rationals rounded up to millionths. This gives $(92938,51294,28656)$ for supergolden and $(179127,51294,15409)$ for supersilver. With $\pi>3.14$ the totals are below $0.5712$ and $0.7571$. The `discrepancy` tests do this in integers.

*What the norm misses.* At $a=2/5$ the norm estimate certifies supergolden ($aR\approx0.71$) but not supersilver ($aR\approx1.31$). Both normalized bearings are algebraic and nonperiodic, so both have finite block error. At $a=1/20$ replays over 1,536 ticks reach about $0.04$. The closest returns in the first 300 ticks are $k=44$ for supergolden ($\lvert1-\omega^{44}\rvert\approx0.0036$) and $k=164$ for supersilver ($\approx0.00034$). Their harmonics carry negligible weight $a^k$; replays across one and eight such returns stay inside the ceiling. Neither argument bounds the raw mode, which damps by $1/\sqrt r$ per tick. With no warp every grant is exactly its width, and the replay confirms zero error.

**When does one rational lap repay every label?** For a reduced turn $p/h$, $h\ge1$, let $E_h$ be the total share over $h$ unit offers minus $hf$. Put $b=(-a)^h$, $A(u)=\arg(1-b e^{iu})$ (positive real part). Since $p$ permutes the $h$ roots of unity, $\prod_{j=0}^{h-1}(1+a e^{it}e^{2\pi i jp/h})=1-b e^{iht}$. Continuation from $a=0$ sums endpoint arguments without extra turns:

$$ E_h(t,f)=\frac{A(ht)-A(ht+2\pi h f)}{\pi}. $$

Equivalently subtract $\{hf\}$ from the measured share of that residual width at warp $-b$, phase $ht$. Thus $hf\in\mathbb Z$ suffices. For $a\ne0$, $A(u)=-\sum_{k\ge1} b^k\sin(ku)/k$ has nonzero first harmonic, so equality at **every** start requires $e^{2\pi i hf}=1$. Every label must lie on the $1/h$ width grid. A held clock ($h=1$) then repays only the full circle among positive widths. Zero warp repays all widths.

At **one** phase repayment can be accidental. For $a=1/2$, $h=4$, $f=1/8$, starts $-\pi/8,0,+\pi/8$ give exactly $+2\arctan(1/16)/\pi,\ 0,\ -2\arctan(1/16)/\pi$. Repeating $m$ laps pays excess $mE_h$. [Compare folded and individual grants](../../../../examples/salem_exchange/discrepancy.rs): `cargo test --locked --offline --features experimental --example salem_exchange discrepancy`.

**Two periodic controls.** For the matched quartic warp, a quarter-turn and a $1/3$ arc starting at half a turn give $\arctan[\sqrt3\,a^4/(2+a^4)]/\pi\approx0.001362$ excess per lap by the formula above. Returning to phase adds **+0.52285 units** above the due 512 in 1,536 ticks.

Conversely, $X^5-X^4-1=(X^3-X-1)(X^2-X+1)$ adds a sixth-turn clock without raising plastic's degree. All three widths $1/2,1/3,1/6$ permute the six sampled angles, so they repay **exactly every six ticks** at any start and nonsingular warp. Lehmer's degree-ten law has a genuinely quintic trace in $X+1/X$; four trace roots give the table's four turns. Use the **minimal Salem factor** in the norm bound, excluding cyclotomic factors of the [ladder rung](../../../math/ladder/star.md#balance-the-dual-pair-rotation-unity-salem).

The two Salem examples above are **not** two consecutive $E_n$ rungs. With $F=X^3-X-1$ and the *monic* reciprocal dual $R=-X^3F(1/X)$, the $E_n$ branch uses $X^{n-2}F+R=(X-1)E_n$. The shared quartic uses the opposite sign: $X^2F-R=(X+1)(X^4-X^3-X^2-X+1)$. Both reuse the dual pair; only the first recipe follows that Coxeter ladder.

**Round once or each tick?** A ceiling below $1/2$ forces the exact total rounded once to equal any integral due $Nf$. It does not control separately rounded grants or their joint feasibility. `--shares` checks every subblock of short forward and reverse runs by the span of prefix errors.

**Which whole unit was paid?** At zero warp with first share $1/4$, start at `Credit::EVEN`. Carrying credit pays the first recipient $(0,1,0,0)$ on four one-unit offers; resetting before each pays $(0,0,0,0)$ despite identical widths and conserved totals. After 1,536 offers the [reset control](../../../../examples/salem_exchange/discrepancy.rs) shows 384 versus zero.

For one unit per tick let $x_n$ be the real share, $s_n$ its represented value on the $2^{-64}$ grid, $g_n\in\{0,1\}$ the first grant, and $c_n\in[-\tfrac12,\tfrac12)$ the signed credit. The second recipient gets $1-g_n$. The [credit identity](../../../proofs/credit/grant.md#proof) $c_n=c_{n-1}+s_n-g_n$ separates any block's error into three terms:

$$ \sum_{m<k\le n}g_k-(n-m)f=\underbrace{\sum_{m<k\le n}(x_k-f)}_{\text{continuous}}+\underbrace{\sum_{m<k\le n}(s_k-x_k)}_{\text{representation}}+\underbrace{(c_m-c_n)}_{\text{credit}}. $$

The **credit term** alone guarantees less than one unit on every block (at most half on prefixes from `EVEN`). Add the continuous ceiling and absolute accumulated representation error to $|c_m-c_n|$ to bound paid error. Truncating binary64 to `Share` loses less than $2^{-64}$ per tick and is exact for binary64 shares at least $2^{-12}$; the preceding warp evaluation has no enclosure here. This accounts for two recipients, not scheduling.

The [replay](../../../../examples/salem_exchange/discrepancy.rs) checks this on the shared quartic clock (1/3 arc, 1,536 ticks) and on supergolden at warp $1/20$ in both directions:
- **Separate ledger.** Summing $\lfloor x_n2^{64}\rfloor$ apart from the primitive gives $2^{64}\sum g+(\text{bits}_N-\text{bits}_0)=\sum\lfloor x_n2^{64}\rfloor$ exactly in integers.
- **Prefix identity.** The prefix error equals continuous minus credit within $10^{-9}$.
- **Every block.** Each of the $\binom{1537}{2}$ blocks stays within the ceiling plus its own credit difference.
- **Gap.** The worst whole-grant block is $2/3$, a single tick granting one unit at share $\approx1/3$. The continuous shares stay at $0.168$, below the $0.257$ ceiling. The gap is the credit term, not the share.
- **Resume.** Storing `bits` halfway and restoring with `from_bits` reproduces every later grant and the final credit.
- **Offers conserved.** Each tick's first and second grants sum to one, so the complement's error is exactly the negation.

**Varying offers and holds.** Let $e_n=x_n-f$ be one arc's share error at a fixed turn, $S_n=\sum_{k\le n}e_k$ its prefix with $S_0=0$, and $B$ the block ceiling, so $\lvert S_n-S_m\rvert\le B$ for every $m<n$. Offering $u_n\ge0$ units at tick $n$ leaves the weighted error $W_N=\sum_{n\le N}u_ne_n$. Summation by parts gives

$$ W_N=u_NS_N-\sum_{n=1}^{N-1}(u_{n+1}-u_n)S_n,\qquad \lvert W_N\rvert\le B\Bigl(u_N+\sum_{n=1}^{N-1}\lvert u_{n+1}-u_n\rvert\Bigr). $$

The superlevel form is sharper. Write $u_n=\int_0^\infty\mathbf 1[u_n>t]\,dt$. Each set $\{n:u_n>t\}$ is a union of $r(t)$ runs, and each run is a block, so $\lvert W_N\rvert\le B\int_0^\infty r(t)\,dt$. A single nonnegative burst of height $h$, of **any** duration, has $r(t)=1$ for $t<h$ and pays at most $hB$: the multiplier is its height, not its length. More generally, an offer profile that rises and then falls pays $B\max u$.

These are the hypotheses: a fixed turn, a phase that advances every tick whether or not anything is offered, and offers whose variation is counted. Remove them and no uniform bound follows, which [the replay](../../../../examples/salem_exchange/discrepancy.rs) shows on the shared quartic clock with the $1/3$ arc ($B\approx0.2573$):
- **Phase-correlated offers.** Offer one unit exactly when the share runs above baseline and none otherwise. Offers stay in $\{0,1\}$ and every gap advances the phase, yet the debt reaches $W\approx72.13$ after 1,536 ticks and $\approx144.23$ after 3,072. That is linear growth. Its variation grows linearly too, so the bound above is not violated; it simply stops being uniform.
- **Freeze the phase; keep paying.** At held share $x$, each offer of $u$ units adds $u(x-f)$ to the continuous ledger. At $t=1/2$ turn a unit offer adds about $+0.0637$; 1,000 identical offers add about 63.7 units. The fixed-turn bound assumed an advancing phase.
- **Freeze both phase and budget.** No offer means no charge; resuming at the same phase inserts no paid tick. With the original unit offers thereafter the error sequence, and hence its block bound $B$, is unchanged.

Burst heights $1,5,40$ over windows of every tested start and length stay within $hB$. Two integer profiles (a sawtooth of period 7 and a staircase) stay within both the variation bound and the superlevel bound. Restarts, reversals and repeated holds are each a change of turn or phase outside these hypotheses. Nothing here bounds them uniformly.

### The warp at every fold at once

**Closed form.** Measure the circle in turns $u$ and write the warp as $a=\tanh\lambda$, so $K=e^{2\lambda}=(1+a)/(1-a)$. The warp moves the turn $u$ to $F_\lambda(u)$, where
$$ \tan\pi F_\lambda(u)=\frac{\tan\pi u}{K},\qquad F_\lambda(u)=\tfrac1\pi\operatorname{atan2}\!\left(e^{-\lambda}\sin\pi u,\ e^{\lambda}\cos\pi u\right). $$
Its density is
$$ F_\lambda'(u)=\frac{K}{K^2\cos^2\pi u+\sin^2\pi u}=\frac{1-a^2}{1+2a\cos2\pi u+a^2}. $$
This is the Poisson kernel at radius $a$, the same derivative as $L$ above. The warps form a one-parameter group: $F_\lambda\circ F_\mu=F_{\lambda+\mu}$, so warps compose as $(a+b)/(1+ab)$. The library names the pair: `arc::rapidity` gives $\lambda$ from $a$ and `arc::strength` gives $a$ from $\lambda$, so a warp steps evenly when its rapidity does. The group's generator is $X_1=-\tfrac1\pi\sin(2\pi u)\,\partial_u$.

In the chart $x=\tan\pi u$ the warp is the dilation $x\mapsto x/K$. That is the projective stretch $S=\operatorname{diag}(1+a,1-a)$ of the [GA card](../../../atlas/harm.md#harmsalem--a-number-that-stretches-and-turns-at-once), acting on half-angles. The warp fixes turn 0 with multiplier $1/K$ (attracting for $a>0$) and turn ½ with multiplier $K$.

**The n-fold warp.** Apply the warp to $n$ times the turn and read the result back:
$$ G_{n,\lambda}(u)=\frac{\lfloor nu\rfloor+F_\lambda(nu-\lfloor nu\rfloor)}{n}. $$
This is the warp lifted through $z\mapsto z^n$.
- For $\lambda\ne0$ it fixes exactly the $2n$ turns $j/(2n)$. Positive rapidity attracts toward $j/n$ and repels from $(j+\tfrac12)/n$; negative rapidity reverses their roles. At zero rapidity the whole circle is fixed.
- It commutes with a turn by $1/n$ and with $u\mapsto-u$.
- Its density is $F_\lambda'(nu)$ and its generator is $X_n=-\tfrac1{n\pi}\sin(2\pi nu)\,\partial_u$.

**When do two folds commute?** For $\lambda,\mu\neq0$, $G_{m,\lambda}$ and $G_{n,\mu}$ commute exactly when $m=n$. Equal folds lie in one group. For $m<n$, $G_m$ maps the arc $(0,1/(2m))$ onto itself and moves every interior point.

Suppose the two commuted. Then $G_m$ would permute the fixed turns of $G_n$ inside that arc. That set is finite and contains $1/(2n)$. An increasing bijection of a finite ordered set is the identity, which contradicts $G_m$ moving $1/(2n)$.

The two folds generate more than either alone. Write $f_k=\sin(2\pi ku)\,\partial_u$ and $f_{-k}=-f_k$. Then
$$ [f_a,f_b]=\pi\big((b-a)f_{a+b}-(a+b)f_{b-a}\big). $$
Bracketing with $f_m$ raises a top frequency $k\neq m$ to $k+m$, with coefficient $\pi(k-m)\neq0$. So the Lie algebra that any two different folds generate is infinite-dimensional. Folds 1 and 2 already give every $f_k$, by $[f_1,f_k]=\pi\big((k-1)f_{k+1}-(k+1)f_{k-1}\big)$.

Consequently no finite-dimensional Lie algebra of smooth circle vector fields contains both generators. This rules out realizing both **full flows** as smooth one-parameter subgroups of one finite-dimensional Lie group acting smoothly on the circle. The fixed-turn argument above, not the Lie bracket alone, shows that the order of two individual nonidentity folds matters.

**Can four cuts near zero tell which fold acted?** The origin and its slope $s=1/K$ are identical for all folds at the same rapidity. Use the circle's projective coordinate $X(u)=\tan(\pi u)$ instead of ordinary differences of turn readings. Write $SF=F'''/F'-\tfrac32(F''/F')^2$ for the [Schwarzian derivative](https://en.wikipedia.org/wiki/Schwarzian_derivative). Relative to the unchanged circle, the local distortion is
$$ D(F)=S(X\circ F)-SX=SF+2\pi^2((F')^2-1). $$
Indeed $S(f\circ g)=(Sf\circ g)(g')^2+Sg$, and $S(\tan(cu))=2c^2$. For the fold $F=G_{n,\lambda}$, $\tan(n\pi F)=\tan(n\pi u)/K$. Scaling the output does not change its Schwarzian, so $SF=2n^2\pi^2(1-(F')^2)$. At the shared cut this gives
$$ D(F)(0)/(2\pi^2)=(n^2-1)(1-s^2). $$
At $K=3$ the reads for folds 1, 2, 4 and 8 are respectively $0,8/3,40/3,56$ in these units. Fold 1 is projective at any stretch. If $K=1$, every fold is the identity and no read can distinguish them.

**Read the order.** Let $M,N$ be folds $m,n$ of known slopes $s,t$ at zero. Both orders fix zero with slope $st$. The chain rule gives $D(M\circ N)(0)=t^2D(M)(0)+D(N)(0)$, hence
$$ \frac{D(M\circ N)(0)-D(N\circ M)(0)}{2\pi^2}
   =(n^2-m^2)(1-s^2)(1-t^2). $$
For $m=2,n=4,s=1/3,t=1/2$ the two reads are $143/12$ and $47/12$, although both slopes are $1/6$. Equal folds or an identity factor tie. This separates two specified orders; it does not reconstruct arbitrary stacks.

**How to measure it.** Mark $0,h,2h,3h$ in material turns. For their projective coordinates $a,b,c,d$ set $C=(c-a)(d-b)/((c-b)(d-a))$. Compare the cross-ratio $C_F$ after the fold with $C_0$ before it. For a smooth local coordinate $Y$ with $Y'(0)\ne0$, Taylor expansion on these cuts gives $C_Y=\tfrac43(1+h^2 SY(0)/6+O(h^3))$. Thus $6(C_F/C_0-1)/h^2$ tends to $D(F)(0)$. The replay uses $\sin(\pi(u-v))$ in place of each tangent difference: the cosine denominators cancel, so a projective pole needs no special case.

A fixed Möbius change of the output chart preserves each four-cut cross-ratio exactly. The spacing $h$, however, is in the specified **input** turns: a nonlinear input reparametrization changes the derivative being measured. Rounded cuts can coincide, and shrinking $h$ amplifies read error; the limit is not a certificate from integer grants. Replay the finite-spacing checks with `cargo test --locked --offline --features experimental --example salem_exchange four_cuts`.

**Does a stack refine every scale at once?** No smooth morph can. Suppose a morph gave every depth-$d$ cell the same child proportions $s\neq w$ at every depth. The moved partition would then carry the product measure $\mu_s$ on digit strings, while the material carries $\mu_w$. By the strong law of large numbers these measures are mutually singular, so such a morph has derivative zero almost everywhere.

A morph that is $C^1$ with positive derivative at a point is locally affine there. Along cells shrinking to that point, the child proportions return to $w$. This holds for every finite stack of folds, since each fold is analytic with derivative between $1/K$ and $K$.

Fold $2^k$ fixes every dyadic cut of depth up to $k+1$, so a stack of folds $2^k$ with $k\ge k_0$ keeps the dyadic shares through depth $k_0+1$ exactly. Of folds 1, 2, 4 and 8, only fold 1 moves the depth-2 cuts. Each fold changes one band of scales, but cells at the same depth do not get the same treatment: the coarse folds have already moved them by different amounts.

The transport $T_g(x)=1-(1-x)^g$ is a power law at $x=1$. At every depth, a cell touching 1 gives its first child the same fraction $1-(1-w_1)^g$, and that is the only place it refines all scales alike. Plain transports compose as $T_g\circ T_h=T_{gh}$, so a chain of them is a single power. A reflected run $x\mapsto x^g$ is a power law at 0 instead. Inside $(0,1)$ every chain is $C^1$ with positive derivative and relaxes back to the weights.

Take the warp ½ ($K=3$), stacks of folds 1, 2, 4 and 8 at the same rapidity (the rightmost fold moves first), and the transport with the warp's multiplier at 0 (power $1/3$). The depth-1 column gives the share each cell owns. A depth-$d$ column gives the least and greatest fraction of its parent that a first child owns, over all depth-$(d-1)$ parents. The material first child holds $1/2$ of its parent in both partitions.

| weights | morph | depth 1 | 2 | 4 | 6 | 8 |
| --- | --- | --- | --- | --- | --- | --- |
| ½, ½ | warp | 0.5000, 0.5000 | 0.205–0.795 | 0.396–0.604 | 0.467–0.533 | 0.492–0.508 |
| | stack 1∘2∘4∘8 | 0.5000, 0.5000 | 0.205–0.795 | 0.167–0.833 | 0.217–0.783 | 0.412–0.588 |
| | stack 8∘4∘2∘1 | 0.5000, 0.5000 | 0.010–0.990 | 0.029–0.971 | 0.177–0.823 | 0.282–0.718 |
| | transport | 0.2063, 0.7937 | 0.206–0.443 | 0.206–0.489 | 0.206–0.497 | 0.206–0.499 |
| ½, ⅓, ⅙ | warp | 0.5000, 0.4395, 0.0605 | 0.205–0.758 | 0.436–0.557 | 0.486–0.514 | 0.497–0.504 |
| | stack 1∘2∘4∘8 | 0.5000, 0.4668, 0.0332 | 0.205–0.746 | 0.085–0.836 | 0.335–0.604 | 0.468–0.528 |
| | stack 8∘4∘2∘1 | 0.5000, 0.4976, 0.0024 | 0.010–0.963 | 0.030–0.901 | 0.250–0.814 | 0.440–0.670 |
| | transport | 0.2063, 0.2434, 0.5503 | 0.206–0.443 | 0.206–0.498 | 0.206–0.500 | 0.206–0.500 |

What the table shows:
- The warp and the stacks keep the half that the warp fixes. Transport moves the depth-1 cut.
- When fold 1 moves last, the fine folds act on cuts that fold 1 has not yet moved. When fold 1 moves first, the finer folds amplify its displacement and shrink the cell $[0,\tfrac14]$ to 0.010 of its half. The order changes the result, as the commutation argument says it must.
- Every warp row returns to the weights at depth, more slowly when a fine fold moves last. Transport keeps $1-2^{-1/3}\approx0.206$, but only in the cells touching 1.

**Integer grants.** An integer grant can follow a stack exactly only if $N\varphi(c)$ is an integer at every moved cut $c$. That already fails for the warp. Take rational $x\notin\{0,\pm1\}$. If $\arctan x=\pi p/q$, then $e^{2i\arctan x}=(1-x^2+2ix)/(1+x^2)$ would be a root of unity. Its minimal polynomial $z^2-2\frac{1-x^2}{1+x^2}z+1$ is not integral, so that cannot happen.

So for rational $K\neq1$ the moved cut $F(1/4)=\arctan(1/K)/\pi$ is irrational, and no whole $N$ follows it. The stack 1∘2∘4∘8 inherits this cut, because folds 2, 4 and 8 fix $1/4$.

The achievable bound is one unit. Round each moved cut once, $N_c=\operatorname{round}(N\varphi(c))$, and give each cell the difference of its two rounded cuts. Then:
- Grants are nonnegative.
- Children sum exactly to their parent, and all cells sum to $N$.
- Every cell, and every run of adjacent cells at any depth, lies within one unit of $N$ times its share.

At $N=1000$, stack 1∘2∘4∘8, the worst single-cell error over both partitions to depth 6 is 0.982.

**Exact tangents are not exact grants.** Fold 1 has a rational projective rule: for $K=k_1/k_2>0$ it sends $[p:q]\mapsto[k_2p:k_1q]$ on $x=\tan\pi u$, with $q=0$ at the half-turn. For fold $n\ge2$, the output tangent $y$ satisfies $R_n(y)=R_n(x)/K$, where $R_n(x)=\tan(n\arctan x)$ is a rational map of degree $n$. If $y=S(x)$ were rational, degrees of compositions would give $n\deg S=n$. But a degree-one projective map fixing $2n\ge4$ distinct points must be the identity, whereas $K\ne1$ moves every turn between successive fixed turns.

There is still an exact **algebraic** answer for algebraic input tangents and positive algebraic $K$. Keep the output in the same open arc between successive fixed turns as the input. There $R_n$ in the tangent chart runs monotonically from zero to a pole, or from a pole to zero, so precisely one projective root belongs to that arc. At an arc endpoint, keep the endpoint itself. A finite stack can repeat this root selection without acquiring a rational tangent formula for each leg. It does not make the turn share rational or its integer grant exact. No new library API is needed for the comparison here.

**Is transport a limit or a conjugate of the warp?** On one half-turn it is a conjugate. Let $h(u)=1-\exp(-\tan\pi u)$, which carries $(0,\tfrac12)$ onto $(0,1)$. Then $h\circ F_\lambda=T_{1/K}\circ h$, because $1-\exp(-\tan(\pi u)/K)=1-(1-h(u))^{1/K}$.

Setting $h(0)=0$ and $h(1/2)=1$ gives a smooth homeomorphism on the closed half-turn: $h'(0)=\pi$, while $1-h(u)$ vanishes faster than any power of $1/2-u$ at the other end. In particular $h'(1/2)=0$ and the inverse is not $C^1$ there. For $g=1/K\ne1$, no conjugacy is a **$C^1$ diffeomorphism** up to both endpoints. Such a coordinate change has nonzero endpoint derivatives and preserves fixed-point multipliers. The warp has two finite positive multipliers, whereas $T_g$ has derivative zero or infinite at 1. At $K=g=1$ both maps are the identity; the linear rescaling suffices. Reflection gives the same comparison on the other half-turn.

**A conjugate, not a limit in the linear coordinate.** Rescale the half-turn to $x=2u\in[0,1]$ and write $W_K(x)=2F_\lambda(x/2)$. Even a pointwise limit of such maps cannot be $T_g$ for $g>0$, $g\ne1$: $W_K(1/2)=2\arctan(1/K)/\pi$ determines $K$ continuously from any interior image. Since $T_g(1/2)$ is interior, convergence there forces $K$ to a finite positive limit. The limit map would then be that single warp, whose endpoint behavior differs from $T_g$. If $K\to\infty$ or $K\to0$, every interior point tends to 0 or 1 respectively, not to a transport homeomorphism. Increasing the fold number is different: $G_{n,\lambda}$ moves no turn by more than $1/(2n)$, so it tends uniformly to the identity even if rapidity varies with $n$.

Replay `cargo run --locked --offline --features experimental --example salem_exchange -- --folds`. [The tests](../../../../examples/salem_exchange/warp_folds.rs) check:
- the closed form against `warped_fraction`, the density and the group law;
- the fixed turns, rotation and lift of each fold;
- non-commutation of five fold pairs;
- the conjugacy $h$ against `cut::transport`;
- the table's limits, including the transport's constant $1-2^{-1/3}$ at every depth.

### A splitter alike at every scale

**In what sense is every mediant split the same?** The child fractions vary in the affine budget coordinate, but the cut is always at 1 in the cell's projective coordinate. Split each Farey cell $[p/q,p'/q']$, where $p'q-pq'=1$, at its mediant $(p+p')/(q+q')$. The map $g(x)=(p+p'x)/(q+q'x)$ has determinant one and carries $[0,\infty]$ onto the cell, with $g(1)$ the mediant. The mediant search in [grant words](../../recursive/grant-words.md#first-false-letter-not-just-a-discrepancy-estimate) walks this same tree.

The cell has width exactly $1/(qq')$. Its children meet at the mediant, are unimodular again and have widths $1/(q(q+q'))$ and $1/(q'(q+q'))$. In the affine chart the first child holds $q'/(q+q')$ of its parent, so that fraction varies from cell to cell. Each split adds one endpoint denominator to the other, so $q+q'\ge d+2$ at depth $d$. Hence $qq'\ge d+1$, and the widest depth-$d$ cells are the two at 0 and 1, of width $1/(d+1)$.

Farey cells are the dyadic halves moved by $?^{-1}$ (below), so the fold depth table above reads them directly. Here every column gives the least and greatest fraction of its parent that a first child owns:

| split | depth 1 | 2 | 4 | 6 | 8 |
| --- | --- | --- | --- | --- | --- |
| affine at ½ | 0.500–0.500 | 0.500–0.500 | 0.500–0.500 | 0.500–0.500 | 0.500–0.500 |
| Farey mediant | 0.500–0.500 | 0.333–0.667 | 0.200–0.800 | 0.143–0.857 | 0.111–0.889 |

At depth $d$ the mediant fractions run exactly from $1/(d+1)$ to $d/(d+1)$, and both ends occur. The warp rows close in on the weights with depth; this range widens instead.

**The conjugacy to halving is Minkowski's $?$.** Number the depth-$d$ cuts $0=c_0<\dots<c_{2^d}=1$ and send $c_j$ to $j/2^d$. At the next depth $c_j$ is cut $2j$, so this is one increasing map on the Farey fractions of $[0,1]$. Both cut sets are dense, since depth-$d$ cells are at most $1/(d+1)$ and $2^{-d}$ wide. So the map extends uniquely to an increasing homeomorphism of $[0,1]$. It fixes 0 and 1 and sends each mediant to the midpoint of its neighbours' images. That is the recursion defining Minkowski's question-mark function, as in [trees](../../../math/ladder/trees.md#which-rhythm-does-a-metallic-mean-encode).

[Salem](https://doi.org/10.1090/S0002-9947-1943-0007929-6) proved $?$ singular: strictly increasing, with derivative zero almost everywhere. In the measure $d?$ every depth-$d$ cell has mass $2^{-d}$, a split at ½ at every depth, while Lebesgue measure gives the same cells varying fractions. The fold argument above shows that such a pair must be singular when the fractions are constant. Here they vary, and the singularity is Salem's theorem.

**Whole grants are exact at one chosen depth.** A budget $N$ gives each depth-$d$ cell the whole grant $N/(qq')$ exactly when $N$ is a multiple of $L_d$, the lcm of $qq'$ over the depth-$d$ cells. A parent's grant is the sum of its children's, so $L_d$ also serves every coarser depth, and $L_{d-1}$ divides $L_d$.

**No budget serves every depth.** The leftmost depth-$d$ cell is $[0,1/(d+1)]$, because the mediant of $0/1$ and $1/(d+1)$ is $1/(d+2)$. Its grant $N/(d+1)$ is whole only if $d+1$ divides $N$, so a fixed positive $N$ fails at depth $N$. Thus $L_d$ is a multiple of $\operatorname{lcm}(1,\dots,d+1)$, already exponential in $d$; the table below shows $L_d$ growing much faster. That growth is the price of exactness.

**A ping-pong pair leaves a gap at every scale.** Take $A(z)=z+3$ and $B(z)=z/(3z+1)$ in $\mathrm{PSL}_2(\mathbb Z)$. On the projective line let $X_A=\{|x|\ge\tfrac32\}\cup\{\infty\}$ and $X_B=\{|x|\le\tfrac23\}$.
- For $n\ne0$, $A^n$ shifts $X_B$ by $3n$ to $|x|\ge3-\tfrac23$, so $A^n(X_B)\subset X_A$.
- $B^n=JA^nJ$ with $J(z)=1/z$, and $J$ swaps $X_A$ and $X_B$, so $B^n(X_A)\subset X_B$.

By the ping-pong lemma $A$ and $B$ generate a free group. The open arcs $(\tfrac23,\tfrac32)$ and $(-\tfrac32,-\tfrac23)$ lie in neither set; they are the free sides of the fundamental domain bounded by $\operatorname{Re}z=\pm\tfrac32$ and the semicircles $|z\mp\tfrac13|=\tfrac13$. So the group is of the second kind. Beardon's theorems, as stated in [Patterson, (4.1)–(4.2)](https://doi.org/10.1007/BF02392046), bound the Hausdorff dimension of its limit set by an exponent of convergence $\delta<1$, so the limit set has measure zero. With step $m$ the sets become $|x|\ge m/2$ and $|x|\le2/m$. Every shift lands inside exactly when $m\ge2$, and an open arc remains between the sets only when $m\ge3$.

**Positive removed measure is not a whole unit.** Carry the pair to $[0,1]$ by $x\mapsto x/(x+1)$. The child maps become $y\mapsto y/(3y+1)$ and $y\mapsto(3-2y)/(4-3y)$. The root keeps $[0,\tfrac14]$ and $[\tfrac34,1]$ and opens the gap $(\tfrac14,\tfrac34)$. A cell with ends $p/q$ and $p'/q'$, where $p'q-pq'=1$, keeps $[p/q,\,(3p+p')/(3q+q')]$ and $[(p+3p')/(q+3q'),\,p'/q']$, both unimodular, and opens the gap between them.

The reserve table uses only **forward compositions** of the two children. Its gaps need not be gaps in the full group limit set. For example, $\infty$ is the parabolic fixed point of $A$. Its group image $AB^{-1}(\infty)=3-1/3=8/3$ is also a limit point. In the budget coordinate this is $8/11$, strictly inside the forward splitter's root gap $(1/4,3/4)$.

The inclusion goes the other way: every endpoint of a kept cell is a forward image of a parabolic fixed point, so it belongs to the closed, carried group limit set. The denominator sum grows by at least 3 per depth, hence a depth-$d$ cell has width at most $1/(3d+1)$. Along any nested sequence the endpoints converge to its surviving point, which is therefore in the same null set. The kept measure tends to zero, though for $d\ge1$ the two end cells alone still have measure $2/(3d+1)$. With step 1 the two children meet at ½ and give the gapless Farey splitter.

Round each cut once, as for the folds. A gap $(a,b)$ then holds $\operatorname{round}(Nb)-\operatorname{round}(Na)$ units, at least one exactly when a half-integer lies in $(Na,Nb]$. Every $N\ge1/(b-a)$ guarantees that, so over the gaps opened at one depth the sure bound is the largest $\lceil1/(b-a)\rceil$. Below it, the outcome depends on where the half-integers fall.

The table lists, per depth:
- the exact Farey budget $L_d$;
- the step-3 measure kept, and removed by the gaps opened at that depth;
- the least $N$ that gives every gap opened at that depth a whole unit;
- the sure bound.

| depth | $L_d$ | kept | removed | least $N$ | sure from |
| --- | --- | --- | --- | --- | --- |
| 1 | 2 | 0.50000 | 0.50000 | 1 | 2 |
| 2 | 6 | 0.32418 | 0.17582 | 3 | 12 |
| 3 | 60 | 0.23656 | 0.08761 | 19 | 135 |
| 4 | 840 | 0.18492 | 0.05165 | 97 | 1456 |
| 5 | 360360 | 0.15118 | 0.03373 | 1254 | 15888 |
| 6 | 232792560 | 0.12756 | 0.02363 | 12278 | 173295 |
| 7 | 72201776446800 | 0.11016 | 0.01740 | 132988 | 1890362 |

What the table shows:
- Every depth removes positive measure. The 32 gaps opened at depth 6 hold 0.02363 together, more than $1/43$, yet no $N$ below 12278 gives each of them a unit.
- The least successful $N$ need not be a threshold: at each tested depth from 3 through 6, a larger $N$ below the sure bound again leaves a gap without a unit.
- $L_d$ belongs to the gapless Farey splitter and stands beside the reserve as the price of exactness.
- The step-1 pair $T(z)=z+1$, $U(z)=z/(z+1)$ fails ping-pong: $T^{\pm1}$ moves $[-2,2]$ onto an interval containing 0. Moreover $(TU^{-1}T)^2=-I$, so the group is not free. Its gaps are single points and reserve nothing at any $N$.

Replay `cargo run --locked --offline --features experimental --example salem_exchange -- --mediant`. [The tests](../../../../examples/salem_exchange/mediant.rs) use exact integers for cuts, grants and reserve budgets; the fold depth-table row and summed measures use floating point. They check:
- Farey cells to depth 10: unimodular ends, mediant splits, child widths, the widest width $1/(d+1)$ and first-child fractions spanning $[1/(d+1),d/(d+1)]$;
- the fold table's first-child range for $?^{-1}$ of halving, against the affine split at ½;
- $?$ from continued fractions at every depth-$d$ Farey cut against $j/2^d$, to depth 10;
- grants at $L_d$ for depths 1 to 6: whole, summing to their parents, and the leftmost cell $[0,1/(d+1)]$;
- $B^n=JA^nJ$ and the shift inclusion for steps 1 to 4, and $(TU^{-1}T)^2=-I$;
- step 3 to depth 7: unimodular cells, gap endpoints, widest cells, and kept and removed measure; least and sufficient budgets through depth 6, with an intervening loss at depths 3–6;
- step 1: point gaps that reserve nothing.

### Two spirals with separate centres

**What does a pair of spiral maps draw?** A Möbius map $g(z)=(az+b)/(cz+d)$ with $ad-bc=1$ is loxodromic when $\operatorname{tr}^2g\notin[0,4]$. In a chart that puts its fixed points at 0 and $\infty$ it is $z\mapsto kz$, with multiplier $|k|>1$ and $k+1/k+2=\operatorname{tr}^2g$. Real $k$ only stretches; non-real $k$ also turns, and the flow lines are loxodromes. Since
$$ g(z)-g(w)=\frac{z-w}{(cz+d)(cw+d)}, $$
chords scale by $1/(|cz+d|\,|cw+d|)$ and $|g'(z)|=1/|cz+d|^2$. On the **isometric circle** $|cz+d|=1$, centred at $-d/c$, the factor is exactly 1. $g$ carries this circle onto the isometric circle of $g^{-1}$, centred at $a/c$, and its outside onto the inside of that one.

Take two such maps with four pairwise disjoint discs, each generator carrying the outside of its source disc onto its target disc; the isometric discs are one choice. Each of the four letters $g_1^{\pm1},g_2^{\pm1}$ then carries the outside of its inverse's disc into its own, so the group is free by ping-pong, as for the [pair above](#a-splitter-alike-at-every-scale). A reduced word $a_1\cdots a_n$ owns the disc $g_{a_1}\cdots g_{a_{n-1}}(D_{a_n})$, and these discs nest. Their intersection is the limit set $\Lambda$, a Cantor set. One generator alone gives two nested chains that close on its two fixed points, so $\Lambda$ is two points and has dimension 0.

**How large is the picture?** For similarities with ratios $r_i$ the dimension $D$ solves $\sum r_i^D=1$. A Möbius map stretches by different amounts at different points, so the ratios become derivatives. The pressure $P(s)=\lim_n\frac1n\log\sum_{\lvert w\rvert=n}\lvert g_w'\rvert^s$ decreases in $s$ and vanishes at exactly one exponent $\delta$, where the transfer operator $f\mapsto\sum_a\lvert g_a'\rvert^s\,f\circ g_a$ has spectral radius one. [Bowen](https://doi.org/10.1007/BF02684767) proved, through Markov partitions, that this zero is the Hausdorff dimension of a quasi-Fuchsian limit set. For a Schottky group the same zero is the exponent of convergence, because $\lvert\gamma'\rvert$ is comparable to $\lvert g_w'\rvert$ along each reduced word. [Sullivan](https://doi.org/10.1007/BF02684773) showed that exponent equals the Hausdorff dimension for every convex cocompact group.

**A certified bracket.** Following [McMullen](https://doi.org/10.1353/ajm.1998.0031), refine the four discs to the discs of all reduced words of length $n$. On the cell of $a\cdot w$ the expanding map $g_a^{-1}$ carries the limit points onto the cells $w\cdot b$, $b\ne a_n^{-1}$, stretching by $1/\lvert g_a'\rvert$ there. Over a disc of centre $m$ and radius $r$, $\lvert cz+d\rvert$ runs exactly between $\lvert cm+d\rvert\mp\lvert c\rvert r$. So each step has an exact least and greatest $\lvert g_a'\rvert$. Raised to the power $s$ they give two cell matrices whose spectral radii enclose $e^{P(s)}$:
- a greatest-stretch radius of at most 1 proves $\delta\le s$;
- a least-stretch radius of at least 1 proves $\delta\ge s$.

For every positive vector $x$, the least and greatest $(Ax)_i/x_i$ enclose the spectral radius (Collatz–Wielandt). Power iteration only improves $x$.

The brackets are interval-certified. Every quantity is an interval of doubles, and each operation rounds to nearest, then steps one double outward, so the interval holds the exact result for every operand inside its inputs. The square's entries are tenths of Gaussian integers, and the pants' come from enclosed $\pi$, $\sqrt3$ and Taylor series for $\cos$ and $\sin$ with bounded tails, so the bounds concern the exact maps. A cell is a disc containing the exact one: its centre lies in the computed rectangle, and its radius reaches the farthest corner plus the largest computed radius. Each step checks that the pole stays off the cell, so the map carries the exact disc into the image of the cover. Powers $\lvert g'\rvert^s=e^{s\ln\lvert g'\rvert}$ use series for $\ln$ and $\exp$ with bounded tails, rounded down for the least matrix and up for the greatest. The Collatz–Wielandt sums and ratios are rounded the same way.

**The settings.**
- *Symmetric pants* ([McMullen §3](https://doi.org/10.1353/ajm.1998.0031)). Three circles orthogonal to the unit circle, centred on the cube roots of unity, each cut off an arc $\theta$. The reflections $\rho_i$ in them generate $\Gamma_\theta$. Its orientation-keeping half is free on $A=\rho_0\rho_1$ and $B=\rho_0\rho_2$, which carry the outside of $D_1$ and $D_2$ onto $\rho_0(D_1)$ and $\rho_0(D_2)$. A subgroup of finite index has the same limit set, so McMullen's Table 12 applies. Both maps keep the unit circle: their multipliers are real and their fixed points lie on it.
- *Square.* $g_1$ has isometric discs of radius 2 at $-3$ and $3$; $g_2(z)=i\,g_1(-iz)$ has them at $\mp3i$. Turning $g_1$ by a unit $u$ gives $g_1=\tfrac12\begin{psmallmatrix}3u&9u-4\bar u\\u&3u\end{psmallmatrix}$ with trace $3u$.
  - *Still* ($u=1$): the traces of $g_1$, $g_2$ and $g_1g_2$ are $3$, $3$ and $9/2$, all real, so the group is Fuchsian. Its fixed points $\pm\sqrt5$ and $\pm i\sqrt5$ lie on one circle, and $k=((3+\sqrt5)/2)^2$ is the fourth power of the golden ratio.
  - *Turned* ($u=(3+4i)/5$): $\operatorname{tr}^2=9u^2$ is not real, so neither is $k$.

The table rounds each bound to ten places:

| setting | multiplier $k$ | depth | lower | upper |
| --- | --- | --- | --- | --- |
| pants $\theta=10^\circ$ | $1.544\times10^5$ | 3 | 0.1160094462 | 0.1160094494 |
| | | 4 | 0.1160094478 | 0.1160094478 |
| pants $\theta=110^\circ$ | 3.8451 | 6 | 0.6995289265 | 0.7019355717 |
| | | 8 | 0.7004392464 | 0.7006949121 |
| pants $\theta=119^\circ$ | 1.4977 | 6 | 0.9044315065 | 0.9863771018 |
| | | 8 | 0.9151503570 | 0.9425305005 |
| square, still | 6.8541 | 6 | 0.7972955016 | 0.8011564359 |
| | | 8 | 0.7988197877 | 0.7992305795 |
| square, turned | $9.8101\,e^{117.13^\circ i}$ | 6 | 0.6128011504 | 0.6129565836 |
| | | 8 | 0.6129092892 | 0.6129142656 |

What the table shows:
- Every bracket narrows with depth. The $10^\circ$ bracket has width $4.3\times10^{-12}$ at depth 4.
- McMullen lists 0.11600945, 0.70055063 and 0.92152480 for $\theta=10^\circ,110^\circ,119^\circ$. Both ends of the depth-4 bracket at $10^\circ$ round to 0.11600945; the other two values lie inside their brackets.
- **Real controls stay below one.** A hyperbolic map keeps every circle through its two fixed points. So real multipliers with every fixed point on one circle make the group keep that circle: it is Fuchsian. The disjoint discs leave arcs of that circle free, so it is of the second kind, and Beardon's bound keeps its dimension below 1 ([Patterson, (4.1)–(4.2)](https://doi.org/10.1007/BF02392046)). The brackets certify it: at $119^\circ$ the circles nearly touch, yet the depth-6 upper bound is 0.98638; the still square's is 0.80116. At $120^\circ$ the circles touch, cusps appear, and McMullen's table reaches 1.
- **A turn moves the dimension without moving the discs.** $\lvert g'(z)\rvert=1/(\lvert c\rvert^2\lvert z+d/c\rvert^2)$ sees only $\lvert c\rvert$ and the source centre $-d/c$, which the turn keeps, and all four discs stay put. The nested discs inside them rotate, though, and the turned bracket at depth 6 lies wholly below the still one. The dimension reads the whole nest, not the first four discs.

**What the frame keeps.** Write a point as $z=p/q$ and let $[zw]=p_zq_w-p_wq_z$, so $z-w=[zw]/(q_zq_w)$. A matrix multiplies every bracket by its determinant, so the cross-ratio $[13][24]/([14][23])$ of any four points is kept exactly. The [four-point trace](../../../math/pump/unified.md#read-a-fixed-tick-from-four-points) $J=(\operatorname{tr}M)^2/\det M$ is such a ratio. Angles are kept because the maps are conformal. The total at exponent $\delta$ is kept as described below.

Lengths are not kept: chords scale by $1/(\lvert cz+d\rvert\,\lvert cw+d\rvert)$, which is 1 on the isometric circle, less outside it and more inside. Areas are not kept either.

**A Möbius map that keeps spherical area is a rotation.** In the spherical metric $2\lvert dz\rvert/(1+\lvert z\rvert^2)$ the map stretches by
$$ \lambda(z)=\frac{\lvert g'(z)\rvert\,(1+\lvert z\rvert^2)}{1+\lvert g(z)\rvert^2}=\frac{1+\lvert z\rvert^2}{\lvert az+b\rvert^2+\lvert cz+d\rvert^2}. $$
Being conformal, it multiplies area by $\lambda^2$. If it keeps the area of every region, continuity gives $\lambda\equiv1$, that is
$$ (\lvert a\rvert^2+\lvert c\rvert^2)\lvert z\rvert^2+2\operatorname{Re}\big((a\bar b+c\bar d)z\big)+\lvert b\rvert^2+\lvert d\rvert^2=1+\lvert z\rvert^2 $$
for every $z$. Comparing coefficients gives $\lvert a\rvert^2+\lvert c\rvert^2=\lvert b\rvert^2+\lvert d\rvert^2=1$ and $a\bar b+c\bar d=0$. So the columns are orthonormal, and with determinant 1 the matrix lies in $\mathrm{SU}(2)$: the map is a rotation of the sphere.

A rotation has real trace in $[-2,2]$, so no loxodromic map is one. Moreover its derivative at the attracting fixed point is $1/k$, so any smooth area form loses the factor $\lvert k\rvert^{-2}$ on small discs there. The library's [bends](../../../../src/experimental/bend.rs) hold length (roll, tube) or area (fan, cap) in every frame. This frame cannot hold those shares.

**One measure for every centre.** [Patterson](https://doi.org/10.1007/BF02392046) for Fuchsian groups and [Sullivan](https://doi.org/10.1007/BF02684773) for Kleinian groups build a conformal density. For every centre $x$ in the ball model of hyperbolic space it is a finite measure $\mu_x$ on $\Lambda$, with
$$ \frac{d\mu_x}{d\mu_y}(\xi)=\left(\frac{P(x,\xi)}{P(y,\xi)}\right)^{\delta},\qquad P(x,\xi)=\frac{1-\lvert x\rvert^2}{\lvert x-\xi\rvert^2}, $$
and $\mu_{gx}(gE)=\mu_x(E)$ for every $g$ in the group. Moving the centre reweights the same set by the Poisson kernel ratio to the power $\delta$; no centre is privileged. In a Euclidean chart the rule reads $m(g(E))=\int_E\lvert g'\rvert^\delta\,dm$. So a word disc's mass is $m(D_{a\cdot w})=\int_{D_w}\lvert g_a'\rvert^\delta\,dm$: the letter carries its child's mass through by the weight $\lvert g_a'\rvert^\delta$, and a unit total stays 1 at every depth. With any other exponent the same weights give sums $\sum_{\lvert w\rvert=n}\lvert g_w'\rvert^s$ that grow or shrink like $e^{nP(s)}$. This is [McMullen](https://doi.org/10.1353/ajm.1998.0031)'s route to the brackets: the masses of the cells satisfy $S^\delta m\le m\le U^\delta m$ for the least and greatest stretch matrices.

**At $\delta=1$ on a circle it is harmonic measure.** In the unit disc take $\delta=1$ and $\mu_0=d\theta/2\pi$. Then $d\mu_x=P(x,e^{i\theta})\,d\theta/2\pi$, the Poisson integral. So $\mu_x(A)$ is the harmonic measure of the arc $A$ seen from $x$: the value at $x$ of the bounded harmonic function equal to 1 on $A$ and 0 off it. On the circle a disc automorphism has $\lvert g'(\xi)\rvert=P(g^{-1}(0),\xi)$, so this family is invariant under every one of them.

The [share clock](#one-clock-for-a-whole-budget) reads exactly this. The measured width of $B_a(A)$ is $\mu_0(B_aA)=\mu_{-a}(A)$, and its angular density $(1-a^2)/(1+2a\cos t+a^2)$ is $P(-a,e^{it})$. A group of the second kind has $\delta<1$ and carries its density on a Cantor set instead. When the pants circles touch at $120^\circ$, $\Lambda$ is the whole circle, $\delta=1$ and the density is harmonic measure again.

**Classical.** The construction, the pressure formula, the densities and the bracketing algorithm are due to Bowen, Patterson, Sullivan and McMullen, cited above; McMullen's table supplies the published values. The replay adds certified brackets and exact checks. None of these settings uses the plastic number.

Replay `cargo run --locked --offline --example salem_exchange -- --schottky`. [The tests](../../../../examples/salem_exchange/schottky.rs) bracket in interval arithmetic as above and read the maps in exact Gaussian integers. They check:
- brackets that narrow with depth for the $10^\circ$ and $119^\circ$ pants and both squares, and non-real multipliers for the turned square from $\operatorname{tr}^2=9\,(3+4i)^2/25$;
- the controls:
  - for the pants, real traces and fixed points of modulus 1;
  - for the still square, real traces of $g_1$, $g_2$ and $g_1g_2$, and fixed points on $\lvert z\rvert=\sqrt5$;
  - upper bounds below 1 at depth 6 for both;
- McMullen's 0.11600945 at depth 4 to all eight places, with width below $10^{-8}$, and 0.70055063 inside the depth-7 bracket;
- the turn: the four discs and $\lvert g'\rvert$ at sample points are unchanged, while the depth-6 brackets separate;
- one map: $0\le\delta\le10^{-12}$;
- refusal of overlapping discs and of a source disc that misses the pole;
- for both squares, nine Gaussian-integer points of each last disc, its boundary included, carried exactly through every depth-6 word, land inside the computed cell;
- for the turned square's $g_1$, $g_2$ and $g_1g_2$:
  - every bracket is scaled by the determinant;
  - the cross-ratio of four points is kept exactly;
  - chords between three points on the isometric circle keep their length exactly, a chord outside the source disc shrinks, and one inside grows.

### A tick that keeps its warp

The lab tick $H=B_aR_\theta B_{-a}$ undoes the warp before it turns. Leave the warp in place instead: one tick is $W=B_aR_\theta$, so $W(z)=(e^{i\theta}z+a)/(1+ae^{i\theta}z)$, with $a=\tanh\lambda$ as [above](#the-warp-at-every-fold-at-once). Mark the labels once in the measuring frame and read the width of $W^n$ of each arc.

**One trace decides.** In $SU(1,1)$, $B_a=\frac1{\sqrt{1-a^2}}\begin{psmallmatrix}1&a\\a&1\end{psmallmatrix}$ and $R_\theta=\operatorname{diag}(e^{i\theta/2},e^{-i\theta/2})$, so
$$ \operatorname{tr}W=2\cosh\lambda\,\cos\tfrac\theta2. $$
- **Elliptic** when $\cosh\lambda\,\lvert\cos\frac\theta2\rvert<1$, equivalently $\lvert\sin\frac\theta2\rvert>\lvert a\rvert$. The labels keep cycling.
- **Parabolic** at equality, except for the identity: no warp and a whole turn ($\lambda=0$, $\theta\in2\pi\mathbb Z$) also has $\lvert\operatorname{tr}\rvert=2$ but moves nothing.
- **Hyperbolic** when $\cosh\lambda\,\lvert\cos\frac\theta2\rvert>1$. The share limits depend on where the labels meet the repelling point.

For $H$ the trace is $2\cos\frac\theta2$: it is elliptic except at whole turns, when it is the identity. A hyperbolic disk automorphism is conjugate on the upper half-plane to a **positive** dilation. It stretches without a twist. This uses preservation of the disk, not merely reality of the coefficients: $z\mapsto-2z$ on the Riemann sphere preserves the real line but exchanges its two sides and combines a dilation with a half-turn.

**Elliptic: the mean is a harmonic measure, not the width.** Write $s=\sin\frac\theta2$, $c=\cos\frac\theta2$. The fixed points solve $ar^2-2sr+a=0$ along $z=r(s+ic)$. Since the two roots multiply to 1, when $\lvert s\rvert>\lvert a\rvert$ one root lies inside the disk:
$$ p=r\,(s+ic),\qquad r=\frac{a}{s+\operatorname{sgn}(s)\sqrt{s^2-a^2}}. $$
The automorphism $\psi(z)=(z-p)/(1-\bar pz)$ conjugates $W$ to a rotation by $\rho$ turns, with $\cos\pi\rho=\cosh\lambda\cos\frac\theta2$. Any warp reaches any $\rho$: take $\theta=2\arccos(\cos\pi\rho/\cosh\lambda)$. If $\rho$ is irrational, a label's long-run mean share is
$$ \omega=\text{width of }\psi(A)=\int_A\frac{1-\lvert p\rvert^2}{\lvert e^{it}-p\rvert^2}\,\frac{dt}{2\pi}, $$
the harmonic measure of its arc seen from $p$. The proof is the earlier [displacement argument](#one-clock-for-a-whole-budget) after $\psi$. This $\omega$ is also the fraction of ticks a single point spends in $A$. $H$ is the special case where the centre is $a$ and each label is marked as $B_a$ of a material arc, whose harmonic measure from $a$ is its material width $f$. For $W$ the centre moves away from the warp axis, so the mean moves away from the width.

The [sharp range](#one-clock-for-a-whole-budget) carries over with $K_p=(1+\lvert p\rvert)/(1-\lvert p\rvert)$ in place of $K$ and $\omega$ in place of $f$:
$$ \tfrac2\pi\arctan\!\big(K_p^{-1}\tan\tfrac{\pi\omega}2\big)\le\text{share}\le\tfrac2\pi\arctan\!\big(K_p\tan\tfrac{\pi\omega}2\big). $$
The replay `cargo run --locked --offline --features experimental --example salem_exchange -- --kept-warp` gives, over 20,000 ticks:

| warp, turn $\rho$ | centre $\lvert p\rvert$ | arc | width | mean | $\omega$ | least–greatest | sharp range |
|---|---:|---|---:|---:|---:|---|---|
| $0.3$, $(3-\sqrt5)/2$ | 0.1642 | $[0,\frac14)$ | 0.25 | 0.32285 | 0.32285 | 0.2416–0.4193 | 0.2416–0.4193 |
| $0.5$, $\sqrt2-1$ | 0.2766 | $[0.3,0.8)$ | 0.5 | 0.32869 | 0.32869 | 0.1981–0.5005 | 0.1981–0.5005 |
| $0.8$, $\sqrt5-2$ | 0.6144 | $[0,\frac14)$ | 0.25 | 0.62945 | 0.62946 | 0.2217–0.9007 | 0.2217–0.9007 |

At $a=0.3$, $\theta=1$ rad, the quarter-turn arc $[0,\frac14)$ averages $0.43919$.

**Hyperbolic: where is the repeller relative to the cuts?** When $\lvert s\rvert<\lvert a\rvert$ the roots $r=(s\pm i\sqrt{a^2-s^2})/a$ give two fixed turns, an attractor $P$ and a repeller $Q$. The stretch at turn $u$ is $(1-a^2)/(1+2a\cos(\theta+2\pi u)+a^2)$. At $P$ it is $k=e^{-\ell}$ and at $Q$ it is $1/k$, where $\cosh(\ell/2)=\cosh\lambda\,\lvert\cos(\theta/2)\rvert$. Every endpoint except $Q$ tends to $P$. If $Q$ is inside one arc, that arc tends to width one and its deficit has successive ratio tending to $k$. Arcs whose closures miss $Q$ shrink at the same geometric rate.

If $Q$ is a cut, it stays put. The arc **starting** at $Q$ tends to the positively oriented width from $Q$ to $P$; the arc **ending** there takes the complementary width. The error is $O(k^n)$, or identically zero when the other endpoint is $P$. Assigning $Q$ to a half-open label changes neither width. At $a=1/2,\theta=0$ the fixed turns are $P=0$ and $Q=1/2$: the two semicircles between them keep exactly half each.

| warp, $\theta$ | trace | attracts to | repels from | $e^{-\ell}$ | arc $\pm0.1$ about the attractor after 15 ticks |
|---|---:|---:|---:|---:|---|
| $0.5$, $0.4$ | 2.263367 | 0.033202 | 0.403136 | 0.362242 | $5.12\times10^{-8}$, last ratio 0.362242 |
| $0.9$, $2$ | 2.479077 | 0.033131 | 0.148559 | 0.257158 | $1.10\times10^{-9}$, last ratio 0.257158 |

**Parabolic: the cut changes the rate.** At the nonidentity threshold there is one fixed turn $F$. In a real coordinate with $F$ at infinity, the tick is a translation $x\mapsto x+b$. Inverting near infinity gives distance of order $1/n$ from $F$ for a moving endpoint. Two moving endpoints at a fixed translation-coordinate separation approach from the same side; subtracting their reciprocals gives order $1/n^2$. Thus if $F$ is interior to one arc, that arc's deficit and the other widths decay as $1/n^2$. At $a=1/2$, $\theta=2\arccos(1/\cosh\lambda)$, the arc of width 0.8 starting 0.1 turn past $F$ has $n^2\cdot\text{width}\to1.4695$.

If $F$ is a cut, the incident arc on the side **from which** the moving endpoints approach shrinks as $1/n$. The other incident arc tends to the whole budget with deficit of order $1/n$; reversing the tick swaps those roles. All nonincident arcs still shrink as $1/n^2$.

**Which guarantees survive.**

| tick | each label's floor | each label's long-run mean |
|---|---|---|
| $H$, $W$ elliptic | lower bound above, using $(K,f)$ for $H$ or $(K_p,\omega)$ for $W$ | $f$ or $\omega$ for an irrational turn; the period average otherwise |
| Identity ($H$ or $W$) | initial measured width | initial measured width |
| Hyperbolic, $Q$ interior / at a cut | positive for labels with nonzero limit only | interior: 1 for its arc; cut: the two oriented widths above; 0 elsewhere |
| Parabolic, $F$ interior / at a cut | positive for the winning label only | 1 for the interior arc or the incident arc opposite the approach side; 0 elsewhere |

The elliptic bounds are sharp over all phases. An irrational orbit is dense and approaches both bounds; a rational orbit samples only finitely many phases and need not reach either.

One tick of $W$ still scales any arc by a factor between $1/K$ and $K$, but the factors compound. [The tests](../../../../examples/salem_exchange/kept_warp.rs) check:
- the centre, its unit multiplier turning by $\rho$, and both circle fixed turns against the map itself;
- the real positive multipliers $e^{\mp\ell}$, and the identity at $\lvert\operatorname{tr}\rvert=2$;
- the mean and the sharp range for three arcs at four elliptic clocks;
- the drain at rate $e^{-\ell}$ to $10^{-3}$ relative;
- $n^2$ scaling in the parabolic case.

#### A block ceiling for the kept warp

**At the shared quartic's matched coupling, every block misses its harmonic-measure due by less than ⅛ of a unit.** The due for $N$ one-unit ticks is $N\omega$, not $N$ times the initial width. In the chart $\psi(z)=(z-p)/(1-\bar pz)$ the tick is a rotation by a multiplier $\zeta$ and the arc has width $\omega$. Returning to measured coordinates uses $\psi^{-1}$, a warp of magnitude $r=|p|$ up to rotations. Thus the [Fourier block estimate](#how-far-from-baseline-can-an-arc-get-before-the-mean-settles) applies with numerator $r^k$ and divisor $|1-\zeta^k|$. The rotation is not the original Salem angle.

For any Salem quartic let $y_1=s+s^{-1}$ and $y_2=2\cos\theta$ solve $y^2-Py+Q=0$. At $a=(s-1)/(s+1)$, $\cosh^2\lambda=(y_1+2)/4$. The squared trace of the tick is therefore $J=(y_1+2)(y_2+2)/4=(Q+2P+4)/4$. For the shared quartic $(P,Q)=(1,-3)$ this gives $J=3/4$. Its elliptic multiplier satisfies $\zeta+\zeta^{-1}=J-2=-5/4$, so $4\zeta^2+5\zeta+4=0$. A root of unity and its inverse would have an algebraic-integer sum, whereas $-5/4$ is not an integer. Consequently $|1-\zeta^k|^2$ never vanishes. Multiplication by $4^k$ makes it an integer, since $4\zeta$ and its conjugate solve $X^2+5X+16=0$. Hence $|1-\zeta^k|\ge 2^{-k}$.

For a rational enclosure of $r$, the centre equation gives $(r+r^{-1})/2=u=\sin(\theta/2)/a$. Here $u^2=1+(1-J/4)(1-a^2)/a^2=1+13/[4(y_1-2)]$. Substituting $y=2303/1000$ into $y^2-y-3$ puts it above $y_1$, giving $u^2>(409/120)^2$. Since $0<r<1$, this gives $r<3/20$.

**Stop as soon as the bound clears the chosen ⅛ budget.** After $K$
powers the elementary tail inside the $4/\pi$ factor is at most
$(3/10)^{K+1}/[(K+1)(1-3/10)]$. Compute the actual divisors first:
$T_k=(4\zeta)^k+(4\bar\zeta)^k$ starts at $2,-5$ and satisfies
$T_{k+2}=-5T_{k+1}-16T_k$. For $k=1,2,3$ the integers
$4^k|1-\zeta^k|^2=2\cdot4^k-T_k$ are $13,39,13$. Thus the three
divisors exceed $9/5,3/2,9/20$. With these roundings, stopping after
one or two powers misses the budget; the third suffices:

$$\frac4\pi\left(\frac1{12}+\frac3{400}+\frac1{400}
+\frac{(3/10)^4}{4(1-3/10)}\right)<\frac18.$$

Replay `cargo test --locked --offline --features experimental --example salem_exchange kept_warp`.

This proves finiteness and an elementary ceiling, not its sharp value. Two controls distinguish failure of the estimate from failure of repayment:

- Keep $\zeta$ but choose $a=4/5$, tuning $\theta$ to keep $J=3/4$. Now $u^2=1+(13/16)(9/16)<(5/4)^2$, so $r>1/2$. The geometric tail fails at $2r\ge1$, but $\zeta$ is algebraic and nonperiodic, so the [block error stays bounded](#how-far-from-baseline-can-an-arc-get-before-the-mean-settles) for every $r<1$.
- A rational rotation of order $h$ instead uses the [lap rule](#how-far-from-baseline-can-an-arc-get-before-the-mean-settles) with width $\omega$: for nonzero warp, repayment **from every start** holds exactly when $h\omega$ is integral. On grid the block error is bounded by periodicity; an off-grid arc with nonzero lap error accumulates it every lap, so it has no finite ceiling about $N\omega$. Neither conclusion gives a sharp on-grid ceiling. The replay checks a half-turn of each kind and all contiguous blocks of 1,536 matched ticks for three arcs.

## Does the address deliver packets before their deadline?

A phase-selected port can be empty even when another queue contains a packet due this tick. Conversely, permuting the same arrivals can place the packet at the selected port. A phase specifies where to look, not the queue contents; neither a delivery rate nor an advantage over a queue-aware policy follows from it.

## After nine scale changes, does a phase remain?

**The size returns. A marked piece of skin can finish half a turn away. That phase is real, but it is not Salem.** A different choice of when to exchange gives an irrational turn, also provably not Salem. Neither experiment uses Lehmer's polynomial, a phase increment, or a clock angle as an input.

**What makes a lap.** For the four nonzero [charges](../../handbook/scales.md), take the expanding member of each reciprocal pair, in charge order −2, −1, +1, +2. Take unity, then the four exact inverses in reverse order. Each stroke has one unit of duration. The scalar can move continuously during a stroke as $S(t)=S(0)m^t$; the observations and contacts below are at stroke boundaries. The run rises from 1 to about **6.92849215** and falls to 1. Each base has net exponent zero, so closure is exact, not a tolerance on a floating-point product. Timing and contact choice are assumptions, not predictions of the nine settings.

The experiment observes two kinds of memory at the **same** lap boundary. They are separate probes, not claims that a word in the core determines a point on the skin.

| What moves | Update actually performed | Return map after one lap |
|---|---|---|
| Core words, passive echo | Three [heartbeat](../../recursive/heartbeat.md) hops outward, observe, leave the arrival untouched at unity, observe, three hops back | Identity on all registers |
| Core words, active reply | Same route; at unity the neighbor swaps the two leading labels before returning one | The two cores exchange their heads; the skins and tails recover. Period two for different heads, one for equal heads |
| A material mark on a normalized rim, seam fixed in the lab | At each of the nine settings, cut the rim into the two specified lengths, exchange their places without reversing either piece, and follow the mark on its piece | Half a turn. Every mark returns after two laps |
| The same mark, single-contact control | Run the same scalar lap but move the pieces only at the outward plastic setting | An irrational turn per lap; no exact return in any positive number of laps |

**Derive the rim result from the cut.** At a setting $m$, let $a=m/(1+m)$ and $b=1/(1+m)$. Cut at $a$ in a half-open unit interval. Restacking left then right as right then left sends a left-hand mark $y$ to $y+b$ and a right-hand mark to $y-a$. These two ordinary translations give the *same* displacement modulo one because $a+b=1$. Re-labelling the pieces without moving them would instead leave the material mark still.

At the reciprocal setting the right width is $b(1/m)=a(m)$. Each pair of actual exchanges therefore contributes one full turn modulo the seam; four pairs contribute zero net phase. At unity the two halves trade places. The resulting half-turn is attributable to that **action**, not to the scalar factor 1. If unity is a dwell with no contact, the material mark returns on lap one. This argument works for any four positive reciprocal pairs. It does not rely on the order of their additions or select the golden or plastic numbers.

For the core, outward transport $U$ and its reverse give $U^{-1}WU$, so the lap has the order of the reply $W$. For the skin a half-turn gives $1/32\to17/32\to1/32$. Returning the size, returning the register and returning the mark are different tests.

**A nonrepeating phase is not by itself a Salem signature.** In the single-contact control the displacement is $b=1/(1+\rho)=\rho^{-3}$, an algebraic irrational (a rational $b$ would make the plastic number $\rho$ rational). Its phase factor $e^{2\pi i b}$ is not just different from the measured Lehmer angles: it is *transcendental*. It is a value of $(-1)^{2b}$, to which the [Gelfond–Schneider theorem](https://mathworld.wolfram.com/GelfondsTheorem.html) applies. More generally, any fixed finite sequence of these two-piece exchanges and their inverses gives an algebraic sum of widths as its displacement. If rational, its phase factor is a root of unity; if irrational, the same theorem applies. Neither is a unit-circle conjugate of a Salem number: such a conjugate is algebraic and cannot be a root of unity since its irreducible polynomial also has a root greater than one.

So returning size need not erase memory, and persistent rotation need not be imposed as an angle. But **none of these return maps generates a Salem phase**. A state-dependent choice of contacts, deformation within a piece, or exchanges that mix several independent continuous coordinates would define a different return map. The argument about sums of widths does not decide its spectrum.

## When the mark decides the next contact

Use the same nine strokes. Start the mark at $x=1/32$ on the longer patch $[0,a)$, with $a=r/(1+r)$ and $b=1-a$ for the expanding golden or plastic setting. Exchange once at that setting on the way out. On its reciprocal stroke, look at the actual mark: if it is outside the long patch, undo the reciprocal exchange; otherwise hold. All other strokes move only the size. Undoing the reciprocal translation gives $-a=b\bmod 1$. The second contact is thus another advance by $b$, **not** the cancellation that an ordinary reciprocal exchange would give. Its *occurrence* is decided by the observation, not by a list of contact times.

Since $0<b<a$, the first contact sends $x$ to $x+b<1$. If $x+b<a$, one contact returns it to the patch. Otherwise the second sends it to $x+2b-1=x+b-a$, also in the patch. At equality the second contact lands exactly at zero. The one-lap map is therefore **translation by $b$ on a circle of length $a$**. In the patch's normalized coordinate the turn is $b/a=1/r$. The size still takes nine strokes per lap, regardless of how many contacts it took. After $n$ laps the number of extra contacts is exactly $\lfloor(x+nb)/a\rfloor$. With the gate disabled the mark turns on the full rim instead.

**A difference that appears only on zooming in.** Ignore the sense of rotation (reversing the chart exchanges a turn $u$ with $1-u$). Before inducing, the two widths are $(a,b)$; afterward they are $(b,a-b)$, sorted again by size. Golden reproduces its original proportions on the very first zoom: $(\phi^{-1},\phi^{-2})$ becomes $(\phi^{-2},\phi^{-3})$. Equivalently $1/\phi=1-b$: the induced normalized motion is the original rotation *reversed*. Among $r>1$, $1/r=1-b$ forces $r^2=r+1$; $1/r=b$ is impossible. Golden is the unique one-zoom match under this rule.

Plastic **cannot** repeat proportions at any later pair of depths of this induction. Subtracting one width and optionally swapping gives a two-by-two integer matrix with determinant $\pm1$. A repeat would make the width vector an eigenvector of the intervening matrix with eigenvalue strictly between zero and one (the total width decreases). That matrix cannot be scalar, since an integer scalar with determinant $\pm1$ has magnitude one. Its eigenvector ratio therefore has degree at most two over the rationals. Inverting the earlier integer steps would give the initial ratio $\rho$ degree at most two as well, contradicting its irreducible cubic. This is a property of this **two-piece first return**, not a denial of plastic self-similarity under its three-piece subdivisions.

Here the timing depends on the mark, but the induced angle in turns is still algebraic. Every finite zoom again uses differences and ratios of algebraic widths. The same Gelfond–Schneider argument above excludes a Salem phase factor at all of them. This settles the observation-triggered first return, not a controller reading other hidden state.

### Does the plastic pair turn return on a smaller copy of its cut?

**The turn returns exactly on a strip. The square's cut does not follow that return, but a three-piece fractal cut does.** Turn the unit torus by $v=(\rho^{-1},\rho^{-2})\approx(0.7549,0.5698)$, the [plastic pair](../../../atlas/core.md#coreturn--even-coverage-from-a-counter), known outside Morph as the R2 sequence. Induce on the strip $D=\{0\le y_1<\rho^{-1}\}$, the planar analogue of the golden patch above. Since $\rho^{-1}+\rho^{-5}=1$, a point with $y_1\ge\rho^{-5}$ re-enters $D$ after one turn and any other point after two. Either way $y_1$ wraps exactly once. The first return is therefore translation by $-e_1$ on the torus $\mathbb R^2/\Lambda$, $\Lambda=\langle e_2,v\rangle$, with $D$ as fundamental domain. The linear map

$$L=\begin{pmatrix}-\rho^{-1}&-\rho^{-1}\\ 1-\rho^{-2}&-\rho^{-2}\end{pmatrix},\qquad Le_1=e_2-v,\quad Le_2=-v,$$

carries $\mathbb Z^2$ onto $\Lambda$; its determinant $\rho^{-1}$ is the area of $D$. It also carries $v$ to exactly $-e_1$. So $y\mapsto Ly\bmod\Lambda$ conjugates the pair turn to its first return on $D$ at every point, half-open edges included. Trace $-\rho$ and determinant $\rho^{-1}$ give $(x-\rho)(x^2+\rho x+\rho^{-1})=x^3-x-1$: the eigenvalues of $L$ are the two complex conjugates of $\rho$, of modulus $\rho^{-1/2}\approx0.8688$. Golden is the one-dimensional case. On the patch $[0,\phi^{-1})$ the same construction gives $L=-\phi^{-1}=\phi'$, the reversal found above.

Every affine conjugacy from the turn to this return has linear part $L$. Another would have linear part $LU$ with $U\in GL_2(\mathbb Z)$ and $Uv\equiv v\pmod{\mathbb Z^2}$. Because $1,\rho^{-1},\rho^{-2}$ are rationally independent, $U=I$.

**Lifts and return times.** Record each return as (turns, wraps of $y_1$, wraps of $y_2$). Golden has two classes: $(1,1)$ on $[\phi^{-2},\phi^{-1})$ and $(2,1)$ on $[0,\phi^{-2})$. Plastic has four rectangles:

| lift | where in $D$ |
|---|---|
| $(1,1,0)$ | $y_1\ge\rho^{-5}$, $y_2<\rho^{-3}$ |
| $(1,1,1)$ | $y_1\ge\rho^{-5}$, $y_2\ge\rho^{-3}$ |
| $(2,1,1)$ | $y_1<\rho^{-5}$, $y_2<2\rho^{-3}$ |
| $(2,1,2)$ | $y_1<\rho^{-5}$, $y_2\ge2\rho^{-3}$ |

The area-weighted averages are $\phi\,(1,\phi^{-1})$ and $\rho\,(1,\rho^{-1},\rho^{-2})$. By Kac's lemma, any domain of the same area gives the same average. The first coordinate alone is the two-piece plastic induction that, as shown above, never repeats. The first row of $L$ mixes $y_2$ into the new $y_1$, and that second coordinate is what lets the planar return close.

**Which reading predicts the next return?** In the plastic strip, read the first coordinate of the return point: below $\rho^{-5}$ wait two turns; at or above it wait one. The original square's wrap label cannot replace this comparison. The preimages of $(\rho^{-5}\pm\rho^{-12},\rho^{-7})$ both wrap in both coordinates, yet the plus point returns in one turn and the minus point in two. The map $L$ carries the dynamics, not the square's axis-parallel cut: its edges become slanted. The replay observes 13 square/return label combinations.

For golden, let $a=1/\phi$ and read the original circle at $y$. On the **interiors**, no wrap predicts one return turn and a wrap predicts two. The two half-open endpoints are exceptions: $y=0$ does not wrap, but its image is zero and takes two turns; $y=1-a$ wraps, but its image is exactly $1-a$ and takes one. The reflection reverses which piece owns each boundary point. It still conjugates the motion there.

**No polygonal cut repeats by translation and scalar dilation alone.** Suppose $L^k(P)=sP+c$ for a polygonal domain $P$. Then $L^k$ permutes the finitely many edge directions of $P$, so some power $L^{km}$ fixes one: it has a real eigenvector. But the eigenvalues $\rho'^n,\bar\rho'^n$ of $L^n$ are never real. If $\rho'^n=\bar\rho'^n$, apply the automorphism of the splitting field that swaps $\rho$ with $\rho'$ and fixes $\bar\rho'$. It exists because the discriminant $-23$ of $x^3-x-1$ is not a square, so the Galois group is $S_3$. It gives $\rho^n=\bar\rho'^n$, and taking moduli, $\rho^n=\rho^{-n/2}$: impossible. The [plastic tile below](#a-cut-the-plastic-pair-turn-does-copy) instead repeats the **first-return dynamics** on three pieces. Compare the tribonacci [Rauzy construction](https://www.numdam.org/item/10.24033/bsmf.1957.pdf) and the plastic [Rauzy–Thurston tiles](../../handbook/arithmetic.md); no discrepancy claim follows.

#### A cut the plastic pair turn does copy

Keep the strip's matrix $L$ and turn $v$. The three lift vectors
$q_1=v-e_2=-Le_1$, $q_2=v-e_1$, and $q_3=v-e_1-e_2$ all read as $v$ modulo $\mathbb Z^2$. Applying $L$ gives $Lq_1=q_2$, $Lq_2=q_3$, and $Lq_3=q_1+q_2$. Read those identities as the words $1\mapsto2$, $2\mapsto3$, $3\mapsto12$, in that order for the last word. Cutting each expanded word at its letter starts gives the compact tile equations

$$
R_1=LR_3,\qquad R_2=LR_1\cup(LR_3+q_1),\qquad R_3=LR_2,\qquad R=R_1\cup R_2\cup R_3.
$$

In the complex chart $1\mapsto q_1$, $\alpha\mapsto q_2$, where $\alpha$ is a complex conjugate of $\rho$, multiplication by $\alpha$ acts as $L$. The only offsets in that chart are $0$ and $1$, or $0$ and $q_1$ in the torus chart. This is the Rauzy fractal for the smallest Pisot substitution studied by [Paul Mercat](https://doi.org/10.1080/10586458.2018.1446063). Here the coordinates, lattice, and first return are checked for the specific Morph turn.

The first-return words below describe the motion **off ties**. At a tie the [closed contact census](plastic/incidence.md) instead lists all incident pieces, including at zero. For the same fold there are three different bulk readings:

- [Letter population](plastic/counts.md#bulk-composition): each substitution multiplies relative squared composition contrast by exactly $\rho^{-3}$.
- [Original exterior](plastic/exterior.md): the area of whole descendant cells touching another original translate tends to zero. The contact graph gives an upper bound, not a measured exponential decay rate.
- [Parent type](../rauzy-tiles.md#how-quickly-does-a-piece-forget-its-parents-type): for marks sampled uniformly by area, the worst total variation distance between two parents' child-type distributions is 1 after one and two folds, then $\rho^{-2}$ after three. It is the type observation that loses information, not the full address.

The [three periodic words](../rauzy-tiles.md#how-fast-do-the-plastic-seams-three-readings-merge) sample the orbit of the origin, not area. For a pair of words, the share of prefix lengths at which their readings differ has a long-run exponential factor between $2.272782/\rho^3$ and $2.272783/\rho^3$ per three folds (about $0.9777$). This is not a bound on the change at each finite fold.

**First return.** On $R_i$ the lifted turn adds $q_i$ off the tile ties: this holds first on labeled prefixes and then maps into $R$ by closure. The base $L(R)$ comprises the three zero-offset children, with the single second-letter child $LR_3+q_1$ outside it almost everywhere. In $R_2$, the two children overlap only on a null set: if $a_i=|R_i|$ and $t=\det L$, then $a_1=t a_3$, $a_3=t a_2$, and $t(a_1+a_3)=a_2$ from $t^3+t^2=1$. Starting from $Lx$ with $x\in R_i$, the word for $i$ adds $Lq_i$ in one, one, or two ticks; only the two-tick word visits the second-letter child. Thus the first return is $L(x+q_i)$ in the tile chart. Off the null ties the chart is single-valued modulo $\mathbb Z^2$, so this is the conjugacy on $L(R)\bmod\mathbb Z^2$, not merely on an abstract lattice.

**Return-time shares.** With $t=\rho^{-1}$, the relative areas of $R_1,R_2,R_3$ are $t^2:1:t$; multiplying all three by $\det L$ leaves their proportions unchanged in the return domain. Conditional on starting uniformly in $L(R)$, the two-tick share is $t/(1+t+t^2)=\rho-1$ and the one-tick share is $2-\rho$. The mean is $\rho$, the reciprocal of the base area, as Kac's lemma requires.

The scaled return is defined almost everywhere: discarding the translates of the null ties under the torus turn gives an invariant full-measure set. The half-open strip above remains an everywhere-defined coordinate model; the closed fractal tiles can share boundary points and this construction does not assign those points a unique itinerary.

**Replay.** Run `cargo run --locked --offline --example salem_exchange -- --planar-return`. The checked [`morph::ring`](../../../../src/ring.rs) supplies exact arithmetic in $\mathbb Z[\phi]$ and $\mathbb Z[\rho]$ without a feature flag. Binary64 only proposes each floor; [the plastic sign test](../../../proofs/weights.md#the-sign-of-a-plastic-integer) checks the side of an integer without forming a norm. The replay asserts:

- the lattice identities, $Lv=-e_1$, and non-real eigenvalues of $L^k$ for $k\le30$;
- the conjugacy at 4,096 orbit points per case, against an independent first-return computation, with every return's lift as tabled;
- the witness pair, and that the square's four pieces do not match the return's four one to one;
- the chart bounds $|\alpha|<7/8$, $\operatorname{Im}\alpha>1/2$ and $5/4<\rho<4/3$;
- every tower level and its endpoint, the area balance, and the return-time shares $2-\rho$ and $\rho-1$;
- the contact certificate: of 3,968 contact states reached from 1,068 seeds, 126 survive dead-end removal, and integer weights up to 2,597 satisfy $Bw\le(79/60)w$.

## Three pieces: do the cuts follow the material?

At unity, exchange three adjacent pieces of widths $(a,b,c)$ that sum to one; the other strokes change only the size. Keep the pieces oriented. Holding the cuts fixed in space is a different operation from moving them with the pieces.

**Cyclic exchange.** If the *cuts follow the labeled pieces*, moving the first piece to the end three times gives `ABC → BCA → CAB → ABC`. Every material mark returns: the three displacements are $-a,-b,-c$ modulo one. If the *cut positions are fixed in the lab*, each lap cuts the newly arrived material at the same coordinates and applies `ABC → BCA` again. The displacement is always $-a$. Equal thirds still return after three laps. Neither morphic triple ever returns exactly under this map, because its $a$ is irrational.

**All six orders.** `ABC` holds. `BCA` and `CAB` rotate the full rim by $-a$ and $+c$. `BAC` rotates just the prefix of length $a+b$ by $b$; `ACB` rotates just the suffix of length $b+c$ by $c$. Points outside that subinterval are fixed. With equal first two golden patches the prefix swap has period two there; the analogous plastic swap has irrational turn $b/(a+b)$. These are translations, not rotations of the individual pieces.

`CBA` is different: it translates the three pieces respectively by $b+c,\ c-a,\ -(a+b)$. It is the **first return to the unit interval of a rotation on a longer circle**. Give that circle length $L=1+b$ and rotate by $s=b+c$. An $A$ or $C$ point lands back in $[0,1)$ in one step. A $B$ point lands in $[1,L)$ and takes a second step, giving $2s-L=c-a$. This constructs the map even at the half-open cuts. Those are steps of the mathematical representation, not extra physical contacts or equal elapsed times.

For the golden triple put $t=1/\phi$. Its widths are $(t^2,t^2,t^3)$, giving $s/L=t/(1+t^2)=1/\sqrt5$. For the plastic triple put $t=1/\rho$; the widths are $(t^3,t^4,t^5)$, $s=t^2$ and $L=(a+b)+(b+c)=t+t^2$. The normalized turn is therefore **$t/(1+t)=t^3=a$**, exactly the width of the *first* plastic piece. This equality follows from the cuts; it was not used to move the mark. Both inducing angles are irrational in turns, so neither reversal has a periodic material point: a return after $n$ laps would give a return in between $n$ and $2n$ steps of the larger irrational rotation. The equal-thirds control, by contrast, swaps the outer thirds and fixes the middle.

**Which phase has actually been ruled out?** On the larger circle $s/L$ is algebraic, so its phase factor is not a Salem conjugate. On the original unit interval something stronger happens for the reversal. Suppose a continuous complex reading $f$ advances by a fixed unit factor $\mu$ each lap, $f(Tx)=\mu f(x)$. As $x$ approaches the cut $a+b$ from the left, $Tx$ approaches $b+c$. At the cut itself, $Tx=0$. Continuity forces $f(b+c)=f(0)$. But $T(0)=b+c$, so $(\mu-1)f(0)=0$. The orbit of zero is dense: it visits precisely the successive returns of a dense irrational rotation to this interval. If $f(0)=0$, continuity then forces $f$ to vanish everywhere. Otherwise $\mu=1$ and density makes $f$ constant. Thus **no nonconstant continuous reading of the reversed rim advances by a single phase per lap** for either morphic triple. A discontinuous or merely measurable reading need not respect that seam argument. [Almost-everywhere weak-mixing results](https://annals.math.princeton.edu/2007/165-2/p07) do not decide an individual algebraic triple.

[Looking for a clock once per return](../reversal-spectrum.md) extends the seam test to measurable readings: the golden reversal is weakly mixing for normalized length; the plastic case remains open.

[Reversing the odds rather than the motion](../reciprocal-rims.md) changes that verdict: reciprocal golden has only two- and three-lap orbits under `CBA`, at the same mean absolute movement per lap as forward golden. Reciprocal plastic remains aperiodic.

## Can a local exchange generate a Salem phase without supplying the phase?

**Yes, if the quantities exchanged are signed deviations and the neighbors form a particular tree.** Start with a single mark at a tip. Extending one arm by one vertex changes a 30-lap exact return into linear drift; extending it once more gives Lehmer's growing mode *and* four undamped oscillations. The geometry changes, not the local update.

**What moves.** On the tree $Y_{2,3,r}$ the arms have 1, 2 and $r-1$ edges. First update the color containing the hub, then the other color. At site $i$ replace $x_i$ by $s_i-x_i$ for neighbor sum $s_i$. No neighbors update simultaneously; each half-round is an involution. Reversing the color order undoes a lap.

**Why the transition is there.** The integer form $Q(x)=\sum_i x_i^2-\sum_{i\sim j}x_ix_j$ (one term per undirected edge) is invariant at every update: its only changing terms are $x_i^2-s_ix_i$, unchanged by $x_i\mapsto s_i-x_i$. To see what arm length changes, fix the hub at $z$ and put a zero just *beyond* each tip for this calculation. Twice $Q$ is the sum of squared differences along these extended arms **minus $z^2$**. Each arm minimizes that sum by taking equal steps from $z$ to zero. The minimum of $2Q$ is therefore $z^2(1/2+1/3+1/r-1)$. For $r<6$ the form is positive definite; for $r=6$ it has a null direction; for $r>6$ it is indefinite. This explains how arbitrarily large deviations can coexist with fixed $Q$; it does not on its own identify their frequency or growth rate.

The characteristic polynomial is the [star-ladder law](../../../math/ladder/star.md#balance-the-dual-pair-rotation-unity-salem):

$$ (t-1)\det(tI-M_n)=t^{n-2}(t^3-t-1)+(t^3+t^2-1). $$

Here $M_n$ is the lap on $n$ vertices. The cubic on the right also defines the plastic number; it occurs in this **polynomial check**, not in a reflection or an edge weight. See [Gross, Hironaka and McMullen, *Cyclotomic factors of Coxeter polynomials*, §1 and Table 2](https://people.math.harvard.edu/~ctm/papers/home/text/papers/en/en.pdf). At $r=7$ the computed polynomial is precisely $L$ from the first section, irreducible with the real reciprocal pair $\lambda,1/\lambda$ and four unit-circle conjugate pairs. At $r=8$ the additional factor is $t+1$. [McMullen, *Coxeter groups, Salem numbers and the Hilbert metric*, §7](https://people.math.harvard.edu/~ctm/papers/home/text/papers/cox/cox.pdf) identifies the $Y_{2,3,7}$ Coxeter element with this spectrum. This is a classical construction, not a new minimum claim about Salem numbers.

**Limit of the analogy.** The signed levels are not parcels: a lone positive mark can turn negative, and their sum is not the invariant. The growing and contracting modes preserve an *indefinite quadratic form*, not a positive inventory. The arms, the neighbor couplings and the order of contact were supplied as geometry. Nothing in the nine reciprocal settings dictates them; the unmodified nine-stroke restacking still yields a half-turn. No kernel change.

### Does the rank-ten tick select a rational \(3+1\) sector?

No. The characteristic polynomial of the \(Y_{2,3,7}\) lap \(M\) is Lehmer's irreducible degree-ten polynomial, with eigenvalue \(\lambda>1\) as above. For every \(k>0\), \(\lambda^k\) has degree ten by the [Salem power property (Smyth, Lemma 2)](https://arxiv.org/html/1408.0195v3#S2). Its minimal polynomial therefore fills the characteristic polynomial of \(M^k\). A proper nonzero invariant rational subspace would factor that polynomial into the characteristic laws of the restriction and the quotient. The same conclusion holds for negative \(k\), since invariance under an invertible operator in finite dimension implies invariance under its inverse. The identity power \(k=0\) is excluded.

Nor do the **proper simple-root subdiagrams** have Lorentzian signature. Every connected one is a path or a star with shortened arms. Paths are positive definite. Among proper three-arm truncations, the smallest value of \(1/p+1/q+1/r-1\) is 0 at \(Y_{2,3,6}\): shortening the longest arm by one increases the reciprocal sum by the least amount. The full star has pivot \(-1/42\) and determinant \(-1\); its arms are positive definite, so the even unimodular form has signature \((9,1)\), denoted \(II_{9,1}\).

**An integral \(3+1\) lattice does exist.** Let \(h\) be the affine null root of \(Y_{2,3,6}\), with hub 6 and entries along the three arms \((3),(4,2),(5,4,3,2,1)\). Extend by zero on the new long tip \(e\). Then \(h^2=0\), \(h\cdot e=-1\), and \(e^2=2\). Thus \(h,h+e\) give an integral null pair of mutual product \(-1\). Both are orthogonal to the two shorter tips, which have square 2 and are orthogonal to one another. Their span is an integral \(3+1\) sublattice, but neither a simple-root sector nor invariant under a nonzero power of the tick.

Over the **reals** the reciprocal pair spans a \((1,1)\) plane, and adjoining any one of the four real rotation planes does give an invariant \((3,1)\) space. This is a selection of spectral planes, not a rational lattice reduction. Future null rays in the full \((9,1)\) form give \(S^8\) after fixing the time component; those in a selected real \((3,1)\) space give \(S^2\). A matching sphere dimension does not supply a physical spacetime, qubit operations or a Born probability rule.

Replay `cargo test --locked --offline --features experimental --example pump_entry rank_ten_light_cone` for all proper principal minors (66 connected diagrams, only the affine truncation singular among them), the full characteristic law and the explicit sublattice Gram matrix.

### How does inversion carry a translation to the other chart?

In \(\mathbb R^d\) write a conformal vector as \((X,u,v)\) with form \(Q=|X|^2-uv\). A finite point \(x\) is the null ray \([x,1,|x|^2]\), brackets denoting equality up to positive scale. Zero is \([0,1,0]\) and infinity \([0,0,1]\). In the future half of the cone, \(u+v>0\); the read \((2X,v-u)/(u+v)\) has unit norm and identifies the projective cone with \(S^d\).

Inversion \(I(X,u,v)=(X,v,u)\) swaps the zero and infinity rays; on nonzero finite points it gives \(x/|x|^2\). Translation by \(a\) is linear before the chart read:
\[
  T_a(X,u,v)=(X+ua,\ u,\ v+2a\cdot X+u|a|^2).
\]
Expanding \(Q\) verifies preservation for every vector, not just null rays. The inversion is a reflection in the line spanned by \((0,1,-1)\), which has positive square; it does not invert time. The conjugate is
\[
   K_a=I T_a I:\quad
   (X,u,v)\mapsto (X+va,\ u+2a\cdot X+v|a|^2,\ v).
\]
Its inverse is \(K_{-a}\). On the finite chart read it as
\[
    x\mapsto\frac{x+a|x|^2}{1+2a\cdot x+|a|^2|x|^2}.
\]
For \(a\ne0\) the denominator vanishes only at \(-a/|a|^2\), whose image is the infinity ray, not a division error. Infinity lands at \(a/|a|^2\) and zero stays fixed. For \(a=0\) the map is the identity on the entire sphere. With integer \(a\) these operators and their inverses preserve \(\mathbb Z^d\oplus\mathbb Z^2\) in **these coordinates**; a rational point \(n/d_0\) has the integer representative \((d_0 n,d_0^2,|n|^2)\). Integrality here is not an embedding of this lattice into the rank-ten tick lattice.

For \(d=2\), the boost plane plus one full rotation plane of the rank-ten tick supplies a real invariant \((3,1)\) sector and its \(S^2\), but the chosen \(K_a\) is an additional operation, not the tick. For \(d=3\), adjoining a line from a second rotation plane gives a \((4,1)\) chart with \(S^3\); the tick moves the line out of that sector. Including the full second plane restores invariance but gives \(S^4\). The six coordinate-plane rotations of \(\mathbb R^4\) span the skew-symmetric \(4\times4\) matrices, the infinitesimal generators of \(SO(4)\) on the round \(S^3\). Six counts generator directions, not components used to assemble \(S^3\). None of these chart operations gives a rational tick-invariant four-register reduction.

Run `cargo test --locked --offline --features experimental --example pump_entry conformal_chart` for the finite formulas, inverse, null-form and infinity cases on both spheres.

### Do two or three ideal directions determine a centre?

**Two leave a whole axis.** Use the chart above and curvature \(-1\). A future timelike vector \(W=(X,u,v)\) represents the interior point
\[
   (x,h)=(X/u,\sqrt{-Q(W)}/u).
\]
Its unit representative is \(W/\sqrt{-Q(W)}\). Put the endpoints at zero and infinity. The positive sum \(a(0,1,0)+b(0,0,1)\) has height \(\sqrt{b/a}\), a signed distance \(\tfrac12\log(b/a)\) from height one. The boost \((X,u,v)\mapsto(X,e^{-s}u,e^s v)\) fixes both rays and multiplies every height on that axis by \(e^s\). No interior point is fixed. In the frame boosted along with the sum, its spatial coordinate \((X,(v-u)/2)\) is zero again. The observer at rest sees it move. Neither zero is the cone vertex, which represents no ray.

Mark two **finite** heights 1 and 9 on this axis instead. Integrating \(dh/h\) puts the midpoint at the geometric mean 3, not the coordinate harmonic mean \(9/5\). Inversion exchanges heights and reciprocals, turning a harmonic mean into an arithmetic one. The marks supply data the endpoints lacked. Compare [two points at equal height](../../../math/leech/octad.md#which-pairs-have-the-same-distance-but-different-centres).

**Three distinct directions suffice.** Write \(d_{ij}=-2r_i\cdot r_j>0\) for future null representatives. Form \(b_i=d_{jk}r_i\) cyclically, \(P=d_{12}d_{23}d_{31}\), and \(W=b_1+b_2+b_3\). Independent positive changes of scale multiply each term by the same product. Every off-diagonal pairing is \(-P/2\), so \(Q(W)=-3P\). In the frame of \(U=W/\sqrt{3P}\), the **weighted** rays have equal energy \(E=-U\cdot b_i=\sqrt{P/3}\). Their unit bearings \(b_i/E-U\) sum to zero and have pairwise dot product \(-1/2\): three phases at \(120^\circ\), even for asymmetric input.

In their span, equal energies force equal coefficients of the \(b_i\) by the same pairing matrix. Future unit normalization then gives just \(U\). Equivalently, any observer seeing the three bearings sum to zero lies in their span, sees angles of \(120^\circ\), and hence has equal positive energies since all three pairings agree. If two directions coalesce, \(W\) becomes null along that ray; if all coincide it vanishes. Neither gives an interior centre.

**Complex boundary, real hyperbolic space.** For \(0,\infty,z\) with \(z\ne0\), the standard lifts give \(W=(z,2,2|z|^2)\). The point is
\[
    (z/2,\ \sqrt3\,|z|/2).
\]
A nonzero complex multiplier \(k\) acts by \((X,u,v)\mapsto(kX,u,|k|^2v)\), scaling the form by \(|k|^2\). Dividing this map by \(|k|\) gives a Lorentz isometry. Thus a loxodromic step turns and dilates the horizontal position while multiplying the height by \(|k|\). For \(z=3+4i,\ k=2+i\) the new horizontal position is \((2+11i)/2\) and height grows by \(\sqrt5\). Complex notation describes two real coordinates, not complex hyperbolic geometry. These are arbitrary directions, not assumed lattice eigenrays. Compare [forward bundles with prescribed energies](../spiral.md#can-the-sum-stand-still-while-every-ray-moves-forward).

Exact integer controls: `cargo test --locked --offline --features experimental --example pump_entry conformal_chart`.

### When does an unexpected local jump reach the hub?

Inject +1 once at the long tip of $Y_{2,3,7}$ just before updating its neighbors. Subtract the untouched trajectory. Along the unique path to the hub, the first nonzero difference is copied across one edge per half-round: before that arrival both the previous site value and its other neighbors have difference zero. The hub six edges away thus sees zero through round five and +1 in round six. This is a causal delay for this schedule, not a conserved parcel.

**Surprisal belongs to an observer with a forecast.** Before the trial, declare a synthetic probability $p$ that the tip jumps by +1 rather than 0. The hub predicts whether it will differ from baseline at round 6. The same realized jump costs an uninformed observer $-\log_2 p$: **3 bits** at $p=1/8$, **1 bit** at $p=1/2$, with identical motion. Scoring *both* possible outcomes against the stated law gives expected losses **0.543564** and **1** bit per trial. A reliable direct message sent after the source event but before round 6 reduces the hub's loss to zero; it costs one transmitted bit on **every** trial. At a price of one loss-bit per transmitted bit, that separate channel loses in the rare-event case and ties in the balanced case. Without a faster channel, the receiver cannot claim that advance notice. Ignoring the change does not change the truth being scored; forwarding it does not create a second independent surprise.

## What can a returned radius leave on an internal length register?

Take two points $r(1,0)$ on the same ray, with $r=1/2$ or $2/3$. Apply the **same** lap $r\to2r\to r$. The direction reading is `(1,0)` throughout. The final radius distinguishes the two starting points, but cannot distinguish either lap from doing nothing at that point. An instrument that accumulates **signed** radial travel also reads zero after either lap.

Now put one marker at the inner end of a rail of length 1. Couple **absolute** radial travel to equal marker travel on both strokes. At either end the marker reflects; its position $x$ and heading are carried, not reset. The mechanism supplies a length standard and a one-way drive, not a turn angle. In the unfolded rail coordinate $u=x$ when heading outward and $u=2-x$ when heading inward, reflection is straight travel modulo 2. The two strokes each contribute $r$, so the one-lap update is $u\mapsto u+2r\bmod 2$. The phase in turns is $r\bmod 1$, **relative to this rail**. Changing the rail length to $L$ changes it to $r/L\bmod 1$. With a signed reversible drive the two translations cancel instead.

For example, applying the displayed rotation from `(0, outward)`, radius $1/2$ ends at `(1, inward)` and first returns on lap 2; $2/3$ ends at `(2/3, inward)` and returns on lap 3. Position alone misses a distinction: $4/3$ ends at the same $2/3$ but heads **outward**. Even reading both registers loses absolute distance: $3/2$ is indistinguishable from $1/2$ at every lap boundary. For reduced rational $r/L=p/q$, the full marker state returns exactly after $q$ laps by the translation formula, not by a near-return test.

Unlike the [signed neighbor tree](#can-a-local-exchange-generate-a-salem-phase-without-supplying-the-phase), this carries a single nonnegative parcel and does not generate a Salem spectrum. Unlike the [fixed-cut rim](../reciprocal-rims.md), its memory comes from path length relative to an internal standard, not from the cut widths. Removing the marker or undoing its displacement removes the effect. A radial projection alone has gained no sensor.

## Can a second rail change what a plastic drive reaches?

Yes. Put two parallel rails of $L$ edges between held endpoints and join the rails at every interior section. Hold both left endpoints at zero and prescribe the two right amplitudes $b$. This is a **driven** comparison: in the alternating-color reflection rule, give each site on its active half-step a value proportional to $r^t$. The interior amplitudes $u_j$ then satisfy

$$
(\mu I-A)u_j=u_{j-1}+u_{j+1},\qquad
\mu=r+r^{-1},\qquad
A=\begin{pmatrix}0&1\\1&0\end{pmatrix},
\qquad u_0=0,\quad u_L=b.
$$

The left read is the incident pair $u_1$, not an update to the held endpoints. Eliminating one interior section at a time gives the matrix fraction $H_0=0,\ H_j=(\mu I-A-H_{j-1})^{-1}$ with $u_j=H_j u_{j+1}$. This is the single-rail fraction with two retained amplitudes. The displayed elimination assumes invertible pivots; the endpoint formulas below also show directly when the full boundary problem is nonsingular.

**Same drive rate, two spatial laws.** In the sum and difference channels $A$ acts by $+1$ and $-1$. Write $a_\pm=\mu\mp1$ and $D_0(a)=1,\ D_1(a)=a,\ D_k(a)=aD_{k-1}(a)-D_{k-2}(a)$. Each fraction in a channel is $D_{j-1}(a)/D_j(a)$, so their product telescopes to the gain $1/D_{L-1}(a)$. Advancing from $u_0=0$ proves the same formula even if an internal pivot vanished. A single-rail input is half of each channel, so the two gains cannot be replaced by one attenuation. For $L=2,\ \mu=5/2$, the gains are $2/3$ and $2/7$; input $(1,0)$ reads $(10/21,4/21)$. The [exact joined example](../../../../examples/pump_entry/joined.rs) checks these fractions against direct solves on the original two-rail graph, also with the rail links removed.

At the plastic rate $r=\sqrt{\rho}$, we have $2<\mu<3$. The difference channel has $a_->3$, so its spatial root $0<q<1$ gives gain $(1-q^2)q^{L-1}/(1-q^{2L})$, which decays exponentially. Removing the rail links gives $a=\mu>2$ on *both* rails and both decay. But the connected sum channel has $a_+=2\cos\theta\in(1,2)$, and its gain is $\sin\theta/\sin(L\theta)$.

The plastic sum channel has **no exact pole at any finite length**, yet arbitrarily large signed gains along finite subsequences. Indeed $\mu^2=\rho+\rho^{-1}+2=\rho^2+\rho+1$. At a nonreal plastic conjugate $\beta$ the imaginary part of $\beta^2+\beta+1$ is $(1-\rho)\operatorname{Im}\beta\ne0$. If $\theta/\pi$ were rational, $\mu=1+2\cos\theta$, and hence $\mu^2$, would be totally real. So $\theta/\pi$ is irrational: the denominator never vanishes but comes arbitrarily close to zero. For an exact pole control, set $\mu=2$ and $L=3$. Then $a_+=1$ and $D_2(1)=0$; the two interior sections can carry the same nonzero sum amplitude with both ends held at zero.

These are stationary gains for a prescribed drive on **finite** bridges, not signals traveling from infinity. A large gain near a pole is sensitive to uncertainty in the drive parameter $\mu$. A fixed additive error on the final reading alone does not cap the gain. Nor is the unloaded plastic rate the loaded ladder's autonomous growth law: the long free ladder has adjacency band up to $3$ (it is the one-rail band shifted by $+1$ in the sum channel). The opposite channel behavior is what the two-amplitude fraction retains.
