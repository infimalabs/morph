# Cut transport: move the cut without changing its whole

## CORE.CUT

**Interface.** Supply a dimensionless cut $t$ in $[0,1]$ (for example one share from CORE.SPLIT) and a CORE.SCALE log $l$ (optionally from CORE.CUBIC). The output is a cut in the target measure, not evidence that the measures are related by this law. CORE.WEIGHTS accepts ordered weights, not arbitrary transported cut positions.

**Geometric proof.** In the real $(1,1)$ plane set $B=e_+e_-$ and $n=e_+-e_-$. For $t<1$ encode the cut as $s n$ with $s=-\ln(1-t)$, a nonnegative dimensionless coordinate. The even rotor $R(l)=\exp(lB/2)$ and its reverse sandwich this grade-one vector to $s e^l n$ by $Bn=n$, $nB=-n$. Read a coefficient $z$ as $1-e^{-z}$: the transported cut is $1-(1-t)^{\exp(l)}$. Thus the reverse rotor recovers **every real** interior cut; $t=1$ is a fixed limit, not a finite vector, and $t=0$ encodes zero. The caller supplies the scale. Neither transcendental evaluation nor binary64 rounding is an algebraic action. `a_ratio_acts_on_a_cut_position` exhibits the rounded fiber: at power 64, both $1/2$ and 1 read as 1; the reciprocal returns 1 for both.

`cargo run --example kernel_table` compares the [transported half-cut](../../examples/kernel_table.rs) to its independent reference on ten station rows with absolute error below $5\times10^{-14}$. The [public scale example](../../examples/scale_cards.rs) prints all six readings.

## Statement

For finite real $g>0$, [`cut::transport`](../../src/cut.rs) models $T_g(x)=1-(1-x)^g$ on $[0,1]$. It is an increasing bijection fixing both endpoints. Use this map **when the remaining fraction in the second measure is the first remaining fraction raised to $g$**; one measured share alone does not establish that relationship.

## Proof

Set $s=1-x$. On the remaining share the map is just $s\mapsto s^g$, increasing from zero to one. Reflecting both input and output preserves monotonicity and endpoints. Two moves multiply powers because $(s^g)^h=s^{gh}$, hence $T_h\circ T_g=T_{gh}$, $T_1(x)=x$, and $T_{1/g}$ is the inverse. This proves the action used in the [log-scale contract](ratio.md). For subdivision, $T_{g^a}\circ T_{g^b}=T_{g^{a+b}}$. No probability assumption is needed.

For an interior input the equivalent formula $-\operatorname{expm1}(g\operatorname{log1p}(-x))$ avoids forming `1−x` directly near zero. The code first rejects invalid cuts; it returns valid endpoints and identity cuts directly, even if an endpoint's power cannot be materialized as a binary64 factor. Other inputs require a materializable positive finite factor.

For steps on alternating sides, [`cut::Chain`](../../src/cut.rs) composes each consecutive same-side run **before** taking its requested fraction. A reflected run is $1-T_g(1-x)=x^g$; it acts directly on $x$, even when binary64 rounds $1-x$ to one. The empty chain fixes every valid cut. Its `shape` reading compares only the quarter and three-quarter cuts, with absolute displacements below $10^{-12}$ treated as stationary; a refused reading has no shape.

## Which replies may be combined?

Two replicas each hold shards A and B. Start all four reads together. Give each read the same deadline curve $p=F(d)=P(X≤d)$ for read time $X$ and assume independent times. Combine **probabilities at the same deadline**, from the leaves up: take the first of $n$ replies with `(power, false)` since all must miss to miss, or require all with `(power, true)` since all must hit to hit. Use `LogScale::from_factor(n as f64)` for the count and `elapsed = 1`. Fractional progress is not a number of requests.

| Allowed result | Chance of finishing by $d$ | At $F(d)=1/2$ |
|---|---|---|
| Fastest A and fastest B, even across replicas | $T_2(p)^2$ | $9/16$ |
| Both shards from the same replica | $T_2(p^2)$ | $7/16$ |

The difference $2p^2(1-p)^2$ counts the two ways that only opposite corners of the two-by-two table reply in time. Accepting them requires compatible versions. With the same four launches and no extra merge time, only the first plan clears a 55% target at this deadline. For another target, reverse the steps and invert each power to get the required single-read probability. Find the first deadline whose curve reaches it; a jump need not hit it exactly.

With a common delay all four arrive together: the same marginal curve now gives $p$ for both plans. Keep the joint times and replay the actual minima and maxima if delays are coupled. Sequential calls need sums of times instead. Run the [example and exhaustive comparison](../../src/cut.rs) with `cargo test --doc cut::Chain` and `cargo test --lib parallel_deadlines_match_joint_completions`.

## What it does not say

The binary64 map need not be injective. At $g=64$, $x=1/2$, the real answer $1-2^{-64}$ rounds to one; applying the reciprocal power to one leaves one. A finite log is not necessarily a finite positive exponentiated factor; an interior call can return `None`. No global floating-point error bound follows from the real action law. Nor does this power family replace measured counts or legal text boundaries. For where it is physically appropriate, see the [recursive conditioning experiments](../research/recursive/conditioning.md).

## Pinned by

[`a_ratio_acts_on_a_cut_position`](../../src/tests.rs) checks inversion, composition and half-step subdivision with absolute tolerance $10^{-13}$ on cuts $k/64$, $0\le k\le64$, for the named ratios. It separately tests monotonicity on $k/1000$, endpoints, invalid inputs, an interior cut of $10^{-300}$ and saturation at power 64. These are finite-domain numerical checks, not a claim of exact binary64 inversion.