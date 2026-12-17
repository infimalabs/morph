# What a curved cut can tell you about radius

A ball can be cut recursively so that every pair of children divides its inherited exterior area in the golden ratio and its volume in the plastic ratio. Repeating the first cut inside a child requires one correction. The child contains a different distribution of radii, so the cut must measure radius relative to the volume *inside that child*. With this correction an infinite address determines the radius of a uniformly sampled volume point almost surely. At depth 12 it reveals only 0.031 bits about whether that point lies in the inner half of the volume.

## A split that survives its own recursion

Let $φ=(1+\sqrt5)/2$ and let $ρ>1$ satisfy $ρ^3=ρ+1$. Write $L$ for the child receiving the smaller share of both totals. Its exterior fraction is $u=φ^{-2}=0.381966011$, its volume fraction is $v=ρ^{-3}=0.430159709$, and $δ=v-u$. Exterior area means area inherited from the unit sphere. Newly exposed cut faces have their own area.

At each radius $r$, use equal-area latitude $y=(1-\cos θ)/2$, where $θ$ measures angle from the north pole. A band occupying an interval of width $w$ in $y$ covers fraction $w$ of that sphere. The first cut assigns the north cap fraction $f(r)=u+4δ(1-r)$ to $L$. This fraction stays between $0.381966$ and $0.574741$. At the outer surface $f(1)=u$. In the ball the radial law is $3r^2\,dr$, giving $\int_0^1 3r^2 f(r)\,dr=v$.

The first child samples radii with density $3r^2f(r)/v$. Replaying $f(r)$ inside it gives the grandchild $LL$ volume $\mathbb E[f(R)^2]$ when its target is $v^2$. The excess is exactly $\operatorname{Var}(f(R))=3δ^2/5=0.001393580$ of the whole ball. The resulting second-step conditional share is 0.433399388 in the left parent and 0.427714147 in the right parent.

For any parent band $P$ with shell width $w_P(r)$, let $B_P$ be its total volume as a fraction of the original ball. Its conditional cumulative radial distribution and the new cut fraction are

$$
F_P(r)=\frac{1}{B_P}\int_0^r 3s^2w_P(s)\,ds,\qquad
h_P(r)=f\!\left(F_P(r)^{1/3}\right).
$$

Split the parent's own latitude interval at fraction $h_P(r)$ from its northern edge. Conditional on $P$, the random variable $F_P(R)$ is uniform on $[0,1]$, so its cube root has the original radial distribution. Hence the child receives fraction $v$ of its parent's volume. At $r=1$, it receives fraction $h_P(1)=u$ of its parent's exterior. For the whole ball $F(r)=r^3$, recovering the original curved cut exactly.

There is a closed update. For $x=F_P(r)$, set

$$
G(x)=\int_0^x f(t^{1/3})\,dt=(u+4δ)x-3δx^{4/3},\qquad
F_{PL}(r)=G(x)/v,\qquad F_{PR}(r)=(x-G(x))/(1-v).
$$

Every word of length $n$ with $k$ left choices receives bulk fraction $v^k(1-v)^{n-k}$ and exterior fraction $u^k(1-u)^{n-k}$. The two grandchildren $LR$ and $RL$ have equal totals. Their fractions of volume inside the median radius are 0.509117 and 0.508929 respectively. The order is detectable from their radial distributions.

### Can one address tell skin from bulk?

Choose **one source** by a fair coin, then draw one point uniformly from either inherited exterior area or ball volume. Reveal only its first $n$ branch choices, not its radius. Conditional on the source, each left probability is the same $p$ in every parent: $p=u$ for skin, $p=v$ for bulk. Thus the address has the Bernoulli product law even if different parents use different admissible shape edits. Conditioning on a chosen address, sampling branches uniformly, or drawing a new source at each cut would be different experiments.

For $k$ left choices put $w_p(k)=p^k(1-p)^{n-k}$. The bulk-to-skin likelihood ratio is $w_v(k)/w_u(k)$; choose bulk above one and skin below one (either at a tie). Order can affect the shape of the selected cell but adds no information for **this** decision. The exact minimum error and the square-root overlap (Bhattacharyya affinity) are

