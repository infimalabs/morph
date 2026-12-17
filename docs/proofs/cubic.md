# CubicStep: selecting a scale without confusing sign and inverse

## CORE.CUBIC

**Interface.** Input: dimensionless real charge in $[-2,2]$ and one caller-supplied orientation. Output: a CORE.SCALE log, usable as the log odds of CORE.SPLIT or log power of CORE.CUT. The scalar action alone need not identify its originating pair of labels.

**Geometric proof.** Use the real $(1,1)$ plane, $B=e_+e_-$ and $n=e_+-e_-$ of [CORE.SCALE](ratio.md). Choose the positive root $r$ by the monotone inverse proved below. Set $l=\ln r$. Since $Bn=n$ and $nB=-n$, the grade-one read of $R(l)n\widetilde R(l)$ has coefficient $\exp(l/2)^2=r$. The reciprocal label selects the **reverse of that rotor**, so its read is $1/r$. It does not solve the negative-charge cubic. Reading the unit null input does not choose the orientation; it was part of the input. The scalar Newton solver, its stopping rule and binary64 projection are external to this sandwich.

**Certificates.** `integer_brackets_certify_five_shipped_stations` brackets each forward factor with integer residual $k^3-qkD^2-D^3$, $D=2^{40}$. `cubic_projects_all_valid_charges_to_the_positive_root` refuses ±3, ±π, NaN and both infinities in both orientations. The [ten-row cross-check](../../examples/kernel_table.rs) compares the returned factors to independent references with absolute error below $5\times10^{-14}$; the [station example](../../examples/scale_cards.rs) displays them.

## Statement

[`CubicStep::new(q, orientation)`](../../src/cubic.rs) accepts binary64 charges in the closed interval $[-2,2]$, retaining charge and orientation as labels. In the real model the forward orientation selects the unique $R>0$ with $R^3=1+qR$; the other selects $1/R$ at the **same** charge. `scale()` projects the selected action to a log factor. `charge()` and `orientation()` read the labels; a projected number does not in general recover them.

At charge $-1$, the forward root is about $0.6823$ and its reciprocal is the supergolden number, about $1.4656$. Changing the charge to $+1$ instead gives the plastic number, about $1.3247$, in the forward orientation.

## Proof

**Existence, continuity and inverse.** Solve for the input instead: $Q(r)=r^2-1/r$ on $r>0$. Its derivative $2r+1/r^2$ is positive, and its limits are $-\infty$ at zero and $+\infty$ at infinity. Thus $Q$ has exactly one positive inverse branch. Since $Q(1)=0$, charge zero gives unity in both orientations. For every $r>0$, $Q(1/r)=-Q(r)/r$, not generally $-Q(r)$. A forward-only inverse may leave the allowed charge interval (for $q=-2$ the inverse needs $2/R>2$); flipping orientation never leaves it.

The response in log scale is bounded even between named stations. Implicit differentiation gives

$$\frac{d\ln R}{dq}=\frac{1}{2R^2+1/R}\le\frac{\sqrt[3]{2}}{3}.$$

The positive denominator is minimized at $R=4^{-1/3}$ by differentiation. Hence real log displacement is at most $(\sqrt[3]{2}/3)|\Delta q|$; at unity its slope is $1/3$. Reciprocation negates the log and its slope. This is a sensitivity bound on the **mathematical selector**, not its binary64 rounding error.

**Why nine sampled factors.** Substitution in the increasing $Q$ brackets the forward roots at $q=-2,-1,1,2$ in $(0.45,0.46)$, $(0.68,0.69)$, $(1.32,1.33)$ and $(1.61,1.62)$ respectively. The two roots above 1 and the reciprocals of the two below 1 lie in four disjoint intervals above 1. Their reciprocals give four distinct factors below 1; unity gives the ninth. See the [station table](../research/handbook/scales.md#select-a-scale) for names. This count does not restrict fractional charges or compositions.

**Why Newton iteration is well behaved in exact arithmetic.** Let $f(x)=x^3+bx-1$ with [drive](../math/pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q=-b$ and start at $x_0=1+q/3$. Then $1/3\le x_0\le5/3$ and $f(x_0)=(q/3)^3$. For $q<0$, the seed is below $R<1$ and $f'(x_0)=3+q+q^2/3\ge9/4$. For $q\ge0$, the seed is at or above $R\ge1$ and $f'(R)=2R^2+1/R\ge2$. Since $f'$ increases on positive arguments, $f'\ge2$ between the seed and the root. The mean value theorem gives $|x_0-R|\le4/27$.

For a Newton update $N(x)=x-f(x)/f'(x)$, factor the residual exactly:

$$N(x)-R=\frac{(x-R)^2(2x+R)}{3x^2-q}.$$

The first step is therefore at or above the root. If the seed was below it, the first correction has magnitude at most $4/27$ and $x_1\le1+4/27<5/3$. From above the iterates decrease toward $R$ and never cross below it. Throughout, $f'\ge2$ and $2x+R\le5$, hence $|x_{k+1}-R|\le(5/2)|x_k-R|^2$. Induction gives the explicit real-arithmetic bound

$$|x_k-R|\le\frac{2}{5}\left(\frac{10}{27}\right)^{2^k}.$$

The code is the shifted version of this iteration, not a solver that forms $1+q/3$ as its initial binary64 root estimate. With $u=x-1$ it solves $u^3+3u^2+(3-q)u-q=0$ starting from $q/3$, takes at most twelve updates (stopping on an unchanged iterate), then uses `ln_1p(u)`. This keeps tiny nonzero displacements visible even when the corresponding factor rounds to unity. The reciprocal branch negates the **same computed log** rather than running a second root solve.

## What it does not say

The Newton bound uses exact operations. It is not an all-input ULP guarantee for the shifted binary64 polynomial, derivative, `ln_1p` or `exp`. Very small nonzero charges can still vanish through underflow. Negating a computed log is exact; exponentiating both logs and multiplying the rounded factors need not give exactly one. The five sampled charges are optional coordinates, not transition probabilities, optimal policy settings or a claim to mathematical priority.

## Pinned by

[`cubic_projects_all_valid_charges_to_the_positive_root`](../../src/tests.rs) actually checks **4,001** charges $i/1000$ for integers $-2000\le i\le2000$, not every binary64 value: forward factors are within $7\times10^{-16}$ of its independent bisection midpoint and reciprocal logs equal the forward log's inverse. It also checks invalid inputs, both labels at zero, and $q=\pm10^{-300}$ where `factor()` gives one but the computed log is nonzero. The [module doctest](../../src/cubic.rs) distinguishes reciprocal charge $-1$ from forward charge $+1$. The [higher-order chart study](../research/handbook/scales.md#beyond-cubic-stations-a-chart-not-another-scalar-action) explains which parts survive changing the polynomial order.
