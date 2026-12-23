# What a read measures

An operator needs a domain, a unit and an observable. A disk fraction is not a volume, an endpoint is not a path, and taking a power of a reading does not acquire a new sample.

## Does the outcome tell what the measurement did?

Not by itself. A [quantum instrument](https://doi.org/10.1007/BF01647093) gives, for each outcome \(b\), a positive unnormalized post-measurement state \(\mathcal I_b(\rho)\). Its trace is the outcome probability; division by that trace gives the conditional state when the probability is nonzero. Effects determine first-outcome probabilities, not the instrument that produces them.

**Same first effects, different joint records.** On one qubit, let \(P_b=|b\rangle\langle b|\) in the computational basis. Compare the repeatable instrument \(P_b\rho P_b\) with \(XP_b\rho P_bX\), implemented by the same basis measurement followed by a calibrated bit flip. Both have effects \(P_b\) for every input, by invariance of trace under \(X\). If the second read is the same basis measurement with no added gate, write \(p_0,p_1\) for the first probabilities. Rows give the first bit, columns the second:

| Operation before the second read | Joint record in row order \((00,01,10,11)\) |
|---|---|
| Basis measurement, then no gate | \((p_0,0,0,p_1)\) |
| Basis measurement, then \(X\) on every shot | \((0,p_0,p_1,0)\) |
| Basis measurement, then \(X\) only if the first bit is 1 | \((p_0,0,p_1,0)\) |

Only the last row uses feedback: a retained mid-circuit outcome controls a physical gate. Neither relabeling the bit nor updating an estimate applies that gate. The unconditional flip needs no outcome.

**What stays hidden?** Measure only the first qubit of \(|\psi\rangle|h\rangle\) for fixed \(|\psi\rangle\) and \(h=0\) or \(1\). Both inputs give the same first probabilities, yet a tap on the second qubit returns \(h\) after any of the three operations. Ignoring a measurement is different from skipping it: on \(|+\rangle\), an \(X\)-basis read is positive with certainty if the first \(Z\) measurement is skipped, but balanced if performed and ignored.

Run `cargo test --locked --offline --features experimental --example control_cases instruments` for all three exact normalized tables on signed amplitude fixtures, the unread-qubit control and the skip-versus-ignore control. This is a gate-model replay, not a hardware result or a requirement that every measurement reset the state.

## Shell, projected disk, skin and bulk

A similar body in dimension $d$ scaled from radius $R$ to $rR$ changes measure from $cR^d$ to $cr^dR^d$. Its shell/core ratio is $r^d-1$: shape constants, including $\pi$, cancel. **Special identity:** requiring this ratio to equal the *radius* ratio gives $r^d=r+1$, selecting golden in dimension two and plastic in dimension three. The inner fraction is $r^{-d}$, the shell fraction $1-r^{-d}$; successive inward shells sum to one by the geometric series. This measures a region, not its contents or a sensor response.

A different cut: pass a cylinder of radius $R\sqrt t$ through the centre
of a ball of radius $R$. Here $t$ is the **squared relative radius**.
At $t=3/4$, the cut keeps **3/4 of the projected disk area**, **1/2 of the
sphere's surface area** (two caps), and **7/8 of the ball's volume**.
Use the total for the measure you read:

$$D=t,\qquad S=1-\sqrt{1-t},\qquad V=1-(1-t)^{3/2}.$$

Area inside the disk scales as radius squared. The two spherical caps have height $R(1-\sqrt{1-t})$ each and zone area proportional to height. At squared relative radius $s$, a disk ring of area $\pi R^2\,ds$ has chord length $2R\sqrt{1-s}$: integrate from 0 to $t$ and normalize by $4\pi R^3/3$. An exact pair $(S,V)$ is compatible iff both are fractions and $V=1-(1-S)^3$; then $t=S(2-S)$. Changing the marked axis can preserve these fractions but change which sites are inside. [Ball and cut](../proofs/frame/README.md#frameball--three-normalized-measures-one-cut).

### One pure reader or a fixed mixture?

For the reader comparison use $a=\sqrt{1-t}$ instead. The cut above has
$a=1/2$, not $3/4$. Here $a=0$ gives the full disk and $a=1$ the empty cut:
$D=1-a^2$, $S=1-a$, $V=1-a^3$. A disk reader and a mixed reader can both
report $3/4$ there. Can another cut distinguish them? Suppose the instrument
uses fixed nonnegative weights: $Y=(1-s-b)D+sS+bV$.

$$
Y(a)-t=s(S-D)+b(V-D)=a(1-a)(-s+ab).
$$

**One cut gives a line; two recover the weights.** For $0<a<1$ set $r(a)=(Y(a)-t)/[a(1-a)]$. One reading restricts $(s,b)$ to the line $-s+ab=r(a)$ inside the weight triangle, not in general to a point. For two distinct interior apertures, writing $r_i=r(a_i)$, recover

$$
b=\frac{r_2-r_1}{a_2-a_1},\qquad s=a_1b-r_1,\qquad w_{\rm disk}=1-s-b.
$$

Negative weights contradict a convex mixture. Endpoints ($Y(0)=1$, $Y(1)=0$) and repeated apertures give no second equation; inconsistent values there reject the model. A third distinct interior cut must lie on the fitted line in $(a,r)$. It can refute fixed weights, not prove them or add a coefficient.

**Exact example.** At $a_1=1/2$, both the pure disk $(1,0,0)$ and the mixture $(1/4,1/4,1/2)$, in disk–skin–bulk order, report $Y_1=3/4$. At $a_2=1/4$ the mixture reports $Y_2=117/128$ instead of the disk's $15/16$. These give $r_1=0$, $r_2=-1/8$ and hence $b=1/2$, $s=1/4$, disk weight $1/4$. At $a_3=3/4$ the line requires $r_3=1/8$, or $Y_3=59/128$; an exact report of $7/16$ gives $r_3=0$ and rejects that fixed-mixture model.

**Where to put two cuts.** If errors are in equal additive units on raw $Y$, and the criterion is resolution in $(s,b)$ area, maximize the absolute determinant of the two rows $a_i(1-a_i)(-1,a_i)$. A fixed-area error region in raw readings maps back to an area divided by this determinant, before clipping to feasible weights. For $0<a_1<a_2<1$ it is

$$D_{\rm pair}=a_1(1-a_1)a_2(1-a_2)(a_2-a_1).$$

At fixed gap $d=a_2-a_1>0$, the log of the product of the four aperture factors is strictly concave in $a_1$: $\log a+\log(1-a)$ has strictly negative second derivative. This log product is symmetric under $(a_1,a_2)\mapsto(1-a_2,1-a_1)$, so its unique maximum has $a_1+a_2=1$. There $D_{\rm pair}=d(1-d^2)^2/16$, with derivative $(1-d^2)(1-5d^2)/16$. Thus the unique ordered optimum is

$$
d=1/\sqrt5,\qquad (a_1,a_2)=\left(\frac{1-1/\sqrt5}{2},\frac{1+1/\sqrt5}{2}\right),
\qquad D_{\rm pair}=\frac1{25\sqrt5}.
$$

For comparison $(1/4,3/4)$ gives $9/512$, strictly smaller. This is a raw-output area criterion for the calibrated, fixed mixture, not a claim about a noise distribution, other resolution criteria, or an arbitrary sensor.

**If the reader is known pure, buy one different cut.** In the interior the responses are ordered $S<D<V$. The adjacent gaps are $a(1-a)$ and $a^2(1-a)$, so the smaller one is also the smallest of all three pairwise gaps. Its derivative $a(2-3a)$ gives a unique maximum at $a=2/3$, or $t=5/9$. The skin, disk and bulk responses are $1/3,5/9,19/27$. With additive errors of magnitude at most $e$, guaranteed separation requires $e<2/27$: at equality the disk and bulk can both report $17/27$.

`cargo test --locked --features experimental --example atlas frame::ball_reader` checks the separated shares and optimal mixture determinant to absolute error at most $10^{-14}$; it checks the dyadic mixture readings exactly.

## Half-turns: dense on which set?

Keep two axes fixed in one laboratory meridian. For odds $m>0$, tilt the axis by $\beta_m=\arctan(1/\sqrt m)$ from north. A half-turn about it sends a meridian angle $x$ to $2\beta_m-x$. First golden, then plastic, adds $2(\beta_\rho-\beta_\phi)$ each pair. This is about $5.6252^\circ$, not exactly $360^\circ/64$. Why no exact wrap? Write $z_m=(\sqrt m+i)/(\sqrt m-i)=e^{2i\beta_m}$. Conjugation fixing $\rho$ and sending $\phi$ to $-1/\phi$ preserves $|z_\rho|$ but sends $z_\phi$ off the unit circle. Hence $z_\rho/z_\phi$ cannot be a root of unity. Its powers are dense on the **meridian circle**. This proof uses a conjugate of the rotation multiplier, not a claim about $\log\phi/\log\rho$.

Observe the north arrow *during* the turns and its path is dense on the **sphere**. Let $b$ be the meridian normal, $C=b^\perp\cap S^2$ and $R(\theta)$ a rotation through part of a golden turn. At phase $\theta$ the closure contains $R(\theta)C$. For any proposed direction $w$, the quantity $w\cdot R(\theta)b$ changes from $w\cdot b$ to $-w\cdot b$; it is zero somewhere. That rotated meridian therefore contains $w$. The path is still a countable union of arcs of zero area. A probe pointing along $b$ instead returns exactly after each pair: it misses twist about itself. [Camera derivation and near-resonant control](../research/cameras/paired-turns.md).

## Oriented harmonic versus summed moments

For a held plastic step write $V(t)=a+bt+ct^2$, and let $\beta$ be the upper complex conjugate of $\rho$. One update multiplies $V(t)$ by $t$ at each root. The complex read $V(\rho)V(\beta)^2$ therefore rotates by $\mu=\rho\beta^2=\beta/\bar\beta$, since $\rho\beta\bar\beta=1$. The magnitude stays fixed; zero has no phase. Multiplying a phasor by $e^{i\theta}$ adds its phase. To rotate a **spatial vector** in the oriented plane, use the half-angle rotor sandwich $v\mapsto Rv\widetilde R$, $R=\exp(-I\theta/2)$, $I^2=-1$.

For any held unit gain $z$ and nonzero calibrated two-channel start $A$, the quotient of endpoint samples is $g_n=B/A=z^n$. From one $n$-tick interval there are $n$ phase branches. With independent compatible oriented receipts, $g_5^3/g_7^2=z$ because $15-14=1$. Different epochs or unknown orientation invalidate that inverse. A real read $D_n=z^n+z^{-n}$ obeys $D_{n+1}=D_1D_n-D_{n-1}$ and is identical for $z$ and $z^{-1}$ at **every** order. A reversed orientation cannot be recovered by computing additional real powers.

More generally take two commuting summands and $H_n=u^n+v^n$. Put $s=u^3+v^3$, $p=(uv)^3$. Then $H_6=s^2-2p$, $H_9=s^3-3ps$, so $2H_9=3H_3H_6-H_3^3$. At $H_3=1,H_6=-1$ this predicts $H_9=-2$. Two moments recover the unordered cubes via $Y^2-sY+p$, not their labels or cube roots. A separately acquired ninth moment can falsify the prediction; evaluating that formula cannot. [Harmonic acquisition, aliases and calibration](../proofs/harmonics.md).

### Can three live routes sound exactly like a cut wire?

Give each of three paths between two centers the [three-beat packet](ladder/star.md#which-higher-rank-can-carry-the-rank-eight-clock-unchanged), with $P(a,b)=(-b,a-b)$. Ordinary edges copy the pair. At the receiver end the three edges apply $I,P,P^2$ on the way in and their inverses on the way out. For this experiment each site adds its neighbors' **previous** signed contributions every tick; this is a chosen transport rule, not the Coxeter clock. Launch $v\ne0$ at the left with all other sites quiet.

For equal path lengths the right stays silent **forever**. As long as the right is zero its feedback into all arms is zero; corresponding interiors stay identical and see the same left input. The next right read is therefore $(I+P+P^2)w=0$, closing the induction. All three first interiors nevertheless read $v$ on hop one. A common twist offset preserves cancellation. Adding intensities instead of signed pairs would miss it.

With three edges per path, change only the last twist from $P^2$ to $I$. The first right read is on hop three: $(x,y)=(2I+P)v=(2a-b,a+b)$. This map has determinant three. A reachable output recovers $a=(x+y)/3,\ b=y-a$; $(1,0)$ is not reachable. Alternatively keep the twists but shorten just the third path to two edges: now its $P^2v$ arrives alone on hop two. This illustrates **tropical** timing: add delays along a path and take the minimum over paths. That minimum bounds the first possible arrival; it need not date the first *nonzero* read. Tied leading coefficients can cancel, here even giving an infinite wait. No extra space or instantaneous transfer is involved.

**A stationary read is a different experiment.** Pin the left at $v$ and the right at zero. Read the sum *entering* the right, not the pinned value. Each scalar interior solves $\mu u_j=u_{j-1}+u_{j+1}$. Starting at the zero right endpoint with last interior $w$ and eliminating backward gives $u_0=D_{L-1}w$ on a path of $L$ edges, where $D_0=1,D_1=\mu,D_j=\mu D_{j-1}-D_{j-2}$. This is the continuant recursion for [one path between two centers](../research/phase/salem/ladders.md#can-two-centers-communicate-at-the-plastic-limit): successive nonzero denominator ratios obey $r\mapsto\mu-1/r$. The through-gain is $1/D_{L-1}$ only for nonsingular interiors. At $\mu=3$, lengths three and two give $1/8$ and $1/3$. Equal arms cancel again; slipping one twist gives $(2I+P)v/8$; shortening the third instead gives $(1/3-1/8)P^2v=5P^2v/24$. The direct interior solutions with endpoints $(24,0)$ are $(9,3)$ and $(8)$, respectively. Replay both experiments with `cargo test --features experimental --example pump_entry three_paths_can_cancel`.

### Can the hubs rule out hidden motion?

On the [joined spring tree](../research/phase/salem/ladders.md#what-do-two-twisted-clocks-conserve) with twelve bridge edges, even perfect records at **both** hubs miss three independent oscillations. With thirteen, **one** hub determines every displacement and velocity. This tests an unknown launch, not the prepared beat: the missing modes lie inside the band.

Join two hubs by $L$ edges. Attach arms of lengths $1,p-1$ to each hub for odd $p\ge3$ ($p=3$ in the beat experiment). Use known grounded springs $m\ddot x=-(k_0I-\kappa A)x$ with unit adjacency $A$, $k_0>3\kappa>0$. One signed hub trace misses exactly

$$d=\mathbf1_{2\mid L}+\gcd(p,L)-1$$

complex amplitudes, one cosine and sine coefficient apiece. At $2p\mid L$ this gives $p$ hidden oscillations, whether $p$ is three, five, seven or nine. The lengths choose the count.

To see why, set the left hub to zero in an adjacency eigenvector. Unless an arm resonates, both arms vanish, then hub balance kills the first bridge value and the recurrence kills the rest. At resonance the matching arm at **each** end forces its hub to zero: project the driven arm equation onto its zero-boundary eigenvector, nonzero at the attachment site. Thus the second hub adds nothing.

The [path sines](../research/phase/dark-junction.md#operators-and-ideal-controls) on the bridge interior have angles $k\pi/L$, $0<k<L$. A hidden mode requires the same angle on an arm. The one-site arm matches at $\pi/2$ for even $L$. The other matches when $k/L=j/p$ for $0<j<p$, giving $\gcd(p,L)-1$ fractions. Odd $p$ keeps these cases disjoint. Each match gives one mode: scale the matching arms to cancel the bridge neighbor at each hub. Without the bridge, neither arm can cancel the other.

**Leave the bridge covered.** Measure the signed sum of the two arm neighbors at the left hub. On every hidden mode this is minus the first bridge value, never zero. At $L=12,p=3$ neither arm by itself suffices. The sum is one calibrated channel combining two sites, not another clock.

For $N$ masses, take $2(N-d)$ consecutive hub samples and $2d$ consecutive samples of the sum on the same grid, with $0<\omega\Delta t<\pi$ for every frequency. The visible modes have distinct frequencies: a repeated eigenspace would allow a hub zero, and at any such resonance **all** vectors vanish at the hub. The factors $e^{\pm i\omega\Delta t}$ are distinct, so the hub's Vandermonde system fixes the visible motion. Subtract it from the sum; the same argument resolves the rest. Fewer than $2d$ extra real linear readings leave a kernel even given the entire hub trace. This is exact identifiability, not noise tolerance: close frequencies can be hard to separate. Check the spatial ranks with `cargo test --locked --offline --features experimental --example pump_entry joined_spring_hidden`.

#### Read the dark motion at one epoch

**The same $2d$ readings suffice without waiting for a time series** if the
host can access bridge sites and measure signed displacement and velocity
independently at one epoch. Restrict the input to dark motion or subtract the
known visible displacement **and** velocity at that epoch first.

Let $g=\gcd(p,L)$. Read the sites $j=1,\ldots,g-1$ measured from the left
hub. Normalize each resonant mode on the bridge to $\sin(\pi jk/g)$ for
$1\le k<g$. If $L$ is even, also read site $g$: the resonant sines vanish
there, while the one-site arm mode is $\sin(\pi g/2)=\pm1$ since $g$ is
odd. Read its coefficient and subtract that mode from the earlier sites.
For either corrected coordinate array $r_j$, the corresponding coefficients
are $(2/g)\sum_{j=1}^{g-1} r_j\sin(\pi jk/g)$ by discrete sine orthogonality.
If $g=1$ only the extra read can remain; with no dark motion neither read
is needed.

Opposite initial velocities of one hidden mode give the same complete
displacement snapshot and both hubs stay dark for all time. Measuring
velocity is not a second calculation on the displacement. The comparator
uses the calibrated arm-neighbor sum instead, with $2d$ real samples
spanning $(2d-1)\Delta t$ when $d>0$. Neither plan uses fewer readings;
one needs spatial and velocity access, the other needs time and access
to the arm sum. Neither result guarantees recovery at finite resolution.

The [replay](../../examples/pump_entry/springs_snapshot.rs) checks each
dark position/velocity basis start against the joined adjacency equations
and decodes the sequential port by canceling the other frequencies.
Run `cargo test --locked --offline --features experimental --example pump_entry joined_spring`.

### Can two forward turns make a hub turn backward?

Yes, and the two hubs take turns. Give each mass **two** independent coordinates obeying the same [joined spring equations](../research/phase/salem/ladders.md#what-do-two-twisted-clocks-conserve). A scalar displacement alone has no handedness. Use $p=3,L>12$ and excite the two below-band modes in forward circles. With even and odd frequencies $\omega<\nu$, positive hub amplitudes $a,b$ and $\Delta=\nu-\omega$, the hub displacements in a fixed oriented plane are

$$z_\pm=x_\pm+i y_\pm=a e^{i\omega t}\pm b e^{i\nu t}.$$

Read angular momentum per unit mass about each equilibrium, not the chord between samples:

$$J_\pm=x_\pm\dot y_\pm-y_\pm\dot x_\pm
=\omega a^2+\nu b^2\pm(\omega+\nu)ab\cos(\Delta t).$$

The minimum $(a-b)(\omega a-\nu b)$ is negative exactly for $1<a/b<\nu/\omega$. At the two boundaries the displacement or the velocity vanishes instead. The readings swap after $\pi/\Delta$ and their sum stays positive and constant. Over the **whole** tree the interference terms also cancel, by orthogonality of the two mode shapes. Neither mode reverses.

The strongest reversal relative to the forward peak occurs at $a/b=\sqrt{\nu/\omega}$: this minimizes $\omega a/b+\nu b/a$. There

$$\frac{-J_{\min}}{J_{\max}}=
\left(\frac{\Delta}{(\sqrt\nu+\sqrt\omega)^2}\right)^2,
\qquad
\text{time backward per beat}=\frac{2}{\Delta}\arcsin\frac{\Delta}{\omega+\nu}.$$

The duration follows by solving $J_-<0$ around zero. As the frequencies converge to $\omega_*$, it tends to $1/\omega_*$ even as the wait diverges. Adding two bridge edges asymptotically multiplies the wait by $\rho$ but the best contrast by $\rho^{-2}$. If the signed reading plus its absolute error bound reaches zero, it cannot certify a backward turn. Replay positions and velocities with `cargo test --locked --offline --features experimental --example pump_entry joined_spring_beat`.

### Can one center detect frustration around a loop?

Close three sites into a triangle. Forward edges multiply the same packet $a+b\omega$ by $\omega^{h_i}$, reverse edges by $\omega^{-h_i}$. Rephase the sites and the individual exponents change, but their sum $H=\sum_i h_i\bmod 3$ does not. All three edges can simultaneously agree on a nonzero packet exactly when $H=0$: following the edge preferences around the loop requires $v=\omega^H v$. Three identical $+1$ twists are therefore **not** frustrated; one $+1$ twist and two identities are.

This obstruction has a size. Write $w$ for the three site values and $U$ for the forward shift including the twists. The normalized squared mismatch is $\|w-Uw\|^2/\|w\|^2$ with $\|w\|^2=\sum_i|a_i+b_i\omega|^2$. The shift is unitary and satisfies $U^3=\omega^H I$; each cube root is an eigenvalue because an eigenvector can be propagated from any nonzero value at the marked site. Over real packet coordinates, the minimum mismatch is the squared distance from $1$ to the nearest of these roots: zero for $H=0$, and $2-2\cos(2\pi/9)>0$ otherwise. The same bound holds for integer packets. The time evolution need not minimize it.

**The marked site learns the loop property on the first full return.** Advance by reciprocal neighbor sums $D=U+U^{-1}$. A launch $v\ne0$ at the marked site has local tape $v,0,2v$ before either whole-loop walk returns. On tick three it reads $(\omega^H+\omega^{-H})v$: $2v$ for $H=0$, $-v$ for either nonzero twist. In fact $D^3-3D=(\omega^H+\omega^{-H})I$, so the two opposite twists give the same marked tape forever. A calibrated extra twist and repeat distinguishes them. Cutting the edge opposite the marked site preserves its two-step returns but removes its three-step loop read. This is a global constraint sensed by local propagation, not a read before the returning signal. The [exact replay](../../examples/pump_entry/unity_lock.rs) checks all 27 edge markings, both basis launches and a signed launch: `cargo test --locked --offline --features experimental --example pump_entry a_three_edge_twist`.

**Stretch, turn and cut under the same clock.** More generally let each forward edge apply an invertible matrix and its reverse apply the inverse. Let $M$ be the ordered product once around the triangle, starting at the marked site. The backtracks still give $2v$ at tick two; the two winding paths give $(M+M^{-1})v$ at tick three. For $\det M=1$ in two dimensions, Cayley–Hamilton gives $M+M^{-1}=(\operatorname{tr}M)I$. In the same two-coordinate frame, compare $I$, the integral turn $P(a,b)=(-b,a-b)$, and the two-step Fibonacci stretch $M=\begin{pmatrix}2&1\\1&1\end{pmatrix}$. Their tick-three returns are $2v$, $-v$ and $3v$; cutting the edge opposite the marked site gives zero with the same tick-two return. These outputs distinguish the **declared** candidates, not arbitrary loops: an intact trace-zero loop also returns zero at tick three.

In an intact loop $D^3-3D=U^3+U^{-3}$ acts at the marked site as $M+M^{-1}$, giving the marked recurrence $r_{t+3}=3r_{t+1}+(M+M^{-1})r_t$. Replacing $M$ by $M^{-1}$ is passively invisible even beyond the first winding. Insert one known $P$ on a formerly straight edge, with $P^{-1}$ in reverse, and repeat from the same launch. The two candidate turn products become $P^2$ and $I$, with returns $-v$ and $2v$. This intervention distinguishes the two handedness labels, not the separate edge matrices: changing basis at unmeasured sites leaves the marked product intact, and changing the marked basis conjugates it. The witness `calibrated_loop_return_distinguishes_stretch_rotation_and_cut` in `pump_entry` uses exact integer packets and a stipulated neighbor-sum tick, not a physical transport speed.

### Can a linear tap read a three-operation effect?

Use column states, so the rightmost operation acts first. Set $[X,Y]=XYX^{-1}Y^{-1}$. If $A=I+aE_{12}$, $B=I+bE_{23}$, $C=I+cE_{34}$, then $[A,B]=I+abE_{13}$ and $[[A,B],C]=I+abcE_{14}$. Here $E_{ij}$ sends $e_j$ to $e_i$ and annihilates all other basis vectors. Launch $e_4$ and read the first coordinate once, after the complete word: the tap reports $abc$. Omitting any generator and its inverse gives the identity; doubling any generator replaces its coefficient by twice the value. Reversing the word and inverting its individual steps changes the sign. The multiplication is in the state transition, not in the tap.

For a native example, take the [rank-four ladder](ladder/star.md) path $0\!-\!1\!-\!2\!-\!3$ and its marked reflections $A=s_1$, $B=s_2$, $C=s_3$. In coefficient order $(h,u,v,w)=(x_2,x_1,x_0,x_3)$ the nontrivial coordinate updates are $u\leftarrow h+v-u$, $h\leftarrow u+w-h$, and $w\leftarrow h-w$, respectively. In this order the same word gives the full state
$$
[[A,B],C]\bigl(h,u,v,w\bigr)=(u+w-h,\ u,\ v,\ u-h).
$$
The same launch and tap read $+1$; the inverse word gives $-1$. Although $A$ and $C$ commute, $[A,B]$ does not commute with $C$. Each reflection squares to the identity, so in this native example doubling a generator **erases** the effect instead of scaling it. Neither tap identifies an arbitrary word, and neither result requires nonassociativity or quantum behavior.

Replay `cargo test --locked --offline --features experimental --example pump_entry nested_commutator` for both signs on all four basis launches and all 27 combinations of zero, one, or two copies at each slot of the word.

### What survives a reflectionless layer?

A zero echo at one frequency does not mean the layer is absent. Consider a plane sound wave normally incident on one homogeneous, lossless, nondispersive fluid layer. The two exterior half-spaces are identical; the receiver measures pressure at the far face, with no wave incident from that side. Write $z=Z_{\rm layer}/Z_{\rm exterior}>0$ for the impedance ratio, $T=L/c$ for the one-way transit time and $\delta=\omega T$. Two layers can have reciprocal $z$ at the same $T$: scaling density and bulk modulus by the same factor scales $Z=\sqrt{\rho K}$ without changing $c=\sqrt{K/\rho}$.

Use $e^{-i\omega t}$ and normalize particle velocity by multiplying it by the exterior impedance. With unit incident pressure, reflection $r$ and transmission $t$ are **complex amplitudes at the faces**. [Pressure and normal velocity are continuous](https://ocw.mit.edu/courses/6-013-electromagnetics-and-applications-spring-2009/MIT6_013S09_chap13.pdf#page=6) (Staelin, eqs. 13.2.1–2). Propagating the far-face pair $(t,t)$ back to the near face gives

$$
\binom{1+r}{1-r}=
\begin{pmatrix}\cos\delta&-iz\sin\delta\\-i\sin\delta/z&\cos\delta\end{pmatrix}
\binom{t}{t},\qquad
t=\frac{1}{\cos\delta-iA\sin\delta},\quad r=-iB\sin\delta\,t,
$$

where $A=(z+1/z)/2$ and $B=(z-1/z)/2$. Since $A^2-B^2=1$, the outgoing powers satisfy $|r|^2+|t|^2=1$. Swapping the impedances $z\leftrightarrow1/z$ keeps $A$ and reverses $B$. **Even the complete complex transmission spectrum and both power spectra cannot distinguish the pair.** A phase-referenced reflection away from a transmission resonance can:

| Reading | $z=2$ | $z=1/2$ | Matched $z=1$ |
|---|---|---|---|
| Quarter wave, $\delta=\pi/2$: $(r,t)$ | $(3/5,4i/5)$ | $(-3/5,4i/5)$ | $(0,i)$ |
| Half wave, $\delta=\pi$: $(r,t)$ | $(0,-1)$ | $(0,-1)$ | $(0,-1)$ |
| Transmission group delay at that half wave | $5T/4$ | $5T/4$ | $T$ |

The last row uses the slope of **unwrapped transmission phase**, $d\arg(t)/d\omega=AT/(\cos^2\delta+A^2\sin^2\delta)$. A narrow frequency sweep separates a contrasted layer from a matched path, but not the two reciprocal impedances. This is not signal-front speed. A tube experiment would need calibrated reference planes, a single propagating mode and coherent incident/reflected pressure separation; the [replay](../../examples/harmonic_read/layer.rs) tests the model, not a device: `cargo test --locked --offline --features experimental --example harmonic_read layer::`.

The layer replay compares the analytic readings to absolute error below $10^{-12}$ and the finite-difference group delay to within $10^{-8}$.

At normal incidence the same matrix propagates the tangential electric field and the exterior-impedance-scaled magnetic field through an [ideal homogeneous isotropic optical layer](https://ocw.mit.edu/courses/6-007-electromagnetic-energy-from-motors-to-lasers-spring-2011/50fbc060056f2ad20c82a0a2d08e6b86_MIT6_007S11_lec30.pdf), now using **wave impedance** and optical transit time. Absorption, additional modes, unequal exteriors or dispersion change the stated experiment; a conventional dielectric generally changes transit time as well as impedance. As in the [two-pump product](pump.md#when-do-the-two-pumps-cancel), a symmetric observation can hide a distinction a signed port retains. The propagation laws are different.

For a [uniform lossless transmission line](https://ocw.mit.edu/courses/6-013-electromagnetics-and-applications-spring-2009/MIT6_013S09_chap07.pdf#page=5) (Staelin, eqs. 7.1.16–18), replace pressure and velocity with voltage and line current. With per-length inductance $\mathcal L$ and capacitance $\mathcal C$, $Z=\sqrt{\mathcal L/\mathcal C}$ and $T=L\sqrt{\mathcal L\mathcal C}$. Multiplying $\mathcal L$ by a factor and dividing $\mathcal C$ by that factor changes impedance while holding delay fixed, just as the comparison requires. Unit transmitted power describes delivery at the matched exterior port, not zero field energy inside the segment.

### What does a shunt split preserve?

Choose a reference frequency $f_0$ and one characteristic admittance $Y_0$. In the lossless, nondispersive open-stub model (phasors $e^{i\omega t}$), set the electrical angle at $f_0$ to $\theta=\arctan b\in(0,\pi/2)$, where $b>0$ is the normalized input susceptance. At $q=f/f_0$ the [open stub’s input admittance](http://www.ittc.ku.edu/~jstiles/723/handouts/section_5_2_Single_Stub_Tuning_lecture.pdf#page=3) is $iY_0\tan(q\theta)$. Use real transfer coefficients on $(V,I/(iY_0))$, with currents directed along the through line. The shunt has

$$
M(b)=I+bN,\quad N=\begin{pmatrix}0&0\\1&0\end{pmatrix},\quad N^2=0,\qquad
M(a)M(b)=M(a+b).
$$

At $q=1$ replace any shunt by two meeting at the **same** plane, with reference susceptances $\alpha b,\beta b$, where $\alpha=\rho^{-2}$ and $\beta=\rho^{-3}$. Since $\alpha+\beta=1$, the replacement preserves the entire local matrix. In $M(a)R M(b)$ the intervening line $R$ stays put; either, both, or neither shunt may be replaced without changing the reference transfer matrix or its scattering with fixed exterior terminations. The argument does not commute a shunt through the intervening line.

Off the reference frequency the parallel susceptances still add, but the frequency laws differ. At $q=1$ each stub has slope $H(b)=(1+b^2)\arctan b$. Since $H(0)=0$ and $H''(b)=2\arctan b+2b/(1+b^2)>0$ for $b>0$, the split strictly lowers the local slope. The inequality is not a consequence of plastic alone: it holds for every nontrivial positive split that sums to $b$. The plastic identity supplies a particular repeated split. A longer stub at $\theta+\pi$ gives the same value and adds $\pi(1+b^2)$ to its slope. In fact, keep the parent and larger child shortest but add a half wave to the smaller child. Split-minus-parent slope tends to $\pi$ as $b\to0$, and divided by $b^2$ tends to $\pi\beta(\beta-\alpha)<0$ as $b\to\infty$. Thus even value and slope can coincide off the principal branch; the smaller child's first pole is at a lower frequency than the parent's, ruling out equality on an open band.

For any finite refinement frontier with leaf values $b_w$, $\sum_w b_w=b$ exactly in real arithmetic. On bounded $q$ intervals once the largest leaf is small enough to stay away from the pole,

$$
\sum_w\tan(q\arctan b_w)
=qb+\frac{q^3-q}{3}\sum_w b_w^3+O\!\left(\sum_w b_w^5\right).
$$

At complete depth $n$, the last two moments are $b^3(\alpha^3+\beta^3)^n$ and $b^5(\alpha^5+\beta^5)^n$. For uneven depths, $\sum b_w^3\le b\max_w b_w^2$, so taking the **largest** leaf to zero approaches an ideal shunt capacitor $C=Y_0 b/(2\pi f_0)$. Increasing maximum depth alone does not suffice. `experimental::shunt::{open_stub, parallel_open_stubs}` returns the value and derivative with respect to $q$ below the first pole; the reference identity is exact algebra, not bitwise equality of rounded children.

**Bench test, not run.** Calibrate a two-port vector network analyzer at fixed exterior planes, characterize each cable and tee independently, and de-embed each shunt to its own common plane. For a 50 Ω system at 100 MHz, use reference values $1$ and $0.7$ and independently measure the shortest electrical lengths for the parents and children; the physical lengths depend on measured velocity factor. Randomize the four switch configurations and reseat an unchanged stub as a sham. Predeclare equivalence bounds for complex scattering at $f_0$ and bounds for the slope contrast on a narrow sweep, using independent estimates of loss, mismatch, tee parasitics, and drift. Include a separately characterized half-wave extension to show why equal reference readings do not imply equal slopes. The [harmonic card](../atlas/harm.md#keep-one-frequency-lose-the-slope) gives the operator; `cargo test --locked --offline --features experimental --lib experimental::shunt` checks the ideal model, not the hardware.

### Can three polarizers hide the orientation of a loop?

Use a unit-intensity monochromatic beam, a fixed transverse basis and phasors with time dependence $e^{-i\omega t}$. Define $H=(1,0)$, $D=(1,1)/\sqrt2$ and $C_\pm=(1,\pm i)/\sqrt2$; the subscript names the relative phase in this basis, not a viewing-direction convention for circular polarization. Each ideal analyzer projects the field onto its named state with no added path phase. Every distinct pair in either triple $(H,D,C_\pm)$ passes half the incident intensity. Is that enough to predict interference after closing the loop?

No. Send $H$ through $D$, then $C_\pm$, then $H$. With $\langle u|v\rangle=u^\dagger v$, the returned horizontal amplitude is

$$
A_\pm=\langle H|C_\pm\rangle\langle C_\pm|D\rangle\langle D|H\rangle=(1\mp i)/4.
$$

Both sample powers are $1/8$, but the phases are $\mp\pi/4$. Reversing the analyzer order conjugates the amplitude. Rephasing any Jones vector has no effect: it occurs once as a bra and once as a ket. An orthogonal transition blocks the beam; the loop then has **no** phase, not phase zero.

Recombine with an independently calibrated coherent reference in the same output mode. In units where its field at the detector is $i$ and the sample field is $A_\pm$ (common combiner gains divided out), $|i+A_+|^2=5/8$ and $|i+A_-|^2=13/8$. A real unit reference gives $13/8$ for *both*. The detector still measures intensity; the extra information comes from the reference phase. These are ideal field calculations, not lab results. See [Pancharatnam, *Generalized theory of interference*, Part I (1956)](https://doi.org/10.1007/BF03046050).

In the Stokes basis $(2\Re(u_1^*u_2),2\Im(u_1^*u_2),|u_1|^2-|u_2|^2)$, let $a,b,c$ denote unit Stokes vectors and $P_a$ their Jones projectors. Pair powers $(1+a\cdot b)/2$ determine the Gram matrix but not its orientation. Multiplying $P_a=(1+a\cdot\sigma)/2$ with the Pauli identity $(a\cdot\sigma)(b\cdot\sigma)=a\cdot b+i(a\times b)\cdot\sigma$ gives

$$
\operatorname{tr}(P_aP_bP_c)=\big[1+a\cdot b+b\cdot c+c\cdot a+i\,a\cdot(b\times c)\big]/4.
$$

For the physical loop use $(a,b,c)=(H,C_\pm,D)$ in the trace. Conjugation reflects the Stokes $y$ coordinate: dot products stay fixed and the oriented volume (the pseudoscalar coefficient) changes sign. This is why three powers miss the distinction, not a recipe for reconstructing a phase from intensities.

The [loop witness](../../examples/harmonic_read/polarizer.rs) applies each projector directly to the carried field and checks, to $10^{-12}$, the trace formula, equal pair powers $1/2$, the amplitudes $(1\mp i)/4$, the interference readings $(9\mp4)/8$ and $13/8$, conjugation on reversal, invariance under rephasing, and a zero loop through an orthogonal pair: `cargo test --locked --offline --features experimental --example harmonic_read polarizer`.

### Which loop measurements determine the phases between rays?

**The measured loops must generate the integer cycle lattice, not
just span it over the reals.** Let \(g_{ij}=\langle v_i,v_j\rangle\)
for labeled complex unit rays. Keep the magnitudes and use only the
declared edges with nonzero overlap. Replacing \(v_i\) by \(u_i v_i\),
\(|u_i|=1\), multiplies \(g_{ij}\) by \(\bar u_i u_j\). Products of
normalized overlaps \(g_{ij}/|g_{ij}|\) along ordered loops cancel
these arbitrary choices. Reversal conjugates the phase; a zero edge
does not supply one.

Make a spanning forest of the available graph positive by choosing
the phases from each root outward. Its remaining edges now carry
one independent phase each; each such edge plus its return path in
the forest gives an oriented fundamental cycle. Write a measured
loop as its signed integer counts on these non-forest edges. If
the measured vectors generate the lattice, multiply and invert
their phases to get every fundamental phase. More generally, the
phase of a specified target loop is determined exactly when its
vector belongs to the generated sublattice. For necessity, integer
row and column changes put the subgroup in Smith normal form.
A missing direction leaves a free phase; a diagonal generator
\(d>1\) leaves a choice of \(d\)-th roots. For a target outside
the subgroup, one of these choices changes its phase while leaving
all measured loops fixed.

This necessity assumes phases may range independently. It applies
to genuine Grams when the fixed magnitudes in each row sum to less
than one: every Hermitian choice of phases with unit diagonal is
then positive definite. At a singular margin or fixed smaller
ambient rank, Gram constraints can remove some choices. Even exact
recovery of the supplied edges up to rephasing says nothing about a
missing edge unless there is an independent completion constraint.
Unlike the [Icosian center ratios](golden/icosian.md#how-many-relative-taps-do-several-centers-need),
these overlaps are not ratios of vertex values; their cycle
products need not be one.

**Pair distances can agree while rank or oriented phase changes.**
Take three cyclic overlaps \(1/2,1/2,e^{i\theta}/2\). Their
distance table is equilateral, so on these three rays it even
satisfies the ultrametric inequality. The Gram determinant is
\((1+\cos\theta)/4\). The Grams at \(0\) and \(\pi\) are positive
semidefinite of ranks three and two; at \(\pm\pi/2\) their ranks
and determinants agree but their loop phases are opposite. A
chordless square with edge magnitude \(1/2\) and zero diagonally
opposite overlaps is a separate failure of triple reads. Give all
edges positive sign, or just one edge negative sign. Every induced
triple is a path and agrees up to local rephasing; the full Gram
has rank three in the first case and rank four in the second.
Only the four-edge loop detects the changed sign.

**A missing comparison can start growing differently.**
Take a unit-diagonal Gram \(G\) on the square with cyclic entries
\((2,1,1,2e^{i\theta})/10\); its two chords are zero. Each row's
off-diagonal magnitudes sum to less than one, so every phase here is
realizable. Stipulate \(i\dot G=[A,G]\) with \(A_{ij}=|G_{ij}|^2G_{ij}\).
Pair powers and distinct-site triangle products initially agree for
every phase. All pair-power slopes are zero: a present edge has no
two-edge alternative, the diagonal terms cancel, and a zero edge has
zero power slope.

Write \(M=10(G-I)\) and use time \(\tau=t/1000\). Then
\(iM'=[|M|^2\circ M,M]\), with entrywise weights. The two routes to
chord \(13\) give \(iM'_{13}=6+6e^{-i\theta}\). For the oriented product
\(Q=M_{12}M_{23}M_{34}M_{41}=4e^{i\theta}\), the initial curvature is
\[
 (|M_{13}|^2)''=2|M'_{13}|^2=144+36\operatorname{Re}Q.
\]
So the real part alone distinguishes a stationary chord at \(\pi\)
from one starting to open at zero.

**Even the entire passive power history can miss the effect of an edit.**
At \(\theta=\pm\pi/2\) the two squares give the same labeled pair
powers and imaginary parts of all triangle products for as long as
they evolve freely. Indeed, with \(H=\operatorname{diag}(1,-1,1,-1)\),
\(M\mapsto-H\overline M H\) exchanges the initial squares. It takes
solutions to solutions: conjugation reverses \(i\), and the two minus
signs inside the commutator cancel. By uniqueness the relation persists
even after chords appear. Around a loop the vertex signs cancel, leaving
minus the conjugate on a triangle but the conjugate on the square.

Now ask **before launch** what happens if the host multiplies \(M_{41}\)
by \(i\) and \(M_{14}\) by \(-i\). This must be a permitted change of
the Gram, not a rephasing of a ray. Both preparations remain positive
definite. The closing edge \(+2i\) becomes \(-2\): the whole
commutator vanishes (the routes to \(13\) cancel and each route to
\(24\) has equal edge weights). With \(-2i\) it becomes \(+2\):
\(M'_{13}=-12i\) and the scaled power curvature is \(288\).

For a known twist \(e^{i\phi}\), read just
\(\operatorname{Re}(e^{i\phi}Q)\) directly. At a quarter turn that is
\(-\operatorname{Im}Q\); one sign bit suffices on this pair. A tie in
that reading gives equal curvature. If the twist will be chosen later,
keep the oriented loop phase for this same initial square and fixed
magnitudes. An uncalibrated reference need not help: conjugating both
the twist and the loop leaves the real part unchanged.
Withhold a strict comparison if orientation or clock is unbound or the
error interval includes the decision boundary. This predicts onset in
the stipulated model, not a later crossing time or a physical sensor law.

**Even a menu of triangles of full real rank can miss a sign.**
On six rays with all overlap magnitudes \(1/6\), measure the ordered
triangles \(123,124,135,146,156,236,245,256,345,346\), all with phase
one. Make the star at vertex 1 positive. The first five triangles
fix \(23,24,35,46,56\) to phase one. Triangles \(236,245,256\)
identify the phases of \(25,26,36,45\) as one common \(u\).
Triangle \(345\) needs phase \(u^{-1}\) on \(34\), while \(346\)
needs \(u\). Thus \(u^2=1\): both signs agree on every measured
triangle. Reading \(125\) reveals \(u\); before that, its square
but not its sign was determined. These Grams are both strictly
positive definite. The ambiguity is a discrete phase, not an
unmeasured infinitesimal direction.

The [exact check](../../tests/research_witnesses/closure_phase.rs)
tests principal minors independently of the loop products, compares
all induced triples in the square, checks the loop prediction before
and after the edit against the full integer commutator, and checks
real rank and all gauged sign choices for the six-ray menu:

```sh
cargo test --locked --offline --test research_witnesses closure_phase
```

### Which phase survives a faulty source?

**Delete any $2t$ sources. The remaining loop vectors must still
generate the requested vector by integer combinations.** Test every
deletion of *at most* $2t$ sources, not $2t$ individual loops. The
whole lattice need not survive. For instance, an unknown sign on
$125$ does not prevent reporting its square in the six-ray example.

Fix one epoch and a bank of exact unit phases. First discard reports
not delivered by the decision cutoff. The loops, their orientations
and [source stamps](../research/handbook/scales.md#can-another-source-still-authorize-a-timely-tariff)
are known and immutable. Up to $t$ sources may each replace any or
all of their delivered values. Two explanations of one transcript
agree off the union of their faulty sets. If the test passes, multiplying
the remaining phases to the indicated integer powers gives the same
target in both explanations.

Conversely, suppose a deletion fails. The [integer ambiguity](#which-loop-measurements-determine-the-phases-between-rays)
gives two phase assignments agreeing on every survivor but differing
on the target. They are legal Grams under the same strict row bound
as above. Split the deleted sources into two sets of size at most $t$.
Report the first assignment on one set, the second on the other, and
their common values elsewhere. Either assignment explains the result.
This necessity need not hold under extra rank constraints.

To decode, try omitting each set of at most $t$ sources, including
none. Reduce the remaining integer rows to Smith form, applying the
same row operations to the payloads by products and inverses. Reject
a system if a zero row has phase other than one. This suffices for
consistency in the independent-phase model: every nonzero diagonal
equation has a unit root of the required order. Express the target
in the retained rows and evaluate that product. Under the guarantee
at least one system fits and all fitting systems return the same
phase. Without the guarantee, a **particular** transcript can still
settle the question: each fitting system must generate the target
and all answers must agree. No fitting system means the data violate
the model, not that a default phase is safe.

For a concrete purchase, ask for $126$. The ten triangles above
cannot distinguish its two signs, however often repeated. Add $125$
to each copy: writing $P$ for oriented loop phase,
$P_{126}=P_{125}P_{156}/P_{256}$. With one faulty source, three
independently stamped copies suffice. Two agreeing copies also settle
this transcript, but a split on $125$ admits either sign if the third
diagnostic arrives late. Routing one source three ways buys no such
protection. This prices the specified copies, not an optimal bank.

The fault boundary matters even on the square. Reverse the sign of
one **raw** edge before computing any products. Every downstream
copy now correctly reports the opposite phase for a different legal
Gram. Protect the raw acquisition itself or count all reports exposed
to that common fault together; authenticating the routes alone cannot
restore the original sign. The [signed replay](../../tests/research_witnesses/closure_phase.rs)
tries every binary replacement word at each of three sources against
both six-ray witnesses and checks the square upstream of delivery:
`cargo test --locked --offline --test research_witnesses closure_phase`.

### How much can one binary port distinguish?

For a qubit input with Bloch vector $r$, the probability of one specified
output event is $p(r)=\operatorname{tr}[E(I+r\cdot\sigma)/2]$. The effect
$0\le E\le I$ includes the fixed evolution and the readout: if a channel
$\mathcal C$ is followed by a binary detector effect $M$, then
$E=\mathcal C^\dagger(M)$. Set $s=p(+e_i)+p(-e_i)$ and
$d_i=p(+e_i)-p(-e_i)$ on each of three orthogonal Pauli axes. These six reads
must give one common $s$. They give

$$E=\tfrac12(sI+d\cdot\sigma),\qquad
p(r)=\tfrac12(s+d\cdot r),\qquad
p_{\max}-p_{\min}=\|d\|_2.$$

The four real coefficients are minimal for a linear representation of a
general binary effect: the positive effects with both eigenvalues strictly
between zero and one contain an open subset of the four-dimensional real
Hermitian space. This is a dimension statement, not a bit or shot lower
bound. If the caller only needs maximal contrast, $\|d\|_2^2$ suffices;
that scalar cannot recover the port or the extremizing directions.

The eigenvalues are $(s\pm\|d\|_2)/2$ because $(d\cdot\sigma)^2=\|d\|_2^2I$.
Thus $0\le s\le2$ and $\|d\|_2\le\min(s,2-s)$. The most distinguishable pair
is antipodal **along $d$**, not necessarily a sampled axis. A constant port
can have a nonzero event rate; blindness is $d=0$, whereas an exactly dark
port also has $s=0$. A qubit rotation $U$ acts by conjugation on the
traceless Pauli part, rotating $d$ without changing its length; exchanging
event and non-event sends $(s,d)$ to $(2-s,-d)$ and preserves the contrast.
These are the same Euclidean product and orientation conventions as the
[Stokes projector identity](#can-three-polarizers-hide-the-orientation-of-a-loop).

With simultaneous probability intervals, intersect the three pair-sum
intervals and independently enclose each signed difference. Squaring the
nearest and farthest values from zero on each axis and summing bounds the
squared contrast. Cap the upper bound by the largest
$\min(s,2-s)^2$ on the common sum interval. These are contrast bounds,
not optimized endpoints: the sum and differences cannot vary independently.

[`experimental::binary_port::certify`](../../src/experimental/binary_port.rs)
also decides whether a fixed physical effect exists. In common numerator
units with denominator $q$, let $[p_l,p_h]$ and $[n_l,n_h]$ be the read
intervals on one axis. Given a shared sum $s$, the probabilities on that
axis must lie on the line $p+n=s$. The least possible $|p-n|$ is
$m(s)=\max(0,2\max(p_l,n_l)-s,s-2\min(p_h,n_h))$.
Each axis can independently attain its minimum at that same $s$.
An effect exists exactly when $\sum_i m_i(s)^2\le\min(s,2q-s)^2$
somewhere on the common sum interval.

Between the changes of active line (including $s=q$), the gap is quadratic.
Check each boundary and any interior minimum. The quadratic coefficient is
the number of active nonzero axis lines minus one, so when positive it is
one or two. All line intercepts are even in numerator units; hence each
interior minimum lies at an integer sum. Squared comparisons use widened
integers, with equality accepted and no tolerance. Individual probabilities
need not be on the endpoint grid.

For example with $q=8$, take the first two pairs as $([1,6],[0,1])$.
The third pair $([4,4],[0,4])$ permits an effect only at $s=6$, where
the differences $(4,4,2)$ just reach the cap. Raising that third positive
read to $[5,5]$ leaves no effect: the squared gap is at least 10,
even though the separate bounds accepted the box. This is a constructed
calibration read, not evidence from an instrument. The check neither
estimates the intervals from shots nor validates their coverage. For a
feasible box, compare the contrast bounds to the declared decision margins;
anything the bounds do not settle remains unresolved.

The [eight-site junction protocol](../research/phase/dark-junction.md)
uses this certificate for hub occupation only. It measures retained
coherence separately with a bypass reference. Equality at one port does
not imply coherent storage or blindness at an unmeasured port.

## Can marked area readings recover a later arc?

**Yes, if the signed comparisons have rank two and two marked visits have a nonzero pairing.** Take a recorded polygon in verified cyclic order. The instrument gives $C(i,j)$, twice the signed area of the forward path from visit $i$ to visit $j$ closed by the returning chord. This is a signed sum even for a crossed polygon, not an unsigned area or a reading of elapsed time.

Start the order at a base visit $o$. Retain $T_i=C(o,i)$, including $T_o=0$, and the full-cycle reading $W$. In a realization, write $v_i=x_i-x_o$ and use one alternating bilinear comparison $[\,\cdot,\cdot\,]$ on these displacements. The edge contributions from $i$ through $j$ sum to $T_j-T_i$ if the arc does not cross the base. Its closing chord contributes $[v_j,v_i]$. Thus for $i<j$ the pairing is $K_{ij}=T_j-T_i-C(i,j)=[v_i,v_j]$. Extend $K$ by antisymmetry, with zero diagonal.

Keep only the two marked rows (or their signed columns), using visits $a,b$ with $d=K_{ab}\ne0$. Rank two refers to the pairing table $K$, not to the ambient dimension: a displacement pairing to zero with every recorded displacement is invisible to this comparison. Modulo those invisible displacements the marked pair is a basis, and $v_i$ has coefficients $(K_{ib}/d,K_{ai}/d)$ in it. Taking the alternating pairing in that basis gives the missing chord:

$$
K_{ij}=\frac{K_{ib}K_{aj}-K_{ai}K_{jb}}{d},\qquad
C(i,j)=T_j-T_i+\mathbf 1_{j<i}W-K_{ij}.
$$

For equal visit labels, distinguish the empty arc (zero) from a requested full circuit ($W$). The wrap correction adds exactly one cycle of edges; it does not add a second chord. Bind the readings to the same visit identities, order, orientation, area units and polygon, and verify the rank premise separately. With known anchors, the prefixes, the two marked rows and the total take linear acquisition and storage in the visit count; a later query takes constant work. Capturing all pairs is quadratic. Discovering the marks or validating the rank is not included in the linear count. For one known arc, ask the instrument directly while it is available. If trusted planar coordinates and a sweep prefix already survive, read the chord from the endpoints instead.

Use checked arithmetic with an exact quotient, or enclose the numerator and divide by a certified interval for $d$ that excludes zero. In the latter case, include uncertainty in the prefixes and, on a wrap, the total. Report a strict sign only if the resulting area interval excludes zero. If the binding or rank is unverified, obtain the missing comparison or withhold: even exact marked readings cannot certify the rank.

**Same retained readings, opposite signs.** Take visits $o,a,i,b,j$ at $(0,0),(3,0),(4,1),(2,3),(0,2)$, with $d=9$. The area for $i$ to $j$ is $6$ in doubled units. Add a second alternating coordinate plane with nonzero values only at $i$ and $j$, whose new pairing is $+8$ or $-8$. These visits are not adjacent, so no edge contribution changes; neither anchor has a new coordinate. Both lifts preserve every prefix, both marked rows and the total. The closing chord now gives $-2$ or $14$ for the area, a distinction the retained readings cannot make without the rank premise.

The [exact checkout witness](../../tests/research_witnesses/marked_arc.rs) compares every ordered subarc, including wraps, with a direct sum of edges and the closing chord. Run `cargo test --locked --offline --test research_witnesses marked_arc`.

## Stretch invariants at zero charge

**This is a static identity, not a claim that Newton ticks are elastodynamics.** Stretch a homogeneous, incompressible, isotropic solid uniaxially by $\lambda>0$. The principal stretches are $(\lambda,\lambda^{-1/2},\lambda^{-1/2})$, so $J=1$. The right Cauchy–Green tensor is $C=\mathrm{diag}(\lambda^2,\lambda^{-1},\lambda^{-1})$, and its two standard invariants are

$$I_1=\operatorname{tr}C=\lambda^2+\frac2\lambda,\qquad I_2=\operatorname{tr}C^{-1}=2\lambda+\frac1{\lambda^2}.$$

The neutral native tick $N_0(x)=(2x^3+1)/(3x^2)$ reads them **exactly**: $N_0(\lambda)=I_2/3$ and $N_0(1/\lambda)=I_1/3$. The [two-pump encounter at zero charge](pump.md#when-do-the-two-pumps-cancel) therefore takes reciprocal inputs $(\lambda,1/\lambda)$ to the ordered pair $(I_2/3,\,I_1/3)$, with product $I_1I_2/9$. At $\lambda=2$ the invariants are $(I_1,I_2)=(5,17/4)$, and at $\lambda=1/2$ they swap to $(17/4,5)$. Both give the product $85/36$, so only the labels tell extension from compression.

**Two endpoint materials give the two native rests.** Mooney's strain energy is $W=C_1(I_1-3)+C_2(I_2-3)$, with small-strain shear modulus $\mu=2(C_1+C_2)>0$. With traction-free lateral faces, the axial **Cauchy** (true) stress is

$$\sigma=\lambda\frac{dW}{d\lambda}=2C_1\Bigl(\lambda^2-\frac1\lambda\Bigr)+2C_2\Bigl(\lambda-\frac1{\lambda^2}\Bigr).$$

The nominal stress is $\sigma/\lambda=2(\lambda-\lambda^{-2})(C_1+C_2/\lambda)$: the linear "Mooney plot" form of Rivlin and Saunders. A pure-$I_1$ (neo-Hookean) solid has $\sigma/\mu=\lambda^2-1/\lambda$. That equals $q$ exactly when $\lambda^3-q\lambda-1=0$, the positive rest of the forward law $F_q$. A pure-$I_2$ solid has $\sigma/\mu=\lambda-\lambda^{-2}$. That equals $q$ exactly at the positive rest of the reciprocal law under the **opposite** charge, $\lambda^3-q\lambda^2-1=0$, i.e. $R_{-q}$. Each map is strictly increasing on $\lambda>0$, so every normalized stress has exactly one stretch.

**Energy forgets the direction; signed stress keeps it.** Since $I_1(1/\lambda)=I_2(\lambda)$,

$$W(\lambda)-W(1/\lambda)=(C_1-C_2)(I_1-I_2)=(C_1-C_2)\Bigl(\lambda-\frac1\lambda\Bigr)\Bigl(\lambda+\frac1\lambda-2\Bigr),$$

which is of cubic order at $\lambda=1$. With $C_1=C_2$, stored energy cannot tell $\lambda$ from $1/\lambda$, yet the stress is odd: $\sigma(1/\lambda)=-\sigma(\lambda)$, giving $\pm21/8$ for $\sigma/\mu$ at $\lambda=2,1/2$. Using paired energies $W(\lambda),W(1/\lambda)$ to infer $(C_1,C_2)$ gives the determinant $(I_1-I_2)(I_1+I_2-6)$. It vanishes at $\lambda=1$ to fifth order, so $\lambda=1$ is excluded and nearby pairs are badly conditioned.

Mooney's law is a fitted constitutive family for rubber-like solids, not a law of every material. Here it is used only at its two pure endpoints, with $\lambda>0$ and quasi-static loading. Sources: [Mooney 1940](https://doi.org/10.1063/1.1712836), [Rivlin and Saunders 1951](https://royalsocietypublishing.org/rsta/article/243/865/251/44151/Large-elastic-deformations-of-isotropic-materials) and [the generalised Mooney space](https://arxiv.org/abs/2403.01223), which reviews uniaxial Mooney–Rivlin stress. The tick identities and the substitution into stress are this page's own algebra. Run `cargo test --locked --offline --features experimental --example harmonic_read strain::` to check them against `tick_at`.

## Recovering motion from total squared amplitude

Let $A,B,C$ be the first three ticks, each a vector across the same aligned channels. The instrument reports only $y_i=\|X_i\|^2$, not $\|\sum_j X_{ij}\|^2$. The question is whether it can recover $\|C-A\|^2$: the end energies are known, but the dot product $A\cdot C$ need not be. The channels need not be statistically independent; they must share the same known updates.

Three forward updates at nonzero charges $p,s,t$ give $X_3=A+pB,\ X_4=B+sC,\ X_5=C+tX_3$. Polarization recovers the three missing entries of the seed Gram matrix $G$:

$$
A\cdot B=\frac{y_3-y_0-p^2y_1}{2p},\qquad
B\cdot C=\frac{y_4-y_1-s^2y_2}{2s},\qquad
A\cdot C=\frac{y_5-y_2-t^2y_3}{2t}-p(B\cdot C).
$$

Three reciprocal updates give the same inverse by reading the six ticks and charges backward, then transporting back to the starting triple. Each step is invertible: for $X_3=A-pC$, recover $A=X_3+pC$. On integer channels, a nonintegral dot product rules out the model; integral answers alone do not certify it.

**When does changing the law matter?** Each later response with seed weights $(i,j,k)$ has cross-term coefficients $2(ij,ik,jk)$. The three forward rows have determinant of magnitude $8|pst|$; reversing preserves full rank. Every mixed orientation loses rank in this six-read window: with `FR?`, $X_3,X_4$ use only $A,B$; with `?FR`, $X_4,X_5$ use only $B,C$; with `R?F`, $X_3,X_5$ use only $A,C$. Two rows therefore measure the same cross term. Of $8^3=512$ schedules from the eight nonzero laws, 128 recover every moment. At unit charge, `FFR` maps both $(1,0,1)$ and $(1,0,-1)$ to energies $(1,0,1,1,1,0)$, yet their motion energies are 0 and 4. At unity ($q=0$) the three phases repeat: even infinitely many squares cannot resolve their relative signs. Keeping [signed readings on one clock phase](recurrences/steps.md#chain-two-laws-on-one-clock) is a different observation.

**What survives a square?** For one channel $G=vv^\top$. Take a nonzero diagonal square root, divide its column by that root and check the outer product. This leaves exactly a global sign (only zero for the zero matrix); one nonzero signed sample fixes it. In forward time, if $B\ne0$, the first five squares already give $B^2,AB,BC$. If $B=0$, the two seeds above still collide on five forward squares; the sixth separates them. In reciprocal time apply the five-word test in reverse: its pivot is the fourth original word. For multiple channels no such labeling follows: $(5u,5v)$ and $(3u+4v,4u-3v)$ have the same squared sum at every tick under any common linear schedule, because the mixing matrix has transpose times itself equal to $25I$.

**What can be predicted?** Any specified linear read with seed weights $w$ has energy $w^\top G w$, even after a later change of command. The two plastic histories seeded by $(1,2,-1)$ and $(2,0,3)$ give six totals $(5,4,10,13,10,29)$. Their unrecorded two-tick motion is $\|C-A\|^2=y_0-y_1+y_2+y_3+y_4-y_5=5$, also $(-1-1)^2+(3-2)^2$ from the raw channels. Independent errors bounded by $\epsilon$ **on the six energy readings** change this linear answer by at most $6\epsilon$, attained by errors with the coefficient signs. The next energy is 41 if plastic is held ($X_3+X_4$), but 5 if the charge switches to $-1$ ($X_3-X_4$). Neither forecast is a new observation. [Exact Rust replay](../../examples/frame_rulers/interval/energy.rs): `cargo run --features experimental --example frame_rulers -- --interval`.

## Can I recover a new mix’s energy after losing two readings?

Ten surviving readings can give the total energy of **every linear mix** of
four channels or leave a single threshold undecidable. Check the lost labels.
If they belong to different frames, recover both. In one frame, ask whether
the new mix gives the missing directions equal **squared** weights.

Suppose a fixed instrument reports $y_u=\sum_t(u^\top x_t)^2$ for twelve unit
directions. Use the four coordinate axes and two more frames of four:
$(1,a,b,c)/2$ for signs $a,b,c$, grouped by the product $abc=+1$ or $-1$.
All outputs must use the same aligned rows, channel labels and calibration.
The losses are known omissions, not corrupt readings. The reader has no rows.
If the question was known in advance, one direct analyzer suffices. If the rows
are available, ten sums $\sum_t x_{ti}x_{tj}$ for $i\le j$ suffice for any later mix.

Each frame is orthonormal, so an intact frame gives the common sum
$T=\operatorname{tr}S$ for $S=\sum_t x_tx_t^\top$. Subtract the surviving
readings in each damaged frame from $T$. That gives the missing reading or,
for two losses together, their sum. For any new weights $h$ use

$$
h^\top S h=\sum_u y_u (u^\top h)^2-\tfrac12 T\|h\|^2.
$$

To see why, write $P_u=uu^\top$. In each frame the four $P_u-I/4$ span its
three-dimensional space of traceless diagonal matrices in that basis.
Between frames $(u^\top v)^2=1/4$, so these spaces are orthogonal under
$\operatorname{tr}(AB)$. Together they fill all nine traceless symmetric
dimensions. Each frame contributes the diagonal projection of $S-TI/4$,
namely $\sum_{u\text{ in frame}} y_u P_u-TI/4$. Add the three projections
and restore $TI/4$ once.

For two missing directions $u,v$ in one frame, use their sum directly if
$(u^\top h)^2=(v^\top h)^2$. Otherwise **no exact answer works for every window**.
Start with two copies of each row $2w$ from that frame. Move one copy from
$2v$ to $2u$, or vice versa. These eight-row integer windows give positive
definite $8I\pm4(P_u-P_v)$ and agree on every surviving reading. Only the
missing contrast changes. The mix $2(u+v)$ gives 64 for both; $2(2u+v)$
gives 208 versus 112. For a limit of 160, measure either missing direction
again on the same window or withhold the decision. This is an exact test,
not a noise guarantee: propagate measurement errors through the subtraction
and weighted sum before certifying a side of a limit.

The [replay](../../examples/frame_rulers/analyzer_loss.rs) compares against
raw dot-square sums for all 48 different-frame and 18 same-frame loss pairs:
`cargo test --locked --offline --features experimental --example frame_rulers two_analyzer_losses`.

## Signed flow, not a story about individual items

On one count grid let $F_t(k)=\sum_{i<k}m_t(i)$. Then $F_t(k+1)-F_t(k)=m_t(k)$; adjacent floor/ceiling cuts around an irrational ideal boundary differ by **one site's mass**, not its curvature. Bin counts determine the prefix at their endpoints. Two aligned rulers on the same snapshot give counts on the sorted union of endpoints by subtraction, provided prefixes agree on overlaps and never decrease. On $m,n$ equal bins this gives $m+n-\gcd(m,n)$ cells, not $\operatorname{lcm}(m,n)$; 8 and 9 give 16. A transfer inside a single cell is invisible. [Aligned splits and collision](../proofs/rulers.md#what-two-rulers-determine).

Across ticks let $J_i$ be signed count crossing the left edge of cell $i$ to the right during the interval, and $s_i$ the local source minus sink. Then $m_{t+1}(i)-m_t(i)=J_i-J_{i+1}+s_i$: arrivals add, departures subtract; internal edges cancel when cells are summed. A rise of one count can be a left arrival, a rightward flow of $-1$ on the right edge, or a source. Net change alone does not select a cause. Nor does it fix a change of ruler: for old/new readers $f_0,f_1$ and states $x_0,x_1$, the reader-first decomposition needs the cross-reading $c=f_1(x_0)$: $f_1(x_1)-c$ is state change, $c-f_0(x_0)$ is reader change. For a passive coordinate change $x'=Bx$, $f'=B^{-\top}f$, their pairing is unchanged. [Cross-reading ambiguity](../proofs/bridge.md#bridgesplit--one-extra-corner-two-possible-conventions).

### When the boost runs backwards, was that dot revealed or split?

Give three marks A, B and C weights 1, 1 and 2 at $0,e_y,3e_z$. A boost sends $(x,y,z)$ to $(2x+3z,y,x+2z)$. It preserves $x^2-3z^2$ and orientation (determinant $4-3=1$); negating both off-diagonal entries reverses it. The marked differences span a plane throughout. Keep the whole labelled state and the inverse restores every mark, not just its picture.

Now show only $(x,y)$ for marks with $z\le x$. Before the boost the screen shows A and B on a line; after it shows C too, at $(9,0)$. Visible affine rank went $1\to2$, visible mass $2\to4$, but material mass stayed 4 and **nobody was born**. In A,B,C order the projected signed double area went from zero (C coincided with A in projection) to $-9$. That sign is a screen reading, not a reversal of the material. Rewinding the complete state conceals C again. Even recording the whole three-frame screen history with owner labels does not recover C's hidden coordinate: start it instead at $(-3,0,5)$ and its boosted position is $(9,0,7)$ rather than $(9,0,6)$. Every retained entry agrees.

For a true split, replace boosted C with C/0 and C/1 of unit weight at $(6,0,4)$ and $(12,0,8)$. The picture again gains one dot, this time with **no** change in visible mass or rank. The children average to the parent and carry its address prefix. Reversing the boost moves two children; recovering one parent requires the refinement record and a merge. An observer who sees only the count cannot distinguish these events. Replay `cargo test --features experimental --test two_shears reversed_boost`.

## When to buy the read, or just hold

Let $F$ be the feasible states after the existing observations. A decision $a(x)$ needs no further read exactly when $F$ is nonempty and $a$ is constant on $F$. Buying a sensor label $g$ can split $F$ into fibers $F_z=\{x\in F:g(x)=z\}$. A second calculation of the old label cannot split it. Nonempty occupancy can mean young or old; an age bit can decide whether to review without identifying the owner. With calibrated probabilities and a loss in common cost units, let $R(F)$ be the lowest expected loss among permitted actions, **including hold**. Buy only when a permitted read meets the deadline and its fee plus $\sum_z\Pr(z\mid F)R(F_z)$ beats $R(F)$; include a missing reply as its own outcome. A possible distinction is not yet a profitable one. [Paid read](../proofs/acquisition.md).

A signed display can discard deciding information before any price is applied: $q=\operatorname{clamp}(P-N,-3,3)$ maps support/opposition $(4,0)$ and $(6,2)$ to the same $+3$. A move from $+3$ to $+3$ therefore establishes no change of displayed stance and no constancy of underlying evidence. Running a candidate recurrence on a private copy and undoing it can compare forecasts on **already observed** transitions; direct evaluation of the same sum carries exactly the same information. Neither trial reveals the withheld next word or grants the host permission to act. [Peek, undo and ordinary arithmetic control](../proofs/joining.md#try-a-rule-undo-it-then-publish-one-forecast).
