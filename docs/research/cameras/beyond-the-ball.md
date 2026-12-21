# Where the cubic lives beyond the ball

A rectangular box can **select the cubic by a local change of shape**. A cube, a tetrahedron and an ellipsoid can **carry the same statistical channel** as the ball. The first statement determines a scale from a specified geometric operation. The second transports an operation whose shares have already been chosen. They have different experimental tests.

## A slab that selects the cubic

Take an ordered box with positive side lengths $(a,b,c)$. Extend its first side by $qb$, keeping its $b\times c$ cross-section fixed, and cycle the axis labels. The result has ordered lengths $(b,c,a+qb)$. For $q<0$ this removes material and requires $a+qb>0$. Requiring the resulting box to be similar with scale $r>0$ gives

$$b=ra,\qquad c=r^2a,\qquad a+qb=r^3a.$$

Consequently $r^3=1+qr$. Conversely its unique positive root yields the exact box $(1,r,r^2)$, including a positive final side for each negative charge. For $q=1$ the block is van der Laan's $1:\rho:\rho^2$, where $\rho^3=1+\rho$. The charged slab operation extends that example. At $q=2$ the box is golden in three dimensions. The two-dimensional rule $(a,b)\mapsto(b,a+b)$ instead appends a square and selects $r^2=1+r$. The number of retained lengths and the rule for the new one fix the polynomial. [Van der Laan's elementary block, §IV](https://domhansvanderlaan.nl/theory-practice/theory/the-plastic-number-ratio/) · [de Spinadel and Redondo Buitrago, planar and spatial plastic constructions](https://www.heldermann.de/JGG/JGG13/JGG132/jgg13014.htm)

For $q>0$, repeatedly applying the rule to *any* positive initial triple converges in aspect ratio to $(1,r,r^2)$. Every characteristic root $z$ obeys $|z|^3\le1+q|z|$, so $|z|\le r$. Equality forces $z$ to be positive real by equality in the triangle inequality. The positive root is simple, and its left eigenvector $(1,r^2,r)$ pairs positively with any positive starting triple, so its growing mode survives. At $q=0$ the rule simply cycles the axes. At $q=-1$ the cube $(1,1,1)$ gives a zero side on its first step. The positive similar shape still exists at negative charge, where iterating from arbitrary initial dimensions can fail physically.

**Which fractions must the plastic box remember?** Set $q=1$ and read the adjacent ratios $u=b/a$ and $v=c/b$. The next pair is $(v,(1+1/u)/v)$: the new ratio is $(a+b)/c$. Knowing just $v$ is not enough. Both $(1,1,2)$ and $(2,1,2)$ end with ratio two, but the next readings are one and $3/2$. A fixed positive pair has $u=v=r$ and $r^3=r+1$. This is a recursion on two fractions, not an assertion that plastic has a periodic ordinary continued fraction. Ratios give shape, not size: for a run of nonzero counts $p_i$, the product of adjacent ratios from $i$ to $j$ telescopes to $p_j/p_i$.

For **signed counts**, a ratio can fail without the state becoming infinite. The seed $(1,-1,2)$ generates the tape $1,-1,2,0,1,2,1$. It encounters $1/0$ and later has the regular window $(1,2,1)$ again in the sense that both ratios are defined, not that the original state has returned. Retain the triple: the inverse $(A,B,C)\mapsto(C-A,A,B)$ works even at zero. No physical box has a negative side. Replay the collision and the reversible pole crossing with `cargo test --features experimental --example frame_rulers plastic_box_ratios`.

The $q=1$ box predicts both bulk and surface for the **same physical cut**. The old piece and added slab have volumes $abc$ and $b^2c$. Their fractions of the enlarged box are $\rho^{-3}$ and $\rho^{-2}$, so their volume ratio is exactly plastic. Their inherited exterior areas, excluding the new interior interface, are $bc+2a(b+c)$ and $bc+2b(b+c)$. The slab-to-old area ratio is **1.235740382**, with old exterior fraction **0.447279124**. All of these area expressions lie in the cubic field $\mathbb Q(\rho)$, which cannot contain the quadratic field $\mathbb Q(\phi)$. A golden exterior ratio would need another operation. Also, the slab has sides $(b,b,c)$, so applying the same subdivision to both children by similarity would require an additional rule.

## The radial law shared by star bodies

Choose a bounded body $K\subset\mathbb R^d$, star-shaped about an interior origin, with a single positive radial boundary distance in every direction. For a uniform volume point write $P=TZ$ with $Z\in\partial K$ on its ray and $0<T\le1$. Here $T$ is distance as a fraction of the distance to the boundary along that ray. Define the cone probability of a boundary set $B$ by $\mu(B)=\operatorname{vol}(\{tz:z\in B,\ 0\le t\le1\})/\operatorname{vol}(K)$. Volume scaling immediately gives

$$\Pr(T\le t,\ Z\in B)=t^d\mu(B).$$

Thus $X=T^d$ is uniform and independent of the radial image $Z$. For a piecewise smooth convex body, the boundary footprint of an infinitesimal pyramid gives $d\mu(z)=(z\cdot n(z))\,dS(z)/(d\,\operatorname{vol} K)$, with $n$ the outward normal. Normalized ordinary surface area equals cone probability exactly when $z\cdot n(z)$ is constant for area-almost every boundary point. A polytope circumscribed about a sphere centered at the origin has this property because its facet planes all have the same distance to the origin. [Naor and Romik, Proposition 1 and its equivalent product formulation](https://www.numdam.org/article/AIHPB_2003__39_2_241_0.pdf) · [Böröczky, Lutwak, Yang and Zhang, cone-volume density, Eq. 1.1](https://real.mtak.hu/10063/7/minkowski0-prob.pdf)

Take a boundary coordinate $Y$ uniform on $[0,1]$ under cone probability. Then $(X,Y)$ has exactly the homogeneous square law assumed in the camera. At each prefix use its conditional bulk percentile $x$ and normalized residual $y$ and send the point left if $y<c(x)$. For ordinary exterior shares $u=\phi^{-2}$, also require $Y$ to be uniform under ordinary surface area and use $c(1)=u$. Set $\int_0^1 c(x)\,dx=v=\rho^{-3}$. Every prefix then gets the same relative area and bulk as in the ball. In three dimensions the original $c(x)=u+4(v-u)(1-x^{1/3})$ still works. For any dimension with these coordinates the posterior updates depend only on $c$, and $G(x)=\int_0^x c(s)\,ds$ gives the same recovery criterion: $G(x)-vx$ must have no interior zero. Recovering $X$ recovers $T=X^{1/d}$. Recovering Euclidean distance also needs the ray length $|Z|$. [Conditional recursion and proof](../recursive/conditioning.md)

## Two polyhedra with explicit coordinates

On the centered cube $[-1,1]^3$, $T=\max_i|P_i|$. The six face pyramids each have volume $4/3$ and the whole cube has volume 8, so a radial endpoint hits each face with probability $1/6$, its exterior area fraction. On each face scale its two free Cartesian coordinates to $[0,1]$. Use the first as $Y$ and carry the second coordinate and face identity to the image. This supplies a full boundary camera away from chart seams.

On the regular tetrahedron with vertices $(1,1,1),(1,-1,-1),(-1,1,-1),(-1,-1,1)$, each face has area $2\sqrt3$ and plane distance $1/\sqrt3$. Its face pyramid has volume $2/3$, one quarter of the whole. For barycentric weights $\lambda_i$ of a bulk point, the radial coordinate is $T=1-4\min_i\lambda_i$ and the minimum selects the endpoint face. On a uniform triangular face take one barycentric weight $b$. The region with $b>s$ is a triangle scaled by $1-s$, so $Y=1-(1-b)^2$ is uniform. Dividing a second weight by $1-b$ supplies an independent uniform coordinate to carry to the image. Every tetrahedron has an incenter whose distances to all the facets are equal, so the same area/cone identity extends to irregular tetrahedra about that origin. Their face probabilities are proportional to their face areas.

These constructions retain the face and the unused coordinate. Hence the folded and original interior profiles, which have the same exterior split and the same bulk split, give the same **full** image distribution on each of these polyhedra, while encoding different radius information. For the informative equal-share control the complete image is uniform in ordinary exterior area, as it is under radial projection. The face labels and chart coordinates carry geometric information that a drawing of one section omits.

## Is a later choice of cube view worth its cost?

**Choose after the first view only if the extra cost is below $1/6$ per scene**, with unit loss for a wrong identification and two on-time reads either way. Choose uniformly from the two diagonals on each of $x=0$, $y=0$ and $z=0$ of the unit cube. A view returns two unordered points in XY, XZ or YZ, without depth or point labels. This is a sensor experiment, not a camera orbit around a scene the viewer already knows.

| Reads | Remaining candidate groups | Best accuracy |
| --- | --- | --- |
| XY and XZ | Four singletons; the two diagonals on $x=0$ tie | $5/6$ |
| XY and YZ | Four singletons; the two diagonals on $y=0$ tie | $5/6$ |
| XZ and YZ | Four singletons; the two diagonals on $z=0$ tie | $5/6$ |
| XY, then YZ for a vertical line or XZ for a horizontal line | Six singletons; a diagonal in XY needs no further read to identify it | $6/6$ |

To replay, for each face put the free coordinates of one diagonal at `00,11` and of the other at `01,10`. Drop the axis not measured by each view, sort the two projected pairs and group by the complete record. Each fixed pair misses the face it never sees head-on. In XY the two line readings each have two possible scenes, and the two diagonal readings have one each. If the chosen view now arrives with independent probability $q$ and a timeout leaves only XY, accuracy is $(4+2q)/6$. A fixed pair that arrives on time wins for $q<1/2$, even if choosing late is free. At $q=1/2$ the error costs tie; above it, the most the late choice can save before its fee is $(2q-1)/6$.

Replay the counts, timeout tie and parity control from the checkout:

```sh
cargo test --locked --offline --test research_witnesses cube_views_price_adaptation_and_leave_parity_unresolved
```

[Batenburg et al., §§2–4](https://doi.org/10.1016/j.cviu.2012.07.005) choose the next angle using reductions in the Euclidean diameter of feasible binary images, approximated with real-valued surrogates and a diameter bound. Here the eight occupancy bits are small enough to enumerate exactly. After XY a tied pair has diameter 2: its two scenes occupy disjoint pairs of corners. Either fixed second view removes that diameter for two of the six scenes; the adaptive rule removes it for four. Diameter and identification agree in this comparison, not in general: on equally likely `000,001,110,111`, revealing the first bit leaves diameter 1, while revealing the third leaves $\sqrt{2}$. Either read still leaves two equally likely candidates and the same chance $1/2$ of guessing correctly.

**When not to adapt.** If the face is known, its face-on view suffices. If point identities are matched, any two distinct axial views give all three coordinates for each point. An oblique view along $(1,2,3)$ separates all eight corners by itself: the two readings $2x-y,3x-z$ specify that view, and two corners cannot differ by a nonzero multiple of $(1,2,3)$.

**When to say “cannot tell.”** The two square diagonals differ by the coefficient pattern of $(1-X)(1-Y)$; setting either variable to 1 gives zero, so row and column sums agree. This is a switching element in [Hajdu and Tijdeman, §3, Theorem 1](https://doi.org/10.1515/crll.2001.037), a theorem on rectangular grids. In three dimensions, the even and odd corners differ by the coefficients of $(1-X)(1-Y)(1-Z)$. Each axial count sets one variable to 1, so all three views agree: for every observed pair of bits, the missing bit can complete either parity. Neither buying another axial view nor changing their order can decide between these two four-point scenes. These controls do not predict accuracy under noise or justify a default viewer change.

### When does one fixed second view suffice?

Group the possible scenes by their retained first report. In a given group,
two scenes with the same second report are indistinguishable: the policy
chooses the same view for both. Conversely, if the view separates the group,
the two reports identify a unique scene. So an adaptive policy needs **a
separating view for each observed group**. A fixed policy needs **one view
that separates all groups**. The view label need not be sent separately
when the reader knows the policy and still has the first report.

In the cube, the two tied XY groups need opposite views. For a scene that
consists of two bits, taking the first bit leaves two groups of size two;
reading the other bit separates both. Repeating the first bit fails for
both groups. The Rust replay above compares the exact reports, not pixels;
rendering a known scene is not an additional measurement.

The [standalone Lean proof](../../proofs/lean/AdaptiveViews.lean) checks
both directions for arbitrary deterministic reports on all observed groups.
From the checkout root:

```sh
(cd docs/proofs/lean && lean -DwarningAsError=true AdaptiveViews.lean)
```

The proof checks exact identification, not the price of making the choice,
arrival of the second report, or recovery under noise. Keep it as a
standalone check of the two policy contracts; use the timed comparison
above to decide whether to pay for adaptation.

## A spheroid exposes two failures of a direct transplant

Stretch the unit ball by the linear map $A=\operatorname{diag}(1,1,2)$. It multiplies every volume by 2. Write a boundary point as $A\omega$ and $s=\omega_z$. Under cone probability $s$ is uniform on $[-1,1]$. A unit-sphere area element acquires the factor $|\det A|\,|A^{-T}\omega|=\sqrt{4-3s^2}$. The polar cap $s\ge1-2u$ transported from the sphere consequently receives cone fraction $u=0.381966011$ and ordinary exterior fraction **0.362852143**. Transporting the whole original cut keeps volume fraction **0.430159709**. Conversely, if every latitude cap is chosen to occupy the prescribed *surface* fraction $f(T)$, its integrated bulk fraction is **0.440128373**. Either choice supplies a direct check on which measure the instrument uses.

There is a simple repair on this surface of revolution. Choose normalized azimuth for $Y$ instead of latitude. At fixed $s$, a longitude wedge of fraction $y$ captures fraction $y$ under both cone and surface measure. Use these wedges recursively and retain $s$. This gives the exact two obligations at every depth. At $u=v$ the longitude output is uniform, and the full output has the cone distribution of $s$. It equals the ordinary radial camera's full image; both have surface density different from uniform Euclidean area. A single angular histogram, or one meridian drawn in a cross-section, cannot verify uniformity of a whole surface. A surface-uniform display could additionally remap $s$ by matching cone and area percentiles, changing its physical landing point.

Euclidean radius gives another discriminating test. For a uniform volume point, conditional on $s$,

$$|P|=T\sqrt{1+3s^2},\qquad
\Pr(|P|\le1\mid s)=(1+3s^2)^{-3/2}.$$

The inscribed unit ball occupies exactly half of this spheroid by volume. An observer without a picture errs 50% of the time when classifying $|P|>1$. The ordinary radial image alone reveals $s$. The optimal decision switches at $|s|=\sqrt{(2^{2/3}-1)/3}$, giving mean error **24.007895%**. The very same radial image carries zero information about the normalized radius $T$. On a sphere the two notions of radius differ by a constant, which conceals the distinction.

## How much geometry the construction needs

For two atomless boundary probabilities, even without a convenient latitude or azimuth, a common uniform *measurable* coordinate exists. Apply Lyapunov convexity to the two-component measure on a boundary patch: its range contains both endpoints, hence their midpoint. Split the patch into simultaneous halves, repeat on each half, and read the resulting binary digits as a real in $[0,1]$. Both measures give every dyadic interval its ordinary length. This supplies a word channel and exact inherited-area assignments. Building an actual point-valued camera with continuous interfaces or a retained second direction requires additional geometry. [Dvoretzky, Wald and Wolfowitz, *Relations among certain ranges of vector measures*](https://msp.org/pjm/1951/1-1/pjm-v1-n1-p06-p.pdf)

The measure factorizations above give the probabilities of each word at every depth. They do not give finite-sample frequencies for a particular draw.

## Can two unstable updates be stable together?

**Yes for some couplings, but not just because their named scales are reciprocals.** One lap means first map $A$, then $B$, on the *same* state; repeat $BA$. There are three different questions: do all small errors shrink, does a trajectory merely stay bounded, or does the shape settle after discarding overall size?

**Actual slab maps.** Keep the ordered sides $(a,b,c)$ in fixed axes. Test $(b,c,a+pb+qc)$ at $(p,q)=(1,0),(2,0),(0,1)$: their positive similar scales are plastic, golden and supergolden respectively. Test each actual inverse $(c-pa-qb,a,b)$ as well. The inverse reverses a slab operation; it is not just a division of three measurements by the positive scale. Forward maps preserve positive sides. The inverse requires $c>pa+qb$ for its output to be a physical box; the signed perturbation test does **not** impose that restriction.

Golden followed by inverse plastic sends $(a,b,c)$ to $(a+b,b,c)$. Every eigenvalue is one, yet after $n$ laps the first side is $a+nb$. A unit determinant or spectral radius does not imply bounded motion.

The classification uses integers, not a cutoff at some large step count. Each slab matrix has determinant one. If all three eigenvalues have modulus one, one must be $+1$ and the other two must have product one. The characteristic polynomial is then $(x-1)(x^2-(t-1)x+1)$, where the integer trace $t$ ranges from −1 to 3. Conversely this factorization at those five traces gives only roots of unity. Raise the matrix to their common order (respectively 2, 3, 4, 6 or 1): identity means bounded, otherwise a nontrivial Jordan block produces drift. Outside these cases some direction grows exponentially. Determinant one excludes attraction of *every* direction, not convergence of aspect ratios.

For example, apply plastic twice, then inverse golden. One lap sends $(a,b,c)$ to $(b-c,c,a+b)$. Three laps, **nine strokes**, return *every signed vector* at a lap boundary. Yet every fixed vector of this lap has the form $(0,t,t)$: its first side is zero. Watching only the return matrix would call this a cycle and miss the collapsed box.

Could a non-fixed starting box stay strictly positive through this finite-order cycle? Averaging its lap-boundary states would give a strictly positive fixed vector. All fixed vectors of this lap have first side zero, ruling out such a box. More generally a positive fixed vector is sufficient only if its images remain positive after **each** intermediate stroke.

**Where the non-real roots actually appear.** On the plastic slab let $\rho$ be the positive root and $\beta$ a non-real root. Start with a real perturbation $\operatorname{Re}(1,\beta,\beta^2)$ around a positive reference box, scaled small enough to keep its sides positive. After $n$ steps the first-side error is $\operatorname{Re}(\beta^n)$: it turns and decays with envelope $|\beta|^n$, about $0.868837^n$. Under the inverse that envelope grows like $1.150964^n$. The equally legitimate linear readout with weights $(1,\rho^2,\rho)$ gives **zero** on this perturbation: it is the left eigenvector for the positive root. The full operator contains the mode; whether a sensor sees it depends on the perturbation and the readout. Iterating the scalar $\rho$ alone never put the conjugate in the state.

**Two useful positive controls.**

- For *attraction*, suppose the state consists of two dimensionless errors, for example deviations of surface and volume shares. Give one update gains $(\rho,1/\phi)$ on the two errors and give the next the same gains on exchanged axes. Repeating either alone amplifies one error; one alternating lap multiplies **both** by $\rho/\phi<1$. This is an explicit dissipative law, not one derived from the slab or measured on a host. Crossing gains helps here because the contraction beats the expansion on **each** axis, not because golden and plastic have special names.
- For *bounded motion without attraction*, use the hyperbolic upper half-plane. The determinant-one matrices $A=((1,1),(4,5))$ and $B=((4,-1),(5,-1))$ act by $z\mapsto(az+b)/(cz+d)$. Their traces 6 and 3 exceed 2: iterating either translates indefinitely in hyperbolic distance. But $BA=((0,-1),(1,0))$ acts by $z\mapsto-1/z$, sending $2i\to i/2\to2i$. Neither map is the other's inverse. Distances between trajectories are preserved throughout, so “unstable” here means escape from a reference location, **not** amplification of a neighboring orbit's distance. In disk coordinates $w=(z-i)/(z+i)$ the very same lap is $w\mapsto-w$: changing the chart did not stabilize anything. The product's matrix eigenvalues $\pm i$ describe this example, not hidden modes of the plastic cubic.

**Where curvature changes a measurement.** Compare a flat three-ball and a hyperbolic three-ball of curvature −1 at the same intrinsic radius $R$, in curvature-radius units. These balls have the same topology. Make the same angular cut at each fractional radius $s=r/R$, with fraction $f(s)=u+4(v-u)(1-s)$, where $u=\phi^{-2}$ and $v=\rho^{-3}$ as above. Both exterior fractions are $f(1)=u$. The bulk fraction is $\int_0^R f(r/R)A(r)\,dr/\int_0^R A(r)\,dr$. Flat shells have $A(r)=4\pi r^2$; hyperbolic shells have $A(r)=4\pi\sinh^2 r$, so their enclosed volume is $\pi(\sinh 2R-2R)$. More bulk lies near the exterior in the curved ball, where this cut takes a smaller fraction.

| $R$ | Flat bulk fraction | Hyperbolic bulk fraction | Exterior fraction, either geometry |
|---:|---:|---:|---:|
| 1 | 0.430160 | 0.427124 | 0.381966 |
| 2 | 0.430160 | 0.419851 | 0.381966 |

This is a change of intrinsic measure, not the same calculation replotted. A measurement alone does not change an update. Here is a case where feeding it back does.

### Can a bulk reading correct the next cut?

Keep the exterior share $u$ fixed and let the actor change just the slope $a$ of the shell cut, $f_a(s)=u+a(1-s)$, with $s=r/R$. Start at the original slope $a_0=4(v-u)$. The bulk share delivered by that physical cut is $B(a)=u+k_R a$, where $k_R$ is the volume average of $1-r/R$. The exterior meter reads $f_a(1)=u$ at **every** slope: it cannot tell whether the bulk target $v$ was met.

In a flat ball $k_R=1/4$. Use that one calibration in **both** geometries: measure the delivered bulk, then set $a_{\rm next}=a+4[v-B(a)]$. The actuator does not receive curvature or a fitted gain. For a bulk error $e=v-B(a)$ the next error is exactly $(1-4k_R)e$. Holding the slope or correcting only the measured exterior error $u-f_a(1)$ leaves the cut unchanged. Substituting each geometry’s $k_R$ into this error recurrence gives:

| Geometry | First slope with bulk feedback | Bulk error: hold or exterior only | Bulk error: after one correction | Fraction of error left per correction |
|---|---:|---:|---:|---:|
| Flat, $R=1$ or $2$ | 0.192775 (unchanged) | 0 | 0 | 0 |
| Hyperbolic, $R=1$ | 0.204917 | 0.003036 | 0.000191 | 0.062986 |
| Hyperbolic, $R=2$ | 0.234009 | 0.010309 | 0.002205 | 0.213899 |

For enclosed volume $W(r)$, integration by parts gives $k_R=\int_0^R W(r)\,dr/[R W(R)]$. With curvature −1 this is $[(\cosh(2R)-1)/2-R^2]/[R(\sinh(2R)-2R)]$. At the two tested curved radii the error multiplier lies strictly between zero and one: the slopes approach $(v-u)/k_R$ monotonically, without overshoot. Their limits are 0.205733 and 0.245229, both below $1-u$. Hence the entire cut stays between zero and one, including at the center where its value is largest. Feasibility is not automatic at arbitrary radii: if $k_R(1-u)<v-u$, no admissible slope in this family can reach the target.

As a coordinate control, set $x=W(r)/W(R)$. Volume is uniform in $x$, but the **same cut** is now $u+a[1-W^{-1}(xW(R))/R]$, not a new linear cut in $x$. Changing coordinates did nothing. Measuring the interior changed the cut. This is a noiseless continuous actuator, not a measured benefit to a worker pool or a change to Morph's kernel.

The flat ball's two selection rules, redone in this curved ball, [no longer pick golden and plastic](curved-ball.md): the number each selects moves with $R$.
