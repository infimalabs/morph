## HARM.READ.M

**Which receiver should be armed?** Distinguish two held gains, one forward and one inverse, before a deadline. An oriented measurement can do that; a real two-sided trace cannot. Computing a second power on the same sample is not a second measurement. Run `cargo run --locked --offline --features experimental --example harmonic_read`. The signals are synthetic and dimensionless; the deadline counts model ticks, not elapsed time on a receiver.

**Native signal.** On rational cubic coefficients let `V(t)=a+bt+ct²`. One charge-1 step multiplies by `t` modulo `t³−t−1`. Write `ρ` for the positive root and `β` for the upper complex root. The observable `H(V)=V(ρ)V(β)²` therefore advances by `μ=ρβ²=β/conj(β)` (the three roots have product one); the inverse step advances by `conj(μ)`. Its radius stays fixed, not necessarily one. The trace `μ+1/μ=ρ−1` follows from `β+conj(β)=−ρ`, `β conj(β)=1/ρ`. This identity does not hold for an arbitrary sinusoid. The golden conjugate `1−φ` is **real**; alternating sign does not make a rotating plane. A Salem quartic has a unit conjugate pair *and* a separate reciprocal expanding/contracting pair, a different integer recurrence. Neither a Salem projection nor an imposed oscillator is the cubic observable `H`.

**Acquisition and inverse.** A sample is `(chart epoch, time, two raw quadratures)`. On a single unchanged chart with held gain `z`, `|z|=1`, true endpoint samples `A,B` separated by `n` ticks satisfy `B=zⁿA`. If `A≠0` the oriented quotient is `gₙ=zⁿ`. A single such reading has `n` inverse branches without calibration. Under a known plastic forward/inverse calibration the two possible centers are conjugates. Their real traces coincide. If `an+bm=1`, two consistent oriented gains give `z=gₙᵃgₘᵇ`; in particular `g₆/g₅=z`, using just the two adjacent endpoints, or `g₅³/g₇²=z` using a common reference. If the sixth tick reverses, the adjacent ratio returns the *new* gain, a plausible but wrong old direction. Different epoch tags warrant refusal, not reconstruction. Hidden changes cannot be ruled out from the tags alone.

**Noise and a stop rule.** Suppose each *acquired complex amplitude* differs from truth by at most `δ` in Euclidean norm. For measured endpoints `a,b`, `|b−zⁿa|≤2δ` by the triangle inequality. A conservative reader refuses when `|a|≤δ`; otherwise the derived gain disk has radius `2δ/|a|` around `b/a`. This states the noise budget on the inputs to the division, not on a phase angle or on individual cubic coefficients. If the front end forms `H=uv²` from independently disturbed modal readings with `|u|≤U, |v|≤V` and errors `η,ε`, an admissible raw `δ` is `η(V+ε)² + Uε(2V+ε)` by expanding the product. That upstream noise model was not simulated. The two normalized **template disks** overlap iff their common radius is at least `|Im(μⁿ)|`; overlap permits some ambiguous observations, not necessarily all. Buy only if the answer changes the receiver, the read fits the deadline and component budget, and the candidate set can separate. Return no decision when both/neither match. If every admissible noise realization must resolve, require strict disjointness. One does not need a universal maximum power.

**Equivalent to the ordinary read.** Multiply the gain-disk test by `|a|`: `|b/a−zⁿ|≤2δ/|a|` is exactly `|b−zⁿa|≤2δ` after the same refusal. The real-only comparison still ties conjugate gains at every stride. Buy the first affordable oriented read or reuse scheduled adjacent samples. A finite noiseless grid checks the inverse, not a sensor advantage.

### Can I restart the growing motion from the turn?

**Keep one quadratic reading alongside the cubic turn.** Write $x=V(\rho)$
and $z=V(\beta)$. For a real coefficient state these are independent real
and complex coordinates. A tick multiplies them by $\rho$ and $\beta$.
The two products answer different questions:

| Reading | Gain | What it misses |
| --- | --- | --- |
| $H=xz^2$ | $\rho\beta^2$, modulus one | $(x/t^2,tz)$ gives the same turn for every nonzero real $t$, at every tick. |
| $L=xz$ | $\rho\beta$, modulus $\sqrt\rho$ | $(x/t,tz)$ gives the same growing signal. |

Together, $z=H/L$ and $x=L^2/H$. The open scale and the sign of the
plane coordinate both return. Refuse at zero: either an entire plane
or the axis could be present. For nonzero exact receipts $L^2/H$ must
be real. A sign mistake in $z$ survives every check of $H$ alone.

