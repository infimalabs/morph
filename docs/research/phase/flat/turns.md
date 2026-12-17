# Two turns or one turn and the order on the square and the cylinder

The square and cylinder stretch two shares alike locally. A deal by powers gives two turns and an order; a chart reads two of those three. On the square the two ideal turns keep a [proved floor](#the-floor-two-turns-keep) without knowing the count. At a known count a wrapped lower bound can rule out crowding, but a short wrapped step need not fit the square.

The laws are seven, fourteen and plastic, `[-1, -2, 1]`, `[1, -2, -1]` and `[-1, -1, 0]`. A spacing is the side of a square that holds one dot's share of the chart. Both charts have area four, so a spacing is $2/\sqrt n$ for $n$ dots.

## A lower bound at every count

**Proved.** Two dots $q$ apart in index differ in each turn by $q$ steps whatever their indices. Taken the short way round, that difference is no longer than the difference on the square, which does not wrap. So with $\alpha_1$, $\alpha_2$ the two turns, $\lVert x\rVert$ the distance from $x$ to the nearest whole number and $\delta_q=\lVert q\alpha\rVert$,

$$w_2(n)=\sqrt n\,\min_{0<q<n}\sqrt{\lVert q\alpha_1\rVert^2+\lVert q\alpha_2\rVert^2},\qquad w_1(n)=\min_{0<q<n}\sqrt{n\,\delta_q^2+q^2/n}$$

are lower bounds, in spacings, on the square before rounding shares. Only the turns wrap, never the order. **Example:** plastic's first two dots have shares $(0,0)$ and approximately $(.755,.570)$. Their distance on the square exceeds 1.33 spacings. Taking both shortcuts across edges gives $w_2(2)<0.75$, yet neither dot is crowded.

To tell whether the shortcut is real, take a minimizing gap $q$. Write $a$ for its signed shortest step in a turn, subtracting the nearest integer from $q\alpha$. A starting share $x$ gives that step on the square exactly when $0\le x+a<1$. The bound is attained if and only if some minimizing gap has a starting index $i<n-q$ passing this test for every turn at once. At a half turn try both signs. The order always passes because it advances by $q/n$ without wrapping.

At the surveyed counts a turn share loses less than $2^{-53}$ when cut to 53 bits. The order numerator $i+1/2$ is exact and its division by $n$ rounds by at most $2^{-54}$. Each coordinate difference therefore moves by less than $2^{-52}$ in shares. Subtracting $\sqrt{2n}\,2^{-52}$ from the mathematical bound covers both axes for those shares. This allowance is separate from rounding the distance calculation and from replacing ideal turns by steps.

For a fixed positive gap with $\delta_q>0$ (automatic below $2^{64}$ for an odd step), over positive real $n$ the term $\sqrt{n\delta_q^2+q^2/n}$ is least at $n=q/\delta_q$, where it is $\sqrt{2q\delta_q}$: the expression the [order page](../turn/order.md#one-turn-and-the-order) reads on the disk.

### The counts where two turns crowd

A count crowds here when its closest two dots on the square are strictly under 0.75 spacings. How many dots crowd at that count is another question.

**Proved** on the dealer's circle of $M=2^{64}$ steps. Dot $i$ sits at $i$ times each step, reduced into $[0,M)$: the origin is dot 0 and dot 1 sits at the two steps. Let $c$ be dot 1's least distance to an edge. Let $q_1<q_2<\cdots$ be the record gaps, each shorter the short way round than every smaller gap, and $\ell_1>\ell_2>\cdots$ their lengths. From $n=q_k+1$ to $n=q_{k+1}$ the least shortcut is $\ell_k$.

- If $\ell_k<c$, neither component of the record's step is as long as $c$, so from dot 1 it crosses no edge: dots 1 and $q_k+1$ are $\ell_k$ apart on the square. Both are dealt from $n=q_k+2$. Later records are shorter, so each of them is attained the same way.
- At $n=q_k+1$ only the origin and dot $q_k$ are $q_k$ apart. The origin takes the step exactly when neither component is negative, a component of exactly half a turn counting as positive. Otherwise a component crosses an edge and that pair is at least half a side apart. Every other pair has a smaller gap and is no closer than $\ell_{k-1}$, which dots 1 and $q_{k-1}+1$ attain when $\ell_{k-1}<c$ too.

After the first record under $c$ the closest pair is the least shortcut at every count but the first of a record's interval. There it is the lesser of the record before and the origin's own distance to dot $q_k$. Along an interval the distance holds while the spacing shrinks, so the crowded counts come first and one division finds the last. No prefix is dealt again. Before the first record under $c$, check pairs directly.

With $L$ the squared distance in whole steps, $n$ dots crowd when $nL<9\cdot2^{124}$. Test $L\le\lfloor(9\cdot2^{124}-1)/n\rfloor$ to avoid overflow. A pair a whole side or more apart never crowds.

Cutting shares to 53 bits moves a coordinate difference by less than $2^{11}$ steps and a distance by less than $2^{12}$. At a candidate threshold crossing, testing lengths with that allowance on either side can decide whether the cut changes the answer. This is not a bound for the binary64 distance calculation.

## The floor two turns keep

**Proved.** A single bound covers both powers and a change of basis. Assume a monic whole cubic with constant term $\pm1$ and no rational rest. It defines a field and its rests are units. For the three laws neither possible rational rest, $1$ or $-1$, works. Take any basis of the ring $\mathbb Z[\alpha]$, given by a whole matrix $B$ of determinant $\pm1$:

$$\begin{pmatrix}\omega_0\\\omega_1\\\omega_2\end{pmatrix}
=B\begin{pmatrix}1\\\alpha\\\alpha^2\end{pmatrix}.$$

Here $\alpha$ is the reciprocal of the dealt rest, $\beta,\gamma$ the other reciprocals. The ideal turns are $\omega_1/\omega_0,\omega_2/\omega_0$. By powers $B$ is the identity. For plastic this ring contains every whole number of the field since 23 has no square factor.

### Any basis of the ring

Take a gap $q'>0$. Subtract $q'$ times each turn from its nearest whole number $p',r'$ to get $u',v'$ of length $t'$, the wrapped distance in shares. Undo $B$ on $(q',p',r')$ to get whole numbers $(q,p,r)$, and put $u=p-q\alpha$, $v=r-q\alpha^2$. The number

$$A=r-(\beta+\gamma)p+\beta\gamma q$$

belongs to the ring and is not zero. Indeed, let $a$ and $b$ be the sum and the sum of pair products of the three reciprocals, both whole. Then $\beta+\gamma=a-\alpha$ and $\beta\gamma=b-a\alpha+\alpha^2$, so the coefficients of $r,p,q$ form a basis too. The three readings of $A$ are

$$q(\alpha-\beta)(\alpha-\gamma)+v-(\beta+\gamma)u,\qquad v-(\alpha+\gamma)u,\qquad v-(\alpha+\beta)u.$$

For $\omega_0=x+y\alpha+z\alpha^2$, $q'=q\omega_0+yu+zv$. To get $u',v'$, take the last two entries of $B(0,u,v)^T$ and subtract each turn times $yu+zv$. This change of differences has determinant $\det B/\omega_0$: in the coordinates $(q,u,v)$ the first column of the full change is $(\omega_0,0,0)^T$.

Write the readings in the new coordinates. The coefficient of $q'$ in the first has size $D'=D/\lvert\omega_0\rvert$, where $D=\lvert(\alpha-\beta)(\alpha-\gamma)\rvert$. Let $C'$ be the length of its other two coefficients and $\Lambda'$ the greatest absolute product of the last two readings on $u'^2+v'^2=1$. The product of all three is a nonzero whole number, so

$$1\le(q'D'+C't')\,\Lambda't'^2.$$

By powers the differences do not change: $D'=D$, $C'=\sqrt{1+(\beta+\gamma)^2}$. The last two readings multiply to $v^2-Suv+Pu^2$ with $P=(\alpha+\beta)(\alpha+\gamma)$ and $S=2\alpha+\beta+\gamma$, giving $\Lambda'=(\lvert1+P\rvert+\sqrt{(1-P)^2+S^2})/2$ from the form's two eigenvalues.

### How round the product is

**Proved.** The form has determinant $P-S^2/4=-(\beta-\gamma)^2/4$ by powers. Writing it in $u',v'$ multiplies the determinant by $\omega_0^2$. Let $\rho$ be the square root of the smaller absolute eigenvalue divided by the larger, $\Lambda'$. For a complex conjugate pair the form is positive. For three real reciprocals it is a product of two lines meeting at angle $\theta\le90°$: along their bisectors the absolute values are proportional to $\sin^2(\theta/2)$ and $\cos^2(\theta/2)$, so $\rho=\tan(\theta/2)$. In either case

$$\rho\Lambda'=\frac{\lvert\omega_0\rvert\lvert\beta-\gamma\rvert}{2},\qquad
\frac1{D'\Lambda'}=\frac{2\rho}{\sqrt{\lvert d\rvert}},$$

where $d=((\alpha-\beta)(\alpha-\gamma)(\beta-\gamma))^2$ is the law's discriminant since the rests are units. Fourteen's rests are seven's with the sign changed, hence the same discriminant.

**Proved:** $\rho<1$ for every basis. $A$ is $\psi_0q'+\psi_1p'+\psi_2r'$ for three numbers of the field, independent over the rationals because $A$ is zero for no other triple. At $\beta$ and $\gamma$ the terms in $q'$ cancel as they do by powers, leaving $\psi_1u'+\psi_2v'$ read there.

- **A complex pair.** $\rho=1$ needs that line to be a multiple of $u'\pm iv'$. Then $\psi_2/\psi_1$ read at $\beta$ is $\pm i$, and a number of a cubic field would satisfy $x^2+1=0$.
- **Three real.** $\rho=1$ needs perpendicular lines: the product of $\psi_1$'s two readings plus that of $\psi_2$'s is zero. Each product is that number's norm over its reading at $\alpha$, so $\psi_2/\psi_1$ would be rational.

### From a gap to every count

**Proved.** Fix a minimum gap $k\ge1$. For $q'\ge k$ either $t'\sqrt{q'}\ge1$, or substituting $t'<1/\sqrt{q'}$ in the correction $C't'$ gives

$$t'\sqrt{q'}\ge f'(k)=\frac1{\sqrt{\Lambda'(D'+C'k^{-3/2})}}.$$

