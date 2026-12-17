# Scale: how two coarse moves give a fine adjustment

Start at size 1. Increase it seven times by golden, then decrease it twelve times by plastic. You land at about **0.9941**. The two large moves nearly cancel. Run them backward and you get a small increase; do that twice and you reach about **1.0119**, close to a requested 1.01. The question is whether adjustments can get arbitrarily fine, not whether this particular one is fine enough.

## Why the powers meet only at one

Let $\phi>1$ solve $x^2=x+1$ and $\rho>1$ solve $x^3=x+1$. The polynomials have no rational root (test $\pm1$), so their fields have degrees two and three. The degree of their intersection divides both by the tower law: the only common field elements are rational numbers. Both roots and their inverses are algebraic integers: $\phi^{-1}=\phi-1$ and $\rho^{-1}=\rho^2-1$. Hence if $\phi^m=\rho^n$, the common value **and its inverse** are rational integers. A positive integer with integer inverse is 1; since both roots exceed 1, $m=n=0$.

**What this buys.** Each exact product $\phi^a\rho^b$ has just one pair of signed integer counts: divide two purported representations to get a forbidden coincidence. It does not record the order of the operations. Multiplying such products adds their counts, and undoing a product negates them. Count addition works for *any* generators; independence makes the labels unique, and being algebraic units keeps the expanded inverse integral. None of these statements requires the sum of two powers to be a power.

## Why there is no last gap

On a log ruler the two moves have lengths $G=\ln\phi$ and $P=\ln\rho$. A product becomes $aG+bP$. The ratio $G/P$ is irrational, since a rational ratio would give equal nontrivial powers. Split a strip of length $P$ into $N$ equal bins. Place $0,G,2G,\ldots,NG$ on it, wrapping each point modulo $P$. Two land in the same bin. Their difference, after subtracting whole lengths $P$ and choosing its sign, is a legal step $0<\delta<P/N$. It is **not zero** by independence. For any requested log size $x$, the nearest integer multiple of $\delta$ lies within $\delta/2$ of $x$. Exponentiating gives a multiplicative error factor at most $e^{\delta/2}$ in either direction.

This is density **on the positive real line**: every open interval contains a product. There are still only countably many products, of zero length and zero area. With only nonnegative exponents, any bounded interval contains only finitely many, because both moves increase size. With commensurate moves such as $2$ and $4$, even signed exponents give just $2^{\mathbb Z}$. With $2$ and $3$, unique prime factorization gives the same density argument as above. Density is not a privilege of the morphic identities.

