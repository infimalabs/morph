# Which ring cuts survive in a ball?

Take the unit ball, mark its center and a viewing axis, and normalize its volume and its inherited exterior area separately to one. Write $\phi^2=\phi+1$, $\rho^3=\rho+1$, with both roots greater than one. The face-on plastic rings mark two circles at squared radii $t_1=\rho^{-3}$ and $t_2=\rho^{-1}$. In a uniform planar disk their successive regions $A,B,C$ have masses $(\rho^{-3},\rho^{-4},\rho^{-5})$. A three-dimensional boundary requires a rule for what happens above and below each circle. [Original ring construction](../../cameras/paired-turns.md#the-two-rings-repeat-the-plastic-split-in-area)

## Lift the projected circles

Take the full inverse image of each disk under orthographic projection. The interfaces within the ball are coaxial cylinders. Put $t=x^2+y^2$. The sphere's surface above the disk consists of two polar caps with $|z|\ge\sqrt{1-t}$. Equal increments of height have equal area on the sphere. Bulk above the disk has vertical fiber length $2\sqrt{1-t}$ and planar area element $\pi\,dt$. Normalizing the two integrals gives the cumulative masses

$$
S(t)=1-\sqrt{1-t},\qquad D(t)=t,\qquad V(t)=1-(1-t)^{3/2}.
$$

| Measure in the same three zones | Inner $A$ | Middle $B$ | Outer $C$ |
| --- | ---: | ---: | ---: |
| Face-on disk area | 0.430159709 | 0.324717957 | 0.245122334 |
| Inherited spherical area | 0.245122334 | 0.259779359 | 0.495098307 |
| Ball volume | 0.569840291 | 0.308800057 | 0.121359652 |

The first cut flips the two plastic shares exactly. Since $1-t_1=\rho^{-2}$,

$$
S(t_1)=1-\rho^{-1}=\rho^{-5},\qquad
D(t_1)=\rho^{-3},\qquad V(t_1)=1-\rho^{-3}=\rho^{-2}.
$$

There is also a simple compatibility test for a proposed golden skin. Eliminating $t$ gives $V=1-(1-S)^3$ for every coaxial cylinder. Requesting $S=\phi^{-2}$ therefore forces $V=1-\phi^{-3}=2\phi^{-2}\simeq0.763932023$. The original ball design asks for $V=\rho^{-3}\simeq0.430159709$ for that child. The literal cylindrical lift fails this pair of observations.

### How far the exact flip propagates

For $F_e(t)=1-(1-t)^e$ and any outermost interval $[\ell,1]$,

$$
F_e(\ell+(1-\ell)z)-F_e(\ell)=(1-F_e(\ell))F_e(z).
$$

Consequently a planar subdivision at relative area $z=t_1$ keeps giving the same reversal of the two bulk shares **along every outermost descendant**. In the first inner disk, repeating that planar cut instead gives conditional bulk $V(t_1^2)/V(t_1)=0.463796979\ldots$. This compares two physical cylinders in the same inherited piece. Drawing the same two radii in a fresh copy of the unit ball would reset the distribution.

## A dimension that selects the swap

For a uniform unit ball in integer dimension $d>2$, the [fixed-aperture calculation](../dimension-dial.md#one-plane-two-missing-coordinates) gives the skin and bulk shares inside squared planar radius $t$:

$$
S_d(t)=1-(1-t)^{(d-2)/2},\qquad V_d(t)=1-(1-t)^{d/2}.
$$

Let $b=1/(1+m)$ be the area of the inner disk and $a=m/(1+m)$ the complementary disk area. Require that same cylinder to enclose bulk $a$. The condition is $a^{d/2}=b$, equivalently $m^d=(1+m)^{d-2}$. It has exactly one solution $m>1$ for every $d>2$ since $a^{d/2}+a-1$ increases strictly and changes sign between $1/2$ and $1$.

| Source | Projection | Odds selected by the swap |
| --- | --- | --- |
| Uniform 3-ball | Two-coordinate disk | $m^3=m+1$, giving plastic |
| Uniform 4-ball | Two-coordinate disk | $m^4=(1+m)^2$, giving golden |

Impose also that adjacent powers add back to a power, written $m^n=m+1$ for an integer $n\ge2$. Substitution and $m>1$ force $d=(2n)/(n-1)=2+2/(n-1)$. The only integer pairs are $(d,n)=(3,3)$ and $(4,2)$. This derives both constants from a ball experiment with specified measurement and reversal. The classification uses a **two-dimensional receiver**, uniform Euclidean bulk, complementary child selection and the adjacent-power law. Complementarity alone in dimension five, for example, selects another ratio.

### Golden on the skin and plastic in the core of the same 3-ball

There is a second route to the golden law using the actual skin of the three-dimensional ball. Use one rule for all three measures. Find the aperture $t$ for which the source mass inside the cylinder equals the planar area outside it. Its equation is $F(t)=1-t$. Each cumulative law is continuous and strictly increasing from zero to one, so it crosses the descending line once. The direction of the share swap comes from that crossing. Report the odds as the ratio of the larger fraction to the smaller.

| Source observed through one axis | Condition on disk and source shares | Positive odds above unity | Squared disk radius |
| --- | --- | --- | --- |
| Skin $\to$ disk | $S(a)=b$, so $\sqrt b=a$ | $m^2=m+1$, giving $\phi$ | $a_\phi=\phi^{-1}\simeq0.618034$ |
| Disk measured in its own area | $D(t)=t=1-t$ | $m=1$ | $1/2$ |
| Bulk $\to$ disk | $V(b)=a$, so $a^{3/2}=b$ | $m^3=m+1$, giving $\rho$ | $b_\rho=\rho^{-3}\simeq0.430160$ |

Both are exact and each larger/smaller ratio is uniquely determined by its experiment. The same axis and the same Euclidean 3-ball support them. The two footprints have different radii, approximately $0.786151$ and $0.655866$. Only the plastic footprint is the original inner dotted circle. The complementary cut that naturally selects golden on the skin therefore differs from the single curved interface simultaneously enforcing both golden and plastic marginal targets further below. In the rank family $F_e$, the skin law $F_{1/2}$ is the inverse of the 4-ball bulk law $F_2$. An inverse here concerns cumulative projected mass.

For $0<t<1$, the strict inequalities $S_d(t)<t<V_d(t)$ hold exactly when $2<d<4$. The only integer is **three**. A 4-ball has unbiased projected skin and inward-weighted bulk. Increasing $d$ beyond four puts both readings above the disk-area reading. More generally, projection onto a $k$-plane gives densities relative to projected Lebesgue measure proportional to $(1-r^2)^{(d-k-2)/2}$ on the skin and $(1-r^2)^{(d-k)/2}$ in the bulk. Opposite biases then select codimension one. The circular receiver explains why the ambient dimension in this experiment is three. Isotropic uniform priors and the use of parallel projection are part of that conclusion.

### Can a ball pass through a ring of its own volume?

**Yes at skin balance, just touching at disk balance, no at bulk balance.** Drill each parent ball of radius $R$ along its axis. Scale the three rings to the same height interval $[-r,r]$, $r>0$, so the hole radius $b$ satisfies $b^2=R^2-r^2$. At every height in that interval the remaining area is

$$\pi(R^2-z^2-b^2)=\pi(r^2-z^2).$$

This is the [classical napkin ring](https://mathworld.wolfram.com/SphericalRing.html): each ring matches a solid ball of radius $r$ slice for slice in area. No measurement of volume by height can distinguish them.

Now compare the hole with that rigid ball. Put $h=r/R$. Relative to each **intact** parent, the three balances above read $1-h^k=h^2$ for $k=1,2,3$ respectively. Thus $R/r$ is $\phi,\sqrt2,\rho$ in turn. These are radius ratios, not disk odds. Since $b/r=\sqrt{(R/r)^2-1}$, the hole radii in units of $r$ are

$$\sqrt\phi>1,\qquad 1,\qquad 1/\sqrt\rho<1.$$

If the choice is between the skin and bulk cuts, sliding the ball along the axis settles it. The same fit test cannot identify an arbitrary parent radius.

**Can you predict the fit without seeing the hole?** Time a rigid, uniform ring twisting about two axes through its center: along the hole and across it. In each orientation subtract the empty mount’s **squared** period from the loaded squared period. Call the results $H$ and $G$, respectively. The ball clears if $9H>14G$, touches at equality and is blocked if $9H<14G$.

At each height, adding $b^2$ to the squared distance from the axis turns the solid disk into the ring’s slice without changing the area element $\pi\,d(s^2)$ at distance $s$. This adds $Mb^2$ to the axial moment of inertia, half as much to the transverse moment by symmetry. The solid ball of mass $M$ has mean squared distance $3r^2/5$ from its center by radial integration, two thirds of that from any axis through it. Thus

$$I_\parallel=M(2r^2/5+b^2),\qquad I_\perp=M(2r^2/5+b^2/2).$$

For an [undamped torsion pendulum](https://farside.ph.utexas.edu/teaching/301/lectures/node139.html) with the same linear stiffness $\kappa$ throughout, $T^2=4\pi^2 I_{\rm total}/\kappa$. Subtracting matched mounts gives $9H-14G=8\pi^2M(b^2-r^2)/\kappa$. This is a prediction, not a measurement. With positive error bounds $e_H,e_G$, leave the fit undecided if $|9H-14G|\le9e_H+14e_G$.

### A known concentration measurement for the receiver

Rank equal-area regions of the receiving disk from the smallest to the largest density of received mass. The Lorenz function $L(s)$ gives the share received by the lowest-density fraction $s$ of the disk. The **Kolkata index** is the unique $k$ satisfying $L(k)=1-k$. For the skin, density increases outwards, so $L(s)=1-\sqrt{1-s}$ and $k=\phi^{-1}$. For the bulk, density decreases outwards, so the lowest densities are read from the rim inwards and $L(s)=1-V(1-s)=s^{3/2}$, giving $k=\rho^{-2}$. Thus the two morphic odds are exactly $k/(1-k)$ for these projected sources. The uniform planar control has $k=1/2$. As an independent measure, integrating the curves gives Gini coefficients $1-2\int_0^1L(s)\,ds$ of $1/3$, $1/5$ and zero respectively. [Banerjee, Chakrabarti, Mitra and Mutuswami, *On the Kolkata index as a measure of income inequality*](https://arxiv.org/abs/1905.03615)

This provides a receiver test on a general nonnegative payload with finite positive mean and a declared reference measure. Rank receiver units by received mass per unit of reference measure, then find the concentration crossing. Reordering receiver locations without changing their reference measure preserves it, so recording this index alone discards spatial arrangement. The geometry here predicts the two observed values of an established index from a specific projection experiment.

There is a one-sample discrimination experiment too. The receiver sees one projected point and has to decide between a named source and uniform disk area. Call the source on the highest-density $1-k$ fraction of the receiver. Its false-alarm probability under uniform area is $1-k$. Its miss probability under the source is $L(k)=1-k$. Among decisions with a false-alarm probability at most $1-k$, taking the highest-density locations maximizes the detected source mass: exchanging any selected low-density location with an unselected, equal-area higher-density one improves detection. Thus the crossing minimizes the larger of the two error probabilities. The odds of a correct decision against an error, conditional on either class, are exactly **golden for skin against disk and plastic for bulk against disk**. These odds quantify a noisy binary classification task. Encoding bulk points themselves retains the depth coordinate described below. [Likelihood-ratio decision rules](https://dsp-group.mit.edu/wp-content/uploads/2022/06/FnT_op_characteristics.pdf)

### Can the odds identify the source?

No. For Pareto shape $\alpha>1$, the [Lorenz curve in Banerjee et al.](https://arxiv.org/html/1905.03615) is $L_\alpha(s)=1-(1-s)^{1-1/\alpha}$. At the crossing,

$$
k=(1-k)^{1-1/\alpha},\qquad m=\frac{k}{1-k}=(1-k)^{-1/\alpha},\qquad m^\alpha=1+m.
$$

Shape 2 gives the **same curve** as the projected 3-ball skin, hence golden odds. Shape 3 gives the **same crossing** as the projected 3-ball bulk, hence plastic odds. The reason extends to every $d>2$: ranking bulk from the rim gives $L(s)=s^{d/2}$. Reflect its graph across $y=1-s$:

$$
1-L^{-1}(1-s)=1-(1-s)^{2/d}=L_{d/(d-2)}(s).
$$

Reflection fixes the crossing, not the curve. The Pareto shape $d/(d-2)$ is exactly the exponent in the [bulk swap](#a-dimension-that-selects-the-swap) $m^{d/(d-2)}=1+m$. In dimension four this gives the same golden odds as the skin in dimension three.

In fact any prescribed $m>1$ is obtained by taking $\alpha=\ln(1+m)/\ln m>1$. The ball predicts the two odds because the sources, projection and balance rule are fixed independently of the answer. To distinguish shapes, [stretch the viewing axis](../../handbook/transport.md#one-ball-gives-opposite-biases-at-its-skin-and-in-its-bulk): the bulk curve stays fixed but the skin curve moves.

## A reversible surface and core coordinate

In the 3-ball record the cylindrical direction $\theta$, the enclosed bulk rank $u=V(t)$, and the normalized depth $h=z/\sqrt{1-t}$. The variable $h$ runs from $-1$ on one skin to $+1$ on the other, and equals zero on the middle disk. Under uniform volume, $u$ is uniform on $[0,1]$, $\theta$ is uniform modulo $2\pi$, and $h$ is independent uniform on $[-1,1]$. This follows directly from the area element and uniform depth on each vertical fiber.

Send $(\sqrt u\cos\theta,\sqrt u\sin\theta)$ to a disk receiver and keep $h$ as the residual. The disk receives uniform area. Invert by taking $t=1-(1-u)^{2/3}$, recovering $x,y$ with radius $\sqrt t$ and the same angle, then setting $z=h\sqrt{1-t}$. The free angle at the axis and free normalized depth at $t=1$ can be identified with their common physical endpoints. For a typical disk point, omitting $h$ leaves a whole chord of possible source depths. Finite encoders must separately budget the resolution of the disk and the residual.

For the closed ball the inverse from a disk point plus $h\in[-1,1]$ extends continuously to the rim by setting $z=0$. All $h$ values over a given rim point there describe the same physical point. The forward value of $h$ has different limits along different approaches to that rim and has no continuous single-valued extension there. The quotient that collapses those fibers gives the closed ball. At the center of the receiving disk ordinary Cartesian coordinates avoid the arbitrary azimuth.

For a uniform source on the sphere itself the disk coordinate is instead $u=S(t)$. The residual reduces to the hemisphere sign $\epsilon$ since $|z|=\sqrt{1-t}=1-u$. The inverse is $t=1-(1-u)^2$, with $z=\epsilon(1-u)$. Except on the equator, the missing sign is an independent fair bit for uniform surface area. The equator has one physical point for each projected longitude and the two signs coalesce there. On the surface, inward and outward conversions of cumulative rank therefore keep their continuous rank inverse even where the individual depth or sheet is discarded.

At the same physical cylinder the surviving outside fractions on the skin, face and core are $(1-t)^{1/2},1-t,(1-t)^{3/2}$. Their negative natural logarithms are in exact ratio $1:2:3$ for $0<t<1$. Knowing any one rank determines the other two. Those ranks describe an ensemble of points inside a boundary. The normalized depth supplies the individual point information that all three ranks omit.

## Give every physical piece its golden exterior and plastic bulk

Use $u=\phi^{-2}$ and $v=\rho^{-3}$ for the smaller exterior and bulk child. First split $A$ from the remainder $B+C$. In the remainder place the larger child $B$ before the smaller child $C$ in order of equal-area latitude $y=(1-\cos\vartheta)/2$. The result has the following obligations.

| Measure | $A$ | $B$ | $C$ | $A+B$ |
| --- | ---: | ---: | ---: | ---: |
| Bulk | $\rho^{-3}$ | $\rho^{-4}$ | $\rho^{-5}$ | $\rho^{-1}$ |
| Inherited exterior | $\phi^{-2}$ | $\phi^{-2}$ | $\phi^{-3}$ | $2\phi^{-2}$ |

When $A+B$ is read first, its exterior odds against $C$ are $2\phi$ and its bulk odds are $\rho^4$. Within $A+B$ the two surface areas are **equal**, while their volumes are in the ratio $\rho:1$. Thus the very same cells carry a balanced surface comparison inside an asymmetric bulk comparison. Insisting that every visible binary node also have the primitive golden surface odds changes this grouping.

There is exactly one alternative surface assignment that makes both binary bracketings use primitive golden odds at every node, with the same three nonempty cells in the same order. In $A|(B+C)$ and $(A+B)|C$ the two end areas must each be either $u$ or $1-u$. If either has size $1-u$, the other leaves no positive room for the middle. Hence the end areas are both $u$ and the middle is $1-2u=\phi^{-3}$. Inside either adjacent two-piece group the proportions are golden because $(1-u)^2=u$. This assigns the larger bulk child $B$ the smaller exterior share within $B+C$. It exposes a choice about which physical pieces receive the two measurements.

What if only the bulk uses reciprocal odds? [Reversing the surface and bulk cuts](../oriented-shells.md) checks all 81 ordered pairs. The same three labels still cover the ball, but the original straight profile fails for 36 pairs, including golden surface with reciprocal plastic bulk.

### One explicit family of shared interfaces

For a parent band on each spherical shell, let $X=F_{\mathrm{parent}}(r)$ be the cumulative fraction of its volume below radius $r$. At the root $X=r^3$. Write the local shell fraction for the smaller child as

$$
c(x)=u+4(v-u)(1-x^{1/3}),\qquad
G(x)=\int_0^x c(z)\,dz
= x[u+4(v-u)-3(v-u)x^{1/3}].
$$

Under uniform sampling in the parent $X$ is uniform, so $\int_0^1c(x)\,dx=v$. On the exterior $c(1)=u$. On each shell the remainder $D=B+C$ has relative radial percentile $X_D=(X-G(X))/(1-v)$. Assign relative widths within the parent latitude band by

$$
w_A=c(X),\qquad
w_B=(1-c(X))(1-c(X_D)),\qquad
w_C=(1-c(X))c(X_D).
$$

Read the two interior interfaces at $w_A$ and $w_A+w_B$, in the ordered physical band normalized to width one on that shell. The alternate reading first cuts at $w_A+w_B$ and then at relative location $w_A/(w_A+w_B)$ inside its first group. Both produce **the same two surfaces at every radius**. At each child recompute the conditional radial percentile and repeat this three-child rule. By induction every shared label word has the same physical cell in the two readings at all complete three-child generations, up to a common ownership convention for interface points and the common center. Cell volume and inherited surface multiply by their respective entries in the table. The binary work performed before completing a three-child generation can differ by branch. [Original conditional radial construction](../conditioning.md)

### Refitting the two trees gives an observable discrepancy

One could instead optimize each binary node afresh for the requested surface and bulk fractions using the same linear-in-effective-radius formula. Write $c_{s,p}$ and $G_{s,p}$ for the preceding profile and primitive when its exterior fraction is $s$ and bulk fraction is $p$. At the root the alternative $A+B$ then takes width

$$
\widehat w_{AB}=c_{2u,\rho^{-1}}(r^3).
$$

Its new $A$ width is $\widehat w_{AB}\,c_{1/2,\,v/\rho^{-1}}(G_{2u,\rho^{-1}}(r^3)/\rho^{-1})$. This construction again fits all six totals. Its intermediate curved surfaces differ from the shared construction.

| Physical radius $r$ | Shared $A$ boundary | Refit $A$ boundary | Shared $A+B$ boundary | Refit $A+B$ boundary |
| --- | ---: | ---: | ---: | ---: |
| 0.25 | 0.526547105 | 0.523220071 | 0.749154483 | 0.736768954 |
| 0.50 | 0.478353407 | 0.477717248 | 0.748245538 | 0.745823310 |
| 0.75 | 0.430159709 | 0.430635407 | 0.753097505 | 0.754877666 |
| 1.00 | 0.381966011 | 0.381966011 | 0.763932023 | 0.763932023 |

Entries are equal-area latitude $y$. At $r=0.25$ the two outer interfaces differ by about $1.624^\circ$ of polar angle. They agree at $r=1$ because that boundary fraction is prescribed. An observer on the original exterior who also knows all three cell volumes can still fail to identify the shape inside. [Least-steep profile and its assumptions](../../cameras/optimal-profile.md)

## What makes roundness matter?

Full rotational invariance fixes a ball among bounded star bodies whose radial extent must be independent of direction in the Euclidean metric. At the same time a deterministic labeled subset of the original sphere invariant under *every* rotation is either empty or the entire sphere, by transitivity. Giving a named child a strict fraction of the exterior requires a marked direction, another field, or a randomized choice of orientation. Rotating the finished labeled solid preserves both sets of accounts.

There is a direct shape control. In the centered cube $[-1,1]^3$ use $r=\max(|x|,|y|,|z|)$ and map each noncentral point to its boundary direction along the ray. A surface patch of area $s$ in one face subtends cone volume $s/3$, since the origin is one unit from each face plane. Normalized cone volume and ordinary surface area on the cube agree on every patch. The radial percentile is again $r^3$ and is independent of boundary direction for uniform bulk. Give the cube exterior an equal-area ranking, for instance using the cumulative surface distribution of a nonconstant linear coordinate chosen oblique to each face. The same shell construction and conditional proof then apply to the cube. General cone-volume measure weights a boundary area element by its support distance from the origin. [Böröczky, Lutwak, Yang and Zhang, *The logarithmic Minkowski problem*](https://real.mtak.hu/10063/7/minkowski0-prob.pdf)

Thus the curved cap construction demonstrates existence with two conserved measures. The geometric reason to choose the ball for the distinct cylinder experiment is stronger: Euclidean rotational symmetry, circular planar observations, and the measured law $1-(1-t)^{3/2}$, which selects plastic once the share flip is prescribed. Neither construction supplies a time law or a flux across a neighbor's surface. Such a law would specify which variable moves, which boundary receives it, and whether the residual can be recovered.
