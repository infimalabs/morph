# Integer scales and invariant measurements

[Mathematical handbook](../../morph.md)

<a id="arithmetic"></a>
## Which integer scales close under recursion?

### The five solutions

For integers $n\ge2$, $\ell\ge1$, the rules $z+1=z^n$ and $z-1=z^{-\ell}$ ask for common roots of $F_n=X^n-X-1$ and $G_\ell=X^{\ell+1}-X^\ell-1$.

| Exponents $(n,\ell)$ | All complex solutions | Motion under repeated multiplication |
| --- | --- | --- |
| $(2,1)$ | $\phi=(1+\sqrt5)/2$ and $-1/\phi$ | Growth on the positive real axis, or shrinking with alternating sign |
| $(3,4)$ | $\rho=1.3247179572\ldots$ and $\beta,\bar\beta=-0.6623589786\ldots\pm0.5622795121\ldots i$ | Growth on the positive real axis, or shrinking with opposite senses of rotation |

**Proof.** [Selmer](https://doi.org/10.7146/math.scand.a-10478) proves $F_n$ irreducible over $\mathbb Q$. A common complex root therefore forces $F_n\mid G_\ell$, so the positive root above one satisfies both rules. [Aarts, Fokkink and Kruijtzer](https://www.nieuwarchief.nl/serie5/pdf/naw5-2001-02-1-056.pdf) classify that root as $\phi$ or $\rho$; its powers are strictly increasing, fixing the exponents. Conversely $G_1=F_2$ and $G_4=F_3(X)(X^2-X+1)$. The plastic conjugates have modulus $\rho^{-1/2}$ by the product of the roots. The charge-$2$ cubic is $(X+1)F_2(X)$, but $-1$ fails the first rule.

<a id="which-one-selects-the-pair"></a>
### The sum rule alone works in every degree

At every integer $n\ge2$, the positive root $r_n>1$ of $r_n^n=r_n+1$ gives

$$
1=r_n^{-(n-1)}+r_n^{-n}.
$$

These are the shares $r_n/(1+r_n)$ and $1/(1+r_n)$. Degrees 4 and 5 give conserved subdivisions but fail subtraction closure. [de Spinadel and Redondo Buitrago](https://www.heldermann.de/JGG/JGG13/JGG132/jgg13014.htm) call this broader sequence the Plastic Numbers Family.

Golden and plastic power sums give the integer Lucas and Perrin sequences. For prime $p$, Frobenius gives $L_p\equiv1$ and $P_p\equiv0\pmod p$. The conjugate pair contributes $2|\beta|^k\cos(k\arg\beta)$ to $P_k$ beside $\rho^k$. **Perrin alone can pass a composite:** `cargo run --locked --offline --release --example station_primes -- 271441` reports zero at $521^2$. [Grantham](https://arxiv.org/abs/1903.06825)

[Five stations over finite fields](../phase/station-primes.md) compares root counts, quadratic-form predictions, and the distinct composites that each integer trace mistakes for a prime.

### Can finer marks add a third scale?

**No finite subdivision adds a scale.** Suppose $x>1$ and $x+1=x^n$, $x-1=x^{-\ell}$ with exponents of common denominator $q$. Since $n>1$, $X^{qn}-(X+1)^q$ is monic with constant term $-1$; $x$ is an algebraic unit. At every conjugate $z$, taking absolute values in the equations raised to $q$ gives

$$
|z+1|=|z|^n,\qquad |z-1|=|z|^{-\ell}.
$$

Some $|z|<1$ since $x>1$. There $|z+1|<|z|$, so $\Re z<0$ and $|z-1|>1$, forcing $\ell>0$.

Adding the squared distances shows that $t=|z|^2$ satisfies

$$
t^n+t^{-\ell}-2t-2=0.
$$

Strict convexity allows only the two radii already found. At radius $x$, equality in $|z+1|\le x+1$ fixes $z=x$. At the smaller radius, $|z+1|$ fixes the real part, leaving one negative conjugate or one nonreal pair. The products of $|z\pm1|$ are both one by the distance formulas and the unit norm.

- One other conjugate: $z=-1/x$, so $(x+1)(1-1/x)=1$, giving $x^2=x+1$.
- A pair $z,\bar z$: $|z|^2=1/x$ and $|z\pm1|^2=1/(x\pm1)$. Adding gives $1/(x+1)+1/(x-1)=2/x+2$, hence $x^3=x+1$.

The table gives both converses. With **arbitrary real exponents**, every $1<x<2$ works instead: take $n=\log(x+1)/\log x$ and $\ell=-\log(x-1)/\log x$.

### How many ways can two powers make one?

For $i\le j$ with $r^{-i}+r^{-j}=1$, the bound $2r^{-i}\ge1$ leaves $i=1$ for golden and $i=1,2$ for plastic. The remainder fixes $j$, giving

$$
1=\phi^{-1}+\phi^{-2},\qquad
1=\rho^{-2}+\rho^{-3}=\rho^{-1}+\rho^{-5}.
$$

The plastic partitions regroup the same three labeled masses $A=\rho^{-3}, B=\rho^{-4}, C=\rho^{-5}$: $A+B=\rho^{-1}$ and $B+C=\rho^{-2}$. The root odds change from $\rho^4$ to $\rho$ without changing any final mass. Measuring only the leaves cannot recover the pairing.

**Signed units.** In either field [every unit is $\pm r^a$](#the-logarithmic-step-as-a-field-invariant). If $1-u$ is a unit, its absolute norm is one. For $u=\pm r^a$ in degree $d$, the reverse triangle inequality bounds it below by $(1-r^{-|a|})(r^{|a|/(d-1)}-1)^{d-1}$ (use all conjugates, including the real embedding). The bound increases and exceeds one at $|a|=3$ for golden and $|a|=6$ for plastic. `cargo run --locked --offline --release --example identities` checks the remaining powers exactly: six golden units, twelve plastic. The maps $u\mapsto1-u,1/u$ partition them into six-member orbits from $\phi^2=\phi+1$, $\rho^3=\rho+1$, and $\rho^5=\rho^4+1$.

Every pair in $\{0,1,\phi,\phi^2\}$ or $\{0,1,\rho,\rho^2,\rho^3\}$ differs by a unit. The Vandermonde determinant is a unit, so these sets interpolate degrees below four and five without denominators. Over $\mathbb Z$ only two points qualify. [Lu, Theorem 1.4](https://arxiv.org/abs/2612.01250) classifies sets of more than three outside finitely many fields of unit rank at most two.

**Writing is not inversion.** The two plastic partitions write one as $0.011_\rho$ or $0.10001_\rho$; greedy chooses the latter. Interior values in $(0,1/(\rho-1))$ have a continuum of unrestricted binary writings in base $\rho$; unity in base $\phi$ has countably infinitely many. Tribonacci gives $0.111_t=1$ but $t<t+1<t^2$. A deterministic encoder need not preserve a supplied string on round trip. [Erdős, Joó and Komornik, §3 and Theorem 3](https://numdam.org/item/10.24033/bsmf.2151.pdf) · [Parry](https://doi.org/10.1007/BF02020954) · [Rauzy](https://www.numdam.org/item/10.24033/bsmf.1957.pdf)

[Akiyama and Scheicher, Lemmas 3.7–3.8](https://math.tsukuba.ac.jp/~akiyama/papers/TwinDragon5.pdf) use both plastic carries to find a five-tile junction at $-1$. The map $z\mapsto(\rho')^5(z+1)-1$ contracts and rotates about it by an irrational multiple of $\pi$, keeping each tile inside itself. This is not an [inverse-cubic branch point](../phase/README.md#which-singularity).

#### Can a unit distinguish positions by interfering with its own readings?

On a unit interval use the larger shares $p=\rho^{-2}<g=\phi^{-1}<w=\rho^{-1}$ as cuts. For each cut $t$ take $s_t(x)=[x\ge t]-[1-x\ge t]$. Reflection is $x\mapsto1-x$, not a reciprocal. Keep the three readings $S=(s_p,s_g,s_w)$ or only their disagreements $C=(s_g-s_p,s_w-s_g)$.

| Position | Three oriented readings $S$ | Disagreement $C$ |
|---:|:---:|:---:|
| 1/8 | −1, −1, −1 | 0, 0 |
| 1/3 | −1, −1, 0 | 0, 1 |
| 5/12 | −1, 0, 0 | 1, 0 |
| 1/2 | 0, 0, 0 | 0, 0 |
| 7/12 | 1, 0, 0 | −1, 0 |
| 2/3 | 1, 1, 0 | 0, −1 |
| 7/8 | 1, 1, 1 | 0, 0 |

The cuts $1-w,1-g,1-p,p,g,w$ give exactly these patterns, with equality assigned to one adjacent band. The sum of absolute differences is a metric on signatures, not positions. $S$ separates the two ends by six reading changes; $C$ merges them with the midpoint. All cuts lie on one line: $(ae)\wedge(be)=0$, so neither extra axes nor a differentiable direction follows from the three threshold readings.

**Check any row with integers.** Write $x=n/d$ with $0\le n\le d$ and $d>0$. The forward tests for $p,g,w$, respectively, are
$$
n^3\ge d(d-n)^2,\qquad n^2+nd\ge d^2,\qquad n^3+dn^2\ge d^3.
$$
These are the comparisons with the three cuts after clearing denominators. Repeat with $d-n$ in place of $n$ and subtract the resulting bits. Scaling numerator and denominator together (for example, by 120) multiplies both sides of each comparison by the same positive factor. The readings cannot tell which unit was used.

Ordinary cuts at $4/7,3/5,3/4$ give the same seven listed rows, not the same boundaries. At $x=61/100$ the forward bits are $(1,0,0)$ for morphic cuts and $(1,1,0)$ for ordinary cuts; all reflected bits are zero. So $C$ gives $(-1,0)$ versus $(0,-1)$. The identities set the cuts without fitting them, but do not decide which should trigger action.

#### What stays fixed while a branch actually grows?

A packet in bin $k\ge0$ may split into $k+a,k+b$; a merge consumes both children. With only the short plastic rule $(2,3)$, the target $\{1,5\}$ takes three edits:

$$
\{0\}\ \longrightarrow\ \{2,3\}\ \longrightarrow\ \{3,4,5\}\ \longrightarrow\ \{1,5\}.
$$

The first split is forced, every edit changes the packet count by one, and the only next move without a third packet undoes the split. The long rule $(1,5)$ needs one edit and two live packets. Either route leaves bystanders outside its edited bins untouched.

For $H(z)=\sum_k n_kz^k$, each edit changes $H$ by $\pm z^k(1-z^a-z^b)$. Every shift occurs on a singleton, so the span of changes is the polynomial ideal generated by the rules. Over $\mathbb Q$ or $\mathbb R$ let $g$ be their gcd: the coefficients of $H\bmod g$ form a complete set of independent additive invariants.

| Allowed splits (unordered offsets) | Independent additive readings |
|---|---:|
| Ordinary halves `(1,1)` on the base-two grid | 1 |
| Golden `(1,2)` | 2 |
| Ordinary cubic `(1,3)` on its own grid | 3 |
| Plastic short `(2,3)` | 3 |
| Plastic long `(1,5)` alone | 5 |
| Plastic short **and** long | 3 |

Since $1-z-z^5=(1-z^2-z^3)(1-z+z^2)$, adding the long rule leaves all three short-rule invariants. One reads mass by evaluating at $1/\rho$; this does not imply three physical measurements. A long-only reader also retains the two coefficients modulo $1-z+z^2$; the short split changes them from $(1,0)$ to $(-2,1)$.

Undo edits in reverse order. Trying to undo the first edit from $\{1,5\}$ asks for absent bins 2 and 3. Even the full intermediate histogram $\{3,4,5\}$ cannot tell whether the last split came from $\{2,3\}$ or $\{1,5\}$. [Streaming address translation](../recursive/ring/refinements.md#measured-delay-in-an-exact-streaming-transfer) instead keeps the point fixed while the reader receives asymmetric prefixes.

#### Can the caller reach every state with the same readings?

With unbounded storage and one rule $0<a\le b$, take finite unlabeled histograms and $K$ above their support. Split every packet below $K$ in increasing order. Both results lie in $K,\ldots,K+b-1$. If their checksums agree, their difference is $z^K D(z)$ divisible by $g=1-z^a-z^b$, with $\deg D<b$; since $g(0)=1$, this forces $D=0$. Join by reversing the second expansion. The argument also covers the combined plastic menu: the short rule is available and its checksum is unchanged. It does not apply to arbitrary menus or recover history.

Storage changes reachability under a cap. The common expansion at $K=7$ uses nine packets on $\{0\}\leftrightarrow\{1,5\}$; the best short path uses three and the shortcut uses two. Minimum peak is symmetric; spare slots above the current state are not. The shortcut needs one free slot when growing and none when shrinking.

#### What does a live reader see during a split?

Start the subscriber at counts $(1,2,3)$ in bins 2, 3 and 4. Read after each public tick of the known $\{0\}\to\{1,5\}$ change and its inverse. Give every arm three deadlines each way.

| Implementation | First tick showing destination | Reads off baseline (of 3) | Public commits / changed-bin writes | Private scratch histogram |
|---|---:|---:|---:|---|
| Long split or inverse | 1 | 0 | 1 / 3 | None |
| Short steps published individually | 3 | 2 | 3 / 9 | None |
| Short steps on a private copy | 3 | 0 | 1 / 3 | 6 cells: 6 copy writes + 9 edits |
| Ordinary atomic net change | 1 | 0 | 1 / 3 | None |

Visible short steps read $(2,3,3)$, then $(1,3,4)$, then the baseline; shrinking visits the states in reverse. The common checksum and tick-3 endpoint cannot distinguish any arm. The long rule wins if edits must be splits or merges; an admitted atomic bin transaction ties. Private staging protects the subscriber but delays the endpoint. Scratch counts cells, not allocator cost or concurrent behavior.

### The logarithmic step as a field invariant

A unit in a ring of algebraic integers is an element whose inverse is also an algebraic integer. In each of the fields $\mathbb Q(\phi)$ and $\mathbb Q(\rho)$, every unit has the form $\pm r^n$ for its corresponding $r$ and an integer $n$. In the chosen real embedding the positive units therefore give the log lattice $(\ln r)\mathbb Z$. Its fundamental spacing, the **regulator**, is $\ln\phi=0.481211825\ldots$ or $\ln\rho=0.281199574\ldots$. The same two numbers are attained as information capacities in nats per tick for the duration channels in the [clock construction](../recursive/renewal.md). The tick is fixed by that construction; changing its physical duration changes the rate per second.

The analytic class number formula gives another measured difference. The golden field has two real embeddings. The plastic field has one real embedding and one conjugate pair of complex embeddings. Each complex pair contributes a factor $2\pi$. Both fields have class number one and exactly two roots of unity. Using their respective discriminants $5$ and $-23$, the residues of their **Dedekind zeta functions** at $s=1$ are

$$
\operatorname*{Res}_{s=1}\zeta_{\mathbb Q(\phi)}(s)=\frac{2\ln\phi}{\sqrt{5}},
\qquad
\operatorname*{Res}_{s=1}\zeta_{\mathbb Q(\rho)}(s)=\frac{2\pi\ln\rho}{\sqrt{23}}.
$$

The angular factor here is fixed by the field signature. The two field records give the regulators, residues and commands for reproducing them. [Golden field data](https://www.lmfdb.org/NumberField/2.2.5.1) · [Plastic field data](https://www.lmfdb.org/NumberField/3.1.23.1)

### Combining the two scales

Eliminating $y$ from $y^2-y-1=0$ and $X^3-Xy^2-y^3=0$ gives $X^6-3X^4-4X^3+X^2+X-1$ for $\phi\rho$. A common positive integer power would lie in the intersection of fields of degrees 2 and 3, hence in $\mathbb Q$; its golden conjugate has modulus below one, contradicting rationality. Thus the clocks never exactly realign; allowing inverse steps makes their log increments generate a dense subgroup.

The four shares $\phi^{-i}\rho^{-j}$, $i=1,2$, $j=2,3$, sum to one by multiplying the two split identities. Ratios recover both bases, ruling out one integer-step log grid.

To observe the effect on a spectrum, choose a unit interval and retain copies at the ends with length ratios $a=\phi^{-2}$ and $b=\rho^{-3}$. Repeat inside each retained copy. This choice leaves a first gap of length $g=1-a-b\approx0.187874280$. Summing the powers of all gap lengths gives a geometric zeta function $Z(s)=g^s/(1-a^s-b^s)$. The mixed string is nonlattice because $\log a/\log b$ is irrational. Its rightmost pole $D\approx0.768749995$ solves $a^D+b^D=1$. On that vertical line, equality in the triangle inequality forces both phases to equal one, which is possible only at $\Im s=0$. The mixed construction thus has a single leading pole even though each constituent integer-step scale can generate a repeating vertical row. [Lapidus and van Frankenhuijsen, *Fractality, Self-Similarity and Complex Dimensions*, Theorems 4.1–4.2](https://arxiv.org/pdf/math/0401156)

### What the two measurements remember

A golden exterior split and a plastic volume split give a word of depth $n$ with $k$ smaller-child choices exterior $φ^{-(n+k)}$ and volume $ρ^{-(2n+k)}$. The two measurements together recover both $n$ and $k$, but not the order of the choices. [Derivation](../recursive/spectral.md#what-the-two-measurements-remember)

### A limit computed without angles

Leaf, surface and volume weighting give binomial laws with $p=1/2,\phi^{-2},\rho^{-3}$. If $H_n$ is the peak probability and $\sigma_n$ the standard deviation, then $1/(\sigma_n H_n)^2\to 2\pi$ for **all** fixed $0<p<1$: not a test for either scale. [Derivation](../recursive/spectral.md#a-limit-computed-without-angles) · [Radial normalization](../identities/ball.md#π-enters-once-per-turned-plane-and-cancels-from-shares-of-one-flat-ball)

### The maxima and the boundary in the path counts

The surface and volume modes have different limiting frequencies, about $0.382$ and $0.430$. Neither is the equal-prior likelihood cutoff, about $0.406$. [Decision derivation](../cameras/prior-art.md#the-maxima-and-the-boundary-in-the-path-counts)

The split alone fixes neither a distance nor a shape. On an address tree, [the choice of diameter determines the dimension](../recursive/spectral.md#what-determines-a-dimension). In a solid ball, [creating new surface has a lower bound](../recursive/README.md#the-cost-of-making-new-surface) whatever shapes the pieces take.
