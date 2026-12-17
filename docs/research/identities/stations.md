# The family and its stations

## The five stations make nine factors, and who is whose inverse

Read **across a row** to undo a step. For the positive root $r$ of
$r^3=1+qr$, the charge $q=r^2-1/r$ increases strictly from $-\infty$
to $+\infty$. This gives one factor per charge. The backward factor
$s=1/r$ solves $s^3+qs^2=1$, not the forward equation at $-q$ unless
$q=0$. At charge two the inverse is 0.618034, not 0.453398.

| Charge | Forward | Backward | Named factor |
|---:|---:|---:|---|
| +2 | 1.618034 | 0.618034 | golden forward |
| +1 | 1.324718 | 0.754878 | plastic forward |
| 0 | 1.000000 | 1.000000 | unity in both directions |
| -1 | 0.682328 | 1.465571 | supergolden backward |
| -2 | 0.453398 | 2.205569 | supersilver backward |

The [replay](README.md) checks [`CubicStep`](../../../src/cubic.rs)
against a separate root calculation. See the [solver bound](../../proofs/cubic.md)
and [inverse rule](../handbook/transport.md#which-inverse-does-the-family-supply).
Supergolden satisfies $s-1=s^{-2}$ but $s+1$ has exponent about 2.3609.
Supersilver satisfies $s-2=s^{-2}$, neither half of the
[unit rule](numbers.md#one-unit-up-and-one-unit-down-are-both-whole-powers).

## What charges of three would add, and why the range stops at two

`CubicStep::new` accepts $[-2,2]$. Including both directions, the continuous
range runs from 0.453398 to 2.205569 (rounded). At $+3$ both 1.879385
and 0.532089 are already inside it. At $-3$ both 0.322185 and 3.103803
extend it. [Ordered lookup](../handbook/lookup.md#do-the-third-charges-buy-a-better-lookup)
did not justify widening the dial. The $+3$ root is $2\cos20^\circ$ by
[Viète's triple angle](https://archive.org/details/bub_gb_25iHrtJpy9oC);
it also appears at a [four-tick delay](turns.md#a-loop-steering-from-a-late-reading-has-a-strict-upper-limit-on-its-push).

Rounding 15 times the five forward factors in increasing order gives
7, 10, 15, 20 or 24 spare workers. [Finer choices](../recursive/live/kept.md#do-the-cubic-factors-cost-less)
lowered some bills but raised each stream set's total. Nor did a
[golden/plastic growth and release pair](../recursive/restraint.md#do-the-plastic-and-golden-limits-hold-on-days-they-were-not-chosen-from)
win any tested case when selected the day before.

## How the other two solutions move a point

For roots $r,u,v$ the constant term gives $ruv=1$, so $uv=1/r$.
The replay checks all five products. At plastic, $u=\bar v$:
radius scales by $\rho^{-1/2}$, oriented area by $\rho^{-1}$ and the
real eigenline by $\rho$. This preserves oriented volume, **not energy**,
without mixing plane and line. A [transpose then a forward step](../phase/README.md#what-turns-when-plastic-takes-two-steps)
has a unit singular value; two forward steps do not.

The [scaled half-turn radius](../cameras/paired-turns.md#what-do-the-scaled-orbits-measure)
$r/\sqrt{1+r}$ equals $\sqrt{uv}$ exactly when $r^3=1+r$, hence only
at $q=1$. Both print as 0.868836962.

**Direction after discarding length.** The pair grows for $q<0$, turns
by opposite thirds at zero, and shrinks for $0<q<(27/4)^{1/3}$.
At that discriminant boundary it meets on the negative axis;
[beyond it](../cameras/algebra-atlas.md#what-do-the-other-two-roots-do-at-each-charge)
both signs alternate. At golden, $-1$ and $-\varphi^{-1}$ have direction
period two, but only the first preserves length.

Plastic never returns or exactly reverses. Its irreducible cubic has
discriminant $-23$, so [all root permutations](https://kconrad.math.uconn.edu/blurbs/galoistheory/cubicquartic.pdf)
act on the splitting field. If $u^k=\bar u^k$ for $k>0$, swapping $u$
and $\rho$ while fixing $\bar u$ gives $\rho^k=\bar u^k$, impossible
by magnitude. The closest return among steps 1–2,000 at
$139.671923192^\circ$ per step misses by $0.038055913^\circ$ at step 183.
That search is not the [proof](../cameras/paired-turns.md#why-storing-the-winding-integer-matters).

**Which reading is integral?** Neither growing root has a positive power
equal to an integer $N$: taking absolute norms in degree $d$ would give
$N^d=1$. Sum over the algebraic conjugates instead:

| Base | Integer trace | Initial values |
|---|---|---|
| Golden | $L_n=L_{n-1}+L_{n-2}$ | $2,1$ |
| Plastic | $P_n=P_{n-2}+P_{n-3}$ | $3,0,2$ |

The extra cubic root $-1$ is **not** a golden conjugate.
The [Lucas and Perrin](../handbook/arithmetic.md#arithmetic) traces
approach their growing powers in absolute error because the other
conjugates decay. Error need not decrease: $\rho^7\approx 7.159191247$
has trace 7, while $\rho^8\approx9.483909204$ has trace 10, not the
nearest integer. [Pisot boundaries](../handbook/scales.md#pisot)

[All annotated identities](README.md)