**If only one real cross reading is available per tick**, keep
$p=\Re L$ with $H$. Read $p'$ after a known gain $g$ on $L$.
Then $\Im L=(p\Re g-p')/\Im g$. Either one forward or one backward
tick works. A step followed by its inverse gives $g=1$ and no new
information. The second read really can matter:
$(1,1+i)$ and $(-1,-1+i)$ both give $(H,p)=(2i,1)$ but
their next readings have absolute difference $2|\Im g|$.
This costs four real samples across two instants. If the source offers
the three original real components, keep those instead. They also work
at zero. Computing products locally buys no new observations.

**Why does an exact algebraic turn seem to do more?** For rational
coefficients the roots are linked. The irreducible plastic cubic has
a transitive group on three roots containing complex conjugation, a
transposition. Thus its splitting field has degree six and admits the
swap $\sigma$ of $\rho,\beta$. From a symbolic $H$ obtain
$\sigma H=zx^2$, so $x^3=(\sigma H)^2/H$ and $z=\sigma H/x^2$.
Take the real cube root; only the zero register gives zero. This six
is not the [golden–plastic register](https://github.com/infimalabs/morph/blob/HEAD/docs/math/frames.md#keep-the-whole-state-two-commuting-integer-steps):
one field contains nonreal roots, the other lies in the reals.

No fixed absolute precision on the measured turn replaces that swap.
The $m+1$ integer states $1,\rho,\ldots,\rho^m$ all give turns on
the unit circle. Two are within $2\pi/m$ by the shortest circular gap,
while their real coordinates differ by at least $\rho-1$. Waiting
preserves the small gap. Even with $L$, reversing both histories makes
their $L$ difference arbitrarily small while their distinct plane
coordinates separate. Bound the operating range before pricing precision.

Replay `cargo test --locked --offline --features experimental --example harmonic_read balanced_turn`.
The [receiver](https://github.com/infimalabs/morph/blob/HEAD/examples/harmonic_read.rs) compares noiseless reconstructions
with direct evaluation after checked integer steps in both directions.

## HARM.READ.G

In the even subalgebra of `Cl(2,0;ℝ)`, `I=e₁e₂` has `I²=−1`: multiplication of `a+bI` is complex multiplication and reversion is conjugation. Left multiplication by `z=cosθ+I sinθ` advances a **phasor**, not a grade-one vector (whose rotor sandwich uses half the angle). The two-sided trace `Dₙ=zⁿ+z⁻ⁿ` obeys `D₀=2, D₁=x=z+z⁻¹, Dₙ₊₁=xDₙ−Dₙ₋₁`. Division, disk distances and Bézout inversion agree with two-channel coordinates; epoch, price and deadline are external.

**Six lifts, one read.** At pump charge +3 the three rests satisfy `D₃=x³−3x=1`. Their six oriented lifts have angles `±π/9, ±5π/9, ±7π/9`. Sixth powering gives two phasors `−1/2 ± I√3/2`, whose two-sided read is **−1**. Conversely `D₆+1=D₃²−1=(x³−3x−1)(x³−3x+1)`: three reflected nonrests pass the same sixth test. The signed third read rejects the mirrors but still does not give a unique rest. This is neither six independent field coordinates nor the trace of an integer companion matrix.

**The reciprocal-plastic quintic is different.** For `T=joining::long_prev` on five retained integers, `F(T)=0` with `F=X⁵+X−1=C P`, `C=X³+X²−1`, `P=X²−X+1`. Thus `T⁶−I=T−T²−I=−P(T)`. Since `C,P` are coprime over ℚ, the two kernels are complementary. The six-tick difference kills the clock and is injective on the cubic; `C(T)` does the reverse. Neither is a normalized projector. On the clock, both eigenvalues have sixth power one, giving trace **+2**. On the full companion the traces of `T,T²` are both zero (first two nonleading coefficients of `F` vanish), so `tr(T⁶)=0` and the cubic contribution is **−2**. The Rust example checks all five basis vectors, one vector from each sector and their sum using the existing checked long-window step. In `Cl(5,0;ℚ)` encode the register in grade one; the linear shift and its two polynomial readers act by their ordinary matrices there. Their exterior extensions act on blades, not in general by an isometric sandwich. This composes with LOCAL's signed-window contract and DIAL-4's quintic factorization; it does not add a Newton mode.

**Changing basis vs changing the reader.** In `Cl(6,0;ℚ)` put the coefficients of `A+Bφ`, `A,B∈ℚ[ρ]` of degree <3, on six orthonormal grade-one basis directions. Read using the dual covector. Replacing `φ` by `φ−1` changes coordinates to `(A+B,B)`; the relative-trace row `(2,1)` becomes `(2,−1)` per coefficient, so `2(A+B)−B=2A+B` for every register. This is a passive recoding with inverse-transpose covector, not a rotor or a new read of the world. Add `(2φ−1)ρ` and this trace stays fixed, but the original `φρ` coefficient changes by two. The example gives a signed pair producing 0 versus 0 on the trace and 4 versus 6 on the changed reader. Reuse the register if retained; the scalar trace alone cannot reconstruct either coefficient. This provides a concrete input for FRAME without choosing a metric for its physical observables.

The Rust example composes public `CubicStep`, `joining::long_prev` and `long_next`; the exact/finite-range boundaries remain those of the underlying calls.

```rust
use morph::experimental::joining::long_prev;
let clock = [1, 0, -1, -1, 0];
let mixed = [2, 0, -1, 0, 0]; // clock plus a compatible short-rule window
let six = |w| (0..6).try_fold(w, |v, _| long_prev(v));
assert_eq!(six(clock), Some(clock));
assert_eq!(six(mixed), Some([-1, 2, -2, -1, 1]));
```

## HARM.UNITY — an aligned cross-check, not an absolute standard

**Plain math.** On one held, dimensionless pair `u,v`, let `Hₙ=uⁿ+vⁿ`. Write `a=u³`, `b=v³`, `s=a+b`, `p=ab`. Expanding gives `H₃=s`, `H₆=s²−2p`, `H₉=s³−3ps`. Eliminate `p`:

```text
2 H₉ = 3 H₃ H₆ − H₃³.
```

This identity holds for any two commuting scalars, not just pump roots. It does **not** assert unity. In the [static cubic chart](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/dial.md), the separately stated calibration is `H₃=1` and `uv=q/3`, hence `p=(q/3)³`. The identity becomes `2 H₉=3 H₆−1`. The triples `(H₃,H₆,H₉)` are `(1,3,4)` at −3, `(1,25/27,8/9)` at +1, and `(1,−1,−2)` at +3. At −3, `a,b` are the roots of `Y²−Y−1`, namely φ and −1/φ. At +3 they are the roots of `Y²−Y+1`: a conjugate pair on the unit circle. It is their **ratio** that turns by a third of a circle. These regimes share a sum, not the same geometry.

**GA and branch loss.** Put `c=s/2`, `d=c²−p`. For real `c,d` with `d≠0`, choose orthogonal vectors `e,f` with `e²=1`, `f²=−d`. Then the grade-two generator `J=ef` obeys `J²=d` and reverses to `−J`. The cube shares are represented by `c±J`; the sum of their kth powers is twice the scalar part of `(c+J)ᵏ`. Multiplying these two-coordinate quantities gives the ordinary formulas above in either signature: elliptic for `d<0`, split for `d>0`. At `d=0` the repeated scalar `c` suffices. Exchanging labels reverses `J` and preserves every summed observation: orientation is unrecoverable this way. Knowing `H₃,H₆` recovers the unordered cube shares as roots of `Y²−sY+(s²−H₆)/2`, **not** their assignment or the choice of cube-root branches.

At +3 the three distinct rests are `x=z+z⁻¹`, with `z=exp(i kπ/9)`, `k=1,5,7` (and inverses). Now `z⁹=−1` implies `z⁸=−z⁻¹`. Consequently `H₈=−x` distinguishes the three if actually read, but is just a sign change if `x` is known. `H₉=−2` distinguishes none. These are powers of the **reader**, not new polynomial degrees or independent state dimensions.

**Acquisition contract.** The [replay](https://github.com/infimalabs/morph/blob/HEAD/examples/harmonic_read/unity.rs) uses separately acquired receipts with one held version, fixed port labels and 27 ticks per unit. Without the ninth receipt it predicts; with it, compare twice the ninth against three times the sixth minus one calibrated unit. A one-tick ninth error gives residual two; stale or mislabeled receipts do not corroborate. A coherent switch from +3 to −3 passes, as does exchanging the parts: consistency is not calibration. Failure does not locate a bad port.

Keep only the verdict to check alignment. To decide the sign of a +3 rest keep $x$ or aligned $H_8=-x$; $H_9$ ties. Neither recovers orientation; that needs a signed quadrature or retained sign.

## One port to admit and return a signed signal

Give a surface one incoming amplitude $u$ and one outgoing amplitude $y$. Its memory consists of two signed amplitudes $(a,b)$. Choose a reflection coefficient $0\le r\le1$ and a turn angle $0\le\theta\le\pi$. Write $s=\sqrt{1-r^2}$, $c=\cos\theta$, $t=\sin\theta$. One tick:

$$
y=ru-sa,\qquad h=su+ra,\qquad (a',b')=(ch-tb,th+cb).
$$

**What is kept?** Each pair on the right is a plane rotation. Thus $a'^2+b'^2+y^2=a^2+b^2+u^2$. Over any tape, initial storage plus incoming squared amplitudes equals final storage plus outgoing squared amplitudes. Given $(y,a',b')$, undo the memory turn first, then the port rotation. Without $y$ a whole line of old triples fits the same new memory. These are real-arithmetic statements; the Rust primitive rounds. This models signed signals, not a partition of jobs or a Newton update.

**GA card · scatter, then turn.** In Euclidean axes $e_0,e_1,e_2$ for the sample and the two memory entries, put $\gamma=\arccos r$. Acting by $v\mapsto Rv\widetilde R$, the rotor is
$$R=\exp(-\theta e_1e_2/2)\exp(-\gamma e_0e_1/2).$$
The two planes share an axis: order matters. The scalar squared length is kept in the full three coordinates; reading the outgoing coordinate alone does not keep the state. At $r=1$ the input returns unchanged while old memory can still turn. At $r=0$ and a quarter-turn, a unit input from silence returns exactly two ticks later.

**One filter, two reciprocal polynomials.** Hold the coefficients fixed and start with zero memory. With delay $z^{-1}$ the transfer from input to output is
$$H(z)=\frac{rz^2-(1+r)cz+1}{z^2-(1+r)cz+r}=\frac{z^2D(1/z)}{D(z)}.$$
Indeed the undriven memory matrix has rows $(cr,-t)$ and $(tr,c)$, so its characteristic polynomial is the denominator $D$. A unit impulse returns $r$ immediately, then $-(1-r^2)c$ one tick later; substituting the second memory update gives the delayed numerator coefficient $1$. The numerator reverses the denominator. On the unit circle this gives unit magnitude wherever the denominator is nonzero (**all-pass**); the echoes change timing and phase, not total signal energy when the memory empties. This is an ordinary lossless filter construction. What is specific here is the calibration:

- **Plastic.** Take $r=1/\rho$, $c=-r$. Then $r(1+r)=\rho$ since $\rho^3=\rho+1$, so $D=z^2+\rho z+1/\rho$. Exactly $(z-\rho)D=z^3-z-1$ and $(z-r)z^2D(1/z)/r=z^3+z^2-1$. One port uses the decaying cofactor of the forward cubic as its denominator and the reciprocal cofactor as its numerator. A zero of the numerator is not a growing internal mode.
- **Salem control.** Keep $r$ fixed but set $c=(1-\sqrt{13})/4$, from the shared quartic's rotating plane. The pole product is still $r$ and the poles are still a conjugate pair, so the decay modulus is the same $\sqrt r$. The first delayed echo is now $-(1-r^2)c$, different from the plastic value. This borrows the Salem **angle**, not its expanding mode. A quarter-turn control at the same aperture has zero first delayed echo. No application advantage follows from matching either angle.

```rust
use morph::experimental::rotating_port::RotatingPort;

let port = RotatingPort::new(0.6, 0.0).unwrap();
let (returned, memory) = port.exchange(1.0, [0.0; 2]);
assert_eq!(returned, 0.6); // the rest of the impulse is in memory
let (input, old) = port.recover(returned, memory);
assert!((input - 1.0).abs() < 1e-14 && old.iter().all(|x| x.abs() < 1e-14));
```

The inverse is exact in real arithmetic; this binary64 impulse checks recovery to absolute error below $10^{-14}$ in each coordinate.

### Load the memory without a returned signal

To reach a specified memory $m_N$ with every outgoing sample zero, run the inverse rotor on $(0,m_N)$ and repeat backwards. [`RotatingPort::silent_load`](https://github.com/infimalabs/morph/blob/HEAD/src/experimental/rotating_port.rs) writes the recovered inputs in **forward** playback order. It also returns the required starting memory; silently discarding that value changes the experiment.

For the undriven memory matrix $A$ above, the inverse step with $y=0$ gives $m_{k-1}=A^\mathsf{T}m_k$. Thus the required start is $(A^\mathsf{T})^N m_N$, and the tape supplies precisely $\|m_N\|^2-\|m_0\|^2$ in squared amplitude. The inverse is unique: this is not a search for a best tape.

- At the open quarter turn, $r=c=0$ and $A^2=0$. Every target is silently loadable from zero in two ticks.
- For $0<r<1$ and $|c|<1$, $\det A=r$ rules out a zero start for any finite silent tape ending at a nonzero target. Yet the required start tends to zero. With zero input a step loses $(1-r^2)a^2$ from memory; avoiding loss twice would require $a=0$ and $a'=-tb=0$, hence $b=0$. By compactness on the unit circle, $\|A^2\|_2<1$, also for its transpose. Starting the recovered tape at zero rather than the required start perturbs the combined final memory and outgoing tape by exactly $\|m_0\|$ in Euclidean norm, by the energy identity applied to the difference.
- At the closed port ($r=1$), all silent inputs must be zero and the memory only rotates. A longer tape cannot load a nonzero target from silence.

## When does an open junction keep a circulating pulse?

At an equal-impedance junction, let \(a=(u,a_1,a_2)\) be the external input and the heads of two return queues of positive lengths \(p,q\). Pop both heads together, compute \(b_i=2\sum_j a_j/3-a_i\), emit \(y=b_0\), and put \(b_1,b_2\) at the tails. Unless a switch is specified, both arms return each sample unchanged: an arm of length \(p\) delivers at tick \(t+p\) what was sent at tick \(t\). A switch can negate a sample **as it enters** a named return queue. It cannot affect the exterior until the sample comes back.

**The energy ledger closes every tick.** The scattering map fixes the common direction \((1,1,1)\) and negates its orthogonal complement. It preserves squared amplitude, as do queue shifts and sign switches. For stored energy \(E_t\) immediately before tick \(t\), \(E_{t+1}+y_t^2=E_t+u_t^2\). A closed account keeps the outgoing samples; a model that drops them need not be reversible from its remaining state.

**An open boundary need not drain everything.** With no incoming drive and \(y_t=0\) at all future ticks, the two heads must be opposite. Each emitted arm sample is then the negative of its head. Writing the first head as \(s_t\), persistent silence is equivalent to \(s_{t+p}=s_{t+q}=-s_t\); the two queues start with the corresponding prefixes of \(s,-s\). The two advance polynomials are \(x^p+1,x^q+1\), so the dark space has dimension the degree of their gcd. For \(g=\gcd(p,q)\), it is \(g\) if both \(p/g,q/g\) are odd and zero otherwise: a common root has \(x^g=-1\) by Bézout, and that also suffices in the odd case. In the other case the two sign conditions are incompatible.

The undriven update contracts the stored norm weakly. Every unit-modulus eigenvector must be dark by the ledger, and bounded powers rule out a nontrivial Jordan block on the unit circle. The dark space rotates isometrically onto itself, so its orthogonal complement is invariant and drains asymptotically. The layouts \((1,5)\) and \((2,4)\) both hold six samples, but only the first has a dark direction.

**The exterior law can be shorter than the stored state.** From zero initial queues and with fixed positive returns, use \(z\) as a *delay* variable. Then \(a_1=z^p b_1\), \(a_2=z^q b_2\); elimination gives
\[
T(z)=\frac{Y(z)}{U(z)}
=\frac{-1+z^p+z^q+3z^{p+q}}{3+z^p+z^q-z^{p+q}}.
\]
Writing the numerator and denominator as \(N,D\), \(N-D=4(z^{p+q}-1)\). At a common root one also has \(z^p+z^q=-2\), so \(z^p=z^q=-1\). There \(D'(z)=-2(p+q)/z\ne0\); precisely the dark gcd cancels. The numerator reverses the denominator, and the cancelled factor is reciprocal. In the reduced ratio the denominator has all roots strictly outside the unit disk: its zeros are reciprocal to undriven modes, with the unit modes removed. The reduced numerator has the reciprocal zeros inside. Thus the exterior amplitude has unit modulus on the circle, and its phase winds \(p+q-\deg\gcd(z^p+1,z^q+1)\) times around it for a counterclockwise circuit in this delay convention. This is the observable order, not the number of arms or an inference about geometry.

**Equal arms and a real intervention.** At \(p=q=d\) the transfer reduces to \((3z^d-1)/(3-z^d)\), one visible return line of length \(d\). For unit lengths the bright coordinate \((a_1+a_2)/\sqrt{2}\) is exactly the memory of `RotatingPort` with \(r=1/3,\cos\theta=1\), after negating its outgoing sample. The other coordinate can store energy invisible from the exterior. An ordinary exterior pulse from zero cannot load it. Negate one return on the launching tick instead: the unit pulse still reflects \(-1/3\), but leaves opposing amplitudes \(\pm2/3\) and energy \(8/9\). Restore positive returns for twelve silent ticks, then negate the other return for one launch. The two stored samples become bright; the next tick emits \(+8/9\) and leaves \(8/81\) in the queues. The switch and the propagation tick account for the apparent reappearance.

Run `cargo test --locked --offline --features experimental --example harmonic_read scattering` for the exact queue, transfer and energy checks, including two independent dark fills at \((2,6)\), and the binary64 `RotatingPort` comparison.

**Does a hidden packet drive another structure through the port?** Start equal three-cell return lines with packets $+1,-1$ in their launch cells and zero elsewhere. A tap one cell from launch sees a nonzero packet after one advance. At the junction the arrivals cancel on the read line but each is relaunched with flipped sign: the difference vector is a $-1$ mode of the scatterer. The two lines retain total squared amplitude $2$, yet their complete read tape matches empty lines. Any identically initialized deterministic receiver driven only by that tape follows the same trajectory in both cases. This is a full-rate null, not a hidden signal sent down the read line or a cadence that another sampling phase fixes.

Launch equal signs instead and the first common return emits $4/3$. Keep opposite signs but add one cell to one line and only the early packet arrives first, emitting $2/3$; both controls remain silent before the first arrival. The `scattering_ringing_is_hidden` replay checks the tap, energy ledger, delayed leakage, and a separate receiver on the two identical tapes.

### What if a dark return is only nearly dark?

Keep the two unit arms and the same aperture, with reflection $r=1/3$. Write the stored amplitudes as a symmetric (bright) coordinate $a$ and an antisymmetric (dark) coordinate $b$. With no drive, the bright part retains the fraction $r$ of its amplitude and the dark part changes sign. Now **tilt those two coordinates into each other** by a small angle $\theta$ after every return. The memory update is $R_\theta\operatorname{diag}(r,-1)$; the exterior reads $y=\sqrt{1-r^2}\,a$ *before* that rotation. A pure dark start still gives a zero first sample, even when it will leak later.

To measure the lifetime in one tick, prepare the **unit slow eigenstate** instead. Its multiplier $\lambda_-$ and the other root $\lambda_+$ satisfy $\lambda^2+(1-r)\cos(\theta)\lambda-r=0$. At zero tilt the roots are $-1,r$: the dark mode alternates forever. Evaluating the polynomial at $-1$ gives $(1+\lambda_-)(1+\lambda_+)=(1-r)(1-\cos\theta)$. The energy ledger gives $y^2=1-\lambda_-^2$, so
$$
\lim_{\theta\to0^+}\frac{y^2}{\theta^2}
=\lim_{\theta\to0^+}\frac{(1-r)(1-\lambda_-)}{1+\lambda_+}\frac{1-\cos\theta}{\theta^2}
=\frac{1-r}{1+r}=\tfrac12 .
$$
The first returned amplitude has magnitude $\sim\theta/\sqrt2$. Stored energy after $j$ ticks is $(1-y^2)^j$, so its e-fold time is $-1/\log(1-y^2)\sim2/\theta^2$ ticks. **Halving the tilt roughly halves the read and quadruples the lifetime.** A unit bright start, by contrast, still emits energy $8/9$ immediately. This resembles a symmetry-forbidden signal becoming weakly visible; it is a classical port with a specified rotation, not a prediction about a molecule. Run `cargo test --locked --offline --features experimental --example harmonic_read scattering_weak_tilt` for the zero-tilt control and three small nonzero angles.

### Which returns have arrived? Which arm sent them?

Send a unit impulse and subtract a run with no input, starting from the **same queue contents**. By linearity the difference is the zero-state impulse response \(R(z)=T(z)\) above, even if both queues were already busy. For positive returns, rearranging the transfer gives
\[
U(z)=\tfrac32-\frac1{1+R(z)}
=\frac{z^p}{1+z^p}+\frac{z^q}{1+z^q}.
\]
Since \(1+R(0)=2/3\), division through tick \(t\) needs no later samples. The first nonzero coefficient of \(U\) gives the number of arms with that shortest delay \(d\): one or two. Subtract that many copies of \(z^d-z^{2d}+z^{3d}-\cdots\), up to the measured horizon, and repeat. Removing the whole alternating series matters when one delay is a multiple of the other. This recovers exactly the **multiset of delays at most \(t\)** in this known two-arm model. Any longer arm contributes zero through \(t\), whatever its length. For \((2,4)\) and \((2,6)\) even the original echoes agree through tick three; at tick four they are \(8/27\) and \(-4/27\).

**How accurate must the samples be?** Suppose two layouts have the same earlier returns but their numbers of new arms at tick \(d\) differ by \(k\). Then \(U-U'\) starts with \(kz^d\): all echoes from shorter arms cancel, including repeats. Consequently
\[
R-R'=(1+R)(1+R')(U-U')=\tfrac49 k z^d+\text{higher powers},
\]
since \(1+R(0)=1+R'(0)=2/3\). The first disagreement is at least \(4/9\) in amplitude, regardless of the horizon. If every calibrated sample has absolute error **strictly below \(2/9\)**, its prefix therefore identifies all delays that have returned. At each tick predict the background from the already identified delays, treating the other arms as not yet returned. Zero, one and two new arms add \(0,4/9,8/9\) to that prediction. Round to the nearest *allowed* count. This uses exact model predictions between decisions, not a noisy series inversion.

The strict inequality matters. Through tick four the \((2,4)\) and \((2,6)\) records above differ in only their last sample. A reading of \(2/27\) there is exactly \(2/9\) from each; no rule can decide which arm has returned. This is a worst-case bound on the **difference** of the driven and baseline samples: errors below \(1/9\) on each raw run suffice by the triangle inequality. It assumes the stated unit pulse, matched initial fill, signed amplitudes, known equal impedances and labelled sample ticks; it is not a tolerance for timing error or an unknown gain.

Swapping the arms leaves \(R\) unchanged for **every** exterior drive from rest, not only for the calibration pulse. To identify a label, put a fixed sign switch on the *receiving head* of arm A. This differs from switching a newly launched sample when the queue already contains a pulse. Compare the impulse response with and without the sign change, each against its own matched no-input run. Before tick \(p\) none of the new pulse has traversed A. At tick \(p\), the first path via A has gain \((2/3)^2\); negating it changes the measured amplitude by \(-8/9\), even if B also returns that tick. With a pre-existing \(+1\) due on A, simply subtracting the two switched and unswitched *driven* runs gives \(-4/3\) at tick zero instead. That is a response to a pulse already at the switch. Neither calibration recovers an unknown initial fill.

### What does the full sealed spectrum tell us instead?

Close the exterior with a third positive delay \(h\). Now use \(x\) for **advance**, not delay, and let \(C_h\) advance all \(D=p+q+h\) stored cells. Along an arm, the eigenmode equation propagates powers of \(x\); eliminating its shift rows reduces \(\det(xI-C_h)\) to \(\det(\operatorname{diag}(x^p,x^q,x^h)-S)\), where \(S=\tfrac23\mathbf1\mathbf1^\mathsf{T}-I\) is the junction. Expanding this three-by-three determinant gives
\[
Q_h(x)=3\det(xI-C_h)=3x^D+\sum_{d\in(p,q,h)}(x^{D-d}-x^d)-3.
\]
Here each arm contributes once, even for repeated lengths. Every *negative internal coefficient* counts arms of that length. A positive term from another arm cannot mask it: two different arms summing to \(D\) would leave zero delay for the third. Only a length \(D/2\) cancels its own term; at most one arm can have that length. If only two lengths were recovered, fill in \(D/2\). Thus this full spectrum determines the unordered triple, not the labels. For example \((1,1,3)\) and \((1,2,2)\) have equal total memory but different coefficients of \(x\): \(-2\) versus \(-1\). For \((1,2,3)\) the coefficient of \(x^3\) is zero. This inference assumes the stated three equal-impedance arms; a scalar exterior tape is not a measurement of the full spectrum.

**Add one cell to the third return.** At fixed \(p,q\), write \(Q_h=x^h A-B\), with \(A=3x^{p+q}+x^p+x^q-1\) and \(B=-x^{p+q}+x^p+x^q+3\). Then
\[
Q_{h+2}=(x+1)Q_{h+1}-xQ_h,\qquad
\gcd(Q_h,Q_{h+1})=(x-1)\gcd(x^p+1,x^q+1)
\]
with monic gcd over the rationals. Indeed the adjacent difference is \(x^h(x-1)A\); \(Q_h(0)=-3\), \(Q_h(1)=0\) and \(A(1)=4\). The remaining common factor is \(\gcd(A,B)\). Their difference forces \(x^{p+q}=1\) at a common root, hence \(x^p+x^q=-2\) and \(x^p=x^q=-1\). These roots are simple in \(A\), since there \(A'=2(p+q)/x\). The circulating modes hidden when the exterior is open are precisely the modes, besides the steady one, that persist on adjacent sealed rungs. Extending the queue makes a new clock; it is not an extra tick of the old one.

Run `cargo test --locked --offline --features experimental --example harmonic_read scattering::echo` for the prefix, labelled-switch, and sealed-spectrum witnesses. The spectrum check closes the same FIFO on a third queue and forms the characteristic polynomial from its responses to basis fills, independently of the determinant formula.

### How many switches reveal a circulating state?

Use return lengths $(3,9)$. The twelve stored amplitudes have nine dimensions visible to the ordinary exterior port and three that stay dark. In a pure dark fill the shorter arm initially holds $(s_0,s_1,s_2)$; its head then repeats these values with a sign change every three ticks. The other head is its negative. Each of the three independent amplitudes returns after six ticks, even though the outgoing tape is all zeros. Here the extra dimensions are independent numbers in flight, not spatial axes.

**Read three phases with three timed switches.** More generally, if the dark gcd has degree $g>0$, mark the first $g$ launches into the shorter arm of length $p$. At each of these launches, change just its sign before enqueuing. A dark fill would launch $-s_j$; switching adds $2s_j$ to that delayed sample. Since both arms are at least $g$ ticks long, the first $g$ launches occur before any altered sample returns. At ticks $p,\ldots,p+g-1$ the exterior gets just the corresponding first arrivals, with gain $2/3$: the differential reads are $4s_j/3$, with no signal before tick $p$. No second trip can enter this window. At $(3,9)$ a fill supported only on the third phase stays dark forever if only the first two launches are switched; the third switch makes it visible at tick five.

**Longer listening cannot replace a missing switch.** Each return stays in its tick class modulo $g=\gcd(p,q)$. With fewer than $g$ individual flips, some class is untouched: a dark fill supported there stays silent forever.

**A mixed fill need not be repeatable.** Adding $3$ to the long arm's first head can cancel the first short-arm launch without changing the short arm's initial head. The differential read then gives zero for that launch. Instead of asking for a matched baseline, keep listening: **the same three switches recover all twelve initial amplitudes in twelve readings, on one run.**

### Can a single tape recover both queues?

With no input, known lengths and recorded launch signs, listen for $D=p+q$ ticks starting at zero. Fewer linear readings cannot identify an arbitrary real fill. Visit the ticks in the order $t\mapsto t'=(t+p)\bmod D$. This makes $g=\gcd(p,q)$ cycles of length $n=D/g$, one per residue modulo $g$. Use the launch sign $\sigma_t$ of arm A at $t$ if $t<q$, otherwise of B at $t-q$ (traversing that return backwards).

**Recover the fill exactly iff every cycle has $\prod(-\sigma_t)=-1$.** For even $n$, flip the first $g$ launches on A, one per cycle. For odd $n$, do nothing: a single flip would *hide* a direction. Only launches that return within the tape count.

To decode, let $A_t,B_t$ be the heads and $y_t=2(A_t+B_t)/3$. The two launches before signs are $y_t-A_t,y_t-B_t$. Write $\mathbf{1}(P)$ for one if $P$ holds and zero otherwise. Set
$$x_t=2A_t-\mathbf{1}(t<p)y_t,\qquad w_t=1+\mathbf{1}(t\ge p)+\mathbf{1}(t\ge q).$$
Both directions now take the **same step**:
$$x_{t'}=\sigma_t(w_t y_t-x_t).$$
Indeed the forward edge ends with $2A_{t'}$, and the backward edge starts with $w_ty_t-x_t=2B_t$. A lap sends $x$ to $b\pm x$. On a negative cycle start at $b/2$ and walk again. On a positive cycle a genuine tape has $b=0$ and one free amplitude. These are all the constraints: the heads at $t<p$ on A and $t<q$ on B give the initial queues, and every other head has its return accounted for.

**Moving a successful switch cannot improve worst-case accuracy.** In a negative lap starting at $t$, $2x_t$ is a signed sum of the $w_j y_j$ on its cycle, with the self term positive. Thus four times either initial cell due at $t$ has absolute coefficients $w_j$ plus two at $t$ (use $4A_t=2x_t+2y_t$ or $4B_t=6y_t-4A_t$). They sum to $2n+2$. Errors of at most $\epsilon$ per reading give at most $(n+1)\epsilon/2$ per cell, attained by matching signs. Erasing just one reading leaves every cell of that phase ambiguous. For $(2,4)$ the inverse has squared Frobenius norm $140/16$, so the ledger gives $E_{t+6}\le(31/35)E_t$ on each successful block.

**One known erasure costs two more visits per phase, except when $n=3$, when one suffices.** Fix the signs before listening. Count visits within one phase, writing $a=p/g,b=q/g$ and $\alpha,\beta$ for the two sign streams. The first $n$ readings must suffice on their own if the only extra reading is lost. Assume that cycle is negative. Sending the heads at zero both ways around the returns gives

$$3y_n=-\alpha_b y_b-\beta_a y_a+V y_0+(U-V)x_0,\qquad U=\alpha_b\beta_0,\quad V=\beta_a\alpha_0.$$

* Match $U=V$: only slots $0,a,b$ enter. At $n=2$ the two coincident terms cancel by negative parity. Only at $n=3$ does this check cover every slot.
* Oppose $U=-V$: the $y_0$ term cancels against its coefficient in $2x_0$. All other slots enter: even at $a,b$ the weights are at least two, or three against two coincident terms. Oppose again one visit later. Each opposition toggles the cycle sign as the window slides (remove two launch signs, insert two), so the window starting at two is invertible. It covers the missing case of slot zero by undoing two ticks.

Choose the two new launch signs at each slide to match for $n=3$ or oppose twice otherwise. This takes $D+g$ readings for $n=3$ and $D+2g$ otherwise; one fewer leaves at least one phase short. The missing position must be known; this does not locate an undetected error.

### Can the echo locate a bad reading without being told where?

**Not at fixed extra cost.** For arms $(g,bg)$ with $b\ge6$, the sharp
deadline for correcting one arbitrary amplitude error is $(2b-1)g$ samples.
That is $(b-2)g$ extra, versus $2g$ for a marked erasure. The signs are
fixed in advance. Only the recorded output can be wrong, not the launch,
timing or arm length. Use exact rationals, no input and no second run.

**One tick short.** Count from zero within the last phase. Only $2b-2$
visits are available. Start empty except for two long cells due at $b-2,b-1$,
holding $3,\alpha$ where $\alpha$ is the first of those two short launch
signs. They emit $2,2\alpha$: the short head returns as $2\alpha$, then
its next launch is zero. Neither long launch returns in time. A tape
with just the first pulse fits both this fill and the empty one with one
bad reading each, for **any** sign schedule.

**Turn the short arm into a running sum.** In each phase leave its signs
positive. Set long signs to $(-1)^{b+1}$ except at launch 2, where the
sign is reversed. Write $z_i=(-1)^i y_i$ and $u_i=(-1)^i A_i$. Then
$u_{i+1}=u_i-z_i$. For $0\le i\le h=b-2$ form

$$R_i=z_i+2\sum_{i<j<i+b}z_j+3z_{i+b}.$$

On a clean tape these are all zero **except** $R_2=4u_2-2z_2$.
Indeed the demodulated long head is $3z_i/2-u_i$; at $i+b$ it is
$-(u_i-z_i/2)$, with the opposite sign for $i=2$. Substitute the short
running sum. The one exception buys the initial head in place of a check.

**Locate by the two end checks.** Discard check 2 for now. An error in
$z_j$ changes the checks by its signed size times one column. Its entries
at $(0,h)$ are:

| Position | End coefficients |
|---|---|
| $0\le j<h$ | $(1,0)$ at zero, otherwise $(2,0)$ |
| $h,b-1,b$ | $(2,1),(2,2),(3,2)$ respectively |
| $j=b+k$, $0<k\le h$ | $(0,3)$ at the end, otherwise $(0,2)$ |

Both checks zero means no error. Otherwise their ratio identifies the
middle positions or tells which tail to inspect. The left tail gives
twos ending with a one at $j$, the right tail a three at $k$ followed
by twos. If the edge fell on skipped check 2, only twos remain. Since
$h\ge4$, at least two of them survive, distinct from a lone end check.
Thus every column has a different direction. Divide by the indicated
coefficient and subtract the error. On the repaired tape recover $u_2$
from $R_2$, then $A_0=u_2+z_0+z_1$ and $B_i=3y_i/2-A_i$ for $i<b$.
Sliding sums take linear work and the checks fit in the fill buffer.

[Replay](https://github.com/infimalabs/morph/blob/HEAD/examples/harmonic_read/echo.rs) with
`cargo test --locked --offline --features experimental --example harmonic_read scattering`.
The FIFO supplies basis fills and a mixed fill. The check corrupts every
position in turn, including the last, and compares the entire restored
tape and both queues. The deadline proof is for this arm family, not all
coprime ratios. Only 2 and 3 must be invertible: the three middle
directions have pairwise determinants 2, 1 and −2, and the tail edges
differ from their interiors by one. Thus the same proof works over any
field of characteristic other than 2 or 3.

### How much of a dropout can the same recording survive?

**Exactly $g$ consecutive sample positions**, even when the start is
unknown. The phases interleave: each sees at most one bad reading.
At span $g+1$ the two pulses in the one-tick-short construction can
both be lost. The last tick now shows one long echo of magnitude $2/3$.
That record is indistinguishable from silence with the echo forged.
Nor does the guarantee cover two widely separated errors: keep only
the first pulse instead. Hiding the second and the echo costs two
changes $(b-1)g$ ticks apart; forging the first from silence costs one.

**To cover $2g$ consecutive positions**, use the first block as a detector.
Within each phase at most two adjacent readings can be wrong. Two distinct
check columns are independent, so if all checks vanish, trust the block.
Otherwise skip visit $2b-1$ and take $b+1$ readings starting at $2b$.
This block must be clean: a burst that touched the first cannot cross the
skipped visit. Reverse the usual long sign at launch $2b$ as well as 2,
precommitted. The new block's first check now gives its starting short
head by the same formula. Recover the queues there and rewind: undo the
launch signs on the two tails $l,r$, then $y=2(l+r)$, so the previous
heads were $y-l,y-r$. This needs no new input or repeat run.

The [FIFO test](https://github.com/infimalabs/morph/blob/HEAD/examples/harmonic_read/echo.rs) moves both burst sizes
across every start, including the guard. The longer deadline $(3b+1)g$ is
sufficient, not proved minimal. In fact $(2b+1)g$ is necessary: one more
visit after the first deadline still leaves only two consecutive return
positions in the last phase to forge against the original pair. At one
tick short of $(2b+1)g$ that phase has only $2b$ visits.

### Does recovery guarantee drainage?

**Reading once is not draining.** For unit arms starting at $(1,1)$, one A flip gives the identifying tape $(4/3,0)$ but leaves energy $2/9$ circulating forever. For a prescribed infinite schedule, every real fill drains iff each phase has infinitely many negative cycles in its **sliding** windows of $n$ phase visits. Each such window strictly contracts that phase by the ledger and injectivity. There are finitely many sign patterns; take disjoint windows. Conversely, if all later cycles in a phase are positive, start a silent nonzero fill there. Sliding by one visit leaves a connected path of $n-1$ old vertices, so the next positive cycle extends the silent heads consistently. Earlier undriven ticks are invertible (the two-arm scatter has eigenvalues $1/3,-1$ before signs), so some initial fill reaches it. With unit arms, flipping A on odd ticks alone drains even though every block starting on an even tick misses the flip's return.

**Wrapped words.** Modulo $2^k$ with $k\ge2$, three is invertible. Even a successful schedule leaves exactly $D+g$ invisible bits. Zero output means opposite heads modulo $2^{k-1}$, so the top bit of each cell is free. In that smaller ring a negative lap forces $2A=0$, leaving one more bit per phase. Either choice equals its negative: no later sign change can expose it.

The `scattering` replay above checks recovery and missed phases against the same energy ledger.

## Ordered steps and signed fit

Unlike [energy of paired readings](acquisition.md#sensealignm-and-sensealigng), these measurements depend on order.

For a verified block $z_0,\ldots,z_{n-1}$ of planar pairs, put $d_i=z_{i+1}-z_i$. The ordered summary keeps $M=\sum_i d_i d_i^\mathsf{T}$, the maximum $\|d_i\|^2$ (absent if there is no step), and $S=\sum_i\det(z_i,z_{i+1})$ over the open path. A late direction reads $u^\mathsf{T}Mu$; normalization uses the same checked comparison as for raw pair energy. Neither maximum nor sum identifies where a step happened. If the rows are accelerations, squared steps are squared sampled jerk only for unit ticks in the stated units.

For consecutive nonempty blocks $L,R$, let $r$ be the last pair of $L$, $s$ the first of $R$, and $d=s-r$. The combined edges consist exactly of the left edges, $(r,s)$ and the right edges. Thus add $dd^\mathsf{T}$ to the sum of the two matrices, take the maximum over both peaks and $\|d\|^2$, and add $\det(r,s)$ to the two sweeps. Retain the outer endpoints; a verified empty block adds no edge. This partitions the same edges under any successful grouping, though checked signed arithmetic can refuse a different grouping. Both scans read $2n$ input scalars. For a single known query, retain only the previous pair and the relevant running value. The ordered summary retains nine numeric slots per nonempty block (four endpoint coordinates, three matrix entries, one peak and one sweep, with absence represented separately) plus the binding; join reads only the two summaries.

With $z=x+iy$, $\operatorname{Im}(\bar z_i z_{i+1})=\det(z_i,z_{i+1})$. Let $R_\pm$ rotate by $\pm90^\circ$ about the calibrated origin and $E_\pm=\sum_i\|z_{i+1}-R_\pm z_i\|^2$. Expanding each square gives $E_- - E_+=4S$: positive $S$ favors $+90^\circ$, negative favors $-90^\circ$, zero is a tie. This only compares two specified fits to the observed steps. Reversal negates $S$ and leaves the difference Gram and peak unchanged.

In the [packaged replay](../clients/budget-caller/tests/paired_projection.rs), $a=(1,2), b=(2,1)$ give open orders $(a,-a,b,-b)$ and $(a,b,-a,-b)$ with the same endpoints and raw Gram, but squared change totals $58,22$ and peaks $20,18$. For the first order the two raw residuals are $24,36$; reversal swaps them. Adding $(2,0)$ to the first order changes $S$ from $3$ to $-3$ without changing a difference. Adding the last-to-first edge instead erases this particular open signal, not every signed sweep. No uncalibrated direction, winding, between-tick bound or forecast follows.

**Uncertain origin.** Save $S$ about nominal zero and the signed endpoint displacement $d=z_{n-1}-z_0$ from the same verified block. The [translation rule on `Transitions::signed_sweep`](../../src/moment.rs) gives $S(o)=S-\det(o,d)$. For one fixed unknown origin $o$ in a certified closed box centered at $c$ with half-widths $h_x,h_y$, the linear correction attains its extremes at corners: the midpoint is $S-\det(c,d)$ and the radius is $|d_y|h_x+|d_x|h_y$. The score gap is four times this interval. Choose a strict winner only if the whole interval has its sign; $[0,0]$ is a guaranteed tie, while any other interval containing zero refuses a strict verdict. Use checked arithmetic on the saved three scalars; a single known-origin query can instead sum the two residuals directly. The caller verifies adjacency, shared units and frame, and a single common origin bound, not per-row drift. The packaged `a_fixed_origin_box_can_preserve_or_refuse_a_turn` replay checks the formula against raw residuals at every corner, including a closed return with $d=0$ and nonzero sweep.
