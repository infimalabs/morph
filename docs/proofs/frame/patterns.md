# Diffraction and counts on refined words

## Which Fourier probes distinguish golden and plastic point sets?

Run `cargo run --locked --offline --release --features experimental --example frame_rulers -- --diffraction`. This is a point-set calculation, not a measurement of physical diffraction. The replay sums unit-weight left endpoints of the Fibonacci word (`L→LS`, `S→L`, lengths $\phi,1$) and the plastic word (`a→b→c→ab`, lengths $1,\rho,\rho^2$). It uses prefixes of 10,000, 25,000 and 50,000 tiles. Each row gives the physical span $L$ of the prefix and the magnitude of $A_N(k)=N^{-1}\sum_{x}e^{-2\pi ikx}$; frequency is in cycles per shortest tile. Count normalization makes $A_N(0)=1$ and removes the differing vertex densities from the comparison.

- **Golden:** the Fibonacci interval window has width $\phi$. Its normalized magnitude is $|\sin(\pi\phi k^*)/(\pi\phi k^*)|$, with $k^*$ the field conjugate. The replay compares $1,\phi^2,1/\sqrt5,\phi/\sqrt5$ with this prediction to $10^{-3}$ at each aperture. At $k=\phi$, $\phi k^*=-1$ gives an exact extinction even though $\phi$ is in the module.
- **Plastic:** compare the direct vertex sums at $\mu\rho^3,\mu\rho^5$, with $\mu=1/[\rho(3\rho^2-1)]$, against the three window transforms in [Baake–Grimm, equations (3) and (5)](https://arxiv.org/html/1904.08285). In internal coordinates $x^*=(\Re\sigma x,\Im\sigma x)$ use $y=(2\Re\sigma k,-2\Im\sigma k)$, so $kx+y\cdot x^*=\operatorname{Tr}(kx)$; the replay checks the trace against the three basis elements. Each recursion contracts $y$ by the transpose of multiplication by $\sigma\rho$, weights the translated $c\to b$ term by $e^{2\pi i y_1}$, and divides by $\rho$. Starting with the normalized window areas at the cutoff, the calculation compares depths 96 and 128 to $10^{-5}$ and compares the nonzero predicted magnitudes to the vertex sums to $5\cdot10^{-3}$ at all apertures and $10^{-3}$ at the largest. Pure point diffraction is a theorem for these regular model sets, not a conclusion from finite rows.
- **Shared and mismatched probes:** the modules are the trace duals of $\mathbb Z[\phi]$ and $\mathbb Z[\rho]$. Their fields intersect in $\mathbb Q$ by the relatively prime degrees. A rational trace-dual element is integral in either field: use $\operatorname{Tr}(\phi)=1$ for golden, and $\operatorname{Tr}(1)=3$ and $\operatorname{Tr}(\rho^2)=2$ for plastic. Thus the shared module is exactly $\mathbb Z$ at unit shortest length. A change of length scale rescales the modules inversely. Only the tested integers $1$ and $2$ are checked as bright on both chains. The nonshared golden probes and the fixed off-module probes $1/2,617/500$ have smaller reads at the largest than at the smallest aperture (and less than $10^{-2}$ at the largest).

Successive apertures need not give decreasing magnitudes; this check compares only the endpoints.

The near miss $1+10^{-8}$ is off the golden module but lies within $1/L$ of the bright $k=1$ at every tested aperture. The complex difference is bounded by $2\pi|\delta|L$ since $|e^{-2\pi i\delta x}-1|\le 2\pi|\delta|x$ for $x\in[0,L)$. A nearby finite peak does not establish exact module membership, and finite-aperture leakage is not evidence for a continuous component of the infinite diffraction.

**A finite rejection is not identification.** Suppose each complex read has absolute error at most $\epsilon=0.01$ in the Euclidean norm on $(\Re A,\Im A)$. For a declared finite list keep only candidates whose predicted amplitude lies within $\epsilon$ of the reading at every aperture. Disks whose centers are separated by more than $2\epsilon$ cannot explain the same reading. The same rule on the real line applies to intensity $I=|A|^2$, but its error budget is in intensity units, not amplitude units.

For the unchanged Fibonacci left endpoints take $N=512,1024$ and candidates $1,\phi,\phi+2^{-20}$. At each aperture the normalized amplitude at $1$ is more than $2\epsilon$ from both others. The midpoint of the latter two predictions is compatible with both, while excluding $1$. This is a real membership ambiguity: $\phi$ is in the module (its limiting peak is extinct); the noninteger rational offset cannot be in the module since its rational part is $\mathbb Z$. More generally, at any finite family of apertures the open interval $|\delta|<\epsilon/(2\pi\max L)$ gives a continuum of candidates within error of $A_N(\phi)$, including frequencies outside the countable module. Normalized amplitudes have modulus at most one, so $|\Delta I|\le2|\Delta A|$; the replay also checks the corresponding intensity midpoint with a separate error of $0.01$. Run `cargo test --locked --offline --features experimental --example frame_rulers finite_aperture_rejects` to compare the streamed predictions against an independent direct sum of the marked word.

## What survives reversing a supergolden or supersilver specimen?

The same [replay](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/diffraction/super_rulers.rs) includes the two words \(a\to b,\ b\to c,\ c\to c^p a\) at lengths \((1,w,w^2)\), where \(w^3=pw^2+1\) and \(p=1\) (supergolden) or \(2\) (supersilver). A complete labeled block with known ends recovers each parent \(c\) by grouping every \(a\) with its preceding \(p\) copies of \(c\); remaining \(c,b\) recover \(b,a\). This divides the grouped boundaries by \(w\) exactly in the power basis. A clip that loses the final \(a\) can make a fragment of \(c^p a\) look like \(p\) singleton images. Neither reflection nor contraction recovers the grouping.

For the unchanged marked coordinates and real weights, \(x\mapsto L-x\) gives \(A_{\rm ref}(k)=e^{-2\pi ikL}\overline{A(k)}\); \(x\mapsto x/w\) gives \(A_{\rm con}(k)=A(k/w)\) at the same count normalization. Remarking the left endpoints of reflected tiles need not reflect the original marks. Even full intensity can lose more than orientation: the replay checks the identical pair-separation multiset of \(\{0,1,4,10,12,17\}\) and \(\{0,1,8,11,13,17\}\), which are neither translates nor reflections.

**Infinite-system baseline.** The greedy expansion of 1 is \(p01\): the successive remainders are \(w^{-2},w^{-1},0\). The polynomial \(P_w(X)=X^3+aX^2-1\), with \(a=-p\), has no rational root and its two nonreal conjugates have modulus \(w^{-1/2}\). This is the Pisot beta substitution covered by [Barge's pure-discrete theorem](https://arxiv.org/abs/1505.04408); the diffraction–dynamics correspondence gives pure-point diffraction for this unit-weight endpoint comb. The theorem concerns the infinite tiling, not a finite aperture.

**Which frequencies are eligible?** Use [Solomyak's return-vector criterion, Theorem 3.13](https://arxiv.org/abs/math/0512602). The cube fixes a two-sided tiling at \(c|c\): the cube images of \(c\) begin and end with \(c\), and \(cc\) is legal (in the fourth image of \(c\) for \(p=1\), in its first for \(p=2\)). The substitution is primitive with finite local complexity. It has no period: the local grouping would divide a period by \(w\) repeatedly, below the shortest tile. The adjacent \(c\) tiles give return vector \(w^2\), and its first two inflated images give \(w^3,w^4\). Thus the criterion for inflation \(w^3\), \(\operatorname{dist}(k w^{3n}v,\mathbb Z)\to0\) for every same-type return \(v\), requires \(\operatorname{dist}(k w^n,\mathbb Z)\to0\) along all three residue classes.

Eventual nearest integers \(a_n\) satisfy \(a_{n+3}-pa_{n+2}-a_n=0\) because the integer residual tends to zero. Extend them backwards integrally. The nondegenerate trace pairing matches their first three values to \(\operatorname{Tr}(\ell w^n)\) for \(\ell\) in the trace dual of \(\mathbb Z\lbrack w\rbrack\); the recurrence extends equality to all \(n\). The two contracting conjugates then force \(k=\ell\) in the real embedding. Conversely all return distances lie in \(\mathbb Z\lbrack w\rbrack\), and a trace-dual \(k\) passes the criterion by the same contracting-conjugate estimate. The trace dual is \(\mathbb Z\lbrack w\rbrack/P_w'(w)\), meaning the set of elements \(a/P_w'(w)\) with \(a\in\mathbb Z\lbrack w\rbrack\): the identities \(\operatorname{Tr}(w^j/P_w'(w))=0,0,1\) for \(j=0,1,2\) from interpolation, and the integral recurrence for later \(j\), give a unimodular trace matrix for the two power bases.

The rational part of either dual is \(\mathbb Z\), since \(3k\) and \(pk\) must be integral. The three cubic fields have distinct squarefree discriminants \(-31,-59,-23\), so intersect pairwise in \(\mathbb Q\); the golden quadratic intersects each cubic in \(\mathbb Q\) by degree. Hence all pairwise module intersections are exactly \(\mathbb Z\) in the stated common units. This does not imply that every eligible frequency is bright. The 10,000- and 50,000-point rows compare \(1/P_w'(w)\) for each new ruler against the other, the shared \(1,2\), fixed off-module \(1/2,617/500\), and the nonshared golden \(\phi^2\) and plastic \(\mu\rho^3\) probes. The separate \(1+10^{-8}\) near miss passes the same \(2\pi|\delta|L\) bound and stays within \(1/L\) of \(1\). None of these finite comparisons proves exact eligibility, monotone off-module decay, or a claim about a physical detector.

## Can three hits identify a rhythm?

**Yes with no missing Fourier modes. No in general, first at twelve
ticks.** The listener knows the period $n$ and forward direction, not
the starting tick. For a binary loop $x$ count over all origins, with
lags modulo $n$ and repeats allowed:

$$C_y(a,b)=\sum_t y_t x_{t+a}x_{t+b}.$$

Set $y=x$ for triples. The diagonal counts pairs. For example, repeat
the two six-point sets above every 36 ticks. Pairs still agree, but
only the first ever hits at offsets $0,1,4$ together.

Write $X_k=\sum_t x_t e^{-2\pi ikt/n}$ and similarly for $Y$. Changing
variables in each lag gives
$$\widehat C_y(k,l)=X_k X_l Y_{-k-l}.$$
The entry $(0,0)$ of the **counts** gives $\sum y_t$. If positive,
frequencies $(k,-k)$ therefore give every $|X_k|^2$. For two words with
the same triples and no zeros, the ratios $r_k=X'_k/X_k$ have modulus
one. The product identity forces $r_{k+l}=r_k r_l$ since
$r_{-j}=\overline{r_j}$. Hence $r_k=r_1^k$ with $r_1^n=1$: just a
translation, not a free reversal.

**What the listener misses.** Put one hit in each opposite pair on
$n=2m$ ticks. Only zero and odd frequencies can survive: the second
half complements the first. No three odd frequencies sum to zero,
so triples give nothing beyond pairs. Equivalently, expand
$x=(1+s)/2$; every product of an odd number of signs cancels against
the origin half a turn later.

Take `100111011000` and its reversal. All triples agree, but after
`11011` the next tick is silent in the first and a hit in the second.
Each has only one origin with hits at $0,1,3$. Counting hits at
$0,1,3,5$ separates them, zero against one.

**Keep an adjacent pair fixed.** Set $y_t=x_t x_{t+1}$ instead. The
same two moving taps now suffice for *every* opposite-pair word of
power-of-two length $n\ge4$. No separate pair table is needed.

* All odd $X_k$ are nonzero: folding the halves at an odd frequency
  evaluates a polynomial of degree below $m$ with coefficients $\pm1$
  at a primitive $n$th root. Its minimal polynomial is $z^m+1$:
  translating by one leaves just the leading term modulo two and
  constant term two. Any monic integral factorization would thus have
  both constants even, impossible.
* $Y_0$ is odd. Over the first $m$ edges there are an odd number of
  changes since the endpoints disagree. Each unchanged edge contributes
  one adjacent hit between the two halves, each change none. Thus
  $Y_{-2}\ne0$: a polynomial vanishing at a primitive $m$th root
  would be divisible by $z^{m/2}+1$ and have even coefficient sum.
  The same argument at every smaller power of two shows that **odd
  hit count** on a power-of-two loop always gives full support, so
  ordinary triples suffice there.
* Divide frequency $(k,2-k)$ by $(1,1)$ for odd $k$. This cancels the
  adjacent-pair factor, leaving $X_k\overline{X_{k-2}}/X_1^2$.
  With magnitudes known, each phase follows from the previous one
  and the phase of $X_1$. Closing the $m$ steps fixes the latter's
  $2m$th power. Indeed two solutions obey $r_k/r_{k-2}=r_1^2$, hence
  $r_k=r_1^k$ and $r_1^n=1$. All choices shift the same loop.

The [replay](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/diffraction/super_rulers.rs)
counts coincidences on one representative per rotation class through
length twelve. At powers of two through sixteen it checks triples for
odd hit counts and the adjacent gate for opposite pairs.

`cargo test --locked --offline --features experimental --example frame_rulers rhythm`

## When do turning shadows determine the missing dot?

**One reflection removes a binary ambiguity at the same price and rank.** On $6\times8$ cells read all line sums (including empty lines), not identities. Directions $(1,0),(0,1),(1,1),(1,2),(2,3)$ miss a binary change; replacing $(1,1)$ by $(1,-1)$ separates every binary pair. Both menus have rank 47.

Encode cells as coefficients on $Z^{(x,y)}=X^xY^y$. For distinct unoriented primitive directions $v=(a,b)$ put

$$P=\prod_v(1-Z^v),\qquad (A,B)=\sum_{(a,b)}(|a|,|b|).$$

A view substitutes $Z^{(x,y)}\mapsto t^{ay-bx}$. Completing $v$ to a unimodular basis makes this setting one Laurent variable to 1, with kernel generated by $1-Z^v$. Nonparallel factors remain nonzero, so successive division gives exactly the multiples of $P$ as invisible differences.

Shift minimum exponents to zero. Extrema add in products (extreme coefficients multiply), so fitting translates form a kernel basis of size $(W-A)_+(H-B)_+$ on $W\times H$ cells, $s_+=\max(s,0)$. A cell or line sum is determined for all integer inputs iff it vanishes on this basis.

**Fibonacci views.** From the two axes add the last two directions repeatedly. For $k\ge2$ views $(A,B)=(F_k,F_{k+1}-1)$, $F_0=0,F_1=1$. Coefficients stay in $\{0,\pm1\}$, so splitting each translate by sign proves the same test for binary pictures.

To prove the coefficient bound, use induction from the two axes. Call
the last three directions $u,v,w=u+v$ and the product before them $R$.
Measure a monomial by $x+y$. All directions before $v$ sum to $w-(0,1)$,
so two terms of the product before $w$ separated by $w$ must omit $v$
in the lower term and include it in the upper. With $Q=(1-Z^u)R$, the
coefficient after subtraction at such an overlap is
$$-Q_{s+u}-Q_s=R_{s-u}-R_{s+u},$$
where subscripts select a coefficient and $s$ is the lower position.
At most one term on the right survives: the span of $R$ is
$|v|_1-1<2|u|_1$. Away from overlaps the induction bound already holds.

For a new direction the kernel product becomes $\prod_i(1-t^{c_i})$ with nonzero label steps $c_i$. Applying $(t\,d/dt)^j$ at one gives the $j$th line-label moment. Thus moments below $k$ agree, with first change $(-1)^k k!\prod_i c_i$ at order $k$ on a translate.

**Reflection.** The sole fitting switch now has coefficient $-2$ at $(2,3)$ before shifting (last step alone or both axes plus $(1,2)$). No nonzero integral multiple fits a binary difference. Each view still costs $WH-(W-|a|)_+(H-|b|)_+$ lines by counting cells without a predecessor. Ending the original fan at $(1,3)$ instead of $(2,3)$ costs less but leaves two differences. The [replay](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/diffraction.rs) checks lines, next turn $(3,5)$ and ranks: a nonzero minor modulo two gives a lower bound matching the translate upper bound.

### Can one run bit on an old line replace a new view?

**Yes from view six, in the smallest ambiguous box** $(A+1)\times(B+1)$. Only one translate fits, so tied binary pictures exchange its signs, sharing arbitrary dots at zeros. A [nonogram clue](https://en.wikipedia.org/wiki/Nonogram) lists filled run lengths in order from the first cell on a line.

Through five views even all clues can tie. With no common dots, expanding at most 32 subsets gives no like nonzero signs one measured step apart. Every clue lists isolated ones. From view three a shared dot at $(2,0)$ can break this tie: bottom clues `1 1` versus `2`.

At six, $y-x=1$ starts `− 0 − + +` from $(0,1)$ by expansion. Later directions raise $y-x$ by at least three; only $(1,0)$ lowers it, by one. So the prefix persists. **Is the first run a singleton?** With the zero empty the negative run is one and the positive at least two; filled they are three and one. One extra row breaks the guarantee: shift up once on empty background and the line sees the old diagonal, with only $(0,0),(4,4)$ switching and both clues `1`.

If turning is free, even through five views take parity of the line sum at the next direction's least switch label. Exactly one subset attains it (all negative steps). Neither bit follows from the old sums.

```sh
cargo test --locked --offline --features experimental --example frame_rulers turning_shadows
```

### How many shifted switches can one mask settle?

**For $m\ge1$ vertical placements of the five-view switch on $6\times(7+m)$, fixed masks with $p$ one-bit and $r$ two-bit counters suffice iff $p+3r\ge m$.** Thus pay $\lceil2m/3\rceil$ bits instead of $m$ direct cell bits. As in a [resolving set](https://en.wikipedia.org/wiki/Metric_dimension_%28graph_theory%29), compare picture $D$ to mask $M$ by Hamming distance. Knowing both sizes, send low bits of $|M\cap D|=(|M|+|D|-\operatorname{dist}(M,D))/2$. Divide before wrapping.

Every invisible difference is $P\sum_{j=0}^{m-1}q_jY^j$ with integer $q$ extended by zero. The six columns of $P$ are
$$1-Y,\quad Y^3-1,\quad Y-Y^3,\quad Y^4-Y^6,\quad Y^7-Y^4,\quad Y^6-Y^7.$$
Thus binary realizability is exactly $|q_i-q_{i-g}|\le1$ for gaps $g=1,2,3$ (split signs). Every subset of shifts works as a difference, not necessarily on one background: adjacent singletons differ by two somewhere. All prefixes do coexist: each cell's opposite contributions arrive in fixed order; start filled iff the first is negative.

**Construction.** Mask consecutive blocks of rows $0,\ldots,m-1$ in column $x=1$, one per parity or up to three per two-bit count. In the first differing block the cells change by $q_{i-3}-q_i=-q_i$. By the gap test these changes have magnitude at most one and never opposite signs. The block sum survives wrapping, separating the pictures.

**Lower bound.** For shift $j$ let $v_j$ be its counter changes modulo two or four. No nonempty subset sums to zero, or its binary pair ties. Hence $\prod_j(1+X^{v_j})$ over the binary field with exponents wrapping like the counters has constant coefficient one. Substitute $X_i=1+u_i$: each factor has zero constant term and $u_i^2=0$ or $u_i^4=0$ by squaring. The product starts at degree at least $m$, but above $p+3r$ everything vanishes. Direct cell bits are parity masks.

With six views and one extra row the two-cell mask still works: the unchanged first two columns bound both coefficients and exclude opposite signs. Expanding both adjacent shifts shows they can add, so three prefixes forbid one bit. `turning_shadows` checks actual lines, empty and full backgrounds and the five-view single-counter failure at four shifts.

## Which count survives a local refinement?

A local edit can preserve **weight** without preserving **letter counts**. If the children of each tile have the same total scaled length as their parent, replacing any available tile preserves the sum over the frontier. This holds after any finite sequence of independent edits, in any legal order. For example, give Fibonacci `a,b` lengths $\phi,1$ and divide child lengths by $\phi$ at each depth. Editing only the leftmost `a→ab` leaves `a` followed by $k$ copies of `b` after $k$ edits. Its length budget is unchanged, but its unweighted counts drift linearly from the frequencies of the Fibonacci word. Reversing inflation requires identifying the parent groups; reciprocal weights alone do not specify a new forward word.

For an **ordered** word fix its start and write $f$ for its limiting letter frequencies (right Perron vector of the incidence matrix $M$, normalized to sum to one). The [prefix replay](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/prefix_counts.rs) reports
$$D(N)=\max_{0\le n\le N}\max_i |\#_i(w\lbrack 0:n\rbrack)-nf_i|.$$
The denominator of a share is $n$ **letters**, not physical span or substitution depth; the error itself is in letters. Run `cargo run --locked --offline --features experimental --example frame_rulers -- --prefix-counts` for $N=10^2,10^3,10^4,10^5,10^6$.

| Word | Ordered images (alphabetical parent order) | Start | $D(10^6)$, rounded | All-length running maximum |
|---|---|---|---:|---|
| Golden | `ab, a` | `a` | 0.618 | bounded |
| Plastic | `b, c, ab` | `a` under $\sigma^3$ | 1.437 | bounded |
| Supergolden | `b, c, ca` | `c` | 1.037 | bounded |
| Supersilver | `b, c, cca` | `c` | 1.261 | bounded |
| Quartic | `b, c, d, da` | `d` | 1.934 | bounded |
| Quintic | `b, c, d, e, ea` | `e` | 3.985 | $\Theta(\log N)$ |
| Sextic | `b, c, d, e, f, fa` | `f` | 10.551 | $\Theta(N^\gamma)$, $\gamma\approx0.129$ |

Each inflated block stores its length, counts, and the minimum and maximum of each prefix error. When appending a child, translate its extrema by the counts **minus expected counts** of everything preceding it. Only the one child crossing the requested horizon needs to be opened. Direct enumeration checks this composition on short words. The limiting $f$ is a convex combination of the length-normalized columns of every $M^j$ (apply $M^j$ to $f$). Integer column bounds give each frequency to within $2/10^{15}$; thus the reported maximum is uncertain by at most $2N/10^{15}$ letters. The replay rounds both endpoints once and reports an interval if they disagree. For example, the quintic value is about 3.984790: **3.98**, not 3.99, to two decimal places. The table describes finite peaks, not sharp suprema. In the golden word the number of `b` letters in a prefix is $\lfloor(n+1)/\phi^2\rfloor$ (the Fibonacci mechanical word); its error is $\phi^{-2}-\{(n+1)/\phi^2\}$. Density of the fractional parts gives supremum $1-\phi^{-2}=1/\phi$, never attained.

**Why the three growth classes differ.** Put $P=I-f\mathbf1^T$. Descending through ordered children expresses any prefix count as $\sum_j M^j p_j$, where $p_j$ is the count of a proper prefix of one image (or the final letter). These digits belong to a fixed finite set. All seven substitutions are primitive, so block lengths at depth $j$ are comparable to $\lambda^j$ for their Perron root $\lambda$; only $O(\log N)$ levels are needed. $P$ removes the growing Perron component. On each remaining simple eigenmode $\theta$, the terms are bounded by a constant times $|\theta|^j$.

- **Contraction.** The golden conjugate is $-1/\phi$. For the three cubics the other roots are a conjugate pair of modulus $1/\sqrt\lambda$ (one real root, product of roots 1). For $x^4-x^3-1$ the two real roots satisfy $\lambda>4/3$ and $r<-3/4$ by substitution and monotonicity; the pair has squared modulus $1/(\lambda|r|)<1$. These geometric bounds sum to a constant, independently of $N$. Subtract two prefixes to bound any contiguous block by twice that constant.
- **A neutral mode can cancel or accumulate.** `a→aba, b→bab` fixes the alternating word. Its incidence eigenvalues are 3 and 1, yet each count differs from $n/2$ by at most $1/2$. In contrast, $x^5-x^4-1=(x^2-x+1)(x^3-x-1)$ has a sixth-root phase $\zeta$. Inside $\sigma^{6m}(e)$, descend to the **second** child of `e→ea`, pass down `a→b→c→d→e`, then choose the **first** child of `e→ea`. This six-edge cycle skips one `e` on its first edge and nothing else. Repeat $m$ times and stop just before the selected letter. For a left eigenrow $\ell M=\zeta\ell$, $\ell f=0$ and $\ell(e)\ne0$ by the letter chain. The skipped pieces therefore contribute exactly $m\zeta^5\ell(e)$: no rotation between cycles. This gives a logarithmic lower bound on the running maximum; bounded contributions per level give the upper bound. The witness lengths grow by a bounded factor between cycles. A neutral eigenvalue alone proves neither behavior.
- **Expansion.** For $p(x)=x^6-x^5-1$ the largest non-Perron pair has modulus $s\approx1.032825>1$. For reproducible isolation, radius $0.001$ disks about $1.2852,-0.8813,0.6714\pm0.7849i,-0.3733\pm0.8296i$ each contain one root: at each center $c$, $|p(c)|<0.00034$, $|p'(c)|>5$, and the sum of Taylor terms of order two and higher on the disk is less than $0.0001$ by the binomial formula. The linear term dominates on the circle. A full $\sigma^j(f)$ is a prefix, where `f` here denotes the last **letter**. Its projection on a left eigenrow for the expanding pair has magnitude $s^j|\ell(\texttt{f})|$, nonzero by the letter chain. Hence some count error reaches a constant times $s^j$ by length $O(\lambda^j)$. Neighboring such lengths have bounded ratio. Conversely the prefix sum is $O(\sum_{j\le\log_\lambda N+O(1)}s^j)$. Together these give $\gamma=\log s/\log\lambda$ for the running maximum, not a power fitted to five observations.
