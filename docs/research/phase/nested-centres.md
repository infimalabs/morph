# Can the cells themselves deal the dots?

A [golden split](#a-golden-split-on-the-square) generates points and preserves every centre. A [binary split in the ball](#keeping-each-old-centre-when-the-ball-splits) also preserves every centre, yet the largest empty space grows in units of the mean spacing. Both are controls for the [crystal](#why-the-crystal-is-different), whose earlier dots move when the count changes. A [cubic dealt in the order of its hidden reading](#a-cubic-dealt-in-the-order-of-its-hidden-reading) keeps every dot on a disk or a cylinder with nothing counted, and pays for it with a closer pair than golden's.

## A golden split on the square

**Yes on a square or cube.** A golden split keeps every old centre in place and puts a smaller copy of the whole deal in a corner. It needs no coordinate from the order of arrival. It also draws straight rows. Removing order does not remove sheets.

**Test.** Fix the frame. Ask for a finite list of cell shapes, each with a marked point, a rule that partitions each shape into copies from that list at one common scale $s<1$, and a single similarity taking every marked cell at one level onto a marked cell at the next. The image is a subset, not all the new cells. Keeping the marks in their old places as well is a second test. The cells that generate the marks need not be their nearest-point cells.

**Construction and proof.** Start with a long interval of length one. Write $L=1$, $S=1/\varphi$ and $s=\varphi^{-3}$. Read each word at the next scale:

$$L\longrightarrow LSLSL,\qquad S\longrightarrow LSL.$$

Indeed $s(3L+2S)=L$ and $s(2L+S)=S$. Reflection in the parent midpoint exchanges the children on either side and fixes the middle child, so its midpoint is the old mark. Starting with the marked unit interval, this argument applies to every parent at every level; induction retains every previous midpoint. Equal totals alone do not suffice: replace `LSLSL` by `LLSSL` and the parent midpoint is no longer a child midpoint. Take products on two axes: four labelled rectangles suffice, and $x\mapsto sx$ copies the entire previous partition into the first long-by-long child. Use three axes for a cube: eight boxes, the same proof. Cutting boxes by a round wall loses this proof: even a single patch of the unit sphere would have radius $s$ in the copy, not one.

**Measured on the closed unit square.** The split gives 21 and then 89 intervals per side. Compare the same number of golden turns with arrival. Both distances are in spacings $1/\sqrt N$, not the [two hexagonal units](cover-readings.md#two-coordinates-on-a-flat-sheet). The hole is the farthest corner over all nearest-point cells clipped to the square, edges included. The split buys a smaller hole at the cost of a slightly closer pair.

| Dots | Split pair | Golden pair | Split hole | Golden hole |
|---:|---:|---:|---:|---:|
| 441 | .946784 | .952025 | .827520 | 1.251903 |
| 7,921 | .947238 | .951593 | .827916 | 1.045620 |

**Checks.** The [replay](../../../src/experimental/fill/tests/bands/split.rs) adds lengths and checks twice the old and new midpoints in `ring::Golden` before placing a dot. No two shorts meet, so with current long length $l$ the closest centres are $\varphi l/2$ apart. Every point lies within $l/\sqrt2$ of its box centre, attained at the outer corner. The replay checks both formulas against the floating readings.

**A local frame, proved.** With null points $X(p)$ normalized by $X(p)\cdot X(q)=-|p-q|^2/2$, the flat cut $2X(x)\cdot(X(q)-X(p))$ is just

$$|x-p|^2-|x-q|^2=2(x-p)\cdot(q-p)-|q-p|^2.$$

Writing all three points in one child frame multiplies the local expression by $s^2$ to recover the parent's. The sign therefore needs neither the global translation nor the extra coordinates. This is an exact scaling identity, not a rounding guarantee. Construct local differences before rounding: subtracting already coincident floating positions cannot restore a cut.

## Why the crystal is different

**Proved for flat shares.** Write the three real readings of an address as $(u,u+r,u+h)$, choosing the whole turn so $0\le u<1$. Multiplication by a unit with readings $(a,b,c)$ gives

$$u'=\{au\},\qquad r'=br+(b-a)u,\qquad h'=ch+(c-a)u.$$

Removing a whole turn afterwards changes neither difference. Removing one *before* multiplication changes the result unless the unit is rational: even the two representatives zero and one of the same turn give different turns for nonintegral $a$. Fixing the representative saves a rule but not a similarity. The second share is shifted reach divided by strip width. The last is midpoint rank after sorting by climb, not scaled climb. Neither changes the first share. Away from a wrap the first coordinate has slope $a$ in turn alone, while the second has turn slope $(b-a)/W'$ at target width $W'$. Those two rows cannot be orthogonal unless $a=b$. That forces a rational unit by degree three, hence $\pm1$, and neither contracts the turn.

**Measured in the ball.** Mark each clipped nearest-point cell by its dot. All **512 of 512** and **4,096 of 4,096** shapes differ, allowing rotations, reflection and scaling. Use the distances from the mark to the nearest two flat faces whose perpendicular feet lie inside those faces. Divide both by the cell's farthest distance from the mark. The smallest maximum-coordinate differences were $1.389\times10^{-4}$ and $1.830\times10^{-5}$, against a tolerance of $10^{-10}$. Equal signatures would not prove equal shapes.

For a neighbour step $v$ the foot is $v/2$ from the mark. It lies inside the ball by convexity and passes a competing step $w$ when $v\cdot w<|w|^2$. Only shorter steps can interfere. The replay checks that twice every cell's farthest distance is below the three-spacing search radius, so no missing step can cut that cell.

**Proved for exact marked shapes, not a fixed tolerance.** Their number is unbounded. Each cell with an open patch on the shell has a spherical face of radius one. A similarity between two such cells must preserve that radius, hence also the mark's distance from the sphere centre. Those distances are all different: their cubes are the midpoint ranks.

It remains to see why the shell needs arbitrarily many cells. In the ideal crystal the [reach and climb lattice](cover-readings.md#which-parts-of-a-two-clock-cover-belong-together) has area seven. In rectangles of sides proportional to $W=\sqrt{7N}$ its count is area divided by seven plus $O(W)$, by the boundary tiles. Hence the first $N$ climbs span $W+O(1)$ and replacing normalized climb by rank costs $O(1/W)$. Turns in each such rectangle become uniform: translate the integer labels by $(1,0)$. Only $O(W)$ terms of each turn wave change at the boundary, but the sum is multiplied by $\exp(2\pi i k t_1)\ne1$ for every nonzero integer $k$. Thus the mean tends to zero.

The three shares fill every open box eventually, so by continuity and compactness the largest hole in the ball tends to zero. Each shell patch has diameter at most twice that hole. Finitely many such shrinking patches cannot cover the sphere. This argument concerns ideal arithmetic, not an extrapolation of the two measured gaps.

```sh
cargo test --release --features experimental --lib crystal_cells_and_a_golden_split -- --ignored --nocapture
```

## Keeping each old centre when the ball splits

**Result.** The centres stay put, even between complete levels. The holes grow in spacings. This happens already at the centre of the ball, without looking at a pole.

**Rule.** Start at one third along each share. Halve one axis at a time, cycling through longitude, height and volume. The old point goes to the half that contains it. In that half its local third along the split axis changes from one to two or two to one. For the other half try two rules:

- **Inherit:** copy the survivor's new local coordinates into the empty half.
- **Reset:** start the empty half at one third on all axes.

**Proved.** In the split coordinate the survivor is at $p/3$ with $p=1$ or $2$. Its old half has index $p-1$, and $(p-1+(3-p)/3)/2=p/3$. Inherit and Reset change only the seed of the vacant half. The first arrival uses the parent seed; the second fills that vacant half without moving the first. At subsequent even totals $2q$, both children have $q$ arrivals. At $2q+1$, the even child count is assigned to the left by [`IntegerWeights`](../../../src/split/integer.rs) with equal weights and ties to even: the pair is $(q,q+1)$ if $q$ is even and $(q+1,q)$ otherwise. Thus the transitions from $2q$ to $2q+1$ to $2q+2$ increment one child at a time. Induct on the new total: recurse in only the incremented child, whose total is smaller, and retain all old positions. This holds at intermediate totals, not just at $2^d$, when every depth-$d$ box has exactly one mark. Recentring the survivor at its child's midpoint would place an old $1/3$ at $1/4$ on the very first split.

After three cuts down each branch the unmarked share boxes are cubes at half scale again. The ball chart preserves their volume fractions, not their shapes. At $N=m^3$, $m$ a power of two, the shell numbered $j>0$ from zero has two spherical faces with ratio of radii $(j/(j+1))^{1/3}$. Similarity preserves that ratio. Already these shells require at least $m-1$ shapes. These are the **assigned boxes after placement**, not the nearest-point cells.

Every axis has been halved $\log_2 m$ times at a complete cube level. The first volume slab $[0,1/m]$ contains one mark per box, each at its local $1/3$ or $2/3$. All other slabs begin at $1/m$ or higher. Hence the least volume share is between $1/(3m)$ and $2/(3m)$. In the unit-ball chart the radius is the cube root of that share, so the central hole in units of the spacing $(4\pi/(3N))^{1/3}$ is at least

$$\left(\frac{m^2}{4\pi}\right)^{1/3}.$$

It is at most $2^{1/3}$ times that lower bound, so the central hole grows on the scale $m^{2/3}$ in spacings, even as it shrinks in absolute length. The largest hole is at least this large. Bounded holes in spacings would require a volume share of order $1/N$ or smaller. Changing between these two seed rules cannot do that.

**Measured.** Each entry is **closest pair / crowded centres / largest hole**. Distances use the spacing above. A centre counts once if a neighbour is less than three quarters of a spacing away. The [replay](../../../src/experimental/fill/tests/bands/halves.rs) places all three deals through the same ball chart and measures holes with `ball_radii`. Crystal is dealt afresh each time.

| Dots | Inherit | Reset | Crystal |
|---:|---:|---:|---:|
| 511 | 0.223 / 503 / 2.742 | 0.151 / 476 / 2.742 | 0.662 / 6 / 1.101 |
| 512 | 0.223 / 504 / 2.743 | 0.151 / 477 / 2.743 | 0.728 / 2 / 1.105 |
| 513 | 0.223 / 505 / 2.745 | 0.151 / 478 / 2.745 | 0.728 / 2 / 1.110 |
| 768 | 0.255 / 712 / 3.140 | 0.173 / 694 / 3.140 | 0.665 / 2 / 1.080 |
| 1,024 | 0.281 / 992 / 3.456 | 0.190 / 969 / 3.456 | 0.624 / 2 / 1.091 |
| 4,095 | 0.218 / 4,063 / 3.966 | 0.144 / 3,901 / 3.967 | 0.468 / 8 / 1.118 |
| 4,096 | 0.218 / 4,064 / 3.967 | 0.144 / 3,902 / 3.968 | 0.468 / 8 / 1.118 |
| 4,097 | 0.218 / 4,065 / 3.967 | 0.144 / 3,903 / 3.968 | 0.468 / 8 / 1.118 |
| 6,144 | 0.175 / 5,296 / 4.541 | 0.117 / 5,514 / 4.541 | 0.433 / 11 / 1.103 |
| 8,192 | 0.193 / 7,648 / 4.998 | 0.129 / 7,837 / 4.998 | 0.411 / 13 / 1.099 |

Reset brings the closest pair nearer at every count. It reduces crowding at 768 but increases it at 6,144. Neither split matches crystal on any of the three figures. With fixed centres a hole cannot grow in absolute length; the spacing used to measure it shrinks.

The replay stops at depth 13. It forms each share as an integer divided by three times a power of two, rounding once to binary64. At every listed count it recovers leaf membership from the rounded shares, checks the budgets and compares every previously placed centre bit for bit.

```sh
cargo test --release --features experimental --lib keeping_each_centre_at_a_binary_split -- --ignored --nocapture
```

## Does stratifying the square keep disk points apart?

**No for either tested seed.** The job is to increase the closest
distance on the [Lab disk](../../../viz/docs/sources.md#fixed-plastic-disk).
Use golden if the count is known and points may move; use fixed plastic
if every old position must stay. The challenger had to beat the relevant
distance on both sides of 4,096 (4,095 and 4,097), with both seeds.
It lost to both and crowded more centres at all three counts.
**For fixed arrivals and a smaller hole instead, the choice reverses.**
At 4,096 the two seeds left holes of 1.165 and 1.153 spacings against
plastic’s 1.304, but their closest pairs were only .090 and .075
against .704. Golden left a hole of 1.060 with no crowded centre.
Both comparisons held on either side. This says nothing about
integration error.

[Christensen, Kensler and Kilpatrick, §6](https://research.pixar.com/docs/2018.Others.CKK.pdf)
and [supplement §1.3](https://research.pixar.com/docs/2018.Others.CKK_suppl.pdf)
give the progressive multi-jittered construction. At each doubling to
$2^m$ samples, every $2^j$ by $2^{m-j}$ grid must have one point per
rectangle. The [comparison](../../../viz/src/scene/lab/pmj.rs) uses
SplitMix64 seeds 1 and 2, 32 bits per coordinate, random side choices
and no best-candidate search. It continues the same sequence past 4,096.
Turn $u$ and radius $\sqrt v$ preserve uniform area, not distances:
turns .001 and .999 meet across the seam, and at zero radius all turns
coincide. Both sphere poles likewise discard longitude.

Golden computes each point directly but moves the first when the second
arrives. Fixed plastic scans adjacent rows and reserves $N+16$ records
of four integer coefficients and two coordinates. The challenger appends
without moving old points, but generating a fresh prefix requires its
predecessors. The replay stores eight bytes per square sample and
$(m+1)2^m$ occupancy bytes during a doubling, even to add just one
point. These costs exclude the common drawing and measurement arrays.

Run `cargo test --locked --offline --release -p morph-viz --lib progressive_disk_spacing -- --ignored --nocapture`.
It prints attempted sample pairs, then the closest distance, largest
closed-disk hole (both in spacings $\sqrt{\pi/N}$) and count of drawn
centres with a neighbour strictly within .75 spacings. An isolated close
pair marks two centres, not one.

## What does one more point cost in separation?

**Inherit halves the closest distance just after every complete cube.**
In the flat unit cube, if $m$ is a power of two and $m^3<N\le(2m)^3$,
the gap is $1/(2m)$. At a complete level every box has the same local
thirds: Inherit flips the split coordinate for both children. The next
complete grid therefore has pitch $1/(2m)$ and contains the entire
prefix. The first new point is already that far from its parent along
one axis. At 512 points the gap is $1/8$; at 513 it is $1/16$. This is
before mapping to a ball.

Compare only the **minimum Euclidean distance**, without wrapping.
Reject any change to an old label's coordinate bits, even if another
label takes its place. At two points Reset already loses to Inherit
($1/3$ versus $1/2$). At 64 and 1,024 each split loses to both
[counted plastic constructions](../../../src/cover.rs). The latter
switch order and both move point zero: its last share is $1/(2N)$.

On the unit disk take the first two plastic turns as angle in turns and
squared radius, starting at index zero. At two points their gap is
$1/\rho$ against one for [fixed plastic](#a-cubic-dealt-in-the-order-of-its-hidden-reading),
where $\rho^3=\rho+1$ and $\rho>1$.
Halton (reverse the base 2 and 3 digits of indices starting at one into
fractions, in that order) ties one, then loses at three: $2/3$ against
$1/\sqrt{\rho}$. Golden beats all three at two but moves point zero
as soon as the count changes. Keep fixed plastic if those early gaps
matter and a batch is affordable. No new layout is needed.

Golden and the indexed plastic turns take constant work and space per
lookup. Halton and the binary splits need no table either, but walk the
digits or tree in logarithmic time. Fixed plastic enumerates bounded
rows in linear time and keeps the vector for constant-time lookup.
The complex pair needs a count-specific strip reduction, then a
constant-space walk; without a saved table, reaching index $i$ from
the start takes $i+1$ steps.

[Replay](../../../src/experimental/fill/tests/bands/halves.rs) counts
2–65, then 127, 511–513 and 1,023–1,025 without retuning. Each row
compares with the previous count by index and prints gaps in units of
$\sqrt{\pi/N}$ (turns, fixed, Halton, golden) and $N^{-1/3}$
(Inherit, Reset, powers, complex). The samples do not rank other counts
or measure the largest hole.

```sh
cargo test --locked --offline --features experimental --lib closest_pairs_with_and_without_an_append_constraint -- --nocapture
```

## A cubic dealt in the order of its hidden reading

**Result.** A cubic can deal a disk with nothing counted and no dot ever moved. At the eleven counts below, golden has a larger closest pair on both shapes and a smaller hole in the disk than either such cubic. Keeping old dots in place sometimes beats the direct plastic disk on separation, even with plastic itself.

**How a cubic is dealt at its rests. Cited.** [`cover::rests`](../../../src/cover.rs) takes the rests "in the order turn, reaches, climb". A dot is a whole number of the law read at each rest. "Its turn is the first reading modulo one", and "each other reading counts less the turn". For a cubic the first two readings place the dot, as turn and height, and the third orders the dots: they are "the whole numbers whose reaches each lie in a window `w` wide from half a unit below zero, in order of climb from zero". The width depends on the count: "`w` is the root of degree `D − 1` of `count` times the room one whole number takes". For the heptagon that is the strip "`√(7·count)` wide" of `cover::crystal`. "A height is a reach across the window", so a dot already dealt changes height when the count changes. Its third share is "the middle of the rank's slot", a counted coordinate.

**The deal measured here.** Fix a region in the plane of two readings and leave it alone: the closed unit disk, or the unit square. A dot is a whole number $a+bt+ct^2$ whose two placed readings fall in the region. Those readings are its coordinates as they stand. The third reading is hidden. Dots are dealt in increasing hidden reading from zero, so the first $N$ dots are the ones whose hidden reading lies in a window $[0,w]$. Dealing more widens $w$. No coordinate is divided by anything that depends on the count, and nothing is a rank.

Two laws were tried. The heptagon's law $t^3+t^2-2t-1$ has three real rests, and each was tried as the hidden one. Plastic's law $t^3=t+1$ has one real rest $\rho$ and a complex pair: the complex reading is the plane and $\rho$ is hidden.

**Why there is no plastic column at three real rests.** The discriminant of $t^3-t-1$ is $-23$. Its complex pair supplies two coordinates of one point, not two real rests. [`cover::real_rests`](../../../src/cover.rs) returns `None` for a complex root, and `cover::rests` takes real readings only. The same-law disk comparison for plastic therefore uses its direct placement with a fixed window. On the square the heptagon admits both readings: its control is `cover::crystal`, not plastic by powers.

**Proved. The hidden reading alone fixes the order.** The readings of a nonzero whole number multiply to a nonzero whole number; for plastic the product is the real reading times the squared size of the complex one. Two dealt dots differ by a whole number whose placed readings are no larger than the region allows. Two points of the disk are at most 2 apart, so the product of the heptagon's two placed differences is at most 2 in size, and the squared size of plastic's is at most 4. The hidden readings of two dots therefore differ by at least $1/2$ and $1/4$. In the square they differ by more than 1 and more than $1/2$. No two dots tie and no second key is needed.

**Proved. The closest pair has a floor set by the window.** The hidden readings of two dealt dots differ by at most $w$. For the heptagon $d^2=\Delta p^2+\Delta q^2\ge2|\Delta p\,\Delta q|\ge2/w$, and for plastic $d^2=|\Delta z|^2\ge1/w$. One whole number takes room 7 or $\sqrt{23}/2$ among its three readings, so each dot takes $7/w$ or $\sqrt{23}/(2w)$ of the plane. In spacings at that density the floors are $\sqrt{2/7}=.5345$ and $(2/\sqrt{23})^{1/2}=.6458$, the [same floors as the direct covers](cover-readings.md#what-if-the-other-roots-place-the-dot-without-a-chart).

**Proved. On the fixed plastic disk a new power takes every closest pair away at once.** For at least two dots let $u=\rho^k\le w<\rho^{k+1}$ and write $\beta$ for the upper complex root. Then

$$d^2=1/u,\qquad\text{every closest pair is }A,\ A+u.$$

Indeed $1$ is the first nonzero address by the norm bound. Zero and $u$ are present, at distance $|\beta^k|=1/\sqrt u$. Orient any equally short or shorter step by its positive hidden reading $h$. Its whole norm is at most $h/u\le w/u<\rho<2$, hence one. By the [positive unit check](flat/neighbours.md#plastic-a-shortest-return-has-small-algebraic-norm) it is a power of $\rho$. Its squared length $1/h$ forces $h\ge u$, leaving only $u$. Thus $1\le d^2w<\rho$; in spacings at the window's density the endpoints round to .6458 and .7433.

**Which dots tie?** Keep exactly the starts with hidden reading at most $w-u$ whose drawn place $z$ also satisfies $|z+\beta^k|\le1$. No dot belongs to two such pairs: the two ends would need a hidden span $2u>w$. At $w=u$ only the origin starts a pair. For example, the first 68 dots contain both the pair from zero and the translate from $\rho^5$ with step $\rho^{13}$. Dot 69 brings $\rho^{14}$ and leaves just the new pair from zero. These are ties in the exact plane, not necessarily after rounding the coordinates.

**Proved. Changing the window changes the scale.** The test dealer [`quasicrystal::cover`](../../../src/experimental/quasicrystal.rs) fixes the window at $[0,1)$, grows the radius and then zooms. Multiplying by $\rho^k$ widens that window to $[0,\rho^k)$ and shrinks lengths in the plane by $\rho^{k/2}$ while turning it. The open end excludes $\rho^k$. Before zooming, the direct disk has a pair at most $\sqrt\rho$ apart as soon as it has two dots: zero and $\rho^{-1}$ qualify, or the second dot is closer. The zoom divides lengths by at least the radius at bulk density, $\sqrt{N\sqrt{23}/(2\pi)}$. Thus even in spacings from the count, the direct pair is at most $\sqrt{2\rho/\sqrt{23}}$ (about .7433) in exact arithmetic.

**Proved. The heptagon's three choices are one deal.** The substitution $t\mapsto t^2-2$ maps whole numbers to whole numbers and carries each rest to the next. Reading a number at the next rest is reading its image at this one. With the placed pair taken in that cyclic order after the hidden rest, the three choices deal the same points in the same order. Exchanging the two placed readings mirrors the picture. The replay prints the same figures for all three.

**Measured in the disk.** Each entry is **closest pair / largest hole** in spacings $\sqrt{\pi/N}$, taken from the count. The hole is the farthest point of the closed disk from every dot. Golden is [`cover::golden`](../../../src/cover.rs) with its counted share as area. The heptagon column stands for all three hidden rests.

| Dots | Heptagon | Plastic | Golden | Plastic, window fixed |
|---:|---:|---:|---:|---:|
| 1,000 | 0.6535 / 1.2003 | 0.7031 / 1.3181 | 0.8723 / 0.9962 | 0.7433 / 1.1856 |
| 2,000 | 0.5818 / 1.1717 | 0.6521 / 1.2219 | 0.8723 / 1.0159 | 0.7433 / 1.2515 |
| 3,000 | 0.7125 / 1.1789 | 0.6939 / 1.3394 | 0.8723 / 1.0045 | 0.7433 / 1.1282 |
| 5,000 | 0.6179 / 1.2078 | 0.6763 / 1.3587 | 0.8723 / 1.0221 | 0.7433 / 1.2695 |
| 7,000 | 0.6239 / 1.2929 | 0.6952 / 1.3467 | 0.8723 / 0.9980 | 0.7433 / 1.1902 |
| 10,000 | 0.6254 / 1.3006 | 0.7220 / 1.3135 | 0.8723 / 1.0449 | 0.7433 / 1.2516 |
| 20,000 | 0.6358 / 1.2080 | 0.6696 / 1.3331 | 0.8723 / 1.0037 | 0.7433 / 1.3217 |
| 30,000 | 0.7787 / 1.4086 | 0.7126 / 1.4786 | 0.8723 / 1.0491 | 0.7433 / 1.3167 |
| 50,000 | 0.6408 / 1.4080 | 0.6944 / 1.3838 | 0.8723 / 1.0007 | 0.7433 / 1.3399 |
| 70,000 | 0.7292 / 1.3668 | 0.7139 / 1.4278 | 0.8723 / 1.0515 | 0.7432 / 1.3489 |
| 100,000 | 0.6170 / 1.3261 | 0.7413 / 1.3326 | 0.8723 / 1.0054 | 0.7433 / 1.3465 |

**Measured against the fixed window.** At all eleven listed counts, keeping plastic's dots still gives a smaller pair than zooming them. The heptagon with fixed dots beats that control at 30,000 (.7787 against .7433), but leaves a larger hole (1.4086 against 1.3167).

Over **every** count from 1,000 to 100,000 the heptagon's pair runs from .5352, at 34,885 dots, to .8530, at 1,704. Plastic's runs from .6447, at 1,114, to .7441, at 2,604. The latter exceeds even the direct disk's upper bound. There is no contradiction: the count gives density $N/\pi$, not the growing window's $2w/\sqrt{23}$, because the rim cuts through the pattern. Against the window itself the least $d^2w$ was 1.0026 times its floor for the heptagon and 1.0000 times for plastic.

Multiplying by $\rho$ turns and shrinks plastic's plane without changing its shape. No heptagon unit except $\pm1$ scales both placed axes alike. Equal magnitudes would give two equal readings of its square, making the square rational by degree three. A rational unit is $\pm1$, and here the square is positive. Both axes can stretch: hide the middle rest of $t$ and the two placed factors have magnitudes about 1.247 and 1.802. It is their inequality that rules out a similarity.

**Turn and height.** Take the unit square instead, both placed readings in $[0,1)$, the first as the turn and the second as the height. **Proved.** Adding one to a whole number adds one to each real reading and the point $(1,0)$ to plastic's complex reading. Plastic's square therefore closes round the turn with the height unchanged: it is a cylinder as dealt. The heptagon's does not close, because a step round the turn also lifts the height by one. The deal at the rests avoids that by counting the height less the turn, and the same can be done here. It shears the picture and the floor falls. With $r=q-p$ the distance is $d^2=\Delta p^2+\Delta r^2$ while $|\Delta p(\Delta p+\Delta r)|\ge1/w$. The form $x^2+xy$ is at most $(1+\sqrt2)/2$ in size on the unit circle, so $d^2w\ge2(\sqrt2-1)$: .3440 spacings in place of .5345.

**Measured on the closed unit square** with the instrument and the spacings $1/\sqrt N$ of the [golden split](#a-golden-split-on-the-square). No row is wrapped round the turn. Golden is its turn and its counted order. The heptagon at its rests is the first two shares of `cover::crystal`, dealt afresh at each count.

| Dots | Heptagon | Heptagon, height less the turn | Plastic | Golden | Heptagon at its rests |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.7199 / 1.2316 | 0.7690 / 1.2758 | 0.7101 / 1.4876 | 0.9456 / 1.2475 | 0.7768 / 1.3324 |
| 2,000 | 0.6927 / 1.2599 | 0.4462 / 1.5150 | 0.6587 / 1.2635 | 0.9613 / 1.3827 | 0.6215 / 1.2990 |
| 3,000 | 0.6072 / 1.2016 | 0.5464 / 1.2822 | 0.7009 / 1.4129 | 0.9511 / 1.1068 | 0.7036 / 1.2704 |
| 5,000 | 0.5635 / 1.1502 | 0.5028 / 1.2525 | 0.6830 / 1.2071 | 0.9672 / 1.0134 | 0.8051 / 1.3033 |
| 7,000 | 0.6667 / 1.1830 | 0.4724 / 1.4820 | 0.7022 / 1.4017 | 0.9460 / 1.0444 | 0.5826 / 1.2043 |
| 10,000 | 0.7969 / 1.3658 | 0.5646 / 1.5082 | 0.7292 / 1.2551 | 0.9816 / 1.3720 | 0.6412 / 1.1853 |
| 20,000 | 0.7183 / 1.1892 | 0.7984 / 1.2780 | 0.6763 / 1.2962 | 0.9492 / 1.1122 | 0.6910 / 1.2795 |
| 30,000 | 0.5990 / 1.2470 | 0.3780 / 1.3618 | 0.7197 / 1.4052 | 0.9902 / 1.2157 | 0.6152 / 1.2288 |
| 50,000 | 0.6382 / 1.2800 | 0.4881 / 1.7581 | 0.7014 / 1.4636 | 0.9471 / 1.0684 | 0.5702 / 1.2056 |
| 70,000 | 0.6622 / 1.3198 | 0.5775 / 1.3361 | 0.7210 / 1.2947 | 0.9856 / 1.4786 | 0.6049 / 1.2010 |
| 100,000 | 0.7915 / 1.5449 | 0.6902 / 1.4384 | 0.6506 / 1.1438 | 0.9546 / 1.0832 | 0.6536 / 1.2842 |

Over every count from 1,000 to 100,000 the pair runs from .5353 to .8397 for the heptagon, from .3448 to .8806 with the height less the turn, and from .6458 to .7437 for plastic. Against the window the least $d^2w$ was 1.0026, 1.0043 and 1.0000 times its floor. The heptagon's greatest and least pairs fall at consecutive counts, 11,104 and 11,105, and at 24,949 and 24,950 with the height less the turn: one new dot lands beside an old one.

**Reading.** Among the cubics that keep every dot fixed, plastic has the largest minimum separation over the count sweep on both shapes. Its square also closes round the turn without a shear. At the eleven listed counts golden's pair is larger on both shapes. Golden's hole is smaller than plastic's at all eleven in the disk and eight on the square; plastic's is smaller at 2,000, 10,000 and 70,000 on the square.

**Same law on the square.** Against the unsheared heptagon, the heptagon at its rests has the larger pair at four of eleven counts and the smaller hole at five. Against the heptagon with height less the turn, the corresponding counts are nine and eight. The latter comparison keeps the seam closed in both pictures. Only the deal at the rests moves earlier dots.

**Checks.** The [replay](../../../src/experimental/fill/tests/bands/kept.rs) reads the heptagon with `ring::Heptagon` at the rests from `cover::real_rests`, and plastic's hidden reading with `ring::Plastic`. It measures pairs with `closest_pair` and disk holes with `fill::Radii`. It sorts on the hidden reading and nothing else; the count only says where to stop. For each of seven deals it asserts that neighbours in that order differ by more than the gap proved above, and that the first 1,000 of 100,000 dots are bit for bit the 1,000 dealt alone.

For the fixed disk, [`quasicrystal::plastic_disk(n)`](../../../src/experimental/quasicrystal.rs) gives the first `n` addresses and their places without zoom. This is the plastic column, not “Plastic, window fixed”. The library orders the dots with 80 fractional bits. To decide the rim, it compares the whole norm with the whole part of the hidden reading: the norm is that reading times the squared distance to zero. Only the displayed place needs floating point.

**Limits.** The heptagon and square replays search a box of coefficients and sort. Plastic’s disk needs only adjacent rows of coefficients to put the dots in order. Neither is a walk from each dot to the next as at the rests. The square is measured flat: wrapping it onto a sphere by turn and height keeps areas but not distances near the poles, and that is not measured.

```sh
cargo test --release --features experimental --lib a_hidden_reading_deals_a_disk_without_moving_a_dot -- --ignored --nocapture
```

### Evenly spaced rows on the fixed disk

**Proved for the rows; counts measured.** A tick multiplies an address by $\rho$: the hidden reading grows by $\rho$ and the drawn dot turns and moves in by $1/\sqrt\rho$. Three identities of $\rho$ put later ticks of one address on a straight line with it, at equal steps:

$$\rho^7-1=2\rho^4,\qquad \rho^{14}-1=4\rho^9,\qquad \rho^{28}-1=8D,\quad D=\rho^9(5+8\rho+6\rho^2)=58+102\rho+77\rho^2 .$$

The drawn place is linear in the address, so each line is a straight row of drawn dots before rounding. Every whole address on a row is dealt, because the disk and the window are both convex. A tick keeps the norm, so a mark whose norm differs from the start's is on no tick of the start.

| Ticks from start $A$ to end | Step | Marks that are ticks of $A$ | Norm of each mark over the norm of $A$ | Drawn step over the start's distance from the centre |
|---:|---|---|---|---:|
| 7 | $\rho^4A$ | the half is tick 5 | 1, 1, 1 | $\rho^{-2}\approx0.570$ |
| 14 | $\rho^9A$ | three quarters is tick 13 | 1, 7, 5, 1, 1 | $\rho^{-9/2}\approx0.282$ |
| 28 | $DA$ | none inside | 1, 253, 373, 391, 337, 241, 133, 43, 1 | about 0.123 |

On the fourteen-tick row the quarter and the half are dots of two other clocks: their norms are seven and five times the start's. The norms are $1+t(t-3)(t-4)$ at quarter $t$ and $1+t(t-8)(5t-41)$ at eighth $t$. The second is one again only at $t=41/5$, one fortieth of the row beyond its end.

**Which dots start a row.** The deal is in the order of the hidden reading, and the end's reading is $\rho^n$ times the start's while its dot lies nearer the centre. So the starts are exactly the first nonzero dots of the deal, as many as the table says. A tick can be undone in whole numbers, so the other two places of a row of three are cuts as well: a nonzero dot is an end exactly when it lies within $\rho^{-7/2}\approx0.374$ of the centre, and a middle exactly when it lies within $\rho^{-5/2}\approx0.495$ and its reading is at most the window's over $\rho^2$. On the rows of three and five, an address whose entries share a factor $g$ has $g$ whole steps to each mark.

| Dots | Rows of three (7 ticks) | Rows of five (14) | Rows of nine (28) |
|---:|---:|---:|---:|
| 1,024 | 143 | 21 | 0 |
| 4,096 | 573 | 80 | 1 |
| 16,384 | 2,293 | 322 | 6 |
| 65,536 | 9,154 | 1,276 | 26 |
| 131,072 | not counted | not counted | 52 |

At 65,536 the measured shares of nonzero dots starting rows are 0.139681, 0.019471 and 0.000397, against limits $\rho^{-7}\approx0.139681$, $\rho^{-14}\approx0.019511$ and $\rho^{-28}\approx0.000381$.

**Proved.** Let $B(w)$ count nonzero addresses in the unit disk with hidden reading in $[0,w]$. For a row spanning $n$ ticks the end is nearer the centre, so the exact number of starts is $B(w/\rho^n)$. To count $B(w)$, choose an integer $k$ with $\rho^k\le w^{2/3}<\rho^{k+1}$. Multiplication by $\rho^{-k}$ permutes the lattice. It sends the cylinder to one of radius $\rho^{k/2}$ and height $w/\rho^k$, both within fixed factors of $w^{1/3}$, without changing its volume $\pi w$.

Tile space by translates of one bounded fundamental cell, one per lattice point. The union for points in the new cylinder differs from the cylinder only within one cell diameter of its sides and ends. That layer has volume $O(w^{2/3})$. Each cell has volume $\sqrt{23}/2$ as above, and omitting zero costs one point. Thus $B(w)=2\pi w/\sqrt{23}+O(w^{2/3})$, and $B(w/\rho^n)/B(w)\to\rho^{-n}$ for each fixed span.

Tick and deal index are different numbers. From the address 1, which is dealt second, the row of three holds deal indices 1, 6 and 9, counted from zero. The row of five holds 1, 19, 35, 53 and 68. The row of nine holds 1, 431, 860, 1290, 1724, 2156, 2588, 3017 and 3448.

**Nine dots or forty-one.** $5+8\rho+6\rho^2$ has norm five, and multiplying by $D$ sends exactly one line of addresses to zero modulo five, the multiples of $(3,2,1)$. A start on that line with no common factor has a step divisible by five, so its row of nine holds 41 dots. Of the 52 starts at 131,072 only $(6,9,7)$ is on it. Its fortieths are $\rho^{27}$. It is dealt at index 41 and its tick 28 at 103,969. One fortieth further lies $(14397,25265,19072)$, dealt at 106,565, with the same norm 25 and on no tick of $(6,9,7)$. The two are [the two classes of volume 25](../../math/plastic/volumes.md#which-volumes-occur): $(6,9,7)(5+8\rho+6\rho^2)=5\rho^{18}$, and the far one is $\rho^{17}(5+8\rho+6\rho^2)^2$. The far one would be a tick of the first only if the cube of $5+8\rho+6\rho^2$ were divisible by five, and it is not.

**Can a row give a closest pair?** No. Two successive equal steps would share a dot, impossible for the [closest pairs](#a-cubic-dealt-in-the-order-of-its-hidden-reading). This also excludes the finer whole divisions, including the fortieths. It says nothing about which dot is nearest to one particular site. For closest pair and largest hole, [golden wins at every measured count](../../../viz/docs/sources.md#fixed-plastic-disk).

**How many dots belong to a closest pair?** Unlike the row fractions, the answer has no single limit. With $u$ the last power admitted, it is

$$2(1-u/w)+O(w^{-1/3}).$$

Before checking the translated rim there are $1+B(w-u)$ starts, including zero. Translation can lose only starts within $d=1/\sqrt u$ of the rim. Disks of radius $d/2$ about those starts have disjoint interiors and fit in an annulus of area $O(d)$, so at most $O(1/d)$ starts are lost. Apply the cylinder count above to both heights, with error $O(1+(w-u)^{2/3})$ even when the shorter window is tiny. Double the surviving starts and divide by $1+B(w)$. The error is uniform across the reset: the fraction tends to zero at powers and to $2(1-1/\rho)$, about 49%, just before the next power. For those last prefixes take the open upper end, which removes just the one arriving dot.

The [replay](../../../src/experimental/quasicrystal/tests/chords.rs) checks every norm and tick mark on every dealt address at the four counts. It checks that the starts come first and that each row holds every whole address in increasing deal order. It checks the line modulo five on all 125 residues. No product exceeds $2^{100}$, inside the 127 bits used. It also checks every pair through 256 dots, comparing squared distances by whole norms rather than rounded places.

```sh
cargo test --release --features experimental --lib quasicrystal::tests::chords
```

## A cut that separates every crowded pair in the ball

**Result.** Keep the unit ball still and deal by one hidden reading, as for the disk above. Cut the list into two equal counts (the second gets the odd dot). For each of the three laws and every count from 1,000 through 100,000, every pair closer than 0.75 of a **parent** spacing straddles that cut. The proof needs one number from each child: the range of its hidden readings. The measurements below check those ranges. They do not establish a count limit beyond the sweep.

This does not make the three laws stop trading places. The one with the best closest pair changed **12 times** across those counts. Nor does a change in the closest pair mean that any old dot moved.

**The rule.** Use the same readings as the [direct balls](spiral.md). Write a whole address as $(w,z,h)$: a hidden real reading, the complex plane and the real axis. Hide the growing root for $t^4=t+1$ and the smaller positive root for the two Salem laws. Keep $|z|^2+h^2\le1$ and take the first $N$ addresses in increasing $w$ from zero. Nothing is scaled. The zoom rule instead keeps $0\le w<1$, takes the nearest $N$ places to zero and scales them together.

**Proved for every slice.** Subtract two distinct addresses of the same law. Multiplication by the difference on the integer power basis has integer determinant. It is nonzero because multiplication by a nonzero field element is invertible. In the four conjugate readings its absolute value is $|\Delta w|\,|\Delta z|^2|\Delta h|\ge1$. With $d$ the unscaled Euclidean distance, the three numbers $|\Delta z|^2/2,|\Delta z|^2/2,|\Delta h|^2$ sum to $d^2$. By arithmetic–geometric mean their product is at most $(d^2/3)^3$. Thus in any hidden interval of width $W$,

$$1\le W|\Delta z|^2|\Delta h|\le 2W(d^2/3)^{3/2},
\qquad d^3 W\ge C=3\sqrt3/2.$$

**Skip comparisons within a child if $r^3 W\le C$.** The bound excludes every link strictly shorter than $r$. Even a tie at the limit is impossible here. Equality would require norm $\pm1$ and $|\Delta z|^2=2|\Delta h|^2$, so $\Delta w\,(\Delta h)^3=\pm1/2$. But products of algebraic integers are algebraic integers, and a rational one must be an integer. This strictness gives no margin for rounding. If the width test fails, keep checking that child. Pairs across the cut still need checking.

Splitting the **window** in half raises the guaranteed distance by $\sqrt[3]2$ but need not balance counts. To split by **count**, take $m=\lfloor N/2\rfloor$ and test $w_{m-1}-w_0$ and $w_{N-1}-w_m$ separately (zero-based, $N\ge2$). Children interleave in the ball; neither is a spatial half. A child keeps the address and adds its starting offset to its local index to recover the parent index. Repeat with new widths at each cut. A guarantee at 0.75 of the parent spacing need not hold at 0.75 of a child's spacing.

**Six quartic dots already defeat the half-width shortcut.** At $r=0.85$ the width limit is about 4.23. Half the parent width is about 4.12, but the two triples span about 4.53 and 2.71. Only the second passes. In the first, dots 0 and 2 are about 0.847 apart. Such a miss requires a difference of norm magnitude one: a norm of at least two would double the bound on $d^3W$ and make half the parent width safe for that pair.

**Proved for a prefix starting at zero.** Its closest pair is zero and the nearest nonzero dot to zero. Orient a pair by increasing $w$. Its difference is a whole address in the same hidden interval. If shorter than the nearest radius, it lies in the unit ball and must already be present, a contradiction. Thus a single running minimum of radius gives every prefix's separation. For any one such short displacement, all links of that displacement are translations: keep precisely the starts whose translated addresses remain in both the ball and the window. Subtract the displacement to reverse the map. This argument does not assume that an arbitrary child contains zero.

**Measured.** Put $s=(4\pi/(3N))^{1/3}$ and $r=0.75s$. The last column is the largest width test above, over all 99,001 counts. Pair is in units of $s$. The norm ratio uses the actual hidden width of the parent, not a width inferred from the count.

| Fixed ball | Least pair (count) | Greatest pair (count) | Counts leading | Least $d^3W/C$ | Largest child test |
|---|---:|---:|---:|---:|---:|
| Quartic | .676689 (4,316) | .943708 (13,107) | 53,146 | 1.000433 | .691510 |
| Salem-507 | .613604 (3,815) | .817817 (100,000) | 5,923 | 1.003296 | .927006 |
| Salem-275 | .678574 (4,184) | .851188 (50,995) | 39,932 | 1.000180 | .686308 |

**Matched counts.** Entries are closest pair / crowded centres / largest closed-ball hole / low span. Crowding counts centres with another strictly inside $0.75s$. Span is the least mean squared projection of unit links to the six nearest neighbours, including all links within a relative $10^{-8}$ of the sixth squared distance. Take sorted index $\lfloor N/10\rfloor$ across all centres. Zero means the links lie in a plane. The crystal has the smallest hole at all three counts, even when its low span is almost zero. A sheet is not by itself a failure of coverage.

| Deal | 4,096 | 16,384 | 100,000 |
|---|---|---|---|
| Crystal | .468 / 8 / 1.118 / .1449 | .365 / 16 / 1.149 / .0035 | .404 / 33 / 1.224 / .0010 |
| Quartic fixed | .732 / 1,052 / 1.263 / .0344 | .696 / 764 / 1.272 / .0490 | .708 / 22,890 / 1.267 / .0643 |
| Quartic zoom | .821 / 0 / 1.246 / .1138 | .821 / 0 / 1.248 / .1138 | .821 / 0 / 1.284 / .1138 |
| Salem-507 fixed | .628 / 536 / 1.317 / .1582 | .653 / 1,342 / 1.293 / .0838 | .818 / 0 / 1.331 / .1638 |
| Salem-507 zoom | .832 / 0 / 1.259 / .1579 | .832 / 0 / 1.287 / .1579 | .832 / 0 / 1.335 / .1579 |
| Salem-275 fixed | .832 / 0 / 1.297 / .1143 | .711 / 3,424 / 1.381 / .1356 | .728 / 9,500 / 1.299 / .0611 |
| Salem-275 zoom | .848 / 0 / 1.223 / .0933 | .848 / 0 / 1.305 / .0933 | .848 / 0 / 1.267 / .0933 |

**Checks and precision.** The [enumeration](../../../src/experimental/quasicrystal/tests.rs) bounds each coefficient by mapping a unit interval times the ball through a row of the inverse reading matrix. It pads each end by $10^{-8}$ and sorts within each interval. Since $d\le2$, distinct hidden readings differ by at least $C/8$. Readings use binary64. Within $10^{-8}$ of unit squared radius the replay requires the Salem identity $P(t)P(1/t)=1$, checked in whole numbers by reduction on $1,t+1/t$. Such an address has plane radius one and nonzero axis and lies outside. These are numerical measurements, not a certified enumeration for arbitrary sizes.

The [replay](../../../src/experimental/fill/tests/bands/directions/span/fixed.rs) compares the first 1,000 readings bit for bit with the larger deal. At the three table counts it independently checks the running minimum against neighbouring boxes and tests every crowded link against the cut. Neither the search nor the ordering gives random access by index.

```sh
cargo test --locked --offline --features experimental --lib halving_the_window_by_count
cargo test --release --features experimental --lib three_fixed_balls_by_hidden_reading -- --ignored --nocapture
```

## Two plastic steps give seven

**Proved.** To multiply a heptagon address by its generator, one can use just **two plastic steps**, an exchange and a sign. This works on every whole address, with no extra label. It is a different operation from alternating plastic with its transpose, which gives golden squared.

Start with the coefficients of $1,t,t^2$ in that order. Plastic sends $(a,b,c)$ to $(c,a+c,b)$. Take two steps and exchange the last two outputs:

$$P^2(a,b,c)=(b,b+c,a+c),\qquad B(a,b,c)=(b,a+c,b+c).$$

The result is symmetric. Its characteristic polynomial is $x^3-x^2-2x+1$, the law of fourteen. Negate the outputs for seven. With $H(a,b,c)=(c,a+2c,b-c)$ the heptagon step, the exact instructions are

$$F(a,b,c)=(a+c,-b,c),\qquad -BF=FH,\qquad F^{-1}(x,y,z)=(x-z,-y,z).$$

Indeed both routes give $(b,-a-2c,b-c)$. Enter with $F$ and leave with $F^{-1}$. **Repeat the signed exchange every two steps**, not just once at the end. This is not a claim that the plastic and heptagon rings coincide.

The exchange and sign preserve ordinary coefficient length, so $(P^2)^{\mathsf T}P^2=B^2$. The three singular values of **unmodified** $P^2$ are therefore the absolute values of the three heptagon readings. None is one. For example $(1,0,0)$ keeps its length in two steps but is not a singular direction: the squared-length matrix takes it to $(1,0,1)$. The change of basis $F$ is integral but not an isometry. Nothing here identifies distances on the disk and in the ball.

**The odd polygons.** This is part of the same delay rule $t^d=1+t$ for every $d\ge2$. Write $n=2d+1$. In $d-1$ steps the coefficient $x_0$ reaches the last place. Each other $x_j$ has returned once as $x_j(t^{j-1}+t^j)$. In the cyclic input order $z=(x_1,\ldots,x_{d-1},x_0)$ the outputs are therefore $z_i+z_{i-1}$ for $1\le i\le d$, taking $z_0=0$. Reverse those outputs to get a symmetric matrix $T$. For $d=3$, restoring the original coordinate order gives $B$.

Take $\theta=k\pi/n$ for $k=1,\ldots,d$ and $z_i=\sin(2i\theta)$. Then

$$(Tz)_i=2\cos\theta\sin((n-2i)\theta)=(-1)^{k+1}2\cos\theta\, z_i.$$

These $d$ distinct eigenvalues account for every direction. Thus the singular values before any exchanges are $2\cos(k\pi/n)$. For the signed fold $-T$ the readings are exactly $2\cos(2j\pi/n)$: take $j=k/2$ for even $k$ and $(n-k)/2$ for odd $k$.

At ten registers this gives **all** the nonconstant readings of the twenty-one, not just its six primitive ones. The ten split as one from three, three from seven and six from [twenty-one](twenty-one.md). Applying the factors $x+1$ and $x^3+x^2-2x-1$ to the signed fold kills the first four and retains the last six with changed scales. This filter loses information. It does not choose a window or guarantee spacing.

### Keeping all ten registers

**Proved.** Keep the readings of three and seven as well as the six new readings of twenty-one. Then no information need be lost. But the parts cannot be chosen independently: exactly one in **189** combinations of offsets fits back into whole registers.

Here is the change of basis. In the cyclic input order above, number the registers from 1 to 10. The signed fold $S=-T$ joins consecutive positions of the path

$$10,\ 1,\ 9,\ 2,\ 8,\ 3,\ 7,\ 4,\ 6,\ 5$$

with weight $-1$, and adds $-1$ on the last diagonal. Starting at $e=e_{10}$, each $S^j e$ for $0\le j<10$ reaches one new position with coefficient $(-1)^j$. So these columns are triangular in path order with diagonal entries $\pm1$. Starting at the far end, subtract each column times the signed coefficient left there. This expresses any whole address uniquely as $p(S)e$ with $\deg p<10$ and whole coefficients.

Write $g=x^3+x^2-2x-1$ and let $L$ be the [sixth-degree law of the twenty-one](twenty-one.md#the-law-and-its-six-readings). The ten eigenvalues above give the characteristic polynomial $(x+1)gL$. Split $p$ into

$$a=p(-1),\qquad b=p\bmod g,\qquad r=p\bmod L.$$

One signed fold now negates $a$, takes the heptagon step on $b$, and multiplies $r$ by $x$ modulo $L$. No root finding is needed.

**Joining.** Seek $p=r+LD$ with $\deg D<4$. Since $L(-1)=7$, $L\bmod g=3(2-x^2)$ and $(1+x)(2-x^2)=1-g$, two tests are necessary:

$$a-r(-1)\equiv0\pmod7,\qquad b-(r\bmod g)\equiv0\pmod3$$

with the second test on all three coefficients. They suffice. Set

$$A=\frac{a-r(-1)}7,\qquad B=(1+x)\frac{b-(r\bmod g)}3\bmod g,\qquad D=B+(A-B(-1))g.$$

Indeed $g(-1)=1$, so $D(-1)=A$ and $D\bmod g=B$. This recovers the only possible $p$: any difference would be divisible by the three distinct monic irreducible factors and have degree below ten.

The four remainders in the tests vary independently as $a,b$ vary at fixed $r$. Hence the index is $7\cdot3^3=189$. The least positive multiplier that lets **every** $r$ stand alone with $a=b=0$ is only **21**: the two tests suffice after multiplication by 21, and $r=1$ requires both primes. Neither number is the physical dilation of the ball. This split keeps the coefficient history; the choice of three displayed readings and a window comes afterwards.

The [whole-number replay](../../../src/experimental/polynomial/golden.rs) checks the basis determinant, reconstruction and the three moves on a basis and a signed sum, all 189 offsets, and the first 21 multipliers. Run `cargo test --features experimental --lib experimental::polynomial::golden`.

## Four golden steps and fifteen labels

**Proved for whole addresses.** There is a way to make the golden move repeat inside the crystal. Alternate the transpose of the coefficient move $C$ with $C$ itself, in that order. For plastic this pair is two golden steps on the first two coordinates and the identity on the third. For seven and fourteen it is **four** golden steps and one fixed coordinate, after a change of coordinates. The smallest index of a whole lattice on which that change needs no fractions is **15**, not one. A single label from 0 to 14 recovers everything between its points.

**The three moves.** Write the law as $t^d=\sum_{j<d} q_j t^j$ with $q_0=\pm1$. In ascending power order put $m=x_{d-1}$. The forward move has $y_0=q_0m$ and $y_j=x_{j-1}+q_jm$ for $j>0$. To undo it, recover $m=q_0y_0$ and subtract $q_jm$ from each remaining output. The transpose does something else: shift the inputs left and append $\sum q_j x_j$. For all three cubics, start at 1. The inverse followed by the forward step returns 1, two forward steps give $t^2$, and the transpose followed by the forward step gives the feedback column multiplied by $q_0$.

**The change of coordinates.** Put $s=-1$ for seven or $+1$ for fourteen, so the column is $(-s,2,s)$. Given $(a,b,c)$ set

$$A=-sa,\qquad u=2b+sc,\qquad h=-sb+2c.$$

One pair $M=CC^{\mathsf T}$ sends $(A,u,h)$ to $(A+u,5A+6u,h)$. Now measure in fifteenths, keeping the numerators

$$X=5A+u,\qquad Y=3u,\qquad Z=3h.$$

The pair sends $(X,Y)$ to $(2X+3Y,3X+5Y)$, exactly $G^4$ for golden's $G(x,y)=(y,x+y)$, and leaves $Z$ alone. Run it backwards with $(5X-3Y,2Y-3X)$. Recover the original address by

$$15(a,b,c)=\big(-s(3X-Y),\ 2Y-sZ,\ sY+2Z\big).$$

Keep just the three floor quotients by 15 and the label $r=X\bmod15$. The three remainders are $(r,3r,6sr)$ reduced modulo 15, since $h-2su=-5sb$. This works for negative inputs too. The next label is $11r\bmod15$. Five labels stay put (the multiples of three) and the other ten exchange in pairs. For example, seven's $(0,0,-1)$ has label 1 and goes to $(1,2,-2)$ with label 11. No choice of nearest plane enters the split.

**Why fifteen is necessary.** Every label occurs by varying $c$ alone. Label zero gives whole golden coordinates $(X,Y,Z)/15$, and the reverse formula takes every such whole triple to a whole address. To rule out an easier basis, consider the positive square root $K$ of $M$. On the moving plane it equals $(M+I)/3$ since $G^4+I=3G^2$; on the fixed line it is the identity. Equivalently, replace four golden steps by two in the recipe above. This is the positive root because the three eigenvalues are positive and the eigenspaces are those of the symmetric matrix $M$.

Its last output is $c+s(5A+4u)/15$. The numerator of the increment is congruent to $4sr$ modulo 15, so **only** label zero can have a whole output. Conversely $K$ preserves label zero by the two-step recipe. Any sublattice admitting a basis with action $G^4\oplus1$ must also admit $G^2\oplus1$ for $K$ in that basis, by the same polynomial on the plane and line. It therefore lies inside label zero. The index 15 is forced, even though separating the plane and line alone costs only five ($u=h=0\bmod5$). For plastic no label is needed, as the [delayed step](#the-same-move-with-one-more-delay) shows.

**After projection.** Identifying addresses that differ by a whole turn forgets $a$. The fixed integer $h$ and the label modulo five survive, but the label modulo three does not. Changing $a$ by one changes the next $(b,c)$ by $-s(2,s)$. Thus the pair is not a motion of the plotted dots. A fixed coefficient does not give a physical dilation like the [round enlargement of the twenty-one](twenty-one.md).

Replay `cargo test --features experimental --lib experimental::polynomial::golden` for both directions of the feedback rule on the seven laws below, the distinction between the three moves, and the signed reconstruction and action on all fifteen classes.

## The same move with one more delay

**Proved on whole addresses.** Golden is already a part of the heptagon move, but not as a root. Write the coefficients of $1,t,\ldots,t^{d-1}$ as a column, constant first. Let $A_d$ be multiplication by $t$ for $t^d=1+t$. One move shifts the coefficients up one place; the last feeds both the constant and linear places. Thus

$$A_2(a,b)=(b,a+b),\qquad A_3(a,b,c)=(c,a+c,b),\qquad A_4(a,b,c,e)=(e,a+e,b,c).$$

These are golden, plastic and the direct quartic. To pass from one to the next, append a register, **exchange the last two inputs**, then run the old move on the first $d$ inputs and leave the last alone. In symbols $A_{d+1}=(A_d\oplus1)P$, with $P$ that exchange. The old final input waits one more step before feeding back. Run the old move backwards and exchange again to undo it.

For the heptagon follow plastic by the single shear $S(a,b,c)=(a,b+a,c-a)$. Indeed

$$S A_3(a,b,c)=(c,a+2c,b-c),$$

exactly multiplication by $t$ with $t^3=1+2t-t^2$. This gives a construction from golden by a delay and a shear, with no fractions or lost registers. For fourteen use $-t$ instead of $t$: if $D$ alternates signs starting with plus, its move is $-D(S A_3)D$. This is an actual change of generator in the same ring. It need not give the same order in a window.

**One feedback rule covers the other folds.** For $t^d=\sum_{j<d}q_j t^j$ take the output $y=A_d x$. Replace $y_0$ by $q_0 y_0$ and add $(q_j-[j=1])$ times the **old** $y_0$ to each $y_j$ for $j>0$. Only the returning coefficient changed. Where $q_0=\pm1$ this is reversible over the whole numbers. For the two Salem laws the feedback columns are $(-1,1,1,1)$ and $(-1,3,-3,3)$. Unlike just dropping a register, this construction retains all four readings.

**Where golden reappears in length.** Give the coefficient column its ordinary Euclidean length. Write $G=A_2$ and $P=A_3$. The exchange cancels against its transpose, and $G$ is symmetric. Thus

$$PP^{\mathsf T}=G^2\oplus 1,\qquad A_d A_d^{\mathsf T}=G^2\oplus I_{d-2}.$$

Alternating the transpose move and the forward move really does give two golden steps and leaves the remaining coordinates alone. The transpose is **not** the inverse. The single-step singular values are $\varphi$, $1/\varphi$ and $d-2$ ones. For plastic the input plane of stretch is the first and last register and the output plane is the first two. It is not the same plane on the next step.

The heptagon has **twice the logarithmic stretch**. For any of the feedback columns above put $v=(q_1,\ldots,q_{d-1})$ and $k=\|v\|$. Move the last input $b$ to the front, calling the others $a$. The output is $(q_0 b,a+bv)$. Directions perpendicular to $v$ in the tail pass unchanged. Along $v$ and the returning register the two columns have Gram matrix

$$\begin{pmatrix}1+k^2&k\\ k&1\end{pmatrix}.$$

Its determinant is one and trace $2+k^2$. So the extreme stretches are $\lambda,1/\lambda$ with $\lambda-1/\lambda=k$. Golden, plastic and the direct quartic have $k=1$. Seven and fourteen have $v=(2,\mp1)$, so $k=\sqrt5$ and $\lambda=(3+\sqrt5)/2=\varphi^2$. Their worst one-step stretch agrees although their chosen directions differ. The Salem columns instead give $k=\sqrt3$ and $3\sqrt3$.

This uses the **power basis**, not the positions in a chart. A different nonorthogonal basis can change the stretches. Plastic's real eigenvalue $\rho>1$ rules out any positive definite length preserved by the whole move: a real eigenvector would have to keep its length and multiply it by $\rho$. In the reading coordinates the other two dimensions turn and shrink together by $1/\sqrt\rho$, since the product of the three roots is one. On that plane alone, removing the shrink leaves a rotation.

**Where an actual turn appears.** For $t^d=t+1$ with $d\ge2$, there is exactly one positive root: none through 1 and the difference increases thereafter to infinity. For odd $d$ a negative root $-y$ would require $1+y^d=y$, impossible for $y>0$. For even $d$ it requires $y^d+y=1$, with exactly one solution. The remaining roots form $(d-1)/2$ or $(d-2)/2$ conjugate pairs respectively. So adding one register alternately adds a turning plane in place of the negative axis, then gives the negative axis back. Golden has no such plane and plastic has the first. This change in the readings happens even though the coefficient stretches stay the same.

There is a different, lossy route from Salem-275 to golden. Divide its law by $t^2$ and fold the reciprocal pair to $u=t+1/t$. Then $u^2-3u+1=0$, so $u-1$ satisfies golden's law. For Salem-507 the same fold gives $u^2-u-3=0$ instead. This identifies $t$ with $1/t$ and forgets which way the axis stretches. It does not identify the two solid deals.

**What does not collapse.** The delay and shear factor one step, not its powers with the intervening exchanges erased. No nonzero rational linear projection can turn every heptagon step into a golden or plastic step. Such a projection would intertwine their matrices. Its image would be killed by the heptagon polynomial and also by the target polynomial, which are coprime (the quadratic and both cubics are irreducible by the rational root test). Bézout's identity then kills the image. The [crystal's reduction modulo a turn](rounding.md#what-a-unit-does) also forgets a whole translate: keep that representative if a later multiplication must be undone.

**What does carry through.** For a direct placement with one hidden real reading, take the product over the other $d$ real dimensions, counting each complex reading twice. Give each real coordinate its square and each complex coordinate two copies of half its squared modulus. Their sum is $r^2$ for a displacement of length $r$. The same mean inequality gives

$$r^d W\ \ge\ d^{d/2}/2^p,$$

where $p$ is the number of shown complex pairs. This is 1 on golden's line, 1 on plastic's disk, 2 on the unsheared heptagon disk and $3\sqrt3/2$ on all three solids. Each halving of the hidden width raises the separation floor by $2^{1/d}$ in the original coordinates. That is the repeated guarantee. It is not a similarity of the clipped pieces, and applying a chart, a shear or a seam identification requires a new distance argument.

### Where the two plastic steps balance

**Proved.** On the three power coefficients, two plastic steps add **2** to the sum of squared edge lengths of the coordinate cube (one edge per direction) and **3** to the sum of squared face areas (one face per pair). Going backwards two steps exchanges 2 and 3. Together they give **5** on each, just what one heptagon step adds. The same balance holds at every grade with extra delays.

Write $A=A_d$. Let $B_j(M)$ be the sum of squares of all $j$-rowed minors of $M$, less $\binom dj$ for the identity. This measures the total change in squared volumes of the coordinate $j$-cells, not the [signed trace on blades](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) of $M$. By Cauchy–Binet,

$$\sum_j B_j(M)z^j=\det(I+zM^{\mathsf T}M)-(1+z)^d.$$

For one step with feedback $(\pm1,v)$ the two moving stretches above give $\|v\|^2 z(1+z)^{d-2}$. The multiplier is 1 for $A$, and 5 for either seven or fourteen with zeros appended to its feedback, $d\ge3$.

**Before the delay closes.** Let $S_d$ fix register 0 and reverse the rest. After $1\le m<d$ steps, $S_d A^m$ acts on registers $0,d-m,\ldots,d-1$ as the [odd-polygon fold](#two-plastic-steps-give-seven) on $\ell=m+1$ places: $1$ goes to $t^m$ before reversal, and $t^{d-m+i}$ to $t^i+t^{i+1}$ for $0\le i<m$. The remaining registers just reverse, $j\mapsto d-m-j$. At $m=d$ the return overlaps: $A^d=I+A$.

Up to row and column order the active block has ones on the diagonal and just below it. Its rows and columns form a path of $2\ell-1$ edges, one per nonzero entry. A nonzero determinant term picks disjoint edges. Two such terms on the same vertices would make a cycle, so each nonzero minor is $\pm1$. Choosing $j$ nonadjacent edges gives $\binom{2\ell-j}j$ choices (remove the $j-1$ required gaps). Hence

$$\det(I+z(A^m)^{\mathsf T}A^m)=(1+z)^{d-\ell}\sum_{j=0}^\ell\binom{2\ell-j}j z^j.$$

Complementary minors give $B_j(A^{-m})=B_{d-j}(A^m)$ since the determinant is $\pm1$. Add the excess polynomial to its reversal, counting a middle grade twice; scalar and full-volume excess vanish. For $m=2$ the excess is $(2z+3z^2)(1+z)^{d-3}$, so the paired sum at grade $j$ is $5B_j(A)$. This compares totals, not individual blades or chart distances. In particular the symmetric fourteen move $S_3 A_3^2$ still gives **2, 3**, not **5, 5**: the change to the power basis is not orthogonal.

For $m=1,2,3$ before closure the same expansion gives multipliers $2,5,9$ respectively (only $m=1$ for golden). No later run before closure fits one feedback step. For the paired sums $T_j$, the first two coefficients from each end give

$$T_1=m(m+3)/2,\qquad T_2-(d-2)T_1=\binom m4.$$

Indeed at $d=\ell$ take $2\ell-1,\binom{\ell+1}2$ and $\binom{2\ell-2}2,\binom{\ell+2}4$ before subtracting the identity twice. Each idle register adds $T_1$ to $T_2$. At five registers and four steps the interior sums are **14, 43, 43, 14**, one too many on each middle grade for any single feedback step.

**Can one real matrix match all the paired sums?** Before closure ($1\le m<d$), exactly through four ticks. Put $y=z/(1+z)$ and $u=y(1-y)$. Divide the active block's Gram polynomial above by $(1+z)^\ell$ to get $F_\ell(y)$. Reversal exchanges $y$ and $1-y$, so
$$1+\frac{\sum_j T_jz^j}{(1+z)^d}=F_\ell(y)+F_\ell(1-y)-1=\Gamma_m(u).$$

A matching matrix must have positive Gram eigenvalues (the top grade forces determinant $\pm1$). Symmetry pairs them as $s,1/s$ apart from ones. Each pair contributes $1+(s+1/s-2)u$. Conversely any product of at most $\lfloor d/2\rfloor$ factors $1+cu$, $c\ge0$, works: use diagonal stretches $\sqrt s,1/\sqrt s$ and leave spare axes alone. At four ticks $\Gamma_4=1+14u+u^2$ gives $c=7\pm4\sqrt3$. At five, $\Gamma_5=1+20u+5u^2-2u^3$ fails. The replay below finds a negative coefficient for every $5\le m\le62$ by removing the terms $z^i(1+z)^{\ell-2i}$ in ascending order.

For $\ell\ge64$ even monotonicity fails. Expanding the tridiagonal Gram determinant gives $F_0=F_1=1$ and $F_\ell=(1+y)F_{\ell-1}-y^2F_{\ell-2}$. Hence
$$F_\ell(2/3)=\tfrac23(4/3)^\ell+\tfrac13(1/3)^\ell,\qquad F_\ell(1/2)\le((3+\sqrt5)/4)^\ell<(131/100)^\ell,$$
since at $1/2$ the solution is a convex combination of powers of $(3\pm\sqrt5)/4$. Now $(400/393)^{64}>3$ and $F_\ell(1/3)>0$, so $\Gamma_m(2/9)>\Gamma_m(1/4)$.

**The fold as a history.** The constant coefficient of $t^{i+j}$ for $0\le i,j<d$ is one just at exponents $0,d$, zero elsewhere. So taking the constant coefficient of a product pairs the two columns by $S_d$. Write $g_w(k)$ for the top coefficient of $wt^{k+1}$, hence the constant of $wt^{k+2}$. Its [Hankel matrix](../../math/recurrences/rulers.md#the-hankel-volume) is therefore

$$H_w(k)=[g_w(k+i+j)]_{i,j=0}^{d-1}=S_d\,w(A)A^{k+2}.$$

Thus $\det H_w(k)=\det(S_d)\det(w(A))\det(A)^{k+2}$ and $H_{uv}(0)=H_u(0)H_1(0)^{-1}H_v(0)$. For plastic the five readings $0,1,0,1,1$ give exactly $H_1(0)=S_3 A_3^2$, fourteen, with determinant $-1$; negate the matrix for seven. For any monic law, taking the **top** coefficient of a product gives a pairing with zeros before the antidiagonal and ones on it, hence invertible over the integers but not generally orthogonal. For the history starting at $wt^k$ use that pairing in place of $S_d$ and exponent $k$ instead of $k+2$. Negative ticks require constant term $\pm1$.

Replay [the feedback signs, the real-matrix cutoff and the histories](../../../src/experimental/polynomial/golden.rs) with `cargo test --features experimental --lib golden::delay_fold`.

## Which squared lengths survive every step?

**Proved.** A direction that keeps its length for one step is not a length rule that works for every address. None of these seven moves preserves a positive definite squared length: each has a growing real eigenvector. But some keep a **signed** quadratic form, or reverse its sign. That works for every address and every step.

Write $A$ for multiplication by $t$ in the power basis. The two counts below are the dimensions of the symmetric solutions of $A^{\mathsf T}QA=Q$ and $A^{\mathsf T}QA=-Q$. Count over the rationals, or equivalently count independent whole matrices after clearing denominators. The greatest one-step stretch in the ordinary coefficient length is the positive $\lambda$ with $\lambda-1/\lambda=k$ [derived above](#the-same-move-with-one-more-delay). The last column gives a quantity whose **magnitude** survives the run.

| Law | $k$ | Kept | Flipped | What survives |
|---|---:|---:|---:|---|
| Golden, $t^2=t+1$ | 1 | 0 | 1 | Quadratic norm, sign alternates |
| Plastic, $t^3=t+1$ | 1 | 0 | 0 | Cubic norm |
| Direct quartic, $t^4=t+1$ | 1 | 0 | 0 | Quartic norm, sign alternates |
| Seven, $t^3=1+2t-t^2$ | $\sqrt5$ | 0 | 0 | Cubic norm |
| Fourteen, $t^3=-1+2t+t^2$ | $\sqrt5$ | 0 | 0 | Cubic norm, sign alternates |
| Salem, $t^4=-1+t+t^2+t^3$ | $\sqrt3$ | 2 | 0 | Trace form of signature $(3,1)$ |
| [Lehmer, degree ten](salem/exchange.md#what-is-exact) | $\sqrt7$ | 5 | 0 | Trace form of signature $(9,1)$ |

**Why reciprocals decide it.** Evaluate an address polynomial $p$ at every root. The roots are distinct, so these are independent complex coordinates. A quadratic monomial $p(r)p(s)$ picks up $rs$ on each step. Thus for sign $\epsilon$ there is one free coefficient per **unordered** pair with $s=\epsilon/r$, including a diagonal only if $r^2=\epsilon$. This complex count gives the rational dimension because the original linear equations have rational entries. For an irreducible law, one matching pair forces every root to have a partner: the law and its signed reciprocal share a root and so agree after making both monic. For a product of laws a form can instead ignore an entire factor.

The cubics have no rational root. Both quartics are irreducible modulo two: neither has a root there or is divisible by $t^2+t+1$. For Lehmer see [the degree-ten law and its five pairs](salem/exchange.md#what-is-exact). Comparing the coefficients in reverse order, with signs for $t\mapsto-1/t$, gives exactly the pairs in the table. The [integer replay](../../../src/polynomial.rs) eliminates the need to approximate any root. It counts factors $X-\epsilon$ in the law of the tensor square (ordered pairs) and in the law of the squared step (diagonal pairs). Add and halve to count each unordered pair once.

**Skipping steps cannot rescue the four empty rows.** If $(rs)^n=\pm1$, send $r$ to the growing positive root by a field automorphism of the splitting field. The image of $s$ must have reciprocal magnitude. For either cubic with three real roots this would force the third root to have magnitude one by the unit product. Plastic's other magnitudes are $1/\sqrt{\rho}$, not $1/\rho$. The direct quartic has positive root between 1 and $5/4$, negative root of magnitude below $3/4$, and a complex pair of magnitude above one by the unit product. None matches. For golden and the two Salem laws the only possible partner after this change is the other real root, so the original product was already $-1$ for golden or $1$ for Salem. Golden's flipped form is kept on every even step.

**Whole examples.** The norm here means $\prod_r p(r)$, the determinant of multiplication by $p$ on the whole power basis. Its degree is the degree of the law. It picks up $\prod_r r=\det A$ each step. Golden gives $a^2+ab-b^2$, signature $(1,1)$; double it for the whole matrix with rows $(2,1),(1,-2)$.

For either Salem law take $Q_{ij}=T_{|i-j|}$, with $T_j=\sum_r r^j$. The first rows from Newton sums are $(4,1,3,7)$ and $(10,-1,1,2,1,4,4,6,1,2)$ respectively. As in [the quartic's Lorentz form](salem/ladders.md#which-lorentz-screw-does-the-integer-rule-itself-carry), the quadratic value is $\sum_r p(r)p(1/r)$. The real pair gives twice a product, one positive and one negative direction. Each unit-circle pair gives twice a squared modulus, two positive directions. These signatures are exact for the examples, not a claim about every linear combination.

```sh
cargo test --lib reciprocal_pairs_count_the_kept_and_flipped_forms
```

## When the unstretched direction returns

**Proved.** In the power basis, a single step of each cubic has a singular value of one. Take ordinary powers and only plastic gets it back, just once. Alternate the transpose and the step instead and all three keep it at every pair of steps. These are lengths of **coefficient vectors**, not distances between dots.

| Move $M$ | Positive $n$ with a unit singular value of $M^n$ | Greatest stretch there |
|---|---|---|
| Plastic | 1, 3 | $\varphi$, then $1+\sqrt2$ |
| Seven, fourteen | 1 only | $\varphi^2$ |

A unit singular direction keeps its length and stays perpendicular to the images of all perpendicular directions. It need not stay put. Indeed $P^3=I+P$ for plastic, and

$$
(P^3)^{\mathsf T}P^3 =
\begin{pmatrix}2&1&2\\1&2&2\\2&2&3\end{pmatrix}.
$$

The input $(1,-1,0)$ goes to $(1,0,-1)$. The two other squared stretches have sum six and product one. That is where silver comes in: [one exchange of outputs](#one-swap-after-one-two-and-three-plastic-steps) turns the three steps into a silver step that holds this direction still. Even when there is **no** unit singular value, some directions keep their length by lying between stretch and contraction. None of the three ordinary moves has a nonzero vector fixed by any positive power: none of its roots has modulus one.

**Why the list ends.** Let $F(X)$ be the sum of squares of all entries. If the squared singular values of $X=M^n$ are $x,y,z$, then $xyz=1$ and

$$F(X)-F(X^{-1})=x+y+z-xy-yz-zx=(x-1)(y-1)(z-1).$$

So the test needs only whole numbers. For exponents 1 through 39 the [replay](../../../src/experimental/fill/tests/rings.rs) finds signs $0,-,0$ then all positive for plastic, and zero then all negative for seven and fourteen.

For the tail, take the matrix $V$ with rows $(1,t,t^2)$ at the three roots. It carries multiplication to a diagonal matrix. All roots have modulus below two, so $\|V\|_F<8$ in Frobenius norm. Its determinant has magnitude $\sqrt{23}$ or $7$ by the discriminant. The sum of squared magnitudes of all two-row minors is at most $\|V\|_F^4$ by the area bound on each row pair. Thus $\|V^{-1}\|_F<16$. For either sign the Frobenius norm of $M^{\pm n}$ is between $R_\pm^n$ and $128 R_\pm^n$, where $R_\pm$ is the largest modulus of a root or its reciprocal respectively. The lower bound comes from an eigenvector, the upper from the diagonal form.

For plastic $R_+/R_-=\sqrt\rho$ with $1.3<\rho<1.4$. For seven the roots lie in $(-1.9,-1.8),(-0.5,-0.4),(1.2,1.3)$ by substitution; fourteen negates them. Hence $R_-/R_+$ is the middle absolute root by the unit product, greater than $1.2$. Both $1.3^{20}$ and $1.2^{40}$ exceed 128. From step 40 onward the larger side therefore wins strictly.

**Keeping the plane instead.** Run $M^{\mathsf T}$ first, then $M$. Plastic gives $G^2$ on the first two registers and fixes the third. For seven put $s=-1$, for fourteen $s=1$. Write

$$M(a,b,c)=(-sc,a+2c,b+sc),\qquad u=2b+sc,\quad h=-sb+2c.$$

One pair of steps sends

$$ (a,u,h)\longmapsto(a-su,6u-5sa,h). $$

Thus the axis $(0,-s,2)$ stays fixed. Its perpendicular plane has whole basis $(1,0,0),(0,2,s)$, and on that basis the pair acts by

$$\begin{pmatrix}1&-5s\\-s&6\end{pmatrix}.$$

The determinant is one and the trace seven, giving stretches $\varphi^4,\varphi^{-4}$ on the plane because the original paired move is symmetric positive definite. Starting in the other order gives the conjugate $M^{-1}(MM^{\mathsf T})M$; the fixed direction there is $( -s,2,0 )$.

Splitting off the axis is not free. The two plane basis vectors and the fixed vector span only one address in five. Keep the full height $h$ to undo projection. The legal triples are exactly those with $h\equiv 2su\pmod5$, since

$$ (b,c)=((2u-sh)/5,(su+2h)/5). $$

At each height that condition selects one of five offsets of the plane lattice. Both the pair and its inverse keep $u$ modulo five. This is an exact repeatable split, not a claim that a clipped ball repeats its shape.

```sh
cargo test --release --features experimental --lib -- unit_stretch_returns the_alternating_crystal
```

## One swap after one, two and three plastic steps

**Proved on whole addresses.** Exchange the last two outputs of a plastic run. After one step the result is a golden step, after two the heptagon's with a sign, after three a silver step. Each is a symmetric whole matrix. The absolute values of its readings are the stretches of the plain run. Every whole address can be split for each and put back.

Write $P(a,b,c)=(c,a+c,b)$ for the step and $S(x,y,z)=(x,z,y)$ for the exchange.

$$SP(a,b,c)=(c,\ b,\ a+c),\qquad SP^2(a,b,c)=(b,\ a+c,\ b+c),\qquad SP^3(a,b,c)=(a+c,\ b+c,\ a+b+c).$$

| Steps | What the exchanged move is | Its law | Kept | Readings |
|---:|---|---|---|---|
| 1 | Golden's $G(a,c)=(c,a+c)$ on the first and last registers | $(x-1)(x^2-x-1)$ | $b$ | $1,\ \varphi,\ -1/\varphi$ |
| 2 | Fourteen's law on a symmetric basis; with every sign turned, seven's | $x^3-x^2-2x+1$ | nothing | $2\cos(\pi/7),\ -2\cos(2\pi/7),\ 2\cos(3\pi/7)$ |
| 3 | Multiplication of $(a+b)+c\sqrt2$ by $1+\sqrt2$ | $(x-1)(x^2-2x-1)$ | $a-b$ | $1,\ 1+\sqrt2,\ 1-\sqrt2$ |

**Why one exchange serves every count of steps.** $SP$ is symmetric, and $S$ is its own transpose and its own inverse, so $SP=P^{\mathsf T}S$. Carry $S$ through one step at a time: $SP^n=(P^{\mathsf T})^nS$, the transpose of $SP^n$. So $SP^n$ is symmetric for every $n$. Since $S$ keeps lengths,

$$(P^n)^{\mathsf T}P^n=(SP^n)^2 .$$

The stretches of $n$ plain steps are the sizes of the readings of $SP^n$, and $P^n$ has a unit stretch exactly when the law of $SP^n$ has the root $1$ or $-1$. By [the list above](#when-the-unstretched-direction-returns) that happens at one and three steps only. At four, $SP^4(a,b,c)=(b+c,\ a+b+c,\ a+b+2c)$ has the law $x^3-3x^2-x+1$, which is $-2$ at both.

**The second law's sign and basis.** $B=SP^2$ carries fourteen's law, and $-B$ seven's, $x^3+x^2-2x-1$. To read it as the heptagon's own step $H(a,b,c)=(c,a+2c,b-c)$, enter by $F(a,b,c)=(a+c,-b,c)$ and leave by $F^{-1}(x,y,z)=(x-z,-y,z)$: [$-BF=FH$](#two-plastic-steps-give-seven). Both are whole, so no address is lost and none needs a label.

**Silver's split.** Put

$$m=a+b,\qquad h=a-b,\qquad z=m+c\sqrt2 .$$

$SP^3$ sends $z$ to $(1+\sqrt2)z$ and keeps $h$: $(m,c,h)\mapsto(m+2c,\ m+c,\ h)$. Its inverse multiplies by $\sqrt2-1$: $(m,c,h)\mapsto(2c-m,\ m-c,\ h)$, which on the registers is $(x,y,z)\mapsto(z-y,\ z-x,\ x+y-z)$.

To put an address back take $a=(m+h)/2$ and $b=(m-h)/2$. Three whole numbers $(m,c,h)$ are an address exactly when $m$ and $h$ are alike in parity. So the addresses are one in two of the pairs of a silver number and a height, in two classes: $m$ and $h$ both even, or both odd. At each height the plane holds one of two offsets of $m$, and $c$ is free. The step adds $2c$ to $m$ and its inverse takes $m$ to $2c-m$. Neither changes the parity of $m$ or touches $h$, so both keep the rule and each class goes to itself. An odd address needs nothing more: $(1,0,0)$ is $z=1$ at height one, and goes to $(1,0,1)$, which is $z=1+\sqrt2$ at height one.

**Why plain plastic has no fixed direction there.** The kept direction of $SP^3$ is $(1,-1,0)$, the address with $z=0$ and $h=2$. $SP^3$ holds it still. $P^3=S\cdot SP^3$ then exchanges its last two entries and gives $(1,0,-1)$: the same length in another place. One step does the same to $(0,1,0)$, which $SP$ holds and $P$ sends to $(0,0,1)$. The exchange is what makes a direction that keeps its length into one that stays.

**Folding again, against taking more steps.** Repeat an exchanged move and its law repeats. $(SP)^k$ is $k$ golden steps with $b$ kept, $(SP^2)^k$ is $k$ steps of fourteen, and $(SP^3)^k$ multiplies $z$ by $(1+\sqrt2)^k$ with $h$ kept, at every $k$. Two folds are transposed steps after plain ones, $(SP^n)^2=(P^{\mathsf T})^nP^n$: for one step that is $G^2$ on the first and last registers, the [alternating move](#when-the-unstretched-direction-returns) taken in the other order. Six plain steps with just one exchange at the end give $SP^6(a,b,c)=(a+b+2c,\ a+2b+2c,\ 2a+2b+3c)$ with the law $x^3-6x^2+2x+1$, which is $-2$ at $1$ and $-8$ at $-1$: no unit stretch. Two folded triples have the law $(x-1)(x^2-6x+1)$ and the stretches $1$ and $(1+\sqrt2)^{\pm2}$.

**Coefficients, not the drawn cover.** Every length here is the ordinary length of the three coefficients. On the [drawn disk](#which-turn-follows-the-golden-stretch) each plastic step turns the disk and scales every distance by $1/\sqrt\rho$, so no nonzero distance survives unchanged at one step or at three. The exchange is not multiplication by any number of the ring, since it does not commute with the step: $SP(1,0,0)=(0,0,1)$ and $PS(1,0,0)=(0,1,0)$. It moves the dot of $(x,y,z)$ by $(z-y)(\alpha-\alpha^2)$. Golden and silver here are stretches of addresses. Nothing here says the drawn cover is spaced by them.

Which of these moves [keeps three ticks on a line](#which-fold-keeps-three-ticks-on-a-line) when repeated? Only the first.

The [replay](../../../src/experimental/polynomial/golden.rs) checks the symmetry of $SP^n$ for one to six steps. On all 125 addresses with entries from $-2$ to $2$ it checks the three moves, the inverse, the split and its rejoining, and that two folded triples are three transposed steps after three plain ones. It reads the same 125 triples as $(m,c,h)$ and checks that the silver step and its inverse keep an address an address and a triple of unlike parity not one. It checks on $(1,0,0)$ that six plain steps differ from two folded triples.

```sh
cargo test --features experimental --lib one_output_swap_gives_golden_seven_and_silver
```

### Which boundary does silver keep?

**Two silver folds keep the cone of right triangles.** One fold exchanges it with a second cone. This is a boundary in the **three whole registers**, not in the picture. It does not select a turn, a spacing or a better dealer.

**Proved.** Put $F=SP^3$ and use $m=a+b$, $h=a-b$ as above. Multiplication by $1+\sqrt2$ negates the norm $N=m^2-2c^2$ and leaves $h$ alone. Thus $F$ exchanges

$$Q=(h^2+N)/2=a^2+b^2-c^2,\qquad R=(h^2-N)/2=c^2-2ab.$$

Two folds preserve both values. In particular they keep a point on the same side of $Q=0$, or on it. The growing and shrinking directions $(1,1,\pm\sqrt2)$ lie on that boundary: any kept quadratic value on an eigenvector scales by the squared multiplier, so must vanish if the multiplier has magnitude other than one. The directions themselves are irrational. Yet **whole** points lie on this cone too:

$$M=F^2=\begin{pmatrix}2&1&2\\1&2&2\\2&2&3\end{pmatrix},\qquad
(1,0,1)\to(4,3,5)\to(21,20,29)\to(120,119,169).$$

**Cited convention.** In [Berggren's tree of primitive triples, §3](https://www.ejpam.com/ejpam/article/download/5323/1687#page=3), the middle matrix $A$ keeps the odd leg first. Our matrix is **$M=JA$**, where $J$ exchanges the two legs, not the last two registers. Indeed the rows of $A$ are $(1,2,2),(2,1,2),(2,2,3)$. The child agrees as a triangle, not as an ordered triple. Since $J$ commutes with $A$, the difference in leg order alternates. The displayed path starts at a degenerate seed, then follows this one branch, not the entire tree.

**Why silver?** Write $E(u,v)=(u^2-v^2,2uv,u^2+v^2)$. Expansion gives $AE(u,v)=E(2u+v,u)$. The middle child takes **one** silver step on the two parameters. Its three quadratic coordinates see the squared growth $3+2\sqrt2$. Exchanging the legs keeps $h$ instead of negating it, which is why the example stays at $a-b=1$.

**Which doubled folds keep a signed length?** For $j>0$, $(SP^j)^2$ is positive definite with determinant one. In eigenvector coordinates, a quadratic term can survive only if its two multipliers have product one. A square then requires multiplier one; a mixed term forces the third multiplier to be one. By [the unit stretch list](#when-the-unstretched-direction-returns) this leaves only $j=1,3$. In particular the doubled heptagon fold ($j=2$) keeps no nonzero quadratic form: the unsquared law $x^3-x^2-2x+1$ vanishes at neither sign of one. Conversely one golden fold negates $a^2+ac-c^2$ and keeps $b$, so two keep both. At silver the two independent terms are $N$ and $h^2$, and these exhaust the possibilities by the same product test.

**Is the Eisenstein weight forced? No.** Weight the fixed height by $w>0$. Every $(N+w^2h^2)/2$ is kept. Equal coefficient weights give $Q$; $w=\sqrt3$ gives $2(a^2-ab+b^2)-c^2$. With $\omega=e^{2\pi i/3}$ the positive part is $2|a+b\omega|^2$: indeed $a+b\omega=(1+\omega)(m-i\sqrt3 h)/2$. The same parity rule puts this point on the Eisenstein lattice. That does not turn silver multiplication into Eisenstein multiplication.

There is a reason to **choose** that lattice for a different move. Drop the addition in $P$ and the cycle $(a,b,c)\mapsto(c,a,b)$ multiplies $a+b\omega+c\omega^2$ by $\omega$. Modulo the common diagonal this is the [neutral cubic](../cameras/center-roots.md#what-the-neutral-cubic-can-generate): in representatives $(a,b,0)$ it sends $(a,b)$ to $(-b,a-b)$. The orbit of the first basis vector is the two basis vectors and the negative of their sum. Equal lengths for these three force a $120^\circ$ angle. But $P$ sends $(1,1,1)$ off the diagonal, so it does not even act on this quotient. Nor does plastic's trace or disk pick that metric: on $(a,b,0)$ the trace of the square is $3a^2+2b^2$, and the disk's basis $1,\alpha$ has unequal lengths $1,1/\sqrt\rho$.

The difference is testable. If $c^2=2(a^2-ab+b^2)$ then $c$ is even. The bracket is then even, impossible unless both $a,b$ are even. Halving repeatedly excludes every nonzero whole point. In $|a|,|b|\le40$, $|c|\le80$ the [integer replay](../../../src/experimental/polynomial/golden.rs) counts **0** against **624** for $Q=0$, including signs, multiples and zero legs but not the origin.

```sh
cargo test --features experimental --lib silver_fold
```

### Which fold keeps three ticks on a line?

**Proved.** Swap the last two outputs of every point in a picture and all lines and midpoints survive. For instance, plastic's $I+P^7=2P^5$ still holds with $S$ applied to all three terms. But **feed the exchanged outputs back** after each run of $j\ge1$ plastic steps and the only alignment left is golden. For $F_j=SP^j$ and a rational starting address, three distinct full states lie on a line exactly for $j=1$ at offsets $(0,2,3)$, up to translation and reordering, on every nonconstant orbit. Tick two is the midpoint. Silver keeps a direction, not a line of three distinct ticks. Neither fact ranks the spacing of a drawn cover.

**Two positive readings cannot agree.** Translate the first tick to zero and write the others as $0<m<n$. In a reading with multiplier $x$ and nonzero starting value, the fraction along the chord is

$$L(x)=\frac{x^m-1}{x^n-1}.$$

On the positive axis this is strictly decreasing, with the removable value $m/n$ at one. It is the share of the first $m$ terms in $1+x+\cdots+x^{n-1}$: increasing $x$ multiplies each later term by more than any earlier one.

For $j$ other than one and three, the [unit stretch test](#when-the-unstretched-direction-returns) and the [symmetric fold](#one-swap-after-one-two-and-three-plastic-steps) exclude both $1$ and $-1$ as roots. Since $\det F_j=-1$, the monic whole cubic has no rational root and is irreducible. All roots are real by symmetry and distinct by irreducibility. Exactly two are positive: the product is negative and the nonnegative entries rule out a negative trace. Every nonzero rational seed sees both. Otherwise its first three states would span at most a plane, giving a rational polynomial of degree at most two killing the seed, impossible since it is coprime to the cubic. So the two fractions differ.

**Golden and silver.** The zero seed is fixed for every run. The other fixed seeds are multiples of $(0,1,0)$ for $j=1$ or $(1,-1,0)$ for $j=3$. Off those lines the fixed component cancels in differences and both roots of the irreducible quadratic contribute. They are $1/r,-r$ with $r=1/\varphi$ or $\sqrt2-1$. Now $0<L(1/r)<r^{n-m}$. For odd $m$, $L(-r)>1$. For even $m$,

$$L(-r)\ge\frac{1-r^2}{1+r^3}\ge\frac12,$$

where the last bound is sharp at $r=1/\varphi$. This excludes silver ($r<1/2$) and leaves only $n-m=1$ for golden ($r^2<1/2$). At even $m\ge4$ the lower bound improves to $(1-r^4)/(1+r^5)>r$ since $r<2/3$. That leaves $m=2,n=3$. Indeed $I+F_1^3=2F_1^2$ by the first row of the table.

The [whole-address replay](../../../src/experimental/polynomial/golden.rs) checks both fixed lines, the difference between exchanging once and feeding back, and all pairs of offsets through 14 for four seeds and runs one through six. The proof, not the sample, covers longer runs and spans.

```sh
cargo test --features experimental --lib only_the_repeated_golden_fold_lines_up_three_ticks
```

## Which turn follows the golden stretch?

**Proved.** Plastic has two different turns. One is what remains of a step on the three coefficients when its stretch is removed. The other is what a dot on the [fixed disk](../../../viz/docs/sources.md#fixed-plastic-disk) does. The heptagon has the first kind of turn but not the second.

**The turn of a whole address.** Use the ordinary length of the coefficient column. Write a step as $A=RH$: stretch first by a positive symmetric matrix $H$, then apply an orthogonal matrix $R$. To find them, take the two-column Gram matrix $B$ [above](#the-same-move-with-one-more-delay). Its positive square root is

$$H_{\rm pair}=\frac{B+I}{\sqrt{4+k^2}}.$$

Indeed $B^2-(2+k^2)B+I=0$. Leave the perpendicular direction alone, restore the input order, and take $R=AH^{-1}$. This gives $H^2=A^{\mathsf T}A$ and $R^{\mathsf T}R=I$. The two factors are unique because the positive square root is unique.

For plastic $P(a,b,c)=(c,a+c,b)$, put $s=\sqrt5$. In the original register order,

$$H_P=\frac1s\begin{pmatrix}2&0&1\\0&s&0\\1&0&3\end{pmatrix},\qquad
R_P=\frac1s\begin{pmatrix}-1&0&2\\2&0&1\\0&s&0\end{pmatrix}.$$

For seven $A_7(a,b,c)=(c,a+2c,b-c)$ the square root in the denominator is just three. Both factors are rational:

$$H_7=\frac1{15}\begin{pmatrix}11&2&10\\2&14&-5\\10&-5&35\end{pmatrix},\qquad
R_7=\frac1{15}\begin{pmatrix}-10&5&10\\11&2&10\\2&14&-5\end{pmatrix}.$$

Both turns have determinant one. Read the axis from the skew part and the cosine from half the trace less one half:

| Step | Axis for the positive turn | Cosine | Largest stretch |
|---|---|---|---|
| Plastic | $(s-1,2,2)$ | $-(1+1/s)/2$ | $\varphi$ |
| Seven | $(2,4,3)$ | $-14/15$ | $\varphi^2$ |

In scalar-first quaternion notation the second turn is just $(1,2,4,3)/\sqrt{30}$. Neither turn repeats exactly: for a finite-order turn twice the cosine would be a sum of roots of unity, hence an algebraic integer. For seven it is a nonintegral fraction; for plastic its product with its conjugate is $4/5$.

For fourteen, $D=\operatorname{diag}(1,-1,1)$ gives $H_{14}=DH_7D$ and $R_{14}=-DR_7D$. The minus sign reverses the axis line's direction: this is an improper motion, not a rotation. After two orthogonal steps the signs cancel. But **two whole steps are not two stretches followed by two turns**. That would require $RH=HR$, hence $AA^{\mathsf T}=A^{\mathsf T}A$. Their first off-diagonal entries are respectively $1,0$ for plastic and $2,0$ for seven. Conjugating by $D$ preserves the mismatch.

**When does a plastic chord follow seven's axis?** Only for nonzero constant seeds, and only in these coefficient coordinates. Let $e=(1,0,0)$. The vector part of the quaternion fixes the direction $u=(2,4,3)=P^9e$. By the [fourteen-tick identity](trading-places.md#does-the-midpoint-return), $P^{13}-I=3P^9$ and $P^{14}-I=4P^9$. Thus a quarter of the displacement from $A$ to $P^{14}A$ is $P^9A$. Since $P$ is invertible, this is parallel to $u$ exactly on the line of $e$. For example, the linear seed $(0,1,0)$ gives $(3,5,4)$ instead. The full heptagon step takes $u$ to $(3,8,1)$, not to itself. The multiplication columns $u,A_7u,A_7^2u$ have determinant **43**, whereas $P^9$ has determinant **1**. A shared direction does not carry even the unit property between rings.

**Splitting without rounding.** Keep the height $h=u\cdot x$ and the perpendicular numerator $w=29x-hu$, since $u\cdot u=29$. Recover $x=(w+hu)/29$. A perpendicular whole $w$ is compatible exactly when $w\equiv-hu\pmod{29}$. These are 29 different plane offsets: $u$ is primitive and $(-1,0,1)$ has height one. Only offset zero gives two separately integral projections. In particular the five quarter marks $e+ju$, $0\le j\le4$, have heights $2+29j$ and **the same** perpendicular component. Their line is parallel to the axis, not the axis itself. The [integer replay](../../../src/experimental/polynomial/golden.rs) checks both norms, the three basis directions and every pairing of the 29 offsets with the 29 height residues.

**The turn of a placed dot.** Read $v=(a,b,c)$ as $F_v(z)=a+bz+cz^2$ at plastic's upper complex root $\alpha$. Then $F_{Pv}(\alpha)=\alpha F_v(\alpha)$. The [squared length](salem/plastic/counts.md#bulk-composition) $Q(v)=|F_v(\alpha)|^2$ ignores the real growing line $(1,\rho^2,\rho)$, not the axis of $R_P$. On the resulting plane, every step shrinks length by $1/\sqrt\rho$ and turns with cosine

$$\frac{\Re\alpha}{|\alpha|}=-\frac{\rho^{3/2}}2,\qquad \rho^3=\rho+1.$$

It cannot be the coefficient turn: this cosine squared has degree three, not two. Unlike the separate coefficient factors, this scale and turn commute. After $n$ steps the squared length is exactly $\rho^{-n}Q(v)$.

This plane is forced if one wants a fixed linear picture in which the whole step acts by a similarity. Its discarded line must be invariant, and plastic has only one real eigenline. On the quotient, a nontrivial rotation other than a half turn preserves no ellipse except a circle, so the squared length is unique up to scale. For seven and fourteen the three real roots all have different absolute values: opposite roots would make the third root equal to the integral sum of the roots, contrary to irreducibility. Discard any invariant line and the remaining two stretches are unequal. No choice of Euclidean length on that plane can make them equal. For a round enlargement in **three** placing directions with a shrinking window, [the 21-gon supplies the first possible degree](twenty-one.md#the-one-split-that-is-round).
