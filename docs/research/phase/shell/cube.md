# Can the ball round into a cube without emptying its interior?

Yes, if the cube keeps the ball's **shell address**. [`ShellCube::equal_volume`](../../../../src/experimental/bend/shell_cube.rs) also keeps the amount of material fixed. A side-two cube rounds into a ball of radius $(6/\pi)^{1/3}$: the faces move **out**, the corners move **in**. The [volume calculation](#what-keeps-the-amount-of-material-fixed) fixes the scale of every intermediate shape.

This changes what each dot's address means. `Chart::Cube` reads the third share $w$ as depth. The address $(0,1/2,1/8)$ is on a face of that cube but only halfway to the skin of the ball. `ShellCube` keeps $w$ as enclosed volume all the way.

## Can the depth-read cube round directly into the ball?

**Not through convex solids with the same addresses and an unbroken boundary.**
Take the cube face address $(0,1/2,1/8)$. On the ball its radius is
$R(1/8)^{1/3}=R/2$, strictly inside; the opposite face address
$(1,1/2,1/8)$ meets it there. An injective continuous placement of the
closed cube takes its boundary to its boundary. If its convex images
converge to the ball, their boundary points cannot converge to a point
strictly inside: a supporting plane at each such point would have a
subsequence supporting the ball there. This rules out an uncut convex
rounding with these ends, **not** a nonconvex solid whose seam closes at
the end. Nor does a seam require interior dots to coincide halfway.

**Matched measurement.** Follow the same 256 `cover::plastic` dots
over 64 equal steps in each direction. Excess is the mean distance
travelled beyond the endpoint chord; deviation is the largest distance
of any sampled placement from its chord segment. The gap is the largest
nearest-dot distance over 9 × 9 probes on each of the six share faces,
in world units. It measures sampled coverage, not a certified hole;
some faces map into the interior at singular ends. A smaller gap alone
does not win: compressing the solid to a sheet makes it easier to cover.

| Cube → ball path | Mean excess | Max deviation | Least depth-pair distance | Worst face-probe gap |
| --- | ---: | ---: | ---: | ---: |
| Legs in turn | 1.309 | 1.654 | 0 | .377 |
| Legs staggered | .777 | 1.461 | 0 | .377 |
| `Picture::toward` | .508 | 1.457 | .157 | .443 |
| Interpolate the fan and its tilt separately | .453 | 1.525 | .157 | .420 |
| Same tilt, fitted slab taper | .441 | 1.361 | .157 | .377 |

The witness pair shares longitude $3/8$ and meridional share $5/8$,
with depths $1/4$ and $3/4$. In turn it coincides throughout the middle
half; staggered it coincides from $8/17$ to $9/17$. The in-turn path
also had 16 dot-steps shorter than $10^{-12}$; the other four had none.
For every measured frame the reverse path retraced the forward one
within $10^{-12}$.

With `Picture::toward`, fan, cap and fill all equal $t$, and slab is $1-t$.
It reads depth, but the cube corner jumps .093903 units by $t=10^{-9}$:
the cap/fan ratio controlling the inner meridian's tilt stays 1 instead
of tending to zero. Interpolating fan and this ratio from 0 to 1 gives
cap $t^2$ and removes that jump. Tapering slab as $(1-t)^4$ then matches
the endpoint's worst sampled gap. The fourth power was selected by the
measurement; nothing in the geometry requires it.

**Composed routes on the same fan and layers.** Over the 30 directed pairs of square, disk, bowl, sphere, cube and ball, use 256 `cover::crystal` dots, 64 equal steps, and a 5 × 5 × 5 inclusive share grid. Mean travel was 1.161 in turn, 1.004 staggered and 0.911 interpolating fan, cap/fan, slab and fill. The mean of each trip's worst nearest-dot probe distance was respectively 0.225, 0.233 and 0.241: shorter travel is not better coverage. The inner rim tilt vanishes at both square and sphere and so cannot interpolate their caps by itself. Interpolating the *outer* inclination instead refused some frames on five directed trips. `Route::together` uses the cap/fan coordinate; its zero limit is required by the geometry, but uniform progress in that coordinate is not proved to minimize travel. Each frame retains the form's measure identity.

