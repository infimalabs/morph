# One share for a whole horizon

**The plan can survive a change that defeats its formula.** Give the two answers prices $1/2$ and $1$. Through 21 candidates a single proportion predicts an optimal first cut to within half a position at every size. Raise the cheaper price by any $0<\epsilon<1/10$. Even refitting the proportion after the change cannot do that: the best error is $19/37$. Yet one table of cuts, indexed only by the number of candidates left, minimizes **both** worst cost and uniform mean before and after the change.

Keep the surviving ordered interval and use its size to look up the next cut. Resolve ties in favor of the possible price rise when preparing the table. This costs storage and preparation; it avoids rebuilding or buying a quote inside the stated range. Outside it, check the order of costs again. On the unchanged tariff a simple proportion suffices. The aim is to keep the next decision available, not to beat a rule tuned to fixed conditions. No percentage saving follows from a cut error.

Use this checkout calculation when **each answer identifies a contiguous group**. To resume a scan over individual acceptances, rejections and gaps instead, see the [Rust decision guide](../../rust.md). A gap does not eliminate an entire group.

[Integer capacity and the six rounding ratios](cost-cut.md) fix the proportion in advance. Here the caller can choose it anew for each upper size $X$, but **not** for each size below $X$. The results below concern counts, not elapsed time.

## Which sizes force the cut?

A deterministic query partitions ordered candidates into $d\ge2$ nonempty contiguous groups. All such partitions are available; every query uses all $d$ answers with fixed positive additive prices $c_i$, scaled so $\max c_i=1$. Write $g=d-1$. A full tree has $n=1\pmod g$ leaves. A single candidate requires no query. At each legal $d\le n\le X$, let $k_i(n)$ be the child sizes. Measure

$$ E(X)=\min_{q,k}\max_{n,i}|k_i(n)-nq_i|,\qquad q_i\ge0,\quad\sum_i q_i=1. $$

Take the minimum separately over policies minimizing worst cost, uniform mean, or both at every size. All three have the rates below, not necessarily the same finite errors. The mean here weights **leaves** equally, not answers.

Count words (prefixes of answer sequences) of cost at most $t$, including the empty word, by $M(t)$, zero for $t<0$. Put

$$ N(t)=1+gM(t),\qquad m_i(t)=N(t-c_i),\qquad N(t)=\sum_i m_i(t)\quad(t\ge0). $$

