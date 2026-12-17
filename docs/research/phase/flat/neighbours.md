# Which beat classes can be flat nearest neighbours?

Use real algebraic turns, before conversion to a machine word. For each address, take **every** other address minimizing Euclidean distance, including ties. Wrap only coordinates declared periodic. A phase step means distance to a whole turn, not the difference of two folded dot widths: opposite phases can have the same width.

| Flat cover | Counts | Nearest-edge result |
|---|---:|---|
| Plastic, both turns periodic | $N\ge2$ | Step $>1/46$. At large horizons every nearest gap is an impulse gap; not every impulse gap is nearest. |
| Two clocks, turn periodic, strip height and count rank not periodic | $W=\sqrt{7N}\ge1000$ ($N\ge142858$) | Every nearest lift is a unit. Its class is nonzero and its step is at least $1/14$. |
| Same two-clock strip, smaller counts | $2\le N<142858$ | All steps exceed $1/(7\cdot1001\cdot1025)$; this weaker bound does not classify the nearest lifts as units. |

The finite certificate uses integer norms and rational intervals rounded outward. Run `cargo test --test flat_neighbours -- --nocapture`. The plastic output gives the class of each small record and the class for every later candidate by exponent. The heptagon output lists possible signed norms and classes, and every directed nearest edge at $N=7$, including a tie. It does **not** assert that every candidate wins at a given count.

## Plastic: a shortest return has small algebraic norm

Write $s=1/\rho$, so $F(s)=s^3+s^2-1=0$. Put the addresses $i=0,\ldots,N-1$ at $(is,is^2)\bmod1$ on the square flat torus. An address can use every positive gap through $M=\max(i,N-1-i)$ in at least one direction and no larger gap. Thus its nearest distance is the minimum of $R_g=|(gs-m,gs^2-n)|$ over $1\le g\le M$, with $m,n$ the nearest integers. This statement includes endpoints; it is not a bulk approximation.

For $M\ge512$, some gap has $R_g^2\le32/(25M)$. The lattice $(g,gs-m,gs^2-n)$ has covolume one. A cylinder of height $M$ and radius $\tfrac12\sqrt{32/(25M)}$ has volume $8\pi/25>1$. Two of its points differ by a nonzero lattice vector (integrate the multiplicity of its translates over one fundamental cell). Their difference has $|g|\le M$ and the desired planar length. That length is less than one, so $g=0$ is impossible. Every minimizer satisfies the same bound.

Lift $(g,m,n)$ to $\xi$ in the trace dual of $\mathbb Z[s]$ by prescribing $\operatorname{Tr}(\xi),\operatorname{Tr}(s\xi),\operatorname{Tr}(s^2\xi)=(g,m,n)$. The trace pairing is nonsingular, and $B=F'(s)\xi$ is integral by the [trace-dual formula](../../../math/pump/unified.md#which-phase-steps-does-a-laws-own-clock-approach). If $z=a+ib$ is the upper conjugate of $s$, subtraction of the traces gives

$$\binom{gs-m}{gs^2-n}=2\begin{pmatrix}s-a&b\\s^2-a^2+b^2&2ab\end{pmatrix}\binom{\Re\xi'}{\Im\xi'}.$$

Here $a=-(1+s)/2$ and $b^2=1/s-a^2$. The squared least singular value of this matrix exceeds $25/4$: the replay checks both leading principal minors of $A^TA-(25/4)I$ are positive using rational root brackets. Hence $|\xi'|\le 2R_g/5$ and $|\xi-g|\le2|\xi'|$. Since $|\operatorname{Norm}F'(s)|=23$,

$$0<|\operatorname{Norm}B|\le23(M+4R_g/5)\,4R_g^2/25<5.$$

Modulo either 2 or 3, $F$ has no root and is an irreducible cubic. If that prime divides the norm of $B$, multiplication by $B$ in the residue field is singular, so $B$ itself is zero there: all its coefficients are divisible by that prime and its norm by the prime cubed. This rules out 2, 3 and 4. Since $\xi>0$ and $F'(s)>0$, $B$ is a positive unit.

