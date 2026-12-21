# Which two dots hold a cover's closest pair

The Lab measures the closest pair of a still disk or ball in spacings. This page names the two dots that set that distance at each count. It asks whether the figure holds because the law's step carries one address difference from count to count. It does not: where a figure holds, one fixed pair holds it.

## The laws and their measured pairs

The family law is $x^3 + a\,x^2 + b\,x - 1$ with coefficients $(a, b)$. Its discriminant comes from the integer cubic formula $a^2b^2+4a^3-4b^3-18ab-27$, computed exactly by the replay below. Golden sits in the family at $(0, −2)$ as $(x + 1)(x^2 - x - 1)$, which has the same discriminant, 5, as $x^2 - x - 1$. On the disk golden is dealt by powers of $x^2 - x - 1$.

**Measured:** closest pair of the drawn centres, in spacings.

| Law | $(a,b)$ | Kind | Discriminant | Chart | 1,024 | 4,096 | 16,384 | 65,536 | 262,144 |
|---|---|---|---:|---|---:|---:|---:|---:|---:|
| Golden | (0, −2) | splits off $x + 1$; two real rests remain | 5 | disk | 0.8723 | 0.8723 | 0.8723 | 0.8723 | 0.8723 |
| Plastic | (0, −1) | one real rest, a complex pair | −23 | ball | 0.5626 | 0.5323 | 0.5323 | 0.5323 | 0.5323 |
| Supergolden | (−1, 0) | one real rest, a complex pair | −31 | ball | 0.6566 | 0.5096 | 0.4343 | 0.1882 | 0.1505 |
| Supersilver | (−2, 0) | one real rest, a complex pair | −59 | ball | 0.5787 | 0.5787 | 0.5420 | 0.5146 | 0.4589 |
| Crystal | (1, −2) | three real rests | 49 = 7² | ball | 0.6240 | 0.4679 | 0.3651 | 0.4061 | 0.4359 |

