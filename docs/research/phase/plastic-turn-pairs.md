# Which two turns a deal by index should take from plastic's ring

At 100,000 and 1,048,576 dots, [plastic by powers](trading-places.md#where-the-crowding-comes-from) crowds about 12 and 14 per cent of the dots. **Exchanging longitude and height steps** cuts that to [1.61 and 2.32 per cent](#dealt-in-the-ball), all in the caps. The [heptagon's pair](turn/pairs.md) stays below one per cent. Plastic's complex conjugate readings change which stretches preserve spacing.

**Proved.** With a complex pair of readings there is no axis for a turn to lie along. The chart's unequal stretch of the two turns is a squeeze of the ring's readings at one distance from the equator at most, for any pair, and for whole coefficients at none. For pairs of index 1 the ideal stretched lattice keeps a floor of 1.027 spacings divided by the cube root of the residual squeeze and by an order correction. Even before that correction the floor reaches 0.75 over at most about 92.1 per cent of heights. **Measured** on 160 sample heights, the angular test passes at 91.2 per cent for the exchange and 32.5 for plastic by powers. This is not a bound on distances between dealt dots.

**Measured without poles.** On six separate cube faces the exchange has no crowded dot more than a spacing from a seam at 100,000, 256,000 or 1,048,576 dots. [Joining five of the twelve seams](#how-many-seams-can-be-joined) cuts the crowded counts from 2,772, 5,259 and 13,324 to **1,660, 3,086 and 7,918**. That beats the exchange on the usual ball only at the last count. The crystal on the usual ball crowds just 33, 51 and 121.

**Decision: the caller supplies the turns.** Use `cover::combinations([-1, -1, 0], [[0, 1], [1, 0]])` for the exchange. The library keeps [the powers in order](turn/order.md#in-the-ball) and gives the exchange no separate name. It led a finite [stretch search](#the-search), not every measure of spacing. At 256,000 dots it cuts the crowded count from 16,645 to 2,921 but enlarges the hole from 1.1246 to 1.3164 spacings. Even where the crowding falls depends on the chart: only in the caps on the usual ball, near seams on separate faces, and [inside faces too](#on-charts-without-poles) on the fold and the band.

## A pair of turns

Use the [same pair notation and index](turn/pairs.md#a-pair-of-turns) with $\alpha=\alpha_1\approx.754878$ the reciprocal of plastic's rest $\approx1.324718$, $\alpha_2\approx-.877439+.744862i$ and $\alpha_3=\bar\alpha_2$. These reciprocal roots sum to $-1$ and solve $x^3+x^2-1=0$, irreducible since neither $1$ nor $-1$ is a root. As $1/\alpha=\alpha+\alpha^2$, the ring has basis $1,\alpha,\alpha^2$. For integer rows $(a,b)\,(c,d)$ the index is $|ad-bc|\ne0$. Powers use $(1,0)\,(0,1)$; the exchange uses $(0,1)\,(1,0)$.

## What a complex pair changes

The heptagon's page proves that [no axis of the readings lies along a turn](turn/pairs.md#how-near-a-turn-can-lie-to-a-reading). Here is that proof again, statement by statement.

**Proved: the identity stands.** Write $\beta_j=a\alpha_j+b\alpha_j^2$ for the first turn read at rest $j$. Put $\theta=(a-b)-b\alpha$. Then for the three rests in any order

$$\beta_i-\beta_j=(\alpha_i-\alpha_j)\,\theta_k ,$$

since two reciprocals sum to $-1$ less the third. $\theta$ is not zero, so its three readings multiply to a whole number $N$ that is not zero: $N=x^3-x^2y+y^3$ for $\theta=x+y\alpha$. A unit test checks the identity in complex numbers and $N\neq0$ for every turn of the search.

**Proved: there is no axis.** A step $\xi$ of $\Gamma$ has a real reading $\xi_1$ and a complex one $\xi_2$, with $\xi_3=\bar\xi_2$, and likewise $\theta_3=\bar\theta_2$. So the two terms of each turn are conjugates. With $z=(\alpha_1-\alpha_2)\,\xi_2$ and $\eta$ the second turn's number,

$$\text{longitude step}=2\,\langle z,\theta_2\rangle,\qquad\text{height step}=2\,\langle z,\eta_2\rangle,\qquad \langle z,w\rangle=\Re(z\bar w).$$

For the heptagon the second and third readings were two lines in the plane of the two turns. Here they are one plane, laid on it by the map whose rows are $\theta_2$ and $\eta_2$.

**Proved: fewer squeezes keep the floor.** The ring's lattice keeps its floor under any change of scale of the readings that keeps their product. With three real readings two scales are free. With a complex pair the product is $\xi_1|\xi_2|^2$: scale $\xi_1$ by $s$ and $\xi_2$ by $s^{-1/2}$, with any turn or mirror of its plane. On the plane of $z$ those are the maps that send circles to circles.

**Proved: so an unequal stretch is a squeeze of the readings at one ratio at most.** Let the chart stretch longitude by $\sigma_1$ and height by $\sigma_2$, and put $\kappa=\sigma_2/\sigma_1$. The circle $|z|=1$ lands on an ellipse; call its long axis over its short the **residual squeeze** $c$. The lattice in the ball is $\Gamma$ under a squeeze of its readings and then under one more, of size $c$. Now $c=1$ exactly when $\theta_2$ and $\eta_2$ are square to each other and $\kappa=\kappa_0=|\theta_2|/|\eta_2|$, and in general

$$c\ \ge\ \max(\kappa/\kappa_0,\ \kappa_0/\kappa),$$

because the long axis is at least the longer row and the short axis at most the shorter. The chart has $\kappa=1/(\pi(1-\mu^2))$ at height $\mu$ of the sphere, which takes each value at one distance from the equator. For the heptagon, axes along the turns would have made every ratio a squeeze of the readings. Here the best case gives one.

**Proved: no pair is square.** If $\theta_2$ and $\eta_2$ were square to each other, the number $\eta/\theta$ of the field would read $ti$ at the complex rest, $t$ real and not zero. Its square would read $-t^2$ there and at the conjugate rest. A number of a cubic field with two equal readings is rational, so the square would be $-t^2$ at the real rest too, where it is the square of a real number. A unit test finds the nearest pair of the search .056° from square. This is what "no axis lies along a turn" becomes. It limits less than it did, since a square pair would still be round at one distance from the equator only.

**Proved, with one fact cited: the floor less the residual squeeze.** Take a pair of index 1 at a smooth place of positive radius where the chart's stretch $(\sigma_1,\sigma_2,\sigma_3)$ of the three shares leaves a residual squeeze $c$. Every nonzero step of the ideal lattice stretched so is at least

$$\frac{F}{c^{1/3}\,(1+\varepsilon)}\ \text{spacings},\qquad F=\frac{\sqrt3}{23^{1/6}}=1.0271,\qquad \varepsilon=\frac{2\sigma_3}{n\,s\,|\alpha_1-\alpha_2|},$$

with $s$ the short axis of the ellipse that $|z|=1$ lands on.

- *Cited.* $\Gamma$ is the ring's whole numbers each divided by $3\alpha^2+2\alpha$, the derivative of the law of $\alpha$ (Euler's lemma on the dual of a ring with one generator; [Conrad, Theorem 3.7](https://kconrad.math.uconn.edu/blurbs/gradnumthy/different.pdf)). The three readings of that number multiply to 23 in size, plastic's discriminant. So $\xi_1|\xi_2|^2$ is a whole number over 23 and not zero, and one step of $\Gamma$ has room $1/(2\sqrt{23})$ in the frame of $\xi_1$ and the two parts of $\xi_2$.
- Put $\xi_1/n$ for the order. The turns' part of the stretched step is at least $s\,|\alpha_1-\alpha_2|\,|\xi_2|$ long. The inequality of the arithmetic and geometric means on the order's square and the two halves of the turns' square gives a squared length of at least three times the cube root of their product, which holds $(\xi_1|\xi_2|^2)^2\ge 23^{-2}$. One dot's room holds the ellipse's two axes, $s$ and $cs$. Dividing, every other factor cancels and $3/(23c^2)^{1/3}$ is left for the square.
- The order is in truth $k/n$ with $k=\xi_1+2\Re\xi_2$. The difference is at most $\varepsilon$ times the step's own length, since $|\xi_2|$ is at most that length over $s\,|\alpha_1-\alpha_2|$. For the exchange $s^2 c=16\pi R^2|\Im\alpha_2|$ by the determinant of the two rows, including both factors of 2. With $nR^3=i+\tfrac12$ and $\sigma_3=1/(3R^2)$, $1\le c<2.42$ outside the cones gives $.060<\varepsilon(i+\tfrac12)<.10$.

A unit test compares the bound with the shortest step of the stored lattice, reduced in binary64 with a relative allowance of $10^{-9}$, at 1,280 places: four pairs of index 1, four counts from 1,000 to 16,384,000, twenty heights and four radii. No sampled step falls below it by more than that allowance, and one is within a tenth of it. The heptagon's own floor by the same formula is $\sqrt3/49^{1/6}=.9054$, the [.905](ball-bands.md#what-keeps-the-poles-even) its lattice keeps under a squeeze of its readings.

**Proved, with the same fact cited: the floor depends only on the ring's discriminant.** Take a monic cubic $f$ with whole coefficients, irreducible over the rationals, with one real root and a complex pair. Write $\alpha_1,\alpha_2,\alpha_3$ for its roots, the three readings of the generator $\alpha$ of the ring $\mathbb Z[\alpha]$. For plastic these are the reciprocals of the original rests. In general put $t=\alpha_1+\alpha_2+\alpha_3$, the trace of $\alpha$. The turn identity stands with $\theta=(a+bt)-b\alpha$ since $\alpha_i+\alpha_j=t-\alpha_k$.

For a pair of index 1 the cited lemma gives the trace dual $\Gamma=\mathbb Z[\alpha]/f'(\alpha)$, meaning each element of the ring divided by the derivative. The three readings of the derivative multiply to the ring's discriminant $D$ in absolute value. Every nonzero step therefore has $\xi_1|\xi_2|^2$ a **nonzero** whole number over $|D|$: no reading of a nonzero field element vanishes. One step has room $1/(2\sqrt{|D|})$. As before, $|\alpha_1-\alpha_2|$, the count and the chart's stretch cancel, leaving the floor under squeezes of the readings:

$$F(D)=\frac{\sqrt3}{|D|^{1/6}} .$$

**Proved: the floor is attained.** The step $1/f'(\alpha)$ of $\Gamma$ has $\xi_1|\xi_2|^2=1/|D|$ exactly. Squeeze the readings, keeping their product, until the square of its real reading is half the square of its complex reading's size. The means then agree and that step is $F(D)$ spacings long. So $F(D)$ is the least the shortest step becomes over the squeezes of the readings, not only a bound on it.

The ring need not contain every whole number of the field. If its basis has index $m$ in the full ring, the basis change multiplies the determinant of the readings by $m$, hence the discriminant by $m^2$. Use that larger absolute discriminant, not the field's. This index is separate from the index of the two turns in the chosen ring.

| Law of the rest | $D$ | Floor | Residual squeeze it can take at 0.75 spacings |
|---|---:|---:|---:|
| $x^3-x-1$, plastic | $-23$ | 1.0271 | 2.568 |
| $x^3-x^2-1$ | $-31$ | .9772 | 2.212 |
| $x^3-x^2-x-1$ | $-44$ | .9218 | 1.857 |
| $x^3-2x^2-1$ | $-59$ | .8778 | 1.604 |

The squeeze a ring can take is $(F/.75)^3\approx12.32/\sqrt{|D|}$. From $|D|=152$ on it is under one, and the floor is under 0.75 spacings even where the stretch is round. A unit test repeats the comparison for the three other laws at 640 places each, by powers and exchanged: no sampled step is under the bound beyond the same allowance, and for each ring one is within half a per cent of it. A ring without a single generator is outside this proof, though not outside the bound cited next.

**Cited: bounds on the product.** For an arbitrary lattice let $P$ be the infimum, over nonzero steps, of the absolute product divided by the room of one step. With a real and a complex reading the product is $|\xi_1|\,|\xi_2|^2$ and Davenport gives $P\le 2/\sqrt{23}$ ([1939](https://doi.org/10.1112/plms/s2-45.1.98); stated in [Davenport and Mahler, p. 106](https://carmamaths.org/resources/mahler/docs/089.pdf), equation (1)). With three real readings the product is $|\xi_1\xi_2\xi_3|$ and he gives $P\le 1/7$ (1938; see the determinant 7 in [Evertse, 2018](https://arxiv.org/abs/1806.00356), §1).

**Proved from them: no lattice has a higher floor.** If a step has a zero reading, shrink every nonzero reading together and expand the zero ones to keep the volume fixed, counting a complex reading twice. The step becomes arbitrarily short. This is why the field hypothesis matters above: for $(x-1)(x^2+1)$ the trace dual contains $(\alpha^2+1)/f'(\alpha)$ with readings $1,0,0$. Its lattice has floor zero, not $F(-16)$.

Otherwise take steps whose products per unit of room approach $P$. Balance the real square against the two halves of the complex square as above, or make the three real squares equal. Their lengths in spacings approach $\sqrt3(P/2)^{1/3}$ or $\sqrt3 P^{1/3}$ respectively. No attainment is needed. Plastic's $\Gamma$ and the heptagon's meet the bounds exactly, with $1/23$ over a room of $1/(2\sqrt{23})$ and $1/49$ over a room of $1/7$. So **no lattice keeps more than plastic's $\sqrt3/23^{1/6}$ spacings under every squeeze of a real and a complex reading, or more than the heptagon's $\sqrt3/49^{1/6}$ under every squeeze of three real ones.** Searching other rings cannot raise either floor.

**What that does not decide.** The floor is the worst squeeze, and a chart applies only some. The heptagon's floor is the lower of the two, yet its pair crowds fewer dots on the usual ball than the exchange in plastic's ring at the three counts below, because one of its axes lies near longitude. So a ranking of rings by floor is not a ranking by crowded dots in any chart: the caps and the seams decide those. Nor does it speak of pairs of index above 1, whose deals have more steps than $\Gamma$. With three real readings the squeezes are along the three axes, and no turn lies along an axis.

**Proved: what the angular test holds.** Before the order correction a pair of index 1 passes where $c\le C=(F/.75)^3\approx2.568$. This requires $\kappa_0/C\le\kappa\le C\kappa_0$. Put $x=\pi\kappa_0/C$. For $x\le1$ the allowed band starts at the equator if nonempty and grows up to $|\mu|=\sqrt{1-1/C^2}$ at $x=1$. For $x>1$ its width is $\sqrt{1-1/(C^2 x)}-\sqrt{1-1/x}$, decreasing since the difference of squares decreases and the sum increases. Thus the ceiling is $\sqrt{1-1/C^2}<.9211$; equality with the ceiling would require square rows.

| Pair | $\theta$, $\eta$ | Angle between $\theta_2$ and $\eta_2$ | $\kappa_0$ | Residual squeeze at the equator | Heights held |
|---|---|---:|---:|---:|---:|
| Plastic by powers $(1,0)\,(0,1)$ | $1$, $-1-\alpha$ | 99.3° | $1/\alpha=1.325$ | 4.22 | 32.5% |
| Plastic's turns exchanged $(0,1)\,(1,0)$ | $-1-\alpha$, $1$ | 99.3° | $\alpha=.755$ | 2.42 | 91.2% |
| $(0,1)\,(1,1)$ | $-1-\alpha$, $-\alpha$ | 59.0° | .656 | 2.58 | 80.0% |
| Continuous ceiling (square rows) | | 90° | .817 | 2.57 | 92.1% |

The first three fractions count passes of the angular test at the middles of 160 equal cells of height, as the search's reading takes them. $|1+\alpha_2|=\alpha$ exactly, because $\alpha^2(1+\alpha)=1$ and $1+\alpha$ is a unit. At the equator the chart stretches longitude $\pi$ times as much as height. By powers the lattice is the longer along longitude as well, and the residual squeeze there is 4.22. Exchanged it is the longer along height, and the squeeze is 2.42, inside what the floor can take. For rows meeting at angle $A$, the sum of squared lengths divided by the absolute determinant gives $c+1/c=(\kappa/\kappa_0+\kappa_0/\kappa)/|\sin A|$. For the exchange $|\cos A|=(1-\alpha)/(2\alpha)$; substituting shows $c<2.42$ from the equator to $|\mu|=.9$ (check both ends by convexity in $\kappa$). The 146 passes out of 160 do not locate the exact boundary.

**Cited.** Since $ad-bc\ne0$, the turns and 1 form a rational basis of $\mathbb Q(\alpha)$. The [same product argument](turn/pairs.md#what-is-proved-cited-modelled-and-measured) applies ([Cassels and Swinnerton-Dyer, 1955](https://doi.org/10.1098/rsta.1955.0010); [Peck, 1961](https://doi.org/10.1090/S0002-9904-1961-10565-X), [basis case](https://arxiv.org/abs/2609.29469)). Over unrestricted gaps no ideal pair keeps a positive floor under every squeeze of the three shares. One chart at one count uses only some squeezes.

**Inferred.** The exchange may be hard to improve enough to match the heptagon's pair in this chart. The heptagon's pair is even because one axis lies within 2.8° of longitude, which makes the chart's stretch nearly a squeeze of the readings at every height short of a small cap. Plastic has no such alignment to approach, and the search below finds no pair under 3.9 per cent at its worst doubling. The floor does not prove this: the angular test misses 14 of 160 sampled heights and the dealt exchange crowds 1.6 to 4.6 per cent of its dots, so the floor is not what limits a pair.

## The search

The search runs the [heptagon's](turn/pairs.md#the-search) list of 6,812 pairs, 186 of them the whole ring, through the same stretch reading over the fifteen counts.

| By worst | By mean | Pair | Index | Worst | Mean |
|---:|---:|---|---:|---:|---:|
| 1 | 1 | $(0,1)\,(1,0)$, plastic's turns exchanged | 1 | 3.9% | 2.2% |
| 2 | 2 | $(0,1)\,(1,1)$ | 1 | 7.4% | 3.4% |
| 3 | 3 | $(1,3)\,(3,-3)$ | 12 | 22.1% | 5.7% |
| 4 | 5 | $(0,3)\,(1,-3)$ | 3 | 23.3% | 10.0% |
| 5 | 8 | $(2,-6)\,(2,6)$ | 24 | 23.5% | 11.4% |
| 6 | | $(0,1)\,(1,-1)$ | 1 | 24.8% | 12.8% |
| | 4 | $(3,-6)\,(2,4)$ | 24 | 51.5% | 8.7% |
| 15 | 27 | Plastic by powers | 1 | 32.1% | 15.0% |
| | | The heptagon's $(0,1)\,(1,-4)$, in its own ring | 1 | 1.0% | .6% |
| | | Crystal | | .0% | .0% |

A blank rank lies beyond the twelfth. The exchange leads both rankings: .3 to 3.9 per cent, worst at 8,000, against 2.6 to 32.1 by powers. Giving longitude to the square cuts the worst reading by a factor of eight here and [six for seven and fourteen](turn/pairs.md#the-search). No plastic pair stays below one per cent, one stays below five and two below ten, against two and four for the heptagon. All others reach at least 22 per cent. The [crystal control](turn/pairs.md#the-search) is the same in both searches.

## Dealt in the ball

**Measured** with the [same dealer, spacing units, crowding threshold and caps](turn/pairs.md#dealt-in-the-ball), substituting the exchange's worst doubling, 8,000, for the heptagon leader's 256,000.

| Count | Deal | Stretch reading | Crowded | Of them in the caps | Closest pair | Largest hole |
|---:|---|---:|---:|---:|---:|---:|
| 8,000 | Crystal | .00% | 18 (.225%) | 16 | .4126 | 1.0876 |
| | Plastic by powers | 31.88% | 2,852 (35.650%) | 73 | .5323 | 1.1246 |
| | The heptagon's $(0,1)\,(1,-4)$ | .34% | 49 (.613%) | 48 | .4942 | 1.0911 |
| | Plastic's turns exchanged | 3.95% | 370 (4.625%) | 370 | .5484 | 1.1236 |
| 100,000 | Crystal | .00% | 33 (.033%) | 25 | .4043 | 1.2244 |
| | Plastic by powers | 10.14% | 11,858 (11.858%) | 2,252 | .5323 | 1.1974 |
| | The heptagon's $(0,1)\,(1,-4)$ | .62% | 740 (.740%) | 739 | .4898 | 1.4608 |
| | Plastic's turns exchanged | 1.30% | 1,610 (1.610%) | 1,610 | .5484 | 1.1063 |
| 1,048,576 | Crystal | .00% | 121 (.012%) | 102 | .3705 | 1.1446 |
| | Plastic by powers | 12.94% | 148,666 (14.178%) | 4,660 | .3210 | 1.4227 |
| | The heptagon's $(0,1)\,(1,-4)$ | .34% | 4,439 (.423%) | 4,438 | .4898 | 1.2419 |
| | Plastic's turns exchanged | 1.85% | 24,281 (2.316%) | 24,281 | .3107 | 1.4173 |

- **Crowding.** In count order, plastic by powers crowds 7.7, 7.4 and 6.1 times as many dots as the exchange. The exchange crowds 7.6, 2.2 and 5.5 times as many as the heptagon's pair and 21, 49 and 201 times as many as the crystal. No other search candidate was dealt; the runner-up's 7.4 per cent is modelled only.
- **Where.** Every crowded dot of the exchange is in the caps at each count: 46.3, 16.1 and 23.2 per cent of the dots there. Outside the caps it has none, where the heptagon's pair has one each time, the crystal 2, 8 and 19, and plastic by powers 2,779, 9,606 and 144,006. The floor says as much for the stretched lattice: it holds every height outside the caps.
- **Closest pair and largest hole.** At 8,000 and 100,000 its closest pair, .5484, is the farthest apart of the four rows. At 100,000 its largest hole is the smallest of the four, crystal included. At 1,048,576 its closest pair is the nearest of the four and its hole is plastic's by powers to two places. At 256,000, [dealt with both orders of three laws](turn/order.md#in-the-ball), its closest pair is .3877 against .5323 by powers and its hole 1.3164 against 1.1246.

## On charts without poles

The floor's proof used two things of the ball's chart: the two turns land in the plane square to the radius, and volume is kept. **Proved:** so at smooth points of positive radius it stands on any chart of equal volume that lays the order along the radius, with $c$ the long axis over the short of the ellipse that $|z|=1$ lands on under the chart's two derivatives, at whatever angle they meet. [Three such charts](bounded-turns.md#what-changes-between-columns) have joins in place of poles: a folded square, six separate cube faces, and a band of four faces with two more above.

**Proved.** Divide the chart's second angular derivative by $\kappa_0$. Call the ratio of the long and short axes of the resulting image of a circle the **chart's ratio**. To recover the pair's map, first apply the two rows $\theta_2,\kappa_0\eta_2$ of equal length. For the exchange their axis ratio is about 1.178. Axis ratios multiply at most. Thus a sufficient test for the stretched lattice is

$$c(1+\varepsilon)^3\le (F/.75)^3,\qquad c\le\text{chart's ratio}\times 1.18.$$

Here 1.18 rounds up: the absolute cosine between the rows is $(1-\alpha)/(2\alpha)<.163$, so their ratio is below $\sqrt{1.163/.837}<1.18$. The table gives the **angular** test, before the order correction: the rounded thresholds are 2.568 for $c$ and about 2.18 for the chart alone with the exchange. Missing a threshold does not prove a short step.

| Chart | Chart's ratio for exchange | Exchange: residual squeeze | Sphere held | By powers: residual squeeze | Sphere held |
|---|---:|---:|---:|---:|---:|
| Allowed | 2.18 | 2.568 | | 2.568 | |
| Usual ball | no bound | no bound | 91.2% | no bound | 32.5% |
| Fold | 3.36 | 3.86 | 74.2% | 3.88 | 74.2% |
| Six separate faces | 1.74 | 1.90 | 100% | 3.12 | 69.1% |
| Band of faces | 3.09 | 3.17 | 67.2% | 5.53 | 37.0% |

**Measured.** The bounded rows give rounded sample maxima and fractions passing the angular test, not bounds between samples. The replay takes central differences at the middles of 240 by 180 equal divisions of the turns, off the cuts. The usual ball's fractions use the heights above.

### Why all six faces pass

**Proved for the derivative.** On the [unit face](../../../src/experimental/fill/tests/bands/faces.rs), for $a>0$ put $t=b/a$ in the sector $0\le b\le a\le1$. Reflections and exchanges cover the others. Write

$$k=\pi/6,\quad g=4-\frac{\sqrt2}{\sqrt2-\cos(kt/2)},\quad H=g'/2,\quad L=1-a^2g/4.$$

Before lifting to the sphere the planar radius is $a\sqrt g$. The lift stretches radially by $1/\sqrt L$ and across by $\sqrt L$. Thus in meridian and parallel directions the two rows of the face derivative are

$$\frac{(g-tH,H)}{\sqrt{gL}},\qquad k\sqrt{L/g}\,(-t,1).$$

The first follows by differentiation. The longitude on each ray is constant: its tangent is $\sqrt2\sin(kt/2)/(\sqrt2\cos(kt/2)-1)$. Differentiating the angle gives $k/g$, hence the second row. In the input frame along and across $(1,t)$ the first row becomes $\sqrt{kX}(1,D)$, where

$$X=\frac{g}{k(1+t^2)L},\qquad D=(1+t^2)H/g-t.$$

The second row is then $(0,\sqrt{k/X})$. For the unscaled face's axis ratio $r$, divide the sum of squared entries by the determinant to get $r+1/r=X(1+D^2)+1/X$.

- $.585<g<.846$ and $.238t\le H\le.283t$: in $H=\sqrt2\,k\sin(kt/2)/(4(\sqrt2-\cos(kt/2))^2)$ use the chord and tangent bounds for sine and the endpoint cosines. Hence $-.45<-.72t+.28t^3\le D\le0$.
- $g/(1+t^2)$ therefore decreases, giving $X>.80$ from $t=1$ and $L\le1$. Also $g\le.586+.283t^2$ by integration. With $u=t^2$, $.586+.283u<.69(1+u)(1-(.586+.283u)/4)$ by concavity and the endpoints. So $X<.69/k<1.32$.
- At both endpoints of that interval $X(1+.45^2)+1/X<2.35$, hence throughout by convexity. Thus $r<1.8$. The separate faces scale the columns by 6 and $4/\alpha$ for the exchange. Their ratio is below 1.133, so the chart's ratio is below 2.04 and $c<2.41$. These bounds include one-sided limits, not a derivative across a cut or a unique derivative at the centre.

At radius $R$, the product of the two axes for the pair (without the common factor 2 in the turn steps) is $4\pi R^2|\Im\alpha_2|$. Hence $s>1.96R$. With $\sigma_3=1/(3R^2)$ and $nR^3=i+1/2$, the correction is below $.21/(i+1/2)$. Even with it the floor exceeds .75 for $i\ge12$. This bounds the tangent lattice, not the distance between dealt dots.

**Where the test fails.** Let $A,B$ be the squared lengths of the face derivative's columns, $K$ its absolute determinant, and $\lambda$ the ratio of the two input scales times $\kappa_0$. Reflect one input if necessary so the columns' dot product and the turn rows' dot product have the same sign. Then $c+1/c\ge(\lambda A+B/\lambda)/K$: the cross term adds to the squared entries and the sine of the angle between the turn rows is at most one.

- Approach the face centre with $t\to1$ from below. The rows above give $A>.75$, $B>.38$, $K=k$ in the limit. For powers on the separate faces $\lambda=3/(2\alpha)$; on the four band faces it is $8\alpha/3$ or $8/(3\alpha)$. All exceed 1.98, so the lower bound exceeds 3.1 (it increases there).
- On the [fold](../../../src/experimental/fill/tests/bands/folds.rs), approach $(p,q)=(1,0)$ inside the upper triangle. In these coordinates the radial and transverse rows tend to $(2,2)$ and $(0,\pi/2)$, up to signs. So $A=4$, $B=4+\pi^2/4$, $K=\pi$. With $\lambda=\alpha$ or $1/\alpha$ the lower bound again exceeds 3.1.

Since $2.568+1/2.568<3$, nearby smooth points fail even the angular test. Only the exchange on separate faces passes throughout.

### What the dots do

**Prediction.** On those six faces expect no crowded dot more than a spacing from a seam. The sampled squeeze suggests $1.027/1.895^{1/3}\approx.830$ spacings before the order correction.

**Measured.** Crowded dots in the whole ball, each deal's same shares passed to all four charts. The crystal's and the heptagon pair's rows are [that page's](bounded-turns.md), printed again by this replay.

| Dots | Deal | Usual ball | Fold | Six separate faces | Band of faces |
|---:|---|---:|---:|---:|---:|
| 100,000 | Plastic's turns exchanged | 1,610 | 5,949 | 2,772 | 5,723 |
|  | Plastic by powers | 11,858 | 5,949 | 3,517 | 13,085 |
|  | The heptagon's $(0,1)\,(1,-4)$ | 740 | 10,100 | 3,040 | 4,088 |
|  | Crystal | 33 | 17,329 | 2,857 | 1,912 |
| 256,000 | Plastic's turns exchanged | 2,921 | 12,316 | 5,259 | 9,102 |
|  | Plastic by powers | 16,645 | 12,316 | 10,655 | 34,835 |
|  | The heptagon's $(0,1)\,(1,-4)$ | 2,354 | 54,068 | 5,492 | 18,657 |
|  | Crystal | 51 | 25,845 | 5,405 | 3,653 |
| 1,048,576 | Plastic's turns exchanged | 24,281 | 19,661 | 13,324 | 17,948 |
|  | Plastic by powers | 148,666 | 19,661 | 28,237 | 173,259 |
|  | The heptagon's $(0,1)\,(1,-4)$ | 4,439 | 142,542 | 13,740 | 24,129 |
|  | Crystal | 121 | 157,719 | 13,926 | 9,249 |

Of the dots more than a spacing from every join: how many are crowded, and their closest pair in spacings.

| Dots | Deal | Fold | Six separate faces | Band of faces |
|---:|---|---:|---:|---:|
| 100,000 | Plastic's turns exchanged | 4,565, .6761 | 0, .8413 | 3,522, .7130 |
|  | Plastic by powers | 4,565, .6761 | 616, .7169 | 9,518, .6274 |
|  | The heptagon's $(0,1)\,(1,-4)$ | 8,253, .6096 | 231, .7352 | 1,961, .6951 |
|  | Crystal | 15,467, .5347 | 1, .7199 | 0, .8275 |
| 256,000 | Plastic's turns exchanged | 9,321, .6761 | 0, .8413 | 5,239, .7130 |
|  | Plastic by powers | 9,321, .6761 | 5,292, .7169 | 28,607, .6274 |
|  | The heptagon's $(0,1)\,(1,-4)$ | 50,408, .6055 | 231, .7352 | 12,990, .6951 |
|  | Crystal | 22,300, .5210 | 2, .7329 | 1, .7345 |
| 1,048,576 | Plastic's turns exchanged | 12,718, .6761 | 0, .8413 | 8,514, .7130 |
|  | Plastic by powers | 12,718, .6761 | 14,592, .7169 | 156,878, .6274 |
|  | The heptagon's $(0,1)\,(1,-4)$ | 133,233, .6017 | 231, .7352 | 13,100, .6951 |
|  | Crystal | 149,305, .6314 | 0, .8269 | 5, .6896 |

- **The prediction holds at these counts.** On the six separate faces the exchange has no crowded dot more than a spacing from a seam. The smallest distance from such a dot to any neighbour is .8413 spacings each time. All 2,772, 5,259 and 13,324 of its crowded dots are within a spacing of a seam.
- **Where the proof does not reach, dots crowd away from joins.** The exchange has 4,565 to 12,718 of them on the fold and 3,522 to 8,514 on the band. Plastic by powers has 616 to 14,592 on the six faces, and the heptagon's pair 231.
- **Proved: the fold cannot tell the two orders apart.** In exact arithmetic exchanging the fold's two shares mirrors the ball in the plane where its first and third coordinates agree, and the exchange's shares are those of plastic by powers exchanged, step for step. The dealt figures agree to the places shown. The model's readings differ by up to .26 points, because its grid is 48 by 36.
- **Three deals pay much the same at a seam.** Within a spacing of a seam on the six faces, 23.0 to 23.5 per cent of the exchange's dots are crowded, about 24.1 of the crystal's and 23.4 to 23.7 of the heptagon pair's. Those seam bands hold 11.8, 8.7 and 5.5 per cent of the exchange, falling about as the cube root of the count rises.
- **Fewest of the six deals on that chart, by a little.** 2,772, 5,259 and 13,324 against the crystal's 2,857, 5,405 and 13,926 and the heptagon pair's 3,040, 5,492 and 13,740. [Seven and fourteen](bounded-turns.md#patch-six-separate-faces) have more at each count. The margin is about 3 per cent: the seams set the count, not the deal.
- **Against the usual ball.** At 100,000 and 256,000 the exchange crowds fewer dots on the usual ball, 1,610 and 2,921, than on any of the three. At 1,048,576 it crowds fewer on each of the three, 19,661, 13,324 and 17,948 against 24,281. The crystal on the usual ball has 33, 51 and 121, which is 84 to 110 times fewer than the exchange on the six faces.

Every figure of plastic's two orders follows. The columns are [that page's](bounded-turns.md#what-changes-between-columns): a join counts the dots within a spacing of a fold or a seam, both the crowded dots that are in a cap and at a join, and away the rest. On the usual ball the model is the stretch reading.

| Dots | Chart | Deal | Model % | Dealt % | Crowded | Closest pair | Hole | Caps: crowded / dots | Join: crowded / dots | Both | Away: crowded | Away pair | Away hole |
|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 100,000 | Usual ball | Exchanged | 1.305 | 1.610 | 1,610 | 0.5484 | 1.1063 | 1,610 / 10,001 |  |  | 1,610 | 0.5484 | 1.1063 |
|  |  | By powers | 10.141 | 11.858 | 11,858 | 0.5323 | 1.1974 | 2,252 / 9,999 |  |  | 11,858 | 0.5323 | 1.1974 |
|  | Fold | Exchanged | 4.402 | 5.949 | 5,949 | 0.2134 | 1.2801 | 388 / 10,010 | 1,384 / 5,266 | 342 | 4,565 | 0.6761 | 1.2801 |
|  |  | By powers | 4.440 | 5.949 | 5,949 | 0.2134 | 1.2801 | 388 / 10,010 | 1,384 / 5,266 | 342 | 4,565 | 0.6761 | 1.2801 |
|  | Six faces | Exchanged | 0.000 | 2.772 | 2,772 | 0.1162 | 1.2847 | 1 / 9,999 | 2,772 / 11,841 | 1 | 0 | 0.8413 | 1.2847 |
|  |  | By powers | 0.673 | 3.517 | 3,517 | 0.1738 | 1.2364 | 73 / 9,998 | 2,901 / 11,856 | 1 | 616 | 0.7169 | 1.2364 |
|  | Band | Exchanged | 3.254 | 5.723 | 5,723 | 0.0940 | 1.1855 | 87 / 10,002 | 2,201 / 11,834 | 1 | 3,522 | 0.7130 | 1.1842 |
|  |  | By powers | 9.945 | 13.085 | 13,085 | 0.1370 | 1.2501 | 0 / 10,007 | 3,567 / 11,848 | 0 | 9,518 | 0.6274 | 1.2230 |
| 256,000 | Usual ball | Exchanged | 0.656 | 1.141 | 2,921 | 0.3877 | 1.3164 | 2,921 / 25,599 |  |  | 2,921 | 0.3877 | 1.3164 |
|  |  | By powers | 5.305 | 6.502 | 16,645 | 0.5323 | 1.1246 | 2,706 / 25,601 |  |  | 16,645 | 0.5323 | 1.1246 |
|  | Fold | Exchanged | 3.498 | 4.811 | 12,316 | 0.1589 | 1.1725 | 1,496 / 25,628 | 2,995 / 9,833 | 783 | 9,321 | 0.6761 | 1.1660 |
|  |  | By powers | 3.754 | 4.811 | 12,316 | 0.1589 | 1.1725 | 1,496 / 25,628 | 2,995 / 9,833 | 783 | 9,321 | 0.6761 | 1.1660 |
|  | Six faces | Exchanged | 0.000 | 2.054 | 5,259 | 0.0894 | 1.2343 | 1 / 25,596 | 5,259 / 22,396 | 1 | 0 | 0.8413 | 1.2343 |
|  |  | By powers | 1.970 | 4.162 | 10,655 | 0.1075 | 1.2334 | 686 / 25,604 | 5,363 / 22,371 | 1 | 5,292 | 0.7169 | 1.2334 |
|  | Band | Exchanged | 1.833 | 3.555 | 9,102 | 0.0940 | 1.2671 | 706 / 25,599 | 3,863 / 22,374 | 1 | 5,239 | 0.7130 | 1.2671 |
|  |  | By powers | 11.267 | 13.607 | 34,835 | 0.0977 | 1.2899 | 0 / 25,606 | 6,228 / 22,361 | 0 | 28,607 | 0.6274 | 1.2899 |
| 1,048,576 | Usual ball | Exchanged | 1.852 | 2.316 | 24,281 | 0.3107 | 1.4173 | 24,281 / 104,859 |  |  | 24,281 | 0.3107 | 1.4173 |
|  |  | By powers | 12.937 | 14.178 | 148,666 | 0.3210 | 1.4227 | 4,660 / 104,858 |  |  | 148,666 | 0.3210 | 1.4227 |
|  | Fold | Exchanged | 1.153 | 1.875 | 19,661 | 0.1126 | 1.3035 | 3,545 / 105,026 | 6,943 / 25,073 | 1,976 | 12,718 | 0.6761 | 1.3035 |
|  |  | By powers | 1.230 | 1.875 | 19,661 | 0.1126 | 1.3035 | 3,545 / 105,026 | 6,943 / 25,073 | 1,976 | 12,718 | 0.6761 | 1.3035 |
|  | Six faces | Exchanged | 0.000 | 1.271 | 13,324 | 0.0894 | 1.2633 | 1 / 104,857 | 13,324 / 57,831 | 1 | 0 | 0.8413 | 1.2633 |
|  |  | By powers | 1.389 | 2.693 | 28,237 | 0.1010 | 1.3506 | 1,657 / 104,840 | 13,645 / 57,760 | 1 | 14,592 | 0.7169 | 1.3506 |
|  | Band | Exchanged | 0.683 | 1.712 | 17,948 | 0.0940 | 1.3314 | 1,625 / 104,862 | 9,434 / 57,772 | 1 | 8,514 | 0.7130 | 1.3314 |
|  |  | By powers | 14.771 | 16.523 | 173,259 | 0.0977 | 1.2595 | 0 / 104,872 | 16,381 / 57,789 | 0 | 156,878 | 0.6274 | 1.2135 |

## How many seams can be joined?

**Modelled.** Take one spacing as unit. At a plane cut, suppose the two lattices have unit density and independent shifts uniform in their respective cells. For a dot at depth $x$ from the cut, the expected number of neighbours across it within $r\le1$ is the volume of a spherical cap, zero beyond $r$. Average over a uniform depth in the first spacing:

$$\int_0^r\frac{\pi}{3}(r-x)^2(2r+x)\,dx=\frac{\pi r^4}4=\frac{81\pi}{1024}\quad(r=.75).$$

That bounds the chance of at least one such neighbour from above, at about **24.85%**. Two neighbours count twice in the integral. The model ignores corners, the outside of the ball and correlations across the seam. It does not bound crowding on the same side.

**Measured.** Of dots within a spacing of any of the twelve cube seams, the percentage crowded by *any* neighbour. On the [band](bounded-turns.md#band-four-continued-seams) four seams continue, so the comparison there is with two thirds of the model figure, 16.57%.

| Layout and deal | 100,000 | 256,000 | 1,048,576 |
|---|---:|---:|---:|
| Separate, exchange | 23.41 | 23.48 | 23.04 |
| Separate, crystal | 24.10 | 24.15 | 24.09 |
| Separate, heptagon pair | 23.73 | 23.54 | 23.38 |
| Band, crystal | 16.14 | 16.31 | 15.99 |

**Proved by exhaustion.** Five seams can continue on the wrapping three-by-two grid. Write each face as its outward normal and the axes of increasing first and second share, $(N,E,U)$. Reading each row from left to right, take

| Second share | First third | Middle third | Last third |
|---|---|---|---|
| Lower half | $x,y,z$ | $y,-x,z$ | $-x,-y,z$ |
| Upper half | $z,y,-x$ | $-z,-y,-x$ | $-y,z,-x$ |

The next face to the right must be $(E,-N,U)$ to meet along the whole edge: the normals exchange with the edge directions and the coordinate along the edge is unchanged. Above it must be $(U,E,-N)$. Thus the bottom joins from first to middle to last, the top from middle to last to first across the wrap. Only the first column continues upwards from the lower half.

The [replay](../../../src/experimental/fill/tests/bands/shape/pairs/bounded/joined.rs) counts both wraps. A signed permutation of space fixes the first frame without changing joins. Each remaining face has four choices of first axis and two signs for the second. Of $5!\,8^5=3,932,160$ layouts, **48 join five seams and none joins more**.

**Prediction before dealing.** Keep the exchange and the six third-by-half rectangles. Rotating a face preserves the tangent bound inside it, but that bound says nothing about chords crossing a continued edge. If the cuts cost equally and the continuations cost nothing, expect seven twelfths of the separate counts: **1,617, 3,068 and 7,772** crowded dots to the nearest whole dot.

**Measured.** Same exchange shares under each chart. Each entry gives crowded dots, closest pair and largest hole in that order.

| Dots | Usual ball | Separate faces | Five joins |
|---:|---|---|---|
| 100,000 | 1,610 / .5484 / 1.1063 | 2,772 / .1162 / 1.2847 | 1,660 / .1608 / 1.2330 |
| 256,000 | 2,921 / .3877 / 1.3164 | 5,259 / .0894 / 1.2343 | 3,086 / .1106 / 1.2633 |
| 1,048,576 | 24,281 / .3107 / 1.4173 | 13,324 / .0894 / 1.2633 | 7,918 / .1106 / 1.2583 |

The prediction came close but **underestimated all three counts**, by 2.7%, .6% and 1.9% of the prediction. The closest pair improved over separate faces at every count, but remained nearer than on the usual ball.

| Dots with five joins | Crowded in band / band population | Crowded away | Away pair | Away hole |
|---:|---:|---:|---:|---:|
| 100,000 | 1,660 / 11,841 | 0 | .8413 | 1.2330 |
| 256,000 | 3,086 / 22,396 | 0 | .8413 | 1.2633 |
| 1,048,576 | 7,918 / 57,831 | 0 | .8413 | 1.2583 |

The band still includes all twelve seams. For every crowded dot the nearest neighbour was across a cut, never on the same face or across a continued edge. This uses the face of each dot's original shares, so overlap of two seam bands cannot count a dot twice. The search maximises joins, not spacing. Only one of the 48 layouts was dealt.

## What is proved, cited, modelled, measured and inferred

- **Proved** for the [stretched lattice](#what-a-complex-pair-changes), not the dealt dots: the index-one floor and its angular limit. The proof cites Euler's lemma and Davenport's product bounds. The [extension to other charts](#on-charts-without-poles) requires equal volume and radial order.
- **Modelled** by the chart derivative: on the usual ball the stretch reading came within .7 percentage points of dealt crowding for the exchange, .3 for the heptagon pair and 3.8 for plastic by powers. The difficulty of matching the heptagon is an inference, not a bound.
- **Measured:** [both orders on four charts](#what-the-dots-do) and the [five-join exchange](#how-many-seams-can-be-joined). Heights use 160 cells; ratios, squeezes and shares held on the fold and the two original cube layouts use $240\times180$ samples.

## Limits

- One ring searched and dealt, read at its real rest; the search on one chart; one threshold, 0.75.
- Coefficients beyond 6 are not searched. For a pair of index 1 the angular ceiling is about 92.1 per cent, against 91.2 on the sampled heights for the exchange. The floor is not what limits the dealt crowding, so a better pair beyond 6 is not excluded.
- The floor is proved for index 1. A pair of larger index has other steps too, and no floor is claimed for it.
- The reading is taken at fifteen doublings and dots are dealt at three counts. The second pair of the table was not dealt.
- The usual ball measures the cost of the poles. The separate faces isolate what joining edges changes; the band changes the rectangle proportions too, and the fold tests a symmetry that the cube lacks. Keeping both orders on those charts separates the choice of turns from the choice of chart.

## Replay

```sh
cargo test --locked --offline --release --features experimental --lib two_turn_steps_from_plastics_ring -- --ignored --nocapture
cargo test --locked --offline --release --features experimental --lib bands::shape::pairs -- --nocapture
cargo test --locked --offline --release --features experimental --lib bands::shape::pairs::bounded -- --ignored --skip joined --nocapture --test-threads=3
cargo test --locked --offline --release --features experimental --lib bands::shape::pairs::bounded::joined -- --include-ignored --nocapture
```

The replay uses `cover::combinations`: each step is the odd whole number nearest $2^{64}$ times its turn. The exchange swaps the two steps of plastic by powers.

1. The search prints both rankings, the fifteen readings of each listed pair, its index, norms, angle, $\kappa_0$ and heights held, then the dealt rows.
2. The short checks include the identity, nonzero norms and absence of a square pair; the floor against the shortest step at 1,280 places, and at 640 places for each of three more rings with a complex pair; the crystal's fifteen readings; the 1,610 crowded dots in the caps; and the sampled ratios on the charts without poles.
3. The comparison prints one line per count, deal and chart for six deals on four charts.
4. The last command checks the mapped edges, counts layouts by joins and reads the three balls. Its first percentage is the seven-twelfths prediction, not the stretch reading. It also splits the crowded dots by the face of the nearest neighbour.