**Finite unit check.** Multiply $B$ by a power of $s$ to put its real value in $[1,\rho)$. The reduced unit has complex absolute value at most one. Its three traces against $1,s,s^2$ therefore have absolute value less than four. The trace matrix on this basis is $((3,-1,1),(-1,1,2),(1,2,-3))$; the maximum absolute row sum of its inverse is $18/23$. Each integral coefficient of the reduced unit has absolute value at most two. Of the $5^3$ triples the only norm-one candidates in the *closed* interval are $1$ and $s+s^2=\rho$. The right endpoint is excluded. This proves $B=\rho^k$ without assuming a fundamental unit. Since $F'(s)=s(3\rho^2-1)$, the positive gap $g$ is $\operatorname{Tr}(\rho^{k+1}/(3\rho^2-1))$, an impulse gap ($B>1$ here).

For $d=1/(3\rho^2-1)$, $23d=-2+3s+9s^2$. Thus $h=-2g+3m+9n$ differs from $23gd$ by at most $\sqrt{90}R_g<1/2$. For an impulse of exponent $j=k+1$, $h\equiv-6\cdot10^j\pmod{23}$ by the [trace recurrence](../cover-readings.md#can-a-beat-stay-away-from-zero-between-neighbours): the integers $m,n$ are the corresponding two shifted traces. The residue is nonzero, so $\|gd\|>1/46$. For $M<512$ the replay compares all 511 candidate gaps, resolving each distance comparison and each rounding against rational endpoints, and checks the same floor on every record.

## Plastic on the unjoined square: two exceptions

**Proved.** For the **global** closest pairs of the ideal square, the beat
$d=1/E$, $E=3\rho^2-1$, still gives a step above $1/46$ by powers.
For [the rounder pair](turns.md#a-rounder-pair-in-plastics-ring)
exactly two gaps break that bound. Its sharp minimum is $|1032/E-242|$.
This is not a claim about every dot's own nearest edge, a ball, or turns
rounded to machine words.

**From histories to gaps.** For $w=x+y\rho+z\rho^2$ with integer
coefficients, let $S$ advance a history by one tick. Interpolation at the
three roots gives, for every integer $k$,

$$g_w(k)=\operatorname{Tr}(w\rho^{k+1}/E)
=[\rho^2]\,w\rho^{k+1}=[\rho]\,w\rho^k.$$

Brackets take coefficients after reduction by $\rho^3=\rho+1$.
The first three readings $(y,x+z,y+z)$ recover $w$ integrally:
the [ruler's coefficient map](../../../math/recurrences/rulers.md#plastics-cubic-cassini-identity)
gives $(z,x+z,y)$, the coefficients of $\rho w$. Thus the Hankel
determinant of this history at any tick is $-N(w)$. Multiplication is
shifting and adding: $g_{uv}=u(S)g_v$. Write $I=g_1$ (the impulse
shifted by one), $P_j=\operatorname{Tr}(\rho^j)$ and $W=3s-1=E-3$.
Then $g_E(k)=P_{k+1}$ and $g_W(k)=P_{k+1}-3I(k)$.

The [square's gap theorem](turns.md#which-gaps-a-closest-pair-can-have)
puts every closest gap on a list: apply $g$ to each member of the basis
at the same $k\ge0$. Thus the two lists of triples are

$$\begin{aligned}
&(I(k),I(k-1),I(k-2)),\\
&(3I(k-1)-I(k),I(k-1),I(k-4)).
\end{aligned}$$

The lift $\rho^k$ is a unit in both. The **history of gaps** in the
second has determinant $-23$, not $-1$: reduction gives $E^2W=23$
and $N(E)=N(W)=23$. Modulo 23, $E$ vanishes at 10 and $W$ at 3,
so these represent [both classes](../../../math/plastic/volumes.md#which-volumes-occur).
Put $U=\rho^{16}=16+28\rho+21\rho^2$. Ticking gives
$\rho^{22}E=E+23U$ and $\rho^{26}W=E+21U$. Hence

$$N(E+tU)=23+t(t-21)(t-23),\qquad
23g_W(k+26)=2g_E(k)+21g_E(k+22).$$

Indeed the norm minus 23 is monic cubic with those three roots; the
second identity eliminates $U$ before taking the coefficient.

**The beat.** Apply $w(S)$ to the [impulse congruence](../cover-readings.md#can-a-beat-stay-away-from-zero-between-neighbours).
Since $23/E$ is integral,
$$K_w(k)=g_{(23/E)w}(k)\equiv-6w(10)\,10^{k+1}\pmod{23}.$$
In $g_w(k)/E-K_w(k)/23$ the real term cancels. For either conjugate
$b$ of $\rho$, put $E_b=3b^2-1$. The two remaining terms together
have magnitude at most
$$2\,|w(b)|\,|b|^{k+1}(1/E+1/|E_b|)/|E_b|.$$
Thus the Perrin list approaches whole beats. For $w=1,W$ the residue
never vanishes, and the error is below $4(0.87)^{k+1}$:
$|b|=\sqrt s<0.87$, $4<E<5$, $|E_b|=\sqrt{23/E}>2$ and
$|W(b)|=E$ by the norms. From $k=39$ this is below $1/46$,
leaving more than $1/46$ to a whole beat.

**Finite certificate.** `cargo test --test flat_neighbours square_beats`
brackets the earlier steps, omitting zero gaps. Only these fall below
$1/46$, both for $W$:

| Tick | Gap | Beat step | First closest pair (indices from zero) | Count |
|---:|---:|---|---|---:|
| 17 | 47 | $\lvert47/E-11\rvert$ | 0 and 47 | 48 |
| 28 | 1,032 | $\lvert1032/E-242\rvert$ | 1 and 1,033 | 1,034 |

At each gap its wrapped length beats every smaller gap, checked by
squaring the two differences from nearest integers and adding. At 47
both differences are positive, so the origin takes that step. At 1,032
the second is negative: from the origin the dots are over half a side
apart, more than one spacing at 1,033 dots. Adding the step to dot 1
stays inside the square. The only extra competitor, 1,033, cannot be as
short: both wrapped lengths would be below $0.022$, forcing gap 1 below
$0.044$ by the triangle inequality. The check puts it above $0.044$.

**One beat for both squares (proved).** Among positive integer multiples
of $1/E$, the first to clear $1/46$ on **both** lists of global closest
pairs is $11/E$. Its sharp minimum is $\lvert11\cdot1367/E-3526\rvert$,
between $1/46$ and $0.023$, at dots 1 and 1,368 of the rounder square.
Multiplying the congruence by 11 keeps the residue nonzero. From tick 60
the error is below $44(0.87)^{61}<0.009$, leaving at least
$1/23-0.009>0.034$. The same `square_beats` replay brackets the first
60 ticks of both histories, again skipping zero gaps.

For multipliers 1 through 10 respectively, these closest gaps give a
beat step **below** $1/46$: 47, 1,032, 27, 16, 3,178, 27, 30,140, 16,
27, 3,178. Use powers for gap 16 and the rounder pair otherwise.
For each gap $q$ here and for 1,367 the replay fits the short step from
dot 1 and beats every other wrapped gap at $q+2$ dots. This tests actual
pairs rather than shortcuts the square might cut.

**A stored beat (proved).** At counts from 2 through $2^{32}$, use
`0x94509257E4989D3E` for both stored plastic deals on the unjoined
square, by powers and the rounder pair. Multiply each dot index by this
word modulo $L=2^{64}$. On every global closest pair the two phases
are more than $1/46$ of a turn apart the short way round, whether read
whole or cut separately to their top 53 bits. This covers the square
deals whole or cut to 53 bits. It also covers closest pairs of the
[drawn square](turns.md#which-gaps-a-closest-pair-can-have) for
the same deals at 16 through 4,194,304 dots without bends, transport
or warp: only the centres are rounded to binary32, not the phases.

For $A,B$ from `turn::plastic(1)`, the word is

$$\left\lfloor 11(-2L+3A+9B)/23\right\rfloor\bmod L.$$

Divide before reducing. Since $23/E=-2+3s+9s^2$ and each control word
is within one unit of its ideal value, the error from $11/E$ modulo
one is less than $(11(3+9)/23+1)/L$. A gap below $2^{32}$ magnifies
that error by at most $2^{32}$; the two discarded tails differ by less
than $2^{-53}$. Together these cost less than $2\cdot10^{-9}$ turns.
Every [stored closest gap](turns.md#which-gaps-a-closest-pair-can-have)
is on one of the two lists. The bound above holds on **every** positive
entry, not just the ideal winners, and exceeds $1/46$ by more than this
cost. The `square_beats` check reproduces the word and margin. For
example, dots 1 and 1,368 are 202,660,536,558,091 units apart on the
53-bit phase grid, one less than cutting the gap's phase first would give.

## Does another port add a rhythm?

Run `cargo test --features experimental --test flat_neighbours blind_gap_ports -- --nocapture`.
The reader gets 12 consecutive pairs of counts, not the basis, origin or
relative shift. It fits each scalar law through order six with `rank::infer`.
It also asks whether the first port's last three readings (its inferred
order) predict the next word on the other. The first three equations fix
the rational coefficients; the other six can reject them. Freeze both fits
before receipt 13. The replay scores through receipt 39.

**Measured.** A duplicate has simultaneous rank one. The two gap histories
have simultaneous rank two, even with the second starting five ticks later.
Yet three delays of either suffice: all 27 unseen words of the other are
predicted exactly, as are each port's own. The joint delayed rank is three,
not six. The distinction is in the denominator: one from powers to the
rounder pair, 23 going back, with or without the shift.

**Why.** Three independent rows make the map unique. The determinants
above are −1 and −23. In the reverse direction $E^2/23$ inverts $W$;
advancing the forecast or moving the origin multiplies by a unit, so
cannot clear the denominator. More integer delays cannot help: the monic
cubic with unit constant reduces them to the same three. This rules out
whole coefficients, not integer answers on these histories.

**When to ask for another port.** Add two opposite alternating counts to
the first port, but just one to the second. Switching their signs leaves
the first identical forever. No duplicate or longer history of it can tell
the two next answers apart. One reading of the second separates these
models. The three-delay map fails already in training and stays rejected;
the second port's own learned law predicts all 27 unseen words. Its law
is the first law times $1+S$, so the two histories together now have
delayed rank four. This identifies a new observable rhythm, not the
number of hidden sources or the wiring that cancelled it.

## Two clocks: keep the gate and the rank

Let $t=t_1>t_2>t_3$ be the roots of $t^3+t^2-2t-1$. The exact-real counterpart of [`cover::crystal`](../../../../src/cover.rs) takes integer pairs $(i,j)$ with $x=i(t_2-t)+j(t_2^2-t^2)\in[-1/2,W-1/2)$ and $y=i(t_3-t)+j(t_3^2-t^2)\ge0$. Take the first $N$ by increasing $y$, starting at $(0,0)$. There are no climb ties because $t_3+t=-1-t_2$ is irrational. The flat coordinates are $(it+jt^2\bmod1,(x+1/2)/W,(\mathrm{rank}+1/2)/N)$. The last two coordinates have **real boundaries**, not periodic images. Unit multiplication acts on the full embedding lattice, **not bijectively between prefixes of different cardinalities**. Two estimates transfer the lattice argument to this finite strip.

**Counting in the gate.** The $(x,y)$ lattice has covolume 7 (the Vandermonde determinant). If a centred fundamental parallelogram has full axis spans $X,Y$, a width-$W$, height-$h$ rectangle contains $K$ addresses with

$$ (W-X)_+(h-Y)_+\le 7K\le(W+X)(h+Y). $$

The union of their cells contains the eroded rectangle and lies in the enlarged one; half-open boundary conventions do not change the area inequalities. The coordinate basis gives $X<3.1,Y<5$. Let $L$ be the climb of the first excluded address. For $W\ge1000$ these bounds at heights $W/2$ and $2W$ give $W/2<L<2W$. The prefix is exactly a half-open rectangle of height $L$. For rank differences use the unimodular basis $(5,9),(1,2)$: $X<26,Y<0.36$. Between two climbs, $K$ is the absolute rank difference (include the lower one only). Consequently

$$|7K-Wh|\le YW+Xh+XY.$$

**An available inward step.** Write the three embeddings of a lift as $(u,v,w)$, with $u=k+it+jt^2$ wrapped into $[-1/2,1/2]$. Reach and climb differences are $v-u,w-u$. In units scaled by $W^{2/3}$ the ideal displacement is $(W^{2/3}u,v/W^{1/3},w/W^{1/3})$. Its coordinate product is the integral norm. To bound the *actual* nearest distance at any address, choose a unit $\pm t^a(1+t)^b$. The log-absolute embedding vectors of $t,1+t$ span the plane of zero sum: both have product of absolute values one, and their sign patterns in logarithms are $(+,-,+)$ and $(+,-,-)$. Cancel the log of the diagonal scale in this basis, rounding $a$ to the nearest integer and $b$ to the nearest integer of **prescribed parity**. The residual exponents lie in $[-1/2,1/2]\times[-1,1]$. The squared length is a sum of exponentials of linear functions; its maximum is at a corner. The four squared lengths, bounded using the isolating intervals in the replay, are all less than $2.9^2$.

Why prescribe parity? Both $t_2,t_3$ are negative; $1+t_2$ is positive and $1+t_3$ negative. Parity of $b$ and the overall sign choose either sign independently for $v,w$. Choose signs toward the farther boundary of each coordinate. The scaled components each have magnitude at least $1/2.9^2$ by their product; subtracting the wrapped $u$ changes either scaled component by at most $2.9/W$. Thus $v-u,w-u$ still point inward, and each has magnitude $<2.91W^{1/3}$, less than either available half-span. Also $|u|<1/2$. This step is actually admitted at this address, even in a corner, and its pair $(i,j)$ is nonzero.

For this step put $H=h/W^{1/3}<2.91$. Replacing climb by rank adds a scaled error at most

$$E(H)=0.36/W^{1/3}+26H/W+9.36/W^{4/3}.$$

The shear from subtracting $u$ in both coordinates costs at most $\sqrt2\,2.9/W$. The actual length is therefore less than $3.02$. Every nearest edge has at most that length. In the reverse comparison, $K W^{2/3}/N\le3.02$ and the lower rectangle bound imply $H\le 0.36/W^{1/3}+3.02/(1-26/W)<3.14$. Adding back $E(3.14)$ and the shear $\sqrt2\,3.02/W$ puts its ideal length below $3.2$. By the arithmetic-geometric mean its nonzero absolute norm is at most $(3.2/\sqrt3)^3<7$.

**Finite class check.** For $C=k+it+jt^2$, let $r=k+2i+4j\bmod7$. Modulo 7 the polynomial is $(t-2)^3$, so $\operatorname{Norm}C\equiv r^3$. The replay enumerates all $7^3$ coefficient triples. Norms of absolute value 1 through 6 can only be $\pm1$ or $\pm6$; the latter are impossible since the cubic is irreducible modulo 2. Thus every nearest lift is a unit. To see the representatives explicitly, balance any surviving unit by $t^a(1+t)^b$ with both exponents rounded to the nearest integer, now without a sign restriction. The reduced absolute embeddings and their inverses are bounded respectively by 1.68, 2.02, 1.51. Lagrange interpolation bounds each of its three coefficients by $3(2.02)(2.25)/2<7$: the three denominators $|f'(t_i)|$ exceed 2, and the numerators' coefficients have magnitude below 2.25 (the other roots sum to $-1-t_i$ and multiply to $1/t_i$). The integer enumeration in this box leaves only $\pm1$. Thus the class of any nearest lift is $\pm2^a3^b\bmod7$, never zero. Since seven times the native phase difference is $u-(k+2i+4j)$, its distance to the nearest whole turn is at least $1/14$.

Below the large-count cutoff one still gets an explicit, weaker floor without assuming the nearest lift is a unit. Here $\sqrt{14}\le W<1000$ and the coordinate-basis rectangle bound gives $L\le 5+W^2/(W-3.1)<1024$. Thus $|v|<1001$ and $|w|<1025$ for any wrapped difference. For a zero residue the step is $|u|/7$, and $|uvw|\ge1$. For a nonzero residue the $1/14$ bound already applies.

**What does not transfer.** The plastic proof uses translation-invariant torus distance; the two-clock proof uses a linear strip metric with a quantified rank error. On the ball the angular derivative shrinks at the axis and the radial ordering changes physical distances. A nearest ball edge need not obey either flat norm bound. The [three measured ball counts](../cover-readings.md#can-a-beat-stay-away-from-zero-between-neighbours) include a zero-class heptagon edge at 8,192 dots, not a sequence tending to zero. Except for the stored beat and square deals above, the proofs concern analytical turns and exact gates, not wraparound of finite machine words, equality of folded widths, or the area filled by dots.
