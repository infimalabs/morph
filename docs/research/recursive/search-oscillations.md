# Which search oscillations survive a change of reading?

**At a fixed horizon, the best single-share fit to optimal cuts depends on simultaneous returns of the answer prices.** Raw and centered counts see the same nearby frequencies; at each frequency the centered count damps the response by the size of the phase mismatch. A first return much closer than the horizon's resolution can barely register in the centered count at its own frequency. Its neighboring harmonics together still force a discrepancy in **positions**, not in the bill.

The [integer rule](cost-cut.md) and the single-share fit answer different questions. A fixed choice can be best while conditions are still. The point of carrying state is to continue when they move without buying the same information or rebuilding the decision. Compare against a simple rule that can react too, charging both for observations, switching and reconstruction. A positional miss alone is not evidence to buy a new quote, nor is nearness to a static optimum a requirement.

## The threshold tree and the quantity being fitted

Use $d\ge2$ compulsory ordered answers with fixed positive additive prices $c_i$, normalized so $c_d=\max_i c_i=1$. At least one $c_i$ is irrational. Repeated prices and rational relations are allowed. Write $g=d-1$. Expanding a prefix of cost $s$ adds $g$ leaves and increases their total cost by $gs+\sum_i c_i$. Thus the cheapest internal prefixes give the least uniform mean. They also give the least worst cost: under budget $t+1$ only prefixes costing at most $t$ can be internal. Positivity makes any initial segment of the ordered costs ancestor-closed. At a completed threshold all eligible prefixes are forced by either objective.

Let $M(t)$ count words of cost at most $t$, including the empty word, with $M(t)=0$ for $t<0$. Then $N(t)=1+gM(t)$ is the full leaf count, and for $t\ge0$ the first split is $m_i(t)=N(t-c_i)$. In particular $N(t)=\sum_iN(t-c_i)$ there. At a partial level one selects tied expansions. If child $i$ contains $a_i$ of the ties, order its $a_i$ events $j/a_i$ together with those of the other children, breaking ties by child index. For a prefix of $j$ events the child counts differ from their proportional assignments by at most $d+1$: at the cutoff each count is within one of its interpolated count, and the total is within $d$. These counts lie between the two full cuts. Recursing within the children keeps both optimal costs; the previous and next completed sizes differ by at most a factor of $d$. The cut immediately before the root expansion is not a querying cut.

