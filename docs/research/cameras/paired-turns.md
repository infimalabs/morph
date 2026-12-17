# Golden, then plastic

Start with a unit arrow pointing north along $k$ and a labeled, right-handed frame $(i,j,k)$. Turn the whole frame through $+180^\circ$ about the golden axis, then through $+180^\circ$ about the plastic axis. Repeat using the **same two axes fixed in the laboratory**, both at the same azimuth (here $28^\circ$). The [frame advances](#a-pair-is-two-reflections-on-one-meridian) by $5.625221414066^\circ$ per pair. Sixty-four pairs miss a full revolution by $0.01417050024^\circ$. [No positive number of pairs closes exactly](#why-no-exact-return-is-possible).

Varying only the relative azimuth gives a different result. The smallest gap with a first return at 64 pairs is $12.506857485^\circ$ to the displayed precision. The defining angle gives an exact return with signed rotor $-1$. [All 64-pair settings and proof](#azimuth-closure)

**Evidence limit.** The [exact reach calculation below](#reach-stays-on-a-meridian-and-is-not-mixing) concerns two chosen axes. A near return is not evidence of a loop in external data: the instrument generates it with no input.

## What do the scaled orbits measure?

For [one half-turn](half-turns.md#a-half-turn-that-reads-the-morph-split), the squared components of the unit axis $n$ along and across north are $a=m/(1+m)$ and $1-a=1/(1+m)$. Scale the rotating tip by $m$. It traces a circle of radius $r$ on a sphere of radius $m$. Its plane cuts the axis at $C=d\,n$. Resolve the starting tip $mk$ parallel and perpendicular to $n$ to get
$$
d=m\sqrt a=\sqrt{\frac{m^3}{1+m}},\qquad
r=m\sqrt{1-a}=\sqrt{\frac{m^2}{1+m}},\qquad d^2+r^2=m^2.
$$

The inverse rows and the adding-family control are printed by a Rust command:

```sh
cargo run --locked --offline --release --example turn_reach
```

| Odds | Scaled orbit radius $r$ | Distance $d$ of its plane from the origin | Exact alignment |
| --- | ---: | ---: | --- |
| Unity | $1/\sqrt2$ | $1/\sqrt2$ | Axial and transverse lengths agree. The north arrow turns to the equator. |
| Golden $\phi$ | **1** | $\sqrt\phi=1.272019650\ldots$ | The orbit's diameter equals the diameter of the unit sphere. |
| Plastic $\rho$ | $\rho^{-1/2}=0.868836962\ldots$ | **1** | The orbit plane is tangent to the unit sphere. The circle center is the tip of the unit axis. |
| Golden inverse $\phi^{-1}$ | $\phi^{-3/2}=0.485868272\ldots$ | $\phi^{-2}=0.381966011\ldots$ | The plane distance is a whole power; the radius is a half power. |
| Plastic inverse $\rho^{-1}$ | $\rho^{-2}=0.569840291\ldots$ | $\rho^{-5/2}=0.495098307\ldots$ | The radius is a whole power; the plane distance is a half power. |

This whole-or-half-power landing holds throughout the adding family. If $m>1$ solves $m^n=m+1$, substitution in the formulas above gives

$$
r_m=m^{(2-n)/2},\qquad d_m=m^{(3-n)/2},\qquad
r_{1/m}=m^{-(n+1)/2},\qquad d_{1/m}=m^{-(n+2)/2}.
$$

For the degree-four control $m=1.220744085\ldots$, the forward lengths are $m^{-1}$ and $m^{-1/2}$; the command prints the inverse lengths $m^{-5/2}=0.607349151\ldots$ and $m^{-3}=0.549700478\ldots$.

**Read both lengths as mass ratios.** For any $m>0$, set $b=1-a=1/(1+m)$. On the [uniform unit 3-ball](../recursive/ring/ball.md#golden-on-the-skin-and-plastic-in-the-core-of-the-same-3-ball), use circular apertures of squared radii $a$ and $b$, not the two orbit rims. Compare fractions of each measure’s own total:

$$
\frac{\text{disk inside at }a}{\text{skin outside at }a}
=\frac{a}{\sqrt b}=r,\qquad
\frac{\text{bulk outside at }b}{\text{disk inside at }b}
=\frac{a^{3/2}}{b}=d.
$$

These are the scaled lengths in unit-radius coordinates because the same $m=a/b$ sets the odds and multiplies the tip. The first ratio crosses one at golden ($m^2=m+1$), the second at plastic ($m^3=m+1$). Both increase strictly, so the balances occur at different settings. The two lengths agree only at unity: $(d/r)^2=m$.

Looking along the axis, the golden orbit projects exactly onto the unit sphere’s silhouette. From the side, the plastic orbit plane passes through the unit-axis tip. **The plane touches the unit sphere, not the rim:** every rim point has norm $\rho$.

### Which tip is the center at plastic?

The half-turn takes $k$ to $H_n(k)=2(n\cdot k)n-k$. Dilation about the sphere origin gives opposite tips $mk$ and $Y=mH_n(k)$ with midpoint $C=m(n\cdot k)n$. The reference tip $k$ is the scaled start only at unity.

At plastic, $\rho^3=1+\rho$ gives $n\cdot k=1/\rho$, hence

$$
C=n,\qquad Y=2n-\rho k,\qquad
n=\tfrac12(\rho k+Y).
$$

The axis tip $n$ is the center, not a point on the rim. The reference orbit meets the segment from the origin to $Y$ at $H_n(k)$, a fraction $1/\rho$ of the way out.

In orthographic projection along $n$, the two centers coincide. The tips $k$ and $Y$ project in opposite directions at radii $r_0=1/\sqrt{1+m}$ and $m r_0$. At plastic the center divides their projected interval into shares $1/(1+\rho)$ and $\rho/(1+\rho)$, about 43.016% and 56.984%. It bisects the full scaled diameter from $\rho k$ to $Y$. Neither ratio depends on the order or period of alternating turns.

### The two rings repeat the plastic split in area

Look along the rotation axis with the orthographic camera. Give the unit sphere's circular *silhouette* total area one by dividing screen areas by the area of that disk. In unit-sphere coordinates the divisor is $\pi$, so a concentric rim of radius $r$ encloses fraction $r^2$. This measures flat disk area. Surface area on the sphere and three-dimensional bulk use different measures.

For $1\le m\le\phi$, write $a=m/(1+m)$ and $b=1/(1+m)$. The reference and scaled radii are $\sqrt b$ and $m\sqrt b$. Both lie inside or on the silhouette. From center to edge the three regions therefore have area fractions

$$
\underbrace{b}_{\text{inner disk}},\qquad
\underbrace{(m^2-1)b}_{\text{between rims}}=m-1,\qquad
\underbrace{1-m^2 b}_{\text{outside both}}=a-(m-1).
$$

| Odds | Inner disk | First annulus | Second annulus |
| --- | ---: | ---: | ---: |
| Unity | $1/2$ | $0$ | $1/2$ |
| Golden | $\phi^{-2}$ | $\phi^{-1}$ | $0$ |
| Plastic | $\rho^{-3}$ | $\rho^{-4}$ | $\rho^{-5}$ |

At plastic the inner disk takes $b=\rho^{-3}$. The scaled rim splits the remaining $a=\rho^{-2}$ in the **same** proportions, giving $a^2=\rho^{-4}$ and $ab=\rho^{-5}$. The three regions occupy **43.016%, 32.472%, and 24.512%** of the disk. The annular areas have ratio $\rho$ but the radial widths have ratio about $1.623715$. Cutting at the scaled rim first groups the first two regions into $\rho^{-1}$ and leaves $\rho^{-5}$ outside. The three regions thus refine [both ways to write one as a sum of two plastic powers](../handbook/arithmetic.md#how-many-ways-can-two-powers-make-one).

The construction also singles out plastic in this ordering. Requiring the nearer annulus to receive the larger child of the remaining area gives $m-1=a^2$, or $m^3-m-1=0$. If the nearer annulus receives the smaller child instead, the condition is $m-1=ab$, or $m^3+m^2-2m-1=0$. Each polynomial is strictly increasing on $[1,\phi]$ and has one root there. The second root is $2\cos(2\pi/7)=1.246979604\ldots$. To check this independently, put $\zeta=e^{2\pi i/7}$ and $x=\zeta+\zeta^{-1}$. Pair conjugate terms in the sum of all seven roots of unity to get $1+x+(x^2-2)+(x^3-3x)=0$. This heptagon supplies a control where exchanging which annulus receives which child reproduces the recursion.

For $m>1$, tilting the orthographic camera away from the common axis separates the projected circle centers. Both orbit disk areas shrink by the absolute cosine of the viewing angle to the axis. Their ratio at plastic stays $\rho^2$ except edge-on, where both areas vanish. At plastic $C=n$ in any view. The sphere's silhouette stays circular. The table uses the view along the axis.

For a uniform disk, $P(R\le r)=r^2$. Split a parent interval $[v,w]$ of the area coordinate $u=r^2$ at $v+\rho^{-3}(w-v)$, or reverse the children. Take square roots to recover radii. Only the first two cuts come from the half-turn; further levels use the [chosen refinement rule](../recursive/ring/refinements.md). A uniform *sphere* gives the same screen circle mass $1-\sqrt{1-r^2}$ from the two polar caps. A uniform *solid ball* gives $1-(1-r^2)^{3/2}$ by integration through its thickness. For a radial law $r^D$, matching the inner circle to the original plastic share requires $\rho^{-3D/2}=\rho^{-3}$ and fixes $D=2$. The split measures ordinary projected area, not a fractional dimension.

## A pair is two reflections on one meridian

Let $u=\cos\alpha\,i+\sin\alpha\,j$ point horizontally along the common azimuth, and let $b=k\times u$ point perpendicular to the meridian plane. The axis tilt away from north is
$$
\beta_m=\arctan(1/\sqrt m),\qquad n_m=\sin\beta_m\,u+\cos\beta_m\,k .
$$
Write a meridian arrow as $v(x)=\sin x\,u+\cos x\,k$. After a half-turn, $2(n_m\cdot v)n_m-v$ gives $v(2\beta_m-x)$. The golden turn thus reflects the angle about $\beta_\phi=38.1727076270^\circ$ and the plastic turn reflects it about $\beta_\rho=40.9853183340^\circ$. The pair therefore adds a fixed angle.
$$
x\ \longmapsto\ 2\beta_\phi-x\ \longmapsto\ x+2(\beta_\rho-\beta_\phi).
$$
Write $\delta=\beta_\rho-\beta_\phi$. The signed meridian angle after $N$ completed pairs is $2N\delta$, modulo $2\pi$. After one additional golden turn it is $2\beta_\phi-2N\delta$. Reversing the order reverses the pair advance. Changing the common azimuth rotates the whole experiment rigidly. Assigning two different azimuths, or attaching the next axis to a moving frame, defines a different drive.

For the directed pure lifts, quaternion multiplication gives
$$
Q=n_\rho n_\phi=-\cos\delta-b\sin\delta=-\exp(b\delta).
$$
The scalar is minus the axes' dot product and the vector part is their cross product. Consequently the signed rotor at step $2N$ is $(-1)^N\exp(bN\delta)$. At step $2N+1$ it is $n_\phi Q^N$, a pure unit quaternion perpendicular to $b$. Every odd endpoint is physically a half-turn of the original frame. The pure rotors at those endpoints have axes with different inclinations. An arrow can point almost north even during a frame half-turn. [Quaternion rotation composition](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/rotation.html)

| Checkpoint | North arrow's angular error | Whole frame's angular error | Real part of signed rotor |
| --- | ---: | ---: | ---: |
| Start | $0^\circ$ | $0^\circ$ | $+1$ |
| Golden only | $76.345415^\circ$ | $180^\circ$ | $0$ |
| One pair | $5.625221^\circ$ | $5.625221^\circ$ | $-0.998795361395$ |
| 64 pairs | $0.014171^\circ$ | $0.014171^\circ$ | $-0.999999992354$ |
| 128 pairs | $0.028341^\circ$ | $0.028341^\circ$ | $+0.999999969416$ |
| 14,541 pairs, then golden | $0.000833^\circ$ | $180^\circ$ | $0$ |
| 25,407 pairs | $0.000467^\circ$ | $0.000467^\circ$ | $+0.999999999992$ |

Errors here compare **directions and orientations**, not lengths. With multiplicative dilation the length factor after $N$ pairs is $(\phi\rho)^N$, about $1.55\times10^{21}$ at 64 pairs. During either turn, log-linear scaling multiplies the incoming length by $m^{\theta/\pi}$ at angle $0\le\theta\le\pi$. The [single-orbit calculation](#what-do-the-scaled-orbits-measure) instead applies the full scale to the entire orbit.

## A number paired with its inverse comes home

The result changes when the second half-turn uses reciprocal odds and its axis is put on the **opposite** side of north. This works for every positive $m$, not only for golden or plastic. The forward axis tilts by $\beta_m=\arctan(1/\sqrt m)$. The reciprocal axis tilts by

$$
\beta_{1/m}=\arctan(\sqrt m)=\frac{\pi}{2}-\beta_m.
$$

Opposite azimuth reverses that axis's horizontal component, so the axes' dot product is $\cos(\beta_m+\beta_{1/m})=0$. They are perpendicular. The product $Q$ of their directed pure quaternion lifts is therefore pure, and $Q^2=-1$. One pair is a physical half-turn about the line perpendicular to both axes; after two pairs the labeled physical frame is exactly home, while its signed rotor is $(-1,0,0,0)$. The signed lift returns to $+1$ after four pairs. If each half-turn also applies its odds as a scale, the length after every complete pair is $m(1/m)=1$.

```sh
cargo run --locked --offline --release --example inverse_pair_turns
```

The command checks the tilt sum in radians and the frame errors in degrees, each with absolute tolerance $10^{-12}$ in its stated unit. The dot product and signed-rotor checks use the same numerical tolerance and are dimensionless. The residual below is the largest componentwise difference from $(-1,0,0,0)$ after two pairs.

| Odds $m$ | Forward / inverse tilt | Sum | Frame error after one / two pairs | Signed $-1$ residual | Scale after a pair |
|---|---:|---:|---:|---:|---:|
| Golden | $38.172707627^\circ$ / $51.827292373^\circ$ | $90.000000000^\circ$ | $180.000000000^\circ$ / $0.000000000^\circ$ | $1.110\times10^{-16}$ | $1.000000000$ |
| Plastic | $40.985318334^\circ$ / $49.014681666^\circ$ | $90.000000000^\circ$ | $180.000000000^\circ$ / $0.000000000^\circ$ | $0$ | $1.000000000$ |
| Control, $m=1.7$ | $37.486943120^\circ$ / $52.513056880^\circ$ | $90.000000000^\circ$ | $180.000000000^\circ$ / $0.000000000^\circ$ | $0$ | $1.000000000$ |

Putting the forward and reciprocal axes on the **same** side of north is a control, not this return construction. Its physical advance per pair is $2|\beta_{1/m}-\beta_m|$: $27.309169492^\circ$ at golden and $16.058726664^\circ$ at plastic. Those one-pair advances alone prove neither eventual return nor non-return.

### Reach stays on a meridian and is not mixing

The inverse-orbit command also runs a finite reach trial:

```sh
cargo run --locked --offline --release --example turn_reach
```

Each row starts the same xorshift sequence at seed `0x6d6f7270682d7475`, samples the initial state and 2,000 uniformly selected turns, and carries the point $(0.300,0,0.400)$ of radius $0.500$. The four-point cloud adds $0.001$ separately on each coordinate axis. “Opposite” puts the golden inverse at azimuth $\pi$ and its forward turn at zero; “same side” puts both at zero. The mixed row puts forward golden and plastic at zero. “All four” adds both inverses at $\pi$. Thus every axis remains in one meridian plane.

For radial reach, the command reduces log distance modulo one golden or plastic log step. For directional reach, it reduces the signed meridian angle modulo one revolution. The gaps below are fractions of those circular rulers after duplicate phases are merged at tolerance $10^{-11}$. A finite gap table describes this seeded sample; it proves neither density nor equidistribution.

One radial phase does **not** mean one distance: multiplying the distance by golden moves it a whole step on the golden ruler and leaves its phase unchanged. Conversely, in the forward-only golden/plastic row, the actual radius grows at every turn even as its phase visits many parts of the plastic ruler. The ruler wraps; the point does not return to the ball when it crosses a step.

| Arrangement | Radial ruler | Distinct radial phases | Narrowest / widest radial gap | Distinct directions | Narrowest / widest direction gap | Largest pair-distance residual |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Golden/inverse, opposite | Golden | 1 | 1.000000000 / 1.000000000 | 4 | 0.007237833 / 0.492762167 | $9.437\times10^{-13}$ |
| Golden/inverse, same side | Golden | 1 | 1.000000000 / 1.000000000 | 62 | 0.007237833 / 0.027114333 | $4.979\times10^{-12}$ |
| Golden/plastic, same side | Plastic | 1,014 | 0.000588504 / 0.001483327 | 62 | 0.007237833 / 0.194705851 | $5.205\times10^{-12}$ |
| All four, one meridian | Plastic | 56 | 0.007698820 / 0.021024628 | 83 | 0.007237833 / 0.148998636 | $3.928\times10^{-12}$ |

The residual is the largest, over all six pairs in the cloud and every sampled step, of
$$
\left|\frac{\text{separation after the turns}}
{\text{starting separation}\times\text{cumulative scale}}-1\right|.
$$
The command divides coordinates by the cumulative scale to avoid overflow, and fails if this residual or the starting point's departure from its meridian exceeds $10^{-11}$. A half-turn followed by a uniform scale is exactly a similarity, so every pairwise distance has the displayed common multiplier. Nearby points do not separate relative to that multiplier: **none of these drives mixes**.

Three facts do not depend on this sample. First, the [opposite reciprocal pair](#a-number-paired-with-its-inverse-comes-home) returns the physical frame after every second complete pair. Second, the [reflection formula](#a-pair-is-two-reflections-on-one-meridian) proves that axes and a starting point in one meridian plane leave that point in the plane at every turn boundary. The trial therefore does not carry that point through the three-dimensional ball. The later [continuous-path result](#what-changes-when-the-observer-changes) concerns closure of directions *during* a turn, not volumetric mixing. Third, [the two logarithmic steps never realign](../handbook/arithmetic.md#combining-the-two-scales); with inverse steps allowed, their generated radial scales are dense because no positive whole power of golden equals a positive whole power of plastic. The particular gap sizes and visit counts in the table are observations only.

Mixing the material **within this carried object** would require its parts to move relative to one another beyond a common rotation and scale, for example by stretching and folding. Nothing in the library supplies that motion. Randomizing which whole-object turn comes next changes the route, not the shape; the trial changes neither the library nor any default.

The opposite-side return holds for any positive reciprocal odds. With [golden then plastic on the same azimuth](#a-pair-is-two-reflections-on-one-meridian), [one probe arrow returns after every pair](#what-changes-when-the-observer-changes), but the [whole frame never returns exactly](#why-no-exact-return-is-possible). What singles out golden and plastic is the [unit orbit radius and unit plane distance](#what-do-the-scaled-orbits-measure), respectively.

## Why no exact return is possible

A near return computed in floating point does not decide this question. In the complex coordinate for the meridian, set
$$
z_m=e^{2i\beta_m}=\frac{\sqrt m+i}{\sqrt m-i},\qquad \lambda=\frac{z_\rho}{z_\phi}.
$$
Here north is 1. The even positions are $\lambda^N$ and the odd positions are $z_\phi\lambda^{-N}$. We can rule out equality to 1 using an algebraic conjugate.

Let $K=\mathbb Q(\rho)$. Its degree over $\mathbb Q$ is three, since $X^3-X-1$ has no rational root. It cannot contain the quadratic field $\mathbb Q(\phi)$ because two does not divide three. Thus $X^2-X-1$ remains irreducible over $K$. In $K(\phi)$ there is a field automorphism fixing $\rho$ and sending $\phi$ to $-1/\phi$. Extend this map to the algebraic numbers used in $z_m$. The image of $\sqrt\rho$ is still real, and the image of $i$ is $\pm i$, so $|z_\rho'|=1$. The image of $\sqrt\phi$ is one of $\pm i/\sqrt\phi$. Hence $|z_\phi'|$ is one of $(1+1/\sqrt\phi)/(1-1/\sqrt\phi)$ and its reciprocal. Neither is one.

If an even return existed, $\lambda^N=1$ for $N>0$, forcing $|\lambda'|^N=1$, which contradicts $|\lambda'|=1/|z_\phi'|$. If an odd return existed, $z_\phi\lambda^{-N}=1$ for $N\ge0$, forcing $|z_\phi'|^{N+1}=1$, again impossible. The same reasoning excludes $-1$ for the meridian coordinate. The irrational rotation of the meridian therefore visits positions arbitrarily close to both poles. An exact return of the oriented frame or its signed quaternion would necessarily return the north arrow. This proves all three non-return results.

The small discrepancy at 64 pairs has a useful exact control. Keep golden fixed and choose the second odds to be $\cot^2(\beta_\phi+\pi/64)=1.324728297145509\ldots$. That is about 7.8 parts per million above plastic. Then the physical frame closes *exactly* in 64 pairs with signed rotor $-1$, and the signed rotor returns to $+1$ in 128. Thus 64 is a well-resolved near resonance of the true plastic choice.

<a id="azimuth-closure"></a>
## An exact 64-pair return with the two morphic numbers fixed

Hold the golden azimuth at $28^\circ$ and move the plastic azimuth by a signed angle $A$. Keep the two axes fixed in the laboratory throughout each run. Each has its original tilt $\beta_m=\arctan(1/\sqrt m)$ from north. Let $\delta$ be the unsigned angle between the axes and let $e=(n_\phi\times n_\rho)/\sin\delta$. The dot product and quaternion product give

$$
\cos\delta=\frac{\sqrt{\phi\rho}+\cos A}{\sqrt{(1+\phi)(1+\rho)}},
\qquad Q=n_\rho n_\phi=-\exp(e\delta).
$$

The physical frame advances through $2\delta$ about $e$ each pair. Holding the tilts fixed restricts $\delta$ to $[\beta_\rho-\beta_\phi,\beta_\rho+\beta_\phi]$, about $[2.812610707^\circ,79.158025961^\circ]$. At **one** accumulated revolution in 64 pairs, the required separation would be $180^\circ/64=2.8125^\circ$. The original common azimuth already minimizes $\delta$. Rotating either way moves that particular near miss farther from exact closure.

For $k$ accumulated revolutions in $N$ pairs, an exact setting exists when $k\pi/N$ is in that interval. Invert the dot product to obtain the design equation

$$
\cos A_k=\sqrt{(1+\phi)(1+\rho)}\,\cos(k\pi/N)-\sqrt{\phi\rho}.
$$

For $N=64$ the permitted integers are exactly $k=2,\ldots,28$. Each gives two mirror gaps, $\pm A_k$ modulo $2\pi$. The frame first returns after $64/\gcd(k,64)$ pairs. The full labeled north-pointing frame therefore first returns at pair 64 for **13 gap magnitudes** ($k=3,5,\ldots,27$), or **26 signed settings**. The angles printed below are approximations to the formula.

| $k$ | Magnitude of the relative azimuth | First frame return in pairs | Signed rotor at 64 pairs |
| ---: | ---: | ---: | ---: |
| 2 | $7.653123054^\circ$ | 32 | $+1$ |
| 3 | $12.506857485^\circ$ | 64 | $-1$ |
| 28 | $169.344557008^\circ$ | 16 | $+1$ |

Here $Q^{64}=\exp(ek\pi)=(-1)^k$ for either mirror setting. All first returns at 64 end at $-1$, with the signed attitude first returning to $+1$ at 128 pairs. Defining both positive half-turns as in the single-turn experiment fixes the signs at intermediate samples. In the $k=3$ case the frame takes the equivalent of three full revolutions in pair increments. The north tip at pair boundaries visits the 64 equally spaced sites on its circle, stepping three sites at a time. In three dimensions, the two individual half-turns travel around their respective axes between those observations.

At the tuned gaps the new pair axis generally tilts out of the horizontal plane. Its probe arrow returns after every pair. North traces a smaller circle at a fixed nonzero projection onto $e$ and returns with the frame. At every odd endpoint the single outstanding half-turn flips that projection, so north cannot already be home there. A dilation on both steps gives the nonzero arrow a length multiplier $(\phi\rho)^{64}\approx1.55277338\times10^{21}$ even when the frame closes. Observing direction, radius, and the signed attitude gives three separate answers to “home.”

### Why storing the winding integer matters

An exact tuning can be stored as the integer $k$ and the choice of mirror sign, evaluating the algebraic $\cos A_k$ as needed. In fact, for these two exact tilts **a rational number of degrees of azimuth can never produce a rational number of degrees of axis separation**.

To prove it, suppose both angles were rational multiples of $\pi$. A cyclotomic field $E$ contains $c=\cos\delta$, $d=\cos A$ and $\phi=2\cos(\pi/5)$. The cubic $X^3-X-1$ is irreducible over $\mathbb Q$ by the rational root test. Its discriminant is $-23$, so each of its root fields is a nonnormal cubic. A cyclotomic extension is abelian, hence all of its subfields are normal. Consequently the cubic has no root in $E$ and remains irreducible over $E$. Adjoining $\sqrt\phi$ has degree at most two and still cannot introduce a root of degree three. But the dot-product equation gives $x=\sqrt\rho$ the quadratic relation

$$
\big[c^2(1+\phi)-\phi\big]x^2-2\sqrt\phi\,d\,x+
\big[c^2(1+\phi)-d^2\big]=0.
$$

Its coefficients cannot all vanish, since the middle one would force $d=0$ and the other two would force $\phi=0$. Then $\rho=x^2$ has degree at most two over $E(\sqrt\phi)$, a contradiction. At a tuned gap, $\cos A_k$ and $e^{iA_k}$ are algebraic. The complex Gelfond–Schneider theorem applied to $(-1)^{A_k/\pi}$ even implies that $A_k/\pi$ is transcendental. Store the winding and mirror sign, not a rounded angle. [Gelfond–Schneider theorem, Evertse, Theorem 4.14](https://www.math.leidenuniv.nl/~evertsejh/dio12-4.pdf)

## What changes when the observer changes

**Switch the probe to the pair axis $b$.** Each half-turn sends $b$ to $-b$ or back. This arrow comes **exactly** home after every complete pair. Its returning direction hides all the accumulated twist about it. With a full labeled frame that twist is measurable. With signed quaternions the two possible lifts of any one frame can also be distinguished, once an initial sign and a continuous path have been chosen. At even endpoints the original north arrow is perpendicular to $b$, so its angular error happens to equal the frame error. For an arbitrary observed arrow this equality need not hold.

**Look during the turns.** At step boundaries the north arrow is dense on one great circle. During continuous positive half-turns its path becomes dense on the *whole* unit sphere. To see this, let $C=b^\perp\cap S^2$ be the meridian. At fraction $\theta/\pi$ of a golden turn the closure of the possible arrow positions is $R_{n_\phi}(\theta)C$, since its initial directions are dense in $C$. For any proposed direction $w$, the continuous function $w\cdot R_{n_\phi}(\theta)b$ has opposite values at 0 and $\pi$, and hence has a zero. At that phase $w$ belongs to the rotated meridian. The actual trajectory is a countable union of arcs of area zero. Its closure fills the sphere.

It still never hits north after departure. During an open half-turn starting at a meridian vector $v$, the component along $b$ is $\sin\theta\, b\cdot(n_m\times v)$. This is nonzero unless $v$ is parallel to the active axis. In that exceptional case the vector stays on the axis and the axis differs from north. At the endpoints the conjugate proof applies. An angular tolerance or pixel can of course report “home” repeatedly.

**Inspect the signed state in $S^3$.** The even samples are dense on the circle spanned by $1$ and $b$. The odd samples are dense on the orthogonal great circle spanned by $n_\phi$ and $n_\phi b$. Under the map $q\mapsto q b q^{-1}$, the first circle maps to $b$ and the second to $-b$. These are a pair of Hopf fibers, linked once in $S^3$. During a pair the $b$-probe follows the same two great semicircles every time. Their union is a simple closed curve on $S^2$. At each phase, varying the pair count fills its entire circle fiber in closure. The closure of the continuous signed trajectory is therefore the circle bundle over that loop, a torus. This is a concrete instance in which the same drive has a periodically returning probe, a dense full-sphere arrow scan, and a two-dimensional closure for its signed attitude. [Quaternion Hopf map](https://nilesjohnson.net/hopf-production.html) · [Linked fibers and the stereographic picture](https://nilesjohnson.net/hopf-articles/Treisman_Guide-to-Hopf-fibration.pdf)

The closed $b$-probe path gives a geometric interpretation of the remaining rotation. Along each segment its angular velocity axis is perpendicular to the probe. Any carried tangent vector $v$ therefore has velocity $n_m\times v$ normal to the probe sphere. This is parallel transport. At the end of the loop the physical frame has acquired its $2\delta$ twist. With the outward orientation of the sphere and $b=k\times u$, the two sides of the spherical lune have unit areas $2\pi+2\delta$ and $2\pi-2\delta$. The positively enclosed area is $2\pi+2\delta$, equal to the twist modulo $2\pi$. Its half is the signed quaternion phase $\pi+\delta$. At equal axis tilts the path becomes a full great circle, the physical twist is zero, and the two positive half-turns give the signed rotor $-1$ exactly.

Sampling just after both turns hides the full-sphere scan. Watching only an axis arrow hides the frame twist. Measuring only the projected silhouette hides the plastic tangency.

### Can one arrow bring the frame home?

**Yes, if the arrow labels the axes.** In a three-dimensional tangent
space carry $(1,2,0)$ instead of an axis. For the paths below, the two
nonzero entries locate and orient the first two axes on return. Their
cross product supplies the third. This mark takes 24 values, the same
five-bit minimum as the whole frame. An axis alone takes six values:
enough to follow that axis, not enough to switch to another after restart.

In ambient dimension $d+1$, start at normal $e_0$ and walk between
orthogonal signed coordinate normals by short great-circle arcs. On
$a\to b$ carry a tangent vector by
$$
v\longmapsto v-(v\cdot b)(a+b).
$$
Indeed $b$ follows the unit velocity of the arc to $-a$, with derivative
normal to the sphere; the common directions stay fixed. Projecting onto
the new plane instead would delete $b$. Turning keeps all $d$ dimensions.

On return to $e_0$ the tangent frame is a signed permutation of determinant
one: the ambient turns preserve orientation and fix the normal in total.
Every such frame occurs. The triangle $L_{ij}:e_0\to e_i\to e_j\to e_0$
sends $e_i\to e_j$, $e_j\to -e_i$. These swaps realize every permutation
up to signs, and their squares correct any even set of signs. Thus for
$d\ge1$ there are exactly $2^{d-1}d!$ restart states. No two can merge
if the caller may later ask for any laboratory component of any carried
axis: some matrix entry differs.

In rank one nothing turns; in rank two a signed angle suffices. In rank
three take $L_{12}$ then $L_{23}$, or the reverse order. Both rotations
have trace zero (angle $120^\circ$), but $e_1$ arrives at $e_3$ or $e_2$.
Next walk to normal $e_3$ and read the carried arrow's $e_0$ component: **−1 or 0**.

The integer mark $(1,2,\ldots,d-1,0)$ always works: the permutation
and all but one sign determine the last sign by orientation. Its peak
$d-1$ is minimal for $d\ge2$. With a smaller peak, if zero occurs,
some magnitude repeats; otherwise there are at most $d-2$ magnitudes.
Either way two distinct reflections fix the mark: flip a zero, or swap
equal magnitudes with matching signs (two zeros also admit two flips).
Their product is a nonidentity proper motion fixing the mark. For example,
$(1,1,0)$ misses the swap of the first two axes with reversal of the third.

If only the **plane** must return, $e_0\to e_d\to -e_0$ also qualifies.
It reverses just the unmarked axis. This doubles the possibilities and
costs exactly one more bit. Without that bit the mark needs $d$ different
nonzero magnitudes: now even a single reflection must be detectable.

`cargo test --locked --offline --example turn_reach one_mark_restarts`
compares all 24 decodings with direct arc transport and checks the next
reading. The restriction to coordinate arcs matters: an unrestricted
rotation about a single mark can leave it unchanged.