**Why a surface dot can move quickly at the ball.** Write $t$ for progress
from ball to cube and $f=1-t$ for the fan. The cap is $f^2$. At the outer
meridian the Lambert placement gives $\sin^2(\theta/2)=f^3+f^2(1-f)^2/(4\pi)$,
so $\cos(\theta/2)$ opens as $\sqrt{3t}$ from the
closed pole. This is continuous, not an intermediate stop. Retiming all
legs by this angle would make the old progress quadratic in the new
progress near the ball: the pole sets off evenly but ordinary interior
dots set off at zero speed.

Running only the rim angle uniformly from $\pi$ to zero does not work
with the original layers either. Solving the same Lambert equation gives
$\mathrm{cap}=f\cos(\pi t/2)/\sqrt{f+t^2/(4\pi)}=1-t/2+O(t^2)$.
The inward layer then reaches $\mathrm{cap}(f+\sqrt{\pi}\,t)=1+(\sqrt{\pi}-3/2)t+O(t^2)$
of the curvature radius: it crosses the
center, so the form rightly refuses it. Changing the fill as well can
avoid this, but chooses a different path, not a clock for the current
one. Keep the existing composition.

The cap/fan limit matters for departures from **either the square or
the cube** toward the bowl, sphere or ball. On the straight path in motion
amounts, let $q=\mathrm{cap}/\mathrm{fan}$, constant and nonzero. As the
fan vanishes the squared sine at the inner edge tends to $q^2/(4\pi)$.
With $k=\sqrt{1-q^2/(4\pi)}$ the across coordinate therefore tends to
$(2u-1)k$ instead of the flat endpoint's $2u-1$, and the outward one,
measured from the inner edge, to $1/k$ times its flat value: the frame
keeps its area exactly and is still not the square. Every share off the
inner edge's midpoint jumps. This follows from the placement, not from
sampling; an area or volume check at each positive frame cannot detect
it. The far corners move furthest, by the hypotenuse of $1-k$ and
$2/k-2$: .045675 for a bowl target ($q=1/\sqrt2$) and .093903 for sphere
or ball ($q=1$), which a $5^3$ share grid including the boundary
reproduces at $t=10^{-9}$ within $10^{-7}$. A trip the other way arrives
through the same frames, so it ends with the same jump. With the ratio
itself tending to zero (cap as fan times $qt$) the same grid returns to
the square within $10^{-7}$.

Moving each dot on its endpoint chord has zero excess, but folds the
interior. At $t=5/8$, depth $1/8$, meridional share $1/2$, the signed
Jacobian determinant is −.08504 at longitude $1/16$ and +1.353 at
longitude $1/2$ (differentiate the two endpoint placements and blend
their columns). A check on just one depth pair would miss this fold.

