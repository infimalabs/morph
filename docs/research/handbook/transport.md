# Measured transport

**Fix an aperture and the readings change. Fix a percentile and the
aperture changes.** To recover a point rather than a percentile, keep
its position along the projection line too. Inverting an encoding
recovers what was measured; it doesn't improve the measurement.

<a id="reversible-transport"></a>
## Reversible transport of a measured state

### One ball gives opposite biases at its skin and in its bulk

View a uniform unit ball along $z$. The [projection laws](../identities/ball.md#skin-disk-and-bulk-follow-the-powers-one-half-one-and-three-halves)
give the fractions inside squared radius $t=x^2+y^2$:

$$
F_g(t)=1-(1-t)^g,\qquad S=F_{1/2},\quad D=F_1,\quad V=F_{3/2}.
$$

At $t=9/25$ the skin, disk and bulk read $1/5,9/25,61/125$.
Indeed $S<D<V$ throughout the interior since $0<1-t<1$.
For a plane receiver this strict ordering [singles out dimension three](../identities/ball.md#skin-and-bulk-lean-opposite-ways-only-with-one-direction-out-of-view).
The [equal-error apertures](../identities/ball.md#the-balance-cuts-are-golden-and-plastic)
solve $F_g(t)=1-t$ at **different** circles: $t=\phi^{-1}$ for skin,
$1/2$ for disk and $\rho^{-3}$ for bulk. [Dişkaya and Menken, §4.7](https://www.josa.ro/docs/josa_2021_4/a_01_Diskaya_883-894_12p.pdf)
instead compare a spherical shell and an inscribed ellipsoid of equal volume.

**Which reading detects a stretch?** Multiply $z$ by $\lambda>0$,
keeping the silhouette fixed and sampling uniformly on the new body.
Chord lengths and volume scale together, leaving $V$ unchanged. The
surface graphs $z=\pm\lambda\sqrt{1-t}$ give area density proportional
to $\sqrt{1+(\lambda^2-1)t}/\sqrt{1-t}$. For $\lambda_2>\lambda_1$
the density ratio increases strictly with $t$. After normalization
it crosses one once, from below, so every interior skin fraction falls.
The golden skin reading therefore identifies the sphere among these
axial spheroids; bulk alone cannot.

### Which inverse does the family supply?

To send a percentile from source $A$ to receiver $B$, solve
$F_{g_B}(t_B)=F_{g_A}(t_A)$. Substitution gives

$$
t_B=F_{g_A/g_B}(t_A),\qquad
F_h\circ F_g=F_{hg},\quad F_g^{-1}=F_{1/g}.
$$

The bulk aperture $9/25$ becomes **disk** area $61/125$; return by
$1-(64/125)^{2/3}=9/25$. To carry that mass directly into the **skin**
use $F_3$, not $F_{3/2}$; return by $F_{1/3}$. For continuous strictly
increasing cumulative laws this is $P_B^{-1}\circ P_A$. Splitting an
atom needs a within-atom address or a randomized coupling.

**Characterization.** Taking $u$ then $v$ of what remains gives
$u\oplus v=u+(1-u)v$. On $[0,1)$, $H(t)=-\ln(1-t)$ converts this
operation to addition. For a continuous increasing bijection of
$[0,1]$ respecting successive takes, $H\circ F\circ H^{-1}$ is
continuous and additive on the nonnegative reals. It must multiply
by some $g>0$, giving precisely $F_g$ by continuity at one. This is a
law for relative takes, not arbitrary nested intervals.

In $H$ coordinates the [cubic scale](../../../src/cubic.rs) $r^3=1+qr$,
$-2\le q\le2$, reverses at the **same charge**: $s=1/r$ satisfies
$s^3+qs^2=1$. Negating $q$ generally fails. In [ordered shares](../../../src/split.rs)
reciprocation exchanges weights, not the payloads or their labels.
One interior pair determines $g=H(F_g(t))/H(t)$; neither endpoint
does. Evaluate with `-expm1(g * log1p(-t))` below one. If rounding
saturates at one, retain the log remainder to invert.

### What the inverse family does to the balanced aperture

At balance, $F_g(t)=1-t$ implies $F_{1/g}(1-t)=t$. The oriented
outside-to-inside odds $m=(1-t)/t$ reverse to $1/m$. Substitution gives

$$
g(m)=\frac{\ln(1+m)}{\ln(1+1/m)},\qquad g(1/m)=1/g(m).
$$

The numerator increases and the positive denominator decreases.
For $(1/\phi,1/\rho,1,\rho,\phi)$ the exponents are
$(1/2,2/3,1,3/2,2)$. Thus the plastic bulk balance at $\rho^{-3}$
returns to $\rho^{-2}$. Calibration preserves reciprocals but not
products: $g(\phi\rho)\approx2.99111937$ while $g(\phi)g(\rho)=3$.
Compose exponents, not target odds.

### Flatten a point, then restore it

Send the azimuth and disk radius $\sqrt{V(t)}$. At fixed $t$,
uniform bulk is uniform along the chord, so
$h=z/\sqrt{1-t}$ is uniform on $[-1,1]$ independently of the disk
point. Return by inverting the percentile and multiplying $h$ by the
restored half-chord. Use Cartesian coordinates at the center and
$h=0$ on the rim, where depth is forced.

For $(3/5,0,\pm2/5)$ the pixel is $(\sqrt{61/125},0)$ either way.
A sign selects between those two points. Without that promise every
height in $[-4/5,4/5]$ fits; the full inverse needs $h$, here $\pm1/2$.

### Finishing both cuts versus repeating just the first

Put $t=1/\rho$. Two binary recipes give the same ordered widths
$t^3,t^4,t^5$ after both cuts. Rescale boundaries $t^3,t$ into each
parent area interval: by induction every completed generation agrees.
Repeat just the first cut instead and the splits $(t^3,t^2)$ and
$(t,t^5)$ have no shared interior boundary even at depth two. In the
first tree the residual address of $t$ enters a [two-cycle](../recursive/ring/refinements.md):
arbitrary precision needn't mean a finite decision. In a ball, matching
area and volume totals likewise needn't match [the interfaces](../recursive/ring/ball.md).

### A reversible exchange of neighboring values

Give adjacent cells positive masses $p,q$ and real readings $x,y$. Move the weighted mean inward and keep one signed detail between the children:

$$
\mu=\frac{px+qy}{p+q},\qquad d=\sqrt{\frac{pq}{p+q}}\,(x-y),\qquad
px^2+qy^2=(p+q)\mu^2+d^2.
$$

Recover the gap $e=d\sqrt{(p+q)/(pq)}$, then
$x=\mu+qe/(p+q)$ and $y=\mu-pe/(p+q)$. An $N$-leaf tree needs one
mean and $N-1$ signed details for arbitrary inputs. Constant regions
have zero detail. This weighted Haar transform also works with Hilbert
norms; categories require an encoding. See [Sweldens on lifting](https://cm-bell-labs.github.io/who/wim/papers/lift2.pdf).

For positive normalized masses $a,b,c$ use left minus right. Write
$(D_P,d_P)$ for the contrasts $A\mid BC,B\mid C$ and $(d_O,D_O)$
for $A\mid B,AB\mid C$. The root mean agrees. Substitution gives

$$
\begin{pmatrix}d_O\\D_O\end{pmatrix}
=\begin{pmatrix}h&-j\\j&h\end{pmatrix}
\begin{pmatrix}D_P\\d_P\end{pmatrix},\qquad
h=\sqrt{\frac{b}{(a+b)(b+c)}},\quad j=\sqrt{\frac{ac}{(a+b)(b+c)}}.
$$

Since $a+b+c=1$, $h^2+j^2=1$ and the transpose inverts the turn.
For $(a,b,c)=(t^3,t^4,t^5)$ the squares are $t,t^5$, so the angle
is $\arctan(t^2)$ **in the space of signal differences**, not a
spatial rotation. A [transfer](../recursive/ring/transfer.md) must
also account for the receiver's old contents. Keep the sites fixed:
moving the [display boundary](../recursive/port-meter.md#fixed-crossing-or-moving-display)
can change displayed stock without any transfer.

<a id="connected-balls"></a>
## Connecting occupied cores across two golden surfaces

The [coupled balls](../recursive/coupling.md) use two core registers
with plastic widths $(\rho^{-3},\rho^{-4},\rho^{-5})$ and two skins
with golden widths $(\phi^{-2},\phi^{-2},\phi^{-3})$. Push one core
letter across both skins into the far core, preserving each destination's
old word underneath. These three transfers $U$ restore both skins.
With response $W$ the [whole exchange](../recursive/heartbeat.md#one-exchange)
is $U^{-1}WU$.

From cores `BC`, `CA` and skins `A`, `C`, the arriving `B` makes
`BCA`. Return `B` and restore the input, or interchange the first
two letters and return `C` to leave `CC`, `BA`. Both have zero net
crossings. A receipt needs another register.

For physical points, exchange just the leading percentile intervals.
Keep each point's own local percentile, azimuth and signed depth
fraction. One percentile expands by $p_j/p_i$ and the other contracts
by $p_i/p_j$: joint volume is preserved. An exact point needn't
identify the finite message. With midpoint tails the empty word and
every repetition of `BA` have rank $1/2$; [termination must travel](../recursive/heartbeat.md#what-must-travel-to-deliver-a-point).

On a triangle a letter can return with every register restored and
signed currents $(1,1,1)$. Swap equal-area labels `A,B` at one interface:
every out-and-back test still succeeds, but `B` returns as `A` around
the circuit. Invertible links don't guarantee consistent routes.

<a id="angular-resolution"></a>
## How much direction can one fixed equator carry?

Take a sphere of radius $R>0$ in $d\ge3$ dimensions. A fixed two-plane
is a hyperplane only at $d=3$. In units of $R$, an azimuth $\alpha$
leaves an entire open ball of choices:

$$
w\ \longmapsto\ \big(\sqrt{1-\|w\|^2}\cos\alpha,
                      \sqrt{1-\|w\|^2}\sin\alpha,\ w\big),
\qquad w\in B^{d-2}_{\mathrm{open}} .
$$

Already at $d=3$ the residual is an interval. Keeping projected radius
as well leaves $S^{d-3}$ over an interior pixel on the skin or $B^{d-2}$
in the solid. At zero projection phase is undefined.

**Budget.** A radius-length of arc per axis buys six axes since
$dR\le2\pi R$. But a tagged axis and one of $M$ levels need $dM$
states, a joint vector $M^d$. Covering a solid ball to Euclidean
error $\varepsilon R$, $0<\varepsilon<1$, requires at least
$\varepsilon^{-d}$ centers by volume. [Angular budgets](../recursive/angular-budget.md)
· [Vershynin on covering](https://www.math.uci.edu/~rvershyn/papers/HDP-book/HDP-2.pdf)

**Signal.** Two independent uniform surface directions collide in $K$
equal phase bins with probability $1/K$ by symmetry. Normalize independent
standard Gaussians and group the first two squares against the rest:
$T=\|P_2X\|^2/R^2\sim\mathrm{Beta}(1,(d-2)/2)$.
See [Stam on uniform spheres](https://doi.org/10.2307/3213932).
Thus the chance of lying within $\alpha\in(0,\pi/2)$ of the circle is
$P(T\ge\cos^2\alpha)=(\sin\alpha)^{d-2}$. For a hyperplane, the chance
of being **farther** than $\alpha$ is at most $1/(d\sin^2\alpha)$
by the mean squared normal component $R^2/d$.

The disk through the projected tip has mean area $2\pi R^2/d$ by
symmetry. This equals $R^2$ at $d=2\pi$ in the continued beta law.
For solid sampling the mean becomes $2\pi R^2/(d+2)$, moving the
crossing to $2\pi-2$. Neither crossing supplies fractional axes.

For two independent surface samples in the same phase bin the expected
normalized dot product is

$$
\left[\frac{\sqrt\pi}{2}\frac{\Gamma(d/2)}{\Gamma((d+1)/2)}
\frac{\sin(\pi/K)}{\pi/K}\right]^2 .
$$

The hidden coordinates have conditional mean zero. Averaging $\sqrt T$
gives the gamma factor and averaging a unit phasor over one bin gives
the sinc. Independence squares their product. With 64 bins agreement
falls from 0.6164 at $d=3$ to 0.01577 at $d=100$ despite identical
collision probabilities.

**Resolution.** Two phases separated by $\Delta$ at projected radius
$s$ have disjoint planar error disks exactly when
$s\sin(\Delta/2)>\eta$, since the chord must exceed $2\eta$. For
$0<\eta<R\sin(\Delta/2)$ the beta tail gives the resolvable fraction

$$
\left(1-\frac{\eta^2}{R^2\sin^2(\Delta/2)}\right)^{(d-2)/2}.
$$

<a id="multiple-equators"></a>
## One point seen from a third equator

In a common frame freeze either $(3/5,0,2/5)$ or $(3/5,0,-2/5)$ in a unit solid ball. The first neighbor reads the same signed disk position $(3/5,0)$, phase zero, and radial bin B in both trials. Carry B through the six outward transfers. Its delivery tells the third observer nothing that distinguishes the two points.

Give the third observer an independent view of the frozen source at stroke 6. In the $xz$ plane the phases are $\pm33.6901°$ but both radial bins are B. With axes $((e_x+e_z)/\sqrt2,e_y)$ both phases measure zero but the bins are B and A. Six reverse transfers restore every transport word; keeping the recorded measurement takes separate memory. [Check both projections and the return](../recursive/view-heartbeat.md#walk-the-two-points)

Signed rows $M$ separate $x,y$ iff $M(x-y)\ne0$. One plane containing
a known nonzero difference suffices for that pair. For arbitrary points
in a $d$-ball require rank $d$, attainable in $\lceil d/2\rceil$
two-plane views. Angles alone miss positive rescaling, centered rings
miss antipodes, and [noise](../recursive/view-heartbeat.md#how-many-views)
requires separation beyond the combined errors.

With [two bits](../recursive/view-heartbeat.md#equal-budget-trial),
two signs can reveal more of a multidimensional residual than four
levels of one coordinate. Sharing one exposure across axes can reverse
the choice at higher noise.

```sh
cargo test --locked --offline --test research_witnesses -- point_exchange_keeps_depth_and_receipt_separate mirrored_heartbeat fixed_angle_views
```
