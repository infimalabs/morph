# Why seven and fourteen by powers trade places with the count

In the solid ball seven by powers crowds 60.6% of its dots at 100,000 and 12.0% at 1,048,576, while fourteen by powers goes from 6.4% to 35.6% ([the table](ball-bands.md#what-keeps-the-poles-even)). This page reads both deals, and plastic's, as lattices before any chart, and asks what moves.

**Measured: the chart makes the trade, not the deals.** Laid flat in the cube of shares, the three shortest independent steps of each deal's wrapped lattice stay between 0.819 and 1.326 spacings over 226 sampled counts from 1,000 to 17,109,382. No dot is crowded there at any of those counts. At both counts named, seven's shortest step is longer than fourteen's. Stretching each flat lattice as the ball's chart stretches the cube, place by place, gives back the ball's crowding to within 2 points in all six cases.

**Proved: seven and fourteen by powers are one lattice.** For the ideal turns, in the frame of their ring's three readings they are the same lattice at every count. Each deal's two turns are a fixed shear of two of those readings, a different shear for each law. The chart stretches the turns, not the readings.

**Proved for real counts: no fixed growth factor repeats the whole lattice shape for seven or fourteen.** Yet two distinct counts can give exactly the same shape in the frame of the ring. Plastic has a period there: multiply the count by about 1.5247. In the ideal lattice with order $k/n$ none of the three has a period. A deal at rests can settle on one shape if its two windows grow unequally.

## The deal as a lattice

Use the exact turns in the proofs. Each of the [three monic cubics](turn/order.md) has constant term $\pm1$ and neither $1$ nor $-1$ as a rest, so defines a cubic field with distinct rests. Let these be $r_1$, the greatest, then $r_2$ and $r_3$, and put $\alpha_j=1/r_j$. Dot $i$ of a deal of $n$ has turns $i\alpha_1$ and $i\alpha_1^2$, each modulo one, and order $(i+\tfrac12)/n$. Two dots $k$ apart differ by

$$\bigl(k\alpha_1-p,\ \ k\alpha_1^2-q,\ \ k/n\bigr),$$

where the whole numbers $p$ and $q$ are the whole turns taken off. Over all whole $k$, $p$, $q$ these triples are a lattice. For $0<|k|<n$ the wrapped pair differences take the nearest integers for $p,q$; the lattice includes every translate. One dot's share of the cube is $1/n$, and a **spacing** is its cube root.

**What is exact.** The replay takes the two steps the dealer holds, odd whole numbers nearest $2^{64}\alpha_1$ and $2^{64}\alpha_1^2$. For each $k$ it reads both turns the short way round the $2^{64}$ circle and holds the squared length times $(2^{64}n)^2$ as a whole number with a 128-bit high part and a 64-bit low part. The three shortest independent steps are chosen by comparing those whole numbers, and independence is decided on $(k,p,q)$. Nothing is rounded until a length is printed. A step of index $k$ is at least $k/n$ long, so the search stops once that alone exceeds the third. A unit test deals 2,000 dots of each law and finds the closest pair among all pairs, turns wrapped and order not: it is the first step, to $10^{-9}$ spacings.

**Measured.** The ladder is $1000\cdot2^{j/16}$ to the nearest whole number, $j=0$ to 225. Below is each doubling of it and the two counts named. A cubic lattice reads 1, 1, 1, and no lattice's shortest step exceeds $2^{1/6}\approx1.122$ spacings ([Hermite's constant](https://mathworld.wolfram.com/HermiteConstants.html), $\gamma_3^3=2$ for the squared length).

| Count | Seven | Fourteen | Plastic |
|---:|---|---|---|
| 1,000 | .948 1.082 1.113 | .968 .990 1.086 | .926 1.014 1.152 |
| 2,000 | .866 1.046 1.218 | 1.026 1.044 1.154 | 1.037 1.063 1.126 |
| 4,000 | .843 .993 1.263 | .889 1.099 1.192 | .967 1.019 1.168 |
| 8,000 | .967 1.026 1.191 | .925 1.031 1.132 | .947 1.028 1.090 |
| 16,000 | .956 1.003 1.134 | .942 1.095 1.124 | 1.058 1.062 1.119 |
| 32,000 | .826 1.050 1.289 | .974 .986 1.045 | .931 1.066 1.077 |
| 64,000 | .883 1.086 1.098 | .932 1.054 1.225 | .965 1.029 1.139 |
| 128,000 | .960 1.056 1.142 | .971 1.052 1.061 | 1.003 1.108 1.141 |
| 256,000 | .822 1.014 1.283 | .948 1.083 1.194 | .960 .967 1.139 |
| 512,000 | .873 1.048 1.265 | .881 1.117 1.154 | 1.000 1.104 1.117 |
| 1,024,000 | 1.041 1.052 1.057 | .964 .986 1.129 | .988 1.024 1.185 |
| 2,048,000 | .875 .975 1.235 | .977 1.014 1.100 | .926 1.033 1.127 |
| 4,096,000 | .848 1.087 1.184 | .939 .982 1.145 | 1.043 1.098 1.103 |
| 8,192,000 | .971 1.107 1.111 | .978 .994 1.121 | .949 1.022 1.152 |
| 16,384,000 | .862 1.091 1.245 | .993 1.081 1.175 | .969 1.010 1.106 |
| **100,000** | .984 1.068 1.103 | .974 1.000 1.081 | 1.065 1.075 1.102 |
| **1,048,576** | 1.046 1.049 1.061 | .961 .992 1.132 | .982 1.024 1.188 |

Over all 226 counts:

| Law | Shortest | Second | Third |
|---|---|---|---|
| Seven | .8198 to 1.0596 | .9724 to 1.1284 | 1.0567 to 1.3254 |
| Fourteen | .8777 to 1.0337 | .9688 to 1.1403 | 1.0146 to 1.2513 |
| Plastic | .9213 to 1.0722 | .9641 to 1.1198 | 1.0689 to 1.1986 |

Before cutting the shares to 53 bits, every pair in the finite deal, with both turns wrapped, has a difference in the lattice. So no dot of any of the three has a neighbour nearer than 0.819 spacings at a count on the ladder. Crowded means nearer than 0.75. The ranges above use the ladder only.

## The frame of the ring

**Proved.** For whole $k$, $p$, $q$ let $\xi=(\xi_1,\xi_2,\xi_3)$ solve

$$\xi_1+\xi_2+\xi_3=k,\qquad \textstyle\sum_j\xi_j\alpha_j=p,\qquad \sum_j\xi_j\alpha_j^2=q.$$

The rests differ, so there is exactly one solution. It is real when the rests are, and $\xi_3=\bar\xi_2$ when two rests are a complex pair. Subtracting the second and third equations from $\alpha_1$ and $\alpha_1^2$ times the first,

$$k\alpha_1-p=\xi_2(\alpha_1-\alpha_2)+\xi_3(\alpha_1-\alpha_3),\qquad k\alpha_1^2-q=\xi_2(\alpha_1^2-\alpha_2^2)+\xi_3(\alpha_1^2-\alpha_3^2).$$

So the set $\Gamma$ of all such $\xi$ is one lattice, the same at every count, and:

- the deal's two turns are a fixed linear map $A$ of $(\xi_2,\xi_3)$, the **shear**;
- its order difference is $k/n=(\xi_1+\xi_2+\xi_3)/n$. For steps of at most a constant times one spacing, inverting the fixed map gives $\xi_2,\xi_3=O(n^{-1/3})$. Replacing $k/n$ by $\xi_1/n$ therefore costs $O(1/n)$ **in spacings**.

Keep three frames apart:

- The **ideal ring frame** is $(\xi_1/n,\xi_2,\xi_3)$, with a complex pair drawn as the real and imaginary parts of $\xi_2$.
- The **shares** use $k/n$ and the two turns. The shear acts only on the turns. Undoing it cannot remove the last two readings from $k/n$.
- The **measured frame** undoes the shear on the dealer's turn differences but keeps $k/n$. For plastic the recovered plane coordinate is $z=(\alpha_1-\alpha_2)\xi_2$: the turns are $2\Re z$ and $2\Re((\alpha_1+\alpha_2)z)$. This fixed change of scale and angle commutes with a complex unit step. The measured frame approximates the unit return; it is not the ideal ring frame.

**Proved: units carry $\Gamma$ onto itself.** All three laws end in $\pm1$, so $\alpha$ and $1/\alpha$ are whole polynomials in each other. $\Gamma$ is the set of $\xi$ for which $\sum_j\xi_jg(\alpha_j)$ is whole for every whole polynomial $g$, since every power of $\alpha$ is a whole combination of 1, $\alpha$, $\alpha^2$. A unit $u=h(\alpha)$ has a whole polynomial $h$ and a whole inverse. It multiplies $\xi_j$ by $u_j=h(\alpha_j)$, and $\sum_j u_j\xi_jg(\alpha_j)=\sum_j\xi_j(hg)(\alpha_j)$ is whole. So does its inverse.

## What the units predict

Two lattices have one **shape** when one is the other turned, mirrored and scaled: then all their steps agree in spacings. Write $D_n$ for dividing the first reading by $n$ and $U$ for multiplying the readings by a unit's.

**Proved: when a unit brings the shape back.** $D_m\Gamma=D_mU\Gamma$, and $D_mUD_n^{-1}$ multiplies the three readings by $u_1n/m$, $u_2$, $u_3$.

- *Three real rests.* That is a scaled mirror only if $|u_2|=|u_3|$. Then $u^2$ reads the same at two rests, so it is rational (any nonrational element generates the cubic field), so it is 1. **No unit but $\pm1$ qualifies.**
- *A complex pair.* The unit scales the plane of $\xi_2$ by $|u_2|$ and turns it by the angle of $u_2$. With $|u_1||u_2|^2=1$ the three scalings agree at $m/n=|u_1|^{3/2}$. **Every unit qualifies.** For plastic, $u=r_1$ gives $1.32472^{3/2}=1.5247$ and a turn of $139.67°$ about the order's axis.

**Proved: nothing else gives a period of the ideal ring frame.** A period means one factor $f>1$ gives similar lattices for **every** real $n$ in an interval of positive length. Similarity implies agreement of the three normalized lengths; the converse is not assumed. Each $n$ gives a linear map $M$ of $\Gamma$ onto itself with $D_{fn}MD_n^{-1}$ a scaled turn or mirror. There are only countably many lattice automorphisms, so one $M$ serves two different $n$. In real orthonormal coordinates the first row and first column of a scaled turn or mirror are equally long. Here that says

$$\frac{M_{12}^2+M_{13}^2}{(fn)^2}=n^2(M_{21}^2+M_{31}^2).$$

At two different counts both sides must vanish. So $M$ multiplies the first reading by $M_{11}$ without mixing it with the other two. Each $\xi$ in $\Gamma$ consists of the readings of one field element: the three equations above give the basis dual to $1,\alpha,\alpha^2$ under the field trace. Pick a nonzero $\xi^0$ and let $v$ be the quotient of the elements represented by $M\xi^0$ and $\xi^0$. Then $M\xi$ and $v\xi$ agree in their first reading for every $\xi$, hence in every reading. Since multiplication by $v$ and by $1/v$ preserve the trace-dual lattice, they also preserve its dual, the ring itself. Thus $v$ is a unit.

**A repeated shape without a period.** In seven, cycle the readings by $P(\xi)=(\xi_3,\xi_1,\xi_2)$. This preserves $\Gamma$ by the [ring symmetry below](#seven-and-fourteen-are-one-lattice). Take the unit $U=1/(c^2-2)$, where $c=2\cos(2\pi/7)$ and the readings are ordered by angles $2\pi/7,4\pi/7,6\pi/7$. Its absolute readings are $(a,b,d)\approx(2.247,.555,.802)$. Set

$$n=d/b\approx1.445,\qquad m=a/d\approx2.802.$$

The map $D_m U P D_n^{-1}$ permutes the coordinates with factors of magnitude $(a/m,bn,d)=(d,d,d)$. The two shapes therefore agree **exactly**. Using $U^j$ gives counts $n^j,m^j$ as large as desired. These are real parameters, not rounded dot counts. The ratio changes with $j$; there is no conflict with the period proof. The same examples work for fourteen in the ring frame.

**No period in the full shares.** Start instead from the lattice with coordinates $(k,k\alpha_1-p,k\alpha_1^2-q)$ before dividing the first coordinate by $n$. Its first coordinates run through exactly the integers. The same two-count argument forces a period map to preserve that axis without mixing, so its first multiplier before rescaling must be $+1$ or $-1$. After rescaling the axial stretch is $1/f$, but the volume ratio $1/f$ requires a uniform length factor $f^{-1/3}$. They agree only at $f=1$. This applies to all three laws, even with the dealer's stored turn steps, and also to the measured frame, which keeps that integer order.

Plastic has a second reason for a visible mismatch: even if the order were $\xi_1/n$, the map from $z$ to the two turns is not a similarity since $\alpha_1+\alpha_2\approx-0.1226-0.7449i$ is not $\pm i$. One ideal return turns this plane inside a fixed ellipse. Nine returns turn it $1257.05°$, seven half turns less $2.95°$.

**A near return for seven and fourteen.** The mate $c^2-2$ reads at each rest what $c$ reads at the next. The unit $c\,(c^2-2)^4$ multiplies the three readings in size by $e^{-3.0176}$, $e^{1.5459}$ and $e^{1.4718}$: its two growths differ by 7.7%. Use its inverse to grow the count by $e^{1.5\times3.0176}=92.43$, matching the first reading against the geometric mean of the other two. The units $(c^2-2)^2$ and $c\,(c^2-2)^2$, whose product it is, give 11.34 and 8.15 by the same rule, and their two growths differ by factors of 2.1 and 1.9.

**Measured.** For each factor $f$, take every ladder count $n$ with $fn<17{,}000{,}000$. Compare each of the three lengths at $n$ to its value at the nearest integer to $fn$, not necessarily a ladder count. Report the largest absolute relative change, using the length at $n$ as denominator. Factors are rounded only for display.

| Law | Factor | From | In shares | In the measured frame |
|---|---:|---|---:|---:|
| Plastic | 1.5247 | one return | 11.70% | .08% |
| | 44.53 | nine returns | 1.51% | .05% |
| Seven | 92.43 | $c\,(c^2-2)^4$ | 3.24% | 2.48% |
| | 11.34 | $(c^2-2)^2$ | 14.46% | 18.31% |
| | 8.15 | $c\,(c^2-2)^2$ | 17.47% | 20.10% |
| Fourteen | 92.43 | the same unit | 2.57% | 2.48% |
| | 11.34 | | 16.64% | 18.31% |
| | 8.15 | | 18.01% | 20.10% |

Doubling the count, a control, changes a step by up to 19.5%, 20.8% and 15.0% for seven, fourteen and plastic; ten times, 16.1%, 15.5% and 10.6%; fifty times, 20.5%, 18.4% and 4.6%. Fifty is near plastic's nine returns.

Plastic's measured frame comes within .08% at one ideal return, while its shares differ by up to 11.70%. In shares it comes within 1.51% at nine returns. Seven and fourteen come within 3.3% at 92.43. This is the closest of the three unit comparisons shown for them, not a search over all units.

## Does the midpoint return?

**No. A shape return compares entire lattices, not successive points on one chord.** For a split that must stay exact, use one affine reading for all three points. In particular the fixed plastic disk keeps the fraction before rounding, provided all three addresses are admitted.

| Reading of ticks 0, 5, 7 | Where is tick 5? |
|---|---|
| One fixed frame, or just the spiral plane | Halfway |
| Growth-pole screen | On the line, about 88% along |
| One ideal shape return per tick | Halfway in the plane only |
| The same returns in spacing units | On a circle, off the chord |
| [One-index plastic deal](#does-the-dealer-keep-the-half) | Sometimes halfway in shares, never halfway in the ideal ball at distinct labels |

**Proved.** Write the readings of a nonzero plastic address as $(y,z)$, real and complex. Tick $j$ gives $(\rho^jy,\lambda^jz)$ with $\rho>1$ and $|\lambda|=q=\rho^{-1/2}$. Neither reading vanishes: a nonzero rational polynomial of degree at most two cannot vanish at a root of the irreducible cubic. Reducing powers by $T^3=I+T$ gives

$$T^5-I=T^4,\quad T^7-I=2T^4,\qquad T^{13}-I=3T^9,\quad T^{14}-I=4T^9.$$

So tick $m$ divides the chord from 0 to $h$ at fraction $k/(1+k)$ for $(m,h,k)=(5,7,1)$ and $(13,14,3)$. An affine map preserves this equality even if it collapses the chord to one point.

**Dividing by the growth reading changes the weights.** Substitute $z_j=y_jw_j$ into $(1+k)z_m=z_0+kz_h$. On the [pole screen](../../math/plastic/modes.md#the-step-as-a-screw-about-the-growth-pole) the fraction becomes $p=k\rho^h/(1+k\rho^h)$. The division is undefined at $y=0$ and hides the whole growth axis $z=0$ at the centre. It can even create a line: $T^3=I+T$ puts $w_3$ between $w_0$ and $w_1$ at fraction $\rho/(1+\rho)$. Before division the three addresses are a triangle: for seed 1 they are $1,\rho,1+\rho$, and multiplication by any nonzero field element is invertible.

**Changing counts gives an exact test.** In $D_{n_j}$ only the axis changes. The plane fixes the fraction, so the split survives exactly when

$$\frac1{n_m}=\frac{1-p}{n_0}+\frac{p}{n_h}.$$

This follows by applying the chord equality to $y_j/n_j$. For rational counts **all three counts must agree**: $p$ is irrational, since $\rho^h$ and its complex conjugate reading have different magnitudes. For real counts there is a choice: the formula gives the unique middle count for any positive endpoint counts.

At the ideal returns $n_j=n\rho^{3j/2}$ the axis reads $q^jy/n$. For the half split the endpoints' sum less twice the middle is $(1+q^7-2q^5)y/n\approx0.384y/n$, not zero. Both splits fail: $x\mapsto x^{-1/2}$ is strictly convex, so the weighted mean of $1,q^h$ exceeds $q^m$ even though the same weights on $1,\rho^h$ give $\rho^m$.

Expressing each frame in spacings multiplies it by $n_j^{1/3}$: the axis is now constant and the plane radius is $n^{1/3}|z|$. A line meets that circle at most twice. No positive power of $\lambda$ is real: the corresponding power of $\rho$ is irrational, hence still of degree three, so its three readings are distinct. Thus each tick gives a different point. These are **ideal** readings, not the dealer's wrapped turns and rank.

[Replay](../../../examples/frame_rulers/symmetry.rs): `cargo test --features experimental --example frame_rulers plastic_chords_change_with_the_reading` checks the integer identities from history $(0,0,1)$, the projected fractions, the middle count and the return in spacing units.

## Does the dealer keep the half?

**Split in the address or on the fixed disk, not by averaging dot numbers.** For seed $1$, the ticks are $0,5,7$. The [fixed disk](../../../viz/docs/sources.md#fixed-plastic-disk) puts those addresses at zero-based ranks $1,6,9$. Its places keep the half before rounding; its ranks do not. To ask the one-index dealer a different question, choose a linear label: the trace of $a+b\rho+c\rho^2$ is $3a+2c$ (the roots sum to zero and their squares sum to two). This gives **3, 5, 7**, not the ticks or the ranks. It is not a conversion between covers.

**Proved.** Write $\Delta x=x_0+x_7-2x_5$. The trace labels $i$ have $\Delta i=0$. Use them only when all lie in $[0,n)$: seed $-1$ gives negative labels, and $\rho^2-\rho$ gives $2,2,2$, one dot rather than a chord. For distinct labels the exact orders $(i+1/2)/n$ keep the half. At $n=32$ they are also exact in binary64.

For **each** plastic step word $s$, take $w=is\bmod 2^{64}$ in $[0,2^{64})$. Then $\Delta w=2^{64}k$ by linearity. The circular equality always holds, but the representatives keep the half only for $k=0$. In particular the circular equation does not choose between two possible middles half a turn apart.

The dealer drops eleven bits. Put $r=w\bmod 2048$ and $h=(w-r)/2048$. The displayed share is $h/2^{53}$, with

$$\Delta h=2^{53}k+e,\qquad e=-\Delta r/2048.$$

Both $k$ and $e$ are integers in $\{-1,0,1\}$ by the ranges of $w,r$. Thus the cut preserves the modular equality exactly when $e=0$, and the ordinary half exactly when **both** vanish. Test both turns separately.

**Measured.** `cover::plastic` at 32 dots, then `Chart::Ball`. Each pair $(k,e)$ counts whole turns and units of the last displayed place. Lengths and the distance from tick 5 to the midpoint of the two placed endpoints are in ball radii.

| Seed | Labels | First | Second | 0 to 5 | 5 to 7 | Miss |
|---|---|---|---|---:|---:|---:|
| $1$ | 3, 5, 7 | (−1, 0) | (0, 1) | .8527 | .5690 | .6794 |
| $\rho^3$ | 3, 10, 17 | (0, −1) | (0, 1) | .8437 | 1.0868 | .7766 |
| $\rho^5$ | 5, 17, 29 | (0, 0) | (0, 0) | .4206 | .4586 | .1802 |

Even the last row fails for a geometric reason. **Proved for the ideal chart:** the radius is the cube root of order. For distinct endpoint orders, strict concavity makes the middle radius larger than the mean endpoint radius. By the triangle inequality the chord midpoint is at most that far from the centre. No choice of longitude or height can put the middle dot there.

[Replay](../../../src/experimental/fill/tests/bands/shape/midpoint.rs): `cargo test --release --features experimental --lib bands::shape::midpoint`.

## Seven and fourteen are one lattice

**Proved.** The two laws have [one ring](one-ring.md#the-laws-of-discriminant-49-are-one-ring): fourteen's greatest rest is minus seven's least. So both deals have the same $\Gamma$, the readings of one set of numbers, and differ in which rest is first. Sending $c$ to its mate $c^2-2$ carries that set onto itself and moves each number's readings round by one rest. So the two frames hold the same triples, in the same order or with the last two exchanged, which is a mirror. **At every count seven and fourteen by powers are one lattice in the frame of their ring**, and differ by their shears alone.

**Measured.** At 1,000, 100,000 and 1,048,576 the three lengths in the measured frame agree between the two laws to $10^{-9}$; a unit test holds this. In the table above their measured frame columns agree. In shares at 1,048,576 the two differ by up to .085 spacings.

In the plane of the two turns, seven reads its two other rests along $-55.3°$ and $13.9°$ from the first turn, and fourteen along $-109.6°$ (the same line as $70.4°$) and $-13.9°$. Neither pair lies along the turns.

## Where the crowding comes from

The ball's chart sends a turn, a height and an order to longitude, height along the axis and radius cubed. Off the axis and centre, at height $\mu$ of the unit sphere and radius $\rho$ it stretches the three shares by

$$2\pi\rho\sqrt{1-\mu^2},\qquad \frac{2\rho}{\sqrt{1-\mu^2}},\qquad \frac{1}{3\rho^2},$$

whose product is the ball's volume. The stretch is equal for the two turns only where $1-\mu^2=1/\pi$. Elsewhere it is a squeeze of the flat lattice along the axes of the shares, a different one at each place.

**Measured.** Take a 160 by 160 grid of height and order, each cell an equal volume, stretch the flat lattice by each cell's three factors, and count the cells where its shortest step falls under 0.75 spacings. Beside it, the share of the dealt dots whose nearest neighbour in the ball is that close. The extra decimal for crystal comes from the [dealt counts](turn/pairs.md#dealt-in-the-ball).

| Count | Deal | Lattice under the stretch | Dealt dots |
|---:|---|---:|---:|
| 100,000 | Seven by powers | 58.95% | 60.58% |
| | Fourteen by powers | 5.73% | 6.43% |
| | Plastic by powers | 10.14% | 11.86% |
| | Crystal | 0 | .033% |
| 1,048,576 | Seven by powers | 11.17% | 11.96% |
| | Fourteen by powers | 34.66% | 35.61% |
| | Plastic by powers | 12.94% | 14.18% |
| | Crystal | 0 | .012% |

**The exchange needs the chart.** The flat steps do not predict it. At 100,000 seven's are .984, 1.068, 1.103 against fourteen's .974, 1.000, 1.081, each a little longer, and seven crowds nine times as many dots. At 1,048,576 seven's shortest is again the longer, 1.046 against .961, and there seven crowds a third as many. The flat lattice with the chart's stretch does predict it, to within 1.8 points in every row. The stretch reads lower each time. **Inferred:** the rest lies at the axis and the centre, where the chart is not a stretch.

The same reading at each doubling of the ladder, with no dots dealt. Crystal's first two entries use the grid counts (6 and 2 cells of 25,600) printed as fractions by the second command with `--nocapture`:

| Count | Seven | Fourteen | Plastic | Crystal |
|---:|---:|---:|---:|---:|
| 1,000 | 58.5% | 7.3% | 14.5% | .0234% |
| 2,000 | 47.4% | 6.0% | 8.0% | .0078% |
| 4,000 | 25.2% | 5.0% | 10.9% | 0 |
| 8,000 | 13.4% | 27.8% | 31.9% | 0 |
| 16,000 | 8.6% | 28.1% | 20.9% | 0 |
| 32,000 | 39.6% | 14.4% | 22.6% | 0 |
| 64,000 | 56.3% | 7.0% | 14.7% | 0 |
| 128,000 | 57.0% | 5.6% | 8.2% | 0 |
| 256,000 | 35.8% | 5.0% | 5.3% | 0 |
| 512,000 | 20.4% | 15.2% | 2.6% | 0 |
| 1,024,000 | 11.2% | 34.5% | 12.1% | 0 |
| 2,048,000 | 22.6% | 22.4% | 32.1% | 0 |
| 4,096,000 | 49.6% | 11.1% | 22.7% | 0 |
| 8,192,000 | 58.7% | 6.2% | 12.8% | 0 |
| 16,384,000 | 42.5% | 5.5% | 6.3% | 0 |

Seven and fourteen change places four times in these fifteen rows. **A ranking of the two at one count does not carry to another.** Seven is ahead at 8,000, 16,000 and 1,024,000; the two are within .2 points at 2,048,000; fourteen is ahead in the other eleven rows.

**Why the crystal does not trade.** A deal at rests reads its turn, height and order from the three readings themselves, the two others each less the turn, which is a shear that shrinks as the count grows. So the chart's stretch, one factor to each share, acts on the readings after this shear. The three readings of a nonzero whole number multiply to at least one in size, which [keeps the readings' own lattice above .905 spacings under every such squeeze](ball-bands.md#what-keeps-the-poles-even); with the shear included, the grid finds six cells under 0.75 at 1,000, two at 2,000 and none at the later doublings. By powers the same squeeze falls on the two turns, which are a shear of the readings, and a squeeze of sheared readings is not a squeeze of readings. Seven and fourteen are one lattice under two shears, so the one chart crowds them at different counts.

## Can a law with three real rests repeat as it grows?

**By powers: no period for three real rests.** The ideal ring frame would need a nontrivial unit scaling the other two readings equally, whichever rest is first. Only plastic of these three has such a unit. Isolated matches in the ideal frame are possible. The integer order separately rules out a period of the full shares for all three.

**At rests, with unequal windows: it settles on one shape.** A deal at rests divides two readings by the widths of two windows. Multiplying every whole number by a unit $u$ multiplies its readings by $u_1$, $u_2$, $u_3$. So windows widened by $|u_2/u_1|$ and $|u_3/u_1|$, with the count grown by $|u_1|^{-3}$ to fill them, give the same lattice in shares, but for the shear of the turn, which shrinks as the windows widen. **Measured** for the heptagon with $u$ the mate $c^2-2$: windows from 40 by 40, widened 4.049 and 2.802 times a step while the count grows 11.34 times, so that one window grows as the count to the power .576 and the other to .424.

| Count | Windows grown along the unit | Equal windows |
|---:|---|---|
| 229 | .9441 1.0335 1.0781 | .9441 1.0335 1.0781 |
| 2,593 | .9513 1.0230 1.0814 | .9419 1.0682 1.1730 |
| 29,418 | .9454 1.0243 1.0852 | .9590 1.0195 1.1013 |
| 333,744 | .9467 1.0233 1.0851 | .9612 1.0125 1.0502 |
| 3,786,269 | .9461 1.0235 1.0854 | .9557 1.0254 1.0991 |

The last two rows on the left agree to .0007. Equal windows, which the [crystal](ball-bands.md) uses, scale the two outer readings equally. Up to a common scale this is the inverse of squeezing the first reading. So the ideal frame again has no global period.

**A copy scaled equally in every direction: no.** A unit other than $\pm1$ of such a law scales its three readings by three different sizes, so the copy of the lattice it gives is never a plain enlargement. A third reading from the same ring is one of these three. A round enlargement needs more readings: [the 21-gon has six and one split of them is round](twenty-one.md#the-one-split-that-is-round), at a measured cost in crowding.

## Limits

- The unit arguments use exact reciprocals and positive real counts. The measurements use the dealer's steps and keep $k/n$ as the order.
- Only the ladder, the named counts and the rounded comparison counts were sampled for the powers curves.
- The stretch reading is the chart's first derivative on a grid. It leaves out the axis and the centre and it is not a count of dots. The dealt column is.
- In the measured frame the lengths are binary64, reduced until no basis step can be shortened by the other two.
- The windows grown along a unit are read here as a lattice. No such deal exists in the library. Placed in the ball from the test side, it keeps its median neighbour and sheet gap from step to step but not its closest pair, crowded count or largest hole: [can a deal at rests grow without changing its figures?](widened-windows.md).
- A pair of turns other than a reciprocal and its square, with a shear nearer the readings, is read in [which two turns a deal by index should take](turn/pairs.md).

## Replay

```sh
cargo test --release --features experimental --lib -- --ignored by_powers_against_the_count --nocapture --test-threads=1
cargo test --release --features experimental --lib bands::shape -- --nocapture
```

The first prints the dealer's steps, the lengths at all 226 counts, the changes of shape, the directions, the stretch and window tables and the dealt percentages to two places. The midpoint checks have their own replay above. The second prints the crystal fractions and checks the closest pair against dealt dots, isolated matches in the ideal heptagon frame, agreement between seven and fourteen in the measured frame, plastic's near return there but not in shares, and the difference between growing windows along a unit and growing them equally.
