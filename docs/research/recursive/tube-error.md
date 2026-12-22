# Tube volume settles sooner than the component count

On the same self-similar string, the normalized tube volume can be accurate to order $T^{-m}$ at log scale $T$ while the normalized component count still jumps by order $T^{-m/2}$. This holds when the $m$ non-anchor log costs are simultaneously badly approximable. In that case a window of width a constant times $T^{-m/2}$ contains persistent positive and negative volume errors of order $T^{-m}$; a single nearly exact sample need not tell either sign. The constants depend on the string, not just its dimension. Select the observable before choosing the read's precision or spacing. A static fit is a reference, not a requirement: if the contractions change, the previous dimension alone cannot certify the next reading. Compare what can be retained and price any new reads on both sides.

## One tree, two reads

Take distinct ratios $r_i=e^{-bc_i}$, $b>0,c_i>0,c_M=1$, with positive integer multiplicities $n_i$. Assume there are at least two child copies and finitely many positive initial gaps $g_j$ of total length $1-\sum_i n_i r_i$. Each word gives a length $g_jr_w$, counted with its multiplicity. Put

$$
\sum_i n_i r_i^D=1,\quad h=bD,\quad p_i=n_i r_i^D,\quad \mu=\sum_i p_i c_i,\quad a_j=-\log(g_j)/b.
$$

Here $0<D<1$. For $z=e^{-bt}$ (twice the tube radius), take the inner tube $V(z)=\sum_\ell\min(z,\ell)$, $W(t)=z^{D-1}V(z)$, and

$$K_g=\frac{b\sum_j g_j^D}{h(b-h)\mu},\qquad E=W-K_g.$$

Grouping lengths by their costs gives $W=\nu*f$, with $\nu=\sum_{j,w}g_j^Dp_w\delta_{a_j+s_w}$, $s_w=\sum_{i\text{ in }w}c_i$, $p_w=\prod_{i\text{ in }w}p_i$, and $f(x)=e^{-hx}$ for $x\ge0$, $e^{(b-h)x}$ otherwise. Every unit interval has uniformly bounded $\nu$ mass: on each infinite random word with letter probabilities $p_i$, at most $1+\lfloor1/\min c_i\rfloor$ prefixes hit it. In particular $W$ and its one-sided derivatives are bounded. Since the jump of $f'$ is $-b$, in distributions

$$E''\le C\,dt-b\nu$$

for a string-dependent $C$. This inequality keeps the jumps even when the summed volume is smooth to the eye. If $N(z)$ counts lengths $\ell\ge z$, use $V'_-(z)=N(z)$, so

$$z^D N(z)=(1-D)W(t)-W'_+(t)/b.$$

