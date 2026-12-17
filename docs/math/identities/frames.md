# Frames, areas and volumes

## [Which null lines and planes are the same?](../ladder/observation.md#can-the-old-cusp-date-a-salem-tick)

Keep the **form, domain and marks** with each family. Identify two examples only by a change of coordinates preserving those data and carrying the stated operation along. A real line forgets scale and sign; a ray keeps the sign. On a rational line in a lattice the two primitive generators differ by sign.

For a symmetric form $B$, a null line has a generator $v\ne0$ with $B(v,v)=0$. For a subspace $W$ check the **whole** Gram matrix:

| Test | What it tells you | Where the distinction matters |
|---|---|---|
| $B(v,W)=0$, $v\in W$ | Radical of the restriction, not necessarily of the ambient form | The [weighted star](trees.md#tune-a-weighted-star-to-its-parabolic-threshold) shears. Beside $E_8$ distinguish [one radical direction, two, and a hyperbolic pair](../ladder/trees.md#where-does-each-rung-sit-on-a-weighted-projective-line). A [fourth mirror](../ladder/growth.md#can-every-pair-return-while-the-four-mirrors-stretch) moves the radical of a face. |
| Two null generators pair nontrivially | Their plane has **only two** null lines | [Reciprocal scaling](../../proofs/ratio.md) fixes the rays, not their lengths in a positive metric. At [rank ten](../ladder/growth.md#what-do-the-first-shear-and-boost-move) the integral chart pair is not the real eigenpair. |
| $B(W,W)=0$ | Every direction in $W$ is null | A [spiral](../ladder/trees.md#which-form-does-a-rung-keep-and-where-is-its-time) can preserve a real expanding plane without fixing a line in it. A [plastic triple](../ladder/lattice.md#how-much-room-does-a-plastic-clock-need-beside-leech) needs three null directions together, not just three null vectors. |
| $N(z)=0$, $z\ne0$ in the real split octonions | Left and right multiplication give [totally null four-planes](../recurrences/steps.md#how-does-a-null-four-plane-name-a-direction) | Keep the [hand](#read-a-sphere-position-from-opposite-split-actions). Their [growing three-space](../recurrences/steps.md#how-does-a-growing-plane-determine-its-faster-line) for the plastic eigenlabel has nonzero products but no nonzero rational vector. Nullity does not make an ideal. |
| Only the sensor vanishes | Kernel of a map, no square specified | The [common blind plane](../../proofs/frame/README.md#framenull--exact-split-signature-optional-real-chart) has **no** rational null line for its trace form. Over $\mathbb Q(\sqrt{69})$ it has two, exchanged by conjugation. |

**Which mark survives?** A [point lift](../../proofs/dial.md#dialchartg--a-calibrated-null-line-not-a-hidden-actuator) uses the pairing of two null vectors to read distance. A [lattice quotient](../ladder/lattice.md#add-a-hyperbolic-plane-then-choose-a-null-line) uses $w^\perp/\mathbb Zw$ for primitive null $w$: even in the same lattice it can give Leech or $E_8^3$. A [shared boundary](../ladder/null-handoff.md) still needs the right incoming line. A [contact](../ladder/lattice.md#can-all-the-mirrors-at-one-contact-balance) can stay fixed while the surroundings drift; a different [moving line](../ladder/lattice.md#when-do-two-ideal-tests-rule-out-a-return) can record every uncancelled inversion.

For the native rank-ten lap $C$, mark the old cusp $\delta$ as infinity and the expanding and contracting endpoints as $x_+,x_-$. With Salem stretch $\lambda$,
$$R(x)=\frac{\|x-x_+\|}{\|x-x_-\|},\qquad R(C^n[\delta])=\lambda^{-n}.$$
The ratio dates this orbit. It does not certify membership.

Status: proved for the marked lap; the replay checks the two chart poles, the distance ratios in both directions and a second rational ray at time zero.

```sh
cargo test --locked --offline --features experimental --example pump_entry old_cusp_dates
```

## [Distinguish a clock from a fit to one orbit](../representations.md#root-spaces-rotations-and-higher-products)

Use increasing products of up to three distinct ordinary imaginary basis actions $L_{e_i}$, orthonormal under $\operatorname{tr}(A^\mathsf T B)/8$. For grades $(q,w,B,H)$,
$$M=L_aL_b\ \text{for some }a,b\quad\Longleftrightarrow\quad
H=0,\qquad (e_0\wedge w+B)\wedge(e_0\wedge w+B)=0.$$
Pack $w$ along an extra axis $e_0$. Exactly two leading skew blocks tied at $s>0$ give a [sphere of best actions](#measure-the-same-sphere-with-two-different-products). The test [fails on a totally null split plane](../representations.md#can-a-limit-of-two-split-steps-require-more-than-two).

Even for a genuine pair, [one start](../representations.md#can-a-whole-orbit-hide-the-action) $x\ne0$ gives
$$M^n x=L_{d_x}^n x,\qquad d_x=(Mx)\bar x/|x|^2,\quad n\ge0.$$
The fits fill a four-sphere if $B\ne0$. One orbit can hide the second step.

Status: proved on ordinary octonions; replay checks [fits](../../../examples/pump_entry/octonion.rs) and [six ticks per start](../../../examples/pump_entry/octonion/probes.rs).

```sh
cargo test --locked --offline --release --features experimental --example pump_entry octonion::
```

## [Read a sphere position from opposite split actions](../recurrences/steps.md#when-do-opposite-actions-share-three-directions-instead-of-one)

For nonzero split-null $a,b$, use Euclidean lengths on the eight slots. The principal sines between $aO$ and $Ob$ are
$$0,\ t,\ t,\ 1,\qquad t=\|ab\|/(\|a\|\|b\|).$$
On the [Hermitian slice](../recurrences/steps.md#where-is-the-riemann-sphere-in-these-angles), $t$ is the normalized chordal distance from a probe's kernel to $[\alpha:\beta]$. For squared readings $D_0,D_1,D_i$ from $[1:0],[1:1],[1:i]$ and $S=|\alpha|^2+|\beta|^2$,
$$|\beta|^2/S=D_0,\qquad \bar\alpha\beta/S=(1/2-D_1)+i(1/2-D_i).$$
This identifies a line, not [its phase](#recover-the-phase-a-sphere-reading-forgets). Compare [seven reset volumes](../recurrences/steps.md#can-seven-volume-readings-recover-the-marked-plane).

Status: proved for opposite null planes; [three probes](../../../examples/atlas/null_planes.rs) check the slice inverse and a phase tie.

```sh
cargo test --locked --offline --release --features experimental --example atlas sphere_distances
```

## [Measure the same sphere with two different products](../../atlas/frame.md#frameturn--two-sided-numbers-and-half-turns)

For nonzero $k,w\in\mathbb C^2$ write $D_x=x^*x$, $P_x=xx^*/D_x$. With a unitary choice of coordinates on the [ordinary two-step fit](../representations.md#root-spaces-rotations-and-higher-products) and the [split Hermitian slice](../recurrences/steps.md#where-is-the-riemann-sphere-in-these-angles),
$$\frac{\|M_k-M_w\|_{\rm tr}^2}{2s^2}
=1-\operatorname{tr}(P_kP_w)=\frac{\|P_k-P_w\|_F^2}{2}
=\frac{\|a(k)b(w)\|^2}{\|a(k)\|^2\|b(w)\|^2}.$$
Exactly two leading blocks tie at $s>0$. Winners keep the scalar and $s\,x\wedge Jx/D_x$, $Jx=ix$, under $\|M\|_{\rm tr}^2=\operatorname{tr}(M^\mathsf T M)/8$. Normalized overlap is $|k^*w|^2/(D_kD_w)$. Both Zorn labels are null; $a(k)$ acts by $D_k(I-P_k)$. Euclidean slot lengths give the same squared chordal distance, not the same multiplication.

For $k=(1,1)$ and $w=(1,1+i)$ the result is $1/6$. Clear denominators:
$$\|a(k)b(w)\|^2=D_k\big(D_kD_w-\langle k\wedge Jk,w\wedge Jw\rangle\big).$$
Set each first real coordinate to one. Degrees $(4,2)$ require five nodes per free $k$ coordinate and three per free $w$ coordinate. Homogeneity and continuity cover the rest.

Status: proved for all nonzero pairs; exact interpolation checks the metric, not the two classifications.

```sh
cargo run --locked --offline --release --features experimental --example atlas -- FRAME.TURN
```

## [Recover the phase a sphere reading forgets](../recurrences/steps.md#which-angles-recover-the-hidden-phase)

On the [split four-space](../recurrences/steps.md#where-is-the-riemann-sphere-in-these-angles), the sphere point $n$ of $(\alpha,\beta)\ne0$ forgets a circle of possible right planes. Three more mixed principal sines measure a tangent:
$$r=(2t_j^2-1)_{j=1}^3=\frac{\Re(\alpha^2-\beta^2,\ i(\alpha^2+\beta^2),\ -2\alpha\beta)}{|\alpha|^2+|\beta|^2},\qquad n\cdot r=0.$$
Given $n$, solve for the component with largest $|n_j|$. Two chosen angles recover the label up to real scale; two preset angles cannot always do so.

Status: proved off zero; replay checks the tangent quadratics on axes and pair sums.

```sh
cargo test --locked --offline --release --features experimental --example atlas sphere_phase
```

## [Read the open tree from a stationary area](../recurrences/steps.md#can-two-turning-triples-give-a-stationary-area)

Apply $T(a,b,c)=(b,c,a+b)$ to both triples $u,v$, holding $t$ fixed. On nonzero $(t,u,v)$ the only nonzero readings constant along an orbit are $Q_\pm$:

$$Q=\frac{2u\times v}{t^2+|u|^2+|v|^2},\qquad Q_\pm=\pm\frac{\sqrt{3\rho^2-4}}{\rho^4}(1,\rho^2,\rho).$$

Divide the last two entries by their sum. Either sign gives the [two- and three-tick return shares](../ladder/star.md#what-happens-if-one-arm-never-sends-the-tip-back) $(\rho^{-2},\rho^{-3})$.

For a unit stationary pair the three $u_j^2+v_j^2$ are $(q,p^2,pq)$ with $(p,q)$ the return shares. Doubling suffices for algebraic integer coordinates along the orbit from $u+iv=(\beta^3,\beta^4,\beta^5)$, $\beta$ a nonreal plastic root. Each pair needs an even integer multiplier across consecutive normalized ticks.

Status: proved; replay checks both signs and two starts with identical lengths and initial reading but different next readings.

```sh
cargo test --locked --offline --features experimental --example atlas plastic_planes
```

## [Multiply the moving frame as split octonions](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes)

For $x=(a,u,f,b)$ and $y=(c,v,g,d)$,

$$xy=\bigl(ac+u\cdot g,\;av+du-f\times g,\;cf+bg+u\times v,\;bd+f\cdot v\bigr),\qquad N(a,u,f,b)=ab-f\cdot u,\qquad N(xy)=N(x)N(y).$$

$$A(a,u,f,b)=(a,Tu,T^{-\mathsf T}f,b),\ \det T=1:\qquad A(xy)=A(x)A(y).$$

The even grades are the scalar, the faces $e_0\wedge V$, their complements and the four-volume. Plastic and padded golden are paired automorphisms.

- **Who acts.** The derivations form a fourteen-dimensional space. Paired steps fix $E=(1,0,0,0)$, and every automorphism fixing $E$ is paired. Plastic has the real eigenvalue $\rho>1$, so it keeps no definite octonion product.
- **How many answers fix an action.** A paired step needs two crossed null probes. A general real automorphism needs three, since some derivation kills any two probes, even chosen adaptively. Over the integers two can suffice: $U(e_1)-V(e_1)$ and $U(e_2)-kV(e_2)$ for any $k\ge2$.
- **What three columns read.** For fixed $T\in\mathrm{SL}_3(\mathbb R)$ put $S=T^{-\mathsf T}$, $f=Ts\times T^2s$, $d=s\cdot f$. The two bracketings place the [signed volume](../recurrences/rulers.md#the-hankel-volume) on opposite diagonals: $(U(s)U(Ts))U(T^2s)=dF$ and $U(s)(U(Ts)U(T^2s))=dE$. The face alone gives $\det[f,Sf,S^2f]=d^2$ and $f\times Sf=dT^2s$, hence $s$ up to sign **if $d\ne0$**. At $T=I$ every face vanishes.

This is **not** the geometric product. The even Clifford algebra is associative, while here $(U(e_1)U(e_2))V(e_2)=U(e_1)$ and $U(e_1)(U(e_2)V(e_2))=U(e_1)E=0$. A paired step is the outermorphism of $\operatorname{diag}(1,T)$ on these grades. It preserves oriented volume but preserves all Euclidean lengths only for orthogonal $T$.

Status: proved in general; the replay checks products, paired clocks, integer probe pairs at $k=1,\ldots,6$ and [cell gains](#predict-a-split-cells-volume-without-identifying-the-plane) through switches and resets.

```sh
cargo run --locked --offline --release --features experimental --example atlas -- FRAME.EXT
```

## [Predict a split cell's volume without identifying the plane](../sensing.md#can-twelve-volumes-predict-a-switch)

Let $J_A$ be the Euclidean four-volume gain on $zO$ or $Oz$ in the [split algebra](#multiply-the-moving-frame-as-split-octonions), $z=(a,u,f,b)\ne0$, $ab=u\cdot f$. For a paired word $A$ with primal matrix $W$ and $G=W^\mathsf TW$,
$$
J_A=\frac{\|Az\|^2}{\|z\|^2}=1+\frac{u^\mathsf T(G-I)u+f^\mathsf T(G^{-1}-I)f}{\|z\|^2}.
$$
Gains telescope. For $z=(0,e_2,0,0)$ plastic doubles the volume; restoring it by scaling all four edges equally costs $2^{-1/4}$, of degree four.

**Forecast every paired continuation.** With fixed readings the [exact minima](../sensing.md#how-many-fixed-gains-suffice) are twelve for linear decoding of $J_A-1$ and ten for nonlinear decoding. Read cumulative gains at the first twelve or ten plastic ticks. Neither the hand nor $[z]$ is determined in general.

**Identify the plane and its hand.** For $C_p(x)=(px)p$, $N(p)\ne0$,
$$
\frac{J_{C_p}}{|N(p)|^3}=\begin{cases}
\|pz\|^2/\|z\|^2=\operatorname{dist}(p,O\bar z)^2 & (zO),\\
\|zp\|^2/\|z\|^2=\operatorname{dist}(p,\bar z O)^2 & (Oz).
\end{cases}
$$
For $p=(1,e_1,0,-2)$ and $z=(1,0,0,0)$ the gains are $8$ and $16$, respectively. [With resets](../recurrences/steps.md#can-seven-volume-readings-recover-the-marked-plane), seven adaptive gains suffice and six cannot. [Without resets](../sensing.md#can-seven-gains-identify-a-moving-plane), six plastic gains and one sandwich chosen for the surviving moved planes suffice.

Status: proved for exact gains. The tests check the ten- and six-row rank certificates and separation of the last signed candidates. The [frame replay](#multiply-the-moving-frame-as-split-octonions) checks the forecasts against moved edges.

```sh
cargo test --locked --offline --features experimental --example atlas volume_tape::
cargo test --locked --offline --features experimental --example atlas seven_volumes
```

## [Recover a split state during a closed scan](../representations.md#can-one-scalar-read-the-whole-split-state-without-a-reset)

For $X=(a,u,f,b)$ and lower axis $V_i$, the controlled right step is
$$X(1+V_i)=(a+u_i,\ u-f\times e_i,\ f+b e_i,\ b).$$
Read $a$ initially and after each letter of `1213121`. The eight readings recover all eight coordinates without division. Compress the seven steps into one and only $a$ and $a+4u_1+2u_2+u_3$ remain. The bottom unit and zero agree at both ends: only tick 5 distinguishes them ($-1$ versus $0$). An eighth right step by $1-4V_1-2V_2-V_3$ restores $X$ and repeats $a$. Seven readings fail even adaptively by the kernel argument. This is controlled, not passive sampling.

Status: proved for integer starts; [SENSE.ALIAS](../../atlas/sense.md#sensealias--what-sampling-cannot-see) checks the linear inverse on a basis and a held-out read.

```sh
cargo run --locked --offline --release --features experimental --example atlas -- --card SENSE.ALIAS
```

## [Read ordinary octonions in Gray order](../representations.md#what-does-the-same-word-read-on-ordinary-octonions)

In the doubling basis $(1,a,b,ab,c,ac,bc,(ab)c)$, read the real part before and after each right step of `1213121` with letters $a,b,c$:
$$ (s_0,\ldots,s_7)=(x_0,-x_1,-x_3,-x_2,-x_6,x_7,-x_5,-x_4). $$
The seven steps act as $x\mapsto xc$. Appending $c$ gives $-x$; repeat the cycle or use $-c$ instead to close. For any imaginary units $a,b,c$, with $t=\langle a,b\rangle$ and $c^\perp$ the part of $c$ outside $H=\langle1,a,b,ab\rangle$, the eight reads have
$$ \lvert\det\rvert=(1-t^2)^2\lVert c^\perp\rVert^4=\tfrac1{16}\lVert(ab)c-a(bc)\rVert^4, $$
which is one exactly for a Gray frame and zero exactly when $b=\pm a$ or $c\in H$. Full rank does not imply the eighth-step sign, nor the converse.

For any unit probe $m$, let $T$ read against $m$ at the same instants. Set $h=\langle aba,c\rangle$, $g=\sqrt{|\det T|}$. For $g>0$, [the spectrum](../representations.md#how-much-noise-does-the-volume-predict) gives
$$ \|T^{-1}\|_F^2=8/g,\qquad 0\le |th|\le1-\sqrt g. $$
The first is expected total squared error for zero-mean noise of identity covariance. At $g=256/625$ it stays $625/32$ while the condition number ranges from $(25+\sqrt{369})/16$ to $4$. Conversely, fix Wilson's letters $e_1,e_2,e_4=e_1e_2$: changing just the probe from $1$ to $(2+e_3)/\sqrt5$ to $(1+e_3)/\sqrt2$ takes $g$ from $0$ through $16/25$ to $1$.

Status: proved for every imaginary unit triple and unit probe; replay checks the signed basis and mixed tape, the real-probe determinant on the [stated letters](../representations.md#what-does-the-same-word-read-on-ordinary-octonions), and the spectrum on 35 coordinate triples, dependent and tilted letters, both bounds and a balanced probe.

```sh
cargo test --locked --offline --release --features experimental --example pump_entry ordinary_gray_scan -- --nocapture
```

## [Recover a Wilson state from a closed walk](../leech/shell.md#can-a-closed-walk-reveal-the-entire-starting-state)

On Wilson's unimodular Leech lattice $\Lambda$, put $s=(-1+\sum_{i=1}^7 e_i)/2$, $w=e_1+e_4+e_6+e_7$. Take [swapped left turns](../leech/shell.md#when-can-a-leech-product-be-halved) $(X,Y,J)=(T_{e_2},T_{e_3},T_{e_7})$ blockwise. Pair by half the slot dot product (one eighth on doubled slots). In a lattice basis:

$$\begin{aligned}
(p_1,p_2,p_3)&=((s^2,s,s),(w,-w,0),(0,w,-w)),\\
(g_1,\ldots,g_8)&=(X,Y,X,J,X,Y,X,-J),\quad P_0=I,\quad P_t=g_tP_{t-1},\\
(Av)_{t,i}&=\langle p_i,P_tv\rangle=\langle P_t^{-1}p_i,v\rangle,\qquad 0\le t<8,\quad 1\le i\le3,\\
P_7&=J,\quad P_8=I,\qquad |\det A|=3969,\qquad \operatorname{Smith}(A)=(\underbrace{1,\dots,1}_{20},3,3,21,21),\\
|\ker(A\bmod m)|&=\gcd(m,3)^2\gcd(m,21)^2\qquad(m\in\mathbb Z,\ m>1).
\end{aligned}$$

Each Smith entry $d$ gives $\gcd(d,m)$ choices per attainable list. The least multiplier taking all lists into the image is 21. [Binary reads](../../atlas/sense.md#sensefiber--is-the-reading-enough-to-decide) suffice despite repeated endpoints.

Errors are expected squared state errors in the Wilson norm under independent unit reading noise. An integer left inverse and the real least-squares decoder coincide only for a unimodular square map.

- **Original triple.** No integer inverse; the real inverse costs $704/21$. A repair needs four new rows, since $A$ has rank 20 modulo 3.
- **[Four changed or added readings](../leech/shell.md#can-a-closed-walk-reveal-the-entire-starting-state)** restore an integer inverse. Changing $p_2,p_3$ at instants 6 and 7 gives a unimodular square map costing $6128$, $7216$, $18540$ or $23256$. Reading one added shortest probe once in each mate pair $\{0,5\},\{1,4\},\{2,7\},\{3,6\}$ keeps the old rows: real least squares then costs at best $12848/885$ over repairing probes read at $0,1,2,3$, while every integer left inverse costs at least 96.
- **[Five ordered changes](../sensing.md#which-reading-replaces-one-that-loses-integer-information).** Dividing out each defect as it is read changes rows 19–23, after $p_1$ at instant 6, with divisors $3,3,7,3,21$.
- **[Modified triple](../leech/shell.md#which-readings-can-a-replacement-probe-repair)** $(p_1,p_2,u)$, $u=(ls,l,l)$, $l=e_1-e_0$: $|\det|=9$, Smith factors $(1^{22},3,3)$. The eight $p_2$ readings have index 9 in their $\sqrt2E_8$ saturation. Their two ternary relations form the tetracode, with mates sharing a column up to sign, so only $p_2$ readings at two non-mate instants can be repaired. The probe $z=(0,0,2(e_0+e_1))$ works at 8 of those 24 pairs and ternary reduction at all 24. The ordered rule replaces the $p_2$ readings at instants 6 and 7, each with divisor 3.

Status: proved for this walk and each probe set named, all $m>1$; replays check the Gram determinant, both signed sections and each stated index, divisor and error except the bound 96.

```sh
cargo test --locked --offline --release --features experimental --example pump_entry three_shortest_probes -- --nocapture
```

## [Move a Riemann sphere by split left steps](../recurrences/steps.md#how-many-left-steps-move-the-riemann-sphere)

For $M\in\mathrm{GL}_2(\mathbb C)$ on the [marked null four-space](../recurrences/steps.md#where-is-the-riemann-sphere-in-these-angles), let $t$ be normalized chordal distance and $l$ the fewest left steps realizing $[w]\mapsto[Mw]$.
$$
\frac{t(Mv,Mw)}{t(v,w)}=\frac{|\det M|\,\|v\|\|w\|}{\|Mv\|\|Mw\|}\quad([v]\ne[w]),\qquad
l\le 3,\qquad l\le 2\iff \frac{(\operatorname{tr}M)^2}{\det M}\in\mathbb R.
$$
Hermitian factors over $K(i)$ need exactly $|\det M|$ adjoined to the real field $K$ if absent.

Status: proved for every invertible complex $M$; [FRAME.EXT](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) checks the sharp three-step example $z\mapsto2iz$ on a real basis.

```sh
cargo run --locked --offline --features experimental --example atlas -- FRAME.EXT
```

[All mathematical identities](README.md)