A different experiment reads two phases: $n\mapsto(nu\bmod 1,nv\bmod 1)$. Its orbit is dense on the *two-dimensional torus* if $1,u,v$ are rationally independent ([Kronecker's theorem](https://doi.org/10.1016/j.indag.2016.02.002)). The two recorded coordinates and the three-way independence condition are extra hypotheses. Even this dense orbit is countable; it visits every open patch, not every point. A single positive product does not become a surface just because its address has two integers.

## Approximate a target, or decode a measurement?

For $|a|,|b|\le K$, let $S_K=\{aG+bP\}$. To **approximate**, use the nearest point to $x$; the worst error over a target interval $I$ is $\sup_{x\in I}\min_{s\in S_K}|x-s|$. To **decode** an unknown member of $S_K$ from one noisy log, the worst-case error must be strictly below half the *smallest* separation between distinct points. At equality the midpoint fits both. Close pairs help make tiny moves but make poor identifiers.

At $K=16$, on $I=[-1,1]$, the [covering calculation](../../examples/frame_rulers/cover.rs) gives worst log error about 0.01586 and minimum separation about 0.00591. A uniform log grid using the same 12 bits covers the interval within $1/4095\approx0.000244$: it wins this finite-resolution problem. An independent observation can change decoding: if a second port measures magnitude under golden conjugation, the two logs are $x=aG+bP$, $y=-aG+bP$. Now differences and sums recover $a,b$ separately. The minimum joint separation in maximum norm is $P$, since $\max(|iG+jP|,|-iG+jP|)=|i|G+|j|P$. One scalar read cannot supply its conjugate. [Spacing calculation](../../examples/frame_rulers/spacing.rs) · [derivation](../proofs/frame/scales.md#can-a-measured-product-identify-two-step-counts).

### Replay the sixteen-step box

The checkout commands print outward bounds for the scalar gap and for coverage on $[-1,1]$, not rounded comparisons.

`cargo run --locked --offline --release --features experimental --example frame_rulers -- --spacing`

```text run=1 from="box ±16:"
box ±16: [-16, 16] vs [-9, 4]; scalar gap in [591203, 591222]/100000000; midpoint ambiguous at half that gap
```

`cargo run --locked --offline --release --features experimental --example frame_rulers -- --cover`

```text run=2 from="K=16 golden-plastic:"
K=16 golden-plastic: radius [6345031,6345159], packing [2364722,2364978] / 400000000; 12-bit log fixed point radius 1/4095
```

## Three actions of the same scale

Put $g=e^\ell>0$. Adding real log moves composes positive gains; negation gives the inverse. These actions work for **any** positive gain:

| Input | Action | What the inverse needs |
|---|---|---|
| Signed quantity $v$ | $v\mapsto gv$; preserves sign and zero. | Divide by $g$ in the same unit. |
| First share $0<p<1$ | Multiply its odds $o=p/(1-p)$ by $g$, giving $p'=go/(1+go)$. | Divide the new odds by $g$. Log odds $x=\ln o$ and margin $m=2p-1=\tanh(x/2)$ convert by $x=\ln[(1+m)/(1-m)]$ for $|m|<1$. Normalizing loses the total weight. |
| Cut $0\le t\le1$ | $T_g(t)=1-(1-t)^g$ when the **remaining fraction** follows a power law. | Apply $T_{1/g}$: $(1-T_g(t))^{1/g}=1-t$. Both endpoints stay fixed. |

At $g=2$, half the whole tilts to $2/3$ as an odds share but moves to $3/4$ as a complementary cut. Neither action by itself allocates whole slots. The real inverses also need not survive storage: at $g=64$ the half-cut maps to $1-2^{-64}$, rounding to 1 in binary64, indistinguishable from an original 1. [Scale](../proofs/ratio.md) · [share and margin](../proofs/split.md) · [transport](../proofs/cut.md) · [allocating whole slots](partitions.md#divide-once-round-the-boundaries).

### Can a fractional power decide a whole grant?

Halfway from the [plastic tree](ladder/star.md#what-happens-if-one-arm-never-sends-the-tip-back) to the chosen odds $125:387$ from the [grouped weights example](partitions.md#when-does-grouping-hide-rounding-or-movement), the first part gets **38 of 96** if we blend log odds, **39** if we average shares. The budget 96 is a choice.

The tree gives odds $\rho^{-2}/\rho^{-3}=\rho$. Scaling both branches equally changes nothing. Instead multiply the first weight relative to the second by $(125/(387\rho))^t$. This changes the readout, not the clock. At progress $t=p/q$ for integers $0\le p\le q$, $q>0$, the odds $o$ satisfy
$$o^q=\rho^{q-p}(125/387)^p.$$

For any rational cut $0<c<1$, compare this with $(c/(1-c))^q$ to test whether $o/(1+o)>c$. Clear positive denominators in the difference and reduce by $\rho^3=\rho+1$. No fractional root is needed. The powers and subtraction can exhaust `i128`, but once the difference fits, [`Plastic::signum`](../proofs/weights.md#the-sign-of-a-plastic-integer) decides its sign exactly, including zero, even if its [integer norm](recurrences/rulers.md#plastics-cubic-cassini-identity) would overflow.

At $t=1/2$, $13/10<\rho<4/3$ gives
$$ (75/117)^2 < 125\rho/387 < (77/115)^2. $$
These are the odds squared at the [rounding boundaries](partitions.md#divide-once-round-the-boundaries) $37.5/96$ and $38.5/96$. The same bounds put the direct average $48(\rho/(1+\rho)+125/512)$ between $38.5$ and $39.5$. At the $125:387$ endpoint, 256 units give $62.5$, which rounds to even at 62.

## A flat round trip, a rebalanced account

A price that returns does not return everything that was marked against it. Take one risky asset and cash at a fixed price. Start with marked wealth 1, a fraction $w\in[0,1]$ of it risky; holdings stay nonnegative and nothing is borrowed. The quote moves by $m>0$, then by $1/m$. This is an accounting identity, not a forecast or investment advice, and it does not claim that prices follow any pump.

| Record | After $m$ | After $1/m$ |
|---|---|---|
| Price | $m$ | $1$ |
| Buy-and-hold wealth | $1-w+wm$ | $1$ |
| Rebalanced wealth, fee-free | $1-w+wm$ | $1+w(1-w)(\sqrt m-1/\sqrt m)^2$ |

**The one trade.** At the midpoint, rebalance so the risky notional is $w$ times the pre-fee wealth. Fund it from cash, and charge one proportional fee $c$ on the notional actually traded, paid from cash. Marks cost nothing, and there is no trade at the start or the end. The traded notional is $w(1-w)|m-1|$, so the final wealth is

$$1+w(1-w)\,(m+m^{-1}-2)-c\,w(1-w)\,|m-1|.$$

The cash left after the trade is $(1-w)(1-w+wm-c\,w|m-1|)$; a fee that would make it negative is refused. Off neutral the fee-free excess is largest exactly at $w=1/2$. At $w\in\{0,1\}$ or $m=1$ nothing trades. When something trades, the fee breaks even exactly at $c=|1-1/m|$.

**Worked example.** At $w=1/2$, $m=5/4$, the account sells $1/16$ of notional, holds cash $9/16$ and ends at $81/80$; the fee $1/5$ brings it back to exactly 1. Reverse the order, $m=4/5$ then $5/4$: the price record and the fee-free $81/80$ are unchanged. But it buys $1/20$, holds cash $9/20$ and breaks even at fee $1/4$. The two final prices cannot tell the orders apart; the midpoint price, the cash or the traded notional can.

**No guarantee.** The identity needs the price to return. On a rising path $1\to2\to4$ at $w=1/2$, rebalancing ends at $9/4$ against buy-and-hold's $5/2$. On a falling path $1\to1/2\to1/4$ it ends at $9/16$, below 1. [Independent marks of units and cash](../../examples/frame_rulers/round_trip.rs): `cargo test --locked --features experimental --example frame_rulers round_trip`.
