# One pump law for both families

The forward and reciprocal pumps lie on the axes of one family. Reverse the law, then multiply the two polynomials: the product folds into a cubic in $y=x+1/x$. Its value at $2$ is minus the square of the original law’s value at unity. That square loses a sign; the sign tells us which way to unfold. See [`experimental::unified`](../../../src/experimental/unified.rs) and [DIAL.UNIFY](../../atlas/dial.md#dialunify--one-law-two-coefficients).

## One law, two coefficients

For signed coefficients $(a,b)$ write

$$L_{a,b}(x)=x^3+ax^2+bx-1.$$

**Which signs?** Copy $(a,b)$ from the polynomial into `UnifiedLaw::new`. The companion’s direct and inverse traces are $(-a,b)$. Inside the fold, the drives $(p,q)=(a,-b)$ make reversal a swap and reduce five minus signs to two in the three trace coefficients and two rest margins. [Where the signs change](#where-the-signs-change)

The [pump drive](../pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) selects the forward axis $a=0$ or the reciprocal axis $b=0$. A **rest** is a [zero of the law](https://dlmf.nist.gov/3.8.i), independent of the iteration: at $(-3,3)$ unity is a triple zero, yet the unsimplified Newton tick $x-L/L'$ is undefined there. Reversing the coefficients and restoring the leading one gives

$$x^3L_{a,b}(1/x)=-L_{-b,-a}(x).$$

Each root $r$ of one law gives a root $1/r$ of the other. The roots multiply to 1, and since $L(0)=-1$ and $L(x)\to\infty$ as $x\to\infty$, every law has a positive root. At $(1,-2)$ the heptagon law $x^3+x^2-2x-1$ has roots $2\cos(2\pi k/7)$ for $k=1,2,3$, the first about $1.24698$.

**Root sums.** By Vieta, $a=-\sum r_i$ and $b=\sum_{i<j}r_ir_j=\sum 1/r_i$. On the forward axis the rests sum to zero, so $\sum r_i^2=-2b$: when all three are real, $-b$ is half their moment of inertia about the centroid. On the reciprocal axis the inverses sum to zero. The axes meet at $x^3-1$, whose rests are the cube roots of unity.

## Fold a law and its reversal into a trace cubic

With $y=x+1/x$ the palindromic product of the two laws becomes one cubic:

$$L_{a,b}(x)\,L_{-b,-a}(x)=x^3\,T(x+1/x),\qquad T(y)=y^3+(a-b)y^2+(-ab-a+b-3)y-\big((a+1)^2+(1-b)^2\big).$$

Its roots are $r+1/r$ over the roots of $L_{a,b}$. Reversal fixes $T$. At $a=0$ this is the [forward trace](../pump.md#close-the-dual-pair-on-the-sphere). Substitution gives

$$T(2)=-(a+b)^2,\qquad T(-2)=-(a-b-2)^2,\qquad T'(2)=(a+3)(3-b),\qquad T''(y)=6y+2(a-b).$$

Thus $2$ is a root exactly on the balance line $a+b=0$, and $-2$ exactly on $a-b=2$.

### Which reader keeps a folded history?

**Six words, and the top coefficient keeps all of them.** The fold halves the law, not a history. Put $R=\mathbb Z[y]/T$. Sending $y$ to $x+1/x$ maps $R[x]/(x^2-yx+1)$ onto $\mathbb Z[x]/(L_{a,b}L_{-b,-a})$: the product's constant term is $1$, so $x$ is a unit there. Both sides are free of rank six over $\mathbb Z$, so the map is an isomorphism. On the basis $1,x$ write a state as $-s_{n-1}+s_nx$. A tick multiplies by $x$, and $x^2=yx-1$ turns it into $-s_n+s_{n+1}x$ with $s_{n+1}=ys_n-s_{n-1}$ over $R$: a two-slot recurrence. Each slot holds three integer words on $(1,y,y^2)$, so a history holds six. The three trace coefficients save memory only for the law.

Read $c_n$, the $y^2$ coefficient of $s_n$. Since $s_{n-1}+s_{n+1}=ys_n$, five reads centered on $n$ give the top coefficients of $s_n$, $ys_n$ and $y^2s_n$:

$$m=(c_n,\ c_{n-1}+c_{n+1},\ c_{n-2}+2c_n+c_{n+2}),\qquad s_n=(m_2+Am_1+Bm_0)+(m_1+Am_0)\,y+m_0\,y^2,$$

where $T=y^3+Ay^2+By+C$. The inverse is unit triangular. Six consecutive reads $c_{n-2},\dots,c_{n+3}$ return both slots $s_n,s_{n+1}$, so the map from six words to six reads has an integral inverse and determinant $\pm1$. It is exact modulo every integer, and nothing about the roots enters, repeated roots included. The reads obey the sextic $L_{a,b}L_{-b,-a}$.

**The trace pays the trace discriminant once per slot.** The same centered sums of the algebra trace $\operatorname{tr}_{R/\mathbb Z}$ give $Gs_n$, where $G_{ij}=\operatorname{tr}(y^{i+j})$. Its determinant is

$$\operatorname{disc}T=(a+b)^2\operatorname{disc}L_{a,b},$$

because $r_i+1/r_i-r_j-1/r_j=(r_i-r_j)(1-r_k)$ when $r_ir_jr_k=1$, and $\prod_k(1-r_k)=L_{a,b}(1)=a+b$.

Taking centered sums at $n,n+1$ is unimodular: keep the two central reads, then recover the next pair and the outer pair by subtraction. This turns the six-read map into $\operatorname{diag}(G,G)$. If $\operatorname{disc}T\ne0$, every attainable integer tape determines **one** history. The index $(\operatorname{disc}T)^2$ counts cosets of the attainable tapes in $\mathbb Z^6$, not possible histories. If $\operatorname{disc}T=0$, the image has infinite index and distinct histories can agree forever: at $(-4,4)$, $(y-2)(y-3)$ in either slot reads zero at every tick.

**At plastic the integer image has index $23^2=529$, but reduction modulo 23 hides two directions.** Here $\operatorname{disc}T=-23$ and

$$G=\begin{pmatrix}3&-1&9\\-1&9&2\\9&2&29\end{pmatrix},\qquad G\,(3,-5,1)^{\mathsf T}=23\,(1,-2,2)^{\mathsf T},\qquad yg\equiv-6g\pmod{23}$$

for $g=3-5y+y^2$. The leading $2\times2$ minor is $26$, so modulo 23 each block has rank two and kernel spanned by $g$. Multiplication by $y$ preserves that line: starting with $g$ in either slot gives zero trace at every tick modulo 23. The top coefficient still reads both states exactly. Replay: `cargo test --locked --offline --features experimental --lib folded_history`.

## Enter from unity

Take $a>-3$ and $b<3$. Then $T''(y)=6y+2(a-b)>0$ for $y\ge2$, because $6y\ge12$ and $2(a-b)>-12$. So $T'$ increases on $[2,\infty)$ from $T'(2)=(a+3)(3-b)>0$, and $T$ is increasing and convex there. Since $T(2)\le0$, $T$ has exactly one root $y^*\ge2$.

Start Newton's method at $y=2$. The first landing is exact:

$$y_1=2-\frac{T(2)}{T'(2)}=2+\frac{(a+b)^2}{(a+3)(3-b)}.$$

A convex function lies above its tangent, so $T(y_1)\ge0$ and $y_1\ge y^*$. From any $y>y^*$ in this region the step moves left without passing $y^*$. The iterates therefore decrease monotonically to $y^*$, and no denominator vanishes. Forward plastic at $(0,-1)$ lands at $25/12$, then $2.0796033$, $2.0795956235$, and reaches $\rho+1/\rho=2.079595623491439$ on the fourth step. The heptagon law at $(1,-2)$ lands at $2.05$ and settles at $2.0489173395$.

Outside the quadrant the argument fails, and the question changes too. At $(a,b)=(-4,4)$ the law is $(x-1)(x^2-3x+1)$, with three positive roots $1$, $\varphi^2$ and $\varphi^{-2}$, and $T=(y-2)(y-3)^2$ has two roots at or above 2. "The law's positive rest" no longer names one number. [`UnifiedLaw::rest`](../../../src/experimental/unified.rs) refuses unless $a>-3$ and $b<3$.

## Read the rest back: the label the fold forgets

Unfold $y^*$ into its pair:

$$x=\frac{y^*+s}{2},\qquad \frac1x=\frac{2}{y^*+s},\qquad s=\sqrt{(y^*-2)(y^*+2)}.$$

The law and its reversal share $T$ but have opposite values at unity. When $L_{a,b}(1)=a+b<0$ the positive rest is $x>1$; when $a+b>0$ it is $1/x<1$; at zero it is unity. Plastic and its reciprocal read $\rho$ and $1/\rho$ from the same $y^*$. Supersilver $(-2,0)$ reads $2.2056\ldots$, the reciprocal of the forward rest at $(0,2)$.

Near unity the readout inherits the square-root branch point of the unfolding: an error $\delta$ in $y^*$ moves $x$ by about $\delta/(2\sqrt{y^*-2})$. The coefficients are inputs, so the label itself is never in doubt; only the size of $x-1$ loses relative precision.

**Up or down reads the same way.** The plastic ladder's rungs blend the two laws at drive one by a delay: $B_n=x^nF+R=(x-1)E_{n+2}$ with $F=x^3-x-1$ and $R=x^3+x^2-1$. Climbing one rung is the same move every time: $B_{n+1}-xB_n=(1-x)R$, the reversed law times the unit closure. The rung's value at unity, $E_N(1)=9-N$, reads rank just as $L_{a,b}(1)=a+b$ reads side, by the same mechanism: a monic law negative at unity has a root above it. What that value tells about the rung, what it cannot tell and which sign it is: see the [readout card](../ladder/star.md#readout-card-rotate-lock-or-grow).

The constant term is $\pm1$, so the radius is never below 1. [`StarLadder::unity`](../../../src/experimental/star.rs) and `regime` read every rung of every short-arm ladder; on arms $(1,2)$, rung $c$ is $E_{c+4}$. The test checks every $N$ from 3 to 40. It compares the value at unity, the Cartan determinant and the slope of the blend, and checks the step identity. Each finite or locked rung divides $(x^{360}-1)^2$. Test: `cargo test --locked --offline --features experimental --example pump_entry up_or_down`.

For the two readings side by side, see [HARM.REFLECT](../../atlas/harm.md#harmreflect--reflections-among-neighbors): the coefficient sum selects the side of unity, while the signed Cartan determinant selects the kind of motion on the rung.

## The balance line

**One rest leaves a line of laws.** For any real root $x$, divide $L_{a,b}(x)=0$ by $x\ne0$. Substitution into the polynomial derivative gives

$$b=1/x-x^2-ax,\qquad L'_{a,b}(x)=2x^2+ax+1/x.$$

Thus the rest and **polynomial slope** determine $a$, then $b$. No iteration is involved. At $x=1$ the slope is $a+3$ and the line is $b=-a$. Along it the law and the trace cubic factor:

$$L_{a,-a}(x)=(x-1)\big(x^2+(a+1)x+1\big),\qquad T(y)=(y-2)(y+a+1)^2.$$

For $a>-3$ the rest is exactly unity. The other pair has trace $-(a+1)$. For $-3<a<1$ that pair turns on the unit circle with $2\cos\theta=-(a+1)$. At $a=1$ it is the double root $-1$, and for $a>1$ it is a negative real pair. At $a=-3$ all three roots meet at unity. For $a<-3$ unity is still a root, but the pair is positive with trace $-(a+1)>2$, so unity is not the largest rest.

Near the line at fixed $a>-3$, the distance from unity is linear in the imbalance:

$$y^*-2\approx\frac{(a+b)^2}{(a+3)(3-b)},\qquad x-1\approx\frac{|a+b|}{a+3}.$$

At $a=0$, $b=-10^{-4}$ the rest is about $1+3.33\times10^{-5}$.

## The Hessian: one hidden turn of the rests

Every law carries a quadratic companion, its Hessian:

$$H_{a,b}(x)=(a^2-3b)x^2+(9+ab)x+(b^2+3a).$$

Five identities hold exactly. Each follows by expanding, and the third is the first at a rest, where $L=0$:

$$4L'^2-6LL''=4H,\qquad x^2H_{a,b}(1/x)=H_{-b,-a}(x),\qquad H(r)=L'(r)^2\ \text{at every rest } r,$$

$$\operatorname{disc}H=-3\Delta,\quad \Delta=a^2b^2+4a^3-4b^3-18ab-27,\qquad H(1)=P^2-PQ+Q^2,\quad P=a+3,\ Q=3-b.$$

The first makes $4H$ the radicand of Laguerre's method [below](#a-tick-that-is-its-own-mirror). The second says that reversing the law reverses $H$, coefficient by coefficient. $\Delta$ is the law's discriminant; at $a=0$ it is the $-4b^3-27$ of [the dial's three-cycle](../../proofs/pump/swap.md). The last is the norm $\lvert P+Q\omega\rvert^2$ with $\omega=e^{2\pi i/3}$ (an Eisenstein norm for integral coefficients), so it is positive everywhere except at the cusp $(a,b)=(-3,3)$, where the law is $(x-1)^3$.

**What $H$ marks.** When the three rests are distinct, $H$ has two distinct roots $h_1,h_2$ and, by Sylvester's theorem on binary cubics, $L=U(x-h_1)^3+V(x-h_2)^3$ for two constants $U,V$. In the chart $z=(x-h_1)/(x-h_2)$ the law therefore reads $z^3=-V/U$. Its three rests are the three cube roots of one number, the turn $z\mapsto e^{2\pi i/3}z$ permutes them, and that Möbius turn of $x$ fixes exactly $h_1$ and $h_2$. When $\Delta>0$ the law has three real rests, $h_1,h_2$ are a conjugate pair, and the turn is a real 120° rotation of the extended real line. When $\Delta<0$, as for plastic, $h_1,h_2$ are real, the real rest is the real cube root and the complex pair are its turned copies: Cardano's formula, read in this chart. For forward plastic $H=3x^2+9x+1$ with roots $(-9\pm\sqrt{69})/6\approx-0.1156,\,-2.8844$.

## The turn in closed form: plastic turns over $\mathbb Q(\sqrt{-23})$

With $H=Ax^2+Bx+C$ and $\Delta=(4AC-B^2)/3$, the turn is

$$\tau(x)=\frac{(\sqrt\Delta-B)\,x-2C}{2A\,x+B+\sqrt\Delta}.$$

**Proved.**

1. Its fixed points solve $2(Ax^2+Bx+C)=0$: they are the Hessian roots. When $\Delta\ne0$ no Hessian root is a rest, since $H(r)=L'(r)^2\ne0$ at a simple rest.
2. Its matrix has trace $2\sqrt\Delta$ and determinant $4\Delta$. So trace² = det, and the matrix cubed is the scalar $-(2\sqrt\Delta)^3$. The matrix itself is not scalar, since $A=B=C=0$ would force $\Delta=0$. Hence $\tau$ has order exactly 3.
3. $(2Ax+B+\sqrt\Delta)^3\,L(\tau(x))=-(2\sqrt\Delta)^3\,L(x)$. Write each entry as $x+ys$ with $s^2=\Delta$ substituted. Each coefficient of the difference then has degree at most 10 in each of $a,b$. The unit test finds it zero, by exact arithmetic, at all $13\times13$ points in $[-6,6]^2$, so it vanishes for all coefficients. Thus $\tau$ maps rests to rests. It fixes none and has order 3, so it cycles them.
4. The entries lie in $\mathbb Q(a,b)(\sqrt\Delta)$. A field automorphism fixing $\sqrt\Delta$ permutes the three rests evenly and keeps $\tau$; one negating $\sqrt\Delta$ reverses their order and exchanges $\tau$ with its distinct inverse. This gives the [rationality test and classification](#every-rational-turn-is-a-line-law-moved).
5. **Orientation.** For any rest $r$, $V=(r-\tau r)(\tau r-\tau^2r)(\tau^2r-r)=-\sqrt\Delta$. Here $V$ is the Vandermonde determinant of the three vectors $(1,r,r^2)$, and $V^2=\Delta$ is the classical identity. The sign: $V/\sqrt\Delta\in\{\pm1\}$ does not depend on which rest starts the cycle. It varies continuously on the complex surface $s^2=\Delta(a,b)$, $s\ne0$, which is connected because $\Delta$ is not a square (at $a=0$ it is $-4b^3-27$). At plastic it is $-1$. The unit test also checks it at 64 real coefficient pairs.

### Why plastic's turn is not rational

**Oriented volume.** The plastic step on $(v_n,v_{n+1},v_{n+2})$ has determinant 1, so it carries oriented volume unchanged. Its eigenvectors are the vectors $(1,r,r^2)$, which span the volume $V$. For plastic $V=-\sqrt{-23}$: no real number orients the triple, and that is why no turn of it is rational. Turning the triple keeps $V$. Conjugation swaps the two complex rests, an odd permutation, so it negates $V$ and reverses the turn.

**Plastic.** Here $\Delta=-23$ and $H=3x^2+9x+1$, so

$$\tau(x)=\frac{(-9+\sqrt{-23})\,x-2}{6x+9+\sqrt{-23}},\qquad\begin{pmatrix}-9+\sqrt{-23}&-2\\6&9+\sqrt{-23}\end{pmatrix}^3=184\sqrt{-23}\,I.$$

With $\sqrt{-23}=i\sqrt{23}$, $\tau$ carries $\rho$ to the rest $(-\rho+i\sqrt{3\rho^2-4})/2\approx-0.66236+0.56228i$, that rest to its conjugate, and the conjugate back to $\rho$. The other sign of $\sqrt{-23}$ gives $\tau^{-1}$. The fixed points $(-9\pm\sqrt{69})/6$ lie in $\mathbb Q(\sqrt{-3\Delta})$ and the turn lies in $\mathbb Q(\sqrt\Delta)$; since $\sqrt{69}\cdot\sqrt{-3}=3\sqrt{-23}$, together they contain the field of the multiplier $e^{2\pi i/3}$. The [DIAL.UNIFY GA card](../../atlas/dial.md#dialunify--one-law-two-coefficients) draws the turn in the chart $(x-h_+)/(x-h_-)$. There $\rho$ sits at $0.3422$ on the positive axis, the rests form an equilateral triangle whose oriented face $0.3042$ is positive, and $\tau$ is the rotor by $+120°$.

**Running plastic backward.** Write the turn order as $(\rho,w,\bar w)$, with $w$ above the real axis. Inversion $I(x)=1/x$ carries these rests to those of $x^3+x^2-1$. The transported turn $I\tau I$ visits $(1/\rho,1/w,1/\bar w)$ in that order. Since $1/a-1/b=-(a-b)/(ab)$, its three differences give
$$V(1/\rho,1/w,1/\bar w)=-\frac{V(\rho,w,\bar w)}{(\rho w\bar w)^2}=+\sqrt{-23}.$$
The roots multiply to one. Thus inversion gives the same volume sign as swapping the complex labels, but acts on a different cubic. In degree $n$, each root occurs in $n-1$ differences: the volume is multiplied by $(-1)^{n(n-1)/2}/(\prod_i r_i)^{n-1}$ for nonzero roots. At product one, degrees $2,3\bmod 4$ flip the sign; a quartic keeps it.

On the complex plane the backward **multiplier** is $1/w=\rho\bar w$: it turns by about $-139.67°$ and stretches by $\sqrt{\rho}$. It conjugates the forward multiplier, not the state: the backward step is $z\mapsto(\rho\bar w)z$. A real scalar sequence sees the pair only as $Aw^n+\overline{Aw^n}$, unchanged if both root and coefficient labels are exchanged. Reversing time changes the step; choosing which root to call $w$ does not.

[`UnifiedLaw::turned`](../../../src/experimental/unified.rs) applies $\tau$ to a complex state, and `sphere` reads a state on the Riemann sphere turned so that the real states form its equator and $\pm i$ are its poles. Each state reads as an angle along the equator in half turns and a signed latitude as a share of the way to a pole. So $\rho$ reads on the equator and its complex pair reads at mirrored latitudes. A law with three real rests has a real turn and keeps real states on the equator. This chart is fixed, so $\tau$ is not in general a rotation of it.

**Classical, cited, not ours.** The repo's checks are in the unit test `plastic_class_field_witnesses_match_the_classical_values`.

- The splitting field of $x^3-x-1$ is the Hilbert class field of $K=\mathbb Q(\sqrt{-23})$, whose class group has order 3 (Cox, *Primes of the Form $x^2+ny^2$*). Over $K$ its Galois group is cyclic of order 3. Since $\tau$ is defined over $K$, it commutes with that group, so the group's generator moves the rests exactly as $\tau$ or $\tau^{-1}$ does. The turn is thus an explicit form of the class group's action through the Artin map.
- Weber's class invariant gives $\mathfrak f(\sqrt{-23})=\sqrt2\,\rho$ (Weber, *Lehrbuch der Algebra* III). The product formula reproduces it to $10^{-15}$.
- The coefficient of $q^\ell$ in $\eta(z)\eta(23z)=q\prod(1-q^n)(1-q^{23n})$, at a prime $\ell\ne23$, is the number of roots of $x^3-x-1$ modulo $\ell$, minus one. This is the standard weight-one example (Serre, "On a theorem of Jordan", *Bull. AMS* 40, 2003). Checked for every prime below 200.

Ours is only the bookkeeping on this family: the closed form in the Hessian coefficients, the sign $V=-\sqrt\Delta$, its reading as the step's eigen-volume, and the chart witness.

### Which way does Frobenius turn the three roots?

Write $w=(1+\sqrt{-23})/2$, so $w^2-w+6=0$. Halving the matrix above gives
$$\tau(z)=\frac{(w-5)z-1}{3z+w+4}.$$
Its entries are integral; its determinant is $-23$, so good reduction excludes 23. The turn need not be Frobenius at every prime. For $p\ne23$ the [form-class splitting law](../../research/phase/station-primes.md#counting-the-roots-of-a-known-prime) separates three cases:

- If $p=x^2+xy+6y^2$, all three roots are rational modulo $p$: Frobenius fixes them, but $\tau$ cycles them.
- If $p=2x^2+xy+3y^2$, the cubic is irreducible. At each of the two primes of $K$ above $p$, arithmetic Frobenius $F:z\mapsto z^p$ on its roots is either $\tau$ or $\tau^{-1}$. The two primes give opposite answers.
- Otherwise the quadratic character $(-23/p)$ is $-1$. Frobenius fixes one root and exchanges the other two; it cannot be a third turn.

**Orient the two nonprincipal classes.** At $P_2=(2,w)$ the matrix gives $1+1/z=z^2$ on $z^3=z+1$; at $(2,w-1)$ it gives the inverse, $z^4$. Thus $P_2$ acts by $\tau$ under the arithmetic Artin map. For odd $p=2x^2+xy+3y^2$, the element $2x+yw$ belongs to $P_2$ and has norm $2p$. Its other prime factor is $P=(p,w-s)$ for the residue $s$ satisfying $2x+ys=0\bmod p$. Consequently $[P]=[P_2]^{-1}$: at this $s$, $\tau=F^{-1}$, and at $1-s$, $\tau=F$. In particular $(w)=P_2(3,w)$: the norm six is a principal product of opposite nonprincipal classes. At 3 one can see the cancellation without the class field: $F(z)=z^3=z+1$, while $\tau(z)=z-1$ at $w=0$ and $z+1$ at $w=1$.

**Where two roots meet.** In $\overline{\mathbb Q}_p$ the roots are integral. Their squared differences have product $-23$ (the discriminant), so all three differences are units for $p\ne23$. At 23 the reduction is $(z-3)(z-10)^2$: the two differences from the simple root are units, leaving valuation $1/2$ for the remaining difference. With $|23|_{23}=1/23$ the side lengths are $1,1,23^{-1/2}$.

**Padovan periods.** The seed $(1,1,1)$ and its first two shifts have determinant $-1$, so its return tests the whole companion. At 2 and 3 an irreducible root has norm one and is not 1; its order divides $p^2+p+1$, respectively the primes 7 and 13, hence equals them. At 23 the simple root 3 has order 11; on the double factor write $z=10+e$, $e^2=0$, $e\ne0$. Its scalar part has order 22, its unipotent part order 23, hence the period is $506$ (see the [counter periods](../plastic/counters.md#how-long-a-wrapping-counter-takes-to-repeat)). Replay the root counts below 5000, both orientations below 2000 and the three first returns: `cargo test --example station_primes plastic`.

### What does a fold do to the label of a pair?

Three readings each forget one sign. The trace $x+1/x$ [forgets which of a reciprocal pair is the rest](#read-the-rest-back-the-label-the-fold-forgets). A real sequence sees plastic's spiral rests only as a pair, and telling them apart is [the sign of $\sqrt{-23}$](#why-plastics-turn-is-not-rational). The [golden reading](../golden/fold.md#which-clock-reads-negative-inverse-golden) divides rank eight in two by the sign of $\sqrt5$. Each is the sign of the square root of a discriminant. Where the discriminant vanishes the label can be carried round the zero but not through it.

**One sign on the forward line.** For $L_{0,b}=x^3+bx-1$ with [drive](../pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q=-b$, the discriminant is $\Delta=-4b^3-27=4q^3-27$: $-23$ at plastic and $+5$ at golden, $(x+1)(x^2-x-1)$. It increases with real $q$ and vanishes once, at the fold $q_*^3=27/4$, $q_*\approx1.88988$, where the two rests other than the positive one meet at $-\sqrt{q_*/3}=-2^{-1/3}$. Below the fold those two are complex conjugates: equal in size, opposite in hand, and exchanged by conjugation, which fixes every real reading. Above it they are real and unequal. Plastic's handedness and golden's $\sqrt5$ are the same $\sqrt\Delta$ on the two sides. In the order $\rho,w,\bar w$ the volume is $V=-\sqrt{-23}$; in the orders $\phi,-1/\phi,-1$ and $\phi,-1,-1/\phi$ it is $-\sqrt5$ and $+\sqrt5$.

**Round the fold the two ways disagree.** Carry the three rests continuously from $q=1$ to $q=2$ along one half of the circle $|q-\tfrac32|=\tfrac12$.

| From plastic | Above the fold | Below the fold |
|---|---:|---:|
| $\rho$ | $\phi$ | $\phi$ |
| $w$, the upper spiral rest | $-1/\phi$ | $-1$ |
| $\bar w$ | $-1$ | $-1/\phi$ |

*Proof.* If $x$ is real and $q$ is not, the imaginary part of the law is $-x\operatorname{Im}q$, so $x=0$, which is not a rest. So no rest crosses the real axis while the charge is off it, and $\bar w$ stays below. A rest moves by $dx/dq=x/(3x^2-q)$. At $q=2$ this is positive at $\phi$ and $-1/\phi$ and negative at $-1$, so above the fold exactly one rest arrives from below, at $-1$: it is $\bar w$. The half circle can be moved onto the real axis, apart from a small half circle about $q_*$, without touching a fold. On the real axis the law has one positive rest, so $\rho$ arrives at $\phi$, which leaves $-1/\phi$ for $w$. Below the fold, conjugate. At the fold $(x-x_*)^2\approx(q-q_*)/3$: the pair is a square root of the charge's distance from the fold, and the two half circles take its two branches. ∎

So out one way and back the other returns $w$ as $\bar w$. That exchange negates $V$ and exchanges $\tau$ with $\tau^{-1}$. Out and back the same way returns every rest to itself. The pair keeps its label only together with the way it was carried.

**Starting at supergolden or supersilver.** No roots meet on the real segment from $q=-2$ to $1$: the discriminants at $-2,-1,0,1$ are $-59,-31,-27,-23$. The root in the upper half-plane therefore stays there, through the cube roots of unity at zero, and arrives at plastic's $w$. The two detours in the table apply unchanged from any of those starts. This transports an ordering; it does not equate the quadratic fields. The [factorization controls](../plastic/two-and-three.md#is-broken-factoring-special-to-2-and-3) distinguish them.

The usual growing supersilver and supergolden roots belong to the **reciprocal** laws $y^3-2y^2-1$ and $y^3-y^2-1$. Keep each label attached to $y=1/x$: the inherited upper root is now below the real axis, and the [ordered volume changes sign](#why-plastics-turn-is-not-rational) at every station. Its golden endpoint is $-\varphi$ by the upper detour and $-1$ by the lower. If instead one starts with the **upper root of the reciprocal law**, these endpoints exchange. Even at $q=0$, where both polynomials are $x^3-1$, inversion swaps the two nonreal roots; an unchanged polynomial does not imply unchanged labels.

**Two trips make the turn.** The line has three folds, $q^3=27/4$, permuted by $(q,x)\mapsto(\omega q,\omega^2x)$, which preserves the law. Start at $q=0$, where the rests are $1,\omega,\omega^2$. A trip straight toward the fold $q_*\omega^k$, once round it and straight back, exchanges the two rests that meet there and returns $\omega^{2k}$ to itself. The three exchanges differ, so trips round two different folds move all three rests one place. Round $q_*$ and then $q_*\omega$ is multiplication by $\omega$, which is $\tau$ at $q=0$ with $\sqrt{-27}=3\sqrt3\,i$; the other order is $\tau^{-1}$. A third turn is two exchanges, and its direction is the order in which they are made.

**From inside $\mathbb Q(\rho)$ there is no group.** $\mathbb Q(\rho)$ is real, so it holds $\rho$ and neither spiral rest. Over it the law is $(x-\rho)(x^2+\rho x+\rho^2-1)$ and factors no further. The field has three placements in the complex numbers, sending $\rho$ to $\rho$, $w$ or $\bar w$. Only the first maps the field into itself, so the placements cannot be composed and the identity is the field's only symmetry. Equivalently, of the six orderings of the rests, the two that fix $\rho$ are not a normal subgroup. Adjoining $\sqrt{-23}$ adjoins $w$. Over $\mathbb Q(\sqrt{-23})$ the symmetries are exactly $1,\tau,\tau^2$, and over $\mathbb Q$ all six orderings.

**At a fold there is no turn.** The matrix of $\tau$ has trace $2\sqrt\Delta$ and determinant $4\Delta$, so where $\Delta=0$ it squares to zero. Unless it vanishes it sends every other state to the rest where the pair met, because $H$ is then a multiple of the square of $x$ minus that rest. At $(1,-1)$ the law is $(x+1)^2(x-1)$, $H=4(x+1)^2$, and the matrix $\left(\begin{smallmatrix}-8&-8\\8&8\end{smallmatrix}\right)$ sends every $x\ne-1$ to $-1$. For real coefficients it vanishes only at $(-3,3)$, where all three rests meet.

**Three signs, and where they can live.** Write the matrix of $\tau$ as $\sqrt\Delta\,I+N$ with $N=\left(\begin{smallmatrix}-B&-2C\\2A&B\end{smallmatrix}\right)$, whole for integer coefficients and traceless. Then $N^2=(B^2-4AC)I=-3\Delta I$, and the cube of the matrix is $-8\Delta\sqrt\Delta\,I$, which is why the turn has order three. So a law carries three signs, $\sqrt\Delta$, $\sqrt{-3\Delta}$ and their ratio $\sqrt{-3}$, and any two fix the third. At plastic they are $\sqrt{-23}$, $\sqrt{69}$ and $\sqrt{-3}$. At golden they are $\sqrt5$, $\sqrt{-15}$ and $\sqrt{-3}$, the [three that halve the rank-eight clock](../golden/fold.md#which-of-the-three-signs-can-a-state-read), which holds each as a whole matrix. A three-state step cannot: a rational matrix $S$ with $S^2=cI$, $c$ not a rational square, has minimal polynomial $x^2-c$, so its size is even. No matrix on plastic's three states acts as $\sqrt{-23}$; the sign lives in the turn of the ratio $x$, a matrix of size two.

**Classical, cited.** $N^2=-3\Delta I$ restates $\operatorname{disc}H=-3\Delta$ [above](#the-hessian-one-hidden-turn-of-the-rests). For the Hessian of a cubic, Eisenstein's form, that discriminant is in [Cremona, *Reduction of binary cubic and quartic forms*](https://johncremona.github.io/papers/r34jcm.pdf), §3.1.1. The fields of $\sqrt\Delta$ and $\sqrt{-3\Delta}$ are the pair in Scholz's reflection theorem, which ties the 3-torsion of their class groups together: see [Ellenberg–Venkatesh, *Reflection principles and bounds for class group torsion*](https://www.math.ias.edu/~akshay/research/sch.pdf), §1.1. The even-size remark is linear algebra. Ours is only the matrix form and the count of where a sign can live.

**Checked.** `cargo test --locked --offline --features experimental --test fold_label` carries the rests by Newton's method in 4000 steps along each path: both half circles, an arc three times as high on each side, both returns, a trip round each fold, and two trips in both orders. It checks each rest's half plane at every step above the fold, the volumes at both ends, and the matrices at $(1,-1)$ and $(-3,3)$ in whole numbers. It checks $N^2=-3\Delta I$ and the cube for integer coefficients from $-6$ to $6$.

### Which phase steps does a law's own clock approach?

Dot $i$ has signed phase $i\beta$ modulo one; its displayed size folds that phase. Fibonacci address gaps occur among neighbours on [golden's disk](../../research/phase/cover-readings.md#when-does-a-large-dot-on-the-golden-disk-sit-next-to-a-small-one). The index $k$ below enumerates a law's impulse gaps, not all geometric edges. The result concerns limiting phase increments, not the number of distinct dot sizes or how well the dots [cover the disk](../../research/phase/fill-sizes.md#do-the-alternating-widths-fill-the-golden-disk-better).

**Own gaps, own rate.** Let $f$ be a monic whole-number law of degree $n$ with constant term $-1$, one root $\theta>1$ and every other root inside the unit circle. Such a law is irreducible: a whole factor without $\theta$ would have roots inside the circle whose product is $\pm1$. Write $D=|\operatorname{disc}f|$ and $\operatorname{Tr}$ for the sum over the roots. The law's **impulse sequence** $g_k$ starts $0,\dots,0,1$ and then obeys the law, and Euler's formula gives $g_k=\operatorname{Tr}\big(\theta^k/f'(\theta)\big)$. The other roots shrink, so $g_k\theta$ nears the whole number $g_{k+1}$: these are addresses at which the turn by $\theta$, or by $1/\theta$, nearly returns. They are the Fibonacci numbers for golden and the Padovan numbers $0,0,1,0,1,1,1,2,2,3,4,5,7,\dots$ for plastic. Call $1/f'(\theta)$ the law's **own rate**.

**Proved: the phase across $g_k$ approaches a discriminant class.** Put $s_k=D\operatorname{Tr}\big(\theta^k/f'(\theta)^2\big)$. Then $s_k$ is a whole number, and with $\theta_j$ the other roots

$$\frac{g_k}{f'(\theta)}-\frac{s_k}{D}=\sum_{j\ge2}\theta_j^k\left(\frac1{f'(\theta_j)f'(\theta)}-\frac1{f'(\theta_j)^2}\right)\longrightarrow0.$$

*Proof.* Both terms on the left are sums over all the roots, and their terms at $\theta$ itself are the same $\theta^k/f'(\theta)^2$. For wholeness, multiplication by $f'(\theta)$ on $\mathbb Z[\theta]$ is a whole matrix of determinant $\prod_if'(\theta_i)=\prod_{i\ne j}(\theta_i-\theta_j)=\pm D$. Its adjugate is a whole polynomial in it, so some whole $c=\sum_jc_j\theta^j$ has $f'c=D$. Then $s_k=\operatorname{Tr}\big(\theta^kc/f'\big)=\sum_jc_jg_{k+j}$. $\square$

For golden $f'(\varphi)=\sqrt5$, $c=2\varphi-1$ and $s_k=2F_{k+1}-F_k=L_k$. The fifths are counted by the Lucas numbers, and the display is $F_k/\sqrt5=(L_k-2\psi^k)/5$ with $\psi=-1/\varphi$.

**Proved: at a prime count the classes are powers of the double root.** Let $D$ be prime. Then $f$ has a repeated root $r$ modulo $D$, and $s_{k+1}\equiv r\,s_k$ with $s_0\not\equiv0\pmod D$. No residue class is zero; the period of the classes is the multiplicative order of $r$ modulo $D$. Initial zero impulse terms are not edges.

*Proof.* The map $\lambda(x)=D\operatorname{Tr}(x/f'^2)\bmod D$ on $\mathbb Z[\theta]$ is additive and kills every multiple of $f'$: $\lambda(f'y)=D\operatorname{Tr}(y/f')\equiv0$, because $\operatorname{Tr}(y/f')$ is whole. The quotient $\mathbb Z[\theta]/(f')$ has $D$ elements, the size of the determinant above, so it is the field of $D$ elements. There $\theta$ becomes a residue $r$ with $f(r)\equiv0$ and, because $f'(\theta)$ becomes zero, $f'(r)\equiv0$. It is not zero, since $f(0)=-1$. An additive map on a prime field is multiplication by a constant, so $\lambda(x)\equiv s_0\bar x$ and $s_k=\lambda(\theta^k)\equiv s_0r^k$. If $s_0\equiv0$ then $\operatorname{Tr}(x/f'^2)$ is whole for every $x$ in $\mathbb Z[\theta]$. That puts $1/f'^2$ in the dual $\frac1{f'}\mathbb Z[\theta]$ and $1/f'$ in $\mathbb Z[\theta]$, which its norm $\pm1/D$ forbids. $\square$

| Law | $\theta$ | Own rate | $D$ | Double root | Classes $s_k\bmod D$ from $k=0$ | Period |
|---|---:|---:|---:|---:|---|---:|
| golden, $x^2=x+1$ | 1.618034 | 0.447214 | 5 | 3 | 2, 1, 3, 4 | 4 |
| silver, $x^2=2x+1$ | 2.414214 | 0.353553 | 8 | none | 2, 2, 6, 6 | 4 |
| plastic, $x^3=x+1$ | 1.324718 | 0.234487 | 23 | 10 | 17, 9, 21, 3, 7, 1, 10, 8, 11, 18, 19, 6, … | 22 |
| supergolden, $x^3=x^2+1$ | 1.465571 | 0.284693 | 31 | 11 | 29, 9, 6, 4, 13, 19, 23, 5, … | 30 |
| supersilver, $x^3=2x^2+1$ | 2.205569 | 0.173270 | 59 | 21 | 51, 9, 12, 16, 41, 35, 27, 36, … | 29 |

Golden's signed classes are exact fifths. Its folded phase steps approach one fifth or two fifths; already at $F_1=1$ the step is $1/\sqrt5$, neither limiting value. For silver the folded step approaches a quarter turn, where the [uniform-phase width correlation](../../research/phase/cover-readings.md#when-does-a-large-dot-on-the-golden-disk-sit-next-to-a-small-one) $1-24t^2+32t^3$ vanishes. Plastic approaches all 22 nonzero signed twenty-thirds. For these growing cubic roots the [Hessian](#the-hessian-one-hidden-turn-of-the-rests) equals $f'(\theta)^2$ and $f'(\theta)>0$, so the own rate is $1/\sqrt{H(\theta)}$.

**Other near returns.** For $\mu$ in the trace dual $\frac1{f'}\mathbb Z[\theta]$, the gap $\operatorname{Tr}(\mu)$ puts the own clock near the class $\lambda(f'\mu)/D$ modulo one as the other embeddings of $\mu$ tend to zero. Indeed the difference from $\operatorname{Tr}(\mu/f')$ is the sum of $\mu_j(1/f'(\theta)-1/f'(\theta_j))$ over those embeddings. At a prime count the *class* vanishes exactly when $\mu$ lies in $\mathbb Z[\theta]$. Taking $\mu=\theta^k$ gives Lucas or Perrin gaps for golden or plastic, with increments tending to whole turns.

**Reverse and mirror.** The reversed law $\tilde f(x)=-x^nf(1/x)$ has the root $1/\theta$, and differentiating gives $\tilde f'(1/\theta)=\theta^{2-n}f'(\theta)$. Its own rate is the forward rate times the unit $\theta^{n-2}$. Across the **forward** gaps $g_k$, the limiting classes therefore shift to $s_{k+n-2}/D$: the dominant terms agree and the remaining embeddings decay. Golden and its reverse share the rate $1/\sqrt5$. Plastic reversed has the rate $\rho/f'(\rho)\approx0.310629$ and the cycle shifts one gap. Negating a rate negates every signed phase exactly and leaves every folded size unchanged.

**Proved, with one theorem cited: which rates keep a rhythm.** Say a rate $\beta$ **keeps a rhythm** on the gaps if, for some $P\ge1$, $(g_{k+P}-g_k)\beta$ tends to whole numbers. A rate keeps a rhythm exactly when it lies in the law's field $\mathbb Q(\theta)$.

*If.* Choose a whole $M\ge1$ with $M\beta$ in $\mathbb Z[\theta]$. Then $t_k=\operatorname{Tr}(\theta^k\beta/f')$ is a whole number over $M$, obeys the law, and differs from $g_k\beta$ by $\sum_{j\ge2}\theta_j^k(\beta-\beta_j)/f'(\theta_j)$, which vanishes. A whole sequence obeying the law repeats modulo $M$: it has finitely many states, and the law runs backward because its constant term is $-1$.

*Only if.* $g_{k+P}-g_k$ is $\theta^k(\theta^P-1)/f'(\theta)$ plus a vanishing sum, so $x=(\theta^P-1)\beta/f'(\theta)$ has $\theta^kx$ tending to whole numbers. **Cited:** the theorem of Pisot (1938) and Vijayaraghavan (1941), Theorem 1 in [Kwapisz, *A dynamical proof of Pisot's theorem*](https://math.montana.edu/jarek/documents/papers/pisotthm.pdf): for an algebraic $\theta>1$, every real $x$ with $\theta^kx$ tending to whole numbers lies in $\mathbb Q(\theta)$. So $\beta$ does. $\square$

**On Fibonacci gaps.** The criterion applies to the signed phases $F_k\beta\bmod1$. The rate $1/\sqrt5$ has an asymptotic period of four. Plastic's turn $1/\rho$ has degree three, so it is outside the quadratic field $\mathbb Q(\sqrt5)$. The beat $1/\varphi-1/\rho$ is outside it too: subtracting that beat from $1/\varphi$ would otherwise put $1/\rho$ in the field. Neither has an asymptotic signed-phase period on Fibonacci gaps; the same degree argument excludes the supergolden and supersilver turns and their reciprocals. This does not prove aperiodicity of thresholded ring labels or of measured correlations. The correlations at gaps 55, 233 and 377 are finite observations. Since the golden and plastic fields intersect only in the rationals, precisely the rational rates keep a rhythm on both impulse sequences.

**The forward line.** On $x^3+bx-1$ the count is $|-4b^3-27|$, the size of [the sign under the fold](#what-does-a-fold-do-to-the-label-of-a-pair): 59, 31, 27, 23 and 5 at $b=2,1,0,-1,-2$.

- $b=-1$ is plastic, with count 23.
- At $b=1$ and $b=2$ the positive root is below one. Reversed, these are supergolden and supersilver. A law and its reverse share a discriminant, so 31 and 59 are their counts, and the reversed rate reads their classes one gap along. Plastic's 23 and supergolden's 31 are also the primes at which [the shell counts of rank 24 and rank 32 read a plane](../leech/shell.md#does-the-same-turn-exist-at-rank-8-and-rank-32); supersilver's 59 has no such rank.
- At $b=-2$, $f=(x+1)(x^2-x-1)$ has roots $\varphi,\psi=-1/\varphi,-1$. Set $\beta=1/f'(\varphi)=1/(3\varphi+1)$. The integers $s_k$ still give the Lucas residues modulo 5. But $f'(-1)=1$, so the signed difference above is $(\beta-1)(-1)^k+\psi^k(\beta/f'(\psi)-1/f'(\psi)^2)$. Its distance to a whole turn **tends** to $\beta$ instead of zero. At $k=2$ the positive gap is 1 and $s_2=8$, so that distance is $3/5-\beta$, not $\beta$. Only the quadratic golden factor has the decaying error required here.
- At $b=0$ the law is $x^3-1$, with count 27. Every root is on the unit circle, nothing shrinks and there is no near return to count.

Two more readings are outside the statement. At a positive root below one, the dominance argument for $\theta>1$ does not apply; use the growing root of the reversed law instead. The [two-clock law](../../research/phase/cover-readings.md#two-clocks-at-the-axis-and-centre) $x^3+x^2-2x-1$ has three real roots, two outside the unit circle. Its count is 49, and the same sums give multiples of 7 that include zero.

**Cited.** Euler's formula for $\operatorname{Tr}(\theta^k/f'(\theta))$ and the dual $\frac1{f'}\mathbb Z[\theta]$ of $\mathbb Z[\theta]$ under the trace are classical; the paper above states both, with Weiss, *Algebraic Number Theory*, Prop. 3-7-12. Its Theorem 2 names every real $x$ with $\theta^kx$ tending to whole numbers: those with some $\theta^mx$ in that dual. The classes modulo $D$, their powers of the double root and the rhythm statement are derived here from those.

**Checked.** `cargo test --locked --offline --features experimental --test own_clock` builds the gaps and each cofactor in whole numbers for the five laws of the table, checks $f'c=D$ exactly, and checks the display within $0.5\,|\theta_2|^k+10^{-8}$ at every gap below ten million. It checks each double root, each step of the classes and each period in whole numbers, the reversed rate on the three cubic laws, the five counts on the forward line, the distance that does not shrink at $b=-2$ and the two-clock law's multiples of 7.

### Can a dot be labelled before taking a near-return limit?

**Yes, exactly modulo one.** For address $i$ write $i\theta^j=m_j(i)+d_j(i)$, with $m_j$ the nearest integer and $d_j\in[-1/2,1/2)$. Put $\ell(i)=\sum_j c_j m_j(i)\bmod D$. Multiplying $1/f'(\theta)=c(\theta)/D$ by $i$ now gives

$$i/f'(\theta)\equiv [\ell(i)+\textstyle\sum_j c_j d_j(i)]/D\pmod 1.$$

There is no large-gap approximation. In ascending powers the cofactors are $(-1,2)$, $(-2,2)$, $(4,9,-6)$, $(-3,11,-2)$ and $(-6,25,-8)$ for golden, silver, plastic, supergolden and supersilver respectively (same $D$ as above). The carry $k_j=\lfloor d_j(i)+d_j(g)+1/2\rfloor$ is exactly $m_j(i+g)-m_j(i)-m_j(g)$. Thus the label increment across gap $g$ is $\ell(g)+\sum_j c_j k_j\bmod D$; it vanishes exactly when those two addresses share a label. The zero-power remainder is always zero. The test `every_address_has_an_own_clock_label_and_signed_remainders` compares both sides independently to $10^{-9}$ turns over all five laws at every address below 20,000.

For golden this reads $\ell=2\,\mathrm{round}(i\varphi)-i\bmod5$, phase $(\ell+2d_1)/5$. Follow one sheet in the direction of increasing angle: when the signed angle wraps from $+1/2$ to $-1/2$, its contribution drops by $2/5$, so continuity requires label $\ell+2$. Five circuits return to the original sheet because two generates the residues modulo five. These are five labels of **one** family over the angular circle, cut at one seam; not five independent clocks.

**Measured, not five identical disks.** `cargo test --release --test label_geometry -- --nocapture` thins the same fixed golden disk by each label, compares each of the five stride-five offsets, and lays a fresh golden disk at a fifth the original count. Distances use each retained set's own spacing $\sqrt{\pi/m}$ for $m$ dots in the unit disk. The seam sector is within $1/32$ turn of the cut; the remainder is reported separately. Each dot's nearest neighbour can be on either side. Largest holes are measured over the entire closed sector, including its rim, against all retained dots. The table gives the original subdivision intervals (0.002 spacings before rounding); the Cargo replay checks them by subdividing to 0.00001 spacings.

| Original count | Range of away-sector median gaps, five labels | Fresh golden | Stride-five offsets | Worst seam hole among labels |
|---:|---:|---:|---:|---:|
| 1,000 | .945–.954 | .951 | .438–.440 | 1.055–1.057 |
| 5,000 | .950–.951 | .956 | .662–.665 | 1.284–1.286 |
| 20,000 | .962–.962 | .953 | .687–.688 | 1.140–1.142 |

At 5,000 the stride minimum is .662468, at offset 2. At 20,000 the five away-sector label medians range from .962069 to .962332.

Values are rounded. At 20,000 the labels retain 3,999–4,001 dots each. Their typical gaps are closer to fresh golden than stride five, but every label's least seam gap is .423–.425 spacings, where the fresh control's least is .940. Label 3's least gap outside the seam sector is also .425. Away from the seam the largest hole across all five labels is about 1.04 spacings versus 1.05 for fresh golden and 1.19 for stride five. Similar median gaps do not guarantee similar worst gaps or holes.

**Which addresses make the seam gap?** Four labels use gap 144; label 3 uses gap 3. Both have $\ell(g)=2$: $\operatorname{round}(144\varphi)=233$ and $\operatorname{round}(3\varphi)=5$. Both signed angular steps $d(g)$ are negative. A start with $d(i)<-1/2-d(g)$ crosses the cut and supplies carry $-1$, cancelling that label increment. For gap 144 this is a strip only 0.003106 turn wide next to $-1/2$. The carry selects eligible pairs; the chord length selects their depths.

| Label | Addresses (both counts) | Gap at 5,000 | Gap at 20,000 |
|---:|---:|---:|---:|
| 0 | 3499, 3643 | .422834 | .423046 |
| 1 | 3732, 3876 | .423032 | .422979 |
| 2 | 3122, 3266 | .424918 | .425078 |
| 3 | 1, 4 | .425303 | .425144 |
| 4 | 4109, 4253 | .424798 | .424638 |

Distances are in the label's own spacing $\sqrt{\pi/m}$, not the nominal $\sqrt{5\pi/N}$. Put $u=\sqrt{i+1/2}$, $v=\sqrt{i+g+1/2}$ and $\theta=2\pi d(g)$. The squared chord in those units is $m[(v-u)^2+4uv\sin^2(\theta/2)]/(\pi N)$. Since $v^2-u^2=g$, the bracket is $2\sqrt{(uv)^2+g^2/4}-2uv\cos\theta$. For $\cos\theta>0$ its continuous minimum is $g|\sin\theta|$. At $g=144$ and $m/N=1/5$ this gives a lower envelope near .423 after taking the square root and dividing by $\sqrt{5\pi}$; the four allowed integer starts give the measured values above.

The gap-3 pair runs from $-0.381966$ to $+0.472136$ turn. Only address 4 is inside the seam band. Address 1 therefore sees **the same pair** as its away-sector minimum: at 20,000 they have 19,998 and 19,995 later arrivals, respectively. Stride five has no label carry requirement. Its five global minima at both counts use gaps **55, 5, 5, 5, 55** in offset order, not 144 or 3. The finite replay `cargo test --release --test label_geometry short_seam_pairs` compares every gap that could beat the reported minima: radial separation alone is $g/[\sqrt N(u+v)]\ge g/(2N)$. No all-count minimum is inferred.

Plastic's label is $(4i+9m_1-6m_2)\bmod23$. Its remainder is $(9d_1-6d_2)/23$, of absolute size at most $15/46$ turn. The corresponding geometric control uses the two turns $(i\rho,i\rho^2)\bmod1$ on the **flat square torus**, not the disk. At 20,000 addresses label zero retains 870. Its minimum gap and largest hole in units of $1/\sqrt{870}$ are .307 and 1.250, against .564 and .930 for the first 870 unthinned addresses. The replay subdivides one fundamental square, using nine translated copies for all nearest-distance queries (values rounded to .001). This label does not preserve the control's worst-case evenness. Neither thinning experiment changes dot widths or establishes a sizing advantage.

## A line where the coefficient is an angle

On $a-b=3$ the Hessian is $(a^2-3a+9)(x^2+x+1)$. Its roots are the primitive cube roots of unity, so every law on the line has the same rational turn:

$$\sigma(x)=-\frac{1}{1+x},\qquad 0\mapsto-1\mapsto\infty\mapsto0,\qquad (1+x)^3L_{a,b}\big(\sigma(x)\big)=-L_{a,b}(x)\iff a-b=3.$$

The left side expands to $-x^3-(b+3)x^2+(a-2b-3)x+(a-b-2)$, equal to $-L_{a,b}$ precisely on the line. There $\Delta=(a^2-3a+9)^2>0$, so the three rests are real, one on each arc the turn permutes: $(0,\infty)$, $(-1,0)$ and $(-\infty,-1)$. This is Shanks’s family of simplest cubics, with parameter $-a$. Reversal preserves the line.

In the chart $z=(x-\omega)/(x-\bar\omega)$ every real $x$ lands on the unit circle, $\sigma$ is the turn by $-120°$, and the law reads $z^3=e^{2i\theta}$ with

$$\cot\theta=\frac{a+b}{3\sqrt3},\qquad 0<\theta<\pi.$$

The coefficient has become an angle. Unfolding the three cube roots gives every rest in closed form, for every real $a$, with no Newton entry and no quadrant:

$$x=\frac{\sin(\theta/3)}{\sin\big((\pi-\theta)/3\big)},\qquad \sigma(x)=-\frac{\sin\big((\pi-\theta)/3\big)}{\sin\big((\pi+\theta)/3\big)},\qquad \sigma^2(x)=-\frac{\sin\big((2\pi-\theta)/3\big)}{\sin(\theta/3)}.$$

Reversing the law sends $\theta$ to $\pi-\theta$ and the positive rest to its reciprocal. Three points on the line:

- $(0,-3)$, the 18-gon law at drive $+3$: $\theta=2\pi/3$ and $x=\sin(2\pi/9)/\sin(\pi/9)=2\cos(\pi/9)\approx1.87939$. Modulo $X^3-3X-1$, $\sigma(X)\equiv X^2-X-2$, the polynomial swap that [DIAL.SWAP.M](../../proofs/pump/swap.md) found for $d=+9$. On the dial that swap exists at $+3$ alone; on this line it exists for every law.
- $(1,-2)$, the heptagon law: the rests are $2\cos(2\pi k/7)$ for $k=1,2,3$. The half angle stays in the same field: the 14-gon law $x^3-x^2-2x+1$ has constant $+1$, and $2\cos(\pi/7)$ is minus the third, [another generator of the same ring](../../research/phase/shell/growth.md#counting-the-triangles-twice).
- $(3/2,-3/2)$, where the line meets the balance line: $\theta=\pi/2$ and the rests are $1,-1/2,-2$, closed under both $\sigma$ and inversion.

## Which turns fit on a rational line?

The [two-coefficient classification](#every-rational-turn-is-a-line-law-moved) concerns a three-cycle of specified rests. Which orders are possible for a rational **projective** map at all? A matrix returns projectively when its power is a nonzero scalar. For a nonsingular rational matrix $M$ with distinct eigenvalues, its projective order is the multiplicative order of their ratio $\zeta$. If this is finite, then

$$s=\frac{\operatorname{tr}(M)^2}{\det M}=2+\zeta+\zeta^{-1}.$$

The right side is a real algebraic integer in $[0,4]$. Since $s$ is rational, it is an integer. The values $0,1,2,3$ force $\zeta$ to be primitive of order $2,3,4,6$, respectively; conversely each value gives that order. At $s=4$ the eigenvalues coincide: a scalar is the identity, while a nontrivial Jordan block has infinite order in characteristic zero. Singular matrices are not projective transformations. Thus the list is **1, 2, 3, 4, 6**. Besides the identity, representatives are $-1/x$, $-1/(1+x)$, $(x-1)/(x+1)$ and $(2x-1)/(x+1)$. These are rational projective matrices, not necessarily integral matrices of determinant one. A full orbit of $k$ finite points gives a degree-$k$ polynomial by taking their product of linear factors; rational coefficients require a Galois-stable orbit, and irreducibility is a separate question.

For order five the invariant $s$ must be $(3\pm\sqrt5)/2$, impossible over $\mathbb Q$. Over $\mathbb Q(\sqrt5)$ the matrix with rows $(0,-1)$ and $(1,\phi)$ has eigenvalues $e^{\pm i\pi/5}$ and projective order five. There is another choice: keep the field rational and use a **linear** map on four coordinates, multiplication by $X$ modulo $\Phi_5=1+X+X^2+X^3+X^4$. Its real form is [two plane rotors](../../atlas/dial.md#dialcycle--three-rests-that-one-formula-permutes), not one rational-line map.

**How much rational linear space does an order need?** A finite-order matrix decomposes into cyclotomic blocks in characteristic zero. A $\Phi_j$ block costs $\varphi(j)$ coordinates and contributes order $j$; the combined order is their least common multiple. Conversely each such block has an integral companion, so the rational and integral minima agree. Write $k>1$ as a product of distinct maximal prime powers $p^a$. The minimum is

$$d(k)=\sum_{p^a\parallel k}\varphi(p^a)-\mathbf 1_{k>2,\ k\equiv2\bmod4}.$$

Indeed a block covering coprime prime powers pays the product of their totients, at least their sum when each is at least two. Duplicating a prime power across blocks cannot improve the minimum: assign each maximal power to one block and discard the others from that cost bound. The exception is a single factor 2: adjoining it to an odd order costs nothing because $\varphi(2j)=\varphi(j)$ for odd $j$. Separate prime-power companions, with that free 2 attached, attain the bound. In positive dimension $d(1)=1$, realized by $[1]$.

Thus $d(5)=d(10)=d(12)=4$, and $d(7)=d(30)=6$. Order 30 can use $\Phi_3$ and $\Phi_{10}$ at cost $2+4$; the marked $E_8$ clock instead carries a **primitive** order-30 mode and needs all $\varphi(30)=8$ dimensions. A polynomial's degree need not be its turn order: [plastic's quintic](../ladder/star.md#plastics-quintic-adds-only-a-sixth-turn) contains $\Phi_6$ and the plastic cubic, not an order-five factor.

These restrictions are classical: [Beauville, *Finite subgroups of PGL₂(K)*](https://arxiv.org/abs/0909.3942) and [Kuzmanovich & Pavlichenkov, *Finite Groups of Matrices Whose Entries Are Integers* (2002)](https://doi.org/10.1080/00029890.2002.11919850). The [Rust routines](../../../src/experimental/rational_turn.rs) apply the projective criterion without floating point and check the dimension formula against minimum cyclotomic-block costs for every order through 60.

### Read a fixed tick from four points

Four successive observations on the complex projective line give the normalized trace of a fixed Möbius tick $M$, without locating either fixed point. Represent reading $i$ by a homogeneous column $v_i$ and write $[ij]=\det(v_i,v_j)$. For a nonfixed starting point,

$$J=\frac{[02][13]}{[01][23]}=\frac{(\operatorname{tr}M)^2}{\det M}.$$

To see this, choose $v_i=M^iv_0$, put $D=[01]\ne0$, $t=\operatorname{tr}M$ and $d=\det M$. Cayley–Hamilton gives $[02]=tD$; transporting brackets by $M$ gives $[13]=dtD$ and $[23]=d^2D$. Every index occurs once above and below, so independent nonzero rescalings of the columns cancel. A fixed Möbius change of chart multiplies every bracket by the same determinant. A reading at infinity is therefore usable; a fixed orbit instead gives $0/0$.

**Fit four, test the fifth.** When each successive triple is distinct, exactly one Möbius map takes the first triple to the second. In the next window the only term depending on the fifth point beyond a fixed factor is $[24]/[34]$, a one-to-one projective coordinate because points 2 and 3 differ. Hence exactly one fifth reading repeats $J$. An alternating orbit $A,B,A,B$ is the exception: $[13]=0$, and any fifth point different from $B$ still gives zero in the next window. Check directly for a return to $A$ instead.

For $z\mapsto(1+i)z$, $J=(7+i)/2$. Reversing time leaves $J$ unchanged, while conjugating the complex coordinate changes the sign of its imaginary part. Translation gives $J=4$. These are readings of **one projective line**, not of every plane in a higher-rank clock. Replay with exact Gaussian integers: `cargo test --locked --offline --features experimental --example pump_entry four_points_read_the_projective_trace`.

**Which points are harmonic?** Use the ordered cross-ratio $(a,b;c,d)=[ac][bd]/([ad][bc])$ (Berger, *Geometry I*, §9.6.5, [text](https://archive.org/details/347015199BergerGeometry1198711Pdf)). Then $J=(v_0,v_3;v_2,v_1)=1+[03][12]/([01][23])$ by the bracket identity. At short periods this formula still reads the trace, but the four *readings* need not be distinct. For a tick with two distinct fixed points $p,q$, send them to $0,\infty$. The tick becomes $z\mapsto kz$, so $(z,Mz;p,q)=1/k$ for any nonfixed seed (swapping the fixed points gives $k$), and $J=k+2+1/k$.

- **Half turn, $J=0$.** Exactly then $k=-1$: each nonfixed reading and its successor are [harmonic conjugates about the two fixed points](#the-harmonic-partner-of-a-carrier-state) (ordered cross-ratio $-1$). It is these four distinct points that are harmonic, not the alternating orbit $z,Mz,z,Mz$.
- **Third turn, $J=1$.** The three successive readings and the fixed point $0$ have cross-ratio $(z,kz;k^2z,0)=1+k$. This is equianharmonic (its square minus itself plus one vanishes) exactly when $k^2+k+1=0$. Choosing $\infty$ gives $1+1/k$ and the same criterion. Orders four and six instead give $J=2,3$: neither passes this test. These exhaust the other nonidentity finite orders for rational projective matrices, since $J-2=k+1/k$ must then be a rational algebraic integer in $[-2,2]$.

For the two classical cross-ratio values and their permutations, see [Ottaviani–Galgano, *Some Classical Invariants, from Harmonic Quadruples to Triangle Groups*](https://arxiv.org/abs/2603.03413).

The [ladder's compact chart](../ladder/star.md#one-compact-chart-unity-and-the-flip-as-poles) uses the same half turn. In $c=(x-1)/(x+1)$, reciprocal roots $x,1/x$ become $c,-c$. Thus $(x,1/x;1,-1)=-1$ except at the two fixed points themselves, and $u=c^2$ records the pair without choosing a member. This includes $x=0,\infty$ as a projective pair.

### The harmonic partner of a carrier state

The [four-point trace](#read-a-fixed-tick-from-four-points) measures a tick. A different question needs only its two fixed lines: **given one state, which line is its partner?** For distinct fixed lines $A,B$ and a third line $C$, the *harmonic conjugate* $D$ is defined by the ordered cross-ratio

$$\frac{[AC][BD]}{[AD][BC]}=-1,\qquad [UV]=\det(U,V).$$

In an eigenbasis, write $C=[u:v]$ with $uv\ne0$. The unique partner is $[u:-v]$. The formula survives rescaling any column or putting a point at infinity. This is [classical harmonic division](https://www3.math.tu-berlin.de/geometrie/Lehre/SS20/GeometryII/geometry1-projective.pdf), not complex conjugation: the map fixes $A,B$ individually rather than interchanging conjugate roots.

For a nonsingular rational two-by-two tick $M$, no eigenbasis or square root is needed. Set $H=2M-\operatorname{tr}(M)I$. Cayley–Hamilton gives $H^2=\Delta I$ with $\Delta=(\operatorname{tr}M)^2-4\det M$. If $\Delta\ne0$, the eigenvalues of $H$ are opposites, so $HC$ is the harmonic partner even when the eigenlines themselves are irrational. It commutes with $M$; it does not reverse time or measure tick speed. In a chart where the tick is $z\mapsto4z$, the two possible [half-beats](#which-extra-beat-separates-the-windings) send 1 to $2$ and $-2$. The involution exchanges those predictions rather than choosing one.

Here **carrier** denotes the driven second-order linear recurrence, written as a two-component state so that its direction is a projective point. Its fixed directions are eigenlines, not polynomial rests of the pump.

**What it reads on the carrier.** At held trace $y$, the step $M(X,W)=(yX-W,X)$ preserves $Q(X,W)=X^2-yXW+W^2$. Its harmonic partner is $(yX-2W,\,2X-yW)$: substituting in the bilinear form of $Q$ gives $B(C,HC)=0$. Thus the partner is exactly the line orthogonal to the state **in the conserved form**, not necessarily at a right angle on a drawing. At the shear wall $y=2$ the form is $(X-W)^2$: all nonfixed inputs map to the same null line, and the null line maps to the zero vector. There is no harmonic quartet. For a scalar tick $H=0$ and no pair is distinguished.

**Arithmetic control.** The golden tick $z\mapsto1+1/z$ gives $H=\left(\begin{smallmatrix}1&2\\2&-1\end{smallmatrix}\right)$. It pairs infinity with $1/2$, the midpoint of the two golden fixed points. This is an involution on rational *lines*, not a reversible step on integer *vectors*: its primitive matrix has determinant $-5$, and no rational rescaling has determinant $\pm1$. Modulo 5 it has rank one. In characteristic two, even with distinct eigenlines, $-1=1$: the putative partner is the input, not a fourth point on the [five-center line](#correct-one-wrong-report-from-five-centers). Replay: `cargo test --locked --offline --features experimental --example pump_entry harmonic_partner`.

**Which side of balance survives rounding?** Take two positive counters $P,N$ in the same units. In the coordinate $u=(P-N)/(P+N)$, exchanging the counters reverses the sign and common growth by the same factor leaves $u$ unchanged. Since $P:N=(1+u):(1-u)$, multiplying the ratio by $k>0$ gives
$$u'=\frac{k(1+u)-(1-u)}{k(1+u)+(1-u)}=\frac{u+t}{1+tu},\qquad t=\frac{k-1}{k+1}.$$
For $k\ne1$ this is a real hyperbolic motion: it fixes the two pure channels at $-1,+1$ and has no spiral angle. Balance $[P:N]=[1:1]$ has harmonic partner $[1:-1]$, the point at infinity in the $u$ chart, not another positive counter state. The two ends alone do not choose balance: a relative gain changes where equality is observed. Identifying the ends discards which pure channel was present; it does not recover that label.

To keep the side, compare the counters **before** converting them; there is no need to form the quotient. For $m=2^{53}$ the integer pairs $(m+1,m)$, $(m,m+1)$ and $(m,m)$ all convert to the same binary64 pair $(m,m)$ under round-to-nearest-even. A retained three-way comparison distinguishes them; the converted pair alone cannot. This is not signed underflow: a negative nonzero magnitude rounded directly to zero can leave a negative sign bit, but that bit cannot reconstruct a comparison lost earlier. Replay: `cargo test --locked --offline --features experimental --example pump_entry counter_balance`.

**The same counters, two metrics (proved).** For an integer $a\ne0$, $v_2(a)$ counts the factors of two in $|a|$; set $v_2(0)=\infty$. The real margin $u$ says who leads. The valuation $v_2(P-N)$ instead counts how many low bits the counters share: it is unchanged when they trade places. It detects an exact tie at infinity but cannot tell which counter leads. Likewise $v_2(P+N)$ measures agreement of $P$ with $-N$. Doubling both counters raises each finite valuation by one and leaves $u$ unchanged. Thus both counters can approach zero 2-adically without their ratio approaching balance.

The growing sum $1+2+\cdots+2^{m-1}=2^m-1$ goes to $-1$ in the 2-adic metric: its difference from $-1$ has valuation $m$. It does not reach $-1$ in the integers or approach it on the real line. At any fixed word width $w$, all sums with $m\ge w$ give the all-ones word, the two’s-complement encoding of $-1$. A nonzero residue gives the exact valuation below $w$; zero says only “at least $w$,” not “the counters tie.” A signed residue gives the real sign of the difference if its magnitude is independently known to be below $2^{w-1}$. At the half-range the same word already denotes either sign. Replay: `cargo test --locked --offline --features experimental --example pump_entry counter_balance_in_two_metrics -- --nocapture`.

**One counter grows, the other stays at one (proved).** For $P=2^k$, $1-u=2/(2^k+1)$ tends to zero over the reals, but $u+1=2^{k+1}/(2^k+1)$ has valuation $k+1$ for $k\ge1$ because the denominator is odd. The same sequence approaches its own channel $+1$ over the reals and the other channel $-1$ over the 2-adics.

For $P=2^m-1$, the real limit is still $+1$: $u=1-2^{1-m}$. Now $1/u=2^{m-1}/(2^{m-1}-1)$ has valuation $m-1$ for $m\ge2$. Thus $1/u$ tends to zero 2-adically: on the projective line $u$ approaches infinity, the harmonic partner of balance. The counters never sum to zero at a finite step.

### What do two shears about different null lines make?

Read the projective line as the circle of null lines of a form of signature $(2,1)$, so a fixed point is a fixed null line. A shear fixes exactly one. With that point at infinity it is a translation $z\mapsto z+a$, so one shear is already straight. A second shear about a different point can be put at zero, $z\mapsto z/(bz+1)$. Applying it first gives

$$\begin{pmatrix}1&a\\0&1\end{pmatrix}\begin{pmatrix}1&0\\b&1\end{pmatrix}=\begin{pmatrix}1+p&a\\b&1\end{pmatrix},\qquad p=ab.$$

The pair has determinant 1 and trace $2+p$. Its law is $x^2-(2+p)x+1$ and its [four-point reading](#read-a-fixed-tick-from-four-points), when defined, is $J=(2+p)^2$. For nonzero $p$, only the **shear product** matters up to change of chart: $z\mapsto cz$ replaces $(a,b)$ by $(ca,b/c)$, and the other order of the two shears is a conjugate. The finite fixed points solve $bz^2-pz-a=0$, whose discriminant is $p(p+4)$.

| Shear product | The pair is | Fixed points |
|---|---|---|
| $p>0$ or $p<-4$ | a boost with eigenvalues $\pm\kappa^{\pm1}$, $\kappa+1/\kappa=\lvert2+p\rvert$ | two real |
| $p=-4$, or $p=0$ with exactly one nonzero shear | a shear | one |
| $a=b=0$ | the identity | the entire projective line |
| $-4<p<0$ | a turn of the line through $2\varphi$, where $2\cos\varphi=2+p$ | a conjugate pair off the real line |
| $p$ not real | a spiral | two |

The real fixed-point counts refer to real $a,b$; the last row concerns the complex projective line. There the trace $2+p$ is non-real, so the eigenvalue ratio cannot have modulus one or be positive real. The pair stretches and turns.

**Whole shear products.** For whole $p$ the pair turns only at $p=-1,-2,-3$, with laws $\Phi_6$, $\Phi_4$ and $\Phi_3$: a sixth, a quarter and a third turn of the plane. On the line, where $-1$ acts trivially, these are a third turn, a half turn and a third turn. Orders four and six never occur there: by [the list above](#which-turns-fit-on-a-rational-line) they need $J=2$ or $3$, and $J=(2+p)^2$ is a perfect square. Every whole $p$ outside $-4\le p\le0$ boosts by a quadratic irrational, because $p(p+4)=(p+2)^2-4$ is a square only when it is zero: two squares that differ by 4 are 4 and 0. The first boosts, at $p=1$ and $p=-5$, have laws $x^2\mp3x+1$ and eigenvalues $\pm\phi^{\pm2}$. These are the laws of the [side factor](../ladder/trees.md#which-tree-reaches-every-metallic-mean) $x^2-(m-2)x+1$ at $p=m-4$.

**Complex shear products.** Let $N$ have determinant 1 and trace $t$. Then $N^2$ has trace $t^2-2$, so $-N^2$ has trace $2+p$ at $p=-t^2$. Two matrices of determinant 1 with the same trace other than $\pm2$ are conjugate, and $N^2$ and $-N^2$ are one map of the line. So when $t^2$ is neither 0 nor 4, $N$ applied twice is the two-shear pair with $p=-t^2$. The [three screws of unit spin trace](../../research/phase/salem/ladders.md#which-lorentz-screw-does-the-integer-rule-itself-carry) have $t^2$ a primitive sixth, fourth and third root of unity, so their squares are the pairs whose shear product is a primitive third, fourth and sixth root of unity. The pair's larger eigenvalue is $-\lambda e^{\pm i\theta}$, where $\lambda$ and $e^{\pm i\theta}$ are roots of the Salem quartic $x^4-x^3-bx^2-x+1$ for $b=1,2,3$: $\lambda=1.7220838$, $2.0810190$, $2.3692054$ and $\theta=130.646^\circ$, $141.332^\circ$, $153.591^\circ$.

**What if the squared map has a repeated eigenvalue?** Work up to conjugacy over $\mathbb C$, keeping the prescribed $p=-t^2$. At $t=0$, Cayley–Hamilton gives $N^2=-I$. Its projective map is the identity: $p=0$ realizes it only if **both** shears vanish. If just one vanishes, the other fixes only one point.

At $t=\pm2$, write $N=\sigma I+K$ with $\sigma=t/2$ and $K^2=0$. If $K\ne0$, then $-N^2=-I-2\sigma K$ has one nontrivial Jordan block at $-1$. Every pair with $ab=-4$ has the same block: its trace is $-2$ and its off-diagonals are nonzero. This gives conjugacy even here. If $K=0$, the projective square fixes the entire line, whereas the prescribed pair fixes only one point. In particular **$N=I$ is a counterexample** to the unrestricted square claim: it prescribes $p=-4$, not the zero product that could realize the identity.

**One null line or two on the ladder.** At [rank nine](../ladder/growth.md#what-do-the-first-shear-and-boost-move) the kept form has the single null line $\mathbb R\delta$, and it is the form's radical: $\delta$ pairs to zero with every vector, so the form cannot see along it, and the tick shears along it. The tenth root $\alpha$ pairs with $\delta$ to $-1$. Then $\delta$ and $\delta+\alpha$ are two null vectors with Gram matrix $\left(\begin{smallmatrix}0&-1\\-1&0\end{smallmatrix}\right)$, a Lorentz plane, and the form $E_8\oplus U$ is no longer degenerate. In null coordinates $(u,v)$ on a Lorentz plane a boost is diagonal, $(u,v)\mapsto(\lambda u,v/\lambda)$. So the second null line does not straighten the first; it **pairs** with it, and a direction the form could not see becomes a plane a boost can act in. The rank-ten tick is the tenth reflection followed by the rank-nine tick. Its law changes from $(x-1)^2\Phi_2\Phi_3\Phi_5$ to Lehmer's polynomial: the double root at 1 opens into $\lambda=1.1762808$ and $1/\lambda$. The boost's own two null lines are irrational, not $\delta$ and $\delta+\alpha$. A rank-nine tick with a constant push added [has no rest point](../ladder/growth.md#where-does-a-pushed-tick-rest) unless the push reads zero along that line.

The classification by trace and the affine null root are classical (Beardon, *The Geometry of Discrete Groups*, chapter 4; Kac, *Infinite-Dimensional Lie Algebras*, chapter 6). Replay `cargo test --locked --offline --features experimental --test two_shears`. It checks every whole pair with $\lvert a\rvert,\lvert b\rvert\le8$ in integers, the three root-of-unity pairs against their quartics in binary64 to $10^{-12}$, with a fifth root of unity as a control, and the rank-nine and rank-ten statements in exact integers.

### What turn survives a closed loop of stretches?

Three pure Lorentz boosts can leave a spatial frame turned even though its velocity returns to rest. Use active matrices on columns $(t,x,y)$ with form $t^2-x^2-y^2$ and rest vector $o=(1,0,0)$. Apply $B_x(a)$, then $B_y(b)$, with positive rapidities. Each has a symmetric block $\left(\begin{smallmatrix}\cosh a&\sinh a\\\sinh a&\cosh a\end{smallmatrix}\right)$ on its time–space plane: it stretches opposite null directions by reciprocal factors. Let $(G,v)=B_yB_xo$. The pure boost back to rest has blocks $(G,-v^\top;-v,I+vv^\top/(1+G))$. The product fixes $o$, so its remaining action is a spatial rotation. With $g_1=\cosh a,\ g_2=\cosh b$, multiplication gives

$$\cos W=\frac{g_1+g_2}{1+g_1g_2},\qquad \sin W=\frac{\sinh a\,\sinh b}{1+g_1g_2}.$$

For two boosts with $(\cosh a,\sinh a)=(5/3,4/3)$ the answer is $(15/17,8/17)$. Exchanging the axes reverses the turn; a collinear out-and-back boost leaves none.

**What area?** Take the unit future hyperboloid, of curvature $-1$. For the column convention above, use the geodesic triangle $o,B_y o,B_yB_x o$. Its second leg is the image under $B_y$ of the $x$-boost leg from rest; the legs of lengths $b,a$ meet at a right angle. Boost transport along these legs, followed by the direct return, parallel-transports the frame around the triangle. Thus the magnitude of the [Wigner rotation](https://www.math.utoronto.ca/mgualt/courses/25-QM/docs/Wigner-1939.pdf) is its hyperbolic area, the angular defect $\pi$ minus the three interior angles ([Rhodes and Semon, 2004](https://arxiv.org/abs/gr-qc/0501070)). The transported *frame* retains this turn; the final velocity alone does not.

The [compact chart](../ladder/star.md#one-compact-chart-unity-and-the-flip-as-poles) also reads both motions: for $x=e^s$, $u=((x-1)/(x+1))^2=\tanh^2(s/2)$. Real rapidity gives a stretch; substituting $s=i\theta$ gives $u=-\tan^2(\theta/2)=-(1-\cos\theta)/(1+\cos\theta)$ away from the pole. The turn with cosine $3/5$ therefore reads $-1/4$; it is a chart example, **not** the loop angle above. This analytic continuation is distinct from physically composing real boosts, and from the [two-shear product](#what-do-two-shears-about-different-null-lines-make). It is one way to produce rotation, not its universal origin: the [zero-charge cubic turns without strain](../../research/cameras/cubic-meanings.md#can-one-steady-velocity-field-make-a-whole-cubic-tick). Replay: `cargo test --locked --offline --features experimental --test two_shears boost_loop`.

### Which extra beat separates the windings?

Whole beats cannot tell a spiral's windings apart. In a fixed-point chart, a loxodromic tick is $z\mapsto kz$. Every flow $z\mapsto e^{tL_m}z$ with $L_m=\operatorname{Log}k+2\pi im$ and $m\in\mathbb Z$ has that same time-one map, so readings at whole beats agree for every winding $m$. The four-point trace above cannot separate them either: it reads the tick, not a flow through it. A reading **between** beats can. This is time interpolation inside one known one-parameter family, not estimation of $k$.

**Assumptions.**
- The seed is a known point other than $0$ and $\infty$. A fixed seed is blind: $e^{tL_m}\cdot0=0$ for every $m$.
- Readings pass through a fixed, known, injective Möbius camera.
- Time runs forward from the seed at $t=0$, with $k$ and $\operatorname{Log}k$ known.

Nothing here rules out a motion outside this family that passes through the same readings.

**Alias classes (proved).** Take a reduced offset $p/q$ with $q>0$. Then

$$e^{\frac pq L_m}=e^{\frac pq\operatorname{Log}k}\,e^{2\pi i\,pm/q}.$$

Two windings $m$ and $n$ therefore give the same flow value exactly when $q\mid p(m-n)$. Since $\gcd(p,q)=1$, that happens exactly when $m\equiv n\pmod q$. Multiplying by a nonzero seed and applying an injective camera preserve equality and inequality.

So a set of offsets $p_i/q_i$ identifies $m$ exactly modulo $\operatorname{lcm}(q_i)$, and no finer. Coprime denominators multiply, and a single read at $1/\operatorname{lcm}$ does the same work. Numerators do not matter, and whole beats ($q=1$) carry no winding information.

Example: a half-beat read ties windings $0$ and $2$. A third-beat read breaks that tie, but together the half and third beats still tie $0$ with $6$. Adding a quarter beat to a half beat only reaches mod 4, while quarter and sixth beats reach mod 12.

**Certificate.** The measurement metric is the chordal distance on the camera's sphere, $\lvert u_1v_2-u_2v_1\rvert/(\lVert(u_1,v_1)\rVert\,\lVert(u_2,v_2)\rVert)\in[0,1]$, with each reading off by at most $\varepsilon$. A finite candidate list is **separated** if every pair has some beat whose predicted readings lie more than $2\varepsilon$ apart. By the triangle inequality, no reading set is then within $\varepsilon$ of two candidates.

Otherwise the certificate abstains and names the closest pair. Exact ties come from the integer congruence, never from a small floating-point distance. For the strict screw below, windings $0$–$5$ are separated by the half and third beats with margin $0.573$.

The certificate uses **true** chordal distances. The floating-point replay estimates them; it does not bound rounding error. At a rational beat it reduces $pm\bmod q$ in integers before computing the phase. Thus at $1/7$, winding $700000000000000001$ gives the same reading as winding 1: its gap from 0 is about $0.373116$, below $2\varepsilon$ for $\varepsilon=0.25$. At an irrational beat a timing error $\delta t$ alone changes the relative winding phase by $2\pi(m-n)\delta t$. Near the threshold, or when this timing error is significant, a numerical estimate is not proof of separation; a certified lower bound exceeding $2\varepsilon$ would be needed.

**Irrational offsets.** If $t$ is irrational, then $e^{2\pi it(m-n)}\ne1$ whenever $m\ne n$, so every pair is separated exactly and every finite list has a positive margin. There is still no uniform margin over all windings. At $t=(\sqrt5-1)/2$, Fibonacci windings satisfy $\lvert F_nt-F_{n-1}\rvert=\varphi^{-n}$, so the readings for $0$ and $F_n$ converge. In the replay, the margin falls from $0.0564$ for $\lvert m\rvert\le10$ to $0.0049$ for $\lvert m\rvert\le100$. Windings $0$ and $46368$ read only $4.1\times10^{-5}$ apart, so a $10^{-4}$ error forces abstention. Exact identifiability is therefore not robustness: without a bound on the winding, no error tolerance works.

**Control.** The strict screw is the plastic Rauzy multiplier $\alpha$, a complex root of $x^3=x+1$ with $\lvert\alpha\rvert=\rho^{-1/2}\approx0.8688$ and $\arg\alpha\approx139.67^\circ$. It is read from seed $1+i/2$ through the camera $(z+i)/(2z+1-i)$.

The replay checks the alias classes for every reduced $p/q$ with $q\le7$ and windings $\lvert m\rvert\le12$. It also checks three blind or ambiguous cases:
- Both fixed seeds, $0$ and $\infty$, are blind.
- A constant "camera" hides every winding, while the identity camera keeps the classes.
- Reversing time keeps the classes but not the reading: the modulus $\lvert\alpha\rvert^{-1/2}$ differs from $\lvert\alpha\rvert^{1/2}$, so no backward half beat with $\lvert m\rvert\le50$ comes within $0.34$ of the forward one.

Replay: `cargo test --locked --offline --features experimental --example pump_entry beat_windings`.

### Correct one wrong report from five centers

This time the readings are **simultaneous**. Five distinct, labeled inputs report the outputs of the same unknown Möbius map. If at most one output was substituted, any two candidate maps must agree at three or more inputs: each fits at least four of the five. Three distinct input-output pairs determine a projectivity, so there is only one candidate. Its disagreement with the reports gives the bad label and its corrected value; no disagreement means no error.

Take the five inputs $(0,1,\omega,\omega^2,\infty)$ of $\mathbb P^1(\mathbb F_4)$, with $\omega^2=\omega+1$. Invertible two-by-two matrices modulo nonzero scalars give $(16-1)(16-4)/3=60$ distinct projectivities. Acting on these five labels they are the even permutations (checked from the matrices). **Four reports need not suffice:** on the first four inputs, $(0,1,\omega,\infty)$ fits both the identity, with a bad report at $\omega^2$, and $z\mapsto\omega z/(z+\omega^2)$, with a bad report at $\omega$.

**Change the allowed tick, not the reports.** Field conjugation $z\mapsto z^2$ fixes $0,1,\infty$ and swaps $\omega,\omega^2$. Adjoining it gives the other 60 permutations as well. Now $(0,1,\omega,\omega,\infty)$ is one substitution from both the identity and conjugation. In fact, every single substitution duplicates one output and removes another. Either copy of the duplicate can be changed back to the missing value; these are the only two repairs to a permutation. The repairs differ by a transposition, so specifying the parity selects exactly one. A clean permutation still has a unique explanation: two permutations cannot differ at just one label.

The [exact replay](../../../examples/pump_entry/five_centers.rs) decodes all $60(1+5\cdot4)=1260$ clean or corrupted receipts for projective ticks, including infinity as an ordinary label. Allowing conjugation leaves two explanations for each of the 1200 corrupted receipts. These counts concern this five-point action, not elapsed time. Run `cargo test --locked --offline --features experimental --example pump_entry five_centers`.

**Repair without searching the group.** Use the same four input labels every time: $(\infty,0,1,\omega)$. Their ordered cross-ratio $[ac][bd]/([ad][bc])$ is $\omega$, where $[ab]$ is the determinant of homogeneous representatives (so infinity needs no exception). In a projectivity each bracket picks up the same determinant and the ratio stays $\omega$. In the other coset Frobenius squares it to $\omega^2$. These are the only two values for any ordered quartet of distinct centers: distinctness excludes $0,1,\infty$. In particular there is **no distinct harmonic fourth** here, since $-1=1$ in characteristic two.

Under the one-error promise a corrupted report repeats one value and omits another. Replace either copy with the missing value and read the fixed quartet once. Its ratio identifies that completion’s coset; the other completion swaps two outputs and belongs to the opposite coset. The known coset therefore picks both the bad label and its replacement, even if one of the two labels is outside the quartet. Without that orientation bit both repairs remain possible. A clean permutation needs no repair in either model. The replay compares both choices with the matrix-derived actions, across all $120$ clean permutations and $1200$ distinct corrupted reports.

## Every rational turn is a line law, moved

**When do rational coefficients give a rational 120° turn, and does the turn identify the law?** For three distinct rests, either cyclic order is represented over $\mathbb Q$ exactly when the discriminant $\Delta$ is a nonzero rational square. Plastic $(0,-1)$ fails this test: $\Delta=-23$. Its turn exists over $\mathbb Q(\sqrt{-23})$; [the exact matrix and oriented volume](#why-plastics-turn-is-not-rational) show why conjugation reverses it. At $\Delta=0$ there aren't three distinct rests to cycle.

Choose the positive square root when the turn is rational. Vary the coefficients but keep $a-b=3$: the heptagon law $(1,-2)$ and the pair $(3,0)$ have different rests but the same turn $\sigma(x)=-1/(1+x)$ and the same upper-half-plane fixed point $\omega$. Off that line the centre identifies the law. For example, translating the heptagon rests by $g(x)=x+2$ gives $L_{-5,6}(x)=L_{1,-2}(x-2)$. The centre is now $\omega+2$ and the turn in the original coordinates is $g\sigma g^{-1}(x)=(2x-3)/(x-1)$. The cycle is the same **after conversion**, not the same matrix.

Write $P_t=x^3+tx^2+(t-3)x-1$ for the line law at $(t,t-3)$ and $\omega=(-1+\sqrt{-3})/2$.

**Classification (proved).** Let a law $L$ have rational coefficients and $\Delta=s^2$ with $s>0$. Its Hessian roots are $h,\bar h$ with $h=u+v\sqrt{-3}$, $u=-B/(2A)$ and $v=s/(2|A|)>0$, since $B^2-4AC=-3s^2$. Put $\alpha=2v$, $\beta=u+v$ and $g(x)=\alpha x+\beta$, so that $g(\omega)=h$. Then either $h=\omega$ and $L$ is on the line, or

$$L(x)=\alpha^3P_t\Big(\frac{x-\beta}{\alpha}\Big),\qquad t=\frac{\beta^3-3\alpha^2\beta+\alpha^3-1}{\alpha\beta(\beta-\alpha)},\qquad\tau\propto\begin{pmatrix}\beta&-(\alpha^2-\alpha\beta+\beta^2)\\1&\alpha-\beta\end{pmatrix}=g\sigma g^{-1}.$$

1. The turn $\tau$ and the maps $g\sigma^{\pm1}g^{-1}$ are rational Möbius maps of order 3 fixing $h$ and $\bar h$. A Möbius map with these two fixed points is fixed by its multiplier at $h$, and order 3 leaves only the two primitive cube roots of unity. So $\tau=g\sigma^{\pm1}g^{-1}$, and the rests of $L$, one orbit of $\tau$, are $g$ of one orbit of $\sigma$.
2. An orbit $r,\ -1/(1+r),\ -(1+r)/r$ of $\sigma$ has product 1, so its monic cubic has constant $-1$. That cubic satisfies $(1+x)^3L(\sigma(x))=-L(x)$, so it lies on the line by the identity [above](#a-line-where-the-coefficient-is-an-angle): it is some $P_t$.
3. So $L(x)$ and $\alpha^3P_t((x-\beta)/\alpha)$ are monic with the same rests. Their constant terms give $-1=-\beta^3+3\alpha^2\beta-\alpha^3+t\,\alpha\beta(\beta-\alpha)$, which fixes $t$ unless $\alpha\beta(\beta-\alpha)=0$.
4. If $\beta=0$, then $h=2v\,\omega$ and the constant terms force $\alpha^3=1$, so $h=\omega$: the line itself, where every $t$ occurs. If $\beta=\alpha$, they force $\alpha^3=-1$, impossible for $\alpha>0$. These are the two rays where $h^3$ is real, so off the line $h^3$ is never real.
5. Conversely, any $h=u+v\sqrt{-3}$ with $u,v$ rational, $v>0$ and $h^3$ not real gives, by the same formula, a law with rational coefficients $a=\alpha t-3\beta$ and $b=\alpha^2(t-3)-2\alpha\beta t+3\beta^2$. Its rests are $g$ of an orbit of $\sigma$, so its turn $g\sigma g^{-1}$ is rational. A law determines its Hessian roots, so distinct centres give distinct laws.

The admissible off-line centres are precisely $h\in\mathbb Q(\sqrt{-3})$ in the upper half plane with $h^3$ not real. Rational curves of such centres give rational curves of cyclic laws. For pure shifts ($\alpha=1$) the curve is

$$a=-\frac{2\beta^2-3\beta+3}{\beta-1},\qquad b=\frac{\beta(\beta^2-2\beta+3)}{\beta-1},$$

which reaches integer coefficients off the line only at $\beta=2,-1,3$, giving respectively $(-5,6),(4,3),(-6,9)$. Indeed, write $\beta=1+k$. If $k$ is rational, $a=-2k-1-2/k$ can be integral only at $k=\pm1,\pm2,\pm1/2$; $k=\pm1/2$ gives nonintegral $b$, and $k=-1$ gives the line point $(3,0)$. The first two shifts start from $(1,-2)$ and the third from $(3,0)$. A rational affine map preserves the cubic field. The six laws in the table with $\Delta=7^2$ generate the heptagon field $\mathbb Q(\cos2\pi/7)$, and the two with $\Delta=9^2$ generate $\mathbb Q(\cos2\pi/9)$. Here $\Delta$ is the field discriminant $f^2$ times a square, and the conductor $f$ of a cyclic cubic field is at least 7 and never 3. Reversal sends the centre $h$ to $1/\bar h$.

**Exact readings.** [`ExactTurn::new(a,b)`](../../../src/experimental/unified.rs) refuses repeated roots. `entries()` returns each entry as $x+ys$, with $s^2=\Delta$ from `discriminant()`. `rational_matrix()` substitutes the positive square root when it is integral, and `line_partner()` gives the reduced fractions $(\alpha,\beta,t)$ off the line. To avoid cubing large integers it reads $t=(a+3\beta)/\alpha$ from the quadratic coefficient. The coefficient-box tests check projective order three, substitution of the matrix into $L$, and substitution of the line partner into the polynomial for every eligible law. In $[-30,30]^2$ this includes all 38 off-line irreducible examples below and 58 line laws, all with turn $[[0,-1],[1,1]]$ on the line. DIAL.UNIFY draws $(-3,-4)$ about its centre as the same $-120°$ rotor as the line law $(-12,-15)$ about $\omega$.

All 38 laws, with turn, substitution $x\mapsto(x-\beta)/\alpha$ and line parameter $t$:

| Law $(a,b)$ | $\sqrt\Delta$ | Turn | $\alpha$ | $\beta$ | Line parameter $t$ |
|---|---|---|---|---|---|
| $(-20,-9)$ | $7$ | `[[-13, -3], [61, 14]]` | $1/61$ | $-13/61$ | $-1259$ |
| $(-6,5)$ | $7$ | `[[2, -1], [3, -1]]` | $1/3$ | $2/3$ | $-12$ |
| $(-5,6)$ | $7$ | `[[2, -3], [1, -1]]` | $1$ | $2$ | $1$ |
| $(-3,-4)$ | $7$ | `[[-1, -1], [3, 2]]` | $1/3$ | $-1/3$ | $-12$ |
| $(4,3)$ | $7$ | `[[-1, -3], [1, 2]]` | $1$ | $-1$ | $1$ |
| $(9,20)$ | $7$ | `[[-13, -61], [3, 14]]` | $1/3$ | $-13/3$ | $-12$ |
| $(-9,6)$ | $9$ | `[[3, -1], [7, -2]]` | $1/7$ | $3/7$ | $-54$ |
| $(-6,9)$ | $9$ | `[[3, -7], [1, -2]]` | $1$ | $3$ | $3$ |
| $(1,-9)$ | $56$ | `[[1, -3], [1, 1]]` | $2$ | $1$ | $2$ |
| $(9,-1)$ | $56$ | `[[1, -1], [3, 1]]` | $2/3$ | $1/3$ | $15$ |
| $(-14,9)$ | $65$ | `[[7, -3], [13, -2]]` | $5/13$ | $7/13$ | $-161/5$ |
| $(-9,14)$ | $65$ | `[[7, -13], [3, -2]]` | $5/3$ | $7/3$ | $-6/5$ |
| $(-3,-10)$ | $65$ | `[[1, -7], [3, 4]]` | $5/3$ | $1/3$ | $-6/5$ |
| $(10,3)$ | $65$ | `[[1, -3], [7, 4]]` | $5/7$ | $1/7$ | $73/5$ |
| $(-15,-9)$ | $72$ | `[[-1, -1], [7, 3]]` | $2/7$ | $-1/7$ | $-54$ |
| $(9,15)$ | $72$ | `[[-1, -7], [1, 3]]` | $2$ | $-1$ | $3$ |
| $(-17,10)$ | $91$ | `[[18, -7], [37, -5]]` | $13/37$ | $18/37$ | $-575/13$ |
| $(-10,17)$ | $91$ | `[[18, -37], [7, -5]]` | $13/7$ | $18/7$ | $-16/13$ |
| $(4,-11)$ | $91$ | `[[9, -19], [7, 4]]` | $13/7$ | $9/7$ | $55/13$ |
| $(11,-4)$ | $91$ | `[[9, -7], [19, 4]]` | $13/19$ | $9/19$ | $236/13$ |
| $(-3,-16)$ | $133$ | `[[2, -13], [3, 5]]` | $7/3$ | $2/3$ | $-3/7$ |
| $(16,3)$ | $133$ | `[[2, -3], [13, 5]]` | $7/13$ | $2/13$ | $214/7$ |
| $(9,-12)$ | $153$ | `[[14, -19], [13, 3]]` | $17/13$ | $14/13$ | $159/17$ |
| $(12,-9)$ | $153$ | `[[14, -13], [19, 3]]` | $17/19$ | $14/19$ | $270/17$ |
| $(-26,13)$ | $203$ | `[[38, -13], [91, -9]]` | $29/91$ | $38/91$ | $-2252/29$ |
| $(-13,26)$ | $203$ | `[[38, -91], [13, -9]]` | $29/13$ | $38/13$ | $-55/29$ |
| $(-21,14)$ | $209$ | `[[13, -7], [21, -2]]` | $11/21$ | $13/21$ | $-402/11$ |
| $(-14,21)$ | $209$ | `[[13, -21], [7, -2]]` | $11/7$ | $13/7$ | $-59/11$ |
| $(-3,-24)$ | $243$ | `[[1, -7], [1, 2]]` | $3$ | $1$ | $0$ |
| $(24,3)$ | $243$ | `[[1, -1], [7, 2]]` | $3/7$ | $1/7$ | $57$ |
| $(4,-25)$ | $273$ | `[[2, -7], [1, 1]]` | $3$ | $2$ | $10/3$ |
| $(25,-4)$ | $273$ | `[[2, -1], [7, 1]]` | $3/7$ | $2/7$ | $181/3$ |
| $(-30,21)$ | $513$ | `[[21, -13], [31, -2]]` | $19/31$ | $21/31$ | $-867/19$ |
| $(-21,30)$ | $513$ | `[[21, -31], [13, -2]]` | $19/13$ | $21/13$ | $-210/19$ |
| $(17,-25)$ | $520$ | `[[9, -13], [7, 1]]` | $10/7$ | $9/7$ | $73/5$ |
| $(25,-17)$ | $520$ | `[[9, -7], [13, 1]]` | $10/13$ | $9/13$ | $176/5$ |
| $(16,-29)$ | $581$ | `[[74, -127], [49, 9]]` | $83/49$ | $74/49$ | $1006/83$ |
| $(29,-16)$ | $581$ | `[[74, -49], [127, 9]]` | $83/127$ | $74/127$ | $3905/83$ |

**Classical, cited.** Every rational Möbius map of order 3 is conjugate over $\mathbb Q$ to $\sigma$, by the rational canonical form of its matrix. The simplest cubics are Shanks's family ("The simplest cubic fields", *Math. Comp.* 28, 1974), and over $\mathbb Q$ they form a generic polynomial for cyclic cubic fields (Jensen–Ledet–Yui, *Generic Polynomials*, 2002, Chapter 2). Ours is only the bookkeeping inside this two-coefficient plane: the affine normal form $g(x)=\alpha x+\beta$, the closed form for $t$, the one-law-per-centre count, the shift curve and the table.

## A tick that is its own mirror

For a cubic, the **fixed-plus Laguerre iteration** replaces Newton's step with the expression below. The usual [Laguerre algorithm (Press et al., §9.5)](https://s3.amazonaws.com/nrbook.com/book_C210_pdf/chap09c.pdf) chooses the denominator of larger modulus; keeping the plus sign gives a different iteration when the other denominator is larger. Neither rule is [Halley's method](https://mathworld.wolfram.com/HalleysMethod.html), the order-three Householder iteration $x-2LL'/(2(L')^2-LL'')$.

$$\Lambda_{a,b}(x)=x-\frac{3L(x)}{L'(x)+2\sqrt{H(x)}}.$$

For $x>0$, with the positive square root and both sides finite and defined,

$$\Lambda_{-b,-a}(1/x)=\frac{1}{\Lambda_{a,b}(x)}.$$

*Proof.* Put $y=1/x$ and $\tilde L=L_{-b,-a}$, so $\tilde L(y)=-y^3L(x)$. Then $\tilde L'(y)=(xL'(x)-3L(x))/x^2$, and the reversal identity gives $\sqrt{\tilde H(y)}=\sqrt{H(x)}/x$. Substituting, $\Lambda_{-b,-a}(y)=(L'+2\sqrt H)/\big(x(L'+2\sqrt H)-3L\big)$, the reciprocal of $\Lambda_{a,b}(x)$. $\square$

So the forward and reciprocal Laguerre pumps are one pump seen from both ends of the inversion, which Newton's are not. The mirror is one case of a covariance that holds in every degree and under every Möbius map ([below](#every-degree-every-change-of-chart)).

At a simple rest with $L'>0$ the plus branch has Laguerre's cubic convergence. From unity its radicand is positive off the cusp, but this does **not** guarantee a nonzero denominator:

$$\Lambda(1)=1-\frac{3(P-Q)}{2P-Q+2\sqrt{P^2-PQ+Q^2}},$$

and swapping $P$ and $Q$ gives its reciprocal. Forward plastic, $(P,Q)=(3,4)$, lands at $1+3/(2+2\sqrt{13})\approx1.325694$, within $10^{-3}$ of $\rho$. Reciprocal plastic lands at $0.754322$, its reciprocal. Newton from 1 lands at $3/2$ and $4/5$, whose product is $6/5$.

**Same cubic, different motion.** At $b=-2$, both rules see $L=x^3-2x-1=(x+1)(x^2-x-1)$. Newton's [real two-cycle](../pump.md#which-starts-trade-places) exchanges $-0.801757\ldots$ and $0.429926\ldots$; the product of the two tick slopes is about $182$. That is magnification over **two** ticks, not a property of the roots. With fixed-plus Laguerre the middle root $m=(1-\sqrt5)/2$ is instead a repelling **fixed point**. At $m$, $L'<0$ and $\sqrt H=|L'|$, so the denominator of the tick is $-L'$ and $\Lambda'(m)=1-3L'/(-L')=4$. A nearby displacement stays on its side and grows fourfold to first order in **one** tick.

The two Newton cycle states straddle $m$. By the no-crossing inequality below, fixed-plus Laguerre from the left one decreases to $-1$; from the right one it increases to $(1+\sqrt5)/2$. Even $x=1/2$ distinguishes the maps: Newton lands exactly on $-1$ in one tick; Laguerre moves toward the positive root. No extra coordinate was dropped by Laguerre. It is the *readout* $x+1/x$, not either rule on $x$, that identifies reciprocal states. Use [`MonicLaw::at`](../../../src/experimental/laguerre.rs) for value, slope and curvature without taking a tick, and [`UnifiedLaw::rest`](../../../src/experimental/unified.rs) when only the positive rest is wanted on its admitted domain.

**Reading the refusal cap.** Fix a forward [drive](../pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q=-b>0$. From start $s$, `pump::hold_with` returns the **last accepted state** $x$, or $s$ if no tick succeeded. `Rested` tests step size, not the residual. An exact root satisfies $q=x^2-1/x$. The positive root and, above the fold, the more negative root have positive slope and attract the fixed plus branch locally. The middle root repels that branch.

A refusal tests a different condition. The radicand is $4H$ with $H=3qx^2+9x+q^2$. Completing the square gives $12qH=(6qx+9)^2-(81-12q^3)$. Thus a refusal **because the radicand is negative** ends strictly between
$$x_\pm(q)=\frac{-9\pm\sqrt{81-12q^3}}{6q}.$$
The interval exists only for $q^3<27/4$. At equality the two boundaries meet at the negative double root; above it there is no negative-radicand cap. On a boundary $H=0$, the real branches coincide if the denominator is nonzero. This is not the same as $H<0$, nor is a negative-radicand refusal a root: at a root $H=L'^2\ge0$. Other numerical or denominator refusals need not lie in the cap.

The cap describes **where a tick fails**, not which starts eventually fail. For plastic ($q=1$), $s=-1$ gives $H=-5$: Laguerre refuses immediately, whereas Newton reaches the positive plastic root with the same budget of 50 and stopping rule. At $q=1.75$, $s=-1.5$ starts **outside** the cap and lands at $x\approx-0.78524828$ **inside**. A budget of one reports `NotSettled`; a budget of 50 reports `Refused` on attempting the next tick. Both return exactly the same $x$.

[`terminal_state_slices`](../../../src/experimental/laguerre.rs) samples three $(s,q)$ windows at $256\times256$ cell centres with a budget of 50. It checks residual and slope at each settled state and the open interval at each refusal. Run `cargo test --locked --offline --features experimental --lib terminal_state_slices -- --nocapture` for counts of positive and lower roots, immediate refusals and later refusals.

**The landing is a perfect square.** Write $r=\sqrt{P^2-PQ+Q^2}$. Since $(P+Q)^2+r^2=2P^2+PQ+2Q^2$,

$$(2Q-P+2r)(2P-Q+2r)=(P+Q+r)^2,\qquad\text{so}\qquad \Lambda(1)=s^2,\quad s=\frac{2Q-P+2r}{P+Q+r},$$

wherever $P+Q+r\neq0$. The excluded cases are the cusp and the two nonpositive coordinate rays: $Q=0,P<0$ gives a pole, and $P=0,Q<0$ lands at zero. Neither gives a finite boost. Away from these cases the swap sends $s$ to $1/s$. Since $s$ can be negative (at $P=Q=-1$ it is $-1$), the doubled boost has rapidity $2\ln|s|$. Forward plastic has $s\approx1.151388$, near $\sqrt\rho\approx1.150964$.

For **rational** $P,Q$ in this chart the landing is rational exactly when $r$ is rational. In fact $t=\Lambda(1)=(2Q-P+2r)/(2P-Q+2r)$ gives $2(t-1)r=2Q-P-t(2P-Q)$. If $t=1$, then $P=Q$ and $r=|P|$. For **positive rational** sides this criterion says that $(P,Q,r)$ scales to a 60° integer triangle. The triangle $(3,8,7)$ gives $9/4$ and its swap $4/9$; $(5,8,7)$ gives $25/16$ and $16/25$. Scaling the first triangle by $\sqrt2$ leaves the landing $9/4$ even though $r=7\sqrt2$ is irrational. The half-landing $3/2$ reads as $\tfrac{13}{12}e_1-\tfrac{5}{12}e_2$, the $5$-$12$-$13$ triple.

The radicand at unity also reads the trace cubic: $T(2)=-(P-Q)^2$ and $T'(2)=PQ$, so $H(1)=(P-Q)^2+PQ=T'(2)-T(2)$.

**Three distinct real rests: the sign at unity selects the rest.** If $L(1)>0$, the plus branch decreases to the nearest rest on the left; if $L(1)<0$, it increases to the nearest rest on the right. Both are positive: $L(0)=-1$ and $L(+\infty)=+\infty$. If $L(1)=0$, unity is already a rest. This selects even among three positive rests. For example, with rests $1/8,2,4$ the tick from 1 selects $1/8$, not the largest rest.

To see why a step cannot jump across its target, put $w_i=1/(x-r_i)$, $S=\sum_i w_i=L'/L$, and $D=\sqrt{H}/|L|$ away from the rests. Logarithmic differentiation gives $D^2=\sum_i w_i^2-\sum_{i<j}w_iw_j$. For each permutation $i,j,k$,

$$4D^2-(3w_i-S)^2=3(w_j-w_k)^2>0.$$

The displacement is $-3/(S+2\,\mathrm{sign}(L)D)$. When $L>0$, $S+2D>3\max w_i$; the nearest rest to the left gives the largest positive $w_i$. The step is leftward and shorter than that distance. When $L<0$, $S-2D<3\min w_i$ gives the rightward bound instead. Hence the sign and bracket persist. A monotone bounded orbit has a limit, and short of its target the displacement is continuous and nonzero. This is an exact-real result, not a bound on binary64 iterations.

**One real rest: even the first step can fail.** At $(a,b)=(-4,3)$, $\Delta=-31$ and $(L(1),L'(1),H(1))=(-1,-2,1)$. The rest is positive, but the denominator is exactly zero. At the reciprocal pair $(-3,4)$ the first landing is exactly 0, where the positive-state tick refuses the next step. These are not numerical near misses. With $P=a+3$, $Q=3-b$, the identity $4H(1)-(2P-Q)^2=3Q^2$ shows that the denominator vanishes precisely on $Q=0,\ P\le0$ (including the cusp, already at rest). The reversed open ray lands at zero. Elsewhere a later step can only be taken when its radicand is nonnegative and its denominator nonzero.

### Which starts reach plastic's branch below the fold?

Fix the forward cubic $f=L_{0,-q}$ with $0<4q^3<27$ and its real root $r$. `MonicLaw::tick` uses one fixed branch of **Laguerre iteration**: it takes the plus sign, even for negative starting values, rather than choosing the denominator of greater modulus. Let $h_1<h_2$ be the zeros of $H=3qx^2+9x+q^2$. Both are negative. The Hessian chart from “What $H$ marks” above is a Möbius transformation normalized to send the fixed point $r$ to 1:

$$y=k\,\frac{x-h_2}{x-h_1},\qquad k=\frac{r-h_1}{r-h_2}>1.$$

It sends $h_2,r,h_1$ to $0,1,\infty$ and the **original chart's infinity** to $k$. In fact $f=[k^3(x-h_2)^3-(x-h_1)^3]/(k^3-1)$ by the two-cube decomposition above. Thus the normalized law is $y^3-1$. The interval $(h_1,h_2)$ maps to $y<0$: precisely the starts with no real square root. Elsewhere put $s=\sqrt y$. Substitution in the two Laguerre denominators gives

$$y_{\rm next}=R_\pm(s)=\frac{1\pm2s^3}{s(s^3\pm2)}.$$

The [branch-label rule](#every-degree-every-change-of-chart) matters: the determinant $k(h_2-h_1)$ and the scale $1/(k^3-1)$ are positive, so the fixed plus branch uses $R_+$ for $x>h_2$ ($0<y<k$), but $R_-$ for $x<h_1$ ($y>k$). Set $g(s)=s^2-1/s$. Its Newton map is $N_g(s)=s(s^3+2)/(2s^3+1)$, also the Halley map for $s^3-1$. Then $R_+(s)=1/N_g(s)$ and $R_-(s)=1/N_g(-s)$ wherever defined. The sign chooses the **input**, not the output: $N_g(1)=N_g(-1)=1$. Each Laguerre step takes a fresh signed square root, applies the Newton map, takes the reciprocal, and changes chart back. Iterating the Halley map alone therefore does not give these orbits.

**One threshold.** There is exactly one $0<s_*<1$ with $R_+(s_*)=k$: $R_+$ falls from infinity to 1 on that interval (its derivative has numerator $-2(s^3-1)^2$). Set $x_*=(kh_2-h_1 s_*^2)/(k-s_*^2)$. The basin of attraction of $r$ on the finite real line is exactly $(x_*,\infty)$. Its boundary $x_*$ is a pole in the original affine coordinate: the next point is at infinity, so `tick` returns no finite iterate.

To see why this first crossing decides convergence, $R_+(s)-1$ has the sign of $1-s$, and $sR_+(s)=(1+2s^3)/(s^3+2)$ lies below 1 for $s<1$ and above 1 for $s>1$. Hence $|\log y_{\rm next}|<|\log y|/2$ away from the fixed point while this branch is used. Successive iterates alternate about 1 with shrinking amplitude. For $s_*^2<y<k$ both the initial point and its first iterate are below $k$; every later iterate above 1 is smaller than the preceding one above 1. For $0<y<s_*^2$ the first iterate crosses $k$ and the branch changes.

**What happens after the crossing?** On $y>k$ write $c=2^{2/3}$. For $1<y<c$, $R_-(\sqrt y)>y$ since $R_-(s)-s^2=(1-s^6)/(s(s^3-2))$. Iteration must reach or exceed $c$ in finite time: there is no fixed point in $(1,c)$ and the next iterate tends to infinity as $y$ approaches $c$ from below. Above $c$ the next $y$ is negative, so the following step has no real square root. At $c$, however, the next $y$ is infinity, which represents the *finite* state $h_1$. The two endpoints form a **period-two orbit**: the projective limits at $y=\infty,0$ are $0,\infty$, respectively. The original denominator there is $f'\ne0$: a common zero of $H$ and $f'$ would require $ff''=0$, but the cubic has no repeated root and $f'(0)=-q\ne0$. Any start that reaches an endpoint therefore cycles instead of stopping. This classification assumes exact real arithmetic. Rounding near the boundary or a finite tick budget can leave the outcome unresolved.

Replay `cargo test --features experimental --lib forward_basin`: compare the predicted threshold and both labels with the original cubic tick, including an orbit that crosses the chart cut before it enters the refusal interval.

## Every degree, every change of chart

For a monic real law $f$ of degree $n\ge2$, Laguerre's pair of ticks is

$$\Lambda_\pm(x)=x-\frac{nf}{f'\pm\sqrt D},\qquad D=(n-1)^2f'^2-n(n-1)ff''.$$

For the two-coefficient cubic, $D=4H$ and $\Lambda_+$ is the tick above. `experimental::laguerre::MonicLaw::tick` computes $\Lambda_+$ over the reals and `MonicLaw::tick_minus` computes $\Lambda_-$. Each refuses a non-finite state, a negative radicand and a zero denominator. The two split the simple rests by slope. At a rest where $f'>0$, $\Lambda_+$ converges cubically. There $\sqrt D=(n-1)|f'|$, so $\Lambda_-$ has derivative $1+n/(n-2)$ and the rest repels it. Where $f'<0$ the two trade places. In degree two the repelled branch's denominator vanishes at the rest instead. On $x^3-3x+1$ only $\Lambda_-$ holds the middle rest $2\cos(4\pi/9)$.

### What does one Laguerre tick construct from the Newton reading?

Fix a real start $x$ that is not a root. Write $w_i=1/(x-r_i)$ for the inverse gaps to the $n$ roots, counting multiplicity. The roots need not be known: differentiating $f=\prod_i(x-r_i)$ gives both readings

$$S=\sum_i w_i=f'/f,\qquad Q=\sum_i w_i^2=S^2-f''/f.$$

Newton lands at $x-1/S$. Laguerre asks a different question: **what if one inverse gap were $u$, and the other $n-1$ were all $v$?** Keep the same $S$ and $Q$. Then $u+(n-1)v=S$ and $u^2+(n-1)v^2=Q$. Eliminating $v$ gives

$$(nu-S)^2=(n-1)(nQ-S^2)=D/f^2,\qquad v=(S-u)/(n-1).$$

Each solution constructs a local model: at displacement $h$, $f(x)(1+uh)(1+vh)^{n-1}$ has the same value, slope and second derivative as $f(x+h)$ at $h=0$. Its distinguished zero is $x-1/u$. These two proposals are precisely $\Lambda_\pm$: the code's $+$ takes $u=(S+\sqrt D/f)/n$, the **smaller** inverse gap when $f<0$. It does not choose the nearer landing at every start. In degree two the model has the actual pair of roots. If one root is simple and all the others coincide, one choice gives that simple root exactly. Neither statement requires solving for the roots to compute the tick.

**Where is Newton in the picture?** In the projective coordinate $z\mapsto 1/(x-z)$ the start is infinity and the two proposals have midpoint $S/n$. Back in the original coordinate this midpoint is $B=x-n/S$, not the Newton point $N=x-1/S$. Thus $(x,B;\Lambda_+,\Lambda_-)=-1$ for distinct points, and the ordinary Newton *displacement* is $1/n$ of the way from $x$ to $B$ in the original affine chart. This also identifies the exceptions: $S=0$ sends $B$ to infinity (Newton has no finite step); $u=0$ sends that model zero to infinity; $D=0$ merges the proposals and there is no harmonic quadruple. For all-real roots $nQ-S^2=\sum_{i<j}(w_i-w_j)^2\ge0$. With complex roots these are squares, not squared magnitudes: $D<0$ gives two nonreal proposals and the real tick refuses.

**Same construction, different roots.** At zero, $f(t)=(t-1)(t+1)^2$ and $g(t)=t^3+2t^2-2t-2$ both give $(S,Q)=(1,3)$. Newton lands at $-1$; Laguerre proposes $1$ and $-3/5$, harmonic relative to $0$ and $-3$. The first proposal is an exact root of $f$ but $g(1)=-1$. The two moments determine the proposed points, not whether the original law vanishes there. Test `two_inverse_gap_moments_determine_the_candidates_not_the_roots`.

**The radicand is a Hessian.** Homogenize to the binary form $F(X,Y)=Y^nf(X/Y)$. At $(x,1)$, Euler's identity $XF_X+YF_Y=nF$ gives $F_X=f'$, $F_Y=nf-xf'$, $F_{XX}=f''$, $F_{XY}=(n-1)f'-xf''$ and $F_{YY}=n(n-1)f-2(n-1)xf'+x^2f''$. Expanding,

$$F_{XX}F_{YY}-F_{XY}^2=n(n-1)ff''-(n-1)^2f'^2=-D.$$

So $D$ is minus the Hessian determinant of $F$, a covariant of degree $2(n-2)$. Substituting $nf=xf'+F_Y$ into the landing $[x(f'\pm\sqrt D)-nf : f'\pm\sqrt D]$ gives, with $v=(X,Y)$ and $J(u,w)=(-w,u)$,

$$\Lambda_\pm=\big[\,J\nabla F(v)\pm\sqrt{-\det\operatorname{Hess}F(v)}\;v\,\big].$$

**Theorem (domain included).** Let $M=\begin{pmatrix}a&b\\c&d\end{pmatrix}$ be invertible, $T(y)=(ay+b)/(cy+d)$ and $G=kF\circ M$ with $k\ne0$. Its affine polynomial $g(y)=k(cy+d)^nf(T(y))$ has formal degree $n$, even if its leading coefficient vanishes. Use complex square roots and retain each branch whose displayed homogeneous vector is nonzero. Then at each projective input the defined landings satisfy

$$\{T(\Lambda^g_+(y)),\,T(\Lambda^g_-(y))\}=\{\Lambda^f_+(T(y)),\,\Lambda^f_-(T(y))\}.$$

*Proof.* Put $G=k\,F\circ M$. Then $\nabla G(v)=kM^{\mathsf T}\nabla F(Mv)$, and for $2\times2$ matrices $JM^{\mathsf T}=\det(M)\,M^{-1}J$, so $J\nabla G(v)=k\det(M)\,M^{-1}J\nabla F(Mv)$. Also $\operatorname{Hess}G(v)=kM^{\mathsf T}\operatorname{Hess}F(Mv)\,M$, so $\det\operatorname{Hess}G=k^2\det(M)^2\det\operatorname{Hess}F$ and $\sqrt{-\det\operatorname{Hess}G}=\varepsilon k\det(M)\sqrt{-\det\operatorname{Hess}F}$ for a sign $\varepsilon$. Hence

$$J\nabla G(v)\pm\sqrt{-\det\operatorname{Hess}G(v)}\,v=k\det(M)\,M^{-1}\big[J\nabla F(Mv)\pm\varepsilon\sqrt{-\det\operatorname{Hess}F(Mv)}\,Mv\big].$$

The vectors on the two sides differ by an invertible linear map and a nonzero scalar. After matching the square-root signs, **either both vectors vanish or neither does**. A nonzero vector gives the asserted projective point, including infinity $[u:0]$ for $u\ne0$. The vector $(0,0)$ gives no point, in any chart; the formula assigns it no limiting value. For example, for $F=X^2$ at $(0,1)$ the gradient and Hessian determinant both vanish, so neither branch lands. In contrast, the cubic at $(-4,3)$ from unity has plus vector $(3,0)$; inversion sends that infinity to the ordinary zero of the swapped chart. $\square$

**Which branch.** Away from the input pole, put $s=cy+d$. Homogeneity of the Hessian determinant gives

$$ D_g(y)= k^2(\det M)^2 s^{2(n-2)} D_f(T(y)). $$

For instance $T(y)=2y$, $k=1$ carries $f(x)=x^2-1$ to $g(y)=4y^2-1$: the radicand changes from 4 to 16. For real data the sign of the radicand agrees in both charts, but this does **not** guarantee a finite principal-branch landing. The homogeneous gradient scales by $s^{n-1}$ and the principal square-root term by $s|s|^{n-2}$. Consequently the $+$ label for $g$ maps to the label with sign $\operatorname{sign}(k\det M)\operatorname{sign}(s)^n$ for $f$. This is a label rule, not a test for equality of values when the branches coincide. An affine tick also needs a nonzero denominator; it cannot represent either infinity or an indeterminate branch.

Three corollaries:

1. **Reversal mirror.** For $T(y)=1/y$ the monic reversal is $g(y)=y^nf(1/y)/c_0$, with $c_0=f(0)\ne0$. On $x>0$, inversion preserves the plus label for $c_0<0$ and exchanges labels for $c_0>0$. Thus for negative constant term, wherever both principal ticks are finite and reciprocal values exist, $\Lambda^g_+(1/x)=1/\Lambda^f_+(x)$; for positive constant term the mirror crosses labels, $\Lambda^g_-(1/x)=1/\Lambda^f_+(x)$. For $x<0$ the label rule stays the same in even degree and reverses in odd degree. Coincident landings cannot distinguish labels: $(x+1)^2$ has $c_0>0$ but from unity both branches land at $-1$, its own reciprocal. For plastic's quintic $x^5-x^4-1$ from $3/2$ the plus tick lands at $1.3232$; its reversal $x^5+x-1$ from $2/3$ lands at the reciprocal, $0.7557$. The sign-of-$f'$ branch rule is not covariant.
2. **The turn on the cyclic line.** On $a-b=3$, $(1+y)^3L(\sigma(y))=-L(y)$ for $\sigma(y)=-1/(1+y)$. Here $\det M=1$ and $k=-1$, and the dehomogenizing scale is $s=1+y$. For $y>-1$ the turn carries each branch to the other: $\Lambda_+(\sigma(y))=\sigma(\Lambda_-(y))$. For $y<-1$ the scale is negative and the degree is odd, which flips the rule a second time: $\Lambda_+(\sigma(y))=\sigma(\Lambda_+(y))$. At $(a,b)=(1,-2)$ and $y=-3$ both sides are $11/9$, while $\sigma(\Lambda_-(-3))\approx-0.1724$. At $y=-1$ the turn has its pole.
3. **Unit-circle closure.** For a real palindromic law, $y^nf(1/y)=f(y)$, and real coefficients also carry the defined landings at $y$ to their complex conjugates at $\bar y$. On $|y|=1$ we have $1/y=\bar y$. Thus the defined projective landings are closed under $z\mapsto1/\bar z$, with zero and infinity exchanged. When both branches land, either each is fixed on the circle or they are exchanged; there is no endpoint to classify for a zero homogeneous vector.

Proved: the theorem and the three corollaries. Checked: `laguerre` unit tests (agreement with the cubic tick on a grid; the mirror in degrees 3–7 on both labels, kept for constant $-1$ and crossed for constant $+1$; for $x^3-x+1$, $3\mapsto9/28$ while from $1/3$ the plus tick lands at $-8$ and the minus tick at $28/9$; each branch holding the rests whose slope repels the other on $x^3-3x+1$; and the cyclic-line turn on both sides of its pole for $(a,b)=(1,-2)$) and the atlas witness for DIAL.UNIFY (Lehmer's polynomial at 399 circle points). Measured, not proved: where the real tick converges in degree $n>3$; at Lehmer's 399 sampled circle points, how many land on the circle and how many swap.

## What this does not unify

It unifies the **laws** and their rest readout, not Newton trajectories. Ticking $T$ is a new pump on $y$. It is not a conjugate of the forward or reciprocal tick on $x$, because inversion [does not conjugate Newton's method](../pump.md#close-the-dual-pair-on-the-sphere). The [Laguerre tick](#a-tick-that-is-its-own-mirror) does commute with inversion, at the price of a square root per tick. Nothing here claims a cheaper or more stable drive than the existing [`pump`](../../../src/experimental/pump.rs) ticks.

Tests: `cargo test --locked --features experimental --lib unified` and `--lib laguerre`; the DIAL.UNIFY card's witness runs under `--example atlas`.

## Where the signs change

The heptagon is a useful check. Its polynomial is $x^3+x^2-2x-1$, its signed pair is $(1,-2)$, its drives are $(1,2)$ and its direct and inverse traces are $(-1,-2)$. Feeding any one of these pairs to the wrong constructor **changes the law**. The fourteen-gon's $x^3-x^2-2x+1$ has a different constant: neither pair describes it.

### Copying a law

`UnifiedLaw::forward(d)` passes $(0,-d)$ to `new`; `reciprocal(d)` passes $(d,0)$. The [counted cover](../../../src/experimental/unified/covers.rs) passes the signed pair unchanged between `ExactTurn::new` and `UnifiedLaw::new`. Switching to drives would move the negation from the forward input to transfers of the polynomial’s linear coefficient.

For example, [`laguerre`](../../../src/experimental/laguerre.rs) gives the same coefficients to `new(a,b)` and `MonicLaw::new` on $[-1,b,a]$; [DIAL.UNIFY](../../../examples/atlas/dial.rs) and [the clock’s slope](../../../tests/own_clock.rs) read $b$ back for $L'$. Each transfer would need a negation with drives. Conversely the clock check’s `ExactTurn::new(0,-drive)` starts with a drive, so it needs a negation with signed coefficients.

For a paper copy count one per other page giving the signed family or a named unified entry, however many times it repeats. This search lists them:

```sh
rg -l 'x\^3\s*\+\s*[au]\s*x\^2\s*\+\s*[bv]\s*x\s*-\s*1|L_\{[au],[bv]\}|UnifiedLaw|ExactTurn|x³ \+ a[· ]x² \+ b[· ]x' docs --glob '!unified.md'
```

Copying the displayed polynomial's pair into the constructor costs nothing for the signed pair and one translation per page for drives, except on [the binary table](../plastic/two-and-three.md), which works modulo two, where $b=-b$. This counts a reader's translations, not code execution or every mention of an individual root.

### Reading properties

Count each row once if it has a minus on a variable or subtracts a variable term. Also count those signs individually in the last column (signed, drives). Use the expressions shown, with squares unexpanded; a fixed $-1$, $-3$ or $-27$ is not a sign on a variable. These are counts of written formulas, not machine instructions. Substitute $p=a,q=-b$ to check each row.

| Property | Signed | Drives | Signs |
| --- | --- | --- | ---: |
| Linear coefficient | $b$ | $-q$ | 0, 1 |
| Forward drive $d$ | $(0,-d)$ | $(0,d)$ | 1, 0 |
| Reciprocal drive $d$ | $(d,0)$ | $(d,0)$ | 0, 0 |
| Reversed pair | $(-b,-a)$ | $(q,p)$ | 2, 0 |
| Direct and inverse traces | $(-a,b)$ | $(-p,-q)$ | 1, 2 |
| Trace after two steps | $a^2-2b$ | $p^2+2q$ | 1, 0 |
| Next word | $u-bv-aw$ | $u+qv-pw$ | 2, 1 |
| Previous word | $z+bv+aw$ | $z-qv+pw$ | 0, 1 |
| $L(1)$ | $a+b$ | $p-q$ | 0, 1 |
| Balance | $b=-a$ | $p=q$ | 1, 0 |
| Cyclic line | $a-b=3$ | $p+q=3$ | 1, 0 |
| $T$ quadratic term's coefficient | $a-b$ | $p+q$ | 1, 0 |
| $T$ linear term's coefficient | $-ab-a+b-3$ | $pq-p-q-3$ | 2, 2 |
| $-T(0)$ | $(a+1)^2+(1-b)^2$ | $(p+1)^2+(q+1)^2$ | 1, 0 |
| Rest margins (both positive) | $(a+3,3-b)$ | $(p+3,q+3)$ | 1, 0 |
| $-T(2)$ | $(a+b)^2$ | $(p-q)^2$ | 0, 1 |
| Hessian $A$ | $a^2-3b$ | $p^2+3q$ | 1, 0 |
| Hessian $B$ | $9+ab$ | $9-pq$ | 0, 1 |
| Hessian $C$ | $b^2+3a$ | $q^2+3p$ | 0, 0 |
| Discriminant | $a^2b^2+4(a^3-b^3)-18ab-27$ | $p^2q^2+4(p^3+q^3)+18pq-27$ | 2, 0 |
| Cover shift test $s^2$ | $a^2-4b$ | $p^2+4q$ | 1, 0 |
| Shifted pair, $2k=s-a$ | $(a+3k,ks)$ | $(p+3k,-ks)$ | 0, 1 |

Of these 22 properties, **14** carry a minus in signed coordinates and **9** in drives (**18 versus 11** individual signs in the two formula columns). In particular the fold's quadratic and linear coefficients, negative constant and rest margins give $1+2+1+1=5$ versus $0+2+0+0=2$. But the side of unity costs a subtraction in drives: reading only the symmetric fold would discard which root to keep.

### Which number to pass

| Operation | Natural input and point of conversion |
| --- | --- |
| Enter a polynomial, take powers, isolate real roots, or take a general Laguerre step | Signed coefficients. The [Lab](../../../viz/src/scene/lab.rs) reads $a,b,c$ and reverses **order**, not sign, to $[c,b,a]$ for [`powers` and `real_rests`](../../../src/cover.rs). `MonicLaw::new` takes that order too. None calls a two-number constructor. |
| Drive a pump or its reciprocal | Charge $d$. [`CubicStep`](../../../src/cubic.rs) keeps it through inversion. [`tick_at`](../../../src/experimental/pump.rs) selects the orientation. Only when entering the unified family does `forward` write $b=-d$; `reciprocal` writes $a=d$. |
| Reverse, fold, tick, read a rest | `reversed` restores a monic polynomial by negating the exchanged coefficients. `trace` forms the symmetric sums with $p=a,q=-b$; `tick` consumes that cubic. `rest` uses the two margins but keeps $L(1)$ to unfold. `own_root` uses the same sign even when it must bisect. |
| Evaluate, turn or deal | `at`, `hessian`, `turn`, `laguerre` and `ExactTurn::new` use signed coefficients directly. `turned` takes its matrix from `turn`; `cyclic_rests` tests $a-b=3$. `cubic` and `window_three_for` take signed laws into `law_forms`; the counted representative reverses with $(-b,-a)$ before and after a shift when needed. |
| Step, undo, reverse time or stride | [`Clock::from_traces`](../../../src/experimental/rank/clock.rs) takes $(-a,b)$. `step` subtracts the inverse trace times the middle word; `reverse` swaps traces, `undo` steps the reversed triple, `stride` takes traces of powers. `law` checks the negation of the direct trace on the way out: the least signed integer has no positive counterpart in the same width. |

**Slope** also changes convention: $3x^2+2ax+b$ in `laguerre`, $3x^2-d$ in `pump::margin`. Reversal and advance appear in the tables above. Converting inputs lets one rule serve each equation; it does not license replacing a checked integer operation with a float, or identifying a matrix trace with the folded cubic. The integer and floating Hessians and discriminants repeat with the **same** signs, so they are not counted again.
