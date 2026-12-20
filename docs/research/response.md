# Which changes reach the sensor?

An overhead orthographic camera misses a depth stretch: the mark and projected patch area stay fixed while volume grows. A tilt can expose the stretch; renaming the axes cannot. Such a collision rules out every decoder of the same reading. Noiseless inversion alone says nothing about noisy accuracy.

## From an interval to a sensor decision

Choose a unit length, an origin and a vertical axis. Mark the ends of a unit interval. Those two points form $S^0$. Carry the pair through a range of heights, bringing the points together at each pole, and the sections trace a circle. Do the same with circles as the sections and they trace a sphere. This construction is called *suspension*. The empty boundary of a single point is denoted $S^{-1}$; the construction is not a law of motion.

Equal height bands on a unit sphere have equal surface area; they do not fix longitude. Put two points at heights $\pm1/2$, with azimuths separated by a golden turn $g=(3-\sqrt5)/2$ revolutions. Each horizontal radius is $\sqrt3/2$, so their squared chord is $1+\tfrac32(1-\cos 2\pi g)$. Their inverse-distance energy is about $0.5266$. The diameter is 2, so antipodes attain the minimum $0.5$. Equal area does not imply minimum energy.

Mark a patch on that surface. [Transport its two edges](#follow-one-patch) to track its directed area before projecting it. [Look from two calibrated origins at different scales](#two-ways-to-look-closer) to recover the location of its off-axis mark. That locates a point; it does not tell us how mass is distributed around it.

For that decision, change the aperture rather than magnifying the image. Uniform curved skin and a particular flat annulus give the **same golden balance**. With an opening half the outer radius, the skin contributes about **13.40%** of its mass and the annulus contributes **none**. The rim itself gives equal arcs under a diameter cut, not under this aperture. The [annulus and rim calculation](cameras/annulus-rim.md) thus distinguishes the two proposed sources under their stated assumptions. Whether paying for another reading improves service is a [separate host question](#follow-a-job-instead-of-a-patch), not a consequence of the shape.

### Where should the next two sensors go?

Fix four sensors at $0,g,2g,3g$ turns on a ring. **Two more dots cover the sphere at the ring's old worst distance.** Put the ring on the equator and face both new sensors toward the same gap. You can do that once more in four dimensions. If the mounts have to point in opposite directions, use the poles and allow more reach.

For unit sites $v$, keep the worst cosine $h=\min_{\|x\|=1}\max_v x\cdot v$. The largest distance to the nearest site is the chord $\sqrt{2-2h}$. Assume $h>0$: the sites see every direction within strictly less than a quarter turn. Equivalently, their convex hull contains a ball about zero of radius $h$ and no larger one, by the supporting planes.

**Opposite mounts.** Put two layouts with worst cosines $h_1,h_2$ in orthogonal subspaces and take their union. The new cost adds:

$$1/H^2=1/h_1^2+1/h_2^2.$$

For component lengths $a,b$ with $a^2+b^2=1$, the worst directions give $\max(ah_1,bh_2)$. Equalize the two to minimize it. Each new $S^0$ therefore adds one, from the first pair through the square to the octahedron. Omit one pole and the vacant direction has cosine zero.

**Can two freely placed sites beat the poles?** Exactly when the old worst directions fit in an open hemisphere. Lean both a little toward its center. The only directions attaining $H$ before the move are $(\sqrt{1-H^2}\,u,\pm H)$ for old worst directions $u$. The nearer pole's dot product increases to first order in a neighborhood of each. Outside those neighborhoods compactness gives a positive margin.

Conversely, a better pair must cover both poles, so its joining segment meets the equator at some $s$. If $s\cdot u\le0$ for a worst $u$, at least one mount points no farther toward $u$ than that. Call it the upper one. At height $H$ above $u$ its score is at most $H$. Continue toward the north pole until its score equals $H$. The old scores are now at most $H$, and the other mount scores at most zero since their mixture $s$ does. So improvement requires $s\cdot u>0$ for every such $u$. Opposite mounts have $s=0$.

**What if we kept every coverage percentile?** Give four sensors gaps of `3,1,3,1` or `3,1,1,3` eighths of a turn. For a uniform direction on the ring, each gap of length $d$ contributes $\max(d-2r,0)$ to the fraction farther than $r$ turns from a sensor. The entire distribution agrees. It still agrees after adding the poles: at each fixed latitude the same longitude errors give the same distances.

In the first ring the two worst directions are opposite. In the second the long gaps share an endpoint. Lean both poles toward that sensor and you can beat the vertical pair. Before discarding the layout, one bit would settle **whether** to lean: do the long gaps touch? Rotate the ring and that bit still won't tell you **where**.

**Which way?** On the [`turn`](../../src/turn.rs) grid, give each widest gap's midpoint to [`Facing::toward`](../../src/experimental/arc.rs) and intersect the answers. Each mark allows an open quarter turn to either side. Two such arcs overlap in at most one arc, so two endpoints suffice even if more batches arrive later. For the touching gaps above, put the shared site at zero: the common directions run from $-1/16$ to $1/16$ turn, endpoints excluded. For odd gap widths, use the gap starts and shift the final arc by half the common width. Don't round away a half tick.

**Why two words for a yes or no?** Suppose any grid mark can come next. A successful batch spans a unique shortest closed arc of width less than half a turn. Adding the antipode of $x$ fails exactly when $x$ lies in that span. Inside, any open semicircle containing the extremes contains $x$ too. Outside, cut the circle at $x$: the span and the halfway mark together occupy strictly less than half a turn. So any two spans disagree on some next mark. There are $2^{64}$ starts and $2^{63}$ widths, including zero. With permanent failure that's $2^{127}+1$ states, requiring 128 bits for a fixed-size record.

This answers which way to start, not how far to go. Center the widest gap of $12/32$ turn at zero and another gap at half a turn, using their four endpoints. Lean both poles toward zero by giving each a horizontal component of $3/8$. The replay beats upright poles when the opposite gap is $10/32$ turn and loses at $11/32$, with the very same `Facing` answer.

**How often can we reuse one gap?** Back on the golden ring, the longest gap runs from $g$ to $2g$ turns. Its midpoint direction is $u$, its chord midpoint $hu$, with $h=\cos(\pi g)$. On each new axis $e_j$ put two dots at $hu\pm\sqrt{1-h^2}\,e_j$. The first pair completes a square with the endpoints. The whole face stays at distance $h$.

Watch the other edges. An old edge $w\cdot x=q$ with unit outward normal $w$ gives, after $k$ additions, the supporting planes

$$w\cdot x+\frac{q-hw\cdot u}{\sqrt{1-h^2}}\sum_{j=1}^k\pm z_j=q.$$

Each addition makes two pyramids with the previous hull as base, since $hu$ belongs to it. This gives all faces by induction, one sign per new coordinate, with coincident planes at the square. Each edge spends a constant amount per axis. Its inverse squared distance must stay within the old budget:

$$\frac{1}{q^2}+k\,\frac{(1-hw\cdot u/q)^2}{1-h^2}\le\frac{1}{h^2}.$$

The two gaps of length $1-2g$ have $q=1-2h^2,\ w\cdot u=-h$, giving $k\le1/h^2-4$. The shortest gap, from zero to $3g-1$, has $q=3h-4h^3,\ w=-u$, giving $k\le1/(2h^2)-1$. Since $1/8<h^2<1/7$, **the shortest gap fails first, on the third addition**. That's where this placement stops working, not a bound on other placements.

If you can choose the ring first, four **evenly spaced** dots and the poles do better: they cover at chord one. Four golden dots and the poles miss; the fifth golden dot splits the long gap and brings the largest gap down to $1-2g$ turns, enough to pass. Replay the [sphere reader](../../src/experimental/fill/tests/sphere.rs) with `cargo test --locked --offline --features experimental --lib adding_two_poles`.

## Follow one patch

In a fixed right-handed frame, an overhead camera drops depth. At $P=(1/3,2/3,2/3)L$, use one unit radial edge and a positively oriented unit tangent patch, making one unit cell. Length, area and volume have units $L,L^2,L^3$; the scalar one supplies none of the frame or dimensions.

Choose tangent edges in positive orientation, so their unit area normal is $n=P/L=(1/3,2/3,2/3)$. Use a right-handed quarter turn about the second axis, $R(x,y,z)=(z,y,-x)$, and a depth stretch $S(x,y,z)=(x,y,3z/2)$. An overhead camera reads the third component of the area normal. Rotation sends $n$ to $Rn$; the stretch sends an area normal $(a,b,c)$ to $(3a/2,3b/2,c)$ because it stretches the edges, not their cross product as a vector.

Turn first: the camera reads $-1/3\,L^2$, unchanged by the later stretch. Stretch first: it reads $-1/2\,L^2$ after the turn. Both orders give the same cell volume $3/2\,L^3$. In geometric algebra the same rotation acts on the directed patch by $B\mapsto Q B\widetilde Q$, with $Q$ the unit rotor of that quarter turn. A rigid change of basis applied to both frame and camera changes neither reading. This is the difference between physically changing the order and merely expressing it in different coordinates.

### Can a mark identify a returning point?

**The same position need not predict the next one.** In the [Lab Radius test](../../viz/docs/lab.md#how-far-can-the-observer-move), select arrival 0 at Progress 1. **Next point here** pins 8 without moving the pin. Move back to 0.99 on **One sweep**. Compare with selecting the same centre afresh at 1, which picks 0, then taking the same step. Rows 0 and 8 of the [centre replay](../../viz/docs/sources.md#read-lab-addresses-without-a-browser) coincide at 1 and separate at 0.99. The pin remembers an arrival; it did not recognize it from the image.

At that [golden centre](phase/ball-bands.md#how-many-golden-rays-reach-the-disk) the possibilities are $8k$ for $0\le k<16$. One more binary digit distinguishes 0 from 8. To identify **any** arrival there takes four more bits: three can name only eight possibilities. Keeping $k$ costs exactly those four bits. Reading residues helps only if the caller can obtain them. Labels 1 and 7 agree modulo 2 and 3; any finite menu of moduli repeats after their least common multiple.

**What can a probe on the edge sense?** Map the square $[-1,1]^2$ by

$$A_s(t)(x,y)=(x,t(y+s x)),\qquad s=\pm1,\quad t\ge0.$$

Both patches have area $4t$ and shrink to the same segment at zero. Mark the right edge’s midpoint. Its height is $st$. A single signed height at known $t>0$ distinguishes the two shears; its magnitude and the mark at collapse do not. Keeping the last sign in a fixed frame costs one bit. It predicts the side on reopening only if the shear stays fixed. A missing reading is not a measured zero.

**What does a second notion of size add?** Set $t=2^{-n}$ for whole $n\ge0$. The determinant $t$ shrinks in ordinary size but grows to $2^n$ in [2-adic size](cameras/algebra-atlas.md#what-binary-addresses-and-local-arithmetic-can-actually-share), where $|2|_2=1/2$. The rank is two over both $\mathbb R$ and $\mathbb Q_2$ for every finite $n$. At $t=0$ it is one in both fields. Neither size sees the sign.

Instead read the marked height in units of $t$. Multiplying $st$ by $2^n$ gives $1$ or $-1$. They agree modulo 2 but differ modulo 4: one more bit suffices. This needs access to the signed height before rounding. A pixel already rounded to zero cannot supply that bit, and a finite residue alone is not an adelic reconstruction.

**When must the probe refuse?** The maps $(x,y)\mapsto(x,y^2)$ and $(x,y)\mapsto(x,y|y|)$ have the same local stretch factors $1,2|y|$. Yet only the first folds opposite sides together. At $y=\pm h$ for $h>0$ the vertical separation is zero versus $2h^2$. If the measured separation has absolute error at most $e$, the two possible reading intervals overlap when $h^2\le e$. A reading in the overlap cannot decide.

Keep the probe out of the set it measures. On $[0,6]$ the sites $0,1,2,6$ leave their largest gap around 4. A sensor there reads distance 2. Counting it as a site, even with zero mass, halves the largest uncovered radius to 1.

## Two ways to look closer

**Change the origin.** At $P$, the perspective views from $(0,0,3)L$ and $(0,0,-5)L$ use 100 and 250 pixels per unit slope. The two calibrated rays intersect. From the first origin, 4× zoom narrows the footprint from $7/300$ to $7/1200\,L$ but leaves the entire positive ray possible. The other whole-pixel view restricts distance along that ray to about $2.3101$–$2.3662\,L$. Both views still alias the two poles and centre on their common axis.

**Change the neighborhood.** On a unit line segment, the uniform Cantor measure splits each surviving interval's mass equally. Centered at zero, radii $1/3,1/9$ contain four and two of the eight level-three intervals, giving masses $1/2,1/4$ and exponent $\log(1/2)/\log(1/3)$. This is a mass exponent, not a camera grade. A twin that spreads the mass uniformly inside the four level-two intervals ties on these readings but is linear in radius near zero. Zooming the old receipt cannot buy a third mass read.

The [fractional-shadow camera](cameras/fractional-shadows.md) computes both Cantor readings and the first finer reading where the twin differs. It also shows how a flat set of circles can reproduce the measured image of a higher-dimensional source.

## Which quantity is the cut measuring?

For an orthographic picture of a unit ball, let $t$ be the squared aperture radius, hence the fraction of the flat disk covered. At the **same** aperture $t=8/9$, the three measures give $2/3$ of the curved skin, $8/9$ of the flat disk, and $26/27$ of the solid volume. If $c=\sqrt{1-t}$, the respective *outside* fractions are $c,c^2,c^3$. These are three probability measures on the same silhouette, not three independent reports about an individual point. Dropping hemisphere sign loses a surface point's side; dropping depth loses a whole chord of possible bulk points. [Mass laws and reversible coordinates](recursive/ring/ball.md)

For each source, balance its inside mass against the flat area **outside** the aperture. Skin selects golden odds, disk selects unity, and bulk selects plastic, at different cuts. The annulus outside the moving aperture is the **comparison area**. A fixed drilled annulus used as the **source** is another experiment: it can give the same golden balance as skin but not the same second reading. The one-dimensional unit rim is the outline, not the two-dimensional skin. [Test the two readings](cameras/annulus-rim.md)

### Can aperture counts predict directional response?

Put two identical, equally weighted sensors at $(\pm r,0)$ with $r>0$. Rotate them to $(0,\pm r)$. Every centered disk of radius $R<r$ still contains neither sensor; every disk with $R\ge r$ contains both.

For a plane wave, let $k$ be the arrival unit vector minus the steering unit vector, projected onto the sensor plane and divided by wavelength. The sensor separation vector $d$ gives a phase difference $2\pi k\cdot d$, so the normalized power is

$$P=\tfrac14\left|1+e^{2\pi i k\cdot d}\right|^2=\cos^2(\pi k\cdot d).$$

Both pairs give **1** in the steered direction. Steer perpendicular to the disk and tilt the arrival $30^\circ$ toward the horizontal axis at wavelength $2r$. Then $k=(1/(4r),0)$: the horizontal pair is half a cycle apart (**0**), the vertical pair in phase (**1**). Turn the arrival a quarter turn about the disk normal and the powers swap.

Even a tight radial bound leaves the angles free. At radii $r_j=\sqrt{(j+1/2)/\pi}$ for $0\le j<N$, counting $j+1/2\le\pi R^2$ gives $\min(N,\lfloor\pi R^2+1/2\rfloor)$ sensors inside or on the circle. For $\pi R^2\le N$ the count tracks area to within half a sensor, whether the angles follow a golden turn, vary randomly or all coincide.

To compare sidelobes, fix the wavelength and steering range and match sensor count, mount radius and main-beam width. A wider beam can buy a lower sidelobe. If the mount must grow without moving old sensors, enforce that constraint on both layouts.

## One cubic, three different operations

Take $(a,b,c)$ as components in a fixed oriented frame. The linear step sends them to $(c,a+qc,b)$. It sends the three oriented area components $(P,S,T)$ to $(T,P-qS,S)$, and preserves oriented volume (determinant $+1$). At fixed input a dial increment $\delta q$ changes only the second vector output by $c\,\delta q$ and only the $23$ area output by $-S\,\delta q$. Those component names depend on the chosen basis; the determinant does not.

At $q=2$, the plane spanned by $u=(1,1,0)$ and $v=(0,1,1)$ stays in place: $Au=v$, $Av=u+v$. Its directed area reverses. The line through $w=(1,1,-1)$ also stays in place with $Aw=-w$. The two reversals preserve the cell orientation. This is the factorization $(x+1)(x^2-x-1)$ made visible. The ordinary matrix and its minors reproduce it. A determinant of one does not imply a Euclidean rotation: here $e_3$ gains length.

The flag $1+e_3+e_{31}+e_{123}$ lists the scalar, the third-axis edge, its face and the cell. Their sizes are one in different units. The step keeps scalar and volume, sends the face to the unit $12$ plane and sends the edge to $(1,q,0)$: squared lengths 1, 2 and 5 at $q=0,1,2$. At $q=0$ the positive factor is one but the axes cycle. An overhead zero for the original $31$ face is edge-on, not collapse.

The [core cubic](../../src/cubic.rs) selects a positive factor. The [Newton pump](phase/pump/selector.md) instead carries its old state through a nonlinear tick. A line whose sign the linear action flips is not attraction to a negative pump state.

### Can the initial state select a pure mode between dial labels?

Use the **history** coordinates $T_q(a,b,c)=(b,c,a+qb)$, not a Newton iteration. Pick any real $r>0$ and set the [drive](../math/pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q=r^2-1/r$ and linear coefficient $B=-q$. Then

$$x^3+Bx-1=(x-r)(x^2+rx+1/r).$$

The line through $v=(1,r,r^2)$ gains exactly $r$ from the first tick. The other factor gives a reader $\ell(a,b,c)=a/r+rb+c$: $\ell(T_qs)=r\ell(s)$. Thus the component on the line is **exactly** $v\,\ell(s)/(1/r+2r^2)$; subtract it and the remainder obeys the quadratic recurrence. No settling or root fitting is required.

The remaining plane need not spiral. Its discriminant is $(r^3-4)/r$. Below $r^3=4$ the roots are conjugates with modulus $1/\sqrt r$; at equality the quadratic is $(x+r/2)^2$, so a second solution carries a factor of the tick count. Above the boundary both roots are negative and distinct. At $r=2$, for instance, the plane even has a direction growing in absolute value: removing the **positive** mode does not always remove all growth.

At $r=3/2$, $q=19/12$, start the line at $(1,3/2,9/4)$ and the plane at $(1,0,-2/3)$. Substitution gives $T_q v=(3/2)v$ and $\ell(1,0,-2/3)=0$. Since $\ell T_q=(3/2)\ell$, the second start remains invisible to this reading after every tick; linearity gives the sum of the two motions for their mixed start.

## A turn carried by plastic itself

**A unit gain on a nonlinear reading.** For $P(X)=X^3-X-1$, the plastic tick multiplies $V(X)$ by $X$ modulo $P$. Write $\rho$ for the positive root and $\beta$ for the upper complex root. Then $H(V)=V(\rho)V(\beta)^2$ gains $\mu=\rho\beta^2=\beta/\bar\beta$, or about $-80.656^\circ$ per tick. Using $\bar\beta$ for the second factor gives the invariant norm $N(V)$ instead. The radius of $H$ is $|N(V)|$, not necessarily one; a zero has no bearing.

There is an exact coefficient for this turn: $\mu+\mu^{-1}=(\beta+\bar\beta)^2/(\beta\bar\beta)-2=\rho^3-2=\rho-1$. Thus the real part of the gain is $(\rho-1)/2$; selecting the other conjugate reverses its direction. This unit-circle number contains plastic in its trace: $\rho=1+\mu+\mu^{-1}$. It is **not** a Salem conjugate. Substitution into $P$ gives $X^6+3X^5+5X^4+5X^3+5X^2+3X+1$. This is its minimal polynomial: its field contains the real cubic field, and adjoining the nonreal solution of the trace quadratic has degree two over that field. The polynomial has no positive real root, let alone a Salem root greater than one.

**What changes?** Starting from $V=1$, after 16 plastic steps the real reading is $\rho^{16}\approx89.944534$ and the plane radius is $\rho^{-8}\approx0.105442$. Their product with the plane radius counted twice is exactly one. Change the law instead: a golden step sends $V=X^2$ to $2X+1$. The plastic reader now sees norm $\prod_{P(r)=0}(2r+1)=-8P(-1/2)=5$, up from 1. Undoing the step restores 1; observing it does not control the growth.

**Closing the linear spectrum is a different request.** The native step is already reversible. To carry both $\rho$ and $1/\rho$ as eigenvalues of one rational linear step requires at least six coordinates: their distinct irreducible cubics $P(X)$ and $X^3+X^2-1$ must both divide its characteristic polynomial. Neither cubic has a rational root ($\pm1$ are the only candidates). The vector **and its directed-area action** attain the bound in the same 3D frame. For a vector $(a,b,c)$ and area components $(p,s,t)$ in planes $(12,23,31)$, the signed volume $as+bt+cp$ stays fixed. The two actions preserve this pairing because $(Au)\cdot(Av\times Aw)=\det(A)\,u\cdot(v\times w)$ and $\det A=1$. The resulting reciprocal sextic is $P(X)(X^3+X^2-1)$: **not** the polynomial of the phase reading above. None of its six eigenvalues has modulus one.

Which extension to use depends on what must survive. The [shared Salem quartic](phase/salem/ladders.md#rungs-shared-by-plastic-and-golden) gives reciprocal growth and a unit turn as **linear modes**, but its expanding gain is $1.722084\ldots$, not plastic. The [five-step plastic rule](recursive/renewal.md) keeps plastic exactly and adds a separate six-tick clock: $X^5-X^4-1=P(X)(X^2-X+1)$. That is a reducible quintic, not a degree-five Salem number. Four homogeneous or five conformal coordinates for a 3D point answer a geometric representation question; their count does not determine any of these polynomials.

### Can three turns tell us which way one tick went?

An oriented triple has three cube roots. The constraint $t=\mu+\mu^{-1}=\rho-1$ gives $s=t^3-3t=3+\rho-3\rho^2$ and $19\rho=15-8s+3s^2$. The trace thus fixes the calibrated root, not direction. For a nonzero held starting amplitude, the complex endpoint gain $g$ gives $\mu=(g+t)/(t^2-1)$ by $\mu^2=t\mu-1$. The inverse direction works too; an arbitrary three-command history does not.

### Which higher powers are worth observing?

For the **same turn repeated** $n$ times, define $s_n=\mu^n+\mu^{-n}=2\cos(n\theta)$. Put $t=\mu+\mu^{-1}=\rho-1$. One classical recurrence (the scaled Chebyshev polynomials) covers every positive power: $s_0=2,\ s_1=t,\ s_{n+1}=t s_n-s_{n-1}$. Here are three useful instances. The last column recovers the plastic number from that row's exact scalar trace $s=s_n$, not from an arbitrary angle.

| Ticks | Trace in terms of the single-tick trace $t$ | Exact $\rho$ from $s$ |
|---:|---|---|
| 5 | $t^5-5t^3+5t$ | $(118-27s+s^2)/61$ |
| 6 | $t^6-6t^4+9t^2-2$ | $(1015+129s+8s^2)/665$ |
| 7 | $t^7-7t^5+14t^3-7t$ | $(230+3s+s^2)/172$ |

**Why there is no last exact power.** Every $s_n$ is in the real cubic field $\mathbb Q(\rho)$. It cannot be rational for $n>0$: send $\rho$ to its nonreal conjugate $\beta$. Then $t$ becomes $\beta-1$, which is nonreal, so a solution $z$ of $z+1/z=\beta-1$ is off the unit circle. Its power remains off the circle. Its trace $z^n+z^{-n}$ cannot lie in $[-2,2]$, whereas the original $s_n$ does. Thus $s_n$ has a different conjugate. Since three is prime, this nonrational $s_n$ generates the entire cubic field. This also rules out $\mu$ being a root of unity. No real trace distinguishes $\mu$ from $\mu^{-1}$, at *any* power.

**Read the orientation.** Set $U_0=0,\ U_1=1,\ U_{n+1}=tU_n-U_{n-1}$. The oriented gain $g_n=\mu^n$ gives $\mu=(g_n+U_{n-1})/U_n$; $U_n$ cannot vanish because $\mu$ is not a root of unity. Without calibration, one gain leaves $n$ branches; coprime gains resolve them under a common held state. The [harmonic comparison](../proofs/harmonics.md) gives the raw noise test and the adjacent-endpoint control. On the derived gain, error $0.02$ cannot distinguish the two directions at tick 29 (margin 0.016956), though one tick has margin 0.986732. Run `cargo run --locked --offline --features experimental --example harmonic_read`.

## Can one complex camera detect volume flow?

**Not by staying aligned. One known off-station move can expose the missing direction.** Use the upper plastic root $\beta$ and real root $\rho$ above. A fixed camera on three **real** edge coordinates reads $z=a+\beta b+\beta^2c$, including magnitude and phase. The companion step at charge $q$ sends $(a,b,c)$ to $(c,a+qc,b)$. Pull the new reading back to the entry using $\beta^3=\beta+1$:

$$z'-\beta z=(q-1)\beta c.$$

At plastic ($q=1$), any number of repeats just multiplies the first reading by known powers of $\beta$. Undoing or rotating that image adds no information. At the golden station ($q=2$), the residual is $\beta c$. For the unit edge $(0,0,1)$, the first read is $\beta^2$ and the second is $1+2\beta$; subtract $1+\beta$ to recover $\beta$, hence $c=1$. In general, remove $\beta^2 c$ from the first reading: its imaginary part divided by $\operatorname{Im}\beta$ gives $b$, then its real part minus $b\operatorname{Re}\beta$ gives $a$. Any known $q\ne1$ works. This is a move of the **linear companion**, not a Newton pump tick.

**GA check.** In the fixed right-handed Euclidean coefficient frame, let $u,v$ be the real and imaginary camera covectors, and $e^3$ read the third coefficient. The real residual $\operatorname{Re}(z'/\beta-z)$ reads $(q-1)e^3$. Wedging the three rows gives
$$u\wedge v\wedge (q-1)e^3=(q-1)\operatorname{Im}\beta\,e^1\wedge e^2\wedge e^3.$$
This signed determinant tells us when the *readers* span the space. It is not the volume of the *signal*. With three recovered displacement vectors, nonzero edges, pairwise wedges and the triple wedge distinguish a line, plane and volume by the highest nonzero grade. That is rank of the observed displacements, not a count of sources or a prediction of the next displacement.

**Identical images, opposite flows.** The real edge $k=(1/\rho,\rho,1)$ reads zero by $\beta^2+\rho\beta+1/\rho=0$. Across the oriented patch $(e_1,e_2)$ take displacement $hk$ in one time unit, $h=-1,0,1$. The three readings $(\beta^n,\beta^{n+1},0)$ agree at every plastic tick; signed swept volume is $h$. Flow also needs the patch and elapsed time. Exact rational triples have no such nonzero kernel by irreducibility, a fact that gives no noise margin.

One off-station read costs another acquisition and a move on the **same held sample**, plus its inverse if return is required. A direct $c$ port avoids both moves. With raw error at most $\epsilon$ per read and exact calibration, the residual bounds error in $c$ by $(1+1/|\beta|)\epsilon/|q-1|$. Infinitesimal detuning is not free sensitivity; motion of the source invalidates the inverse.

The [golden and plastic whole-step ladders](handbook/arithmetic.md#combining-the-two-scales) meet exactly only at unity, the origin on a log scale. That is multiplicative independence, not perpendicularity: their log steps act along the same real line. Two step counts can be drawn on separate axes, but making those axes orthogonal is a choice of metric. Here independence of *readings* comes from the nonzero wedge, not from the names of the scales.

## Follow a pump update

The [signed pump](phase/pump/selector.md#what-a-caller-can-read) gets the same $(y,q)=(-1,2)$ arriving from $1/2$ or holding from $-1$. For $y=(2x^3+1)/(3x^2-q)$ away from a pole, keeping $(y,q)$ gives area factors $-18/5,0$ respectively; keeping $(x,y)$ gives $4/5,-1$. These are $\partial y/\partial x$ and $\partial y/\partial q$ on dimensionless inputs. At hold a perturbation of $0.001$ still changes $y$ by about $-0.000003016$. First-order blindness is not exact constancy.

For $y\ne0$ the two raw states recover $q=3x^2-(2x^3+1)/y$; seeing $y=1$ alone admits both $(0,-1)$ and $(1,0)$. At $x^3=-1/2$ every non-pole charge gives zero, and a small noisy $y$ is not safe to divide by. Recovering the command does not observe the [actual plant gain](phase/pump/selector.md#what-the-pooled-table-hides).

## When does one unit give the same response in pieces?

**A uniformly small error on one pulse need not control many resets.** Start from a squared response and balance it with its inverse. The two responses converge uniformly to the unit line, but at every finite positive depth there is a split of one unit that reports at least two. Soften the starting square by averaging it with the unit line, and the error tends to zero uniformly over **all** finite splits.

Calibrate drive and response from zero to one separately, using their numerical fractional coordinates for the comparison. Let $f_0=f$ be an increasing homeomorphism of $[0,1]$, with $g_0=f^{-1}$. For a pair $(f_n,g_n)$, take the arithmetic mean of their outputs for the new first branch and the inverse of the arithmetic mean of their inverses for the second. Because the starting branches are inverses, this keeps $g_n=f_n^{-1}$ and gives $f_{n+1}=(f_n+f_n^{-1})/2$. Every mean is again an increasing homeomorphism. Depth counts these constructions, not resets.

**One pulse or a capped count.** At any $x$, $f_n(x)-x$ and $f_n^{-1}(x)-x$ have opposite signs or are both zero. The two sup norms are equal: put $y=f_n(x)$ in the inverse deviation. Thus both stay within $\delta\,2^{-n}$ of the unit line, where $\delta=\sup_x|f(x)-x|$. With at most $m$ pulses, the reported sum differs from the unsplit response $f_n(1)=1$ by at most $m\delta\,2^{-n}$. Here independent reset means there is no state carried between pulses. Adding the separate readings is the reporting rule, not a conservation law.

**Any finite count.** Define $R=\max(\sup_{x>0}f(x)/x,\sup_{x>0}f^{-1}(x)/x)$. Uniform agreement over partitions holds exactly when $R<\infty$. To see sufficiency, suppose the corresponding bound at depth $n$ is $M$. Both ratios lie in $[1/M,M]$, and they straddle one. The next forward ratio is in $[(1+1/M)/2,(1+M)/2]$. Its inverse gain is at most $2M/(1+M)\le(1+M)/2$. Hence both branches have gain bound $M_n=1+(R-1)2^{-n}$ and reciprocal lower bound $1/M_n$. Multiply by each pulse size and sum: any partition of one gives a report between $1/M_n$ and $M_n$.

If $R=\infty$, at least one branch has arbitrarily large gain near zero. The first mean inherits at least half of it. Every subsequent first branch is at least half the preceding one, so its gain is still unbounded at each finite positive depth. Take $\lfloor 1/x\rfloor$ pulses of a high-gain size $x$ and one leftover pulse if needed. Their total report is at least $(1-x) f_n(x)/x$, unbounded as those sizes approach zero. Fixed positive sizes or a fixed count need not see this failure.

**Hold out the short inputs.** With $f_0(x)=x^2$ we have $f_1(x)\ge\sqrt x/2$, and hence $f_n(x)\ge2^{-n}\sqrt x$ for $n\ge1$. Make $N=4^{n+1}$ resets with equal pulses $1/N$. The report is at least $2$. With $f_0(x)=(x+x^2)/2$ the initial forward gain lies in $[1/2,1]$, so $R\le2$ and the report is at most $1+2^{-n}\le3/2$ on the same split. No new response is fitted to those pulses. With a fixed calibrated unit response, threshold $7/4$ still separates the reports if the absolute error per reset is strictly below $1/(4N)$; errors may have the same sign. If the unsplit response is also read with that error rather than known, compare the difference to $3/4$ and use the bound $1/[4(N+1)]$.

**Change the mixing rule, not the units.** Use geometric means on the positive inputs and extend at zero by continuity. For a pair $x^a,x^b$ with $a,b>0$ the two new exponents are

$$
a'=(a+b)/2,\qquad b'=\frac{2ab}{a+b}.
$$

The first rule averages the exponents; the inverse rule averages their reciprocals before inverting. The product $ab$ is held fixed. After one step the arithmetic and harmonic exponents bracket $\sqrt{ab}$; thereafter the top decreases and the bottom increases, with gap $(a-b)^2/[2(a+b)]$ after the step. Both converge to $\sqrt{ab}$. The initial reciprocal case has product one and becomes the unit line in the limit. The nonreciprocal pair $(2,8)$ instead tends to $x^4$ in both branches; a split into two equal pulses then reports $1/8$, not one. The supply is the swap-and-invert symmetry of the pair update plus the identification of two calibrated unit intervals. Changing positive physical units with their calibration changes no exponent or normalized verdict. Changing coordinates nonlinearly changes what additions of pulses mean.

Compare the [pump's reciprocal registers](../math/pump.md#when-do-the-two-pumps-cancel): product one can be supplied at the start and lost under the native cubic ticks. Here the scalar exponent step preserves its product exactly, and on the fixed-product curve $p=ab$ its first exponent takes the Newton square-root step $(a+p/a)/2$. That is a reduction of this mean iteration, not the cubic pump law.

[Atteia and Raïssouli](https://doi.org/10.68381/jca08010) and [El Biari, Ellaia and Raïssouli](https://doi.org/10.68381/jca1010) iterate arithmetic and dual means of convex functionals. To see the connection, take convex primitives with slopes $f,g$. On the calibrated interior the derivative of a Fenchel conjugate is the inverse slope, because its maximizer solves $y=f(x)$ or $y=g(x)$. Differentiating the arithmetic mean and the conjugate of the mean of the conjugates gives the two arithmetic-response branches above. The partition verdict is about those slopes and reset readings. The pointwise geometric mix of responses is a separate control, not the papers' functional geometric mean.

Run `cargo test --locked --offline --test research_witnesses pulse_balance`. The [replay](../../tests/research_witnesses/pulse_balance.rs) encloses responses on a fixed grid, brackets inverses by the last certainly lower and first certainly higher nodes, and rounds each mean outward with integers. It follows the original response laws at three reset depths and the geometric control through four constructions; the all-depth bounds are analytical. This is not a physical circuit model.

## Can two pictures distinguish a pause from a slow clock?

**Keep the track identity long enough to mark near-still pairs.** The two clocks below give the same distribution in every single picture, the same covariance and the same mean squared displacement between any two pictures. At times 1 and 4 a near-still bit on the **same** particle separates them in frequency, even with bounded position error. Independently re-pairing the pictures erases the distinction.

**Give both models the same clock face.** Fix a physical time unit and a position unit before seeing any pictures. Use their numerical coordinates throughout; internal Brownian time is normalized so that one unit adds one squared position unit in variance. The position is $X_C(t)=B(C(t))$ with $B$ standard Brownian motion independent of its clock. Compare the running maximum $A(t)=\max_{0\le s\le t}W(s)$ of another standard Brownian motion with $D(t)=\sqrt t\,|Z|$, which keeps one standard normal draw $Z$ per particle. Use the same exposure times, position calibration and error bound.

By the [reflection principle and the Brownian maximum-time law](https://www.mi.uni-koeln.de/~moerters/book/book.pdf) (Mörters and Peres, §§2.1, 5.4), $A(t)$ has the law of $\sqrt t\,|Z|$. The maximum is also the inverse of the level first-passage clock: the hitting time of level $a$ has Laplace transform $e^{-a\sqrt{2\lambda}}$ by reflection. As a process in the level $a$, first passage has independent stationary increments by the strong Markov property. Its inverse is therefore a half-order inverse stable clock up to normalization. Taking a snapshot of this inverse and carrying its draw forever is **not** the same clock.

Given either clock, $X_C(t)$ is centered normal with variance $C(t)$. The clocks have identical one-time laws, so this entire mixture agrees, not just its mean. Given $C$, monotonicity makes the covariance at $s\le t$ equal to $C(s)$ and the mean squared increment equal to $C(t)-C(s)$. Averaging gives, for both clocks,

$$
\operatorname{Cov}(X_C(s),X_C(t))=\sqrt{2/\pi}\,\sqrt s,\qquad
\mathbb E[(X_C(t)-X_C(s))^2]=\sqrt{2/\pi}\,(\sqrt t-\sqrt s).
$$

In particular, the half power in the snapshot variance cannot identify the clock.

**Look at the pair the fit did not use.** For $A$, the clock is still from 1 to 4 precisely when the last maximum on $[0,4]$ falls at or before 1. The maximum is almost surely unique. The arcsine law gives $(2/\pi)\arcsin\sqrt{1/4}=1/3$. Every one of those pairs has zero displacement. For $D$ the internal increment is $|Z|>0$ almost surely, so there is no atom at zero, but a small speed or an ordinary small Brownian displacement can still give a near-still mark.

**Allow error at both ends.** Let each measured position differ from truth by at most $1/64$ position unit. Mark a pair when the measured absolute displacement is at most $1/16$. A true displacement at most $1/32$ guarantees a mark; a mark requires a true displacement at most $3/32$. In particular, $A$ marks at least $1/3$ of pairs in probability. For $D$, write $H=|Z|$ and $G$ for an independent standard normal. Its true displacement in absolute value has law $\sqrt H\,|G|$. For $u\ge0$, $\Pr(|G|\le u)\le\sqrt{2/\pi}\,u$ by the peak of its folded density. Splitting at $H=1$ gives $\mathbb E[H^{-1/2}]\le2\sqrt{2/\pi}+1$, including the arbitrarily slow particles. The mark probability is therefore at most $(3/32)(4/5)(13/5)=39/200<1/5$.

For $n$ independent tracks under one clock, classify by whether the fraction of marks is at least $1/4$. [Hoeffding's bound](https://doi.org/10.1080/01621459.1963.10500830) gives error at most $e^{-n/200}$ under either model: compare to the independent indicators of exact stalls for $A$, or of true displacements at most $3/32$ for $D$. The bounded read errors themselves need not be independent. One marked pair does not prove a stall.

**Lose the pairing.** Draw the time-1 and time-4 pictures from independent particles. Their joint law is now the product of the two snapshot laws in either model. The difference is a centered normal mixture with variance $H_1+2H_2$ for independent folded standard normals, not the same-track difference of clock times. No bit of these independently paired pictures can distinguish the models, with exact readings or a common measurement law given those positions.

**Replay by a different calculation.** Run `cargo test --locked --offline --test research_witnesses paired_trajectory`. At time 1 the past gap $A(1)-W(1)$ has a standard folded normal law by reversing the increments on $[0,1]$ and reflecting. The independent future maximum above $W(1)$ over the next three time units is $\sqrt3$ times another folded normal. Subtract the past gap from the future maximum and take the positive part to get the internal increment. The [replay](../../tests/research_witnesses/paired_trajectory.rs) bins these independent laws and the Gaussian displacement, bracketing the mark on each cell. Midpoint mass errors use $|f''|\le1$ for the folded density; Mills' bound covers the omitted tail past 8. This checks the stall without using the arcsine law, then checks the finite-error separation, including near-zero speeds and the independent-pair control. No recordings or random draws.

[Endosome tracking](https://doi.org/10.1038/s41598-023-35903-0) motivates testing heterogeneous clocks, and [da Silva and Erraoui](https://arxiv.org/abs/1811.07194) compare different path laws with the same one-time distributions. The two clocks and the calibrated bit here are a synthetic comparison, not an inference about cells.

## Follow a job instead of a patch

Flooring the first share of five at weights $1:2$ or $1:3$ gives $(1,4)$ in both cases. A saved residue, $2/3$ versus $1/4$, distinguishes the weights; a grant alone does not. [Credit](../proofs/credit/grant.md) carries entitlement, while [settlement](../proofs/credit/settle.md) records actual cost.

At unit capacity, $Q'=\max(0,Q+A-1)$. From zero, incrementing either argument alone leaves zero backlog, but both leave one; at $(2,0)$ they simply add. The empty-queue boundary, not a rotation, causes the interaction. A [saved service interval](recursive/queue-boundary.md) and a [settlement wake](recursive/review-clock.md#what-is-another-settlement-wake-worth) answer different questions. A reading of two in queue A admits zero or three in B, yielding opposite answers to “total at least four?” Read B only if the [priced decision](../proofs/acquisition.md) warrants it.

The transport identities hold under their stated models. The engineering question is whether a **new physical reading** changes a real decision enough to pay for its acquisition. More coordinates for the old reading cannot answer it.
