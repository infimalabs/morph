# A ball laid on cube faces: a hole bound at every count

**Decision: keep the shipped plastic ball's axis layout.** Laying its two turns on cube faces changes the chart, not the order or radii. It fixes one problem: for the **irrational steps**, the largest hole is proved to be at most 62.6 spacings at every count (70.1 for the band). That proof does not cover the stored rotation words. For the **stored words**, the [whole-ball comparison below](#over-the-whole-ball-which-layout-has-the-smaller-largest-hole-and-the-larger-closest-pair) measured nine counts: the axis kept its closest pair farther apart than either cube layout at all nine, and had a smaller largest hole than the plain cube layout at seven. The patches remain an alternative when a hole bound matters more than pair separation; no layout is proved best on both measures. For the axis layout's pole measurements, see [cover readings](cover-readings.md#why-the-plastic-balls-largest-hole-grows-in-spacings).

## Does laying the two turns on patches bound the largest hole at every count?

**Construction.** This layout keeps the plastic pair, the order and the cube-root radius, and changes only the chart. Split the square of the two shares $(u,v)$ into three columns and two rows. Column $\lfloor 3u\rfloor$ names an axis and row $\lfloor 2v\rfloor$ its sign. Each $1/3\times1/2$ rectangle is scaled by 6 and 4 onto the square $[-1,1]^2$ of that face of the cube. The square is then laid on the sphere by the equal-area map of Roşca and Plonka (cited: D. Roşca and G. Plonka, “Uniform spherical grids via equal area projection from the cube to the sphere”, *J. Comput. Appl. Math.* 236 (2011) 1033–1041). In face coordinates with $|b|\le a$, put $w=\pi b/(12a)$. The map sends $(a,b)$ to the Lambert azimuthal disk point $T(a,b)=a\,G(w)$, where
$$G(w)=\frac{2^{1/4}}{\sqrt{\sqrt2-\cos w}}\bigl(\sqrt2\cos w-1,\ \sqrt2\sin w\bigr),$$
and then onto the sphere by the inverse Lambert map. The other three triangles of the face follow by symmetry. The map keeps area (cited). Since the face has area 4 and a sixth of the sphere has area $2\pi/3$, its area element is the constant $\pi/6$. A default test checks two things at points of the face square: every edge of every face meets a point of another face to within $10^{-12}$, and the area element is $\pi/6$ to within $10^{-5}$.

**Proved by outward-rounded enclosure.** Over each whole face the face map stretches a length at most $K=1.0172$ and shrinks one at most by $6K/\pi\le1.9426$. The differential of $T$ has columns $G-wG'$ and $(\pi/12)G'$, which depend on $w\in[-\pi/12,\pi/12]$ alone. With $q=\sqrt2-\cos w$ and $s=\sin w$ they satisfy, exactly:
- $|G|^2=4-\sqrt2/q$;
- $G\cdot G'=\sqrt2 s/(2q^2)$;
- $|G'|^2=\sqrt2\,(2/q-\sqrt2s^2/(2q^2)-s^2/(4q^3))$;
- $\det(G,G')=2$, so $\det T'=\pi/6$ everywhere.

Both squared lengths are even in $w$. The [enclosure test](../../../tests/motions/patch_factor.rs) covers $[0,\pi/12]$ with 4,000 intervals. It bounds sine and cosine by alternating Taylor sums and $\pi$, $\sqrt2$ and the other roots by rational ends. It evaluates the squared Frobenius norm in interval arithmetic on a grid of $10^{-14}$, rounding every end outward, and gets below 1.15193. With the determinant fixed, the largest singular value squared is below 0.81592. The pieces include the triangle seams, at $w=\pm\pi/12$. $T$ is continuous at the face centre, where it shrinks to the point $a=0$. A segment through either is therefore still bounded piece by piece. The inverse Lambert map has singular values $1/\cos(\theta/2)$ and $\cos(\theta/2)$ at polar angle $\theta$, and on a face $\cos\theta\ge1/\sqrt3$. The product of the two largest gives $K$. Because the area element is the constant $\pi/6$, the smallest singular value is at least $\pi/(6K)$. Faces are convex in the plane and geodesically convex on the sphere, so the two bounds hold for distances along segments and arcs within a face.

**Proved — a factor at every count, for the irrational steps $\alpha=1/\rho$, $\beta=1/\rho^2$.** The bound applies to the largest hole of the whole ball, at every count:

1. *The pair is badly approximable, with an explicit constant.* $1,\alpha,\beta$ is a basis of $\mathbb Z[\rho]$, since $\alpha=\rho^2-1$ and $\beta=-\rho^2+\rho+1$. Take the inverse different $M^*=\mathbb Z[\rho]/f'(\rho)$, where $|N(f'(\rho))|=23$. The map $\mu\mapsto(\operatorname{Tr}\mu,\operatorname{Tr}\mu\alpha,\operatorname{Tr}\mu\beta)$ is a bijection of $M^*$ onto $\mathbb Z^3$, and every nonzero $\mu$ has $|N(\mu)|\ge1/23$. For $(n,p,q)$ the image of $\mu$, the misses $n\alpha-p$ and $n\beta-q$ are $2\operatorname{Re}(\mu'(\alpha-\alpha'))$ and $2\operatorname{Re}(\mu'(\beta-\beta'))$, where $\mu'$ is a complex conjugate. Inverting this real-linear map gives $|\mu'|\le A\,m$, where $m$ is the larger miss and $A\le0.53762$. The test encloses $A$ from the smallest singular value of the map, using a rational bracket of $\rho$. With $n=\mu+2\operatorname{Re}\mu'$ and $m\le1/2$, the norm bound gives $m\ge c\,n^{-1/2}$ for $n\ge1$, with $c=1/(A\sqrt{23(1+A)})\ge0.31278$. Measured as a check: over $n<3\times10^6$ the least $m\sqrt n$ is 0.4145, at $n=31572$.
2. *Every square box is filled by a short enough run.* Let $\kappa=27/c^4\le2821$, at the enclosed lower end of $c$. For $\sigma\le1$, any run of at least $\kappa/\sigma^2+2$ consecutive indices puts the shares of one index in every square box of side $\sigma$ on the torus of shares. Scale the lattice of $(n,n\alpha-p,n\beta-q)$ so that the run and the box become the cube $[-1,1]^3$. Step 1 bounds its first minimum below by $(8c^2/\kappa)^{1/3}$. Minkowski's second theorem gives $\lambda_1\lambda_2\lambda_3\le 8/\kappa$. Jarník's inequality, that the covering radius is at most $\frac12(\lambda_1+\lambda_2+\lambda_3)$, then bounds that radius by $3/(\kappa^{1/3}c^{4/3})=1$. Both theorems are cited from P. M. Gruber and C. G. Lekkerkerker, *Geometry of Numbers* (2nd ed., 1987).
3. *Assembling.* Work at one count $N$ in the coordinates of the unit ball: $X$, $r$, $\delta$ and the radii $r_i=((i+1/2)/N)^{1/3}$ are unit-ball lengths, and $\delta=ts$ is $t$ spacings. As $N$ grows a dot's direction stays put, while its radius in these coordinates shrinks; in spacing units its radius is fixed. Take a point $X$ of the ball at radius $r$ and direction $P$.
   - If $r<\delta$, dot 0 lies within $\delta+s$ of $X$.
   - Otherwise the indices whose radius lies in $[r-\delta,r]$ form a run of at least $Nr^2\delta-1$, since $r^3-(r-\delta)^3\ge r^2\delta$. By step 2 that run fills every box of side $\sigma$ with $\sigma^2=\kappa/(Nr^2\delta-3)$, in particular one inside $P$'s rectangle that holds $P$'s shares. Since $r\ge\delta$ and $N\delta^3=4\pi t^3/3$, $\sigma\le\sqrt{\kappa/(4\pi t^3/3-3)}\le0.2729$ at the $t$ below, so the box fits in a $1/3\times1/2$ rectangle. The face box measures $6\sigma\times4\sigma$, so the dot's direction $Q$ lies within $2\sqrt{13}K\sigma$ of $P$. The exact split $\lVert X-Y\rVert^2=(r-r_i)^2+r r_i\lVert P-Q\rVert^2$ gives $\lVert X-Y\rVert\le\delta+r\lVert P-Q\rVert\le\delta+2\sqrt{13}K\sqrt{\kappa/(N\delta-3/\delta^2)}$.
   - With $Ns^3=4\pi/3$, the hole in spacings is at most $t+2\sqrt{13}K\sqrt{\kappa/(4\pi t/3-3/t^2)}$, which no longer depends on $N$. At $t=20.84$ the test encloses this below 62.536, stated as **62.6**. When $s>1/t$ the ball's diameter 2 is already below $2ts$.
   - The seams cost nothing here, because each box is chosen inside its own rectangle.

