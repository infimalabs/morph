# Why do plastic turns draw coils on a curved chart?

The ideal plastic step puts dot $i$ at $(i/\rho,\,i/\rho^2)$ modulo one, where $\rho\approx1.324718$ is the real root of $x^3=x+1$. Write $w$ for the complex root with positive imaginary part. [`turn::plastic`](../../../src/turn.rs) rounds the two increments to a finite grid; through 100,000 dots the resulting displacement is at most [about $2\times10^{-12}$ of the spacing](../../research/phase/cover-readings.md#two-coordinates-on-a-flat-sheet). The fixed step makes rows; wrapping a share bends the rows into coils. Stretching one share against the other changes how closely the dots sit along a row.

The proofs below concern ideal rotations. The [`plastic_coils` replay](../../../examples/plastic_coils.rs) reads the finite positions from `turn::plastic` and `turn::golden`: `cargo test --locked --offline --example plastic_coils` checks the stated ranges and `cargo run --locked --offline --example plastic_coils` prints the tables. Modular identities are exact; distances and angles are numerical.

## The step draws rows, the wrap makes them coils

Read the two shares as a point of the flat torus, opposite edges joined. Dot $i+q$ sits at dot $i$ plus $(q/\rho,\,q/\rho^2)$ modulo whole pairs. Call that offset, taken to the nearest whole pair, the **miss** $e(q)$ of the count $q$. So the dots $i,\,i+q,\,i+2q,\dots$ lie on one straight line of direction $e(q)$, and the dots split into $q$ such rows, one per residue of $i$ modulo $q$. Any chart that wraps the first share round an axis draws each straight row as a curve that winds round the axis while it moves along the second share. That curve is a coil: a helix on the cylinder, a spiral on the disk and bowl, a winding line on the sphere and torus. **Proved**, and it owes nothing to area: every chart that wraps a share draws the rows as coils.

## Which counts make the rows

Compare the counts with the Padovan sequence $P(0)=P(1)=P(2)=1$, $P(n+3)=P(n+1)+P(n)$.

**Below 3000, every count that sets a new shortest miss is a Padovan number.** The records fall at $1,3,4,5,9,12,16,37,49,65,114,151,200,465,616,1432,1897,2513$. **Measured.** [The flat-sheet measurement](../../research/phase/cover-readings.md#two-coordinates-on-a-flat-sheet) finds the same counts beyond 3000 as the pair's shortest repeated offsets.

**The Padovan misses are one screw seen through a fixed matrix.** For any root $r$ of $x^3-x-1$, $1+r+1/r=r(1+r)=r^4$. Binet's formula for the seed $(1,1,1)$ therefore reads
$$P(n)=\sum_r\frac{r^4}{3r^2-1}\,r^n .$$
Write $A=\rho^4/(3\rho^2-1)$ and $B=w^4/(3w^2-1)$; the coefficient of $\bar w$ is $\bar B$. In $P(n)/\rho^j-P(n-j)$ the $\rho$ term cancels, which leaves
$$e_j(n)=P(n)\rho^{-j}-P(n-j)=2\operatorname{Re}\!\big(Bw^n c_j\big),\qquad c_j=\rho^{-j}-w^{-j},\quad j=1,2 .$$
So $e(n)=M\,(\operatorname{Re}z_n,\operatorname{Im}z_n)$, with $z_n=Bw^n$ and the fixed real matrix
$$M=2\begin{pmatrix}\operatorname{Re}c_1&-\operatorname{Im}c_1\\ \operatorname{Re}c_2&-\operatorname{Im}c_2\end{pmatrix}.$$
Three things follow:

- Each $e_j$ is a combination of $w^n$ and $\bar w^n$, so the misses obey the Padovan rule $e(n+3)=e(n+1)+e(n)$.
- From one count to the next, $z_{n+1}=wz_n$. So successive misses are one point that turns by $\arg w$ and shrinks by $\lvert w\rvert=\rho^{-1/2}$, seen through $M$.
  - $\cos\arg w=\operatorname{Re}w/\lvert w\rvert=-\rho^{3/2}/2$, so $\arg w\approx139.67^\circ$. This is the spiral of the [screw about the growth pole](modes.md#the-step-as-a-screw-about-the-growth-pole).
- $M$ carries the circles $\lvert z\rvert=\mathrm{const}$ to ellipses of one fixed shape, so the misses wind inward round an ellipse whose axis ratio never changes.

These are the misses to the nearest whole pair once both components are below $\tfrac12$. The bound $\lvert e_j(n)\rvert\le2\lvert B\rvert\lvert c_j\rvert\rho^{-n/2}$ is at most $0.88\,\rho^{-3}<0.38$ from $P(6)=4$ on. **Proved.** The replay checks every count from 4 through 3329:

- the nearest pair is $(P(n-1),P(n-2))$;
- the misses match the closed form within $10^{-12}$;
- the integer positions obey the Padovan rule exactly;
- $M^{-1}e$ turns by $w$ from each count to the next within a relative $10^{-9}$.

**How far the screw stays from the origin.** Two exact facts fix $M$. First, $(\rho-w)(\rho-\bar w)$ is the derivative $3\rho^2-1$, so $\lvert c_1\rvert^2=(3\rho^2-1)/\rho$. Second, $(1/\rho+1/w)\,w^2=w(w+\rho)/\rho=-w\bar w/\rho=-1/\rho^2$, because the three roots sum to zero. Since $\rho^2\lvert w\rvert^4=1$, this gives $c_2=-\bar w^{\,2}c_1$. From these two facts:

- $\det M=4(3\rho^2-1)\operatorname{Im}w=2\sqrt{23}$. Indeed $\big((\rho-w)(\rho-\bar w)(w-\bar w)\big)^2$ is the discriminant $-23$.
- $\operatorname{tr}M^{\mathsf T}M=4\lvert c_1\rvert^2(1+\rho^{-2})=4(\rho^2+4\rho-2)$.
- $A\lvert B\rvert^2$ is the norm of $A$, namely $N(\rho^4)/N(3\rho^2-1)=1/23$.
- $P(n)\rho^{-n}\to A$, while $\lvert z_n\rvert^2=\lvert B\rvert^2\rho^{-n}$.

For $u_n=z_n/|z_n|$, the difference $P(n)\lvert e(n)\rvert^2-\tfrac1{23}\lvert Mu_n\rvert^2$ tends to zero. The directions $u_n$ are dense, as proved below. The accumulation values therefore fill an interval. Its liminf and limsup are $\tfrac1{23}$ times the two eigenvalues of $M^{\mathsf T}M$, the roots of
$$x^2-\tfrac4{23}(\rho^2+4\rho-2)\,x+\tfrac4{23}=0:\qquad 0.300860\ \text{and}\ 0.578053 .$$
Their ratio $1.921334$ is the squared axis ratio of the ellipse, whose axis ratio is $1.386122$. **Proved.**

For Padovan counts from 4 through 3329, the count times its squared miss runs from $0.30119$ (at 616) to $0.57765$ (at 28), inside those limits. **Checked.**

This explains the scale of the Padovan rows in the square: their miss lengths are of order $1/\sqrt{P(n)}$, and the ellipse gives a factor of about $1.39$ between the limiting longest and shortest normalized lengths.

## What the chart adds: one share stretched against the other

At a regular point of these orthogonal charts, let $a$ and $b$ be the lengths per unit of the **first** and **second** shares respectively. Area per unit share is $ab$ (constant for an equal-area chart); the shape ratio is $t=a/b$. Where $t=1$, the chart preserves shape to first order.

| Chart | Laid out | Stretch $t$ | Shape-true |
|---|---|---|---|
| Sphere of radius $R$ | first share round the axis; second share as area, by Archimedes' hat-box rule | $\pi r^2/R^2$ at distance $r$ from the axis | the two circles $r=R/\sqrt\pi$, one in each hemisphere |
| Disk | first share round; squared radius linear in the area share $s$ | $4\pi s$ | one circle, $s=1/(4\pi)$ |
| Bowl (hemisphere of radius $R$) | first share round; second as area from pole to rim | $2\pi r^2/R^2$, approaching $2\pi$ at the rim | one circle, $r=R/\sqrt{2\pi}$ |
| Torus by tube angle $\varphi$ | first share round the tube; second round the axis | $r/(R+r\cos\varphi)$ | where $R+r\cos\varphi=r$ |
| Torus laid by area, as `Chart::Torus` | tube share placed by [Kepler's equation](../bend-motions.md#can-the-ring-hold-its-measure) | $Rr/(R+r\cos\varphi)^2$ | where $(R+r\cos\varphi)^2=Rr$; on the horn ($R=r$), the two circles $\cos\varphi=0$ |

**Derivations.**

- **Sphere.** Round the axis, $a=2\pi r$. Archimedes makes area linear in height, so a unit of area share climbs $2R$ in height. That is $2R\cdot R/r$ along the meridian, so $b=2R^2/r$ and $t=\pi r^2/R^2$. On the unit sphere this is $\pi r^2$: $\pi$ on the equator, $0$ at the poles. The value 1 is crossed once in each hemisphere.
- **Bowl.** The same unit of area share climbs only $R$ in height on a hemisphere. The meridian speed is $R^2/r$, half the full-sphere speed at the same $r/R$ and $R$. The azimuthal speed is still $2\pi r$.
- **Disk.** The radius is $R\sqrt s$, so $a=2\pi R\sqrt s$ and $b=R/(2\sqrt s)$, giving $t=4\pi s$.
- **Torus by angle.** For major radius $R\ge r$ and tube radius $r$, the tube speed is $a=2\pi r$ and the axis speed is $b=2\pi(R+r\cos\varphi)$. Thus the **axis/tube** ratio is $(R+r\cos\varphi)/r$, the reciprocal of $t$. This chart is not equal-area.
- **Torus by area.** The axis speed is unchanged. Now $ab=4\pi^2Rr$, so the tube speed is $a=2\pi Rr/(R+r\cos\varphi)$. At the horn pinch the chart is singular; $t$ tends to infinity on approach.

**Proved.** [`bend_motions`](../../../tests/bend_motions.rs) checks the first/second ratio by central differences of placed points on the bowl and the torus, with a linear tube angle as a control.

After removing the local area scale and a rotation of the tangent axes, the differential acts as $(e_1,e_2)\mapsto(\sqrt t\,e_1,e_2/\sqrt t)$. The following measurements hold $t$ constant: they compare row shapes in that tangent plane, not finite distances between points on the whole surface.

## How stringy: row gap over dot gap

**The measure.** Take $N$ dots and a stretch $t$. Among the counts $1\le q\le N/2$, the offsets that at least half of the dots repeat, take the shortest stretched miss. Take also the shortest stretched miss not parallel to it. The two span a lattice. Its rows run along its shortest vector, and the **stringiness** is
$$\sigma=\frac{\text{gap between neighbouring rows}}{\text{gap between neighbouring dots in a row}}=\frac{\text{area of a lattice cell}}{(\text{shortest vector})^2}.$$
A square lattice has $\sigma=1$ and a hexagonal one $\sqrt3/2$; coils show as $\sigma$ well above 1. The replay finds the shortest vector by Gauss reduction.

| Dots | Plastic, square | Plastic, sphere equator ($t=\pi$) | Golden against arrival, square | Golden against arrival, $t=\pi$ |
|---:|---:|---:|---:|---:|
| 1,000 | 1.279 | 2.329 | 1.118 | 1.101 |
| 3,000 | 1.063 | 1.535 | 1.106 | 1.118 |
| 10,000 | 0.958 | 1.535 | 1.038 | 1.094 |

At these three counts $\sigma\le1.35$ in the square and $\sigma>1.5$ with the equator's local stretch. **Measured.**

## The limit: no stretch keeps a fixed pair of turns even

**$w/\bar w$ is not a root of unity.** The discriminant $-23$ is not a square, so the Galois group of $x^3-x-1$ is $S_3$. Some automorphism therefore swaps $\rho$ and $w$ and fixes $\bar w$. If $w^n=\bar w^n$ for some $n\ge1$, that automorphism would give $\rho^n=\bar w^n$, but $\rho^n>1>\rho^{-n/2}=\lvert\bar w\rvert^n$. So $\arg w/\pi$ is irrational, and the directions $u_n$ of $z_n=Bw^n$ are dense on the circle. $M$ is invertible, so the miss directions are dense round the ellipse. **Proved.**

**The count times the absolute product of the ideal misses has infimum zero.** Along Padovan counts,
$$P(n)\,\lvert e_1(n)e_2(n)\rvert=\tfrac1{23}\,\lvert(Mu_n)_1(Mu_n)_2\rvert+o(1).$$
The right side vanishes where $Mu$ meets an axis, and the $u_n$ come arbitrarily near those directions. Since $1/\rho$ and $1/\rho^2$ are irrational, no product is zero, so the infimum $0$ is never attained. **Proved.** This is the plastic case of Cassels and Swinnerton-Dyer's theorem that $\liminf q\lVert q\alpha\rVert\lVert q\beta\rVert=0$ whenever $1,\alpha,\beta$ span a cubic field (**cited**: [Phil. Trans. R. Soc. A 248 (1955) 73–96](https://royalsocietypublishing.org/rsta/article/248/940/73/44239/On-the-product-of-three-homogeneous-linear-forms)). For an arbitrary pair this is Littlewood's conjecture, which is open.

The finite replay gives absolute products **times the count** of $0.0218$ at count 4 and $0.0221$ at count 7; the signed value at 7 is negative. Below $2^{17}$ the record lows include $0.0058$ at counts 6458 and 11333, and $1.2\times10^{-4}$ at counts 63760 and 111891. **Measured.**

**What that does to the coils.** Take an ideal count $q$ with $q\lvert e_1e_2\rvert<\varepsilon$, $N=2q$ dots (so half repeat the offset $q$), and a constant stretch $t=\lvert e_2/e_1\rvert$. The stretched miss has squared length $2\lvert e_1e_2\rvert<4\varepsilon/N$. The hexagonal spacing at that density has squared length $2/(\sqrt3N)$, so the dot gap along those rows is less than $\sqrt{2\sqrt3\,\varepsilon}$ times that spacing. **Proved:** there is no positive spacing bound uniform in both $N$ and the stretch for the ideal plastic pair. A curved chart supplies a varying local stretch; the proof does not locate such a pair of dots on a particular surface.

## The golden control: a turn against arrival order

Lay dot $i$ of $N$ at arrival share $i/N$ and golden share $\{i/\varphi\}$: the Fibonacci lattice, or on the sphere the Fibonacci sphere. It needs the count in advance; [the flat-sheet study](../../research/phase/cover-readings.md#two-coordinates-on-a-flat-sheet) compares it with the plastic pair on the flat sheet. Two dots $q$ apart differ by $q/N$ along the arrivals and by $\lVert q/\varphi\rVert$ round the turn.

**$q\lVert q/\varphi\rVert\ge\varphi^{-2}$ for every count $q\ge1$, with equality at $q=1$.**

- Binet gives $F_n/\varphi-F_{n-1}=(-1)^{n-1}\varphi^{-n}$, so $\lVert F_n/\varphi\rVert=\varphi^{-n}$ for $n\ge2$.
- Hence $F_n\lVert F_n/\varphi\rVert=\big(1-(-\varphi^{-2})^n\big)/\sqrt5$. This is least at $n=2$, where it equals $(1-\varphi^{-4})/\sqrt5=\varphi^{-2}$.
- For $F_n\le q<F_{n+1}$, the Fibonacci numbers are the best approximation denominators, so $\lVert q/\varphi\rVert\ge\lVert F_n/\varphi\rVert$ (**cited**: Khinchin, *Continued Fractions*, §6).
- So $q\lVert q/\varphi\rVert\ge F_n\lVert F_n/\varphi\rVert\ge\varphi^{-2}$.

**Proved for the irrational step.** Through $10^6$ the replay's finite-grid minimum agrees with $\varphi^{-2}\approx0.381966$ to $10^{-15}$. This is not an all-count bound for `turn::golden`: at $q=1\,018\,231\,460\,777\,725\,123$ its position is `u64::MAX`, exactly one tick short of a whole turn. The product is then $q/2^{64}\approx0.05520$.

**Under every constant area-preserving stretch, no two of the ideal $N$ dots come closer than $\sqrt{2/N}/\varphi$.** Their squared distance is at least $2\cdot(q/N)\lVert q/\varphi\rVert\ge2/(\varphi^2N)$. That is $3^{1/4}/\varphi\approx0.813$ of the hexagonal spacing. The arrival share does not wrap, which is why the count's own $q/N$ enters. **Proved.**

If the cell has area $1/N$ and its shortest vector is an observed dot separation, this bound gives $\sigma\le\varphi^2/2\approx1.309$. The finite replay finds $\sigma\le\varphi^2/2$ at 1,000, 3,000 and 10,000 dots for stretches $0.01,\,0.1,\,1/\pi,\,1,\,\pi,\,10,\,100$. **Checked.**

The golden turn buys this evenness by spending one coordinate on arrival order. The plastic pair keeps both coordinates as turns and pays with coils under stretch.
