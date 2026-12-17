# Can a bent disk's cells be read from vectors alone?

Vectors describe the exact cuts, but a rounded intersection can put a corner outside the cell. [Three sites one binary64 step apart](#when-do-vectors-miss-the-chord) suffice: even testing every cut gives a radius more than 5% too large.

**Proved — the half-spaces.** Write a point of the surface as $(X,y)$, $X\in\mathbb R^2$, with $|X|^2+ky^2=2y$. The disk has $y\le1/2$. An address $p$ lifts to $y=|p|^2/2$, $X=p\sqrt{1-ky/2}$. Put $C=1-ky$, $H=(X,C)$. Expanding the squared chord $D_i^2=|X-X_i|^2+k(y-y_i)^2$ and using the surface equation at both ends gives

$$ (D_i^2-D_j^2)/2 = (X_j-X_i)\cdot X -(y_j-y_i)C = n_{ij}\cdot H. $$

So the cell of $i$ has one oriented vector $n_{ij}=(X_j-X_i,-(y_j-y_i))$ per cut, with inside sign nonpositive. At the owner itself $n_{ij}\cdot H_i=-D_{ij}^2/2$, so a point at the offset $d=H-H_i$ from the owner is kept when

$$ n_{ij}\cdot d\le D_{ij}^2/2 . $$

Both sides are formed from the difference of the two addresses, not from two rounded lifts. In homogeneous coordinates $(X,y,1)$ the same cut is $(\Delta X,k\Delta y,-\Delta y)$, and the rim is $(0,0,1,-1/2)$. This is a linear representation of distance comparisons on this quadric, not a claim that all targets are quadrics or that geometric algebra is needed to implement it.

## Which signs the two disk readers share

**Proved.** The [flat](../../../src/experimental/fill/disk.rs) and [bent](../../../src/experimental/fill/curved.rs) readers have the same four boundary questions at zero curvature. Here they are on the defining dots, before rounding any intersection. Write $a=X_j-X_i$, $d=y_j-y_i$, $w=1-k/2$, $c=wd$, $R^2=1-k/4$. On the rim the cut is $a\cdot X\le c$. In the flat disk $a=p_j-p_i$, $c=a\cdot(p_j+p_i)/2$ and $R=1$. The square of half-width two only chooses an arithmetic frame for distant flat sites. It is **not** a cell boundary.

1. **Opposite point.** Substitute $X=-R A/|A|$, with $A$ the owner's direction. Keep it if $c|A|+R\,a\cdot A\ge0$. A negative result for any cut rejects it. At the centre all directions tie in distance: the flat reader tries positive first axis, the bent reader the opposite of the supplied direction. A cut arc still offers its endpoints.
2. **Line against rim.** Put $L=a\cdot a$, $S=R^2L-c^2$. For $L>0$, positive, zero and negative $S$ give two crossings, a touch and none. On a miss, $c<0$ excludes the rim, otherwise the cut keeps it all. A zero normal gives the constant test $0\le c$, no isolated crossing. A repeated site imposes no cut. At $k=4$ the rim has shrunk to a pole.
3. **Crossing against a second cut $(a',c')$.** Substitute $LX=ca+s\sqrt S\,(-a_y,a_x)$, $s=\pm1$ or zero at a touch. Keep if $Lc'-c(a\cdot a')-s(a\times a')\sqrt S\ge0$. Here and for the opposite point compare squares only when the terms have opposite signs. The [rim reader](../../../src/experimental/fill/hull/rim.rs) tries the other cuts in turn. The flat reader uses the two ends of the edge instead. In clockwise order a crossing must be at or after the corner with the next cut and at or before that with the previous cut. A missing end does not constrain it; at least one incident face must be lower. For collinear sites only the nearest cut on each occupied ray bounds the strip, and both its crossings are kept.
4. **Corner against rim.** For consecutive neighbours in hull order put $(u,b)=(X_l-X_i,y_l-y_i)\times(X_j-X_i,y_j-y_i)$, $D=b^2+k|u|^2$. The [face reader](../../../src/experimental/fill/hull/face.rs) needs $D>0$ and, for $k\le0$, $b>0$. The oriented ray is $H=(-u,b)/\sqrt D$. For $k\ne0$ keep if $k(b-w\sqrt D)\ge0$, comparing signs before squaring. For $k=0$ the height test is $|u|^2\le b^2$: the corner is $-u/b$. Its projection on $(-a_y,a_x)$ is $-(a\times u)/b$. A strictly inside corner lies between crossings, an outside one beyond the end selected by that projection's sign, and equality on the circle gives the matching endpoint (both at tangency).

**Keep the signs before comparing squares.** For $M>0$, the two terms of
$A+B\sqrt M$ have the signs of $A$ and $B$. If one is zero, use the other;
if both have the same sign, use that sign. Only when they oppose does the
answer become $\operatorname{sgn}(A)\operatorname{sgn}(A^2-B^2M)$:
the squares compare the magnitudes, and equal magnitudes cancel.
At $M=1$, $(A,B)=(1,1)$ is positive but $(1,-1)$ is zero.
This does not turn the pole at $k=4$ into a live rim.

**Why 3 and 4 meet.** In 3 the difference of the two squares is $L(|c a'-c'a|^2-R^2(a\times a')^2)$. At zero curvature the factor in parentheses is $|u|^2-b^2$. Away from zero it tests the intersection **in the rim plane**, not which branch of the surface contains the corner.

**Which candidates are needed.** Hull support is the sign of the determinant of three lifted differences; it selects the supporting side, not the nearest of two rounded roots. Flat takes lower faces. Bent takes consecutive faces in order, or both orientations of the common face on a coplanar list. A closed flat fan whose largest reach is certified below $1-|p_i|$ needs no rim. Bent can skip the rim if all corners are strictly inside up to a hemisphere; above one it uses the stronger test below. The tests of scale, conditioning and rounding decide when to ask for a stronger sign, not which side owns a tie.

**No flat counterpart.** Above a hemisphere write $P=(\sqrt{k}X_i,1-ky_i)$ and similarly $Q,U$ for neighbours. The [stationary test](../../../src/experimental/fill/hull/stationary.rs) keeps the antipode $-P$ only without another distinct site and with $-P_z\ge w$. On an edge let $V=P+Q$. Keep $-V/|V|$ if $-V_z\ge w|V|$ and every other $U$ has $U\cdot V\ge1+P\cdot Q$. If $V=0$ the edge distance is constant: use the endpoints or, with only antipodal neighbours, the whole great circle's squared chord $2/k$. Flat squared distances on lines have no interior maximum.

## Which corners belong before any reach is rounded

**Proved.** In the flat strip, order the sites along any coordinate that varies. On each side of the owner the first distinct coordinate gives the nearest bisector. This uses no differences: two distances may round alike or overflow. Repeated sites share one cell.

For the bent reader, use the normal $(u,b)$ of question 4. If $b,w$ have opposite signs the answer follows immediately. Otherwise

$$ b^2-w^2D=kQ,\qquad Q=R^2 b^2-w^2|u|^2. $$

With both positive keep $Q\ge0$; with both negative keep $Q\le0$. At zero curvature use $Q$ directly. For $k<0$, $b>0$ and $Q\ge0$ already give $D>0$ since $w^2+kR^2=1$. At $k=2$ test $b$ alone, and at closure there is no rim. The near branch for $k>0$ is the positive sign of $h=C_i b-k X_i\cdot u$. None of these tests uses a computed reach.

Above a hemisphere the cap is not convex. In spherical coordinates the owner's unit vector has dot product $h$ with the ray $(-\sqrt{k}u,b)$. If **every** ray has $h>0$ and $b>wh$, so does every nonzero positive combination. Those combinations give the entire normal cone of the vertex of the hull. Since $w<0$ and $h$ is at most the length, every direction in the cone is strictly inside the cap. Just $h>0$ on all rays suffices to exclude the antipode and the far stationary points of edges. An uncertain ray disables both shortcuts.

**Error bound for the first reading.** Write $\epsilon=2^{-53}$, $M=\max(1,R/8)$, $\delta=4096\epsilon M$. This reading requires $-2^{32}\le k\le4$ and three computed stretches $\mu=\sqrt{1-k|p|^2/4}$ at least $2^{-10}$. Use the binary64 chart sites after admission: a squared length just over one within the reader's allowance is divided out once by its rounded length. At closure a nonpositive squared stretch denotes the far pole. Before this chart there is no recovery of a lost bit. The hull's rounded addresses $p/\mu$ are not the inputs of the sign.

1. Each chart component is at most $1+8\epsilon$ in magnitude. For negative curvature the squared stretch is a sum, so the relative error of the stretch is below $8\epsilon$. For positive curvature the same bound holds away from cancellation (squared stretch at least half). Below half the gap calculation retains the product residual and the subtraction residual of $1-x^2$ for the larger component. The fused subtraction of $y^2$ and the two additions cost at most $4\epsilon$ times the absolute gap plus $16\epsilon^2$. Thus the stretch costs at most $16\epsilon$ relatively: $1-k/4$ is then exact, a negative gap is at most a few roundings, and the squared stretch exceeds $2^{-21}$. The cosine costs less than $32\epsilon$ absolutely for positive curvature.
2. In the height difference $d$ the products and leading additions retain their residuals. Each sum rounds the addition of two tails and then of the leading residual, each of size at most $4\epsilon$ here. The two squared lengths, difference and final rounding cost at most $64\epsilon^2+2\epsilon|d|$. Use $\mu_j-\mu_i=-kd/[2(\mu_i+\mu_j)]$. The multiplier of the absolute error is at most $2^{30}$ below flat and $2^{11}$ above; the difference itself is at most $9M$. Allowing $32\epsilon$ relatively for the remaining operations and stretch errors costs less than $300\epsilon M$ absolutely. Forming $\mu_j(p_j-p_i)+(\mu_j-\mu_i)p_i$ adds less than $600\epsilon M$ (the first product is bounded by $18M$). Thus every leg component errs by less than $\delta/4$.
3. Let $S$ sum the six absolute computed leg components. Each minor errs by less than $E=\delta(S+\delta)$: the linear terms cost at most $\delta S/4$, the two quadratic ones $\delta^2/8$, and rounding the two products and subtraction costs below $64\epsilon M S$. Hence $16E$ covers the error in $h$ for positive curvature ($k\le4$, $|X_i|\le1$, $|C_i|\le1$), and $32E$ covers $b-wh$. Expanding each square with perturbation at most $E$ bounds the error in $Q$ by

   $$4E\big[R^2(|b|+E)+w^2(|u_x|+|u_y|+E)\big].$$

   The factor four covers the two linear terms per square, both horizontal quadratic errors, and rounding the expression and bounds: a minor is at most $18MS$, so even sixteen roundings of its magnitude cost below $E/8$. For gradual underflow add an absolute $2^{-1022}$ per operation. No product overflows: $M<2^{13}$, leg components are below $2^{18}$, and even the squared minors times $w^2$ are below $2^{140}$. Propagating one such loss through the stretch (gain below $2^{11}$), difference, minors and squares costs less than $2^{200}$ times the loss; even 1,024 of them are below $2^{-800}$. The smallest tested margin is at least of order $\delta^4$ (when $w$ is small, $R^2$ is not). These are absolute, not relative, sign bounds.

On uncertainty the [face reader](../../../src/experimental/fill/hull/face.rs) compares bounded expressions, then whole sums with the original square roots, growing the integer workspace as needed. Exact rim equality belongs; a zero branch sign gives the common root. This certifies membership, **not** last-bit rounding of the reported maximum.

**Proved — an empty cell is not a lost distance.** The division at admission can leave a binary64 site just outside the cap. If the site owns any point inside, it owns a shortest path from that point back to itself: moving a distance $s$ along the path shortens the distance to the owner by $s$ and the distance to each competitor by at most $s$. That path must cross the rim. So if the rim has no owned point and the exact sum of the two coordinate squares exceeds one, the clipped cell is empty. Give it zero and continue. This uses the absence of a rim candidate, not a small computed distance. An owned point on the rim, even a single tie, precludes this conclusion. A lost reach still stops the iterator. At closure there is no such exterior test.

<a id="what-the-mirrors-and-the-instruction-counter-saw"></a>

### What can a reflection check?

**Measured.** [The mirror replay](../../../src/experimental/fill/tests/referee/frames.rs) takes the independent referee's active cuts at a vertex, not the coordinates of a constructed corner. It checks both directions: each admitted pair must belong to a vertex and each vertex must have a pair. Coincident labels stand for the same cut. A vertex with more than two other cuts may have different triangulations; the tie column counts cells with such a match, not mistakes. Flat checks every lower face even when the opposite point would settle the maximum. Bent records the actual face choices and also checks for a nonempty rim. Both readers now check individual rim choices separately from that presence test.

Swapping axes and changing either sign gives eight frames. They preserve the complete system of inequalities, so one all-site answer serves all eight. On deals the referee [eliminates distant sites by a reach bound](../../../src/experimental/fill/tests/referee/cover.rs), not the reader's neighbour list. It judges flat dyadic coordinates exactly and bent **addresses** to the extent of the supplied two-float conversion, not an exact recovery of irrational addresses. Radius allowances are relative, in multiples of $2^{-53}$.

| input, with mirrors | cells | tied | wrong faces | wrong rim presence | over allowance | refused |
|---|---:|---:|---:|---:|---:|---:|
| 2,500 seeded crowded flat layouts, allowance 8 | 99,112 | 728 | 0 | — | 0 | 0 |
| strips, shared vertex and repeated site, 8 or 10 | 880 | 80 | 0 | 0 bent | 0 | 0 |
| ten deals, allowance 10 | 155,648 | 0 | 0 | 0 bent | 0 | 0 |

The deals use 4,096 sites at $-1,0,3$ (flat at zero) and 1,024 at $-64,-8,-0.01,0.01,1,2,3.9$. Run the generated cases with `cargo test --locked --offline --release --features experimental --lib referee::frames::mirrors -- --include-ignored --nocapture`. For the seeded trial alone, filter on `mirrors_of_crowded_cells`.

**Measured — which end of the cut.** A maximum alone cannot tell. For the sites $(\pm 1/2,0)$ either crossing $(0,\pm1)$ gives $\sqrt5/2$. The regression drops one of the two from the reported choices and checks that the comparison fails. The independent judge names each held crossing by the active site and the sign of $n_xY-n_yX$ for its horizontal cut normal $n$. A reflection reverses that sign. At a touch either name denotes the one point; at a shared end any of its active cuts may name it. The check works both ways, including ends not needed to read the maximum. It also checks the opposite point. For a central owner all rim distances tie, so it tests the axis selected by each reader, mapped back to the original frame.

The same replay checks the rim choices. Counts include all eight frames. Ends count incidences per owner, not distinct points across cells. A wrong choice means an owner with a missing or extra end or a different opposite decision. The regular bent deals use the two-float addresses above; this is not a test of that conversion on squeezed rows.

| input | cells | held ends | opposite held | wrong choices |
|---|---:|---:|---:|---:|
| seeded control | 99,112 | 182,640 | 9,246 | 0 |
| ten deals | 155,648 | 22,864 | 0 | 0 |
| strips and ties | 880 | 1,568 | 80 | 0 |
| equal ends and tangency | 48 | 80 | 8 | 0 |

**Regression checks, not a precision bound.** For [squeezed rows](../../../src/experimental/fill/tests/curved.rs), compare the owner’s reach with fixed values at each curvature. For [six crowded layouts](../../../src/experimental/fill/tests/bent_reference.rs), check that clipping an empty cell to zero never stops the reading and that distances agree across eight frames. Frame agreement cannot detect an error shared by all frames.

```sh
cargo test --release --features experimental --lib -- a_squeezed_cell_is_read_to_its_ends bent_reference::
```

## When do vectors miss the chord?

At curvature 2, use three disk addresses $(x,0.4)$. Start at the binary64 value of $x=0.3$ and take its immediate predecessor and successor. The middle site has just two other sites to check. Neither is missing.

For the middle cell, [`curved_radii`](../../../src/experimental/fill/curved.rs) returns `1.1851078628778142`, the chord obtained by checking every bisector and the rim at 1,400 decimal digits and rounding once. The [test-only vector calculation](../../../src/experimental/fill/curved/vectors.rs) overshoots by more than 5% even when it checks every candidate against both cuts. This rules out a skipped neighbour as the cause.

The [first test](../../../src/experimental/fill/tests/squeezed.rs#L160) checks the chord. The [second](../../../src/experimental/fill/tests/squeezed.rs#L185) checks the overshoot, also on a flat layout and on nine sites near two locations.

```sh
cargo test --locked --offline --features experimental --lib the_bent_reader_reads_squeezed_dots_to_their_chord
cargo test --locked --offline --features experimental --lib the_vector_comparison_misreads_squeezed_dots
```

To measure work on a regular layout, use the [cell reader probe](../../examples/README.md). It counts the whole process, including the cost of placing the sites. It does not measure the cost of resolving this crossing.

## Derivation and the vector trial

**Proved — corners.** The owner and two other dots $j$ and $l$ are equally far from the points of one line, $n_{ij}\cdot d=D_{ij}^2/2$ and $n_{il}\cdot d=D_{il}^2/2$. The differences add, $n_{il}=n_{ij}+n_{jl}$, so the plane that parts $j$ from $l$ holds the line too, at $n_{jl}\cdot d=D_{jl}^2/2+n_{jl}\cdot(H_j-H_i)$. Any two of the three planes give the line. For two of them, $n\cdot d=r$ and $n'\cdot d=r'$, put $v=n\times n'$: the line is $d_0+tv$, with $d_0=(r\,n'\times v+r'\,v\times n)/|v|^2$ its point nearest the owner. Write $Q(H)=C^2+k|X|^2$ and $B$ for its bilinear form. The surface is $Q=1$ and the owner lies on it, so the line meets it where

$$ Q(v)\,t^2+2B(H_i+d_0,v)\,t+2B(H_i,d_0)+Q(d_0)=0 . $$

When $k\le0$ a root with $C\le0$ lies on the other sheet and is discarded. Since $y(1+C)=|X|^2$, a point's height above the owner's is $y-y_i=(2X_i\cdot\Delta X+|\Delta X|^2-y_i\,\Delta C)/(1+C)$ for $C\ge0$, and it is $-\Delta C/k$ for $C<0$. Its squared chord is $|\Delta X|^2+k(y-y_i)^2$. Keep the part of the cell inside the rim.

**Proved — the rim and the interior of an edge.** On the rim $C=w=1-k/2$ and $|X|=R=\sqrt{1-k/4}$. From the owner that is $\Delta C=-k(1/2-y_i)$ and $|\Delta X|^2+2X_i\cdot\Delta X=(1/2-y_i)(2-k(1/2+y_i))$, both in terms of the height the owner has left to the rim. A cut $n=(b,t)$ with $n\cdot d\le r$ meets the rim's plane on the line $b\cdot\Delta X=r-t\,\Delta C$, and that line meets the circle at the roots of a quadratic in its parameter. With $b=0$ the plane misses or contains the entire rim. On a rim arc the farthest interior point, if present, is opposite $X_i$, because only $-2X\cdot X_i$ varies in the squared chord. If $X_i=0$ the arc is constant; an endpoint or one representative of an uncut rim suffices.

**Proved — the sphere's edges.** On the sphere ($k>0$), put $u=(\sqrt{k}X,C)$; $|u|=1$ and $D_i^2=2(1-u\cdot u_i)/k$. The interior maximum is at $-u_i$. On the great circle of a cut with normal $e=(b,\sqrt{k}\,t)$, the constrained maximum is **opposite the projection of the owner into that plane**: normalize $e\times(e\times u_i)$. If this vanishes the distance is constant along the edge. Endpoints alone do not suffice: two close sites on the closed sphere each own a hemisphere with no corners. Off the sphere there is no interior maximum: along a flat bisector squared distance is a convex quadratic; along a hyperbolic geodesic the distance cosine is a positive multiple of a shifted hyperbolic cosine. Thus the far rim point, the owner's antipode, the corners, the rim crossings of the cuts and their constrained maxima exhaust a nonempty cell, including its boundary.

**Proved — the hull's faces turn in the order of the cuts.** The reader's hull is grown over the addresses $q=p/\mu$, $\mu^2=1-ky/2$, lifted to $(q,|q|^2)=(2X,4y)/(2-ky)$. That is a projective image of the surface with a positive denominator on the disk and a positive determinant, so it has the faces of the hull of the surface's own points, turning the same way about each dot; where the denominator vanishes, at the far pole of the closed sphere, stands the hull's far dot. At dot $i$ let $e_j=(X_j-X_i,\,y_j-y_i)$ be its hull edges in the turn of its faces, and $R=\operatorname{diag}(1,1,-1)$. The cut is $n_{ij}=Re_j$ and its reach is $D_{ij}^2/2=g(e_j)$ with $g(e)=-Re\cdot H_i$, linear and positive on every edge. So each cut divided by its reach, its *coefficient* $Re_j/g(e_j)$, is $R$ applied to the point where the edge pierces the plane $g=1$. That plane cuts the cone of the hull at $i$ in a convex polygon whose boundary meets the edges in the turn of the faces (see [when two chains suffice](../../math/bend-motions.md#from-chords-to-cell-radii)), and $R$ has full rank, so the coefficients lie on the boundary of one convex polygon in that same cyclic order: no supporting rays split it into two chains, as they do for the normals projected into a chart's clipping plane. Every listed neighbour is on the boundary. An edge the hull draws across a flat face, of dots on one circle that holds no other, gives a coefficient on a side of the polygon between two corners, in order, not a corner.

This projective argument is for the **exact** addresses. In `Neighbours::bent` a conformal address is stored as the sum of two binary floats; the hull's predicates are exact for those sums, not for the preceding square root and division. For example take $(0,0),(1,0),(0,1),(1,1),(3,2)$ times $t=2^{-400}$. At curvature $+1$ or $-1$ the corrections to the disk coordinates are of order $t^3$, below the least subnormal even in the tail. Both stored hulls see the same square. In the exact image the first three sites are $(0,0),(b,0),(0,b)$; the fourth $(c,c)$ is outside their circle for $+1$ and inside for $-1$, since its circle residual is $2c(c-b)$. The fifth lies outside it in both cases. No test on the stored hull alone can decide which diagonal the true bend takes. This is a topology witness, not a measured large error in a radius.

**Proved — which supplied turns can be used.** At zero curvature the addresses are the original sites. Otherwise enclose the lifts $(\mu p,y)$ directly from the disk coordinates with outward-rounded arithmetic. For consecutive candidate rays the determinant of three lift differences from the owner has the sign of the turn of their section points: division by the three positive reaches preserves it, and the reflection $R$ fixes the orientation convention. To rule out a multiply wound polygon, take one section vertex as anchor. All rays from it to intermediate vertices must lie strictly in the wedge from its first to its last neighbour, and each consecutive pair must advance. These conditions put the rays in order in an angle less than $\pi$, so the polygon is simple. Strict outward turns at its interior vertices then give convexity. The reader uses the short walk only if all required signs exclude zero with the outward orientation. A zero-width face or uncertain sign on a bend therefore takes the every-cut path. This certifies the order of the **supplied** constraints. Neither sorting nor testing every supplied cut can recover a missing neighbour of the ideal hull; the radii remain experimental, not certified bounds for the ideal surface.

**Proved — where there is no such order.** A dot with one or two neighbours has no turn: dots on one line or one circle, whose lifts are flat, and sets of three or fewer. Dots at one place share one list and one cell. Distinct places whose addresses the hull cannot tell apart are joined after it is grown, to each other and to the dots about them, in no order; the hull marks its lists as unordered whenever it has joined any. In each of these the reader takes no order, offers the corners of every pair of cuts, and offers a point only if every cut keeps it. A cut that lies wholly beyond the rim is in the turn like any other.

**Proved — a cell's edges and sides, from the turn.** The cell's cone is $\{H:n_{ij}\cdot H\le0\}=R\,T^\circ$, the image of the polar of the hull's cone $T$ at $i$. Its sides are the cuts, in the turn; the edge between consecutive cuts $j$ and $j+1$ is the image of the outward normal of the face they bound, the ray $R(e_j\times e_{j+1})=n_{i,j+1}\times n_{ij}$. Their line passes through the lift's origin and meets the surface at most twice, a ray from the origin at most once, so the corner is the root with $H\cdot(n_{i,j+1}\times n_{ij})>0$: it is in the cell's cone by the turn alone and meets no cut. A side is the wedge of its plane between its two edges, narrower than a half-plane. A point of the plane is in it when the cuts before and after keep it and it lies along one of the two edges, $H\cdot v>0$ for one of them. Where the two edges differ the two cuts leave exactly the wedge, and every point of a wedge narrower than a half-plane lies along one of its rays. Where they are one ray, across a flat face, the two cuts leave that ray's whole line and the second condition leaves the ray. So two neighbours and two edges decide every point of a cut: its rim crossings and its far point on the sphere.

**Proved — the plane a neighbouring cut is tested by.** On cut $j$'s plane the owner and $j$ are equally far, so a point is nearer the owner than $l$ exactly when it is nearer $j$ than $l$: $n_{jl}\cdot d\le D_{jl}^2/2+n_{jl}\cdot(H_j-H_i)$. The unscaled normals satisfy $n_{il}-n_{ij}=n_{jl}$. Thus the size of the difference relative to $n_{il}$ is $\|n_{jl}\|_\infty/\|n_{il}\|_\infty$, not the ratio of disk address spacings. When the numerator is smaller, the reader uses the plane between $j$ and $l$ directly; it does not infer that plane from two nearly identical cuts. This avoids one source of cancellation, not all error in their intersection.

**Measured — near the closing pole.** Place sixteen dots on the rim circle, with the binary coordinates in `closing_ring_and_golden_interior`, then fifty golden dots and the centre. At curvature four the corner farthest from site 11 is shared with sites 6 and 64. An independent enumeration of all spherical bisector intersections at 72 and 125 decimal digits gives radius 0.11593174381031342249604999540318. Sites 11 and 6 are 1.63 apart in disk coordinates (largest component), yet their chord is only $6.46\times10^{-9}$; each has chord about 0.173 to site 64. Choosing planes by disk spacing lost the angle between the long cuts. Choosing them by the unscaled lift difference gives the independent reach within the replay's stated share, with or without face order. The existing reader already had the correct corner.

**Proved — what a small determinant says about the order.** The two-neighbour test needs the cyclic order of the true cuts. With one cut out of place, a third cut may exclude a point that both tested neighbours keep. The turn of three coefficients has sign given by $\det(a,b,c)=a\cdot((b-a)\times(c-a))$. A small determinant need not mean the rounded coefficients have lost that sign. For example, on the plane with last coordinate $-1$, take $a=(2,2,-1)$, $b=(2+s,2,-1)$ and $c=(2,2+s,-1)$ with $s=2^{-30}$. All three are exact in binary64. Expanding the unsigned area factor as $(2+s)^2-4-4s$ gives zero in binary64; subtracting the coordinates first gives $\det(a,b,c)=-s^2=-2^{-60}$ exactly. The loss in the expansion is in evaluating the determinant, not in its inputs.

An exact determinant of rounded coefficients would settle *their* turn, not the turn before rounding. The reader instead checks the hull's proposed turn as above. Its subsequent corner and membership calculations are rounded, not certified: a cut keeps $d$ when $n\cdot d-r\le64\epsilon(|n|_1|d|_1+r)$, and the rim keeps a height at most $128\epsilon$ past it. Where two cuts are nearly parallel their corner moves far for a small change of either, and no test here bounds that.

**Proved — why every point is an offset from the owner.** Measured from the common origin, the corners of a cell of width $r$ are rays within $r/|H|$ of the owner's, and the test $n\cdot H\le0$ is rounded at $\epsilon|n||H|$: a point is placed to $\epsilon|H|$ whatever the cell's size, and a cell loses the digits between its own width and the lift's. Measured from the owner, $d$ and $D^2/2$ are of the cell's own size, and the same test is rounded at $\epsilon|n||d|$. The corner's quadratic keeps this: its constant term is small with $d_0$, and its small root is that term over a sum, never a difference. Of the three planes through a corner's line, the two whose pairs of dots are closest are used. With each vector divided by its pair's separation $s$, $s_{il}\hat n_{il}=s_{ij}\hat n_{ij}+s_{jl}\hat n_{jl}$: the plane of the longest pair follows from the other two with weights at most one, whereas the plane of a short pair recovered from two long ones has their rounding multiplied by the ratio of the separations.

**Proved — cost.** In turn, a cell of $d$ neighbours takes one pair of corners per cut, two tests for each point of a cut, and $d$ tests for the far rim point and the owner's antipode: $O(d)$ operations and $O(d)$ reusable space. Meeting every cut, as the reader does where there is no turn, it tries $d(d-1)/2$ pairs of cuts against $d$ cuts, $O(d^3)$. The viewing surface is never flattened, clipped against a cube, or rejected for exceeding a tangent distance.

**Where the comparisons agree.** On [gathered sites](../../../src/experimental/fill/tests/gathered.rs#L383) the vector test compares the ordered walk with the flat disk reader at zero curvature and with the all-cuts calculation at $-100,-1,2,4$. The relative tolerance is $5\times10^{-10}$. Agreement between two orders does not check their shared intersection arithmetic.

For a separate check, the [five-site example](../../../src/experimental/fill/tests/curved.rs#L353) at curvature $-100$ puts the far point of site 1 on the rim, on its bisector with site 0. The test checks the converted chart against a chord calculated at 80 decimal digits, then compares the hull and vector answers with that chart.

**Proved — a limit of the common frame.** On a spreading disk $w^2-(-k)R^2=1$. Its rim's vertical separation from the asymptotic cone is $1/(w+\sqrt{-k}R)$. If subtracting that gap leaves the same floating-point $w$, the representation no longer separates the two there; the experiment declines the reading rather than reporting a spurious radius. With the pole and $(1/4,0)$ both true reaches are one. A difference computed from the original addresses preserves more information than subtracting rounded lifts, but cannot certify a near-parallel crossing or restore a neighbour absent from the hull.

The [pole-pair test](../../../src/experimental/fill/tests/curved.rs#L499) checks a vector error below $10^{-10}$ at curvature $-10^5$ and a refusal at $-10^{200}$ and the most negative finite binary64 value.

```sh
cargo test --locked --offline --features experimental --lib lifted_vectors_read_gathered_dots_in_hull_order
cargo test --locked --offline --features experimental --lib close_neighbours_meet_the_spreading_rim_at_their_bisector
cargo test --locked --offline --features experimental --lib lifted_bisectors_read_the_interior_of_an_edge_and_refuse_a_lost_sheet
```

## Does the null lift save digits in a solid ball?

**Proved.** It is the choice of origin that helps. In the
[conformal chart](../../../examples/pump_entry/salem/conformal_chart.rs)
the square of $(x,u,v)$ is $x\cdot x-uv$. The last two coordinate directions
are null, as is $P(x)=(x,1,x\cdot x)$. Polarizing the square gives

$$
-2 P(p)\cdot P(q)=(p\cdot p+q\cdot q)-2p\cdot q
                 =(p-q)\cdot(p-q).
$$

Write both points as $(x-o)/h$ and multiply the answer by $h^2$.
With $o=p$ the lifted calculation *is* the direct one: only the square
of the difference survives. No extra coordinates need storing. With a
distant origin the lift subtracts terms of the size of the squared
distance to the origin to find a squared separation. Halving the separation
at fixed range can thus cost two more bits. Changing scale alone by a power
of two cannot recover them: it shifts exponents without changing significands
while the nonzero results stay finite and normal.

**Measured — nearest neighbours.** Take the crystal in the unit ball.
For each of 4096 indices $\lfloor iN/4096\rfloor$, starting at zero, keep
the pair selected by the [ball survey](../../../src/experimental/fill/tests/bands.rs).
Use those same binary64 coordinates throughout. The patch origin is the
grid point nearest the first site, rounding halfway away from zero; the
grid step $h$ is 1/32 at 100,000 and 1/64 at 1,048,576. It need not be a site.

Error is the largest relative difference from the exact squared distance
rounded once. For the sphere about the first site take the correctly
rounded distance and its two adjacent floats as radii. Compare the computed
squared distance minus the rounded square of each radius with the **exact
sign** for the stored inputs. Of 12,288 trials per row none was an exact
tie. *Reversed* means the opposite strict sign, *lost* a false tie.
These are deliberately close calls, not typical queries.

| Dots | Calculation | Worst error | Reversed | Lost |
| ---: | --- | ---: | ---: | ---: |
| 100,000 | direct | 2.22e−16 | 76 | 1977 |
| | lifted | 5.62e−13 | 6100 | 18 |
| | patch direct | 4.06e−16 | 85 | 1974 |
| | patch lifted | 7.73e−16 | 419 | 1913 |
| 1,048,576 | direct | 2.59e−16 | 203 | 2151 |
| | lifted | 2.20e−12 | 6168 | 4 |
| | patch direct | 3.63e−16 | 206 | 2155 |
| | patch lifted | 9.00e−16 | 1078 | 2008 |

**Measured — the first loss.** Repeat one patch for $k=5$ through $60$.
Put $t=2^{-k}$, $h=8t$ and $p=(5/8,3/8,1/4)+t(1,2,3)$.
Form each endpoint directly from the base, adding one of $(1,0,0)$,
$(1,2,2)$, $(3,4,0)$ or $(-2,3,-6)$ to the integer offset before scaling.
The four distances are $t,3t,5t,7t$ before rounding. Here are the world
lift's results, excluding pairs already stored together.

| $k$ | Pairs merged | Worst error | Nonpositive squares | Reversed | Exact ties broken |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 5–26 | 0 | 0 | 0 | 0 | 0/4 |
| 27 | 0 | 5 | 1 | 4 | 4/4 |
| 28 | 0 | 15 | 1 | 4 | 4/4 |
| 35 | 0 | 1 | 4 | 4 | 4/4 |
| 53 | 0 | 1.80e16 | 4 | 4 | 4/4 |
| 54 | 0 | 2.25e15 | 2 | 7 | 1/1 |
| 55 | 1 | 7.21e16 | 2 | 4 | 1/1 |
| 58–60 | 4 | — | — | — | — |

No strict sign was lost to a tie by that lift in the rows shown.
Both direct calculations and the patch lift gave zero distance error
and no sign mistakes there except one false tie each at 55. At 54
the input itself first changes: $5/8+t$ rounds to $5/8$. Computing in a
patch **after** that rounding cannot bring the original points back.

Keep direct differences. Where a sphere decision must be certified, a
small distance error is not a certificate: compare exactly when the sign
is in doubt. The [replay](../../../src/experimental/fill/tests/referee/lift.rs)
uses the cell referee's whole numbers in units of $2^{-128}$ for each
length and checks the signs before rounding. Run
`cargo test --release --features experimental --lib referee::lift:: -- --include-ignored --nocapture`.
No change of frame here moves a centre or improves the cover.
