# Do golden and plastic survive in a curved ball?

**No.** In a flat ball one rule picks the golden ratio from the skin and the plastic ratio from the bulk. Redo the same rule in a hyperbolic ball and it picks numbers that change with the ball's size. They also change with a choice that flat space never asks for. Golden and plastic are what the rule gives as the ball becomes small against the curvature.

Run `cargo run --offline --release --example curved_ball` for the two tube-skin odds and the tube-bulk crossing quoted in the tour. The remaining table entries evaluate the displayed geometric laws. These radii check geometry, not a controller.

## The rule in a flat ball

Take a ball, a line through its centre called the axis, and the flat plane through the centre that the axis crosses at right angles. A cylinder around the axis marks a disk on that plane. Three shares belong to each cylinder: how much of the plane's disk lies inside it, how much of the ball's skin, and how much of its bulk.

The rule asks for the cylinder at which **the share of the source inside equals the share of the disk outside**. If $t$ is the disk share inside that cylinder, report the odds $\max(t,1-t)/\min(t,1-t)$: compare the disk's **inside and outside**, not the two shares set equal. With the skin as source the odds are golden, $\phi^2=\phi+1$. With the bulk as source they are plastic, $\rho^3=\rho+1$. The skin is weighted to the rim: less of it lies inside the chosen cylinder than of the disk. The bulk is weighted to the core. [The flat derivation](../recursive/ring/ball.md#golden-on-the-skin-and-plastic-in-the-core-of-the-same-3-ball)

## One cylinder becomes two cuts

In hyperbolic space two lines that leave a plane at right angles move apart. A flat cylinder is at once the points within a fixed distance of the axis and the lines standing on a disk. Curved space separates these.

- The **tube** is every point within distance $d$ of the axis.
- The **fibers** are every point whose nearest point on the central plane lies within $d$ of the centre.

Both mark the same disk of radius $d$ on the central plane. The tube is the direct reading of a cylinder around an axis. The fibers are a control: a result that held for one cut and not the other would be a fact about the cut.

Fix the curvature at $-1$, so lengths are counted in curvature radii and a small ball is a nearly flat one. Let the ball have radius $R$ and write $X=\cosh R$, $x=\cosh d$, $w=\sqrt{X^2-x^2}$ and $T=X\sinh R-R$. The disk's share inside the cut is $(x-1)/(X-1)$. The other four shares are:

| Cut | Share of skin inside | Share of bulk inside |
| --- | --- | --- |
| Tube | $1-w/\sinh R$ | $\bigl[x^2\operatorname{arcosh}(X/x)-Xw+T\bigr]/T$ |
| Fibers | $1-w/(x\sinh R)$ | $\bigl[x\operatorname{arcosh}(X/x)-Xw/x+T\bigr]/T$ |

They follow from two facts about a hyperbolic right triangle with legs $p,q$ and long side $r$: $\cosh r=\cosh p\cosh q$, and the sine of the angle facing $p$ is $\sinh p/\sinh r$. The skin shares are polar caps, whose area is proportional to one minus the cosine of their angle. The bulk shares integrate the volume element $\cosh p\,\sinh p$ around the axis for the tube and $\cosh^2 h$ above the plane for the fibers. The ball's volume is $2\pi T$.

For the skin, the fraction of full area in both polar caps is $\int_0^\theta\sin\alpha\,d\alpha=1-\cos\theta$. For the bulk, weight covered shells by their geodesic area and integrate in radius. In the flat limit the respective fractions are $1-(1-t)^{1/2}$ and $1-(1-t)^{3/2}$, where $t$ is the disk share.

## What the rule selects

Each entry is the odds and the side the source is weighted to.

| $R$ | Tube, skin | Tube, bulk | Fibers, skin | Fibers, bulk |
| ---: | --- | --- | --- | --- |
| flat | rim 1.618034 | core 1.324718 | rim 1.618034 | core 1.324718 |
| 1/4 | rim 1.629245 | core 1.319632 | rim 1.584816 | core 1.334264 |
| 1/2 | rim 1.661758 | core 1.304879 | rim 1.492898 | core 1.363145 |
| 1 | rim 1.776467 | core 1.252698 | rim 1.211271 | core 1.482129 |
| 2 | rim 2.064423 | core 1.118832 | core 1.470567 | core 2.010524 |
| 4 | rim 2.354134 | rim 1.027973 | core 4.718415 | core 5.004640 |

No column holds one number. Read the side as well as the odds: a value of 1.47 weighted to the core is not a smaller rim bias than 1.62; the bias has reversed.

- **Tube, skin.** The odds rise from golden towards the silver ratio $1+\sqrt2$, the root of $m^2=2m+1$. At $R=32$ they are 2.414214.
- **Tube, bulk.** The odds fall from plastic to even at $R=3.352032$. Past that radius the bulk is weighted to the rim, as the skin is. At $R=32$ the odds are 1.065522.
- **Fibers, skin.** The odds fall from golden to even at $R=1.353243$. Past that radius the skin is weighted to the core.
- **Fibers, bulk.** The odds rise from plastic at every radius tried. At $R=16$ the fiber odds are 0.999763 and 0.999764 times $\sqrt{\cosh R}$.

