# Three readings of one split

**Use the angle for a single drift alarm, log odds to accumulate evidence,
and integer credit to check a dealer.** At a claimed share of 1%, the same
10,000 independent draws give a false alarm 0.91% of the time on the angle
scale and 61.66% on the log scale. Neither rate calibrates a
[decision after repeated looks](#when-to-stop).

## The readings

For first share $0<p<1$, [`LogScale`](../../../src/lib.rs) holds $\ell=\log(p/(1-p))$.

| Reading | From the log odds | Useful for | On a unit sphere |
| --- | --- | --- | --- |
| Log odds $\ell$ | $\ell$ | Composing odds multipliers by adding their logs | Twice the Mercator height of the latitude |
| Margin $m$ | $\tanh(\ell/2)=2p-1$ | Comparing the two shares on a linear scale | Height above the equator |
| Angle $\theta$ | $\arcsin m=\arctan\sinh(\ell/2)$ | Approximately stabilizing the variance of independent draws | Latitude |

Area below height $m$ is fraction $(1+m)/2=p$ of the sphere. Projecting
from the north pole onto the equator's plane gives radius $e^{\ell/2}$:
multiplying the odds by $g$ scales the plane by $\sqrt g$. The latitude as
a function of half the log odds is the Gudermannian. In binary64,
`split::margin(odds).asin()` can saturate when the margin rounds to ±1.

## One alarm distance, three readings

For $n$ independent Bernoulli draws, the observed share has variance
$p(1-p)/n$. Since $d\theta/dp=1/\sqrt{p(1-p)}$, the angle's standard
deviation approaches $1/\sqrt n$ to first order at fixed interior $p$
([Anscombe](https://doi.org/10.1093/biomet/35.3-4.246)).
[Wootters' statistical distance](https://doi.org/10.1103/PhysRevD.23.357)
$\arccos\sum_i\sqrt{p_iq_i}$ is half the absolute latitude difference
for two parts; the alarm calibration does not extend to arbitrary dimensions.

```sh
cargo run --locked --offline --release --example drift
```

At each size choose the nominal two-sided 1% normal thresholds at even
shares: $2.576/\sqrt n$ (rounded) for margin and angle, twice that for
log odds. Compare **one look** under the claim with one after multiplying
the true odds by the plastic ratio (about 1.3247). At $n=10{,}000$:

| Claimed share | Margin: false alarm / power | Log odds | Angle |
| ---: | ---: | ---: | ---: |
| 1/2 | 0.0102 / 1.0000 | 0.0102 / 1.0000 | 0.0102 / 1.0000 |
| 1/100 | 0.0000 / 0.0000 | 0.6166 / 0.9921 | 0.0091 / 0.6502 |
| 1/500 | 0.0000 / 0.0000 | 0.7375 / 0.8874 | 0.0134 / 0.0898 |
| 1/2,000 | 0.0000 / 0.0000 | 0.8245 / 0.8588 | 0.0087 / 0.0196 |

The angle's false-alarm range over all six shares is 0.0087–0.0134.
With only five expected hits its spread is 7% above the approximation.
The replay sums binary64 binomial masses from the mode, dropping each
tail below $10^{-18}$ of the mode, then normalizes. Monotonicity bounds
omitted mass by $(n+1)10^{-18}$ times the mode before rounding.
Printed zeros and ones need not be exact.

At $1/2000$, the first sizes reaching 99% power on the grid
$n=\lceil64\cdot2^{j/12}\rceil$, $j=0,\ldots,264$, are 71,099,365
(margin), 64 (log odds) and 555,464 (angle). Their null rates round to
0, 1 and 0.0100 respectively. The fastest alarm fires even without drift.
These grid crossings are not stopping times.

## The exact dealer

From even [credit](../../proofs/credit/grant.md), $n$ offers at represented
share $P/Q$, $Q=2^{64}$, give a first recipient $G$ units with
$|QG-nP|\le Q/2$. Compare **integers**: granting the first unit at
$1/2$ is legal; at $1/2-1/Q$ it exceeds the limit by one tick despite
identical `f64` shares. At $1/2000$ the plastic change breaks the bound
after 756 offers. The unchanged dealer passed a million offers at each
of the six shares. A violation rejects the joint claim about offers,
share and opening credit, not the share alone or a random population.

## When to stop

**Stopping at 99:1 either way saves results on average but can take
longer than a fixed test.** Compare failure rates 0.10 (fine) and
0.20 (needs attention) from even prior odds. `split::from_weights`
gives likelihood ratios $2$ on failure and $8/9$ on a pass. After each
independent result `compose` its step; `split::shares(odds)[0]` reads
the posterior probability of needing attention.

```sh
cargo run --locked --offline --release --example evidence
```

The replay sums the law in binary64 until undecided mass falls below
$10^{-13}$. Among deterministic fixed failure cutoffs matching or beating
both errors of [Wald's test, §§3.1 and 4.6](https://doi.org/10.1214/aoms/1177731118),
the shortest flags at least 42 failures in 285 results. Its false alarm
and miss rates are 0.0072 and 0.0089 versus 0.0078 and 0.0095 sequentially.

| True failure rate | Probability of flagging | Mean results | 99.9% finish within |
| ---: | ---: | ---: | ---: |
| 0.10 | 0.0078 | 124.7 | 528 |
| 0.15 (neither model) | 0.5995 | 270.2 | 1,564 |
| 0.20 | 0.9905 | 107.4 | 517 |

**Repeated reports are not independent results.** At 0.10, checking
after both reports of each result but counting both in full raises
false alarms to 0.0711 (mean 54.9 results). For $k$ known copies,
`fraction(1/k)` restores the step exactly in real arithmetic:
$(r^{1/k})^k=r$. The reports alone cannot establish duplication.

If instead a result copies its predecessor with probability $s$, the
effective sample fraction $(1-s)/(1+s)$ is only approximate. For
$s=0.5,0.9$ the full-step false alarms are 0.1381 and 0.2282.
Discounting lowers them to 0.0106 and 0.0109 but takes 371.3 and
2,346.9 results on average. The host must supply $s$.

### What if a timeout spends one of eight attempts?

**Flag the first failure; stop as fine on the fifth pass or at expiry
if still undecided.** Keep the same prior and rates, charge one per
attempt and 100 per error. An independent timeout with probability
$1/5$ consumes an attempt without changing odds. This rule minimizes
the mean bill, **not** false alarms. Compare capped 99:1 and the best
fixed length from zero to eight, both flagging at expiry only above
even odds. Errors condition on the true state; means use the prior.

| Rule | False alarm | Miss | Mean attempts | Mean bill |
| --- | ---: | ---: | ---: | ---: |
| Capped 99:1 | 0.2978 | 0.4273 | 8.0000 | 44.2538 |
| Fixed five | 0.3409 | 0.4182 | 5 | 42.9565 |
| First failure or fifth pass | 0.4050 | 0.3335 | 4.6137 | 41.5376 |

One failure gives 2:1. The cheaper rule flags; after six more passes
and a timeout the capped test says fine since $2(8/9)^6<1$, while
the uncapped test continues. Eight timeouts cost eight and tie as fine.

Start with weights $(a,b)=(1,1)$ for fine and attention. Failure, pass
and timeout multiply them componentwise by $(2,4),(18,16),(5,5)$,
respectively, divided by 25. Stopping costs $100\min(a,b)$.
While attempts remain compare that with $a+b$ plus the three optimal
child costs. Divide the root minimum by two. The [exact replay](../../../examples/evidence.rs)
also scores the short rule forward on all $3^8$ histories:
`cargo test --locked --offline --example evidence eight_paid_attempts`.

## Can small matrix error hide every grant tie?

**Yes.** Replacing an inclusive threshold with a strict one changes
every tie, even though its relative matrix error tends to zero. Keep
the exact comparator for a grant at the boundary; neither the error nor
the rank reports which decision changed.

On the [one-unit grant](../../proofs/credit/grant.md#proof), let $D=2^{64}$,
$N=2^k\le D$ and $s=D/N$. Query share numerator $(N-j)s$ for $0\le j\le N$,
always from the same opening $is$ for row $0\le i<N$. The quotient of
$is+(N-j)s$ by $D$ is one exactly when $i\ge j$. Column zero uses `ALL`;
column $N$ uses `NOTHING`. Neither is a carried-forward request. These
answers form the matrix $H_{ij}=[i\ge j]$; the strict version is
$K_{ij}=[i>j]$. Subtract each next column from its predecessor: $H$ gives
the identity, while $K$ gives the one-step lower shift. The real ranks
are $N$ and $N-1$: the differences span the columns because the last
column is zero. The caller needs only $k$ bits for the opening index,
not the matrix. No fewer fixed bits can distinguish all openings for
these queries: for $i<i'$ the query $j=i'$ separates them.

For $N>0$, $H$ has $N(N+1)/2$ ones and $H-K$ has just the $N$ diagonal
ones. Its relative Frobenius error is therefore $\sqrt{2/(N+1)}$.
After differencing, the squared error is $2N-1$: $N$ missing diagonal
ones and $N-1$ extra subdiagonal ones. The squared **relative** error
against the identity is $(2N-1)/N$. In
[*Arithmetic tensor geometry*, Thm. 2.1](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf)
the target is shared indices with a separate divisible error and a
relative norm error less than one. The raw threshold matrix is not that
target; the difference is an identity, but the new error is already
too large. The theorem does not certify any individual grant.

The [Lean check](../../proofs/lean/GrantThreshold.lean) proves both
difference patterns, boundary grants and the last column for arbitrary
finite sizes. Rust checks full small tables, including $N=1$, and chosen
first, middle and last openings at $N=2^{64}$. Replay:

```sh
(cd docs/proofs/lean && lean -DwarningAsError=true GrantThreshold.lean)
cargo test --locked --offline --test credit_handbook grant_threshold_differences
```

## Can three pairwise tests predict one joint choice?

**No.** At a fee of 0.55 for a unit win, the centre should enter under
proportional weights $1:3:1$ (chance $3/5$) but decline under the
following shared disturbance (chance $1/2$). All pair probabilities agree.

Take the maximum over singleton bases of three nonzero rank-one columns
from [*Arithmetic tensor geometry*, Theorem B.1](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf).
We ask which score wins, not the paper's expected maximum. Give scores
$-Z,h,Z$ the same standard logistic draw $Z$, with $F(z)=1/(1+e^{-z})$.
The rivals split evenly. The centre beats each with probability $p=F(h)$,
as for weights $1:e^h:1$, but beats both only for $-h<Z<h$.
Its chance is $\max(0,2p-1)$, the positive part of
[`split::margin`](../../../src/split.rs) at log odds $h$. Thus $h=\ln3$
gives $1/2$; $h=0$ gives zero instead of $1/3$.

For any single strict ranking sampled per trial, the intersection of
two wins of probability $p$ lies in $[\max(0,2p-1),p]$. The shared draw
attains the lower bound. Put the centre first with probability $p$ and
last otherwise, ordering rivals by fair coin, for the upper bound.
Mixtures fill the interval without changing any pair. For a fee inside
it, keep both results from the **same trial**; more unpaired tests cannot help.

Replay the four equal-probability intervals at $h=\ln 3,0,-\ln 3$:
`cargo test --locked --offline --test research_witnesses pairwise_odds`.

With scores $0,h,0$ plus i.i.d. continuous errors, condition on the
centre score. Its two wins are now conditionally independent with
common probability $U$, so its joint chance is
$\mathbb E[U^2]=p^2+\operatorname{Var}(U)$. At $p=3/4$ even $9/16$
clears the fee. Unconditionally both wins still use the same centre score.

Even **every** pair probability leaves the error law open. Add either
$-\log E_i$ or $+\log E_i$ to log weights, with independent unit
exponentials $E_i$. Reflection preserves the distribution of each
difference. For weights $1:w:1$, condition on the centre's exponential
$t$. Its chance against one rival is $e^{-t/w}$ or $1-e^{-wt}$,
respectively. Integrate against $e^{-t}$ on $t>0$: both give
$w/(1+w)$. Square *before* integrating for two rivals:

$$
\frac{w}{w+2}\qquad\text{or}\qquad
1-\frac{2}{1+w}+\frac{1}{1+2w}.
$$

At $w=3$ these are $3/5$ and $9/14$; at $w=1$ both give $1/3$.
One triple can therefore distinguish predictions or miss the difference
entirely.

[Yellott, Definition 3 and Theorems 2 and 5](https://escholarship.org/content/qt7z91732x/qt7z91732x.pdf)
compares whole families of experiments. Maximize real scores plus
i.i.d. errors whose difference distribution is continuous and strictly
increasing on the line. Two such models agree on the possible pair
systems exactly when their difference laws agree up to positive scale.
The model gives exactly the proportional choice systems for three
options if and only if the errors are Gumbel ($-\log E$ up to location
and positive scale). That comparison takes **every pair and the triple,
across score settings**. Neither a single fit nor the shared $Z$
justifies that identification.

## When can one disturbance give every choice its share?

**When the slopes increase and so do the adjacent crossings.** Write
$f_i(z)=t_i+x_i z$ and let $c_i$ be the crossing of $f_i,f_{i+1}$.
Then $f_{i+1}(z)-f_i(z)=(x_{i+1}-x_i)(z-c_i)$. Between $c_{i-1}$
and $c_i$ the scores strictly increase up to $i$ and strictly decrease
after it. The exterior intervals use endpoints $-\infty,+\infty$.
At a crossing only its two neighbours tie for the maximum; use the
lower index if a deterministic tie rule is needed.

For positive target shares $p_i$ summing to one, let $s_i$ be their
cumulative sums and set each interior $c_i=\log(s_i/(1-s_i))$.
Set $t_1=0$ and $t_{i+1}=t_i-(x_{i+1}-x_i)c_i$. The standard
logistic distribution above has $F(c_i)=s_i$, so the integral over
the interval for option $i$ is $F(c_i)-F(c_{i-1})=p_i$. Endpoints
carry no probability. This is a construction for fixed, distinct
slopes and continuously adjustable intercepts, not a conclusion
about choice probabilities in Theorem B.1 or a guarantee about
rounded scores. Use [partition ends](../../../src/partition.rs)
for deterministic integer ranks instead of drawing a random grant.

For slopes $(-3,0,2,7)$ and crossings $(-2,0,1)\log 2$, intercepts
$(0,6,6,1)\log 2$ give shares $(1/5,3/10,1/6,1/3)$.
Equal slopes can permanently hide the lower intercept. For
slopes $(0,1,2)$ and intercepts $(0,-1,0)$, crossings are $1,-1$:
the middle score never wins. With all three intercepts zero, the
middle interval collapses to a three-way tie at zero.

The [standalone Lean proof](../../proofs/lean/OrderedScores.lean)
checks the strict winner on every open interval over a linearly
ordered commutative ring. It assumes scores meet at each specified
crossing; evaluating the logistic integrals and reasoning about
real-valued endpoints are separate from the machine proof. From the checkout
root, run `(cd docs/proofs/lean && lean -DwarningAsError=true OrderedScores.lean)`.
