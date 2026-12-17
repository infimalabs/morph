# The two numbers

## One unit up and one unit down are both whole powers

For real $r>1$, only golden $\varphi\approx 1.6180339887$ and plastic
$\rho\approx 1.3247179572$ satisfy **both** equations with integer exponents:

| Base | $r+1=r^n$ | $r-1=r^{-\ell}$ |
|---|---|---|
| Golden | $\varphi^2$ | $\varphi^{-1}$ |
| Plastic | $\rho^3$ | $\rho^{-4}$ |

This is the [morphic-number theorem of Aarts, Fokkink and Kruijtzer](https://www.nieuwarchief.nl/serie5/pdf/naw5-2001-02-1-056.pdf).
[Rational exponents](../handbook/arithmetic.md#can-finer-marks-add-a-third-scale)
add no bases; real exponents admit every $1<r<2$. The
[complex extension](../phase/morphic-numbers.md) uses [Selmer](https://doi.org/10.7146/math.scand.a-10478).

## The rule has an adding half and a subtracting half

Multiply by $r^a$ to see when the sum or difference of adjacent powers is
another power. Divide instead to get two cuts of one:

$$
1=r^{1-n}+r^{-n},\qquad 1=r^{-1}+r^{-(\ell+1)}.
$$

Golden gives the same pair twice. Plastic gives $\rho^{-2}+\rho^{-3}$
and $\rho^{-1}+\rho^{-5}$. With the larger part on the same side,
switching cuts moves $\rho^{-1}-\rho^{-2}=\rho^{-6}\approx 0.1850373752$
across the boundary. [`split::shares`](../../../src/split.rs) takes the odds;
neither the identity nor the library chooses the cut.

The [norm bound](../handbook/arithmetic.md#how-many-ways-can-two-powers-make-one)
makes the replay's search exhaustive for these bases. The three pairs above
exhaust positive power splits up to order. With signed powers, $u$ and
$1-u$ can both be units in 6 ways for golden and 12 for plastic, forming
one and two orbits under complement and inversion. Clearing denominators
gives the only [plastic trinomial carries](../../math/ladder/star.md#plastics-quintic-adds-only-a-sixth-turn)
with coefficients $\pm1$ and nonzero constant, not a restriction on longer laws.

## Three different "ones" that are easy to merge

Only the primes two and three differ by one: one neighbor must be even.
But [every integer $n\ge2$](https://www.heldermann.de/JGG/JGG13/JGG132/jgg13014.htm)
gives one root above one of $r^n=r+1$, hence a split into neighboring powers.
At degrees four and five the exponents of $r-1$ are about $-7.5742$ and
$-11.5577$. Conversely doubling satisfies subtraction alone ($\ell=0$).
It is the **second power requirement**, not the prime gap or the split,
that selects the pair. [Proof and families](../handbook/arithmetic.md#arithmetic)

## A step of one is a mark, a dimension or a degree

- **One mark** increments $a$. The difference is $(r-1)r^a$;
  multiplying both rules gives $r^2-1=r^{n-\ell}$, with exponent $1$ or $-1$.
  Neither is the derivative $r^a\log r$, proportional to $r^a$ for every base.
- **One dimension** separates a ball's bulk, proportional to $R^d$, from
  its [radial derivative](https://mathworld.wolfram.com/Hypersphere.html).
  In [projection](ball.md#each-dimension-adds-half-a-power-so-skin-and-bulk-sit-two-dimensions-apart)
  one dimension adds only half a power.
- **Degree** counts independent rational coordinates, not steps or spatial axes.
  Golden needs two, plastic three. Their fields intersect in the rationals
  since the intersection degree divides both. Thus $\varphi^a=\rho^b$
  for integers $a,b$ forces $a=b=0$: the golden conjugate has reciprocal
  magnitude, so no nonzero power can be rational.

Consequently the log ratio is irrational. Forward and backward steps reach
each scale at most once by net counts, yet come arbitrarily close to every
positive scale by [irrational rotation](https://en.wikipedia.org/wiki/Equidistribution_theorem).
For exponents 1–60 the closest log match gives
$\varphi^7/\rho^{12}\approx0.9941053257$, not equality.
[What this does to the spectrum](../handbook/arithmetic.md#combining-the-two-scales)

### A whole power is a whole-number amount of a few fixed lengths

The [Fibonacci](https://oeis.org/A000045) and [Padovan](https://oeis.org/A000931)
recurrences give $\varphi^5=5\varphi+3$ and $\rho^7=2\rho^2+2\rho+1$.
[Six integer coefficients](../recursive/six/parts.md) suffice together:
$1,\rho,\rho^2$ and their golden multiples. Both bases are units, so backward
steps stay integral. Arbitrary fractional steps need not.

### Subtraction cancels a shared error; a gap of one recovers the level directly

At level 7 with common offset 5, widths 2 and 3 read 19 and 26.
Widths 2 and 5 read 19 and 40. Both differences cancel the offset,
but the second leaves $21=3\cdot7$. [Only adjacent widths](../recursive/six/parts.md#what-does-the-gap-between-two-and-three-buy)
recover the level by subtraction alone. Other integer combinations use
[Bézout's identity](https://mathworld.wolfram.com/BezoutsIdentity.html).
[Unshared errors](../recursive/six/parts.md#can-the-difference-tell-a-real-step-from-a-change-in-the-meter)
can favor a wider gap.

### Plastic is the least Pisot number; golden is the first limit point

The [Pisot results](../handbook/scales.md#pisot) concern algebraic integers
above one whose other conjugates lie strictly inside the unit circle.
The largest distances to integers over powers 31–40 are 0.000000 (rounded)
for golden, 0.025217 for plastic and 0.411151 for three halves.
That window proves neither extremum.

## Compose odds or swap the two shares

For odds $x>0$, the first share minus the second is
$M(x)=(x-1)/(x+1)=\tanh((\log x)/2)$. Reciprocation swaps the shares and
negates $M$. For either two-sided base, division gives
$M(r)=r^{-(n+\ell)}$: $\varphi^{-3}$ or $\rho^{-7}$.
By the [hyperbolic addition law](https://dlmf.nist.gov/4.35),

$$M(xy)=\frac{M(x)+M(y)}{1+M(x)M(y)}.$$

[`split::margin` and `split::from_margin`](../../../src/split.rs) use the full
margin. Golden then plastic combines $+0.236068$ and $+0.139681$ to
$+0.363754$ (rounded). For the [centered share](../handbook/scales.md#reading-and-composing-a-centered-split)
$h=M/2$, the denominator becomes $1+4h(x)h(y)$. Halve the cutoff too:
the exact decision is unchanged, but rounding may hide the sign.
[Centering a tie](../handbook/scales.md#does-a-centered-tie-buy-anything-on-the-next-request)
helped only some demand patterns; it does not improve integer precision.

[All annotated identities](README.md)