The last identity follows by stripping the first letter of each nonempty word. This is a **cumulative** version of [counting at a clock tick](renewal.md). The negative-time value of $N$ is **one**. The threshold prices an expansion, not a leaf: in binary integer ticks $N(t)=C(t+b)$ for $t\ge0$ with dear price $b$ in [the budget convention](cost-cut.md#which-cut-minimizes-both-bills).

* A tree meets worst budget $t+1$ exactly when every expanded prefix costs at most $t$: each has a child costing one more. Expanding all affordable prefixes is legal since ancestors cost strictly less. Each expansion adds $g$ leaves. At $N(t)$ leaves the whole set is forced, hence so is each $m_i(t)$.
* Expanding at cost $s$ adds $gs+\sum_i c_i$ to total leaf cost. Thus the cheapest $(n-1)/g$ prefixes, with arbitrary choices among the last ties, give **all** uniform-mean optima. They are ancestor closed and attain the minimum worst cost too. This extends the [binary cheapest-leaf argument](cost-cut.md#which-cut-minimizes-both-bills). A worst optimum alone can skip cheaper prefixes between full sizes.

**Between full sizes.** After the root, suppose the next tied level adds $b_i$ expansions in child $i$, $B=\sum_i b_i$. To take $H$ of them, sort the events $j/b_i$ for $1\le j\le b_i$ by value then child index; take the first $H$. At the last value $\alpha$ the counts $r_i$ differ from $\alpha b_i$ by at most one, so $|H-\alpha B|\le d$ and $|r_i-Hb_i/B|\le d+1$. For $H=0$ take none. This stays within $g(d+1)$ positions of the straight line joining the forced cuts. Recurse by child size: at the old endpoint the earlier full subtree is compulsory, and above it only ties at the next level can be added. Induction therefore realizes these counts with one joint policy. For example at prices $(1,1,2)$ in ticks, the cost-two words split as $(2,2,1)$ by first letter. From $(3,3,1)$ the first three events give $(7,5,1)$, not three independent rounded counts.

For a **lower** bound on any policy use just the full rows $N(t)\le X$. For an **upper** bound use their discrepancy at the chosen $q$, include the line clipped at $X$ and add the interpolation allowance. The next full size is at most $d$ times the previous one (expand at most all its leaves), so for rate bounds we can instead include that next row. The clipped line need not itself be compulsory.

**Binary improvement.** Write $q$ for the cheap share. Between consecutive full pairs $(A,u),(B,v)$ of size and cheap count the exact mean-optimal interval is

$$ \max(u,n-B+v)\ \le k\le\ \min(v,n-A+u). $$

These are precisely the bounds on both children. At $n=2$ use $k=1$. The straight line lies inside; round $qn$ to nearest and clamp to the interval. Inside it the error is at most $1/2$; outside, projection can do no worse than the line. So take the **maximum** of half and the full or clipped endpoint errors, not their sum.

**Limits.** With prices $(1,1,100)$ an optional third answer could be avoided for three candidates at worst cost two instead of 100. With four binary candidates at unit prices a prior of $0.9$ on the first favors isolating it over halving (mean at most $1.2$ instead of two). At five candidates deterministic worst depth is three; uniformly choosing which of four depth-two leaves to expand gives each ordered target probability at most $1/2$ of depth three. Maximum target-wise expected depth is then at most $2.5$, not deterministic worst cost.

## Why does the first conflict occur at 21?

A word with $i$ cheap and $j$ dear letters costs $s/2+i\epsilon$, where $s=i+2j$. Through $s=5$, even the last word of each layer precedes the next for $0<\epsilon<1/10$. Visit $i=s\bmod 2,s\bmod 2+2,\ldots,s$. Starting with counters $(1,1)$, add $\binom{i+j}{i}$ to size and, for $i>0$, $\binom{i+j-1}{i-1}$ to the cheap count (words starting cheap). The empty word creates the first actual row. At zero perturbation record only the ends of layers.

| $s$ | Positive perturbation: forced $(n,k)$ | $37k-22n$ | At zero: $21k-13n$ at layer end |
|---|---|---|---|
| 0 | (2,1) | −7 | −5 |
| 1 | (3,2) | 8 | 3 |
| 2 | (4,2), (5,3) | −14, 1 | −2 |
| 3 | (7,4), (8,5) | −6, 9 | 1 |
| 4 | (9,5), (12,7), (13,8) | −13, −5, 10 | −1 |
| 5 | (16,9), (20,12), (21,13) | −19, 4, 19 | 0 |

At zero use $13/21$. After the rise $19/32$ still fits through 20 (round the tie at 16 down). But 16 requires $q\le19/32$ while 21 requires $q\ge25/42$. Balancing $16q-9=13-21q$ gives $22/37$; moving either way worsens one forced error. The table and projection prove $E(21)=19/37$ for all three objectives. Independently, at prices $(6,11)$ the recurrence at expansion thresholds 28 and 30 gives $9+7$ and $13+8$.

The perturbed policy works at zero because merging adjacent levels into a tie preserves every cheapest-prefix choice made in that order. This works at **each remaining size**, not just at the root. The host still has to know the direction and range of possible changes. These are comparisons between fixed tariffs, not optimality against an adversary repricing each probe.

The [no-feature client comparison](../../rust.md#one-share-for-many-cuts) uses exact cut intervals at `50:100` and `51:100`. It checks a shared cut table at every size and certifies the failed half-position fit separately with an origin-anchored line. It does not fit or extrapolate a policy beyond the supplied rows.

## How large can the same effect get?

Take $X=2^{64}-1$. For $0<\epsilon<1/400$ the same ordering works through $s=199$ since $199\epsilon<1/2$. Stop at the first overshoot. There are 2,139 completed rows, against 91 at zero. Two compulsory rows are

$$ (n,k)=(12200160415121876738,7540113804746346429),\qquad
(m,l)=(15508605915909400764,9404934821893594140). $$

At $q=(k+l)/(n+m)$ their opposite residuals give the exact optimum

$$ E(X)=\frac{km-ln}{n+m}=\frac{1097470019025891606006415733431078218}{13854383165515638751}. $$

The lower bound is the same two-line argument as at 21. For the upper bound the [integer replay](../../../tests/research_witnesses/search_horizon.rs) checks every completed row and the real interpolation at $X$. For share $p/q$ in the code it bounds $qk-pn$ in numerator units, enclosing the last scaled fractional position by its floor and ceiling. At zero the first displayed row gives share $k/n$ with error at most half. Again the perturbed size policy survives coalescence. The large number measures **displacement of optimal cuts** from one line, not a penalty paid by that policy.

```sh
cargo test --locked --offline --test research_witnesses search_horizon::
```

The replay generates a second graph by popping distinct reachable costs in increasing order from zero, inserting both successors and looking up each delayed $N$ at its preceding threshold. It compares the entire graphs including the overshoot at $1:2$, $403:802$ and $(5\cdot10^{23}+1):10^{24}$. Through 256 it also checks these prices and $6:11$ against **every** first cut, starting at $W(1)=S(1)=0$ and minimizing separately

$$ \max(a+W(k),b+W(n-k)),\qquad ak+b(n-k)+S(k)+S(n-k). $$

It compares the full set of total-cost minimizers with the interval and checks both bills of the projected policy. No enumeration of all machine-word sizes or approximation of the real prices is needed.

## What if the prices have a common tick?

For reduced binary integer prices $a<b$ outside the [six bounded ratios](cost-cut.md), let $\lambda>\rho$ be the largest two distinct reciprocal root moduli of $D(z)=1-z^a-z^b$. Then $\rho>1$ and

$$ E(X)=\Theta\left(X^{\log\rho/\log\lambda}\right). $$

For example use $1-z^3-z^4$ at $3:4$ and $1-z^5-z^6$ at $5:6$. This concerns even the best **refitted** line, not just rounding the limiting share. The six ratios have bounded error by the existing rounding result (including clamping).

Indeed the cumulative word series gives

$$ \sum_{t\ge0}N(t)z^t=\frac{1+D(z)}{(1-z)D(z)}. $$

The pole at one cancels. A repeated root would have $z^a=b/(b-a)$ and $z^b=-a/(b-a)$, impossible at $|z|>1$. All roots contribute with nonzero coefficients. The smallest modulus occurs only at the positive root $x=1/\lambda$ by triangle equality and coprimality. The [triangle argument](cost-cut.md) gives another root strictly inside the unit circle when $a+b>6$.

For $t\ge b$, partial fractions therefore give

$$ N(t-a)-qN(t)=\sum_{D(w)=0} A_w(w^a-q)w^{-t},\qquad A_w\ne0. $$

Taking $q=x^a$ kills the leading term. Since $N(t)\asymp\lambda^t$, interpolation gives the upper bound. Conversely take $b$ consecutive integer thresholds starting at $T=\lfloor\log_\lambda X\rfloor-C$ for a sufficiently large fixed $C$, all within the horizon. The matrix of powers $w^{-j}$ for $0\le j<b$ has a fixed Vandermonde inverse, so every $|A_w(w^a-q)w^{-T}|$ is bounded by a constant times the maximum error there, even if capacities repeat. Either $q$ is separated from $x^a$ by at least $(\rho^{-a}-x^a)/2$, or it is that far from every $w^a$ with $|w|=1/\rho$. This proves the lower bound without selecting a favorable phase or assuming a fixed $q$.

## What if no common tick exists?

Return to $\max c_i=c_d=1$, renumbering prices for notation. Suppose the rational rank $r=\dim_{\mathbb Q}\operatorname{span}_{\mathbb Q}\{c_i\}$ is at least two. Write $\|x\|$ for distance to an integer and $\eta_v=\max_i\|vc_i\|$ for positive **integer** $v$. For every $\tau>0$, put $\beta=(1+1/\tau)/2$. Then

$$ E(X)=O\left(\frac{X}{(\log X)^\beta}\right)
\quad\Longleftrightarrow\quad \inf_{v\ge1} v^\tau\eta_v>0. $$

Always $E(X)=o(X/\sqrt{\log X})$ and $E(X)=\Omega(X/(\log X)^{r/2})$. Constants may depend on the fixed prices and exponent. Finite binary floating-point prices are rational; these asymptotics do not describe an indefinitely continued computation on rounded inputs.

Set $\sum_i e^{-hc_i}=1$, $p_i=e^{-hc_i}$, $\mu=\sum_i p_i c_i$ and $F(t)=e^{-ht}N(t)$. The full tree has leaf costs in $(t,t+1]$ for $t\ge0$. Its leaf probabilities under independent letters of law $p$ sum to one, giving $e^{ht}\le N(t)\le e^{h(t+1)}$. This auxiliary law is **not** the target prior. The discounted word count $A(t)=e^{-ht}M(t)$ convolves the renewal measure of steps $c_i$ of probabilities $p_i$ with $e^{-ht}\mathbf1_{t\ge0}$. The forcing is directly Riemann integrable, the mean step is $\mu$, and the steps are nonarithmetic. Thus $A\to1/(h\mu)$ and $F\to g/(h\mu)$ by the key renewal theorem. See [Janson, Appendix A and the binary Khodak count in §9](https://arxiv.org/abs/0912.2174). We derive the split bounds below; the count limit alone does not give the claimed power.

### Why refitting cannot hide a near return

Take a root $z$ of $\sum_j e^{-zc_j}=1$. For a locally bounded read $f$ define

$$ J_z(f,s)=\sum_j e^{-zc_j}\int_{s-c_j}^{s} e^{-zx}f(x)\,dx. $$

The derivative for $f=N$ is $e^{-zs}(N(s)-\sum_jN(s-c_j))=0$ almost everywhere for $s\ge0$. The integral is locally absolutely continuous; at zero the negative-time history gives $\sum_j(1-e^{-zc_j})/z=g/z$. Translating the window, with $m_i(x)=N(x-c_i)$ extended to all $x$, yields

$$ J_z(m_i-q_i N,s)=g(e^{-zc_i}-q_i)/z,\qquad s\ge c_i. $$

For small $\eta_v$ write $\delta_i=2\pi(vc_i-\operatorname{round}(vc_i))$, $\ell=\sum_i p_i\delta_i/\mu$, $b_i=\delta_i-c_i\ell$. There is a root

$$ z=h+2\pi i v-i\ell-\frac{\sum_j p_j b_j^2}{2\mu}+O(\eta_v^3). $$

Indeed substitute $z=h+2\pi i v-i\ell+w$. The equation $\sum_j p_j e^{-ib_j-c_jw}=1$ has derivative $-\mu$ in $w$ at the origin. The linear phase vanishes by centering; Taylor expansion of the implicit solution gives the displayed quadratic loss. Compare [Lapidus and van Frankenhuysen on self-similar flow roots](https://arxiv.org/abs/math/0111067); their prime orbit count is not this cut discrepancy.

Since $\delta_d=0$, $b_d=-\ell$ and $\max|b_i|\gtrsim\eta_v$. Some $e^{-zc_i}$ therefore has imaginary part of magnitude $\gtrsim\eta_v$. **No real refit** can remove it. Take $s=\eta_v^{-2}$ and $X=\lfloor e^{h(s+1)}\rfloor$. Every point of the window reads a compulsory row in range. Hence for the minimizing share

$$ \eta_v/v\lesssim |J_z(m_i-q_iN,s)|\lesssim e^{-s\Re z}E(X)\lesssim E(X)/X. $$

The proposed power bound implies $\eta_v/v\lesssim\eta_v^{2\beta}$, or $v^\tau\eta_v\gtrsim1$. Away from small returns this is automatic. One window suffices; no sum over other roots is needed.

### How accurate is the count?

Now assume $\eta_v\ge c v^{-\tau}$ with $c>0$. We show $A(t)=1/(h\mu)+O(1/Q)$ for large $t$, $Q=\lceil t^{1/(2\tau)}\rceil$. Take a nonnegative smooth kernel $K$ of mass one supported on $[-1,1]$, rescale to $QK(Qx)$, and smooth

$$ A(t)-\mathbf1_{t\ge0}/(h\mu). $$

On $z=\sigma+iy$, $\sigma=1/t$, its smoothed bilateral Laplace transform is

$$ \widehat K(z/Q)\left[\frac1{(h+z)D(z)}-\frac1{h\mu z}\right],\quad
 D(z)=1-\sum_i p_i e^{-c_i z},\quad \widehat K(w)=\int K(x)e^{-wx}\,dx. $$

This follows by summing words by length; subtraction removes the pole at zero. Invert at $t$ or $t\pm1/Q$. Integrate by parts $J$ times in $y$ on the **whole line** before splitting into bands, gaining $O(t^{-J})$. Choose $2J>d-1$ and $2\tau J>1$. Kernel derivatives decay faster than any power uniformly on this strip, so there are no boundary terms. On $|y|\le\pi$ the subtracted expression and its derivatives are uniformly bounded: at $\sigma=0$ a zero requires every phase to be zero modulo $2\pi$, hence $y=0$ there.

For $y=2\pi v+u$, $|u|\le\pi$, $v\ne0$, use $\eta_{-v}=\eta_v$. Uniformly for $0<\sigma\le1$,

$$ |D(z)|\gtrsim \sigma+\eta_v^2+|\mu u+\sum_i p_i\delta_i|. $$

Indeed near alignment the real part controls $\sigma+\sum_i p_i(\delta_i+c_i u)^2$, hence also $\eta_v^2$ because the last angle is $u$. The imaginary part gives the weighted linear term up to errors bounded by the real part. Elsewhere compactness applies: zero requires $u=0$ and every $\delta_i=0$ at $\sigma=0$. All derivatives of $D$ are bounded. Thus the absolute $J$th derivative of the transform is at most a constant times

$$ \frac{(1+|v|/Q)^{-L}}{|v|}\left(\sigma+\eta_v^2+|\mu u+\sum_i p_i\delta_i|\right)^{-J-1} $$

for any fixed $L>1$. Integrating in $u$ and including $t^{-J}$ leaves a band bound

$$ \lesssim \frac{(1+|v|/Q)^{-L}}{|v|}(1+Q^{2\tau}\eta_v^2)^{-J}. $$

* For $V\le v<2V$ through $Q$, the points $v(c_1,\ldots,c_{d-1})$ modulo one have mutual separation and distance from zero $\gtrsim V^{-\tau}$. A ball of radius $2^j V^{-\tau}$ holds $O(2^{j(d-1)})$ points by disjoint small boxes. Summing in doubling shells, the last factor sums to $O((V/Q)^{2\tau J})$. Dividing by $V$ and summing dyadic $V$ gives $O(1/Q)$.
* Beyond $Q$ take consecutive blocks of length $Q$. Separation $\gtrsim Q^{-\tau}$ remains, but a point can be arbitrarily close to zero. Allow $O(1)$ points in the innermost ball; the same shell sum gives $O(1)$ per block before the prefactor. The prefactors sum to $O(1/Q)$. Negative bands give the same estimate.

Finally the smoothed $A$ at $t-1/Q$ is at most $e^{2h/Q}A(t)$ and at $t+1/Q$ at least $e^{-2h/Q}A(t)$ by monotonicity of **$M$**, not of $A$. These two bounds with the same kernel scale prove the count estimate even at a jump.

### Why a branch gains another half power

Write $G_i(t)=e^{-ht}(m_i(t)-p_i N(t))=p_i(F(t-c_i)-F(t))$. Draw $l=\lfloor t/2\rfloor$ independent letters with law $p$, with total cost $S_l$ and $I_i$ occurrences of $i$. Iterating the recurrence costs at most $l$, so $F(t)=\mathbb E F(t-S_l)$. Restricting the first letter to $i$ gives $p_iF(t-c_i)$ before centering. By exchangeability conditional on letter counts,

$$ G_i(t)=\mathbb E\left[(I_i/l-p_i)\left(F(t-S_l)-g/(h\mu)\right)\right]. $$

The first factor has mean zero and variance $p_i(1-p_i)/l$; the second is uniformly $O(1/Q)$ since $t-S_l\ge t/2$. Cauchy–Schwarz gives $O(t^{-1/2}/Q)$, not just the count rate. With only the renewal limit it gives $o(t^{-1/2})$. Undo discounting and interpolate with the **same** $q=p$ throughout: $t=h^{-1}\log N(t)+O(1)$, and $n/(\log n)^\beta$ is eventually increasing. This proves sufficiency and the unconditional little-oh bound.

### What does rational rank force?

Write $c=B^\top\gamma$ for an integer $r\times d$ matrix of rank $r$ and rationally independent entries of $\gamma$ (clear denominators in a rational basis). Choose nonzero $w$ in the row space of $B$ perpendicular to $p$. It is not parallel to $c$ since $c\cdot p>0$. Choose $u$ with $c\cdot u=0$, $w\cdot u=1$.

Set $L=h^{-1}\log X-1$, $T=L/\mu$. The two letter-count vectors $k=\lfloor Tp\pm\sqrt T u\rfloor$ have costs in $[L-\sum c_i,L]$. Both levels and their immediate predecessors are within the horizon. At a level every tied vector $k'$ has the same $Bk'$, hence $w\cdot k'=\pm\sqrt T+O(1)$ and $|k'|_1\asymp T$. Choose the sign opposite $w\cdot q$ (either at zero). Then $w\cdot(k'/|k'|_1-q)$ has constant sign and magnitude $\gtrsim T^{-1/2}$ **across the entire tie**.

A type $k'$ contributes $g$ times its multinomial multiplicity times $(k'/|k'|_1-q)$ to the jump of $m-qN$, by counting first letters. There are $\gtrsim T^{(d-r)/2}$ central types at the chosen level: add integer combinations of $d-r$ independent integer kernel vectors with coefficients of size at most $\sqrt T$. Entries stay positive and within $O(\sqrt T)$ of $Tp$. Each multiplicity is $\asymp X T^{-(d-1)/2}$: Stirling gives multinomial probability of order $T^{-(d-1)/2}$ in this central range (the log-likelihood loss is quadratic and bounded), and each word has probability $e^{-hc\cdot k'}\asymp1/X$. Other types cannot cancel the projection. Hence at least one endpoint of this jump costs $\gtrsim X T^{-r/2}$ in positions, even after refitting.

**Sharp examples.** For prime $P$ take $c=(1,P^{-1/d},\ldots,P^{-(d-1)/d})$ up to permutation. The integer map $A x=(Px_2,\ldots,Px_d,x_1)$ has $Ac=P^{1-1/d}c$. Its characteristic polynomial $z^d-P^{d-1}$ is irreducible: the positive root generates $P^{1/d}$ by division into $P$, of degree $d$ by Eisenstein. Thus any nonzero integer vector $l$ has independent columns $l,Al,\ldots,A^{d-1}l$ (no smaller polynomial can annihilate it). Round $vc$ to $l$. Subtracting the corresponding multiples of the first column from all others bounds the absolute integer determinant between one and $O(v\eta_v^{d-1})$. Apply the equivalence with $\tau=1/(d-1)$. For any smaller rank $r\ge2$ use the $r$-letter construction and duplicate prices to reach $d$; neither the rank nor $\eta_v$ changes. This attains the rank floor, not a universal upper bound at that rank.
