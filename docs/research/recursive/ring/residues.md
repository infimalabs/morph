# One bin reads the whole counter

Count [marked arrangements](insertions.md#two-ways-to-mark-one-arrangement) by either the number of free sites or the maximum number of simultaneous additions. Write $b_r(n)$ for the number at length $n$ with cost **congruent** to $r$ modulo $m\ge2$. Bin zero includes every multiple of $m$, not just arrangements with no room left.

Given one bin from $n$ through $n+3m-2$, recover every bin **at $n$**, by integer dot products. No past readings, division or search for a layout are needed. This is a fixed linear filter on the count tapes, not a way to reconstruct any individual arrangement.

For example, take free sites modulo three. Starting with bin zero, dot its eight readings against these rows, earliest first:

| Wanted | Coefficients | Result at length 12 |
| --- | --- | ---: |
| Bin 0 | 1, 0, 0, 0, 0, 0, 0, 0 | 34 |
| Bin 2 | 1, −2, −5, −1, 4, 2, 0, −1 | 21 |
| Bin 1 | 4, 5, −2, −5, −2, 1, 1, 0 | 34 |

The three results sum to 89. At a primitive cube root $\omega$, the weighted reading is $34+34\omega+21\omega^2=13+13\omega$. In general the total $s$ and Eisenstein reading $a+b\omega$ give $b_2=(s-a-b)/3$, then $b_0=a+b_2$, $b_1=b+b_2$. This join requires $s\equiv a+b\pmod3$. The single-bin filter never divides by three.

## The two integer filters

Let $x$ advance the length by one, $F=x^3-x-1$, $R=x^2-1$ and $\epsilon=(-1)^m$. The two filters share the monic law formula $C=(F^m-D^m)/L$ and predecessor formula $J=(F+\epsilon K C)/D$.

| Cost | $D$ | $L$ | $K$ | Time determinant |
| --- | --- | --- | --- | ---: |
| Free sites | $R$ | $x$ | $x$ | $-m$ |
| Simultaneous additions | $x$ | $x+1$ | $1$ | $-1$ |

Indeed $F-D=L(x^2-x-1)$. For sites $xC\equiv\epsilon\pmod R$; for capacity $C(0)=\epsilon$. Since $F=xR-1$, both divisions for $J$ are exact over the integers. In either case $D$ is a unit modulo $C$ by the same identities, so $J^m=1\pmod C$. The law has degree $d=3m-1$ and $J$ has degree $d-1$. Use $J^j\bmod C$ to recover bin $r-j$ from bin $r$ with no increase in the window.

**Why it acts on the counts.** Put $B_r=\sum_{n\ge0}b_r(n)x^{-n-1}$. Substituting $z=1/x$ in the two marked series and dividing by $x$ gives

$$\sum_r t^r B_r=\frac{x^2-tU}{F-tD}\quad\text{in }t^m=1,$$

with $U=x$ for sites and $1$ for capacity. Multiply by $\sum_{j=0}^{m-1}t^jD^jF^{m-1-j}$. Since $x^2D-UF=L$, for $1\le r<m$ this gives

$$B_r=\frac{D^{r-1}F^{m-1-r}}{C}.$$

For bin zero the numerator before cancelling $L$ is $x^2 F^{m-1}-U D^{m-1}$, also divisible by $L$ since $F=D$ and $x^2=U$ at its root. Hence $C$ kills every tape. Keeping only negative powers of $x$ discards initial polynomial terms and implements forward shifts. The series equation gives $F b_r=D b_{r-1}$ cyclically, so $J b_r=b_{r-1}$.

**Why the window is sharp.** Every numerator is a unit modulo $C$: both $D$ and $F=DJ\pmod C$ are units, and the zero bin follows by rotation from bin one. The initial Hankel matrix $(b_r(i+j))_{0\le i,j<d}$ therefore has determinant $\pm1$. To see it, start with $1/C$: its first $d-1$ coefficients vanish and the next is one, giving ones on the antidiagonal. Multiplying by the numerator changes the columns by multiplication by that unit in the integer basis $1,x,\dots,x^{d-1}$ modulo $C$. This proves minimal order $d$, so no shorter forward linear filter can equal the degree-$(d-1)$ predecessor. It also rules out any smaller positive phase period: the rotated numerators for bins one and zero already differ, and $F^j-D^j$ has degree below $d$ for $0<j<m$.

Moving the window by one instead multiplies its determinant by $(-1)^d C(0)$. Factoring out $F-D$ gives $C(0)=\epsilon m$ for sites, $\epsilon$ for capacity. Thus only capacity permits an integer inverse for every time step. This distinction survives even though phase rotation is reversible on both tapes.

For ternary sites the golden factor $x^2-x-1$ sits beside $F^2+FR+R^2$, the product of the two conjugate Eisenstein cubics. The latter is irreducible even modulo two: a root would give a primitive cube root $F/R$, so an irreducible factor of degree at most three would have to be quadratic. But at a root of $x^2+x+1$ in characteristic two, $F=R\ne0$. The split into two and six rational dimensions is not an integral direct sum: at a golden root the sextic is $3R^2$, with $R=x$ a unit there.

## What cancels when the two counters disagree?

Subtracting the capacity bin from the corresponding site bin removes **exactly** the golden part over the rationals. The difference needs order $6(m-1)$, for example twelve rather than eight for the ternary counter. Each bin gets the same total divided by $m$ from the weight $t=1$ in the roots-of-unity filter. Its other factors cannot cancel: each tape has full order, and the two laws have no other common root.

Here is the common-root argument. At a common root $x$ both $F/R$ and $F/x$ are $m$th roots of unity (zero and $\pm1$ are excluded). So is their ratio $\xi=R/x=x-1/x$. Write $x=r e^{i\theta}$. Then

$$|x^2-1|=r=|\xi x^2-1|.$$

Equal real parts on the same circle give either $\xi=1$, hence the golden quadratic, or $\xi=e^{-4i\theta}$. In the latter case assume $\xi\ne1$; neither sine nor cosine of $\theta$ vanishes. Real and imaginary parts give

$$(r-r^{-1})\cos\theta=\cos4\theta,\qquad r+r^{-1}=-4\cos\theta\cos2\theta.$$

Subtract the squares of $r+r^{-1}$ and $r-r^{-1}$ to get four. Substituting $u=2\cos2\theta$ and $4\cos^2\theta=u+2$ yields $u^3+2u^2-u-3=0$. This cubic has no rational root and discriminant $-31$, so two conjugates are nonreal. Impossible: $e^{2i\theta}$ is a root of unity, so every conjugate of its sum with its inverse is real. The golden factor itself occurs just once in each law, since at its roots the quotient by it is $mD^{m-1}\ne0$.

Replay `cargo test --locked --offline --example clock_packet ring::residues` for direct gap counts, all rotations from the same window and the Hankel orders of the differences.

**Does the difference alone still rotate?** Over the rationals, yes. Put $G=x^2-x-1$. By the coprimality just proved, one polynomial can match the two predecessor filters modulo their respective non-golden laws $C/G$. These matches are necessary too: the two parts have those minimal laws and disjoint roots, so an error in one cannot cancel an error in the other.

Over the integers the answer is **only for $m=2$**, when the two differences sum to zero and negation suffices. Otherwise choose a prime power $q=p^a\ge3$ dividing $m$. Modulo $p$,

$$F^m-D^m=(F^{m/q}-D^{m/q})^q.$$

Since $F-D=LG$, both non-golden laws contain $G^{q-1}$ modulo $p$. An integer polynomial matching both would therefore give the same result modulo $G^2$ in characteristic $p$ (the laws are monic, so the congruences reduce integrally). But the required filters differ by

$$F/R-F/x=-FG/(xR).$$

Here $F,R,x$ all reduce to $x$ modulo $G$, a unit. The difference contains only one copy of $G$. Thus subtracting before transmission loses the division-free phase change even though each original channel permits it.

## What to keep before a late start

Suppose the initial $d=3m-1$ readings are **unknown**. Allow integer combinations of shifts of a bin, not just the one known counting sequence. Its initial Hankel determinant is a unit, so every integer window occurs. Write $h\ge0$ for the number of missed readings. A late window recovers all the other bins there, but even sending **every** bin from $h$ onward gives nothing more: the rotation and the forward law are integral.

For free sites modulo three, start four ticks late. The index is $3^4=81$, but the two missing factors are **9 and 9**. To recover the original window modulo $3^b$ one can either read the late window to two extra ternary places or keep readings zero and one at the original precision. Neither of these early readings can stand in for the other. Capacity needs no early readings or extra places.

### The price in precision

On the basis $1,x,\ldots,x^{d-1}$ modulo $C$, multiplication by $x^h$ has the delayed reading rows as its **columns**. Transposition does not change Smith factors. Hence the lost group has the same factors as $\mathbb Z[x]/(C,x^h)$. For capacity, or $h=0$, it is trivial. For sites and $h>0$ put

$$Y=F/R-1=x(x^2-x-1)/R=x+O(x^2).$$

This is an integral change of basis modulo $x^h$: $R(0)=-1$ and each $Y^j$ starts with $x^j$. Since $C=R^m(Y/x)((1+Y)^m-1)/Y$ and the first two factors are units at zero, the group is

$$\mathbb Z[Y]/(Y^h,A),\qquad A=((1+Y)^m-1)/Y.$$

At $m=3,h=4$, the relation $Y^2=-3(1+Y)$ makes $(Y^4)=(9)$ modulo $A$ because $(1+Y)^3=1$. The basis $1,Y$ gives the two nines.

The least positive multiplier allowing an integer rewind is the exponent of this group, the largest Smith factor. It suffices to kill the class of 1, so it is the common denominator of $1/A$ through degree $h-1$. Explicitly it is

$$m\prod_{p\mid m} p^{\lfloor(h-1)/(p-1)\rfloor},$$

where the product runs over distinct primes. Indeed $B=A/m$ has constant one and coefficient $\binom{m-1}{i}/(i+1)$ at $Y^i$. For $p\mid m$, its valuation is at least $-v_p(i+1)\ge-i/(p-1)$ since $p^a\ge1+a(p-1)$. For $i>0$ equality throughout occurs only at $i=p-1$, and occurs there since $\binom{m-1}{p-1}$ is a unit modulo $p$. In the expansion of $1/B$ in powers of $1-B$, the bound therefore holds in every degree and is attained in degree $j(p-1)$ by the unique product of $j$ such terms. No other primes enter since $A(0)=m$.

In Smith coordinates a factor of valuation $e$ multiplies one unknown by $p^e$ times a unit. To recover that coordinate modulo $p^b$ requires exactly $b+e$ places: with one fewer, changing it by $p^{b-1}$ is invisible. Both basis changes are integral and invertible, so for uniform precision take the largest $e$, not the sum.

### The price in early readings

For a prime $p$, put $q=p^{v_p(m)}$, including $q=1$ at a good prime. Modulo $p$, $xC=(F^{m/q}-R^{m/q})^q$ has order exactly $q$ at zero: $F/R-1$ starts with $x$ and $m/q$ is a unit. Thus $C=x^{q-1}V$ modulo $p$ with $V(0)\ne0$.

Keep precisely the first $r=\min(h,q-1)$ same-bin readings. If $h>r$, the tail starting at $r$ satisfies the reversible law $V$ modulo $p$, so the late window determines that tail back to $r$. If $h=r$, there is no gap left. Either way the augmented map has full rank modulo $p$, hence a minor that is a unit modulo every $p^b$. Conversely each impulse of height $p^{b-1}$ at a single position $i<r$, zero elsewhere, satisfies $C$ modulo $p^b$ and vanishes from $h$ on. Omit that reading and even every late phase together misses the impulse.

Replay `cargo test --locked --offline --features experimental --example clock_packet ring::residues` for the shifted Smith factors, the retained minors and the invisible impulses.
