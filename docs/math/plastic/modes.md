# Growth and spiral modes of the plastic step

The same three-count state has a real growth coordinate and a complex spiral coordinate. Their evolution can be plotted on a plane; projecting the history onto just one mode is a different operation.

Run `cargo run --features experimental --example frame_rulers -- --demix` for the real pole, the spiral and the integral split. The conserved-bin and oriented-area checks below use `cargo test --features experimental --example pump_entry volume_grades`.

## The step as a screw about the growth pole

Use mode coordinates $y=s_0/\rho+\rho s_1+s_2$ and $z=s_0/\lambda+\lambda s_1+s_2$, choosing the complex root $\lambda$ with positive imaginary part. For either root $r$, substituting $Ts=(s_1,s_2,s_0+s_1)$ and $1/r=r^2-1$ multiplies its coordinate by $r$. Thus $y$ grows by $\rho$ along the pole $(1,\rho,\rho^2)$, while the spiral coordinate $z$ turns by $\arg\lambda\approx139.67^\circ$ and shrinks by $\lvert\lambda\rvert=\rho^{-1/2}\approx0.8688$ per tick. The axial motion is a stretch, not the translation of a rigid screw.

**Why the volume has a minus sign.** The coefficient map $C(s)=(s_2-s_0,s_1,s_0)$ writes $y$ in the basis $(1,\rho,\rho^2)$ and has determinant $-1$. Applied to [the columns $s,Ts,T^2s$](../recurrences/rulers.md#a-ruler-read-from-the-current-state), it gives the coefficients of $y,\rho y,\rho^2y$: the matrix of multiplication by $y$. Its determinant is the product of its three conjugate values, so $-F(s)=y\,z\bar z$. In these mode coordinates the nonzero levels of $F$ are horns of revolution: $\lvert z\rvert^2=\lvert F/y\rvert$ on the side where $y$ has sign opposite to $F$. The zero level is the pole $z=0$ together with the spiral plane $y=0$. Neither contains a nonzero rational state: a rational polynomial of degree at most two cannot vanish at any root of the irreducible cubic unless its coefficients $C(s)$ are all zero.

**Decay is not exact removal.** A rational polynomial filter vanishing at $\lambda$ is divisible by $x^3-x-1$ and also kills growth. From $(1,0,0)$, $y\lvert z\rvert^2$ stays 1 while $\lvert z\rvert$ falls from 1.151 to 0.282 at tick 10 and 0.001 at tick 50. On Perrin's history, $P(n)-\rho^n=\lambda^n+\bar\lambda^n$ is the spiral's contribution to a single count. Its magnitude is at most $2\rho^{-n/2}<1/2$ for $n\ge10$. Thus $P(9)=12$ versus $\rho^9\approx12.56$ is the last nearest-integer miss; $P(20)=277$ versus $\rho^{20}\approx276.9928$. See [power sums](../recurrences/steps.md#one-step-its-reverse-and-its-stride).

### Can equal finite-place distances hide a different sign decision?

**Every pair passes, but the third scene can rule out every direction.**
Take physical scenes $1,\lambda,-\lambda^j$ with required signs
$+,+,-$. Choose [one unit normal through the origin](../../research/recursive/view-heartbeat.md#when-can-one-steerable-sign-route-every-scene)
before seeing the scene. Zero refuses. Multiplying each scene by its
required sign gives the three vectors $1,\lambda,\lambda^j$ on which
the same real linear reading must be strictly positive.

For $j=2$ the quadratic factor left after removing the growth root gives

$$\rho^{-1}+\rho\lambda+\lambda^2=0.$$

All coefficients are positive, so no such reading exists. Yet each
pair is independent over the reals: its oriented area in cyclic order,
divided by $\Im\lambda$, is $1,\rho^{-1},\rho$ respectively. One can
read both members as one and then normalize. On the golden clock the
negative real conjugate already opposes one; two vectors suffice there.

For $j=3$, $\lambda^3=1+\lambda$. Any normal serving the first pair
serves the third. The best strict error margin is the distance from
zero to the segment from $1$ to $\lambda$, namely
$\Im\lambda/|1-\lambda|$: the perpendicular foot is interior since
$\Re\lambda<0$, and the third projection is the sum of the first two.
Shifting all exponents by $n$ rotates the available normal with the
scenes and scales the margin by $\rho^{-n/2}$.

**The two signed tables, including zero, have identical distances at
every finite place.** Indeed $\lambda(\lambda-1)(\lambda+1)=1$, so
each factor is an algebraic unit. Differences among $0,1,\lambda,\lambda^2$
are products of those units up to sign. Replacing $\lambda^2$ by
$1+\lambda$ keeps this true. A unit and its inverse are integral, so
every non-Archimedean absolute value gives the unit magnitude one.
This does not preserve Euclidean distances or describe the unsigned
physical table. Simply negating $\lambda^2$ would spoil the comparison:
$1+\lambda^2$ has norm five.

The [exact replay](../../../examples/frame_rulers/symmetry.rs) tests
the gaps and cyclic areas by integer norms:
`cargo test --locked --offline --features experimental --example frame_rulers plastic_sign`.

### Can one address approximate any real and complex pair?

**Either target separately, not both at will.** An address is one integer
triple $(a,b,c)$. Read $P(x)=a+bx+cx^2$ at $\rho$ for the real value $y$
or at $\lambda$ for the complex value $z$. One orbit has
[dense directions](../../research/cameras/cubic-meanings.md#a-three-coordinate-arithmetic-transformation)
off the axis, but its radii form a geometric sequence. To fill the plane,
choose integer combinations too.

Pick $n\ge0$. Both shifts stay in the ring since $\rho^{-1}=\rho^2-1$.

* For real $Y$, round $Y\rho^n$ to $m$ and store $m\rho^{-n}$.
  The error is at most $\rho^{-n}/2$.
* For complex $Z$, write $Z/\lambda^n=u+v\lambda$ with real $u,v$.
  Divide the imaginary part by $\Im\lambda$ to get $v$, then subtract
  $v\Re\lambda$ from the real part to get $u$. Round to integers $a,b$
  and store $(a+b\rho)\rho^n$. The complex error is at most
  $(1+|\lambda|)|\lambda|^n/2$ by the triangle inequality.

An integral input to each rounding gives an exact hit. Either nearest
integer works at a tie (the replay rounds signed halves away from zero).
Density means any positive tolerance, not exact encoding of every target.
It assumes unbounded coefficients and sufficient precision to choose them;
fixed-width arithmetic can run out of range or misread a near tie.

**The price shows up in the other reading.** For two different addresses
the absolute norm of their difference is a positive integer:
$|\Delta y|\,|\Delta z|^2\ge1$. Powers of $\rho$ attain equality.
Thus halving the real gap doubles the lower bound on squared complex
separation. The joint image is a lattice: evaluation at the three distinct
roots is an invertible real change of coordinates. Even $(1/2,0)$ cannot
be reached with both errors below $1/2$: zero misses the first bound and
any other candidate would have $|y|<1,\ |z|<1/2$. Zero attains the limit.

If a common denominator is allowed, invert that coordinate change, then
round all three coefficients to multiples of $2^{-k}$. At either root $r$
the error is at most $(1+|r|+|r|^2)2^{-k-1}$. This refines the lattice;
more ticks alone do not. Replay `cargo test --locked --offline --features experimental --example frame_rulers plastic_mesh`.

### Can a passive decay select the spiral?

**Two integer couplings make the same ellipse turn opposite ways. The second turns $\rho$ times as fast.** Give a unit mass velocity $w=(a,b,c)$ and use the same time unit in both runs:

$$\dot w=-A_j w,\qquad A_j=I+T^j,\qquad j=1,2.$$

This uses the plastic matrix in a force law, **not** as a time step. Both forces are passive. Twice the loss rate of kinetic energy $|w|^2/2$ is

$$2w^\mathsf{T}A_jw=(a+b+c)^2+a^2+
\begin{cases}(b+c)^2 & j=1,\\3b^2+3c^2 & j=2.\end{cases}$$

The symmetric part supplies drag. The skew part does no work, but removing it leaves only real rates, no spiral.

Write $\lambda=(-\rho+i\sqrt{3\rho^2-4})/2$. The velocity along $(1,\rho,\rho^2)$ decays at rate $1+\rho^j$. The other term is

$$\Re\!\left[C(1,\lambda,\lambda^2)e^{-(1+\lambda^j)s}\right]$$

at time $s$, for a complex launch coefficient $C$. It decays more slowly and is present unless launched on the real line. Since $\Im\lambda^2=-\rho\Im\lambda$, the frequency ratio survives even a change of scalar drag; passivity must then be checked again.

After factoring out the slower decay, write the turning term as $u\cos(\omega s)+v\sin(\omega s)$ with $\omega=|\Im\lambda^j|$. Its [normalized area](../recurrences/steps.md#can-two-turning-triples-give-a-stationary-area) is $Q_+$ for $j=1$ and $Q_-$ for $j=2$: the second run conjugates the complex amplitude in this convention. Both give the same squared amplitude shares $(\rho^{-3},\rho^{-4},\rho^{-5})$, **not** instantaneous energy fractions.

**Read before the signal dies.** Four equally spaced velocity vectors suffice in the ideal model if $X=[w_0,w_1,w_2]$ is invertible and $0<\omega\Delta<\pi$. The measured advance $[w_1,w_2,w_3]X^{-1}$ has one real multiplier $p$ and a pair $c\pm id$ with $d>0$. Read $\omega=\arg(c+id)/\Delta$. The difference $y_n=w_{n+1}-p w_n$ cancels the fast mode. Thus $y_0$ and $(y_1-cy_0)/d$ give the two quadratures up to common scale and phase, without entering $\rho$. A missing mode makes $X$ singular; inadequate timing, conditioning or signal above noise leaves the comparison unresolved.

### Can a moving frame tell time?

**Three independent motions can look stationary. Add one under the other force law and four snapshots can recover their spacing.** At each instant let the reader apply the same unknown invertible linear map $G_s$ to all four velocities. It may change freely between snapshots. Three launches forming a basis $X$ under the first law give $B_s=G_s e^{-A_1s}X$. The reader alone can make $B_s$ any basis. But express the fourth velocity, launched at $x$ under the second law, in that moving basis:

$$y(s)=B_s^{-1}G_s e^{-A_2s}x=X^{-1}e^{(T-T^2)s}x.$$

The reader cancels and the generators commute. Under the **same** law the fourth coordinate triple would be constant. Under different laws let $y_n=y(n\Delta)$. One relative step has determinant $e^{-2\Delta}$ since $\operatorname{tr}(T-T^2)=-2$. Hence

$$\frac{\det[y_1,y_2,y_3]}{\det[y_0,y_1,y_2]}=e^{-2\Delta}.$$

This gives the interval in the model's time units, assuming synchronized, equally spaced readings. A separate gain on the fourth motion multiplies the ratio by its final gain divided by its initial gain. The denominator needs both the real mode and the conjugate pair, with $(1+\rho)\Im\lambda\,\Delta$ not a multiple of $\pi$: in mode coordinates it is a Vandermonde determinant times the launch components, up to a basis factor.

With $X$ unknown, **three independent samples cannot suffice**. For any other nonaliased interval choose $X$ to map those samples to the first three relative states at that spacing. In rank $d$ the same argument takes $d+1$ samples when the relative step has a cyclic launch and the commuting generators have known nonzero trace difference. With $X$ calibrated, just two samples here suffice even at a phase alias: the ratio of the nonzero [cubic volumes](../recurrences/rulers.md#a-ruler-read-from-the-current-state) of $Xy$ is again $e^{-2\Delta}$, since the relative step commutes with $T$.

**Drop a mode, not the clock.** In calibrated coordinates $v=Xy$, put
$u=(1,\rho,\rho^2)$, $\ell=(1,\rho^2,\rho)$ and
$Pv=u(\ell\cdot v)/(\ell\cdot u)$. This is not an orthogonal projection.
Since $Tu=\rho u$ and $\ell^{\mathsf T}T=\rho\ell^{\mathsf T}$, both $P$
and $I-P$ commute with the relative flow. Split one mixed record at any
capture. Either nonzero part can keep time on its own:

- On the line, successive lengths have ratio $e^{-r\Delta}$, where
  $r=\rho^2-\rho=\rho^{-3}$.
- On the plane, successive triangle areas (origin and two consecutive
  tips) have ratio $e^{-(2-r)\Delta}$: subtract the line rate from the
  volume rate. This needs a resolved turn, not a multiple of a half-turn.

The interval survives, **not the full tip**. For general launches $p+u$
and $p-u$ with $p$ in the plane, even the entire plane record agrees.
Keep the signed axial coefficient at the split and decay it for the
elapsed time to restore the tip. Conversely, a line-only reader needs
the missing plane vector, including its phase. A vanished part tells
no time; a nearly vanished one can be lost in noise. With unknown $X$
the projector in locked coordinates is $X^{-1}PX$, not necessarily $P$.

**The arrow points the same way again. Did it move?** On the turning
plane, one full turn leaves a shorter arrow. Keep its scale and you can
distinguish one turn from two, or from no motion. The triangle test alone
cannot: at each of these spacings the tips line up with the origin.

With known $X$, read the [two factors of the cubic](#the-step-as-a-screw-about-the-growth-pole)
separately. Write $Y,Z$ for the real and spiral coordinates of $Xy$.
Since $T$ multiplies them by $\rho,\lambda$, the relative flow gives

$$Y'=e^{-r\Delta}Y,\qquad Z'=e^{-(2-r)\Delta/2}e^{i\omega\Delta}Z,
\qquad \omega=(1+\rho)\Im\lambda.$$

One turn takes $\Delta=2\pi/\omega$. Only the phase returns, not the
state. This is the flow of $T-T^2$, not a power $T^\Delta$.
For a nearly flat launch the product $-F=Y|Z|^2$ can be unresolved even
when one factor is clear.
Use the larger initial amplitude, then check **both** coordinates including
phase. This needs fixed probe gain: on the line, changing gain alone can
imitate the decay. Replay the [two-tip reader](../../../viz/src/scene/lab/ringdown.rs)
with `cargo test --locked --offline -p morph-viz --lib ringdown::tests::calibrated`.

**Fill a gap and predict one step further.** The green curve in the
locked view uses tips 0 and 2 only. Divide their measured time into
equal steps. For one such step $h$, fit a real quadratic $p$ to
$e^{h(t-t^2)}$ at the three roots of $t^3=t+1$. Fit the conjugate pair
with a line, then add a multiple of $t^2+\rho t+\rho^2-1$ to fit $\rho$
without changing the pair. The same $p(T)$ advances every tip, even on
the axis or plane. Tip 1 tests the interpolation, tip 3 the forecast.
Halfway through one turn the **plane component reverses**; any axial
component only shrinks. A rival law with twice the angular speed and
the same decay matches both endpoints but turns the plane component
all the way around by halfway. The known law selects the path.

An ordinary screen can lose even the next screen reading: two tips
differing by $(0,0,1)$ agree in $x,y$ but their relative derivatives
differ by $(-1,1,0)$. Replay both cases against the
[moving frame](../../../viz/docs/views.md#can-a-moving-frame-tell-time) with
`cargo test --locked --offline -p morph-viz --lib shedding_a_mode`.

### What if the fourth motion loses its scale?

**Five directions suffice when four full vectors used to be enough.** Suppose a receiver rescales the fourth channel independently at each snapshot. With arbitrary nonzero gains only the line through $y_n$ survives. The launch basis $X$ is still unknown. Require each four consecutive lines to form a projective frame: any three span the space. This is stronger than the volume test above.

Choose any nonzero representative $v_i$ of each line. Solve $v_3=\sum_{i=0}^2 a_i v_i$ and $v_4=\sum_{i=0}^2 b_i v_{i+1}$. All six coefficients are nonzero. Define

$$H v_i=(b_i/a_i)v_{i+1},\qquad C=H/\sqrt[3]{\det H}.$$

Then $Hv_3=v_4$. Every invertible map advancing the four lines agrees with $H$ up to one scalar: matching the fourth image fixes all three column gains up to that factor. Thus $C$ is independent even of the signs chosen for the representatives. **Four directions cannot suffice** in general: any ordered frame can be carried to any other by this same construction. A small change of spacing keeps the first four in general position, and changing $X$ can match them all again.

The raw step $X^{-1}e^{(T-T^2)\Delta}X$ preserves state–reader pairings with its inverse transpose, but its determinant $e^{-2\Delta}$ rules out preserving [Zorn multiplication](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes). The directions instead select exactly one product-preserving step on the marked split octonions: fix both diagonals and act by $C$ above and $C^{-\mathsf T}$ below. This uses the chosen product and marking; observing the lines alone does not establish an eight-dimensional system.

Where is the time if the determinant now reads one? The normalization multiplies the raw step by $e^{2\Delta/3}$. Its real eigenvalue is

$$p=e^{(\rho-\rho^2+2/3)\Delta}>1,$$

since $1<\rho<4/3$. The other two have modulus $p^{-1/2}$, so $\log p$ divided by the known rate gives the spacing. With $X$ calibrated and both modes present, **two** directions suffice: in the [mode coordinates](#the-step-as-a-screw-about-the-growth-pole) of $Xv_n$ the absolute axial-to-spiral ratio grows by $p^{3/2}$, independent of gain.

The [numerical replay](../../../examples/frame_rulers/demix/ringdown.rs) starts from the forces, not the modes. No device was measured. Run `cargo test --locked --offline --features experimental --example frame_rulers ringdown`.

### What survives when the spiral becomes two real modes?

Turn the [real charge dial](../../proofs/cubic.md) from plastic ($q=1$) to golden ($q=2$). The positive root $R$ of $x^3+bx-1$ with [drive](../pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q=-b$ stays simple. Put $t=x/R$ and $h=R^{-3}$: the normalized law factors as $(t-1)(t^2+t+h)$. The other two roots are conjugate, coincident, or real according as $1-4h$ is negative, zero, or positive. They meet at $t=-1/2$ when $R^3=4$, hence $q^3=27/4$, strictly between the two stations. It is two *readings* that merge, not two dimensions of the cubic state.

**How much rotation does the stretch specify?** Write the two nonreal roots of the original cubic as $r e^{\pm i\theta}$. Their product with $R$ is one and their sum is $-R$, so $r=R^{-1/2}$ and $\cos\theta=-R^{3/2}/2$. In this family the axial stretch fixes the unsigned turn, not its handedness. Dividing the side action by $r$ leaves a rotation in its complex coordinate. At $q=0$ the stretch is already one and the turn is $120^\circ$; stretch is not needed to generate rotation. At collision the angle tends to $\pi$, but removing the scalar modulus then leaves a shear as well as a sign (the derivative tick below). A [quartic Salem clock](../../research/phase/salem/ladders.md) balances stretch differently: its roots are $s,1/s,e^{\pm i\theta}$. At fixed trace $A$, $2\cos\theta=A-s-1/s$; its rotating pair already has radius one. Neither trace identity asserts that general rotations come from growth.

Represent that state by its polynomial $P(t)=a+bt+ct^2$ modulo the normalized law. Keep the positive-root reading $S=P(1)$ and the linear remainder $U+Vt$ modulo $t^2+t+h$, so $U=a-hc$ and $V=b-c$. These three real numbers recover the original coefficients on **both sides and at the collision**:

$$c=(S-U-V)/(2+h),\qquad a=U+hc,\qquad b=V+c.$$

The denominator is the quadratic evaluated at the *separate* root $1$, not the gap between the two merging roots. At fixed charge, multiplication by $t$ sends $(S,U,V)$ to $(S,-hV,U-V)$; the original $x$ tick multiplies this result by $R$. This is a smooth change of real coordinates, not a smaller state space, an integer packing, or a change to the scalar scale selector.

Changing charge also changes this chart. To retain a polynomial in the original variable $x$, substitute $x=Rt$ in it again at the new charge before reading the remainder. Holding the old three readings fixed instead generally transports a different polynomial.

For distinct side roots $t_+,t_-$ the saved $V$ equals $(P(t_+)-P(t_-))/(t_+-t_-)$. At the double root $m=-1/2$ it is $P'(m)$, the derivative in **spectral coordinate** at fixed polynomial, not a derivative with respect to charge. The pair $(P(m),V)$ ticks to $(mP(m),P(m)+mV)$ by the product rule. Keeping only the two distinct values $P(1),P(m)$ loses a whole direction: $P=(t-1)(t-m)$ and zero have the same readings at every subsequent tick, but their slopes at $m$ differ by $m-1$. A past slope can restore the state; waiting for more readings at the same roots cannot. Exact replay: `cargo test --locked --offline --features experimental --example frame_rulers side_root_collision`.

**Golden splits at integer ticks, but align the ticks before adding.** For the golden cubic, $A=E^2-E-1$ vanishes on Fibonacci histories and acts as 1 on the alternator ($E=-1$). Thus $As$ and $(1-A)s$ are its two components **at the original tick**. The shorter filter $E+1$ also kills the alternator, but on Fibonacci histories $E+1=E^2$: it reads that component **two ticks ahead**. For the seed $(1,0,0)$ the aligned Fibonacci and alternating histories begin $(2,-1,1,0,1,1)$ and $(-1,1,-1,1,-1,1)$; their sum begins $(1,0,0,1,0,2)$. Directly adding the two unaligned filter outputs would give $1+(-1)=0$ at tick zero, not 1. [Reversible clock filters](../recurrences/steps.md#reversible-clock-filters)

**One plastic split bit can select the golden alternator.** Let \(t=1/\rho\). The two legal plastic splits have \(t^2+t^3=t+t^5=1\). Interpret the exponents as transit delays on one declared tick, and launch the two unit arrivals together. With \(z\) denoting one delay, the received input word is either \(S=z^2+z^3\) or \(L=z+z^5\). Equal weight at \(t\) does not make the two full arrival histories equal.

Start a forward golden cubic receiver from zero, with \(y_n=2y_{n-2}+y_{n-3}+u_n\) for input \(u_n\). Its transfer denominator is \(1-2z^2-z^3=(1+z)(1-z-z^2)\). The fixed causal tap \(r_n=y_n-y_{n-1}-y_{n-2}\) cancels the Fibonacci factor. For any finite input \(U(z)\) it leaves \(U(z)/(1+z)\), so after all arrivals the read is \((-1)^n U(-1)\). Opposite arrival parities cancel; equal arrival parities add. The short read is \(z^2\), a single pulse at tick 2. The long read starts \(+1,-1,+1,-1,+2,-2,\ldots\) at tick 1, reaching the permanent amplitude 2 at tick 5. An extra odd transit delay reverses the late phase; an even one preserves it.

The bit selects whether the existing \(-1\) mode is excited; it does not change the receiver's stability or generate randomness. No release timer follows the launch. This bounded mode is neither the raw receiver's growing Fibonacci component nor the [six-tick mode of the long parent](../../research/phase/salem/ladders.md#what-does-degree-seven-add-to-the-sign-clock). Replay `cargo test --locked --offline --features experimental --example frame_rulers golden_split_bit` for the causal cubic, the tap, both delay parities, and the no-input control.

**Can the sign tap run a second reader?** On one physical clock, let
$r_n=u_n-r_{n-1}$ and $g_n=y_n-r_n$. The complementary channel obeys
$g_n=g_{n-1}+g_{n-2}+u_{n-1}$. Thus both channels can advance independently
with the current and previous inputs, and $g_n+r_n=y_n$ at the original tick.
On retirement, recover $y_{n-1}=g_{n-1}+u_n-r_n$ and
$y_{n-2}=g_n-y_{n-1}$: no discarded delay has to be guessed.

Run `cargo test --locked --offline --features experimental --example frame_rulers parity_center -- --nocapture`.
A nonzero completed tap opens the split; zero or a missing receipt retires it.
A positive receipt requests a separate payload **one tick later**. The
application sets its deadlines independently of the receiver; each arm has
one read slot and one outstanding request at most. A request in flight is
settled even if the reader retires. The comparison includes no extra reader,
an always-open reader, an ordinary period-two counter and a read after each
arrival. It reports unit arrivals, polls, checks, split updates, paid reads
and missed deadlines separately; these are not CPU timings.

One long launch services every even deadline from tick four, but so does
the counter without observing the side tap. Move the deadlines to odd ticks
and the tap misses every one. A second long launch seven ticks after the
first cancels the sign tail. No launch cannot start the reader, and identical
merged arrivals cannot identify the launch calendar. The clock is selected
by forcing and useful only relative to a target, not a new autonomous law.

**Carrier limit.** The implemented [rank-nine star](../ladder/star.md#which-higher-rank-can-carry-the-rank-eight-clock-unchanged)
has law $(x-1)^2\Phi_2\Phi_3\Phi_5$. Its $\Phi_2=x+1$ sector can carry
an unforced alternating amplitude, but its hub is blind to the alternating
seed. Moreover $x^2-x-1$ is not a factor: no invariant subspace or quotient
on this same tick carries the full autonomous golden cubic. Porting only
the sign and claiming to reconstruct the original growth channel is not
a valid embedding.

**Which factor survives a finite drive?** Start from rest, with a fixed
linear update $A$, one input port $b$, and time-invariant linear readout.
Measure the port's unit-impulse response first: a factor hidden from that
input or output cannot be identified this way. If its minimal forward law
is $p$, a drive $u_0,\ldots,u_d$ leaves the state $V(A)b$ at the last
arrival, where $V(x)=\sum_j u_j x^{d-j}$. The subsequent readout has
minimal law $p/\gcd(p,V)$: $h$ annihilates that tail exactly when $p$
divides $hV$. Do not divide the chronological delay polynomial
$U(z)=\sum_j u_jz^j$ by a forward factor without reversing it first.

For a factor $g^m$, each exact division of $V$ by $g$ removes one copy,
up to $m$. Two adjacent unit impulses therefore erase a simple
alternator but leave an alternator from a doubled $(x+1)^2$ block.
A surviving factor is fading if all its roots are strictly inside the
unit circle, and persistent if any root has modulus at least one; a
fading response need not be zero. These are classifications of the
observable rational factor, not a count of sources.

Run `cargo test --locked --offline --features experimental --example stream_closure impulse_factors`.
The exact tests compare the predicted factor cancellations with the
observed tail law for a native golden receiver, its parity tap, a doubled
alternator and a scalar half-step. The signed train $(1,-1,-1)$ cancels
the growing Fibonacci factor without cancelling parity; two adjacent
unit impulses do the reverse for a simple alternator. These tests
use specified linear factors and the irreducible Fibonacci quadratic,
not a general root classifier or source reconstruction.

**Changing the reference clock without moving a deadline.** On the isolated
Fibonacci component let $A(x,y)=(y,x+y)$, $H(x,y)=(y,x)$ and let one
new tick take two old ticks. Its update $B(a,b)=(2a+b,a+b)$ satisfies
$HA^2=BH$. Compare the first old coordinate with the **second** new
coordinate at the same stamped event. This is a supplied change of time
scale and coordinates, not a learned period or a change to the plastic law.
With a known common epoch, predictions agree at every rendezvous. A value
already issued for an odd physical tick remains due there; the coarse
clock cannot issue a new prediction for that tick by rounding it up.

Run `cargo test --locked --offline --features experimental --example frame_rulers handoff -- --nocapture`.
The replay changes to the coarse clock at physical tick 2 and back at 6,
settling five forecasts once at their original targets. It refuses a wrong
update, mismatched output coordinate or unmarked rendezvous. Without an
epoch, the same two native readings can place native zero at physical tick
0 or 1, with different predictions for physical tick 4. Agreement between
unmarked readouts is not a calibration.

**How soon can a side meter recover each marked choice?** Suppose the receiver starts at zero and the launch ticks are known, with at most one unit launch at each mark. With extra transit delay \(p\), short and long give identical readings through tick \(s+p\) for a launch at \(s\). At \(s+p+1\) the short word contributes zero and the long word contributes one. Subtract the exact response of previously decoded launches; later launches cannot contribute yet. The nearer prediction is correct if the absolute error on this **residual meter** is strictly below half a unit. By induction this reads every mark through \(t-p-1\) by tick \(t\), even with overlapping arrivals. It uses no earlier noisy sample as an exact state. This is the first time the choice can be *read*, not the time it was made.

**Waiting longer cannot always settle a half-unit tie.** Compare two consecutive short launches with two consecutive long ones. Their full residual difference is \(z^p(1+z)(L-S)/(1+z)=z^p(z-z^2-z^3+z^5)\) when the first launch is at zero. It peaks at one in absolute value and vanishes after tick \(p+5\), including throughout the unforced tail. The pointwise midpoint fits both complete records at closed error \(1/2\). This is a worst-case limit for calendars allowing adjacent launches, not a noise bound for raw cubic measurements. Replay `cargo test --locked --offline --features experimental --example frame_rulers marked_returns`.

**What if the launch ticks are unknown?** Let \(A,B\) count short and long launches by tick. The merged tape \(U=SA+LB\) has unit arrivals at ticks \(2,3,6,7\) both for shorts at \(0,4\) and for longs at \(1,2\). The downstream receiver starts from the same state and sees the same input forever, including its unforced tail. One launch cannot give a distinct history with the same tape: its arrival gap (one or four) names the branch, and the first arrival then fixes its tick. The full integer ambiguity is
\[
(\Delta A,\Delta B)=\big((1+z^4)Q,-z(1+z)Q\big),\qquad Q\in\mathbb Z[z].
\]
Indeed, cancel the common \(z\) in \(S\Delta A+L\Delta B=0\). Neither \(z\) nor \(1+z\) divides \(1+z^4\), so the coprime factors divide the opposite differences in \(\mathbb Z[z]\). Conversely every such change cancels, but only changes that leave both launch counts nonnegative give legal alternatives.

**One extra wire, not a better downstream meter.** Record the faster child of each launch before the two paths merge: \(V=z^2A+zB\). The colliding histories above have fast arrivals at \(2,6\) versus \(2,3\). The fast wire alone also loses information: one short at \(t\) and one long at \(t+1\) both hit it at \(t+2\). Together the tapes give
\[
U-(1+z^4)V=z^3(1-z^3)A,\qquad zB=V-z^2A.
\]
Starting from zero prehistory, recover each short count from the first difference at tick \(t+3\) plus the short count at \(t-3\); then subtract its fast arrivals to recover the long counts. Check the low coefficients, nonnegativity and zero tails: a formal solution need not be a finite launch train. A common delay translates both recovered trains, so absolute launch time needs a calibrated path to the launch clock. This inverse assumes complete exact tapes and a known relative delay. Replay `cargo test --locked --offline --features experimental --example frame_rulers unmarked_returns`: among all \(2^{14}\) binary train pairs on seven ticks, 2,400 distinct merged tapes admit multiple histories; none of the paired tapes do.

**Aligning two intact records.** With the same tick period but independent clock zeros, the earliest occupied tick in each tape is the same physical arrival. Every slow child has an earlier fast sibling, and nonnegative arrivals cannot cancel. Subtract the first merged timestamp from the first fast timestamp; this gives the offset to subtract from all fast timestamps. Start the inverse two ticks before the common first arrival so neither kind of launch is lost. Both empty tapes give no offset; one empty tape or a nonclosing inverse is rejected. This recovers launch trains only up to common translation.

Completeness is a premise, not a result of the inverse. With shorts at 0 and 4 and zero true offset, drop merged arrivals at 2 and 3 and keep only fast arrival 2. The proposed offset is now −4, and the aligned tapes close as one short. No check on those two retained tapes can distinguish that case from a complete single-launch record with offset −4. The replay `cargo test --locked --offline --features experimental --example frame_rulers relative_epoch` compares this false fit with a one-tap missed onset that does not close.

**Did phase choose the branch, or did the pulse arrive late?** Keep an independent launch record `(branch, tick)`. Before opening it, predict three quantities: branch, launch tick and elapsed ticks to the first nonzero tap. In the forced calibration, both preparations have plastic value one. The announced rule predicts long for positive phase and short for negative; the phase-blind comparison always guesses short. Across four balanced preparations the predictions score **4 versus 2** correct branches; both get all four launch ticks right. This measures a deliberately prepared association, not a cause of the choice. Delaying a short launch by one tick gives the *same entire tap trace* as adding one tick of transit to an on-time short launch. Only the former changes the launch record. A record stopped before the pulse cannot score latency. Replay `cargo test --locked --offline --features experimental --example frame_rulers golden_split`.

**Can a second run at doubled transit replace the launch log?** Repeat the same unknown launch trains, short counts \(A\) and long counts \(B\) in emitter ticks, from the same epoch in two prepared runs through one merged port. The first run reads \(U=SA+LB\). The second doubles every transit, to \((4,6)\) and \((2,10)\), and reads \(W=S(z^2)A+L(z^2)B\). Over \(\mathbb Z[z]\), Cramer's rule gives \(\Delta A=L(z^2)U-LW\) and \(\Delta B=SW-S(z^2)U\), where

$$\Delta=S\,L(z^2)-L\,S(z^2)=z^4(1-z^3-z^5-z^7+z^8+z^9).$$

Its lowest coefficient is \(+1\) at delay four, so causal long division stays in the integers and finite trains leave no remainder. A record pair that leaves a remainder, or whose quotient has a negative count, is refused. Two shorts at 0 and 4 and two longs at 1 and 2 give the same whole first record, \(z^2+z^3+z^6+z^7\). Their second records differ: \(z^4+z^6+z^8+z^{10}\) against \(z^3+z^4+z^{11}+z^{12}\). From independently routed events, the inverse recovers every pair of 0/1 trains on ticks 0–5 exactly. The first record alone takes only 3584 distinct values on those 4096 pairs. Three changes give no second equation: equal speeds (\(\Delta=0\)), delaying only the receiver (which multiplies both branch words by \(z^d\)), and reindexing the whole experiment including the launches (which reads \(U(z^2)\)).

The premise is that the launches repeat. Suppose the first run launched the two shorts and the second the two longs. The inverse then returns the two longs and reproduces both records, so a successful fit does not certify repeatability. Adding a short at tick 1 to the second run leaves a remainder. The pair \(U=z^2+z^6+z^8+z^9\), \(W=z^6+z^8+2z^{10}\) divides exactly but needs a negative long count; both are refused. Physically, the doubled transit must be imposed independently of the source with a shared epoch. Nothing here claims that the native plastic clock can double its own delays. A second tap in the same run is a different measurement: it reads a simultaneous record, not a repeated one. Replay `cargo test --locked --offline --features experimental --example frame_rulers two_speed`.

**What changes if the split listens to the return?** In a separate model, one enable starts a single packet. Process its returning pulse before choosing again: at the last arrival a contact chooses long iff the current neutral read is positive, otherwise short. Starting at read \(a\), short completes at tick 3 with \(-a\); long completes at tick 5 with \(2-a\). This follows by iterating \(r_n=u_n-r_{n-1}\) over the two pulse words. From +1 the model sends long forever. From −1 it sends short once, reaches +1 and then sends long forever.

From +1, leave the first long packet alone but hold its completion contact for one extra tick. Its pulses still arrive at ticks 1 and 5. The read at 5 is +1, but at 6, with no new arrival, it is −1: the next launch changes from **long at 5** to **short at 6**. Cutting the contact instead gives no second launch. With the branch fixed long the late contact produces **long at 6**; replaying the original schedule produces **long at 5** regardless of the contact delay. Thus the same undisturbed record is consistent with three mechanisms. The controlled difference comes from the stipulated feedback connection, not from plastic equality or the golden clock in isolation. No random choices or hardware are involved. Replay `cargo test --locked --offline --features experimental --example frame_rulers golden_split`.

**Flip the returned phase without changing the route.** At the first completion, compare unity gain on the selector's phase input (the same-route sham) with gain −1. Keep the receiver, contact tick, first packet and both branch transits fixed. With seeds \(1,3,-3\) the second launch changes respectively long→short at tick 5, short→long at tick 5, and long→short at tick 3. The launch marker reads before any child of that launch can arrive. A fixed branch and a replay of the preloaded schedule ignore the gain. For seed 1, delaying only the preloaded second packet's output read by one tick also gives a first arrival at tick 7; the marker still reads long, not short. This is an ambiguity at the first-arrival deadline, not an equality of the complete taps.

The model marker uses centers \(+1\) (long) and \(-1\) (short). With error bounded by \(3/4\), both centers remain distinguishable; call a change only if both readings admit exactly one label. A missing label, or the zero midpoint at error \(1\), gives no decision. The replay gets six changed pairs and zero false changes over both extreme errors and all three seeds, with separately scored sham, fixed and replay pairs. This calibrates the simulated control, not a physical actuator. Replay `cargo test --locked --offline --features experimental --example frame_rulers split_return`.

**Which part of the structure comes from the impulse?** Run
`cargo run --locked --offline --features experimental --example frame_rulers -- --impulse-structure`.
Compare two registered receivers of the same signed arrivals: a direct
read $r_n=u_n$, and the cubic's tap $r_n=u_n-r_{n-1}$. Both see a marked
short launch at zero from rest. Their measurements agree through tick 2.
At tick 3 the direct read is 1 and the tap is 0. This identifies the
coefficient of $r_{n-1}$ **within those two candidates**; silence alone
never identifies it. The receiver is frozen after calibration. Its first
new prediction is for tick 4. Only past output and launches announced
before the target can enter an input-conditional forecast.

The challenge moves the launch, leaves a pause, changes its sign, or
cancels the late alternator with two opposite launch parities. A long
launch at tick 3 gives unit arrivals at 4 and 8; its unforced tap is
$2(-1)^n$ after tick 8. Negate the launch and the tail changes sign.
Send the same drive through the direct receiver and the tail disappears.
The report separates errors on arrival and quiet ticks and gives nonzero
tail ticks **within the observed window**; indefinite persistence follows
from the registered homogeneous law $r_n=-r_{n-1}$, not from fitting a
finite run. The direct receiver's unforced read is zero.

The contact intervention keeps the same nonzero initial phase in all arms.
An undisturbed feedback loop and its recorded open-loop launches agree on
every output. Cut the contact at the first return: only the feedback loop
loses its next launch. The old schedule still sends it. A nonzero free
tail does not mean that launches continue. Conversely, forecasting a tap
from visible launch marks does not identify who chose those launches.

**Is the sign mode a useful review clock?** Four things must be kept apart:

- **Raw state.** \(y_n=2y_{n-2}+y_{n-3}+u_n\) grows along its Fibonacci factor. No policy below reads it.
- **Causal tap.** \(r_n=y_n-y_{n-1}-y_{n-2}=u_n-r_{n-1}\) is \(U/(1+z)\). After the last arrival it reads \((-1)^nU(-1)\).
- **Exact split identity.** \(t^2+t^3=t+t^5=1\) at \(t=1/\rho\) follows from \(x^5-x^4-1=(x^2-x+1)(x^3-x-1)\). It fixes equal discounted value, not arrival ticks.
- **Timing assumptions.** One declared tick steps the emitter, the routes, the receiver and the reviewer. Transits are whole ticks and reads are exact. This is a model, not a hardware result.

The emitter stamps the obligation, not the tap: each long launch's second child needs a reviewer armed on its arrival tick. At the end of tick \(n\) each policy decides whether to arm \(n+1\) from reads through \(n\). The bill is 1 per armed tick, 8 per missed review, 2 per launch made only to excite a receiver, and 1 per receiver reset. Seven policies are compared:

- never arm;
- arm every tick;
- a period-two timer whose phase is calibrated on longs launched at 0, 4 and 8;
- a private receiver excited by one extra long launch;
- the tap-gated rule, which arms \(n+1\) when \(r_n<0\), since the next read is then positive whatever arrives;
- the tap-gated rule with the receiver zeroed after an arrival on an armed tick; the reset sees that arrival as \(r_n+r_{n-1}\), not through a second wire;
- a contact countdown, which reads arrivals directly and arms three ticks after a first child with no second child on the next tick.

Five held-out trains are scored over 32 ticks: isolated launches, the same launches with one tick of extra transit, overlapping launches, a cancelling pair of longs one tick apart, and a long whose late child is cut. Every policy that reads gets one integer per tick, the tap or the arrival count, and all policies see the same launches. Run `cargo run --locked --offline --release --features experimental --example frame_rulers -- --split-clock`.

The tap carries the late phase. It served every review on the isolated, odd-transit and overlapping trains; the calibrated timer missed both reviews after the odd transit. That is its whole gain. Otherwise it behaves as a parity counter stepped by the base tick: once a long launch excites it, it arms every second tick until an opposite-parity arrival cancels it. That costs 12 or 13 idle checks per train.

| Policy | Reviews served (of 10) | Idle checks | Polls | Free-read bill | Bill at 1 per poll |
|---|---:|---:|---:|---:|---:|
| Never arm | 0 | 0 | 0 | 80 | 80 |
| Tap-gated | 7 | 49 | 155 | 80 | 235 |
| Contact countdown | 8 | 1 | 155 | 25 | 180 |

The tap-gated rule ties never arming only when acquisition is free.
Polling costs are charged on each decision tick, armed or not. The
fixed timer and the no-read policies buy no observation. The tariff
changes the bill, not the decisions or deadlines. The other variants:

- **Private launch.** Exciting a private receiver with an extra launch re-creates the calibrated timer at extra cost. Real arrivals then move its phase, and it missed one review after the odd transit.
- **Reset on contact.** Zeroing the receiver on contact cut the idle checks on isolated launches to 2. On the overlapping train it mistook a short child for the completion and missed two reviews.

The alternator never changes the base period; it only selects a phase.

The cancelling pair, longs at 5 and 6, leaves the same tape as shorts at 4 and 8. So no policy reading this port alone can tell whether reviews are due at 10 and 11. The tap reads zero after tick 10, and both the tap-gated rule and the countdown miss both reviews. Only arming every tick serves them, at 29 idle checks; the extra fast-child wire above separates the two histories.

When a long's late child is cut, no uncut launch history fits the tape. The tap stays latched until the next long's first child, of opposite parity, cancels it at tick 12. It then misses the review at 16 and latches again, so it is still off schedule at the end. The countdown pays one idle check at tick 5 and is back on schedule from tick 6.

The feedback, contact-delay, contact-cut, phase-flip and schedule-replay controls above already separate selection from timing, and are not re-run here. The arrival countdown serves more of these obligations with fewer checks and the same number of polls. A tap can track a recurring obligation after excitation, but here neither reading policy beats never arming in the one-unit poll bill. Replay `cargo test --locked --offline --features experimental --example frame_rulers split_clock`.

**Can a growing sign mode retain one classical bit?** Take two copies of the sign mode with same-tick additive copy \(c=1/2\). Before clipping, the update is \((x,y)\mapsto(-x+cy,-y+cx)\). The sum contracts by \(1-c\) in magnitude, while the difference reverses sign and grows by \(1+c=3/2>\rho\). Clip both outputs independently to \([-A,A]\). Because the clip \(C\) is odd and nonexpansive, \(|C(u)+C(v)|=|C(u)-C(-v)|\le|u+v|\); any periodic orbit must therefore have zero sum. On that line \(y=-x\), the magnitude updates by \(m\mapsto\min(A,3m/2)\) each tick. Every nonzero antisymmetric seed reaches saturation in finitely many ticks. There is one alternating orbit, with exactly two stable phase labels **relative to a marked tick**. The origin stays put if exactly prepared, but is unstable to an arbitrarily small difference; no other periodic phase is possible.

At an even marked tick with \((x,y)=(A,-A)\), add a differential pulse \((-p,p)\) **before** the next update. Its remaining amplitude is \(A-p\): \(p<A\) retains the phase, \(p=A\) clears to the unstable origin, and \(p>A\) flips the phase. The opposite starting phase has the sign-reversed pulse. There is no smallest real flip, only an infimum \(A\). On a quarter-unit grid the minimum at \(A=1/2,1,2\) is respectively \(3/4,5/4,9/4\). The replay uses 128 signed seeds per clip, both original phases, and the grid points just below, at and above the threshold. Run `cargo test --locked --offline --features experimental --example frame_rulers clipped_copy_phase_and_minimum_grid_pulse`.

A uniform fractional loss \(\gamma\) before clipping replaces \(1+c\) by \((1-\gamma)(1+c)\). Requiring that raw gain to exceed the plastic total's per-tick growth gives \(c>\rho/(1-\gamma)-1\); requiring saturation from arbitrarily small antisymmetric seeds only needs gain greater than one. Post-clip tap values no longer grow. This elementary limiter is separate from the [driven cubic reset](../../research/phase/pump/reset.md). The two clock-referenced phase choices resemble [Goto's parametron](https://ethw-images.s3.us-east-va.perf.cloud.ovh.us/ethw/3/33/Goto_IRE4708.pdf), a different physical mechanism. Here the simulated state can be read and copied without altering the update; the labels are a classical bit, not a qubit or evidence of a device.

**A fixed side tap can hide a mode without erasing it.** Receiving delayed copies with gains \(h_j\) gives \(H(z)=\sum_j h_j z^j\); after the arrivals reach all paths, a prepared \(\lambda^n\) component is multiplied by \(H(1/\lambda)\). No single nonzero tap erases a mode. Nonnegative gains cannot erase the growing \(\phi\) component because \(H(1/\phi)>0\), but they erase the alternator exactly when the even and odd gain sums agree. Thus \(1+z\) cancels the sign read while \(1+z^2\) doubles it; neither stops growth. The integer signed tap \(G=1-z-z^2\) keeps the sign read only, and the full law \((1+z)G=1-2z^2-z^3\) recovers just the finite arrival word. The direct tap still sees the unmodified cubic trajectory.

Two integer-weight paths with distinct delays cannot cancel a nonzero growing component: that would make \(\phi^k\) rational for their positive gap \(k\), whereas its conjugate \((-1/\phi)^k\) differs in magnitude. Three nonzero signed taps suffice, as \(G\) shows. This minimum is for integer gains, not arbitrary real gains or path lengths. The `golden_split_bit` replay compares these fixed taps on the same trajectory; cancellation is an observation, not an intervention on the receiver.

**When does a partner's delayed copy let a hidden mode outgrow plastic?** Two holders carry the same unit mode $\zeta$ ($|\zeta|=1$; $\zeta=-1$ is the sign mode). Each adds $c\ge0$ times the other's value from $d$ ticks earlier: $x_{t+1}=\zeta x_t+c\,y_{t-d}$ and symmetrically for $y$. The sum and difference decouple, with laws $\lambda^d(\lambda-\zeta)=c$ and $\lambda^d(\lambda-\zeta)=-c$. The copy outgrows the plastic total when either law has a root of modulus at least $\rho$. On $|\lambda|=R\ge\rho$, $|\lambda^d(\lambda-\zeta)|\ge R^d(R-1)\ge\rho^d(\rho-1)=\rho^{d-4}$, with equality only at $\lambda=\rho\zeta$. Below $c=\rho^{d-4}$ no mode outgrows plastic at any delay. At $\lambda=\rho\zeta$ the left side is $\rho^{d-4}\zeta^{d+1}$, which is real exactly when $\zeta^{d+1}=\pm1$. Then the threshold is $\rho^{d-4}$, and the sum grows for $+1$ and the difference for $-1$. Otherwise the threshold is strictly larger.

For the sign mode $\zeta^{d+1}=(-1)^{d+1}$ is always real, so the threshold is $\rho^{d-4}$ at every delay. The difference grows after an even delay and the sum after an odd one. Above the threshold a negative root $-r$ with $r^d(r-1)=c$ exceeds $\rho$, so the transition is sharp and the growing combination flips sign each tick. Against any growth $R>1$ the bound is $R^d(R-1)$. It is a pure power of $R$ whenever $R^{m+1}=R^m+1$: golden ($m=1$), supergolden ($m=2$) and plastic ($m=4$). Plastic qualifies because $x^5-x^4-1=(x^2-x+1)(x^3-x-1)$, the identity that gives the long route $z+z^5$ value one at $1/\rho$. Each tick of delay multiplies the required copy by $\rho$, so a four-tick delay needs a full copy and longer delays need more. Turning modes start higher: without delay the threshold is $-|\cos\theta|+\sqrt{\cos^2\theta+\rho^2-1}$, giving 0.378159 for the ten-turn ($\theta=\pi/5$), 0.502436 for the sixth-turn and 0.868837 for the quarter-turn. A delay with $(d+1)\theta$ a multiple of $\pi$ lines the mode up with the copy and lowers the price to $\rho^{d-4}$. That happens at $d=4,9$ for the ten-turn, $d=2,5,8,11$ for the sixth-turn and every odd $d$ for the quarter-turn. Through $d=12$ the other delays cost between 1.2% and 168% more. This is a linear two-register model. A growing combination shows only if the start excites it and the chosen reading sees it. The replay bisects each threshold with a Schur–Cohn disk test, independent of this argument, through $d=12$: `cargo test --locked --offline --features experimental --example frame_rulers delayed_copy`.

**GA card · the projected step is a rotor times a dilator.** For $y\ne0$, project from the origin to the screen $w=z/y$. The pole is its centre; states in the plane $y=0$ have no finite screen coordinate. Each tick multiplies $w$ by $\lambda/\rho$; the screen radii from $(1,0,0)$ run $1.525,1.000,0.656,0.430,\dots$. The multiplier has modulus $\rho^{-3/2}\approx0.6559$ and angle $\theta=\arg\lambda$. This turn is an irrational fraction of a full turn: otherwise $\lambda^m=\bar\lambda^m$ for some $m>0$, so $\rho^m$ has fewer than three distinct conjugates. Its degree divides three and must therefore be one, yet the rational algebraic units are $\pm1$ and $\rho^m>1$.

On screen vectors the similarity acts by right multiplication by $\rho^{-3/2}e^{\theta e_1e_2}$. In conformal GA it is a rotor composed with a dilator about the same centre. This describes directions, not the original clock: proportional states have the same screen point, so neither the axial scale nor a unique integer seed survives. Stretching alone would not rule out an indefinite metric; here it is the [absence of reciprocal eigenvalue pairs](../recurrences/rulers.md#which-clock-steps-are-versors) that rules out a nonzero fixed quadratic form. [Pole witness](../../../examples/frame_rulers/symmetry.rs)

**To split a chord, keep the original scale.** Tick five bisects the segment from tick zero to tick seven in the spiral coordinate $z$. On the screen $z/y$ it lies about 88% of the way along instead. [Which fractions survive a change of reading?](../../research/phase/trading-places.md#does-the-midpoint-return)

## Which pulse histories agree even when the weight is detuned?

For arrivals \(u_n\) on integer ticks, \(U(z)=\sum_n u_n z^n\) reads discounted mass at \(z=t=1/\rho\), total count at \(1\), and even minus odd count at \(-1\). A delay of \(k\) multiplies by \(z^k\); parallel arrivals add. Short and long routes \(S=z^2+z^3,\ L=z+z^5\) satisfy \(S(t)=L(t)=1\). Their difference is \(L-S=z(1-z)D\), where \(D=1-z^2-z^3\).

On a common launch schedule let \(Q_k\) be the excess of long choices in the first history at tick \(k\) (the second uses short for those launches). Then \(\Delta=U_A-U_B=(L-S)Q\). Since \(D\) is an irreducible cubic over the rationals (no rational root) with a simple root at \(t\), matching the value and the first \(m-1\) derivatives at \(t\) is equivalent to \(D^{m-1}\mid Q\) for \(m\ge1\). For distinct histories of branch **counts**, translate the first differing launch to zero. The last differing launch must be at least \(3(m-1)\) ticks later. At that shortest span \(Q=cD^{m-1}\) for a nonzero integer \(c\); implement each coefficient by swapping that many choices at its tick. With \(c=1\) this takes \(\sum_k |Q_k|\) differing launches per history, with simultaneous unit launches allowed. The parity difference remains \(-2\) since \(D(-1)=1\). This is a bound for these routes and integer counts, not for arbitrary real gains.

For parity difference \(-2\) at that shortest span, the minimum number of differing launches per schedule is \(K_n=\sum_k|[z^k]D^n|\), \(n=m-1\): cancel opposite choices at the same tick before counting launches. For example \(K_3=25\), not \(3^3=27\). Its exponential rate is \(M=\max_{|z|=1}|D(z)|\), since the triangle inequality and then Cauchy–Schwarz with Parseval give \(M^n\le K_n\le\sqrt{3n+1}\,M^n\). With \(x=\cos\theta\), \(|D(e^{i\theta})|^2=5+8x-4x^2-8x^3\), maximized on \([-1,1]\) at \(x=(\sqrt{13}-1)/6\); thus \(K_n^{1/n}\to M\approx2.658\). This prices the shortest schedule, not every possible longer one.

**Six arrivals suffice to match the slope.** Launch at ticks \(0,2,3\). Choose long–short–short for \(A\), short–long–long for \(B\). The arrival lists, including multiplicities, are \((1,4,5,5,5,6)\) and \((2,3,3,4,7,8)\). Thus
$$
A=L+S^2,\quad B=S+SL,\quad
\Delta=z(1-z)D^2,\quad \Delta(t)=\Delta'(t)=0,\quad
\Delta''(t)=2t(1-t)(2t+3t^2)^2>0 .
$$
Both values are 2, yet \(A(-1)=-2,\ B(-1)=0\). Iterating \((A,B)\mapsto(A+SB,B+SA)\) multiplies their difference by \(D\) with no negative arrivals. The derivative operator has a familiar use outside timing: for dated payments discounted at continuous rate \(r\), \(z=e^{-r}\) and a rate sensitivity is \(-z\,d/dz\). These schedules therefore match present value and first rate sensitivity at \(r=\log\rho\), not convexity. A cash-flow sum and a pulse sum share an operator, not a physical mechanism.

**GA card · one tick of the meter.** For probe Bloch vector \(v\) and unit measurement axis \(e_3\), conjugation \(v\mapsto e_3ve_3\) is a half-turn about \(e_3\). Write \(v_\parallel=(v+e_3ve_3)/2,\ v_\perp=(v-e_3ve_3)/2\). The one-tick channel is
$$
M_z(v)=v_\parallel+zv_\perp
=\tfrac{1+z}{2}v+\tfrac{1-z}{2}e_3ve_3,\qquad
M_zM_w=M_{zw}\quad(-1\le z,w\le1).
$$
At \(z=1\) it is identity, at \(-1\) a half-turn, at zero a projection. For \(0<|z|<1\) it contracts the transverse plane: algebraically invertible, but its inverse is not a physical qubit channel. It is not a rotor on the probe alone. A probe initially along \(e_1\) returns an \(X\) expectation of \(z^n\) after \(n\) ticks.

**Possible two-qubit experiment (not run).** Use a probe, an environment qubit with reset, and a controlled \(R_y\) gate (or its calibrated decomposition). For each shot pick one of the six entries in the blinded arrival list, keeping repeats. For its tick \(n\), use the following circuit; do not program a rotation calculated from the final tape sum.

```text
prepare probe |+> and environment |0>
repeat n times:
    controlled-Ry(2 arccos z), probe controls environment
    reset environment to |0> without selecting its outcome
H on probe; measure probe in Z (0 scores +1, 1 scores −1)
```

The two conditional environment states have overlap \(z\); discarding the environment multiplies probe coherence by \(z\). Without mid-circuit reset use a fresh environment each tick (eight plus the probe at maximum delay). Reusing one coherent environment instead gives \(\cos(n\arccos z)\), a different experiment. Sample each entry equally in randomized, interleaved blocks; the expected signed mean is \(A(z)/6\) or \(B(z)/6\).

**How much of the change must be kept?** At \(z=1/2\) the reset and coherent experiments both read \(1/2\) after one tick. The same next gate gives \(1/4\) with reset and \(-1/2\) without it. With reset, the last transverse amplitude suffices: \(x_{n+1}=zx_n\). Without reset the return is a projection of a rotation: \(x_{n+2}=2zx_{n+1}-x_n\), with \((x_0,x_1)=(1,z)\). Two coordinates retain its phase without a tick counter. The first observation agrees; the repeatable evolution does not. A compressed state must preserve the requested *future* reads under the allowed next operations, not just today's value.

| Setting | Ideal \(A-B\) in the signed mean | What it tests |
|---|---:|---|
| \(1\) | \(0\) (both \(1\)) | Identity and readout baseline; audit the six entries per schedule separately |
| \(t\) | \(0\) (both \(1/3\)) | Equal discounted value |
| \(1/2\) | \(25/1536\) | Detuning separates the tapes, with predicted sign |
| \(-1\) | \(-1/3\) | The same meter reads parity instead |

To score slope and curvature at \(t\) directly, multiply each shot's sign at tick \(n\) by \(n/t\) or \(n(n-1)/t^2\), respectively. These estimate the corresponding derivatives of the *ideal encoded polynomial* divided by six; they use the known labels and do not measure the derivative of an uncalibrated device response.

Before opening route labels, test known \(n=0,1,2\) and longest-delay controls, including reset and readout errors, against \(z^n\). Keep the compiled tick and timing fixed across schedules. Freeze an equivalence margin, uncertainty budget and shot count from those controls; a nonsignificant difference does not establish a tie. For example, with \(N\) independent signed shots **per schedule**, a single contrast has a conservative \(1-\alpha\) sampling half-width \(2\sqrt{\log(2/\alpha)/N}\); multiple settings, weighted derivative scores, drift and calibration error need their own allowances. Keep raw counts and report missing outcomes explicitly; if uncertainty covers both the null and the predicted detuned contrast, report unresolved. This circuit tests a programmable meter on two declared histories, not propagation in a material, quantum advantage, or all orders of the identity.

## A conserved three-bin mixer is not the growing clock

The raw clock $T(a,b,c)=(b,c,a+b)$ grows even at fixed shape: $T(1,\rho,\rho^2)=\rho(1,\rho,\rho^2)$. It does **not** conserve $a+b+c$. To get conserved bin amounts, weight the three coordinates by the positive left eigenvector $(1,\rho^2,\rho)$ and divide out the growth at every tick: $(A,B,C)_n=\rho^{-n}(a,\rho^2 b,\rho c)_n$. Then
$$ (A,B,C)\longmapsto (pB,C,A+(1-p)B),\qquad p=\rho^{-3},\quad 1-p=\rho^{-2}. $$
Now $S=A+B+C$ stays fixed. This is conservation of an ordinary **sum**, not of the oriented volume spanned by three independent states: the mixer matrix has determinant $p$, whereas $\det T=1$. The same weights give the [direction of a stationary area](../recurrences/steps.md#can-two-turning-triples-give-a-stationary-area) when two triples turn under $T$.

The same split conserves the sum for every $0<p<1$. At total $S$ its only steady state is $S(p,1,1)/(p+2)$. A total-only sensor therefore cannot distinguish that state from *any* nonsteady state with the same total, even after arbitrarily many ticks. A labelled bin can: given $S$, two consecutive $B$ readings give $C_n=B_{n+1}$ and $A_n=S-B_n-B_{n+1}$.

Put $d_n=B_n-S/(p+2)$. Eliminating $A,C$ gives $d_{n+2}=-d_{n+1}-p\,d_n$. Thus the two transverse roots satisfy $z^2+z+p=0$, and the worst **asymptotic** factor (the largest root modulus) is
$$r(p)=\begin{cases}(1+\sqrt{1-4p})/2,&0<p\le1/4,\\ \sqrt p,&1/4<p<1.\end{cases}$$
The first branch strictly decreases, the second strictly increases. The unique minimum is $1/2$ at $p=1/4$, **not** at plastic. For $p=3/16$ two negative real modes alternate, with factors $-1/4,-3/4$. For plastic the modes spiral with modulus $\rho^{-3/2}\approx0.6559$, exactly the normalized spiral above.

At $p=1/4$ the two-read update $(d_n,d_{n+1})\mapsto(d_{n+1},-p d_n-d_{n+1})$ is not a scalar matrix, so its repeated eigenvalue is defective. The general deviation is $(a+bn)(-1/2)^n$, not a uniform constant times $2^{-n}$. This optimum does not win every finite-time comparison. Shift each steady state by the same small $(-\epsilon,0,\epsilon)$, so $(d_0,d_1)=(0,\epsilon)$. Four ticks later the largest absolute bin error is $\epsilon/2$ at $p=1/4$ but only $\epsilon/4$ at $p=1/2$. Neither mixer settles a nonsteady state in finitely many ticks: $p\ne0$ makes the update invertible. Test: [`conserved_bins_distinguish_mass_from_plastic_growth`](../../../examples/pump_entry/volume_grades.rs).

### Can one labelled ball identify the split?

Read the **volume** \(B_n\) of the same ball on each tick, without relabelling by size. The conserved transfer above gives \(C_n=B_{n+1}\) and \(A_n=S-B_n-B_{n+1}\). The next labelled volume therefore satisfies \(B_{n+2}=S-B_{n+1}-pB_n\). With a calibrated total \(S\), three readings give
\[
p=\frac{S-B_{n+1}-B_{n+2}}{B_n}\quad(B_n\ne0).
\]
Equivalently, for deviations \(d\) from an independently known steady label, \(p=-(d_{n+2}+d_{n+1})/d_n\) when \(d_n\ne0\). Do not use an unknown \(p\) to center the data and then call the estimate independent. Without either calibration, subtract successive equations: three *differences* also recover \(p\) when the first is nonzero, but cost **four** raw readings.

For example, put one unit in \(B\) and none in \(A,C\). The total stays one for both laws. The labelled readings are \(1,0,1-p\): the third is approximately **0.569840** for plastic and exactly **0.75** for the quarter split. In contrast, starting with the unit in \(A\) gives \(0,0,1\) for either law. No ratio recovers the split from that triple; near a zero starting read the ratio is sensitive to measurement error.

For plastic, the two delay coordinates \((d_n,-(d_{n+1}+d_n/2)/\sqrt{p-1/4})\) advance by multiplying their complex form by \(-1/2+i\sqrt{p-1/4}\). In this orientation the length factor is \(\rho^{-3/2}\approx0.6559\) and the turn is \(\arccos(-\rho^{3/2}/2)\approx139.67^\circ\). It is the **two-coordinate** length, not the magnitude of every single reading, that shrinks by this factor. At \(p=1/4\) the same preparation gives \(d_n=(5/9+n/3)(-1/2)^n\): signs alternate, but the magnitude does not simply halve each tick. The quarter split minimizes the worst asymptotic decay factor, whereas the plastic split reproduces the normalized plastic rotation. Run `cargo test --locked --offline --features experimental --example pump_entry conserved_bins` for the equal-total, labelled-volume, rotation and zero-denominator controls.

## Why does the returning cubic describe oriented faces?

In three dimensions an oriented parallelogram is a bivector. It has three *components* (one on each coordinate face), but only **two spanning edges**. Three ordered vertices $a,b,c$ give the triangle bivector $(b-a)\wedge(c-a)/2$. Three independent vectors instead span a trivector. On a plastic orbit there is an additional affine identity: its edge $v_{n+1}-v_n$ is exactly $v_{n-4}$, since $(T-I)T^4=I$. That is a statement about the vertices, not a new bivector mode.

Take the step $(u,v,w)\mapsto(v,w,u-bv-aw)$, whose law is $L_{a,b}=x^3+ax^2+bx-1$. Ordered face coordinates on $(23,31,12)$ transform by the cofactor matrix $\det(T)T^{-\top}=T^{-\top}$. Thus vectors, faces and volume have traces $-a,b,1$. The face law is $-x^3 L_{a,b}(1/x)=L_{-b,-a}$: the inverse exchanges the two traces. See the [face action in the transposed convention](../../research/response.md#one-cubic-three-different-operations). At plastic $(a,b)=(0,-1)$ the face law is exactly $R=x^3+x^2-1$. In $(x-1)E_n=x^{n-2}L_{0,-1}+R$, the delayed term can thus be read on vectors and the returning term on faces. This identifies **which action has the reciprocal polynomial**; it does not derive the choice of delay, Coxeter diagram or local reflection generators from an area.

In the real-axis and spiral coordinates above, the signed plane area of two readings is $\operatorname{Im}(\bar z_1 z_2)$. A tick multiplies it by $|\lambda|^2=1/\rho$; the axis factor $\rho$ cancels in the three-volume. More precisely the coordinate change $s\mapsto(y,\operatorname{Re}z,\operatorname{Im}z)$ has determinant $-\sqrt{23}/2$: use the [Vandermonde determinant](../recurrences/rulers.md#the-hankel-volume) with conjugates ordered $\rho,\lambda,\bar\lambda$, and the coefficient map of determinant $-1$ above. Hence the cyclic sum $\sum_{\rm cyc}y_1\operatorname{Im}(\bar z_2 z_3)$ equals $-\sqrt{23}/2$ times the signed determinant of the three input states. No single projected face supplies its missing height.

**The even-dimensional contrast.** On the rank-eight root basis let $A$ be its Cartan metric and $J=C^{10}$ for the marked Coxeter sweep; $J^2+J+I=0$ and $J^\top A=AJ^{-1}$. Then $\Omega=A(2J+I)$ is an integral alternating form: $2J+I$ is skew-adjoint and squares to $-3I$. The four conjugate eigenvalue pairs of $2J+I$ give $\det\Omega=3^4=81$ since $\det A=1$. Therefore $\Omega^4/4!$ is the signed volume form with coefficient $\operatorname{Pf}(\Omega)=\pm9$ in lattice units; reversing the orientation reverses the sign. This is not a simple face blade. Rank three admits alternating two-forms, but none is **nondegenerate** on all three dimensions. There the volume is a one-form wedged with a plane area form, not a power of a two-form.

The [`volume_grades` tests](../../../examples/pump_entry/volume_grades.rs) (`pump_entry` filter `volume_grades`) check all 49 coefficient pairs with $|a|,|b|\le3$, ranks 3–10 against the simple-reflection matrices, the signed modal volume on both orientations and zero, and the rank-eight Pfaffian by expansion.

The face matrices and Pfaffian use integer arithmetic; the modal area and volume comparisons accept absolute errors below $10^{-12}$ on the chosen states.

### When does one complex edge have real area?

The [Möbius–Kantor polygon](https://en.wikipedia.org/wiki/M%C3%B6bius%E2%80%93Kantor_polygon) has eight vertices and eight three-point edges in $\mathbb C^2$. On one edge write $p_j=c+\omega^j v$, $\omega=e^{2\pi i/3}$, with $v\ne0$. The differences $u=p_1-p_0$ and $w=p_2-p_0$ are complex multiples of the same vector: $u\wedge_{\mathbb C}w=0$. As **real** vectors they bound a triangle in the oriented plane $(v,iv)$. With the Hermitian product conjugate-linear in its first slot,

$$\operatorname{Im}\langle u,w\rangle
=\operatorname{Im}\big((\omega^2-1)^2\big)\,\|v\|^2
=\tfrac{3\sqrt3}{2}\|v\|^2.$$

This is **twice** the signed triangle area. Swapping the last two vertices or conjugating the complex coordinates reverses its sign. Translation and a common unit complex phase preserve it. Incidence alone contains no choice between conjugate markings.

**Integer witness.** Mark the eight real 16-cell vertices by the quaternion units $\pm1,\pm i,\pm j,\pm k$. Use $Jx=(i+j+k)x/\sqrt3$ as multiplication by the complex imaginary unit. For a pair of differences set $G=(u\cdot u)(w\cdot w)-(u\cdot w)^2$ and $s=(\sqrt3 Ju)\cdot w$. Then $G$ is the squared real parallelogram area, and $3G-s^2$ is three times the squared **complex** wedge norm (the Hermitian Gram determinant). On $(i,j,k)$ these readings are $G=3,\ s=3,\ 3G-s^2=0$: the signed triangle area is $\sqrt3/2$. On $(1,i,j)$ the side lengths and real area are the same, but $s=1$ and $3G-s^2=8$, ruling out a complex line. The [exact test](../../../examples/pump_entry/volume_grades.rs) exercises both and the orientation controls. This compares two meanings of span; it does not equip the plastic clock with a complex structure on its whole three-space.

### Can an arrow come back reversed on a flat triangle?

**Yes, if the closing edge still carries its own sign.** Place three
readers at $(0,0),(2,0),(1,h)$. Their doubled signed area is $2h$.
Independently let links $12,23,31$ carry signs $a,b,c$ telling whether
to reverse a local arrow. The routes `+++` and `++−` agree through
reader 3 but return opposite arrows even at $h=0$.

When reader $i$ can reverse its reference by $r_i=\pm1$, each link
sign $s_{ij}$ becomes $r_i s_{ij}r_j$. Each reference occurs twice on
the loop. Choosing $(r_1,r_2,r_3)=(1,a,ab)$ reduces every signing to
$(1,1,abc)$:

| Return | Original signs in traversal order |
| --- | --- |
| Preserved | `+++`, `+−−`, `−+−`, `−−+` |
| Reversed | `++−`, `+−+`, `−++`, `−−−` |

Three link reads and two sign products leave just **one bit** for the
return question. No two reads suffice: flip the omitted link. The same
cancellation lets [mirror pairings](../ladder/growth.md#can-every-pair-return-while-the-four-mirrors-stretch)
predict a lap without fixing signs of normals.

Delete link 31 and every remaining path can be made positive. Retracing
it reads each sign twice and cannot recover the missing bit. To compare
arrows on a single edge instead, calibrate its two endpoints: one link
read then suffices. To recover area, change the positions, not the
references. A third point off the line gives a plane; only a fourth
point outside that plane can give nonzero tetrahedral volume.

## Growth and spiral in plastic-number coordinates

Let each count be a plastic number $a+b\rho+c\rho^2$, stored as the integer triple $(a,b,c)$. Because $\rho^3=\rho+1$, multiplying by $\rho$ is the integer shuffle $(a,b,c)\mapsto(c,a+c,b)$, which is $T^\top$; for example $\rho(5-2\rho+7\rho^2)=7+12\rho-2\rho^2$. The growth line now holds the exact state $(1,\rho,\rho^2)$, stored as three unit triples. One tick sends it to $(\rho,\rho^2,1+\rho)=\rho\,(1,\rho,\rho^2)$, so on growth states the clock step and the shuffle agree. Three weights are needed. Suppose $c(1,\rho,\rho^2)$ had entries in $\mathbb Z\alpha+\mathbb Z\beta$ for fixed reals $\alpha,\beta$. Then $c$, $c\rho$ and $c\rho^2$ would satisfy a rational relation $c\,(q_0+q_1\rho+q_2\rho^2)=0$, which is impossible for $c\ne0$ because $x^3-x-1$ is irreducible.

**The filter needs no division; the projection can cost a factor of 23.** The spiral modes are the roots of $f(x)=x^2+\rho x+\rho^2-1$, the cofactor of $x-\rho$ in $x^3-x-1$. So $f(T)$ removes the spiral and multiplies the growth part by $f(\rho)=3\rho^2-1$. From $(1,0,0)$ it gives $(\rho^2-1,1,\rho)=\rho^{-1}(1,\rho,\rho^2)$ using only shuffles and additions. To recover the original growth part, multiply by $(3\rho^2-1)^{-1}=(4+9\rho-6\rho^2)/23$. For this seed the result is $\tfrac1{23}(5-6\rho+4\rho^2,\ 4+9\rho-6\rho^2,\ -6-2\rho+9\rho^2)$.

**Which integer seeds avoid the denominator?** [In the trace history](../recurrences/rulers.md#the-hankel-volume) $s_t=\operatorname{Tr}(\gamma\rho^t)$, the real-root contribution is $\gamma(1,\rho,\rho^2)$. Its three entries belong to $\mathbb Z[\rho]$ exactly when the first one, $\gamma$, does. The trace map from the three coefficients of $\gamma$ to the seed has matrix $[\operatorname{Tr}(\rho^{i+j})]_{0\le i,j<3}$ with determinant $-23$. Its integer image therefore has index 23: exactly 529 of the $23^3$ seeds in $[-11,11]^3$ split integrally. Perrin's $(3,0,2)$, with $\gamma=1$, splits as growth $(1,\rho,\rho^2)$ plus spiral $(2,-\rho,2-\rho^2)$.

A counter reading $m$ enters as $(m,0,0)$. The coefficient triples in the split are computed from the input, not independently measured; to display $a+b\rho+c\rho^2$ as a decimal still requires evaluating $\rho$. [Plastic-number witness](../../../examples/frame_rulers/symmetry.rs)

[All recurrence and plastic-number proofs](../algebra.md).
