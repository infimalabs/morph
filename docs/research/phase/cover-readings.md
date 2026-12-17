# Cover readings: spacing, sheets and persistent addresses

A turn can be an exact permutation without giving a spacing guarantee after a chart change. The [turn proofs](../../proofs/turn.md) establish the arithmetic; the replays here specify the observation, chart and sample.

What dot sizes close the last hole of these covers is a separate question, in [fill sizes](fill-sizes.md).

## Which parts of a two-clock cover belong together?

**Arithmetic belongs in [`ring::Heptagon`](../../../src/ring.rs).** **Proved.** With $t^3=1+2t-t^2$, a clock pair $(i,j)$ represents $it+jt^2$. Subtracting a whole turn $k$ gives the exact triple `Heptagon([-k,i,j])`. Its norm is the determinant of multiplication by that triple on $1,t,t^2$, hence an integer. It is nonzero for a nonzero triple: the monic cubic has no rational root (neither $1$ nor $-1$ works), so the power basis is independent. This bounds the product of the three algebraic readings away from zero, **not** the Cartesian distance after a longitude, height and radius map. Fourteen sides give no second ring: the half angle [renames each address and moves none](shell/growth.md#counting-the-triangles-twice).

Prepare the roots once: the viewer uses [`MonicLaw`](../../../src/experimental/laguerre.rs) on `[-1,-2,1]`, eight plus and minus ticks from zero, then the root sum $-1$; `roots.map(|t| element.at(t))` gives the readings. [`UnifiedLaw::cyclic_rests`](../../../src/experimental/unified.rs) at $(1,-2)$ is another library route. **Proved.** Real roots make the exact Laguerre radicand nonnegative, **not** every labelled tick finite: at the simple root $1$ of $x^2-1$ the minus denominator is zero. Neither the trace nor the norm is computed by multiplying rounded roots.

**Keep strip reduction private to the covering.** Let $R=(t_2-t_1,t_2^2-t_1^2)$ measure reach and $H=(t_3-t_1,t_3^2-t_1^2)$ measure climb. **Proved.** The area of their integer basis is the absolute Vandermonde determinant, $7$, so the measured cover uses width $W=\sqrt{7n}$. Subtracting and adding entire integer basis vectors preserves determinant magnitude one. Preparation chooses two positive-climb steps $p,q$ with opposite reaches $r=Rp>0$, $-l=Rq<0$, both magnitudes below $W$ and $r+l\ge W$. This is reduction of *two* linear forms; `cut::Chain` transports shares and is not this operation. No general public reducer on arbitrary floating forms: a singular or wrongly oriented input need not terminate by the same argument.

**Keep the successor with that prepared basis.** For a reach $s$ in the half-open strip $[0,W)$, take $p$ if $s+r<W$, otherwise $q$ if $s-l\ge0$, otherwise $p+q$. **Proved.** The first two tests cannot both pass, and the sum step stays in the strip when neither fits. Read reach from the integer pair, not an accumulated floating displacement. This sequential walk is not `Partition::locate` or a random-access `turn(i)`; caching dots for indexed lookup is a caller choice. Neither the step preparation nor the walk warrants a separate public primitive for this one covering.

**Decline an automatic law selector.** **Proved.** A small discriminant means a small covolume of the chosen power basis: here $\sqrt{49}=7$. The discriminant of an arbitrary power basis need not equal the field discriminant. Neither determines the closest pair in a particular chart, especially at its axis or center. Keep the law explicit; comparing candidates for a chart is a measurement, not a runtime rule that selects a field by degree. None of these choices requires morphs in general to have a strip, a sphere or fixed rays.

Replay `cargo test --locked --offline --features experimental --lib heptagon_`: it checks ring reduction, checked overflow, and the exact trace and norm against all three numerical readings across the turn seam.

### Does the discriminant predict the spacing in the ball?

**Measured, not a chart bound.** Place 32,768 dots of `covers::cubic` in the unit ball by longitude, equal-area height and equal-volume radius. For each dot find its nearest *other* dot in Euclidean distance. Divide by $s=(4\pi/(3N))^{1/3}$, then take sorted entry $\lfloor N/100\rfloor$ (zero based). The first percentile follows the raw-reading floor $\sqrt3/D^{1/6}$ far better than the worst pair does. These are seven representative cubics $x^3+ax^2+bx-1$, not seven optimal ball covers. Swapping reach and climb tests the other orientation with the same turn.

| $(a,b)$ | $D$ | Flat floor | Ball first percentile, native / swapped | Native dots below $0.7s$ / $0.8s$ |
|---|---:|---:|---:|---:|
| (1,−2) | 49 | .905 | .904 / .905 | 15 / 30 |
| (0,−3) | 81 | .833 | .832 / .833 | 10 / 59 |
| (1,−3) | 148 | .753 | .754 / .753 | 27 / 6567 |
| (−1,−4) | 169 | .737 | .738 / .737 | 22 / 10718 |
| (0,−4) | 229 | .700 | .709 / .701 | 57 / 5640 |
| (2,−3) | 257 | .687 | .688 / .688 | 1721 / 19722 |
| (1,−4) | 321 | .662 | .673 / .664 | 1112 / 10447 |

**Where those neighbours sit.** For the native orientations at 49, 81, 148 and 169, count a dot when its nearest distance lies within $0.01s$ of the floor. More than 90% of those dots are at least three spacings from the longitude axis. Their wrapped address differences all have absolute integer norm one. In over 95% of them the smallest of the radial, meridional and longitudinal contributions to the chord is at least 70% of the largest. These are the balanced directions suggested by equality in AM–GM. Their populations are *not* constant: about 4% of the whole cover at 169 versus 16% at 81. Neither this count nor the percentile is a theorem for other sizes.

The apparent crowding threshold depends on what is counted. At $0.7s$ the floor is just above the cutoff for 229 and below it for 257: the cutoff now admits ordinary near-floor pairs, not just outliers. At 257, over 90% of the 1,721 affected dots are at least $3s$ off the axis. At $0.8s$ the increase is already visible at 148. A bigger discriminant need not give *more* dots below either cutoff. Replay: `cargo test --release --locked --offline --features experimental --lib spacing_by_discriminant -- --nocapture`.

**One axis swap at 512 dots.** Keep $x^3+x^2-2x-1$ and its turn;
exchange reach and climb *before* dealing. The strip may admit a different
set of addresses. For any fixed address difference the exact product is
unchanged: the swap only exchanges its two nonangular embeddings.
The replay checks the rounded shares against the linear readings and
the midpoint rank before placing any point.

| Pairs at 512 dots | Flat minimum, either order | Ball minimum, native / swapped |
|---|---:|---:|
| Polar: an endpoint in the lowest or highest sixteenth of height, neither central | 1.169 | 0.769 / 0.791 |
| Seam: endpoints in opposite outer sixteenths of turn, neither polar nor central | 2.279 | 0.908 / 0.919 |
| Centre: an endpoint in the first sixteenth of volume | 1.169 | 0.728 / 0.641 |

Flat distances use the three embedding differences after wrapping the
turn, in units of $\sqrt[3]7$; ball distances use ball spacing $s$.
The nearest central pair changes from $(0,0),(-5,-9)$ to $(0,0),(-1,1)$.
All six ball minima come from unit differences; the polar and central
ones fall below the lattice floor. Keep the polynomial explicit and
measure the placed neighbours: neither order wins all three comparisons.
Replay `cargo test --locked --offline --features experimental --lib swapping_cubic_axes_changes_placed_neighbours`.

## Does a marked golden disk keep its order when its edge fills a ball?

[`golden_lift::sample`](../../../src/experimental/golden_lift.rs) gives one disk sample a persistent pair of whole numbers, a Lambert sphere position and a ball position. Enumerate the first quadrant by completing each successive square. **Proved.** Neither the pair nor its golden longitude depends on the count. Color or ownership can stay on the pair. With disk area share $s=(i+1/2)/n$, Lambert sends the center to the south pole and the rim to the north, at height $2s-1$. This is the Fibonacci sphere, not a second deal.

To lift the same material, read $w=\{1/2+at+bt^2\}$ on its address $(a,b)$, using word-grid turns for $t=2\cos(2\pi/7)$. Write $u=\sqrt{1-s}$. The volume depth and north-cap share are $d=u\min(2w,1)$ and $h=u\min(2-2w,1)$. Put the dot at radius $(1-d)^{1/3}$ and vertical direction $1-2h$. **Proved.** At admission both $d$ and $h$ start at zero. An old dot moves continuously with $n$: its turn and $w$ stay fixed, and $\max(d,h)^2=1-s$ recovers its age. The diagonal $w=1/2$ is not a shell. Both triangles of the $(d,h)$ square have unit absolute Jacobian from $(s,w)$; uniform independent shares would therefore give uniform volume. That does not prove finite-prefix spacing or smooth nearest-neighbor order.

**One spacing at the admission edge.** At 16,384 dots label $w<n^{-1/3}$ skin *for observation only*. **Proved.** At fixed $w$, radius varies with age; no radial cutoff is used. Apply the same test to the [two-clock ball](../../../src/clocks.rs) by inverting the chart: $w=d/(2h)$ when $d\le h$, otherwise $1-h/(2d)$. Distances below are closest pairs within the entire group divided by $(4\pi/(3n))^{1/3}$. To test for rows separately, take the nearest 1,024 members to $(0.65,0,0)$, or all members for the smaller skin sample. Report the largest $|\sum e^{2\pi i k\cdot p}/m|^2$ across 384 Fibonacci directions and frequencies 0.75, 1 and 1.25 per spacing. Golden lock is the magnitude of mean longitude after subtracting the native golden turn in arrival order.

| At 16,384 | Members | Closest | Local peak | Golden lock |
|---|---:|---:|---:|---:|
| Lift, skin | 648 | 0.296 | 0.0142 | 1.000 |
| Lift, bulk | 15,736 | 0.087 | 0.0085 | 1.000 |
| Two clocks, skin | 645 | 0.971 | 0.0170 | 0.014 |
| Two clocks, bulk | 15,739 | 0.365 | 0.0246 | 0.001 |

**Proved.** The golden longitude survives in **both** groups by construction. The cubic supplies a separate gate reading; there is no emergent switch to plastic in the interior. **Measured.** The control reads the all-real cubic on two integer coordinates in both groups. It wins on closest pairs but has the larger sampled peak. **Interpretation.** Three spatial coordinates therefore do not force a unique degree-three ordering; nor does the smaller peak demonstrate a quasicrystal or the absence of rows. Replay `cargo test --features experimental --release --lib golden_lift -- --nocapture`.

**Radial negative control.** On the shell-free concentric prefix, divide *after* placement at radii 0.50, 0.80 and 0.95. Correlate azimuth with signed candidate turns using original indices (not compressed band ranks). For $n=16{,}384$, the two reciprocal plastic powers beat golden in *all four* disk bands; in the ball the reciprocal quartic powers of the generator beat both golden and plastic in every band. An imposed golden outside/plastic inside control is recovered under the identical subsampling. This is an angular readout, not a count growth rate. Replay `cargo test --features experimental --lib which_turn_explains_each_radial_band -- --nocapture`.

On the Lambert sphere the same marks let us test two different questions:
[which gap wins at each latitude](closest-pairs.md#can-latitude-alone-pick-the-nearest-site)
and [how many sites lie in a cap](closest-pairs.md#how-far-off-can-a-regional-count-be).

## When does a large dot on the golden disk sit next to a small one?

Hold the disk fixed. Dot $i$ has angle $i/\varphi$ turns and radius $\sqrt{(i+1/2)/N}$. Only its drawn width changes: the Lab uses $0.5+1.25 B(i\Delta)$, where $\Delta=1/\varphi-1/\rho$, $\rho^3=\rho+1$ is the plastic constant, and $B(u)=2\operatorname{dist}(u,\mathbb Z)$. This is the **folded phase difference** of the two turns. A gap of $g$ addresses advances their signed difference by $g\Delta$ turns. Near half a turn large and small exchange places; near a whole turn neighbours have similar widths.

**Proved for uniform starting phase.** Let $t=\operatorname{dist}(g\Delta,\mathbb Z)$. Over one turn, $B$ is uniform on $[0,1]$ and has variance $1/12$. Shifting phase by $t$ changes $B$ by $\pm2t$ except on two intervals of length $t$ that cross a corner. On each crossing the change runs linearly between $-2t$ and $2t$, with mean square $4t^2/3$. Hence the mean squared change is $(1-2t)4t^2+2t(4t^2/3)$. Subtracting this from twice the variance and dividing by twice the variance gives the correlation $1-24t^2+32t^3$. This is not an identity for a finite set of edges: their starting phases need not be uniform.

**Measured at 20,000 dots.** Take the unique Delaunay edges strictly shorter than $1.6\sqrt{\pi/N}$; read each from smaller to larger address. Across 59,620 edges the Pearson correlation of the two widths is $-0.11$. In the outer ring (mean endpoint radius at least $0.9$) it is $-0.35$. The pooled number hides both signs: at gaps 55, 233 and 377 the correlations are $-0.98$, $+0.73$ and $-0.83$. On the **same edges**, changing only the size rate to $1/\sqrt5$ gives $-0.28$ overall. `cargo test --release --test golden_neighbours -- --nocapture` checks the short edges by their empty circles, the correlations by gap and the cubic station comparisons below.

**Why the $\boldsymbol{1/\sqrt5}$ control has two rhythms.** Write $\psi=-1/\varphi$. The Fibonacci and Lucas recurrences, started at $(0,1)$ and $(2,1)$, give $\sqrt5 F_k=\varphi^k-\psi^k$ and $L_k=\varphi^k+\psi^k$. Subtraction gives $F_k/\sqrt5=(L_k-2\psi^k)/5$. Modulo five the Lucas recurrence runs $2,1,3,4,2,1,\ldots$; the initial pair returns after four steps. At Fibonacci gaps the folded control step thus approaches $1/5$ or $2/5$ according to the residue class, with a finite correction from $\psi^k$. The corresponding uniform-phase correlations tend to $37/125$ or $-99/125$, respectively. On the selected disk edges the control gives $-0.804$ at gap 55 and $+0.291487$ at gap 233. Its negative pooled correlation is not a sign rule for individual gaps.

The rate $1/\sqrt5$ is golden's own: one over the slope of its law at $\varphi$. On the impulse gaps of [each such law](../../math/pump/unified.md#which-phase-steps-does-a-laws-own-clock-approach), signed phase steps approach residue classes divided by the discriminant magnitude. A rate has an asymptotic signed-phase period on Fibonacci gaps only if it lies in golden's field.

**What remains plastic.** Binet's formula also gives $F_k/\varphi=F_{k-1}-\psi^k$ for $k\ge1$. Thus the actual signed beat increment is $F_k\Delta\equiv-F_k/\rho-\psi^k\pmod 1$. Golden supplies a near-return at these gaps; plastic supplies the phase still to be read. The Lucas residue classes explain the comparison clock, not the actual beat or the area covered. The [sign transported around the cubic fold](../../math/pump/unified.md#what-does-a-fold-do-to-the-label-of-a-pair) is a separate statement about labelling roots, not a bit read out of these correlations.

**Direction is lost on folding.** Replace $\Delta$ by $-\Delta$ without moving any dot. Every width stays identical while every directed increment other than zero or half a turn reverses on the circle. Neither a still image nor its width correlations distinguish those directions. They measure neither room around an individual dot nor motion caused by a bend or a camera.

**Supergolden, supersilver and reversals.** The last table of the replay keeps the golden disk and all its edges fixed. At each of the [five cubic charges](../../../src/cubic.rs) it reads both the positive root $r$ of $r^3-qr-1=0$ and its reciprocal. On the negative charges it is the *reciprocal* that reads supergolden or supersilver. For each reading $u$, turn it with or against golden: the mark rate is $1/\varphi-u$ or $1/\varphi+u$. Reversing just one clock generally changes the dot widths; reversing both sends the whole difference to its negative and changes none. These are rotations on a circle, not inversions of the pump dynamics.

The sweep uses the nearest odd turn words (unity is zero modulo a turn); the Fibonacci derivation above uses real rates. Pearson correlation is unchanged by the displayed positive affine width scale or by multiplying all widths to equalize total nominal ink. Of the 20 settings, 15 distinct folded rates remain. Unity has the same mark in all four settings. Golden and its reciprocal differ by one whole turn, giving two copies each of a constant width and a doubled golden rate. The constant agrees everywhere, so its correlation is **undefined**, not zero. The replay reports the pooled and rim correlations and three gap classes for each distinct mark. To compare holes rather than neighbouring widths, use the [closed-disk coverage test](fill-sizes.md#do-the-alternating-widths-fill-the-golden-disk-better).

At 20,000 dots, compare golden to the positive supergolden turn: pooled and rim width correlations are $-0.315$ and $-0.317$. Using its reciprocal instead gives $+0.260$ and $+0.410$: the rim sign changes on the same edges. With positive supersilver the two correlations are $-0.277$ and $-0.332$; its reciprocal gives $-0.132$ and $-0.199$. Neither anticorrelation nor a sign change adds a direction to the disk chart.

### Can a beat stay away from zero between neighbours?

The **beat of two laws** is the difference of their turns at the *same address*. For rates $a,b$ and address $i$ it is $i(a-b)\pmod1$: another clock, at rate $a-b$. To get a prescribed beat rate $d$ against $a$, use companion rate $b=a-d$. For a two-integer address the same formula uses a dot product. An edge with displacement $g$ advances by $g\cdot d$ regardless of its starting point. Separating these phases is weaker than separating folded widths: phases $-s/2$ and $s/2$ have identical widths even when the step $s$ is far from zero.

**Golden: yes, on every short edge of this disk.** Use the real rate $d=1/\sqrt5$, before word rounding. The Lucas argument above covers the Fibonacci gaps. In fact *every* pair below the measured cutoff has $\|gd\|>1/70$ (here $\|x\|$ denotes distance to an integer), independently of count. To see why, scale radii by $\sqrt N$. For endpoint radii $r,s$ with $s>r$, their squared-radius difference is the positive address gap $g$. Put $u=\|g/\varphi\|$, $\theta=2\pi u$. The squared chord $D^2=r^2+s^2-2rs\cos\theta$ is less than $B=1.6^2\pi$. If $g\ge16$, $\cos\theta$ must be positive, since otherwise $D^2\ge s^2-r^2=g$. Also $D^2\ge g\sin\theta$: squaring and subtracting gives $(2rs-(r^2+s^2)\cos\theta)^2\ge0$. On this quarter turn $\sin\theta\ge4u$, so $gu<B/4$.

Let $m$ be the nearest integer to $g/\varphi$. The nonzero integer $(m-g/\varphi)(m+g\varphi)=m^2+mg-g^2$ has magnitude at most $\sqrt5\,gu+u^2<5$. Since four times this integer equals $(2m+g)^2-5g^2$, $2m+g$ cannot be divisible by five. Now $g/\sqrt5$ is within $2u/5$ of $(2m+g)/5$, so its distance to an integer is at least $(1-2u)/5>1/70$. For $1\le g\le15$, take the nearest integer $j$ to $g/\sqrt5$: $|g^2-5j^2|\ge1$ gives $\|gd\|\ge1/(\sqrt5(2g+\sqrt5/2))>1/70$. This proof uses the disk's chord and cutoff, not a claim that every geometric neighbour has a Fibonacci gap.

**Plastic: yes on its positive impulse gaps, not on all returns.** For $f(x)=x^3-x-1$ use $d=1/f'(\rho)$. Let $g_n$ be the quadratic coefficient of $x^n\bmod f$: the recurrence starts $0,0,1$ and adds the terms two and three places back. Interpolation at the three roots gives $g_n=\sum_{f(t)=0}t^n/f'(t)$. Thus $g_n/\rho^j-g_{n-j}\to0$ for $j=1,2$: these positive gaps return both plastic turns near zero. Yet the *beat* stays away from zero.

In fact $h_n=23\sum t^n/f'(t)^2$ is integral: $23/f'(t)=4+9t-6t^2$, so interpolation again reads a quadratic coefficient. Its initial values are $-6,9,-2$. Modulo 23 they and the recurrence give $h_n\equiv-6\cdot10^n$, never zero, since $f(10)=0\bmod23$. Only the conjugate terms remain in $g_nd-h_n/23$; both conjugates have modulus below $0.87$ and $|f'(t)|>1$ at all three roots. Consequently the error is below $4(0.87)^n$, less than $1/46$ from $n=40$. The finitely many earlier positive gaps also have nonintegral phase since $d$ is irrational (measured minimum $0.036346$). Zero gaps are not edges.

On the [unjoined square](flat/neighbours.md#plastic-on-the-unjoined-square-two-exceptions) this separates the global closest pairs by powers. For the rounder pair the same beat falls below $1/46$ at exactly two closest gaps, 47 and 1,032.

The Perrin gaps return the same two turns **and** the beat near zero. Write $P_n=\sum_{f(t)=0}t^n$; these integers start $3,0,2$, follow the same recurrence, and grow like $\rho^n$. Put $b=0.87$. Subtract the real-root terms in each sum. For $n\ge j$, $j=1,2$, the two conjugates give $|P_n/\rho^j-P_{n-j}|<4b^{n-j}$. Likewise $|P_nd-g_n|<4b^n$, since each conjugate contributes $t^n(d-1/f'(t))$. Thus the positive impulse-gap bound cannot extend to all simultaneous returns even for this native rate.

Changing the companion cannot fix that. For any real beat rate $d$ and positive integer $M$, put the $M^3+1$ points $i(1/\rho,1/\rho^2,d)\bmod1$, $0\le i\le M^3$, into $M^3$ half-open cubes of side $1/M$. Two occupy the same cube. Their positive index difference returns all three phases within $1/M$ of whole turns. These differences are unbounded as $M$ grows: on any finite set of positive gaps, the irrational first turn has a positive minimum distance to an integer. Nothing in this argument makes the two addresses nearest neighbours in a ball.

**Two clocks: yes, on every wrapped unit difference of the heptagon law.** For $t=2\cos(2\pi/7)$ and native address $(i,j)$ use the beat rate $((t-2)/7,(t^2-4)/7)$, not the address's changing rank in the strip. Lift an address difference to $u=k+it+jt^2$ with $|u|\le1/2$. Evaluation at $t=2\bmod7$ respects multiplication because $2^3+2^2-2\cdot2-1=7$. It sends every unit to a nonzero residue. Seven times the beat increment equals $u-(k+2i+4j)$; whenever the residue is nonzero its distance to a multiple of seven is at least $1-1/2$. The beat step is therefore at least $1/14$ from a whole turn. This includes all wrapped unit returns, not just powers of one chosen unit.

**Measured on the ball, not assumed from those proofs.** For each point take its Euclidean nearest neighbour, merge duplicate undirected edges, and read the phase step at the original address. At 8,192, 32,768 and 65,536 dots the plastic ball's smallest step was $0.026869$ in all three. In the heptagon ball, 1 of 6,379 edges at 8,192 dots had zero residue; its step was $0.044491$, **below** the unit floor. At the two larger counts, none of the 28,174 and 57,603 edges had zero residue; the least step was $0.107574$ in both. A theorem about recurrence returns is not a guarantee for every curved chart. Replay the native recurrence and both ball covers with `cargo test --release --features experimental --lib clocks::beat_replay`.

**Noncoincidence is proved; uniform separation on the ball is open.** With the real rates above, no two distinct native addresses have exactly the same beat phase. For plastic, an integer multiple of the irrational $1/f'(\rho)$ cannot be an integer unless the multiplier is zero. For the heptagon, an integral beat increment would give $it+jt^2=2i+4j+7m$ for integers $i,j,m$. Since $1,t,t^2$ are rationally independent, this forces $i=j=0$. In particular the minimum on each *fixed finite* edge set is positive; that argument supplies no floor independent of count.

Let $E_N$ contain the native address differences to Euclidean nearest neighbours in the $N$-point ball (including tied minimizers). The stronger question for each ball is whether **one fixed** rate $d$ satisfies $\inf_{N\ge2}\min_{g\in E_N}\|g\cdot d\|>0$. For the displayed heptagon rate there is a precise remaining case: on a zero-residue edge the step is exactly $|u|/7$. A sequence of such nearest edges with $u\to0$ would rule out this rate, but not all rates. For plastic the recurrence bound does not constrain other nearest-edge gaps. Neither all-count ball question is settled by the three measured minima. These statements concern phase, not the folded dot width.

On the [flat torus and the flat counted strip](flat/neighbours.md), the real native beats do have count-independent separation. Every plastic nearest edge has step greater than $1/46$. For the two-clock strip every nearest lift is a unit once $\sqrt{7N}\ge1000$, giving at least $1/14$; the finite smaller range has a weaker explicit floor. The strip proof accounts for its climb **rank**, not just the linear climb.

## What if the other roots place the dot without a chart?

The test dealer [`quasicrystal::cover`](../../../src/experimental/quasicrystal.rs) uses the positive root $t$ of $t^{d+1}=t+1$, for $d=1,2,3$. Each address is $\alpha=k+\sum_{j=1}^d e_j t^j$ with integer coefficients. Choose the unique $k$ putting the real reading $u=\alpha(t)$ in $[0,1)$. Read that **same address** at the other roots: the real conjugate on the line; the upper complex conjugate's real and imaginary coordinates in the disk; that plane followed by the negative real conjugate's coordinate in the ball. No angular or radial chart intervenes.

Take the $N$ nearest places to zero in squared-distance order, breaking numerical ties by coefficient tuple. The picture divides each coordinate by the larger of the last radius and the bulk radius $(N|\det M|/V_d)^{1/d}$, where $V_d$ is the unit ball's measure. The columns of $M$ are the places of $t^j$ less the carried turn (subtract $t^j$ on each real-part axis, nothing on the imaginary axis). Subtracting the internal row in this way leaves the embedding lattice with covolume $|\det M|$; the window has width one. Increasing $N$ therefore adds addresses and changes only the common zoom.

**Proved, before zoom.** A nonzero address difference has nonzero integer norm: the three defining polynomials are irreducible (also modulo two). Its internal difference has magnitude less than one. On the line the remaining absolute reading must exceed one; in the disk its squared modulus must exceed one. In the ball the remaining product is $|z|^2|h|>1$ for plane coordinate $z$ and real coordinate $h$. At Euclidean length $r$, that product is at most $2r^3/(3\sqrt3)$, giving $r>\sqrt3/\sqrt[3]2$. Divide these floors by the *actual* zoom to obtain distances on the screen; the measured closest pairs need not attain them.

**In spacings at bulk density.** **Proved.** $|\det M|=2^{-c}\sqrt{|\Delta|}$, where $c$ is the number of complex pairs and $\Delta$ the discriminant (5, $-23$ and $-283$): $\sqrt5$, $\sqrt{23}/2$ and $\sqrt{283}/2$. The quartic's reciprocal $x^4+x^3-1$ is the shell-free ball's law, so the two share $\Delta=-283$. With the window one wide, each dot takes room $|\det M|$, so the spacing at bulk density is $|\det M|^{1/d}$ before zoom. The three floors are each $\sqrt d\,2^{-c/d}$. Weighted arithmetic and geometric means put the least squared length at $\lambda$ for each squared real reading and $2\lambda$ for each squared modulus, where $\lambda=2^{-2c/d}$. In bulk-density spacings the floors are $\sqrt d\,|\Delta|^{-1/(2d)}$: 0.447, 0.646 and 0.676 at every count. At 32,768 dots the picture's zoom equals the bulk radius on the line and is within $10^{-4}$ of it in the disk and ball, so there picture spacings and bulk-density spacings agree to that ratio. Test: `every_pair_clears_the_floor_the_norm_gives` checks the three determinants to $10^{-12}$ and the closest pair of 2,000 unzoomed places in bulk-density spacings.

### Does the reciprocal quartic make the same ball?

**Proved: one ring, two bases.** Write $t^4=t+1$ and $r=1/t$. Then $r^4+r^3=1$. In the $t$ basis, $r=t^3-1$, $r^2=t^2-r$ and $r^3=t-r^2$. In reverse, $t=r^3+r^2$, $t^2=r^2+r$ and $t^3=r+1$. These changes are integral inverses: both enumerate the same ring, not just isomorphic real number fields. Multiplication by any address is the same linear operator in either basis and therefore has the same determinant (norm). The power-basis discriminant is $-283$ in both. The positive and negative real embeddings keep their signs under inversion; the reciprocal of the upper complex root is the lower one. Relabeling it upper again reflects the imaginary axis, not the distances.

**What the norm controls.** The conjugate cover above selects an address by its real reading and plots its three remaining coordinates. Its separation floor follows directly from their product. The [shell-free construction](../../proofs/turn.md#a-shell-free-change-of-measure) instead uses *one index* $i$ to advance along $(r,r^2,r^3)$ modulo one, then maps the cube to the ball. For the **ideal, unrounded** turns the same integer norm gives a different floor, before the chart. For an index gap $h>0$, choose the nearest integers $m_j$ to $hr^j$, and put $\epsilon=\max_j|hr^j-m_j|$. For $f(X)=X^4+X^3-1$, approximate $hf(X)/(X-r)$ by the integer polynomial
$$A(X)=hX^3+(h+m_1)X^2+(m_1+m_2)X+m_2+m_3.$$
Its coefficients differ from those of that quotient by at most $2\epsilon$. At each of the other three roots the quotient vanishes, so $|A|=O(\epsilon)$ there. At $r$, $|A(r)|=O(h)$. Since $A$ has degree three and $f$ is irreducible, $A(r)$ has nonzero integer norm. Thus $1\le C h\epsilon^3$ for a constant depending only on $f$: a positive spacing floor for the ideal cube orbit. It is **not** the $0.676$ conjugate-cover floor. The implementation uses odd 64-bit words obtained from binary64 powers, and its concentric map preserves volume, not distances or linear phases. Neither that constant nor the interval-window sheet theorem carries over to the displayed shell-free ball by this argument.

**Measured on both displayed balls.** Take the same $N=4096$ and spacing $s=(4\pi/(3N))^{1/3}$. Select one wave from the conjugate cover's dual lattice: maximize the interval prediction $\operatorname{sinc}^2(c_0)$ for $|c_0|\le1$ and at most 1.25 cycles per displayed spacing. Undo the cover's zoom when converting its wave to unit-ball coordinates. The selected wave has 1.178 cycles per spacing. Apply that **same vector** to both point sets, measuring $|\sum_x \exp(2\pi i\,k\cdot x)/n|^2$ over the $n$ included sites. The interior check removes sites within two spacings of the rim; it does not change $s$.

| Generator | Closest pair / $s$, whole | Closest pair / $s$, interior | Wave strength, whole | Wave strength, interior |
|---|---:|---:|---:|---:|
| Windowed conjugates | 0.8213 | 0.8213 | 0.8817 | 0.8816 |
| Concentric turns | 0.5202 | 0.5202 | 0.000100 | 0.000041 |

The shell-free ball does not carry this particular strong sheet, even before excluding the rim. This is not an upper bound on its other waves, a worst-hole measurement, or a separation theorem at other counts. Replay the integral basis, norm and discriminant checks and the finite comparison with `cargo test --release --features experimental --lib reciprocal_quartic`.

**Layers.** A window does not turn this into unstructured noise. For any integer $m\geq0$, $t^{-m}$ is an algebraic integer because $t$ is a unit. The trace of $t^{-m}\alpha$ is integral. Thus a linear functional of the physical coordinates (twice the real part of the weighted complex reading, plus any real reading) differs from an integer by $-t^{-m}u$. For any bounded interval of width $W$, choose $m$ with $t^{-m}W<1$: the places lie in parallel bands separated by gaps. This applies to all three laws and every bounded interval window, not just the illustrated one. It does not say which bands the eye resolves at a particular zoom, or that points sit on planes of zero thickness.

**Sheets: no interval window and no law of this kind removes them.** **Proved.** Let $E$ be the matrix of readings of $1,t,\dots,t^d$, turn first, and let $c=E^{-\mathsf T}m$ for $m\in\mathbb Z^{d+1}$. For every dot, $c\cdot(\text{turn},\text{place})=m\cdot(k,e_1,\dots,e_d)$ is whole. So on the place wave $(c_1,\dots,c_d)$ a dot's phase is $-c_0$ times its turn, modulo one. With turns evenly spread over an interval window of width $w$, the wave's strength is $\operatorname{sinc}^2(wc_0)$, as under "Sheets, by the trace" below. These $c$ form the dual lattice, of covolume $1/|\det M|$. The bulk-density spacing $s$ has $s^d=|\det M|/w$. So the body $\lvert c_0\rvert\le\varepsilon/w$, $\lvert(c_1,\dots,c_d)\rvert\le\ell/s$ has volume $2\varepsilon V_d\ell^d$ times the dual covolume. By Minkowski's theorem it holds a nonzero $c$ when $\varepsilon V_d\ell^d\ge2^d$. Its place part is nonzero: otherwise $c_0$ times every whole number's turn would be whole, but those turns are dense in the line. Take $\varepsilon=1/4$. The bound is the same for every interval window, at any position and width, and for every lattice read with one hidden real reading, so for every law of this kind. Each has a wave of strength at least $\operatorname{sinc}^2(1/4)=0.811$ within 4, 2.26 and 1.97 cycles per bulk-density spacing on the line, disk and ball. **Measured.** The strongest wave within 1.25 cycles per bulk-density spacing has strength 0.493 at 1.000 cycles (line), 0.720 at 1.159 (disk) and 0.882 at 1.178 (ball). The 4,096 nearest dots give these strengths within 0.002. Test: `no_interval_window_or_law_of_this_kind_removes_the_sheets`. The proof does not force a strong wave below 1.25 cycles per spacing.

**Weaker sheets, closer pairs. Measured on a line.** Keep the total hidden-window measure at one and scale each physical line to unit mean density. At golden, split the interval into $k$ pieces of width $1/k$ with centres one unit apart, symmetric about zero. At plastic, keep the real embedding as the physical line and use the square $[-1/2,1/2)^2$ in the real and imaginary coordinates of its upper conjugate. These comparisons change neither the physical dimension nor the frequency cutoff.

| Hidden window | Strongest wave ≤1.25 cycles/spacing: frequency | Predicted strength | Physical sum, 4,096 dots | Closest pair (spacings) |
|---|---:|---:|---:|---:|
| Golden interval | 1.0000 | .4928 | .4929 | .7236 |
| Golden, two pieces | .6180 | .2660 | .2660 | .4472 |
| Golden, three pieces | .3820 | .2501 | .2500 | .4472 |
| Plastic, complex square | .9867 | .2091 | .2095 | .3148 |

Each predicted strength is the squared modulus of the window's mean phase. For $k$ pieces the amplitude is $\operatorname{sinc}(u/k)$ times the mean phase at the piece centres; for the square it is $\operatorname{sinc}(u)\operatorname{sinc}(v)$. Enumerate dual vectors inside the frequency cutoff with hidden coordinates of magnitude at most eight. Outside this box the amplitude is at most $k/(8\pi)$ for the pieces or $1/(8\pi)$ for the square, below the winning amplitudes. The finite check sums phases at the first 4,096 nonnegative physical positions and takes the smallest consecutive gap. The two disconnected windows weaken the strongest wave compared with the interval **on the same golden line**; the plastic square weakens it further but changes the field too. None removes all bands or improves the closest gap. Replay: `cargo test --features experimental --lib disconnected_and_complex_windows`.

**Measured at 32,768 dots**, in picture spacings $(V_d/N)^{1/d}$, which agree with bulk-density spacings to $10^{-4}$ here. The floor is the proved one above.

| Domain | Closest pair | Floor | Largest distance to the nearest dot, closed ball | The same from points at least four spacings inside |
|---|---:|---:|---:|---:|
| Line | 0.7236 | 0.447 | 0.664–0.666 | 0.584–0.588 |
| Disk | 0.7432 | 0.646 | 1.33–1.35 | 0.760–0.764 |
| Ball | 0.8212 | 0.676 | 1.24–1.27 | 0.895–0.899 |

The closest pairs reproduce the prototype's 0.72, 0.74 and 0.82. Its 0.89 ball hole was a **lower witness from interior probes** omitting the outer 1.5 spacings, not a maximum over the closed ball. The replay checks both endpoints and consecutive midpoints on the line, and clipped cell radii in the disk. For the ball it subdivides cubes meeting the ball: the center's nearest distance plus half the diagonal bounds the entire cube, and a probe projected onto the closed ball gives a lower witness. Subdivision stops within 0.008 spacings of the best witness, in floating point. The last column runs the same subdivision within $1-4s$ of zero, in one, two and three axes, to 0.002 spacings. The default test checks the same windows at 896 dots. Replay all the quasicrystal checks, including the published 32,768-dot measurement: `cargo test --release --features experimental --lib quasicrystal -- --include-ignored`.

## Does hiding one reading of a law remove a lattice's sheets?

**The set.** **Proved.** The law $x^4-x^3-3x^2+x+1=(x^2-\varphi x-1)(x^2+x/\varphi-1)$ has four real readings $t_1>t_2>t_3>t_4$ and discriminant 725. Its whole numbers are seen through $\sigma_1,\sigma_2,\sigma_3$ and admitted when the gate value $\sigma_4$ lies in $[-\tfrac w2,\tfrac w2)$. One dot takes room $\sqrt{725}/w$. A dot is its readings, so widening the gate admits more whole numbers and moves none.

**Spacing, proved.** Two dots differ by a whole number $\delta$ with $\lvert\sigma_4(\delta)\rvert<w$. The product of its four readings is a nonzero integer, so $\lvert\sigma_1(\delta)\sigma_2(\delta)\sigma_3(\delta)\rvert>1/w$. A positive diagonal squeeze whose three scale factors multiply to one preserves that product. The inequality of arithmetic and geometric means then gives a Euclidean distance of at least $\sqrt3\,w^{-1/3}$, or $\sqrt3/725^{1/6}\approx0.578$ ideal spacings. The bound applies at every width, including pairs containing a newly admitted dot, in units of the spacing at that width. It concerns the readings, not their images under an arbitrary chart.

**Sheets, by the trace.** **Proved.** Let $f$ be the law and $\beta=\gamma/f'(t)$ for a whole number $\gamma$. The four readings of $\alpha\beta$ sum to a whole number for every whole number $\alpha$ (Euler). So on the wave $k=(\sigma_1,\sigma_2,\sigma_3)(\beta)$ the phase of dot $\alpha$ is $-\sigma_4(\alpha)\sigma_4(\beta)$ modulo one: the gate value alone decides it. Call $\lvert\text{mean of }e^{2\pi ik\cdot x}\rvert^2$ over the dots the strength of the sheet; a lattice has 1 on each of its waves. With gate values evenly spread the strength is $\operatorname{sinc}^2(w\sigma_4(\beta))$, where $\operatorname{sinc}x=\sin(\pi x)/(\pi x)$. The norm of $\beta$ is a whole number over 725, so under every squeeze a wave of $\ell$ cycles per spacing has $w\lvert\sigma_4(\beta)\rvert\ge3\sqrt3/(\ell^3\sqrt{725})$. At one cycle per spacing that is 0.193, and the strength is at most 0.883. This is the value for evenly spread gate values, **not** a bound on a finite sample.

**Measured** in a cube of the three seen readings, gate one unit wide, at 4,299 and 135,005 dots, beside the lattice of $t^3+t^2-2t-1$ at 4,303 and 135,003. Lengths are in ideal spacings. For each squeeze the replay selects a dual wave between 0.75 and 1.25 cycles per spacing by maximizing the uniform-gate prediction among the candidates with hidden frequency of absolute value below one. The table gives this **prediction** and the measured closest pairs, rounded to three decimals; those entries agree at both counts.

| Squeeze | Gate, closest pair | Lattice, closest pair | Gate, predicted strength | Cycles per spacing |
| --- | ---: | ---: | ---: | ---: |
| 1, 1, 1 | 0.791 | 0.905 | 0.859 | 0.976 |
| 2, 1, 1/2 | 0.654 | 0.926 | 0.899 | 1.230 |
| 1/2, 2, 1 | 0.692 | 0.926 | 0.859 | 1.208 |
| 1, 3, 1/3 | 0.841 | 0.971 | 0.876 | 1.192 |
| 2, 2, 1/4 | 0.811 | 0.971 | 0.951 | 1.230 |
| 1/4, 2, 2 | 0.662 | 0.971 | 0.921 | 1.215 |

**Finite Fourier measurement.** At each selected wave the replay sums the phases of the 1,024 dots nearest the centre. At both counts, across all six squeezes, these squared mean amplitudes lie between 0.85 and 0.96 for the gated set and round to 1.000 for the lattice. The gated measurements differ from their table predictions by less than 0.004. These are measurements at the selected waves, not maxima of the finite Fourier sum. The fifth percentile of nearest-neighbour distance rounds to the closest-pair distance in every row of both sets.

**Candidate differences.** **Proved.** For a nonzero vector of readings $v$, the minimum length over volume-preserving diagonal squeezes is $\sqrt3\,|v_1v_2v_3|^{1/3}$: choose the scales to equalize the three absolute coordinates. **Measured.** Among order elements with visible readings in the centred observation box and hidden reading of absolute value below one, the smallest such value is 0.581 and 0.579 ideal spacings at the two box sizes (lattice: 0.905). Unlike the six measured closest pairs, this statistic neither requires two admitted endpoints nor searches their full difference box, which has twice the side length. It is not the minimum over all pairs in the finite set.

**Reading.** One hidden reading does not eliminate strong sheets in this flat box: each tested squeeze has a measured wave above 0.85 while the closest pair is only 0.65–0.84 spacings, against 0.91–0.97 for the lattice.

**The same dots before and after the ball chart.** Read the three seen readings as shares of the cube and send them to the ball by longitude, equal-area height and equal-volume radius. At each place use the same labels and weights for both sums: a Gaussian in ball distance of the stated width, cut off at four widths. Before the chart the phase is the wave times the readings. After it, the wave is carried by the inverse transpose of the chart's Jacobian at the place and applied to ball displacements. Search dual waves between 0.75 and 1.25 cycles per spacing after carrying; for the gated set also restrict the absolute hidden frequency to at most one (the replay uses a half-open cut on its numerator). At each place and width, report the candidate strongest after the chart and its strength before. The winning wave need not stay the same across widths. The effective member count $(\sum w)^2/\sum w^2$ is about 87, 690 and 4,400 to 5,600 at the three widths; **under independent uniform phases** the expected squared mean amplitude is its reciprocal. With 135,003 lattice dots and 135,005 gated dots:

| Place | Width | Lattice before | Lattice after | Gate before | Gate after |
| --- | ---: | ---: | ---: | ---: | ---: |
| Equator, half enclosed volume | 1.25 | 1.000 | 0.841 | 0.753 | 0.578 |
| | 2.5 | 1.000 | 0.299 | 0.585 | 0.197 |
| | 5 | 1.000 | 0.031 | 0.585 | 0.020 |
| 3.6 spacings from the axis | 1.25 | 1.000 | 0.353 | 0.932 | 0.161 |
| | 2.5 | 1.000 | 0.020 | 0.828 | 0.014 |
| | 5 | 1.000 | 0.000 | 0.828 | 0.001 |
| 8.6 spacings from the centre | 1.25 | 1.000 | 0.406 | 0.720 | 0.294 |
| | 2.5 | 1.000 | 0.034 | 0.400 | 0.034 |
| | 5 | 1.000 | 0.001 | 0.400 | 0.003 |

With 4,303 and 4,299 dots the ball is fewer spacings across, and the equatorial figures after the chart are 0.446, 0.066 and 0.005 for the lattice and 0.275, 0.042 and 0.003 for the gate. At the larger count, **the ball chart reduces the strongest tested lattice sheet at the equatorial place from 1 to 0.30 over a width of 2.5 spacings and to 0.03 over 5**. In all twelve place–set–count combinations the strongest tested sheet after the chart weakens as the width grows. The gated set does not lose a consistently larger fraction: at the larger count its equatorial after-to-before ratios are 0.77, 0.34 and 0.03 against the lattice's 0.84, 0.30 and 0.03, and at the other places the difference goes both ways. The lattice keeps a strong local sheet at width 1.25; across a wider view the chart bends it out of step with itself. The measurement does not establish how charts behave in general.

**A law inside the law lines the dots up.** **Proved.** $\varphi=t-1/t$ is a whole number of this law. Readings one and three agree on golden's whole numbers, as do two and four. For every dot, $p=(\sigma_1-\sigma_3)/(t_1-t_3)$ is a golden whole number and $(\sigma_2-\sigma_4)/(t_2-t_4)$ is its conjugate $p'$. In the coordinates $\sigma_1-\sigma_3$ and $\sigma_2$, every dot lies within half the gate's width of the plane lattice $((t_1-t_3)p,(t_2-t_4)p')$, whose cell is $(t_1-t_3)(t_2-t_4)\sqrt5\approx12.0$. Seen along the direction in which readings one and three move together, the dots stand in columns. The dots with golden labels are the column at $p=0$, one golden chain: **Measured:** 21 dots in a cube 48 wide. **Structural limit.** A law with no smaller law inside it lacks this mechanism; it still has the sheets above.

Replay `cargo test --locked --offline --test gate_rows -- --nocapture`.

## Which covers are one lattice read through an opening window?

**Golden, the plastic pair and the shell-free ball have fixed address readings on nested prefixes.** Here a reading is a fixed affine form of a whole-number label, modulo the word period, normalized by a specified width, or hidden. An opening window admits a nested sequence of label sets. For two clocks the native pairs are not nested. For layered we test a bound on how fast the chart can move a kept label; this does not decide whether some fixed chart represents it.

| Cover | Label | Readings | Window | What moves a kept dot |
|---|---|---|---|---|
| [`cover::golden`](../../../src/cover.rs) | $i$ | golden turn modulo one; order over $n$ | $0\le i<n$ | the division by $n$ |
| [`cover::plastic`](../../../src/cover.rs) | $i$ | plastic's two turns modulo one; order over $n$ | $0\le i<n$ | the division by $n$ |
| [`concentric::cover_concentric`](../../../src/experimental/concentric.rs) | $i$ | $D$ turns modulo one; order hidden | $0\le i<n$ | nothing |
| [`cover::crystal`](../../../src/cover.rs) | $(i,j)$ | turn modulo one; reach over $W=\sqrt{7n}$; rank by climb over $n$ | reach in $[0,W)$, first $n$ by climb | the division by $W$, and the rank |
| [`layered::cover_ball`](../../../src/experimental/layered.rs) | $i$ | golden turn modulo one; order cut into slabs | $0\le i<n$ | the slabs re-form |

**The three prefixes use finite words, not exact irrational rotations.** **Proved.** Golden and plastic multiply the address $i$ by the odd word steps for $1/\phi$ or $(1/\rho,1/\rho^2)$ modulo $2^{64}$, then divide the top 53 bits by $2^{53}$. Their final share is $(i+1/2)/n$. The shell-free 3-ball uses three word steps from the powers of the real root of $x^3(1+x)=1$, with phase $(j+1)$ times the golden step on axis $j$ (zero-based). Its concentric chart takes axis zero as the polar axis and maps the perimeter of the square on axes one and two to azimuth. It hides the order share, so keeping an address keeps its position.

**The exact-count two-clock pairs are not nested.** A kept pair has the same turn, and its height is its shifted reach over the strip width. The third share is a rank, not the climb: **Measured:** over counts 1,000 to 1,199 and 16,384 to 16,399 its midpoint rank differs from $n\cdot\text{climb}/W$ by up to 9.42 dots. In those 216 steps 48 pairs left, each from the last two places by climb. **Proved.** Even one departure excludes nested windows **with these labels and these admitted sets**, regardless of the chart. `cover::crystal` guarantees the requested count, not retention.

[`clocks::window_three`](../../../src/clocks.rs) instead returns the integer pair and its three shares. Write $r,c$ for its reach and climb. At nominal size $n$ take **all** pairs with $0\le r+1/2<W$ and $0\le c<W$, where $W=\sqrt{7n}$. **Proved.** Both cuts grow monotonically: a colour keyed by the pair survives, the turn stays fixed, and the other shares are $(r+1/2)/W$ and $c/W$, not ranks. **Measured.** The actual count minus $n$ ranged from **0 to +4** across those 216 nominal sizes (1,005 dots at 1,001). This is a measurement, not a uniform error bound or a consequence of the 9.42-dot rank discrepancy. The walk tests the binary linear forms before rounding their normalized shares; size zero admits nothing. Replay `cargo test --features experimental --lib window_three_keeps_every_address`.

**Layered exceeds a uniform displacement bound.** **Proved.** Fix the label $i$, its count-independent turns $t_i$ and the single varying reading $s_n=(i+1/2)/n$. Suppose the chart $F(t,s)$ is fixed and is 20-Lipschitz in $s$ in Euclidean distance, uniformly in $t$. Then for every $i<n$, the displacement is at most $20|s_n-s_{n+1}|<20/(n+1)$. **Measured.** At every measured step from 1,000 to 1,099 and 8,000 to 8,029, at least one layered dot moves more than $20/n$ (the measured minima of $n$ times the largest jump are about 46.3 and 185.4). **Consequence.** This rules out that chart class for those readings. The finite measurement cannot exclude arbitrarily large Lipschitz constants. Even a fixed threshold such as $F(t,s)=\mathbf{1}_{s>1/2}$ can jump by one as a kept label crosses the cut. Representability by a discontinuous chart, other readings or a different normalization remains open.

**Embeddings are not units.** **Proved.** A law of degree $d$ gives $d$ readings, a complex pair counting two. Its independent units number the real readings plus the pairs, less one.

| Law | Readings | Units | Discriminant |
|---|---|---:|---:|
| golden, $x^2-x-1$ | two real | 1 | $5$ |
| plastic, $x^3-x-1$ | one real, one pair | 1 | $-23$ |
| two clocks, $t^3+t^2-2t-1$ | three real | 2 | $49$ |
| shell-free ball, $x^4+x^3-1$ | two real, one pair | 2 | $-283$ |

**Proved.** The one-index prefixes advance the label by one. The two-clock walk does not advance by one fixed vector: for a given strip it chooses the right step, the left step or their sum according to the current reach. Neither successor rule is iteration of a field unit. Multiplication by a unit preserves the order as a lattice; it need not preserve the chosen window.

**Admission is not lineage.** In all five covers a dot appears when the window reaches it and has no parent. [`rauzy::Cover::split`](../../../src/experimental/rauzy.rs) is the one cover here with a parent: [each split](rauzy-tiles.md) keeps the old mark in a named child. **Proved.** By Rauzy's theorem its tile is a second region on which plastic's two turns act, so one may ask whether its marks are the plastic pair's dots in another order. **They are not.** Write $\beta$ for the nonreal root with positive imaginary part. In the tile's own chart, with the prefix of letter $a$ at 1, a point is the place of dot $i$ of the pair, up to a whole translate, exactly when it is a whole number $a+b\beta+c\beta^2$ with $a+b+c=i$. A mark is the fixed point of the period-three address 011, which divides by $1-\beta^7=-2\beta^4$, so the first mark is $(1-\beta-\beta^2)/2$. A cell is a whole-number corner $t$ and an exponent $e$: child 0 keeps $t$ and adds 3 to $e$, child 1 adds $\beta^e$ to $t$ and adds 2 to $e$. A cell born at $(t,e)$ has the mark $t+\beta^e(1-\beta-\beta^2)/2$. Hence **every mark is half a whole number and none is a whole one**; twice the mark, modulo 2, takes one of the seven nonzero classes for each $e$ modulo 7. In a chart half as large each mark is the image of one whole number's turns, the coefficient sum of its double, but that is not a labelling: the first three marks all carry $-1$. **Replay.** `cargo test --features experimental --lib every_mark_is_half` checks the first 512 marks against the cover's own places.

**The norm does not carry the hand.** **Proved.** The product of the embeddings of an algebraic integer is an integer. Its absolute value is invariant under multiplication by a unit and under permutations of the embeddings. For an all-real law one can *choose* decreasing root order; its Vandermonde product is then $\sqrt5$ for golden and $7$ for the heptagonal cubic. With a complex conjugate pair one must specify which member is first to fix the corresponding sign of the discriminant square root; `rauzy` uses the root with positive imaginary part. This is separate from the order of chart axes: `cover::plastic` lists powers of the **same real** reciprocal plastic root. Exchanging those two coordinates swaps axes, not complex embeddings. [The fold](../../math/pump/unified.md#what-does-a-fold-do-to-the-label-of-a-pair) tracks the embedding label along a path.

**What a shared type would need.** The law and a basis, so that a label is a tuple of whole numbers. The readings in a stated order, with the named member of each complex pair. For each reading its role: shown modulo one, shown over a width, or hidden. The window and the widths as functions of the count, with whether a reading or the count cuts the last edge. The chart, and whether its order is a reading or a rank. A parent map only where there is lineage. It would not need the units.

Replay `cargo test --locked --offline --features experimental --lib a_cover_is_one_lattice -- --nocapture` for the labels, turns, slides, drops and jumps, and `--test fold_label` for the carried bit.

For the difference between keeping an address and keeping a centre in place, see [a golden split on the square and a binary split in the ball](nested-centres.md). For a cubic whose window opens on its hidden reading alone, so that nothing is counted and no dot moves, see [a cubic dealt in the order of its hidden reading](nested-centres.md#a-cubic-dealt-in-the-order-of-its-hidden-reading).

## Reference measurements

### Two coordinates on a flat sheet

Read two coordinates as a point of the unit square, opposite edges not joined. [`turn_sheet`](../../../examples/turn_sheet.rs) measures, at counts 1,000, 2,000, 5,000, 10,000, 10,946, 20,000, 50,000 and 100,000, the nearest-neighbour distance against the hexagonal spacing $\sqrt{2/(\sqrt3 n)}$, and the widest hole against the hexagonal covering radius, edges included. 1 is ideal for each.

| Source | Least spacing | Mean spacing | Widest hole |
| --- | ---: | ---: | ---: |
| Plastic pair | 0.519–0.748 | 0.708–0.823 | 1.64–2.07 |
| Golden + arrival $(i+\tfrac12)/n$ | 0.880–0.931 | 0.880–0.931 | 1.34–1.96 |
| Golden + plastic first | 0.287–0.642 | 0.412–0.765 | 1.57–2.48 |
| Golden + plastic second | 0.310–0.693 | 0.444–0.715 | 1.74–2.58 |
| Non-library steps $\sqrt2-1,\sqrt3-1$ | 0.315–0.655 | 0.440–0.676 | 1.80–2.93 |
| Random points | 0.002–0.037 | 0.461–0.468 | 2.86–3.89 |

**Proved: the rows are inherent to stepping by a fixed pair.** Point $i+\Delta$ sits at the same offset from point $i$ whenever neither coordinate wraps in between, so one short offset is repeated by many pairs, and those repeats line up as rows. **Measured.** The non-library control has them as well. The plastic pair's shortest offsets come at $\Delta=465,616,816,1432,1897,2513,3329,4410,5842,7739,10252,17991,23833,31572,41824,55405,73396,97229$. These are terms of $a_{k+3}=a_{k+1}+a_k$, the plastic number's own recurrence, so the rows belong to the step itself. [Why plastic turns draw coils](../../math/plastic/coils.md#which-counts-make-the-rows) proves that the Padovan offsets turn by $\arg w$ and shrink by $\rho^{-1/2}$, and what a curved chart's stretch adds. Rounding the steps moves no point by more than the [word-rounding bound](../../proofs/turn.md#why-the-rotor-and-arithmetic-give-the-same-position), about $2\times10^{-12}$ of the spacing.

**Golden + arrival lines up more, not less.** Its shortest offsets are small Fibonacci $\Delta$ repeated by over 95% of pairs, and it has the best least and mean spacing at every count measured; on the widest hole it loses to the plastic pair at 2,000 and 10,000. The price is that it needs the count in advance: every arrival changes when $n$ grows. The plastic pair needs no count, and earlier points never move. Neither tested mix beats golden + arrival on spacing at any count, nor the plastic pair consistently. Golden's and plastic's steps are unrelated, so a mix finds accidental joint approximations such as $\Delta=665$ (0.287 of the spacing at $n=1000$).

**The library's covers.** [`cover::golden`](../../../src/cover.rs) is golden + arrival, the best row above, for any chart that reads two shares. A third share needs a second step unrelated to the first, and a second golden reading is the first reflected, since $1/\varphi^2=1-1/\varphi$. [`cover::plastic`](../../../src/cover.rs) therefore reads the plastic pair and puts arrival third. Against the cubic spacing $n^{-1/d}$, on which hexagonal packing scores 1.07 and the densest packing in space 1.12, the closest pair at counts 1,000, 1,597, 2,000, 2,584, 4,096, 6,765, 10,000, 17,711 and 32,768 lies between 0.945 and 1.000 on the square and between 0.926 and 1.045 in the cube.

**A curved region of any rank.** A chart that stretches defeats `cover::plastic`. In the unit ball, read by the cube of the radius and an equal-area sphere, its closest pair falls to 0.53 of the ideal spacing (the `D`th root of the volume per dot) at the centre and poles and 0.72 at the rim, with widest gap 1.11; these were measured in the viewer from 4,181 to 131,072 dots. The experimental [`layered`](../../../src/experimental/layered.rs) step ranks the order into slabs one spacing thick by the region's measure, rounded as `Weights::ends` rounds. It then covers each slab one rank lower, down to `cover::golden`. Turns add, so it keeps no state, and the caller supplies the measure along each axis.

The 3-ball replay checks every count from 1,000 to 131,072: the closest pair stays above 0.8 (0.814 at worst, at 4,500). The 4-ball replay checks **five counts**: 20,000, 50,000, 100,000, 200,000 and 500,000. The closest pair stays above 0.7 there (about 0.74); a caller's cube read as square sheets holds at least 0.9 at 1,000, 10,000 and 32,768 dots. In the 4-ball, a quartic unit's triple of turns with order falls from 0.38 to 0.25 over those counts, and its gap grows from 1.56 to 2.38. Three alternatives measured below 0.5 in the ball: a totally real cubic pair (the heptagon's $2\cos(2\pi/7)$) with order, 0.47; the plastic pair on each shell, 0.19–0.37; three turns with no order, 0.14–0.26. Hard slabs to the centre read as layers to the eye. A relaxation test in the viewer forms layers only about four spacings deep below the surface, fading inside, so the step is a measured reference, not the wanted form.

### Packing and Gaussian energy answer different questions

**Use the triangular lattice as an interior reference, not an edge guarantee.** OpenAI's [*A sharp Fourier certificate for planar circle packing*](https://raw.githubusercontent.com/openai/math/d8a83e95f2784780115951f4e26343f0de305676/preprints/A-sharp-Fourier-certificate-for-planar-circle-packing-September-23-2026/paper.pdf), Theorem 1.1, uses a real radial Schwartz function with $f(x)\le0$ for $|x|\ge1$, $\widehat f\ge0$ everywhere and $\widehat f(0)=1$. Its $f(0)=2/\sqrt3$ bounds the number density of centers separated by at least one; disks of radius $1/2$ give the sharp area fraction $\pi/(2\sqrt3)$. Appendix B gives alternative finite enclosures. Its rational first-block check (§§B.4–B.5) covers 36 entries and two inverse bounds, not the residuals or global signs.

The two signs are independent checks. With the Fourier phase $e^{-2\pi i x\cdot\xi}$, differentiating the transform of a Gaussian gives

$$
f_a(x)=(1-|x|^2)e^{-\pi a|x|^2},
\qquad
\widehat f_a(\xi)=a^{-1}e^{-\pi|\xi|^2/a}
\left(1-\frac1{\pi a}+\frac{|\xi|^2}{a^2}\right).
$$

The spatial sign holds for every $a>0$. At $a=1/(2\pi)$ the Fourier sign fails at zero; at $a=1/\pi$ it holds but $\widehat f_a(0)=0$ so the density bound cannot be normalized. At $a=2/\pi$ both signs hold with positive normalization, but the number-density bound is only $4/\pi>2/\sqrt3$. The pure Gaussian gives the opposite control: its transform is positive, but so is the kernel beyond radius one. These are checks of the certificate conditions, not constructions of the sharp function.

OpenAI's [*An atomic certificate for triangular-lattice universal optimality*](https://raw.githubusercontent.com/openai/math/d8a83e95f2784780115951f4e26343f0de305676/preprints/An-atomic-certificate-for-triangular-lattice-universal-optimality-September-26-2026/paper.pdf), Theorem 1.2, instead needs a radial Schwartz **minorant** of each Gaussian $e^{-\pi\alpha|x|^2}$, $\alpha>0$, with nonnegative transform, contact at nonzero triangular-lattice sites and transform zeros at nonzero dual sites. Theorem 1.1 takes positive mixtures of the resulting energy inequalities. It compares the lower limiting ordered-pair energy per particle for smooth nonnegative completely monotone functions of squared distance, at centered disk density one, not packings with a hard exclusion distance.

**Finite cut.** Cut the covolume-one triangular and square lattices by the same closed disk of radius $13/4$ about a site. Each cut has 37 sites, so both bulk and cut densities match between the two lattices. Enumerate integer coordinate pairs, retaining squared distance to zero at most $(13/4)^2$. Use $2(i^2+ij+j^2)/\sqrt3$ for triangular squared distances and $i^2+j^2$ for square, applied to the difference of the two site coordinates. Sum the Gaussian to every other site either from the center or from all sites and divide the latter sum by 37.

| $\alpha$ | Triangular center | Square center | Triangular cut average | Square cut average |
| ---: | ---: | ---: | ---: | ---: |
| $1/2$ | 1.008477916 | 1.014967430 | 0.812654432 | 0.811512632 |
| $1$ | 0.159595267 | 0.180340599 | 0.129382730 | 0.145815436 |

At $\alpha=1/2$ the full cut reverses the center comparison, even though the triangular least separation is $\sqrt{2/\sqrt3}>1$ and the square's is one. Neither energy nor least separation measures the widest hole: for an $n$-by-$n$ square patch on integer sites from $0$ to $n-1$, start with the box extending $1/2$ past the extreme sites in both coordinates. Moving just the box $1/4$ sideways keeps every site and all pair scores but raises the widest hole from $1/\sqrt2$ to $\sqrt{13}/4$. Measure the actual closed domain when the caller needs coverage.

### Why the plastic ball's largest hole grows in spacings

**Proved for the placement, not a bound on its holes.** Let $u_i$ be the unit direction read from the two plastic turns. The radius is $r_i=((i+1/2)/N)^{1/3}$ and the spacing is $s=(4\pi/(3N))^{1/3}$. In spacing units site $i$ is therefore fixed at $(3(i+1/2)/(4\pi))^{1/3}u_i$: the count selects the prefix and the radius $1/s$ of its container. There is no requirement that the next boundary cut the same pattern of directions and depths. At a point $v$ on the unit sphere the squared distance to site $i$ splits exactly into depth and angular miss: $(1-r_i)^2+r_i\lVert v-u_i\rVert^2$.

**Measured.** `cargo test --release --features experimental --test bend_motions plastic_ball_holes -- --ignored --nocapture` reads every cell. Each winning hole is on the sphere, not at its owning site's position. Three sites share it. The last two columns resolve the shallowest of those sites' distance into the two components above, both in spacings.

| Sites | Hole radius | Radius / spacing | Hole height $v_z$ | Three nearest site indices | Depth / spacing | Angular miss / spacing |
|---:|---:|---:|---:|:---|---:|---:|
| 262,144 | 0.028361 | 1.125987 | −0.961418 | 252039, 257881, 258962 | 0.161 | 1.114 |
| 524,288 | 0.025424 | 1.271766 | −0.999691 | 497843, 501351, 522578 | 0.054 | 1.271 |
| 1,048,576 | 0.022575 | 1.422746 | −0.999740 | 995686, 999194, 1043087 | 0.110 | 1.418 |

The hole **shrinks in physical units**, but more slowly than the spacing. On the last two boundaries it is close to the south pole. At a million sites the two nearer directions miss by only 0.929 and 1.007 spacings angularly, but their sites lie 1.078 and 1.005 spacings below the surface; the shallow site misses angularly instead. This explains these finite maxima, not a monotone or asymptotic law.

**Independent numerical check.** For one winning cell at each count, the replay scans all sites for nearby bisectors and enumerates their triple intersections, circle intersections and spherical extrema without the reader's spatial search. It verifies that every omitted site is farther from the owner than twice the resulting reach; by the triangle inequality none can cut the cell. A separate scan of all sites at the resulting hole confirms its nearest distance. These checks use floating-point coordinates, not a proof of exact rounding.

**Proved — why the poles differ.** Let $g=h$ at the north pole and $g=1-h$ at the south, for equal-area height share $h$. At the pole itself the squared distance to a site is exactly $(1-r)^2+4rg$; longitude drops out. A direction within chord $s$ of the pole occupies only $s^2/4$ of the height circle. Near the surface only a shell of order $Ns$ indices can fill such a hole. Both the height window and the radial window matter. Away from the axis longitude also separates sites; even spacing of the two turns on a square is not a bound on spacing after the polar chart.

**Proved by exact arithmetic on the word.** For the shipped plastic height word $H$, the steps $q=111891$ and $15826910$ return $qH/2^{64}$ to within $6.318\times10^{-8}$ and $7.851\times10^{-10}$ of an integer. These are consecutive convergent denominators, followed respectively by partial quotients 141 and 80. A default test beside the replay holds all four figures. **Interpretation.** Writing the height step as $a/q+\delta/q$ explains the runs: indices a period apart advance only $\delta$ on the height circle. A window narrower than $1/q$ can lie between the nearly repeating heights of a shell or meet one of their runs. Its alignment and the accumulated drift change as the count changes; the denominators explain the mechanism, not a prediction of the maximum from the height alone.

**Measured — holes near the poles.** The centre ranges over the spherical surface within three spacings *along the surface* of the indicated pole, not the whole ball and not just the axis. Entries are the largest sampled nearest-site distances in spacings, rounded to two decimals. Before display rounding each is within 0.01 spacing of its cap maximum by the subdivision bound below (floating-point geometry). Counts are $2^e$ rounded to the nearest integer. In the control only the height word changes to `turn::golden(1)`; order, longitude, chart and search rule stay the same.

| $e$ | Plastic south | Plastic north | Golden height south | Golden height north |
|---:|---:|---:|---:|---:|
| 18 | 1.06 | 1.07 | 1.06 | 1.05 |
| 20 | 1.42 | 1.41 | 1.15 | 1.13 |
| 22 | 1.49 | 1.52 | 1.08 | 1.13 |
| 24 | 2.23 | 2.23 | 1.11 | 1.09 |
| 25.5 | 2.62 | 2.62 | 1.07 | 1.07 |
| 28 | 1.76 | 2.56 | 1.40 | 1.37 |
| 29.5 | 1.67 | 3.02 | 1.42 | 1.53 |
| 30 | 2.02 | 2.62 | 1.45 | 1.46 |
| 32 | 1.84 | 1.82 | 1.55 | 1.56 |
| 34 | 2.39 | 2.35 | 1.34 | 1.29 |
| 36 | 1.65 | 1.63 | 1.41 | 1.47 |
| 38 | 1.79 | 1.18 | 1.14 | 1.16 |
| 40 | 1.27 | 1.28 | 1.09 | 1.05 |
| 42 | 1.16 | 1.14 | 1.31 | 1.25 |
| 44 | 1.17 | 1.03 | 1.34 | 1.27 |

Replay: `cargo test --release --features experimental --test bend_motions plastic_polar_caps -- --ignored --nocapture`. The [replay](../../../tests/motions/polar_holes.rs) skips to modular returns in the outer shell rather than instantiating $2^{44}$ sites. The pole-distance identity screens out sites beyond the search radius; the result plus the cap radius is checked against that radius, so an omitted site cannot be nearest. In each spherical sector a probe bounds the distance everywhere in it: the nearest-site distance changes by no more than the meridian and parallel arcs from the probe. Bisecting unresolved sectors brackets the continuous maximum without assuming it falls on a grid point.

The golden-height control reduces the largest observed polar hole but is worse at some counts. It changes the sites, breaks the plastic pair, and this comparison does not measure the equator or interior. Neither it nor an axis-free map or the heptagon cover is established here as a better whole-ball placement. The shipped pattern is unchanged; the table describes sampled counts for its actual rotation words, not an asymptotic guarantee for an irrational rotation.

### When does a height return leave room for a polar hole?

**Derived scales, not opening and closing counts for a hole.** Write $V=4\pi/3$, $s=(V/N)^{1/3}$, and $q,Q$ for successive return denominators of the height word. The angular cap within chord $s$ on the unit sphere occupies height share $w=s^2/4$. Near a return the heights run in nearly repeating rows separated on average by $1/q$. The inequality $w<1/q$ begins at $N>V(q/4)^{3/2}$. At the other end the outer shell of depth $s$ has approximately $3Ns$ indices; it fits a full next return once $N\gtrsim[Q/(3V^{1/3})]^{3/2}$. With preceding denominator $q_-$ and next partial quotient $a$, $Q=aq+q_-$. These give the following **one-spacing windows**. Neither crossing places a gap at either pole.

| $q$ | $a$ | $Q$ | Predicted window in $\log_2 N$ |
|---:|---:|---:|---:|
| 111,891 | 141 | 15,826,910 | 24.224 to 32.463 |
| 15,826,910 | 80 | 1,266,264,691 | 34.940 to 41.946 |

**Proved — actual shell and gaps.** For a hole of radius $b$ centred at the pole, only radii $r_i=((i+1/2)/N)^{1/3}\ge1-b$ can enter. At each such index its allowed polar height share is $g\le[b^2-(1-r_i)^2]/(4r_i)$; deeper sites do **not** have the same height allowance as surface sites. Off the axis this same bound applies to the share $(1-\cos\gamma)/2$ measured from the hole's direction, so longitude matters too. With $b=s$ the shell begins at $i_0=\lceil N(1-s)^3-1/2\rceil$ and has $L=N-i_0$ sites.

The **multiset** of raw height gaps for those $L$ indices is independent of $i_0$: translation rotates the entire run. Here is an exact computation without visiting the shell. For word $H$ modulo $M=2^{64}$ take forward and backward steps of index lengths $u,v$, with residues $p,-d$. Start at $u=v=1$, $p=H$, $d=M-H$. While $u+v<L$, replace the longer residue by the positive difference and its index length by $u+v$ (Euclid's subtractions can be batched). This preserves $vp+ud=M$. At the stop, the successor of index $j$ is $j+u$ if it fits, otherwise $j-v$ if nonnegative, otherwise $j+u-v$. These three branches permute the run: their image intervals are $[u,L)$, $[0,L-v)$, and $[L-v,u)$. The positive arc lengths are $p,d,p+d$ with multiplicities $L-u,L-v,u+v-L$; their sum is $M$, so they go around exactly once and skip no height. For a singleton the gap is $M$. This proves the **possible** empty window, not its phase. The chart subsequently truncates each share to 53 bits; the geometric replay uses those shares.

**Measured against all fifteen counts above.** At exactly the sampled exponents inside the two windows, the longest raw gap exceeds $w$; at all the other samples it is smaller. Yet at $e=29.5$ the same gap is $8.66w$ for both poles: the north axis has no site within one spacing and the south axis does. At $e=40$ the gap is $6.37w$ and *neither* axis is empty. In fact the sampled exponents with an empty axis are just **30, 36, 38** south and **25.5, 28, 29.5, 30** north. There is no interval of actual pole openings determined by these two denominators alone.

For the **cap maxima** rather than the axes, compare the plastic and golden-height intervals at the same count and pole; no hole-size cutoff is fitted. If the windows are read as predicting “plastic larger inside, not larger outside”, they miss **20, 22, 24 and 34 on both poles, and 18 on the north**. South at 18 is unresolved (the brackets overlap). Every inside sample has the larger plastic reading on both poles; outside at 42 and 44 both plastic readings are smaller. In particular the swell at 34 starts before the second window; these ranges diagnose sensitivity to the return, not the magnitude or a guarantee between measured counts. Replay the window, actual shell gap, axial occupancy and both cap bounds with `cargo test --release --features experimental --test bend_motions polar_return_windows -- --ignored --nocapture`.

### Which counts actually leave the axis empty?

**Exact count intervals.** Multiply distances by $T=N^{1/3}$. Site $i$ then has fixed radius $A=(i+1/2)^{1/3}$, the pole moves out to $T$, and one spacing becomes the constant $B=(4\pi/3)^{1/3}$. For polar height share $g$, the squared distance is $(T-A)^2+4ATg$. This increases for $T\ge A$, so a site can cover the axis for only one interval of counts. Its first possible count is $i+1$; its last is

$$\left\lfloor\left[A(1-2g)+\sqrt{B^2-4A^2g(1-g)}\right]^3\right\rfloor.$$

A negative discriminant, or a last count below the first, gives no interval. This uses the **actual 53-bit height share** and the mathematical midpoint radius, not the final rounding of a rendered Cartesian coordinate. Union the intervals for one pole; the complementary counts are exactly where no dot lies within one spacing of that pole.

**Computed with integer bounds.** For $2^k\le i<2^{k+1}$, $4A^2g\le B^2<4$ is necessary. The modular first-hit search therefore skips straight to the heights within $2^{-2\lfloor k/3\rfloor}$ of the pole, allowing for the discarded word bits. The [endpoint calculation](../../../tests/motions/polar_bounds.rs) bounds the cube and square roots by integers, and $\pi$ by alternating arctangent sums; it refuses to round an ambiguous endpoint. From $2^{18}$ through $2^{44}$ inclusive, the **north** axis is empty on **4,450** disjoint intervals (1,516,722,604,632 counts); the **south** on **4,490** (1,788,557,670,786 counts). To list every interval, run `cargo test --release --features experimental --test bend_motions polar_axis_ranges -- --ignored --nocapture > axis-ranges.txt`. Lines `N a..=b` and `S a..=b` include both endpoints. Direct geometric checks agree on both axes at every count in the fifteen-row table. These are axis readings, not the maximum over the surrounding cap.

**Proved — how large a gap can one quotient allow?** Let $q,Q$ be consecutive convergent denominators of the **word**, $R=Q/q$, and $q\le N^{2/3}\le Q$. For either axis its nearest distance $d$ satisfies

$$d/s\ \le\ B^{-1}\sqrt{9 R^{2/3}+4N^{2/3}2^{-53}}.$$

To see why, take the last $m$ sites, with $m=q$ or $Q$. A run of $m$ consecutive heights is a translated equally spaced grid with one-sided shifts of spread less than $1/m$: the convergent error is at most $1/(m\,m_{\rm next})$ per step (zero for the final exact rational). Thus no raw height gap exceeds $2/m$. At either end of the height interval some site has $g\le 2/m+2^{-53}$, including share truncation. Its radial depth is at most $m/N$, since $1-\sqrt[3]{1-x}\le x$. Write $t=N^{2/3}/q$. With $m=q$ the squared bound in spacing units, multiplied by $B^2$ and omitting the displayed rounding term, is $1/t^2+8t$; with $m=Q$ it is $(R/t)^2+8t/R$. Choose $q$ for $t\le R^{2/3}$, otherwise $Q$ (then $Q\le N$). Either expression is at most $9R^{2/3}$. Since $R=a+q_-/q$ for next quotient $a$, the upper bound grows as its **cube root**, not proportionally to the quotient. This bounds what is possible; it neither predicts a peak nor proves the exponent sharp.

Anywhere in the measured three-spacing surface cap, add at most three spacings by the triangle inequality. This is a loose bound because it does not use longitude; it is not a bound for the whole ball. For comparison, the largest tabulated cap readings in the two regimes $q\le N^{2/3}\le Q$ reach about 3.02 spacings at $2^{29.5}$ and 1.79 at $2^{38}$ respectively, far below the cap bound.

### Which polar gaps change when the rotation words are replaced by their irrational steps?

**Verified for the height rotations.** The [integer replay](../../../tests/motions/polar_bounds.rs) brackets each irrational between adjacent multiples of $2^{-128}$ by the sign of its polynomial. Euclid's algorithm on both endpoints gives the same continued fraction through the first difference from the stored word. The large plastic partial quotients 141 and 80 above therefore belong to the irrational as well.

| Height | Last common convergent | Next for the stored word | Next for the irrational |
|---|---:|---:|---:|
| $1/\rho^2$ | $1452156091/2548356292$ | $13790973459/24201471319$ (quotient 9) | $7982349095/14008046151$ (5) |
| $1/\phi$ | $701408733/1134903170$ | $1836311903/2971215073$ (2) | $1134903170/1836311903$ (1) |

A return denominator is **not** an onset count for a different hole. At the shell's first index $i_0$, a step difference $\delta$ has already displaced the height by $i_0\delta$ turns. Only the **additional** drift to index $i$ is $(i-i_0)\delta$. For example, at $2^{38}$ the ideal golden height starts the shell about $1.41\times10^{-8}$ turns ahead of the word, almost the entire one-spacing pole window $s^2/4$; it gains only another $7.37\times10^{-11}$ turns across the shell. Longitude alone cannot tell which sites meet this height window.

**Measured.** Replace the plastic longitude by $1/\rho$ and the chosen height by its irrational step. Keep index zero at phase zero, the midpoint radius, the chart, and its 53-bit shares unchanged. For every candidate, multiplying both step bounds by its index selects the same share bucket. To skip safely, start the modular search at the ideal shell phase and widen the height window by one word unit per remaining index plus two units for rounding. The sector bounds are the same as above. Here “separate” means the two intervals of width 0.01 spacing are disjoint *before print rounding*. Overlap does not prove equal holes.

| Sampled count | Plastic poles that separate | Golden-height poles that separate |
|---|---|---|
| Every count in the preceding table through $2^{36}$ | neither | neither |
| $2^{38}$ | south | both |
| $2^{40}$ | both | north |
| $2^{42}$ | both | both |
| $2^{44}$ | both | south |

The large plastic north gap at $2^{29.5}$ persists: the lower endpoints are 3.02090 spacings with words and 3.02089 with the irrational steps. At $2^{40}$ the plastic south reading *falls* from 1.26596 to 1.13765 while the north reading *rises* from 1.27604 to 1.36137. Neither an improvement at both poles nor the first count of separation follows from these finite comparisons. Replay: `cargo test --release --features experimental --test bend_motions polar_caps_word_and_irrational -- --ignored --nocapture`.

The [cube-face comparison](patch-layout.md) keeps the shipped axis layout. Cube faces bound the largest hole at every count for the irrational steps; with the stored words they gave closer pairs than the axis in every whole-ball comparison measured.

### Surface and ball spacing of concentric turns

**Layered wins in the ball, plastic over the fill.** For each rule
move 256 dots linearly from their unit directions to their ball positions.
Plastic reads longitude, equal-area height and equal-volume radius. For pair gap
$a+tv$, test $t=\operatorname{clamp}_{[0,1]}(-a\cdot v/\|v\|^2)$
($t=0$ if $v=0$). This minimizes the squared chord over the whole path.
Only the endpoint minima use spacings: $\sqrt{4\pi/n}$ on the surface,
$(4\pi/(3n))^{1/3}$ in the ball.

| Measured minimum | Concentric | Layered | Plastic |
|---|---:|---:|---:|
| Surface / spacing | 0.055 | 0.054 | 0.339 |
| Path chord | 0.0122 | 0.0119 | 0.0751 |
| Ball / spacing | 0.540 | 0.855 | 0.595 |

Concentric keeps old dots without layers. With phases `golden(j+1)`
from $j=0$, its ball minimum exceeds 0.43 spacings at every $n=8$ to
1,024. A half-step improved separation in the ball but nearly merged
rays. The [uniform cube proof](../../proofs/turn.md#a-shell-free-change-of-measure)
preserves measure, not separation.
Replay `cargo test --locked --offline --features experimental --lib concentric::tests -- --nocapture`.

### Two clocks at the axis and centre

The [norm bound](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers) is for the algebraic readings before the chart.

**Measured in the ball**, read by longitude, equal-area height and equal-volume radius, in ideal spacings $(4\pi/(3n))^{1/3}$. Clear means three spacings from the axis and from the centre.

| Cover | Dots | Closest pair | Closest pair, clear | One dot in twenty within |
| --- | ---: | ---: | ---: | ---: |
| Two clocks | 4,181 | 0.466 | 0.902 | 0.906 |
| `cover::plastic` | 4,181 | 0.532 | 0.664 | 0.728 |
| Two clocks | 131,072 | 0.418 | 0.889 | 0.908 |
| `cover::plastic` | 131,072 | 0.532 | 0.664 | 0.739 |

Clear of the axis and the centre the closest pair lies within 0.02 of the floor proved for the readings. Along the axis and at the centre longitude stops measuring distance. There a difference of order one in reach or climb decides, the half-unit shear shows, and a few dots come within half a spacing. The worst pair is therefore not improved.

**What two clocks give up.** `cover::plastic` keeps no state and answers any dot by its index. Two clocks deal dots in sequence, show lattice planes as sheets and give a closer pair at both counts above. Both covers give rank $i$ the order $(i+1/2)/n$: changing $n$ moves the exact midpoint, not necessarily its `f64` reading. No law wins by the floor alone: it ranks fields under every squeeze, but a chart applies only some. Replay `cargo test --locked --offline --features experimental --lib clocks:: -- --nocapture`.

**A birth-ordered cover needs a complete search.** Consider plastic's conjugate readings assigning each integer pair a fixed turn and height. Its positive climb $x$ and reach $m$ give birth value $T=x\cosh^2(2\pi m)$. Ordering by birth lets a retained address keep its ray as the count changes.

**Cutoff argument (proved).** At its own birth a pair falls within $|m|\le(\log(4T)+6)/(4\pi)$ exactly when $x(1+e^{-4\pi|m|})^2\ge e^{-6}$. The two climb coefficients are $(3+\rho)/2$ and $(3\rho^2-\rho-3)/2$; their ratio is irrational by the degree of $\rho$. Their integer combinations are dense, so there is no positive lower bound on $x$, and this reach cutoff cannot include every birth. A finite-box comparison or area estimate does not certify exhaustion. An exact enumeration needs a bound coupling climb to reach, or a stated finite address domain.

### Which charts keep two clocks even?

**Those whose share directions cross squarely.** **Proved** for a linear chart: two dots stay $0.905\cdot\chi\cdot\lambda$ spacings apart, with $\chi$ the [crossing](../../../src/experimental/bend.rs) of the chart's three share directions and $\lambda$ what the turn's shear of reach and climb leaves ([what a chart keeps](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers)). A stretch along a share costs nothing; a lean of one share toward another does. Call the product what the chart **keeps**.

**Measured** at 32,768 dots of `cover::crystal`, in ideal spacings, with each chart's derivative at the dot. Both charts hold volume. The ball reads longitude, equal-area height and equal-volume radius. Flat layers read longitude, the share of a layer's disk inside the dot's ring, and the share of the ball below the layer; a layer's rim moves as the layer rises, so its order leans toward its height. Crowded means a neighbour within 0.7.

| Keeps | Ball: dots | Closest | One in 100 | Crowded | Layers: dots | Closest | One in 100 | Crowded |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| under 0.5 | 11 | 0.441 | 0.441 | 10 | 533 | 0.469 | 0.558 | 286 |
| 0.5–0.8 | 24 | 0.640 | 0.640 | 4 | 8,113 | 0.590 | 0.656 | 241 |
| 0.8–0.95 | 124 | 0.690 | 0.733 | 1 | 15,648 | 0.596 | 0.792 | 4 |
| 0.95–0.99 | 653 | 0.842 | 0.863 | 0 | 6,890 | 0.836 | 0.884 | 0 |
| 0.99 and up | 31,956 | 0.891 | 0.906 | 0 | 1,584 | 0.900 | 0.903 | 0 |

The ball keeps 0.99 or more at 31,956 dots, and there one dot in a hundred has its neighbour at the floor. Its 15 crowded dots lie at the axis and the centre, where the turn's direction is short and $\lambda$ falls: the keep names them with no margin chosen by hand. The layers keep that much at one dot in twenty, and all 531 of their crowded dots lie where they keep under 0.95. The product is first order in a curved chart whose order is a rank: 78 dots in the ball and 27 in the layers sit below it, the deepest by 0.12 and 0.21.

**Every chart and every bend crosses squarely; legs run together need not.** **Measured** by `bend::Route::lean_in_turn` and `Route::lean_together`, which search a route's frames and shares for its least [crossing](../../../src/experimental/bend.rs) and say where it lies. They read the crossing over the shares whose step moves the point: where the sphere's projection to the shadow is near dimension 1, the ball lies on its sphere to the last bit over most of the third share, and that share is left out. On every route between two of the eleven charts, both ways, each reading is below, or within $10^{-7}$ of, the least over 65 frames and nine shares a side. Run in turn, every route reads 1 to within the difference's error, under $10^{-6}$.

Every motion of a route run at once, on the straight path between the two charts' forms, folds the layout through itself on seven pairs: circle, cylinder and torus each with the ball and with the shadow, and the torus with the disk. There the crossing reaches 0 and the Jacobian's determinant changes sign. Six more pairs lean, each least at the edge of a share: circle, cylinder and torus each with the bowl and with the sphere, from 0.232 (torus with sphere) to 0.700 (circle with sphere). The straight path also jumps at its ends: two motions that leave rest together keep a finite ratio as both vanish, and that limit is not the chart.

Outside the fan and layer family, `Route::together` staggers the legs instead. Each leg runs at one pace over its own window and starts once the leg before it has run 3/8 of its way. The least crossing together reads the same both ways, mirrored along the route:

| From \ to | line | circle | square | cylinder | torus | disk | bowl | sphere | cube | ball | shadow |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| line | — | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| circle | 1 | — | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| square | 1 | 1 | — | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 |
| cylinder | 1 | 1 | 1 | — | 1 | 1 | 0.968 | 0.956 | 1 | 0.956 | 0.956 |
| torus | 1 | 1 | 1 | 1 | — | 0.865 | 0.865 | 0.865 | 1 | 0.865 | 0.865 |
| disk | 1 | 1 | 1 | 1 | 0.865 | — | 1 | 1 | 1 | 1 | 1 |
| bowl | 1 | 1 | 1 | 0.968 | 0.865 | 1 | — | 1 | 1 | 1 | 1 |
| sphere | 1 | 1 | 1 | 0.956 | 0.865 | 1 | 1 | — | 1 | 1 | † |
| cube | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | — | 1 | 1 |
| ball | 1 | 1 | 1 | 0.956 | 0.865 | 1 | 1 | 1 | 1 | — | 1 |
| shadow | 1 | 1 | 1 | 0.956 | 0.865 | 1 | 1 | † | 1 | 1 | — |

† One leg, the projection, which runs together as it does in turn. A route of one leg is its bend, bit for bit.

Run together, the legs lean further than in turn on 9 of the 55 pairs: the torus with the disk, bowl, sphere, ball and shadow, all at 0.865, and the cylinder with the bowl at 0.968 and with the sphere, ball and shadow at 0.956. Nothing folds. Nothing jumps either: at each end and either side of every leg's start and stop, a step of $10^{-9}$ moves no share more than $10^{-6}$, or a step $10^{-12}$ moves it at least ten times less. The second case is a cap closing onto the sphere: it moves as the root of its step, $5\cdot10^{-5}$ at $10^{-9}$, on its own bend as on every route through it. The projection's centre share is the one point excluded: above dimension 1 it lays the centre.

**Positive local stretch does not choose the overlap.** The roll and ring
stretch lengths by $1-b y$ and $1-w(y_{\rm rolled}-y_{\rm axis})$,
respectively. Suppose each next motion starts as early as those two signs
allow. From cylinder to disk the fan is flat ($y=0$) and there is no ring
($w=0$): both factors are identically one. The rule therefore allows both
legs to run at once. The crossing is one even where the sheet wraps twice.

At fan amount $f$, put $k=\pi f$. The fan's greatest horizontal coordinate
before rolling is $X=\sqrt{(1-f)^2+4k}\sin(\min(k,\pi/2))/k$, with $X(0)=1$.
The roll at amount $r$ turns through $2\pi rX$ across that width. Opposite
fan angles have the same height along the cylinder axis. If $rX>1$, the
sheet therefore meets itself: the points at horizontal coordinates
$\pm1/r$ differ by exactly one revolution. With equal-speed windows delayed
by $d$, $r=1-d-f$ during overlap, so avoiding an extra wrap on this pair
requires $d\ge\max_f(1-f-1/X)$ (numerically 0.2072 near $f=0.1519$).
Equality permits first contact. This bound is for a flat fan on a cylinder;
it does not certify the cap, a second roll, or the space between layers.

**Measured both ways.** At $f=1/4$, second share $7/8$, the simultaneous
route sends first shares 0.10963775174 and 0.89036224826 to the same point
(gap below $2\cdot10^{-16}$); the current route leaves 0.96936 between
those same dots at the same progress, mirrored on return. On 256 matched
shares $(\{(i+1/2)/\phi\},(i+1/2)/256)$ and 64 time intervals, mean travel
was 1.36782 simultaneous versus 1.45654 staggered in either direction.
The least sampled crossing exceeded 0.9999999998 on both. Endpoint
placements matched exactly; a step of $10^{-9}$ from either end moved
no sampled point more than $5.5\cdot10^{-9}$. The shorter path loses
separation despite passing both the endpoint and local tests. The torus-to-disk
witness above limits the current *local crossing* at 0.865; cylinder-to-disk
already rules out choosing overlap by the two signs alone. Keep 3/8 as a
measured convention, not an optimal or universal delay.

**What a fold costs.** The 32,768 dots of the two-clock cover (the golden cover on the torus-to-disk frame, which reads two shares) count as crowded when nearer a neighbour than 0.7 spacings. The spacing is that of dots spread evenly over the frame's measure, with folded layers counted again, or else each dot's own spacing:

| Pair | Straight path, worst frame | Staggered, worst frame |
|---|---:|---:|
| circle → ball | 7,839 / 3,722 | 15 / 15 |
| circle → shadow | 15,320 / 10,660 | 33 / 41 |
| cylinder → ball | 11,916 / 5,821 | 0 / 0 |
| cylinder → shadow | 11,603 / 6,846 | 0 / 0 |
| torus → ball | 12,563 / 2,624 | 0 / 0 |
| torus → shadow | 13,671 / 2,628 | 0 / 0 |
| torus → disk | 8,111 / 4,267 | 0 / 0 |

The circle's staggered routes cross squarely throughout, within $10^{-6}$ of 1, so no frame of theirs is the worst: they are read where they end, on the ball or the shadow itself, whose axis and centre crowd as they do on their own. Replay `cargo test --release --features experimental --lib bend:: -- --include-ignored --nocapture`.

**A cube read by shells instead of depth.** [The cone-volume transport](shell/cube.md) rounds the ball continuously into a cube. On matched dots the paths are nearly straight, but the worst corner probe is farther from the cover.

### Do three clocks fill the 4-ball as two fill the ball?

`cover::rests` reads a law with any number of real rests as a turn, reaches and a climb, and [the floor carries over](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers): $2/D^{1/8}$ for four rests. `clocks::cover_four_rests` uses $x^4-4x^2-x+1$, of discriminant 1957 and floor 0.775, which holds no law of two rests. The comparison is the least law with four real rests, $x^4-x^3-3x^2+x+1$ of discriminant 725 and floor 0.878, which [holds golden's](#does-hiding-one-reading-of-a-law-remove-a-lattices-sheets).

**Measured in the 4-ball**, read by longitude, equal-area height, the polar angle by its share of the 3-sphere, and the fourth root of the order as radius, in ideal spacings $(\pi^2/(2n))^{1/4}$. The rests are read largest first. Clear means three spacings from the plane through the centre on which longitude stops measuring distance; for two clocks, from the axis and the centre as above. A hole is the distance from a place to its nearest dot. It was searched uphill from the 64 places most alone among those a spacing and a half from a dot along each axis, so each figure is **a place found: the true largest hole is at least this**. A clear hole also lies a spacing or more inside the rim.

| Cover | Dots | Closest pair | Closest pair, clear | One dot in twenty within | Largest hole | Largest hole, clear |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Four rests, 1957 | 4,096 | 0.647 | 0.801 | 0.787 | 1.244 | 0.928 |
| Four rests, 1957 | 32,768 | 0.542 | 0.773 | 0.787 | 1.186 | 0.941 |
| Four rests, 725 | 4,096 | 0.565 | 0.888 | 0.881 | 1.323 | 0.936 |
| Four rests, 725 | 32,768 | 0.497 | 0.874 | 0.886 | 1.808 | 0.951 |
| Two clocks, 3-ball | 4,181 | 0.466 | 0.902 | 0.906 | 1.105 | 0.853 |
| Two clocks, 3-ball | 32,768 | 0.441 | 0.903 | 0.908 | 1.133 | 0.858 |

One degree up the family reads as it does in the ball. Clear of the plane the closest pair lies within 0.03 of its law's floor and the holes stay under one spacing. On the plane a few dots come closer, as they do on the ball's axis. Every largest hole found lies on the rim, for two clocks as well.

**A law inside the law.** The least law holds its higher floor clear of the plane, but at 32,768 dots its largest hole found is 1.81 spacings wide and lies where the rim meets the plane, within 0.02 spacings of it. The law with no smaller law inside leaves 1.19, 3.9 spacings from the plane. Readings one and three of the least law agree on golden's whole numbers, so its turn and its second reach are not independent; the measurement does not show that this alone makes the hole. The library's four rests are therefore the larger law's.

Replay the 4-ball fill, two-turn comparison and readings tables below together: `cargo test --locked --offline --features experimental --lib -- in_the_four_ball two_turns clocks::tests::readings --nocapture`. For this fill table alone, keep only the `in_the_four_ball` filter.

### What changes when both planes of the 4-ball turn?

`clocks::cover_two_turns` takes four roots explicitly and deals two phases, a reach share $h$, and an order share $v$ by [the same strip walk](../../proofs/turn.md#two-turns-from-four-roots) as two clocks. At radius $v^{1/4}$ put the first angle on a circle of relative radius $\sqrt{1-h}$ and the second on one of radius $\sqrt h$. **Proved:** in the two polar planes the volume element is $r_1r_2\,dr_1\,dr_2\,d\theta_1\,d\theta_2$. With $r_1^2=\sqrt v(1-h)$ and $r_2^2=\sqrt v h$ it is constant per unit of the four shares.

**Measured:** each entry is **closest pair / largest hole found**, in ideal spacings. For pairs both ends must lie in the named region. Bulk is at least three spacings from both coordinate planes and one inside the rim; at 4,096 dots this leaves a narrow region, so its pair minimum is not typical of the whole ball. Rim pairs use the outermost spacing; a rim-plane pair must also lie within one spacing of that plane. Hole probes lie in the bulk, exactly on the rim, or exactly on the indicated rim circle. Each distance is to the nearest dot of the **whole** cover. Both charts use the same 8,192 Halton starts per region and a coordinate search from the best 16. These are lower bounds on the maximum, not certificates; the earlier table uses different starts.

| Discriminant | Dots | Turns | Bulk | Rim | Rim in first plane | Rim in second plane |
|---:|---:|---:|---:|---:|---:|---:|
| 1957 | 4,096 | 1 | 1.939 / .933 | .647 / 1.141 | .829 / .995 | .647 / 1.063 |
| 1957 | 4,096 | 2 | 3.563 / .913 | .398 / 1.439 | .484 / 1.233 | .398 / 1.439 |
| 1957 | 32,768 | 1 | .773 / .907 | .606 / 1.162 | .875 / 1.030 | .606 / 1.050 |
| 1957 | 32,768 | 2 | .779 / .947 | .252 / 1.704 | .347 / 1.515 | .252 / 1.686 |
| 725 | 4,096 | 1 | 1.859 / .871 | .565 / 1.260 | .953 / 1.024 | .565 / 1.260 |
| 725 | 4,096 | 2 | 2.244 / .961 | .618 / 1.281 | .766 / 1.016 | .618 / 1.195 |
| 725 | 32,768 | 1 | .874 / .907 | .497 / 1.807 | .912 / .973 | .497 / 1.807 |
| 725 | 32,768 | 2 | .666 / 1.015 | .581 / 1.222 | .639 / 1.059 | .663 / 1.111 |

At 32,768 dots the second turn helps the 725 law at its troublesome rim circle, but costs separation in the bulk. For 1957 it costs both rim spacing and rim coverage. Keep the one-turn default. Replay `cargo test --locked --offline --features experimental --lib two_turns`.

**Which slice does the Lab show?** At 32,768 dots we compared all four at the same isometric pose with Stack on. Cut keeps dots within 0.05 of the fourth coordinate `1 − 2·Cut`. These are counts of the retained dots, not estimates of the largest hole:

| Discriminant | Turns | Middle (Cut 0.5) | Near the rim (Cut 0.9) |
|---:|---:|---:|---:|
| 1957 | 1 | 2,779 | 598 |
| 1957 | 2 | 2,788 | 599 |
| 725 | 1 | 2,780 | 605 |
| 725 | 2 | 2,771 | 610 |

In all eight browser frames, a Cut step of 0.01 and back restored every drawn position exactly. **Visual observation:** both one-turn middle slices looked round and even. Both two-turn outlines showed a notch, with a sparse wedge inside the 1957 notch. Moving Cut did not distinguish the charts by position jitter. Of the one-turn charts, 1957 had the smaller measured 4-D rim hole above (1.162 versus 1.807 spacings), not a bound inferred from the picture. The Lab therefore keeps one slice: 1957 with one turn.

### Does a cover on the readings themselves earn its seam?

`cover::rests` subtracts the turn from each reach and from the climb, so a whole turn changes neither, and the shares of $\alpha$ and $\alpha+1$ meet across the turn's seam. Neither the floor nor the bound on the walk's steps is proved for those shares. Both are proved for a box on the readings themselves. The test-only readings cover deals the whole numbers whose first reading $\sigma_1$ lies in $[-\tfrac12,\tfrac12)$, whose middle readings lie in a box of width $w=(\mathrm{room}\cdot n)^{1/(D-1)}$ placed as `cover::rests` places its window, and whose last reading is zero or positive. It deals them in order of the last reading. The turn is read as $\sigma_1+\tfrac12$, each reach is read across the box, and the order is read as the rank's slot. The lattice does not meet itself across the seam: $\alpha+1$ moves every reading by 1, not just the turn.

**Proved, on the readings at unit density** (each reading over the box's width, the turn as it stands, in spacings $n^{-1/D}$). With the turn read straight, the $D$ readings of a difference multiply to at least $1/\mathrm{room}$ in spacings. Every pair is therefore at least $\sqrt D\,\mathrm{room}^{-1/D}$ apart, under every squeeze of the readings: 0.775 for $x^4-4x^2-x+1$ and 0.905 for the heptagon law. Across the seam the wrapped turn difference is not a reading of the difference. Only the other $D-1$ readings bound it, and they multiply to more than $n^{-1/D}/\mathrm{room}$. That gives the floor $\sqrt{D-1}\,(n^{-1/D}/\mathrm{room})^{1/(D-1)}$, which falls as $n^{-1/(D(D-1))}$: 0.245 at 4,096 dots in four rests and 0.133 at 4,181 in three. **Measured.** At those counts the readings themselves hold 0.850 straight and 0.870 across the seam in four rests, and 0.992 and 1.044 in three.

**Measured in the ball and the 4-ball**, on the charts and at the counts above. *Closest pair, clear* requires **both endpoints** to be more than three spacings from the seam and from the axis or plane. *Across the seam* requires the segment to cross the half-plane of zero longitude, with both endpoints clear of the axis or plane. Searching endpoints within two spacings of the seam suffices: any shorter crossing segment has both ends in that band. *One dot in twenty* uses nearest-neighbour distances over **all** dots. For the hole columns, clearance restricts the probe, not its neighbours: a probe's distance is always measured to the nearest of all dots. Each hole reported is the largest **found**, a lower bound on the true maximum.

| Cover | Dots | Closest pair | Closest pair, clear | Across the seam | One dot in twenty within | Largest hole | Largest hole, clear |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Four rests, 1957 | 4,096 | 0.647 | 0.801 | 0.805 | 0.787 | 1.244 | 0.928 |
| Readings, 1957 | 4,096 | 0.543 | 0.803 | 0.634 | 0.785 | 1.313 | 0.923 |
| Four rests, 1957 | 32,768 | 0.542 | 0.773 | 0.775 | 0.787 | 1.186 | 0.941 |
| Readings, 1957 | 32,768 | 0.522 | 0.775 | 0.633 | 0.784 | 1.237 | 0.945 |
| Two clocks, 3-ball | 4,181 | 0.466 | 0.903 | 0.904 | 0.906 | 1.105 | 0.853 |
| Readings, heptagon | 4,181 | 0.547 | 0.902 | 0.836 | 0.905 | 1.075 | 0.850 |
| Two clocks, 3-ball | 32,768 | 0.441 | 0.903 | 0.905 | 0.908 | 1.133 | 0.858 |
| Readings, heptagon | 32,768 | 0.433 | 0.901 | 0.721 | 0.908 | 1.069 | 0.854 |

Requiring just one clear endpoint answers a different question. At 4,096 dots it gives 0.874 rather than 0.888 for the discriminant-725 cover off the plane. For two clocks off the axis it gives 0.888 rather than 0.889 at 131,072 dots and 0.902 rather than 0.903 at 32,768. With the additional seam exclusion it gives 0.902 rather than 0.903 at both 4,181 and 32,768.

**Keep `cover::rests`** (`cover_four_rests`, `cover::crystal`). Clear
minima and whole-cover fifth percentiles match the readings cover within
0.003 spacings. The holes favour different rules in the two balls. But
the readings cover loses 0.07–0.18 spacings across the seam against
the existing covers and needs [longer step lists](#does-the-readings-cover-still-take-more-steps-at-the-largest-counts).
Keep it as a control: the extra window side buys a straight-reading
floor and a uniform list bound, neither proved for the subtracted shares.

### Does the readings cover still take more steps at the largest counts?

**Yes at every $2^k$ dots, $k=0,\ldots,63$ (measured).** Count step
choices, not dots visited. The largest `cover::rests` fraction was
12/18 at $2^{63}$; it never exceeded half for the heptagon or for
1957 at $6\le k\le24$.

| Law | `cover::rests` | Readings | At $2^{63}$, respectively |
|---|---:|---:|---:|
| Heptagon | 3 | 6–9 | 3 vs 8 |
| $x^4-4x^2-x+1$ (1957) | 7–12 | 15–22 | 12 vs 18 |
| $x^4-x^3-3x^2+x+1$ (725) | 7–14 | not tested | 9 vs — |

**Search cost differs from list length.** At $k=6,24,63$ the
[reduced search](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers)
visited 61, 55, 452 candidates for 1957 and 56, 65, 45 for 725, including
partial addresses at all trial depths. Neither exceeded $180+44k$ on
this sweep. For $6\le k\le24$ the independent power-basis scan matched
both quartics step for step, including every integer reading increment.

**Why units help the readings cover.** At $2^{63}$ in four rests,
binary64 cannot reliably recover a last reading near $10^{-12}$ from
terms near $10^7$. Multiplication by a unit $\varepsilon$ permutes whole
numbers. Choose its sign so $\varepsilon_D>0$: this preserves climb
order and scales each window side $S_r$ by $|\varepsilon_r|$, reflecting
the fit boxes where negative. Thus list length is unchanged.
For a root $t$ of $f$, $t-c$ has norm $\pm1$ when $f(c)=\pm1$:
use $t,t+1$ for both matched laws and also $t-2$ for 1957.

**Why these units suffice.** Their log magnitudes span the zero-sum
hyperplane. For the heptagon, $t$ and $1/(t+1)$ each shrink at just one
root, different for each. For 1957 take $t-2,t^2/(t+1),(t+1)^3(t-2)$:
each shrinks at just the corresponding root in $(2.05,2.07)$,
$(0.39,0.41)$, $(-0.70,-0.68)$ and expands at all others (fourth root
in $(-1.8,-1.75)$). Drop the remaining row: the absolute diagonal
entry exceeds the sum of the others in each column since logs sum to
zero. Thus the original units span too. Removing their integral powers
leaves window sides $\mathrm{room}^{1/D}\prod_j|\varepsilon_{j,r}|^{x_j}$
with $0\le x_j<1$.
These are bounded above and away from zero. In each sign pattern choose
a positive-climb step shorter in each window direction than half the
smallest side, by the [density argument](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers).
Their boxes cover every such window; only finitely many lattice points
fit the largest sides up to their greatest climb. This gives no numerical
maximum and does not apply after subtracting the turn.

**Measured checks.** The carried sides lay in $[0.1,6)$ times
$\mathrm{room}^{1/D}$. Counts agreed after another multiplication by
each unit, ignoring slivers below $10^{-9}$ vs $10^{-6}$ of a side,
and without reduction through $k=24$. At six sizes through 4,096 the
walk matched search and sort, independently checked by coefficient
enumeration at 20 dots (1957) and 300 (heptagon).

Grids of $24^3$ shapes for 1957 and $64^2$ for the heptagon gave 15–27
and 7–9 steps. The sampled maxima only bound the true maxima from
below. The second grid misses six at 2, 4 and 8 dots. At unit turn width the boxes for a step
and that step plus one meet exactly. Changing the width to 0.999 or
1.001 raises the count to seven or eight.

```sh
cargo test --locked --offline --features experimental --lib clocks::tests::readings
cargo test --locked --offline --features experimental --lib reduced_window_lengths_through_the_largest_dyadic_count
cargo test --locked --offline --features experimental --lib two_reaches_take_few_steps
```

### How do the four ball constructions read on one instrument?

**Measured, not proved.** All four constructions and the reference produced exactly the requested number of dots in the unit ball, so $N$ is the column's count. *Closest pair* is the least distance between two dots of the whole ball over the ideal spacing $(4\pi/(3N))^{1/3}$. *Row peak* takes the 1,024 dots nearest $(0.65,0,0)$ and reports the largest $|\sum e^{2\pi i k\cdot p}/1024|^2$ across 384 Fibonacci directions and frequencies 0.75, 1 and 1.25 per spacing. The [golden lift gate comparison](#does-a-marked-golden-disk-keep-its-order-when-its-edge-fills-a-ball) uses the same statistic on subsets; here the aperture is drawn from each whole ball.

| Construction | Chart | Closest pair at 4,181 | 16,384 | 131,072 | Row peak at 4,181 | 16,384 | 131,072 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [`layered::cover_ball`](../../../src/experimental/layered.rs) | shells about one spacing thick, each a sphere under `cover::golden` | 0.868 | 0.855 | 0.855 | 0.0277 | 0.0332 | 0.0736 |
| [`concentric::cover_concentric`](../../../src/experimental/concentric.rs) | three turns in a cube, mapped concentrically | 0.524 | 0.527 | 0.429 | 0.0163 | 0.0294 | 0.0467 |
| [`cover::crystal`](../../../src/cover.rs) | longitude, equal-area height, equal-volume radius | 0.466 | 0.365 | 0.418 | 0.0165 | 0.0263 | 0.0386 |
| [`golden_lift::sample`](../../../src/experimental/golden_lift.rs) | golden longitude; radius and height from age and gate | 0.178 | 0.087 | 0.044 | 0.0084 | 0.0087 | 0.0063 |
| Reference: [`cover::plastic`](../../../src/cover.rs) | longitude, equal-area height, equal-volume radius | 0.532 | 0.532 | 0.532 | 0.0113 | 0.0366 | 0.0813 |

**What the columns do not measure.** The closest pair is the single worst pair, not the typical spacing: [clear of the axis and the centre](#two-clocks-at-the-axis-and-centre) two clocks hold about 0.89 or more where the reference holds 0.66. The row peak is a maximum over that finite grid of directions and frequencies in one aperture, not over all waves or places. Neither column says whether a dot keeps its place when the count changes; [the window readings](#which-covers-are-one-lattice-read-through-an-opening-window) do. At 131,072 the widest worst pair has the highest peak of the four, and the lowest peak has the closest worst pair. Neither measurement ranks the constructions overall.

Replay `cargo test --locked --offline --features experimental --lib ball_constructions_side_by_side -- --nocapture`.

### What changes when plastic drives the golden turn?

**Construction.** Let `ρ³ = ρ+1` with `ρ>1`. Keep `1/ρ` as the height step.
For longitude the independent overlay uses `1/φ`, while `cover::coupled`
uses `1/x` for `x = (1+√(5+4ρ))/2`. Thus `x(x−1)=ρ³`, or
`P(x²−x−1)=0` for `P(t)=t³−t−1`. The independent overlay does not satisfy
that coupling. These are two specified readings, not the unique deal of
either field. Both start at label zero, use the nearest odd 64-bit steps,
and take the midpoint of the label's slot as volume. Crystal retains its
usual climb order. Dots are compared by rank, not by matching a location.

**Measured.** All three feed the same longitude,
height and volume chart. Least and row use the preceding whole-ball
spacing and local row meter. Fixed is the squared mean amplitude at
`(4,4,4)` cycles per unit over **all** sites, not a search for the strongest
sheet.

| Source | Least / row at 4,181 | Least / row at 100,000 | Fixed at 100,000 |
|---|---:|---:|---:|
| Crystal | 0.46605 / 0.01648 | 0.40431 / 0.03037 | 0.000003 |
| Independent overlay | 0.37277 / 0.01892 | 0.37277 / 0.05112 | 0.000002 |
| Coupled | 0.35887 / 0.01156 | 0.35887 / 0.05128 | 0.000002 |

The coupled row peak goes from lowest of the three to highest at the
other count. This measures only the tested waves; it does not identify
a ripple in a moving picture or establish a best geometry.
Replay: `cargo test --locked --offline --release --features experimental --lib coupled_ball_comparison -- --ignored --nocapture`.

### Can a finite row scan miss a sheet on the same dots?

**Yes, measured.** At a turn of 15°, the scan ranks the face-centered cubic lattice *below* crystal, even though the lattice has a wave of strength one. Nothing moved except the scan. These are squared mean amplitudes, not distances:

| Ball | Scan at 0° | 15° | 37° | 71° | Fixed wave $(4,4,4)$ |
|---|---:|---:|---:|---:|---:|
| Face-centered cubic | 0.39274 | 0.02990 | 0.82668 | 0.58577 | 1.00000 |
| Crystal | 0.05895 | 0.05374 | 0.05866 | 0.06887 | 0.00555 |

Both unit balls have 1,061 sites. In each, select the 128 nearest $(0.65,0,0)$ once; ties keep generation order. Turn 64 golden directions about the $z$ axis, using the same four frequencies at every angle: $0.75,1,\sqrt{48}\,s,1.25$ cycles per spacing $s=(4\pi/(3N))^{1/3}$. The third frequency (1.09499) matches the fixed wave's length, so the scan can miss its direction even when it has its frequency. The crystal sites are the ordinary ball reading, not a different choice of longitude.

**Why this calibrates the probe.** The lattice consists of $(i,j,k)/8$ inside the ball with $i+j+k$ even. Its dot product with $(4,4,4)$ is an integer, so every phase is one in *any* aperture. Turning sites and wave together preserves every dot product. Turning only the scan preserves physical spacing but not the tested waves. The four crystal peaks describe this aperture and these directions; they do not bound all sheets.

**Gated rows are not interchangeable.** The golden lift in the preceding table has an address gate and a known longitude lock, not a predicted spatial plane wave for that aperture. The [quartic gate](#does-hiding-one-reading-of-a-law-remove-a-lattices-sheets) does have a predicted wave: its squared mean amplitude measures 0.85–0.96 across the six squeezes on 1,024 sites nearest the centre of a flat box. Those are not the golden lift's sites or this off-centre ball aperture.

Replay: `cargo test --locked --offline --features experimental --lib row_probe_turning -- --include-ignored --nocapture`. The four-site check runs by default; the table is opt-in.

### Does a sheet seen edge-on leave a wider hole in the ball's shadow?

**Not as a rule, measured.** The hole changes with the view and the wave does not. On the same two balls of 1,061 sites, unchanged, drop every site straight along a viewing direction onto the unit disk, at the ball's own scale. The reading is the widest hole: the largest distance from any point of the disk, rim included, to the nearest shadow. It is not the closest pair of shadows, which is zero wherever one site stands behind another.

| Ball | View | Places | Widest hole | Within half the radius |
|---|---|---:|---:|---:|
| Face-centered cubic | down a cube axis, $(0,0,1)$ | 197 | 0.12414 | 0.08839 |
| | down the wave, $(1,1,1)$ | 349 | 0.09745 | 0.05893 |
| | across the wave, $(1,-1,0)$ | 139 | 0.15176 | 0.09375 |
| | across the wave, $(1,1,-2)$ | 243 | 0.14015 | 0.08463 |
| Crystal | $(0,0,1)$ | 1,061 | 0.09721 | 0.06275 |
| | $(1,1,1)$ | 1,061 | 0.11801 | 0.07320 |
| | $(1,-1,0)$ | 1,061 | 0.11009 | 0.06804 |
| | $(1,1,-2)$ | 1,061 | 0.11967 | 0.06495 |

Distances are in disk radii. Places counts distinct shadows. The last column is the widest hole in the concentric disk of half the radius, with sites outside it still counting as near. The wave is the fixed wave $(4,4,4)$ of the preceding table. Summed over every site, not that table's 128, its strength is 1.00000 on the lattice and 0.00101 on the crystal.

**Proved.** A repeated place does not change the hole: the distance to the nearest place ignores multiplicity. The wave sum, by contrast, counts every site, including sites sharing a shadow. For an orthogonal projection $P$ and a wave vector $w$ in the projection plane, $w\cdot Pp=w\cdot p$: projection preserves every site's phase, hence the strength at $w$. Thus the lattice's shadow from $(1,-1,0)$ and from $(1,1,-2)$ has rows of strength one, $1/(4\sqrt3)$ apart. Looking along $(1,1,1)$ projects this wave vector to zero, not to a row direction in the shadow. Each lattice shadow is a piece of a plane lattice, and clear of the rim its widest hole reaches the circle through three neighbouring places: $1/(8\sqrt2)$ for squares of side $1/8$; $\sqrt2/24$ for triangles of side $1/(4\sqrt6)$; $3/32$ for rectangles $1/(4\sqrt2)$ by $1/4$ with a place at each centre; and half the diagonal of rectangles $1/(8\sqrt2)$ by $1/(4\sqrt3)$. These are the four lattice entries of the last column.

**Measured.** On the lattice the widest hole changes by a factor of 1.56 between these views, and by 1.59 within half the radius. It is smallest down the wave, where the wave cannot be seen. The two views across the wave have the two widest holes over the whole disk, but within half the radius the cube-axis view falls between them. Within half the radius the holes of both views across the wave exceed half the spacing of its rows, 0.07217, because the places along each row are spaced as well. On the crystal, where that wave has strength 0.00101, the same four views differ by a factor of 1.23, and by 1.17 within half the radius. Down the wave the lattice's 349 places leave a narrower hole than the crystal's 1,061; in the other three views its places leave a wider one. In all eight shadows the hole over the whole disk is wider than the one within half the radius, so the widest hole lies outside that inner disk.

**What this does and does not establish.** A wave of strength one is not a hole: the same sites carry the same wave from every side and leave holes that differ by more than half. Nor does the number of places order the holes. These are two sets at one count seen from four directions. They do not order the two constructions at other counts or from other directions, and they do not bound either ball's hole over all views.

**Proved — the local spacing fails at the rim.** A unit ball of uniform volume projects to the probability density $f(r)=3\sqrt{1-r^2}/(2\pi)$ on the unit disk: the chord above a point divided by the ball's volume. For $N$ sites the local spacing is $1/\sqrt{Nf(r)}$. **Measured:** in all eight views a point on the rim witnesses the whole-disk maximum to rounding (checked against every site). Thus every widest hole has radius **zero in pointwise spacing units**: not a zero physical hole but an infinite local spacing. This quotient cannot compare the views.

**Proved — the mass a finite hole excludes.** A hole of radius $h$ centred at $p$ excludes the projected mass of its entire open circle, not just its centre. In site units the reference mass is $N\int_{|x-p|<h} f(|x|)\,d^2x$, with zero density outside the unit disk. It is the expected number in that fixed circle for a uniform ball, not a tail probability for the largest hole. The mass outside radius $t$ is exactly $(1-t^2)^{3/2}$. The replay sums radial shells weighted by the angular fraction inside the circle, bounding that fraction by its extrema on each shell. For $a=|p|>0$ the fraction on a partially covered shell is $\arccos((t^2+a^2-h^2)/(2at))/\pi$; its only possible interior extremum is at $t=\sqrt{a^2-h^2}$. A control circle with diameter from the origin to the rim has mass $1/2-2/(3\pi)$, by integrating its radial extent $\cos\theta$.

**Measured**, reference mass in equivalent sites (midpoint of each integration bracket, rounded to one decimal). “Inner” is one widest physical hole with centre within half the radius, not the maximum over mass-weighted holes. Coincident projected sites count separately in $N$, but only once when locating empty space.

| View | FCC rim | FCC inner | Crystal rim | Crystal inner |
|---|---:|---:|---:|---:|
| $(0,0,1)$ | 3.5 | 10.9 | 1.9 | 5.7 |
| $(1,1,1)$ | 2.0 | 5.1 | 3.1 | 7.4 |
| $(1,-1,0)$ | 5.8 | 12.1 | 2.6 | 6.7 |
| $(1,1,-2)$ | 4.8 | 10.3 | 3.2 | 5.8 |

The physical rim holes are larger, but in **every** view their empty circles exclude *less* uniform-ball mass than the inner winners. Relative to that interior comparison there is no excess after allowing for thinning and for the part of the circle outside the disk. The rim masses still vary with the view; density alone predicts neither the winning location nor the absence of sites there.

Replay: `cargo test --locked --offline --features experimental --lib shadow_hole -- --include-ignored --nocapture`. The seven-site control, the lattice's closed forms and the control circle's mass run by default; the two tables are opt-in.

## Replay checks

[Clocks tests](../../../src/clocks.rs): `the_walk_deals_the_strips_pairs_in_order_of_climb` compares the walk with every pair of the strip, sorted, at seven counts through 4,181. `two_dots_close_in_two_readings_are_far_in_the_third` checks the product on every two of 1,000 dots and that a unit attains 1. `in_the_ball_two_clocks_hold_off_the_axis_and_centre_where_one_does_not` pins the ball table at both counts.

`a_cover_is_one_lattice_through_an_opening_window_or_says_why_not` reconstructs golden and plastic shares from the word steps and 3-ball positions from the addressed cube and a separate concentric chart. It also checks kept two-clock readings, departures, the rank gap and the uniform displacement bound violated by layered.

[Gate test](../../../tests/gate_rows.rs): `one_hidden_reading_keeps_the_sheets_and_costs_spacing` compares closest pairs and fifth percentiles under six squeezes, reports a separate restricted candidate-product minimum, measures the finite Fourier sum at the wave selected by the uniform-gate prediction, and checks the golden columns in a cube 48 wide. `the_ball_chart_fades_a_sheet_as_the_window_grows` holds the lattice at 1 before the chart, the fall with the width at every place for both sets and counts, and the mid-radius figures.