This holds in the first case too: $f'$ increases to $F=\sqrt{2\rho/\sqrt{\lvert d\rvert}}<1$ by the [least cubic discriminant](fields.md#the-ceiling). At any count $n>q'$ the square's distance in spacings is at least $t'\sqrt n>t'\sqrt{q'}$.

**Proved.** Much less work gives the full $F$. Divide the [norm inequality](#any-basis-of-the-ring) by $D'\Lambda'$ and set $h=C'/D'$. Then

$$nt'^2\ge F^2+(n-q'-ht')t'^2.$$

To read below $F$ requires $ht'>n-q'\ge1$, hence $q'+1\le n<(Fh)^2$. At a fixed gap the first count is the closest in spacings. By powers the cutoff is below one, so no gap needs reading. For plastic's rounder pair it lies between three and four: gap 1 at counts 2 and 3 and gap 2 at count 3. For the heptagon's it lies between 167 and 168: gaps 1 through 166.

The $F$ column gives the ideal wrapped floor rounded to nearest, not down.

| Turns | $D'$ | $C'$ | $\Lambda'$ | $d$ | $\rho$ | $F$ |
|---|---:|---:|---:|---:|---:|---:|
| Seven by powers | 4.1371 | 2.9750 | 1.2266 | 49 | .6897 | .4439 |
| Fourteen by powers | 2.2959 | 1.7573 | 1.6862 | 49 | .9041 | .5082 |
| Plastic by powers | 3.2193 | 2.0198 | 1.0325 | −23 | .7214 | .5485 |
| Plastic's [rounder pair](#a-rounder-pair-in-plastics-ring) | 2.5456 | 7.7935 | 1.0963 | −23 | .8592 | .5986 |
| The heptagon's [rounder pair](#the-best-pairs-found-in-each-ring) | 1.2154 | 29.5210 | 2.8919 | 49 | .9958 | .5334 |

**Proved.** Each step by powers is within $u=1$ unit of $2^{64}$ times its turn. For a rounder pair, combine those steps over the first member's norm and round down. With numerator coefficients $k_1,k_2$ of $\alpha,\alpha^2$ and absolute norm $N$, take the greater of the two allowances $1+(\lvert k_1\rvert+\lvert k_2\rvert)/N$: $30/23$ for plastic's, under 1.06 for the heptagon's. For every gap below the cutoff, subtract $\sqrt2\,q'u/2^{64}$ from the steps' wrapped length in shares. Even this lower estimate clears $F$ in spacings at the first count. Thus all five **ideal** pairs keep $F$ at every count. It is sharp for these rings by the [sign test](fields.md#which-side-of-the-form): along gaps approaching the lower limit, $(q'+1)/q'\to1$. Three real readings alone would not suffice.

**Proved for stored steps.** The indices differ by at most $n-1$, so the step errors move their difference by at most $(n-1)u$ units per turn. Cutting the two shares to 53 bits drops less than $2^{11}$ units from each, so their difference moves by less than $2^{11}$ more. Wrapped distance tolerates a change across an edge. Thus whenever the ideal floor holds wrapped, the dealt square keeps at least

$$F-\sqrt{2n}\,\frac{(n-1)u+2^{11}}{2^{64}}.$$

This decreases with $n$. Through $2^{32}$ dots it gives **.54848 by powers and .59857 for plastic's rounder pair**, rounded down. At $2^{36}$ it gives about .547 and .597, at $2^{40}$ about .46 and .48, and at $2^{42}$ nothing positive. Each stored step repeats after $2^{64}$ dots. A floor that holds only on the unjoined square needs its own edge check.

