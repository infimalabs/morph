# Which third does the pump return?

A supplied constant $h$ defines a rest by $x^3+bx=h$ at [drive](../../../math/pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q=-b$. A third is not a uniquely labeled phase merely because it solves that equation.

## Classical identities, not new pump operations

Put $x=z+p/z$. Cubing the sum and subtracting $3px$ leaves $z^3+p^3/z^3$. This one cancellation explains the different thirds:

| Charge | Supply | Read from a rest |
|---|---|---|
| +3 | $h=2\cos A$ | $x=2\cos((A+2\pi j)/3)$. The three branch labels $j=0,1,2$ give the same tripled trace. Arccos recovers an unsigned angle, not a winding or an orientation. |
| −3 | A positive stretch $s$, encoded as $h=s-1/s$ | $x=2\sinh(\operatorname{asinh}(h/2)/3)$. Decode the positive scale as $(x+\sqrt{x^2+4})/2=\sqrt[3]s$. At stretch 8 the rest is 1.5; the decoded scale is 2. |
| 0 | $h$ directly | The unique real cube root of $h$. No angle or reciprocal pair required. |

For $q=3$ use $p=1$, $|z|=1$; for $q=-3$ use $p=-1$, $z>0$. At $q=3,h=1$, the three traces at 20°, 100°, and 140° all triple to 1. The unsimplified Newton denominator is zero at $x=\pm1$; a formula for the roots is not a promise that a particular start converges.

Doubling $D(x)=x^2-2$ and tripling $T(x)=x^3-3x$ commute: expansion of either composition gives $x^6-6x^4+9x^2-2$. On the three roots at $h=1$, negating $D$ gives a [permutation of rests](../root-cycle.md), not a sequence of Newton ticks.