**Changing the address.** The [Lab One sweep](../../../../viz/docs/lab.md#what-does-bend-keep) path (`compose=1`) avoids the depth constraint altogether: the third share is enclosed volume on *both* solids. Other families, such as $p$-norm balls for $2\le p\le\infty$, could use the same radial rule. For a star-shaped solid with boundary
radius $\rho(n)$ in direction $n$, the cone over solid angle $d\Omega$
has volume $\rho(n)^3\,d\Omega/3$. Conditional on that direction, the
radius is $\rho(n)w^{1/3}$. The radial law is shared by every such solid;
the angular law is not. Using uniform spherical directions for the cube
would underweight its corners.

Replay all frames, including their face-probe gaps, with
`cargo test --features experimental --test bend_travel cube_to_ball_with_the_same_addresses -- --nocapture`.

### Does squaring the fill give a clock for every rank?

**Measured.** Compare `Route::together` with the following trial, not a change to the route. Interpolate fan $f$, slab, fill $g$ and the outer rim's half-angle $\alpha$ uniformly between their endpoint values. Use fill $g^2$ instead of $g$. The half-angle is zero on the square, cube and disk, $\pi/4$ on the bowl, and $\pi/2$ on the sphere and ball. **Proved** by solving the Lambert equation above: the required cap is $f\sin\alpha/\sqrt{f+(1-f)^2/(4\pi)}$. The endpoints use their chart placements.

**Measured.** Use the same `cover::crystal` dots at 401 frames including the endpoints, with 400 equal progress intervals. Each entry gives **peak / evenness / spread / change**: the largest single-dot Euclidean move divided by its step's mean; the slowest and fastest step means as multiples of the trip's average step mean; the fastest step mean divided by the slowest; and the largest change between consecutive step means as a percentage of that average. Each row covers **both directions**, measured separately; their figures coincide at the precision shown. The last column is the number of refused frames (current / trial), the same at both counts. The Current columns are the pace of `Route::together` itself on all thirty trips.

| Trip, either direction | Current · 512 | Trial · 512 | Current · 8,192 | Trial · 8,192 | Refused |
|---|---:|---:|---:|---:|---:|
| Square ↔ Disk | 3.83 / 0.89–1.73 / 1.940 / 2.16 | 3.83 / 0.89–1.73 / 1.940 / 2.16 | 3.89 / 0.89–1.73 / 1.941 / 2.16 | 3.89 / 0.89–1.73 / 1.941 / 2.16 | 0 / 0 |
| Square ↔ Bowl | 3.67 / 0.91–1.53 / 1.682 / 1.92 | 3.67 / 0.87–1.58 / 1.811 / 2.00 | 3.69 / 0.91–1.53 / 1.683 / 1.92 | 3.69 / 0.87–1.58 / 1.814 / 2.00 | 0 / 0 |
| Square ↔ Sphere | 11.34 / 0.86–1.76 / 2.033 / 10.75 | 3.67 / 0.55–1.43 / 2.587 / 1.88 | 13.76 / 0.86–1.74 / 2.012 / 9.70 | 3.69 / 0.55–1.43 / 2.588 / 1.88 | 0 / 0 |
| Square ↔ Cube | 2.00 / 1.00–1.00 / 1.000 / 0.00 | 2.00 / 1.00–1.00 / 1.000 / 0.00 | 2.00 / 1.00–1.00 / 1.000 / 0.00 | 2.00 / 1.00–1.00 / 1.000 / 0.00 | 0 / 0 |
| Square ↔ Ball | 12.84 / 0.94–1.37 / 1.467 / 7.76 | 3.67 / 0.45–1.39 / 3.086 / 1.82 | 15.23 / 0.94–1.37 / 1.467 / 7.26 | 3.69 / 0.45–1.39 / 3.088 / 1.82 | 0 / 0 |
| Disk ↔ Bowl | 2.28 / 0.94–1.16 / 1.238 / 0.16 | 2.28 / 0.91–1.04 / 1.141 / 0.08 | 2.28 / 0.94–1.16 / 1.238 / 0.16 | 2.28 / 0.91–1.04 / 1.141 / 0.08 | 0 / 0 |
| Disk ↔ Sphere | 14.32 / 0.83–2.09 / 2.526 / 12.56 | 22.65 / 0.01–1.30 / 189.110 / 1.37 | 18.08 / 0.83–2.07 / 2.492 / 11.02 | 46.04 / 0.01–1.30 / 193.184 / 1.35 | 0 / 0 |
| Disk ↔ Cube | 3.46 / 0.91–1.57 / 1.724 / 1.75 | 3.46 / 0.91–1.57 / 1.724 / 1.75 | 3.50 / 0.91–1.57 / 1.725 / 1.75 | 3.50 / 0.91–1.57 / 1.725 / 1.75 | 0 / 0 |
| Disk ↔ Ball | 16.35 / 0.84–1.34 / 1.594 / 7.95 | 23.17 / 0.00–1.29 / 293.804 / 0.90 | 19.95 / 0.84–1.33 / 1.580 / 7.30 | 33.33 / 0.00–1.29 / 297.325 / 0.90 | 0 / 0 |
| Bowl ↔ Sphere | 18.40 / 0.81–1.70 / 2.113 / 6.01 | 22.70 / 0.00–1.53 / 331.025 / 0.92 | 26.93 / 0.81–1.67 / 2.074 / 4.94 | 46.52 / 0.00–1.53 / 338.119 / 0.90 | 0 / 0 |
| Bowl ↔ Cube | 3.46 / 0.91–1.43 / 1.563 / 1.59 | 3.46 / 0.87–1.44 / 1.659 / 1.63 | 3.50 / 0.91–1.43 / 1.563 / 1.60 | 3.50 / 0.87–1.44 / 1.660 / 1.63 | 0 / 0 |
| Bowl ↔ Ball | 20.05 / 0.68–1.32 / 1.934 / 2.96 | 23.02 / 0.00–1.29 / 549.584 / 1.01 | 26.12 / 0.68–1.32 / 1.934 / 2.61 | 43.84 / 0.00–1.29 / 555.425 / 1.01 | 0 / 0 |
| Sphere ↔ Cube | 10.88 / 0.85–1.61 / 1.888 / 9.34 | 3.46 / 0.59–1.25 / 2.112 / 1.48 | 13.20 / 0.85–1.60 / 1.869 / 8.40 | 3.50 / 0.59–1.25 / 2.111 / 1.49 | 0 / 0 |
| Sphere ↔ Ball | 49.02 / 0.00–2.00 / 115830 / 0.67 | 49.02 / 0.00–1.65 / 12004 / 1.69 | 296.05 / 0.00–2.00 / 110067 / 0.67 | 295.88 / 0.00–1.65 / 11407 / 1.69 | 0 / 0 |
| Cube ↔ Ball | 10.01 / 0.84–1.52 / 1.807 / 6.47 | 3.46 / 0.70–1.22 / 1.745 / 1.46 | 11.85 / 0.84–1.51 / 1.799 / 6.03 | 3.52 / 0.70–1.22 / 1.745 / 1.47 | 0 / 0 |

Replay the ordered rows with `cargo test --release --locked --offline --features experimental --test bend_travel squared_fill_route_pace -- --ignored --nocapture --test-threads=1`. The third decimal of a spread is not stable across probes: Bowl ↔ Sphere at 512 is 2.11347 and Sphere ↔ Cube at 8,192 is 1.86949 here, each within 0.00003 of the rounding boundary, and a separate probe of the same route recorded 2.114 and 1.870.

**Proved (local condition, not a clock).** Leaving the ball for the cube with fill $f^p$ gives inward depth $\mathrm{cap}(f^p+\sqrt\pi\,t)=1+(\sqrt\pi-p-1/2)t+O(t^2)$. Thus $p<\sqrt\pi-1/2$ crosses the centre immediately; every $p$ strictly above that threshold clears it locally. The square is sufficient there but not singled out. In rank $d$, volume inside a similar shell scales as $r^d$ and its boundary measure as $r^{d-1}$. Those identities relate **radius to content**, not **progress to fill**. In particular, reading $d-1$ as the clock would assign powers 2, 3 and 4 in ranks three to five without an equation equating progress to boundary measure.

**Measured conclusion: no.** All sampled frames exist, but even among trips that vary both cap and fill, the 8,192-dot cube–ball improvement comes with a disk–ball spread of 297.325 instead of 1.580 and a bowl–ball spread of 555.425 instead of 1.934. Squaring fill fails as a general improvement for the library's composed routes even in rank three.

### Why does the fill almost stop at the ball?

**Proved.** Let $h=1-f$ be the time left in a pure fill, $R=1/\sqrt\pi$
the outer radius and $w$ the volume share. The hollow radius is $Rh$.
The dot keeps its direction, and its cubed radius is its share between
the hollow and the rim: $r^3=R^3[w+(1-w)h^3]$. Thus for each fixed $w>0$
the linear and quadratic terms in $h$ vanish. To first order in the
remaining hollow **volume** $v=h^3$, the last radial step is

$$r(h,w)-r(0,w)=R\,\frac{1-w}{3w^{2/3}}h^3+O_w(h^6).$$

The expansion is not uniform at the centre: $w=0$ moves exactly $Rh$;
$w=1$ never moves. For all other dots the path is a straight segment.
The near-stop is the **clock**, not a detour or a stationary interval.
Linear hollow *radius* is already the current clock. Linear hollow *volume*
instead gives $f=1-\sqrt[3]{1-t}$ on the forward fill, without changing
any dot's path. It does not give every dot constant speed.

**Measured.** At $h=1/400$, averaging the leading term over 512 crystal
dots gives $6.083469\times10^{-9}$ in chart units; averaging their actual
last moves gives $6.083465\times10^{-9}$, about $1.7\times10^{-5}$ of
their average step over the trip. To test the same clock on composed
routes, re-time the **whole frame** inside the active fill window to the
progress at which the old hollow has the requested volume. Outside the
window keep the old time. Re-timing only one simultaneous bend would
change the path and would test a different claim.

**Measured spreads** (fastest step mean / slowest, 512 dots, 400 steps).
Both directions measured; the listed figures agree on reversal. The
shadow columns include composed `Project` legs because they move fill
and shadow together. A standalone projection changes dimension instead;
the ball–shadow bend does not change fill. Dashes denote no fill window.
No sampled frame was refused by either clock.

| Other endpoint | Ball: radius → volume | Shadow: radius → volume |
|---|---:|---:|
| Line | 121614 → 10.014 | 38.628 → 6.273 |
| Circle | 94302 → 9.093 | 41.444 → 5.765 |
| Square | 1.467 → 124.796 | 52.175 → 6.437 |
| Cylinder | 160819 → 10.014 | 51.081 → 6.273 |
| Torus | 139047 → 9.093 | 61.109 → 5.765 |
| Disk | 1.594 → 140.381 | 31.648 → 8.198 |
| Bowl | 1.934 → 88.618 | 14.015 → 12.607 |
| Sphere | 115830 → 3.870 | — |
| Cube | 1.807 → 172.309 | 54.766 → 6.273 |

**Decision:** do not adopt the volume clock across routes. It removes the
pure fill's near-stop, but when other bends still move near the ball it
compresses much of their travel into the last step. On cube–ball the
largest change of consecutive step means rises from 6.47% to 5070% of
the trip mean. Replay peak, spread, change and refusals for every directed
row, and the last-step prediction, with
`cargo test --release --locked --offline --features experimental --test bend_travel hollow_volume_pace -- --ignored --nocapture --test-threads=1`.

### What if only the fill amount counts volume?

**Measured trial, not the shipped bend.** Keep each other bend at its
usual progress and replace just the fill depth $f$ by
$1-\sqrt[3]{1-f}$. This also covers the fill component of a composed
projection. The following are spreads of step means over 400 steps;
both directions agree at this precision. All 34 directed trips accepted
every sampled frame at both counts, including the shadow trips.

| Other endpoint | Ball, 512 / 8,192 dots | Shadow, 512 / 8,192 dots |
|---|---:|---:|
| Line | 9.537 / 9.525 | 7.343 / 7.334 |
| Circle | 10.261 / 10.239 | 7.909 / 7.891 |
| Square | 1.686 / 1.680 | 9.922 / 9.923 |
| Cylinder | 12.611 / 12.605 | 9.711 / 9.706 |
| Torus | 15.130 / 15.149 | 11.661 / 11.676 |
| Disk | 2.033 / 2.024 | 7.036 / 7.009 |
| Bowl | 2.220 / 2.217 | 3.046 / 3.055 |
| Sphere | 3.870 / 3.896 | — |
| Cube | 2.022 / 2.016 | 10.412 / 10.408 |

**Proved tradeoff.** The shell formula now reads
$r^3/R^3=w+(1-w)(1-f)$, so the shell gives equal volume per share and the filled fraction
is precisely $f$. But opening the full ball by $p$ moves the centre
share $w=0$ by exactly $R\sqrt[3]{p}$. Relative to the existing
endpoint bound $2.5\sqrt p$, this grows as $p^{-1/6}$; no fixed change
of the bound's coefficient repairs it for all sufficiently small $p$.
The crystal's midpoint order shares never sample $w=0$.

**Decision: keep the radius clock.** The volume clock passes the sampled
mean-pace targets but fails the inclusive endpoint test
`compatible_routes_leave_each_end_without_a_jump`. At $p=10^{-9}$ beside
the ball, the measured centre displacement is $5.64190\times10^{-4}$;
the bound is $7.90569\times10^{-5}$. This is still continuous, but
continuity alone is weaker than the limit already held for every share.
Replay the endpoint witness and all directed pace rows with
`cargo test --release --locked --offline --features experimental --test bend_travel fill_coordinate_pace -- --ignored --nocapture --test-threads=1`.

## What solid lies between the endpoints?

Write $t$ for progress from ball to cube, $a=1-t$, and $R=1/\sqrt{\pi}$ for the chart ball's radius. `ShellCube::at` matches the chart scale with center $(0,aR,0)$ and half-width $h=aR+t$. The [fixed-volume motion](#what-keeps-the-amount-of-material-fixed) chooses a different center and half-width. In either case the boundary about that center satisfies

$$a\lVert p\rVert_2^2+t\lVert p\rVert_\infty^2=h^2.$$

This is one convex solid throughout: a weighted sum of convex squared norms defines its interior. Intermediate faces are ellipsoid patches meeting along equal-coordinate seams; their normals need not agree there. No progress exponent is fitted. Scale a boundary point by $\sqrt[3]{w}$ about the center and the similar shell encloses fraction $w$ of the volume. Distinct positive shells never meet. Replacing $t$ by $1-t$ retraces every point.

## Which angular measure does the shape need?

**Proved.** Simply stretching each sphere ray to the new boundary would give a longer ray more volume but no more dots. Instead, work in one of the 48 wedges given by coordinate signs and order of magnitudes. Write its ray as $(1,x,y)$ with $0\le y\le x\le1$. The largest coordinate on the boundary is $m=h/\sqrt{1+a(x^2+y^2)}$. The determinant for $(s,sx,sy)$ is $s^2$, so this ray's cone volume over $dx\,dy$ is $m^3\,dx\,dy/3$. Integration first over $y$, then over $x$, gives two normalized quantiles:

$$G_a(y\mid x)=\frac yx\sqrt{\frac{1+2ax^2}{1+a(x^2+y^2)}},\qquad F_a(x)=\frac{A(ax^2)}{A(a)},\qquad A(z)=\arctan\sqrt{1+2z}-\pi/4.$$

At $a=0$ the limits are $G=y/x$ and $F=x^2$: uniform area on the cube face. Read $F,G$ from the existing ball's direction ($a=1$), invert them at the frame's $a$, and restore the signs and axis order. The inverses use one tangent and square roots, not a per-dot search: with $q=\tan(F A(a))$, $x=\sqrt{2q/a}/(1-q)$ and $y=xG\sqrt{(1+ax^2)/(1+ax^2(2-G^2))}$. At the face center $x=y=0$. Adjacent wedges agree: $x=1$, $y=x$ and $y=0$ are carried to themselves. Each wedge keeps its cone probabilities; all 48 have the same volume by symmetry. Together with the radial identity this proves uniform **normalized** volume in each frame, not constant total volume or constant inter-dot spacing. The total volume is $16h^3 A(a)/a$, tending to 8 at the cube.

## What keeps the amount of material fixed?

The chart ball inherits its radius $1/\sqrt\pi$ from a **surface** of area 4. Its **volume** is $4/(3\sqrt\pi)$, so the side-two cube holds $6\sqrt\pi$ times as much. Keeping all the dots and even their exact volume *fractions* does not remove that scale change.

`ShellCube::equal_volume` fixes the center at the origin. Set the [integrated volume](#which-angular-measure-does-the-shape-need) to 8 and solve for just the half-width:

$$h^3=\frac{a}{2A(a)}\quad (a>0),\qquad h=1\quad (a=0).$$

At the ball $A(1)=\pi/12$, giving radius $(6/\pi)^{1/3}$. At fixed $h$, each wedge's volume decreases as $a$ rises, since its integrand is proportional to $(1+a(x^2+y^2))^{-3/2}$. So $h$ grows toward the ball and its radius bounds every coordinate throughout. In contrast, fix the **corner distance** $d$ by putting $h^2=d^2(1+2a)/3$. The integrand now increases with $a$ since $x^2+y^2\le 2$. At fixed volume the corners must retreat.

For a uniform input, the two angular ranks assign a cone its fraction of the solid, and $w$ assigns a fraction of that cone. With the scale fixed by volume, a patch of share space of size $p$ therefore holds **$8p$ units of volume at every frame**. If the input dots cluster, carrying their labels carries that bias too. Neither the volume law nor the labels preserve pairwise distances.

Replay `cargo test --locked --offline --features experimental --lib bend::shell_cube`. Finite differences of the placed points check the signed volume per unit of shares against 8, including near both ends. The test also checks the fixed center, seam and corner, and that $w=1/8$ reaches half the boundary distance.

## Does the shorter path keep the corners covered?

**Measured at chart scale**, using `ShellCube::at`, not the fixed-volume motion above. The same 2,048 `cover::crystal` dots, 32 equal slider intervals, chart-coordinate units. The shell sweep and the composed depth-read route each gave the following figures in both directions. Travel is mean summed distance between sampled frames, not exact arc length; chord is mean distance between that reading's own endpoints. For coverage, take the worst nearest-dot distance among six cube face centers, twelve edge midpoints, and eight corners respectively. These are probes, not bounds on the largest hole.

| Cube address | Travel / chord | Face / edge / corner, volume dots | Face / edge / corner, same angles with $w=1$ |
|---|---:|---:|---:|
| Depth, cap as a share of the fan | 1.510 / 1.051 | 0.127 / 0.160 / 0.206 | 2.000 / 2.000 / 2.000 |
| Shell, squared-norm blend | 0.764 / 0.758 | 0.108 / 0.167 / 0.238 | 0.070 / 0.073 / 0.075 |

The shell path is nearly straight. Its outer shell covers all six faces, whereas $w=1$ names only one face in the depth address. That does **not** make it a better finite cube cover: with the actual radial shares, the shell reading missed the worst corner by more. A comparison must name the cube address as well as the scale.

Recompute the table for the current routes with `cargo test --features experimental --lib shell_cube_compares_travel_and_the_outer_shell -- --ignored --nocapture`. Its sampled distances are measurements, not tolerances for future routes. The ordinary tests check that the six axial addresses reach their signed face centers and move halfway in at $w=1/8$, that cubed shell radius gives $w$, and that the local volume determinant agrees with the integrated volume.

## What if a ray leaves the solid and enters it again?

The [shell address above](#what-solid-lies-between-the-endpoints) assumes that every radius from the center to the boundary is occupied. A nonconvex solid need not satisfy that assumption. Fix a center and a unit direction. Let its occupied radii be sorted disjoint intervals $[a_i,b_i]$ of positive length. In Euclidean three-space their weights per unit solid angle are $m_i=(b_i^3-a_i^3)/3$. Write $M=\sum m_i$. A radial share $w$ selects mass $wM$, **not** distance $w\max b_i$.

Skip whole intervals until the remaining mass $v$ lies in the selected interval. Its radius is $(a_i^3+3v)^{1/3}$. At an internal tie choose the **start of the next interval**; at $w=1$ return the last endpoint. An empty or zero-mass ray has no radial address. One interval $[0,b]$ gives the shell radius $b\sqrt[3]{w}$; on a hollow interval $[a,b]$, share zero starts at $a$, not at the center. At a true gap the left limit is $b_i$ and the value at the tie is $a_{i+1}$. No continuous map from a connected interval can visit both components without placing a dot in the gap.

The witness has occupied intervals $[0,1]$ and $[2,3]$: the cut is $1/20$, not halfway, and at the cut itself the radius is 2. Shares just below the cut stay in $[0,1]$, shares from it on land in $[2,3]$, and the occupied volume up to each returned radius, integrated independently of how the interval was chosen, equals the share within $10^{-15}$. One interval $[0,4]$ at share $1/8$ gives radius 2, the hollow $[2,3]$ at share 0 gives 2, and an empty ray gives none. Replay `cargo test --features experimental --lib a_ray_through_a_gap`.

This is a **conditional** radial reading. To fill the entire solid uniformly, the angular transport must give each solid angle density proportional to its $M$. Empty directions get zero mass. Moving the center requires recomputing both the intersections and the angular weights; a dot's address need not persist. Neither step follows from the radial inverse alone.

The same cumulative-mass rule works with another volume primitive, but the metric chooses it. In curvature $-1$, geodesic polar volume per unit solid angle is $\sinh^2(r)\,dr$, so use differences of $\sinh(2r)/4-r/2$ and invert that primitive, not the Euclidean cube. Negative curvature and a disconnected ray are independent conditions. This calculation takes occupancy and metric as inputs; it does not show which recurrence produces them.