An atom of mass $a$ makes this normalized count jump by $a$; $W$ itself is continuous. This is the difference between retaining a boundary count and smoothing it, not two estimates for one observation. Compare [exact and near phase returns](spectral.md#the-phase-of-a-scale-measurement) and the [integer-capacity search](cost-cut.md#which-cut-minimizes-both-bills), where exact counts have to survive a different decision.

## Which phase returns set the volume rate?

Assume nonlattice costs (at least one $c_i$ irrational). Write $\eta_v=\max_i\|vc_i\|_{\mathbb R/\mathbb Z}$ for $v\in\mathbb N_{>0}$. For any positive nondecreasing $B$ on $[1,\infty)$ with $B(2u)\le C_B B(u)$,

$$
E(t)=O(B(\sqrt t)^{-2})\iff B(1/\eta_v)=O(v),\qquad
E(t)=o(B(\sqrt t)^{-2})\iff B(1/\eta_v)=o(v).
$$

### Upper bound: space the hits before adding them

Use the bilateral Laplace transform, with variable $s$ to distinguish it from the tube width $z$. For $0<\Re s<b-h$ the transform of $W$ is

$$F(s)=\frac{b G(s)}{(s+h)(b-h-s)P(s)},\qquad G(s)=\sum_j g_j^De^{-a_js},\quad P(s)=1-\sum_i p_i e^{-c_i s}.$$

Its residue at zero is $K_g$. Subtract $K_g\rho/[s(s+\rho)]$, $\rho>0$, the transform of $K_g(1-e^{-\rho t})\mathbf1_{t\ge0}$. The difference has a removable singularity at zero and quadratic decay at infinity on each positive vertical line. Invert on $s=1/t+iy$, and integrate by parts $L\ge1$ times over the **whole line**. At each fixed abscissa the derivatives vanish at infinity and are integrable. There are no frequency-cell boundary terms.

Here are the uniform derivative estimates. Away from small phase returns, $\Re P\gtrsim a+\sum_i\|yc_i/(2\pi)\|^2$ at $s=a+iy$ with $a>0$ small, and $P$ and its derivatives are bounded. Wherever $|P|$ is small the anchor forces $y$ near $2\pi v$ and every phase there is small. On a fixed small interval about $2\pi v$ with $\eta_v$ small, $\partial_y\Im P$ is bounded below; it has a unique imaginary-part zero at $y_0=2\pi v+O(\eta_v)$ (take the interval fixed first, then reduce the allowed $\eta_v$). The phase triangle inequality using the anchor gives $\Re P\gtrsim a+\eta_v^2$ throughout that interval. Hence $|P|\gtrsim a+\eta_v^2+|y-y_0|$. Integrating the $L$-th derivative's worst power $|P|^{-L-1}$ costs at most $C_L(a+\eta_v^2)^{-L}$. The numerator and its derivatives, including the two kernel denominators, contribute $O_L(v^{-2})$. The zero band is now regular. The other portions have $|P|$ bounded below; for the subtracted rational term only the zero band needed the cancellation. This gives, including the exponentially small subtraction error,

$$|E(t)|\lesssim_L t^{-L}+\sum_{v\ge1}v^{-2}(1+t\eta_v^2)^{-L}.$$

For any $y>0$, hits with $\eta_v\le y$ start no sooner than $Q(1/(2y))$ and any two are separated by at least that much, where $Q(u)=\min\{v\ge1:\eta_v\le1/u\}$. Thus the sum of their $v^{-2}$ is $O(Q^{-2})$. Set $Q(u)=1$ when $u<1$. The arithmetic hypothesis gives $Q(u)\gtrsim B(u)$, or $B(u)/Q(u)\to0$ in the little-o case. Split the sum at $y=1/\sqrt t$ and then into shells ending at $2^j/\sqrt t$. Multiplying by $B(\sqrt t)^2$ costs at most a fixed power of $2^j$ by doubling. Taking $L$ larger than this power gives a summable majorant; for little-o each fixed shell tends to zero. Doubling also gives polynomial growth for $B$, so the $t^{-L}$ term can be made little-o. Without a rate assumption the unweighted sum is dominated by $\sum v^{-2}$ and tends to zero, since $\eta_v>0$ for each $v$.

### Lower bound: the volume cannot hide concentrated prefix mass

For one fixed gap, write its cost as $a_j$. Stop the random word on first crossing $T-a_j-2-c_{\max}$. The crossing cost is below $T-a_j-2$; append copies of a shortest letter to reach $[T-a_j-c_{\min},T-a_j)$, using a bounded number of extra letters. The extended stopped words are still prefix-free, with mass bounded below. Before extension the stopped sums of $\mathbf1_{\{i\}}-p_i c/\mu$ have mean zero and second moments $O(T)$: the increments are centered and bounded and the stopping depth is deterministically $O(T)$. Chebyshev and a fixed sufficiently large central box leave fixed positive mass with counts $k_i=p_iT/\mu+O(\sqrt T)$. Extension changes these counts by $O(1)$.

Write $vc_i=l_i+\xi_i$, $l_i\in\mathbb Z$, $|\xi_i|\le\eta_v$, and choose $T=(\kappa/\eta_v)^2$. The central atoms lie within $O(\kappa/v)$ of a translated $1/v$ grid: the translation absorbs $a_j+\sum_i\xi_i p_iT/(v\mu)$. In the fixed window there are $O(v)$ grid points. Choose a fixed small $\delta>0$, then $\kappa$ small enough that nonnegative smooth bumps of width $\delta/v$ centered there equal one at all these atoms. Their total integral is $O(\delta)$ and the second derivative of their sum is bounded by $O_\delta(v^2)$. Test $E''\le C\,dt-b\nu$ against the bumps and integrate by parts: on a fixed-width window $\int|E|\gtrsim v^{-2}$. The assumed upper rate on that window, with doubling to compare $B(\sqrt T)$ and $B(1/\eta_v)$, forces the arithmetic bound. The same argument gives little-o along every sequence with $\eta_v\to0$; when $\eta_v$ stays bounded away from zero, $B(1/\eta_v)/v\to0$ directly.

## How far apart should the readings be?

Put $m=M-1$ and assume $\eta_v\ge\gamma v^{-1/m}$ with $\gamma>0$. Then $B(u)=u^m$ gives $E(T)=O(R^2)$, $R=T^{-m/2}$. The next argument establishes a sign on each side of zero in value, not just a lower bound on $|E|$ along a subsequence.

**Find a nearby atom.** Complete integer offsets for the first $m$ letter counts with an integer count for the last letter. The scaled lattice of offsets

$$\left(k_1/\sqrt T,\ldots,k_m/\sqrt T,\; (k_M+\textstyle\sum_{i<M}c_i k_i)/R\right),\qquad k\in\mathbb Z^M,$$

has determinant one. Its dual consists of $(\sqrt T(l_i-vc_i)_{i<M},Rv)$, and its shortest nonzero vector is bounded below uniformly: for $v=0$ its norm is at least $\sqrt T$, otherwise either $R|v|\ge1$ or $\sqrt T\eta_{|v|}\ge\gamma$. This gives bounded covering radius in fixed dimension. Indeed, the exterior product of $M-1$ independent vectors witnessing the first successive minima is a nonzero dual vector (determinant one), so the product of those minima is bounded below; Minkowski's second theorem bounds the product of all minima above. The parallelepiped of $M$ independent bounded vectors then covers, even if they span only a sublattice. Target counts $p_i(T-a_j)/\mu$ for $i<M$ and target cost $T-a_j$ in the last coordinate. The completed $k_M$ is also within $O(\sqrt T)$ of its center. All counts are positive eventually and multinomial Stirling gives mass $\gtrsim T^{-m/2}$ at this cost, since the depth is $T/\mu+O(\sqrt T)$ and each count is within $O(\sqrt T)$ of its expected count at that depth.

**Force a swing, then the other sign.** At the atom $u=T+O(R)$ a triangular second difference gives $E(u+d)+E(u-d)-2E(u)\le Cd^2-b\nu\{u\}d$. With $d$ a sufficiently small constant times $R$, the swing is $\gtrsim R^2$. The bound $|E|=O(R^2)$ and semiconcavity bound both one-sided slopes by $O(R)$: apply the supporting quadratic with curvature $C$ at steps $\pm R$. Thus one sign of size $\gtrsim R^2$ persists over a subinterval of width $\gtrsim R$ near $T$.

Average with a nonnegative smooth unit-mass kernel of width $AR$ about $T$, positive and bounded below by $c/(AR)$ on the middle half of its support. For fixed $A$ and large $T$, the same inversion estimate applies with the kernel's transform multiplying $F$: it and its first $L$ frequency derivatives each add $O_{L,K}((1+AR|y|)^{-K})$ (powers of $AR\le1$ are harmless). Use $K=2$ in nonzero bands. The sum now has an extra factor bounded by $(ARv)^{-2}$. The shell spacing above implies $\sum_{\eta_v\le y}v^{-4}\lesssim y^{4m}$, so the average is $O(R^2/A^2)+O_L(T^{-L})$ with constants independent of $A$ for $AR\le1$. But the persistent sign contributes $\gtrsim R^2/A$; choose a sufficiently large fixed $A$. The opposite sign must reach magnitude $\gtrsim R^2/A$, hence order $R^2$ at that fixed $A$. It too persists by the slope bound. Every sufficiently late $T$ has both signs within $O(R)$, whereas windows of width $o(R)$ can lie entirely within a persistent sign. The same atom forces an order-$R$ count jump, and the slope bound gives an order-$R$ count error relative to $(1-D)K_g$. A zero of $E$ says nothing by itself about the count.

**Rank is not the number of listed ratios.** If the rational rank of the costs including 1 is $r<M$, express every cost in a rational basis beginning with 1 and clear denominators. The central counts above give $O(\sqrt T)$ possibilities for each of the other $r-1$ coordinates. For each choice only $O(1)$ first coordinates place the cost in $[T-c_{\min},T]$. Cover these at most $O(T^{(r-1)/2})$ atom positions by bumps of width $\delta T^{-(r-1)/2}$: retain a maximal width-separated subset and use double-width plateaus to cover all the points with bounded overlap. The bump test gives $\int|E|\gtrsim T^{-(r-1)}$ on a fixed-width window about $T$. To separate the signs, use the exact flux

$$H(T)=\sum_i p_i\int_{T-c_i}^T E(u)\,du=-J e^{-hT}/h\qquad(T\ge\max_j a_j)$$

has derivative $\sum_j g_j^D f(T-a_j)$, where $J$ is the number of gaps. Its integration constant follows by integrating the corresponding flux for $W$ from $-\infty$: the total source integral is $\mu K_g$. Integrate $H$ over a fixed interval of right endpoints containing the bump window plus $c_{\max}$ of slack on both ends. The resulting nonnegative weight equals $\mu$ throughout the bump window, is bounded by $\mu$, and is zero beyond a fixed-width enlargement. The weighted signed integral is exponentially small while the weighted absolute integral is $\gtrsim T^{-(r-1)}$. Hence each sign has an integral of this order or larger on the enlargement. This does not give the full-rank upper bound or shrinking windows for rank-deficient inputs.

For full-rank examples, use $c=(1,\lambda,\ldots,\lambda^{M-1})$, $\lambda=2^{-1/M}$, relabeling the anchor last. The integer shift matrix $A$ on column coordinates, $(Ax)_j=2x_{j+1}$ for $j<M$ and $(Ax)_M=x_1$, has eigenvalue $2\lambda$ of degree $M$ (Eisenstein at 2). A nearest integer vector $k$ to $v c$ has coordinates within $\eta_v$. The determinant with columns $k,Ak,\ldots,A^{M-1}k$ is a nonzero integer by irreducibility. Subtract the matching multiples of $k$ from all but the first column to bound it by $O(v\eta_v^m)$. This proves the required lower bound. Pick $b$ large enough to leave positive gap length.

## A finite check, not a fitted exponent

Run `python3 examples/tube_error.py` from the checkout. Take $r=(e^{-\sqrt2},e^{-2})$, $g=1-r_1-r_2$ and use $z=g e^{-2t}$ for the replay's translated coordinate. Divide normalized volume and its limit by $g^D$; the formal gap-one error is $E_0$. The two independent sums (positive clipped terms plus exact tail, versus total length minus finite excess) enclose $10^8 E_0$ in $(86453,86454)$ at $t=12$ and $(-271852,-271851)$ at $t=97/8$. They group multiplicities by the exact binomial counts, stop just before depth 18, and use outward-rounded integer intervals on a $10^{-42}$ grid. All later terms have length below the threshold; the first route adds their exact geometric tail.

For $r=(1/3,1/3)$ the duplicate type has multiplicity two, not two independent costs. Summing the clipped terms through depth $k$ and their geometric length tail gives formal $W_0(k+x)=2e^{-hx}+2e^{(b-h)x}-e^{-h(k+x)}$, for integers $k\ge0$ and $0\le x<1$. At $x=0,1/2$ the limits are 4 and $\sqrt2+\sqrt6$, respectively. Thus there is no normalized limit in this control. Positive gaps translate and weight copies of the same renewal signal. With $b=2$, the choice $g_2/g_1=e^{1/41}$ makes their phases opposite at frequency $2\pi\cdot41$ in the $t$ coordinate. Opposite phases do not imply equal magnitudes, let alone cancellation at a displaced complex root.

## What the comparison says about earlier bounds

[Lapidus and van Frankenhuijsen (2004), §4, (4.7)–(4.9)](https://arxiv.org/pdf/math/0401156) give the pole approach, the leading content and a bound with log power $(m/2)-\varepsilon$ for badly approximable costs, described there as best possible. [The 2003 paper, §7 and Remark 7.11](https://projecteuclid.org/journals/experimental-mathematics/volume-12/issue-1/Complex-Dimensions-of-Self-Similar-Fractal-Strings-and-Diophantine-Approximation/em/1064858783.full) associates the log power $m/2$ with the best dimension-free region (the introduction allows a loss). The book references are [Tubular Neighborhoods and Minkowski Measurability, first edition](https://doi.org/10.1007/978-0-387-35208-4_9) and [Fractal Tube Formulas, second edition](https://doi.org/10.1007/978-1-4614-2176-4_8), Theorem 8.37 (second ed., pp. 265–266); the publisher's accessible chapter records did not expose the proof pages. In the full badly approximable case the older bounds remain valid, but the literal best logarithmic power for this observable is $m$ by the independent bound and recurring signed lower readings above. A sharp near-root *region* is a different assertion, as is the sharp leading radius power $1-D$. Adding the exterior tube length $z$ changes $E$ by $e^{-ht}$, not these conclusions.

For the near-root comparison, at $s=2\pi iv+u$ solve $\sum p_i e^{-c_i u-i\theta_i}=1$, with $\theta_i=2\pi(vc_i-l_i)$. The simple zero at phase zero has first displacement $-i\bar\theta/\mu$; the real displacement to second order is $-\sum p_i(\theta_i-c_i\bar\theta/\mu)^2/(2\mu)$, with $\bar\theta=\sum p_i\theta_i$. The anchor's phase is zero, so this quadratic form controls $\eta_v^2$ above and below. An individual root can disappear from the tube transform when $G$ vanishes. Partition the $J$-torus into $12^J$ boxes and difference two of $0,(va_j)_j,\dots,12^J(va_j)_j$ modulo one to get a multiplier $q\le12^J$ with all gap phases within $1/12$ turn at $qv$. When $\eta_v$ is small, the associated root displacement $O(q\eta_v)$ preserves a positive real part of the rotated numerator (indeed the phases are already near zero). This gives surviving near roots at bounded multiples, not survival at any selected root. The geometric lower bound does not use them.

[Hensley–Su, Theorem 1 and (12)](https://arxiv.org/abs/math/0102206) and [Borda, §2.3 and Theorem 6](https://arxiv.org/abs/2004.14089) use difference spacing or weighted Fourier sums for torus walks. Their metrics and discrete clocks do not imply the tube bound. The quadratic frequency weight here comes from the two denominators of the clipped-length kernel; the unsmoothed count does not have that weight. No rate for arbitrary length lists, higher-dimensional tubes, or root motion follows from these comparisons.