$$e_n=\tfrac12\sum_{k=0}^n {n\choose k}\min(w_u(k),w_v(k)),\qquad
H_n=\sum_{k=0}^n{n\choose k}\sqrt{w_u(k)w_v(k)}
   =\left(\sqrt{uv}+\sqrt{(1-u)(1-v)}\right)^n.$$

In particular $(1-\sqrt{1-H_n^2})/2\le e_n\le H_n/2$. The upper bound uses $\min(a,b)\le\sqrt{ab}$. For the lower bound write $1-2e_n=\tfrac12\sum|a-b|$ over individual word probabilities and apply Cauchy–Schwarz to $|\sqrt a-\sqrt b|(\sqrt a+\sqrt b)$. For equal shares $e_n=1/2$ at every depth. For unequal interior shares every finite word still has positive probability under **both** sources. With the native shares the minimum error at depths 8, 64 and 256 is about **44.39%, 34.77% and 21.61%** respectively. These are wrong source labels per draw with equal priors and a fully observed address, not the fraction of volume misplaced, or the cost of reading hundreds of bits.

The infinite address measures nevertheless are **mutually singular**. By the strong law of large numbers, the set of addresses whose limiting left frequency is $u$ has probability one under skin and zero under bulk whenever $u\ne v$. This is a statement on address space: it neither identifies a source with certainty from finite data nor assigns a unique shape to a normalized mass. Preserving the two shares at every parent preserves these likelihoods without preserving the radial boundaries. The `curved_cut_address` test compares the grouped calculation with direct branching, checks the overlap bounds, and includes the equal-share control.

### When does a fading bias still identify the source?

Choose one fair coin over two source laws, then observe one address. The reference uses left probability \(1/2\) at every depth; the alternative uses \(p_k=1/2+\delta_k\), \(\delta_k=ck^{-\alpha}\), with \(0<c<1/2\), \(\alpha>0\). Every parent at depth \(k-1\) uses the same conditional \(p_k\) under the alternative, independent of the choices that led there. The two children divide their parent's probability in fractions \(p_k,1-p_k\); each depth therefore has total mass one. This is a depth-only model, not a rule for moving geometric cut faces.

Write \(P_n(w),Q_n(w)\) for the products along a word \(w\). Bayes error is \(e_n=\frac12\sum_w\min(P_n(w),Q_n(w))\). Unlike the constant-share comparison, the order of left and right can matter. The same bounds above hold with affinity
\[
H_n=\sum_w\sqrt{P_n(w)Q_n(w)}
   =\prod_{k=1}^n h(\delta_k),\qquad
h(\delta)=\frac{\sqrt{1+2\delta}+\sqrt{1-2\delta}}{2}.
\]
The product follows by summing the two branch contributions separately at every level. Since \(-\log h(\delta)=\delta^2/2+O(\delta^4)\), with bounded remainder constant for \(|\delta|\le c\), the critical sum is \(\sum_k k^{-2\alpha}\), not \(\sum_k k^{-\alpha}\).

| Depth profile | Affinity along one address | Infinite address |
|---|---|---|
| \(0<\alpha<1/2\) | \(-\log H_n\sim c^2n^{1-2\alpha}/(2(1-2\alpha))\) | Singular; \(e_n\to0\) |
| \(\alpha=1/2\) | \(H_n\sim Cn^{-c^2/2}\), \(C>0\) | Singular; \(e_n\to0\) |
| \(\alpha>1/2\) | \(H_\infty>0\), with \(\log(H_n/H_\infty)\sim c^2n^{1-2\alpha}/(2(2\alpha-1))\) | Equivalent, not equal; \(e_n\) bounded away from zero |