**Cited and open.** One turn and the order have no such proof. Each gap's least, $\sqrt{2q\delta_q}$, is above zero; all of them stay above one positive number only if the turn's continued fraction has bounded digits, which is [open for every cubic](../turn/order.md#which-counts-crowd).

### A rounder pair in plastic's ring

The basis $3\alpha-1,\ \alpha,\ \alpha^4=\alpha^2+\alpha-1$ has determinant $-1$ and gives the turns $\alpha/(3\alpha-1)$ and $\alpha^4/(3\alpha-1)$. $3\alpha-1$ has norm 23, so they are $(9+4\alpha+3\alpha^2)/23\approx.5969$ and $(8+\alpha-5\alpha^2)/23\approx.2568$.

**Past measurement** on stored steps through 1,048,576 dots: the rounder pair crowds at 844,751 counts on the square, against 652,514 by powers. Its higher all-count floor does not keep more counts clear of 0.75. The checkout does not replay this census.

The steps are plastic's own two combined over 23 and rounded down. The numerators are within seven units, so the steps are each within $1+7/23$ units.

These fractional steps are not a library deal: `cover::combinations` deals whole combinations of $\alpha$ and $\alpha^2$, not fractions over 23.

This pair needs just two gaps checked to keep its full limit, and keeps it whichever way its two turns run. On the square itself a [bounded search](#the-best-pairs-found-in-each-ring) finds three pairs of this ring that keep more, each with an edge's help.

### Which gaps a closest pair can have

For plastic $\beta+\gamma=-\alpha^{-2}$ and $\beta\gamma=\alpha^{-1}$, so by powers $A=r+\alpha^{-2}p+\alpha^{-1}q$. Write the powers of the rest $\alpha^{-1}$ as $\alpha^{-k}=x_k+y_k\alpha^{-1}+z_k\alpha^{-2}$, from $(1,0,0)$ by $(x,y,z)\to(z,x+z,y)$. By powers $A=\alpha^{-k}$ exactly at $(q,p,r)=(y_k,z_k,x_k)$, and $B$ carries that triple to another basis: for the [rounder pair](#a-rounder-pair-in-plastics-ring) $(q',p',r')=(3z_k-y_k,\ z_k,\ x_k+z_k-y_k)$. A pair's **list** is these triples, entry $k$ for each $k\ge0$. Its gaps obey $q'_{k+3}=q'_{k+1}+q'_k$, and in the limit each is the rest times the one before. From entry 5 they run 1, 2, 2, 3, 4, 5, 7, 9, 12, 16, 21, 28, 37 by powers and 2, 1, 4, 3, 5, 7, 8, 12, 15, 20, 27, 35, 47 for the rounder pair.

**Proved** for the ideal turns of both pairs:

1. The positive gaps on the list are exactly the gaps within one spacing the short way round at some count. Each is already within it at the first count that holds it. For each such gap some entry carries the nearest whole numbers $p',r'$.
2. At every count of two or more, every closest pair on the unjoined square has such a gap.

The statements use only the entries whose whole numbers are the nearest: by powers entry 5, entry 7 and each from 8 on; for the rounder pair each from 5 on. By powers gap 1 is entry 5 and gap 2 is entry 7, the seventh power $1+2\alpha^{-1}+2\alpha^{-2}$ with $(q,p,r)=(2,2,1)$. The sixth power gives $(2,1,1)$, and 1 is not the whole number nearest $2\alpha=1.51$. For the rounder pair gap 1 is entry 6 and gap 2 entry 5. Every other early entry has a gap of zero or less, or a gap that a used entry has too, with whole numbers that are not the nearest: entries 1, 3, 4 and 6 by powers, 2 and 4 for the rounder pair.

**Why no gap is missing.** Counts of two and three hold only gaps 1 and 2. At a count $n\ge4$ take a gap $q'\ge2$ with $nt'^2\le1$, so $q'\le n-1$. With $h=C'/D'$ [as above](#from-a-gap-to-every-count), the [inequality](#any-basis-of-the-ring) bounds the size of $A$'s norm, the product of its three readings, by

$$\frac{(q'+ht')\,t'^2}{F^2}\le\frac{1+\max(0,\,h/2-1)/4}{F^2},$$

because $(q'+ht')t'^2\le1-1/n+h/n^{3/2}$. $h$ is under .6275 by powers and 3.0616 for the rounder pair, and the bound is under 3.324 and 3.162. Plastic's cubic has no root modulo 2 or 3, so [no number of its ring has a norm of size 2 or 3](neighbours.md#plastic-a-shortest-return-has-small-algebraic-norm): $A$ is a unit. Its first reading is at least $D'(q'-ht')\ge D'(2-h/2)>1$, and by the finite unit check of the same section a unit above one is a positive power of the rest. $A$ fixes its triple, so $(q',p',r')$ is an entry.

**Why 2 holds.** A pair's wrapped distance is no more than its distance on the square. By 1 it is enough that some two dots are within one spacing at every count from 4. Entry $k$'s last two readings multiply to $1/A=\alpha^k$, and the form is at least $\rho^2\Lambda'$ times the squared length of $(u',v')$: over .5373 by powers and .8093 for the rounder pair. So entry $k$'s differences have length $e_k\le\sqrt{\alpha^k/(\rho^2\Lambda')}$. That is under $1/2$ from entry 8 by powers and 6 for the rounder pair, which makes their whole numbers the nearest. From entry $K=13$ by powers and $K=11$ for the rounder pair it is under .220 and .237, less than dot 1's distance to its nearest edge, over .245 and .256. Dots 1 and $1+q'_k$ then stand $e_k$ apart on the square with no edge between them. The gaps increase from entry $K$, and the first reading gives $q'_{k+1}\le\alpha^{-k-1}/D'+he_{k+1}$. So at each count $n$ from $q'_k+2$ to $q'_{k+1}+1$

$$ne_k^2\le\frac{\alpha^{-1}/D'+(1+he_{k+1})\,\alpha^k}{\rho^2\Lambda'},$$

under .820 and .735 respectively: replace $e_{k+1}$ by its upper bound at $K+1$ (.191 and .206), then the right side decreases. Below $q'_K+2$, which is 14 dots by powers and 10 for the rounder pair, the pairs are read directly. By powers dots 1 and 2 serve at 4 dots, 0 and 4 at 5 and 6, 1 and 6 from 7 to 13. For the rounder pair dots 1 and 2 serve at 4 dots, 1 and 4 from 5 to 9. Each has squared spacings under .99.

**Reversing the ideal turns.** Every closest gap stays on the list in all four directions. Reversing either turn reflects that coordinate except at dot 0, and wrapped lengths do not change. None of the rounder pair's witnesses uses dot 0. By powers only the witness at five and six dots does, and every possible gap there, 1 through 5, is listed. The [check](#replay) finds these closest pairs, ties included:

| Turns reversed by powers | Five dots | Six dots |
|---|---|---|
| First | (1,2), (3,4) | (1,5) |
| Second | (0,3) | (1,5) |
| Both | (0,1), (1,2), (3,4) | (0,5) |

At five dots with the first turn reversed, alone or with the second, **no pair is within one spacing**. The tied pairs all take gap 1's short step in both coordinates. This extension concerns list membership, not which gaps win or how far the stored steps move.

**Why no positive gap is extra.** At a gap's first count use $q'_k$ itself in place of the next gap. From $K$ on,

$$(q'_k+1)e_k^2\le\frac{1/D'+(1+he_k)\,\alpha^k}{\rho^2\Lambda'}.$$

Replace $e_k$ on the right by its bound at $K$; the result decreases. Already at $K$ it is below gap 2's squared spacings at three dots. The [check](#replay) compares all earlier positive gaps using the nearest whole numbers, even where a gap repeats. **Gap 2 alone is widest at first appearance** on each ideal list. Its wrapped length in spacings is

$$\sqrt{3\big((2X-p')^2+(2Y-r')^2\big)},$$

where $X,Y$ are the two turns. By powers $(p',r')=(2,1)$ gives between .8829221 and .8829222; for the rounder pair $(1,1)$ gives between .9069991 and .9069992. Each is the least inclusive cutoff keeping its whole list: one spacing suffices, .75 misses gap 2 and the same gap only grows in spacings thereafter. This compares each gap at its own first count, not the shortest gap at each count. Gap 1 is already available at three dots.

**Proved for the ideal turns.** Keep instead only gaps that ever win or tie for closest on the square, still scoring each by its wrapped distance at $q'+1$ dots. The widest is now **gap 9 by powers** (between .768153 and .768154 spacings) and **gap 7 for the rounder pair** (between .763580 and .763581). So .75 still misses a winner. Neither origin pair takes the shortcut. At 11 and 9 dots respectively, dot 1 takes it and beats every other pair on the square. The distinction matters: for the rounder pair gap 8 is already shorter wrapped at nine dots, but its sole pair crosses an edge.

Use the same bound from entry 20 on, still bounding $e_k$ by its bound at $K$. It lies below the winning squared score for each deal. Among earlier entries the only wider gaps by powers are 2, 3, 7 and 28. At first appearance, dots (1, 2), (1, 6) and (8, 24) beat even the wrapped lengths of gaps 2, 7 and 28 respectively, hence beat them forever. At four dots the only pair at gap 3, (0, 3), loses to (1, 2); from five dots (0, 4) beats its wrapped length. For the rounder pair only gaps 2 and 4 are wider, beaten the same way at first appearance by (1, 2) and (1, 4). The [check](#replay) makes every exclusion strict.

**Not claimed.** The list is of candidates only. An entry need not be a closest pair's gap at any count. At the first count that holds a gap its only pair is dots 0 and $q'$, which an edge may cut, so an entry need not fit the square when it first appears. A pair with a listed gap need not crowd. Nothing is said of each dot's own nearest neighbour: a dot whose nearest is more than one spacing away is not covered. [Flat neighbours](neighbours.md) reads each dot's nearest by powers with the square's edges joined.

**Proved for whole steps through 4,294,967,296 dots.** The library deals whole steps on a circle of $2^{64}$, not the ideal turns, and cuts each share to 53 bits. For both deals, cut or not, the gaps within one spacing the short way round at some count through $2^{32}$ are exactly the listed gaps $0<q'<2^{32}$. They include every closest pair's gap on the square through that count.

A gap's wrapped distance and the distance of dots 1 and $1+q'_k$ move from their ideal lengths by under $2\sqrt2\cdot2^{32}$ step allowances together, each allowance $2^{-64}$ by powers and $30/23$ of that for the rounder pair. The two cuts move them by under $2\sqrt2\cdot2^{-53}$. Times $\sqrt n\le2^{16}$ that is under .00006 spacings, well inside the .005 left by .995 and the room at dot 1. So each listed gap in range still fits at its first count, and the closest stored pair has an ideal wrapped length under one spacing.

Nor can rounding bring in an unlisted gap. Allow $b=1.001$ spacings instead of one in the missing-gap argument. The norm is still below four: its bound becomes $b^2(1+\max(0,hb/2-1)/4)/F^2$, and the first reading is still at least $D'(2-hb/2)>1$. Every stored pair within one spacing therefore has a listed gap. Past $2^{32}$ dots nothing is claimed for whole steps.

**Proved for the drawn square.** For the same two deals every global closest pair of the Lab's binary32 centres still has a listed gap. Take the direct square, no transport or warp, from 16 through 4,194,304 dots. This concerns the points, not which counts the viewer measures. It need not be the same pair that wins before rounding.

For shares $u,v$ on the 53-bit grid the placement $(2u-1,0,2v-1)$ is exact in binary64: the nonzero coordinates are integers divided by $2^{52}$. Rounding to binary32 costs at most $2^{-25}$ per coordinate on $[-1,1]$, even for a point rounded onto an edge. In units of the side, the two ends of a pair together cost at most $\sqrt2\,2^{-25}$ in length. For both the short witness above and a rival, add $2\sqrt2\,2^{11}2^{-25}$ spacings to the .00006 allowance, since $\sqrt n\le2^{11}$. The sum is under .00025. The witness stays below one spacing from .995; any drawn winner then has ideal wrapped length below 1.001 and must be on the list. Thus the [stored beat](neighbours.md#plastic-on-the-unjoined-square-two-exceptions) still separates its indices.

### The best pairs found in each ring

Multiplying a basis by a unit changes no turn, and adding $\omega_0$ to another member moves a turn by a whole number. So a pair of turns is a first member up to units with, on the other two members, a whole matrix of determinant $\pm1$.

The bounded search tried primitive first members with coefficients of absolute value at most 8 (2,017 per ring up to sign). It improved a completion by adding or subtracting one of the last two basis members from the other. For the heptagon it also tried 52 determinant-$\pm1$ changes with entries of absolute value at most 2, up to sign. The score was the square's all-count floor in the best direction, checking for a shorter pair only at gaps inside the [finite cutoff](#from-a-gap-to-every-count). This is a search record, not a maintained replay or a global optimum.

**Proved: at most one completion of a first member can keep more than .5431**, up to exchanging or reversing the turns. A completion with $\rho^2>1/2$ has $2\lambda>\Lambda$ for the form's eigenvalues. A whole vector off both axes reads at least $2\lambda$; either axis reads at most $\Lambda$. Thus the axes are a shortest vector and a shortest one off its line. A second completion with $\rho^2>1/2$ must put a global shortest vector on an axis, hence one of the first completion's axes. Its other axis must be a shortest vector off that line, hence the first completion's other axis. Completions with $\rho^2\le1/2$ have $F\le(2/23)^{1/4}<.5431$.

The rows of $B$ are coefficients on $1,\alpha,\alpha^2$ in the indicated ring. $F$ is the ideal limit rounded down, not a measured minimum. Norms 37 and 185 tie exactly; equality of the printed figures alone would not establish a tie, and equal limits need not mean equal lattices.

| Ring, norm | Rows of $B$ | $F$ | Directions keeping $F$ |
|---|---|---:|---|
| Plastic, 359 | $(0,8,-9),(0,1,-1),(-1,13,-13)$ | .611503 | All except first alone reversed |
| Plastic, 37 | $(0,3,-2),(0,-1,1),(1,4,-4)$ | .610592 | All except first alone reversed |
| Plastic, 185 | $(1,-4,-6),(0,1,1),(0,1,2)$ | .610592 | First alone reversed |
| Seven, 167 | $(4,3,2),(0,0,1),(-1,-1,-1)$ | .534291 | First reversed, with or without second |
| Seven, 1,469 | $(5,-6,5),(2,-2,1),(3,-3,2)$ | .533392 | All four |

The [origin certificate](#when-the-edge-changes-the-floor) checks where the plastic leaders keep or lose their floors; plastic's [rounder pair](#a-rounder-pair-in-plastics-ring) keeps .598603 in all directions. Seven's norm 1,469 is its rounder pair: its turns are near .3053 and .5524, with $\rho=.9958$. Even seven's [ceiling](fields.md#the-ceiling), .5345, is below plastic's .5485 by powers. The heptagon form is a product of two lines, not positive as in the uniqueness argument above.

#### Which rows are one lattice

**Proved.** The coefficients of $A$ on $q,p,r$ are those of $f(x)/(x-\alpha)$ for the law's $f$. By Euler's lemma on the dual of powers (Serre, *Local Fields*, III §6), $\operatorname{tr}(\psi_j\omega_i/f'(\alpha))$ is 1 when $i=j$ and 0 otherwise. So $\psi_1,\psi_2$ span the plane lattice $L(\omega_0)$ of whole numbers $x$ with $\operatorname{tr}(x\omega_0/f'(\alpha))=0$, and the form is $\lvert m\psi_1+n\psi_2\rvert^2$ read at $\beta$. For a whole $g$, $x$ lies in $L(g\omega_0)$ exactly when $gx$ lies in $L(\omega_0)$:

$$L(g\omega_0)=g^{-1}\bigl(L(\omega_0)\cap g\,\mathbb Z[\alpha]\bigr).$$

Write the inner lattice's basis as $M\psi$ for a whole $2\times2$ matrix $M$. The larger row's form is then $\lvert g\rvert^{-2}$ times the smaller row's form at $M^\top$.

- **Same limit, exactly when $M^\top M=k\cdot1$.** Here $F^2=2\rho/\sqrt{\lvert d\rvert}$ with one $d$ for the ring, so two rows, each given by its completion with $\rho^2>1/2$, share a limit exactly when their forms have one $\rho$. If $M^\top M=k\cdot1$, the map $M^\top/\sqrt k$ is orthogonal, so both eigenvalues scale by one factor and $\rho$ is kept. Conversely, put $k=\lvert\det M\rvert$ and $N=M^\top/\sqrt k$, so $\det N=\pm1$ and the larger row's form is a positive multiple of $N^\top SN$, where $S$ is the smaller row's form with coefficients $a,b,c$. Both forms are positive, since plastic's other two readings are a complex pair. Positive forms with one determinant and one $\rho$ have the same eigenvalues, hence one trace: $\operatorname{tr}\big(S(NN^\top-1)\big)=0$. The entries $u,v,w$ of $NN^\top-1$ are rational, so $au+2bv+cw=0$. But $a,2b,c$ are independent over the rationals. With $t=\psi_1/\psi_2$, $a/c$ and $2b/c$ are the product and the sum of $t$'s readings at $\beta$ and $\gamma$, that is $N(t)/t$ and $\operatorname{tr}t-t$ read at $\alpha$. A rational relation $xa+2yb+zc=0$, multiplied by $t$, gives $xN(t)+(y\operatorname{tr}t+z)t-yt^2=0$. Since $\psi_1,\psi_2$ are independent, $t$ has degree three, so $y=0$, then $z=0$ and $x=0$. Hence $NN^\top=1$, that is $M^\top M=k\cdot1$. Comparing the two forms' determinants, which are those of $\omega_0^2$ and $(g\omega_0)^2$ times one constant, gives $k=\lvert N(g)\rvert$.
- **One lattice.** The rows are one lattice up to scale exactly when $L(\omega_0)\cap g\mathbb Z[\alpha]=sL(\omega_0)$ for a whole $s$, and then $L(g\omega_0)=(s/g)L(\omega_0)$. Conversely, a similarity of $L(\omega_0)$ onto a sublattice, direct or mirrored, is a whole Möbius map $\mu$ sending $\theta=\psi_2/\psi_1$ read at $\beta$ to its reading at $\beta$ or at $\gamma$. The law's discriminant $-23$ is not a square, so the automorphisms permute the three roots in every way. They carry a mirror to $\mu$ sending the reading at $\alpha$ to both other readings, which differ because $\theta$ is irrational. A direct $\mu$ fixes all three readings and is the identity, that is, multiplication by a whole $s$. The index is then $s^2$.
- **A prime norm is never one lattice.** If $g$ has prime norm $p$, the index of $L(\omega_0)\cap g\mathbb Z[\alpha]$ is 1 or $p$, and $p$ is not a square. Index 1 makes $g\mathbb Z[\alpha]$ the whole numbers $x$ with $p$ dividing $\operatorname{tr}(x\omega_0/f'(\alpha))$. The trace pairing is unimodular on the ring, so $\omega_0/p$ is in the dual $g^{-1}\mathbb Z[\alpha]$, $p$ divides $g\omega_0$, and $g\omega_0$ is no first member.

The exact lattice witnesses divide each larger first member by a smaller one and find $M$ (`cargo test --locked --offline --test flat_neighbours rows_with_one_limit`). Norms 23, 115 and 1,127 all keep the rounder pair's limit. The check also covers the composed row of norm 9,065 and the lines kept by the finiteness proof below.

| Rows | $g$ | Norm of $g$ | $M$ | One lattice |
|---|---|---:|---|---|
| 23 to 1,127 | $3+\alpha+2\alpha^2$ | 49 | $7\begin{pmatrix}0&1\\1&0\end{pmatrix}$ | yes |
| 23 to 115 | $-1+2\alpha$ | 5 | $\begin{pmatrix}2&1\\1&-2\end{pmatrix}$ | no |
| 37 to 185 | $-2-3\alpha-\alpha^2$ | −5 | $-\begin{pmatrix}2&1\\1&-2\end{pmatrix}$ | no |

Each $M^\top M$ is the norm's size times 1, which is why the limits agree exactly. The check decides one lattice by the form: the three coefficients $a,2b,c$ are whole numbers of the ring, since a number's two hidden readings multiply to its norm over it. The rows are one lattice exactly when these are proportional, up to exchanging $a$ and $c$ or changing the sign of $b$, because the completion with $\rho^2>1/2$ is [unique up to exchange and reversal](#the-best-pairs-found-in-each-ring). Rows 23 and 1,127 are proportional, with $L_{1127}=(2-\alpha^2)L_{23}$; rows 115 and 185 are not proportional to 23 and 37, and 115 is not proportional to 1,127. So **rows 115 and 185 refute the reading that a shared limit means one scaled lattice**. Their matrix of index 5 has orthogonal columns; two of the six whole sublattices of index 5 have that shape.

**Proved: one first member has infinitely many multiples that are one lattice with it.** Minkowski's bound for this field is $(3!/3^3)(4/\pi)\sqrt{23}<1.36<2$, so every ideal of $\mathbb Z[\alpha]$ is principal. Take a prime $p\ne23$ at which the law has a root modulo $p$; by Schur's theorem infinitely many primes divide values of a whole polynomial. By Dedekind, $p\mathbb Z[\alpha]=PQ$ with $P$ of norm $p$ and $Q$ of norm $p^2$, generated by $p/g$ and $g$. Let $C(m,n)$ be the norm of $m\psi_1+n\psi_2$, a whole binary cubic. Its discriminant is not zero: its roots are minus the three readings of $\theta$, which differ.

Suppose $p$ divides neither this discriminant nor the norm of $\omega_0$. Modulo $p$ the norm is a product $\ell_1\ell_2\ell_3$ of linear forms over the algebraic closure, $\ell_2,\ell_3$ from $Q$. Suppose some $m\psi_1+n\psi_2$, with $p$ not dividing both $m$ and $n$, lay in $Q$. Then $\ell_2$ and $\ell_3$ would vanish there, giving $C$ a repeated root modulo $p$. So $L(\omega_0)$ meets $Q$ in index $p^2$, the index of $pL(\omega_0)$, which lies in $Q$, and the two are equal. Hence $L(g\omega_0)=(p/g)L(\omega_0)$. Also $g\omega_0$ is a first member, since $p$ divides it only if $P$ divides $\omega_0$. These multiples have norms $p^2\lvert N(\omega_0)\rvert$, distinct for distinct $p$. Row 1,127 is the case $p=7$ for the rounder pair.

**Proved: infinitely many rows share 37's limit without being one lattice with it.** Apply the last result to the first member of norm 185. Its multiples are one lattice with 185, so they keep 185's limit, which is 37's. None is one lattice with 37, because 185 is not and being one lattice up to scale is an equivalence. Their norms $185p^2$ differ. The same holds for 23 through 115. These rows are one lattice with each other, so they show infinitely many rows but only two lattices. The check confirms the case $p=7$, $g=3+\alpha+2\alpha^2$: $g\omega_0=1-23\alpha-18\alpha^2$ has norm $-185\cdot49$ and is a first member, and no $m\psi_1+n\psi_2$ of 185's row with $7$ not dividing both $m$ and $n$ lies in $g\mathbb Z[\alpha]$, that is, has $(2-\alpha^2)(m\psi_1+n\psi_2)$ divisible by 7.

**Proved: the rows that share one row's limit hold finitely many lattices.** Let $\omega_0'$ be any first member of the ring with $\omega_0$'s limit. Take the least whole $H>0$ for which $G=H\omega_0'/\omega_0$ is whole, so $G\omega_0=H\omega_0'$; whole multiples are the case $H=1$. A whole factor leaves the trace condition unchanged, so $L(\omega_0')=L(G\omega_0)$, and the formula above gives a whole $M$ with $M^\top M=k\cdot1$. Write $M=mM_0$ with $m$ the whole content of $M$. $M_0$ has orthogonal rows of one length, $(a,b)$ and $\pm(-b,a)$, with $a,b$ coprime, $d=a^2+b^2$ and $k=m^2d$. Let $\psi_1'$ be the other row's first hidden number and $U=a\psi_1+b\psi_2$, so that $G\psi_1'=mU$.

0. **$\lvert N(G)\rvert=Hk$.** No whole number over 1 divides a first member, and the trace pairing is unimodular, so $x\mapsto\operatorname{tr}(x\omega_0/f'(\alpha))$ maps the ring onto the whole numbers with kernel $L(\omega_0)$. On $G\mathbb Z[\alpha]$ its values $H\operatorname{tr}(y\omega_0'/f'(\alpha))$ are exactly the multiples of $H$. So $L(\omega_0)+G\mathbb Z[\alpha]$ has index $H$ in the ring, and $L(\omega_0)\cap G\mathbb Z[\alpha]$ has index $\lvert N(G)\rvert/H$ in $L(\omega_0)$, which is $\lvert\det M\rvert=k$.
1. **$m$ divides $HN(\psi_1')$.** Multiplying $G\psi_1'=mU$ by $\psi_1'$'s other two readings shows $GN(\psi_1')/m$ is whole, so $GN(\psi_1')\omega_0/m=HN(\psi_1')\omega_0'/m$ is whole too. No whole number over 1 divides $\omega_0'$, so $m$ divides $HN(\psi_1')$.
2. **$d$ divides $N(U)$.** Norms give $m^3N(U)=N(G)N(\psi_1')=\pm Hm^2d\,N(\psi_1')$, so $N(U)=\pm d\cdot HN(\psi_1')/m$, a multiple of $d$ by 1.
3. **$d$ divides a fixed number.** Modulo $d$, $a^2\equiv-b^2$, so $U(a\psi_1-b\psi_2)\equiv-b^2(\psi_1^2+\psi_2^2)$. Whole numbers congruent modulo $d$ have norms congruent modulo $d$, and $b$ is prime to $d$, so $d$ divides $N(\psi_1^2+\psi_2^2)$. This is not zero, since $\psi_1^2+\psi_2^2$ is positive read at $\alpha$.
4. **Finitely many lattices.** The other row's lattice up to scale is the first one's at $M_0^\top$. The rows of $M_0$ span the vectors $(x,y)$ with $d\mid ay-bx$, so that lattice is fixed by the line $(a:b)$ modulo $d$, and only finitely many lines remain.

**Proved: rows 23 and 37 each share their limit with exactly two lattices.** For both, $N(\psi_1^2+\psi_2^2)$ is 5, so $d$ is 1 or 5. Of the two lines modulo 5 with $a^2+b^2\equiv0$, only $(2:1)$ has 5 dividing $N(a\psi_1+b\psi_2)$, in either row. Steps 2 and 3 are necessary conditions only, but both lattices they leave are attained: $d=1$ by the row itself, and $(2:1)$ by 115 and 185, whose $M$ has first row $\pm(2,1)$ and which are not one lattice with 23 and 37. So every row of the ring with 23's limit is one lattice with 23 or with 115, and every row with 37's limit is one lattice with 37 or with 185, whether or not it is a whole multiple.

**Further exact cases.** The same check gives $N(\psi_1^2+\psi_2^2)=37$ for plastic norms 359 and 167, leaving one line each, $(6:1)$ and $(1:6)$. Norm 173 gives 49; neither 7 nor 49 is a sum of two coprime squares, so every row with its limit is one lattice with it.

**Proved: rows 359 and 167 each share their limit with exactly two lattices.** A partner built from the row's own hidden numbers attains the line of index 37. More generally start with any first member $\omega_0$ and suppose $g=\psi_1^2+\psi_2^2$ has prime norm $p$. No factorization of $N(\omega_0)$ is needed.

1. **$g\omega_0$ is a first member.** A whole prime $q\ne p$ dividing it is prime to $g$, since $p$ lies in $g\mathbb Z[\alpha]$, so $q$ would divide $\omega_0$. Suppose instead that $p$ divides $g\omega_0$. Then $x\mapsto\operatorname{tr}(x\omega_0/f'(\alpha))$ takes every element of $g\mathbb Z[\alpha]$ to a multiple of $p$. The preimage of $p\mathbb Z$ has index $p$ because the map is onto. The ideal has the same index by the norm, so the two coincide. In particular both $\psi_1$ and $\psi_2$ lie in that ideal, making $g^2$ divide their squared sum $g$, impossible since $g$ is not a unit.
2. **The plane meets $g\mathbb Z[\alpha]$ in a square lattice of index $p$.** Step 0 above with $H=1$ gives index $p$.
   - Modulo $g$ the ring is the field of $p$ elements. Let $u,v$ be the residues of $\psi_1,\psi_2$; then $m\psi_1+n\psi_2\mapsto mu+nv$ maps the plane onto that field, with exactly that intersection as kernel.
   - Both residues are nonzero, since $u^2+v^2\equiv g\equiv0$ and the image is not zero. So $i=v/u$ has $i^2=-1$, and the kernel is the $(m,n)$ with $m+ni\equiv0$.
   - The kernel holds $(-n,m)$ whenever it holds $(m,n)$, so it is an ideal of the Gaussian integers of index $p$. It is therefore spanned by some $(a,b)$ and $(-b,a)$ with $a^2+b^2=p$.
3. **One limit, two lattices.** The rows of $M$ are $(a,b)$ and $(-b,a)$, and $M^\top M=p\cdot1$, so the partner keeps $\omega_0$'s limit. Its $g$ has prime norm, so the two are not one lattice.
   - The partner's hidden numbers are $(a\psi_1+b\psi_2)/g$ and $(-b\psi_1+a\psi_2)/g$, which span $L(g\omega_0)$.
   - Because $g\omega_0$ is a first member, some whole number pairs to 1 with it under the trace. Together with the two hidden numbers it is a basis of the ring.
   - The dual of that basis has first member $g\omega_0$, and its other two members complete the partner's rows.

For 359 and 167, 37 divides neither norm. The check divides each partner's first member by the row's. It finds $g$ equal to $\psi_1^2+\psi_2^2$ times a unit, finds $M$ on the kept line, and finds the partner's rows unimodular:

| Row | Partner's rows of $B$ | $g$ | $M$ |
|---:|---|---|---|
| 359 | $(3,2,22),(0,0,-1),(-1,-1,-9)$ | $7+11\alpha+6\alpha^2$ | $\begin{pmatrix}6&1\\-1&6\end{pmatrix}$ |
| 167 | $(-14,-5,-11),(5,2,4),(3,1,2)$ | $11+13\alpha+7\alpha^2$ | $\begin{pmatrix}1&6\\-6&1\end{pmatrix}$ |

Each partner is the construction times a unit, with whole multiples of the first member added to the other two; neither changes a turn modulo one. So every row of the ring with 359's limit is one lattice with 359 or with its partner, and likewise for 167.

**Which surviving lines give a partner?** The divisibilities in steps 2 and 3 are not sufficient. The two-gcd test also covers composite bounds. Put $O=\mathbb Z[\alpha]$ and

$$U=a\psi_1+b\psi_2,\qquad V=-b\psi_1+a\psi_2,\qquad
L=\mathbb ZU+\mathbb ZV,\qquad J=OU+OV.$$

The plane $L$ need not be primitive in $O$. It must be primitive **inside the ideal $J$**: every element of $J$ in the rational span of $L$ must belong to $L$. To test this, use the six columns $U,\alpha U,\alpha^2U,V,\alpha V,\alpha^2V$ in the power basis. Let $r$ be the gcd of the absolute determinants of all triples, and $s$ the gcd of $|\det(U,V,w)|$ as $w$ runs over those columns. Then

$$[J\cap\operatorname{span}_{\mathbb Q}L:L]=s/r,\qquad
\text{the line is attained exactly when }s=r.$$

**Proof.** The columns generate $J$ over the integers, so their maximal minors have gcd $[O:J]=r$ by Smith reduction. A determinant of three elements of $J$ is $r$ times their determinant in coordinates over a basis of $J$. By linearity in $w$, taking the gcd against all six generators gives the same result as against the three basis vectors. So $s$ is $r$ times the gcd of the two-row minors of the coordinate pair $U,V$ in that basis. By Smith reduction again, $s/r$ is the displayed plane index.

* **Necessity, even for a fractional multiplier.** The finiteness proof gives the partner's hidden lattice as $\lambda L$ with $\lambda=m/G$. Since $\lambda U,\lambda V$ are whole, $\lambda J\subseteq O$. A missing element of $L$ in its rational plane inside $J$ would therefore stay missing after scaling, but a pair belonging to a basis of $O$ cannot have such a hole.
* **Sufficiency.** Here we use principality, proved above. Write $J=gO$. With index one, $U/g,V/g$ extend to a basis of $O$. Take the integral dual under the trace pairing to get the partner's rows. In the complex reading, the new form differs by an orthogonal change of axes and a factor $d/|g(\beta)|^2$. The eigenvalue ratio stays fixed, so in the stated regime the limit agrees. This does not compare finite placements.

**A false positive.** The same `rows_with_one_limit` test gives $r=s=37$ for the two constructed lines above. In contrast, use rows $(-3,-1,1),(1,1,0),(1,0,0)$, with first norm $-25$. The hidden pair is $2+\alpha,1+\alpha^2$. Its form has trace 5 and four times its determinant is $17-\alpha+11\alpha^2>200/9$ (increasing from $\alpha=3/4$ to the root). Thus the determinant exceeds $2/9$ of the squared trace, equivalent to $\rho^2>1/2$.

The bound is 25. At index 5 both $(1:2)$ and $(2:1)$ pass, with $N(U)=95,85$ respectively. But each gives $r=5,s=25$: the plane misses a factor of five even inside $J$. At index 25 the only primitive choices up to quarter turns are $(3:4)$ and $(4:3)$; neither passes norm divisibility. So only the original lattice remains up to scale.

**Which point is missing?** Let $P=\mathbb Z\psi_1+\mathbb Z\psi_2$ be primitive in $O$, as every hidden pair is. Since $a,b$ are coprime, $P/L\cong\mathbb Z[i]/(a+bi)$ is cyclic of order $d$, generated by $\psi_1$. Primitivity gives $J\cap\operatorname{span}_{\mathbb Q}L=J\cap P$. Let $e$ be the additive order of $\psi_1$ modulo $J$, so that $P/(J\cap P)$ has order $e$. Then $(J\cap P)/L$ is the subgroup of order $d/e$ of a cyclic group. It is therefore cyclic, generated by $e\psi_1$, and $s/r=d/e$. For each prime $p$ dividing $d$, $(d/p)\psi_1$ has order $p$ modulo $L$. It lies in $J$ exactly when $p$ divides $d/e$. It is then a point of $J$ in the plane that $L$ misses, while $p$ times it is $d\psi_1=aU-bV\in L$. The line is attained exactly when no prime of $d$ gives such a point.

**Checked** by the same test. A column reduction writes each missing point as a whole combination of the six generators. A second reduction confirms the point is outside $\mathbb ZU+\mathbb ZV$.

- **The $(1:2)$ line of the norm $-25$ row.** Here $U=4+\alpha+2\alpha^2$ and $V=-3-2\alpha+\alpha^2$, and $\psi_1=2+\alpha$ itself is missing: $2+\alpha=-(4\alpha+3\alpha^2)U-(4+5\alpha)V$.
- **Both index-5 lines.** Each has $e=1$, so $d/e=5=s/r$.
- **The two index-37 lines.** Each has $e=37$ and no missing point.
- **A proper intermediate order.** The pair $u=-2-2\alpha-\alpha^2$, $v=-2-\alpha+\alpha^2$ is primitive: its minors $-2,-4,-3$ have gcd 1. At $(3:4)$, $d=25$ and $e=5$. Here $u$ is not in $J$ but $5u$ is, so $5u$ is a missing point of order five and $s/r=5$.

The determinant ratio gives only the index; the missing point names an element. This is arithmetic of the plane and the ideal alone. The last pair comes directly from its coefficients, not from a search row. It does extend to a basis: $\det(1+\alpha,u,v)=1$ in power coordinates. The missing-point test uses no form and makes no claim about the cut $\rho^2>1/2$. Run `cargo test --locked --offline --test flat_neighbours rows_with_one_limit`.

**How many layers are missing at each prime?** Write $u=\psi_1,v=\psi_2$, and use the source ideal $I=Ou+Ov$, not necessarily $O$. For $p^h\Vert d$ and $0\le j\le h$,

$$p^j\mid s/r\quad\Longleftrightarrow\quad p^{h-j}u\in J+p^h I.$$

Indeed $du=aU-bV$ and $dv=bU+aV$, so $dI\subseteq J$. On $I/J$, multiplication by $p^h$ kills the $p$-primary part and is invertible on every other part. Membership therefore asks exactly whether the $p$-part of $u$ has order dividing $p^{h-j}$. Its order is $p^{v_p(e)}$, giving the test since $s/r=d/e$. Multiply the largest passing powers to recover the index. At 25 above, $5u$ passes but $u$ fails: one missing layer, not two. Neither partner at 37 loses a layer.

For a mixed check take $u=\alpha-3,v=\alpha u$, primitive by the unit minor on $\alpha,\alpha^2$. Here $I=uO$ has index 35. At $(1:8)$, $d=65$ and $J/u=(1+8\alpha,\alpha-8)=(65,\alpha-8)$. Its quotient sets $\alpha=8$, so has order $\gcd(65,8^3+8^2-1)=5$. Thus $u$ fails membership at 5 and passes at 13: only 13 is missing. Using $5O$ instead of $5I$ would wrongly pass at 5: modulo 5, $J=u(5,u)$ gives $(u^2)=(u)$ because 3 is a simple root of $x^3+x^2-1$. The replay reduces against the twelve generators of $J+p^h I$ independently of the determinant check $s/r=2275/175$.

**Proved: neither index-37 partner lies in the search box, even up to a unit.** Since $\alpha^3=1-\alpha^2$, the determinant of multiplication by $x+y\alpha+z\alpha^2$ is

$$\begin{vmatrix}x&y&z\\z&x&y-z\\y-z&z&x-y+z\end{vmatrix}
=x^3-x^2y+x^2z-3xyz+2xz^2+y^3-y^2z+z^3.$$

For $\lvert x\rvert,\lvert y\rvert,\lvert z\rvert\le8$ its absolute value is at most $11\cdot8^3=5{,}632$. The partners' absolute norms are $37\cdot167=6{,}179$ and $37\cdot359=13{,}283$, unchanged by multiplying by a unit. These rows are constructed, not search winners. Only their limits are claimed: the score on the square can fall below $F$ inside the finite cutoff, which has not been checked for either partner.

**Heptagon cycle.** The [cycle $\sigma$](fields.md#three-places-per-row) preserves norm. Both nontrivial powers lower the limit when carrying the whole basis in each checked case (norms 167, 1,469, 421 and 29). Replay `cargo test --locked --offline --test flat_neighbours the_heptagons_cycle`; it does not repeat the search.

#### When the edge changes the floor

**Proved** for the ideal plastic bases of norms 37 and 359, starting at dot 0. Each beats the rounder pair's floor. Exchanging the turns reflects the square. Reversing just one turn reflects nonzero shares but leaves the origin fixed. The only wrapped shortcuts below the respective limits are gap 2 at three dots and gap 4 at five; reversing the first alone admits them at the origin.

For the [finite cutoff](#from-a-gap-to-every-count), the [integer check](../../../../tests/flat_neighbours.rs) brackets $\alpha$ between .754877666246 and .754877666247 by substitution in $\alpha^3+\alpha^2=1$. It gives $(Fh)^2<7$ and $<51$ respectively.

To reproduce the floors, scale the product of the two hidden readings by $D'$. The resulting form has determinant $23/4$ and trace $D'\sum_{i=1,2}\lvert N(\psi_i)/\psi_i\rvert$ using the [coefficients above](#how-round-the-product-is). Its larger eigenvalue is $1/F^2$, so the trace is $1/F^2+23F^2/4$, decreasing in $F^2$ below $2/\sqrt{23}$. The check brackets each floor in the indicated millionth and the rounder pair's between .598603 and .598604.

At the first count $q'+1$ for each possible gap only the listed shortcuts fall below $F$. Both have a negative first step and a positive second step after subtracting nearest integers. From the origin the first goes the long way and the pair clears $F$; reversing the first turn admits the shortcut. Even wrapped, each clears $F$ one count later and thereafter. The [limit inferior](fields.md#which-side-of-the-form) makes $F$ sharp: dot 1 takes arbitrarily short steps uncut at $q'+2$ and $(q'+2)/q'\to1$.

#### Stored steps at the edge

**Proved through $2^{32}$ dots.** Use the three plastic bases in the [search table](#the-best-pairs-found-in-each-ring) exactly as written. Form both forward steps from plastic's two words: divide the whole numerator by the positive absolute norm (change the numerator's sign for a negative norm), round down and reduce modulo $2^{64}$. A whole turn added before division changes nothing. Reverse by negating the **finished word**, not by rounding a negative turn down. Multiply by the dot index modulo $2^{64}$, then take the high 53 bits. The origin stays zero in every direction.

| Absolute norm | Step allowance $u$ | Exceptional gap at counts | Both forward | Second reversed | First reversed | Both reversed |
|---:|---:|---|---:|---:|---:|---:|
| 359 | 385/359 | 4 at 5 | .611479 | .611479 | .572549 | .611479 |
| 37 | 45/37 | 2 at 3 | .610565 | .610565 | .592467 | .610565 |
| 185 | 205/185 | 1 at 2, 3 at 4 and 5, 20 at 21 | .607439 | .546017 | .610568 | .601138 |

These are lower bounds in spacings, not measured minima or ideal limits. The [same interval check](#when-the-edge-changes-the-floor) gives $(Fh)^2<33$ for norm 185, with $F$ between .610592 and .610593. It brackets each exceptional wrapped length below $F$ in spacings at the last count shown and above it one count later; every other candidate clears $F$ on first appearance. Reversing the first turn alone blocks all three shortcuts at norm 185, including both starts at gap 3 and five dots.

Outside those cases subtract the [stored-step allowance](#from-a-gap-to-every-count) from the lower millionth of $F$. The largest sum of absolute nonconstant numerator coefficients is 26, 8 and 20 respectively; reversal preserves the error. Using $92682>\sqrt{2\cdot2^{32}}$ costs at most 24, 27 and 24 millionths respectively. At the exceptions, read every pair $i,i+q$ with $0\le i<n-q$ on the actual cut grid. Take the integer square root of $n$ times the sum of squared coordinate differences, divide by $2^{53}$ and round down to millionths. Take the lesser bound. This does not assume that a rounded dot stays on the same side of an edge.

**Proved for the [Lab's direct square](../../../../viz/docs/sources.md#how-far-apart-are-the-drawn-centres), 16 through $L=2^{22}$ dots.** Price the steps, 53-bit cut and [binary32 placement](#which-gaps-a-closest-pair-can-have) together, not by subtracting again from the table. In spacings one pair loses at most

$$
\sqrt{2L}\,\frac{(L-1)u+2^{11}+2^{39}}{2^{64}} < .000087 .
$$

Use $2897>\sqrt{2L}$ and even the largest $u=45/37$. Thus **37 and 185 both keep .610505** in their winning directions. The three millionths between their stored bounds at the larger ceiling give neither an advantage at this precision here. These bounds do not order the actual minima.

In fact all four directions keep .611416 for 359 and .610505 for 37: their exceptions precede the first Lab count. For 185 only gap 20 at 21 dots remains. On the cut grid the origin pair clears .610592 unless both steps run forward, when it clears .607439. Placement alone costs under one millionth there. Thus all but both forward keep .610505, and both forward keep .607438.

The rational cutoff and origin cases replay with `cargo test --locked --offline --test flat_neighbours the_origin_blocks`.

#### Which gaps their closest pairs can have

The [list](#which-gaps-a-closest-pair-can-have) reaches these two pairs through their rows of $B$: entry $k$ has the gap $3z_k-2x_k$ for norm 37 and $8z_k-9x_k$ for norm 359, with the same recurrence. An entry with a negative gap stands for that gap with all three signs changed. From entry 6 the gaps run 1, 4, 2, 5, 6, 7, 11, 13, 18, 24, 31, 42, 55 for norm 37 and −1, 7, −2, 6, 5, 4, 11, 9, 15, 20, 24, 35, 44 for norm 359.

**Proved** for the ideal turns of both pairs, whichever way each turn runs:

1. A gap whose wrapped distance is at most one spacing at some count is the gap of an entry, and that entry's whole numbers are the nearest to the gap's turns.
2. At every count of two or more, every closest pair on the unjoined square has such a gap.
3. Every gap on the list is within one spacing at the first count that holds it, except gap 3 for norm 37 and gaps 7 and 8 for norm 359. Those three are farther than one spacing at every count, so these lists are not exact as the first two are.
4. Among the listed gaps within one spacing, **gap 4 for norm 37 and gap 6 for norm 359** are widest at first appearance: between .8722020 and .8722021 spacings, and between .9047063 and .9047064. Each is the least inclusive cutoff that keeps every gap within one spacing at some count.

**Why 1 holds.** The argument for the first two pairs starts later here because $h$ is larger: under 4.1524 for norm 37 and 11.606 for norm 359. Take a gap $q'\ge G$ within one spacing at a count $n\ge n_0$, where $G=3$ and $n_0=4$ for norm 37, $G=6$ and $n_0=7$ for norm 359. Then $q'\le n-1$ and $t'\le1/\sqrt n$, so

$$(q'+ht')\,t'^2\le1-\frac1n+\frac h{n^{3/2}}\le1+\frac{\max(0,\,h/\sqrt{n_0}-1)}{n_0}.$$

Over $F^2$ that is under 3.405 and 3.97, so the norm argument alone leaves only units from four dots for norm 37 and from seven for norm 359. The first reading of $A$ is at least $D'(G-h/\sqrt{n_0})>1$, so $A$ is a positive power of the rest and its triple an entry. A count below $n_0$ holds only gaps up to $n_0-2$, and those gaps are read directly, for every count. Gaps 1 and 2 are entries 6 and 8 of both lists. For norm 359 gaps 4 and 5 are entries 11 and 10, and gap 3 is over one spacing at four dots, its first count and its closest.

**Why 2 holds.** Counts of two and three hold only gaps 1 and 2. From four dots it is enough, by 1, that some two dots are within one spacing. The form is over .749 and .608 times the squared length of $(u',v')$. So entry $k$'s length $e_k\le\sqrt{\alpha^k/(\rho^2\Lambda')}$ is under $1/2$ from entry 6 for norm 37 and from entry 7 for norm 359, which makes their whole numbers the nearest. From entry $K=14$ of both lists it is under .1615 and .1792, less than dot 1's distance to its nearest edge, over .164 and .203. The gaps increase from entry 14, and the [same bound](#which-gaps-a-closest-pair-can-have) on $ne_k^2$ is under .660 and .707 there. Below $q'_K+2$, which is 20 dots for norm 37 and 17 for norm 359, the pairs are read directly. For norm 37 dots 1 and 3 serve from 4 to 8 dots, 1 and 8 from 9 to 18, 1 and 14 at 19. For norm 359 dots 1 and 3 serve at 4 and 5 dots, 1 and 5 from 6 to 15, 1 and 10 at 16. Each has squared spacings under .99.

**Why 3 holds.** From entry 14 that bound covers each gap's first count, $q'_k+1$. Every gap of entries 0 to 13 is read at its first count, and only the three named are over one spacing there. A gap is closest in spacings at its first count. Gap 7 for norm 359 is entry 7 with its nearest whole numbers: a unit's own triple can stay over one spacing.

**Why 4 holds.** The three gaps that 3 names are left out: they are farther than one spacing at every count, so no cutoff of one spacing or less sees them, and no closest pair has them by 2. From entry 14 on, the [bound at a gap's own first count](#which-gaps-a-closest-pair-can-have) is already under the widest's squared spacings, and it decreases. Every other gap of entries 0 to 13 is read at its first count with its nearest whole numbers and falls strictly below. The widest's wrapped length is $\sqrt{(q'+1)\big((q'X-p')^2+(q'Y-r')^2\big)}$ with $(p',r')=(-1,6)$ for gap 4 of norm 37 and $(1,9)$ for gap 6 of norm 359. Gap 2, the widest on the first two lists, is not the widest here. By 1 a gap within one spacing at some count is listed, and it is closest in spacings at its first count, so the figure is the least cutoff that keeps it.

**Why the direction does not matter.** Reversing a turn reflects every dot but dot 0, which stays at its corner. It changes no wrapped distance, and 1, 3 and 4 are statements of wrapped distances. No pair used for 2 has dot 0: they are dots 1 and $1+q'_k$ and the pairs just named. Exchanging the turns reflects the whole square. The [floors above](#when-the-edge-changes-the-floor) are different: reversing just the first turn loses them.

**Not claimed.** These are statements of the ideal turns. Nothing is claimed here for whole steps on the circle of $2^{64}$ or for shares cut to 53 bits. As for the first two pairs, a listed gap need not be a closest pair's at any count.

### The lists read blind

By powers, seven's stored turns have 48 wrapped gaps below 1,048,576 that are within one spacing at their first count. Given only those gaps in increasing order, Stream's chain reader makes no forecast; exact inference on the whole list returns no recurrence through order 12. A refusal in a short window alone would not establish that.

Retain the sign and one power of the gap's unit $\pm t^i(1+t)^j$ ([three places per row](fields.md#three-places-per-row)). At $i=-1$, $j=3,\ldots,9$, the first six signed gaps identify $x^3=2x^2+x-1$ and forecast the seventh. The [control](#replay) verifies the actual stored lifts. It makes no claim about all columns or a general multiport forecast.

### What the field decides

The [norm of a closest pair's gap](fields.md) restricts which numbers can occur. For seven and fourteen it leads to [three places per row](fields.md#three-places-per-row). The same readings give [the ceiling](fields.md#the-ceiling) and tell [when a learned cubic's three rests pass round](fields.md#sevens-law-and-the-eisenstein-primes).

## On the square

The [square page](square.md) distinguishes closest pair, largest hole and crowded dots. Multiplying by the unit transports a lattice of offsets, not the square's edges.

### How often and how many

The [logarithmic means](square.md#how-often-and-how-many) give equal weight per doubling. The existence of any qualifying pair depends on the union of gap intervals; the fraction of dots crowded also depends on the end ranges for the smallest qualifying gap.

## On the cylinder

The cylinder's first share goes round it and the second runs along it. Only the first wraps, so exchanging the turns is not a reflection. In the [small control](#replay) it changes a pair distance for each law, while the square keeps every distance.

A cylinder's largest hole uses distance along its surface; nearest-pair marks may instead use straight chords. By plastic's powers neither distance marks a dot at two. At three, dots 0 and 2 are .8829 spacings apart along the surface and .6018 by chord. A cutoff of 0.75 marks both only by chord. The [Lab comparison](../../../../viz/docs/lab.md#what-do-the-square-and-cylinder-measure) reads the marks on drawn centres rather than making those two metrics interchangeable.

**Proved.** Joining the seam shortens distances and lengthens none, so no point of the cylinder is farther along it from its nearest dot than the same point of the square is from its nearest: for the same two shares the cylinder's largest hole is no larger than the square's.

**Proved.** Let $\Delta$ be the shorter angular difference in turns, between 0 and $1/2$. The circumferential chord is $(2/\pi)\sin(\pi\Delta)$ against a wrapped length $2\Delta$. Its ratio to that length is $\sin(\pi\Delta)/(\pi\Delta)$, taken as one at zero. This factor is at least $2/\pi$ by concavity of sine, and at least $1-\pi^2\Delta^2/6$. The axial distance does not shrink. Thus $2/\pi$ times the wrapped bound is safe on the cylinder before rounding, not the square's bound as it stands.

**Proved for both ideal plastic deals.** The [two averages](#how-often-and-how-many) carry over to the cylinder, either turn round, for both surface and chord. The logarithmic means are the same; neither ordinary running average converges. Through $N$ dots, joining the seam changes the yes-or-no answer at only $O(\log N)$ counts. Changing surface to chord changes **any mark** at only $O(\log N)$ counts. We do not claim this last bound for joining the seam.

For a gap $q$ take the shorter differences $x,y$ in turns round and up. In units of the side put $a=x^2+y^2$, $b=(\sin(\pi x)/\pi)^2+y^2$. For $n\ge16$ a pair that crowds by chord must take the short height difference: the long one is at least half a side. Thus $nb<\tau=9/16$. The chord inequalities give $b\ge4a/\pi^2$ and $a-b\le\pi^2x^4/3$. Hence

$$na<\tau+\frac{\pi^2}{3n}(\pi^2\tau/4)^2<1.$$

So $q$ is [listed](#which-gaps-a-closest-pair-can-have). There are only $O(\log N)$ such gaps below $N$ since the late ones grow geometrically. If a mark changes from surface to chord, some pair at such a gap satisfies $\tau/a\le n<\tau/b$. That interval has width $\tau(a-b)/(ab)\le\tau\pi^4/12<5$, however many pairs it affects.

For the seam alone, if a surface pair crowds then the short step also fits on the square from dot 1 for every sufficiently late gap, except at $n=q+1$. Each fixed early gap eventually stops crowding. This gives the count bound for $I$. Even when $I$ agrees, newly marked ends can lie along the seam, but only within $.75/\sqrt n$ of it. The same disjoint disks as on the square bound their number by $O(\sqrt n)$.

Thus the ordinary averages of $I$ and $D$ differ from the square's by at most $O(\log N/N)$ and $O(N^{-1/2})$ respectively. With weights $1/n$ both differences have bounded sums: each doubling interval starting at $2^j$ contributes at most $O(j/2^j)$ from exceptional counts, and the edge terms sum like $n^{-3/2}$. Dividing by $\log N$ gives the stated transfer. This argument concerns neither holes nor rounded centres.

## What a caller takes from this

- For an unknown count, the norm gives an all-count floor before rounding. The floor and the [stored-step allowance](#from-a-gap-to-every-count) answer different questions.
- For a known count, a wrapped lower bound above the threshold after subtracting the rounding allowance rules out crowding on the square. A lower bound below the threshold does not: check that the pair fits without crossing an edge.
- A higher floor does not guarantee a smaller hole or fewer crowded dots. Keep plastic by powers for general use; the alternative bases remain research comparisons.

## Limits

The ideal floor is not a guarantee for placed points on the sphere or disk, in floating-point coordinates, or on the drawn torus. The cylinder chord shrinks distances differently from its surface. The [square gap lists](#which-gaps-a-closest-pair-can-have) and [stored- and drawn-coordinate allowances](#stored-steps-at-the-edge) state their own ranges.

## Replay

The first command checks the cubic resolvent, seven versus plastic, the heptagon's blind refusal and keyed forecast, and the square/cylinder counterexamples. The second is a separate rational check of the gap lists, strip, edge cases, and same-limit lattices, not a rerun of the count or basis searches.

```sh
cargo test --locked --offline --features experimental --lib bands::shape::pairs::flat
cargo test --locked --offline --test flat_neighbours
```