Two properties of hyperbolic space agree with these directions, though the calculation does not separate them. Volume grows so fast with radius that most of a large ball lies just under its skin, so the tube sees the bulk much as it sees the skin. And lines that leave a plane at right angles spread, so most of a large ball stands over the middle of the plane, which crowds both sources to the core of the fibers.

## What is proved, computed and not claimed

**Proved.** The four shares above, with their flat limits. Each share rises from zero to one as the cut widens while the disk's share outside falls from one to zero, so the rule has exactly one answer for each radius, cut and source. For the tube and skin the answer uses the root of $2Xx^2-2(X+1)x-(X^3-X^2-X-1)=0$ in the physical interval $1\le x\le X$. Positivity alone does not select it: at $R=1/4$ the two roots are about 0.9501 and 1.0195, but $x=\cosh d$ cannot be less than one. As $R$ grows with $x=aX$, the share condition tends to $\sqrt{1-a^2}=a$. Its root $a=1/\sqrt2$ has odds $1+\sqrt2$.

**Numerical comparisons.** For each row, bisect the physical cut interval until the inside source share equals the outside disk share. The small variation in the large-$R$ tube odds and the near-$\sqrt{\cosh R}$ fiber odds are finite-radius comparisons; the table alone does not prove an asymptotic growth rate.

**Not claimed.** Nothing here concerns a pool of workers or Morph's kernel. The kernel takes golden and plastic from the two equations themselves, which no geometry enters. The flat selection is not invariant under changing radius and cut in curved space. An individual odds value can recur at another radius, possibly with the opposite bias; that does not make the rules equivalent. No running-system rule using these odds is tested here.

## What changes in a positively curved ball?

At radius $1/4$, all four choices on the unit three-sphere depart from flat in the opposite direction to their hyperbolic counterparts. None is constant over the sampled radii. At a hemisphere, the **tube selects even odds on the skin and golden odds on the bulk**; the **fibers select even odds on the bulk and no odds on the skin**. Golden here is a different equality from the flat skin law.

**Derivation.** A ball of radius $0<R\leq\pi/2$ has central disk area $2\pi(1-X)$ and volume $2\pi T$, with $X=\cos R$, $s=\sin R$ and $T=R-Xs$. For $x=\cos d$, the disk fraction is $t=(1-x)/(1-X)$. Write $w=\sqrt{x^2-X^2}$ and $a=\arccos(X/x)$. For $0<d<R$:

| Cut | Skin inside | Bulk inside |
|---|---|---|
| Tube | $1-w/s$ | $1+(Xw-x^2a)/T$ |
| Fibers | $1-w/(xs)$ | $1+(Xw/x-xa)/T$ |

On a shell, a point at polar angle $\theta$ has transverse coordinate of length $s\sin\theta$. The sine of its distance to the great-circle axis is that length; its foot on the central great two-sphere has polar angle $\operatorname{atan2}(s\sin\theta,X)$. Solving each cut for $\theta$ and taking the fraction in the two polar caps, $1-\cos\theta$, gives the skin column.

For the bulk, a right spherical triangle gives $\cos R=\cos p\cos h(p)$, where $h(p)$ is the half-length at transverse radius $p$. Around the axis the volume element is $\sin p\cos p\,dp\,dz\,d\varphi$. Above the central plane it is $\sin p\cos^2 z\,dp\,dz\,d\varphi$. Integrating over $|z|\le h(p)$ and $0\le p\le d$ gives, after division by $T$, the integrals of $2h(p)\sin p\cos p$ and $\sin p\,[h(p)+\sin h(p)\cos h(p)]$. Substituting $u=\cos p$ and integrating gives the bulk column. As $R\to0$ at fixed $t$, $d/R\to\sqrt t$, $\sin p/p\to1$ and the normalized lengths tend to those of the flat cylinder. The two skin laws tend to $1-\sqrt{1-t}$ and both bulk laws to $1-(1-t)^{3/2}$.

**Where a root fails.** For $R<\pi/2$ each inside share increases continuously from zero to one, while $1-t$ decreases: each rule has one root. At $R=\pi/2$, $X=0$ and $1-t=x$. The tube shares are $1-x$ and $1-x^2$; the second gives $1-x^2=x$, hence golden odds. The fiber bulk is $1-x$. But almost every skin point projects to the **rim** of the central disk. Every smaller disk gets zero skin; the full disk gets all of it. Neither gives equality. The two normal poles have no unique foot and carry zero area. The ball itself exists up to $R=\pi$; the formulas are not a global chart for it. Past a hemisphere a fat tube can also meet the central plane near the antipodal axis point, rather than cutting out the single central disk used here.

**Odds from the spherical cut equations above:**

| $R$ | Tube skin | Tube bulk | Fiber skin | Fiber bulk |
|---:|---:|---:|---:|---:|
| $1/4$ | 1.606631 | 1.329891 | 1.652686 | 1.315212 |
| $1/2$ | 1.571240 | 1.345952 | 1.766289 | 1.286947 |
| $1$ | 1.410515 | 1.419264 | 2.446416 | 1.178059 |
| $\pi/2$ | 1 | 1.618034 | no root | 1 |

The directions at $R=1/4$ compare the cuts at one radius. The hemisphere values follow from the endpoint equations, not from extrapolating those directions.
