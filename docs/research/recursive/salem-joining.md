# A Salem rule as a joining rule: it keeps, it does not steady

A **joining rule** makes each new size from earlier ones. Three are compared, oldest size first in every window.

| Rule | Next size | Growth per tick |
|---|---|---:|
| Short plastic | two back plus three back | 1.3247 |
| Long plastic | one back plus five back | 1.3247 |
| Salem | one, two and three back, **minus** four back | 1.7221 |

A **Salem number** is a growth factor above one whose rule has, besides that factor and its inverse, only pure turns. [Salem ladders](../phase/salem/ladders.md) builds the family from the plastic and golden rules, lists the numbers the two families share, and [spins and scales a point](../phase/salem/ladders.md#a-shared-quartic-that-spins-and-scales-a-point) with this same rule. This note asks what the rule does to stored integers.

## Where the rule comes from, and what degree five adds

Delay the plastic rule two ticks and add its mirror image. The result has degree five: $x^5-2x^3-2x^2+1$. The command multiplies out and confirms that it equals $(x+1)(x^4-x^3-x^2-x+1)$. The factor $x+1$ is a sign that flips every tick. **Degree five therefore adds only a flip.** The part that grows and turns has degree four.

Is there a slower one of degree four? Write $z=x+1/x$. A degree four Salem rule is then $z^2-sz+p$ with whole $s$ and $p$, one solution above 2 and the other strictly between −2 and 2, neither rational. A rule growing no faster than 1.722084 has its larger solution at most 2.302776, which confines $s$ to 1..4 and $p$ to −4..4. Of those 36 pairs 15 qualify, and the slowest is $s=1$, $p=-3$: growth **1.722084**, this rule.

## One integer sequence, two motions

Put $t=x+x^{-1}$. The two solutions of $t^2-t-3=0$ are $(1\pm\sqrt{13})/2$. Multiplying the quadratics $x^2-tx+1$ recovers the reciprocal quartic. Applying one quadratic in the shift annihilates its own modes and leaves the other pair.

## Does it steady anything?

The trace in $(-2,2)$ yields unit-modulus conjugates. The other trace exceeds two and yields a reciprocal expanding/contracting pair. Preserving a quadratic form therefore does not imply uniformly bounded errors.

## Undo

The constant coefficient is one. Given the newest value and the three retained coordinates, subtraction recovers the dropped oldest value over the integers.

## Changing the sampling interval: powers 5, 6 and 7

**Four exact samples at ticks 0, 7, 14 and 21 determine all 18 skipped sizes** under this fixed rule. The reader must wait 21 ticks. To check whether the readings $A,B,C,D$ can come from a signed integer window, test

$$C\equiv 15B-A\pmod{13},\qquad D\equiv16C+75B+79A\pmod{169}.$$

Change only the fourth reading of a valid record by one and the test catches it. Change it by 169 and it passes. For example, starting windows $(1,1,13,1)$ and $(1,16,1,6)$ both give $(1,69,2854)$, then $128489$ and $128320$ respectively. The test alone guarantees neither positivity nor a size limit.

The classical identity is $C_k(t)=x^k+x^{-k}$ for $t=x+x^{-1}$. Set $C_0=2$, $C_1=t$, then $C_{k+1}=tC_k-C_{k-1}$. Taking a power changes the interval between ticks, **not** the number of stored coordinates. Both Salem traces satisfy $t^2=t+3$, so even the seventh-degree formula reduces to a linear expression at either trace:

| Stride | General trace identity | At either Salem trace | Coarse coefficients $(p,h)$ | Ticks spanned | Index of admissible records |
|---:|---|---|---:|---:|---:|
| 1 | $t$ | $t$ | $(1,-1)$ | 3 | 1 |
| 5 | $t^5-5t^3+5t$ | $6+4t$ | $(16,14)$ | 15 | 256 |
| 6 | $t^6-6t^4+9t^2-2$ | $10+7t$ | $(27,25)$ | 18 | 1323 |
| 7 | $t^7-7t^5+14t^3-7t$ | $15+13t$ | $(43,-85)$ | 21 | 2197 |

Let $u$ and $v$ be the powered scaling and turning traces. Multiplying $(X^2-uX+1)(X^2-vX+1)$ gives $p=u+v$, $h=uv+2$. For $Y_j=S(jk)$ the next size is $Y_{j+4}=p(Y_{j+3}+Y_{j+1})-hY_{j+2}-Y_j$. The fifth-power rule needs no fifth slot. Given either exact powered trace, the third column also recovers its original trace by subtraction and division. A trace cannot distinguish $x$ from $x^{-1}$; this is not an inverse angle sensor for an unknown orientation.

To recover the **sizes**, advance the four unit basis windows to ticks $0,k,2k,3k$ and put their readings in the columns of $M$. Solve $Mw=(A,B,C,D)^\mathsf T$ by exact division for the starting window $w$, reject noninteger results and replay the fine ticks.

At stride seven, evaluating $C-15B+A$ and $D-16C-75B-79A$ on those columns gives $13(-8,3,10,15)$ and $169(-27,11,33,46)$. Thus every integer window produces a record that passes. Conversely, the tests fix one residue for $C$ given $A,B$, then one for $D$ given $A,B,C$. The passing records have index $13\cdot169=2197=|\det M|$, so they are exactly the image of the integer windows.

Reconstruction works in either direction at every positive integer stride for this quartic. The four roots remain distinct when raised to the $k$th power: the real reciprocal pair stays off the unit circle, and the unit pair cannot coincide because neither is a root of unity (their irreducible polynomial also has an expanding root). The four geometric sequences at that stride therefore give an invertible Vandermonde matrix.