At a horizon $X$, fit a **single** simplex vector $q$ for every legal size $d\le n\le X$, $n\equiv1\pmod g$. Denote by $E(X)$ the minimum of $\max_{n,i}|k_i(n)-q_i n|$, allowing both $q$ and the policy $k$ to depend on $X$, with $k$ attaining both optimal costs. Nothing below permits a new $q$ at each size. This is a deterministic, uniform-prior, compulsory-arity model; compare the [empty-answer convention](three-answers.md#does-the-binary-half-unit-argument-survive).

Choose $h>0$ by $\sum_i e^{-hc_i}=1$ and set $p_i=e^{-hc_i}$, $\mu=\sum_i p_i c_i$, $F(t)=e^{-ht}N(t)$, $K=g/(h\mu)$. Each full leaf costs in $(t,t+1]$ and the leaf probabilities $e^{-hc(w)}$ sum to one. Hence $1\le F(t)\le e^h$ for $t\ge0$. Define

$$ L_i f(t)=p_i(f(t-c_i)-f(t)),\qquad L_iF(t)=e^{-ht}(m_i(t)-p_iN(t)). $$

Write $D_0(T)=\sup_{[T-1,T]}|F-K|$; for $k\ge1$, write $D_k(T)$ for the largest window supremum of $|L_{i_1}\cdots L_{i_k}F|$ over all index tuples. The maximum over branches matters: an individual branch can have zero first-order response.

## The finite return sum

Let $U=\sqrt T$, $\eta_v=\max_i\|v c_i\|$ (distance to an integer), $Q=\min\{v\ge1:\eta_v\le 1/U\}$, and $R_v=U\eta_v$. For positive $v$, reduce $2\pi v c_i$ modulo $2\pi$ to $\delta_i(v)\in[-\pi,\pi]$ with $\delta_d=0$. Define

$$ \ell_v=\frac{\sum_i p_i\delta_i(v)}{\mu},\qquad b_i(v)=\delta_i(v)-c_i\ell_v,\qquad \Phi_v=\frac{\sum_i p_i b_i(v)^2}{2\mu}, $$
$$ H_k(U)=\frac1Q+\sum_{1\le v<Q}\frac{R_v^k}{v}e^{-U^2\Phi_v}. $$

**Window law.** For fixed prices and fixed nonnegative integer $k$, as $T$ tends to infinity,

$$ D_k(T)\asymp U^{-k}H_k(U),\qquad \frac{E(X)}{X}\asymp \frac{H_1(U)}{U}\quad (T=\log X/h). $$

The constants can also be taken uniformly with the normalized prices in a compact positive range, for incommensurate vectors there. Fixed translates of the window give the same bounds with the original $U,Q$. These are window suprema, not lower bounds at each threshold. The quadratic loss of the nearby roots is the local mechanism of [Lapidus and van Frankenhuijsen, Lemma 6.11 and Theorem 6.12](https://arxiv.org/abs/math/0111067). The argument below addresses the additional cutoff, jumps and phase cancellation for these readings.

### Can unsmoothing lose a jump at a changed cutoff?

Put $D(z)=1-\sum_i p_i e^{-zc_i}$. In the band $|\Im z-2\pi v|\le\pi$, write $w=z-2\pi i v$. The zero equation near $w=0,\delta=0$ is $\sum p_i e^{-i\delta_i-c_i w}=1$, whose derivative in $w$ is $-\mu$ there. Its linear solution is $-i\ell_v$. Substituting $w=-i\ell_v+y$ gives $-\mu y-\sum p_i b_i^2/2$ to second order. Thus for a fixed sufficiently small near-band radius in phase space,

$$ \zeta_v=2\pi i v-i\ell_v-\Phi_v+O(\eta_v^3),\qquad
 \lambda_v=-\Re\zeta_v\asymp\eta_v^2,\qquad
 e^{-(h+\zeta_v)c_i}-p_i=-ip_i b_i+O(\eta_v^2). $$

Indeed $\sum_i p_i b_i=0$, $b_d=-\ell_v$, and $\delta_i=b_i-c_i b_d$, so $\max_i|b_i|\ge\max_i|\delta_i|/2$. This gives positive quadratic damping in every nonzero direction without assuming rational independence. Choose the near-band radius so $\lambda_v<h/2$.

In a block of $Q$ consecutive indices, the corresponding $(v c_1,\ldots,v c_{d-1})$ on the torus are pairwise more than $1/U$ apart: their differences have indices below $Q$. Packing cubes bounds the number with $R_v\le R$ by $O((1+R)^{d-1})$ even in a block with a point extremely close to zero. In particular any polynomial times a decaying Gaussian in $R_v$ has bounded sum per block. Pigeonholing those same torus coordinates gives $Q\le\lceil U\rceil^{d-1}$.

The Laplace transform of $A(t)=e^{-ht}M(t)$ is $1/((h+z)D(z))$: a word of weight $e^{-(h+z)c(w)}$ contributes that weight divided by $h+z$, and summing words gives the geometric series. Convolve with a smooth nonnegative probability density supported on $[-1/Q,1/Q]$; its transform $\Psi$ decays as $(1+|\Im z|/Q)^{-J}$ in every bounded real strip. Move the contour to a small fixed depth $-a$ in near bands including the central band, and to $-b$, $0<b<a<h/2$, in other bands. On the imaginary axis a zero requires all phase factors equal to one, so $c_d=1$ forces $\Im w=0$ in its band, then all reduced phases must vanish. Compactness away from that point bounds $|D|$ below in a shallow strip. In a small disk containing the point, the single simple root factors $D$ into $(w-w_v)$ times a uniformly nonvanishing factor. Choose $a$ first in that strip, the near radius small enough that $|w_v|<a/2$, then $b$ for the remaining compact phase set. Connect the depths at odd multiples of $\pi$, where the compact bound applies. With top and bottom cut at those boundaries and taken to infinity, the connectors and shifted vertical pieces contribute $O(e^{-bs}\log(2Q))$ at time $s$, by integrating the decaying transform divided by $|h+z|$. No pole at $-h$ is crossed. The residues are at zero and the simple near roots. At zero the residue is $1/(h\mu)$ for $A$.

For $s\in[\theta T,T+C]$, $0<\theta<1$ fixed, the residues with $v\ge Q$ sum in modulus to $O(1/Q)$ by the Gaussian packing bound applied to blocks $[jQ,(j+1)Q)$ with denominators $jQ$ and smoothing factors $(1+j)^{-2}$. Replacing $\Psi(\zeta_v)$ by one below $Q$ also costs $O(1/Q)$, using $|\Psi(\zeta_v)-1|\lesssim v/Q$. The resulting finite exponential sum has derivative $O(1)$ on this range: the extra $|\zeta_v|$ cancels the coefficient $1/v$ and packing still applies. For $\epsilon=1/Q$, monotonicity of **$M$**, not of $A$, gives

$$ e^{-2h\epsilon}(A*\psi_\epsilon)(s-\epsilon)\le A(s)\le e^{2h\epsilon}(A*\psi_\epsilon)(s+\epsilon). $$

Use the **same** $Q$ at both shifted times. The bounded derivative makes both bounds agree up to $O(1/Q)$, including a jumped endpoint. The exponential main term previously omitted, $e^{-hs}$, is also $O(1/Q)$ by the pigeonhole bound. This proves

$$ F(s)=K+2\Re\sum_{v\in\mathcal V} a_v e^{\zeta_v s}+O(1/Q),\quad \mathcal V=\{1\le v<Q:v\text{ is near}\},\quad a_v=\frac{g}{(h+\zeta_v)D'(\zeta_v)},\quad |a_v|\asymp1/v. $$

All terms, including the exact remainder $r$ in this identity, obey the same averaging recurrence $r(s)=\sum_i p_i r(s-c_i)$ for $s\ge0$. To estimate its $k$ centered differences, use $k$ independent blocks of $l=\lfloor s/(2k)\rfloor$ letters drawn with probabilities $p_i$. The average conditional first-letter indicator in block $j$ is its fraction $I_{i_j}/l$, even with the total block price fixed, because permuting the block leaves its price unchanged. Expanding the product of differences gives exactly the expectation of $r$ at the residual threshold times $\prod_j(I_{i_j}/l-p_{i_j})$. The residual threshold is at least $s/2$ and each centered factor has variance $p_{i_j}(1-p_{i_j})/l$. Cauchy–Schwarz gives $O(U^{-k}/Q)$. Simply taking differences of an unspecified $O(1/Q)$ error would not justify this gain. The same block argument works for any solution of the recurrence on the needed interval.

Thus the normalized centered signal $U^k L_{i_1}\cdots L_{i_k}F$ has mode amplitudes bounded by $W_v=v^{-1}R_v^k e^{-\lambda_vT}$ and error $O(1/Q)$ on the target window (use $F-K$ for $k=0$). The largest tuple amplitude for each mode is comparable to $W_v$. In the range $R_v\le A_*\sqrt{\log U}$, $T|\lambda_v-\Phi_v|=O((\log U)^{3/2}/U)$. Outside it the Gaussian tail and packing give $o(1/Q)$ for sufficiently large fixed $A_*$, since $Q\le\lceil U\rceil^{d-1}$. It follows that $H_k\asymp Q^{-1}+\sum_{\mathcal V}W_v$. This proves the upper window bound.

### Why one exceptionally close pole is not enough

For $z=h+\zeta$ with $\sum_j e^{-zc_j}=1$ define

$$ J_z(f;s)=\sum_j e^{-zc_j}\int_{s-c_j}^s e^{-zx} f(x)\,dx . $$

Its a.e. derivative on $N$ is $e^{-zs}(N(s)-\sum_jN(s-c_j))=0$. The history $N=1$ for negative times gives $J_z(N;0)=g/z$. Translating by a cost $c_i$ multiplies this identity by $e^{-zc_i}$ for $s\ge c_i$. Also $J_z[e^{h\cdot}]=0$ if $z\ne h$, since integrating gives a multiple of $\sum e^{-hc_i}-\sum e^{-zc_i}$. For a tuple $I=(i_1,\ldots,i_k)$ we obtain the exact late-window identity

$$ J_z(e^{h\cdot}L_{i_1}\cdots L_{i_k}F;s)=\frac{g}{z}\prod_{i\in I}(e^{-zc_i}-p_i), $$

valid for $s\ge\sum_{i\in I}c_i$, and for $k=0$ use $F-K$. At $z=h+\zeta_v$ the left side is bounded by $O(e^{\lambda_vT}D_k(T))$, also on a fixed later or earlier window. Taking the same maximal-response branch $k$ times proves $U^k D_k\gtrsim W_v$. For $k=0$ the same identity at $v=Q$ proves $D_0\gtrsim 1/Q$. For $k>0$ it proves the desired $Q^{-1}$ term only when $U\eta_Q$ stays away from zero.

For $U\eta_Q$ small, set $L=\lceil (U\eta_Q)^{-1}\rceil$, $\omega=2\pi Q-\ell_Q$. Use integers $n$ in the support of a smooth nonnegative function $\varphi(n/L)$ inside $(1/2,2)$, positive around 1. Incommensurability gives $\eta_Q>0$; all these phases $n\delta$ are $O(1/U)$ without wrapping. Write $\zeta_{nQ}=i n\omega+\rho(n\delta)$, where the analytic $\rho(y)$ vanishes to order two. Multiply the invariant at $z_{nQ}=h+\zeta_{nQ}$ by $\varphi(n/L)z_{nQ}/(nQ)$ and sum. On the right, for the branch maximizing $|b_i(Q)|$, the product is $(-i p_i n b_i(Q))^k(1+O_k(n\eta_Q))$. It has a common leading direction, so the sum has modulus $\gtrsim (L\eta_Q)^k/Q\asymp U^{-k}/Q$.

On the left, in each $j$-integral the kernel has terms $A_{j,x}(n/L)e^{-i n\omega(x+c_j)}$. The amplitude is

$$ A_{j,x}(y)=\varphi(y)\frac{h+iLy\omega+\rho(Ly\delta)}{LyQ}\,e^{-hc_j-(x+c_j)\rho(Ly\delta)}. $$

Its first two derivatives in $y$ are bounded independently of $L,Q,T$ on the window: $T(L\eta_Q)^2=O(1)$ and $\rho$ has a double zero. Two discrete summations by parts give the bound $O(L/(1+L\,\mathrm{dist}(\omega(x+c_j),2\pi\mathbb Z))^2)$: use the trivial $O(L)$ near zero and divide the sum of absolute second differences, $O(1/L)$, by $|1-e^{-i\omega(x+c_j)}|^2$ elsewhere. Its integral on any interval of length at most one is bounded by periodicity and $\omega\asymp Q$. The left side is therefore $O(D_k)$. This supplies the full $U^{-k}/Q$ even for returns arbitrarily closer than $1/U$. At an exactly rational price vector it is not an argument: $\eta_Q=0$ and the finite cluster cannot be chosen.

### Why cancellation cannot hide the entire retained sum

Call $v\in\mathcal V$ good if $\eta_j\ge \kappa\eta_v$ for every $1\le j<v$, with $\kappa>0$ fixed sufficiently small. In $[V,2V)$ let $v_0$ be its first good index. Every subsequent good point has distance at most $\eta_{v_0}/\kappa$ from zero; differences between indices in the block are less than $v_0$, so their torus distances are at least $\kappa\eta_{v_0}$. Packing gives a fixed bound on the good count per block. Every bad index admits a smaller $j$ with $\eta_j<\kappa\eta_v$, hence $j\in\mathcal V$ and $\lambda_j\le\lambda_v/2$. Since $R_j>1$ below $Q$, $W_v/W_j\lesssim R_v^k e^{-cR_v^2}$. Packing over the first block up to $Q$ shows the sum of bad weights is at most a constant times the largest single weight, which the invariant already detects.

If the good weight dominates, freeze the normalized sum on one window $s+x$, $-1\le x\le0$, by replacing $e^{\zeta_v x}$ with $e^{2\pi i v x}$. The error is $o(\sum W_v)+O(1/Q)$: below $A_*\sqrt{\log U}$ each change is $O(\eta_v)$ times its weight, and the tail was bounded above. Call these trigonometric coefficients $A_{I,v}$. Split the good indices into finitely many classes with successive ratios at least four, by assigning slots in dyadic blocks and separating block indices modulo three. One such class $\Lambda$ and one tuple $I$ carry $\sum_{v\in\Lambda}|A_{I,v}|\gtrsim\sum W_v$. With $\theta_v=A_{I,v}/|A_{I,v}|$ on the nonzero selected coefficients, the nonnegative polynomial

$$ P(x)=\prod_{v\in\Lambda}\big(1+\delta\Re(\theta_v e^{2\pi i v x})\big),\qquad 0<\delta<1, $$

has integral one. There is at most one signed representation of any frequency by the selected indices: the difference of two such representations has coefficients of modulus at most two, and twice the sum of indices below the largest is smaller than it. Hence the coefficient at each selected positive frequency is $\delta\theta_v/2$ and every other nonzero coefficient is $O(\delta^2)$ (at least two chosen factors). Integrating the frozen real signal against $P$ gives at least $\delta\sum_{\Lambda}|A_{I,v}|-O(\delta^2\sum W_v)$. Choose small fixed $\delta$, absorb the $o(\sum W_v)$ error, and use the first-return lower bound to absorb $O(1/Q)$. This detects the whole sum, rather than assuming aligned phases or replacing it by its maximum. Together these cases prove the lower window bound. All local constants above depend only on the positive compact price range and the fixed arity and order; the polynomial bound on $Q$, not uniform divergence of $Q$, is what the error bounds use.

### Why refitting does not remove the lower bound

In $[T-2,T-1]$ every $N(t)$ is at most $X$ and at least a fixed multiple of $X$. A fitted simplex vector there must satisfy $L_iF=(q_i-p_i)F+O(E(X)/X)$. The invariant at the real root $h$ kills $e^{h\cdot}L_i F$. In the resulting real window integral the weight of $F$ is positive and bounded below, so $|q_i-p_i|\lesssim E(X)/X$. The lower window law at $T-1$ now applies to $E(X)/X$. Conversely take $q=p$. It suffices to bound completed sizes at most $dX$ for interpolation. Below threshold $T/2$ their unnormalized error is exponentially small relative to $X/(UQ)$. Above it, keep the original cutoff and mode expansion: a mode's unnormalized modulus changes as $e^{(h-\lambda_v)s}$ and $h-\lambda_v>0$, so all thresholds up through $T+(\log d)/h$ are bounded by a constant multiple of the modulus at $T$. The remainder and bounded interpolation give the same upper bound.

## Five finite checks of the window functional

Choose a deliberately wrong reference $q_i=1/d$. Check $zJ_z[m_i-q_iN]/g=e^{-zc_i}-q_i$ by direct integration of counted steps and compare $h-\Re z$ to $\Phi_v$. Compute $h$ from the real equation, then solve the complex equation by Newton iteration from $h+2\pi i v-i\ell_v-\Phi_v$, independently of the counts. The following test choices include repeated prices, incommensurate prices with an exact dependence, and a return that binary64 prices erase. Here $a=1/\sqrt2$.

| Prices | Window end $T$ | Index $v$ | Exact tie key for count vector | Distinct levels through $T$ |
| --- | ---: | ---: | --- | ---: |
| $(a,1)$ | 60 | 41 | $(i,j)$ | 2619 |
| $(a,a,1)$ | 28 | 41 | $(i+j,k)$ | 589 |
| $(a,1-a,1)$ | 24 | 41 | $(i-j,j+k)$ | 1449 |
| $(a,1/\sqrt3,1)$ | 25 | least minimizer of $\eta_v$ on $1\le v\le2000$: 239 | $(i,j,k)$ | 7290 |
| $(1/2+\sqrt2\,10^{-24},1)$ | 40 | 2 | $(i,j)$ | 1641 |

Enumerate count vectors $b$ with $c\cdot b\le T$; sum their exact increments under the table's keys before sorting by the corresponding price. For $n=|b|>0$, add $g\binom{n}{b}$ to $N$ and $g\binom{n}{b}b_i/n$ to $m_i$. For the empty word add $g$ to $N$ only; the initial values are $N=1$ and $m_i=1$. The latter are used only after the root expands, since every integration interval in this table starts above zero. For each interval $[l,r]$ where $m_i-q_iN$ is constant, clip it to $[T-c_j,T]$ and add

$$ (m_i-q_iN)e^{-zc_j}(e^{-zl}-e^{-zr})/z $$

Sum over intervals and over $j$. No count is inferred from $z$; endpoints at jumps have measure zero. At 80 decimal digits all branch invariant residuals were below $3\cdot10^{-78}$ and all relative damping errors $|(h-\Re z)/\Phi_v-1|$ were below $2\cdot10^{-4}$. At exact half, $z=h+4\pi i$, the damping is zero, and $Q=2$ at large $U$ has $\eta_Q=0$; the nonlattice argument for the harmonic cluster does not apply. The perturbed price rounds to exact half in binary64, but the 80-digit calculation gives positive damping about $1.13\cdot10^{-46}$. The complex solver and subtraction $h-\Re z$ must retain that scale. These checks use exact combinatorial ties, not certified interval enclosures of the prices or roots, and cannot establish the large-horizon estimates.

## What other readings retain

### A rate criterion need not predict one horizon

Let $B$ be positive, nondecreasing and doubling, extended as a constant below one. Use $\eta_v>0$. The conditions $B(1/\eta_v)=O(v)$ and $B(U)=O(Q(U))$ are equivalent by testing $v=Q(U)$ in one direction and $U=1/\eta_v$ in the other. The same argument gives little-$o$: for fixed prices $Q(U)\to\infty$; indices with $1/\eta_v$ bounded contribute $o(v)$ automatically. The first-return term gives the necessary bound for $B(U)H_k$. For sufficiency use shells $2^j<R_v\le 2^{j+1}$. Each denominator is at least $Q(U/2^{j+1})$, and each shell has at most $O(2^{(j+1)(d-1)})$ terms below $Q$. Compare $B(U)$ to $B(U/2^{j+1})$ by doubling and sum the resulting geometric factors against $\exp(-c4^j)$. The estimates are summable also for little-$o$, by dominated convergence using the same large-$j$ bounds. Thus the two conditions are further equivalent to $D_k(T)=O(1/(U^kB(U)))$ and $E(X)/X=O(1/(UB(U)))$, and likewise for little-$o$. A bound across horizons is not a replacement for the finite sum at a chosen horizon.

### Interval counts and weighted orbit counts differ

Refine an ordered interval into lengths in proportions $p_i$, always splitting longest intervals, with whole tied levels completed. Leaf lengths are $e^{-hc(w)}$ so these are the same threshold trees. Use the empirical measure of the $N(t)$ left endpoints, with discrepancy measured on $[0,x)$. At each first-split boundary its signed unnormalized error is the partial sum of the $m_i-p_iN$. Subtract adjacent boundary errors to see that some boundary detects at least half the largest branch residual. For an arbitrary $x$, remove the preceding whole intervals and recurse only into the child containing $x$. The unnormalized error at each step is bounded by $d e^{hs}\max_i|L_i F(s)|$ at the remaining threshold $s$ (the cut through the active child can use the same bound). At a leaf the error is at most one. The price falls by at least $\min c_i$ per step. Above $T/2$, each unnormalized mode and the remainder decay geometrically along the descent, because $h-\lambda_v>h/2$. Below $T/2$, the trivial count bounds have geometrically bounded sum $O(e^{hT/2})$. Thus the normalized discrepancy has window supremum $\asymp H_1(U)/U$. This concerns completed levels and fixed finite arity, not arbitrarily interleaved ties or countably many pieces.

For a full shift whose roof is the price of the current letter, count each primitive cyclic word of price $C$ with weight $C$ once for every positive multiple of $C$ up to $t$. This is the weighted orbit reading, not the number of primitive orbits. Each power of a primitive word has the distinct rotations of the primitive word, so summing the price of their first letters contributes exactly $C$. Therefore $P(t)=\sum_i c_i M(t-c_i)$ and

$$ e^{-ht}P(t)-1/h=\frac{\mu}{g}(F(t)-K)+\frac1g\sum_i c_i L_i F(t)-\frac{e^{-ht}}g\sum_i c_i. $$

The split term is $o(H_0(U))$: in the truncated sum up to $A_*\sqrt{\log U}$ its ratio to the raw amplitudes is $O(\sqrt{\log U}/U)$ and the tail is $o(1/Q)$. Consequently this orbit reading has window error $\asymp H_0(U)$, like the raw count, without asserting an analogous bound for primitive orbits alone.

### Finite-support renewal and strict crossing

Use any fixed positive probabilities $\pi_i$ on the same finite prices. Let $V(t)=\sum_{n\ge0}\Pr(S_n\le t)$ for the sums of independent prices, with $V(t)=0$ for negative $t$. Put $\nu=\sum\pi_i c_i$, $\nu_2=\sum\pi_i c_i^2$, $D_\pi(z)=1-\sum\pi_i e^{-zc_i}$. The transform is $1/(zD_\pi(z))$, whose central double pole gives $t/\nu+\nu_2/(2\nu^2)$. Denote the remaining time-domain term by $Z(t)$. Repeat the contour and packing proof with $h=0$ in the prefactor and with $\pi_i$ in the definition of the phases. Unsmooth **$V$** by monotone comparison at $t\pm 1/Q$; the derivative of the affine main term is constant and the finite residue sum has bounded derivative. At a nonzero root $\zeta$ use $J_\zeta$ with weights $\pi_j e^{-\zeta c_j}$. The a.e. derivative on $V$ is $e^{-\zeta t}$ for $t\ge0$ by the inhomogeneous recurrence, so $J_\zeta(V;t)=(1-e^{-\zeta t})/\zeta$. The affine term has the same derivative and at zero integrates to $-1/\zeta$: $J_\zeta(1;0)=0$ and direct integration gives $J_\zeta(x\mapsto x;0)=-\nu/\zeta$. Hence $J_\zeta(Z;t)=1/\zeta$. The individual, first-return and trigonometric tests for $k=0$ now apply without modification to the amplitude order; there is no centered branch factor. The resulting window error is $\asymp H_0^\pi(U)$, formed using $\pi$ in $\Phi_v$. For related work on different renewal observables see [Boyer](https://arxiv.org/abs/1506.07625).

For the overshoot $S_{\tau(t)}-t$ at $\tau(t)=\min\{n:S_n>t\}$, the probability of $S_n+c_i$ being that crossing with overshoot at most $x$ uses $t-c_i<S_n\le t-(c_i-x)_+$. Thus its CDF on $[0,1]$ is $\sum_i\pi_i[V(t-(c_i-x)_+)-V(t-c_i)]$. The affine terms give the limiting CDF $\sum_i\pi_i\min(x,c_i)/\nu$; the Kolmogorov error is at most $2\sup_{[t-1,t]}|Z|$. Conversely $\mathbb E\tau=V(t)$, so Wald's identity gives a mean overshoot $\nu V(t)-t$ with error $\nu Z(t)$ from its limit $\nu_2/(2\nu)$. A mean difference of laws on $[0,1]$ is bounded by the Kolmogorov distance. Taking window suprema and using the translated windows for the upper bound gives $\asymp H_0^\pi(U)$ for the overshoot. No extension to general renewal laws or variable roof functions is used here.

## Rates for a vector of prices drawn once

Let $m=d-1$ and regard the first $m$ normalized prices as a point of $(0,1)^m$. Almost every such point is incommensurate. The simultaneous Khintchine and Hausdorff criteria in [Beresnevich, Ramírez and Velani](https://arxiv.org/abs/1601.01948) concern the inequalities $\eta_v<\psi(v)$ at infinitely many $v$. For a fixed $C>0$ take the generalized inverse threshold $\psi_C(v)=\sup\{y\le1/2:B(1/y)>Cv\}$. For nondecreasing doubling $B$, counting the integers $v$ below $B(u)/C$ and integrating $u^{-m-1}$ shows that $\sum_v\psi_C(v)^m$ converges exactly when $\int_2^\infty B(u)u^{-m-1}\,du$ converges. Endpoints can be dropped (a null set of vectors for each fixed $v$). Applying the zero/full criterion for countably many $C$ and using the rate criterion above gives $\limsup UB(U)E(X)/X=0$ in the convergent case and infinity in the divergent case. In particular $B(U)=U^m/(\log U)^\gamma$ crosses at $\gamma=1$, with divergence at equality. Constants in the deterministic window law can depend on the fixed vector in this argument.

For $0<a<m$, failure of $E(X)=O(X/(\log X)^{(1+a)/2})$ is failure of $O(v)$ for $\eta_v^{-a}$. Its Hausdorff dimension is $s=a(m+1)/(a+1)$, with infinite measure in dimension $s$. The upper bound uses $\psi(v)=v^{-1/a}$ and the convergent covering sum $\sum v^{m-s'}\psi(v)^{s'}$ for $s'>s$. The lower bound uses $\psi(v)=v^{-1/a}(\log v)^{-1/s}$: infinitely many hits fail the bound, and the Hausdorff sum at $s$ diverges as $\sum (v\log v)^{-1}$.

There is a different, finite-horizon question: draw the prices uniformly once on $[1/3,2/3]^m$ and ask for the distribution of $Y=u^{m+1}E(X)/X$, where $u=\sqrt{\log X}$. The constants of the proved window law are uniform here and $U/u$ stays between positive constants. Then $\Pr(Y>L)\asymp 1/L$ for $1\le L\le c u^m$ with a sufficiently small fixed $c$, and $\mathbb E E(X)\asymp X\log\log X/(\log X)^{d/2}$ as $X$ grows.

For the upper bound, write $Z_*(y)=y^m/Q(y)$. The union bound for $\eta_v\le1/y$ gives $\Pr(Z_*(y)>l)\lesssim1/l$, uniformly for $y\ge1$ (and the bound is trivial below one). Use the shell estimate above with the powers of two and Gaussian weights retained: $U^m H_1(U)\lesssim\sum_{j\ge0} w_j Z_*(U/2^{j+1})+Z_*(U)$, with $\sum\sqrt{w_j}<\infty$. Replace each argument by the smaller deterministic constant multiple of $u/2^{j+1}$ using monotonicity of $Q$, changing only the constant in front. If every summand is at most $L\sqrt{w_j}/\sum\sqrt{w_j}$, the sum is at most $L$; otherwise use the union bound. Also $Y\lesssim u^m$ by packing.

For the lower bound keep just $1/Q$. Use a deterministic radius $r\asymp1/u$ small enough that a hit implies $\eta_v\le1/U$, and allow denominators up to $V_*\asymp u^m/L$ with its constant small enough to force $Y>L$. For $m\ge2$, the mean number of hits is $\asymp V_*r^m$ once $V_*$ exceeds a fixed bound (take $c$ small). For $v<w$ the joint probability is at most

$$ C\big(r^{2m}+r^m(\gcd(v,w)/w)^m\big). $$

Indeed in one coordinate the centers $j/v,k/w$ of intervals differ by multiples of $\gcd(v,w)/(vw)$. In a full unit period there are at most $O(rw+\gcd(v,w))$ pairs close enough to overlap, each on length at most $2r/w$. Restricting to the cube changes the constant. Coordinates are independent; raise to the $m$th power. Group pairs by $w/\gcd(v,w)=b$ to bound $\sum_{v<w\le V_*}(\gcd(v,w)/w)^m\le \sum_{b\le V_*}\lfloor V_*/b\rfloor\, b^{1-m}=O(V_*)$. The second moment then gives hit probability $\gtrsim V_*r^m$. For $m=1$, instead take reduced fractions in an interior subinterval with denominators in $[V_*/2,V_*]$: there are $\gtrsim V_*^2$ such fractions, by excluding common divisors $j\ge2$ (fraction at most $\sum j^{-2}<1$ with boundary error $O(V_*\log V_*)$). Their separations are at least $1/V_*^2$; their intervals of radii $r/v$ are disjoint by choosing the constant in $V_*$ small, and have total length $\gtrsim V_*r$. This proves the lower tail. Integrating between fixed positive $L$ and $c u^m$ produces $\log u$, and the upper tail and hard bound give the matching mean order. It is a statement about one fixed-horizon distribution, not a sample-path estimate or a model for tariffs that move.
