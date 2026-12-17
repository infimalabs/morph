# Holes and crowded dots on the square

A spacing at $n$ dots is $2/\sqrt n$ on the square of side two. The [flat charts](turns.md) give the turns, [floors](turns.md#the-floor-two-turns-keep) and [exact checks](turns.md#replay).

## On the square

**What the unit moves. Proved for ideal turns.** In the [gap coordinates](turns.md#how-round-the-product-is) write the real reading as $D'q'+c\cdot e$ (choose its sign), $e=(u',v')$, $|c|=C'$, and the complex one as $He$. Multiplication by plastic's number $R=1/\alpha$ permutes the whole triples since it is a unit. The other roots of $x^3-x-1$ have product $1/R$ and sum $-R$. Choose the upper one. Its angle $\theta=\arccos(-R^{3/2}/2)$ is an [irrational part of a turn](fields.md#which-side-of-the-form). Thus for the image $(q_*,e_*)$,

$$He_*=R^{-1/2}e^{i\theta}He,\qquad
|q_*-Rq'|\le C'(R|e|+|e_*|)/D'.$$

For short steps $|e|=O(n^{-1/2})$ the index error is $O(n^{-1/2})$ too, since $H$ is invertible. For dots themselves take the two floors instead of nearest integers, so $-e$ lies in the unit square. The index error is then bounded independently of $n$: only a bounded strip at either end of $[0,Rn)$ can change membership by the index test, including rounding the count. But the image of the square of offsets has area $1/R$, not one. Keep all integer lifts and cut again to get the next deal; turning just the original dots misses other lifts. Neither the edge nor a hole touching it is carried along by the unit.

**Proved.** Exchanging the two turns reflects the square in its diagonal and keeps every distance. The [replay](turns.md#replay) contrasts this with the cylinder, where only one share wraps. A floor for the closest pair does not bound the largest hole.

**Proved.** By two turns, a pair of dots with index gap $q$ has one end among the first $n-q$ dots and the other among the last $n-q$. For a gap no smaller than $q_{\min}$ both ranges lie inside those of $q_{\min}$. So if $q_{\min}$ is the least gap with a pair under 0.75 spacings, at most $\min(n,\,2(n-q_{\min}))$ dots are crowded: the longer the least gap, the more dots are sure to be spared.

**Proved for two turns.** Let $q$ be the least gap of a crowded pair and $t$ its wrapped length in shares. If the ideal turns keep $F$ wrapped, then $F^2\le(q+1)t^2$ at the gap's first count, while $nt^2<9/16$ now. Hence $q+1>16F^2n/9$. Only the first and last $n-q$ arrivals can crowd. That gives fewer than $.9303n+2$ crowded dots by plastic's powers and $.7260n+2$ by its rounder pair: a middle stretch of at least $.0697n-2$ or $.2740n-2$ stays clear. For stored steps use the [reduced floor](turns.md#from-a-gap-to-every-count) through $n$ instead of $F$: the error bound on $t$ applies at any starting index, even after scaling by $\sqrt{q+1}\le\sqrt n$.

For seven and fourteen by powers, [every gap whose pairs crowd](fields.md#seven-and-fourteen-a-unit-for-every-such-gap) has a unit for its number, even for the cut shares through $2^{32}$ dots: its wrapped distance is shorter than one spacing.

**Which ends does an edge spare?** When a single gap $q>n/2$ qualifies, no two pairs share an end. Each of its $n-q$ pairs that crosses an edge leaves two dots unmarked. With a second, longer gap, only ends unmarked by the first can add to the count. For $q<n/2$ some dots have two partners, so losing one pair need not spare either end.

**Inferred.** With one turn and the order, suppose $\sqrt{n\delta_q^2+q^2/n}$ is below .75 by more than the share rounding allowance. Then every index $q\le i<n-q$ has a close partner: the two signed turn offsets are opposites of magnitude at most half a turn, so at least one stays in the unit interval. The order never wraps.

## How often and how many

For the ideal unjoined square let $I(n)$ be 1 if any pair is strictly under .75 spacings, 0 otherwise, and $D(n)$ the fraction of distinct dots with such a neighbour. Their logarithmic means $\lim_{N\to\infty}\sum_{n=2}^N f(n)/n\,/\,\log N$ give equal weight per doubling. The argument below reduces each mean to an angular integral for powers, plastic's rounder pair and the bases of norms 37, 185 and 359. It does not give a limit for the stored words.

**Why the same list argument applies.** At any fixed basis here a wrapped step under .75 spacings has absolute norm at most $(9/16+o(1))/F^2<2$ as $n$ grows, by the [norm bound](turns.md#from-a-gap-to-every-count). So it comes from a unit. The first reading grows in magnitude since bounded gaps cannot stay that short. Up to sign it is therefore a late power of $R$ as in [plastic's list](turns.md#which-gaps-a-closest-pair-can-have). Conversely the two errors of those powers tend to zero, so eventually their lifts use the nearest integers. This needs no claim about early entries for norm 185. Reversing a turn preserves wrapped lengths and reflects all dots except the origin. The estimate below allows its first pair to be lost; finitely many initial counts have zero weight in the limit.

**Which step wins.** Write $R=1/\alpha$, $L=\log R$, $C=2/\sqrt{23}$ and $\tau=9/16$. In the [gap list](turns.md#which-gaps-a-closest-pair-can-have) call the late gaps $q_k$ and their wrapped lengths $t_k$. The complex reading of $R^k$ has length $R^{-k/2}$ and argument $k\theta$, where $\cos\theta=-R^{3/2}/2$ by the sum of roots. Undoing the map to that reading stretches along perpendicular axes by $1/\sqrt{\Lambda'}$ and $1/(\rho\sqrt{\Lambda'})$. Thus, measuring phase $u=\phi+k\theta$ from the first axis and using the [determinant](turns.md#how-round-the-product-is),

$$t_k^2=D'R^{-k}G(u),\quad G(u)=C(\rho\cos^2u+\rho^{-1}\sin^2u),\qquad q_k=R^k/D'+O(R^{-k/2}).$$

The last estimate uses the first reading's error at most $C't_k$. A shorter earlier step must be listed too: at $q_k+1$ the late entries have squared spacing at most $C/\rho+o(1)<1$, so the same unit argument applies with 1 in place of $9/16$ (the ring has no norms of size 2 or 3). Finitely many early steps cannot compete forever. For $j>0$ the new step beats entry $k-j$ when $R^jG(u-j\theta)-G(u)>0$. Write $G=m-a\cos 2u$. The constant $m(R^j-1)$ beats the amplitude $a\sqrt{(R^j-1)^2+4R^j\sin^2 j\theta}$ exactly when

$$(1/\rho-\rho)|\sin j\theta|<R^{j/2}-R^{-j/2},$$

since $m^2-a^2=C^2$. Equality gives tangency. For $j\ge3$ the right side already beats $1/\rho-\rho$ for every row. At 1 and 2 only powers fail, on both tests. So **every late entry of the rounder pair and the three leaders sets a wrapped record**. Powers lose on open arcs and win near zero, infinitely often each: $\theta/\pi$ is [irrational](fields.md#which-side-of-the-form), and the phases are uniform modulo $\pi$ (each nonconstant Fourier mode averages to zero by geometric summation). A record need not fit from the origin.

**Which dots count.** In $q_k<n\le q_{k+1}$ put $x=\log_R(n/q_k)$. Up to a vanishing change of endpoints this is $0<x\le1$, and gap $q_{k-j}$ crowds the joined square where $R^{j+x}G(u-j\theta)<\tau$. Only $0\le j\le J=\lfloor\log_R(\tau/(C\rho))\rfloor$ can qualify: 2 by powers, 1 for all other rows. Indeed $G\ge C\rho$ and $R^{J+1}C\rho>\tau$. Set

$$b_j=\min(1,\max(0,\log_R(\tau/G(u-j\theta))-j)),\qquad B_j=\max_{j\le i\le J} b_i,\quad B_{J+1}=0.$$

Any qualifying gap suffices for $I$, except possibly at its first count: dot 1 takes every sufficiently short step. But for $D$ the **smallest** qualifying gap $q$ matters, the oldest entry. Its end ranges contain every other gap's ends. They are eventually disjoint since $(q+1)/n>F^2/\tau>1/2$ by the [floor](turns.md#from-a-gap-to-every-count). Of its $n-q$ pairs only $O(\sqrt n)$ can cross an edge: their starts are within $.75/\sqrt n$ of one, and disjoint disks of radius $F/(2\sqrt n)$ there fit in strips of area $O(1/\sqrt n)$. Hence $2(n-q)+O(\sqrt n)$ distinct dots crowd, not necessarily $2(n-q)$.

On $B_{j+1}<x<B_j$ that gap is $q_{k-j}$, so $D=2(1-R^{-j-x})+o(1)$. Ties or strict endpoints cost at most one count per boundary. The harmonic sum per block divided by $L$ is a Riemann sum in $x$ since $\log(1+1/n)=1/n+O(n^{-2})$. The bounded number of moving endpoints changes it by $o(1)$; a final partial block costs $O(1)$ before dividing by $\log N$. Thus the limits are the uniform angular means of the continuous functions

$$B_0,\qquad \sum_{j=0}^J [H_j(B_j)-H_j(B_{j+1})],\qquad H_j(x)=2(x+R^{-j-x}/L).$$

**Why the tie is exact.** The starting phase drops out. Only $m=C^2D'T/2$ remains, with $T$ the form's trace and $D'=D/|b|$ for first member $b$. Multiplying the basis by a unit leaves both turn ratios unchanged and only shifts the list. For each of the last two columns $(q,p,r)$ of the inverse basis take $u=p-\alpha q,\ v=r-\alpha^2 q$ and sum $\alpha^2u^2+(1-\alpha)uv+v^2$. This gives $T_{37}=7-\alpha-8\alpha^2$ and $T_{185}=-3+11\alpha+5\alpha^2$. Multiplying by the other row's $|b|$ gives the same element of the ring, using $\alpha^3=1-\alpha^2$. Thus even though the edge saves different directions, both means agree.

For ordinary averages look just below $x=1$. At $u=0$, $RG(0)<\tau$ so the current gap crowds and a positive fraction of dots crowd. At $u=\pi/2$ all are clear: $RG(\pi/2),R^2G(\pi/2-\theta),R^3C\rho$ all exceed $\tau$. Strictness gives a fixed interval of $x$ near 1 for each of two open phase arcs, hence arbitrarily late stretches of each kind of length proportional to the count. If a running mean converged, subtraction at the two ends would force the same limit on those stretches.
