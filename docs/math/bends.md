# Closing a shape: forced joins and travel

The bends in [`experimental::bend`](../../src/experimental/bend.rs) that close a shape are these:

- `Roll`: the segment $[-1,1]$ into the circle of circumference 2;
- `Tube`: the square into the cylinder;
- `Fan`: the square into the disk of area 4;
- `Cap`: that disk into the sphere of the same area;
- `Fill`: the sphere into its ball.

Each active share marks a fraction of the current length, area or volume. `Fill` starts on a surface; only after it starts does its third share divide the [occupied volume](bend-motions.md#how-much-torque-does-the-same-ball-need). Keeping these fractions leaves room to change the frame and the clock.

Replay the five bends with `cargo test --locked --offline --features experimental --test bend_travel`.

## Which joins does the change of shape force?

| Bend | Least join the shape forces | Join the bend makes |
| --- | --- | --- |
| Roll | one point: two ends meet | the two ends meet at the top, opposite the midpoint |
| Tube | an edge from rim to rim, of length at least 2 | one straight generator of length 2 |
| Fan | none | the inner edge shrinks to the center, and the side edges meet along a radius of length $2/\sqrt\pi$ |
| Cap | the whole rim; its least image is one point | the rim closes at the sphere's top |
| Fill | some join on closing a thick shell; one image point suffices | the inner sphere collapses to the ball's center |

Every join a bend makes appears only in its last frame. Each earlier frame lays out one to one the points its starting chart keeps apart. The cap's two side edges are already joined along the disk's seam radius at the start, and they stay joined in every frame.

**Tool.** Let $f$ be a continuous surjection from a compact space to a Hausdorff space, one to one over an open set $U$. Then $f$ is a homeomorphism from $f^{-1}(U)$ onto $U$: $f$ is closed, as is its restriction to a full preimage. Call the closure of the places with more than one preimage the **join** $J$, and apply the tool with $U$ its complement.

- **Segment to circle.** If $J$ were empty, the segment would be homeomorphic to the circle. It is not: removing a middle point disconnects the segment, but no single point disconnects the circle. Gluing the two ends is enough, and that is the roll's join.
- **Square to cylinder.** A loop around the cylinder that missed $J$ would lift to a loop in the square. That loop shrinks to a point in the square, so its image would shrink in the cylinder, which a loop around a cylinder cannot. So $J$ meets every loop around the cylinder. By a standard fact of plane topology, a compact set in an annulus meets every loop around it only if one of its connected pieces meets both rims. Projected on the axis, such a piece covers the full height 2, so it is at least 2 long. The tube's seam is a straight generator of exactly that length.
- **Square to disk.** The square and the disk are homeomorphic, so no join is forced. Shirley and Chiu's concentric map (*J. Graphics Tools* 2(3), 1997) even holds area: on the triangle $|a|\ge|b|$ it sets $r=a$ and $\theta=\tfrac\pi4\,b/a$, with constant area element $\pi/4$. The fan's joins come from the disk chart, which lays out shares by angle and by area from the center. That chart glues the square's side edges along a radius and shrinks its inner edge to the center. Any motion that ends at the chart's places has those joins in its last frame.
- **Disk to sphere.** The part of the disk mapped one to one onto the open set $U$ is an open surface without edge, so by invariance of domain it holds no rim point. Every rim point therefore lands in $J$. Shrinking the whole rim to one point gives the sphere, and that is the cap's join.
- **Sphere to ball.** A thickened sphere has two boundary spheres and the ball has one, so some join is forced. Shrinking the inner sphere to one point gives the ball, and that is the fill's join.

`closing_bends_join_only_in_their_last_frame_and_only_where_forced` checks the joins at amounts $1/2$, $0.9$, $0.99$ and 1.

## How far do the points travel?

For each point, measure the **path length** $\int_0^1|\dot X|\,dt$ and the **summed squared speed** $\int_0^1|\dot X|^2\,dt$, with the bend's amount as time. Average both over the shares; equal steps of the shares weigh every point by its length, area or volume. For every point the straight move $X_0+t(X_1-X_0)$ between the same end places travels least by both measures: a path is never shorter than its chord, and $\int|\dot X|^2\ge|X_1-X_0|^2$ by Cauchy–Schwarz. None of the straight moves holds its shares. Halfway, the straight roll is $4/\pi$ long instead of 2, and the straight fan, cap and fill spread area or volume unevenly across the frame.

| Bend | Bend: path, squared speed | Straight move | Motion that holds every share | Its path, squared speed |
| --- | --- | --- | --- | --- |
| Roll, Tube | 0.496, 0.436 | 0.444, 1/3 | roll lowered by $0.3\,(c(t)-t/\pi)$ | 0.493, 0.422 |
| Fan | 1.049, 1.608 | 0.814, 0.824 | the fan resting on its inner edge, whose midpoint runs straight to the center | 1.065, 1.676 |
| Cap | 0.680, 0.734 | 0.650, 0.594 | amount $1-(1-t)^{1.4}$, centroid rising uniformly | 0.676, 0.650 |
| Fill | 0.141, 0.0437 | 0.141, 0.0318 | amount $1-\sqrt{1-t}$ | 0.141, 0.0336 |

All figures are means over the shares. The tube travels exactly as the roll, since its second share only rides along the axis. The fill moves every point straight in along its own radius. Its mean path is therefore a quarter of the sphere's radius $1/\sqrt\pi$, and its straight move's squared speed is $1/(10\pi)$. `share_holding_alternatives_beat_the_roll_cap_and_fill_but_not_the_fan` replays the table to within 0.2% and the closed forms exactly.

### Which dots benefit from the low-energy turn?

**Keep two sums, not an average radius.** For the [direct circle to
disk](../../viz/docs/lab.md#what-does-bend-keep), hold the shape clock, linear
center path and end frames fixed. Change only the shared tilt about X.
For longitude $\phi$, disk area share $v$ and fixed nonnegative weight
$w$ per label, add up

$$A=\sum w\cos^2\phi,\qquad B=4\pi\sum wv\cos^2\phi.$$

**Low energy** beats **Constant angular speed** (Even) exactly when
$B>\sqrt{2\pi}\,A$. A dot on
the tilt axis has no vote. For any other single dot, Low costs **more**
inside the area fraction $1/(2\sqrt{2\pi})$, less outside. Swap shares
$0$ and $1/2$ between two equally weighted dots with squared cosines
$1$ and $1/4$: the ordinary mean stays $1/4$, but $B/(4\pi A)$ changes
from $1/10$ to $2/5$, reversing the decision.

**Add batches before taking the root.** For $A,B>0$ put $k=\sqrt{B/A}$.
At $\theta=\pi t/2$, write $(c,s)=(\cos\theta,\sin\theta)$. The optimal
quarter turn is

$$(\cos\alpha,\sin\alpha)=(c,ks)/\sqrt{c^2+k^2s^2}.$$

Here is the shape-independent condition. Before the turn, each label
stays on a fixed ray in the plane perpendicular to the axis. Its squared
distance from the axis interpolates as $a^2c^2+b^2s^2$ between its
endpoint values. Motion along the axis is arbitrary. Set $A,B$ to
$\pi^2$ times the weighted sums of $a^2,b^2$. On the disk route
$\pi^2 r^2=c^2+4\pi v s^2$ and the distance is $r|\cos\phi|$, giving
the sums above.

Radial and angular velocities are orthogonal; the cross term with the
constant center velocity integrates to an endpoint difference. Thus
only $\int_0^1 J\dot\alpha^2\,dt$ varies in the weighted sum of integrated
squared speeds, with $\pi^2J=Ac^2+Bs^2$. By Cauchy–Schwarz the cost
times $\int_0^1 1/J\,dt$ is at least $(\pi/2)^2$. Equality requires
constant $J\dot\alpha$, precisely the displayed turn. It minimizes
over all absolutely continuous tilts. A ray that itself turns contributes
its angular velocity **inside** the square; endpoint distances no longer
suffice in general.

For any positive setting $p$ in place of $k$, the varying cost is
$(Ap+B/p)/8$: differentiate $\int_0^1(xc^2+ys^2)^{-1}dt=1/\sqrt{xy}$
(substitute $\tan\theta$) in $x,y$ at $1,p^2$. The excess is
$A(p-k)^2/(8p)$. Comparing $p=1$ with $p=\sqrt{2\pi}$ gives the disk
test. If both sums vanish every tilt ties. If only $B=0$, taking $p$
down to zero delays the turn to arrival: the infimum is zero but no
absolutely continuous turn attains it. Reverse time if only $A=0$.

**Can every tracked dot save at once?** Ignore dots always on the
axis. If one has $a=b$, Even already uniquely minimizes its cost.
If two have opposite signs of $b^2-a^2$, positive weights on those
two alone give $A=B$, again making Even uniquely best. No change
can then avoid hurting someone. Conversely, for finitely many dots
all expanding, choose $p>1$ close enough to one that $pa^2<b^2$
for each. Each beats Even by the cost formula. Reverse the inequalities
for contraction. On the disk the dividing label is $v=1/(4\pi)$,
where the radius stays constant, not the Low versus Even tie above.

**How much can one dot save at the other’s expense?** Take the inner
and outer labels $(\phi,v)=(0,0),(\pi,3/(4\pi))$. Their tilt costs are
$I=p/8$ and $O=(p+3/p)/8$. All other contributions to each dot’s energy
stay fixed. With weights $2:1$, Even uniquely minimizes $2I+O$. The
outer dot alone prefers $p=\sqrt3$, a faster start from the circle.
That setting costs **both** dots less than Low ($p=\sqrt{2\pi}$).

For an inner tilt budget $I\le h$ with $h>0$, choose
$p=\min(8h,\sqrt3)$. No other shared turn can lower $O$: the chosen
turn minimizes $(3/p^2-1)I+O$ by the two-sum rule, and either spends
the whole budget or gives $I$ zero weight. A zero budget is impossible
with the prescribed end frames. From disk to circle use $1/p$ for the
angle travelled from departure: reversing time preserves both costs.

[Replay the same labels through the moving frames](../../viz/src/scene/belt.rs):
`cargo test --locked --offline -p morph-viz --lib finite_deal`.

### What happens to a point on the seam?

The table gives **share averages**, not bounds on individual points. Write $D=2/\sqrt\pi$ for the disk radius and $s\in[0,1]$ for the cap's area share. At fixed longitude its distance from the axis and height are $(D\sqrt{s-s^2t^2},Dst)$. Differentiating gives $|\dot X|^2=D^2s^2/(1-st^2)$. Thus for $0<s<1$ the path length and energy are
$$
L(s)=D\sqrt{s}\arcsin\sqrt{s},\qquad
E(s)=D^2s^{3/2}\operatorname{atanh}\sqrt{s}.
$$
The center stays still. At the rim $s=1$ the quarter-circle path has finite length $\pi D/2$, but its energy up to time $T<1$ is $D^2\operatorname{atanh}T$, which diverges as $T\to1$. The rim has zero area share. With $v=\sqrt{s}$, integration by parts gives the finite mean
$$
\int_0^1 E(s)\,ds
=\frac{2D^2}{5}\int_0^1\frac{1-v^5}{1-v^2}\,dv
=\frac{2D^2}{5}\left(\frac34+\log 2\right).
$$
The table's `0.734` is a finite-frame estimate over midpoint shares; it neither includes the rim nor measures its divergence.

The fill shows the opposite tradeoff. Its inner radius falls as $R(1-t)$, $R=D/2$, so the innermost label travels $R$ with energy $R^2$. On the eased clock its radius is $R\sqrt{1-t}$: same path, but the energy to $T$ is $-(R^2/4)\log(1-T)$, unbounded even though the **mean** improves. The roll's midpoint also loses: its original travel is zero; lowering the frame moves it away and back. A better mean motion need not be a gentler motion for the point being watched.

## Is any bend the least-travel motion that holds every share?

**No for mean energy** for the roll, the tube, the cap and the fill. Each comparison keeps both end places and every share while lowering mean energy. Mean path length also decreases except for the fill, whose paths are already straight. The fan already takes the one saving found for it. The savings come from three moves:

- **Translate each frame.** Replace $X$ by $X-\tau(t)$ with $\tau(0)=\tau(1)=0$. For centroid $c$, mean energy becomes $E-2\int\dot c\cdot\dot\tau\,dt+\int|\dot\tau|^2\,dt$. Completing the square shows that uniform centroid velocity saves $\int|\dot c-\Delta c|^2\,dt$, the most possible by translation.
  - The roll's centroid rises along $c(t)=(1-\operatorname{sinc}\pi t)/(\pi t)$ from 0 to $1/\pi$. Making that rise uniform saves about $0.02747$, down to 0.408, but lengthens the path to 0.504. Taking 0.3 of that translation lowers both.
  - A fan resting on its inner edge, with the edge's midpoint running straight to the center, has a centroid that starts and ends at the origin but dips in between. The frame of amount $a$ is a sector of half-angle $k=\pi a$ with radii $r_i=(1-a)/k$ and $r_o=\sqrt{r_i^2+4/k}$. Its centroid lies $\frac{2(r_o^3-r_i^3)\sin k}{3k(r_o^2-r_i^2)}-r_i-(1-a)$ along the axis, $-0.106$ at $a=1/2$. The fan moves each frame by minus that centroid, which lowers the mean squared speed by 4.1% and the mean path by 1.5%. The offset is smooth in the amount, so every point's speed stays bounded.
  - The cap's centroid already rises uniformly. By Archimedes the cap's area is spread evenly in height, so its centroid sits at $a/\sqrt\pi$. No translation lowers the cap's squared speed. The fill's centroid never moves.
- **Turn each frame.** Write $y=X-c$ and average over uniform shares. A turn with angular velocity $\omega$ in the moving frame adds $2\omega\cdot E[y\times\dot y]+E[|\omega\times y|^2]$ to mean squared speed. A single mirror only forces the mean cross product to be normal to its plane. Here **two** fixed mirrors preserve the paired positions and velocities: the layout plane and its bisector for roll and fan, the middle and across bisectors for tube, two meridians for cap and fill. The cross product's mean must vanish. So rotating these frames cannot lower mean energy. This need not hold for a finite set of marked dots or another bend.
- **Re-time the bend.** A monotone clock $a=g(t)$ keeps paths and shares. By Cauchy–Schwarz, constant root-mean-square speed minimizes energy along a fixed sequence of frames. Not every clock improves it. For the cap, $1-(1-t)^{1.4}$ slows the closing rim; also restoring uniform centroid motion saves 11.4%. For the fill, $1-\sqrt{1-t}$ shrinks the hollow's area uniformly and saves 23%.

**What stays open.** None of these comparisons finds the least-energy shape path. The straight move is a lower bound, not generally admissible. The gaps are about 18% for roll, 49% for fan, 9% for cap and 5% for fill, relative to the best share-holding energies above (including the uniformly rising roll at 0.408).

### When is a flat middle frame free?

**Reversing depth can make a sheet the natural halfway frame. Closing
the very same slab onto the sheet does not.** Start with the eight
labelled corners of `Slab` at full thickness. If opposite depth labels
exchange places, each straight path goes through its `Sheet` address
at halfway. If depth stops at zero, halfway is still a half-thickness
`Slab`. Insist on the sheet there and even its best orientation doubles
the energy, from 1 to 2. Coincident labels may pass through one another.

This compares **two timed jumps**, not the smooth turn below. For any
labelled endpoints $p,q$, appointment $0<t<1$ and proposed placement $m$,
put $d=(1-t)p+tq$. Completing the square gives

$$
\frac{|m-p|^2}{t}+\frac{|q-m|^2}{1-t}
=|q-p|^2+\frac{|m-d|^2}{t(1-t)}.
$$

Average with the same positive weights throughout. If the middle shape
is prescribed but its pose is free, put its centroid at the centroid of
$d$ and centre both lists. A rigid pose is free of extra cost exactly
when it matches every $d$.

**If visits are free, splitting the clock costs nothing at constant
velocity.** Merge adjacent legs of durations $a,b>0$ and velocities
$u,v$ into one at $(au+bv)/(a+b)$. This keeps elapsed time and
displacement, and subtracts $ab(u-v)^2/(a+b)$ from the energy in one
coordinate. Merge from the start until one leg remains. Every subtraction
is nonnegative; all vanish exactly when all velocities agree. Sum in
each coordinate and then over points. With fixed endpoints, positive
point weights and positive durations, the minimizer for every point is
unique. With a zero weight, that point can take a different path for
the same cost. Even a point on the chord can cost extra if the visit
comes too early. Going from 0 through 1 to 2 in one second costs $16/3$
if the visit to 1 is at a quarter second instead of 4 at halfway.

[`Waypoint.lean`](../proofs/lean/Waypoint.lean) checks the signed
integer polynomial behind the merge after clearing $a+b$. The expansion
holds over the reals by distributivity; the positive-duration and
finite-subdivision argument is above. From the checkout root, run
`(cd docs/proofs/lean && lean -DwarningAsError=true Waypoint.lean)`.
Run `cargo test --locked --offline --features experimental --test bend_motions middle::`
for the finite Rust examples, not rounding guarantees or the renderer.

**Checking the identity needs no search tool.** Expand the cleared
polynomial and collect like terms. Changing the weighted speed from
$au+bv$ to $au-bv$ leaves a residual $4abuv$: it fails even for positive
durations, for example $(a,b,u,v)=(1,1,1,-1)$. Use the direct expansion
to check a proposed proof and the signed-duration and zero-weight cases
to check any claim about minimizers. A checked algebraic identity is not
evidence that a proof-search workflow saves human review time.

[Tsoukalas et al., §§3 and 5, Figure 3](https://arxiv.org/html/2605.22763v2#S5)
compare proof search after selecting problems the full agent solved.
The basic Lean-feedback loop eventually matched all nine Erdős
successes; the full agent was cheaper on two of the six plotted
comparisons. That does not establish parity on all 353 problems or
price human maintenance. On the frozen waypoint identity and its
sign-change control, a basic generate-and-check loop gave the same
answers as direct expansion. Keep the expansion and the pinned check;
there is no demonstrated gain from adding a search system here.

**Can any axis improve this pose?** Form $H=E[m d^\top]$. No rotation
improves it exactly when $H$ is symmetric and
$K=\operatorname{tr}(H)I-H$ is positive semidefinite. Indeed we want to
increase $E[d\cdot m]$. Turning by $a$ about a unit vector $n$ changes
that score by

$$
\sin(a)\,n\cdot E[m\times d]-(1-\cos(a))\,n^\top K n,
$$

from the axis–angle formula. If the cross mean is nonzero, point $n$
along it: a small positive turn gains to first order, while the
quadratic-form cost starts at second order. The cross mean vanishes
exactly when the three independent entries of $H-H^\top$ vanish.
For symmetric $H$, a negative direction of $K$ improves the score
with a half turn. Conversely, $K\succeq0$ makes the score change
nonpositive for every proper rotation. A nonidentity rotation ties
exactly when its axis lies in $\ker K$. Thus the pose is unique
among proper rotations exactly when $K$ is positive definite.

For $H=-I$, symmetry passes but $K=-2I$; a half turn raises the
score from $-3$ to $1$. For $H=\operatorname{diag}(1,0,0)$,
turning about the first axis ties, whereas a half turn about the
second lowers the score from $1$ to $-1$. These are realizable with
centred labelled pairs: give each of the six labels weight $1/6$,
with $m=\pm3e_i$ and $d=\pm H^\top e_i$ using matching signs.
[The finite controls](../../tests/motions/middle.rs) check symmetry,
the full positive-semidefinite condition and the ties independently
of the axis–angle argument. They do not certify a rounded fit near
a zero eigenvalue.

**For a sheet, go straight to the best orientation.** In orthonormal
sheet coordinates $x,z$ let $A=E[xd], B=E[zd]$. The images $u,v$ of its
axes must maximize $u\cdot A+v\cdot B$. Fix their unit normal
$n=u\times v$. Since $v=n\times u$, the squared maximum is

$$
|A|^2+|B|^2-(n\cdot A)^2-(n\cdot B)^2+2n\cdot(A\times B).
$$

Take $n$ along $A\times B$, then $u$ along $A+B\times n$. This attains
every bound at once. For parallel columns choose any normal perpendicular
to both; if both vanish every orientation ties.

In the [slab replay](../../tests/motions/middle.rs) the end frames swap
$x,z$ and negate the vertical axis. Weight corners with $x=z$ three
times as much as the others. For the unturned sheet the $xz$ block of
$H$ is $\left(\begin{smallmatrix}1/2&1\\1&1/2\end{smallmatrix}\right)$
and the rest is zero. Each coordinate axis **strictly prefers no turn**.
Yet a half turn about $(1,0,1)$ saves 8 in both cases. Run
`cargo test --locked --offline --features experimental --test bend_motions middle::`.

**A reflection is not a turn.** For fixed origins and labels, write
$H=E[m d^\top]=V\Sigma W^\top$ with singular values in decreasing
order. [Lawrence, Bernal and Witzgall, Theorem 1](https://doi.org/10.6028/jres.124.028)
maximize the score $E[d\cdot Um]$ over proper rotations with
$U=W\operatorname{diag}(1,1,\det(VW))V^\top$. Correcting a reflection
costs twice the smallest singular value in score. For a sheet that
penalty vanishes. Compare costs, not axes: at rank one a spin about
the fitted line is free, even though at rank two the two fitted axes
fix the third by handedness.

**A better endpoint pose can cost more at the next handoff.** On the
[128-point product grid](../../viz/src/scene/axis.rs#L252), turn the
disk or bowl toward the torus. Symmetry leaves one mixed entry
$H_{yz}=h$. With
$s=H_{yy}+H_{zz}$ the best turn about $x$ replaces $s$ by
$\sqrt{s^2+h^2}$ in the score. This attains the proper optimum:
the turned block is symmetric with nonnegative trace and determinant,
and $H_{xx}\ge0$. Both fits save travel. The better quarter turn gives
$|h|$ instead and improves
only the disk.

Now travel disk → torus → bowl, fixing the outer frames and giving each
straight leg one unit of time. The two best torus orientations differ.
Using one fitted torus pose for both legs beats the common axes. Let
$S>0$ be the extra saving from two separate fits before charging for
the switch. With the same pause of length $\tau$ in both routes, the
separate fits cost at least $C/\tau$ to join, where $C$ is the sum of
squared label displacements between those poses. A constant-speed turn
about their common axis costs $I\delta^2/\tau$, where $I$ is the sum of
squared distances to the axis and $\delta$ the angle change. So a pause
shorter than $C/S$ rules out switching between these two fits; a pause
longer than $I\delta^2/S$ makes that switch worthwhile. A jump with no
time allowance is not a motion.

**Best pairwise fits need not close.** Add the bowl → disk leg to the
same grid, keeping the origins fixed. Its best rotation is identity:
the cross matrix is diagonal and nonnegative. The three independent
turns about $x$ then sum to the difference between the two preferred
torus angles, not zero. With one pose per shape the relative turns
cancel. Keeping disk and bowl at the common axes and turning the torus
once beats common axes on the sum of squared distances travelled by
the same labels over the three unit-time legs. This is a feasible
saving, not a global fit over all three orientations.

[SE-Sync, §3, Theorem 1](https://arxiv.org/abs/1612.07386v2)
certifies the relative-pose maximum-likelihood objective when the
semidefinite optimum factors into proper rotations. Closure alone
does not distinguish our two feasible routes, and a certificate for
that other objective does not price their point travel. When choosing
a route for pinned labels, require closure and measure travel at the
same origins and leg times.

A half turn of this sampled torus can leave the point set unchanged
while moving pinned labels. Matching the two point sets then costs
zero only if the caller may interchange the labels. Replay with
`cargo test --locked --offline -p morph-viz a_common_longitude_is_not_always_the_cheapest_endpoint_pose`.

### What if only the size of the cloud is fixed?

Keep the same labels and positive weights for one unit of time.
Minimize the integral of the weighted mean squared speed. Write
$\langle p,q\rangle$ for the weighted mean of the dot products.

No rotation axis is needed. Move the centroid $c$ straight.
Stack the centred labels into **one** vector $r n$
of weighted norm $r$, the RMS distance from $c$. Prescribe a smooth
$r(t)>0$ matching both ends, not individual distances. For endpoint
directions $p,q$ separated by $0<\gamma=\arccos\langle p,q\rangle<\pi$, set
$$
H(t)=\int_0^t r(w)^{-2}dw,\qquad s=H(t)/H(1),\qquad
n=\frac{\sin((1-s)\gamma)p+\sin(s\gamma)q}{\sin\gamma}.
$$
This is spherical linear interpolation (SLERP) in **inverse squared
radius time**. Its minimum energy is
$$
|c_1-c_0|^2+\int_0^1\dot r^2dt+\gamma^2/H(1).
$$
Indeed the remaining bill $\int r^2\|\dot n\|^2dt$ becomes
$\int\|dn/ds\|^2ds/H(1)$. Every unit-vector path has length at least
$\gamma$ (its angle from $p$ changes at most as fast as it moves).
The constant-speed short arc attains both bounds. This is the same
clock as the [synchronized arcs](bend-motions.md#does-the-motion-need-a-middle-frame),
but here **shape is free**.

[`CloudMotion`](../../src/experimental/bend/cloud.rs) uses straight
chords unless size is required. Prescribing their own radius recovers
them whenever positive: they already minimize unconstrained energy.
The size constraint alone does not [bound each member’s speed](#when-does-one-member-set-the-clock).

**A bound does not settle a midpoint tie.** On one straight chord
coordinate at $t=1/2$, `CloudMotion::at` halves both endpoints before
adding. Take binary64 endpoints $a,b\in[-1,1]$, round each operation to
nearest, ties to even, and keep subnormals. Each halving is exact except
for underflow, where it costs at most $s/2$ for $s=2^{-1074}$. The sum of
the rounded halves has magnitude at most one, so its rounding costs at
most $2^{-54}$. Thus the absolute error is at most $2^{-54}+s$.
When both endpoints have magnitude at most the smallest normal, the
sum is exact and the sharper bound is $s$. Even there $(a,b)=(s,2s)$
returns $s$ instead of the even $2s$, and $(2s,-s)$ returns $s$ where
rounding the exact $s/2$ would return zero. A strict positive test can
therefore change even inside a valid absolute error bound.

On this domain, adding before halving gives the correctly rounded
midpoint (as a numerical value). Below twice the smallest normal the
exact sum is on the subnormal lattice and representable. Above that
boundary halving the binary64 grid preserves both distances and the
ties-to-even rule. Do not substitute this expression on the full admitted
domain: adding two maximum finite endpoints overflows; halving first
returns the maximum. Nor does the midpoint identity apply at other times.

[Solovyev et al., §§2–5 and 6.2](https://soarlab.org/papers/2018_toplas_sbbjrg.pdf)
bound round-off for a fixed expression and domain: keep the input in the
first-order coefficients, bound the remainder including subnormal errors,
and maximize the coefficient bound over the domain. Their HOL Light route
checks per-expression bounds against a rounding model, not the analyzer
implementation or a rounding-cell decision. For this branch the direct
bound and exact midpoint comparison suffice; no search or rewrite.

**A dot product can lose the turn.** From $(1,0)$ turn toward
$(\pm1,\delta)$ with $\delta=2^{-30}$. In binary64 the second length
rounds to one. Even clamped `acos` gives $0$ or $\pi$, missing
$\arctan\delta$ at either end. For unit directions $p,q$,
[Kahan’s half-angle formula, §12](https://people.eecs.berkeley.edu/~wkahan/Mindless.pdf)
reads $2\operatorname{atan2}(\|p-q\|,\|p+q\|)$: the lengths are twice
the sine and cosine of half the turn. The small length still reads
$\delta$ on these inputs. Keep the vectors too: negating $\delta$
preserves the angle but sends the near-half-turn midpoint to the
other side.

**Keep the short part of the turn.** Take the pair $\pm(0,2^{60},0)$
to $\pm(1,0,0)$, or $\pm(0,-2^{60},0)$ to $\pm(1,1,0)$. At half time
with linear radius, $s=r_1/(r_0+r_1)$ and $rs=r_1/2$. The first mark's
horizontal coordinate is
$$x=\frac{\gamma}{2\sin\gamma}\frac{\sin(s\gamma)}{s\gamma}.$$
Here $s\gamma<2^{-58}$, so the last factor differs from one by at most
$(s\gamma)^2/6$. The two answers round to $\pi/4$ and $3\pi\sqrt2/8$
at working precision. Run either trip backward and the clock fraction
rounds to one in binary64. Subtracting it from one loses the entire
horizontal displacement. Keep the two products $r(1-s)$ and $rs$
separately, even with a known angle.

The [coordinate tests](../../tests/bend_travel.rs) reverse the paths,
translate and split marks, and add a pair $2^{40}$ times as far away
with weights $2^{-80}$. Near a reflection, dividing each offset by its
radius and adding can bury a light mark’s transverse displacement in
roundoff. Recover the residuals of subtraction and division before
normalizing the sum. Check each mark: a small weighted error can hide
a change of sign on the light one.

There is a limit to what the formula can save: adding $2^{25}$ to a
transverse coordinate erases either sign of a
$2^{-30}$ tilt about zero. Both inputs now describe the same reflection.
Its chord is valid, but neither arc is preferred. A NaN coordinate
instead invalidates the input. Replay `cargo test --locked --offline
--features experimental --test bend_travel labelled_turn`.

**Does keeping size prevent collisions?** No. For $0<\gamma<\pi$ let
$d_0,d_1$ be the endpoint differences of any two marks. Their separation
vector on the arc is
$$
A d_0+B d_1,\qquad
A=\frac{r\sin((1-s)\gamma)}{r_0\sin\gamma},\qquad
B=\frac{r\sin(s\gamma)}{r_1\sin\gamma}.
$$
Factor out $A+B>0$. What remains is the chord separation
$(1-u)d_0+u d_1$ at $u=B/(A+B)$. Whenever **one** continuous,
strictly increasing $u$ takes every pair from 0 to 1, each chord
time has exactly one preimage. The positive factor preserves zeros
in both directions, so even simultaneous meetings and persistent
coincidences agree. Here $du/ds$ has the sign of
$A\,dB/ds-B\,dA/ds=r^2\gamma/(r_0r_1\sin\gamma)>0$.

For marks distinct at both
ends, a meeting occurs iff $d_1=-k d_0$ for $k>0$, at $u=1/(1+k)$.
From $\pm e_x,\pm e_z$ to $\mp e_x,\pm(2e_y+e_z)$ the first pair
meet at $u=1/2$. Here $\gamma=\pi/2$ and $r_1/r_0=\sqrt3$, so
$A=B$ requires $\tan(s\pi/2)=\sqrt3$. Thus $s=2/3$ and
$t=2/(2+\sqrt3)$ for linear radius, not the chord’s $t=1/2$.

**Separate clocks can reverse the order.** On a line keep marks at
0 and 10 fixed. Move one neighbour from 1 to $-2$ and the other from
12 to 9. Straight motion hits the fixed marks at $1/3$ and $2/3$,
respectively. Give the first neighbour progress $t^2$ and the second
$2t-t^2$. They now hit at $1/\sqrt3$ and $1-1/\sqrt3$, in reverse
order. The two groups stay apart throughout.

**Clearance can improve.** Linear radius gives $s=r_1t/r$. By sine
concavity $A>1-t$ and $B>t$ inside the move. Thus a pair's minimum
distance increases exactly when its chord minimum is positive and
strictly below both endpoint distances. For $\pm e_x$ to $\pm e_y$
it rises from $\sqrt2$ to $2$.

Equal directions keep $p$ and cannot add or remove a collision.
At opposite directions the chord collapses but a chosen semicircle
can keep the marks apart, as when turning a diameter through half a
turn. The library declines to choose that plane. If the radius reaches
zero, constant directions on either side
need not match and cost no angular energy.

**What does it cost to exchange two labels?** Swap the marks at
$(\pm1,0)$ in one second, keeping them at least one unit apart. Straight
travel costs 4 but collides. A rigid half turn costs $\pi^2$. The least
integrated mean squared speed is **$(2\sqrt3+\pi/3)^2/4$**. Without
labels, leave both marks still for zero cost.

Write the two absolutely continuous plane paths as $c\pm r/2$. Their
mean squared speed is $|\dot c|^2+|\dot r|^2/4$, so keep $c=0$. The
difference $r$ goes from $(2,0)$ to $(-2,0)$ outside the open unit disk.
Follow the upper tangent to $(1/2,\sqrt3/2)$, the rim to
$(-1/2,\sqrt3/2)$ and the other tangent to $(-2,0)$. At constant speed
$L=2\sqrt3+\pi/3$ the contacts occur at $\sqrt3/L$ and $1-\sqrt3/L$.
Reflection gives the other route.

To see why backtracking cannot help, follow the angle $\theta$ of $r$
continuously from zero. Reflect if needed so it ends at a positive odd
multiple of $\pi$. The angle is absolutely continuous since $|r|\ge1$.
It crosses $\pi/3$ then $2\pi/3$. Each end needs at least $\sqrt3$ of
travel to its crossing ray, by perpendicular distance. Between crossings
$|\dot r|\ge|\dot\theta|$ since $|r|\ge1$, costing at least $\pi/3$ in
length. Thus $\int_0^1|\dot r|^2dt\ge(\int_0^1|\dot r|dt)^2\ge L^2$.

With **strict** clearance the minimum gap on the closed time interval
exceeds one, so the middle bound is strict. The same infimum remains:
using tangents to radius $1<a<2$ gives length
$2\sqrt{4-a^2}+a(\pi-2\arccos(a/2))\to L$ as $a\downarrow1$.

### When does one member set the clock?

**The cheapest way to keep the group’s size can be too fast for one
member, even when both endpoint speeds pass.** Give three equal-weight
marks one second to go from $(-2,5,-3)$ to $(2,3,-5)$. These are signed
positions along the same line, in label order. With only those endpoints,
go straight at speeds $4,2,2$: mean action (mean integrated squared speed)
8, largest individual action 16. Each mark already attains its own lower
bound. But halfway the mean squared radius drops from $38/3$ to $32/3$.

Now hold the centroid and RMS radius fixed. No shape, waypoint, rotation
axis or preferred mark is supplied. The [short arc](#what-if-only-the-size-of-the-cloud-is-fixed)
comes from the endpoints in **label space**. Write
$$
X=(2u,-u+d,-u-d),\qquad d^2=19-3u^2,\quad d>0.
$$
The two coefficient vectors are orthogonal. Set $R=\sqrt{19/3}$,
$h=\arcsin(1/R)$, $u=R\sin\theta$ and $d=\sqrt3 R\cos\theta$.
The least-action clock runs $\theta=(2t-1)h$. The first mark is fastest
throughout: $|d'(u)|=3|u|/d\le3/4$, so the other two speeds are at most
$7|\dot u|/4$ against $2|\dot u|$. Its speed $4Rh\cos\theta$ is below
4 at both ends ($h<\tan h$) but above 4 halfway ($h>\sin h$).

**Cap every speed at 4.** The first mark needs the entire second to
cover four units. It must move straight at speed 4, so $u=2t-1$.
Read the *same* `CloudMotion::with_linear_radius` arc at progress
$(1+\arcsin(u/R)/h)/2$. This is the only clock on that arc that works;
any lower cap rules out **every** path. In fact, even off the line the
last two marks must have midpoint $-u$ on the line and half-separation
$d$. Turning their separation vector only adds squared speed, so keeping
its direction fixed minimizes mean action under these constraints.

The mean squared speed is $2\dot u^2/(1-u^2/R^2)$. Integrating this and
the first mark’s squared speed gives:

| Clock at fixed size | Mean action | Largest individual action | Peak speed |
| --- | ---: | ---: | ---: |
| Even angle | $8R^2h^2$ | $8R^2h^2(1+\sin(2h)/(2h))$ | $4Rh$ |
| Even first mark | $8R\,\operatorname{atanh}(1/R)$ | $16$ | $4$ |

If a verified limit rises to 5, use even angle again: the first mark’s
peak now fits. An unavailable limit is not evidence that it rose. Between
4 and $4Rh$, pacing the first mark is feasible, not claimed optimal.

The endpoints must correspond. Exchange only the last two target labels:
the same set now requires the second mark to travel ten units. The
centred endpoints are opposite; the arc also refuses to guess a plane.
A common change of origin and orientation changes neither costs nor
feasibility. Independently free endpoint poses give a different
[fitting problem](#which-way-should-one-inserted-frame-turn).
Neither a fit nor a clock identifies the marks.

If A’s destination is known and the only two possible assignments swap B
and C, a current equality of their **requested signed displacements**
distinguishes $(-2,-2)$ from $(-10,6)$. Equality of A with B or C does not.
A remembered pair can suggest that query but cannot answer it. Without the
current answer, withhold even though one assignment is feasible. A fresh
negative identifies the ten-unit trip and refuses it under cap 4. A fresh
positive permits the chord unless fixed size is required. At quarter time
B is at $9/2$ on the chord and $(1+\sqrt{73})/2$ on the retimed arc, while
A is at $-1$ on both. The reply binds endpoints; it says nothing about
equal instantaneous velocities on the arc.

The [replay](../../tests/travel/cloud_clock.rs) measures successive
placements, not the derivatives used for the bounds. It also varies the
initial half-separation of the last two marks and changes the common
frame. The [straight-leg clock](#can-one-clock-keep-every-dot-under-a-speed-limit)
checks the displacement floor, not speeds along a curve. The only extra
step here is inverting one monotone coordinate; this does not retime
arbitrary curves or choose a [turn for a prescribed moving shape](bend-motions.md#does-the-motion-need-a-middle-frame).

```sh
cargo test --locked --offline --features experimental --test bend_travel cloud_clock::one_member_sets_the_clock -- --exact --nocapture
```

### Can yesterday’s motion save a reading today?

Yes, if it selects a cheaper **current** reading. Three labelled marks run on
separate parallel tracks. Before each unit trip, an exact equality query can
tell whether two requested displacements match, but not their value. Each
policy gets at most one such query before reading values. It costs 1; each
individual value costs 4. On a hit read two values; on a miss read all three.
Remember only the last verified unique equal pair and its tick. Start direct,
and go direct again when no unique pair was verified. A negative reply rules
out that pair, not any other; a missing, stale or differently bound reply
does not. If there is no time for direct reads, leave the move unresolved.

With four AB-only ticks, four BC-only, then four AB-only, the last-pair rule
pays 119 before overhead, against 124 for the best fixed query (AB) and 144
for all-direct. If each probe entry or change costs $s$ and keeping, checking
and restoring the selector adds $H$ beyond common costs, it wins against
fixed AB only when $2s+H<5$. Stable AB instead favors fixed AB (108 against
111), and an AB tick followed by eleven all-distinct ticks favors direct
(144 against 145). Allow two queries and the fixed AB-then-BC rule pays 112 on
the changed trace. Ordinary code using the same causal rule gets the same
bill; no motion gets shorter.

After steps $(1,1,2)$ and $(2,1,1)$, either order leaves offsets $(3,2,3)$.
Keeping the most recent pair changes the next query, not what can be assumed
about its reply. Nor does an equal centroid certify each owed endpoint: at
time $3/4$, the starts $(13,11)/16$ and $(14,10)/16$ have the same centroid.
With both marks owing position 1 at time 1 and speed capped at $5/4$, the
first can finish exactly under the cap; the second needs one mark to run
at $3/2$. One fresh signed relative position separates these two cases.
Without it, keep the cap and both obligations, but withhold a branch-specific
move. The claims concern these observed intervals and straight legs; a sample
fit does not certify a path between readings.

```sh
cargo test --locked --offline --features experimental --test bend_travel acquisition::
```

### Can the group shrink and rebound without aiming for a shape?

**Yes.** Release six equal masses from rest. Join neighbors in a cycle
by unit springs of zero rest length, with no fixed support. Each site
uses just two displacements:
$$
\ddot x_j=(x_{j-1}-x_j)+(x_{j+1}-x_j).
$$
The wiring, inertia, units of time and initial arrangement are inputs.
No one measures a radius to decide when to turn around.

Start with a regular hexagon of radius one in the plane and add height
$(-1)^j$ at site $j$. The planar neighbors sum to the planar position;
the two neighboring heights sum to minus twice the height. Thus the
planar coordinates acquire a factor $\cos t$, the heights $\cos 2t$.
A flat start would stay flat. Without coupling the initial rest lasts
forever. Using the same right side as **velocity** instead gives the
decaying factors $e^{-t},e^{-4t}$, with no rebound.

Let $I$ be mean squared distance to the centroid. Put $u=\cos 2t$:
$$
I=\cos^2 t+\cos^2 2t=(u+1/4)^2+7/16.
$$
The first minimum is at $t_*=\frac12\arccos(-1/4)$, before any
collision: the projected hexagon has distinct vertices until $\pi/2$.
The minimum is strict, so the opposite trends on either side persist
under sufficiently small changes of the start by continuous dependence
of this linear system. Yet the squared gap between sites 0 and 2 is
$3\cos^2 t$. From $t_*$ to $\pi/3$ it drops from $9/8$ to $3/4$ while
$I$ rises to $1/2$. A chosen minimum gap of one now **fails**. These
two sites meet at $\pi/2$. Check their range, not just the rebound.

**What has to survive a restart?** For $n$ equal masses write $K$ for
mean squared velocity relative to the centroid and $E$ for mean squared
edge length. Pair forces cancel, so the centroid drifts uniformly.
For positions or velocities the centered mean square equals the sum
of squared pair differences over unordered pairs divided by $n^2$.
Differentiating $I$ twice gives
$$
I''=2(K-E):
$$
each edge contributes minus its squared length when its endpoint forces
are dotted with the centered positions and added. Likewise the power
of the two forces cancels the derivative of half that squared length,
so $(K+E)/2$ stays constant.

At $t_*$ the edge mean is $\cos^2 t_*+4\cos^2 2t_*=5/8$ and $K+E=5$.
Keep velocities and $I''=15/2$; erase them and $I''=-5/4$. Every
position and $I'=0$ agree. The first case expands and the second
contracts. Neither result requires an endpoint or implies that a
particular motion minimizes cost.

On a frozen snapshot with known size and reliable oriented forwarding,
send each velocity in common axes and one outgoing squared length once
around the ring. After $n-1$ hops each recipient can subtract the
squared mean velocity from the mean squared speed and compare with $E$.
One missing velocity matters if total momentum is not known. Starting
from the stopped state, give just the unseen site velocity $4(-y,x,0)$
in the original centered axes. It leaves $I'=0$, but its squared speed
is six and $K=5/6$, making $I''=5/12$. This is an alternative restart,
not a kick needed to start the original motion.

The [local replay](../../tests/travel/rebound.rs) checks the formulas
with decreasing time steps, a perturbed vertex, moving origins and
rotated axes. The finite steps check the examples, not all starting
arrangements.

```sh
cargo test --locked --offline --features experimental --test bend_travel rebound
```

### How fast can a band open without shrinking below a floor?

**A limit of 0.652 allows the centered, aligned Circle → Sphere band
to shrink and open in one unit of time, but not if the enclosing
radius must stay at least its starting value.** This is a bound on each
label, not on RMS speed. Keep the [Lab sweep's endpoint radii](#can-matching-the-tilt-hide-dots-beyond-the-band),
$a=1/\pi$ and $R=1/\sqrt\pi$, fixed longitude and signed area rank
$q\in[-1,1]$. Change neither pose nor center. The supplied *What Morph
can carry through a change* (§5) proposes the unrestricted chord of
the band edge; a radius floor uses the same obstacle argument as the
[label exchange above](#what-if-only-the-size-of-the-cloud-is-fixed).

Write the positive outer edge as $(x,z)$ in the nonnegative
quadrant, launching at $(a,0)$ and ending at $(0,R)$. The
enclosing radius is $L=\operatorname{hypot}(x,z)$ and a rank has
parallel radius $r_q=\operatorname{hypot}(x,z\sqrt{1-q^2})$ and
height $qz$. At positive opening the area element on the sphere is
$L\,d\phi\,d(qz)$, so the shares still give uniform area, totaling
$4\pi Lz$. At fixed longitude the displacement norm between any two
frames is at most the edge displacement: the difference of the two
norms defining $r_q$ is at most the norm of the difference of their
arguments, and adding the squared height difference restores the
missing factor $q^2$ of the squared $z$ difference. The two rim ranks
$q=\pm1$ attain equality. Even if they are excluded, taking
$|q|\uparrow1$ in every two-frame inequality gives the same edge speed
limit. A finite sample does not establish that limit.

Let the caller require $0\le b\le a$ for the radius floor. A floor above
$a$ fails at launch. The edge chord has clearance
$b_* = aR/\operatorname{hypot}(a,R)$. For $b\le b_*$, including grazing,
the chord attains the endpoint lower bound on length. Above $b_*$,
set $\alpha=\arccos(b/a)$ and $\beta=\pi/2-\arccos(b/R)$, so
$\alpha<\beta$. Take the tangent from $(a,0)$ to angle $\alpha$,
the radius-$b$ arc to $\beta$, then the tangent to $(0,R)$. Its length is

$$D_b=\sqrt{a^2-b^2}+b(\beta-\alpha)+\sqrt{R^2-b^2}.$$

Any admissible path crosses those rays in order at least once.
From the start to the first $\alpha$ crossing, the perpendicular
distance to its ray is $\sqrt{a^2-b^2}$, attained at radius $b$.
The same argument from the $\beta$ ray to the finish costs
$\sqrt{R^2-b^2}$. Between crossings $|d(x,z)|\ge b\,|d\theta|$;
backtracking cannot reduce the angular variation below $\beta-\alpha$.
This proves the lower bound without assuming a monotone opening.
At $b=a$ the first tangent has length zero: the arc starts at launch
and the final tangent moves out. The optimum has nondecreasing radius
then, but for every $b<a$ it first shrinks: equality in the chord
bound fixes the segment, and equality above grazing forces passage
through the tangent contacts. Its minimum radius is $\max(b,b_*)$.

For unit duration the least possible peak is the path length. A
speed budget below it cannot cover the length; constant distance per
unit time attains equality, with matching one-sided velocity at both
tangencies. Reverse the distance clock to return with the same bound.
The fixed centered sweep is instead a quarter ellipse. Even its best
clock for peak speed must pay the ellipse length, strictly longer than
the path outside the radius-$a$ disk. The unchanged sweep reaches peak
$R\pi/2$ and has mean action about 0.170.

Protection is not mean optimization. Along the free edge chord put
$v=(a(1-t),Rt\sqrt{1-q^2})$, so $r_q=|v|$. The terms discarded by moving
only the norm of $v$ rather than the whole vector integrate to
$(aR\sqrt{1-q^2})\pi/2$: the angle turns by $\pi/2$ and
$v\times\dot v$ is constant. Including height, then averaging over
uniform $q$, gives chord mean action $a^2+R^2-\pi^2 aR/8$.
This corrects the supplied investigation's estimate of 0.35909 for
that path; it is still higher than the original sweep.

The replay integrates squared displacements over 1,024 time intervals
and 1,024 fixed midpoint latitudes in a hemisphere:

| Shape and clock | Smallest radius | Peak speed | Mean action |
|---|---:|---:|---:|
| Edge chord at constant speed | 0.277231 | 0.647789 | 0.198074 |
| Floor $(a+b_*)/2$ at constant edge speed | 0.297770 | 0.649703 | 0.183439 |
| Floor $a$ at constant edge speed | 0.318310 | 0.656632 | 0.173306 |
| Original ellipse, unchanged clock | 0.318310 | 0.886227 | 0.169677 |

Retiming the same ellipse can lower its peak to about 0.706631.
The table's sampled actions and ellipse length are numerical estimates.

The [native caller](../../tests/travel/band_floor.rs) prepares at most
two tangent lengths and two angles, stores a fixed-size record and
evaluates each frame with one segment interpolation or one sine/cosine
pair, then one square root and one hypotenuse per rank. It needs neither
a path table nor per-label state. It sets aside a narrow floating-point
tie region instead of claiming an exact threshold comparison; its
polygon brackets and sample refinements are independent numerical
checks, not directed-rounding certificates.

```sh
cargo test --locked --offline --features experimental --test bend_travel band_floor -- --nocapture
```

**Can four safe frames hide a violation?** Move $\pm e_x$ to $\pm e_y$
in one second. Require distance at least $3/2$ and point speed at most
$3/2$. At $t=0,1/4,3/4,1$ the chord and the unit circle both clear the
distance limit. Neither motion meets both limits:

- On the chord the squared gap is $2+8(t-1/2)^2$. The four frames
  give at least $5/2$, but halfway the gap is $\sqrt2$. Each point
  moves at speed $\sqrt2$.
- The constant-speed quarter circle keeps the gap at two, but each
  point moves at $\pi/2$. No retiming can fit that length under the cap.

If the shape is free, both limits are feasible. Add $t(1-t)(1,1)/4$
to the positive point $(1-t,t)$ and keep the other opposite. With
$u=(1-2t)^2$, squared speed is $2+u/8$ and squared gap is
$2((9-u)/8)^2+2u$. On $[0,1]$ the first peaks at $17/8$ and the
second increases from $81/32$.

For a prescribed shape, check its own paths. In a one-second `Fill`
from sphere to ball, take two equatorial rays $60°$ apart. The outer
mark stays at radius $R$ and the inner one runs at speed $R$ from $R$
to zero. Their squared gap is $R^2(3/4+(t-1/2)^2)$. Even here the same
four frames clear $0.9R$ and the midpoint fails. For other paths, if
bounds on a time interval straddle a limit, subdivide or report that
interval as unresolved. [Replay the positions](../../tests/bend_travel.rs)
with `cargo test --locked --offline --features experimental --test bend_travel between_frames`.

**How many straight spans keep that size?** For positive linear radius,
sample at $s=i/N$, hence $t=r_0s/((1-s)r_1+sr_0)$, not at equal times.
With $N$ spans the smallest possible **worst relative radius loss** is
$1-\cos(\gamma/(2N))$. For tolerance $0<\epsilon<1$ take at least one
span and round $\gamma/(4\arcsin\sqrt{\epsilon/2})$ up.

Indeed, at local time $v$ between poses of radii $a,b$, divide their
centred chord by the intended radius $(1-v)a+vb$. It mixes the unit
directions with second weight $vb/((1-v)a+vb)$. For angle $\delta$
its norm is least at equal weights, giving $\cos(\delta/2)$. The
largest angle is at least $\gamma/N$, with equality for equal angles.
Equal times tie for constant size, no turn or a single span.

To split a span, take $v=a/(a+b)$ and restore the chord there to radius
$2ab/(a+b)$ about its centroid. This gives the exact arc bisector without
trigonometry (opposite directions still need a plane). For a quarter
turn, eight spans meet a 0.5% tolerance; seven cannot.

### When does a quarter turn have a closed form?

**All six direct ring-to-surface turns in [Lab](../../viz/docs/lab.md#what-does-bend-keep)
have elementary timing laws.** For the two turns to a filled ball, a
closed alternative costs at most $16/15$ of the optimal **added turn
energy**. This is not a bound on any one dot or a rendering speed claim.

Keep the bend clock, centroid and end frames fixed. For independent
uniform shares let $J=E[r^2/2+z^2]$ with ring radius $r$ and centred
height $z$. In the aligned frame the mean cross term vanishes as above.
The normal has to travel at least $\pi/2$; spinning about it adds cost
without helping. By Cauchy–Schwarz the least cost is $(\pi/2)^2/\int_0^1
dt/J$. Tip about the fixed transverse axis by

$$\alpha(t)=\frac\pi2\frac{P(t)}{P(1)},\qquad P(t)=\int_0^t\frac{dw}{J(w)}.$$

Write $\theta=\pi t/2,\ s=\sin^2\theta$. From a circle to a surface
$J=A(1-s)+Bs$ interpolates its end moments. Thus
$\alpha=\operatorname{atan2}(\sqrt B\sin\theta,\sqrt A\cos\theta)$.
From a cylinder use the following substitutions for $d\theta/J$;
the common factor $2/\pi$ cancels in the ratio.

- **Bowl or sphere.** Put $u=\tan(\theta/2)$, so $s=4u^2/(1+u^2)^2$.
  Interpolate radius $R$ linearly in $s$ from $1/\pi$ to
  $\sqrt{2/(m\pi)}$, with $m=1,2$ rounded ends respectively. Height is
  uniform on $[-H,H]$, $H=1/(\pi R)$. Each collar subtracts the squared
  distance from its tangent circle over height $Rs$, so
  $J=R^2/2+H^2/3-m(Rs)^3/(12H)$. Integrate $2\,du/[(1+u^2)J]$.
- **Disk.** With inner and outer radii $a=\cos\theta/\pi$ and
  $b=\sqrt{a^2+4s/\pi}$, set $u=\sqrt{(b-a)/(b+a)}$. Then
  $\tan\theta=u/[\sqrt\pi(1-u^2)]$. The area density along a generator
  at fraction $x$ is $1+u^2(2x-1)$, of variance $(3-u^4)/36$.
  Multiply by squared height $4(1-u^2)^2(1+s)$ and add $(a^2+b^2)/4$:
  $$
  \frac{d\theta}{J}=\frac{(1+u^2)\,du}{\sqrt\pi\left[
  (1+u^4)/(2\pi^2)+(1-u^2)^2((1-u^2)^2+2u^2/\pi)(3-u^4)/9\right]}.
  $$

Both integrands are rational and regular on $[0,1]$. Partial fractions
give powers, logs and arctangents with fixed coefficients. This removes
any need for iterative fitting, not necessarily work: the disk denominator
alone has degree twelve. Lab uses fixed quadrature for these turns.

**The rational form can cut the sample count without finding its poles.**
Use 16 Gauss–Legendre nodes on each side of the current parameter
instead of 65 Simpson samples on each side of the current time.
For the disk, with $z=\sqrt\pi\sin\theta$, invert the substitution
as $u=2z/(\cos\theta+\sqrt{\cos^2\theta+4z^2})$. Near the cap use
$1-u=u\cos\theta/[z(1+u)]$, forming the cosine from the complementary
angle. The bowl and sphere use
$1-u=2w/(1+w)$, where $w=\tan((\pi/2-\theta)/2)$. These forms avoid
subtracting nearly equal endpoints. With left and right reciprocal
integrals $p,q$, the correction is $(\pi/2)[tq-(1-t)p]/(p+q)$;
it switches sign when time and the two integrals reverse together.

All moments stay positive: the disk has nonzero mean squared radius,
and a rounded cylinder retains height variance $H^2/3$. Differentiating
the exact integral gives constant $J\alpha'$, including the one-sided
limits. On a ball, sample in time with the actual radial factor below;
the outer-layer rational integral alone cannot give constant $J\alpha'$.
The [numerical replay](../../viz/src/scene/tube.rs) compares to a finer
time integral, including points within $2^{-52}$ of each end:
`cargo test --locked --offline -p morph-viz --lib rational_turn`.
A short native timing trial favored the lower sample count including
the variable-limit setup. This establishes a cheaper candidate at the
tested accuracy, not a floating-point error bound or a viewer speedup.
Lab still uses its existing rule.

**Check the antiderivative separately.** For a rounded cylinder, use
$x=\tan\theta$ up to $\theta=\pi/4$ and the reciprocal chart above it,
so neither chart needs a large argument. Put $v=x^2$, $T=1+v$,
$a=1/\pi$ and $R=a+\sqrt{2a/m}\,v$. The density $dt/J$ in the first
chart is $N(v)/P(v)$ times $dx$, where
$$
N(v)=\frac{24a}{\pi}R^2T^6,\qquad
P(v)=6aR^4T^5+4a^3T^9-mR^6v^3.
$$
In the other chart reverse the coefficients of both polynomials after
padding $N$ to degree eight and $P$ to degree nine. The disk uses its
degree-six denominator in $v=u^2$ above, with the $2/\pi$ factor to
integrate in time.

For a simple root $v_0=p^2$ of $P$, the residue at $p$ is
$r=N(v_0)/(2pP'(v_0))$; the residue at $-p$ is $-r$. On a segment
$[l,h]$ their combined integral is
$r\log(1+2p(h-l)/((h+p)(l-p)))$, with the log continued from zero
segment width. Add the conjugate term for a nonreal root $v_0$.
Form short widths before subtracting endpoints, and use `log1p` for
the real log magnitude and `atan2` for the argument. Unlike subtracting
two antiderivative values, this preserves the width near an endpoint.

In a binary64 trial, companion roots refined by Newton steps passed
the disk's same angle and small-tail tolerances. They missed the
small-tail tolerance on both rounded cylinders, even with the stable
log differences. The disk primitive was cheaper than time-domain
Simpson but slower than the transformed 16-node rule even with poles
and residues precomputed. Counting coefficient setup and, on the
rounded routes, the two half integrals does not improve that case.
Keep the simpler transformed quadrature comparison rather than replace
the viewer's rule with these primitives. This is not a rejection of
other coefficient precision or elementary evaluations; no rational
primitive above includes the ball's changing radial factor.

**Ball.** Time the turn as if every point stayed on the outer layer.
From a circle this is the sphere law. From a cylinder, average the
[outer layer](../../viz/src/scene/tube.rs) over bands: $E[v(1-v)]=1/6$,
$E[(2v-1)^2]=1/3$. With $x=\tan\theta$ this gives just a quartic:

$$\frac{d\theta}{J_0}=
\frac{(1+\pi x^2)\,dx}{(1/(2\pi^2)+x^2/(3\pi))(1+\pi x^2)+(1+x^2)^2/3}.$$

The actual moment is $J=FJ_0$ where $F$ averages the squared radial
scale $[w+(1-w)(1-t)^3]^{2/3}$ over volume shares $w$. Thus
$3/5\le F\le1$. Lab targets the full moment; the outer layer is a
shortcut, not another exact optimum.

**What if only the bounds are known?** For any positive fixed-axis
price $J_0$ with finite reciprocal integral, suppose the true price is
$FJ_0$, $0<m\le F\le M$. Commit before seeing $F$ and charge only
$\int J\dot\alpha^2\,dt$ for a prescribed nonzero turn. Follow the
clock $du=(dt/J_0)/\int_0^1 dt/J_0$. Its ratio to the informed minimum is

$$E[F]E[1/F]\le\frac{(m+M)^2}{4mM},$$

with averages in $u$. Indeed $(M-F)(F-m)\ge0$ gives
$E[F]+mM E[1/F]\le m+M$. This gives $16/15$ for either ball.

No other schedule guarantees as much over **all** such prices. Charge
$m$ then $M$ on the two halves of $u$, or swap them. For a fraction
$f(u)$ of the turn completed, the average of the two cost ratios is
the bound times $\int_0^1(f')^2du\ge1$, with equality only at $f(u)=u$.
So the midpoint is half the **reciprocal cost**, not necessarily half
the time. The two extreme prices need not be realizable by a ball.
[Replay](../../viz/src/scene/tube.rs) with
`cargo test --locked --offline -p morph-viz --lib rational_turn`.

### How much does the whole turn save?

**Circle to disk saves 16.2% of the whole motion, 31.2% of the tip.**
On [Lab’s fixed quarter-turn sweep](../../viz/docs/lab.md#what-does-bend-keep) (`compose=1`),
compare **Low energy** with **Constant angular speed** (Even) in either direction. Neither is the
default straight path. Charge the mean squared 3D speed
integrated over one unit of time, not peak speed or rendering time.
Keep both end frames, the bend clock and the path of the centroid fixed.

Take any collection of rings with uniform longitude on each. Move the
centroid at constant velocity $d$. At $\theta=\pi t/2$, let a ring of
initial radius $a$ have radius $r$ and centered height $h\sin\theta$, with
$r^2=a^2\cos^2\theta+b^2\sin^2\theta$ and mean $h=0$. Use the same
mass weights throughout. Before tipping, the cost is

$$B=|d|^2+\frac{\pi^2}{8}\,\mathbb E[(a-b)^2+h^2].$$

Indeed $r$ is the length of $(a\cos\theta,b\sin\theta)$. That ellipse
costs $\pi^2(a^2+b^2)/8$. Its angular part costs $ab(\pi/2)^2$:
angular momentum is constant $ab\pi/2$ and the angle travels $\pi/2$.
Subtract to get the radial part, also valid when either radius vanishes.

Longitude averaging cancels the cross term with the common tip.
Set $J_0=\mathbb E[a^2]/2$, $J_1=\mathbb E[b^2/2+h^2]$, both positive.
At each instant the tip costs $(J_0\cos^2\theta+J_1\sin^2\theta)\dot\alpha^2$.
Substitute Even and the [optimal turn](#when-does-a-quarter-turn-have-a-closed-form):

$$E_{\rm even}=B+\frac{\pi^2}{8}(J_0+J_1),\qquad
E_{\rm low}=B+\frac{\pi^2}{4}\sqrt{J_0J_1}.$$

For disk, bowl and sphere take $c=0,1/\sqrt2,1$ respectively and
$R=1/\sqrt\pi$. The [opening band](../../viz/src/scene/belt.rs) gives
$a=1/\pi$, $|d|=|Rc-a|$, $h=Rc(2v-1)$ and $b=2R\sqrt{v(1-c^2v)}$
for uniform area share $v$. Integrating gives mean $b$ of
$4R/3,\pi R\sqrt2/4,\pi R/4$ respectively. A filling ball also scales
the layers during the bend; its endpoints no longer supply this cost.

Replay [the placed tracks](../../viz/src/scene/axis.rs) with
`cargo test --locked --offline -p morph-viz --lib whole_turn`.

### Can the circle open faster without rushing the last parallel?

**Keep the frames. Give each angle at least the time its polar edge
needs, and split the remaining freedom by population RMS speed.**
Simply equalizing RMS speed gives the limiting pole **infinite** integrated
squared speed. That failure belongs to the new clock, not to Lab.

*What Morph can carry through a change* (§5, supplied investigation,
20 December 2026) suggests trying the RMS clock before changing the band.
Here we add a limit $V$ for **every** rank. Take Lab’s Circle to Sphere
[One sweep](../../viz/src/scene/belt.rs), subtract its moving center and
undo its tilt. Keep longitude and area share fixed; average over independent
uniform shares. Time lasts one unit. With $a=1/\pi$, $R=1/\sqrt\pi$,
geometric progress $p=2\theta/\pi$ and $q=2v-1$, set

$$x=a\cos\theta,\quad z=R\sin\theta,\qquad
(r,h)=(\|(x,z\sqrt{1-q^2})\|,zq).$$

Taking the norm cannot increase speed. Thus the two ranks $q=\pm1$
moving on quarter ellipses attain the speed envelope per radian
$P=\sqrt{a^2\sin^2\theta+R^2\cos^2\theta}$. The minimum possible peak
is their arc length $S=\int_0^{\pi/2} P\,d\theta$, not their chord.
At $V=S$ use constant polar speed; below it refuse. Lab’s original
linear progress peaks at $\pi R/2$ at launch.

Write $L=\|(x,z)\|$, $k=z/L$. In a meridian the latitude is
$\arcsin(kq)$, so size and latitude contribute orthogonally. With
primes denoting angle derivatives, population RMS speed per radian is

$$M^2=L'^2+L^2k'^2\int_0^1\frac{q^2\,dq}{1-k^2q^2},\qquad
k'=Ra^2\cos\theta/L^3.$$

For $V>S$ choose elapsed time density
$$w=dt/d\theta=\max(P/V,cM),\qquad \int_0^{\pi/2} w\,d\theta=1.$$
The integral starts below one and increases strictly once the second
term wins on a set of positive length. It grows without bound. At each
angle this choice minimizes $M^2/w+w/c^2$ above the floor. Integrating
proves least mean action $\int M^2/w$ among monotone clocks: waiting
or other time spent at zero progress speed cannot help, since then the
moving density integrates to less than one. Equivalently, multiply the
pointwise inequality by the forward angular speed and integrate in
time, including stops. This is the continuous version of the
[straight-leg rule](#can-one-clock-keep-every-dot-under-a-speed-limit).

Without a ceiling take $w=M/\int M$, costing $(\int M)^2$. At remaining
angle $u=\pi/2-\theta$ we have $1-k$ of order $u^2$. The integral in
$M^2$ equals $(\operatorname{atanh}k-k)/k^3$ and grows logarithmically.
Hence $M$ is of order $u\sqrt{\log(1/u)}$ while $P$ tends to $a$.
The polar cost $\int P^2/w$ diverges like
$\int_0 du/(u\sqrt{\log(1/u)})$. A midpoint deal omits both poles.

**Does a lookup table keep that promise?** On equal progress cells of
width $\Delta p$ use linear interpolation between elapsed times. The
needed duration is at least $\Delta p\,(\pi/2)P_{\rm left}/V$ because
$P$ decreases. Even **exact** polar arc times miss that floor between
knots at equality. The [sweep clock](../../viz/src/scene/sweep_clock.rs)
bounds the left speed $\sqrt{1+(\pi-1)\cos^2\theta}/2$ from above
using the alternating cosine series through degree twelve with outward
rounding. It pairs this bound with a midpoint RMS estimate, both scaled
by cell width, in [`leg_durations`](../../src/experimental/bend/pace.rs).
It checks the stored time differences against the bounds. On refusal, a
downward-rounded right sum can prove the cap is below the polar arc; near
the arc the table can withhold without proving impossibility. The bound
covers the real interpolant, not pixel motion or rounded placements.

The native replay finds $S\approx0.706631$. With the example limit
$V=0.8$, quadrature gives these mean actions:

| Timing on the same frames | Mean action | Fits the limit? |
| --- | ---: | --- |
| Original | 0.169679 | No, peak about 0.886 |
| Constant polar speed | 0.155229 | Yes |
| Constant population RMS speed | 0.144381 | No, unbounded peak |
| Least action under the limit | 0.151905 | Yes |

At 1,024 cells the table costs about 0.151910, also found by stepping
actual aligned Lab points. Maximum sampled progress error against finer
quadrature with scalar bisection is below 0.00009, not a uniform error
bound. Building $N$
cells takes $N$ rate pairs, one index sort and linear scratch. Keep
$N$ doubles (8 KiB at 1,024 cells). Each frame needs one binary search
and interpolation, not one per point. A saved $p$ gives elapsed time
by direct indexing; subtract from one for reverse playback. If meeting
the cap is all that matters, constant polar speed already does it; the
table pays preparation and storage to reduce mean action. Lab's
[opt-in control](../../viz/docs/lab.md#what-does-bend-keep) caches one
table per selected limit and keeps uniform Progress by default.

`cargo test --locked --offline -p morph-viz --lib matched_skin::clock -- --nocapture`

### Can matching the tilt hide dots beyond the band?

**Yes. Count dots beyond the belt’s latitude cutoff in the centered, unturned frame.**
At squared band width $3/5$, the two laws below have the same covariance
and turn cost. The belt has no dots beyond its cutoff; the other law
puts a fraction $1-(3/5)^{1/4}$ there. The [native replay](../../viz/src/scene/axis/tests/matched_skin.rs)
counts **0 vs 30 of 256** midpoint latitudes from placed points before
projection. Center and tilt alone cannot make that distinction.

Keep Lab’s unwarped Circle → Sphere sweep, the same longitude and
hemisphere for each label, and the same clock and pose. Subtract the
moving center and undo the common tilt. At $\theta=\pi t/2$ the enclosing
sphere has radius $L=\sqrt{a^2\cos^2\theta+R^2\sin^2\theta}$, where
$a=1/\pi$ and $R=1/\sqrt\pi$. The [belt](../../viz/src/scene/belt.rs)
uses a uniform interval of area shares. Its normalized absolute
latitude height $H$ is $kU$, where $k=R\sin\theta/L$ and $U=|2v-1|$
for uniform second share $v$.

The [two-axis skin law](../research/recursive/dimension-dial.md#one-plane-two-missing-coordinates)
in whole dimension $D>2$ gives a fraction $(1-r^2)^{(D-2)/2}$
outside projected radius $r$. Substitute $r=\sqrt{1-h^2}$:
the omitted length has $\Pr(H\le h)=h^\varepsilon$ with
$\varepsilon=D-2$. Continue this scalar marginal to $\varepsilon>0$
and put the omitted length along the same signed height axis:
$H=U^{1/\varepsilon}$. This is a three-coordinate placement of a prescribed
distribution, not a claim about a solid's volume or a fractional physical space.

The belt has $\mathbb E H^2=k^2/3$; the power law has
$\mathbb E H^2=\varepsilon/(\varepsilon+2)$. Thus the matched clock is
$\varepsilon=2k^2/(3-k^2)$, using the collapsed limit at launch.
Uniform independent longitude and balanced signs give centered covariance
$L^2\operatorname{diag}((1-p)/2,p,(1-p)/2)$ in the held frame, with
$p=k^2/3$ and height in the middle coordinate. In any common rotated
frame the matrices still agree. The transverse inertia is
$J=L^2(1+p)/2=(a^2/2)\cos^2\theta+(2R^2/3)\sin^2\theta$.
Each label holds its longitude; the mixed angular term averages to zero
over those longitudes. So the same rigid turn costs the same, including
Lab’s [least-cost timing](#when-does-a-quarter-turn-have-a-closed-form).
A finite or warped deal need not integrate these moments exactly.

The normalized fourth moments are $k^4/5$ and
$\varepsilon/(\varepsilon+4)=k^2/(6-k^2)$; at $k^2=3/5$ they are
$9/125$ and $1/9$. For every interior $k$, the power law gives
$\Pr(H>k)=1-k^\varepsilon>0$ while the belt gives zero. Both use the
same enclosing sphere, not the same area density or support. The
construction in the supplied *How Morph lifts a circle into a sphere*
(§§2–6) compares these laws using fixed percentiles. Drawing new
percentiles at each frame can preserve the marginal without preserving
any path or action.

**At launch.** Each fixed $U<1$ leaves the original circle continuously;
$U=1$ jumps to a pole for any positive progress. At $t=0.001$ the
native midpoint deal misses the whole positive tail beyond the belt.
Reversing progress with the same labels retraces the points, including
the two ordinary chart endpoints for interior labels.

**Shape action, not speed of the implementation.** With centroid and turn
removed, squared speed is $\dot L^2+L^2\dot H^2/(1-H^2)$.
For the belt, longitude and hemisphere cancel out of the integral,
and the angular coefficient of $\dot k^2$ is
$(\operatorname{atanh}k-k)/k^3$. For the power law, substitute
$U=H^\varepsilon$ and expand $1/(1-H^2)$ in powers of $H^2$.
The angular term before multiplying by $L^2$ is
$\dot\varepsilon^2/(4\varepsilon)\sum_{m=1}^{\infty}(m+\varepsilon/2)^{-3}$.
With $\varepsilon=t$ this diverges like a constant times $1/t$ at launch,
although every finite collection of fixed interior quantiles has finite
action. The matched $\varepsilon$ is proportional to $t^2$ near zero:
its angular action density stays bounded there.

The replay refines finite steps and labels and compares them with
midpoint time quadrature of these population speeds. The belt tends to
the ellipse result above (about **0.170** shape action); the power-law
quadrature estimates **0.258**. These are unit-clock squared speeds
integrated over time, excluding translation and the rigid turn.
The series tail is bounded separately; time quadrature is a numerical
estimate, not an interval proof. The higher action buys a different
observable, not a faster implementation.

```sh
cargo test --locked --offline -p morph-viz --lib matched_skin -- --nocapture
```

### What can two readers recover after going idle?

**Keep one bit per independent comparison, plus evidence that the same
assignments continue.** Suppose each reader pins one of two immutable
versions. The next request asks whether two readers can share a copy;
all other reuse conditions hold. While idle neither reports a version.
If A differs from B and B differs from C, then A and C can share, even
if nobody recorded *which* version. Let C silently switch while idle.
The same names and empty replies now lead to the opposite answer.
Without a guarantee covering the gap, compare again or withhold.

[The comparison proof](../proofs/acquisition.md#which-comparisons-need-to-survive)
sizes the payload by the **requested** pairs. Differences on A–B and B–C
determine A–C. If A–C is the only promised query, keep one bit; B is then
an isolate in the query graph, even though it helped supply the evidence.
Returning A–B as well needs another bit. A report that A differs from C
would contradict two reported differences on A–B and B–C. A reader D outside
the observed component can flip its version unnoticed; decline A–D.
The all-pairs replay carries four names, a generation, four root
indices and one byte holding at most three answer bits. Restoring scans
the slots once; a lookup compares two roots and, if equal, two bits.

Contract the $c$ observed components. At one read per permitted comparison,
a named pair needs a shortest path between its components. Without
such a path the component flip still works. All pairs need $c-1$
bridges forming a tree, impossible if the permitted graph is disconnected.
These bounds hold even adaptively: the edges actually bought must
connect the requested endpoints. In the example a saved record answers
A–C without a new read. Starting cold just for A–C, read it directly
once rather than buy both links and maintain the record. If only A–B
and B–C are offered, a one-read budget cannot settle it.

**On the opening band**, compare hemispheres rather than versions.
Given the [unsigned heights](#can-matching-the-tilt-hide-dots-beyond-the-band)
$h,k$ and longitude separation $\phi$, the parallel radii are
$a=\sqrt{L^2-h^2}$ and $b=\sqrt{L^2-k^2}$. The squared range is

$$
(a-b)^2+4ab\sin^2(\phi/2)+
\begin{cases}(h-k)^2 & \text{same side},\\
(h+k)^2 & \text{opposite sides}.\end{cases}
$$

No common pose or choice of north enters. With exact predictors and
absolute error at most $e$ on the **squared** range, the two reply
intervals overlap exactly when $4hk\le 2e$. At equality their shared
midpoint cannot decide. At zero height even exact ranges cannot
distinguish the alternatives; a finer chart of the circle cannot help.

For example, choose one longitude and two absolute ranks $|2v-1|=1/2$.
At progress $1/16$ the possible squared gaps are zero and
$\sin^2(\pi/32)/\pi$. They straddle a chosen minimum of $0.001$
but admit the same midpoint report at $e=0.002$. A comparison kept
from the closing sweep decides immediately **if the labels and sides
persist**. Otherwise wait: at progress $1/4$ the intervals separate.
This is not a measurement of screen pixels.

The [native replay](../../viz/src/scene/axis/tests/matched_skin/collapse.rs)
enumerates assignments independently to check restored comparisons and
the fixed-tree versus late-menu counts, then checks the range predictions
against placements in both directions.

```sh
cargo test --locked --offline -p morph-viz --lib matched_skin::collapse
```

### How much does changing the band buy beyond changing the clock?

**Retiming alone buys about 93% of the available saving, but the best
mean is not a speed guarantee.** For Circle → Sphere in unit time,
subtract the centroid and hold the axes fixed. Keep longitude and area
rank, with uniform independent shares. Price the integral of population
mean squared speed. The [native replay](../../viz/src/scene/axis/tests/matched_skin/least_band.rs)
compares four different freedoms:

| Allowed motion | Action (approximately) |
| --- | ---: |
| Free individual chords | 0.13754 |
| Any uniform spherical band | 0.14255 |
| Lab’s bands in order, best timing | 0.14438 |
| Lab’s original One sweep timing | 0.16968 |

The chord costs $C=a^2+R^2-\pi aR/2$ since the mean final parallel
radius is $\pi R/4$. The [original sweep](#how-much-does-the-whole-turn-save)
costs $\pi^2 C/8$. Its best timing costs the square of its integrated
RMS speed, by constant speed in the space of labelled clouds. The
fraction above divides the saving from timing by the saving from freeing
both controls, **not** by the saving from moving individuals independently.

**Free radius and opening.** Follow the supplied *What Morph can carry
through a change* §5. Allow absolutely continuous radius $L>0$ and
opening $0\le k\le1$ from $(a,0)$ to $(R,1)$ with finite mean action.
At signed rank $q=2v-1$ use height $Lkq$ and parallel radius
$L\sqrt{1-k^2q^2}$. Equal height increments give equal areas.
The [belt metric](#can-matching-the-tilt-hide-dots-beyond-the-band)
gives the squared line element

$$dL^2+L^2 g(k)\,dk^2,\qquad
g(k)=\int_0^1\frac{q^2\,dq}{1-k^2q^2}
=\frac{\operatorname{atanh}k-k}{k^3},\quad g(0)=1/3.$$

Use angle $\psi(k)=\int_0^k\sqrt g\,ds$ and $B=\psi(1)$.
Since $g(k)\le1/[3(1-k^2)]$, $B\le\pi/(2\sqrt3)<\pi$.
This is a plane sector. The straight segment
$Z(t)=(1-t)a+tR e^{iB}$ misses zero and its angle increases
($L^2\,d\arg Z/dt=aR\sin B$). Thus $L=|Z|$ and
$k=\psi^{-1}(\arg Z)$ attain the squared chord lower bound
$a^2+R^2-2aR\cos B$. This chord is in the auxiliary plane, not in
the picture. At half time the area $4\pi L^2k$ is about **1.58**
instead of **2.30**. For paths touching closure the angular integral
is understood by truncating the metric and taking the increasing limit;
finite action bounds the angular length since $L$ stays away from zero.

**If the quarter turn is required**, allow an absolutely continuous
unwrapped tilt $\alpha$ about the same fixed transverse axis. Longitude
averaging cancels the mixed term and adds $L^2j\,d\alpha^2$, where
$j=1/2+k^2/6$. This cancellation need not hold for a particular finite
deal. For $0<p<1/\sqrt2$ the differential

$$\sqrt{g(1-p^2/j)}\,dk+p\,d\alpha$$

has unit dual norm for the angular metric. Its integral depends only
on endpoints, so bounds angular length even with backtracking. Equality
holds going forward with $d\alpha/dk=p\sqrt{g/[j(j-p^2)]}$. Choose $p$
so the integral of this slope is $\pi/2$: it increases strictly from
zero to infinity (the limiting integrand grows as $1/k$ at zero).
Now use angular distance $\int_0^k\sqrt{gj/(j-p^2)}\,ds$ in place of
$\psi$. Its final value is less than $\pi$ even by opening first and
turning last, which costs at most $\pi/(2\sqrt3)+(\pi/2)\sqrt{2/3}$
in angular length. For any competitor scale its accumulated angular
length down to this minimum final angle, keeping its radius history.
That cannot increase action and puts it in the same sector, proving the
chord bound again.

Here $p\approx0.640$, the angle is about $1.36$ and the radius initially
**decreases** ($R\cos B_p<a$, with $B_p$ the new angle). Adding the same
linear centroid motion, $(R-a)^2$, gives about **0.4051** against
**0.4860** for the original sweep with Auto tilt. Neither a radius floor
nor a screen-space objective was imposed.

**What the mean misses.** For either optimum, at $\delta=1-k$ small,
angular length remaining and time remaining are both of order
$\delta\sqrt{\log(1/\delta)}$. The polar parallel radius is of order
$\sqrt\delta$ with derivative in $\delta$ of order $1/\sqrt\delta$
(the radius derivative contributes only $O(\sqrt{\delta\log(1/\delta)})$).
Its action therefore dominates a positive multiple of
$\int_0 d\delta/(\delta\sqrt{\log(1/\delta)})$, which diverges.
A meridian along the tilt axis keeps this component through the turn.
The mean permits these zero-mass exceptions. This is **not** a failure
of the shipped sine sweep.

For $N\ge2$ midpoint latitudes replace the integral in $g$ by their
average $g_N$ and recompute the aligned chord with angle $B_N$.
The same sector bound follows since the midpoint average of $q^2$
is at most $1/3$. At arrival the radial and transverse speeds in the
sector are $R-a\cos B_N$ and $a\sin B_N$. The outer rank
$q_*=1-1/N$ therefore arrives with squared speed

$$(R-a\cos B_N)^2+
(a\sin B_N)^2\frac{q_*^2}{(1-q_*^2)g_N(1)}.$$

Partial fractions of $1/(1-q^2)$ give
$g_N(1)=\sum_{i=0}^{N-1}1/(2i+1)-1$. The sector bound also dominates
the angular integrands, so $B_N\to B$ while outer arrival speed grows
as $\sqrt{N/\log N}$. An example **arrival** limit of one admits
64 dots (about 0.85) but not 256 (about 1.41). Passing at arrival
does not certify the whole trip.

```sh
cargo test --locked --offline -p morph-viz --lib least_band -- --nocapture
```

The replay brackets the turn parameter by bisection on midpoint
quadrature, clustering cells at closure. It checks action and recovered
interior controls under refinement from 1,024 to 4,096 cells (change
below $10^{-6}$), and steps actual placements on a separate time and
latitude grid. The four integrated comparisons agree within $0.0002$
on the finer grid. These are numerical checks, not interval certificates.

### How fast must a quarter turn get?

**A limit of three quarters of Even’s peak rules out both Even and Low, but not the turn below.** Compare [Lab’s quarter-turn sweep](../../viz/docs/lab.md#what-does-bend-keep) (`compose=1`) between a circle and a disk, bowl or sphere, not the default straight path. Price the root-mean-square (RMS) speed due to rotation alone, not the fastest dot or total motion. Keep the shape clock, centroid path and both end frames.

This cap does not certify the [speed of the whole cloud](#can-the-whole-cloud-stay-under-a-speed-limit). The underlying tracks can either help or oppose the added turn; the same rotation-only speed does not imply the same total speed.

**Any shape, one prescribed axis.** Let $r(t)>0$ be the RMS distance to that axis through the centroid. Turning through angle $D>0$ under speed limit $V$ requires $|\dot\alpha|\le V/r$. Hence the least peak is $D/H(1)$, attained at $\alpha(t)=D H(t)/H(1)$ with $H(t)=\int_0^t ds/r(s)$. This is a bound even if the untipped shape is already spinning: the price excludes that motion. Least *turn energy* instead weights time by $1/r^2$.

For straight label tracks, project the centred endpoint arrays $P,Q$ perpendicular to the axis. Use the RMS norm. Put $d=\|Q-P\|$, $r(t)=\|(1-t)P+tQ\|$. Only three numbers are needed: $r(0),r(1),d$. Indeed

$$r(t)^2=(1-t)r(0)^2+t r(1)^2-t(1-t)d^2,\qquad
H(t)=\frac{2}{d}\operatorname{atanh}\frac{td}{r(0)+r(t)}.$$

Differentiate using the first identity. At $d=0$ use $t/r(0)$; $d=r(0)+r(1)$ crosses zero and has no finite normalizer. With unit endpoint radii a stationary array needs peak $D$, but orthogonal arrays need only $D/(\sqrt2\operatorname{asinh}1)$. Neither the endpoint radii nor the time of the half turn distinguishes them.

**When is halfway natural?** Write $H_1,H_2$ for the two half-time integrals of $1/r$. Requiring angle $D/2$ at half time raises the least peak to $D/(2\min(H_1,H_2))$ by applying the same bound separately. It costs nothing exactly when $H_1=H_2$, as on straight tracks with equal endpoint radii. Double the radius linearly instead: the two integrals are proportional to $\log(3/2)$ and $\log(4/3)$, so halfway is late.

**Curved tracks.** An arbitrary radius history need not have an elementary integral. For the circle bends use uniform independent shares and measure $t$ from the circle end, even in reverse. Here the result is a closed bound, not an exact optimizer.

Put $\theta=\pi t/2$. The [band](../../viz/src/scene/belt.rs) adds $(\cos\theta/\pi)^2$ to the squared radii of the $\sin\theta$-scaled cap. Thus the transverse moment $J=r^2$, the mean of half the squared ring radius plus squared height above the centroid, is

$$J=J_0 v^2,\quad J_0=1/(2\pi^2),\quad v^2=\cos^2\theta+q^2\sin^2\theta.$$

Here $q^2=J(1)/J_0$ is $2\pi,5\pi/3,4\pi/3$ for disk, bowl, sphere respectively. The filling ball changes the law. Define $\alpha_k$ by the direction $(\cos\theta,k\sin\theta)$. Use

$$\delta=\tfrac14(\theta+2\alpha_{\sqrt q}+\alpha_q).$$

Call `QuarterTurn::new(a, b)?.peak_correction(t)` with the two endpoint moments in travel order. Apply it like `correction`; `costs()` still quotes Even and Low, not this schedule. No angle recovery is needed: bisect Even and Low, then bisect that result with the turn for the square roots of the two moments. Each bisection just normalizes a sum of unit directions in the evenly turning frame.

**Certificate.** In units of Even’s peak $(\pi/2)\sqrt{J(1)}$, a tip $\alpha$ costs speed $(v/q)|d\alpha/d\theta|$. Differentiating gives $v/q$ for Even and $1/v$ for Low: both peak at one, at opposite ends. Their first bisector has speed

$$x=(v/q+1/v)/2,\qquad b=1/\sqrt q\le x\le a=(1+1/q)/2.$$

The minimum occurs at $v=\sqrt q$. The speed for $\alpha_{\sqrt q}$ is $ab/x$. So $\delta$ has speed $(x+ab/x)/2$, between $L=\sqrt{ab}$ and $U=(a+b)/2$, attaining both. No turn can peak below $L$: its normal would move more slowly at every instant yet must cover at least the same quarter circle. Spin about the normal only adds cost. On all three surfaces $U<3/4$ and $U/L<1.0014$.

The bisectors use directions **at the same instant**, never an intermediate flat shape. Forcing $45°$ at half time would violate the three-quarter limit on every one of these bends. From halfway to the cap the lever arm is already at least $\sqrt{(1+q^{-2})/2}>3/4$ of its final value, and the remaining turn still requires at least Even’s average angular speed.

**What does the cap on speed cost?** In squared peak units the mean squared speed for $\alpha_k$ is $(k/q^2+1/k)/2$: average $1/(\cos^2\theta+k^2\sin^2\theta)$ to get $1/k$ by integrating $\alpha_k'$, then differentiate in $k$ to get the squared denominator. Even and Low have constant speed product $1/q$, and the two directions bisected last have product $ab$. Expanding the squares gives $(U^2+L^2)/2$ for $\delta$. It spends more than Low but keeps over three quarters of Low’s saving over Even.

[Replay](../../viz/src/scene/direct.rs): `cargo test --locked --offline -p morph-viz --lib peak_speed` checks the straight tracks and measures lever arms from placed dots and speeds from successive chords in both directions.

**When is one more bisection worth it?** For a 16:1 change in RMS
radius with this same moment law, a limit of 38% of Even's peak rejects
`peak_correction` but admits the next bisector. Its peak is exactly
$(L+U)/2$ instead of $U$: about 37.75% instead of 39.06%. Keep the
cheaper rule if it passes. The extra work per frame is two ordinary
`correction` calls and two normalized sums, independent of the dot count.

Set $r=\sqrt q$, $h=\sqrt{a/b}$ and $k=h+\sqrt{h^2-1}$. Bisect
$\alpha_{rk}$ and $\alpha_{r/k}$, then bisect that result with $\delta$.
All sums can use the corrections relative to Even. To see why, put
$C=\cos^2\theta+q\sin^2\theta$. The speed of $\delta$ is
$y=(aC/v+bv/C)/2$. Differentiating the two new angles and averaging
gives their bisector speed
$$
\frac{bhvC}{C^2+q(k-1/k)^2\sin^2\theta\cos^2\theta}
=\frac{L(a+b)vC}{aC^2+bv^2}=\frac{LU}{y},
$$
since $q(k-1/k)^2=b(q-1)^2/(a+b)$ and
$v^2-C^2=(q-1)^2\sin^2\theta\cos^2\theta$.
Thus the new speed $(y+LU/y)/2$ runs from $\sqrt{LU}$ to $(L+U)/2$
as $y$ covers $[L,U]$. The same argument as above raises the lower
bound on any peak to $\sqrt{LU}$. [Compare point displacements](../../tests/bend_motions.rs)
with `cargo test --locked --offline --features experimental --test bend_motions quarter_turn_one_more`.

### Should the cap and tilt share their trigonometry?

**Keep the angle-free correction as it is.** For a circle sweeping to a
disk, bowl or sphere, write $a=\sqrt{J(0)}$, $b=\sqrt{J(1)}$,
$s=\sin(\pi t/2)$ and $c=\cos(\pi t/2)$. The low-energy correction is
the normalized pair $((a-b)sc,\ ac^2+bs^2)$, with identity at both ends
and at equal moments. Swapping $a,b$ and replacing $t$ by $1-t$ negates
the sine component and preserves the cosine.

The [band](../../viz/src/scene/belt.rs) computes its sine and cosine from
the circle end. Feeding that pair to the correction would save one
trigonometric evaluation per frame, not per dot. But near the cap
`QuarterTurn::correction` evaluates the small angle from the *cap* end
instead, exchanging sine and cosine. Forming the larger angle first loses
relative precision in the small cosine: at $t=1-2^{-52}$ the naive shared
pair gives about 45% relative error in the correction sine, for both
$(J(0),J(1))=(1,2)$ and the near-equal pair $(1,1+2^{-22})$. The
absolute error there is tiny; the tested intermediate poses agreed after
binary32 projection. Exact endpoints alone would not expose the loss.

The setup still needs the two square roots. A short native comparison
and the same Wasm kernel run inside WebKit saved at most a few
nanoseconds per frame in this trial, below the viewer's frame-timing
resolution. Those kernel timings do not measure an end-to-end speedup.
Sharing a *complement-stable* pair instead would require passing it
between band placement and view alignment, which the viewer can redraw
separately. There is no decision here that warrants that change.
Cylinder and filled-ball Low energy use a different moment path;
No tilt and Constant angular speed keep their existing meanings.

Replay the correction boundaries with
`cargo test --locked --offline --features experimental --test bend_motions quarter_turn`
and the placed turns with
`cargo test --locked --offline -p morph-viz --lib each_direct_turn`.

### Can one sine replace the ball integral?

**On circle → ball and cylinder → ball, one sine saves over 10% of
the tilt energy of Constant angular speed and costs less than 1% above
the minimum.** Keep the same independent uniform shares, centroid, end
orientations, axis and shape clock. Read the transverse moments
$A=J(0), B=J(1)$ and take

$$d=\frac{B-A}{B+A},\qquad \alpha(t)=\frac{\pi t+d\sin(\pi t)}2.$$

For one interior frame, [Lab’s Low energy](../../viz/src/scene/axis.rs#L134)
integrates on both sides of $t$: two sets of 65 moment evaluations,
each with a sine and cosine. With $d$ fixed per route, the shortcut
needs one sine and no moment samples. Both still need the sine and
cosine of the correction angle. This saves work once per frame, not
per dot. Use it only if the energy allowance permits; it cannot replace
an explicit request for Low energy.

The speed in quarter turns is $v=1+d\cos(\pi t)$. It is the only speed
affine in $s=\sin^2(\pi t/2)$ that integrates to one and matches the
optimal endpoint speed ratio $v(0)/v(1)=B/A$. It stays positive; swapping
the ends negates $d$ and retraces the turn. No middle pose is prescribed.

**Certificate.** Put $a=1/(2\pi^2)$, $b=1/(3\pi)$, $h=1-t$.
Integrating the radial factor above gives
$F=\frac35(1+h^3(1+h)/(1+h+h^2))$. The two prices are

$$J=F\left[a(1-s)+
\begin{cases}
2bs & \text{circle},\\
bs+1/[3(1+(\pi-1)s)] & \text{cylinder}.
\end{cases}\right]$$

Thus $A=a$ or $a+1/3$ and $B=2/(5\pi)$. For $W=\int Jv^2$ the
[integer replay](../../viz/src/scene/tube.rs) proves
$10W<9\int J$ and $100W\int(1/J)<101$ in each case. It bounds each
integrand on 10,000 equal intervals, rounding outwards in units of
$10^{-12}$. For $x=\pi t/2$, expand $\sin x/x$ as
$1-x^2/(2\cdot3)(1-x^2/(4\cdot5)(\ldots))$; after nine factors the
remaining parenthesis lies in $[0,1]$ by alternating terms. Only the
proof subdivides. Neither turn is optimal: $Jv$ already has nonzero
derivative at departure since $F'(0)=-1$ and $s'(0)=0$.

**Why check the interior?** Two rings can have the same endpoint and
midpoint moments but opposite decisions. Take
$J=(A+B)(1-d\cos(k\pi t))/2$. For $k=1$ the shortcut costs
$1-d^2/2$ times the constant-speed energy; for $k=3$ it costs
$1+d^2/2$, by cosine orthogonality. A ring of radius $\sqrt{2J}$
realizes either price.
Replay the bounds and both directions on actual frames with
`cargo test --locked --offline -p morph-viz --lib ball_sine`.

### When should the whole shell reach the middle frame?

**Reach half `Fill` after half time.** Start at the sphere, pass through
the frame with half the original hollow radius, finish at the ball.
Keep the [same radial layers](bend-motions.md#what-moves-a-dot-from-sphere-to-ball)
and give the journey one unit of time. The same change in hollow radius
moves most marks farther near the start. Spend more time there to
minimize mean squared speed.

For fill amount $t$, put $b=1-t$. Differentiate the radius
$R[v+(1-v)b^3]^{1/3}$ at each fixed depth $v$. Averaging the squared
derivative gives the price of advancing the whole frame:
$$
g(t)=R^2\int_0^1\frac{b^4(1-v)^2}{[v+(1-v)b^3]^{4/3}}\,dv
=\frac{3R^2 b^3(b^3+3b^2+6b+5)}{5(1+b+b^2)^3}.
$$
Substitute $x=v+(1-v)b^3$ and integrate $(1-x)^2 x^{-4/3}$; take
endpoint limits. Each speed decreases with $t$ except at the innermost
and outermost labels. Measure progress by $z(t)=\int_0^t\sqrt{g(w)}\,dw$.
Then mean energy is just integrated squared speed in $z$.

On **every** leg, run uniformly in $z$. The minimum for passing frame
$B$ at time $0<u<1$ between frames $A,C$ follows by completing the square:
$$
\frac{(z_B-z_A)^2}{u}+\frac{(z_C-z_B)^2}{1-u}
=(z_C-z_A)^2+\frac{[z_B-(1-u)z_A-u z_C]^2}{u(1-u)}.
$$
The second term is the price of the appointment. Subdivide at the
scheduled place and it vanishes. The same rule restarts from that place
with the remaining time. This optimizes timing only. It does not protect
each mark: near closure $g\sim3R^2 b^3$, so the innermost label’s energy
contains a divergent integral of $b^{-3/2}$ in $b$. It has zero mass in
the mean. Replay `fill_clock` in [the travel tests](../../tests/bend_travel.rs).

**Keep a displayed tilt instead.** For a turn with prescribed moment
$J(t)>0$, use $z(t)=\int_0^t 1/J(w)\,dw$ as time and angle as position:
$\int J\dot\alpha^2dt=\int(d\alpha/dz)^2dz$. Keep angle $a$ at any
interior time $s$ between endpoints $0,\Theta$. Interpolate the three
angles linearly in $z$ on each side. With $u=z(s)/z(1)$ the extra cost
over the free turn is $(a-u\Theta)^2/[z(1)u(1-u)]$ by the same square.
This keeps the pose, not necessarily angular velocity. For circle to
disk with $J(0)$ normalized to one, $k=\sqrt{2\pi}$ and $\theta=\pi t/2$,
$z(t)=2\operatorname{atan2}(k\sin\theta,\cos\theta)/(\pi k)$.
Replay `keeping_a_displayed_tilt` in the same tests.

### Which way should one inserted frame turn?

**Keep two sums, not the last angle.** Suppose the two neighboring
frames are committed. Pick the shape, labels, pivot and oriented axis
of the inserted frame. Only its common rotation is free. Charge squared
3D jumps divided by elapsed time on each leg, not the motion of a smooth
bend between samples or the time a renderer takes.

Pair each middle mark $p$ with each of its neighbors $q$, all relative to
the **same** pivot. For unit axis $n$ and weights $w$ equal to the mark’s
mass divided by the corresponding positive duration, keep
$$
H=\sum w\big((n\times p)\cdot(n\times q),\ n\cdot(p\times q)\big).
$$
No flat intermediate shape is needed. In any oriented orthonormal pair
normal to $n$, these are the dot product and signed area used by
[`arc::Alignment`](../../src/experimental/arc.rs). Axial motion is
independent of the turn. Expanding the squares leaves $C-2H\cdot u$
for $u=(\cos\alpha,\sin\alpha)$. If $H=0$ every turn ties. Otherwise
use $u_*=H/|H|$; another choice costs exactly $|H|\,|u-u_*|^2$ more.
Reversing the trip with its durations just exchanges the two sums.
If timing is chosen later, keep the two legs separately before division.
Normalizing early loses information: $(1,0)$ and $(3,0)$ point the same
way until a further $(-2,0)$ makes them recommend opposite turns.

**Why sampling Low energy can work.** On a single ring of the
[direct circle → disk bend](../../viz/docs/lab.md#what-does-bend-keep), put
$x=\sqrt{4\pi v}>0$ for area share $v$, $\theta=\pi t/2$. In units of
the starting radius the ring radius is the length of
$P=(\cos\theta,x\sin\theta)$. Its direction is the smooth optimum for
that ring: $r^2\dot\alpha=\det(P,\dot P)=x\pi/2$ sweeps area uniformly,
as required by minimizing $\int r^2\dot\alpha^2$ with fixed endpoints.
Even at **equal discrete steps**, $r_i r_{i+1}\sin\Delta\alpha_i
=\det(P_i,P_{i+1})=x\sin\Delta\theta$ is constant. With uniform longitude
the variable jump cost is proportional to $\sum r_i r_{i+1}(1-\cos
\Delta\alpha_i)$. Thus all marginal costs agree, sufficient by convexity
for monotone increments totaling a quarter turn.

**Why the whole disk differs.** Hold Bend at $1/2$ in the inserted frame.
Average over independent uniform longitude and $v$. The smooth rule uses
$k=\sqrt{E x^2}=\sqrt{2\pi}$ in place of $x$; Even uses 1. But each
sampled leg weights by a **product of radii**, not a squared radius.
With $m(x)=\sqrt{1+x^2}$, the optimal tip from the start points along
$$
\left(\frac{E m}{d_{\rm left}},\frac{E[xm]}{d_{\rm right}}\right).
$$
Indeed the three radii are $1,m/\sqrt2,x$ and squared longitude cosine
averages to $1/2$. Integrating with $L=2\sqrt\pi$, $h=m(L)$ and
$dv=2x\,dx/L^2$ gives
$$
E m=\frac{2(h^3-1)}{3L^2},\qquad
E[xm]=\frac{Lh(1+2L^2)-\operatorname{asinh}L}{4L^2}.
$$
For equal times this tips **farther** than Low:
$E[(x-k)m]>0$. To see it, subtract $m(k)/(2k)$ from $m(x)/(x+k)$
before averaging against $x^2-k^2$, which has zero mean. The difference
has the sign of $x-k$: the ratio falls until $1/k$, then rises, and
its value at zero is below its value at $k$ since $k^2>3$.
Low beats Even here. Give the first jump only a quarter of the time
and **Even beats Low**: the optimum slope is at most $L/3<4/3$,
below the bisector slope $(h_k+\sqrt2 k)/(h_k+\sqrt2)$ with
$h_k=m(k)$. Both comparisons keep the three shapes fixed.
Replay `cargo test --locked --offline -p morph-viz --lib sampled_turn`.
Score the actual 3D jumps for four cardinal turns: the cost differences
between opposite turns recover the two signed sums, up to a common factor.
Swapping the durations with the endpoints preserves the minimizing pose
and all four costs. Equal-time jumps to opposite transverse targets
can cancel exactly; shortening one leg then breaks the tie. This fit
chooses one pose between fixed neighbors, not a path between samples.

### Can every frame be right on its own and still waste motion?

**Yes.** Give each jump one second. Track the antipodal pair $\pm p$
through $p=(1,0),(1,1),(0,1),(-1,y)$ for $y>-1$. Neither interior
frame can improve by turning alone: each change by $\phi$ costs
$2(1-\cos\phi)$ times $2$ or $1+y$, respectively. Reflect **both**
interior pairs across the horizontal axis (a rotation of each pair).
Only the last jump changes cost, by $4y$: at $y=-1/2$ the saving is
**two**. At zero the reflection ties. For $y>0$ no combination of
turns improves the original.

**Test any subdivision.** Fix both end poses, not a winding number.
Allow one rotation per interior frame about the same axis. For every
forward jump compute the [alignment sums](#which-way-should-one-inserted-frame-turn)
$(a_i,b_i)$ from the proposed poses, weighting by mass over duration.
All $b_i$ must agree: changing one angle has derivative twice the
incoming minus outgoing signed area. Call the common value $b$.

Start at $a=a_1$. For each subsequent dot sum $c$, check $a+c$:

- Positive: replace $a$ by $(ac-b^2)/(a+c)$.
- Negative: the motion can improve.
- Zero: pass if this is the last jump. Otherwise continue with $a=0$
  only if $a=c=b=0$; in every other case the motion can improve.

Passing all checks certifies the minimum. In the example $b=1$ and
the first two dot sums $1,1$ combine to **zero**, leaving just $y$.

**Why it works.** Write each extra rotation as a unit complex number
$1+x_i$, with $x_0=x_n=0$. Expanding the cost and telescoping the
linear terms gives the exact change
$$
\sum_i\left[a_i|x_i-x_{i-1}|^2+
2b\,\operatorname{Im}(\bar x_{i-1}x_i)\right].
$$
For the first two remaining variables $x,z$, the terms to combine are
$$
(a+c)|x|^2-2\operatorname{Re}((c+i b)\bar x z)+c|z|^2.
$$
For $a+c>0$ complete the square about $x=(c+i b)z/(a+c)$.
The remaining coefficient is $c-(c^2+b^2)/(a+c)$. At zero pivot,
either $z$ is the fixed end or the coupling must vanish: otherwise
take $z=1$ and $x$ a large positive multiple of $c+i b$ to make the
form negative. A negative pivot fails already with $z=0$.

This proves sufficiency even for unrestricted complex variables.
To see necessity on the circles, first take $b=0$. A negative direction
can be chosen real (the form splits into real and imaginary parts).
For such a direction $h$, the actual rotations $e^{i\epsilon h_j}$
have that negative quadratic cost to leading order in $\epsilon^2$.

**A last zero need not mean another optimal pose.** For $b=0$ and
dot sums $1,1,-1/2$, write $u_j=1+x_j$. The excess reduces to
$|2u_1-1-u_2|^2/2$. A midpoint of distinct unit vectors is strictly
inside the circle, so only $u_1=u_2=1$ attains zero. With just
$1,-1$ the last pivot is again zero but every interior turn ties.

For $b\ne0$ orient the axis so $b>0$. Let $\theta_j\in(0,\pi)$ be
the argument of $a_j+i b$. After a prefix of total angle $T<\pi$
we have $a=b\cot T$ by cotangent addition. Thus $a+c$ has the sign
of $\sin(T+\theta_{\rm next})$. The checks fail exactly when the
total exceeds $\pi$. Then rescale
all angles by the same factor to sum to the signed shortest angle
modulo $2\pi$. Add each change in argument to the relative rotation
on that jump. The changes sum to a whole number of turns, preserving
the end pose but not necessarily its lift. Each jump costs less:
its alignment increases from $|a_j+i b|\cos\theta_j$ as the absolute
angle shrinks. At $\pi$ negating all angles ties.
[Replay the boundary](../../tests/motions/middle.rs) with
`cargo test --locked --offline --features experimental --test bend_motions middle::`.

### Can the whole cloud stay under a speed limit?

**Check the interval of possible turns, not the speed of the turn alone.**
Use the [centred labels, fixed plane and weights](bend-motions.md#does-the-motion-need-a-middle-frame)
with transverse moment $I=\|Kx\|^2$. Give each unturned label a straight
track at constant velocity, including the centroid motion. Let $C$ be the
mean squared speed and $B=\langle\dot x,Kx\rangle$ the constant mixed term.
Use unit time: multiply the physical speed limit by the duration to get
$V\ge0$. This limits the root mean square over labels **at each time**,
not each label separately.

With $I>0$, a rate $\omega$ is possible exactly when
$$
C+2B\omega+I\omega^2\le V^2,\qquad
\frac{-B-H}{I}\le\omega\le\frac{-B+H}{I},
\quad H^2=B^2+AI,\quad A=V^2-C.
$$
Reject if $H^2$ is negative at either end: for $A<0$ the minimum is
at an end since $I$ is convex; for $A\ge0$ it cannot be negative.
Integrate the lower and upper rates from zero to $t$ to get $L(t),U(t)$.
The requested turn $\Delta$ including winding must lie in $[L(1),U(1)]$.
This also suffices: use its fraction of that interval in $[L(t),U(t)]$
at every $t$. The derivative uses the same fraction of the allowed rates.
When the interval is a point use its only value.

**Can I still finish from this pose?** From angle $a$ at time $s$ to
$\Delta$ at time 1, the possible unwrapped angles at $t\in[s,1]$ are
$$
[a+L(t)-L(s),a+U(t)-U(s)]\cap
[\Delta-U(1)+U(t),\Delta-L(1)+L(t)].
$$
The bounds need only be integrable, time-dependent functions
$\ell\le u$ almost everywhere. Any absolutely continuous route
satisfying them has each leg's increment between the integrals of
$\ell$ and $u$, which gives both intervals. Conversely, for an
angle in the intersection, use $\ell+\lambda(u-\ell)$ with a
constant $\lambda\in[0,1]$ on each leg, chosen to give that leg's
required increment. If the integrals agree, use $\ell$; the rate
is then forced almost everywhere on that leg. The two integrals
join at the chosen angle. This checks a checkpoint, not continuity
of the rate across it or bounds that depend on the angle.

For example, if the rate is forced to 1 through the first half
and may lie in $[-1,3]$ thereafter, a half-radian finish requires
angle $1/2$ at the midpoint. The backward interval alone is
[$-1,1$], which would wrongly admit a pause to that time.

For two opposite labels expanding radially at radius $1+t$ about
a fixed centre, $V=\sqrt2$ allows $|\omega|\le1/(1+t)$. A half
radian is possible over the full interval, since $\log 2>1/2$.
Deferring rotation through the first quarter leaves only
$\log(8/5)<39/80<1/2$: for $z>1$,
$(z-1/z)/2-\log z$ increases from zero. A half-radian finish
needs at least $1/2-\log(8/5)$ radians by the quarter mark.

**Direct evaluation.** In the weighted space of transverse coordinates
write $Kx=p+tq$. If $q=0$, $I$ is constant and $B=0$: multiply the rates
by $t$. Otherwise $s=\|q\|$, $u=\langle p,q\rangle/s+st$ and
$r=\|p-u(0)q/s\|$ give $I=r^2+u^2$. For $r>0$ the primitives in $u$ of
$-B/I$ and $H/I$ respectively are
$$
M=-\frac B r\arctan(u/r),\qquad
F=\frac B r\operatorname{atan2}(Bu,rH)+
\begin{cases}
\sqrt A\,\operatorname{asinh}(u\sqrt{A/(B^2+Ar^2)}) & A>0,\\
0 & A=0,\\
-\sqrt{-A}\,\operatorname{atan2}(u\sqrt{-A},H) & A<0 .
\end{cases}
$$
Omit the first term of $F$ if $B=0$. For $H>0$ the two terms differentiate
to $B^2/(IH)$ and $A/H$; take endpoint limits for $H=0$. If $H$ vanishes
throughout, $F=0$. For $r=0$, the transverse tracks are proportional,
$B=0$ and $u$ cannot cross zero: use $M=0$ and
$F=\sqrt A\,\operatorname{sgn}(u)\log|u|$.
Subtract the starting values of $M\mp F$ and divide by $s$ for $L,U$.

For two labels at $\pm(1,0,t)$ relative to a centroid moving at
$(1/2,0,1/2)$, turn from $x$ toward $z$. Then $I=1+t^2$, $B=1$,
$C=3/2$. At $V=1$ the allowed interval is centred at $-\pi/4$ with
half-width $(\pi/2)(1-1/\sqrt2)$. Only $-\pi/6$ of the two choices
$\pm\pi/6$ works, though either constant turn by itself costs less than
the limit. Reflect the relative $z$ coordinate: $I$ and $C$ stay fixed,
$B$ changes sign, and the allowed interval becomes $[-U(1),-L(1)]$.
No smaller limit works even with a free turn: $H(1)=0$ already.
Replay the [placed tracks](../../tests/bend_travel.rs) with
`cargo test --locked --offline --features experimental --test bend_travel rms_limit`.

### Can one clock keep every dot under a speed limit?

**Add the largest move on each leg, not the moves of the busiest dot.**
Two dots each travel one unit along perpendicular axes. Together they can
finish in one second at speed one; taking turns they need speed two.

Keep the labelled tracks and their order. On each straight leg $i$ let
$r_i$ be the root-mean-square displacement under the caller's weights,
$m_i$ the largest displacement over **all** labels, and $d_i$ the time
spent. Omit stationary legs and take a ceiling $V>0$. Each moving dot
must travel its displacement in that time, so $d_i\ge m_i/V$. Uniform
travel attains this bound on speed and minimizes integrated squared
speed for fixed duration, by Cauchy–Schwarz on the velocity. The floors fit in one unit of time iff
$\sum_i m_i\le V$. If nothing moves, spend the time waiting.

If $\sum_i m_i=V$ the floors are the only durations. Otherwise, with
some $r_i>0$, minimize $\sum_i r_i^2/d_i$ using
$$
d_i=\max(m_i,c\,r_i)/V.
$$
The sum of $\max(m_i,c r_i)$ is continuous, eventually strictly
increasing and unbounded. Choose $c>0$ where that sum first reaches $V$.
For any competing times $e_i$, write $\lambda=(V/c)^2$. The exact
cost difference on leg $i$, after adding $\lambda(e_i-d_i)$, is
$$
\frac{r_i^2(e_i-d_i)^2}{e_i d_i^2}
 +\left(\lambda-\frac{r_i^2}{d_i^2}\right)(e_i-d_i).
$$
On a leg above its floor the second term vanishes; on a floor both
factors are nonnegative. The added terms sum to zero, proving the
minimum also for a moving leg with $r_i=0$.

To find $c$, sort **for the calculation only** by increasing $m_i/r_i$
(zeros of $r_i$ last), and take
$$
c=\min_P\frac{V-\sum_i m_i+\sum_{i\in P}m_i}{\sum_{i\in P}r_i}
$$
over prefixes of positive total RMS: each prefix's scaled durations
cost at least $c\sum_{i\in P}r_i$ and the other legs cost at least their
maxima. At the solution, the legs strictly above their floors form a
prefix that attains the bound. Including a tied leg does not change it.
Return the durations in playback order. If all moving dots have zero
weight, all feasible timings have zero priced energy: for maxima
$(1,3)$ at $V=8$, both $(1/4,3/4)$ and $(1/2,1/2)$ work.

**A point can cost nothing and still prevent the schedule.** Give one
dot all the weight and let it travel $1/2$ then $1$. A zero-weight dot
travels $1$ then $0$. The pairs $(r_i,m_i)$ are $(1/2,1),(1,1)$.
Without a ceiling the first leg takes $1/3$ of the time; with $V=8/3$
its floor is $3/8$, leaving $5/8$ for the second. The energy is $34/15$,
against $9/4$ without the cap. At $V=1.9$ omitting the zero-weight
dot gives the wrong verdict: the two floors actually sum to $20/19$.

For continuous tracks replace displacements by speeds per unit of path
parameter, durations by time densities and sums by integrals. The same
pointwise minimum works: normalize the density to integrate to one.
It needs the actual speeds, not just sampled chords. A unit semicircle
has chord length $2$ but needs speed at least $\pi$ to finish in unit
time, so a ceiling of $2$ permits the chord but not the arc. For straight moves,
pass the pairs $(r_i,m_i)$ in playback order to
[`leg_durations`](../../src/experimental/bend/pace.rs).
The replay checks unit scaling, stationary and zero-weight legs,
simultaneous versus alternating movers, and every feasible division of
twenty ticks on three legs:

```sh
cargo test --locked --offline --features experimental --test bend_travel a_speed_limit_
```

### Which members set the limit for one moving origin?

**At RMS speed 0.65, the untilted Circle → Bowl sweep fits with a free
final origin, but not if the origin must finish at the material centroid.**
Keep fixed labels, axes, elapsed times and pair distances in every frame.
Only subtract a common translation. The limit is the worst label’s RMS
over time, not a peak speed or an RMS across labels.

**What children must report.** Write each piecewise-linear velocity
history as one vector $u_i$: store each displacement divided by the
square root of its interval length on the unit clock. Euclidean squared
distance is then integrated squared relative speed. The same argument
uses the $L^2$ inner product for continuous velocity histories. For
probability weights $w_i$ fixed across time and $m=\sum_i w_i u_i$,
$$
\max_i\|u_i-c\|^2 \ \ge\
\sum_i w_i\|u_i-c\|^2
= V+\|m-c\|^2,\qquad
V=\tfrac12\sum_{i,j}w_iw_j\|u_i-u_j\|^2.
$$
Thus the weighted variance is a lower bound for every reference. At a
maximizer of $V$ on the finite weight simplex, moving weight toward
label $i$ has one-sided derivative $\|u_i-m\|^2-V\le0$. Hence $m$
attains that bound; positive weights can only be on labels that bind.
Integrate its velocity from any initial origin. Independently choosing
the least enclosing ball at each instant need not give that reference.

At fixed weights, a child passes its mass $p_g$, conditional center
$m_g$ and within-child variance $V_g$. The combined center is
$m=\sum_g p_gm_g$, and the variance is
$\sum_g p_g(V_g+\|m_g-m\|^2)$; skip zero-mass children. Two rigid
children have no internal cost even when drifting apart. Optimizing a
child first loses information: two copies of each signed unit axis
and the eight signed permutations of $(3/5,4/5)$ both have mass eight
under unit material weights, mean zero, covariance $I/2$, and local
enclosing radius one at zero. Add the same velocity $(2,0)$. Reflection
lets the new center lie on the first axis. On that axis $(s,0)$, the
outsider’s squared distance is $(2-s)^2$ and the original farthest
distance is $1+s^2+2hs$ for $0\le s\le2$, with $h=1$ or $4/5$.
Their intersection gives radii $3/2$ and $41/28$, on opposite sides
of $147/100$. The matching lower bound uses the outsider and the
reflected farthest original(s) whose convex hull contains the center.

**A bounded decision.** At one proposed center, each child nominates
the original with the greatest lower bound on squared distance. It
can identify that member as uniquely farthest only when this bound
exceeds every rival’s upper bound. At zero, $(1,0)$ and $(1,2^{-30})$
differ by $2^{-60}$ in squared distance. Their bounds overlap, but
both still fit a squared limit of 1.01. An uncertain candidate can
guide the search without certifying the identity. The replay moves
dyadic mass from an active near label toward that candidate. It accepts only
after checking the upper bound against the limit, refuses only when
the weights’ variance exceeds it, and otherwise reports the remaining
interval. Outward arithmetic bounds the stored finite input; a rounded
tie or an exhausted probe budget may leave the answer unresolved.
On restart the caller keeps the sparse `(label ID, weight)` pairs and
the roster binding, not a past verdict. In the changed child it rereads
those same identities under the new histories; returning to the old
data reuses the saved weights, but still scans for the upper bound.
Each round scans all original histories in this replay. Per child it
sends the center and gets an ID, lower score, whole-child upper bound
and one certainty flag back. Tracking the largest rival bound needs
no extra distance evaluations. The parent reads the active originals
to check the variance. That saves sending all
histories at once, not the child’s scan. The flat calculation is
simpler when the parent already has the histories.
In the nine-history replay, three saved labels take 24 bytes besides
the roster binding. The changed group takes three probes (nine
history comparisons); the return takes three, versus eighteen probes
and 54 history comparisons from a cold start in the same regrouping.

**Which rings bind?** Remove the rigid tip from the
[opening band](../../viz/src/scene/belt.rs). Set $x=1-v$ (rim $0$,
pole-bound ring $1$), $a=1/\pi$, $B=\sqrt{2/\pi}$, $\omega=\pi/2$,
and $b=B\sin(\omega t)$. Relative to the carrier sphere center,
label heights are $-xb$ and ring radii are
$\sqrt{a^2\cos^2(\omega t)+B^2(1-x^2)\sin^2(\omega t)}$.
The uniform skin centroid is $b/2$ below that center. At launch all
$x$ give the same circle; neither its occupied points nor their
distances reveal the future depths. The continuation and label’s
second share supply them.

For a downward origin displacement $D(t)$ from the carrier, the
vertical bill is $(D'-xb')^2$. Opposite longitudes cancel horizontal
cross terms, so a horizontal origin velocity only raises the maximum
over each full ring. Write $s=\sin(\omega t)$, $c=\cos(\omega t)$,
$y=B^2(1-x^2)$ and $q=a^2c^2+ys^2$. Squared radial speed is
$g(y)=\omega^2s^2c^2(y-a^2)^2/q$. For interior times,
$g'(y)=\omega^2c^2(1-a^4/q^2)\le\omega^2c^2$ and $g''\ge0$.
The term $g'(y)y''$ in the second $x$ derivative is therefore at
least $-2B^2\omega^2c^2$, canceled by the vertical term. The total
is convex in $x$: only the rim and pole-bound ring can set the maximum.

About the carrier the pole costs $P=\omega^2(a^2+B^2)/2$ and the rim
costs $O=\omega^2(B-a)^2/2$ by the [ellipse calculation](#how-much-does-the-whole-turn-save).
Moving down adds $\|D'\|^2$ to both and subtracts
$2\langle D',b'\rangle$ from the pole. With $D(0)=0$ and a free end,
discard the component of $D'$ orthogonal to $b'$; the two quadratics
cross between their minima at $D=(a/B)b$. Both rings bind there.
The material centroid instead has $D=b/2$ and the rim binds; about
the carrier only the pole binds. If the origin must finish at
$D(1)=B/2$, the rim requires at least $O+B^2/4$ by Cauchy–Schwarz.
$D=tB/2$ attains that bound and the pole is cheaper because
$P-O=\omega^2aB<B^2$. This separates two endpoint contracts at
the **same** choice of limit and clock.

The supplied *What sets the worst point’s cost in Morph?*, §2,
motivates the comparison. The independent
[Rust replay](../../viz/src/scene/axis/tests/shared_origin.rs) checks
the rational obstruction, a saved restart and changed group, and
17 actual rings at 64 and 256 time steps. The sampled upper
certificate applies to those straight chords, not to the native
between-frame curves. The convexity and endpoint argument above
give the continuous guarantee for this sweep, not for another label
law, rotation or clock.

```sh
cargo test --locked --offline -p morph-viz --lib shared_origin -- --nocapture
```

### Can the fill protect its innermost layer without fitting a clock?

**Less than 1% above the least mean energy for every feasible ceiling.**
Keep the same `Fill` frames. The largest radial speed per unit of $b$
is exactly $R$, attained at depth zero: the derivative divided by $R$
is $(1-v)b^2/[v+(1-v)b^3]^{2/3}\le1$. So $V<R$ is impossible.
Otherwise [`fill_amount(t, V)`](../../src/experimental/bend/pace.rs) returns
$1-b(t)$. With $m=R/V$, $s=\sqrt{1-m^2}$ and $k=1+s$, the hollow
radius fraction at elapsed time $t$ is
$$
b(t)=
\begin{cases}
\sqrt{1-2t/k},&t<s,\\
(1-t)/m,&t\ge s.
\end{cases}
$$
Pass $1-b$ to `Fill`. This is the area clock with a speed ceiling:
instead of the exact RMS $\sqrt g$, use $b$ in the time-density rule
above. Normalizing $q=|dt/db|=\max(m,kb)$ gives $k+m^2/k=2$.
The two speeds agree at the switch; the final leg runs exactly at $V$.

At $V=2R$ the replay saves about **19%** over uniform radius. Mean
energies in units of $R^2$ are about 0.1372 for uniform radius,
0.1112 here, 0.1055 for uniform area and 0.1333 for uniform volume.
Area and volume have no finite speed ceiling: the innermost label moves
at $R/q$, which diverges as $b\to0$ for $q=2b$ and $q=3b^2$. That label
also has infinite energy $R^2\int_0^1 db/q$. Under uniform volume shares
$g=O(b^3)$ at closure, so both clocks still have finite mean energy.

**Error bound.** Put $f=\sqrt g/R$ and $\lambda=2/(3k)$.
Add $\lambda^2 q$ to $f^2/q$ as above. Compared with the pointwise
minimum on $q\ge m$, our excess is at most
$$
\frac{(f-2b/3)^2}{kb}=\frac{D(b)}k,
\qquad D(b)=\left(\frac f{\sqrt b}-\frac23\sqrt b\right)^2.
$$
For $q=kb$ compare with the unconstrained minimum $2\lambda f$.
Where $q=m$ the excess vanishes if $f\le\lambda m$; otherwise
$(f-\lambda m)^2/m$ only decreases the bound.

**Exact enclosure.** On each of 1024 equal intervals enclose
$f/\sqrt b$ and $(2/3)\sqrt b$ by their endpoint values, rounded outward
to multiples of $10^{-5}$ using integer square roots. The first term is
increasing: $(f^2/b)'$ has the sign of
$b(1-b)(10+23b+15b^2+5b^3+b^4)$. The second term is increasing too.
Square the larger absolute cross-endpoint difference and multiply by the
interval width. The summed bounds are strictly below $3/2000$ on $[0,1]$
and $1/1000$ on $[1/2,1]$.

For $k\ge3/2$, the whole-interval bound divided by $k$ is below $1/1000$.
Otherwise $m/k>1/\sqrt3$, and on the lower half
$f^2\le f(1/2)^2=213/1715<4/27<(\lambda m)^2$. There $kb<m$ and the
clock already minimizes the penalized energy. Only the upper-half
bound contributes; dividing by $k\ge1$ still gives less than $1/1000$.
Both clocks use one unit of time, so the penalty cancels in the comparison.
Even the straight chords cost $R^2\int_0^1(1-v^{1/3})^2\,dv=R^2/10$.
The excess is thus less than 1% of the minimum. This is a bound on a
**uniform-volume mean**, not on the energy of an individual label.

Replay the integer enclosure and the floating-point speed controls with
`cargo test --locked --offline --features experimental --test bend_travel fill_clock`.

**Do not compare with a rounded elapsed join.** Put $d=2^{-53}$,
the spacing just below one. Compare the exact binary64 time left
$1-t$ at $t=1-nd$, $n=2,1,0$, with the rounded join time left $m(m/k)$.
For $V$ obtained by rounding $2^{28}R/a$ with $a=3,5,6$, the rounded
join in units of $d$ is within $2^{-43}$ of $a^2/16$. In round-to-nearest
arithmetic the two normal divisions change the scaled $m$ by less than $2^{-47}$;
rounding the product under the square root, the root and addition leaves
$k$ within $2^{-48}$ of 2. Inserting those bounds in $m(m/k)$ and rounding
its two operations gives the stated enclosure. The margin separates
the comparisons without testing what radius happens to look closed.

| $a$ | Two instants before closure | Last instant before closure |
|---:|:---|:---|
| 3 | Area | Area |
| 5 | Area | Speed cap |
| 6 | Speed cap | Speed cap |

All three close at $t=1$. For $a=3$, rounding the elapsed join
$1-m(m/k)$ rounds it to $1-d$. That comparison chooses the speed cap
one instant early: the hollow in units of $2^{-28}$ would be $8/3$,
instead of about $2.398$. The real expressions agree as comparisons
before rounding. Replay `fill_clock_distinguishes_the_branch_at_the_last_two_instants`
in the travel tests; its radius intervals separate the two branches.

[Herbie, §§4.1 and 4.8](https://herbie.uwplse.org/pldi15-paper.pdf)
uses sampled output error to search rewrites and choose where to switch;
that score does not protect this last instant. [Gappa, §§3.1–3.3](https://guillaume.melquiond.fr/doc/10-tc.pdf)
places rounding operators at the *executed* operations and uses
interval and representability bounds. Use that method to certify any
replacement's **comparison** on the allowed input intervals before
comparing output error or speed. Keep the existing comparison here:
these enclosures cover only the listed ceilings and times, not every
limit or all IEEE exceptional cases. Neither tool is needed to run
the check.

## Does sliding the shares along the shape help?

The circle warp $z\mapsto(z+w)/(1+wz)$ and [cut transport](../proofs/cut.md) $x\mapsto1-(1-x)^g$ below use $w=0$ and $g=1$ at both endpoints. In between, a slide $u\mapsto\varphi(u)$ puts a label at fraction $\varphi(u)$, not $u$, in the fixed order. Moving the seam with the shape is different: an axial turn of a cap or shell keeps the shares but adds velocity perpendicular to the meridian motion.

Released from holding the shares, the slides fare as follows on the roll:

- The cut transport with $g=e^{\pm0.1\sin\pi t}$ raises both measures.
- The circle warp with $w=0.1\sin\pi t$ lowers the path to 0.490 and the squared speed to 0.416, by stretching the frame. Halfway, the length per unit of share runs from $2\cdot0.9/1.1$ to $2\cdot1.1/0.9$ instead of a constant 2.
- Lowering the roll's centroid while holding every share saves more squared speed, reaching 0.408.

`sliding_the_rolls_shares_gains_travel_only_by_breaking_its_lengths` replays these.
