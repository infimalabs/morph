# Which two turns a deal by index should take from the heptagon's ring

Keep the heptagon's ring and ball chart. Change only the two turns driven by the dot number. With [seven and fourteen by powers](../trading-places.md), the chart stretches the sheared lattice unequally: 5 to 59 per cent of sampled cells fall below the spacing threshold over fifteen doublings.

**Measured.** With longitude step $\alpha^2$ and height step $\alpha-4\alpha^2$, fewer than one per cent of dots crowd at [all three counts](#dealt-in-the-ball). All but one crowded dot lies in the caps each time. The crystal crowds fewer dots overall but more outside the caps.

**Decision: the caller supplies the turns.** To deal the [Lab's heptagon pair](../../../../viz/docs/lab.md) by index, use `cover::combinations([-1, -2, 1], [[0, 1], [1, -4]])`. The library gives it no separate name. It led the [stretch rankings](#the-search) among 6,812 pairs, not a comparison of every dealt ball. And fewer crowded dots can cost a larger hole: [at 100,000 dots](#dealt-in-the-ball) the pair leaves a hole of 1.4608 spacings against 1.2293 by powers. The choice depends on which distance matters.

## A pair of turns

Take $\alpha=\alpha_1=.801938$, the reciprocal of the heptagon's greatest rest $r$, and $\alpha_2=-2.246980$, $\alpha_3=-.554958$, the reciprocals of the other two. They are the rests of $x^3+2x^2-x-1$. Neither $1$ nor $-1$ is a rest, so this monic cubic is irreducible. With whole coefficients and $ad-bc\ne0$, write $(a,b)\,(c,d)$ for the deal whose dot $i$ of $n$ has

$$\text{longitude } i(a\alpha+b\alpha^2),\qquad \text{height } i(c\alpha+d\alpha^2),\qquad \text{order } (i+\tfrac12)/n,$$

the two turns modulo one. Seven by powers is $(1,0)\,(0,1)$.

**Proved.** Fourteen by powers is $(1,1)\,(3,2)$ with both turns reversed. Its greatest rest is $1+\alpha$, and $1/(1+\alpha)=2-\alpha-\alpha^2$, whose square is $4-3\alpha-2\alpha^2$. The odd number nearest a turn's reverse is the reverse of the odd number nearest the turn, so the steps are reverses too: a unit test holds each of the dealer's two steps for fourteen and the library's step for its combination to a sum of zero on the $2^{64}$ circle. The dealt figures below are the same for both to the places shown.

Reversing either turn reflects the flat lattice in that coordinate. The chart's local stretch acts separately on each coordinate, so the reflection preserves every stretched length. **This is why the search needs only one sign choice.** It does not follow that the finite balls are mirrors. Before cutting shares to 53 bits, reversing height sends a nonzero fraction $h$ to $1-h$, but fixes zero. Dot zero stays at the same pole, at radius $(1/(2n))^{1/3}$, not at the centre. Even with just two dots the distance changes if the second height is neither zero nor a half.

The **index** of a pair is $|ad-bc|$. **Proved:** it is how many times the whole combinations of 1 and the two turns fit in the ring, because 1, $\alpha$, $\alpha^2$ are a basis of the ring. At index 1 every step of the deal is a step of the ring's lattice $\Gamma$ in [the frame of the ring](../trading-places.md#the-frame-of-the-ring), under a new shear. At a larger index the deal has that many times as many steps, with $\Gamma$'s among them.

## How near a turn can lie to a reading

Write $\beta_j=a\alpha_j+b\alpha_j^2$ for the first turn read at rest $j$, and $\gamma_j$ for the second. For a step $\xi$ of $\Gamma$ the same subtraction as on the other page gives the pair's two turns as

$$\begin{pmatrix}\beta_1-\beta_2&\beta_1-\beta_3\\ \gamma_1-\gamma_2&\gamma_1-\gamma_3\end{pmatrix}\begin{pmatrix}\xi_2\\ \xi_3\end{pmatrix}.$$

The first column is where the axis of the second reading falls in the plane of the two turns, and the second column where the third falls. The chart stretches each turn by its own factor. If the columns lay along the turns, the stretch would be a squeeze of the readings, which [keeps the ring's lattice above .905 spacings](../ball-bands.md#what-keeps-the-poles-even).

**Proved**, for whole $a$, $b$ not both zero, and likewise for $c,d$. Put $\theta=(a-2b)-b\alpha$, a whole number of the ring, and $\theta_k$ for its reading at rest $k$. Then for the three rests in any order

$$\beta_i-\beta_j=(\alpha_i-\alpha_j)\,\theta_k .$$

This is $\alpha_i^2-\alpha_j^2=(\alpha_i-\alpha_j)(\alpha_i+\alpha_j)$ with $\alpha_i+\alpha_j=-2-\alpha_k$, since the three reciprocals sum to $-2$. With $\eta$ the same number for the second turn, the axis of the second reading falls along $(\theta_3,\eta_3)$ and the axis of the third along $(\theta_2,\eta_2)$. Three things follow.

- $\theta$ is not zero, so its three readings multiply to a whole number $N$ that is not zero, and none of them is zero. **No axis of the readings lies along a turn, for any pair.**
- $|\theta_2|=|N|/|\theta_1\theta_3|\ge1/|\theta_1\theta_3|$. A small entry requires a large product of the other two readings.
- Equality holds exactly when $N=\pm1$, a unit. This bounds one entry, not the angle, which depends on the ratio of two entries.

A unit test checks the identity and $N\neq0$ for every turn of the search below, $N$ in whole numbers as $x^3-2x^2y-xy^2+y^3$ for $\theta=x+y\alpha$.

| Pair | $\theta$, $\eta$ | Second reading's axis | Third reading's axis |
|---|---|---:|---:|
| Seven by powers $(1,0)\,(0,1)$ | $1$, $-2-\alpha$ | $-55.3°$ | $13.9°$ |
| Fourteen by powers $(1,1)\,(3,2)$ | $-1-\alpha$, $-1-2\alpha$ | $166.1°$ | $70.4°$ |
| Seven's turns exchanged $(0,1)\,(1,0)$ | $-2-\alpha$, $1$ | $145.3°$ | $76.1°$ |
| $(0,1)\,(1,-4)$ | $-2-\alpha$, $9+4\alpha$ | $102.0°$ | $2.8°$ |

Angles are from the first turn; the second turn is at $90°$. In the last row both numbers are units: $-2-\alpha=-(1+2r)/r$ and $9+4\alpha=(1+2r)^2$. The third reading's axis falls along $(.2470,\ .0121)$, 2.8° from longitude, and the second along $(-1.4450,\ 6.7802)$, 12.0° from height. The small entry is $9+4\alpha_2$: nine quarters is a convergent of $-\alpha_2=[2;4,20,\dots]$, and the next is $182/81$.

**The next smaller entry is not the next smaller angle.** Write $x=-\alpha_2$. The vectors $(9,4)$ and $(182,81)$ have determinant one, so every integer pair $(p,q)$ is a whole combination of them. Their errors $9-4x$ and $182-81x$ have opposite signs, the latter smaller in magnitude. For $0<q<81$, either the second coefficient vanishes or the two coefficients have opposite signs. In both cases $|p-qx|\ge 9-4x$. Thus the next improvement in this absolute entry needs denominator 81.

Yet $(1,-3)\,(1,-4)$ already gives a smaller angle to longitude at index one. It adds the height row to the leader's longitude row. At the third axis this takes $(u,v)=(.2470,\ .0121)$ to $(u+v,v)$ to the places shown, so the slope falls from $v/u$ to $v/(u+v)$ without changing the small entry. The other axis moves farther from height.

## The search

Every pair with whole coefficients from $-6$ to $6$ and index not zero, one of each four that differ by reversing a turn: **6,812 pairs, 186 of them the whole ring.**

**Modelled, not dealt.** At each doubling from 1,000 to 16,384,000 dots, stretch the flat lattice of the two stored steps by the chart's three factors on a $160\times160$ grid of height and order. The [stretch reading](../trading-places.md#where-the-crowding-comes-from) is the share of cells whose shortest step falls below 0.75 spacings. Rank pairs by their worst and mean readings over the fifteen counts.

| By worst | By mean | Pair | Index | Worst | Mean |
|---:|---:|---|---:|---:|---:|
| 1 | 1 | $(0,1)\,(1,-4)$ | 1 | 1.0% | .6% |
| 2 | 2 | $(1,-4)\,(0,1)$ | 1 | 3.3% | 2.1% |
| 3 | 3 | $(3,2)\,(1,1)$, fourteen's turns exchanged | 1 | 5.6% | 3.7% |
| 4 | 5 | $(0,1)\,(1,0)$, seven's turns exchanged | 1 | 9.0% | 5.9% |
| 5 | | $(0,1)\,(1,-3)$ | 1 | 11.8% | 8.6% |
| 6 | 7 | $(3,2)\,(4,3)$ | 1 | 12.7% | 7.5% |
| 12 | 4 | $(2,3)\,(4,4)$ | 4 | 18.6% | 5.2% |
| | 6 | $(3,3)\,(1,-3)$ | 12 | 20.2% | 6.0% |
| 42 | 37 | Fourteen by powers | 1 | 34.5% | 13.4% |
| 188 | 797 | Seven by powers | 1 | 58.7% | 36.5% |
| | | Crystal | | .0% | .0% |

A blank rank is beyond the twelfth. The first nine by worst reading are all the whole ring. One pair leads both rankings. Its fifteen readings run from .3 to 1.0 per cent, where seven's run from 8.6 to 58.7 and fourteen's from 5.0 to 34.5, so it does not trade places with the count. No pair's worst reading is under one per cent: the leader's is 1.01, at 256,000. Two pairs stay under five per cent and four under ten. The crystal's reading is .02 per cent at 1,000, .01 at 2,000 and nothing from 4,000 on.

**Exchanging the two turns, with no new number, divides the worst reading by six** for seven and for fourteen. By powers the first power turns longitude and the square turns height. By this reading the better order is the other one. [Dealt for seven, fourteen and plastic at three counts](order.md), it has fewer crowded dots in all nine deals and the larger hole in seven of them, so the dealer by powers keeps its order.

## Dealt in the ball

**Measured** at 100,000 and 1,048,576 dots and at the leader's worst doubling, 256,000. `cover::combinations` computes each step from the law in integers, rounding $2^{64}$ times the turn to the nearest odd integer. Distances are in spacings. A dot crowds if its nearest neighbour is closer than 0.75. The caps ($|\mu|>.9$, absolute height over radius) lie within about 25.8° of the axis and occupy a tenth of the ball.

| Count | Deal | Stretch reading | Crowded | Of them in the caps | Closest pair | Largest hole |
|---:|---|---:|---:|---:|---:|---:|
| 100,000 | Crystal | 0 | 33 (.033%) | 25 | .4043 | 1.2244 |
| | Seven by powers | 58.95% | 60,576 (60.576%) | 1,473 | .4855 | 1.2293 |
| | Fourteen by powers | 5.73% | 6,426 (6.426%) | 1,741 | .4687 | 1.2427 |
| | Seven's turns exchanged | 8.76% | 8,933 (8.933%) | 8,102 | .4534 | 1.3783 |
| | $(0,1)\,(1,-4)$ | .62% | 740 (.740%) | 739 | .4898 | 1.4608 |
| 256,000 | Crystal | 0 | 51 (.020%) | 43 | .3877 | 1.1748 |
| | Seven by powers | 35.77% | 95,166 (37.174%) | 6,065 | .4855 | 1.2596 |
| | Fourteen by powers | 5.02% | 13,447 (5.253%) | 8,762 | .4687 | 1.2427 |
| | Seven's turns exchanged | 6.65% | 17,596 (6.873%) | 16,765 | .3440 | 1.5544 |
| | $(0,1)\,(1,-4)$ | 1.01% | 2,354 (.920%) | 2,353 | .4898 | 1.2956 |
| 1,048,576 | Crystal | 0 | 121 (.012%) | 102 | .3705 | 1.1446 |
| | Seven by powers | 11.17% | 125,444 (11.963%) | 27,961 | .3704 | 1.4777 |
| | Fourteen by powers | 34.66% | 373,442 (35.614%) | 27,510 | .3506 | 1.4421 |
| | Seven's turns exchanged | 2.82% | 28,091 (2.679%) | 27,260 | .2031 | 1.8706 |
| | $(0,1)\,(1,-4)$ | .34% | 4,439 (.423%) | 4,438 | .4898 | 1.2419 |

The pair $(1,1)\,(3,2)$ dealt gives fourteen's row at the three counts here, to the places shown.

- **Under one per cent:** the leader at all three counts. Of the search pairs, only the powers, seven's exchange and fourteen's equivalent pair were also dealt here. The runner-up's 3.3 per cent is a model reading.
- **Against the powers.** Even the better of seven and fourteen crowds 8.7, 5.7 and 28 times as many dots as the leader, in count order.
- **Against the crystal.** It has 22, 46 and 37 times as many crowded dots as the crystal. Its largest hole is the larger at all three counts, and at 100,000 and 256,000 larger than seven's and fourteen's too. Its closest pair, .4898 at every count, is the farthest apart of any row.
- **Where.** All but one of its crowded dots are in the caps at each count: 7.4, 9.2 and 4.2 per cent of the dots there. Outside the caps it has one crowded dot each time, where the crystal has 8, 8 and 19, seven 59,103 to 97,483 and fourteen 4,685 to 345,932.
- **The exchange** is cleaner than the powers outside the caps, at 831 dots each time. It has more crowded dots inside at 100,000 and 256,000 but fewer at 1,048,576, with the smallest closest pair and the largest hole of the table at 1,048,576.

**Inferred.** The chart stretches height $1/(\pi(1-\mu^2))$ times as much as longitude at height $\mu$ of the sphere. That ratio is at most $\pi$ the other way, at the equator, and has no bound towards the poles. So only the axis that falls along longitude must lie close, and the leader holds it to 2.8°. Its lattice is then nearly a squeeze of the readings until the ratio outgrows that tilt, which happens in a cap about each pole. By the proof above the tilt cannot be zero, so some cap remains for every pair.

## What is proved, cited, modelled and measured

- **Proved:** the shear in terms of $\theta$ and $\eta$; that no axis of the readings lies along a turn; the bound through $N$; fourteen as a pair; the index.
- **Cited:** for any two numbers $\beta$, $\gamma$ such that $1,\beta,\gamma$ form a basis of a cubic field in the reals, $P=k\cdot\lVert k\beta\rVert\cdot\lVert k\gamma\rVert$ comes as near zero as you like over positive whole $k$, with $\lVert\cdot\rVert$ the distance to the nearest whole number. [Cassels and Swinnerton-Dyer, 1955](https://doi.org/10.1098/rsta.1955.0010); [Peck, 1961](https://doi.org/10.1090/S0002-9904-1961-10565-X), gives the [rate for a basis](https://arxiv.org/abs/2609.29469). Our determinant condition gives just such a basis.
- **Proved:** for the exact turns and unrestricted positive gaps $k$, in spacings the absolute coordinates of that step have product $P$: order contributes $k/n$, and dividing each coordinate by $n^{-1/3}$ cancels the $1/n$. A volume-preserving diagonal squeeze keeps this product. By the arithmetic and geometric means of the three squared coordinates, the least possible length is $\sqrt3\,P^{1/3}$, attained when the three magnitudes agree. Its cube is $3\sqrt3\,P$. For a zero coordinate the infimum is zero. So no pair has a positive floor under every squeeze, as the readings' own lattice has. The ball's chart applies only some squeezes at one count, so this does not decide the ball.
- **Modelled:** the stretch reading. It is the chart's first derivative on a grid. It read within .2 points of the dealt share in the leader's three rows and within 1.7 in the others.
- **Measured:** the dealt rows.

## Limits

- One ring, read at its greatest rest; one chart; one threshold, 0.75. [Plastic's ring is searched the same way](../plastic-turn-pairs.md), and [no lattice with three real readings keeps a higher floor than the heptagon's](../plastic-turn-pairs.md#what-a-complex-pair-changes).
- Coefficients beyond 6 are not searched. A better angle on one axis need not give a better pair.
- The reading is taken at fifteen doublings and dots are dealt at three counts. The second pair of the table was not dealt. The third is [dealt beside fourteen's own exchange](order.md#in-the-ball).
- **Measured separately:** on a [band of cube faces](../bounded-turns.md) the pair crowds no dots in either cap at these three counts. The whole ball fares worse on all three bounded charts.

## Replay

```sh
cargo test --locked --offline --release --features experimental --lib two_turn_steps_from_one_ring -- --ignored --nocapture
cargo test --locked --offline --release --features experimental --lib bands::shape::pairs -- --nocapture
```

The first command ranks every pair and prints the first twelve of each ranking, the two powers controls and the best whole-ring pair, with their fifteen readings, index, norms and axes. It also prints counts below each threshold and the dealt rows. The second prints the crystal's readings and checks that fourteen's two steps by powers reverse its pair's and that both pairs are in the search; no searched turn lies along a reading; the shortest step gives the closest pair of the checked deal; the leader's two numbers are the named units; and the leader crowds 740 of 100,000 dots, 739 in the caps.
