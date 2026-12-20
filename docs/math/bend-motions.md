# How many motions make the bends

Eleven [geometric bends](../../src/experimental/bend.rs) use seven motions: [four are legs](#which-bends-are-legs-of-another) of others. Two more bends, `Shadow` and `Project`, change the [radial probability law](#can-a-ball-have-a-real-dimension). Keeping a probability share need not keep its volume, or the distance to another point.

[Two rules](#two-rules-make-the-seven-motions) generate the motions: turn about a centre or fill a layer. The measure to preserve determines how to place each share. On the sphere [the cap holds the chord, not the roll's arc](#can-the-rolling-motor-hold-area-from-the-plane-to-the-sphere). On the torus [Kepler's equation](#can-the-ring-hold-its-measure) preserves area by changing the labels.

Replay the seven motions with `cargo test --locked --offline --features experimental --test bend_motions`.

[`QuarterTurn`](../../src/experimental/bend/quarter_turn.rs) retimes a common rotation **without a flat intermediate pose**. Fix the bend clock and let $\theta=\pi t/2$. When the unturned angular momentum is constant and the mean squared distance to the axis is $a\cos^2\theta+b\sin^2\theta$, the two endpoint moments suffice. Compare the [whole-motion savings](bends.md#how-much-does-the-whole-turn-save) with the [peak-speed bound](bends.md#how-fast-must-a-quarter-turn-get).

For a direct opening from a circle, the squared radii blend this way and centered heights scale with $\sin\theta$. Uniform longitude cancels the angular momentum. With uniform area shares, $a=1/(2\pi^2)$ and $b$ is $1/\pi$, $5/(6\pi)$ or $2/(3\pi)$ for disk, bowl or sphere. [Replay the three sweeps and a chord with the same halfway direction but different optimal timing](../../tests/bend_motions.rs) with `cargo test --locked --offline --features experimental --test bend_motions quarter_turn`.

`Route::bounds()` frames library legs in sequence; `Route::together_bounds()` frames `Route::together`. That bound is not a guarantee for either [Lab’s One sweep](../../viz/docs/lab.md#what-does-bend-keep) (`compose=1`) or its default Straight path (`compose=straight`). For a multi-leg library route, the box encloses intervals of progress and sector coordinates through the cap, shell, roll and ring equations. The third coordinate ranges over the whole shell thickness, independently of how a share picks a layer. If a cell could extend a face more than a hundredth of the longest side past a known placement, it is halved and enclosed again, up to eight times.

Replay `cargo test --release --features experimental --lib every_together_box_holds_the_fine_grid -- --ignored --nocapture` for the excess of the library box: every ordered pair is checked against a grid of 65 frames and 65 × 33 × 17 share positions (unused shares do not affect a placement). For every pair, no face stands further beyond the grid's furthest placement than 0.02 of the grid's longest side; the furthest measured is 0.010, from the sphere to the cylinder. The grid checks the enclosure and measures its excess; the interval argument, not the grid, covers the gaps. To time the slowest boxes, between the torus and the ball or its shadow, replay `the_slowest_together_box_takes_a_few_milliseconds` the same way.

## How do I continue a picture halfway through a bend?

With `Chart::Cube` the third share is depth. A [face address can end inside the ball](../research/phase/shell/cube.md#can-the-depth-read-cube-round-directly-into-the-ball). [Lab’s cube-to-ball sweep](../../viz/docs/lab.md#what-does-bend-keep) (`compose=1`) instead keeps each point’s enclosed volume fraction on both solids. Choose this sweep rather than the default straight path. Its [fixed-volume setting](../research/phase/shell/cube.md#what-keeps-the-amount-of-material-fixed) changes both the cube address and the ball scale: total 8, ball radius $(6/\pi)^{1/3}$. Holding axis width instead gives a unit ball of volume $4\pi/3$.

Use [`Picture::toward`](../../src/experimental/picture.rs) to continue from the current shape. Halfway from disk to sphere the dots already lie on a cap. Moving toward a ball closes the cap while filling the interior. At progress zero each dot keeps its position **and stretch**. Passing the picture as a `Source` to `Picture::new` instead keeps its transported and warped shares but places them on the new layout.

`Picture::new` prepares the geometry once per frame. The [picture tests](../../tests/picture.rs) follow the cap through 65 frames and compare `Picture::lay` with four separate operations: cover, carry, warp and place. For `Along`, the separate calls place each dot through the route. For `Together`, both paths prepare the form once. On the same target with the same seed policy, each dot must give **identical position and stretch bits or the same refusal**.

The seeded search in `form.prepare()` followed by `Prepared::lay` can choose a different root from the unseeded `Form::lay` when several coordinates round to the same area. Ordinary bend placements can also round differently across targets: separate multiply and add on `wasm32`, fused on native. Keep the low product term in compensated sums: the pump and dial need it to distinguish charges next to the fold.

Run `cargo test --locked --offline --features experimental --test picture`.

### How much torque does the same ball need?

To spin a rigid body up about the central $y$ axis, the required axial torque is $\tau=I\alpha$. Fix mass $M$ and radius $R=1/\sqrt\pi$. The moment $I/(MR^2)$ is the mass average of $f(x,y,z)=(x^2+z^2)/R^2$. It is **$2/5$ for a uniform ball but $1/3$ for the projected mass of a uniform 4-ball**. Same support and mass, different distribution.

Use `form.prepare()` and read `frame.measure()` once per frame. Give each sample its quadrature weight $w$ for **uniform shares**. For each sample `frame.lay(shares)` gives a position $X$ and stretch $s$:

- **Carry mass.** A parcel of mass $Mw$ contributes $w f(X)$ to the normalized moment. Do not multiply it by stretch.
- **Fill space at unit density.** Accumulate $w f(X)J$ and $wJ$, with $J$ equal to `frame.measure()` times $|s|$. The first sum times $R^2$ estimates the physical moment; divide the first sum by the second for the normalized one. These charts cover their interiors once. A folded chart counts overlapping layers separately.

Check independently: the [projected law](#can-a-ball-have-a-real-dimension) at integer $d$ reads three coordinates of a uniform point on a sphere in $d+2$ coordinates. By symmetry the two observed squared coordinates contribute $2/(d+2)$. Weighting by volume instead gives the ordinary ball for every $d>1$. The correction needs the sampling law: if the incoming shares themselves have density $q>0$, use $J/q$ for the space integral. The outline cannot tell you $q$.

**A correct volume total can hide a wrong torque.** Bias the height
share $h$ by $q(h)=(1+3y^2)/2$, where $y=2h-1$ is the direction
cosine. This density integrates to one and leaves radius alone.
Weighting just by $J$ still gives the full volume, but the angular
mean of $1-y^2$ falls from $2/3$ to $8/15$. The apparent uniform
moment is now $8/25$, not $2/5$. On the same projected 4-ball, use
$J/q$ to recover $2/5$ or $1/q$ to recover the original parcel
average $1/3$. The replay integrates the angular quartic with three
Gauss nodes; the two nodes sufficient for unbiased sampling both
land at $q=1$ and miss the bias.

**Where rank changes.** `Fill` starts with two active shares, sphere area $4$ and zero solid volume. At $t>0$, $r^3=R^3[h+(1-h)v]$ with $h=(1-t)^3$. Thus $4\pi r^2\,dr/dv=4(1-h)/(3\sqrt\pi)$: the same volume per unit share throughout a frame, and the total volume since the shares span a unit cube. `Form::stretch` stays 1; `Bend::Fill.stretch` reports the fraction $1-h$ of the final volume. The normalized moment is $\tfrac25(1-h^{5/3})/(1-h)$ by integrating $r^2$ against the shell volume, with surface limit $2/3$.

At zero fill, parcels on one ray at $v=1/8$ and $1$ coincide. Their masses add. A temperature $T=v$ has two different values there: keep the labels to recover both, or choose a mixing rule to assign one. Replay the [two sums and this collision](../../tests/bend_motions.rs) with `cargo test --locked --offline --features experimental --test bend_motions inertia`.

### Can I spend longitude to get depth?

**Yes, if the dots may change direction.** For a uniform ball, the
inner half by volume must take half of *every* patch of directions.
A deterministic depth on the original sphere cannot do that: take
the patch of all directions sent inside. It has half the area, yet
all of it goes inside. If you can draw an independent volume share,
do that and keep every ray.

With exact uniform longitude you can keep any fixed number of leading
bits and deal the remaining bits alternately to longitude and volume.
Keep the equal-area height. Each finite output prefix asks for distinct
fair bits, so the result has uniform volume and the deal reverses almost
everywhere. That's a change of address, not a smooth motion. A stored
word has no infinite tail.

**What does a finite row cost?** Start with $N$ equally spaced dots
at the midpoints of longitude bins on one nonpolar latitude. For $B$
shells dividing $N$, put every $B$ consecutive dots on their middle
ray, one in each shell. Pass the ray and shell bin midpoints to `Fill`
as turn and **volume**, keeping height fixed. Repeat on equal-area rows:
one dot per equal-volume cell, not a continuous distribution.

The largest change in longitude is $(B-1)/(2N)$ turns. No choice of
rays can improve it: the arc within that far on either side of a ray
must span at least $B-1$ old gaps to take $B$ dots. At colatitude
$\theta$ a change of $s$ turns costs a chord of
$2\sin\theta\,|\sin(\pi s)|$ between **unit directions**. At a pole
the chord is zero and the position loses the longitude.

**Halves or thirds first?** For one split, dot $i$ goes to ray
$\lfloor i/B\rfloor$, shell $i\bmod B$, counting from zero. For a
known sequence, append each new remainder to the shell digits as you
divide the ray number. But dot 2 would start in the inner half by one
route and the outer third by the other. No sixth lies in both.

To leave the order open, use this deal within each block of six:

| Old dot | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---:|---:|---:|---:|---:|---:|
| Sixth $s$ | 0 | 3 | 4 | 1 | 2 | 5 |
| Half $\lfloor s/3\rfloor$ | 0 | 1 | 1 | 0 | 0 | 1 |
| Third $\lfloor s/2\rfloor$ | 0 | 1 | 2 | 0 | 1 | 2 |

Every adjacent **pair** starting at an even index gets both halves.
Each aligned triple gets all thirds. Only dots 2 and 3 change their
first answers from plain remainders, and both had disjoint promises.
The ray and shell together still identify the dot at either stop.
At six the table undoes itself. Repeat on the ray number, appending
the next sixth inside the previous one. The order can change at each
block without changing the result or the longitude bound.

[Replay two rounds](../../tests/bend_motions.rs) with
`cargo test --locked --offline --features experimental --test bend_motions longitude`.

### Can a sphere tell when the first parcel will enter the core?

**Not from the positions alone.** Suppose an alarm fires when any parcel
lies inside the central half of the full ball by volume. Keep the least
volume share $m$ before collapsing the ball to its sphere. At fill $t$,
the least cubed radius in units of $R^3$ is
$h+(1-h)m$, where $h=(1-t)^3$: the same increasing affine map acts on
every share for $t>0$. Compare that one number with $1/2$ in either
direction. For this strict alarm, all $m\ge1/2$ mean “never”. Smaller
values must stay distinct if any fill can be requested: the alarm turns
on just after $t=1-((1/2-m)/(1-m))^{1/3}$, strictly increasing in $m$.

Take two equal-mass parcels on one ray. Give them shares $\{1/8,7/8\}$
or $\{3/8,5/8\}$. They put the same mass at the same point on the sphere,
and their mean cubed radii agree throughout. Both alarms are off on the
sphere and on in the full ball. At $t=1/3$ the minima are $83/216$ and
$121/216$: only the first alarm fires.

To recover **each** parcel instead, keep the three-share `Picture` and
use `toward` for both legs. Its source still supplies the depths even
when the sphere reads only two shares. A fresh `Picture::even` on the
sphere cannot do that: it refuses the ball with `Refusal::Shares`.

**What if the alarm now needs five units inside?** Give four dots
at depths $(1,3,5,7)/8$ loads $(2,0,3,2)$ or $(2,0,0,5)$. The same
two units enter first. Even the total inside the half-volume core
agrees at every fill. Widen the core to $3/4$ of the ball at $t=1/2$:
the cubed radii are $(15,29,43,57)/64$. One load puts **five** units
inside, the other **two**.

For a quota $k>0$, find the depth $v_k$ of the $k$th unit from the
centre. [`cover::plastic`](../../src/cover.rs) already deals in depth
order. Give the cumulative loads to [`Partition::from_ends`](../../src/partition.rs);
`locate(k-1)` skips empty dots and names the dot to read. No such unit
means the quota cannot be met. For a core of volume fraction $c$, test
just that depth: $(1-h)(1-v_k)>1-c$. Equality stays outside.

Keep the **unclipped** depth to change $c$ without placing any dots.
Any two depths can be distinguished in the full ball by a cut between
them. If all you know is $1/2\le v_k\le1$, the alarm is off for
$c\le h+(1-h)/2$. Above that, the two ends of that interval disagree.
To change $k$ too, keep the cumulative loads with their depths, or
equivalent information. Equal depths can share one entry.

**Does a turn restore the alarm?** Use the [continuous plastic
power](../research/cameras/cubic-meanings.md#a-lift-that-obeys-morph-composition)
as a clock: set the occupied volume fraction $1-h$ to the turning
plane’s area ratio $\rho^{-s}$, starting full at $s=0$. This is a choice
of fill times, not a rotation of the ball. If $\theta$ is the angle
of plastic’s upper complex root, the direction returns at $s=2\pi/\theta$.
But $\rho^{-s}<1/2$: the half-volume core that held two units now
holds none. **Phase alone cannot resume the alarm.** Reversing the
power restores the scale.

**Can two later readings reconstruct the earlier alarm?** Keep the
fraction outside the $k$th unit’s radius, $d=(1-h)(1-v_k)$. For a fixed
load and quota this scales linearly with occupied volume $1-h$, **not**
with fill $t$. Interpolate in volume. From a nonzero occupied fraction
$a$ to $b$, multiply the reading by $b/a$. At the sphere, $a=0$:
every reading is zero, so keep $v_k$ before getting there.

On the plastic clock, one later reading at delay $j$ recovers the
earlier one by multiplying by $\rho^j$. If both readings from a
[plastic split](../../viz/docs/sources.md#which-plastic-leaf-owns-one-third)
are already available, just add:
$$d_s=d_{s+2}+d_{s+3}=d_{s+1}+d_{s+5}.$$
This holds even at fractional $s$: $d_s=\rho^{-s}(1-v_k)$ and
$\rho^3=\rho+1$ gives $\rho^5=\rho^4+1$. In the five-unit example,
both later alarms are off for either load, even at the shortest
delay: $(21/64)/\rho<1/4$. Add the **readings** before comparing
with $1/4$ and the earlier yes and no return.

### How far should I fill an unknown load?

**Start at the sphere. Read at one quarter. Stop there or continue
to three quarters.** Use the two loads above and aim for five units
inside the central $3/4$ by volume. The device retains the depths.
Vary the occupied fraction $a=1-(1-t)^3$ continuously. Read the fifth
unit’s radius once before firing. End at a multiple of $1/4$, with
the alarm on if possible. A sphere with the depths deleted cannot
run this probe.

For a core fraction $0<c<1$, the largest first probe safe for **every**
depth is $p=1-c$. The fraction outside the measured radius is
$d_p=p(1-v_k)\le p$. Any larger probe fires at $v_k=0$. The alarm bit
at the probe is always off, but the radius tells you which moves work:
an occupied fraction $b$ fires exactly when $b\,d_p>p^2$.

| At $p=1/4$ you read | To trigger, you need | Stop at |
|---|---|---|
| $d_p=3/32$ | $b>2/3$ | $3/4$, the first allowed stop inside |
| $d_p=1/32$ | $b>2$ | $1/4$, already certain no fill can work |

This assumes exact readings. If measurement error spans the cut, the
decision is unresolved. Without discrete stops the strict crossing
has no smallest firing setting.

**The probe need not cost extra motion in the worst case.** Give both
loads one unit of time and charge the same fee for one instant reading.
Price motion by squared volume flow, not the distances the dots travel.
For any piecewise smooth fill from $0$ to $b$ in time $u\in[0,1]$,
$\int_0^1\dot a^2\,du\ge b^2$, since $\int_0^1(\dot a-b)^2\,du\ge0$.
The first load therefore forces at least $9/16$. Run $a=3u/4$,
read at time $u=1/3$ and continue unchanged or stop. This attains
$9/16$ or $3/16$. Waiting until halfway to reach the probe at constant
flow on each leg costs $5/8$ or $1/8$: cheaper if you stop early,
dearer if you must continue. The price and stop spacing are host choices.

Replay [the alarms](../../tests/picture.rs) with
`cargo test --locked --offline --features experimental --test picture core_alarm`.

### What moves a dot from sphere to ball?

**Keep the parcel. Change how much volume it has to share.** The first
of four [plastic dots](../../src/cover.rs) samples the middle of the
depth interval $[0,1/4)$. Its mark $v=1/8$ starts on the skin at $R$
and ends at $R/2$. When half the ball is occupied it is **outside** the
central half by volume: it encloses $9/16$. Moving halfway along the
straight segment gives $3R/4$, enclosing $27/64$, **inside** instead.
Same ray, same ends, opposite alarms.

`Fill` holds the direction fixed. Volume scales as radius cubed, so
if the occupied shell takes fraction $a=1-(1-t)^3$ of the ball, the
empty core plus the parcel’s share of the shell gives
$$x=F_a(v)=(r/R)^3=1-a+av.$$
The [picture](../../src/experimental/picture.rs) can also change direction.
An unending turn need not give a limiting position even when the radius
converges to a positive value. Blending directions alone says nothing
about how fast to fill.

**Who owns a cut?** Use the [partition convention](../proofs/partition.md):
left end in, right end out, $1$ a separate face. For $a>0$ the first
cell maps to $[F_a(0),F_a(1/4))$. At half occupancy that is $[1/2,5/8)$.
Every member lies strictly below $5/8$; the next cell owns equality.
A cut at $9/16$ divides the cell, so its mark cannot answer for all of it.
Overlapping measurement bounds do not transfer ownership. At $a=0$ every
nonempty cell on one ray actually lands at the **same singleton** $\{1\}$
in $x$, not the empty interval $[1,1)$. Keep the original cells to refill.

Cut any layer at fraction $q$ before or after moving it: the faces agree
because $F_a$ is affine. Repeat either plastic split above in every cell.
After $n$ levels the largest depth width is at most $\rho^{-n}$, hence
the largest radial span is at most $R(a\rho^{-n})^{1/3}$ since
$(r_2-r_1)^3\le r_2^3-r_1^3$ for $r_2\ge r_1\ge0$.
One mark per cell thus approaches every radius in the shell, not every
direction. This is a limit, not the resolution of a finite cover.

**A clock with no first or last tick.** For $0<a<1$ read the ratio of
completed to remaining volume change from **any** known $v<1$:
$$O=\frac{1-x}{x-v}=\frac{a}{1-a}.$$
Or use a whole layer. Its width $W$ in $x$ is $a$ times its full width
$D>0$, so $O=W/(D-W)$ on **every descendant**. A cut between faces
$X,Y$ at $X+q(Y-X)$ shifts with them. Neither its relative location nor
the clock needs a volume origin. The order from inside to outside still
matters, and placing a radius in space still needs a center and direction.

Demand the same multiplier for the same elapsed time. Successive steps
multiply, so a continuous log multiplier is additive and therefore linear.
Choose even odds at zero and a factor $\rho$ per tick. Then $O_s=\rho^s$:
add $\Delta s\log\rho$ to the log odds and [split](../../src/split.rs)
to get $[a,1-a]$. The same split recurs in both directions:
$O_s=O_{s-2}+O_{s-3}$ and $1/O_s=1/O_{s+2}+1/O_{s+3}$.
The law repeats, not the position. Unlike the earlier clock for $a$,
this choice reaches sphere and ball only as $s\to-\infty$ and $+\infty$.
The fixed rim gives $0/0$; even a moving mark can round onto an endpoint.
Keep the clock, not a ratio recovered from rounded extremes.

**Can the two visible faces drive the next step?** No. In enclosed volume
both of these cells now occupy $[1/2,3/4)$. Double the odds:

| Original depths | Current odds | Next image | Any part inside $x<3/8$? |
|---|---:|---|---|
| $[0,1/2)$ | 1 | $[1/3,2/3)$ | yes |
| $[1/4,5/8)$ | 2 | $[2/5,7/10)$ | no |

**What turns a dot into a line?** Include the clock. One ordinary
reading $(a,X,Y)$ gives the occupied fraction and the two faces in
volume units. Its projective point is a line through zero in four
coordinates. With $b=1-a$ take
$$[b:a:p:q]=[b:a:X-b:Y-b]=[b:a:aL:aU].$$
Any common nonzero multiple represents the same reading. Divide by
$b+a$ to return to $(a,X,Y)=(a,b+p,b+q)/(b+a)$. Every physical line
here meets $b+a=1$ exactly once. The extra coordinate is not another
degree of freedom. Dropping the clock **is** a loss, as the table shows.

Choose the representative with $b+a>0$ before comparing faces or
cross multiplying against a core cut. Multiply the last three coordinates
by the positive odds factor. For $a>0$ the original faces $p/a,q/a$
survive, and splitting $[p,q)$ at any relative cut gives the same
children before or after scaling. Absolute width $(q-p)/(b+a)$
generally changes.

Four is minimal **for this interface**: no extra inputs except the step,
linear updates, two linear numerators and one shared linear denominator.
The three readout rows must be independent or every face pair would
lie on one line. With only three coordinates those rows would be
invertible. Equal face pairs would then mean proportional states, still
proportional after the step, contradicting the table. If the caller
keeps the original cells, share just one log clock across them instead.
At the exact sphere even the products $aL,aU$ vanish: they cannot replace
the addresses on a trip through collapse.

**Can two readings replace a missing clock?** Suppose all you can
measure is one layer and its subdivisions. Both rows above give width
$1/4$. Even infinitely many simultaneous child widths only multiply
that reading by known fractions. Take a second look after doubling
the odds: the widths are now $1/3$ and $3/10$. Keep the *same layer*
and the same volume unit between looks.

For width alone keep $[b:a:q-p]$. When $q>p$, divide by $q-p$:
$$y=1/W=c+h,\qquad c=a/(q-p)=1/D,\qquad h=b/(q-p)=1/(DO).$$
The first part stays put; the other divides by the odds factor $k>0$.
This projection forgets position, not the width of any future image.
For a repeated step,
$$y_{n+1}=y_n+(y_n-y_{n-1})/k.$$
For $k\ne1$, the moving part now is $h=(y_{n-1}-y_n)/(k-1)$.
Recover $D=1/(y_n-h)$ and current odds $(y_n-h)/h$ in the interior.
Switch the next factor to $m>0$ by reading $y_n-h+h/m$ instead.
With $m=1/k$ this returns the previous reading.

This is a second-order rule **for this observation**, not a need for
two clocks. A repeated view with $k=1$ cannot separate the parts.
At full occupancy $h=0$ and width stays fixed. An empty cell or the
collapsed sphere supplies no reciprocal at all. Changing viewing angles
cannot show a depth that never affects the surface. These are exact
identities; near a repeated reading, rounding can hide the difference.

**Does the hollow make the shell alternate?** Not on its own.
$h=(1-a)/(aD)$ measures hollow versus occupied volume. Multiplying odds
by a fixed positive factor keeps, rather than flips, the sign of every
successive change in $y$. But **exchange** hollow and occupied roles:
$O\mapsto1/O$. Now the next width is $D-W$. The two readings add to
$D$ without knowing the clock. Whichever side was larger becomes smaller,
except for the fixed tie at half occupancy. A second exchange restores
the first reading. More generally, exchange then scale by $k$, then
exchange and scale by $m$: $O\mapsto k/O\mapsto(m/k)O$. Unequal factors
move the pair along. It is the choice to exchange that supplies the
alternation, not the fact that two readings were needed.

**Can the two legs use different laws?** Yes, if they share the cut.
Choose either leg’s gain independently from the [nine positive
scales](../../src/cubic.rs): the positive roots of $r^3=1+qr$ for
$q=-2,-1,0,1,2$ and their reciprocals, counting unity once.
Given left fraction $p$ and gains $f,g$, use one new left fraction
$$p'=\frac{fp}{fp+g(1-p)}.$$
The two legs compete for the same whole. Their effective odds factor
is $f/g$; equal gains leave everything still. Inverse gains undo the
move. The two plastic power sums above need their particular factors,
not just any positive scale.

Apply this once to occupied versus hollow volume to move every layer.
Giving adjacent cells different **global** fill amounts instead puts
their common face $v<1$ at two different $F_a(v)$, leaving a gap or
overlap. To adjust a boundary locally, use the same rule on the two
children *within* their parent, then recurse. This changes the child’s
depth width $D$: do not infer a clock from two widths across that edit.

**Can I act on a pixel gap?** Not on its size alone. On a fixed ray
in an orthographic view, measure from the projected center toward a
rim 40 pixels away. Marks at 10 and 20 span $7/64$ of ball volume;
marks at 30 and 40 span $37/64$. Same gap, opposite answers to “at
least a quarter?”, even with one pixel of error at each mark.
For inner and outer distances $i,o$ in rim units, the width is
$o^3-i^3$, not $(o-i)^3$. Use the closest allowed faces for its lower
bound and the farthest for its upper, clipping to the ray. If the
faces could coincide, there is no positive lower bound to invert.

**How far must I move if both widths are uncertain?** After doubling
the odds, the same layer went from somewhere in $[1/5,1/4]$ to
somewhere in $[1/3,2/5]$. To guarantee width **at least** $2/5$,
double once more. Less can work, but not for every possible layer.
The [dial](../../src/cubic.rs) doubles at reciprocal charge $-7/4$
since $r=1/2$ solves the forward cubic. Of the nine named single
gains only reciprocal $-2$ suffices. The cost here is the odds
increase, not travel energy.

**How far can I back up?** On those same readings, to keep at least
$1/4$ of the ball’s volume, reduce the current odds to **two thirds**
but no further. Halving them returns to the first reading, which
allows both $1/4$ and $1/5$.

Use just the width reports, not the original image. Assume a fixed
layer, a known first factor $k>1$ and independent closed bounds
on its positive widths. Invert the bounds, reversing their ends, to get
earlier $z\in[P,Q]$ and current $y\in[A,B]$, both at least 1.
Since $z=c+kh$ and $y=c+h$, a pair describes a possible layer exactly when
$$y\le z\le f(y),\qquad f(y)=1+k(y-1).$$
Indeed $h=(z-y)/(k-1)\ge0$ and $c=y-h\ge1$, including the full ball at $h=0$.
First intersect $[A,B]$ with $[f^{-1}(P),Q]$, then $[P,Q]$ with
$[A,f(B)]$ using the tightened ends. Reject an empty intersection.

Keep these **four bounds**. With no new readings, use the product $m>0$
of the odds factors since the second reading. The reciprocal width is
$$c+h/m=(1-w)y+wz,\qquad w=\frac{1/m-1}{k-1}.$$
Read the two extremes at these feasible pairs:

| Net move | Widest layer $(z,y)$ | Narrowest layer $(z,y)$ |
|---|---|---|
| Forward, $m>1$ | $(\min(Q,f(A)),A)$ | $(\max(P,B),B)$ |
| Between readings, $1/k\le m\le1$ | $(P,A)$ | $(Q,B)$ |
| Before both, $m<1/k$ | $(P,\min(B,P))$ | $(Q,\max(A,f^{-1}(Q)))$ |

Between readings both coefficients are nonnegative. Forward, maximize
$z$ at each $y$ for the widest layer, minimize it for the narrowest.
Along either boundary $z$ rises at most $k$ times as fast as $y$, so
the reciprocal width still rises with slope at least $1/m$. Before both,
exchange roles: the coefficient of $y$ is negative and $y$ rises at most
as fast as $z$, leaving slope at least 1 in $z$. The bounds are also
necessary information: asking at $m=1/k$ and $m=1$ recovers all four.

Invert the results. If the narrowest width reaches the target, proceed;
if even the widest misses, refuse; otherwise the alarm is undecided.
For a forward target width $T$ and narrowest history $(c,h)$, stay if already
there. Otherwise $m=h/(1/T-c)$ is the first guarantee if $1/T>c$;
no finite multiplier suffices if $1/T\le c$.

In the example the forward pairs $(4,5/2)$ and $(4,3)$ give widths
$1/(1+3/(2m))$ and $1/(2+1/m)$. The latter reaches $2/5$ at $m=2$
but only approaches $1/2$. These two histories still work if a reversal
undoes only a later advance. **Both predict $1/4$ at $m=1/2$.** But
between readings the narrowest layer comes from $(5,3)$, with width
$1/(1+2/m)$. It reaches $1/4$ at $m=2/3$ and falls to $1/5$ at $m=1/2$.

Choosing *when* to reach each cell image is a separate question. For
[least mean energy](bends.md#when-should-the-whole-shell-reach-the-middle-frame)
the next step adds distance travelled by the whole shell, not log odds.

### Can a reading become the next measuring rule?

**Freeze the pattern, not its brightness.** Record a nonzero array of
volume widths $r_i$ on labelled rays. Normalize once to
$p_i=r_i/\sum_j r_j$. On the same labels this gives a linear measurement
of another load: $P(W)=\sum_i p_i W_i$. It is a weighted mean, not
necessarily the physical total. A single score does not specify the rule.

With a shared fill, each ray reports $W_i=aD_i$ for any fixed union
of disjoint depth intervals of total width $D_i$. So $P(W)=aP(D)$:
combine **once**, then move one number. Even the normalized pattern of
that load stays fixed until collapse. For [similar shells](../research/phase/shell/cube.md#does-squaring-the-fill-give-a-clock-for-every-rank)
in dimension $d$, read volume as $(r/R)^d$. This does not choose the clock.

**What if only the commands match?** Give two rays full widths $1,1/2$
and initial odds $1/2,2$. Both read $1/3$, so the frozen rule averages
them. Double the odds: the next image is $(1/2,2/5)$, scoring $9/20$.
Two identical rays of width $9/13$ starting at odds $13/14$ give the
same first image and second score, but no change of pattern.

| From the second reading | One clock | Two clocks |
|---|---:|---:|
| Double again | $6/11$ | $5/9$ |
| Back up to two thirds | $18/47$ | $21/55$ |

Outside the two readings the one-clock prediction is a **lower** bound.
Between them it is an **upper** bound: the two clocks miss a target of
$13/34$ that one clock clears. Even one more component from the second
image distinguishes these two cases.

To see the switch, write $s=1/m$ for inverse gain since the second
reading. Each positive contribution is $b_i(s)=p_iD_i/(1+s/O_i)$
with $O_i$ the odds then. Keep the labels, weights and depths fixed.
The reciprocal score is concave:
$$
\frac1{\sum_i b_i(s)}
=\min_{\sum_i u_i=1}\sum_i \frac{u_i^2}{b_i(s)}.
$$
Completing squares gives the unique minimum at $u_i=b_i/\sum_j b_j$.
For fixed $u$ the sum is affine in $s$. Its minimum over $u$ lies on
or above the chord between readings and on or below its extension
outside. That line is a possible one-clock reciprocal forecast: its
slope is nonnegative and its intercept at $s=0$ is at least
$1/\sum_i p_i D_i\ge1$. Inverting reverses the inequalities. Even for
uncertain reports the forward guarantee survives; the rewind guarantee
between readings need not.

**Can I tell which rule to use?** Compare the two normalized patterns
on the contributing rays. Equality at two distinct gains forces all
their odds to match: the ratio of two components contains
$(1+s/O_j)/(1+s/O_i)$, strictly monotone unless $O_i=O_j$.
Otherwise the two minimizing patterns differ and the bounds are strict
away from the readings. This test needs both patterns, not just scores.

Replay [the cells and clocks](../../tests/picture.rs) with
`cargo test --locked --offline --features experimental --test picture fill_clock`.

### Does the best-spaced ball also start as the best-spaced sphere?

Not for the two [covers](../proofs/turn.md) below. Keep each dot's shares fixed and apply only the sphere-to-ball fill. Let $R=1/\sqrt{\pi}$ be the sphere radius, $t$ the fill, $h=(1-t)^3$ and $v$ the equal-volume share. The dot stays on its original unit direction $n$, at radius $r=R[h+(1-h)v]^{1/3}$. For two dots, expanding the squared distance about their common center gives

$$d^2=(r-s)^2+rs\lVert n-m\rVert^2.$$

The first term is radial. The second uses the [unit chord](https://en.wikipedia.org/wiki/Chord_%28geometry%29), $\lVert n-m\rVert=2\sin(\theta/2)$, not the arc length $\theta$. Thus the angular contribution can change even when neither direction moves.

At 256 dots these are the closest pairs by Cartesian distance. The terms shown are squared lengths; $d$ is a raw length even at $t=0$, where the occupied volume is zero.

| Fill | Cover | Dot pair | Radial term | Angular term | $d$ |
| ---: | --- | --- | ---: | ---: | ---: |
| 0 | Three shares | 0, 179 | 0 | 0.001798 | 0.042402 |
| 0 | Layered | 103, 247 | 0 | 0.000045 | 0.006704 |
| ½ | Three shares | 80, 129 | 0.002641 | 0.005662 | 0.091120 |
| ½ | Layered | 2, 23 | 0.000946 | 0.003459 | 0.066366 |
| 1 | Three shares | 0, 2 | 0.002507 | 0.004752 | 0.085199 |
| 1 | Layered | 0, 2 | 0 | 0.015007 | 0.122504 |

The layered cover separates the closest pair better in the full ball but worse on the starting sphere. The same reversal occurs at 64 and 512 dots. At half fill, however, layered wins at 64 but loses at 256 and 512. The band count measures something else. At every sampled positive fill the layered cover occupies 2, 4 and 5 distinct radii at 64, 256 and 512 dots respectively; the three-share cover occupies one radius per dot. Neither statistic alone tests for visible bands.

Replay `cargo test --locked --offline --features experimental --test bend_motions radial_and_angular_spacing_during_fill -- --nocapture`. It checks every pair at five fills per count against independent Cartesian placements to absolute error below $2\times10^{-13}$ in $d^2$, including separate same-shell and same-direction controls. For the layered source the radius returned by `Round::Ball(3)` is cubed to obtain the fill's volume share. The comparison makes no claim between sampled frames.

### What can changing just the radial order do?

For this control only, freeze `cover::golden`'s golden directions. Give every dot a different midpoint volume share $(j+1/2)/n$ and permute only the ranks $j$. Use the library's hollow-volume fill above, **not** linear interpolation of the radius. Lengths in this paragraph are in units of the starting sphere radius.

The worst distance of a pair over the whole fill needs no time grid. For terminal shares $u<v$, put $c=n_i\cdot n_j$ and $x=r/s$, where the two radii are in increasing order. Then $(u/v)^{1/3}\le x\le1$ and

$$d^2=\left(\frac{v-u}{1-u-(1-v)x^3}\right)^{2/3}(1-2cx+x^2).$$

Its derivative has the sign of $(1-u)(x-c)+(1-v)x^2(1-cx)$. This increases strictly: its derivative is at least $(1-u)-(1-v)>0$, since $2x-3cx^2\ge-1$. Take the solid endpoint if the sign there is nonnegative; otherwise bisect the one zero, including the surface endpoint in the coincident-direction limit. For equal shares the minimum is at the solid endpoint. Thus a target chord forbids specific pairs of ranks on specific directions.

**At eight dots the best attainable whole-fill minimum is between 0.8214679 and 0.8214681.** Ranks `[0,5,6,7,2,3,1,4]` attain the lower bound, against 0.602694 in index order. The replay independently bounds each pair on intervals in $h$: the squared radial difference is smallest at the larger $h$, the angular term at the smaller. For the upper bound, an exhaustive assignment search forbids only pairs already too close at the solid endpoint; no permutation survives. These are numerical bounds with $10^{-12}$ slack in squared distance, not a symbolic optimum or an impossibility result at other counts.

For larger counts, sort the indices by their reversed binary digits and use their positions in that order as radius ranks. This alternates the coarse radial ranks at every binary scale. The same rule applies unchanged to the held-out, non-power-of-two count 257. Each entry below is **surface / area spacing; raw minimum over the whole fill; solid / volume spacing**. The endpoint spacings are $\sqrt{4\pi/n}$ and $(4\pi/(3n))^{1/3}$; no varying volume normalization is applied in the thin hollow region.

| Count | Index order | Reversed bits | `cover::plastic` | Layered |
| ---: | --- | --- | --- | --- |
| 64 | .872; .1382; .344 | .872; .1721; .427 | .384; .1690; .595 | .202; .0885; .782 |
| 256 | .872; .0554; .255 | .872; .1040; .428 | .339; .0750; .595 | .054; .0119; .855 |
| 257 | .872; .0553; .255 | .872; .1039; .422 | .340; .0750; .595 | .056; .0125; .856 |

Here reversed bits preserve the golden surface exactly and improve the minimum over the motion against all three controls; both established covers still beat them in the solid. This is a finite comparison of fixed rays, not a requirement that fluid morphs keep rays, or a prefix-stable rule when the count changes. Replay `cargo test --locked --offline --features experimental --test bend_motions radial_order -- --nocapture --test-threads=1`.

## Does the motion need a middle frame?

**No.** Fix the labels, their positive weights and one unit of time.
Energy $E=\int_0^1\|\dot X\|^2dt$ charges the weighted mean **squared
speed**, not distance, peak speed or rendering time. Here $\langle X,Y\rangle$
is the weighted mean dot product. For each dot with speed $v$, path
length $L$ and endpoint distance $d$, its contribution before weighting is
$$
\int_0^1 v^2dt=d^2+(L^2-d^2)+\int_0^1(v-L)^2dt.
$$
The first penalty is a detour; the second is uneven pacing, even along
a straight line. With only the endpoints prescribed, send each dot
straight at constant speed.

**What if a frame is due at a fixed time?** Divide each squared jump
by its own duration. The [fixed-time identity](bends.md#when-is-a-flat-middle-frame-free)
shows that a waypoint costs nothing extra exactly when every label
is where straight travel would put it **at that time**. In the
[slab replay](../../tests/motions/middle.rs#L43), reversing depth takes
each corner through the sheet halfway (energy 4 with or without
the waypoint). If depth stops at zero instead, the corners reach the
sheet at the end. Making them arrive halfway doubles the cost from
1 to 2 without lengthening the path.

If the shape can turn about a fixed axis, [keep the two jumps separate](bends.md#which-way-should-one-inserted-frame-turn)
until their durations are known. For the circle-to-disk sweep with
uniform shares, fix the middle shape at half progress. Low energy
beats constant angular speed at equal times. Give the first jump
only a quarter of the time and the ranking reverses.

**If only size is prescribed**, treat the [centred cloud as one
vector](bends.md#what-if-only-the-size-of-the-cloud-is-fixed).
Its direction advances in proportion to integrated inverse squared
radius. This minimizes energy but need not prevent a collision.

**Which sign may change?** For a rigid turn, [Solà, §§2.4.6 and
2.7, (126)–(128)](https://arxiv.org/abs/1711.02508) interpolates
unit quaternions at constant angular speed about a fixed axis.
Both $q$ and $-q$ give the same rotation $v\mapsto qvq^*$.
For a shortest turn, negate the target quaternion if its dot product
with the start is negative. At zero, the two half-turns tie in length
but have different midpoints. A prescribed winding is not this choice.

Now turn two equal marks at $\pm(1,0,0)$ through $120°$ towards
positive $z$ for the first mark. At fixed unit radius they reach
$60°$ halfway through. With prescribed radius $r=1+t$, the same
angle comes at **one third** of the time: the arc fraction is
$2t/(1+t)$. Holding angular speed constant instead raises the
angular energy from $2\gamma^2$ to $7\gamma^2/3$, where
$\gamma=2\pi/3$. Negating the target **marks** exchanges their
labels at the finish. Now the short turn is $-60°$, not $120°$.
The [labelled replay](../../tests/bend_travel.rs) checks both signs:
`cargo test --locked --offline --features experimental --test bend_travel labelled_turn::radius_clock`.

**If the shape is prescribed throughout**, supply centred labelled
positions $x(t)$, the clock, one oriented plane and the required angle
change $\Delta$ including winding. Keep the centroid path or, if free,
run it straight. Allow just one common rotation $R_\alpha$ in the plane.
It preserves every within-frame distance. Write $K$ for a positive
quarter turn in the plane and zero on its complement. Put
$$
I=\|Kx\|^2,\qquad J=\langle\dot x,Kx\rangle,\qquad
S(t)=\int_0^t\frac{du}{I},\qquad T(t)=\int_0^t\frac{J}{I}\,du.
$$
For smooth data with $I>0$, differentiating $R_\alpha x$ adds
$I\dot\alpha^2+2J\dot\alpha$ to the squared speed. The exact solution is
$$
\alpha(t)-\alpha(0)=\frac{\Delta+T(1)}{S(1)}S(t)-T(t).
$$
Write $\lambda=(\Delta+T(1))/S(1)$. Then $I\dot\alpha+J=\lambda$.
For any absolutely continuous change $h$ with $h(0)=h(1)=0$,
expanding the two squared speeds gives the excess
$$
\int_0^1 (I\dot h^2+2\lambda\dot h)\,dt
=\int_0^1 I\dot h^2\,dt.
$$
Only the unchanged turn attains zero: $\dot h=0$ almost everywhere
and $h$ starts at zero. If winding is free, completing the square leaves
$(\Delta+T(1))^2/S(1)$ as the only cost depending on the lift.

**Restart from the angle actually reached.** At $s<1$ keep the unwrapped
angle, the target and the remaining body path with its clock. Subtract
$S(s),T(s)$ from the two primitives and use the remaining angle change.
On the optimal path the same $\lambda$ works. Arrive $e$ radians ahead
instead and the remaining change drops by $e$, so the new constant is
$\lambda-e/(S(1)-S(s))$. Reusing the old rate would miss the target by
$e$. Reversing the body clock and turn negates the constant.

**A closed rule for two labelled frames.** Take $x=fP+gQ$ from $(f,g)=(1,0)$
to $(0,1)$ in the first quadrant. Let $A,B,C$ be the two diagonal entries
and cross entry in the order $A=\|KP\|^2$, $B=\langle KP,KQ\rangle$,
$C=\|KQ\|^2$. Then
$$
I=Af^2+2Bfg+Cg^2,\quad J=(f\dot g-g\dot f)\langle Q,KP\rangle.
$$
For $D=\sqrt{AC-B^2}>0$ and constant $W=f\dot g-g\dot f$, use
$$
\beta(t)=\operatorname{atan2}(Dg,Af+Bg),\qquad
\alpha(t)-\alpha(0)=\Delta\,\beta(t)/\beta(1).
$$
The squared length of the argument pair is $AI$, so
$\dot\beta=DW/I$. Thus $J$ is constant and drops out of the timing,
not the bill. The chord $(1-t,t)$ and arc $(\cos(\pi t/2),\sin(\pi t/2))$
give identical turns at equal $g/f$, even when $B\ne0$. Not identical
paths: the arc scales the chord by $f+g$ at that stage.

At $D=0$, $KQ=kKP$ with $k>0$, use $kg/(f+kg)$ instead of the angle
ratio, by differentiation. If $I$ vanishes identically, any turn works.
An isolated collapse is different. Take the chord $x(t)=(1-2t)P$
with $\|KP\|=1$. Then $I=(1-2t)^2$ and $J=0$. Turn by $\Delta\ne0$
at constant rate in an interval of width $\epsilon$ centred at halfway
and hold elsewhere. The added cost is exactly $\Delta^2\epsilon/3$.
Its infimum is zero but no absolutely continuous turn attains it:
zero cost forces zero rate almost everywhere, hence a constant angle.
A jump at collapse changes the contract.

**When does SLERP align the turns?** SLERP of a fixed-axis rotation
alone is **Even** on the chosen short arc. It minimizes energy exactly
when $I\Delta+J$ is constant. With
$J=0$ and a nonzero turn that requires constant transverse radius, unlike
the [opening quarter turns](bends.md#how-fast-must-a-quarter-turn-get).

For $D>0$ the whole transverse frame, normalized as **one** vector,
already follows the great circle between its endpoint directions.
Its fraction of the arc is $u=\beta/\beta(1)$: in the orthonormal
basis starting at the first direction its coordinates are proportional
to $(Af+Bg,Dg)$. Put $\sigma=\beta(1)\langle Q,KP\rangle/D$ and
$s=S(t)/S(1)$. Since $J=\sigma I\dot u$, the optimal turn is
$$
\alpha(t)-\alpha(0)=(\Delta+\sigma)s-\sigma u.
$$
So following the shape with $\Delta u$ works **iff** $W$ is constant
($u=s$) or $\Delta=-\sigma$ cancels the spin. This last choice works
on *every* clock.

**Can both arcs share one clock?** Prescribe only $r=\sqrt I>0$ and
the two arcs, leaving their timings free. For turn $\alpha$ and body
progress $u$, transverse squared speed is
$$
\dot r^2+r^2\left[(\dot\alpha+\sigma\dot u)^2+
(\beta(1)^2-\sigma^2)\dot u^2\right].
$$
Indeed the normalized frame has speed $\beta(1)|\dot u|$ and mixed term
$\sigma\dot u$. Both squares reach their integral minima together at
$u=s$, $\alpha-\alpha(0)=\Delta s$. These are arcs in **direction**;
individual tracks need not be circular. This prices only the transverse
motion; axial motion must be fixed separately.

For linear $r=(1-t)r_0+tr_1$, $s=r_1t/r$ since $\dot s=r_0r_1/I$.
If the shape must use ordinary SLERP ($u=t$), adjust only the turn.
Keeping both at $t$ instead wastes exactly
$(\Delta+\sigma)^2(\int_0^1 I\,dt-1/S(1))=(\Delta+\sigma)^2(r_1-r_0)^2/3$.
No fitted waypoint is needed.

**Why keep $J$?** Take two unequal centred diameters of disk labels,
$Q=R_\gamma P$, $0<\gamma<\pi$. Supply $x=R_{\gamma t^2}P$ and require
zero extra angle at both ends. This follows the same positive combinations
up to scale (coefficients proportional to $\sin(\gamma-\gamma t^2)$ and
$\sin(\gamma t^2)$), but $J/I=2\gamma t$. The correction
$\gamma(t-t^2)$ turns the actual points uniformly. Ignoring $J$ leaves
the turn untouched and costs $4/3$ as much. Both keep distances; the
cheaper free chord does not. [Replay](../../tests/bend_travel.rs) with
`cargo test --locked --offline --features experimental --test bend_travel labelled_turn`.

For a hard speed limit instead of an energy budget, [check the possible
turns at each stop](bends.md#can-the-whole-cloud-stay-under-a-speed-limit).

### Could a moving axis do better?

**Not on a thickening square tipped by $2\arctan t$.** It finishes a
quarter turn, already past $45^\circ$ at halfway. No change of axis or
timing lowers the mean energy of those tracks while keeping the shape
clock and both end poses. Here is a test for any proposed 3D motion,
not just a [single middle frame](bends.md#when-is-a-flat-middle-frame-free).

Centre the moving labels $x(t)$, keeping the centroid path and positive
weights fixed. Include the proposed turn in $x$. Compute angular momentum
in world coordinates and bound the moment about **every** unit axis:

$$
L=E[x\times\dot x],\qquad E|n\times x|^2\ge m(t)>0,\qquad
s(t)=\int_0^t\frac{du}{m(u)},\quad S=s(1)<\infty.
$$

* If $L$ is not constant almost everywhere, a fixed axis already improves
  the motion. For a component $f$ of positive variance, turn at angular
  rate $\epsilon(\bar f-f)$, where $\bar f$ is its time mean. This returns
  to zero angle. The saving is $2\epsilon$ times the variance, less a
  cost quadratic in $\epsilon$. Take $\epsilon>0$ small.
* If $L$ is constant and **$S|L|\le\pi$**, the proposed motion minimizes
  energy over all common rotations. When nonzero $L$ points along a
  cheapest axis attaining $m$ throughout, the test is also necessary.

For constant $L$, take absolutely continuous tracks of finite energy and
apply any absolutely continuous common rotation $R(t)$ with $R(0)=R(1)=I$.
For the same centroid and shape clock, write $R^\top\dot R\,v=\omega\times v$.
Expanding the squared speed of $Rx$ gives
$$
\Delta E=\int_0^1(E|\omega\times x|^2+2L\cdot\omega)\,dt
\ \ge\ \int_0^1 m\,|\omega+L/m|^2\,dt-S|L|^2.
$$
Let $Q(t)$ turn about $L$ by $s(t)|L|$, or be the identity if $L=0$.
The body angular velocity of $RQ$ is
$Q^\top\omega+L/m=Q^\top(\omega+L/m)$, so its norm is the speed in the
square. If its length is $\ell$, then $\ell\ge d$, the short angle of
the endpoint rotation $Q(1)$. Indeed, a unit vector perpendicular to
the endpoint axis follows a spherical path of speed at most the
angular speed and finishes at angular distance $d$ from its start.
Weighted Cauchy–Schwarz now gives

$$
\Delta E\ge \frac{\ell^2}{S}-S|L|^2\ge \frac{d^2}{S}-S|L|^2.
$$

For $S|L|\le\pi$, $d=S|L|$ and the lower bound is zero. Equality
requires using only cheapest axes where $\omega\ne0$, and having
$RQ$ travel the minimum length with angular speed proportional to $1/m$.
If the axis of $L$ attains $m$, correct about it by
$-2\pi k\,s(t)/S$, choosing the integer $k$ nearest $S|L|/(2\pi)$.
This attains the bound: the product travels the short arc at speed $d/(Sm)$.
Only the end poses are prescribed, not the number of turns.

**The boundary on real frames.** Take the eight equally weighted
`Slab` corners $(\pm1,\pm t,\pm1)$ and tip about $x$ through
$\alpha(t)=k\arctan t$. The unturned momentum vanishes by symmetry.
The principal moments are $1+t^2,2,1+t^2$, so the tip gives $L=(k,0,0)$,
$S=\pi/4$ and energy $1+\pi k^2/4$. Thus $k=2$ needs just
$(\cos\alpha,\sin\alpha)=(1-t^2,2t)/(1+t^2)$; $4$ ties $-4$;
$6$ loses to $-2$ by $8\pi$ despite constant momentum. For uniform material in
the slab all second moments scale by $1/3$, leaving the decision intact.

**Failure of the bound alone is inconclusive.** Keep the initial square
flat and turn evenly through $2\pi/3$ about its normal. Now $m=1$ and
$|L|=4\pi/3$. The bound admits a saving, but each corner already runs
at constant speed along a shortest great-circle arc. On the sphere of
radius $\sqrt{2}$ that arc costs $8\pi^2/9$ per corner in unit time, so
no common rotation can improve even one.
[Replay both directions](../../tests/motions/spin.rs) with
`cargo test --locked --offline --features experimental --test bend_motions spin::`.

## Which bends are legs of another?

A geometric **leg** changes the same field of `Form` as another bend and lays out the same points. `Project` instead sets both fill and shadow; its last third follows `Shadow` from the ordinary ball.

| Bend | Motion | Status |
| --- | --- | --- |
| Roll | roll | its own |
| Tube | roll | leg: the roll on every line of the square, the second share riding along the axis |
| Sheet | height | its own |
| Coil | height | leg: the sheet's height on the circle |
| Torus | ring | its own |
| Fan | fan | its own |
| Cap | cap | its own |
| Cup | cap | leg: the cap's frames from 0 to $1/\sqrt2$ of its way |
| Close | cap | leg: the cap's frames from $1/\sqrt2$ to 1 |
| Slab | slab | its own |
| Fill | fill | its own |
| Shadow | shadow | its own: the 3-ball to the projected 4-ball |
| Project | fill and shadow | sphere to projected 4-ball via $d=1+3t$, not a hollow fill |

`four_bends_are_legs_of_another_bends_motion` checks 21 amounts per leg. At the matching amount its parent gives the same form and all 125 grid placements agree. Starting from the line, the eight independent fields give eight different forms.

## Can a slower finish protect every point?

**Yes for `Cap` and `Close`; no for a `Project` launch.** Give each
absolutely continuous label path the same allowance for
$\int_0^T |\dot X|^2\,dt$. Keep the native coordinates, labels, path
and visit times. Only the clock within a leg
may change. This is neither a peak speed nor a population average.
The distinction follows the supplied *What sets the worst point’s cost
in Morph?* §8. The [Rust caller](../../tests/motions/clock.rs) uses
`Route::at` for the leg and direction, then changes its local amount.

**Closing a rim.** Write $R=1/\sqrt\pi$, $D=2R$ and $c$ for the cap
field. At area share $v$ the horizontal radius and height above the
fixed pole are $D\sqrt{v(1-vc^2)}$ and $Dvc$. Hence

$$
|\dot X|^2=D^2\frac{v^2\dot c^2}{1-vc^2}
\le D^2\dot\theta^2,\qquad \theta=\arcsin c.
$$

The rim $v=1$ attains the bound. A linear amount reaches $c=1$
with nonzero slope, so the rim pays like $1/(T-t)$ near arrival:
the integral diverges logarithmically. Each halving of the remaining
time still costs a nonvanishing amount. Instead advance $\theta$
uniformly to $\pi/2$, starting at zero for `Cap` or $\pi/4$ for
`Close`. Return $c=\sin\theta$ for `Cap` and
$(c-1/\sqrt2)/(1-1/\sqrt2)$ for `Close`. The rim travels an arc of
length $D\Delta\theta$; Cauchy–Schwarz requires at least
$(D\Delta\theta)^2/T$. This clock attains it: **$\pi/T$** or
**$\pi/(4T)$**, respectively. Reverse the local time to retrace it.

From disk or bowl to ball, keep the sphere visit halfway. `Fill` runs
linearly: differentiating $r^3/R^3=w+(1-w)(1-a)^3$ gives
$|dr/da|\le R$, with equality at $w=0$. The same label $(v,w)=(1,0)$
therefore pays both maxima. With total duration $T$ the exact floor is
$2(\pi+1/\pi)/T$ from disk or $2(\pi/4+1/\pi)/T$ from bowl. Adding
separate maxima would not in general prove refusal. Resume with the
original trip, duration and elapsed time, not a fresh clock for the
remaining distance. The replay compares rounded `f64` costs, not
certified real intervals. [Lab’s direct cap](../../viz/src/scene/belt.rs)
also uses an angle, but translates the centre and changes the timing
when filling simultaneously. Its bill is different.

**Opening new support.** If every path costs at most $B$, every point
must lie within $\sqrt{B\delta}$ of the starting set after time
$\delta$, again by Cauchy–Schwarz. Count from the end of any initial
wait. At arbitrarily small positive times with positive opening:

- `Project` has $d>1$. The [radial law](#can-a-ball-have-a-real-dimension)
  puts mass $I_{1/4}(3/2,(d-1)/2)>0$ below radius $R/2$. All points
  started on the sphere of radius $R$.
- On the [matched fractional skin](bends.md#can-matching-the-tilt-hide-dots-beyond-the-band),
  remove the common translation and turn. Mass $1-2^{-\varepsilon}>0$
  has absolute height above $L/2$, with $L\ge 1/\pi$. Every point
  started on the equator.

For either scale $s=R$ or $1/\pi$, some label must pay more than
$s^2/(4\delta)$. It need not be the same label twice. Even removing
endpoint ranks or reassigning labels cannot give a finite uniform
bound. A finite deal, a tail exemption or a gradually moving boundary
changes the question. This argument does not exclude `Shadow`, which
starts with a full ball.

The replay chooses unit duration, allowance 16 and native progress
$1/1024$. None of 256 midpoint ranks shows a violation by displacement
at that frame. Double the resolution, checking just the first midpoint
each time. The replay reports the extra placements, interior rank and
lower bound for each law. Failing to find one would not certify safety.

```sh
cargo test --locked --offline --features experimental --test bend_motions clock::
cargo test --locked --offline -p morph-viz --lib matched_skin -- --nocapture
```

## Two rules make the seven motions

**The turn.** Take a point $o$ on a chart, a direction $u$ along the chart and a unit normal $n$. In the plane of $u$ and $n$, written as complex numbers with $o$ at 0, the motor
$$ M_\kappa(s)\colon z\mapsto e^{i\kappa s}z+\frac{e^{i\kappa s}-1}{i\kappa} $$
is the rotation by $\kappa s$ about the centre $o+n/\kappa$. At $\kappa=0$ it is the slide by $s$ along $u$. These motors form a one-parameter group, $M_\kappa(s)M_\kappa(t)=M_\kappa(s+t)$, and each moves $o$ at unit speed. The turn carries the point at arc $s$ along the chart and offset $b$ along the normal to $M_\kappa(s)(o+bn)$:
$$ \Big(\frac{\sin\kappa s}{\kappa}-b\sin\kappa s,\;\frac{1-\cos\kappa s}{\kappa}+b\cos\kappa s\Big). $$
It multiplies lengths along $u$ at offset $b$ by $|1-\kappa b|$. The signed factor $1-\kappa b$ vanishes at the centre and reverses direction beyond it. A turn is therefore a stretch that changes linearly across the chart: its curvature $\kappa$ is the rate at which the signed factor falls with the offset. At $\kappa=0$ the factor is 1 at every offset, and the turn is a slide. As positive $\kappa$ rises from 0, the centre comes in from infinity.

**The layer.** A share $t$ runs across a layer about a centre, from radius $r_0$ to $r_1$, at the radius $r$ with
$$ r^d=r_0^d+t\,(r_1^d-r_0^d), $$
so the fraction $t$ of the layer's measure lies inside. Here $d=1$ for parallel planes, whose centre is at infinity, $d=2$ for annuli and $d=3$ for shells.

**The measure rule.** In an elementary geometric bend the active shares divide the frame's length, area or volume into prescribed fractions. This neither fixes the size of a growing layer nor fixes all distances. For a turn about a pole, it fixes the arc $s$ a point at flat distance $r$ must run: the centred ball through the point must keep its measure.

- In one dimension the ball is an arc of length $2s$, so $s=r$.
- In two, by Archimedes' hat-box relation, a cap of chord $c$ on any sphere has area $\pi c^2$, which is the area of the flat disc of radius $c$. So the chord is held instead of the arc: $s=\frac2\kappa\arcsin\frac{\kappa r}2$.
- The ring stretches lengths along the cylinder's axis by $1+a\cos\varphi$ at tube angle $\varphi$. Holding area determines the [tube angle](#can-the-ring-hold-its-measure).

The seven motions are these rules with the shares $(u,v,w)$, the across coordinate $2u-1$, $D=2/\sqrt\pi$ the radius of the disk of area 4 and $R=D/2$ the radius of its sphere:

| Motion | Rule | Where | Law | Curvature or extent |
| --- | --- | --- | --- | --- |
| roll | turn | $u$ along the first axis, $n$ up the second, about the line's midpoint | arc $s=2u-1$, offsets carried | $\kappa=\pi a$ |
| ring | turn | $u$ along the third axis, $n$ up the second, through the rolled circle's centre | arc $s=2v-1$, each tube point carried at its lift; tube angle by Kepler's equation | $\kappa=\pi a$ |
| fan | turn and layer | in the chart's own plane, the centre on the side of its inner edge | arc $s=2u-1$; the height $v$ laid in annuli from radius $(1-a)/\kappa$ out to area 4 | $\kappa=\pi a$ |
| cap | turn about a point | every diameter of the disk, $n$ up the second axis | chord, $r=D\sqrt v$ | $\kappa=2a/D$ |
| height | layer, $d=1$ | across the second share | from $-a$ to $a$ | — |
| slab | layer, $d=1$ | across the third share | from $a$ to $-a$ | — |
| fill | layer, $d=3$ | shells about the sphere's centre | from $(1-a)R$ to $R$ | — |

`every_bend_is_rebuilt_from_a_turn_and_a_layer` rebuilds the eleven geometric bends from these two functions, and the shadow by applying its radial share before the layer. It checks 21 amounts and 125 share points each, to within $10^{-13}$ of the library, and the motor group law to $10^{-15}$.

The fan and roll turn through the same angle $\pi a(2u-1)$ about a centre $1/\kappa$ from the line that keeps its length 2. The fan turns in the chart's plane instead of out of it and distributes height by area instead of carrying it. The library writes height separately from slab and fill, but all three use the layer rule.

**What is left is choice, not motion.** These choices change no chart a motion joins and no share it holds:
- the pace at which the curvature rises: $\pi$ per unit amount for the roll, ring and fan, $2/D$ for the cap;
- where the fan's inner edge sits: its length is $2(1-a)$;
- the depth of the fill's hollow: radius $(1-a)R$;
- the resting places: the fan's centroid at the origin, the ring's axis through the rolled segment's centroid, the sphere standing on the origin.

## Can the rolling motor hold area from the plane to the sphere?

The roll is the motor's orbit with the share as its time: `Bend::Roll` at amount $a$ places the point of share $u$ at $M_{\pi a}(2u-1)(o)$. In the [plane-based geometric algebra](https://bivector.net/PGA4CS.pdf) of Dorst and De Keninck (§7), a motor is the exponential of a bivector. The motors $M_\kappa(s)$ are the exponentials of $s$ times one fixed bivector, which combines a unit slide along $u$ with $\kappa$ times a unit turn about $o$. Nothing below depends on that notation.

Carry every diameter of a disk by the same motors. The point at distance $r$ in direction $\theta$ runs along its own great circle of the sphere of curvature $\kappa$ by an arc $s(r)$. Three laws compare as follows, with $x=\kappa r$:

| Arc law $s(r)$ | What it keeps | Area factor |
| --- | --- | --- |
| $r$, the roll on every diameter | meridian lengths and the angles at the pole | $\sin x/x$ |
| $\frac2\kappa\arcsin\frac x2$, the cap | area | 1 |
| $\frac2\kappa\arctan\frac x2$, stereographic | every angle | $(1+x^2/4)^{-2}$ |

So the motor family that rolls every diameter loses area at every point off the centre once $\kappa>0$. This is not a defect of one family but of the roll's law. A one-to-one layout that carries every diameter as the roll does puts the flat disc of radius $r$ inside the geodesic disc of radius $r$. That disc has area
$$ \frac{2\pi}{\kappa^2}(1-\cos\kappa r)=\pi r^2\Big(\frac{\sin(\kappa r/2)}{\kappa r/2}\Big)^2<\pi r^2\qquad(0<\kappa r\le\pi). $$
Holding area forces the chord law, stretching each meridian by $1/\sqrt{1-x^2/4}$ for $x<2$. The roll holds length and the cap holds area; no single law does both. Stereographic projection keeps angles but loses still more area than the roll on $0<x\le2$: $\sin x/x\ge1-x^2/6>(1+x^2/4)^{-2}$. The second difference is concave in $x^2$, zero at 0 and positive at 4.

`a_motor_that_rolls_every_diameter_loses_area_and_the_chord_holds_it` checks that the family reproduces `Bend::Roll` on one diameter to $10^{-15}$. It measures all three area factors and the meridian stretches by central differences at three curvatures and three radii.

## How far apart are two points of a disk at any curvature?

The cap's chord law puts the point at flat radius $r$ at chord $r$ from the pole, and that is why it holds area. The same chord measures between any two points, not only from the pole, and not only on a sphere. Write $K$ for the surface's curvature, which is $\kappa^2$ for the sphere above, zero for the plane and negative for a surface that spreads. Lift the surface to $|x|^2+Ky^2=2y$, with $x$ in a plane and $y$ a height. Then the squared chord between two lifted points is $|\Delta x|^2+K\,\Delta y^2$, and [$\pi$ times it is the area of the round patch about one point that reaches the other](identities/measures.md#measure-between-two-points-of-a-disk-at-any-curvature-by-one-chord). The proof makes no case of the sign of $K$.

So one rule reads the holes among dots on a disk of any curvature, up to the closed sphere. Lift the dots, give each point of the surface to the dot at the least chord, and take the chord to the farthest point of each dot's cell. The cells are cut by planes and the rim is the plane $y=1/2$. `fill::curved_radii` is that rule: at $K=0$ it is the flat reading and at $K=4$ the sphere's, and below zero it reads a spreading disk that no bend lays out.

### From chords to cell radii

Use the [chord identity](identities/measures.md#measure-between-two-points-of-a-disk-at-any-curvature-by-one-chord) with lift $(x,y)$ and pairing $\langle X,X'\rangle=x\cdot x'+Kyy'$. The squared chord determines the area, but a hull face still has to choose the correct centre.

**Face to cell corner (proved).** Let three distinct sites cut a circle in their common affine plane. Write \(a,b,c\) for the lengths of their chords, \(u,v\) for two edges from one site, and \(G=\langle u,u\rangle\langle v,v\rangle-\langle u,v\rangle^2\). For \(G>0\) the induced metric on the face is Euclidean, its area is \(\sqrt{G}/2\), and its circle has squared radius \(R^2=a^2b^2c^2/(4G)\) by the sine rule. Below flat a nondegenerate face with \(G\le0\) is not a metric circle and contributes no finite corner. Collinear sites do not determine a unique circle.

Take the pole of that circle as the origin of the same equal-area chart. If \(s\) is the squared chord from the pole to any of the three sites, their common height is \(s/2\). Their distance from its axis is \(R\). Substitution into \(|x|^2+Ky^2=2y\) gives one law:
\[
R^2=s(1-Ks/4),\qquad s_{\rm near}=\frac{2R^2}{1+\sqrt{1-KR^2}}.
\]
Flat, \(s=R^2\). On the sphere the other pole gives \(s_{\rm far}=2(1+\sqrt{1-KR^2})/K\); the two roots coincide for a great circle. Which pole belongs to the cell depends on which cap is empty, not on which root is easier to compute. The identity gives a corner's **value**, not its membership in the clipped cell.

**Which root (proved).** Orient the supporting plane of the address lift as
\(P=L|q|^2+U\cdot q+V\ge0\) on the other sites. Write \(f=1+K|q|^2/4\).
On the surface \(X=q/f,\ y=|q|^2/(2f)\), this becomes
\(P/f=U\cdot X+By+V\), with \(B=2L-KV/2\). The same plane includes the
true far pole exactly when \(L=0\); no finite address for that pole is needed.

Put \(D=B^2+K|U|^2\). For \(D>0\) the oriented circle centre satisfies
\(X_*=-U/\sqrt D,\ 1-Ky_*=B/\sqrt D\): these coefficients normalize
\(K|X_*|^2+(1-Ky_*)^2=1\). In negative curvature only the sheet with
\(B>0\) belongs to the chart. Subtract the common squared reach \(s\) from
the squared chord to the centre. Its coefficients give exactly
\(2(P/f)/\sqrt D\), so other sites on the positive side are no closer.
The constant coefficient yields \(1-Ks/2=(2L+KV/2)/\sqrt D\).
Thus it is the sign of **\(2L+KV/2\)**, not of the lower-face coefficient
\(L\), that chooses the near or far root on the sphere. For example, at
\(K=4\) the two oriented planes \(|q|^2-1/4\ge0\) and \(|q|^2-4\ge0\)
are both lower faces but give squared reaches \(1/5\) and \(4/5\).
Flat, the admitted orientation has \(L>0\) and completing the square gives
\(s=(|U|^2-4LV)/(4L^2)\). The rim still clips these candidates.

**What follows, at every curvature.**

- **Area.** The round patch of radius \(d\) has area \(2\pi V_K(d)\), so \(\pi\) times the squared chord is the area of the patch about one point that reaches the other. On the sphere the chord is the straight line through space; flat, it is the distance.
- **Nearest.** \(V_K\) rises with \(d\) as far as the opposite point of a sphere, so the nearest of several points is the one at the least chord.
- **Cells.** The squared chord to a fixed point, \(2y+2y_1-2\langle X,X_1\rangle\), has no squared term in \(X\). So the points as near one dot as another lie in the plane \(\langle X,X_2-X_1\rangle=y_2-y_1\), and a dot's cell is the surface cut by planes. Every such plane passes through the surface's centre \((0,1/K)\); at \(K=0\) it runs along the axis, and the cut is the paraboloid lift of the plane's nearest-dot cells.
- **Neighbours.** Merge coincident sites. Comparing a lift with its hull-edge neighbours suffices: a linear score maximal along every incident edge is maximal on the hull, since those edges generate the cone of displacements. For $N\ge3$ distinct lifts the planar hull graph has at most $3N-6$ edges, so mean degree is at most $6-12/N$. Closed cells can still meet without an edge: the four corners of a flat square tie at its centre, including opposite corners.
- **Addresses.** Project from the far pole $(0,2/K)$, vertically at $K=0$. A site at disk radius $p$ gets an address $q$ along its own direction of length $p/\sqrt{1-Kp^2/4}$. Plane sections become circles or lines; a supporting plane puts all remaining sites on one closed side. The sign of the determinant of four paraboloid lifts $(q,|q|^2)$ gives this side test with orientation fixed. Zero allows a face with more than three sites. Use the upward direction for a site at the far pole. The rounding guarantees below distinguish the stored addresses from the original dots.
- **Rim.** The circle about the pole that encloses area \(A\) is the level plane \(y=A/2\pi\).
- **Equal-area chart.** Give the point of the unit disk at radius \(p\) the height \(y=p^2/2\), so that the circle through it encloses area \(\pi p^2\). By the surface's equation it sits at distance \(p\sqrt{1-Kp^2/4}\) from the axis, with no trigonometry and no case on the sign of \(K\). The disk has area \(\pi\) and its rim is the plane \(y=1/2\). It closes into a whole sphere at \(K=4\).
- **Floor.** For a nonempty set of dots, their cells cover the surface. Each cell lies inside the round patch about its dot of radius \(c_i\), the chord to the cell's farthest point. By **Area** the patch has area \(\pi c_i^2\). The disk has area \(\pi\), so \(\sum_i c_i^2\ge1\) at every supported curvature. A lone dot at the pole gives equality: its patch is the whole disk, of chord radius 1. On the unit sphere the area is \(4\pi\), so \(\sum_i c_i^2\ge4\), with equality for a lone dot at chord distance 2 from its antipode. In the flat unit ball of dimension \(m\), the ball of radius \(c_i\) about each dot contains its cell and has \(c_i^m\) times the unit ball's volume. Hence \(\sum_i c_i^m\ge1\), with equality for a lone dot at the centre. These bounds are on geometric radii. If a computed sum falls below its floor, check both the radii and the rounding of the powers and sum; the inequality alone does not identify an incorrect radius. `fill::tests::floor` checks the flat, bent, sphere and ball readers on dealt dots. Regular hexagons would give \(2\pi/(3\sqrt3)\approx1.2092\) on the disk, the least for a covering of the plane by equal circles (cited: R. Kershner, *The number of circles covering a set*, Amer. J. Math. 61, 1939). That is proved for equal circles only, so it is a yardstick here and not a floor.
- **Floor for one cell (proved).** Let \(p\) be a site in the disk and \(D\) its geodesic distance to the nearest distinct site, with at least two distinct sites and coincident sites treated as one location. Every disk point \(w\) within \(D/2\) of \(p\) belongs to its closed cell: for every rival \(q\), \(d(w,q)\ge d(p,q)-d(p,w)\ge d(p,w)\). Flat, if all sites lie in the disk, the midpoint with a nearest rival is such a point at distance exactly \(D/2\). Even with exterior rivals the segment from \(p\) to its farthest rim point stays in the disk, so its cell reaches at least \(\min(D/2,1+|p|)\).
- **In chord units.** For the bent disk with all sites on the cap, join \(p\) to a nearest rival by a continuous path in the cap (two meridians through the pole suffice). Distance on the whole surface from \(p\) varies continuously from zero to \(D\), so the path contains a point at \(D/2\), even if the shortest arc leaves the cap. The same argument holds on a whole sphere. If the nearest chord is \(s=2S_K(D/2)\), then the cell's farthest chord satisfies
  \[
  c^2\ \ge\ 4S_K(D/4)^2
  =\frac{s^2}{2(1+C_K(D/2))}
  =\frac{s^2}{2(1+\sqrt{1-Ks^2/4})}.
  \]
  Here the double-angle identity gives the first equality and \(C_K(D/2)\ge0\) even for antipodes. This is **necessary, not sufficient**: any overestimate passes. The proof is for exact cell radii; `every_cell_reaches_halfway` compares computed readings on finite fixtures, independently of the readers' neighbour lists.
- **Swing.** First order in the dots' spacing, and not a bound. Golden dot \(i\) of \(n\) lies on the circle about the pole that encloses area \(A=\pi(i+\tfrac12)/n\). By **Rim** and the surface's equation that circle has length \(L\) with \(L^2=4\pi A-KA^2\), exactly. The next dot lies \(L/\phi\) further round and out by one ring of area \(\pi/n\), of width \(h=\pi/(nL)\). So near the circle the dots are the lattice of the steps \((L/\phi,h)\) and \((L,0)\). Its points are \((Lx,\;h(x-x')/\sqrt5)\) for \(x=m/\phi-j\) in \(\mathbb Z[\phi]\) with conjugate \(x'=-m\phi-j\). In the short ones \(x\) is small beside \(x'\), and there the squared length is \(L^2(x^2+\varepsilon^2x'^2/5)\) with \(\varepsilon=h/L=\pi/(nL^2)\). Multiplying \(x\) by the unit \(\phi\) carries \(\mathbb Z[\phi]\) onto itself and this form to \(\phi^2\) times the form at \(\varepsilon/\phi^2\). So the lattice keeps its shape when \(nL^2/\pi\) grows by \(\phi^2\), and with it the ratio \(G\) of a dot's patch to its cell. Each cell has area \(\pi/n\), so \(\sum_i c_i^2\approx\frac1n\sum_i G(nL_i^2/\pi)\) with \(nL_i^2/\pi=\pi(i+\tfrac12)\bigl(4-K(i+\tfrac12)/n\bigr)\). For many dots that is \(\int_0^1 G\bigl(n\pi a(4-Ka)\bigr)\,da\), which is unchanged when \(n\) grows by \(\phi^2\). Curvature enters through \(L\) alone: it decides which shapes the circles pass through. A sum at one count therefore does not rank surfaces. Measured by `cargo test --release --features experimental --lib dealt_dots_sum_this_far_past_the_floor -- --ignored --nocapture`, which sums the lattices' patches with nothing shared with the readers, at 17 counts from 100,000 to 261,803 dots, each \(\phi^{1/8}\) times the last: at \(K=-100,-1,0,1,2,4\) the first-order sum is 1.3699, 1.3780, 1.3541, 1.3429, 1.3927 and 1.3372 at both ends, and between them runs from 1.3533 to 1.3721, 1.3475 to 1.3780, 1.3449 to 1.3814, 1.3388 to 1.3888, 1.3254 to 1.4127 and 1.3258 to 1.4136. The readers' sums are above it at every count and curvature printed: at \(K=0\), 1.3727 at 100,000 dots and 1.3657 at 261,803. At \(K=-100\) they are 1.4913 and 1.4489 against 1.3699; there a circle lengthens across one cell and the first-order lattice is poor.

`experimental::fill::curved_radii` reads the holes among dots this way for \(K\le4\). A cell's reach is the largest of its candidates: for each face the hull has about its dot the corner of **Face to cell corner**, its root chosen by **Which root**; the farthest rim point the cell holds; and past the hemisphere the farthest point of an edge and the point opposite the dot. `fill::radii` and `fill::sphere_radii` find their neighbours by the same hull, flat and on the sphere, and `fill::radii` takes each corner's reach from the same form at \(K=0\). `cargo test --locked --offline --features experimental --lib fill::tests::curved` compares the flat and closed readings to the disk and sphere within \(10^{-9}\), and crowded layouts either side of zero to an exact referee that tests every candidate against every site. At \(K=-1\) and \(2\) it also compares 64 cells to an independent surface sample within 0.02. A single site at radius \(r\) reaches the opposite rim until its antipode enters the disk at \(K=4/(1+r^2)\); from there its reach is the sphere's diameter.

**Can a flat cell lose a neighbour and get it back?** One extra site can erase
any chosen interior interval of a shear. Count a shared Voronoi **edge**, not
a single corner. Carry \(A=(1,0), B=(-1,0), C=(0,-1)\) and \(D=(u,h)\),
\(h>0\), by \((x,y)\mapsto(x+ty,y)\) for \(-1\le t\le1\). This preserves
area. On the bisector \((0,y)\) of \(A,B\), comparisons of squared distances
with \(C,D\) give respectively

\[
  -t^2/2\ \le y\ \le ((u+ht)^2+h^2-1)/(2h).
\]

The lower end is the centre of the circle through \(A,B,C\). If \(D\) is
inside it, moving up only makes \(D\) more competitive. Complete the square:
with \(c=-u/(1+h)\) and \(s=(1-c^2)/h-1\), the upper end minus the lower is
\((1+h)((t-c)^2-s)/2\). Positive gives an edge, zero just a corner, negative
no meeting. This is not a nearest-site ranking. For \(u=0,\ h=4/5\) and
\(|t|\le2/3\), \(B\) stays farthest from \(A\) (both rivals have squared
distance at most \(1+(5/3)^2<4\)), yet the edge disappears at \(-1/2\)
and returns just after \(1/2\).

With positive endpoint gaps, check the vertex only if \(-1<c<1\).
There \(s<0\) means no change, \(s=0\) a tangent tie and \(s>0\) two
crossings at \(c\pm\sqrt s\). Known motion costs no interior observations:
keep \(c,s\), comparing after clearing positive denominators. If only
contact is observable, even a finite adaptive schedule cannot certify
uninterrupted contact. Follow its all-present answers, fit a closed
interval \([c-w,c+w]\) strictly between probes and set
\(h=(1-c^2)/(1+w^2),\ u=-(1+h)c\). The same answers now hide two changes.

With several upper sites take the **least** upper bound: the missing times
are the union of their intervals. Thus \(m+3\) sites can hide \(m\)
separate losses of the same edge. Overlap can mask a crossing; arbitrary
additional sites require checking their cuts too. This is a flat plane
test, before clipping to a rim.
`cargo test --locked --offline --features experimental --lib a_flat_shear`
checks the lift signs and lower faces for \(1\le m\le8\): in units of
\(1/(2m)\) the centres start at \(2-2m\) and advance by four. It checks
each centre and both sides one unit away for a unit half-width, a tangent
and no loss.

**Can the observed walls come from one set of sites?** In the plane,
minimizing squared distance minus weight is maximizing
\[
F_i(x)=p_i\cdot x-c_i,\qquad c_i=(|p_i|^2-w_i)/2.
\]
Suppose an exact labelled line \(n\cdot x=b\), \(n\ne0\), says \(j\)
beats \(i\) on the greater side, without saying either wins overall.
Recover the comparisons as follows.

* **Known sites.** Require \(p_j-p_i=\lambda n\) with \(\lambda>0\).
  Carry \(c_j=c_i+\lambda b\) along a spanning forest. Check each
  remaining edge against the values reached. A mismatch names the
  impossible loop; otherwise \(w_i=|p_i|^2-2c_i\) works. One common
  constant per component is invisible.
* **Unknown sites.** Carry the whole triple \((p_i,c_i)\) instead,
  adding \(\lambda_e(n_e,b_e)\) with a **shared** positive scale per
  edge, negating on reverse traversal. Solve the same loop equations
  in these scales. Positivity can be written \(\lambda_e\ge1\) by
  rescaling a finite solution. This linear test is exact: every fit
  supplies the increments and integrating any solution constructs a fit.
  A common affine addition and positive multiplier per component leave
  its comparisons unchanged. The data need not determine the rest.

For unknown sites, test a **missing** comparison within a connected
component by summing increments along a path between the labels. Take
the triple from one solution. It determines a unique oriented line
across all fits iff its normal is nonzero and every feasible path sum
is a positive multiple of it. Search for a violation by linear feasibility:
a nonzero cross product component (try each sign, rescaled to magnitude
at least one), or a nonpositive dot product. Across components even
the relative constants are free.

**Four good junctions can make a bad map.** Around a central square
take \(H_i(x)=n_i\cdot x-1\) for the four unit normals east, north,
west, south in that order. Subtract the centre score. Its four observed
walls force the neighbours' scores to be \(d_i H_i\), \(d_i>0\).
At corner \(i,i+1\) draw a ray in direction \(a_i n_i+b_i n_{i+1}\)
with both coefficients positive. Each corner separately works. But
the tie on that ray forces \(d_{i+1}/d_i=a_i/b_i\). So the whole map
exists **iff the four ratios multiply to one**. Three diagonals force
the fourth; a last ratio of two is impossible. On every fitted ray
the tied scores are positive past the corner and the other neighbours
negative. The backward extension is hidden by the centre. In general
restrict the proposed line to where the tied score beats every other
score: each comparison clips an interval, and a point is not an edge.

Keep just the north-west and south-east diagonals with the square.
Then \((d_E,d_N,d_W,d_S)=(1,q,q,1)\) fits for **any** \(q>0\) after
normalization. Moving up from \((3,1)\), east first ties north at
\(y=1+2/q\). The next crossing can be anywhere above the start.
Knowing the site positions or measuring one missing ray fixes it.
The [integer replay](../../examples/atlas/deforming_cell.rs) infers
weights from the square alone once sites are given, checks the rays
by direct squared distances for all \(3^4\) assignments of ratios
\(1/2,1,2\), and compares the next winners for \(q=1,2\).

**Repair one false reading.** Keep the central walls of a regular
\(n=2m\ge4\) polygon of inradius one. As above the outside scores are
\(d_i H_i\). Read all \(n\) consecutive ratios \(d_{i+1}/d_i\) at the
corners. These ties really are visible near each vertex: the other
neighbours are strictly negative there. One reported ratio, including
any extra comparison, may be changed to an arbitrary positive number.
The goal is all corner rays, not the common scale.

Screen out the other competitors to compare **opposites**. Their tie
lies inside the strip between their central walls, hidden by the centre.
It gives the ratio just as any pair does: on the line,
\(d_j/d_i=H_i/H_j\) away from common zeros. No pair need be read twice.

* **Fixed: \(m\) extra readings.** Take every opposite pair. Fewer
  extra pairs leave some site untouched. Change just its scale and
  only its two incident corner readings differ. Taking one reading
  from each map leaves one possible fault in either. On the square,
  report \((2,1,1,1)\) and north/south equal. Both \((1,2,2,2)\)
  and \((2,2,2,2)\) fit with one fault. At \((4,3)\) north wins
  the first, east the second.
* **Adaptive: at most \(\lceil\log_2 n\rceil\) extras from that same
  list.** If the corner product \(P=1\), the corners are honest; stop.
  Otherwise the fault is spent. An opposite reading from \(i\) to
  \(i+m\) disagrees with the forward product exactly when that half
  contains the bad edge. Start at zero. As the start moves from zero
  to \(m\) the answer flips once. Bisect to find the last start with
  the initial answer, without querying \(m\). That index, plus \(m\)
  if the initial answer was agreement, is the bad edge. Divide its
  reading by \(P\).

This worst case is sharp. For any \(P\ne1\) correcting any one of
the \(n\) entries yields a different valid map. Every subsequent pair
ratio is a path product or that product divided by \(P\), at most
one bit. The replay injects faults at every position for even sizes
through 32, using powers of two and checking the predicted ties
against squared distances on both sides.

`cargo test --locked --offline --features experimental --example atlas power_walls`

**Why the cell reader sorts its cuts.** Hull edges say *which* sites to visit, not the order of the bisector normals in the plane being cut. For a flat example take \(O=(0,0), A=(4,0), B=(5,4), C=(0,4), D=(1,1)\), all divided by eight to fit the unit disk. Work in the integer coordinates and lift to \(z=x^2+y^2\). The lower faces at \(O\) are \(OAD,ODC\) (their planes are \(z=4x-2y,-2x+4y\)); the upper faces are \(OCB,OBA\) (\(z=5x+4y,4x+21y/4\)). The other two lifts lie strictly above each lower plane and below each upper one. Walking the faces thus gives \(A,D,C,B\). But the bisector normals are the displacements from \(O\): their slopes \(0,4/5,1,\infty\) put them in order \(A,B,D,C\). No rotation or reversal of the face walk gives that order. Moving the origin of the clipping square does not change the normals. The same example applies to the bent disk at \(K=0\).

On the closed sphere there need not even be one order for all the planes used to read a single cell. Take the north pole as owner and four sites at the same southern latitude, with equatorial directions \((4,3),(-3,4),(-4,-3),(3,-4)\) divided by five, in the owner's tangent axes. These are in tangent order. On a side face of the cube the cut normals instead have coordinates \((q_y,q_z-1)\); their second coordinates are equal and negative, so their order is by their first coordinates, proportional to \(3,4,-3,-4\). That is not cyclically sorted in either direction. For example at height \(-399/401\) and equatorial radius \(40/401\) the tangent bisectors are 20 units from the owner, outside the reader's tangent square. The side faces are then used. Sites sharing a rounded address, or sphere sites treated as one direction, can also contribute neighbours from more than one list. The readers therefore keep the direction sort **in each clipping plane**: for \(d\) candidate cuts it costs \(O(d\log d)\), followed by a linear polygon walk. This rules out using the face walk unchanged, not every possible way to order the cuts.

**Proved — when two chains suffice.** At a hull vertex let \(e_j\) be its nonzero outgoing edges in face order. Cut their cone by a plane \(g(e)=1\), with \(g\) linear and strictly positive on those edges. Its boundary visits \(e_j/g(e_j)\) in face order. Suppose the cut normals in *one* clipping plane are positive multiples of \(Le_j\) for a single linear map \(L\). Projecting the section by \(L\) does not change the individual directions. If the section projects with rank two, it is still a convex polygon. An interior origin sees its boundary in one angular cycle. From an exterior origin the two supporting rays split it into two chains: every intermediate ray cuts a segment out of the polygon, meeting one chain on entry and the other on exit. Neither chain can turn back. Split at the supporting rays, reverse one chain, and merge by angle. Including the scan for the split, this takes linear work from the face list. The five-site example above has chains \(A,B,C\) and \(A,D,C\); merging gives \(A,B,D,C\). This argument does not assign a tie order to radial edges, a zero normal, or a section projected onto a line.

Flat, write the lift as \((p,|p|^2)\). For an outgoing edge \(e=(q-p,|q|^2-|p|^2)\), take \(g(e)=e_z-2p\cdot e_{xy}=|q-p|^2\) and \(Le=e_{xy}\). The projected cone is the cone of displacements to all sites. If \(p\) is strictly inside their planar convex hull, that cone is the whole plane: the section surrounds the origin and no merge is needed. Reading about the disk's centre instead of the site changes a cut's offset, not its normal. On a unit sphere one can use \(g(q-p)=1-p\cdot q\) for distinct unit directions and project the displacement into each clipping plane separately.

The same test applies to finite bent-disk addresses in exact arithmetic. Put \(a=p/\mu\), \(s=|a|^2\), \(f=1+Ks/4>0\). The site's place is \(X=a/f,\ y=s/(2f)\). From site \(i\) to \(j\), multiplying the displacement \((\Delta X,\Delta y)\) by \(f_j\) gives \((\Delta a-X_i K\Delta s/4,\ \Delta s/2-y_i K\Delta s/4)\), linear in the paraboloid edge \((\Delta a,\Delta s)\) for fixed \(i\). Thus the projected bisector normals fit the same construction. A site at an infinite address is not covered by this finite-address argument.

**Limit — the order actually consumed.** `Turn` compares a rounded ratio within an octant, then the reader breaks ties. For \(u=2^{-53}\), the directions \(P=(1/2,(1-u)/2)\) and \(Q=(1-u,1-2u)\) have exact slopes \(1-u\) and \(1-u-u^2/(1-u)\). Both ratios round to \(1-u\). A cut sorted by its coefficient tuple then puts \(P\) before \(Q\), opposite their strict angular order. A linear check of each proposed chain with the **actual comparator**, including its seam and ties, would certify that chain for merging; geometry alone does not. This also requires the complete list: exact repeats can borrow a list, but distinct sites at a rounded address get extra cuts, and a spherical cell can unite the lists of several directions treated as twins. Merging \(t\) sorted lists of \(d\) entries in total costs \(O(d\log t)\) for \(t\ge2\), not unconditionally \(O(d)\). The readers still sort the cuts they actually use; no speedup from this construction has been measured.

**Measured — flat radii.** Walking each site's incident faces instead of listing triangles gave the same neighbour entries without a second list. A trial rotated each fan to its least cut, checked both chains with the reader's comparator, merged them if needed, and sorted when the check failed. On 4,096 golden-angle disk sites it certified 4,080 fans; on a centre with 1,024 equally spaced neighbours in permuted input order, 770 of 1,025. Extra merge storage peaked at 384 and 768 bytes respectively, reused between cells. Every radius matched bit for bit on both sets and on small repeated, collinear, cocircular and mixed-scale sets. The flat reader keeps its ordinary sort: in paired release timings, avoiding the sort on most cells did not make either complete reading faster.

**Proved:** the side test is exact for the addresses the hull holds, which flat are the dots themselves and on the sphere the sites' addresses to twice a float's width; every distinct address is a corner. On a bent disk it is exact for the dots: an address is the dot's to twice a float's width, a sign is read from addresses only where a bound on that rounding leaves it no choice, and from the dots' own depths in whole numbers otherwise. The [address and determinant bounds](../../src/experimental/fill/hull.rs) include an absolute allowance for products below the normal range. Even the division of curvature by four is exact in the depth test: it subtracts two from a binary exponent. Near the far pole the sign of the squared stretch is taken from that depth. A positive stretch keeps its own site; the pole itself contributes a vertical row, leaving the planar turn of the other three sites. **Measured:** with 200 spread dots joined by 200 in a box \(2\times10^{-9}\) wide, by a 15 by 15 lattice at spacing \(10^{-9}\), or by 200 on a circle of radius \(10^{-9}\) about a dot, and with 300 sites within \(10^{-9}\) of a pole of the sphere, the flat and sphere readers give each dot the radius of its cell cut by every other dot within a part in a thousand. The bent reader is held as closely to that flat reading at \(K=0\), at \(K=4\) to the closed sphere's on the spread dots, and between to a second reader that meets every cut of the same hull; copies of the gatherings with six spread and six gathered dots are judged at every site by the exact referee at \(K=-100,-1,2\). The closed sphere is no judge of the gathered dots themselves: rounding a site's three coordinates tilts the sides of a strip \(10^{-9}\) wide enough to move its far end, as lattice dot 209 shows, 0.0343 from the dots worked in 90 digits and 0.0131 from the rounded sites. Replay: `cargo test --locked --offline --features experimental --lib fill::tests::gathered`.

The first tier compares a signed sum against its rounding bound. [Orientation](../research/orientation.md) shows which signs survive the same comparison on a fixed-width grid.

## Can the ring hold its measure?

The ring turns the cylinder's axis and carries each tube point at its lift $\ell=-\cos\varphi/\pi$ off the axis, where $\varphi$ is the tube angle. Lengths along the axis are therefore multiplied by $1-\kappa\ell=1+a\cos\varphi$. With $\varphi=\pi(2u-1)$ linear in the share, area is multiplied by the same factor. The measure rule asks instead for the tube angle that makes area linear in the share:
$$ \varphi+a\sin\varphi=\pi(2u-1). $$
**The seam is the hardest place to recover an angle.** Write $F(\varphi)=\varphi+a\sin\varphi$.
Take an interval contained in $[-\pi,\pi]$ with width $h>0$ and midpoint
$m$. From the cylinder ($a=0$) to the horn ($a=1$),
$$
\Delta F=h+2a\cos m\sin(h/2)\ \ge\ h-a\sin h\ >0.
$$
Indeed $|m|\le\pi-h/2$, with equality for an interval touching either
end. The lower bound starts at zero and has derivative $1-a\cos h>0$
for $0<h<2\pi$. Thus Kepler’s equation has exactly one angle per share:
$F$ rises continuously from $-\pi$ to $\pi$. Integrating the area factor
from $-\pi$ gives cumulative area $2(F(\varphi)+\pi)/\pi=4u$.
`Bend::Torus` therefore reports stretch 1, even though lengths change.

At the horn, the inner circle collapses to one point of zero area and
$F'$ vanishes at both ends. The smallest share interval spanning angle
$h$ has width $(h-\sin h)/(2\pi)\sim h^3/(12\pi)$ as $h\to0$.
This is why the
[solver](../../src/experimental/bend.rs#L406) measures from the seam.
For $a>1$ the derivative is negative near both ends: the same signed
integral no longer counts area.

**Same torus, different labels.** On the horn, a linear tube angle gives area $4(1+\cos\varphi)$ per unit share. No area-preserving bend can end on those labels. With the labels used by `Chart::Torus` and every route into it, share $3/4$ gives $\varphi+\sin\varphi=\pi/2$, hence $\varphi\approx0.8317$. The quarter turn requires share $3/4+1/(2\pi)$ instead.

The library lays the across coordinate this way whenever the ring acts on a sheet rolled to curvature $\kappa$. With ring curvature $w$ and $b(x)=(1-\sin x/x)/x$, the signed area before $p\ge0$, over the flat sheet's, is $F(p)=p\,\big(1+w\,(b(\kappa)-p\,b(\kappa p))\big)$; Kepler's equation is the closed case $\kappa=\pi$. A partly rolled sheet's far edge lifts $(\sin\kappa/\kappa-\cos\kappa)/\kappa$ off the ring's axis. The sheet folds through the ring's centre when $w$ times that lift exceeds 1. On the grid with roll and ring in $\{0.3,0.7,1\}$, only roll 0.7 with ring 1 folds: the product is about 1.365 there, versus 0.902 at roll 0.3 with ring 1. The fold occurs at the $p_f$ where $1-w\ell=0$. The library then lays out the unsigned area, $2F(p_f)-F(p)$ past the fold, so every share gets the same area, $2F(p_f)-1$ times the flat sheet's, and the stated stretch is negative on the folded side. This relabelling depends only on the roll and the ring, so a route stays continuous as the sheet folds or another motion starts.

On a horn thickened by a slab, depth $d$ changes the signed volume factor to $A(1+A\cos\varphi)/(1+\cos\varphi)$, where $A=1-\pi d$. At the seam the chart is singular; the reported factor is the limit along the layer, not a derivative at the pinch. The neutral layer ($d=0$) retains factor 1. With slab amount 0.5 the layers at third shares 0.2 and 0.8 have depths $+0.3$ and $-0.3$: their factors tend respectively to positive and negative infinity.

**Two negative readings can hide a positive layer.** Take that slab
at $\varphi=2\pi/3$ halfway around the ring. For third share $s$,
$A=1+\pi(s-1/2)$ and the signed factor is $A(2-A)$. Both $s=1/8$
and $7/8$ give negative values, yet the factor vanishes at
$1/2\pm1/\pi$ and is positive between them. At offsets $\pm0.02$
from each zero, the [local check](../../tests/bend_motions.rs)
compares the three analytic derivatives with centred differences
as the step halves from $2^{-8}$ to $2^{-15}$. Local agreement
does not certify the gap between samples. Split at the analytic
zeros before counting layers by absolute volume.

For $a>0$ this bend does **not** preserve length: axial lines become arcs of length $2(1+a\cos\varphi)$, longer outside and shorter inside. At the horn the inner arc collapses. Separately, a flat torus admits no $C^2$ isometric immersion in three-space. Gauss's Theorema Egregium would force zero curvature everywhere, but at a farthest point from the origin both principal curvatures have the same sign and magnitude at least the reciprocal enclosing radius.

`the_ring_holds_area_by_laying_its_tube_by_keplers_equation` checks that the ring is the cylinder at 0 and lies on the horn torus at 1. At amounts 0.3, 0.7 and 1 it measures area 4 to $10^{-5}$ with stated stretch 1. It measures area $4(1+a\cos\varphi)$ for the linear tube angle and lengths along the axis of $2(1+a\cos\varphi)$. It also checks that the torus chart's share $3/4$ sits at the Kepler angle, about 0.2299 from the linear chart's point, and that the share $3/4+1/(2\pi)$ reaches that point to $10^{-14}$. In the library, `the_ring_holds_area_on_rolled_sheets_and_shares_it_evenly_once_folded` rolls and rings a square by 0.3, 0.7 and 1. It checks that the stated stretch is 1 exactly when the fold test says the sheet does not fold, and the same multiple at every share when it does, and it measures 4 times that factor to $10^{-6}$. `legs_run_together_join_their_charts_and_state_their_stretch` checks the stated stretch against measured area on every route's frames.

The [module derivation](../../src/experimental/bend.rs) combines the roll's factor $1-\kappa y$, the ring's $1-w\ell$ and the relabelling speed $1/\text{held}$. A solid takes their product, a sheet uses the transformed normal and a line the transformed tangent. A rolled line that is ringed keeps its locus and length, while its share runs $1/\text{held}$ times as fast as on the flat line. `a_rolled_ringed_or_shadowed_form_lays_out_its_measure_times_its_stretch` checks the resulting density against differenced placements, with roll and ring each at 0, 0.3, 0.7 and 1 over heights, fans, caps, slabs, fills and a shadow, to $10^{-6}$ of the measure plus one.

## Can each circle choose its own turn?

**Uniform area forces concentric circles into one plane** if their labels still run uniformly round each circle. This applies at every regular frame of the opening disk, not just halfway. Freeing the tilts would save another $1-2\sqrt2/3$ of the Low turn cost, but equal shares would no longer cover equal areas.

At a fixed instant write a smooth band as $c(v)+r(v)e(v,\varphi)$, with radius $r>0$, unit normal $n(v)$ and unit spoke $e$ at longitude $\varphi$. Primes below differentiate across the band, in $v$. The longitude tangent has length $r$. Drop the component of the other tangent along it. Since $n\cdot e'=-n'\cdot e$, the remaining components along $e,n$ give area density

$$
J=r\left\|\begin{pmatrix}r'\\ c'\cdot n\end{pmatrix}+
           \begin{pmatrix}c'\cdot e\\ -r n'\cdot e\end{pmatrix}\right\|.
$$

For a common center $c'=0$. As the spoke turns, $|n'\cdot e|$ ranges from zero to $|n'|$, so even just independence from longitude forces $n'=0$. Spinning the labels together on each circle cannot help. [Relabelling within a circle](#can-the-ring-hold-its-measure) changes the question.

**When centers move.** Write the vector in the norm as $a+Me$ in an orthonormal basis of the circle plane. Comparing opposite spokes forces $M^\top a=0$; constant length then requires $M^\top M$ scalar. Either $M=0$ (fixed normal and centers moving along it), or $M$ is invertible and $a=0$: radius constant, $c'$ perpendicular to both $n$ and $n'$, and $|c'|=r|n'|$. For uniform area across circles too, $J$ must also be constant in $v$.

The second case occurs. The unit circles
$(\cos v\cos\varphi,\;dv+\sin\varphi,\;-\sin v\cos\varphi)$
turn as their centers advance. Here $J^2=\cos^2\varphi+d^2\sin^2\varphi$. At $d=1$ the band has uniform area without a shared plane. Halve the advance and one meridian gets half the area of another.

**What the plane costs.** On the direct circle → disk bend let $\theta=\pi t/2$, $b=\sqrt{4\pi v}$ and $(A,B)=(\cos\theta,b\sin\theta)/\pi$. Keep the centroid path, radius $r=\sqrt{A^2+B^2}$ and both end frames. A ring pays $\int_0^1 r^2\dot\alpha^2/2\,dt$ for a quarter turn. Cauchy–Schwarz gives the minimum at constant $r^2\dot\alpha$. The angle of $(A,B)$ achieves it: $A\dot B-B\dot A=b/(2\pi)$, so the cost is $b/8$. At $v=0$ the untilted ring collapses to a point with no observable final angle.

With independent uniform shares, separate tilts cost $\mathbb E[b]/8=\sqrt\pi/6$. One shared tilt instead sees the mean $r^2$, the same ellipse with $b$ replaced by $\sqrt{\mathbb E[b^2]}$. Thus [Low](../../viz/src/scene/axis.rs) costs $\sqrt{2\pi}/8$ versus $(1+2\pi)/16$ at even speed. All three add to the same centroid and radial cost $1/\pi^2+\mathbb E[(b-1)^2]/8$: the ellipse spends $(1+b^2)/8$ in squared speed, of which $b/4$ is angular.

Separate tilts save only about **2.4% of total Low motion**. Their centered points $(r\sin\varphi,-A\cos\varphi,B\cos\varphi)$ stretch area by $\sqrt{1+(A\cos\varphi/B)^2}$ for $B>0$.

The [belt replay](../../viz/src/scene/belt.rs) checks all three costs with four tracks: antipodes with $\cos^2\varphi=1/2$ at $v=0,9/16$, giving the rings weights $1/9,8/9$. These integrate $1,\sqrt v,v$ exactly. At $A=B$ the area ratio across longitudes is $\sqrt2$ for separate tilts but 1 for Even and Low. Replay both area checks with `cargo test --locked --offline -p morph-viz --lib scene::belt`.

## Where does a layout squeeze a point that keeps its measure?

At a regular point let $A$ be the $3\times D$ derivative in the $D$ active shares. The geometric density is $J=\sqrt{\det(A^\top A)}=\prod_i\sigma_i$, or `Form::measure()` times the absolute `Form::stretch`. Integrate over **supported** shares, counting folds. Stretch 1 on the sphere and ball means constant density, not density 1. At poles and the ball centre the reported factor extends the regular value; individual derivatives need not exist there.

[`Form::pinch` and `Prepared::pinch`](../../src/experimental/bend.rs) estimate $\sigma_{\min}/J^{1/D}$. It is 1 where all directions scale alike, as on the flat square and cube. On the sphere at colatitude $\theta$, the turn and area shares run $2\pi\sin\theta$ and $2/\sin\theta$ per unit radius. Thus pinch is $\sqrt{\min(\pi\sin^2\theta,1/(\pi\sin^2\theta))}$, or $1/\sqrt\pi$ at the equator and $\sqrt\pi\sin\theta$ near a pole. On the ball's equator at volume share $v>0$, the speeds are $2\pi r$, $2r$ and $r/(3v)$, giving $\min(2,1/(3v))/\sqrt[3]{4\pi/(3v)}$. This falls as $\sqrt[3]v$ toward the centre.

Column lengths miss shear. Two unit columns at angle $0<\theta<\pi$ have singular values $\sqrt{1\pm\cos\theta}$ and area $\sin\theta$. The pinch is $\sqrt{(1-|\cos\theta|)/\sin\theta}$: it tends to zero near both parallel and antiparallel alignment.

At $n$ dots spread evenly by share, $n^{1/D}$ times the pinch is the room at a point: how many local spacings fit across the narrowest side there. This is a local chart reading, not a count of actual neighbours, and it is not a crowding test. It equals $\sigma_{\min}$ over the global ideal spacing only where the measure density is constant on the unit share domain. A cover need not spread evenly by share, and a fixed room threshold marks a different fraction of the dots at each count. On two clocks in the ball at 32,768 dots, the 15 dots closer than 0.7 ideal spacings $\sqrt[3]{V/n}$ to a neighbour all have room below 3.95, and 61 dots have room below 4 (`crowded_clock_dots_sit_where_the_ball_pinches`). At 1,024 and 4,096 dots, room below 4 marks 665 and 1,057 dots. Here $V = 4/(3\sqrt\pi)$ is the volume of the layout's ball, of radius $1/\sqrt\pi$.

The numerical reader estimates the columns by secants. The share step is $2^{-17}$ in the interior. Within $2^{-9}$ of either end it shrinks to $1/256$ of the distance to that end, with a floor of $2^{-26}$. The difference is second order on a smooth interior patch, but clipping the step at an endpoint can make it first order. A nonzero sampled reading does not prove full differential rank, and a zero one need not mark an exact fold.

For a coordinate proportional to $d^p$, where $d$ is the distance to the end and $0<p<1$, a symmetric step $h$ overestimates the derivative by $(1-p)(2-p)(h/d)^2/6$ in relative terms to second order (**proved** by differencing the power). For $d\ge 2^{-18}$ this leading term is below $5.1\cdot10^{-6}$. Closer to the end the step stops shrinking; at $d=0$ the secant is finite but the derivative is unbounded. This is not a uniform error bound on crossing or pinch. `measure_held_is_not_shape_held` checks pinch against closed forms on the sphere and ball at selected shares down to $2^{-18}$ with relative tolerance $5.1\cdot10^{-6}$. At the ball centre both angular directions vanish and the pinch is zero. `the_pinch_sees_a_shear_that_keeps_every_column_length` checks the shear.

`singular_values` gives all the principal stretches, largest first. At a full-rank point let $g=(\prod_{i=1}^D\sigma_i)^{1/D}$. For $n>0$, count the directions with $n^{1/D}\sigma_i/g\ge1$: these are resolved at one local spacing. At 64 dots the sphere resolves two directions at its equator but only one at area share $10^{-4}$; the ball resolves three on its equator at volume share $1/2$ but only one at $10^{-4}$. The differential still has full rank at all four points. Normalized room is undefined when $g=0$. Among 32,768 two-clock ball dots, all 32,768 have a direction with room at least two and only three have one below one. The first count is inevitable at full rank here: the geometric mean room is 32. Neither threshold alone selects a useful split.

Adding a differentiable scalar reading $h$ to a placement $F$ is a different rank test. The joint kernel is $\ker dF\cap\ker dh$, so adding $h$ gains one rank exactly when $dh$ is nonzero on some direction hidden by $F$; removing it loses the same rank. For $F(x,y)=x$ at the origin, the marks $2+x$ and $2+y$ have identical size and unit gradient length. The first duplicates a visible direction (ranks $1\to1\to1$); the second reads the hidden $y$ direction ($1\to2\to1$). This adds an observation, not a point. A discrete address or a cusp in a folded phase does not supply such a derivative.

## How far can a point move before its layout runs short?

[`Form::reach` and `Prepared::reach`](../../src/experimental/bend.rs) take a point's shares and a count $n$. The point's spacing is $s = (m/n)^{1/D}$, with $m$ the measure factor of the differenced Jacobian over its $D$ shares: the spacing of $n$ points spread evenly by share. Each share then takes the step its Jacobian column says moves the point one spacing, at most half the share, forward unless that would leave $[0, 1)$. The reach is the least distance actually moved, over $s$. It is 1 where the layout runs straight over a spacing: within $10^{-9}$ at three points of the square, edge included, and within $10^{-6}$ on the circle, both at 4,096 points. It falls below 1 where a share curls or runs out within a spacing. On the circle of 2 points, the half turn moves a diameter $2/\pi$ against a spacing of 1, so the reach is $2/\pi$. On the sphere at 4,096 points it is above 0.999 on the equator and falls strictly as the area share goes from $10^{-3}$ to $10^{-11}$, to below 0.01 (`the_reach_is_one_on_straight_layouts_and_falls_where_a_share_curls`). It is 0 where the differenced measure factor is 0, and `None` for $n = 0$.

A square opened by a slab of half-thickness $a$ reads three shares with measure factor $8a$, so $s = (8a/n)^{1/3}$. The thickness share moves at most half its range, a distance $a$, and the two flat shares move $s$ while $s \le 1$. The reach is therefore $\min(1, a/s)$: it falls as the sheet thins and is 1 once the half-thickness reaches a spacing, that is, once the sheet is two spacings thick (`the_reach_falls_as_a_sheet_thinner_than_a_spacing_opens`, at 4,096 points, half-thickness 0.001 to 0.5).

On two clocks in the ball at 1,024, 4,096 and 32,768 dots, every dot nearer than 0.7 spacings to a neighbour reaches 0.66 or less, and no two dots that reach 0.8 or more are nearer than 0.88 spacings (`the_reach_separates_crowded_clock_dots_at_every_count`). Dots reaching under 0.8 number 216, 272 and 427. Nearest-neighbour gaps are exact below one spacing.

**Does dropping short-reach dots improve fill?** Measured on the two-clock ball, it nearly doubles the closest-pair distance but leaves a hole more than twice as large as dropping the same number of evenly spaced addresses. No dot moves. All lengths use the original spacing $\sqrt[3]{V/N}$, including after removal. For the control, if $k$ dots must go, drop address index $i$ (zero-based, in emitted order) when $\lfloor(i+1)k/N\rfloor>\lfloor ik/N\rfloor$.

| Original count | Rule | Kept | Closest pair | Largest hole radius |
|---:|---|---:|---:|---:|
| 4,096 | Keep all | 4,096 | 0.468 | 1.115–1.126 |
| 4,096 | Keep reach ≥ 0.8 | 3,824 | 0.902 | 3.460–3.471 |
| 4,096 | Evenly spaced removals | 3,824 | 0.468 | 1.340–1.351 |
| 32,768 | Keep all | 32,768 | 0.441 | 1.130–1.141 |
| 32,768 | Keep reach ≥ 0.8 | 32,341 | 0.886 | 3.468–3.479 |
| 32,768 | Evenly spaced removals | 32,341 | 0.441 | 1.281–1.292 |

The hole radius is the greatest distance from any point of the **closed ball**, including its surface, to the nearest retained dot. `holding_back_short_reach_dots_trades_spacing_for_holes` encloses it by subdividing cubes. Nearest-dot distance changes by at most the distance travelled, so its value at a cube centre plus the half-diagonal bounds the whole cube. Subdivision stops when no cube can beat the best lower bound by more than 0.01 spacing; the table rounds outwards. On these counts, keep reach as a reading of the placed form, not a default removal rule in the cover. A viewer can choose the larger gap, but it pays for that choice in coverage.

`only_two_clocks_crowd_only_where_the_ball_runs_short` lays 32,768 dots in the ball for each law $x^3+ax^2+bx-1$ and for its reversed law $(-b,-a)$, whose roots are the reciprocals. Reversing a turn, $-r \bmod 1$, reflects the ball's longitudes, which leaves every gap and every reach unchanged, so it adds no row.

| law $[a,b]$ | dots below 0.7 spacings | of those, reach $\ge 0.8$ |
|---|---|---|
| two clocks $[1,-2]$ / reversed $[2,-1]$ | 15 / 15 | 0 / 0 |
| plastic $[0,-1]$ / $[1,0]$ | 16,773 / 16,796 | 16,617 / 16,640 |
| supergolden $[-1,0]$ / $[0,1]$ | 6,323 / 6,308 | 6,125 / 6,109 |
| supersilver $[-2,0]$ / $[0,2]$ | 1,860 / 1,860 | 1,772 / 1,777 |
| golden $[0,-2]$ / $[2,0]$ | 32,661 / 32,494 | 32,313 / 32,142 |

Under two clocks every crowded dot is one where the chart runs short within a spacing. Under every other law nearly all crowded dots reach 0.8 or more. The table shows co-location only. Low reach is neither a necessary condition for crowding across these laws nor, from this comparison alone, an explanation for a particular close pair. Golden's cubic is reducible, $(x+1)(x^2-x-1)$, and almost every dot crowds.

**Proved on an orthogonal flat placement.** Two dots differ by a wrapped turn $u\in(-1/2,1/2]$ and raw reach and climb $x,y$. The heptagon norm gives $|u(x+u)(y+u)|\ge1$. With $a,b,c$ spacings per unit on the three axes and $7abc=1$, the arithmetic–geometric mean gives length at least $L=\sqrt3/\sqrt[3]7$ for $(au,b(x+u),c(y+u))$. Removing the shear costs at most $\tfrac12\sqrt{b^2+c^2}$. This flat statement uses **climb**, not rank. **Measured:** 65 flat boxes held the floor with least margin 0.042. Substituting a ball dot's tangent stretches without correction failed at 131,072 dots by 0.069.

**Proved correction for the solid ball.** Let $R=1/\sqrt\pi$, $s=(4\pi R^3/(3n))^{1/3}$, $W=\sqrt{7n}$. At the chosen dot let $r$ be distance from the ball centre, $h=r\sin\theta$ distance from its polar axis, and $v=(r/R)^3$ its volume share. The local stretches in spacing units, per raw turn, reach and climb, are $a=2\pi h/s$, $b=2r/(W s\sin\theta)$, $c=r/(3vWs)$; their product is $1/7$. The counted cover uses volume rank, not linear climb. Before placement, take the range $E=\max e_i-\min e_i$ of $e_i=\mathrm{climb}_i-Wi/n$ over the counted addresses. Then replacing raw climb differences by $W\Delta v$ costs at most $E$ in that coordinate. No nearest-neighbour data enters this correction.

For a candidate distance $d$ in spacings, put $t=ds<h$. Every Cartesian chord from the dot shorter than $t$ stays off the axis. Along it both $r$ and $h$ change by at most $t$. The inverse chart's gradients for longitude in turns, equal-area height, and volume are orthogonal, of lengths $1/(2\pi h)$, $h/(2r^2)$ and $3r^2/R^3$. Scale each gradient by the reciprocal of its starting length. The operator norm anywhere along the chord is bounded by

$$K(t)=\max\left\{\frac h{h-t},\ \frac{1+t/h}{(1-t/r)^2},\ (1+t/r)^2\right\}.$$

Integrating on a shorter straight chord bounds the scaled share difference by **less** than $dK(t)$ in spacings (wrapping longitude can only shorten the difference). In the other direction the flat norm argument, including the rank error, bounds the same length below by $L-\sqrt{(b/2)^2+[c(1/2+E)]^2}$. Thus any $d$ with $dK(ds)$ at most that lower bound is a certified floor. The left side increases with $d$; bisect below $\min(1,h/s)$ and keep only the certified lower endpoint, starting at the trivial floor zero. This is a finite-distance curvature allowance, not a Hessian sampled only at the dot.

At **every** dot there is also the radial floor $R[(v+1/n)^{1/3}-v^{1/3}]/s$: ranks differ by at least one and cube-root increments decrease. This remains valid at the final rank, even though the extrapolated next radius is outside the ball. Use the larger floor off the axis and only the radial floor on it. These are bounds on distance to another **counted heptagon dot in the solid ball**, not an exact expression for `reach` or a guarantee for other laws. The real-arithmetic proof uses the actual rank-error range of each count; the numerical replay `two_clock_ball_floor_accounts_for_curvature_and_rank` checks all dots at 1,024, 4,096, 32,768 and 131,072 against Cartesian gaps.

## Can a ball have a real dimension?

[`bend::shadow`](../../src/experimental/bend.rs) uses three shares. For integer $d\ge3$, project a uniform $d$-ball onto three axes. Its density on the unit ball is proportional to $(1-r^2)^{(d-3)/2}$. This law extends to real $d>1$. The first two shares still give direction; the third is the mass inside radius $r$, the regularized incomplete beta function

$$s=I_{r^2}\left(\tfrac32,\tfrac{d-1}2\right),$$

and `shadow(d, s)` returns the volume share $r^3$ to lay on `Chart::Ball`.

Choose the road by its destination. Sphere → Ball remains `Fill`: it closes a hollow shell. Sphere → Shadow now takes one `Project` bend: at progress $t$ the frame is `Form::projected(1 + 3t)`, reaching the ordinary ball at $t=2/3$. Ball → Shadow remains `Shadow` at $d=3+t$. Reverse the route to retrace it. All these frames share the sphere's bounding box. A single bend run together is the same bend; composing several bends at once interpolates their geometric fill and shadow amounts, rather than projecting a sphere that has not yet formed.

**Proved:**
- For integral $d\ge2$, normalize $d+2$ independent standard normals to get a uniform point on the unit sphere $S^{d+1}$. The sums of squares on its first three axes and its remaining $d-1$ axes are independent chi-squares, so the fraction in the first three is $\mathrm{Beta}(3/2,(d-1)/2)$. Angular symmetry makes the direction uniform independently of this squared radius. This is precisely the law above (and, for integral $d\ge3$, the three-axis marginal of the uniform $d$-ball). Real $d>1$ continues the beta parameters, not a literal count of axes. At $d=1$ the point already lies on $S^2$; $d=2$ projects $S^3$, and $d=3$ projects $S^4$ to the uniform ordinary ball.
- As $d\downarrow1$, mass below each fixed $r<1$ tends to zero: the beta integral up to $r^2$ stays finite while its normalizer diverges. Each positive quantile therefore tends to the rim along its original direction. The zero quantile stays at the centre for every $d>1$; at $d=1$ the sphere ignores that share. Convergence is not uniform in the share. A dimension rounded to 1 uses the sphere itself.
- At $d=3$ the mass is $r^3$, the ball chart itself.
- At $d=4$ the placement is the 4-ball with one axis dropped.
- As $d$ falls toward 1 the mass gathers onto the sphere. As $d$ grows it gathers toward the centre.

**Measured:**
- At $d=3$ the function returns its input directly. The replay checks bit equality on the $k/100000$ grid, all 32,768 two-clock shares and subnormal inputs.
- At $t=10^{-7}$ every one of 32,768 two-clock dots is within $10^{-12}$ in chart coordinates of its sphere point. This checks a finite cover of positive midpoints, not its zero-share exception.
- At $d=4$, lay two clocks' radii at 32,768 dots by the shadow law and take the first three coordinates of `cover_four_rests` laid in the 4-ball. The Kolmogorov distance between the two is 0.00089; the test bound is 0.002.
- For a counted cover, `bend::shadows(d, n)` reads the same radial volume shares in rank order without storing the frame. At 32,768 dots every returned volume was within $10^{-12}$ of `shadow` for $d=1.01,2,2.5,3.5,4,33$. To time the radii against the scalar call, not a viewer frame, replay `cargo test --release --features experimental --lib time_ordered_shadows -- --ignored --nocapture`.
- For positions and stretch, use `let mut dots = frame.ordered(n)` and call `dots.lay(shares)` once per dot. If the third share is not the current counted midpoint, the call uses that share's scalar inverse instead. To time it against `frame.lay` on the same prepared frame, excluding drawing, replay `cargo test --release --features experimental --lib time_ordered_placements -- --ignored --nocapture`.

The other radial law, radius $=$ order$^{1/d}$ with mass inside $r$ growing as $r^d$, also keeps $d=3$. It was not adopted because at $d=4$ its radii follow $r^4$, not the 4-ball's shadow.

**Where do the fill's frames sit?** The endpoints agree: sphere ($t=0,d=1$) and ball ($t=1,d=3$). For $0<t<1$ the fill leaves the core of radius $(1-t)R$ empty, while every shadow at finite $d>1$ has density throughout the interior. Compare their mean squared radii instead:
- The shadow has $E[r^2]=3/(d+2)$.
- With $h=(1-t)^3$, the fill frame has $E[r^2]/R^2=\tfrac35(1-h^{5/3})/(1-h)$.
- Equating the two moments gives $d=5(1-h)/(1-h^{5/3})-2$, with $d=1$ understood as the limit at $t=0$.

As $t$ runs from 0 to 1, that $d$ runs 1, 1.79, 2.52, 2.93, 3 at $t=0,\tfrac14,\tfrac12,\tfrac34,1$. The fill and the shadows below 3 both hold their mass outward. The fill does it with a hollow, the shadow with a thinned interior.

**Local spacing.** In the regular interior of the unit ball the geometric volume per probability share is $\tfrac{4\pi}{3}\,dv/ds$. For $n$ equally weighted dots take the cube root of the local volume per dot, $(4\pi(dv/ds)/(3n))^{1/3}$, as the spacing unit. The table gives the first percentile of nearest-neighbour distance in these units, first over every dot and then over the dots at least two local spacings inside the rim.

| Dots | $d=2.5$ | $d=3$, the ball chart | $d=3.5$ |
| ---: | --- | --- | --- |
| 32,768 | 0.844; 0.900 | 0.904; 0.904 | 0.848; 0.899 |
| 262,144 | 0.869; 0.903 | 0.906; 0.906 | 0.871; 0.904 |

Two spacings inside the rim, the shadows keep the ball chart's figure to within 0.005 at both counts. Over every dot they fall short, at the rim. There

$$\frac{dv}{ds}=\tfrac32\,B\left(\tfrac32,b\right)(1-r^2)^{1-b},\qquad b=\tfrac{d-1}2,$$

runs to 0 when $d<3$ and to infinity when $d>3$. So it changes by a large factor across one spacing, and the local spacing, a first-order reading of the chart, stops describing a dot's neighbourhood. That shell thins as the count grows: between the two counts the whole-ball figure rises from 0.844 to 0.869 and from 0.848 to 0.871. These are measurements at two counts, not a limit.

Replay `cargo test --release --locked --offline --features experimental --lib -- shadow ball_of_three real_dimension thinner_rim --include-ignored --nocapture`; the 262,144 row is the ignored test.

### Which rank sets the pace from Ball to Shadow?

**An interior rank near 40.42% decides.** For a unit-radius ball and a
unit trip, impose a limit of $1/129$ on **each** point's integrated squared
speed. Linear dimension fails; moving that rank at constant radial speed
succeeds. Both boundary ranks stay still. Keep the centre, direction and
mass rank fixed and the same ordered shapes, $3\le d\le4$. Multiply bills
by $R^2$ for chart radius $R$. This is neither `Project` nor a bound on
instantaneous speed.

The argument below checks the tangent construction from the supplied
*What sets the worst point’s cost in Morph?*, Appendix B.
Write $b=(d-1)/2$, $h_b(r)=c_b r^2(1-r^2)^{b-1}$ for the normalized
radial density, $F_b$ for its integral and $r_b$ for the inverse.
Increasing $b$ multiplies the density by a decreasing function, shifting
mass inward. Write $V_b(q)=-\partial_b r_b(q)$ and
$D(q)=q^{1/3}-r_{3/2}(q)$. Find a stationary displacement $D'(Q)=0$
by bracketing a sign change of
$27F_{3/2}(r)^2-h_{3/2}(r)^3$ and taking $Q=F_{3/2}(r)$.
There is no need to assume this is the largest displacement.

For a selected rank $p$ near $Q$, use elapsed fraction
$t=(p^{1/3}-r_b(p))/D(p)$. This increases from zero to one. If
$V_b^2$ lies below its tangent at $p$ for every $b$, then

$$
E(q)=D(p)\int_1^{3/2}\frac{V_b(q)^2}{V_b(p)}\,db
\le D(p)^2+2D(p)(q-p)D'(p).
$$

At $p=Q$ the second term vanishes. The first is the squared chord
of the witness, a lower bound by Cauchy–Schwarz for **any** clock.
For the rounded rank the [bounds](../../tests/motions/shadow_bounds.rs)
keep the residual over $0\le q\le1$. For linear dimension a lower bound
already exceeds the limit: twice the sum of the squared displacements
on the two halves. The independent calculation splits the beta integral
at $r^2$, integrating the binomial series from each end. After the
constant the terms are negative, with successive magnitude ratios below
$r^2$ or $1-r^2$ respectively. Square roots suffice for the half and
final dimensions. Basic operations and square roots round outwards.

**Why the tangent covers even the rim.** Suppress $b$ and write
$v(r)=V(F(r))=rA(z)$, $z=r^2$. Use

$$
A=S_0-\sum_{n\ge1}d_nz^n,\quad
S_{n-1}=\frac{1/n+(2n+3)S_n}{2n+2b+1},\qquad d_n=S_{n-1}-S_n.
$$

Substituting $1/[2b(n+2)]$ and $1/[2b(n+1)]$ as lower and upper
bounds for $S_n$ preserves them one step back. The recurrence does not
amplify errors, so these shrinking bounds define a unique solution.
Then $0<d_n\le1/(2n^2)$ and $A=(1-z)\sum S_nz^n>0$ inside.
Substitution gives $(hv)'=h[3S_0+\log(1-r^2)]$. Since $hv$ vanishes at
both ends, normalization gives $3S_0=\partial_b\log c_b$; integrating
and differentiating the quantile identity identifies $v$ and gives
$v''<0$ on the interior.

Set $T=\sum n d_nz^n/A$, $e=v'/A=1-2T$ and
$L=rh'/h=2-2(b-1)z/(1-z)$. Twice differentiating $V^2$ in rank
gives the sign of

$$e^2-Le-2\sum n(2n+1)d_nz^n/A.$$

The interval replay covers $1\le b\le3/2$ in 512 slices, keeping
128 terms and bounding both omitted sums by
$z^{129}/[258(1-z)]$. It checks $v'(1/\sqrt2)<0$, and at $.88$
checks $T<2.1$ and $d_1z/A<.9$; both ratios increase with radius.
Up to $.88$, if $e\ge0$ then $r<1/\sqrt2$ and $L\ge1\ge e$.
Otherwise $L\le2$ bounds the expression above by
$4T^2-1-10T+4d_1z/A<0$ (check both ends of $[.5,2.1]$).
Hence the tangent suffices there.

Both witness radii stay in $[.65,.74]$ throughout. Beyond $.88$ the
curve decreases. The tangent there is at least

$$\min(v(.65),v(.74))^2+(1-p)\frac{2v(.74)v'(.74)}{3(.74)^2},$$

which the same intervals verify exceeds $v(.88)^2$. Indeed $v$ is
concave, the rank slope at $p$ is no smaller than at $F(.74)$, and
$h(.74)\ge3(.74)^2$ by log concavity in $b$ (the normalizing integral
is log convex by Hölder; check both endpoints).

**Use only when the limit matters.** The [replay](../../tests/motions/shadow_clock.rs)
adds one radial evaluation at setup and 40 per interior frame, shared by
all points, versus none to set linear dimension. A saved dimension
recovers elapsed time with one evaluation; run time backwards to return.
The proof covers the real law, not rounding inside `shadow`. The replay
checks the inverted radii against independent brackets at three dimensions,
then checks clock residuals and finite chord bills on actual placements.
Those samples are not an all-rank floating-point guarantee.
Run `cargo test --locked --offline --features experimental --test bend_motions shadow_clock -- --nocapture`.