These five rows agree to three places with the [Lab's table](#closest-pair-and-largest-hole-in-the-lab). The replay prints each attaining pair. Radius and height over radius are for its first dot. The turn offsets from whole turns apply only to the indexed laws, not to the zeros printed for crystal:

```sh
cargo test --release --locked --offline -p morph-viz --lib each_kept_closest_pair_is_one_pair_of_dots -- --ignored --nocapture
```

## Can repeated unit distances identify the closest pair?

**Even the list of all unit pairs can miss the minimum.** Take the
origin and its four unit translations in the square lattice. Add a
sixth site at $(3,0)$, then move it to $(1/4,0)$. In both layouts
exactly four unordered pairs have length one: the spokes from the
origin. In the first they tie for shortest. In the second the new
minimum is $1/4$. The origin, the new site and $(1,0)$ now have a
neighbour strictly closer than one.

This uses the translation count in
[OpenAI, Theorem 1.1 and §2](https://cdn.openai.com/pdf/74c24085-19b0-4534-9c90-465b8e29ad73/unit-distance-proof.pdf)
and [Alon et al., §2](https://arxiv.org/abs/2605.20695):
keep both endpoints of a unit translation, project injectively to
the plane and count an unordered pair only once. Here the projection
is the identity. We take just the four translations from one centre,
not the papers’ growing family of lattices.

In fact the distinction is unavoidable at scale. If the minimum
were one, two unit spokes at a site would meet at an angle of at least
$60^\circ$, or their tips would be closer. So each site has at most six
unit neighbours and there are at most $3n$ unit pairs. Theorem 1.1
gives at least $n^{1+\delta}$ for some fixed $\delta>0$ and infinitely
many $n$. Once $n^\delta>3$, any set meeting that bound must contain
a shorter pair.

Keep the [minimum and strict proximity checks](../../../src/closest.rs).
Replay all 15 pairs in each layout with integer squared distances:
`cargo test --locked --offline --lib the_same_unit_pairs`.

## Which pairs must a grid visit?

**Charge both endpoint errors before skipping a cell.** On each axis
measure from the same lower corner in units of the stored cell side.
If the exact gap plus both absolute position errors is at most one,
the computed positions differ by at most one. Taking floors preserves
that bound since $\lfloor t+1\rfloor=\lfloor t\rfloor+1$. Equality is
safe. But positions $4/4,7/4$ reported as $3/4,8/4$ land in cells 0
and 2. Counting only one error would admit the pair.

The [integer proof](../../proofs/lean/GridNeighbours.lean) clears
a common denominator for nonnegative rational positions and bounds.
The [search](../../../src/closest.rs) needs only half the nonzero offsets:
in base three the digits $0,1,2$ mean steps $-1,0,1$. Reversing a pair
complements each digit, so the two codes sum to $3^D-1$, even for mixed
directions. Only the home cell is its own reverse; there compare later
points only.

**Binary64 bound for `closest_pair`.** Assume nearest rounding with
gradual underflow. For a finite rounded extent $E$ and normal side
$s$ at least the rounded $E/2^{20}$, the exact offset
$z=(x-\mathrm{low})/s$ is at most $2^{20}+1$: the extent subtraction
costs at most a relative $u=2^{-53}$, and scaling by a power of two
is exact in normal range (below that, $s$ is already larger).
Computing the subtraction and division costs at most
$(2u+u^2)z+2^{-1075}$ in cell units. A subnormal difference is exact
because the inputs are multiples of $2^{-1074}$; the absolute term
covers a subnormal quotient. Together the two errors are below
$4\cdot2^{-52}(2^{20}+1)<10^{-9}$, the grid margin.

This certifies visits for axis gaps at most one minus the margin,
not the rounded minimum. A side-one pass can miss even the only pair
at $0.75$ and $2$ from a fixed origin of zero; widen the grid or compare all pairs. The distance
calculation and its fallback when squares lose range are separate.
From the checkout root, replay
`(cd docs/proofs/lean && lean -DwarningAsError=true GridNeighbours.lean)`
and `cargo test --locked --offline --lib closest::tests`.

## A cover dealt by index keeps every pair's distance

**Proved**, before rounding, with the chart radius as unit: golden on the disk and the three indexed cubics on the ball. Golden, plastic, supergolden and supersilver take the direction of dot $i$ from its index alone. Each turn is $i$ times a fixed step, and the order is $(i + \tfrac12)/n$. With golden's one turn the disk puts dot $i$ at radius $\sqrt{(i + \tfrac12)/n}$, and with two turns the ball puts it at $((i + \tfrac12)/n)^{1/3}$; either way the direction is set by the turns alone. So the $n$ dots are the first $n$ points $P_i$ of one endless pattern, shrunk by $n^{-1/D}$ with $D=2$ on the disk and $3$ in the ball. The spacing shrinks by the same factor. The distance between dots $i$ and $j$, in spacings, is therefore $|P_i - P_j|$ up to a constant, whatever the count. The closest pair at count $n$ is the least of these over $i < j < n$. It can only fall as $n$ grows, and it holds exactly while the pair that attains it stays the closest.

Crystal is not dealt this way. Its dots are whole numbers of its ring, taken in order of climb inside a window that widens with the count, so a dot's place depends on $n$. Crystal's figure is the only one in the table that rises as well as falls.

The proof needs the order as the radius. On the disk a law of two turns takes its radius from its second turn, and the order is not read. Its dots then stay where they are while the spacing shrinks, so a pair's distance in spacings grows with the count until a closer pair arrives. The [Lab's disk rows](#closest-pair-and-largest-hole-in-the-lab) for those laws rise as well as fall: plastic reads 0.184 at 16,384 dots and 0.259 at 65,536.

### The same radial order for every disk

**Measured.** Use just turn $k$ of each law for the angle and the order for the radial share, as golden does. Each of the seven rows below had the **same** closest pair and distance at all five counts: 1,024, 4,096, 16,384, 65,536 and 262,144. These are binary64 library placements before rounding vertices for drawing.

| Law | Turn $k$ | Pair $(i,j)$ | Distance in spacings at each count |
|---|---:|---|---:|
| Golden | 1 | (0, 3) | 0.87225645 |
| Plastic | 1 | (14, 18) | 0.39458938 |
| Plastic | 2 | (46, 53) | 0.39436729 |
| Supergolden | 1 | (3, 6) | 0.52722585 |
| Supergolden | 2 | (1, 3) | 0.51698438 |
| Supersilver | 1 | (63, 74) | 0.52676542 |
| Supersilver | 2 | (11, 16) | 0.52644632 |

**Proved for each named pair.** For the row $(i,j,k)$, let $a=i+1/2$, $b=j+1/2$ and $\alpha_k$ be its turn in revolutions. Applying the law of cosines to the radii $\sqrt{a/n},\sqrt{b/n}$ and dividing by the squared spacing $\pi/n$ cancels the count:

$$d_{ij}=\sqrt{\frac{a+b-2\sqrt{ab}\cos(2\pi(j-i)\alpha_k)}{\pi}}.$$

For the ideal law with root $r$, $\alpha_k=r^{-k}$. For the library clock it is the stored step word divided by $2^{64}$. The replay takes the high 53 bits of the gap's turn and checks the chord against the placed dots within $64\cdot 2^{-52}(\sqrt{a/\pi}+\sqrt{b/\pi})$ spacings. This proves the named pair's distance, not that every later dot stays farther away. Golden has a separate minimum proof below.

### Closest pair and largest hole in the Lab

**Measured** on the still [ball, disk and sphere](../../../viz/docs/lab.md#dot-placements): closest pair / largest hole, in spacings. Golden on the ball is the ray deal; its hole includes the space between rays.

| Dots | Crystal | Plastic | Golden | Supergolden | Supersilver |
|---:|---|---|---|---|---|
| Ball, 1,024 | 0.624/1.091 | 0.563/1.238 | 0.045/3.398 | 0.657/1.132 | 0.579/1.201 |
| Ball, 4,096 | 0.468/1.118 | 0.532/1.125 | 0.035/4.082 | 0.510/1.283 | 0.579/1.146 |
| Ball, 16,384 | 0.365/1.149 | 0.532/1.125 | 0.028/4.472 | 0.434/1.423 | 0.542/1.268 |
| Ball, 65,536 | 0.406/1.113 | 0.532/1.232 | 0.022/5.647 | 0.188/2.013 | 0.515/1.204 |
| Ball, 262,144 | 0.436/1.273 | 0.532/1.126 | 0.017/5.633 | 0.151/2.612 | 0.459/1.249 |
| Disk, 1,024 | 0.596/1.231 | 0.453/1.214 | 0.872/0.997 | 0.460/1.300 | 0.466/1.404 |
| Disk, 4,096 | 0.503/1.176 | 0.410/1.502 | 0.872/1.060 | 0.074/1.414 | 0.322/1.441 |
| Disk, 16,384 | 0.503/1.192 | 0.184/1.105 | 0.872/0.998 | 0.130/2.503 | 0.394/1.348 |
| Disk, 65,536 | 0.266/1.390 | 0.259/1.379 | 0.872/1.037 | 0.259/1.719 | 0.261/1.069 |
| Disk, 262,144 | 0.355/1.255 | 0.031/1.976 | 0.872/1.005 | 0.364/1.412 | 0.389/1.239 |
| Sphere, 1,024 | 0.592/0.925 | 0.471/1.010 | 0.872/0.769 | 0.455/1.061 | 0.549/1.040 |
| Sphere, 4,096 | 0.503/0.883 | 0.409/1.015 | 0.872/0.770 | 0.074/1.724 | 0.357/1.036 |
| Sphere, 16,384 | 0.503/0.938 | 0.133/0.956 | 0.872/0.770 | 0.130/3.017 | 0.436/1.188 |
| Sphere, 65,536 | 0.266/0.932 | 0.258/1.391 | 0.872/0.770 | 0.259/1.881 | 0.226/1.008 |
| Sphere, 262,144 | 0.355/1.136 | 0.031/2.001 | 0.872/0.770 | 0.363/1.124 | 0.389/1.239 |

The ball reads two turns and the order: plastic's pair holds from 4,096 dots, while supersilver's and supergolden's fall. Of these five sources on the disk, only golden reads the order, beside its one turn, and only its pair holds. The sphere reads the same two shares as the disk: in 14 of the 25 cells its closest pair is the disk's to the places shown. Golden's hole is 0.769 or 0.770 at every count on the sphere; on the disk, which includes its rim, it ranges from 0.997 to 1.060. These are five counts, not a limit.

The two figures are extremes. Read by height and by the typical dot, [crystal is the more even ball and supersilver sheets harder](ball-bands.md).

The drawn disk uses turn 2 as radial share for the indexed cubics. Plastic's 0.031 therefore does not measure either of its one-turn spirals. Replay the drawn rows, then the one-turn comparison from the repository root:

```sh
cargo test --release -p morph-viz --lib each_source_prints_its_closest_pair_and_largest_hole -- --ignored --nocapture
cargo test --release -p morph-viz --lib one_turn_and_order_on_the_disk -- --ignored --nocapture
```

### Why can Crowded differ by one?

The Lab measures the single-precision centres it draws, not a second deal. For the 7-gon by powers in the still ball at 100,000 dots, the [binary64 comparison](turn/pairs.md) counts 60,576 crowded dots and the Lab counts 60,575. Only index 88,284 (counting from zero) changes color. Its nearest neighbour, 86,219, goes from 0.7499997918 to 0.7500000930 spacings after rounding, across the strict ¾ cut. The neighbour stays crowded: 84,154 is only 0.7351988147 spacings away. Both index gaps are 2,065.

This is one measured difference, not a bound. Replay `cargo test --release -p morph-viz --lib crowding_before_and_after_drawing -- --ignored --nocapture`. The exact cell referee is a test, not a viewer reading.

## Golden on the disk: dots 0 and 3

**Measured:** dots 0 and 3, a difference of 3, attain the closest pair at all five counts. The same pair holds the figure; the law's step carries no difference from count to count.

**Proved.** The two dots sit at radii $\sqrt{\tfrac12/n}$ and $\sqrt{3\tfrac12/n}$ of the disk's radius. They are $3/φ$ of a turn apart. Since $3/φ = 3φ - 3$ and $φ^{-4} = 5 - 3φ$, that is $-φ^{-4}$ modulo a whole turn. The law of cosines, divided by the squared spacing $π/n$, gives

$$d^2 = \frac{4 - \sqrt7\,\cos\!\left(2π φ^{-4}\right)}{π}, \qquad d = 0.872256\ldots$$

The law's step enters only through the turn: three dots is the Fibonacci number $F_4$, and it turns $φ^{-4}$ short of two whole turns. The one-turn replay checks the library step, not the irrational turn, at all five counts with the chord allowance above.

**Proved:** for the exact turn $1/φ$, the distance of dots 0 and 3 is a lower bound at every count, attained uniquely as soon as both dots exist ($n\ge4$). For the library's odd step nearest $2^{64}/φ$, the same pair minimizes distance through $2^{52}$ dots when turns are read exactly on the $2^{64}$ circle. This does not certify distances after rounding shares, placing dots in binary64, or drawing them.

For dots $a - \tfrac12$ and $b - \tfrac12$ a difference $q = b - a$ apart, with $θ$ their turns' distance from a whole turn,

$$π\,d^2 = \frac{q^2}{(\sqrt a + \sqrt b)^2} + 4\sqrt{ab}\,\sin^2(πθ) \;\ge\; \frac{q^2}{4b} + 4a\sin^2(πθ).$$

The right side is convex in $a$. For each $q$ below 100 the test starts at $a=\tfrac12$ and checks each competing pair against dots 0 and 3. Once the lower bound is strictly greater than their $πd^2$ and its derivative is nonnegative, every later starting index is excluded. This certifies the minimum, not a ranking of the remaining pairs.

For $q\ge100$, put $y=\sin(πθ)$ and $u=b\ge q$. The bound becomes $q^2/(4u)+4y^2u-4y^2q$. When $y\ge1/4$ it is minimized at $u=q$, giving $q/4\ge25$. Otherwise its minimum is $2qy(1-2y)$. This exceeds $q/32$ if $1/32\le y<1/4$. In the remaining case $\sin(1/16)>1/32$ gives $πθ<1/16$, hence $y\ge πθ(1-1/1536)$ and $1-2y>15/16$. The minimum is then at least $2π\,qθ(1-1/1536)(15/16)$.

Let $r$ be the integer nearest $qφ$. The norm $(r-qφ)(r+q/φ)=r^2-rq-q^2$ is a nonzero integer, and $r+q/φ\le q\sqrt5+1/2$. Since $φ-1/φ=1$, $θ=|r-qφ|$, giving $qθ\ge1/(\sqrt5+1/200)$ for $q\ge100$.

The library's step is within one unit of $2^{64}/φ$, so through $q=2^{28}$ the lower bound on $qθ$ decreases by at most $q^2/2^{64}\le2^{-8}$. The test uses that smaller bound even for the ideal turn; it still clears the distance of dots 0 and 3. For larger $q$ on the grid with $n\le2^{52}$, $b\le2^{52}$ gives $q^2/(4b)\ge4$ independently of the angle. No claim about the grid beyond that count follows; see the [continued fractions of the stored step](../../proofs/turn.md).

Every bound is evaluated in binary64 intervals rounded outward, with the sine fenced by its alternating series. Run `cargo test --release --lib dots_zero_and_three_hold_the_golden_disk_closest_pair_at_every_count` from the repository root.

## Golden on the sphere: local spacing and regional counts

Keep the disk's golden longitude and send area share $(i+1/2)/n$ to
height $(2i+1)/n-1$ on the unit sphere. Use the `surface` field of
[`golden_lift::sample`](../../../src/experimental/golden_lift.rs),
not the [ball position](cover-readings.md#does-a-marked-golden-disk-keep-its-order-when-its-edge-fills-a-ball).

### Can latitude alone pick the nearest site?

**Use latitude to suggest gaps, not to decide the winner.** On the
3,001-site sphere, walking north from site zero, the nearest index gap
changes from 34 to 55 at site 377. The local estimate changes at 381.
At site zero it predicts 2 instead of 3.

[Hardin, Michaels & Saff, equations (7)–(8) and Propositions 2 and 5](https://arxiv.org/abs/1607.04590)
use an odd count $n$, the same half-step heights and an ideal golden
rotation. Centering the indices at the equator changes only the starting
longitude. At latitude $\lambda$, put $c=\cos\lambda$. The two local
lengths for gap $F_k$ are $2\pi c\varphi^{-k}$ along the parallel and
$2F_k/(nc)$ along the meridian. Replacing $F_k$ by $\varphi^k/\sqrt5$
puts the shortest estimated step at the nearest integer to
$\log(n\pi\sqrt5\,c^2)/(2\log\varphi)$. A chord, unlike this estimate,
uses the latitudes at **both** ends.

**Measured.** Keeping $F_k$ exact in the local estimate chose the same
gap as the approximation at every site. Against all chords of the
rounded `sample.surface` positions, that gap missed at 16 of 301 and
26 of 3,001 sites. Trying $F_{k-1}, F_k, F_{k+1}$ in both directions
where present covered every winner in those two runs. This is not a
pruning guarantee for another count or the lifted ball.
Replay `cargo test --locked --offline --features experimental --lib fibonacci_zones`.

The paper bounds covering radius relative to separation for both ideal
Fibonacci sites and radially projected icosahedral grids. That ratio
does not certify uniform area sampling. On a face at distance $a$ from
the origin, radial projection scales area at $x$ by $a/|x|^3$: the
projected grid is denser near vertices. For equal-area averages, do
not substitute that grid with equal weights on spacing evidence alone.

### Can we find the nearest index from a direction?

[Keinert et al.](https://doi.org/10.1145/2816795.2818131) give a
constant-time inverse for spherical Fibonacci sites. Here two successive
Fibonacci gaps give a longitude–height lattice. Choose the scale from the
query latitude, invert the two basis directions, and try the four corners
of its lattice cell. Discard indices outside the deal, then compare chords
to the **rounded** sites. The north-first formula uses the reflection of
`sample.surface`'s south-first height. Match that sign without reversing
the indices, and measure longitude from the same zero ray. In the chart
used here $F_k$ advances height by $2F_k/n$ and signed
longitude by $(-1)^{k-1}\varphi^{-k}$ turns.

**Checked, not a domain guarantee.** At 2, 3, 17, 301 and 3,001 sites,
every exhaustive chord minimizer at the sampled poles, nearby latitudes
and both sides of the longitude cut is in the four proposals. At 301
sites three constructed bisectors near the poles and cut each retain
both contenders within 64 binary64 epsilons of the minimum squared
chord; a small step to either side leaves one. Omitting the height
reflection at the south pole loses index zero. Keep this as a point-query
comparison, not a replacement for the [checked disk neighbours](fill-sizes.md#can-the-turn-supply-the-neighbours-without-searching):
the closest site to one direction does not identify all cuts of its cell.
Replay `cargo test --locked --offline --features experimental --lib inverse_fibonacci_contains`.

### How far off can a regional count be?

**Even the worst polar cap can understate the error.** On the ideal
midpoint heights, a horizontal cut rounds the expected count to the
nearest integer, with maximum error half a site. At 55 sites the tilted
hemisphere $3x+4z>0$ contains 29 instead of $27.5$. Its error $3/110$
in area units is a **lower** bound on the worst cap error.

Use open caps $w\cdot x>t$ with unit $w$, of area fraction $(1-t)/2$.
[Aistleitner, Brauchart & Dick, §2 and §5.2](https://arxiv.org/abs/1109.3265)
count their Lambert preimages. At $F_{10}=55$ their square points are
$(j/55,\{34j/55\})$, with height one minus twice the second coordinate.
Order them from south to north by $i=54-(34j\bmod55)$. Reflect longitude
and subtract $34/55$ turns to put the first point on the zero meridian.
Since $34^2\equiv1\bmod55$, longitude is now $34i/55$ turns modulo one.

| Change one input at a time | $z>0$ | $x>1/2$ | $3x+4z>0$ |
| --- | ---: | ---: | ---: |
| Paper lattice in that frame | 28 | 15 | 29 |
| Add $1/110$ to the second square coordinate | 27 | 15 | 29 |
| Keep that shift, use the golden turn word (`sample.surface`) | 27 | 14 | 29 |

The height shift puts site 27 on the equator, outside the open northern
hemisphere. The change in longitude moves site 24 out of $x>1/2$.
Replay `cargo test --locked --offline --features experimental --lib lambert_cap_counts`.

Do not copy the paper’s Corollary 18 to the shifted points. To transfer
an upper bound between equally sized spherical sets, match every site.
If each chord of the matching is at most $r$, a cap count on the new
set lies between the old counts at thresholds $t+r$ and $t-r$. Use
empty and full sets beyond the endpoints. The area fraction moves by at
most $r/2$, so the two worst errors differ by at most $r/2$. This needs
a bound on **every** displacement, not just the three sampled counts.

## Plastic on the ball: the pole pair changes

**Measured:**

| Dots | Pair | Difference | Turns off a whole turn | Radius | Height |
|---:|---|---:|---|---:|---:|
| 1,024 | (809, 988) | 179 | +0.1231, +0.0014 | 0.925 | −0.998 |
| 4,096 to 262,144 | (1439, 1618) | 179 | +0.1231, +0.0014 | 0.706 to 0.176 | −1.000 |

The 0.5323 is the fixed distance of dots 1439 and 1618. That pair first exists at 1,619 dots, so 1,024 is read by an earlier pair 179 apart, at 0.5626. The first turn misses a whole turn by .1231. Near the pole this costs little: the longitude term in the chord formula below is multiplied by both dots' distances from the axis.

Neither golden's constant figure nor plastic's requires a succession of different gaps. Each comes from the same two dots over the counts where it holds.

**Measured:** closest pairs of the indexed plastic ball in binary64, before the Lab rounds vertices. Height is the signed axial coordinate divided by the dot's radius. The first row reproduces the earlier measured pair. Each row has one attaining pair.

| Dots | Distance in spacings | Pair | Difference | Heights |
|---:|---:|---|---:|---|
| 262,144 | 0.53225648 | (1439, 1618) | 179 | −0.99964251, −0.99681833 |
| 1,048,576 | 0.32098112 | (1029685, 1041018) | 11333 | −0.99992734, −0.99989158 |
| 4,194,304 | 0.31069294 | (1470863, 1482196) | 11333 | +0.99987654, +0.99991230 |
| 8,388,608 | 0.31069294 | (1470863, 1482196) | 11333 | +0.99987654, +0.99991230 |

A pair 11,333 indices apart beats 0.5323 by the million-dot count. At four million the difference stays the same but both sites change; the closer pair is at the opposite pole. That pair remains closest at the eight-million count. These measurements do not give a limiting spacing. Replay from the repository root:

```sh
cargo test --release --lib plastic_pairs_at_large_counts -- --ignored --nocapture
```

## Supergolden on the ball: a carried difference that comes closer

**Measured:**

| Dots | Pair | Difference | Turns off a whole turn | Radius | Height |
|---:|---|---:|---|---:|---:|
| 1,024 | (799, 988) | 189 | −0.0400, −0.0070 | 0.921 | +0.983 |
| 4,096 | (3529, 3834) | 305 | +0.1100, −0.0008 | 0.952 | −0.998 |
| 16,384 | (15031, 16309) | 1278 | +0.0149, +0.0000 | 0.972 | −0.998 |
| 65,536 | (63232, 64510) | 1278 | +0.0149, +0.0000 | 0.988 | −1.000 |
| 262,144 | (166692, 167970) | 1278 | +0.0149, +0.0000 | 0.860 | +1.000 |

The difference that comes closer is 1278: as the count grows, more dots 1278 apart near a pole come into the deal, and their distance falls from 0.4343 to 0.1505.

**Proved.** The law's step carries 189 to 1278. In $x^3 = x^2 + 1$ the whole numbers $a_k = a_{k-1} + a_{k-3}$ run $88, 129, 189, 277, 406, 595, 872, 1278$. A difference $a_k$ turns by $a_k/ψ$ and $a_k/ψ^2$, which lie near $a_{k-1}$ and $a_{k-2}$. The real mode cancels from each offset. The other two modes are conjugates, each multiplied at each step by its own root of modulus $ψ^{-1/2}\approx0.826$; their sum need not shrink at that rate.

**Proved for the ideal deal.** Take $(i,j)=(15031,16309)$, so $j-i=1278$, and write $\{t\}$ for the fractional part. In units of $n^{-1/3}$ the radius of dot $k$ is $r_k=(k+1/2)^{1/3}$. Its unit direction has height $h_k=2\{k/ψ^2\}-1$, horizontal radius $s_k=\sqrt{1-h_k^2}$, and longitude $2πk/ψ$. The dot product of the two unit directions is therefore $h_i h_j+s_i s_j\cos(2π\cdot1278/ψ)$. The law of cosines gives this pair's distance $d$ in ball spacings, with no count left in the expression:

$$d^2=\frac{r_i^2+r_j^2-2r_i r_j\big(h_i h_j+s_i s_j\cos(2π\cdot1278/ψ)\big)}{(4π/3)^{2/3}}.$$

The expression gives **0.4343** to four decimals, beside **0.4343 measured** at 16,384 dots. That agreement is not bit equality: the Lab uses step words on the $2^{64}$ circle and draws rounded vertices. Nor does the identity prove the pair closest. It explains why the height return matters here: the longitude term is multiplied by $s_i s_j$, small near the pole but zero only at a pole. For the ideal turn the last offset is $1278/ψ^2-595\approx .00003434$, printed as +0.0000 for the dealt gap.

Supersilver loses the same way. Dots 0 and 1, at the centre, held 0.5787 at 1,024 and 4,096: a figure that only happened to hold. Pole pairs then attain it: a difference of 1041 at height −0.970, then 3196 at +1.000. 1041 is one step of $x^3 = 2x^2 + 1$ from 97, 214, 472.

**Measured:** at the four counts from 4,096 through 262,144 the first dot of each listed closest pair on the ball has height over radius of at least 0.96 in magnitude. That holds for plastic, supergolden, supersilver and crystal. The larger indexed-plastic replay above finds the same pole concentration with a smaller spacing.

## The discriminant order is an observation

Among the laws with a complex pair, ordered by the size of the discriminant (23, 31, 59), the ball's pairs at 262,144 dots are 0.532, 0.151 and 0.459. That is not the same order: supersilver keeps more than supergolden. At 1,024 dots they are 0.563, 0.657 and 0.579, the reverse ranking of the distances at 262,144. Crystal (49) is dealt by climb rather than by index and golden (5) is measured on another chart. No law is chosen by this order.