The factor 62.6 is loose: it multiplies four worst cases that need not meet. The table below reads at most 1.35. The proof covers the irrational steps. The replay reads the shipped words; [cover readings](cover-readings.md#which-polar-gaps-change-when-the-rotation-words-are-replaced-by-their-irrational-steps) shows where words and irrational steps separate at the poles. Enclosure replay: `cargo test --release --features experimental --test bend_motions patch_factor_enclosures -- --nocapture`. It fails if any stated figure lies inside its enclosure rather than beyond it.

**Why the layout around an axis gets no such factor from this argument.** *Proved:* the axis chart takes a share box of side $\sigma$ at polar angle $\theta$ to extents $2\pi\sigma\sin\theta$ along the parallel and $2\sigma/\sin\theta$ along the meridian. The ratio of its stretches, $\pi\sin^2\theta$, goes to 0 at the poles. Step 3 above therefore asks the pair to fill boxes of every aspect, not just squares. *Cited:* for any two numbers $\alpha,\beta$ of one cubic field with $1,\alpha,\beta$ independent over the rationals, $n\lVert n\alpha\rVert\lVert n\beta\rVert$ comes arbitrarily close to zero (J. W. S. Cassels and H. P. F. Swinnerton-Dyer, *Phil. Trans. R. Soc. A* 248 (1955) 73–96). *Proved from that:* by Minkowski's second theorem and the covering radius being at least $\lambda_3/2$, there are runs and boxes of some aspect that hold no index while the run length times the box area is as large a multiple of 1 as asked. *Not proved:* that such an empty box falls where the chart has its aspect, so that the axis layout's holes grow without bound. At a pole itself the height share alone matters. [Cover readings](cover-readings.md#which-counts-actually-leave-the-axis-empty) bounds the pole hole there by the ratio of consecutive convergent denominators of the height step, and unbounded ratios are necessary but not sufficient for unbounded holes. Whether $1/\rho^2$ has bounded partial quotients is open, as it is for every known real algebraic number of degree at least 3 (cited: J. Shallit, “Real numbers with bounded partial quotients: a survey”, *Enseign. Math.* 38 (1992) 151–187). So the axis layout has no proved factor, and the patch layout's factor does not depend on that open question.

**Measured.** Holes are read as in the [pole table](cover-readings.md#why-the-plastic-balls-largest-hole-grows-in-spacings), whose axis readings the north and south columns repeat. The centre ranges over the surface within three spacings, along the surface, of each place:
- the north and south poles, which are face centres for the patches;
- the midpoint $(1,1,0)/\sqrt2$ of the seam between the $+x$ and $+y$ faces;
- the corner $(1,1,1)/\sqrt3$, where three faces meet.

Both layouts are read at the same places. Each entry is the largest nearest-site distance in spacings, at most 0.01 spacing below the cap maximum before rounding to two decimals. The last two columns give the closest pair among dots within seven spacings of the seam midpoint. At every sampled count the patch layout's closest pair there lies across the seam.

| $e$ | North patch / axis | South patch / axis | Seam patch / axis | Corner patch / axis | Closest pair at seam patch / axis |
|---:|---:|---:|---:|---:|---:|
| 18 | 1.08 / 1.07 | 1.08 / 1.06 | 1.18 / 1.10 | 1.07 / 1.07 | 0.47 / 0.75 |
| 20 | 1.08 / 1.41 | 1.07 / 1.42 | 1.28 / 1.13 | 1.35 / 1.09 | 0.31 / 0.70 |
| 22 | 1.05 / 1.52 | 1.04 / 1.49 | 1.04 / 1.11 | 1.10 / 1.07 | 0.40 / 0.79 |
| 24 | 1.03 / 2.23 | 1.03 / 2.23 | 1.14 / 1.08 | 1.04 / 1.05 | 0.25 / 0.84 |
| 25.5 | 1.07 / 2.62 | 1.06 / 2.62 | 1.15 / 1.08 | 1.22 / 1.08 | 0.21 / 0.67 |
| 28 | 0.99 / 2.56 | 1.05 / 1.76 | 1.09 / 1.15 | 1.26 / 1.09 | 0.31 / 0.85 |
| 29.5 | 1.05 / 3.02 | 1.03 / 1.67 | 1.05 / 1.05 | 1.11 / 1.03 | 0.31 / 0.94 |
| 30 | 0.99 / 2.62 | 1.01 / 2.02 | 1.02 / 1.01 | 1.10 / 1.00 | 0.43 / 0.83 |
| 32 | 1.06 / 1.82 | 1.03 / 1.84 | 1.06 / 1.11 | 1.18 / 1.04 | 0.38 / 0.65 |
| 34 | 1.07 / 2.35 | 1.06 / 2.39 | 1.10 / 1.15 | 1.15 / 1.10 | 0.31 / 0.92 |
| 36 | 1.00 / 1.63 | 1.04 / 1.65 | 1.01 / 0.98 | 1.18 / 1.04 | 0.23 / 0.71 |
| 38 | 1.00 / 1.18 | 1.02 / 1.79 | 1.05 / 1.16 | 1.03 / 1.05 | 0.41 / 0.70 |
| 40 | 1.05 / 1.28 | 1.10 / 1.27 | 1.18 / 1.12 | 1.14 / 1.10 | 0.36 / 0.97 |
| 42 | 1.10 / 1.14 | 1.03 / 1.16 | 1.08 / 1.03 | 1.22 / 1.07 | 0.39 / 0.67 |
| 44 | 1.04 / 1.03 | 1.05 / 1.17 | 1.13 / 1.16 | 1.15 / 1.08 | 0.28 / 0.79 |

At the sampled counts the patches remove the pole excess: their poles stay within 0.99–1.10 where the axis reaches 3.02. At the seam and the corner the patches read up to 1.28 and 1.35, against 1.16 and 1.10 for the axis at the same places. The closest pair across the seam is 0.21–0.47 spacings, against 0.65–0.97 near the same point for the axis layout. The hole proof says nothing about closest pairs: dots of two patches meet unrelated, so no bound below is claimed. These are sampled places and counts, not whole-ball readings, and no figure is a target. The shipped pattern is unchanged.

Replay: `cargo test --release --features experimental --test bend_motions patch_and_axis_holes -- --ignored --nocapture`. The [replay](../../../tests/motions/patch_holes.rs) skips through the outer shell by modular returns of the second share, as the [pole replay](../../../tests/motions/polar_holes.rs) does. For the patches it screens by a share box around each face's preimage of the place. A dot within the reach has its direction within twice the reach. The inverse face map stretches that arc by at most 1.9426, from the enclosure above, and the replay screens with 2. For the axis it screens by the height window the reach allows. The sector bisection and its omitted-site check are those of the pole replay.

`faces_meet_along_every_seam_and_keep_area`, a default test beside the replay, checks that every edge point of each face meets a point of another face and that the face map's area element is $\pi/6$.

## Over the whole ball, which layout has the smaller largest hole and the larger closest pair?

**Measured: at the counts read, neither layout wins both. The axis layout has the larger closest pair at every count, and the smaller largest hole at seven of nine.** Each count is $2^e$ for $e=12,\dots,20$. Holes and pairs are read over the whole ball, with the same shares for both layouts, in spacings $s=(4\pi/(3N))^{1/3}$. The library's ball reader gives the largest hole, and its winning cell is checked as in the plastic ball's hole replay. At $2^{18}$ and $2^{20}$ the axis readings repeat that replay's 1.126 and 1.423. The closest pair is read by a grid of cells two spacings wide, and the replay asserts that the pair it finds is nearer than that. *Where* gives depth below the sphere, then arcs along the sphere to the nearest pole of the axis, seam of the cube and corner of the cube, all in spacings. A corner within one spacing is named in place of its seams; otherwise only the nearest place is named.

| $e$ | Patch hole | Where | Axis hole | Where | Patch closest pair | Axis closest pair |
|---:|---:|:---|---:|:---|---:|---:|
| 12 | 1.220 | surface, 0.04 from a seam | **1.125** | 8.3 deep, on the axis | 0.174 | **0.532** |
| 13 | 1.272 | surface, 0.12 from a seam | **1.125** | 10.8 deep, on the axis | 0.174 | **0.532** |
| 14 | 1.262 | surface, 0.12 from a seam | **1.125** | surface, 5.3 from a pole | 0.174 | **0.532** |
| 15 | 1.259 | surface, 0.51 from a corner | **1.188** | surface, 2.5 from a pole | 0.174 | **0.532** |
| 16 | **1.227** | surface, 0.35 from a seam | 1.232 | surface, 4.2 from a pole | 0.174 | **0.532** |
| 17 | 1.263 | surface, 0.08 from a seam | **1.176** | surface, 4.8 from a pole | 0.108 | **0.532** |
| 18 | 1.235 | surface, 0.11 from a seam | **1.126** | surface, 11.1 from a pole | 0.108 | **0.532** |
| 19 | 1.294 | surface, 0.13 from a seam | **1.272** | surface, 1.2 from a pole | 0.108 | **0.413** |
| 20 | **1.351** | surface, 0.78 from a corner | 1.423 | surface, 1.4 from a pole | 0.101 | **0.321** |

Every measured patch closest pair joins two faces. Its midpoint is within 0.18 spacings of a seam in direction, at a depth of 0.6 to 19.8 spacings. Site $i$ sits at a fixed place in spacing units whatever the count (proved in cover readings), so a pair once present keeps its distance in spacings, which is why one figure repeats. Every measured axis closest pair has its midpoint within 2.1 spacings of the axis direction. Through $2^{18}$ it is one pair, 2.8–32.6 spacings deep; at $2^{19}$ and $2^{20}$ it sits near the surface by a pole. The plain patch layout's largest hole was centred on the surface at all nine counts, near a seam or corner, not necessarily on one. At $2^{12}$, for example, its centre was 0.04 spacings from a seam; at $2^{20}$ it was 0.78 from a corner. The axis layout's largest hole was centred on the axis inside the ball at $2^{12}$ and $2^{13}$, and on the surface near a pole at the remaining counts.

These are nine counts, not a trend. The pole table in cover readings finds axis holes up to 3.02 spacings near a pole at much larger counts. Those local measurements with stored words and the all-count patch bound for irrational steps do not order the two layouts at unmeasured counts.

Replay: `cargo test --release --features experimental --test bend_motions patch_and_axis_whole_ball -- --ignored --nocapture`.

## Does continuing the shares across four seams lift the closest pair?

**Construction.** The band layout cuts the share square differently. Below $v=2/3$, four $1/4\times2/3$ rectangles run along a band of four faces about the second axis. Each is scaled by 8 and 3 onto its face square, and each face's frame is turned so that its far edge is the next face's near edge at the same second coordinate. Across those four seams, shares that are neighbours on the torus stay neighbours on the sphere. Above $v=2/3$, two $1/2\times1/3$ rectangles, scaled by 4 and 6, give the two faces on the axis. Their eight seams stay unrelated, as all twelve are in the plain layout. A default test checks the six faces and the four continued seams to within $10^{-15}$.

**Proved by the same enclosure: the band layout keeps a hole bound at every count for the irrational steps, with a larger factor.** In step 3 the box must now fit the narrower side, $1/4$. Its face box measures $8\sigma\times3\sigma$ on the band and $4\sigma\times6\sigma$ on the caps, with diagonal at most $\sqrt{73}\,\sigma$. At $t=23.35$ the enclosure test gets $\sigma\le0.2301<1/4$ and a factor below 70.022, stated as **70.1**.

**Measured: the band lifts its closest pair above the plain layout's at five of nine counts, not at every count.** The counts, readers and spacings are those of the table above. Every band closest pair lies on a cap seam. Across the four continued seams the closest pair reads 0.647 at every count.

| $e$ | Plain hole | Band hole | Plain closest pair | Band closest pair | Band, across cap seams | Band, across band seams |
|---:|---:|---:|---:|---:|---:|---:|
| 12 | 1.220 | **1.193** | 0.174 | **0.271** | 0.271 | 0.647 |
| 13 | 1.272 | **1.267** | 0.174 | **0.218** | 0.218 | 0.647 |
| 14 | 1.262 | **1.207** | 0.174 | **0.218** | 0.218 | 0.647 |
| 15 | **1.259** | 1.313 | 0.174 | **0.199** | 0.199 | 0.647 |
| 16 | 1.227 | **1.216** | **0.174** | 0.137 | 0.137 | 0.647 |
| 17 | 1.263 | **1.195** | 0.108 | **0.137** | 0.137 | 0.647 |
| 18 | **1.235** | 1.319 | **0.108** | 0.098 | 0.098 | 0.647 |
| 19 | 1.294 | **1.199** | **0.108** | 0.098 | 0.098 | 0.647 |
| 20 | 1.351 | **1.260** | **0.101** | 0.098 | 0.098 | 0.647 |

The band's largest hole is smaller than the plain layout's at seven of nine counts. At eight of the nine counts it lies within 0.3 spacings of a seam; at $2^{14}$ it lies 1.5 spacings from one. Continued seams repair what they touch, but the eight unrelated cap seams keep the whole-ball closest pair near a tenth of a spacing. That is still below the axis layout at every count read.

Replay: `cargo test --release --features experimental --test bend_motions band_and_patch_whole_ball -- --ignored --nocapture`.

**Proved: no cut of the share torus continues all twelve seams.** Suppose the torus is cut into six closed pieces with disjoint interiors, each laid on one face by a homeomorphism of the closed face. Suppose also that at every seam the two faces read the same torus point at each point of the seam. Then reading the torus back from the sphere gives a well-defined continuous map $f:S^2\to T^2$; at a corner the three faces agree by continuity along its seams. Off the eight corners $f$ is a local homeomorphism. Inside a face this is immediate. At a seam the two pieces are bounded by the same arc and have disjoint interiors, so they lie on opposite sides of it and together cover a neighbourhood. The sphere is simply connected, so $f$ lifts through the plane to a continuous $g:S^2\to\mathbb R^2$, and $g$ is open off the corners. Its image $K$ is compact, with nonempty interior. A point $g(y)$ with $y$ not a corner is interior to $K$, so the boundary of $K$ lies in the images of the eight corners and is finite. But then the plane minus that finite set, which is connected, would split into the interior of $K$ and the outside of $K$, both open and nonempty. So at least one seam, or part of one, must stay unrelated. The argument uses only continuity, not translations or the face map: no reading of the share torus from the sphere is continuous everywhere and a local homeomorphism off finitely many points. The axis layout's reading is undefined at the poles, where a whole circle of the torus collapses; the cube-face layouts leave unrelated seams.

**Proved under the same closed-face assumption: at least two distinct cube edges must have unrelated readings somewhere along them.** Suppose just one edge fails. Its two sides trace embedded closed arcs $A$ and $B$ on the torus, since each face is embedded up to its boundary. At each endpoint the third face joins the two readings by the other two seams, so corresponding endpoints agree.

Take a point of $A$ that is not the image of a cube vertex. It is on the boundary of its face piece. Approach it from outside that piece: the other five closed pieces cover those approaching points, so one of them contains the limit. The limit cannot lie in another face interior, or on a continued seam: either already fills a neighbourhood, leaving no room for the interior of the first face without overlap. It must therefore lie on $B$. The omitted vertex images are finite and $B$ is closed, so $A\subseteq B$. Reversing the roles gives $A=B$.

The two sides thus differ only in how they parameterize one arc. Reparameterize the exceptional edge on one face to match the other side and leave its other three edges fixed. The endpoints agree, so this is a homeomorphism of the square boundary; extend it along rays from the face centre. The six face images have not changed, but now all twelve seams agree, contradicting the preceding proof. Cutting the sphere along one edge does give a disk; laying that disk on a square does **not** keep all six closed faces embedded after opposite square sides are identified.

This lower bound neither constructs a layout with exactly two unrelated seams nor bounds their total length. It does not show that the band's eight are necessary.
