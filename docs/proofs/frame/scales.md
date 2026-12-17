# Decode step counts or approximate a target scale?

## Can a measured product identify two step counts?

Let $\phi$ and $\rho$ be the positive roots of $x^2=x+1$ and $x^3=x+1$. Write $G=\ln\phi$, $P=\ln\rho$. With a known unit anchor, the log magnitude of $\phi^a\rho^b$ is $x=aG+bP$. [Multiplicative independence](https://github.com/infimalabs/morph/blob/HEAD/docs/math/scale.md#why-the-powers-meet-only-at-one) gives exact uniqueness of the signed counts, **not a minimum measurement spacing**: $G/P$ is irrational, and integer multiples modulo one can come arbitrarily close. Neither the scalar nor the two-port reading below records step order.

The checkout's [`frame_rulers --spacing` replay](https://github.com/infimalabs/morph/blob/HEAD/docs/math/scale.md#replay-the-sixteen-step-box) [enumerates](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/spacing.rs) all nonzero exponent differences up to sign for $|a|,|b|\le K$ at $K=4,16,64$. Each row identifies two legal count pairs and certifies their log gap $d$ is smaller than every competing difference (up to sign). At absolute log error **strictly below** $d/2$ their observation intervals, and all others in that box, are disjoint. At $d/2$ the midpoint belongs to both. The calculation brackets each log using integer Taylor bounds on the exponential and the root’s defining polynomial; rounded floating comparisons do not select the winner.

For every integer $K\ge1$ the winning difference is $(q,-p)$ for the last convergent $p/q$ of $G/P$ with $p\le2K$. Apply best approximation of the second kind to the reciprocal $P/G$: $q/p$ has denominator $p$, and $q\le p$ fits the other bound too (**cited**: Khinchin, *Continued Fractions*, §6). Thus $G/(p+p')<d=G|q-pP/G|<G/p'$, where $p'$ is the next numerator; the census asserts the convergent in each box.

If the reader **also has** the magnitude under golden conjugation fixing plastic, its second log is $y=-aG+bP$. Round $(x-y)/(2G)$ and $(x+y)/(2P)$ to the nearest integers to decode. For a difference $(i,j)$ the larger absolute reading difference is $\max(|iG+jP|,|-iG+jP|)=|i|G+|j|P$. Thus the minimum is $P$, independent of box size for any box containing adjacent plastic counts. Errors strictly below $P/2$ in each port give a unique decode; at the boundary $(P/2,P/2)$ fits both $(0,0)$ and $(0,1)$. This is ordinary two-row linear decoding; the command compares it with a direct nearest-row search. Rereading the first port does not supply the second. If commands are already logged, keeping two signed counters needs neither port. This bounds measurement error, not the cost of acquiring a conjugate; it adds no kernel API.

## Can a pair of powers approximate a scale chosen later?

The checkout's [`frame_rulers --cover` replay](https://github.com/infimalabs/morph/blob/HEAD/docs/math/scale.md#replay-the-sixteen-step-box)
compares all signed exponent pairs in `[-K,K]²` on target **natural logs in
[-1,1]**. Independence gives a dense additive subgroup of the real line with
unbounded signed exponents, not a uniform finite grid. The primitive is nearest
representable log scale. Its covering radius bounds error for **every target**;
half the minimum packing gap instead bounds noise for recovering an **existing
code**, strictly below the midpoint tie. Neither recovers step order.

| K | bits for two signed indices | golden/plastic cover / gap | 3/2 generators cover / gap | log fixed-point cover |
|---:|---:|---:|---:|---:|
| 4 | 8 | .040594 / .037638 | .084950 / .052116 | .003922 |
| 16 | 12 | .015863 / .005912 | .026058 / .013551 | .000244 |
| 64 | 16 | .002956 / .002165 | .006776 / .002088 | .00001526 |

The program prints outward integer brackets; the table rounds their centers.
Sort the log-bracket midpoints, take the smallest spacing over the whole box,
and examine each adjacent midpoint clipped to the target interval for the worst
nearest error. A perturbation of at most ε per code moves any nearest distance
by at most ε and a pairwise gap by at most 2ε. Even the lower radius bounds
exceed the uniform log-grid radius `1/(2^bits−1)` (both endpoints included).
The grid uses every bit pattern for this target interval; exponent pairs also
represent values outside it and leave some index codes unused. Fixed point
wins **this approximation question**, not exact algebra or unbounded range.

The common continued-fraction digits of both rational log-bracket endpoints
are `[1;1,2,2,6,2]` for ln φ / ln ρ and `[1;1,1,2,2,3,1,5]` for ln 3 / ln 2,
through the first numerator above 128. A large next quotient makes the previous
convergent unusually close: the 6 after 12/7 gives the φ⁷ versus ρ¹²
near-collision, the packing gap at K=16. The digits fix the packing gap, not
the whole covering radius: the target interval and which translates fit the
exponent box also matter. At K=16 the two radii are 2.68 and 1.92 times their
respective packing gaps; at K=64 they are 1.37 and 3.24.

**What exponent storage buys instead.** Multiplying two monomials adds their
exponent pairs; inverting one negates both, for either system if the result
fits. In an *expanded* six-integer register a golden step uses three sums and
a permutation, a plastic step two sums and a permutation; undo uses subtraction
and stays integral. Negative powers of 2 or 3 generally need a denominator
when expanded. This is a capability, not a conversion or timing win.

The [complete solution of `u+v=1` in units](https://github.com/infimalabs/morph/blob/HEAD/docs/research/handbook/arithmetic.md#how-many-ways-can-two-powers-make-one)
gives exactly one pure golden carry `1+x=x²`, and two pure plastic carries
`1+x=x³`, `1+x⁴=x⁵`. Every signed or inverted two-unit identity rearranges one
of them. These counts normalize by a common power and do **not** classify
arbitrary mixed φ/ρ sums. For 2 and 3 together,
clear denominators and common factors. The resulting three smooth integers
in `a+b=c` are pairwise coprime, so at least one is 1. The consecutive smooth
pairs are (1,2), (2,3), (3,4), (8,9): apart from 1 they must be pure powers
of different primes. For odd m, `3^m−1` is twice an odd number; for even m,
its two factors `3^(m/2)±1` can both be powers of two only at 2 and 4.
`3^m+1` is 2 or 4 modulo 8. Thus all four carries are exact, none gives
general addition in exponent form, and no detector is implicit in these identities.
