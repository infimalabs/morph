# Lab controls

[Launch](../README.md#run) · [Sources](sources.md) · [Controls](views.md) · [Paths](#what-does-bend-keep) · [Moving pin](#how-far-can-the-observer-move)

## Dot placements

**Point layout** starts on **7-gon · roots** (`crystal`), a ball colored by owner. Roots order by climb; **7-gon · powers** (`seven`) keeps directions as **Dots** grows. Open other layouts by `source=` key. They stay in the picker until you switch to a 7-gon preset. Hover for the call; **?** explains spacing.

- **Ball, 131,072 dots.** Open `#source=crystal&chart=ball&to=none&paint=crowded&dots=131072`; switch to [14-gon powers](../../docs/research/phase/ball-bands.md#the-14-gon-by-powers) (`#source=fourteen`). The closest pair is farther apart, but 7,913 dots crowd vs Crystal’s 42.
- **Sphere, To none.** Plastic and 14-gon by powers keep old directions. [Plastic crowds fewer dots at 100,000 but more at 256,000](../../docs/research/phase/turn/order.md#on-the-sphere). Lab counts after rounding: at 256,000 it marks 190,025 plastic dots, not the table’s 190,019. In a ball, adding dots can change radii without changing directions.
- **Disk.** At 4,096 dots Golden wins both distances against the [fixed plastic disk](sources.md#fixed-plastic-disk). At 4,097 only the fixed disk keeps every position; it cannot bend.
- **[7 + 14 rays](sources.md#7--14-rays).** At 20 dots the third `volume-order` radius is $(1/8)^{1/3}=1/2$. At 21 only that layout moves old dots: its volume slots depend on count.

On `#source=seven-combinations&chart=ball&to=none&paint=crowded&dots=100000`, switch to **7-gon · powers**. Crowded rises from 740 to 60,575 but the largest hole shrinks from 1.46 to 1.23 spacings. The [two-turn comparison](../../docs/research/phase/turn/pairs.md#dealt-in-the-ball) found one more crowded dot for `seven`. Crystal is a separate baseline (33 crowded dots, hole 1.22). See also [custom cubics](sources.md#custom-cubics).

**Dots** steps by quarter powers of two from 16 to 4,194,304. **Exactly** rounds and clamps within that range. In `#count=10&dots=1000`, `dots` wins until you move the slider.

**Rate** moves sliders ticked in **Rate walks**. Dots pass through **Transport**, **Warp**, then the selected **Method** at the chosen **Progress**.

**Steps** 0 disables Transport. Otherwise **Transport** sets $t$ in $g^t$ (`LogScale::fraction`). Below unity `cut::transport` crowds turns toward 0; above, toward 1. An `f` step (`2 2f`) moves $1-u$ then reflects back. Lab reports $g^t$ for one same-side run, the image of ½ for several.

**Warp** changes the first angle, fixing 0 and ½. At strength $w=2t-1$ it uses the pair $(1+w,1-w)$. At either end all other turns gather onto ½ or 0. The summary tracks ¼, ½ and ¾.

**To** none stays put. On the two-mirror disk, Progress splits ¼ strength between mirrors. Cantor shells use three shares directly, hiding From, Method and Progress but remembering Progress and its tick.

Before Transport and Warp the second input is order (golden powers), turn (cubic powers) or height (roots). Disk reads angle and area; sphere and bowl read longitude and area below. Square reads across and up; cylinder round and up; torus tube and hole angles. Two mirrors remap the inputs; fixed plastic reads the complex pair directly.

For two turns versus turn and order, replay [disk and sphere](../../docs/research/phase/turn/order.md#on-the-disk) or [square and cylinder](../../docs/research/phase/flat/turns.md).

## What does Bend keep?

**Progress** runs from 0 at **From** to 1 at **To**, not distance or time. **Straight** (default, `compose=straight`) follows each label’s chord $(1-t)A+tB$. On a unit clock, integrated squared speed is at least $|B-A|^2$, with equality only at constant velocity. Dots can meet; area, volume and spacing can change.

Try `#chart=circle&to=ball&pose=side&bend=0.5&dots=4096`. The equator stays level but can change radius. The minimum assumes fixed matching and placement: centre each chart at its uniform centre, not the sample mean, then map disk, bowl, sphere and ball into the circle’s frame by $(x,y,z)\mapsto(x,-z,y)$. Longitude lies in XY, height along Z.

The viewer keeps the labels. [Letting destinations trade places](#can-changing-partners-shorten-the-trip) can change the minimum, even when both endpoint pictures stay the same.

**One sweep** (`compose=1`) blends the pair’s geometry on its original axes. A saved ring turn or shell constraint without a method selects One sweep.

Neither method adds stops. Only [**Via**](sources.md#choose-intermediate-charts) splits the trip. On each leg the viewer reads the same arrival’s shares, not the picture left by the previous leg. A disk can hide depth without losing it. Older `compose=0` links are refused rather than silently drawing a different trip.

**[Radius test](../README.md#run).** At 0.99 on **One sweep**, ball → disk opens a gap. Add sphere under **Via**: sphere → disk keeps the same eight by breaking ties in arrival order. At 1 even radius zero includes seven outsiders: sixteen arrivals share the pin’s centre. At 0 an outsider beats gold.

**Why save the arrival?** Golden uses `cover::rests([φ, −1/φ, −1], n)` for depth. The integer root puts dots on rays. Dropping depth gives eight centres at 128 dots (pair / hole 0 / 4.349 spacings), against 128 on a [direct disk](sources.md#read-lab-addresses-without-a-browser) (.872 / 1.006).

With Steps off and Warp centred, each centre identifies `i % 8`; four more bits identify `⌊i/8⌋`. At 129 dots one centre needs 17 labels. From 151 to 152 the [ray count](../../docs/research/phase/ball-bands.md#how-many-golden-rays-reach-the-disk) rises from eight to nine. Arrival 8 changes from second at its centre to first at another. A local rank is not a stable label.

- **Cube → ball** (`#chart=cube&to=ball&compose=1&bend=1&pose=front`). **Hold** volume 8: corners retreat, faces advance to radius $(6/\pi)^{1/3}$. Holding width 2 (`hold=width`) divides the [solid](../../docs/research/phase/shell/cube.md#what-keeps-the-amount-of-material-fixed) by its half-width $h$. Volume $8/h^3$ ends at $4\pi/3$. Both keep camera and enclosed fraction per shell. No spacing or Crowded.
  Select **Sweep clock → Uniform corner travel** (`shell-clock=corner`) to
  pace **Rate** by the hardest trip. **Progress** still selects the
  geometric frame; **Elapsed fraction** locates it on the chosen clock.
  Changing clocks keeps the picture (a stopped time sample becomes the
  new start at zero milliseconds). The choice waits if you leave the sweep
  and returns when you come back. Sweep links carry the clock and geometric
  Progress. The default **Uniform progress** leaves old links and Rate
  unchanged. See the [action and step bounds](../../docs/research/phase/shell/cube.md#what-if-the-corner-sets-the-clock).
- **Circle ↔ sphere** (`#chart=circle&to=sphere&compose=1&bend=0.25&sweep-limit=0.8`).
  Set or clear **Aligned speed limit** to compare bounded timing with the
  default uniform Progress. Changing the limit keeps the frame. Compare
  **Elapsed fraction** at the same Progress, or use **Progress mode →
  Sample toward To**, Start Progress 0 and 500 ms at one sweep per second:
  the same elapsed time can show a different frame. Links carry the limit
  and geometric Progress (or the timed sample's start and elapsed time).
  The bound covers fixed labels in centered, untilted scene units per unit
  sweep, not camera, center or tilt motion. Rate walks only Progress while
  the limit is set; earlier tilt costs apply only to the original clock.
  Try 0.65 for an impossible limit and 0.706631 for one this mesh cannot
  certify. Neither advances timed Progress; clear the field for the old
  clock. [Why the polar edges set the limit, and what a cheaper clock can do](../../docs/math/bends.md#can-the-circle-open-faster-without-rushing-the-last-parallel).
- **Cube → circle** (`#chart=cube&to=circle&compose=1`). Both transverse widths scale by $1-t$. Volume $8(1-t)^2$; inside compresses, outside stretches.
- **Circle → disk** (`#chart=circle&to=disk&compose=1`). Rims separate. Squared radius is linear in share two. Area $4\sin^2(\pi t/2)$, exactly 2 halfway.

Here $t$ is progress on **One sweep**. On **Straight** or with **Via**, the cube reads depth and the ball has area 4, volume $4/(3\sqrt\pi)$. A cube–ball sweep within a longer trip uses the [fan](../../docs/math/bend-motions.md) so the solid coordinates agree at each stop.

These densities assume uniform shares, not constant totals. Steps and Warp can bias or collapse them. Caps include disk, bowl, sphere and filled ball.

| One sweep, either way | What the geometry keeps |
|---|---|
| Among line, square, cube, circle, cylinder and torus | Middle sheet: uniform area $4h$ at half-height $h$; layers can stretch unevenly. Curve alone: length 2. |
| Line, square or cube to caps except cube → ball | Sector area $4h$, $h$ rising from 0 for line, otherwise 1. Uniform volume in layers. |
| Circle to caps or between caps | Area $4kf^2$ for band fraction $k$ at scale $f$; 4 between full surfaces. Cubed radius gives uniform fill. |
| Cylinder to caps | Area 4 to surfaces. Uniform layers of growing volume to ball. |
| Disk to torus | Adjusting the angle for the longer outside keeps area 4. |
| Bowl, sphere or ball to torus | Bowl and sphere keep area 4. Ball divides volume uniformly until thickness vanishes. |

**Tilt** changes orientation without changing distances or projection mode. On **One sweep**, **Auto** uses **Low energy** between circle and disk, bowl or sphere, either way. Open `#chart=circle&to=disk&compose=1&bend=0.5&pose=front&dots=4096`. Under **Compare turn timing**, switch to **Constant angular speed** (`steady=0`). The disk tips less at halfway but reaches the same end orientation.

Return to **Auto**. Change **To** from disk to ball and back. Tilt switches to **Constant angular speed** on the ball and back to **Low energy** on the disk. Select **Low energy** (`steady=low`) yourself and repeat: it stays selected, using numerical integration for a ball or cylinder. Leaving quarter turns resets Tilt to Auto. Links without `steady` use Auto.

**Added tilt cost** is extra mean squared speed on a unit sweep with fixed shape timing and uniform shares. For the closed forms it is $(\pi/2)^2$ times the [arithmetic or geometric mean of endpoint moments](../src/scene/axis.rs). Circle → disk drops from $(1+2\pi)/16$ to $\sqrt{2\pi}/8$: 31.2% for tilt alone. [Reweight the dots](../../docs/math/bends.md#which-dots-benefit-from-the-low-energy-turn) or [retime the legs](../../docs/math/bends.md#which-way-should-one-inserted-frame-turn) and constant angular speed can win.

Under **Compare end frames**, choose **No tilt** (`steady=1`). From circle to disk in Top view (`pose=top`), the circle starts face-on instead of edge-on. The disk finishes face-on either way. Neighbours agree at each instant, but a tracker allowing 3D steps up to 0.001 keeps label $(1/2,\pi^{-3})$ from $255/256$ to 1 with **Constant angular speed**, not **No tilt**. The turn cancels the final descent. [Clip scene](views.md#stack-and-knife) cuts before tilt.

**Select point** and tap. Gold diamonds mark the eight nearest at selection; blue rings mark the current eight. Earlier arrivals win ties. [Follow one arrival](views.md#addresses-and-guided-pictures).

**Farthest from pin** measures the largest pin-to-member distance, not group diameter. The ruler ends at the farther mark. A closed ball isolates gold for $g\le r<o$, from farthest gold to nearest outsider. Pin 0, gold $\pm1,\pm2,\pm3,\pm4$, outsider 5: $4\le r<5$ although gold spans 8. Orbit and **Clip scene** leave ranges unchanged.

At a tie no radius works. Otherwise the midpoint tolerates independent range errors **below** half the unrounded gap $o-g$. At equality the marks can meet.

Pin on cube and move to ball. **3D distance change** gives extremes over eight spokes before cuts. Arrows point out for longer and in for shorter. Fixed spokes needn’t fix distances between neighbours.

### Can changing partners shorten the trip?

**Line → circle: yes, only if the destinations are interchangeable.**
Keep the centred placement and unit clock of **Straight**. For a uniform
line coordinate $x=2u-1$ and destination horizontal coordinate $h$, the
mean squared chord is $1/3+1/\pi^2-2E[xh]$. Lab keeps
$h=\sin(\pi x)/\pi$, so $E[xh]=\int_0^1 x\sin(\pi x)\,dx/\pi=1/\pi^2$
and the cost is $1/3-1/\pi^2$.

For equal-weight dots sort both ends horizontally. Uncrossing
$x_1<x_2$ paired with $h_1>h_2$ saves $2(x_2-x_1)(h_1-h_2)$ in the
sum; equal projections tie. In the continuum, matching quantiles
maximizes the probability of exceeding **both** of any two thresholds:
it attains the smaller of the two tail probabilities. Integrating over
thresholds gives the largest expected product after shifting each variable
to be nonnegative, which also maximizes $E[xh]$.

The circle's horizontal quantile at $(1+x)/2$ is
$h=\sin(\pi x/2)/\pi$: take the angle $\pi x/2$ or its reflection
$\pi-\pi x/2$ equally often. Each branch covers its semicircle uniformly.
Now $E[xh]=4/\pi^3$, giving $1/3+1/\pi^2-8/\pi^3$. This pairing splits
the conditional mass between two heights; a finite permutation instead
uses each available dot once. Save the permutation to retrace it. The
same cost need not identify the same return path.

**Line → cube and circle → sphere or ball: no.** Each cube target already
starts at its perpendicular foot on the line. Each spherical or interior
target starts at its nearest circle point: matching longitude maximizes
the horizontal dot product, with all longitudes tied on the axis. The
fixed pairs attain the sum of individual lower bounds. Reversing every
pair preserves cost and feasibility in either problem. This compares
pairings, not different clocks, volume constraints or arbitrary clouds.

[Replay](../src/scene/direct.rs): `cargo test --locked --offline -p morph-viz --lib direct::pairing`
checks every permutation of small deals. On the six line shares
$0,1/4,3/8,1/2,3/4,1$, only reassignment meets a mean budget of $1/3$.

### How far can the observer move?

**Radius test**, **One sweep**: choose **Move pin → Shortest path to a tie**. Start tied; set **Progress** to 0.99. **+X** allows over 100 times that move. **−X** meets another outsider.

Stop **Rate**. Set **Progress** to 0.65, tap **Z** for Front and try **XY loop** at 90%, 100%, 110% radius. At 110% both diameter endpoints are safe, yet 72 beats 8 at 270°. The cross minimizes their squared range difference (outsider minus gold). From the small ring follow $x=R(1-\cos t,\sin t,0)$. Links keep the move; **Off** restores the pin.

**Nine ranks no longer suffice.** Freeze dots 1 to 15 on a line. From zero the shortest move ties 1 and 9 at 5. Replace 10 by −10: same initial ranges, but −1 now ties 8 and −10.

**Freeze the dots; move only the pin.** A closed ball separates the groups exactly when $g<o$: radius $g$ then works, and no smaller radius covers gold.

For gold $a$ and outsider $b$ relative to the starting pin, squaring
$|a-x|<|b-x|$ gives the [half-space](https://en.wikipedia.org/wiki/Voronoi_diagram)
$2x\cdot(b-a)<|b|^2-|a|^2$. Safe endpoints certify a segment, not a loop.
From a strictly separated start, minimize the distance to a wall:

$$
D(a,b)=\frac{|b|^2-|a|^2}{2|b-a|},
$$

Move along $b-a$ to reach that wall. Since $|b-a|\le |a|+|b|$, opposite directions (or $a=0$) attain the half-gap. Given a tie at $D$, outsider ranges $\ge g+2D$ cannot beat it. A starting tie gives no positive guarantee, even at coincident dots.

**For turns, keep the walls.** Write each test as $c\cdot x<1$ with
$c=2(b-a)/(|b|^2-|a|^2)$. On the XY loop require
$R(c_x+\sqrt{c_x^2+c_y^2})<1$ for every pair.

Keep the nonzero vertices of the hull of zero and the $c$’s
([polarity](https://en.wikipedia.org/wiki/Polar_set)). Convex combinations
of retained vertices and zero pass whenever the retained tests pass.
For a vertex $v$, let $p$ be the nearest point in the hull of zero and
the other vertices. For each $w$ there, $(v-p)\cdot(w-p)\le0$: moving
toward $w$ cannot shorten the distance to $v$. Thus along $v-p$, $v$
strictly beats all the other tests, including zero. Scale until
$v\cdot x=1$: dropping $v$ admits this tie.

Reuse the same tests after a turn. From safe $x$ along $u$, stop before the
least $(1-c\cdot x)/(c\cdot u)$ with positive denominator. If none, move freely.

**Keep extra labels for ties.** With gold at zero, outsiders
$(4,0),(0,8),(4,8)$ give $x_1<2$, $x_2<4$ and their weighted average
(weights $1/5,4/5$). The last test adds a tie label at $(2,4)$ but no wall.
Dropping the second instead wrongly admits $(0,9/2)$. A diagonal step
from $(0,3)$ first ties at $(1,4)$. On a centred circle every distinct
outsider wins along its ray: there may be nothing to drop.

**Do you need the same eight, or the same order?** Freeze fifteen
sites on the X axis, in arrival order `1,…,8,12,−13,20,…,24`.
Start the pin at zero. The first eight stay strictly ahead exactly in
the strip $-2.5<x<6.5$: compare 8 with −13 and 1 with 12. The other
midpoints give weaker bounds. At 6.5 arrival still picks 1, but no
radius separates it from 12. Replacing 12 by a second 8 ties the cutoff
even at the start. Do not merge labels.

[Li et al., Theorems 1–2](https://vldb.org/pvldb/vol8/p113-li.pdf)
distinguish the outsiders contributing edges of the order-eight cell
from a sufficient set: the ordinary Voronoi neighbours of the eight,
excluding the eight themselves. Here ordinary cells are parallel
strips or half-planes, so both sets are just −13 and 12. That is ten
sites instead of fifteen, or 16 pair inequalities instead of 56 if
expanded. Only **two** walls matter. A fresh scan needs fifteen ranges,
not 56 comparisons of pairs.

Move to $(7/4,0)$. The eight stay, but 2 passes 1 at $x=3/2$.
[Nutanong et al., §§4.2–4.3](https://www.vldb.org/pvldb/vol1/1453973.pdf)
keep a ranked list and a bound on unseen sites. Retrieve ten at zero,
out to distance 13. Update the swapped ranks, then check nine adjacent
comparisons and $|q|+|q-p_8|\le13$, where $p_8$ is now eighth.
Turn upward to $(7/4,6)$. The sum exceeds 13: the bound asks for a
refresh, although every squared range gained 36. Scanning again gives
the same order. The two walls allow the entire vertical ray.

Keep the scan for fresh rankings and the pair tests for moves, not a
planar index for moving frames. Even a site at $(0,0,20)$ replacing 20
cannot cut this strip in the plane, yet along +Z from zero it ties 8 at
$z=8.4$. These are fixed-site tests, not a cache across Bend.

`cargo test -p morph-viz --lib moving_one_observer` remeasures before, at and beyond each predicted tie.

## Color and spacing

**Spin colors**: move **Progress** and switch **Hold**. Indigo to yellow reads $x^2+y^2$ about Z from 0 to 2 or more. At unit density the uncut mean times volume estimates inertia: $16/3$ for cube, $2VR^2/5$ for ball of volume $V$, radius $R$. Scaling by $s$ multiplies mean by $s^2$, inertia by $s^5$.

Color precedes tilt. At either Warp extreme on the ball $x$ vanishes but $x^2+z^2$ barely changes. [Replay another cost](sources.md#read-lab-addresses-without-a-browser).

**Color** starts on Owner (first-turn `turn::rank`). Order reads arrival. Under **Advanced**, Pair shades by a second turn. Golden hides redundant Pair; a saved Pair returns on a source switch. Nested ranks within cells with each deeper weight halved; depth 1 draws Owner. Mix winds by `G^m` first (`G = turn::golden(1)`); zero leaves inputs alone.

**Compare equal counts.** Open **Details** on a resting square, cylinder, disk, sphere or ball. One spacing is the square root of area per dot, or cube root of volume per dot. Orbit changes only the projection.

- **Crowded** counts red dots, not pairs. A neighbour must be strictly nearer than ¾ spacing.
- **Closest pair** is the smallest gap in spacings, zero for coincident arrivals.
- **Largest hole** estimates the maximum distance to the nearest centre over the region including its boundary, in spacings. It is not a guaranteed covering radius.
- **[Farthest from pin](#what-does-bend-keep)** uses 3D scene units. A radius includes ties, even outsiders.

On $[0,6]$, `0,1,2,6` and `0,1,3,6` both have minimum gap 1. The largest gaps span 4 and 3, so the holes have radii 2 and 1½.

Crowded and closest pair use straight lines between drawn centres. Holes use chords on spheres but follow the cylinder surface. Between charts Crowded shows slate. A dash while the [worker](#why-cant-an-old-spacing-reply-overwrite-a-new-one) runs is not zero.

Crystal crowds [46,584 of 100,000 on the sphere](../../docs/research/phase/ball-bands.md#the-surface-of-the-sphere) against 33 in the ball. Replay with `cargo test --release -p morph-viz --lib the_crowded_coloring_counts -- --ignored`.

Try `#source=plastic&chart=square&to=none&paint=crowded&dots=100000&pose=top`. Compare Order: none of the 53,052 red dots arrived at indices 26,604 through 73,396 (zero-based).

Lab skips both extremes on bowl and torus. `curved_radii` uses bowl chords. Unlike the [flat torus](../../docs/research/phase/flat/turns.md), the drawn torus stretches the shares unequally.

Above 1,572,864 dots on disk, sphere and cylinder, or 2,097,152 on square, the viewer still draws the dots and Crowded paint but skips both extremes. These limits bound the size of the worker's geometry, not resident memory. Ball needs no hull.

[Compare five sources](../../docs/research/phase/closest-pairs.md#closest-pair-and-largest-hole-in-the-lab). Crowded uses drawn single-precision centres: [one dot crosses the threshold on rounding](../../docs/research/phase/closest-pairs.md#why-can-crowded-differ-by-one).

### What do the square and cylinder measure?

Closest pair and Crowded use chords across the cylinder seam; [largest hole uses the surface](../../docs/research/phase/flat/turns.md#on-the-cylinder). For the square, the viewer takes the farthest corner of each dot's cell from that dot. Joining corners within $2^{-40}$ in each coordinate can underestimate the hole by at most $\sqrt{2}\,2^{-40}$. The worker reconstructs the shares from the drawn binary32 centres.

```sh
cargo test --locked --offline --release -p morph-viz --lib the_square_and_the_cylinder_read -- --include-ignored
```

This compares the painted marks and both distances with independent reads on the drawn centres at 100,000, 256,000 and 1,048,576 dots. At the largest count both diagrams read 0.6616 for the closest pair; the binary64 calculation reads 0.6617. Agreement at lower counts does not make the representations interchangeable.

### Why can't an old spacing reply overwrite a new one?

Changing the placement clears both figures and starts a new [worker](../src/web/spacing.js). The worker sends the closest pair before the hole. Only the active worker can publish; a final answer, refusal or failure retires it. Cancelling cannot retract a queued message, but that message is no longer accepted. Moving the camera or repainting leaves the reading in place.

[The browser check](../tests/spacing.html) injects the first sphere's queued replies on a sphere → disk → sphere return, both before and after that worker has published the pair. The figures must stay blank until the new worker answers, then match a fresh reading. Matching the layout alone would accept the old reply.

To measure instead, open `/tests/spacing.html?chart=sphere&dots=100000`; compare the longest frame interval with the waits for the pair and both answers. Add `&crowded` to include paint. To check the sphere cutoff, replace `dots=100000` with `dots=1572865&above`. Short pauses need not mean fast answers.

The [memory check](../tests/memory.html?picture=square:100000:plastic&picture=disk:4096) switches from a 100,000-dot square to a 4,096-dot disk. Both spacing readings should change. Compare the disk’s closest pair and largest hole with the `fresh viewer` row. A single picture measures memory without that comparison. Neither allocated nor live Wasm memory measures process resident memory.

### Do native and Wasm classify the same ball cells?

From the checkout root, build and serve the comparison with Python 3.9 or newer:

```sh
sh viz/tests/ball/build.sh
python3 -m http.server 8376 --bind 127.0.0.1 --directory target/ball
```

Open `http://127.0.0.1:8376/`. The page reports the Wasm profile; it does not check agreement. Compare `sites` and `owner/path order` fingerprints and the trial and wider cell counts with the native output from the build, not the timings. The recorded comparison matched on the same 65,536 binary64 sites: 63,532 cells fit within the trial reach and 2,004 [needed a wider search](../tests/ball/reach.rs). Matching the partition does not prove that every floating-point branch matched.

## A set of dimension 2½ and what its dots read

`#source=crystal&to=cantor&dots=100000` samples entire spheres. Starting with radii 1 to 2, each bit of order keeps the inner or outer quarter. Radius is exact through 26 bits before centres round to single precision. Add `paint=arrival&knife=depth&pose=front` for a half cut colored from inside out. Dimension 2½ follows from [the construction](../../src/experimental/bend.rs), not the dots. See [other dimensions](../../docs/research/phase/README.md#dimensions-one-can-prescribe-or-measure).

**How can an empty shell light up?** In `#to=cantor&dots=1024&detector=depth` at $t=1/16$ no centres lie in the band, but 18 project there. Cyan marks the spherical band, gold its projection, white both. Tap gold or step with **Next**. **Profile** turns about the gold radius, fixing its square landing. The dashed leg shows signed depth; violet reaches the actual dot beyond the cyan band. **Face on** hides depth. Orbit by dragging; change **Detector** to change axis. It replaces Color, Stack and Clip scene.

Sweep **Rim t** or jump between gaps a factor of four apart. In units of the outer radius the band is $(1-3t/2,1-t]$. Divide the projected count outside the inner ring by the count outside the outer ring. A zero denominator leaves the ratio unresolved. Compare that [finite replay](sources.md#how-can-an-empty-shell-light-up) with the area ratio for a uniform disk and the [infinite shell calculation](../../docs/research/cameras/fractional-shadows.md#can-a-shell-shadow-pass-for-a-uniform-disk). The counts measure centres, not pixel brightness or dimension.

**Estimate from the dots.** Lab samples at most 64 centres and compares
two ranges four apart. Zero in the smaller count gives a dash. One new
dot can change the sample. The [sampling-offset control and shell law](../../docs/research/cameras/fractional-shadows.md#what-does-labs-sample-read)
separate finite counts from independent-point probabilities. Agreement with 2½ does not prove dimension.
