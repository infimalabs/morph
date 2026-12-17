# Norms, units and the ceiling for two turns

The [two-turn floor](turns.md#the-floor-two-turns-keep) associates a ring number $A$ with each gap. Its three readings give a whole norm. Here that norm restricts the closest pairs on the square, and the discriminant limits the floor a whole ring can keep. [Seven's law](#sevens-law-and-the-eisenstein-primes) also lets a stream reader pass the three readings round. The [replay](turns.md#replay) checks the exact controls, not the former count survey.

## The norm of a closest pair's gap

**Proved** for the ideal turns of any basis of a cubic ring [in the two-turn bound](turns.md#the-floor-two-turns-keep), with $h=C'/D'$ and its limit $F$. Take a size $T>4/(\pi F^2)$ and put

$$s=\frac{F\sqrt{\pi T}}2,\qquad n_0=\frac4\pi\max\Big(1+h,\ \frac s{s-1}\Big)^2.$$

At every count over $n_0$, every closest pair on the unjoined square has a gap whose number $A$ has a norm of size under $T$. Taking for $T$ the least whole number over $4/(\pi F^2)$, from that count on the size is at most the whole part of $4/(\pi F^2)$.

**Why.** Let the closest pair at $n$ dots be $d$ shares apart. Discs of diameter $d$ about the dots do not overlap and lie in a square of side $1+d$, so $n\pi d^2\le4(1+d)^2$. With $d_0=\min(1/h,\ s-1)$, $n_0$ is $4(1+1/d_0)^2/\pi$, and over $n_0$ dots the discs give $d<d_0$. The pair's gap $q'$ is at most $n-1$ and no longer the short way round than on the square, $t'\le d$, so the [inequality](turns.md#any-basis-of-the-ring) bounds the size of $A$'s norm by

$$\frac{(n-1+hd)\,d^2}{F^2}\le\frac{4(1+d)^2/\pi+\max(0,\,hd-1)\,d^2}{F^2}.$$

For $d<d_0$ the second term is zero and the first is under $4s^2/(\pi F^2)=T$. The count is one explicit choice: the right side itself may fall under $T$ much sooner.

What the bound gives depends on the sizes a ring allows. Plastic's cubic has no root modulo 2 or 3, so a norm that 2 divides is a multiple of 8 and one that 3 divides a multiple of 27: no number of its ring has a norm of size 2, 3, 4 or 6. Sizes 5 and 7 occur, as the norms of $3+3\alpha+2\alpha^2$ and $3+4\alpha+3\alpha^2$. [No number of the heptagon's ring has a norm of size 2 to 6](neighbours.md#two-clocks-keep-the-gate-and-the-rank), and $3\alpha^2+3\alpha-4$ has norm $-7$. So take $T$ as 5 in plastic's ring and 7 in the heptagon's: past $n_0$ the gap's number is a unit. Use $F$ from [the bounded search](turns.md#the-best-pairs-found-in-each-ring):

| Pair | $h$ under | $4/(\pi F^2)$ under | Its number is a unit from |
|---|---:|---:|---:|
| Plastic's ring, norm 359 | 11.606 | 3.405 | 203 dots |
| Plastic's ring, norm 37 | 4.1524 | 3.416 | 43 |
| Plastic's ring, norm 185 | 9.285 | 3.416 | 135 |
| Plastic's rounder pair | 3.0616 | 3.554 | 52 |
| The heptagon's ring, norm 167 | 15.23 | 4.461 | 336 |
| The heptagon's rounder pair | 24.29 | 4.476 | 815 |

Under each figure its ring allows size 1 alone. The [checks](turns.md#replay) bound every $h$ on rational brackets but norm 185's, which is read in floating point. In plastic's ring a unit is not yet an entry of the pair's list: [the list proofs](turns.md#which-gaps-a-closest-pair-can-have) also need the gap's first reading over one, which makes the unit a positive power of the rest.

**Proved** for the ideal turns of the heptagon's norm-167 pair, whichever way each turn runs: at every count of two or more the gap of every closest pair on the unjoined square has a unit for its number, and so has every gap within one spacing the short way round.

**Why.** Running a turn backwards changes the sign of its whole number and of its member of the basis together, so a gap's number, its wrapped distance, $h$ and $F$ do not depend on direction. The bound itself is under 7 long before 336 dots. From 64 dots the discs give $d\le.165$, and with $h$ under 15.23 and $1/F^2$ under 3.504 it is under 6.2. Below 64 dots every pair is read on rational brackets under each of the four directions, and every pair that can be the closest has a unit's gap. There the closest pair is over one spacing only at 2 dots with the first turn running backwards. For a gap within one spacing, as [for seven and fourteen](#seven-and-fourteen-a-unit-for-every-such-gap), the bound $(1-1/n+h/n^{3/2})/F^2$ is under 6.56 at 6 dots and $(1+h/7^{3/2})/F^2$ under 6.39 after. Gaps 1 to 4, all that fit below 6 dots, have units' numbers. Gap 5's number has norm $-13$, but that gap is never within one spacing nor a closest pair's.

**Not claimed.** Whole steps or cut shares of the norm-167 pair, which the library does not deal, and for any pair which unit a closest gap takes.

## Seven and fourteen: a unit for every such gap

The heptagon's ring has two independent units. A gap's number $A$ is a unit exactly when its norm, a whole number computed from $(q,p,r)$, has size 1. By powers we can list the short gaps without testing every gap's norm.

**Proved** for the ideal turns:

1. By seven's powers and by fourteen's, at every count of two or more, a gap whose wrapped distance is at most one spacing has a unit for its number $A$.
2. For the heptagon's [rounder pair](turns.md#the-best-pairs-found-in-each-ring) the same holds at every count of eight or more. Below eight dots the one exception is gap 1, within one spacing at two and three dots: its number has norm 13.
3. At every count of two or more, the closest pair on the unjoined square by seven's powers or by fourteen's has a gap whose number is a unit, whether or not the pair is within one spacing. So has the rounder pair's from five dots on. At two, three and four dots its closest pair has gap 1.

**Why 1 and 2 hold.** As [for plastic](turns.md#which-gaps-a-closest-pair-can-have), a gap within one spacing at $n$ dots has a norm of size at most $(1-1/n+h/n^{3/2})/F^2$. At a count $n_0$ that is its value there, and at every later count it is under $(1+h/(n_0+1)^{3/2})/F^2$. Take $n_0=2$ by powers. $h$ is under .7192 for seven and .7655 for fourteen, and $1/F^2$ under 5.075 and 3.872, so the two figures are under 3.83 and 5.78 for seven, 2.99 and 4.45 for fourteen. Take $n_0=8$ for the rounder pair, with $h$ under 24.29 and $1/F^2$ under 3.515: they are under 6.86 and 6.68. In each case the norm's size is under 7. [No number of the heptagon's ring has a norm of size 2 to 6](neighbours.md#two-clocks-keep-the-gate-and-the-rank): modulo 7 a norm is a cube, which leaves sizes 1 and 6, and a norm that 2 divides is a multiple of 8 because the cubic has no root modulo 2. Both laws have that ring. With $t=2\cos(2\pi/7)$, seven's $\alpha$ is $1/t=t^2+t-2$ and $t=\alpha^2+2\alpha-1$, and fourteen's rests are seven's with the sign changed. So $A$ is a unit. Below eight dots the rounder pair has gaps 1 to 6 only. The numbers of gaps 2 to 6 are units. Gap 1's has norm 13, and its wrapped distance has $3t'^2<1<4t'^2$.

**Why 3 holds.** The [bound on a closest pair's gap](#the-norm-of-a-closest-pairs-gap) applies with the discs' own $d$ at each count. For seven from 900 dots the discs give $d\le.0392$ and the bound is under 6.98. For fourteen and the rounder pair from 64 dots they give $d\le.165$, and the bound is under 6.70 and 6.37. So the number is a unit as before. Below those counts every pair is read on rational brackets. At each count every pair that can be the closest has a unit's gap, but for the rounder pair's gap 1 at two, three and four dots.

The closest pair is not always within one spacing, which is why 3 does not follow from 1 and 2. On the same brackets it is over one spacing at 2 dots and at no other count below 900 by seven's powers, and at 4 dots and no other count below 64 by fourteen's and for the rounder pair.

**Proved for the same three deals in whole steps through $2^{32}$ dots**, with or without the cut to 53 bits. All three statements above hold unchanged, including the exceptions. For the cut, a wrapped distance may be taken between any two dots at that gap. The norm uses the same nearest whole numbers as for the ideal turns.

In fact the [step allowance](turns.md#from-a-gap-to-every-count) is at most 1.06 units per turn, not necessarily half a unit. Each difference moves by less than $1.06\cdot2^{-32}+2^{-53}$ turns per coordinate. In spacings this costs less than $e=.00003$ in length, since $\sqrt{2n}\le1.5\cdot2^{16}$. Thus one spacing becomes at most $1+e$ for the ideal wrapped step, increasing the bounds in 1 and 2 by at most $(1+e)^3$, still under 7. From five dots $(1+e)/\sqrt n<1/2$, so no nearest integer changes for such a step.

For 3 take $d$ on the stored square. The discs still give the same bounds on $d$. The ideal wrapped length $t'$ satisfies $t'\le d+e/\sqrt n$, so $\sqrt n\,t'\le(1+e)\,2(1+d)/\sqrt\pi$. In the norm bound multiply the first term by $(1+e)^2$ and use $d+e$ in the second. The result stays under 7, with $d+e<1/2$. For all smaller counts in these proofs the rational check widens each nonzero dot's position and each gap's turn by $10^{-12}$ either way before taking fractions or nearest integers. This covers even $900\cdot1.06/2^{64}+2^{-53}$ and leaves every decision intact.

**Not claimed.** A unit need not give such a gap, and a unit's gap need not be a closest pair's at any count. Nothing is said of each dot's own nearest neighbour or of whole steps past $2^{32}$ dots. Whether the closest pair is over one spacing at some count past 1,048,576 is not known.

The [blind control](turns.md#the-lists-read-blind) takes only seven's 48 stored wrapped gaps through 1,048,576 dots, not every closest pair on the unjoined square.

## Three places per row

**Proved for ideal turns by powers.** Write $t=1/\alpha$ for seven and $t=-1/\alpha$ for fourteen. Both satisfy $t^3+t^2-2t-1=0$. Doubling the angle cycles its three readings: $\sigma t=t^2-2=-1/(1+t)$ and $t\,\sigma t\,\sigma^2t=1$. The [finite class check](neighbours.md#two-clocks-keep-the-gate-and-the-rank) balances any unit by rounding its two log coordinates to integers. The remaining three absolute readings and their inverses are bounded by 1.68, 2.02, 1.51 in the order there; interpolation puts the three coefficients inside $[-7,7]$, where the check leaves only $\pm1$. Thus up to sign every unit is uniquely $t^i(1+t)^j$, or $t^i(\sigma t)^{-j}$. In the exponent plane write this as $i-j\omega$, $\omega^2+\omega+1=0$. Passing to the next reading multiplies that address by $\omega$, since $\sigma^2 t=1/(t\,\sigma t)$. These are Eisenstein integers **of exponents**, not a new field for the turns.

Take the reciprocal roots $(\alpha,\beta,\gamma)$ in order of increasing absolute value after the dealt root for seven, decreasing after it for fourteen. Write $A,U,V$ for the three readings of the unit, $D_0=|(\alpha-\beta)(\alpha-\gamma)|$, $x=\alpha+\beta$, $y=\alpha+\gamma$. The unit has unique integer coordinates

$$A=r-(\beta+\gamma)p+\beta\gamma q,$$

since its coefficients in $1,\alpha,\alpha^2$ are triangular with diagonal one. Choose its sign for $q>0$, discarding $q=0$. Put $P=p-q\alpha$, $R=r-q\alpha^2$. Then $U=R-yP,\ V=R-xP$, so $P=(U-V)/(\beta-\gamma)$ and $R=yP+U$. Set $a=1+x^2,\ d=1+y^2,\ b=1+xy,\ L=D_0(\beta-\gamma)^2$. With $z=|U/V|$ and $s$ the sign of $UV$, the unit norm gives

$$H_s(z)=az+d/z-2sb=|A|(\beta-\gamma)^2(P^2+R^2).$$

For fourteen invert $z$ and exchange $a,d$ throughout. The exact test is $|P|,|R|<1/2$ and $H_s(z)\le L|A|/(D_0(q+1))$: the first count is the easiest. Any passing gap has $q-.56<|A|/D_0<q+.56$ by the bound $h/\sqrt{q+1}$ above. Thus $H_s(z)<L$ is **necessary**. For a unit with $|A|>.56D_0$, $H_s(z)\le L|A|/(|A|+1.56D_0)$ is **sufficient** once $|P|,|R|<1/2$: it gives length at most $1/\sqrt{2.12}$, hence the same .56 bound. Between the two use the exact test.

Even allowing the better sign, the necessary quadratic $az^2-(L+2|b|)z+d<0$ puts $z$ in $(.23,12.2)$ for seven and $(.41,20.3)$ for fourteen. The [check](turns.md#replay) brackets the minimum of $az+d/z$ between the endpoints and tests both endpoints. In either case write $z=B^m C^k$ with row and column $(m,k)=(j,i)$ for seven, $(i,j)$ for fourteen. Here $B,C$ are the same ratios for the row and column generators. $1<B<C$, $C>4$, and the upper endpoint divided by the lower is below $C^3$. Thus there are at most **three consecutive places** per row, as in the measured rows.

The logarithms of the three absolute readings sum to zero. Their plane is spanned by the two generators: the cycle takes one nonzero log vector to an independent one by a third of a turn. So $(\log|A|,\log z)$ are independent coordinates. The strip follows the single ray $(2u,-u,-u)$, $u>0$, in the dealt and hidden log readings: the dealt reading grows, the hidden ones shrink at the same rate up to bounded factors. No nontrivial unit lies exactly on its centre line: equal absolute conjugates would give equal squares, making the square rational and hence 1.

**Enumeration.** In row zero the last possible column is 1 for seven, 2 for fourteen. Going up a row leaves this column fixed or decreases it by one. The dealt factors per row exceed 1.8, and the column factor and its inverse are below 1.25. Thus the largest dealt magnitude among the three places grows by at least $1.8/1.25$ per row. Nonpositive rows cannot pass: for seven the maximum in row zero is below $1.25<.44D_0$; for fourteen the column factor is below one and the lowest column in row zero is zero, giving at most $1<.44D_0$. For gaps below $N$ stop when the top column exceeds $10N$ in dealt magnitude: even two steps down leave more than $5N>D_0N$. Recover $q$ from the three readings and sort the passing gaps. This enumeration does not cover the rounder basis.

**Growth.** For each sign let $w_s$ be the log ratio of the larger to smaller root of $az^2-(L+2sb)z+d=0$. Both have two positive roots. If $J$ is the absolute determinant from $(m,k)$ to $(\log|A|,\log z)$, the number below $N$ is

$$\frac{w_++w_-}{2J}\log N+o(\log N).$$

Indeed the sign is a nonconstant parity of the exponents (one generator has opposite hidden signs). In each parity class the strip has irrational slope, since no unit but $\pm1$ has $z=1$. By equidistribution of irrational rotations, counting columns in each row gives the strip area divided by $2J$ to leading order: the fractional endpoints are equidistributed, splitting rows by parity if needed. The log length is $\log N+O(1)$. Every fixed narrowing of the necessary intervals eventually suffices since $U,V$ tend to zero and the sufficient bound tends to $L$. Let the narrowing tend to zero. The resulting coefficients are approximately 3.516 for seven and 3.652 for fourteen per natural logarithm.

## The ceiling

**Cited**, [Davenport and Mahler 1946, Theorem 1](https://carmamaths.org/resources/mahler/docs/089.pdf), read in the paper: for any two irrational turns and any $c>2/\sqrt{23}$, infinitely many gaps have $q\,t^2<c$, and for $c<2/\sqrt{23}$ that is false of some pair. Their pairs for the second half come from bases of the whole numbers of the cubic field of discriminant −23, with forms as near round as one pleases. That field is plastic's: $\alpha$ is a root of $x^3+x^2-1$, and its discriminant −23 has no square factor. The [product bounds](../plastic-turn-pairs.md#what-a-complex-pair-changes) force absolute discriminant at least 23: on the whole ring the least absolute norm is 1 and the room is $\sqrt{|d|}/2$ with a complex pair, $\sqrt{|d|}$ with three real readings.

**Proved** from the first half: no two irrational turns keep the square's dots apart by a floor above $\sqrt{2/\sqrt{23}}=.6458$ spacings at every count. For such a gap $q$, dots 1 and $q+1$ differ by the short step itself once $t$ is less than dot 1's distance from the square's edges, and in a count of $q+2$ they are $t\sqrt{q+2}$ spacings apart.

**Proved. No pair from a cubic field attains the ceiling.** For the heptagon's ring we can say more: every basis has

$$\liminf_{q'\to\infty}q't'^2=F^2=\frac{2\rho}{7}<\frac27.$$

Thus seven and fourteen by powers have lower limits .1971 and .2583 respectively, to four places. By the same two dots as above, no basis of that ring keeps $\sqrt{2/7}\approx.5345$ spacings at every count, short of plastic's .5485 by powers.

### Which side of the form?

Write $A_\alpha,A_\beta,A_\gamma$ for the three readings of $A$. The last two are independent linear forms in $u',v'$ (a conjugate pair in the complex case). Put $Q=A_\beta A_\gamma$. For each sign $s$ that $Q$ takes, let

- $\lambda_s$ be the eigenvalue of greatest absolute value among those of sign $s$, so $|\lambda_s|$ is the greatest size of $Q$ of that sign on the unit circle;
- $m_s$ be the least absolute norm of a nonzero ring number with $\operatorname{sign}(A_\beta A_\gamma)=s$. Both signs occur for three real readings: a lattice of full rank meets every open cone, by rounding a sufficiently long vector in lattice coordinates.

**Proved.** The exact answer is

$$\liminf_{q'\to\infty}q't'^2=\min_s\frac{m_s}{D'|\lambda_s|}.$$

Indeed, along gaps with $q't'^2$ bounded, $t'\to0$ and $|A_\alpha|/q'\to D'$. Hence $m_s\le |A_\alpha|\,|\lambda_s|\,t'^2$ gives the lower bound. Conversely start with a number giving $m_s$. Multiply by units to make $|A_\alpha|$ grow without bound while the other two readings shrink in the ratio of a maximizing direction of sign $s$. Then $u',v'$ tend to zero by invertibility, so the whole $p',r'$ really are nearest, and $|q'|$ tends to infinity. Negate all three integers if necessary. Now $|Q|/t'^2\to|\lambda_s|$ and the norm still has size $m_s$, giving equality.

**Why the directions are available.** By [Dirichlet's unit theorem for orders](https://kconrad.math.uconn.edu/blurbs/gradnumthy/unittheorem.pdf) (Theorem 1.1, **cited**), the units have rank two for three real readings and one for a complex pair. We can use even powers throughout, preserving signs.

- **Three real.** For a squared unit $e$ take the coordinates $(\log|e_\beta/e_\gamma|,\log|e_\alpha|)$. They give a plane lattice: the norm fixes the third logarithm, and bounded readings contain only finitely many ring numbers. The first coordinate alone is injective, since equal readings would make $e$ rational (a nonrational number generates the cubic field), hence 1. So its two generators have irrational ratio and their whole combinations are dense. There are lattice points with first coordinate arbitrarily close to zero and second arbitrarily large and positive: take distinct approximations and negate if needed. Add these to a point approximating any desired first coordinate. Thus the two hidden readings of the starting number can approach the required signed ratio while their product tends to zero. Both shrink since the target ratio is finite and nonzero.
- **A complex pair.** Take powers of a unit growing at $\alpha$. At $\beta$ it shrinks and turns by an irrational fraction of a turn: otherwise a power would read alike at $\beta,\gamma$ and be rational. Its directions are dense. Applying the inverse real linear map from $A_\beta$ to $(u',v')$ preserves that density.

Consequently the answer is $F^2$ **exactly when** a unit gives the sign of the eigenvalue of greater absolute value: $m_s=1$ on that side, and $\rho<1$ rules out a tie. This always holds for a complex pair. For three real readings $F^2<2/7$ since the [least totally real cubic field discriminant](https://oeis.org/A006832) is 49 (**cited**), and the ring's discriminant multiplies the field's by the square of its index.

In the heptagon's ring the units $-1,t,1+t$ for $t=2\cos(2\pi/7)$ have signs $(-,-,-),(+,-,-),(+,+,-)$ in descending order of the rests of seven. They generate every pattern, whichever rest is dealt. Where the required sign is missing, the limit inferior is strictly higher than $F^2$; the formula compares the other side with the smallest norm on the missing side. We have not tabulated those norms.

### Why equality at the ceiling is impossible

**Proved.** Davenport and Mahler give at most $2/\sqrt{23}$ for the lower limit. To exclude equality, observe that the coefficients of $Q$ belong to the cubic field $K$. Indeed, $Q(1,0),Q(0,1),Q(1,1)$ are products of the two hidden readings of $\psi_1,\psi_2,\psi_1+\psi_2$ respectively, each the norm divided by the first reading. Subtracting the first two values from the third gives the cross coefficient. The matrix trace is nonzero, since cancellation of the two diagonal entries would make $\psi_2/\psi_1$ rational as above.

Equality would give $\lambda_s=\pm m_s\sqrt{23}/(2D')$ for the winning sign. Then $\lambda_s^2\in K$, so the characteristic equation $\lambda_s\operatorname{tr}Q=\lambda_s^2+\det Q$ puts $\lambda_s$ itself in $K$. But $D'$ is in $K$ and no cubic field contains $\sqrt{23}$.

This argument even covers two turns $x,y$ in $K$ not supplied by a ring basis. If $1,x,y$ are independent over the rationals, write $(1,x,y)^T=B(1,\alpha,\alpha^2)^T$ with $B$ rational and invertible, taking any nonrational algebraic integer $\alpha$ in $K$. Clear the denominators of $B^{-1}$ by a positive integer $h$. Use $(q,p,r)^T=hB^{-1}(q',p',r')^T$: the same formula for $A$ gives a full sublattice of $\mathbb Z[\alpha]$ since its coefficients still form a basis. Now $D'=hD$ and $m_s$ is taken in this sublattice. If its index is $j$, it contains $j\mathbb Z[\alpha]$. A common power of all units is 1 modulo $j$ since the group of residues is finite, so those powers preserve the sublattice. Neither density argument changes.

If $1,x,y$ are dependent, clear denominators so both turns are whole combinations of one turn and 1 after a common scaling. At multiples of that scale given by continued fraction denominators, $t'=O(1/q')$ (zero for rational turns), so the lower limit is zero.

### Seven's law and the Eisenstein primes

Combine a law's three rests the way three phases are combined: $g=r_0+\omega r_1+\omega^2r_2$, with $\omega$ a primitive cube root of one, and $g'$ the same with $\omega$ and $\omega^2$ exchanged. For a law $x^3+px^2+qx+r$:

$$gg'=p^2-3q,\qquad g^3+g'^3=-2p^3+9pq-27r,\qquad (g^3-g'^3)^2=-27\Delta,$$

with $\Delta$ the law's discriminant. So $g^3$ and $g'^3$ are the roots of $z^2-(g^3+g'^3)z+(p^2-3q)^3$. Over the rationals they generate $\mathbb Q(\sqrt{-3\Delta})$. This is the field of $\omega$ exactly when $\Delta$ is a **nonzero** square. If $-3\Delta$ is a square the cubes are rational: for $x^3-2$ they are 0 and 54, and for $\Delta=0$ they coincide.

**Proved:** each identity is a polynomial in the three rests of degree at most six in each, and the test checks it at every rest from 0 to 6, which forces it everywhere. **Cited:** an irreducible cubic's three rests are passed round by a symmetry of its field exactly when $\Delta$ is a square ([Conrad, *Galois groups of cubics and quartics*](https://kconrad.math.uconn.edu/blurbs/galoistheory/cubicquartic.pdf), Theorem 2.1).

**Proved, for seven's law.** In the ring of $t=2\cos(2\pi/7)$ the rests are $t$, $t^2-2$ and $1-t-t^2$, each the previous squared less two, which passes them round. Taken in that order, $gg'=7$ and $g^3=7(2+3\omega)$, where $2+3\omega$ has norm $2^2-2\cdot3+3^2=7$: an Eisenstein prime of norm 7. The other order gives its conjugate, $7(-1-3\omega)$. Fourteen's law is seven's with the sign of $x$ changed, so its $g$ is $-g$.

**Siblings.** **Cited:** for a prime $p\equiv1\pmod3$, write $4p=L^2+27M^2$ with $L\equiv1\pmod3$; the cubic of the three Gaussian periods of $p$ is $x^3+x^2-\frac{p-1}3x-\frac{p(L+3)-1}{27}$ ([NumberDB, Gaussian period polynomials](https://numberdb.org/T146)). **Proved** for $p=7,13,19,31,37,43$: each such law has whole coefficients, constants $-1,+1,-7,-8,+11,+8$, discriminant $p^2M^2$ and no rational rest, so it is irreducible with a square discriminant. Its $gg'$ is $p$ and $g^3$ is $p$ times an Eisenstein number of norm $p$, a root of $z^2-pLz+p^3$. For 13 the law is `1 -4 1`, the [13-gon's law](../cubic-box.md).

**Plastic is not one of them.** **Proved:** plastic's $g^3$ is a root of $z^2-27z+27$, whose discriminant is $621=-27\cdot(-23)=9\cdot69$. Its roots lie in the real quadratic field of $\sqrt{69}$, not among the Eisenstein numbers. By the cited theorem no symmetry passes plastic's rests round, since −23 is not a square. Adjoining $\omega$ does not change that: an irreducible cubic stays irreducible over a quadratic field, and −23 is a square there only if it is a square or −3 times one.

**Reading one stream.** For a learned irreducible cubic $P=x^3+px^2+qx+r$ with square discriminant, the map that passes the rests round is
$$S(x)=\tfrac12(-p-x+\sqrt\Delta/P'(x))\pmod P.$$
**Proved:** at a rest $x$ the other two sum to $-p-x$ and differ by $\sqrt\Delta/P'(x)$ in one order, since $(x-y)(x-z)(y-z)$ keeps its sign under cyclic permutation. Thus substitution three times gives $x$ again. On three successive readings, evaluate $1,S,S^2$ in place of $1,x,x^2$; this permutes the modes, not the times. A square alone does not suffice: a reducible cubic with nonzero square discriminant has three whole rests, since one is whole and the formula gives the other two as rationals.

**Measured** by `cargo test --features experimental --lib stream::cubic -- --nocapture` on synthetic counts starting at 0, 0, 1. After six samples `Reader::cubics` gives $x^2-2$ for seven, $x^2+x-3$ for thirteen and no cycle for plastic. Adding 101 to seven's seventh sample loses the report; six clean samples restore it. On the sum of seven and plastic the reader proposes both blocks after twelve samples and confirms the split on the thirteenth. None of this identifies three wires or a period of three.

**Can one port forecast another?** Run `cargo test --features experimental --lib stream::cubic::tests::ports -- --nocapture`. Fit the first six counts of A and apply the learned substitution once or twice to its **initial** triple. Continue each result by the cubic. This is not a sliding operation: on seven, $(4,6,10)$ turns into $(4,2,-4)$, whose next triple is $(2,-4,12)$. Sliding first and then turning gives $(6,-6,2)$.

**Measured.** Fit a signed gain for each proposal from B at tick 3 (zero based). Compare the unturned continuation and copies one to three ticks late with the same privilege. Freeze the gains. Score all six on ticks 6 through 15. Only forecast from a unique orientation that fits the prefix and passes a new receipt. A contradiction revokes it and a gap ends the comparison.

* On seven, B starting at $(-6,-3,6)$ selects one turn at gain $-3/2$. Starting at $(2,-6,7)$ selects two turns at gain $1/2$. Each selected proposal matches ten times and issues nine tested predictions. Every rival misses all ten.
* Double the roots. With A starting at $(2,3,5)$ the map $x^2/2-4$ gives $(2,-11/2,13)$. B starting at $(4,-11,26)$ needs gain two. The reverse map $2-x-x^2/2$ gives $(2,-3/2,22)$. Scaled to agree at tick 3, it gives $39096/5$ instead of 4480 at tick 6. No rounding enters the verdict.
* On seven, the independent seed $(4,1,3)$ teaches the same irreducible cubic but neither orientation matches even once on the ten receipts. Adding one to B or mixing in A also defeats both.

**Proved.** Two turns proportional on a nonzero history must agree: the rational ratio cubed is one. On the trace history $(3,-1,5)$ both turns and identity agree forever because substitution permutes the three roots in each power sum. Even perfect predictions cannot identify the orientation there. None of these tests identifies a physical source.

**Why the prime survives a change of ring.** For any prime in the cited family let $x$ be a rest and put $u=3x+1$. The law times 27 is $u^3-3pu-pL$. Since $0<|L|\le 2\sqrt p<p$, this is Eisenstein at $p$: it is irreducible, and $u$ has norm $pL$. Its discriminant is $27p^2(4p-L^2)=(27pM)^2$. Thus the field discriminant is a square too: an order's discriminant is the field's times the square of its index in the full ring of integers.

Reduce that full ring modulo $p$. Here $u^3=0$ but $u\ne0$: a multiple of $p$ in the full ring would have norm divisible by $p^3$. For every $v$, multiplication by $uv$ is therefore nilpotent modulo $p$ and has trace zero. So the trace pairing has a nonzero null vector $u$ modulo $p$. Its determinant, the field discriminant, is divisible by $p$, hence by $p^2$ since it is square.

**What this gives the ranking.** Every sibling has three real rests and every order in its field has discriminant at least $p^2$. So every basis of such a ring has $F<\sqrt{2/p}$ by the squared limit above: $\sqrt{2/7}=.5345$ for seven, $\sqrt{2/13}=.3922$ and less for the rest. Seven has the highest ceiling of the family, and no sibling's pair keeps plastic's .5485 by powers.
