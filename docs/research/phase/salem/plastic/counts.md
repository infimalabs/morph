# What survives a plastic substitution?

One tick replaces every letter by its word: $1\mapsto2$, $2\mapsto3$, $3\mapsto12$. The [three-piece tile](../exchange.md#a-cut-the-plastic-pair-turn-does-copy) uses these words for both its material and its interfaces. The two counts below measure different things.

## Bulk composition

For a population $v=(a,b,c)$ the new counts are $Mv=(c,a+c,b)$. Write $F_v(s)=a+bs+cs^2$. At every root of $s^3-s-1$, $F_{Mv}(s)=sF_v(s)$. The real reading $F_v(\rho)$ is positive for every nonempty population. After $k$ substitutions, $\rho^{-k}F_{M^kv}(\rho)=F_v(\rho)$ exactly: expansion and rescaling cancel.

Let $\alpha$ be a nonreal root. The composition contrast $Q(v)=|F_v(\alpha)|^2$ is a squared amplitude, not a count of boundary cells. Since $\alpha\bar\alpha=1/\rho$, $Q(Mv)=Q(v)/\rho$. Even **before** rescaling, this contrast decays. Relative to the squared real reading it falls by exactly $\rho^{-3}\approx0.43016$ per tick (amplitude factor $\rho^{-3/2}\approx0.65587$). There is no damping parameter. The substitution matrix has determinant one: it loses no integer state information. Its positive right Perron eigenvector is $h=(1,\rho^2,\rho)$; the other eigenvalues are $\alpha,\bar\alpha$. The letter fractions of every nonempty starting population therefore tend to $p=h/(1+\rho^2+\rho)$. This is a bulk mode of the counts, not pointwise decay of a wave.

**What the substitution keeps.** The product $F_v(\rho)\,Q(v)$ is the norm of $a+b\rho+c\rho^2$, the whole number $N(v)=a^3+b^3+c^3+2a^2c-ab^2+ac^2-bc^2-3abc$. It is nonzero for every nonzero whole $v$, and the substitution leaves it unchanged because $\rho\,\alpha\,\bar\alpha=1$. So $Q(v)=N(v)/F_v(\rho)$: the contrast falls exactly as fast as the real reading grows, and never reaches zero. In plastic's whole numbers $Q=a^2+(\rho^2-1)b^2+(1+\rho-\rho^2)c^2-\rho\,ab+(2-\rho^2)ac-bc$. On real vectors this form is only semidefinite: its kernel is the Perron line $h$.

**Balance for prefixes.** In the one-sided limit beginning with $1$ (fixed by the third substitution power), cut a prefix at the last complete substituted letter. Its leftover proper prefix is empty or the first letter of `12`. Iterating on an approximating word long enough to contain the prefix strictly expresses its complex reading as a sum of powers of $\alpha$ with digits zero or one. Thus $|F_v(\alpha)|\le 1/(1-|\alpha|)$. To turn this into a letter discrepancy, put $H(s)=(s^2-1,s,1)$ and $S(s)=s^2+s$. Interpolating the quadratic $F_v$ at the three roots gives $v=\sum_s F_v(s)H(s)/(3s^2-1)$. For a prefix of length $N$, subtract $Np$; the real-root term cancels because $H(\rho)/S(\rho)=p$. Each count differs from $Np_j$ by at most

$$C_j=\frac{2\,|H_j(\alpha)-p_j S(\alpha)|}{(1-|\alpha|)\,|3\alpha^2-1|}.$$

These bounds are about $6.7132,5.0676,7.7266$ letters, respectively, not claimed sharp. The contracting conjugates (the Pisot property) give bounded prefix error; not every prefix is a complete folded copy. Replay `cargo test --example salem_exchange plastic_composition_attenuates`.

## Can the boundary pieces count golden on the plastic clock?

No, when one tick is one substitution. The [contact certificate](exterior.md) bounds surviving paths: $B^k\mathbf1\le(79/60)^k w$. The golden polynomial $x^2-x-1$ is negative at $79/60>1$, so this upper bound excludes growth proportional to $\phi^k$. More generally, if there are $O(\rho^k)$ material pieces and each contributes at most a fixed $d$ boundary incidences, there are at most $d\,O(\rho^k)$ such incidences. Since $\phi>\rho$, they cannot number $c\phi^k$ for fixed $c>0$ at the same cadence.

A positive control **plants** the two substitutions on disjoint alphabets, as in the [golden–plastic direct sum](../../../../../examples/pump_entry/composite_laws.rs). Starting with one letter of each alphabet, the two labelled counts satisfy respectively $g_{k+2}=g_{k+1}+g_k$ and $p_{k+3}=p_{k+1}+p_k$. Seed each candidate recurrence before tick 8 and predict ticks 8–31 without correction. Each count accepts only its own predictor; relabel the plastic count as the boundary and it still accepts only plastic. Their sum accepts neither predictor alone. Reading only even ticks of the *same* golden count gives $h_{k+2}=3h_{k+1}-h_k$: a change of cadence, not a new material. Replay `cargo test --example salem_exchange boundary_counts_on_one_substitution_tick`.

These controls identify what the instrument reads, not a golden skin. In the [thickened-sheet calibration](../../../../../tests/sheet_reading.rs) the third direction became visible without either phase predicting held-out gaps. It remains open whether boundary addresses selected by incidence, **before inspecting their phases**, exhibit a golden angular return on held-out ticks while the interior does not. Angular phase is not piece count.
