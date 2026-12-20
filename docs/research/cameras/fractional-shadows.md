# Can a shadow tell you the source’s dimension?

**Not from finitely many circular apertures alone.** A handful of flat circles can reproduce every band mass in the image of a higher-dimensional source. An aperture can recover a dimension parameter only after you specify a source law, such as the continued solid-ball law.

The aperture measures a projection, not a slice. Light from all depths adds, with no occlusion or attenuation.

For a different measurement, [two overlap averages constrain how many directions can coexist](overlap-population.md). That test uses aligned pairs and triangles, not aperture counts.

## Match every aperture with flat circles

Sort the measured aperture radii. For each band with positive mass, put that mass uniformly on one circle at a positive radius strictly inside the band. Each circle contributes to exactly the same apertures as its band did. The new source is a finite union of circles of Hausdorff dimension one. It agrees at every measured band edge, but a finer aperture or another view can give a different reading.

**Under the continued solid-ball law**, one aperture at a known normalized radius $0<r<1$ gives $D=2\log(1-F)/\log(1-r^2)$ from its inside share $F$. This identifies the parameter of that law, not the dimension of an unknown source.

## Two sources for the same dial setting

**Cited constructions:**

* **Extend a measurement.** In a uniform solid ball of whole dimension $d$, the share outside a circular opening of radius $r$ on the picture is $(1-r^2)^{d/2}$. The [dimension dial](../recursive/dimension-dial.md) explains why. Replace $d$ by the requested real number $D$: this still defines a normalized distribution on a flat disk. Even below dimension two it is a valid *brightness prescription*; it does not put a physical plane inside a smaller-dimensional Euclidean space.
* **Build a set.** Use the [Cantor-radius construction](../phase/README.md#dimensions-one-can-prescribe-or-measure), scaling its radii to run from half a unit to one unit. For $D=k+\delta$ with $k$ whole, keep the two ends of each radius interval, each of relative width $2^{-1/\delta}$. Split the mass equally between those ends; at each radius distribute it uniformly in all directions in $k+1$ ordinary coordinates. The limiting set has Hausdorff dimension $D$: $k$ dimensions of direction and $\delta$ of radius. The camera keeps the first two coordinates. For plastic and golden that keeps the entire circle. For the other targets it drops coordinates: even a hollow shell can put light at the center of the picture.

**Proved.** Both sources have total mass one and split it equally across a diameter by symmetry. In the plane a shell contributes nothing inside half radius unless its radius is exactly one half. That address chooses the lower end forever and has mass at most $2^{-h}$ at every depth $h$, hence zero.

**Measured.** The dimensions below are inputs chosen for comparison. At half radius the $\pi$ setting gives about **0.363576** under the continued solid-ball law and **0.6217708435517** within $2\times10^{-13}$ for the Cantor shells. The opening and total mass did not change; the source did. The law column is rounded to six decimals. The last column gives bounds on the infinite shell source at the [depths below](#reproduce-the-camera). The planar upper sums include the whole first address, even though the limiting reading is zero. The bounds separate the two sources at every target.

| Target $D$ | Ambient coordinates of shells | Law: inside half radius | Shells: inside half radius, lower to upper |
|---|---:|---:|---: |
| Plastic, 1.324718 | 2 | 0.173495 | 0 to 0.015625 |
| Golden, 1.618034 | 2 | 0.207640 | 0 to 0.0009765625 |
| $e$, 2.718282 | 3 | 0.323620 | 0.342494749389842389 to 0.342531581447070203 |
| $\pi$, 3.141593 | 4 | 0.363576 | 0.621770843551568699 to 0.621770843551764125 |
| $2\pi$, 6.283185 | 7 | 0.594964 | 0.763486350384569457 to 0.763486462839268441 |

## Check the ordinary balls first

**Cited.** For a whole ambient dimension $d>2$, put $c=\sqrt{1-r^2}$. The [share outside the aperture](../recursive/dimension-dial.md#one-plane-two-missing-coordinates) is $c^{d-2}$ on the skin and $c^d$ in the solid. A solid $d$-ball thus has the same two-coordinate marginal as a uniform sphere in $d+2$ coordinates.

**Measured.** For the [balance odds](../recursive/ring/ball.md), move the aperture until the mass **inside** equals the flat area fraction **outside**. For outside area $x=c^2$ and exponent $p=d-2$ or $d$, solve $x+x^{p/2}=1$ by bisection, then divide the larger of $x,1-x$ by the smaller. These readings are rounded to six decimals.

| Whole dimension | Skin outside half radius | Solid outside half radius | Skin balance odds | Solid balance odds |
|---:|---:|---:|---:|---:|
| 3 | 0.866025 | 0.649519 | 1.618034 | 1.324718 |
| 4 | 0.750000 | 0.562500 | 1.000000 | 1.618034 |
| 5 | 0.649519 | 0.487139 | 1.324718 | 1.890551 |
| 6 | 0.562500 | 0.421875 | 1.618034 | 2.147899 |
| 7 | 0.487139 | 0.365354 | 1.890551 | 2.393508 |
| 8 | 0.421875 | 0.316406 | 2.147899 | 2.629658 |

Golden is the **balance odds** for the ordinary four-dimensional solid. In the first table it is the **dimension** supplied to two different constructions. Neither selects a preferred dimension.

## Reproduce the camera

```sh
cargo test --features experimental --example dimension_dial fractional_shadows -- --nocapture
```

The [Rust replay](../../../examples/dimension_dial/shells.rs) prints all three tables. The camera divides the radius into 96 equal bands. Only the limiting shell set has the specified fractional dimension. The ordinary controls and continued law use binary64, including the input dimensions, so those rounded readings are not certified bounds.

**Proved.** For a single shell of radius $R$ in $m>2$ coordinates the outside share is $[\max(0,1-(r/R)^2)]^{(m-2)/2}$. In the plane it is the indicator $R>r$. Both increase or stay constant with $R$. Thus at each band edge $r=j/96$, averaging one minus the outside share at all **upper** endpoints gives a lower bound on the inside share, and using all **lower** endpoints gives an upper bound. Each of the $2^h$ addresses has exactly the same weight $2^{-h}$.

**Measured.** At each chosen depth the table reports the widest surviving radius interval and the largest gap between the two sums over the 97 edges. Widths are shown to three significant digits, not rounded outwards.

| Shell source | Recursion depth | Widest remaining radius interval | Widest share bracket at the camera’s band edges |
|---|---:|---:|---:|
| Plastic | 6 | 1.37e-6 | 0.0156 |
| Golden | 10 | 6.73e-6 | 0.000977 |
| $e$ | 11 | 1.23e-5 | 3.68e-5 |
| $\pi$ | 6 | 8.77e-14 | 1.95e-13 |
| $2\pi$ | 6 | 2.09e-7 | 2.39e-7 |

**How the bounds are rounded.** The replay uses integers in units of $10^{-18}$, rounding outwards at each division and square root. For kept fraction $a$, apply $R\mapsto 1/2+a(R-1/2)$ and $R\mapsto1-a(1-R)$ to the whole interval at each step. The second map uses the larger $a$ for its lower endpoint. An exact control keeps $1/4$ at each end: after two cuts the planar share at $9/16$ is exactly $1/4$. Floating point only formats the widths; it does not subtract nearly equal readings for the thin π shells.

**Proved error bounds.** The constants for $\delta$ and $\log 2$ are truncated to 18 decimal places; one unit more bounds each above. These digits can be checked by substitution in $x^3-x-1$ and $x^2-x-1$ for the two roots above one, summing $1/j!$ through $j=20$ for $e$, using 16 terms of each alternating arctangent in $\pi=16\arctan(1/5)-4\arctan(1/239)$, and summing $2\sum_{j=0}^{20}3^{-2j-1}/(2j+1)$ for $\log 2$ (tail below $9/8$ of the next term). To enclose $a=2^{-1/\delta}$, put $z=\log 2/(8\delta)<1$. The exponential series through degree 20 misses less than $e/21!<10^{-18}$. Invert the two bounds in reverse order and square three times. These enclosures include arithmetic rounding as well as the unknown radius within each address.

**Cited.** In the [two-radius example](../response.md#two-ways-to-look-closer) the fractions follow by dividing mass by interval length. At zero on the line segment, the Cantor source and its twin both give **1/2 at radius 1/3** and **1/4 at radius 1/9**. The twin spreads each surviving interval's mass uniformly after level two. At **1/27**, the Cantor reading is **1/8** and the twin's is **1/12**. Looking closer is a new measurement; magnifying the first picture isn't.

## Which radius does the middle share choose?

**Proved.** At dimension $5/2$ the [round set](../phase/README.md#dimensions-one-can-prescribe-or-measure) keeps a quarter at either end. Halve the radius returned by `bend::cantor` to match this camera. With $2^h$ dots, the middle order share $(i+1/2)/2^h$ writes the $h$ bits of $i$, then a one and zeros. After choosing interval $i$ it therefore takes the **lower end of the outer quarter**: three quarters of the way across, not halfway. This is exact through $h=25$ in the placement. A larger radius puts no more mass inside any aperture, so this rule reads no higher than placing each shell at its interval midpoint.

At **half radius** both rules read low. In each surviving interval the infinite source has mean radius at the midpoint by symmetry. Its inside share $1-\sqrt{1-1/(4R^2)}$ is strictly convex and decreasing for $1/2\le R\le1$. Averaging therefore gives more than the midpoint reading, which exceeds the order reading. This convexity argument need not hold where an aperture cuts through an interval.

**Measured with `fractional_shadows_of_the_quarter_shells` in the command above.** After two cuts the upper radii are $17,20,29,32$ divided by 32. Even at those radii the average inside half radius exceeds **0.34**. The continued law gives $1-(3/4)^{5/4}<0.303$ by taking fourth powers of the outside shares. The replay also compares both finite rules with the bounds at all 97 edges. It integrates every direction at each radius, not just four sampled directions.

## When do two ranges read the shell dimension?

Compare two independent points **before projection**. For the [Lab’s shell reading](../../../viz/docs/lab.md), use its original radii 1 to 2. Divide the probability of lying within ½ of each other by the probability within ⅛ and take the base-four logarithm. This gives 2.4961. As the ranges shrink, their ratio determines whether the reading converges.

**Finite ranges.** A shell of radius v holds the share max(0, s² − (u − v)²)/(4uv) of its directions within s of a point at radius u. Radii whose first digit differs are at least ½ apart, and radii whose first two digits differ at least ⅛. So at these two lengths only pairs inside one of the two intervals, or one of the four, count, and inside one no pair is farther apart than the length. There the share averages to (s²ρ² − 2μρ + 2)/4, with μ the interval's midpoint and ρ its mean of 1/radius, and it falls as ρ rises.

About the midpoint m of a narrower interval of width w, 1/(m + t) = 1/m − t/m² + t²/(m²(m + t)): the middle term averages to zero because the radii are symmetric about m, and the last lies between 0 and w²/4 because |t| ≤ w/2 and no radius is below 1. With w = 4⁻¹⁰ that brackets ρ within 4⁻²⁰/4, and the reading between 2.496096214 and 2.496096215. The replay evaluates both ends in binary64 and widens each ρ by 10⁻¹² for rounding. Run `cargo test -p morph-viz --lib two_points_of_the_shells_read_2_4961_at_a_half_and_an_eighth`.

**Proved:** for two independent points of the infinite set, at two lengths four apart, the reading tends to exactly 2½ as both shrink. Write the longer length as s·4⁻ʰ with ⅛ < s ≤ ½.

1. Radii that differ within their first h digits are at least 2·4⁻ʰ apart, so a pair that counts shares those digits. That has chance 2⁻ʰ.
2. Given the shared digits, each radius is the interval's left end plus 4⁻ʰ times (R − 1), with R drawn independently for each point from the whole set of radii in [1, 2]. So the numerator max(0, s²·16⁻ʰ − (u − v)²) averages 16⁻ʰ · G(s), where G(s) is its mean at length s over two radii of the whole set.
3. Radii in one such interval differ by a factor of at most 1 + 4⁻ʰ. Replacing 1/(uv) by the interval's mean of 1/radius² costs a factor between (1 + 4⁻ʰ)⁻² and (1 + 4⁻ʰ)².

So the chance at length $s\,4^{-h}$ is $32^{-h}G(s)\,\mathrm E[1/\text{radius}^2]/4$ within that factor. One more level divides it by 32 within the factors for $h$ and $h+1$. Since $\log_4 32=2\tfrac12$, the reading differs from $2\tfrac12$ by at most $2\log_4((1+4^{-h})(1+4^{-(h+1)}))$, less than $1.81\cdot 4^{-h}$.

The ratio of four matters. **Proved:** for ¼ ≤ s ≤ ½, G(s) = (s² − 3/160)/2. The first digits match with chance ½, such a pair is never farther apart than ¼, and (u − v)² then averages 3/160: twice a sixteenth of a radius's variance, 3/20. By steps 1 and 2, G(⅛) = G(½)/32. So with lengths two apart the limit is log₂(37/7) = 2.402 from ½·4⁻ʰ to ¼·4⁻ʰ and log₂(224/37) = 2.598 from ¼·4⁻ʰ to ⅛·4⁻ʰ. The two alternate and neither is 2½.

### What does Lab's sample read?

Starting at the first dot, Lab takes every ⌈Dots / 64⌉th centre (33 of 65).
It counts neighbours within ½ and ⅛ before taking the base-four log of the
ratio of totals. A zero smaller total gives no reading.

**A losing sampling offset (exact control).** On the same 65 points, start at
index zero and count every other centre. The two counts are 6 and 2, giving
$\log_4 3$. Start at index one instead: the counts are 14 and 6, giving
$\log_4(7/3)$. Using all centres gives 20 and 8, or $\log_4(5/2)$, which
offset zero overestimates. Pool counts before taking the logarithm.

On a sphere the area within chord $s$ is $\pi s^2$. Quartering the chord
keeps a sixteenth: the reading is 2. For a unit ball,
[ball line picking](https://mathworld.wolfram.com/BallLinePicking.html) gives
$s^3-9s^4/16+s^6/32$ within $s$: rim dots have fewer neighbours.
The shell calculation above gives 2.4961 at these ranges, not exactly 2½.

`uneven_dots_read_the_two_totals_counted_by_hand` checks the hand count,
strict distance thresholds and the zero-denominator refusal. On generated
crystal shells, `cantor_sampling_phase` compares every offset at 8,192
and 8,193 dots: one extra dot changes the stride from 128 to 129. It also
prints the all-centre count for each cloud. The offset comparison measures
sampling on a fixed cloud; it does not bound that cloud's error against the
infinite source.

```sh
cargo test --locked --offline -p morph-viz --lib uneven_dots_read_the_two_totals_counted_by_hand
cargo test --locked --offline --release -p morph-viz --lib cantor_sampling_phase -- --ignored --nocapture
```

## Can a shell shadow pass for a uniform disk?

**Yes by the rim exponent, no by two aperture readings.** The [Lab](../../../viz/docs/lab.md) counts neighbours in three coordinates on the quarter shells. Instead project the same infinite source onto two axes, again halving radii. Let $T(t)$ be the mass in the outer band of width $t$, outside the opening of radius $1-t$.

**Proved.** For the Cantor shells in $m$ coordinates with radial dimension $\delta$, the rim exponent is

$$\lim_{t\downarrow0}\frac{\log T(t)}{\log t}=\delta+\frac{m-2}{2}.$$

Only radii $R>1-t$ contribute. Their mass is comparable to $t^\delta$: successive outermost intervals shrink by $2^{-1/\delta}$ and halve their mass. The [single-shell formula](#reproduce-the-camera) contributes at most a constant times $t^{(m-2)/2}$ per unit mass, and at least another constant times that much on $R>1-t/2$. This gives both bounds. For the quarter shells the two terms are $1/2+1/2$. The uniform disk also gives exponent one, since $T(t)=t(2-t)$.

**Widen the band by half.** Take $t=4^{-h}/4$ for any integer $h\ge1$. After $h$ outer choices the remaining interval has width $2t$. The next split leaves a gap in **source radius**, not in the picture: $x=1-R$ is either at most $t/2$ or at least $3t/2$. Only the first group contributes to either band. For each such shell the squared ratio of wide to narrow readings is

$$\frac{3t/2-x}{t-x}\,\frac{2-3t/2-x}{2-t-x}<2,$$

since the first factor is at most two and the second is below one. Summing the readings preserves $T(3t/2)/T(t)<\sqrt2$. For the disk this ratio is $\tfrac32(2-3t/2)/(2-t)\ge183/124>\sqrt2$. The [replay](#reproduce-the-camera) checks $h=1$ at openings $90/96$ and $87/96$. This separates these two sources, not every source with the same exponent.

The shell ratio stays below $\sqrt2$ at arbitrarily small widths. So $T(t)/t$ stays between positive constants but has **no limit**: convergence would force the ratio to tend to $3/2$.

### Should a visibility test discard any landings?

**No.** The [Lab detector](../../../viz/docs/sources.md#how-can-an-empty-shell-light-up) counts every centre that projects into the band, including those behind other samples. A surface renderer asks which samples appear exposed from a chosen eye. Even a correct answer to that question gives neither the count nor signed depth.

[Katz and Tal, §§3.3–5](https://openaccess.thecvf.com/content_iccv_2015/papers/Katz_On_the_Visibility_ICCV_2015_paper.pdf) test visibility on the boundary of a transformed convex hull. Use their threshold $\pi$ and inverse-distance kernel here. From eye $C=(0,0,3)$ send $p$ to $(p-C)/\|p-C\|^2$ and include the origin in the hull. Their sampling guarantees require assumptions about the surface and density. Their visibility score measures confidence, not distance.

**Same samples, different surfaces.** Take the six axis vertices of the unit octahedron. The top transforms to depth $-1/2$, the bottom to $-1/4$, the four equatorial points to depth $-3/10$ with horizontal radius $1/10$. The top and the four rim points each uniquely maximize a signed coordinate. The bottom lies strictly inside the pyramid from the origin to the rim.

This agrees with the five vertices visible on the opaque octahedron. The very same samples on the unit sphere give four false positives. Follow the sightline $(t,0,3-3t)$ toward the first rim point. For $0\le t<1$ its absolute coordinates sum to $3-2t>1$, outside the octahedron. But at $t=9/10$ its squared distance from the centre is $9/10$, already inside the sphere. Symmetry covers the other three.

**One lost landing suffices.** On 1,024 crystal dots with `detector=depth` and `rim=0.0625`, no centre has radius in $(29/16,15/8]$, but 18 land there after dropping $z$. Arrival 1007 is one. After inversion it lies strictly inside the tetrahedron formed by the origin and arrivals 674, 629 and 740. The replay solves for the four weights and checks that each exceeds $0.1$. Filtering by this eye would discard a counted hit. This tests the filter on a cloud, not an opaque surface inferred from the shells. Keep the orthogonal landing and signed $z$; together they recover the centre without a hull.

```sh
cargo test --locked --offline -p morph-viz --lib visibility_cannot_replace_a_detector_hit
```

## Will a round-looking part fit a triangular gauge?

**Even a full turn of caliper widths can miss a jam.** A disk of radius
10 and a smooth three-lobed part of width 20 both pass between parallel
jaws 20 apart at every angle. In an equilateral opening of inradius 10½
the disk fits, but the other part can need 11. Turn the opening 60° and
it needs only 9. This camera keeps the span of a planar silhouette, not
the projected mass above or the positions of the two contacts.

**The parts.** Following the [constant-width question](https://en.wikipedia.org/wiki/Curve_of_constant_width),
write $n(t)=(\cos t,\sin t)$ and let $h(t)$ be the farthest projection
on that normal. Take an unknown translation $d$ and

$$h(t)=d\cdot n(t)+R+a\cos(3t)+b\sin(3t),\qquad R>8\sqrt{a^2+b^2}.$$

These are actual supports. The closed curve $x=hn+h'n'$ has derivative
$(h+h'')n'$ with strictly positive multiplier by the displayed bound.
Its projection on $n(s)$ therefore has derivative of sign $\sin(s-t)$,
so the unique maximum occurs at $t=s$ and equals $h(s)$. The curve
traces the boundary of its convex hull. Opposite readings sum to $2R$.
The example takes $R=10$ and $(a,b)=(0,0)$ or $(1,0)$.

**What to measure instead.** Keep a common angular zero and sense of
turn. Fix the opening's outward normals at $t,t+120°,t+240°$. Slide the
part freely for each test, without rotating it. Let $T(t)$ report the
smallest **inradius** that fits, not a yes/no answer at one setting.
The three supports average to a lower bound since the normals sum to
zero. Slide to put the first two supports at that mean; independence
gives a unique slide and the third must then agree. Thus

$$T(t)=R+a\cos(3t)+b\sin(3t).$$

One width gives $R$. Two more readings, $T(0)$ and $T(30°)$, give
$R+a,R+b$ and predict every turn. Two are necessary even after **all**
widths: in the frame of any first test, opposite small sine terms tie
there and disagree 30° later. A second test fails exactly at multiples
of 60° from the first (the determinant is $\sin(3\Delta t)$).
Without a width, three scalar readings suffice and are necessary:
add $T(60°)=R-a$. Even adaptive choices on a disk leave a nonzero
perturbation satisfying any two linear readings and the strict bound.

**What the slide hides.** Replace the third harmonic by $\tfrac14\cos(5t)$
at $R=10$. The same construction works since $10>24/4$. Every width
and every triangular reading now agrees with the disk: the three fifth
harmonics sum to zero. Yet if the part must stay put while the opening
turns, it needs 10¼. The five peak normals sum to zero, so no slide can
lower their average; centering attains it. Even the two tight fits at
0° and 30° expose the difference if the host keeps their **positions**:
on the three normals the fifth term looks like translation by $(1/4,0)$
then $(-1/4,0)$. The required slides differ by half a unit regardless of $d$.

[Replay](../../../examples/oriented_shells.rs):
`cargo test --locked --offline --example oriented_shells constant_width`
scans boundary points for contact and checks fit by intersecting the
remaining slide constraints after touching the first face.

## How fast must the mount slide during a turn?

**Doubling the inspections can leave the price unchanged and still
miss a jam.** Fix the triangle at inradius $R+s$, $s\ge0$, with face
normals $n_j=n(2\pi j/3)$. The host supplies the centred support
$R+A\cos(5t)$, $0<A<R/24$, and its angular zero. Width alone cannot
do that. Turn the **part** through $\theta=0$ to $2\pi$ at constant
rate. Choose its opening centre freely and return there. Charge
Euclidean travel in the lab per radian of part rotation; multiply by
angular speed for travel per second. A continuous speed cap bounds
the distance between any two centres by the cap times the angle
elapsed. No acceleration limit is imposed.

At the three faces $\cos(5(2\pi j/3-\theta))=n_j\cdot n(-5\theta)$.
Thus a centre $x$ fits exactly when

$$n_j\cdot(x-q(\theta))\le s,\qquad q(\theta)=-A n(-5\theta).$$

The allowed triangle travels around five times. With zero slack the
only path is $q$, of speed $5A$. A clamped centre works iff $s\ge A$:
each face sees its peak sometime, and the normals sum to zero.
Free repositioning always works. Five equally spaced inspections
starting at zero see the *same* triangle and charge no move.

**Price the stops.** Inspect only at multiples of $2\pi/N$, including
the return. Divide the largest centre displacement by the step angle
to get indexed speed. Put $r=\max(A-s,0)$ and $u=\max(r/2,A-2s)$.
The smallest possible largest displacement is

| Stops $N$ | Distance per move | Centre along the ray of $q$ |
| --- | --- | --- |
| 15 | $\sqrt3\,r$ | radius $r$ at every peak |
| 30 | $\sqrt{r^2-ru+u^2}$ | alternate $r$ and $u$ |

To see necessity, shift a closed schedule by one peak interval
$H=2\pi/15$ and rotate its centres back by $2\pi/3$. Average all
15 copies, then average with the time reversal reflected across the
horizontal axis. Convexity preserves fit and cannot raise the maximum
move. Peaks now lie on a common rotating axis at signed radius
$v\ge A-s$. Halfway between peaks reflection likewise forces a signed
radius $w\ge A-2s$ (two normals project with factor $1/2$).
For $s<A$, the squared half-step length
$3v^2/4+(w-v/2)^2$ is minimized first at $w=\max(v/2,A-2s)$, then
at $v=r$ since the minimized expression increases for $v\ge r$.
The listed radii satisfy the other face bounds too. For $s\ge A$
stay at zero.

**Containment throughout.** For $A/3\le s<A$ both rows charge
$\sqrt3\,r/H>0$. No continuous path can meet that speed cap.
The same averaging would force the peak centres above. Joining them
in time $H$ at the cap forces the constant-speed chord. At the first
face its projection increases by $3r\theta/(2H)$, but only
$A(1-\cos(5\theta))$ is available. It fails immediately. In contrast,
[Lab's moving pin](../../../viz/docs/lab.md#how-far-can-the-observer-move)
has fixed affine walls, so safe endpoints certify the segment.

### When should the centre leave the wall?

**Follow the first face, then leave on a tangent.** Here is the exact
continuous price, also valid at $30m$ equally spaced stops with one
change of input. Take $0\le s<A$; otherwise stay put. Write the lab
centre as $(x,y)$ and measure time by $t=5\theta$. By the averaging
above it suffices to go from a peak to the halfway ray in $T=\pi/3$:

$$y(0)=0,\quad x(0)\le-r,\qquad \sqrt3\,x(T)+y(T)=0.$$

Reflect this arc in the final ray, reversing time, then rotate to
repeat it. Let $b=A\sin t$, the speed of the first wall
$x=s-A\cos t$. For stops only, replace
$b$ by its **mean on each step** of length $T/m$. At trial speed $c$
put

$$z=\min(b,\sqrt3\,c/2),\qquad w=\sqrt{c^2-z^2}.$$

The least speed **per part radian** is $5c$ where

$$\int_0^T(\sqrt3\,z+w)\,dt=\sqrt3\,r.$$

Start at $(-r,0)$ with velocity $(z,w)$. The integrand increases
strictly with $c$, from zero. At $c=A$ the velocity follows the tight
orbit's velocity. For the mesh the analogous cap is the chord speed
$C=A\sin(h/2)/(h/2)$, $h=T/m$: the mean wall speed is $C\sin t_{\rm mid}$.
At either upper cap the gain is $\sqrt3 A$, so there is one root.

**Why no route is faster.** For any competitor $(X,Y)$ at the same
cap, the velocity disk lies below its tangent at $(z,w)$:

$$\sqrt3 X'+Y'\le\sqrt3 z+w+\lambda(X'-z),\qquad
\lambda=\sqrt3-z/w.$$

The multiplier decreases to zero and is positive only while $x$
follows the wall. There $X-x\le0$. Integrating the last term by parts
leaves nonpositive contributions from each decrease of $\lambda$;
including the starting position adds only
$(\sqrt3-\lambda(0))(X(0)+r)\le0$. At stops use step velocities and
sum by parts: the same sign holds at every weight drop, including
the final drop to zero. No path can reach the ray with less speed.

**Why the other faces clear.** Both the gap $g=s-A\cos t-x$ and
the lag $\ell=A\sin t-y$ start at zero and never decrease. Indeed
$z\le b$ and $w\le A\cos t$: before release compare speeds with the
tight orbit; afterwards $w=c/2$. At stops use $C$ and the midpoint
angle instead. The two remaining inequalities reduce to
$g+\sqrt3\,|\ell|\le3s$. At $T$ the final ray gives
$\ell=\sqrt3(s-g)$, proving both throughout the required settings.

**Every finite $30m$-stop schedule underprices continuous motion.**
At a fixed positive cap the gain rate $\sqrt3 z+w$ is increasing and
strictly concave in $b$ until it becomes constant. Replacing $b$ by
its step mean overstates the integral, strictly on the first step.
Thus the indexed root is smaller. For $0<s<A$ the circle of radius
$r$ goes **faster** than necessary: at $c=r$, using $A\sin t$ instead
of $r\sin t$ increases the gain above $\sqrt3 r$.

The gain rate is also concave in $t$. Midpoint and trapezoid sums
therefore give lower and upper speed bounds respectively, with $A$
itself always an upper bound on $c$.
An independent feasible bound comes from interpolating any indexed
schedule of speed $V$ per part radian. Each face can miss by at most
$E=Ah^2/8$ since its second derivative in $t$ is bounded by $A$.
Mix the interpolant with $q$ in weights $s:E$ to restore fit at speed
at most $(sV+5AE)/(s+E)$.

The [boundary replay](../../../examples/oriented_shells.rs) projects
Cartesian points onto the lab faces. It tests both rows, including a
shortened move, and at $s=A/2$ catches the chord failure three degrees
after the first stop. It also checks the wall rule against the 30-stop
formula, then brackets the continuous price and checks the release.

`cargo test --locked --offline --example oriented_shells constant_width`
