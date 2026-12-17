# Supersilver and the 14-gon beside the crystal on the ball

Crystal reads $x^3+x^2-2x-1$ at its three rests. Supersilver reads $x^3-2x^2-1$ by powers of its one real rest. Compare their still balls, not the bend from the sphere.

For the Lab's opening choice, see [the 14-gon by powers](#the-14-gon-by-powers). For what happens when the laws alternate, see [three clocks in one ring](#three-clocks-in-one-ring).

This replay measures the figures in the first table:

```sh
cargo test --release --features experimental --lib supersilver_prints_beside_the_crystal -- --ignored --nocapture
```

## What is read

A spacing is the side of a cube holding one dot's volume. The body has height shares from .05 to .95; each polar cap takes a twentieth. In each band:

- **closest pair**: the least distance from one of its dots to any other dot;
- **crowded**: how many of its dots lie nearer than 0.75 spacings to another;
- **median neighbour**: the median, over its dots, of the distance to the nearest other dot;
- **largest hole**: the greatest cell radius among its dots, as the Lab reads it;
- **sheet gap**: median widest spacing of planes of the local lattice. Sample about 4,000 dots per band, using neighbours within three spacings. Omit fits whose basis volume differs from a cubic spacing by over a quarter.

A cubic lattice has a sheet gap of 1. **Cited** (Gauss's bound on the shortest step of a lattice in three dimensions, applied to the lattice of its planes): no lattice reads below $2^{-1/6} = 0.891$. A wide gap means dots gathered on sheets that are far apart and crowded within. The strength of one wave, the tree's other sheet figure in [cover readings](cover-readings.md), is 1 on every wave of a lattice; the gap is the length of the longest such wave.

## The figures

Closest pair and largest hole, whole ball / body:

| Closest pair | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---:|---:|---:|---:|
| Supersilver | 0.579 / 0.579 | 0.542 / 0.579 | 0.515 / 0.579 | 0.459 / 0.579 |
| Crystal | 0.468 / 0.468 | 0.365 / 0.365 | 0.406 / 0.551 | 0.436 / 0.551 |
| Crystal moved up one | 0.464 / 0.570 | 0.464 / 0.570 | 0.464 / 0.570 | 0.340 / 0.570 |
| Plastic | 0.532 / 0.595 | 0.532 / 0.595 | 0.532 / 0.595 | 0.532 / 0.595 |
| Supergolden | 0.510 / 0.712 | 0.434 / 0.712 | 0.188 / 0.701 | 0.151 / 0.701 |

| Largest hole | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---:|---:|---:|---:|
| Supersilver | 1.146 / 1.102 | 1.268 / 1.222 | 1.204 / 1.158 | 1.249 / 1.142 |
| Crystal | 1.118 / 1.118 | 1.149 / 1.113 | 1.113 / 1.113 | 1.273 / 1.083 |
| Crystal moved up one | 1.464 / 1.222 | 1.234 / 1.222 | 1.234 / 1.222 | 1.445 / 1.222 |
| Plastic | 1.125 / 1.125 | 1.125 / 1.125 | 1.232 / 1.125 | 1.126 / 1.125 |
| Supergolden | 1.283 / 1.116 | 1.423 / 1.093 | 2.013 / 1.139 | 2.612 / 1.096 |

Median neighbour and sheet gap, body / caps:

| Median neighbour | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---:|---:|---:|---:|
| Supersilver | 0.825 / 0.700 | 0.870 / 0.654 | 0.783 / 0.670 | 0.847 / 0.742 |
| Crystal | 0.938 / 0.934 | 0.929 / 0.934 | 0.948 / 0.938 | 0.943 / 0.940 |
| Crystal moved up one | 0.865 / 0.709 | 0.876 / 0.807 | 0.862 / 0.702 | 0.844 / 0.710 |
| Plastic | 0.823 / 0.861 | 0.808 / 0.841 | 0.805 / 0.821 | 0.807 / 0.886 |
| Supergolden | 0.818 / 0.784 | 0.885 / 0.724 | 0.819 / 0.682 | 0.902 / 0.708 |

| Sheet gap | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---:|---:|---:|---:|
| Supersilver | 1.095 / 1.179 | 1.100 / 1.471 | 1.220 / 1.367 | 1.191 / 1.441 |
| Crystal | 1.037 / 1.025 | 1.042 / 1.037 | 1.061 / 1.054 | 1.057 / 1.042 |
| Crystal moved up one | 1.137 / 1.357 | 1.169 / 1.194 | 1.103 / 1.252 | 1.131 / 1.437 |
| Plastic | 1.151 / 1.032 | 1.212 / 1.080 | 1.189 / 1.131 | 1.164 / 1.122 |
| Supergolden | 1.180 / 1.127 | 1.070 / 1.146 | 1.210 / 1.246 | 1.090 / 1.336 |

Crowded dots at the four counts, whole ball: the crystal has 8, 16, 29 and 51, of which 7, 14, 25 and 43 are in the caps. Supersilver has 1,084, 3,089, 27,456 and 41,713, of which 772, 1,700, 22,365 and 27,568 are in the body.

## The three readings by eye

**It competes on extremes, not dot for dot.** Supersilver wins the closest pair at all four counts but loses the largest hole except at 262,144. Few dots set crystal's extremes; compare the crowded counts and median neighbours above.

**It sheets harder:** supersilver's gaps are wider in every band and count.

**Better away from the poles?** Only on the worst pair, always dots 0 and 1 at the centre ([closest pairs](closest-pairs.md)). Even in the body crystal wins on crowding and median neighbour at all counts, and on hole size at three.

## Is supersilver the crystal shifted?

**Proved.** Putting $x - 1$ for $x$ in the crystal's law gives $(x-1)^3 + (x-1)^2 - 2(x-1) - 1 = x^3 - 2x^2 - x + 1$. So the crystal's rests moved up by one are the rests of a law that differs from supersilver's $x^3 - 2x^2 - 1$ only in its linear term and the sign of its last. The moved law's top rest is $1 + 2\cos(2\pi/7) = 2.2470$, and supersilver's is 2.2056.

**Measured.** Read by powers, the moved law turns 0.4450 and 0.1981 of a turn a dot, and supersilver 0.4534 and 0.2056. Dot by dot the two covers stay within half a spacing for dots 0 to 4 and are more than two spacings apart at dot 5. Five steps of 0.2056 pass a whole turn of the height share and five of 0.1981 do not, which puts the two dots at opposite poles. The likeness is of the laws and of the first five dots, not of the covers.

**Measured.** By powers the moved crystal resembles supersilver, down to the worst pair in the caps. What sets crystal apart is how it is read. Supersilver lacks three real rests; [other laws have them](cubic-box.md#the-best-three-at-rests).

## Why the sheets move together

**Proved** on the [closest pairs page](closest-pairs.md): dealing by index as radius takes a prefix of one endless pattern scaled by $n^{-1/3}$. In spacings nothing moves. Sheets drift inward together and new ones enter only at the rim. Crystal deals afresh from a widening window.

Supersilver and the crystal at 262,144 dots, body, by radius in spacings. The step is the commonest difference of index between a dot and its nearest neighbour, with its share of the ring's dots:

| Radius | Supersilver's median neighbour | Sheet gap | Step | Crystal's median neighbour | Sheet gap |
|---|---:|---:|---:|---:|---:|
| 4.0–4.8 | 0.867 | 1.057 | 97 (0.83) | 0.929 | 0.996 |
| 4.8–5.7 | 0.922 | 1.023 | 97 (0.62) | 0.952 | 1.077 |
| 5.7–6.7 | 0.924 | 1.020 | 472 (0.54) | 0.923 | 1.033 |
| 6.7–8.0 | 0.820 | 1.091 | 472 (0.80) | 0.918 | 1.059 |
| 8.0–9.5 | 0.764 | 1.132 | 472 (0.89) | 0.941 | 1.073 |
| 9.5–11.3 | 0.781 | 1.176 | 472 (0.82) | 0.914 | 1.035 |
| 11.3–13.5 | 0.844 | 1.036 | 472 (0.70) | 0.949 | 1.036 |
| 13.5–16.0 | 0.883 | 1.125 | 2,296 (0.57) | 0.942 | 1.052 |
| 16.0–19.0 | 0.779 | 1.232 | 2,296 (0.88) | 0.959 | 1.075 |
| 19.0–22.6 | 0.733 | 1.299 | 2,296 (0.90) | 0.941 | 1.038 |
| 22.6–26.9 | 0.773 | 1.207 | 2,296 (0.79) | 0.969 | 1.094 |
| 26.9–32.0 | 0.850 | 1.110 | 2,296 (0.69) | 0.922 | 1.036 |
| 32.0–38.1 | 0.874 | 1.228 | 11,169 (0.75) | 0.937 | 1.061 |
| 38.1–45.3 | 0.813 | 1.289 | 11,169 (0.94) | 0.972 | 1.062 |

Every step is a term of supersilver's sequence 1, 2, 4, 9, 20, 44, 97, 214, 472, 1,041, 2,296, 5,064, 11,169: twice the last plus the one three back. As each takes over, the swing in spacing and sheet gap repeats. Crystal's figures vary less.

**Proved** of a bound, not of the bands: the radii where each step's greatest miss equals its gap in radius stand at a fixed ratio. Let $N_k$ be that sequence and $r$ the real rest. The law's last term makes the product of its three rests 1, so its complex pair has size $r^{-1/2}$. Then $N_k/r - N_{k-1}$ and $N_k/r^2 - N_{k-2}$ are each a fixed combination of the $k$-th powers of the pair, so at most a fixed multiple of $r^{-k/2}$. These are how far the two turns of dot $N_k$ miss whole turns. At radius $\rho$ spacings in the body that miss is a length of at most a fixed multiple of $\rho\,r^{-k/2}$. Dots $N_k$ apart in index are $N_k/(4\pi\rho^2)$ spacings apart in radius, to first order, and $N_k$ grows by $r$ a term. That bound and that gap cross where $\rho^3$ is proportional to $r^{3k/2}$. So the crossing radius is $\sqrt r = 1.485$ times the last for each term, and $r = 2.206$ times for every second term.

**Measured.** The ruling steps 97, 472, 2,296 and 11,169 are every second term. Their bands begin about 2.4 times apart, against 2.206, on a table whose rows are 1.19 apart and can place an edge no closer. So within these counts the sheets at the rim change kind each time the count grows about $r^3 = 10.7$ times, and between changes they only drift inward: a peeling at a fixed ratio.

## Which way the neighbours lie

**Measured.** The crystal prefers a direction in a frame that turns with the dot, but the direction moves. At three, six and twelve neighbours its unevenness exceeds all four random controls at every matched count and band. Which law is more uneven depends on how many neighbours we take.

```sh
cargo test --release --features experimental --lib neighbour_directions_by_height -- --ignored --nocapture
```

Take each dot's nearest three, six and twelve neighbours anywhere in the ball, breaking ties by index. Read each unit link in the dot's own frame: outward along the radius, east (the positive $y$ axis crossed with outward, then normalised) and north (outward crossed with east). Skip centres on the axis, where east is undefined: one per powers deal, none in the two deals at rests. Point each link from the earlier dot to the later one, hence outwards in rank. If both dots select the link it counts at both, each in its own frame.

- **Unevenness** measures the spread over axes. For the local unit vectors $v$ average $vv^T$ over the band to get $M$. Read $\sqrt{(3/2)\sum_{ij}(M_{ij}-I_{ij}/3)^2}$: zero for equal second moments in every direction, one for a single line. Zero need not mean uniform directions: three equally used perpendicular lines also give zero.
- **Radial share** is the first diagonal entry of $M$. A third means no excess along the radius. It need not mean an even spread.
- **Hand** is the mean east component, positive when later dots lie more to the east. It depends on the order and the chosen pole. It is not a test of whether the unordered dots can be rotated onto their mirror image.

The [reversed order](one-ring.md#which-cover-a-law-deals) reads the heptagon's rests least first, the cover of the fourteen-gon at its rests. **Powers** uses the same fourteen-sided law `-1 -2 1` by index instead.

| Neighbours | Powers more uneven than crystal (four counts × three bands) | Whole-ball hand across the four counts |
|---:|---|---|
| 3 | 11 of 12; not the whole ball at 262,144 | Reversed order stays west (−.020, −.062, −.081, −.118); the other three change sign |
| 6 | 12 of 12 | All four change sign |
| 12 | 8 of 12; not the whole ball or body at 65,536 or 262,144 | All four change sign |

The **axis** is the unit line maximising the average squared projection, the leading eigenvector of $M$ with its outward component positive. Even at fixed count it can turn with the neighbourhood. At 262,144 dots the crystal's whole-ball line (outward, east, north) goes from $(.59,-.63,.51)$ through $(.67,-.54,.51)$ to $(.02,-.56,-.82)$ as the number doubles. Its hand goes from −.218 through −.063 to −.002. Neither the strength nor the sign of a mean east component identifies this line.

The tables below keep **six** as the middle scale, so halving and doubling the neighbourhood test the same comparison. Six is not a geometric boundary. Entries are unevenness / radial share / hand.

| Dots | Crystal | Reversed order | Powers | Plastic |
|---:|---:|---:|---:|---:|
| 4,096 | .039 / .333 / +.031 | .096 / .323 / +.008 | .143 / .338 / +.108 | .157 / .306 / −.059 |
| 16,384 | .074 / .323 / +.080 | .042 / .328 / −.053 | .197 / .310 / +.202 | .192 / .359 / +.085 |
| 65,536 | .088 / .331 / +.029 | .074 / .342 / −.019 | .228 / .339 / −.024 | .171 / .302 / +.256 |
| 262,144 | .066 / .342 / −.063 | .072 / .327 / −.071 | .160 / .324 / −.157 | .175 / .299 / −.056 |

The body and the two caps together, read separately. At 65,536 the crystal leans east in the body but west in the caps. At 262,144 the fourteen-gon by powers leans west in the body but east in the caps. A single number for the ball can hide those differences.

| Dots | Crystal body | Crystal caps | Powers body | Powers caps |
|---:|---:|---:|---:|---:|
| 4,096 | .046 / .333 / +.030 | .043 / .327 / +.039 | .168 / .340 / +.130 | .197 / .328 / −.095 |
| 16,384 | .084 / .322 / +.089 | .061 / .334 / +.002 | .227 / .309 / +.229 | .216 / .319 / −.038 |
| 65,536 | .097 / .332 / +.039 | .082 / .326 / −.063 | .259 / .342 / −.020 | .104 / .313 / −.066 |
| 262,144 | .073 / .343 / −.070 | .042 / .331 / −.002 | .188 / .322 / −.185 | .271 / .339 / +.095 |

**Controls.** Reflecting the crystal across $z=0$ negated the hand exactly and left unevenness and radial share unchanged in every band and count at all three scales. Four fixed random streams of uniform ball shares, ordered by radius, give a noise scale including the boundary. At six neighbours, across all bands and streams the largest unevenness and largest absolute hand, rounded up, were .029 and .026 at 4,096, .021 and .018 at 16,384, .013 and .004 at 65,536, .008 and .003 at 262,144. Radial shares ranged from .320 to .335. These are observed ranges, not confidence limits. The crystal's hand in the caps at 16,384 and 262,144 falls within this range.

### A sixth turn per doubling

**Measured.** Twisting the ball can weaken a preferred direction, but **every twist tested crowds more centres**. At 100,000 dots, turning fourteen by powers backwards a sixth per doubling cuts six-neighbour unevenness from .253 to .108 and narrows the sheet gap from 1.248 to 1.104. But the crowded count triples, the closest pair gets closer, the largest hole grows and the twelve-neighbour reading gets more uneven.

Keep each dot's latitude and radius $r$. Add $k\log_2 r$ turns to its longitude share, leaving the centre fixed. The sign below gives $k$ in sixths. Pair, crowded, hole, sheet gap and unevenness are for the whole ball. Hand is mean east in the two caps together. Triples take three, six and twelve neighbours, in that order.

| Dots | Deal | Sixths | Pair | Crowded | Hole | Sheet gap | Unevenness | Cap hand |
|---:|---|---:|---:|---:|---:|---:|---|---|
| 4,096 | Crystal | 0 | .468 | 8 | 1.118 | 1.037 | .100 / .039 / .031 | +.128 / +.039 / +.002 |
| | | −1 | .496 | 796 | 1.075 | 1.237 | .283 / .103 / .047 | +.277 / +.075 / −.003 |
| | | +1 | .440 | 2,855 | 1.143 | 1.287 | .318 / .251 / .060 | −.252 / −.064 / +.035 |
| | Fourteen | 0 | .469 | 271 | 1.338 | 1.109 | .258 / .143 / .038 | −.221 / −.095 / +.043 |
| | | −1 | .446 | 1,803 | 1.349 | 1.093 | .232 / .139 / .120 | −.089 / −.009 / +.021 |
| | | +1 | .444 | 2,076 | 1.329 | 1.256 | .310 / .246 / .061 | −.362 / −.076 / +.001 |
| 100,000 | Crystal | 0 | .404 | 33 | 1.224 | 1.054 | .167 / .073 / .028 | −.117 / −.065 / +.025 |
| | | −1 | .414 | 55,166 | 1.212 | 1.230 | .316 / .197 / .022 | +.271 / +.117 / −.027 |
| | | +1 | .393 | 22,154 | 1.230 | 1.342 | .338 / .185 / .083 | −.294 / −.089 / +.019 |
| | Fourteen | 0 | .469 | 6,426 | 1.243 | 1.248 | .330 / .253 / .015 | −.009 / −.075 / −.055 |
| | | −1 | .446 | 19,519 | 1.255 | 1.104 | .266 / .108 / .065 | +.014 / −.080 / −.033 |
| | | +1 | .444 | 63,651 | 1.249 | 1.344 | .289 / .262 / .214 | −.137 / −.138 / −.035 |

At 100,000 the negative twist reverses crystal's cap hand at all three scales, yet widens its sheet gap. It reverses fourteen's only at three neighbours, from near zero to near zero. A change of mean hand does not show that one arc splits in two. Nor does a better closest pair rule out crowding: the negative twist improves both the pair and the hole of crystal at both counts.

```sh
cargo test --release --features experimental --lib a_sixth_turn_per_doubling -- --ignored --nocapture
```

**Proved in real coordinates.** Every shell turns rigidly, so its area and the volume between any two radii stay fixed. Between shells the map shears: at latitude $\phi$ a radial step $dr$ picks up a signed tangential component $2\pi k\cos\phi\,dr/\ln 2$ along increasing longitude. This vanishes at the poles and is largest in magnitude at the equator. The inverse is the opposite twist.

For a [deal by index with order as volume](closest-pairs.md#a-cover-dealt-by-index-keeps-every-pairs-distance), growing from $N$ to $M$ dots scales every old radius by $c=(N/M)^{1/3}$. Since $\log_2(cr)=\log_2 c+\log_2 r$, the twisted old dots shrink together and turn together by $k\log_2 c$. Their distances in spacings do not change. The new dots can still be closer. Crystal at rests changes its window and need not keep the same dots.

This adds no independent turn to the clock. It is not a [loxodromic Möbius map](salem/exchange.md#two-spirals-with-separate-centres): iterating it keeps every radius, with no attraction to a pole. A different question is whether [multiplication by a unit](morphic-numbers.md#do-complex-numbers-add-new-morphic-scales) itself turns and stretches a complex pair.

## What keeps the poles even

**Measured.** Change the reading, not the law. At 1,048,576 dots the 14-gon has **27,510** crowded cap dots by powers and **79** at its rests. The heptagon has **27,961** by powers and **102** at its rests (crystal). The loss follows the reading on this chart. These are distances between centres before the camera or dot size enters. They say nothing about the surface of the sphere.

The nearest family can change under either reading. [Follow the two shortest steps from equator to pole](arcs.md) to see where one takes the other's place and whether either step halves.

**The trade.**

- **At its rests:** two integer coordinates use all three real roots. **Proved** for the underlying readings: separation survives independent stretches that keep volume. The window widens with count, so the same index need not keep its direction. **Measured:** both laws keep the crowded fraction small on the ball. Keep crystal for the opening still ball: at the larger count the 14-gon at its rests wins on total crowded dots (103 against 121), but crystal has the smaller largest hole (1.145 against 1.308) and higher median neighbour (.952 against .938). At 100,000 the 14-gon at its rests has the smaller hole, 1.100 against 1.224.
- **By powers:** one index turns by the reciprocal of the greatest root and its square. **Proved:** on the [growing ball](closest-pairs.md) earlier dots keep their directions and shrink together. **Cited** (Cassels and Swinnerton-Dyer, as used in [three shares in a curved chart](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers)): two turns from one cubic field have no positive separation floor under *all* volume-preserving squeezes. **Measured:** this costs spacing here, not necessarily on every chart. In the Lab compare `-1 -2 1` on the two cubic lines to hold the law fixed. For which squeezes this chart applies and why seven and fourteen exchange places between counts, see [trading places](trading-places.md#where-the-crowding-comes-from).

**Measured.** The replay prints both body and caps at each count. Below are the caps alone, with the ideal reading floor beside the *actual* minimum. The controls are $x^3-3x+1$ and $x^3+x^2-3x-1$, read greatest root first.

```sh
cargo test --release --features experimental --lib fourteen_beside_crystal -- --ignored --nocapture
```

| Ball dots | Law and reading | Floor | Cap dots | Pair | Crowded | Median | Hole | Sheet gap |
|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 100,000 | 7 at rests | .905 | 9,999 | .404 | 25 | .940 | 1.224 | 1.053 |
| | 14 at rests | .905 | 10,000 | .341 | 34 | .935 | 1.100 | 1.047 |
| | 7 by powers | — | 10,002 | .486 | 1,473 | .882 | 1.229 | 1.109 |
| | 14 by powers | — | 10,000 | .469 | 1,741 | .848 | 1.243 | 1.105 |
| | `0 -3 1` at rests | .833 | 10,000 | .547 | 31 | .891 | 1.136 | 1.073 |
| | `1 -3 -1` at rests | .753 | 10,000 | .548 | 115 | .835 | 1.127 | 1.163 |
| 1,048,576 | 7 at rests | .905 | 104,863 | .370 | 102 | .938 | 1.145 | 1.050 |
| | 14 at rests | .905 | 104,851 | .352 | 79 | .940 | 1.308 | 1.051 |
| | 7 by powers | — | 104,860 | .370 | 27,961 | .849 | 1.478 | 1.106 |
| | 14 by powers | — | 104,859 | .351 | 27,510 | .842 | 1.442 | 1.190 |
| | `0 -3 1` at rests | .833 | 104,857 | .500 | 99 | .879 | 1.113 | 1.083 |
| | `1 -3 -1` at rests | .753 | 104,860 | .453 | 280 | .891 | 1.123 | 1.083 |

**Proved, with a limit.** In [three shares in a curved chart](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers), the three readings of a nonzero difference multiply to a nonzero integer. The arithmetic–geometric mean bound gives $\sqrt3/D^{1/6}$ ideal spacings under every squeeze of product one, for polynomial discriminant $D$. The order of discriminant 49 has the highest floor here. But the chart subtracts a wrapped turn of at most half a unit from the other two differences and replaces climb by rank. The linear estimate is only local on the ball; longitude shrinks to zero at the poles. The floor is **not** a lower bound on the pair column. Conversely, the absence of an all-squeezes floor for one index does not predict how many pairs this chart crowds.

**Is it seven beside eight?** Two controls distinguish the claims.

- **Proved:** `0 -3 1` is outside the seven-sided field. Substituting $x-1$ gives $x^3-3x^2+3$, Eisenstein at 3, so 3 ramifies, whereas 3 does not divide 49. Its roots come from ninth roots of unity ($2\cos(2\pi/9)$ is one); nine too is next to eight. The other control, `1 -3 -1`, has nonsquare discriminant 148, so it is not in either cyclic cubic field. Neither control has a rational root.
- **Proved:** modulo two, both seven-sided partners and `0 -3 1` are irreducible cubics. Their nonzero words form a group of order $2^3-1=7$ and the root is not one. This seven cannot be separated from the degree **among irreducible binary cubics**. But `1 -3 -1` reduces to $(x+1)^3$; $x$ has order four there, not seven.

**Measured:** the discriminant-81 control is about as even as crystal by cap crowding (31 versus 25, then 99 versus 102), not by median distance. Even without the binary seven, discriminant 148 puts at most 1.15% of its cap dots below .75, against at least 14% for either powers deal here. It does not match crystal's low counts. This is evidence for the reading, not accidental compensation. Neither the seven-sided field nor a seven-step binary return is necessary for low crowding; neither suffices by powers.

**Measured, not just the poles.** Divide $|\sin(\text{latitude})|$ and radius cubed separately into tenths. Each band has the same volume. For 14 by powers, at 100,000 dots the equatorial tenth has 10.4% crowded, the three bands just before the caps have zero and the caps 17.4%. At 1,048,576 those figures are 65.1%, zero and 26.2%. There is a jump at the caps, **not** a steady rise. Nor is the share flat in radius: it ranges from zero to 36.4% at the smaller count and 3.8% to 58.7% at the larger. At rests it is small but not flat either: the caps and innermost shell lead their respective cuts at both counts (.340% and .120%, then .075% and .046%).

**Measured without poles.** In the Lab's cube, fourteen by powers has the best minimum **and** median at both counts. All six rows tie at zero crowded. The entries are closest pair / median neighbour, in cube spacings $2/n^{1/3}$ before projection. The cube reads the third share as depth, not enclosed volume: this changes more than the poles. It tests spacing, not alignment with the camera or largest hole.

| Dots | Crystal | 14 at rests | 14 by powers |
|---:|---:|---:|---:|
| 100,000 | .954753 / .955410 | .955456 / .955456 | .973756 / .973756 |
| 1,048,576 | .913224 / .913284 | .913263 / .913311 | .960561 / .960561 |

Replay:

```sh
cargo test --release --features experimental --lib fourteen_in_the_cube -- --ignored --nocapture
```

### Does rank put the sheets there?

**From the code.** [By powers](../../../src/cover.rs), the number supplies the two turns. The index supplies the last share. [At rests](../../../src/clocks.rs), the number already supplies all three readings. Each address gives a turn, a reach across the strip and a climb, the latter two taken relative to the first reading. The walk visits addresses **in increasing climb**. What it replaces is the distance climbed, not the order. At zero-based rank $i$ of $N$ it gives the ball enclosed volume $(i+1/2)/N$.

Keep the very same addresses and rays. Instead give each dot its climb divided by the last climb. The [replay](../../../src/experimental/fill/tests/bands/climb.rs) reads the integer climb grid before each step, checks strict increase from zero and cancels the common scale. The first dot now sits at the centre and the last on the shell. To separate this change from the unequal steps between climbs, **ends** uses even ranks $i/(N-1)$ with those same endpoints.

```sh
cargo test --release --features experimental --lib climb_beside_rank -- --ignored --nocapture
```

**Measured**, whole ball. Change is the largest absolute change in volume share from the present rank. Gap is the median widest sheet gap; fits counts the successful samples. Distances are in spacings.

| Dots | Law | Volume | Change | Pair | Hole | Crowded | Gap | Fits |
|---:|---:|---|---:|---:|---:|---:|---:|---:|
| 100,000 | 7 | rank | 0 | .404315 | 1.224413 | 33 | 1.053907 | 3981/4000 |
| | | climb | .0000317133 | .412279 | 1.115986 | 36 | 1.053875 | 3981/4000 |
| | | ends | .000005 | .412290 | 1.116082 | 34 | 1.053910 | 3981/4000 |
| | 14 | rank | 0 | .340906 | 1.100280 | 35 | 1.042544 | 3984/4000 |
| | | climb | .0000395112 | .338279 | 1.112489 | 40 | 1.042530 | 3984/4000 |
| | | ends | .000005 | .339652 | 1.121243 | 38 | 1.042547 | 3984/4000 |
| 1,048,576 | 7 | rank | 0 | .370451 | 1.144641 | 121 | 1.058732 | 3999/4003 |
| | | climb | .0000097346 | .370441 | 1.144659 | 123 | 1.058727 | 3999/4003 |
| | | ends | .0000004768 | .370451 | 1.144641 | 122 | 1.058733 | 3999/4003 |
| | 14 | rank | 0 | .352278 | 1.308398 | 103 | 1.050098 | 3996/4003 |
| | | climb | .0000060032 | .352276 | 1.308085 | 97 | 1.050108 | 3996/4003 |
| | | ends | .0000004768 | .352278 | 1.304857 | 103 | 1.050098 | 3996/4003 |

**Rank changes the ends measurably, but does not explain the sheets here.** Restoring climb changes the median gap by less than .000032 in all four comparisons. That does not mean every plane stays put. The largest change in hole, seven at 100,000, is almost reproduced just by changing to even ranks with endpoints. Fourteen's hole gets worse at that count. There is no general win for climb.

**Why a tiny share change can matter.** For radii $r,R$ the volume change is $|R-r|(R^2+Rr+r^2)$. If both radii are at least half, even the largest changes above move a dot by less than .0016 spacings. But the first rank moves by $(1/(2N))^{1/3}$ to the centre, or $(3/(8π))^{1/3}$ spacings, about .492 **at every count**.

### Window and order at the edge

**From the code.** Both laws already take two half steps. For these counts, [the two walks](../../../src/clocks.rs) start the window at −½: `prepare` uses an inset of half a unit for crystal, and `Rests::prepare` does the same for fourteen. This is half a unit of reach, not half the width of the window. Moving its start to zero keeps the origin and the steps available from each position across the window, but changes which whole numbers enter. It is not a rotation.

Both iterators give rank $i$ the [middle of its slot](../../../src/turn.rs), $(i+1/2)/n$. In the ball this share is radius cubed. The lower edge $i/n$ puts the first dot at the centre, not the last dot on the shell. Within each window the two orders use the same directions in the same sequence.

**Measured.** Pair and hole are the closest pair and largest hole in the whole ball, in spacings. The last column counts cap dots whose nearest neighbour anywhere is closer than .75 spacings, out of all dots in the caps. The present choice is −½ and middle.

| Dots | Law | Window start | Order | Pair | Hole | Crowded / cap dots |
|---:|---:|---:|---|---:|---:|---:|
| 100,000 | 7 | −½ | middle | 0.404315 | 1.224413 | 25 / 9,999 |
| 100,000 | 7 | −½ | lower | 0.412289 | 1.116131 | 25 / 9,999 |
| 100,000 | 14 | −½ | middle | 0.340906 | 1.100280 | 34 / 10,000 |
| 100,000 | 14 | −½ | lower | 0.339651 | 1.121239 | 35 / 10,000 |
| 100,000 | 7 | 0 | middle | 0.403945 | 1.225469 | 25 / 10,000 |
| 100,000 | 7 | 0 | lower | 0.444283 | 1.132207 | 25 / 10,000 |
| 100,000 | 14 | 0 | middle | 0.342817 | 1.186090 | 27 / 10,000 |
| 100,000 | 14 | 0 | lower | 0.341363 | 1.186107 | 28 / 10,000 |
| 1,048,576 | 7 | −½ | middle | 0.370451 | 1.144641 | 102 / 104,863 |
| 1,048,576 | 7 | −½ | lower | 0.370451 | 1.144641 | 103 / 104,863 |
| 1,048,576 | 14 | −½ | middle | 0.352278 | 1.308398 | 79 / 104,851 |
| 1,048,576 | 14 | −½ | lower | 0.352278 | 1.304857 | 79 / 104,851 |
| 1,048,576 | 7 | 0 | middle | 0.364646 | 1.293023 | 73 / 104,854 |
| 1,048,576 | 7 | 0 | lower | 0.364646 | 1.293026 | 74 / 104,854 |
| 1,048,576 | 14 | 0 | middle | 0.366029 | 1.307282 | 72 / 104,851 |
| 1,048,576 | 14 | 0 | lower | 0.366029 | 1.303733 | 72 / 104,851 |

**Measured verdict.** Keep the present placement. No alternative beats it on all three measures at both counts for either law. At 100,000 the lower order edge alone cuts crystal's hole from 1.224 to 1.116 and leaves the crowded count in the caps at 25, but makes all three figures worse for fourteen. At 1,048,576 moving the window to zero with middle order improves all three for fourteen; at 100,000 it enlarges the hole from 1.100 to 1.186. These are distances between centres, not a comparison of painted dots.

```sh
cargo test --release --features experimental --lib window_and_order_at_the_edge -- --ignored --nocapture
```

### The surface of the sphere

**Measured.** At 100,000 dots **fourteen** crowds fewer cap centres at either reading. At 1,048,576 **seven** does. This reverses the solid ball's cap counts at both readings and both sizes. A better count need not mean a better closest pair: at the larger size, seven by powers crowds fewer cap centres than fourteen by powers but has a closer pair and a lower median there.

The [Lab replay](../../../viz/src/scene/lab/poles.rs) takes the drawn centres before camera projection, with equal dot sizes, no transport and no warp. Sphere alone and the composed Ball → Sphere endpoint give identical centres in all eight runs. Both take longitude and equal-area height, dropping the third share, order, which gives enclosed volume in the ball. Seven at rests is crystal; fourteen at rests uses the cubic `-1 -2 1`. By powers use the cubic `1 -2 -1` for seven and the named 14-gon for fourteen.

Each entry gives **minimum / crowded centres / median** of nearest chords in surface spacings $R\sqrt{4\pi/n}$, where $R$ is the sphere radius. Each centre looks anywhere on the sphere. Caps have absolute height above .9 radii from the equator, the belt is the rest. Crowded means below .75; take the upper median. A grid of boxes three spacings wide finds every minimum within the same or an adjoining box, checked by requiring every nearest distance to be less than that width.

| Dots | Law and reading | Whole sphere | Caps | Belt |
|---:|---|---:|---:|---:|
| 100,000 | 7 at rests | .285 / 46,584 / .769 | .285 / 4,614 / .754 | .598 / 41,970 / .780 |
| | 14 at rests | .315 / 60,062 / .674 | .315 / 3,225 / .802 | .585 / 56,837 / .674 |
| | 7 by powers | .134 / 89,181 / .491 | .134 / 3,409 / .841 | .453 / 85,772 / .481 |
| | 14 by powers | .139 / 69,847 / .628 | .139 / 339 / .858 | .502 / 69,508 / .617 |
| 1,048,576 | 7 at rests | .429 / 739,445 / .738 | .429 / 31,649 / .787 | .702 / 707,796 / .737 |
| | 14 at rests | .428 / 506,488 / .764 | .428 / 33,298 / .785 | .584 / 473,190 / .749 |
| | 7 by powers | .344 / 422,893 / .844 | .434 / 88,800 / .633 | .344 / 334,093 / .850 |
| | 14 by powers | .450 / 741,960 / .688 | .450 / 100,644 / .640 | .647 / 641,316 / .698 |

Fourteen by powers leads the cube table on both distances but has the **most** crowded centres on the whole sphere at the larger count. The solid ball's strong advantage for reading at rests does not carry over: on the sphere seven by powers then crowds the fewest centres overall. These are spacing measurements, not a test of which lines the camera shows or which dots overlap on screen.

**The Lab's crowded color marks these centres.** On a resting sphere at 100,000 dots its summary counts 46,584, 60,062, 89,181 and 69,847 crowded dots for the four rows, the whole-sphere counts above, and its closest pair reads each row's minimum to the three places shown. The Lab finds them with `experimental::fill::crowded` over the drawn centres, not with the grid of boxes, so two methods give the same counts. Open `#source=crystal&chart=sphere&to=none&paint=crowded&dots=100000` in the [Lab](../../../viz/docs/lab.md), or replay all four:

```sh
cargo test --release -p morph-viz --lib the_crowded_coloring_counts -- --ignored --nocapture
```

**Measured: none of the eight is an even cover of the surface.** Every row crowds between 40% and 89% of all its centres. The chart replay below reads golden, the Lab's one source of two shares, a turn and the order, as the yardstick: no crowded centre at either count, a closest pair of .872 at both, and a median of .951 and .965. Below is the share of all centres crowded, each chart in its own spacings, with the solid ball's from the [replay above](#what-keeps-the-poles-even).

| Dots | Law and reading | Sphere | Solid ball |
|---:|---|---:|---:|
| 100,000 | 7 at rests | 46.6% | .033% |
| | 14 at rests | 60.1% | .035% |
| | 7 by powers | 89.2% | 60.6% |
| | 14 by powers | 69.8% | 6.4% |
| | Golden | 0 | |
| 1,048,576 | 7 at rests | 70.5% | .012% |
| | 14 at rests | 48.3% | .010% |
| | 7 by powers | 40.3% | 12.0% |
| | 14 by powers | 70.8% | 35.6% |
| | Golden | 0 | |

Seven and fourteen are dealt for three shares and the sphere draws them with the third dropped; golden is dealt for two. So a viewer comparing seven with fourteen on the Lab's sphere is ranking two uneven covers. The table says which crowds fewer centres and where. It does not say which law would cover a surface better, since neither is dealt for one here. Golden's ball does not end on its sphere: where a third share is read the Lab deals golden as rays, and the replay asserts that the two differ.

```sh
cargo test --release -p morph-viz --lib seven_and_fourteen_on_the_lab_sphere -- --ignored --nocapture
```

### How many golden rays reach the disk?

**Proved for exact rests.** Take $n\ge1$ dots, with no transport or warp, at the three rests $\varphi,\psi=-1/\varphi,-1$. The [deal](../../../src/cover.rs) reads a whole polynomial of degree at most two, up to a whole constant. Write it uniquely modulo that constant as

$$-jt+c(t^2-t-1),\qquad j,c\in\mathbb Z.$$

The turn is $-j\varphi$ modulo one. Subtracting the first reading from the second gives $j\sqrt5$, and subtracting it from the last gives the climb $j\varphi^2+c$. So increasing $c$ by one advances the climb by one without changing either turn or height.

The product of the distances between the three rests is $\sqrt5$, since $(1+\varphi)(1+\psi)=1$. The height window is therefore $[-1/2,w-1/2)$ with $w=\sqrt{n\sqrt5}$. It admits exactly $j=0,\ldots,m-1$, where

$$m=\left\lceil\frac{w-1/2}{\sqrt5}\right\rceil.$$

Each such $j$ gives a different ray: its height share $(j\sqrt5+1/2)/w$ lies strictly between zero and one. Each unit interval of climb $[a,a+1)$ for whole $a\ge0$ takes exactly one $c$ per ray, in order of the fractional parts of $j\varphi^2$, distinct by irrationality. The first group fits since $w\le n\sqrt5$. If $n=dm+r$ with $0\le r<m$, the first $r$ rays in that order carry $d+1$ dots each and the rest carry $d$. On the [return to the disk](../../../viz/docs/lab.md#lab-controls) the turn and height give angle and area. Order drops out, so those are also the multiplicities of the $m$ disk centres.

**Measured.** The binary64 turn and height pairs and the drawn binary32 centres both repeat in precisely those groups at these counts. At 128 dots there are eight centres with sixteen dots each. At 129, arrival 128 joins arrival 0 at the first centre, bringing its count to 17. At 151 dots seven centres hold 19 each and one holds 18. At 152 the ninth ray enters: eight centres hold 17 each and one holds 16. The transition follows from $(8\sqrt5+1/2)^2/\sqrt5$ lying between 151 and 152. This check does not extend exact coincidences to every rounded deal.

**How much of the arrival number must the caller keep?** Fix the layout and the precision of the reported centre. The centre and a label recover the arrival exactly when the labels at each centre are distinct. A repeated pair leaves two possible arrivals; otherwise look up the unique match. If the largest group has $M$ arrivals, $b$ bits must give $2^b\ge M$ labels. Numbering arrivals from zero within each group attains the minimum $\lceil\log_2 M\rceil$.

At 128 dots, four bits suffice. At 129, the new arrival needs a seventeenth label at the first centre, so four bits fail. At 151 and 152, five bits suffice both times, **but the labels can change meaning**. Arrival $i$ has local number $\lfloor i/m\rfloor$. Arrival 8 goes from local number 1 to 0. Read its old 1 at its new centre and you get arrival 17.

**Keep the labels fixed instead.** For counts 128 through 152, give arrival $i$ the label $\lfloor i/8\rfloor$ throughout. Two arrivals at the same centre differ by at least eight, so no label repeats there. The largest label is 18. Five bits are therefore enough for this whole range and necessary already at 129. This requires the **current** centre and layout, not a saved coordinate from a different count. If rounding merges centres, count the groups again. The replay checks the binary64 pairs and drawn binary32 triples separately at all 25 counts.

```sh
cargo test --locked --offline --release -p morph-viz --lib golden_rays_on_return_to_the_disk
```

At 128 dots, [follow two arrivals back off the disk](../response.md#can-a-mark-identify-a-returning-point). A centre alone cannot tell which way the pin will move.

### A shift of the whole pattern

Would the 14-gon by powers stop crowding if its deal were lined up with the shell, or with the edge of each slot instead of the middle? **No.**

**Proved.** Fix the count $n$ and the law dealt by powers on a chart that is the same all round its axis, as the ball is. In exact shares, dots $i$ and $i+k$ differ by $k$ steps in turn and height modulo one and by $k/n$ in order. A common shift preserves these differences. In the replay the top 53 bits need not give exactly $k$ steps, but the half and quarter shifts preserve the differences on that grid too. Whether a dot is crowded is therefore one function of its height share, its order share and its index, which says which partners exist. A shift of the whole pattern changes where that function is sampled and nothing else.

In the ball, moving the order share from the middle of its slot to an edge changes the enclosed volume by half a slot. In spacing units that volume is $1/2$. If the smaller radius is at least $\rho>0$, the area through which the dot moves is at least $4\pi\rho^2$ and increases with radius. The move is therefore less than $1/(8\pi\rho^2)$ spacings: under a hundredth beyond two spacings.

**Measured on the 14-gon by powers.** The order share goes to either edge of its slot, which puts dot 0 at the centre or the last dot on the shell. The height share moves by a half or a quarter, which takes the pole off the share's seam.

| Dots | Shift | Crowded, whole ball | Crowded, caps | Closest pair | Largest hole |
|---:|---|---:|---:|---:|---:|
| 100,000 | as dealt | 6,426 | 1,741 | .469 | 1.243 |
| | order at the inner edge | 6,424 | 1,741 | .469 | 1.241 |
| | order at the outer edge | 6,423 | 1,740 | .469 | 1.245 |
| | height by a half | 6,376 | 1,735 | .462 | 1.289 |
| | height by a quarter | 6,406 | 1,733 | .468 | 1.251 |
| 1,048,576 | as dealt | 373,442 | 27,510 | .351 | 1.442 |
| | order at the inner edge | 373,440 | 27,510 | .351 | 1.442 |
| | order at the outer edge | 373,440 | 27,510 | .351 | 1.442 |
| | height by a half | 373,347 | 27,490 | .349 | 1.432 |
| | height by a quarter | 373,377 | 27,486 | .347 | 1.471 |

No shift moves the whole-ball count or the cap count by one part in a hundred. The crowded share in every tenth of latitude and of radius stays within .004 of the unshifted one. Crystal has 33 and 121 crowded dots at these counts. The inner edge puts dot 0 at the centre, .620 spacings from dot 1, and the body's closest pair falls to .620 from .691 and .690. A half step that alternates from dot to dot is not a shift of the whole: it adds one half to a step and so changes the differences themselves.

```sh
cargo test --release --features experimental --lib fourteen_shifted_whole -- --ignored --nocapture
```

**Thickness. Proved** from the definitions: the pair, crowded, median, hole and sheet gap columns are read from the centres alone, so none owes anything to dot size. The crowded column *is* a thickness count: the number of dots that would overlap a neighbour if every dot were three quarters of a spacing across. The cells divide the ball, so equal dots cover it once their radius reaches the largest hole. Nor does the 14-gon hold a spare half step that thickness hides: on the share square its dots by powers are the heptagon's under an invertible whole-number change of the two shares ([proved below](#the-14-gon-by-powers)), neither a finer set nor a coarser one.

## Which way the sheets lie

**Measured.** Crystal's widest sheets prefer directions even without a single strong axis. Take their unsigned normals in the ball's fixed axes and in each dot's turning frame above. Read degrees two and four separately: three equally used perpendicular lines give zero at degree two but $\sqrt{7/12}$ at four. [Method, ties and sample sizes](../../../src/experimental/fill/tests/bands/normals.rs). Replay:

```sh
cargo test --release --features experimental --lib widest_sheet_normals -- --ignored --nocapture
```

First of two disjoint samples of 8,192 centres. Both deals cluster locally, well above the independent-direction scale of about .011. The last column splits the local fourth reading by height.

| Dots | Deal | Fixed 2 / 4 | Local 2 / 4 | Body / caps |
|---:|---|---:|---:|---:|
| 100,000 | crystal | .032 / .078 | .295 / .504 | .538 / .442 |
| | 14 powers | .175 / .070 | .621 / .604 | .662 / .452 |
| 1,048,576 | crystal | .033 / .111 | .387 / .550 | .581 / .392 |
| | 14 powers | .248 / .092 | .485 / .536 | .599 / .502 |

Turning the ball and pole together carries the normals with them. Reflection preserves both amplitudes but reverses east–north tilt. At the larger count, looking along $x$ then $y$ puts 7.7% then 21.1% of 14's sheets nearly edge-on, against 9.1% then 7.9% of crystal's. This changes visibility, not crowding.

**Every cap dot**, not sampled: crowded counts for crystal / 14 by powers / 14 at rests are 25 / 1,741 / 34 at 100,000 and 102 / 27,510 / 79 at 1,048,576. The large polar loss belongs to dealing by powers, not to the polynomial alone.

### Do the two widest sheets trade places?

**Measured.** Yes, even for fourteen by powers. But where you look matters. At 1,048,576 dots, in the last .05 of radius it keeps the same leader in **all 893 matched polar comparisons**. A little further in, it trades places 29 times in 650 comparisons. Fourteen at its rests exchanges even in that outer shell. This tests the directions of planes through the centres, not a literal fork in a visible arc.

```sh
cargo test --release --features experimental --lib polar_sheet_exchange -- --ignored --nocapture
```

Read the [two widest gaps](../../../src/experimental/fill/tests/bands/exchange.rs) at each sampled centre. In the same dual search as above, omit multiples of a wave: its second harmonic is not another family. Reject a failed basis or volume test. Set aside ties in first or second place (squared lengths within a relative $10^{-12}$). Compare the **lines** of the normals in the local frame, so reversing a normal or turning the ball and its axis together changes nothing.

Follow four successive bands of $|y|/r$, each .005 wide. From the second to the third band both lines must match within 15° in exactly one order. A swap matches first to second and second to first; a small turn preserving order is a stay. Require the leader on each side to persist one more band out. A rapid turn between samples could still mimic an exchange. Repeat with disjoint centres: require the same outcome and the same two ranked middle lines within 15°. Disagreement, including an unstable fit, does not count as a stay.

Use the two hemispheres separately. In each, split radius at .8, .95 and 1. Sort each band by radius and follow equal fractions of this order, not a chosen longitude. Take the quarter and three-quarter points of each of $k$ equal rank intervals, with $k$ the smaller of 32 and half the smallest band count rounded down. Use twenty bands per region, so there are $17k$ overlapping four-band comparisons. The **body control** is the adjacent strip .80–.90 in $|y|/r$, the caps .90–1.

Polar counts below are swaps / replicated matches. The first two columns of counts use $0.8 ≤ r < 0.95$, the next two $0.95 ≤ r ≤ 1$. The body column pools its four tracks. Tight repeats the polar comparison at 10°. In the replay `matched` counts first-sample matches among windows with all eight fits; the replicated denominator is `stable` plus `swaps`. A missing mean prints as `NaN`.

| Dots | Reading | North | South | Shell north | Shell south | Body | Tight caps |
|---:|---|---:|---:|---:|---:|---:|---:|
| 100,000 | 7 rests | 9/266 | 20/273 | 9/142 | 7/135 | 57/1265 | 45/730 |
| | 14 rests | 7/246 | 7/273 | 1/148 | 0/146 | 13/1416 | 14/784 |
| | 7 powers | 7/301 | 9/307 | 0/187 | 0/187 | 29/1116 | 16/946 |
| | 14 powers | 3/341 | 1/359 | 3/193 | 0/197 | 62/1237 | 3/1050 |
| 1,048,576 | 7 rests | 15/242 | 18/243 | 19/268 | 20/281 | 41/1840 | 65/1018 |
| | 14 rests | 19/250 | 16/247 | 39/238 | 33/222 | 23/1995 | 99/937 |
| | 7 powers | 22/333 | 22/337 | 15/326 | 22/349 | 85/1585 | 81/1309 |
| | 14 powers | 12/337 | 17/313 | 0/450 | 0/443 | 41/1890 | 29/1465 |

**Coverage in the caps.** Probe each accepted comparison with 64 points from plastic by powers, separate from the fitted sites. Map their three shares to a turn, the combined height interval of the middle bands and the corresponding fraction of the radial band's volume. Read the RMS distance to the nearest centre in the full deal, in spacings; smaller is better. These are sampled distances, not largest holes. Gaps are means of the wider and narrower gaps at the four middle fits of each swap. Pool comparisons, not track means. There were no ties. The body tried the same numbers of fits and windows as the caps with no rejected fits.

| Dots | Reading | Rejected / fits | Replicated matches / windows | Gaps at swaps | RMS stay / swap |
|---:|---|---:|---:|---:|---:|
| 100,000 | 7 rests | 97/3920 | 816/1666 | 1.027 / 1.004 | .501 / .502 |
| | 14 rests | 81/3880 | 813/1649 | 1.019 / 1.000 | .502 / .484 |
| | 7 powers | 70/3920 | 982/1666 | 1.014 / .996 | .517 / .496 |
| | 14 powers | 64/3920 | 1090/1666 | 1.110 / 1.073 | .513 / .545 |
| 1,048,576 | 7 rests | 28/5120 | 1034/2176 | 1.013 / .986 | .497 / .498 |
| | 14 rests | 14/5120 | 957/2176 | 1.016 / .994 | .498 / .502 |
| | 7 powers | 34/5120 | 1345/2176 | 1.092 / 1.066 | .521 / .510 |
| | 14 powers | 56/5120 | 1543/2176 | .987 / .965 | .530 / .493 |

There is **no consistent advantage**. Within a hemisphere and radial band, 15 of the 26 polar tracks with both outcomes have lower sampled distances at swaps. At the larger count fourteen by powers improves in both inner tracks (.527 to .492 north, .527 to .493 south); fourteen at rests goes the other way in both. The strips overlap, the comparison selects only repeatable fits and a few swaps can carry a row. Neither the difference nor its sign establishes a cause.

## Half a step on the clock

**Measured.** None of the thirteen alternations below reduces whole-ball crowding at either count. A half revolution between even and odd dots nearly halves cap crowding at 100,000, but **increases** it at 4,096. At 100,000 it raises the whole-ball median neighbour from .849 to .867 while cutting the closest pair from .469 to .356. The dots here are centres, before drawing.

For the 14-gon by powers let $u,v$ be its stored longitude and height steps, respectively the rounded $1/r,1/r^2$ for the greatest root of $x^3-x^2-2x+1$. In the selected clocks replace $i$ by $i+(-1)^i h$, keeping the volume share $(i+1/2)/N$. In each double entry the positive $h$ comes first, then the negative. A quarter step each way puts half a step **between** the offsets. The half revolution instead adds half a turn to odd longitudes, up to a common rotation. Adding and subtracting half a revolution would just rotate everyone alike.

**Crowded centres**, within .75 [spacings](#what-is-read) of any other centre. The [replay](../../../src/experimental/fill/tests/bands/orbit.rs) also prints closest pair and median for each column.

| Clock moved | Size of $h$ | 4,096 whole | Caps | 100,000 whole | Caps |
|---|---:|---:|---:|---:|---:|
| Crystal at rests | — | 8 | 7 | 33 | 25 |
| 14 unchanged | 0 | 271 | 154 | 6426 | 1741 |
| Odd longitude | half revolution | 3721 | 260 | 8290 | 896 |
| Longitude | ¼ | 302 / 300 | 137 / 133 | 94516 / 94505 | 8896 / 8891 |
| Longitude | ½ | 1886 / 1879 | 203 / 200 | 96429 / 96425 | 9270 / 9266 |
| Height | ¼ | 3722 / 3739 | 274 / 290 | 47707 / 47708 | 4874 / 4879 |
| Height | ½ | 3868 / 3855 | 362 / 351 | 68829 / 68848 | 5421 / 5415 |
| Both | ¼ | 3731 / 3724 | 342 / 332 | 53365 / 53358 | 8860 / 8861 |
| Both | ½ | 4096 / 4095 | 410 / 408 | 100000 / 99999 | 9996 / 10002 |

**Proved.** With both clocks moved and $h=1/2$, dots $2j,2j+1$ read the same index $2j+1/2$ on both turns. They lie on one ray, separated only by the difference of the cube roots of their volume shares. For $h=-1/2$ the pairs start on odd indices instead. The replay checks equal directions before placement. At 100,000 the median gap for either hand is .000152 spacings.

Rotating each parity as a whole preserves all distances **within** it. In the unchanged 14-gon, 112 and 126 crowded centres respectively have a nearest neighbour of their own parity. Those measured counts alone exceed crystal's 8 and 33. A triangular lattice staggers adjacent rows by half the distance **along a row**. Index parity does not select those rows, and a fixed longitude increment travels a shorter distance nearer the axis.

```sh
cargo test --release --features experimental --lib alternating_steps_on_the_fourteen_gon -- --ignored --nocapture
```

## The 14-gon by powers

**Keep crystal as the Lab default.** At the opening 131,072 dots the 14-gon improves the single closest pair and reduces the nearest links' signed tilt. But it puts 7,913 dots within three quarters of a spacing of a neighbour, against 42 for crystal, and leaves a larger hole. Choose the 14-gon for growth by index: existing dots keep their directions and shrink together as the count rises.

In the Lab's cubic field `-1 -2 1` means $x^3-x^2-2x+1$, the 14-gon's law. `-1 -2 -1` means $x^3-x^2-2x-1$, the law of supergolden squared, not the 14-gon. Below, **14** reads the former by powers, **7** reads `1 -2 -1` by powers, and **crystal** reads that same seven-sided law at its three rests. Comparing 14 to 7 changes the polynomial alone. Comparing 7 to crystal changes how the dots are dealt.

**What splits? Proved.** A half-angle step distinguishes the two directions of a line: seven steps return the line with its arrow reversed, fourteen return the arrow. This is not another independent share. For the greatest heptagon rest $t$ write $u=1/t$. The greatest 14-gon rest is $1+u$; its two powers steps are $2-u-u^2$ and $4-3u-2u^2$. The matrix on the heptagon steps $u,u^2$ has determinant $-1$: an invertible reversal on the share square, not a subdivision. The [half-angle proof](shell/growth.md#counting-the-triangles-twice) also shows the stored steps are one and two units above those carried from the rounded seven-sided steps. This restores a half-turn at index $2^{63}$ on the first clock, not a new split at these counts. Crystal has no fixed pair of steps to reverse: it orders a window of whole addresses by climb. [At rests](one-ring.md#which-cover-a-law-deals) negating the roots reverses their order and gives the other cover of the same ring.

**Measured** in the still unit ball, with the same [bands and units](#what-is-read). The replay prints all three bands for each row. For intervening counts see the [survey of cubics](cubic-box.md#the-fourteen-gons-law).

```sh
cargo test --release --features experimental --lib fourteen_beside_crystal -- --ignored --nocapture
```

| Dots | Deal | Closest pair | Crowded | Median neighbour | Largest hole | Sheet gap | Preference | Tilt |
|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 1,024 | crystal | .624 | 2 | .935 | 1.091 | 1.058 | .389 | −.088 |
| | 14 | .484 | 130 | .820 | 1.243 | 1.275 | .500 | −.165 |
| | 7 | .498 | 665 | .681 | 1.229 | 1.206 | .699 | +.228 |
| 100,000 | crystal | .404 | 33 | .940 | 1.224 | 1.054 | .374 | −.203 |
| | 14 | .469 | 6,426 | .849 | 1.243 | 1.248 | .427 | −.159 |
| | 7 | .486 | 60,576 | .701 | 1.229 | 1.233 | .661 | +.285 |
| 131,072 | crystal | .418 | 42 | .938 | 1.113 | 1.050 | .406 | −.215 |
| | 14 | .469 | 7,913 | .851 | 1.243 | 1.200 | .449 | −.076 |
| | 7 | .486 | 76,406 | .718 | 1.229 | 1.259 | .650 | +.309 |
| 1,048,576 | crystal | .370 | 121 | .952 | 1.145 | 1.059 | .271 | −.017 |
| | 14 | .351 | 373,442 | .797 | 1.442 | 1.177 | .576 | −.244 |
| | 7 | .370 | 125,444 | .870 | 1.478 | 1.148 | .368 | −.120 |

**Direction and hand.** Take each dot's unit link to its nearest neighbour in the local frame: outward, east (up crossed with outward, normalized), north (outward crossed with east). Omit the polar axis, one dot per powers deal. Tilt is the mean of twice the east component times the north component. Reversing a link keeps it; reflecting longitude negates it. It measures a local slant, not every kind of chirality. Negating the polynomial's roots is not a mirror of the dots: 7 and 14 do not even have opposite tilts at the largest count.

Preference is $\sqrt{(5M-1)/4}$, where $M$ averages $(v\cdot w)^4$ over all ordered pairs of local unit links, self-pairs included. **Proved:** isotropic directions give $M=\int_0^1 x^4\,dx=1/5$ and preference zero. One line gives one. Three equally frequent perpendicular lines give $M=1/3$, despite having no preferred axis by second moments. A finite sample need not give zero; this is not a significance test. **Measured:** crystal has a local preference, not necessarily a single global axis. The 14-gon has more at all four counts. It is nearer even-handed at 100,000 and 131,072 only.

**Poles at 100,000: crystal leads on typical spacing.** In the caps it has 25 crowded dots of 9,999 against 1,741 of 10,000 for 14. Its median neighbour is .940 against .848 and its gap 1.053 against 1.105. The exception is the worst pair: .404 against .469.

**Over a million: no overall advantage for 14.** At 1,048,576 it keeps a better body pair (.690 against .499), but the caps take its minimum down to .351. The whole-ball sheet gap is wider for 14 at every count here and at all four intervening survey counts. In the body, in successive quarters of the radius, the gaps at this count are 1.130, 1.215, 1.114, 1.216 against crystal's 1.046, 1.055, 1.032, 1.074. The streaks are not confined to the poles or the smaller counts.

## Moving the last dot onto the shell

**Measured.** Moving out from the middle of each layer helped the surface in all six comparisons, by less than .00003 spacings each time. It did **not** generally help the whole ball. The larger changes came near the centre, not on the shell.

The Lab's ball reads the third share as volume, $r^3=(i+t)/N$ in a unit ball. The replay checks that every dot in all three deals starts at $t=1/2$. Keep each rank $i=0,\ldots,N-1$ and its two angular shares. At $t=0$ the first dot is at the centre; at $t=1$ the last is on the shell. These are centres before drawing.

In each row the three entries run **inner edge / middle / outer edge**. Distances are in spacings $s=(4\pi/(3N))^{1/3}$. A centre is crowded below $.75s$. The shell is the surface $r=1$ and the core is $r\le 1-s$. The whole-ball search includes the layer between them. The last column gives the distance from the centre to a largest hole, in units of the **ball radius**.

| Dots | Deal | Closest pair | Crowded | Shell hole | Core hole | Whole hole | Where |
|---:|---|---|---|---|---|---|---|
| 100,000 | Crystal | .412 / .404 / .361 | 34 / 33 / 33 | 1.11613 / 1.11610 / 1.11608 | 1.100 / 1.224 / 1.250 | 1.116 / 1.224 / 1.250 | 1 / .032 / .031 |
| 100,000 | 14 powers | .469 / .469 / .469 | 6,424 / 6,426 / 6,423 | 1.17606 / 1.17604 / 1.17602 | 1.241 / 1.243 / 1.245 | 1.241 / 1.243 / 1.245 | .093 / .093 / .093 |
| 100,000 | 14 rests | .340 / .341 / .345 | 38 / 35 / 35 | 1.10030 / 1.10028 / 1.10026 | 1.121 / 1.025 / 1.025 | 1.121 / 1.100 / 1.100 | .039 / 1 / 1 |
| 1,048,576 | Crystal | .370 / .370 / .370 | 122 / 121 / 121 | 1.09382 / 1.09382 / 1.09381 | 1.145 / 1.145 / 1.145 | 1.145 / 1.145 / 1.145 | .964 / .964 / .964 |
| 1,048,576 | 14 powers | .351 / .351 / .351 | 373,440 / 373,442 / 373,440 | 1.43710 / 1.43710 / 1.43709 | 1.442 / 1.442 / 1.442 | 1.442 / 1.442 / 1.442 | .975 / .975 / .975 |
| 1,048,576 | 14 rests | .352 / .352 / .352 | 103 / 103 / 103 | 1.25331 / 1.25331 / 1.25330 | 1.305 / 1.308 / 1.280 | 1.305 / 1.308 / 1.280 | .029 / .029 / .030 |

At 100,000, putting a dot at the centre gives crystal the smallest whole hole instead of fourteen at its rests. Going the other way, to the outer edge, puts crystal just behind fourteen by powers. At 1,048,576 the outer edge helps fourteen at its rests, but crystal still has the smallest hole at every phase. No edge changes the crowding order at either count.

**Why the centre matters.** In spacings, $r/s=(3/(4\pi))^{1/3}(i+t)^{1/3}$. A phase change at fixed rank therefore moves a dot by the same number of spacings however large $N$ gets. At a fixed positive volume fraction, $i$ grows with $N$ and the move falls as $N^{-2/3}$. This says nothing about whether the angular shares stay put when a deal is remade.

**Resolution.** The replay subdivides the cube enclosing the ball. If a box has half-diagonal $h$ and its centre is distance $d$ from the nearest site, no point in it beats $d+h$. Moving the centre radially to the region of interest by $a\le h$ gives a point worth at least $d-a$. Discard boxes that cannot reach the region or improve its best value by more than $10^{-7}s$. This bounds the search error in distance, not rounding or the position of a maximizer. The replay prints a witness for each region.

```sh
cargo test --release --features experimental --lib ball_holes_by_radial_phase -- --ignored --nocapture
```

## Half a spacing between rows

**Measured.** Staggering the 14-gon by powers made more close neighbours in both the body and the caps, whichever way the even rows moved. The closest pair shrank in every case. At 100,000 dots alternating by index raised the median a little, but more than tripled the crowded count in the caps.

**Construction.** In a flat triangular (Eisenstein) lattice, dots a distance $s$ apart along a row meet the next row halfway between dots. The row pitch is $\sqrt{3}s/2$ because $(s/2)^2+(\sqrt{3}s/2)^2=s^2$. The ball has no such prepared rows. Take $s$ to be one ball spacing and assign each centre $(x,y,z)$ to strip $\lfloor 2y/(\sqrt{3}s)\rfloor$. For **row+**, move even strips east and odd strips west by an arc of $s/4$ along each latitude circle. East is in the direction $(z,0,-x)$. The angle is $s/(4\sqrt{x^2+z^2})$ radians; leave the axis fixed. **Index+** uses the zero-based dot index instead of the strip. Minus reverses both signs.

This changes neither height nor radius. For a given index, $x,y,z$ and $s$ all [shrink together](closest-pairs.md#a-cover-dealt-by-index-keeps-every-pairs-distance), so the strip and angle are independent of count in real arithmetic. The half-spacing is a difference of arc offsets, not half a turn or half a clock step. It neither puts the centres on row lines nor makes the intervals along them equal.

**Measured.** Each entry is **closest pair / crowded centres / median neighbour** for the whole ball. The replay also prints the body and caps separately.

| Placement | 100,000 | 1,048,576 |
|---|---:|---:|
| Crystal | .404 / 33 / .940 | .370 / 121 / .952 |
| Fourteen unchanged | .469 / 6,426 / .849 | .351 / 373,442 / .797 |
| Row+ | .274 / 41,964 / .780 | .274 / 527,475 / .749 |
| Row− | .280 / 41,755 / .779 | .280 / 526,532 / .750 |
| Index+ | .273 / 18,931 / .850 | .273 / 498,894 / .756 |
| Index− | .274 / 18,914 / .850 | .274 / 498,867 / .756 |

At the larger count, row+ freed 17,785 of the original 373,442 crowded centres but crowded 171,818 others. Of those newly crowded, 128,030 were in the body. Index+ left only 1,863 of the originally crowded centres clear and added 127,315, including 68,893 in the caps. These counts track centres, not whether they kept the same neighbour.

**What thickness can change.** Put equal solid spheres on the unshifted centres. A sphere overlaps another if its nearest neighbour is closer than the diameter. At 1,048,576 dots and diameters .50, .75, .90 and 1.00 spacings, the counts are **28, 121, 783, 1,037,642** for crystal and **636, 373,442, 812,122, 1,020,560** for fourteen. The ranking flips at the last sample, where over 97% overlap in both. This is neither the volume covered nor a count of visible marks on a screen.

```sh
cargo test --release --features experimental --lib fourteen_with_staggered_rows -- --ignored --nocapture
```

## A third turn instead of order

**Measured.** Keep the two turns of fourteen by powers and replace order by an independent golden turn. At 4,096 dots the new deal is less directional than the dependent sum below but more directional than order, with more crowding and a larger hole. At 100,000 dots it is **more directional even than the sum** at three and six neighbours, though not at twelve. Its largest hole is much smaller than the sum's, but more than twice that of order.

All five deals use the same ball chart. The third share gives volume, not radius. **Order** uses the middle of each slot. **Sum** adds the two angular turns modulo one. **Golden** replaces that sum by a golden turn at the same index. **Quartic** changes all three turns to those of the [shell-free clock](cover-readings.md#does-the-reciprocal-quartic-make-the-same-ball), keeping its starting phases but not its concentric map. **Crystal** reads the heptagon at its rests.

| Dots | Deal | Pair | Crowded | Median | Hole | Sheet gap | Unevenness, 3 / 6 / 12 |
|---:|---|---:|---:|---:|---:|---:|---|
| 4,096 | Crystal | .468 | 8 | .937 | 1.118 | 1.037 | .100 / .039 / .031 |
| | Order | .469 | 271 | .849 | 1.338 | 1.109 | .258 / .143 / .038 |
| | Sum | .136 | 4,096 | .320 | 4.082 | — | .486 / .425 / .418 |
| | Golden | .391 | 3,552 | .611 | 1.632 | 1.198 | .371 / .294 / .207 |
| | Quartic | .187 | 3,092 | .636 | 1.311 | 1.180 | .334 / .259 / .101 |
| 100,000 | Crystal | .404 | 33 | .940 | 1.224 | 1.054 | .167 / .073 / .028 |
| | Order | .469 | 6,426 | .849 | 1.243 | 1.248 | .330 / .253 / .015 |
| | Sum | .085 | 100,000 | .169 | 11.637 | — | .548 / .438 / .417 |
| | Golden | .168 | 94,635 | .366 | 2.821 | 1.886 | .741 / .628 / .380 |
| | Quartic | .229 | 80,783 | .537 | 3.032 | 1.304 | .471 / .302 / .164 |

The quartic beats golden on [directional unevenness](#which-way-the-neighbours-lie) at all three scales at both counts, but has the closer pair at 4,096 and the larger hole at 100,000. Neither independent triple beats order on unevenness, sheet gap or crowding at either count. All figures are for the whole ball. Direction skips centres on the axis; the [sheet test](#what-is-read) omits failed fits, with none accepted for Sum. The replay prints body and caps too.

```sh
cargo test --release --features experimental --lib a_third_turn_instead_of_order -- --ignored --nocapture
```

**Proved for ideal steps.** Let $u$ be the reciprocal of fourteen's greatest rest. Its degree is three by the rational root test, so $1,u,u^2$ are independent over the rationals. Sum locks the shares to $x+y-z=0$ modulo one. Golden cannot: $1/\varphi$ has degree two, which does not divide three, so it lies outside the cubic field. For Quartic the steps are $r,r^2,r^3$ with $r^4+r^3=1$. Modulo two the polynomial has no root and does not vanish at a primitive cube root, so it has no linear or quadratic factor. Degree four rules out a relation with one. Initial phases translate the orbit without changing these tests.

Order has a count-dependent step $1/N$, rational at each count. Yet its exact prefixes also tend to uniform volume. For a fixed integer wave $(a,b,c)$ with either angular frequency nonzero, the step $au+bu^2+c/N$ tends to a noninteger. The [geometric sum divided by the count](one-ring.md#which-limit) tends to zero. With only $c\ne0$ the sum vanishes once $N>|c|$. The same criterion applies to Golden and Quartic, now with fixed steps. Crystal is a strip ordered by climb, not an orbit of one triple.

**The finite clock.** All turn words repeat after $2^{64}$ ticks. Sum adds the two words before taking the top 53 bits, so the displayed plane can miss by one last bit. Even Golden nearly follows a plane. Write $A,B,G$ for the nearest odd words to $2^{64}$ times $u,u^2,1/\varphi$. Then

$$21A-15B-13G\equiv18345980579589\pmod{2^{64}}.$$

So in 100,000 dots the phase $21x-15y-13z$ advances less than a tenth of a turn in total. This is a near relation in shares, not a measurement of sheets after the chart. The quartic uses its own odd words from binary64 powers and starts at one, two and three golden turns respectively.

## Three clocks in one ring

**Do not alternate by index for spacing.** At a million dots, taking seven on even indices and fourteen on odd ones crowds 703,376 dots. For 641,241 of them the nearest neighbour comes from the other law. Switching laws each time a positive index doubles gives a closest pair only .0072 spacings apart. The two clocks share a ring, but their dots do not take turns filling one another's gaps.

**Proved.** Write $H=x^3+x^2-2x-1$ (`1 -2 -1`) and $F=x^3-x^2-2x+1$ (`-1 -2 1`). Expand at the doubled angle:

$$H(x^2-2)=x^6-5x^4+6x^2-1=H(x)F(x),\qquad F(x^2-2)=x^6-7x^4+14x^2-7.$$

The second is irreducible over the rationals by Eisenstein at 7. The split does not repeat. Reversing coefficients and making the leading term one gives

$$R=x^3F(1/x)=H(x-1)=x^3-2x^2-x+1,\qquad -x^3H(1/x)=F(x+1)=x^3+2x^2-x-1.$$

The last is positive and increasing from 1 onward. Of the four, `cover::powers` deals $H,F,R$ only. Their greatest roots are $t,1+1/t,1+t$ respectively: $H$ has a unique root $t>1$ by its sign and derivative there, $F$ has just one above one by the one sign change in $F(x+1)$, and substitution gives the stated roots. The replay checks all four library decisions, including refusal of `2 -1 -1`.

For $u=1/t$ the two real steps of $H$ are $v=(u,u^2)^T$. Reduce the reciprocals and their squares using $u^3+2u^2-u-1=0$. For $F$ they are $(2-u-u^2,4-3u-2u^2)$ and for $R$ they are $(u+u^2-1,1-u)$. Thus modulo whole turns the pairs are

$$F:\begin{pmatrix}-1&-1\\-3&-2\end{pmatrix}v\quad(\det=-1),\qquad R:\begin{pmatrix}1&1\\-1&0\end{pmatrix}v\quad(\det=1).$$

These are invertible changes of coordinates on the share square, not rotations of the ball. They apply before [rounding each step to an odd word](shell/growth.md#counting-the-triangles-twice).

**Measured.** Each dot is one complete `cover::powers([c,b,a])` dot, never a turn from one law and a height from another. The replay prints the [five figures](#what-is-read) for the whole ball, body and caps. Here “most even” means fewest crowded dots on the whole ball, not greatest closest pair.

```sh
cargo test --release --features experimental --lib the_three_shears_alone_and_together -- --ignored --nocapture
```

| Crowded | 4,096 | 100,000 | 131,072 | 262,144 | 1,000,000 |
|---|---:|---:|---:|---:|---:|
| Seven $H$ | 1,146 | 60,576 | 76,406 | 96,704 | 123,331 |
| Fourteen $F$ | 271 | 6,426 | 7,913 | 13,684 | 351,206 |
| Reversed fourteen $R$ (`-2 -1 1`) | 839 | 28,809 | 40,975 | 56,724 | 88,581 |
| Parity | 2,746 | 72,627 | 95,287 | 183,706 | 703,376 |
| Valuation | 2,658 | 75,044 | 97,563 | 179,451 | 636,121 |
| Order | 1,503 | 30,533 | 43,448 | 86,351 | 394,955 |
| Height | 342 | 7,213 | 8,351 | 13,270 | 354,704 |

Fourteen wins the first four counts among single laws, then its reciprocal wins. No return is seen in these samples. At a million the reciprocal wins in the body (38,086 crowded) but loses in the caps (50,495, against 25,848 for seven and 26,603 for fourteen). Its largest hole is 1.800 against 1.409 for seven. The better count is not a better worst case.

**Which dots stay? Proved from the choices.** Parity uses $H$ for even indices and $F$ for odd. Valuation uses $H$ at zero and otherwise applies the same choice to the number of factors of two in the index. Like the three single laws, both keep every index and direction as $n$ grows; the [radius shrinks](closest-pairs.md) as $n^{-1/3}$. Order uses $H$ for the first $\lfloor n/2\rfloor$ indices and $F$ thereafter. The index and radial order stay, but a dot can change direction when the cut passes it. Height sorts each deal by height share, takes the first and last $\lfloor n/20\rfloor$ ranks from $H$ and the rest from $F$. These ranks need not coincide exactly with the two caps. Neither rank nor membership is permanent; an original index can occur twice or not at all.

**Measured wins over all three single laws**, strict at the six decimals printed. A = 4,096, B = 100,000, C = 131,072, D = 262,144, E = 1,000,000. A dash means none. No mixture wins on closest pair or largest hole in any band.

| Rule | Whole ball | Body | Caps |
|---|---|---|---|
| Parity | narrower sheets B–E | narrower sheets B, C, E | narrower sheets C, D |
| Valuation | narrower sheets E | narrower sheets E | narrower sheets A–E |
| Order | — | — | fewer crowded and higher median E |
| Height | higher median C, D; fewer crowded and narrower sheets D | — | — |

Sheet gap is the median only where the sampled steps pass the lattice test; the stride can also sample one parity alone. A narrow gap there says little about collisions. In every mixture at every count the closest pair crosses between laws. Even Height's gain of 414 crowded dots against fourteen at 262,144 comes with a closest pair of .248 instead of .469 and a hole of 1.296 instead of 1.249. **None of these four rules merits a Lab line.**