The first asymptotic uses the integral comparison and the fact that the smaller fourth-power terms are \(o(\sum_{k\le n}\delta_k^2)\) when that sum diverges. At the critical exponent the fourth powers are summable, and the harmonic sum minus \(\log n\) converges. The supercritical formula applies the same comparison to the convergent tail. Each pair of one-level laws is mutually absolutely continuous on the two choices; the choices form independent products under each law. [Kakutani's product-measure dichotomy](https://doi.org/10.2307/1969123) therefore gives mutual absolute continuity exactly when \(H_\infty>0\) and mutual singularity otherwise. The finite overlap bounds distinguish the error limits directly; they do not assert a matching asymptotic rate for \(e_n\).

Every finite address is possible under both laws. Equivalence does not make the source statistics identical: the first choice already has different frequencies, so repeated **independent addresses from the same source** allow discrimination by that frequency alone. The exponent \(1/2\) concerns one ever-deeper address, the normalized fair interior reference, and independent depth-only perturbations; dependent choices or a reference approaching zero need a separate criterion.

Run `cargo test --locked --offline --features experimental --example frame_rulers address_bias`. The replay sums the exact finite Bayes formula over all words through depth 12, evaluating the probabilities numerically, and checks it against the product bounds. For \(\alpha=1/4,1/2,1\), the predicted ratios of the log-affinity loss over successive dyadic depth windows are respectively \(\sqrt2,1,1/2\); those window checks illustrate the analytic scales, not a limit inferred from a scan.

### Change the shape without changing the shares

In each parent $P$, choose its own $\varepsilon_P\in[-0.1,0.1]$. In the current radial coordinate $x=F_P(r)^{1/3}$ use the left fraction
$h_\varepsilon(x)=f(x)+\varepsilon(1-x)(x-3/5)$. The perturbation has magnitude at most $0.06$ on $[0,1]$, so $0<h_\varepsilon<1$ by the bounds on $f$. The two bands remain nonempty at each positive radius. At the exterior, $h_\varepsilon(1)=u$ exactly.

In the conditional coordinate the perturbation contributes
$$
\int_0^x 3s^2(1-s)(s-3/5)\,ds=-\frac35 x^3(1-x)^2.
$$
It vanishes at $x=1$, so the conditional volume fraction stays $v$. For a threshold $t=F_P(r)$ the updated truncated left volume, relative to the parent, is
$$
G_\varepsilon(t)=G(t)-\frac35\varepsilon t(1-t^{1/3})^2.
$$
Thus $F_{PL}(r)=G_\varepsilon(t)/v$ and $F_{PR}(r)=[t-G_\varepsilon(t)]/(1-v)$. Starting with both whole-ball measures equal to one, each split multiplies the parent's exterior and bulk measures by $(u,v)$ on the left or $(1-u,1-v)$ on the right. Induction gives the address products on any finite frontier, even with leaves at different depths. Disjoint subtrees can choose their coefficients independently; after an ancestor edit, their conditional coordinates must still come from the edited parent.

For example, after a positive root edit, the new $F_L(r)$ is strictly below the old one for $0<r<1$. Using the old $F_L^{1/3}$ with the decreasing baseline $f$ assigns strictly less of each interior shell to $LL$ than recomputing the coordinate does, so $LL$ falls below the target bulk $v^2$. At $r=1$ the coordinates still agree and the exterior remains $u^2$. Keeping only one constraint also fails: adding $\varepsilon(1-x)$ preserves the exterior but adds $\varepsilon/4$ to the bulk fraction, while adding $\varepsilon(x-3/4)$ preserves bulk but adds $\varepsilon/4$ to the exterior.

Run `cargo test --locked --offline --features experimental --example frame_rulers curved_cut` for the shell-integration replay. It compares the mixed-depth frontier `LLL`, `LLR`, `LR`, `RL`, `RR` under two sets of subtree edits at the same changed root. It integrates the actual latitude widths against $3r^2\,dr$ separately from the address products and checks that interior boundaries move even when both totals match. This extension preserves inherited exterior area and volume for finite frontiers, not the shape of the bands, new cut-face area, or a physical response.

### Which extra radial read sees the edit?

Write \(B_a(h)=\int_0^a3x^2h(x)\,dx\) in the **current parent's** coordinate \(x=F_P(r)^{1/3}\). Fix the extra read to be the first radial moment \(M(h)=\int_0^1 3x^3h(x)\,dx\), relative to the parent (do not renormalize by the left volume). Compare two independent edits \(h=f+\varepsilon q\):

| Edit \(q(x)\) | \(B_a(q)\) | \(M(q)\) |
|---|---|---|
| \((1-x)(x-3/5)\) | \(-3a^3(1-a)^2/5\) | \(1/100\) |
| \((1-x)(7x^2-8x+2)/2\) | \(a^3(1-a)^2(4-7a)/4\) | \(0\) |

Both edits vanish at the exterior and both cumulative volumes vanish at \(a=1\). The first moment in each row follows by integrating \(x\,dB_x\) by parts. In particular the second cumulative volume is the derivative of \(x^4(1-x)^3/4\), zero in integral but not identically zero. For that edit, the skin, bulk **and moment** of the two cuts \(f\pm\varepsilon q\) agree. Their partial volumes at \(a=1/2\) differ by \(2\varepsilon/256\). This read uses a threshold fixed before choosing the sign; in physical radius the threshold solves \(F_P(r)=1/8\).

The baseline crosses its bulk average at \(f(3/4)=v\); the first edit changes that value by \(3\varepsilon/80\). All curves of the first family happen to meet at \(3/5\), but the second edit there is \(-7\varepsilon/125\). Neither crossing is a universal physical radius. Both edits have \(|q|\le1\): for the second, \(7x^2-8x+2\) ranges from \(-2/7\) to \(2\). A sufficient strict bound is \(|\varepsilon|<\min(u,1-u,4v-3u,1-4v+3u)\), the baseline's clearance from 0 and 1 at its endpoints.

For other bulk odds \(m\), **hold the original skin share fixed** and set \(v=1/(1+m)\). The affine baseline lies strictly inside the unit interval exactly when \(3u/4<v<(1+3u)/4\). For the positive roots \(g^3=g^2+1\) and \(s^3=2s^2+1\), the direct bulk shares are about 0.406 and 0.312. Both are admissible: the former widens the left band toward the center, the latter narrows it. Their inverse odds replace \(v\) by \(1-v\); both exceed the upper limit (about 0.536) and would give width greater than one near the center. They are **not** cuts in this affine comparison. No change of shape, inverse clock or material interface is implied by substituting odds.

## What shrinks

The exact width bound below is for the original profile $f$ ($\varepsilon=0$). For example, with $\varepsilon=-0.1$ the left width near the center approaches $f(0)+0.06\approx0.635$, larger than $1-u\approx0.618$, despite preserving both shares.

The maximum width of a level-$n$ band in equal-area latitude is exactly $(1-u)^n$. At each step both child fractions are at most $1-u$, and the exterior all-right band attains equality. The diameter of **every** band in physical space remains at least one radius. Its closure meets the center and the exterior. More generally, any partition covering the center in which every cell inherits positive exterior area has maximum diameter at least one radius, regardless of the shape of the cuts.

An all-right cell illustrates how strongly the weighting changes near the exterior. Its volume share divided by its exterior share is $[(1-v)/(1-u)]^n$, which tends to zero. A fixed outer collar on which every cell kept even a constant fraction of its exterior width would give a positive lower bound for this ratio. The recursion must eventually violate every such uniform collar bound.

A fixed infinite address gives one latitude at each positive radius. To see the shape of its sheet, observe that $F_P$ increases with $r$ and $f$ decreases, so $h_P$ decreases with $r$. The two child interval maps $t\mapsto ht$ and $t\mapsto h+(1-h)t$ increase in both $t$ and $h$. Composing the maps makes the latitude coordinate of each limiting address nonincreasing with radius. The interval endpoints at finite depth are continuous in radius, and uniform shrinkage in $y$ makes their limiting coordinate continuous.

Along a meridian, both radius and colatitude are monotone. The curve has length at most $1+π$, since a radial change costs at most $|\Delta r|$ and rotation within the unit ball costs at most $|\Delta θ|$. Revolving this rectifiable curve around the axis gives a Lipschitz image of its arc-length interval times a circle. Each sheet therefore has Hausdorff dimension at most two. On a nonpolar patch the local map to radius and longitude is Lipschitz and covers a rectangle, giving the matching lower bound. The two constant polar addresses give rays of dimension one. The finite interior interfaces form a countable union of dimension two. Their closure fills the three-dimensional ball.

### Would another physical interface be visible?

**Not tested.** There is no instrumented specimen, timestamped thermometer record or independent contact calibration supplied here. No depth has been resolved or ruled out. The following comparison is a concentric *volume surrogate*: the native cut above makes latitude bands with inherited exterior area, not nested material shells.

Put the heater at finite radius \(a>0\) inside a specimen of radius \(R\). In a parent shell with radii \(l,h\), putting fraction \(f\) of its volume inside a contact places that contact at \(b=[l^3+f(h^3-l^3)]^{1/3}\). Use \(f=\phi^{-2}\) at the first level and \(f=\rho^{-3}\) in the selected child. Machining, joining and loading the surfaces make a contact; drawing either radius in homogeneous material does not.

At steady state let \(P\) be the measured radial power in watts after bounding parasitic heat exits. With the same outer boundary, a thermometer at each end of the radial path measures the drop
\[
T(a)-T(R)=P\left[\sum_i\frac{1/r_{i-1}-1/r_i}{4\pi k_i}
                 +\sum_j\frac{r''_{c,j}}{4\pi b_j^2}\right].
\]
Here \(k_i\) is the conductivity in W/(m·K) of a uniform layer, and \(r''_{c,j}\) is the areal contact resistance in m²·K/W. A virtual cut adds zero: the adjacent bulk terms telescope. A physical contact adds \(P r''_c/(4\pi b^2)\) K. **Integrated exterior heat current is still \(P\)**, not an indicator of contact count. Nor does the end-to-end drop locate a contact: two different radii with equal \(r''_c/b^2\) give exactly the same contact term.

1. **Calibrate without the test specimens.** Measure deposited power and heat lost along leads, \(k\), volumetric heat capacity, contact resistance at the test pressure, temperature and curvature, and the heater and contact radii. Measure thermometer offsets, response times, repeatability and drift. Fix heater, pickups, pressure and outer heat-transfer conditions across runs. Propagate these bounds into prediction intervals in kelvins; do not fit a contact resistance to the drop it is meant to predict.
2. **Test presence before order.** Blind the labels and interleave a homogeneous sham, a known resolvable one-contact specimen and the extra manufactured level. Freeze the input and steady-state criterion. Check power balance and the known contact first; a failed control invalidates the comparison. For the extra level, compare the signed incremental drop with the predictions for a virtual cut and a calibrated contact. Report a resolved increment only if its uncertainty interval excludes the sham and agrees with the contact prediction. A result incompatible with the contact prediction at demonstrated sensitivity rejects that prediction; overlapping intervals leave the depth unresolved.
3. **Test arrangement on a different reading.** Match material inventory, number of contacts, total steady resistance and external conditions with a detuned layout. Using the independent thermal and sensor calibrations, predict the response to the same power step. Before revealing labels, fix a time window and a statistic (for example the mean end-to-end drop over that window) whose prediction intervals separate the layouts. If none separates, the arrangement is unresolved with this meter. Never use equal power or the matched steady drop to score order.

Retain raw time, power and temperatures with units, instrument and specimen IDs, calibrations, blind key, run order and the frozen predictions. Report the deepest *tested* contact that clears the controls, not an extrapolation to infinitely many levels. Agreement would establish ordinary radial transport at those dimensions, not a material law specific to either ratio.

## Recovering radius from the order of the choices

Draw a point uniformly by volume. Its successive address bits are independent, with $\Pr(L)=v$, because every parent's conditional bulk split is the same. Fix a radius $r_0$ and let $A=\{R\le r_0\}$. After reading $n$ bits the posterior probability is $X_n=F_{P_n}(r_0)=\Pr(A\mid P_n)$. Initially $X_0=r_0^3$.

For $x=X_n$, write $d(x)=3δx(1-x^{1/3})$. The two possible next values are

$$
x+d(x)/v\quad\text{with probability }v,\qquad
x-d(x)/(1-v)\quad\text{with probability }1-v.
$$

Their weighted mean is $x$. The process is a bounded martingale and therefore converges almost surely. Within any closed subinterval of $(0,1)$ both possible jumps have magnitudes bounded away from zero. A convergent trajectory has jumps tending to zero, forcing its limit to belong to $\{0,1\}$. By the upward convergence theorem for conditional expectations, this limit equals $\Pr(A\mid\text{entire address})$. The indicator of $A$ has conditional variance $X_\infty(1-X_\infty)=0$, so $X_\infty=\mathbf1_A$ almost surely. Apply this statement simultaneously to all rational thresholds $r_0$ to recover the radius. [Lévy's upward theorem, §3.4](https://people.math.harvard.edu/~knill/books/KnillProbability.pdf)

This is a statement about sampling by volume. The geometric sheet of a given address still visits every radius. Conditional volume given almost every address concentrates at one radius on that sheet. Longitude remains uniform and independent because the cuts are rotationally symmetric.

### When can a decoder discard the order?

Ask whether $R\le 2^{-1/3}$, the inner half by volume. Start at $x=1/2$, apply the choices in order and pick the more likely half. A count suffices to [tell skin from bulk](#can-one-address-tell-skin-from-bulk). For the median it **first fails at seven letters**: `LLLRRRR` gives $x\approx0.502176$ (inside), `RRRRLLL` gives $x\approx0.499874$ (outside). The two words have equal mass.

These block orders bound all permutations. Write $L(x),R(x)$ for the two updates above. Since $vL(x)+(1-v)R(x)=x$, strict concavity of $d$ gives

$$
v(1-v)[R(L(x))-L(R(x))]=d(x)-v d(L(x))-(1-v)d(R(x))>0
$$

for $0<x<1$. Swapping `RL` to `LR` raises the posterior, and both updates preserve that order through any common suffix.

Enumerate the words at depths 1 through 12. Only the seven-letter words with three lefts straddle $1/2$ within one count, and no word ties. At eight the count suffices again **for this decision**, not for the posterior. At twelve the mean of $\min(x,1-x)$ weighted by word mass gives **41.76%** minimum error. One bit minus the mean binary entropy gives the information gained.

```sh
cargo test --locked --offline --test research_witnesses median_decision -- --nocapture
```

## Which measurement has fractional dimension?

Follow each volume point's address sheet out to the exterior, retaining its longitude. There the two child latitude intervals have relative lengths $u,1-u$. Under the projected volume measure their masses are $v,1-v$. Each interval has positive mass, so the projected measure has full support on the sphere. Volume-typical addresses have left frequency $v$ almost surely, while area-typical addresses have frequency $u$. The two measures are mutually singular despite sharing the same support. Ordinary radial projection, which keeps both angles fixed, sends uniform volume to ordinary uniform area.

For the address projection the almost-sure latitude dimension is entropy per step divided by average log contraction. The two interval branches have disjoint interiors, satisfying the open set condition. Independent longitude contributes one more dimension in any chart away from the poles. Thus the projected measure has dimension

$$
1+\frac{v\log v+(1-v)\log(1-v)}{v\log u+(1-v)\log(1-u)}
=1.992952893.
$$

The equal-area latitude coordinate varies quadratically with angular distance near a pole, and longitude collapses there. Both poles have zero mass, so they leave the almost-sure formula unchanged. The ambient sphere and each nonpolar address sheet retain Hausdorff dimension two. [Feng and Hu, *Dimension theory of iterated function systems*](https://users.math.msu.edu/users/hhu/paper/09dimthy.pdf) · [Wu and Verdú, Theorem 3](https://www.stat.yale.edu/~yw562/reprints/renyidim.pdf)
