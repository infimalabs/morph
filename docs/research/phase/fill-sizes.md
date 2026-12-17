# Fill sizes: what it costs to close the last hole

The centres stay where a cover puts them; only the sizes of the dots drawn on them change. These notes ask how much ink closes the last hole of the golden disk and of the solid ball, and which dots must grow to do it. Where the centres come from and how far apart they sit is in [cover readings: spacing, sheets and persistent addresses](cover-readings.md); the golden–plastic widths compared first are [defined there](cover-readings.md#when-does-a-large-dot-on-the-golden-disk-sit-next-to-a-small-one).

## Can the nearest pair tell how large the last hole is?

**No.** Two pairs on the unit disk’s horizontal axis have the same gap of 1: the sites at $-\tfrac12,\tfrac12$ and the sites at $0,1$. Give each site a mark of radius 1 (two disk areas of nominal ink in either pair). The second pair covers the disk because its mark at the origin already does. The first leaves the top and bottom of the disk uncovered.

In the symmetric pair the squared distance to the nearer site is $x^2+y^2+\tfrac14-|x|\le\tfrac54$, with equality at $(0,\pm1)$. It needs radius $\sqrt5/2$. In the other pair the origin gives the upper bound 1 everywhere, and $(-1,0)$ attains it. Replay both with `cargo test --locked --offline --features experimental --lib equal_pair_gaps_leave_different_disk_holes`.

Checking just the circumference can also miss a hole. With 20,000 fixed golden centres and positive supergolden widths, [the equal-ink replay](#does-a-different-cubic-turn-close-the-last-hole-sooner) covers the rim at 4.374 disk areas of ink but leaves an interior point uncovered even at 4.414.

### Can a requested radius certify coverage?

For these two layouts, **even the entire boundary can give the wrong answer**.
In the closed unit disk ($d=2$) or solid unit ball ($d=3$), place sites at
$\pm a e_i$ on every coordinate axis, $0<a\le1$. At $x$ with $t=|x|$ the
squared distance to the nearest site is
$$
t^2+a^2-2a\max_i|x_i|\ \le\ t^2+a^2-2at/\sqrt d.
$$
The right side is convex in $t$, so the two endpoints bound every cell
corner and boundary extremum. Both bounds are attained: at the origin
and at $(1,\ldots,1)/\sqrt d$. The squared covering radius is therefore
$R^2=\max(a^2,1+a^2-2a/\sqrt d)$.
The last hole moves from the boundary to the centre as $a$ crosses
$\sqrt d/2$; at that value both need the same radius.

At $a=1$ the origin wins. Radius $15/16$ covers the whole boundary in
both dimensions but misses the origin. Radius 1 covers, including equality.

At $a=1/2$ the diagonal wins. Round $R$ outwards to multiples of $1/64$:
the disk gives $[47,48]/64$ and the ball $[52,53]/64$. To reproduce
both brackets, test the two ends and their midpoint $s$. Here
$5/4-s^2>0$, so $s<R$ exactly when $d(5/4-s^2)^2>1$.
In both cases the lower end is below $R$ and even the midpoint is above
it. Rounding to nearest on that grid would accept a radius too small.

Given **only** a bracket $[L,U]$, accept $r\ge U$, reject $r<L$ and
otherwise report undecided. Thus $r=L$ needs the extra comparison above
to reject it. These enclosures use the symmetry of the sites, not an
error allowance for the rounded [solid-ball readings](#what-sizes-close-the-skin-of-the-solid-ball).

## Do the alternating widths fill the golden disk better?

**Better than one shuffle, worse than equal widths.** Keep the golden centers fixed. Give each circular dot radius $H w_i$, with the weights scaled to mean square one. The smallest $H$ that covers a region $S$ is $\max_{x\in S}\min_i\|x-p_i\|/w_i$. Its cost in units of the unit disk's area is $N H^2$: count the full area of every dot, including overlaps and the part clipped at the rim. This asks what it costs to close the **last** hole, not what fraction is covered at a chosen radius.

| Centers | Equal widths | Golden–plastic widths | Same widths shuffled |
|---:|---:|---:|---:|
| 256 | 3.526–3.534 | 5.258–5.269 | 6.450–6.461 |
| 1,024 | 3.119–3.127 | 4.672–4.682 | 7.224–7.236 |
| 20,000 | 3.162–3.170 | 5.797–5.807 | 7.193–7.204 |

The table gives outward-rounded intervals for **both** the circumference and the closed disk. The two searches are separate: the largest hole witnessed on the rim also supplies the disk's lower bound, and no interior cell exceeds its upper bound. At 20,000 dots the rim witnesses lie at 0.680, 0.771 and 0.298 turns, respectively. The widths from the two turns beat the fixed shuffle (PCG64, seed 0) at all three counts, but cost about 83% more area than equal widths at 20,000. The positions and their unweighted holes are identical. The circumference is one precise reading of *skin*; this is not a result about a spherical shell or a moving lift.

Replay: `cargo test --release --test golden_budget`. The [calculation](../../../tests/golden_budget.rs) tests each end of the interval. At the lower cost it finds a gap. At the upper cost it merges the arcs covered by the dots on the unit circumference. For the closed disk it also checks every dot's circumference: any remaining interior hole would expose an arc inside the target, not covered by another dot. These are numerical brackets, not exact maximizers.

### Does a different cubic turn close the last hole sooner?

Keep the centers and area budget above. For each $q=-2,-1,0,1,2$, take the positive root $r$ of $r^3-qr-1=0$. Compare golden's turn to $+r,-r,+1/r,-1/r$ modulo one. At $q=-1,-2$ the growing reciprocal roots are **supergolden** and **supersilver**, respectively. Polynomial reversal replaces $r$ by $1/r$; reversing a circle turn negates it instead. The [word calculation](../../../tests/phase/words.rs) brackets each noninteger reading between consecutive even grid words and uses the odd word between them. The exact integer $r=1$ wraps to zero. At $q=2$, $\varphi=1+1/\varphi$ gives the same word in both polynomial directions.

Widths depend only on the folded difference. Swapping the two clocks *in the width*, or reversing both, negates the difference and changes no width. Reversing just the comparison turn generally changes the pattern. The 20 named choices give 15 distinct width sequences including equal widths; the fixed shuffle is a separate control. Below are the best **nonconstant** widths for each target. At the winner's upper cost the replay verifies that every other nonconstant candidate still leaves a gap.

| Centers | Best on circumference | Best on closed disk | Equal widths, either target |
|---:|---|---|---:|
| 256 | $-1/\mathrm{supersilver}$, 3.474–3.482 | same, 3.474–3.482 | 3.526–3.534 |
| 1,024 | $+\mathrm{supergolden}$, 4.046–4.055 | $-\mathrm{supergolden}$, 4.077–4.086 | 3.119–3.127 |
| 20,000 | $+\mathrm{supergolden}$, 4.365–4.374 | $-\mathrm{supergolden}$, 4.392–4.401 | 3.162–3.170 |

At 256 dots there **is** a small gain on both targets with the same golden positions. It does not persist at the two larger counts. Rim and disk can also disagree: at 20,000 dots the positive supergolden turn wins the rim among variable widths, but has an interior witness at radius 0.057 with cost above 4.414. The negative turn closes the whole disk sooner. These are finite covers, not a preferred field or evidence of a change in dimension.

### How much of the disk looks filled before the last hole closes?

At 20,000 fixed golden centers, **equal widths cover more area at all three ink budgets**, both inside radius 0.9 and in the outer annulus. At one disk area of ink, the golden–plastic beat covers **83.810%** of the annulus, against **82.452%** when those same widths are shuffled. Yet it covers less of the whole disk: 82.804% against 82.943%.

| Nominal ink (disk areas) | Mark | Whole disk covered (%) | Interior (%) | Outer annulus (%) |
|---:|---|---:|---:|---:|
| 0.64 | Equal | 63.846 | 64.000 | 63.191 |
| | Beat | 61.418 | 61.398 | 61.502 |
| | Shuffled | 61.663 | 61.770 | 61.207 |
| 1.00 | Equal | 91.355 | 91.655 | 90.074 |
| | Beat | 82.804 | 82.568 | 83.810 |
| | Shuffled | 82.943 | 83.058 | 82.452 |
| 1.44 | Equal | 99.786 | 99.934 | 99.156 |
| | Beat | 94.456 | 94.032 | 96.266 |
| | Shuffled | 93.987 | 94.084 | 93.570 |

On the whole disk this fixed shuffle covers more than the beat at 0.64 and 1.00 disk areas of ink. At 1.44 the order reverses: 94.456% for the beat against 93.987% for the shuffle. The beat covers more of the annulus at all three budgets. This compares one permutation, not an average over shuffles; no center moves.

Replay: `cargo test --release --test golden_fill -- --nocapture`. Nominal ink counts the full circles; coverage counts their **union clipped to the target**. The replay integrates the exposed dot arcs inside each target and the covered arcs of its rim, then subtracts the inner disk from the whole disk to get the annulus. Each percentage uses its region's own area and is rounded to 0.001 percentage point. Disjoint circles, coincident circles, and the known lens area of two unit circles one unit apart check the integration. The interior and annulus account for 81% and 19% of the total area.

### Does splitting the widest dot help it fill the disk?

At 256 golden centers, split four of every 32 consecutive addresses (eight equal-area bands). Choose the four **widest**, the four with the largest signed forward difference $w_{i+1}-w_i$, or four drawn without replacement (PCG64, seed 0). The difference uses the next clock reading, including at the last address; it is not a spatial gradient. Score ties go to the earlier address. Use the same random selection for both clock directions.

Replace each chosen center with two on its original circle, half a scaled length along the arc to either side; the unit disk has scaled radius 16. Each daughter has weight $w_i/\sqrt2$, so there are now 288 centers but the nominal ink at every common radius is unchanged. The table gives outward-rounded bounds on **split cost minus unsplit cost**. Positive means the last hole costs more to close; an interval containing zero does not resolve a change.

| Plastic turn relative to fixed golden | Selection | Rim cost change | Closed-disk cost change |
|---|---|---:|---:|
| $+1/\rho$ | Widest | +0.555 to +0.575 | +0.555 to +0.575 |
| | Rising | −0.010 to +0.010 | −0.010 to +0.010 |
| | Shuffle | −0.010 to +0.010 | −0.010 to +0.010 |
| $-1/\rho$ | Widest | +0.500 to +0.520 | +0.500 to +0.520 |
| | Rising | −0.010 to +0.010 | +0.105 to +0.125 |
| | Shuffle | +0.080 to +0.100 | +0.080 to +0.100 |

Splitting the widest marks **hurt** in both directions. For the reversed turn, selecting by the signed difference did worse on the whole disk than the matched shuffle and better on the rim, where its own change was unresolved and the shuffle's was a loss. For the turn as given, the two selections are not resolved against each other. This rules out width alone as a reliable split signal for this placement rule, not every possible refinement. Merging saved siblings along their angular bisector and adding their squared weights restores both baseline costs within $10^{-12}$. This is a change in sample count, not in chart dimension. Replay: `cargo test --release --test golden_budget splitting_and_merging_finite_ink`.

## What sizes close the edge?

**At each measured count, two edge cells set the common radius.** Their shared corner on the rim is the farthest point of both cells. Giving each edge dot its own radius lets all the interior dots share a smaller one. No centre moves.

For $N$ centres, place the dot of zero-based rank $i$ at distance $\sqrt{(i+1/2)/N}$ from the origin and angle $i$ golden turns. Measure cell radii in spacings $s=\sqrt{\pi/N}$. The cell consists of points in the closed disk at least as close to its dot as to any other. Its radius is the distance from the dot to the farthest such point. These mathematical radii cover the disk by construction. [`experimental::fill::radii`](../../../src/experimental/fill.rs) rounds distances to floating point, not necessarily upward.

Count dots **after** each owner: $j=N-1-i$. The two owners in each row agree within $10^{-9}$ spacings; each $j$ is one less than a Fibonacci number. The edge band is $j+1/2<4\sqrt{\pi N}$. The remaining cells share the largest interior radius when only the edge dots vary.

| Centres | Largest radius (spacings) | Later arrivals for each owner | Equal ink | Only edge varies | Own radius everywhere |
|---:|---:|---:|---:|---:|---:|
| 1,000 | 0.9962 | 54, 88 | 3.118 | 1.879 | 1.553 |
| 5,000 | 1.0221 | 143, 232 | 3.282 | 1.856 | 1.431 |
| 20,000 | 1.0037 | 232, 376 | 3.165 | 1.866 | 1.434 |

Ink is the sum of squared radii in unit-disk coordinates, counting overlaps and spill. At 20,000 dots the equal-radius cost falls inside the independently computed interval 3.162–3.170 above. None of the three rules establishes the least possible ink.

Replay: `cargo test --locked --offline --release --features experimental --lib only_the_edge_of_the_golden_disk -- --ignored`. The test checks both owners, each maximum within $0.00005$ spacings, every interior radius at most 0.771 spacings and each ink cost within 0.005 disk areas. A default test checks the sizing rule at 51, 52 and 256 dots, with zero, one and many interior dots respectively.

**What if a dot must not change size when its neighbour arrives?** Measure radius in ideal spacings $s_n=\sqrt{\pi/n}$, not screen pixels. In these units the golden centre at address $i$ has radius $\sqrt{(i+1/2)/\pi}$ and a fixed angle, independent of count. Its cell can nevertheless change when one dot arrives. The table separates the largest surviving radius change from its root mean square over the $n$ survivors; the newborn has no previous radius.

| Counts | Largest change | RMS change | Newborn radius | Extra ink before | Extra ink after |
|---|---:|---:|---:|---:|---:|
| 256 → 257 | .40981 | .03381 | .66108 | .017560 | .019030 |
| 1,024 → 1,025 | .23405 | .00931 | .77499 | .002488 | .002334 |
| 5,000 → 5,001 | .36100 | .00655 | .67969 | .000841 | .000757 |

The extra ink buys **zero** change in surviving radii in spacing units: for each address take its largest normalized Fill radius over all requested counts where it exists. This is the *least* fixed profile that dominates those Fill profiles, not a least-ink unconstrained cover. Every original cell is still covered at every requested count, up to the original cell calculation's rounding. The physical radii still scale with $s_n$.

| Every integer count from → to | Worst extra ink over Fill | Peak endpoint ink | Peak ink including birth |
|---|---:|---:|---:|
| 256 → 512 | .728756 | 2.664058 | 2.669451 |
| 1,000 → 1,024 | .051232 | 1.932648 | 1.934547 |
| 5,000 → 5,024 | .018061 | 1.874563 | 1.874882 |

**How does the newborn arrive without a pop or a hole?** In spacing units the target disk grows from radius $1/s_n$ to $1/s_{n+1}$. First hold the old target and grow the new radius continuously from zero. The old dots already cover it. Then hold every dot fixed and expand the target; even the *larger* target is covered now. Rescale the picture to keep the displayed rim fixed. Both motions can ease to rest at their join; deletion follows the reverse path. This proves coverage between counts for this schedule, **not** for arbitrary simultaneous changes in size and zoom. No random motion or padding is needed in the geometric construction.

Writing $S_n$ for the sum of the first $n$ squared profile radii in spacing units, endpoint ink is $\pi S_n/n$ disk areas. The birth peak comes just before expansion, at $\pi S_{n+1}/n$. **Measured:** the price of quiet widths depends on the count range: fixing them over a doubling costs far more than over a single addition. Replay both tables with `cargo test --release --locked --offline --features experimental --lib fill::tests::growth -- --ignored`; the replay asserts every figure of both, and checks no covering.

**Minimum ink alone does not preserve the dot pattern.** Let $C_N$ be the least sum of squared radii covering the closed unit disk with these centres fixed and zero radii allowed. Area gives $C_N\ge1$: the area of the union cannot exceed the sum of the disk areas. Conversely, the innermost centre is at distance $\delta=1/\sqrt{2N}$ from the origin. Give it radius $1+\delta$ and every other centre radius zero. The power of site $i$ at $x$ is $|x-p_i|^2-r_i^2$; its power cell is where this is smallest. Throughout the unit disk the first power is nonpositive and all others are nonnegative. The active site therefore covers its entire clipped power cell, the whole disk, without any sampling.

Hence $0\le C_N-1\le 2/\sqrt{2N}+1/(2N)$. At 1,000, 5,000 and 20,000 dots the exhibited totals are at most **1.045222, 1.020101 and 1.010026** disk areas: gaps to the lower bound of at most 0.045222, 0.020101 and 0.010026. `one_active_site_covers_the_disk_below_the_own_cell_budget` verifies those bounds even with the active radius rounded up to the next multiple of $2^{-24}$. This is a bound on the unconstrained optimum, **not** a recommendation for the viewer. To minimize ink and still see an even field of dots requires a further constraint, such as a maximum radius in spacings; requiring each dot to cover its own cell is another, stronger choice.

**How much ink with a radius cap?** Fix every centre and cap every radius at $R=1.03\sqrt{\pi/N}$. A dot need not cover its entire *unweighted* cell: it can share that work with its neighbours. Six simultaneous updates, each setting a radius to the reach of its clipped power cell, give the following numerical bounds on the least total, in disk areas:

| Centres | Own-cell total (upper) | Capped construction (upper) | Capped lower bound | Unresolved gap, at most |
|---:|---:|---:|---:|---:|
| 1,000 | 1.553 | 1.491945 | 1.000582 | .491363 |
| 5,000 | 1.431 | 1.395667 | 1.000609 | .395058 |
| 20,000 | 1.434 | 1.407248 | 1.000364 | .406884 |

Start with the own-cell radii. The update covers the old power cells simultaneously. For the final check add $10^{-9}\pi/N$ to every squared radius (which leaves all power bisectors unchanged), then recompute the cells using the final radii. For each site, intersect its power half-planes against sites within $3R$ and clip to the closed unit disk. Omitting a half-plane only enlarges the cell. Even in that enlarged cell the farthest vertex, rim intersection or arc extremum is within the site's radius. This is a floating-point coverage check, not a pixel count or an optimality claim.

For the lower bound take $\lfloor2/R\rfloor$ equally spaced rim witnesses. Their pairwise distance exceeds $2R$, so each needs a different dot. For witness $z$ and eligible centre $p$, let $d=|z-p|$, $h=1-p\cdot z$, and $b=|\det(p,z)|$. The circle of radius $d$ reaches beyond the supporting tangent at $z$: the triangle with base $2b$ on that tangent and height $d-h$ lies outside the disk. Even the best eligible centre therefore spills at least $\min_{p:\,d\le R} b(d-h)$ area. Sum over witnesses, divide by $\pi$, and add one for the target disk. The table rounds these measured evaluations down and the feasible totals up. **Measured.** Replay the table, which the default tests do not run: `cargo test --release --features experimental --lib capped_power_cells -- --ignored --nocapture`.

**No size read off the index supplies this.** Compare golden's turn with $1/r$ for plastic, supergolden, supersilver, silver and $\sqrt5$, with $1/r^2$ for the three cubics, and with each comparison turn reversed: 16 laws. At 20,000 dots the correlation between the folded difference and the edge dots' cell radii stays within $\pm0.02$ for every one.

**An edge dot's radius is not a rule in its later arrivals alone.** In spacings, the dot with $j$ later arrivals lies $(j+\tfrac12)/(2\sqrt{\pi N})$ below the rim to first order, and successive dots step $2\sqrt{\pi N}/\varphi$ along it. So the edge pattern depends on $j$ and on the rim's length $2\sqrt{\pi N}$ in spacings. Between 5,000 and 5,001 dots no edge radius moves by more than 0.001. The dot with 376 later arrivals has radius 0.656 at 5,000 dots and 1.004 at 20,000.

**A flat model in later arrivals and rim length.** **Measured.** Let $L=2\sqrt{\pi N}$ and write $\langle x\rangle$ for $x$ minus its nearest whole number. Keep only these first-order terms: with the dot at the origin, the dot $m$ places later sits at $(L\langle m/\varphi\rangle,\ m/L)$, and the rim is the line $y=(j+\tfrac12)/L$. These are the representatives nearest in longitude of the flat lattice $(L(m/\varphi-k),m/L)$, $k,m\in\mathbb Z$. $R(j,L)$ is the distance from the origin to the farthest corner of the region below the rim that is nearer the origin than to any other such dot with $m\le j$, since only $j$ later dots exist; negative $m$ are earlier dots. In the measurements, Fibonacci offsets $m$ alone suffice: cutting with every offset within three rim lengths gives the same largest errors. Over every one of the last $4\sqrt{\pi N}$ dots, $R(j,L)$ is within 0.037, 0.013 and 0.012 spacings of the exact cell radius at 1,000, 5,000 and 20,000 dots. The largest errors fall on the dots with 199, 88 and 1,002 later arrivals. The model leaves out rim curvature and every second-order term of depth. The largest $R$ is within 0.005 of the exact largest. It falls on one of the two dots that share the exact largest: 88, 143 and 376 later arrivals.

**To second order in $1/L$.** **Measured.** Let $\varrho=L/(2\pi)$, the disk's radius in spacings. The dot with $j$ later arrivals lies $\varrho\bigl(1-\sqrt{1-(j+\tfrac12)/N}\bigr)$ below the rim; to second order this depth is $z(j)=(j+\tfrac12)/L+\pi(j+\tfrac12)^2/L^3$. Write $a_m=L\langle m/\varphi\rangle$, and set the rim to be the circle of radius $\varrho$. Relative to the dot, the dot $m$ places later sits at $\bigl(a_m(1-z(j-m)/\varrho),\ z(j)-z(j-m)-a_m^2/(2\varrho)\bigr)$. Its arc shrinks by its depth over the radius, and the rim's bend lowers it by the arc squared over twice the radius. Cut with the same Fibonacci offsets. The farthest corner then gives $R_2(j,L)$ within 0.0048, 0.0004 and 0.0009 spacings of the exact cell radius over every one of the last $4\sqrt{\pi N}$ dots at 1,000, 5,000 and 20,000 dots, against 0.037, 0.013 and 0.012 at first order. With the dots placed exactly, the Fibonacci offsets alone reproduce every edge radius to $10^{-11}$, so at these counts no other dot changes an edge dot's radius.

The [edge replay](#what-sizes-close-the-edge) also checks both rim models.

### Can the turn supply the neighbours without searching?

[`Radii::golden`](../../../src/experimental/fill.rs) takes a count and deals the
unit disk with `cover::golden`. It tries both signs of each Fibonacci gap that
stays within the deal. These are proposals from the convergents of the ideal
golden turn, **not** an assumption about every count of the stored turn.
At the centre negative indices do not exist; at the rim future dots do not
exist. Neither end needs a fitted band width.

**Why the proposed neighbours suffice.** With at most two sites the
reader can check every pair directly. For three or more distinct sites
the cut about $p$ from $q$ is
$2(x-p)\cdot v\le1$ with $v=(q-p)/|q-p|^2$. The convex hull of these
vectors and zero proposes a cyclic list of cuts. Zero on its boundary marks
an open cell. Equal lists of index offsets can be tried between ranks without
assuming they hold there. The [certificate](../../../src/experimental/fill/hull/dealt.rs)
checks the **supplied rounded sites**, not the inverted vectors.

1. Every site occurs in positively oriented triangles. Interior edges pair
   in opposite directions, leaving one convex boundary. To check the latter,
   each boundary walk turns strictly left and the walks together have just
   one local minimum in lexicographic order. Each full turn of the edge
   directions gives one such minimum, so there is one walk making one turn.
   Away from the edges, the number of covering triangles equals the winding
   number of their summed boundaries: one inside, zero outside. Thus there
   is neither a gap nor an overlap.
2. Lift each site $p$ to height $|p|^2$ and interpolate on the triangles.
   Across each interior edge the opposite site must lie strictly outside
   the other triangle’s circumcircle, hence above its lifted plane.
   Slopes along any crossing line can only increase. Lines through vertices
   follow by continuity, so the surface is convex, with no flat joins.
3. For a query $x$, subtract the linear function $2x\cdot p$ from the
   height. At sites this orders squared distances to $x$ exactly. If two
   sites tie for nearest, the whole segment between them minimizes the
   adjusted height by convexity. It lies in a single supporting face,
   hence joins neighbours. Clipping to the disk cannot create a missing
   site pair.

A square has a flat join on either diagonal. The certificate refuses
the tie rather than choosing a diagonal. Missing edges and uncertain signs
also send the reader to the general hull; Fibonacci gaps alone prove nothing.

**Measured, native release.** At 100,000 shipped golden sites, constructing the
neighbours took 27.54 ms by the hull and 3.65 ms by the checked fans. Including
the same cell reads: 43.55 and 17.81 ms, excluding placement. Every radius
agreed bit for bit. The Lab's rounded display vertices are not this input.
Plastic and crystal use their first two shares on the disk, not a golden turn
and a radial rank; this result does not supply their neighbours.

Replay: `cargo test --locked --offline --release --features experimental --lib dealt_gaps_and_reading_times -- --ignored --nocapture`
prints gap counts and timings for all three sources and the textbook golden
placement at 1,000 and 100,000 sites. At both counts it checks every
`cover::golden` radius against the hull in site order. Compare the counts,
not the elapsed times, across machines.

**Keep both constructors.** Use `Radii::golden(count)` when the count is
the only input. It builds one site vector and need not scan for nonfinite
coordinates. Use `Radii::from_golden_sites(points)` when the caller already
has an owned vector, as in [`cell_work golden`](../../../examples/cell_work.rs).
It takes that allocation, checks both coordinates, and reads the actual
sites. Both allocate their neighbour data. A failed fan certificate uses
the general hull on the same vector; this pays for the failed proposal
before the hull, without dealing the sites again. Use the general reader
when the input order is unknown, as [Lab does](../../../viz/src/scene/lab/spacing.rs)
for edited disk centres. Do not substitute a new deal for drawn centres.

Building the count-only deal outside the constructor also needs just one
site vector, but repeats the placement convention at each caller and
adds the finite check. Bit agreement requires the same sites, not just
the same formula: reevaluating the trigonometry in a separate build need
not reproduce the coordinates. Moving an existing vector is useful on
its own; it is not a reason to remove the count-only call or promote either reader.
`cargo test --locked --offline --features experimental --lib experimental::fill::tests::dealt`
compares ordered radii against the general hull, including an empty deal,
rotated binary32 centres and swapped pairs. The swapped pairs lose the
certificate but keep input order; a nonfinite coordinate is refused.

## What sizes close the skin of the solid ball?

**Measured.** At 256 and 512 dots, enlarging only the outer layer relative to a common inner radius saves ink on all three covers. The layered cover costs the least of the three under every sizing rule at those counts. The worst cell does **not** always belong exclusively to the skin: for `cover::plastic` a skin dot ties an axis dot at 256 and a bulk dot at 512 (within $10^{-10}$ in unit-ball length).

| Count | Cover | Skin | Centre | Axis | Bulk | Equal ink | Skin-sized ink | Own-cell ink |
|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 256 | Three shares | 1.178 | 1.085 | 1.178 | 1.125 | 6.848 | 5.583 | 4.064 |
| 256 | Two clocks | 1.101 | 0.897 | 0.975 | 0.936 | 5.593 | 3.911 | 3.350 |
| 256 | Layered | 0.956 | 0.836 | 0.898 | 0.898 | 3.659 | 2.898 | 2.632 |
| 512 | Three shares | 1.202 | 1.085 | 1.125 | 1.202 | 7.275 | 6.378 | 4.335 |
| 512 | Two clocks | 1.105 | 0.937 | 0.937 | 1.022 | 5.649 | 4.244 | 3.207 |
| 512 | Layered | 0.947 | 0.839 | 0.849 | 0.849 | 3.560 | 2.699 | 2.565 |
| 4,096 | Two clocks | 1.118 | 0.935 | 0.935 | 1.084 | 5.849 | 4.988 | 2.813 |
| 32,768 | Two clocks | 1.133 | 1.002 | 1.001 | 1.052 | 6.095 | 4.775 | 2.402 |

`experimental::fill::ball_radii` returns the own-cell radii in unit-ball lengths, in input order. It clips each bisector's planar disk and also checks the sphere opposite the site. The two larger rows use this reading; at 256 and 512 the replay also compares **every** radius with an independent enumeration of plane and sphere intersections.

**Which sites can a proof skip?** Bound the distance from $p$ to **every**
point of its current cell by $R$, before cutting with $q$. If $q$ could
win or tie anywhere in that cell, then at such a point $x$,
$d(p,q)\le d(x,p)+d(x,q)\le 2R$. So a lower bound on $d(p,q)$ strictly
above twice the upper radius bound excludes $q$. Otherwise keep it.
At $p=0$, $x=R=1/2$, $q=1$ ties. The next binary64 value toward zero,
$1-2^{-53}$, wins. Checking just $x=3/8$ would miss both outcomes.

The [grid search](../../../src/experimental/fill/ball.rs#L628) compares
rounded squared distances and accepts a rounded cell radius within its
trial reach. Neither comparison supplies the bounds a certificate needs.

**Measured: the reading keeps its digits at both ends of the number line.** A cell is read about its own site, so its size never rounds against the ball's. A site on the sphere with a neighbour one, two, three or four representable steps inside it on the same axis reads the root of their separation, $1.05\times10^{-8}$ at one step. A site boxed by six neighbours at one distance $e$ along the axes reads $e\sqrt3/2$, half the box's diagonal, from $e=10^{-2}$ down to the least positive number. Both hold to four units of rounding. Replay: `cargo test --locked --offline --features experimental --lib experimental::fill::ball`.

The first four columns measure the **largest cell radius by owner location**, in spacings $s=(4\pi/(3N))^{1/3}$. Assign each dot to the first region containing it: within $s$ of the surface, within $s$ of the origin, within $s$ of the polar axis, or the remaining bulk. The maximum across the columns is the overall covering radius. This does not locate the empty point itself. Ink is the sum of cubed dot radii in unit-ball coordinates, counting overlaps and ink outside the ball. Equal sizing gives every dot the largest radius. Skin sizing gives each skin dot its own radius and every other dot the largest non-skin radius; the last column gives every dot its own radius. These are feasible assignments in the geometric model, not minimum-ink results.

**Where is the last hole?** At both counts, all three covers attain the solid-ball maximum **on the unit sphere**. Every maximizing empty point has radius one from the origin to $10^{-10}$, and the sphere-only radius equals the solid maximum to the same tolerance (unit-ball lengths). A skin dot and a bulk dot sharing the three-share maximum at 512 do not locate two holes: they are among the three nearest sites to **one** surface point. The layered cover instead has two distinct, tied surface points at each count; neither count has a tied interior point.

| Count | Cover | Sphere and solid maximum (spacings) | All nearest sites at each maximizing point (zero-based cover order) |
|---:|---|---:|---|
| 256 | Three shares | 1.178024 | 93, 200, 207 |
| 256 | Two clocks | 1.101149 | 156, 176, 214 |
| 256 | Layered | 0.955951 | 109, 110, 112; 251, 253, 254 |
| 512 | Three shares | 1.202027 | 251, 358, 430 |
| 512 | Two clocks | 1.104817 | 263, 318, 468 |
| 512 | Layered | 0.947239 | 263, 264, 266; 507, 509, 510 |

The replay prints the Cartesian point for each triple and checks its distance against **every** site, not just sites near the surface. An independent control puts six sites at $\pm a$ on the coordinate axes. With $a=1$ the deepest hole is at the origin, strictly deeper than the eight sphere maximizers. With $a=\sqrt3/2$ all nine points tie. Thus a bulk/surface tie would be retained, not resolved by iteration order.

Replay: `cargo test --release --locked --offline --features experimental --test bend_motions ball_cells -- --nocapture`. The [replay](../../../tests/motions/ball_cells.rs) uses the Cartesian `layered::cover_ball` and places `cover::plastic` and `cover::crystal` by longitude, equal-area height and cube-root volume. It clips each nearest-site cell to the closed unit ball. In the interior a maximum is at a vertex (three bisector planes); on the sphere it is the antipode, a stationary point of a circle cut by one plane, or an intersection with two planes. It checks these candidates against the other planes. A superset of the cell clipped by the nearest twelve sites supplies an initial radius: a bisector farther than that radius cannot cut the cell. This is floating-point geometry, not a certified enclosure: plane residuals allow $10^{-10}$, nearly parallel solves are skipped, and the rounded rows are checked to 0.00051. Inputs are nonempty finite sites inside the unit ball separated by more than $10^{-10}$. Controls include a lone off-centre site, two hemispheres, and a central cubic cell.

**Precision check.** The [ball-cell tests](../../../tests/motions/ball_cells.rs) compare small cells with known radii. Six axis neighbours at distance $2d$ cut out a cube of radius $\sqrt3\,d$. For a site at $(s,0,0)$ near the sphere, leave out the outward neighbour. On the sphere the farthest point has the least possible first coordinate, $\sqrt{1-2d^2}$, where both transverse cuts meet. Its squared distance is $(1-s)^2+4sd^2/(1+\sqrt{1-2d^2})$. The larger of this radius and the inward corner radius wins. These checks exercise both kinds of maximum without subtracting nearly equal radii. They give no error bound for other cells.
