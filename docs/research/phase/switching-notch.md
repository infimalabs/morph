# Can two reusable delay settings reject a moving tone?

## What holds still, and what switches?

Send the same input down two paths at the same wave speed. Average their signed outputs, with equal amplitude regardless of path length. A unit of length takes one unit of time to traverse. For a steady frequency $f$ in cycles per time unit and delays $d,e$, the power at the sum port relative to a perfectly aligned pair is $\cos^2(\pi f(d-e))$. A zero at the sum port does not mean both waves vanished: the difference port carries the tone. This is signal accounting, not a passive-device efficiency claim.

**GA card · where the rejected tone goes.** For unit phase vectors $u,v$ separated by $\delta$, the scalar part of $uv$ is $u\cdot v=\cos\delta$. The ports $(u+v)/2$ and $(u-v)/2$ have squared lengths $(1+\cos\delta)/2$ and $(1-\cos\delta)/2$: they add to one. At $\delta=\pi$ the sum is silent and the difference has unit amplitude. This steady-tone identity does not price a switch or bound the transient.

The [two plastic power partitions](../handbook/arithmetic.md#how-many-ways-can-two-powers-make-one) share **three** sections, $A=\rho^{-3}$, $B=\rho^{-4}$ and $C=\rho^{-5}$, adding to one. Keep A and C continuously driven. Put B after C and take A directly (~57:43), or put B after A and take C directly (~75:25). A transition changes **two selector connections** (B's input and the direct output); no section is replaced. The output from B still carries whichever branch fed it one B-delay ago.

For a specified frequency $f$, choose a path difference of $1/(2f)$ to cancel it. Conversely, a device with the same lengths, gains and connections gives the same response regardless of how its lengths were chosen.

## What if the frequency estimate is lost on return?

The estimator can forget the tone while the line still carries a wave from the old setting. Until that wave exits, its output is not the steady response of either new path pair. Evaluate interference and wanted distortion over the transition separately from the held-tone null; the cosine identity ranks neither switch policies nor reacquisition times.

## Where does a coherent tone go with three exits?

Split unit power equally among three equal-gain delay paths. Read all three outputs of a normalized Fourier combiner on one clock. With path delays $d_0,d_1,d_2$, set relative phases in cycles to $\theta_j=f(d_j-d_0)$. Port $k$ has amplitude $\frac13\sum_{j=0}^2 e^{2\pi i(\theta_j-kj/3)}$. The common delay contributes only a common phase. The three characters are orthogonal, so the output powers sum to one. A dark port need not mean any power was lost.

To get all power at port $k$ the three unit phasors in that sum must align: $\theta_1\equiv k/3$ and $\theta_2\equiv 2k/3$ modulo one. For delays $(c,\gamma c,\gamma^2c)$ with $c>0$ and $\gamma=\rho$ or $\phi$, the differences are $d=(\gamma-1)c$ and $(\gamma+1)d$. At any nonzero $f$, exact alignment would make both $fd$ and $f(\gamma+1)d$ rational, contradicting irrationality of $\gamma+1$. An exact dark port would also require both phases rational, since three unit phasors with zero sum are an equilateral triple. These exclusions of exact values are not lower bounds on how close a tone can come.

At $f=1/(3d)$ the first relative phase fits port one exactly. The third phasor there is detuned by $(\gamma-1)/3$ cycles, giving target power $(5+4\cos(2\pi(\gamma-1)/3))/9$. A commensurate arrangement with differences $d,2d$ sends all power to port one at that frequency. As a coherence control, independently average each relative phase over the three equally spaced phases; this kills every interference cross term, leaving one third at every port. It gives the same mean powers as independent uniform phases.

Replay: `cargo run --locked --offline --features experimental --example frame_rulers -- --three-ports`. It prints both morphic arrangements, the commensurate control, and the independent-phase average. This measures routing in a stipulated steady, lossless linear combiner, not physical diffraction, transit time, switching work or near-field effects.

## Can two modes look identical outside but different inside?

Give an external detector only the branch powers $|a|^2,|b|^2$ of two coherent classical modes. Internally, a lossless combiner reads $|a\pm b|^2/2$; another setting shifts the second mode by a quarter turn and reads $|a\pm ib|^2/2$. For $(a,b)=(1,1)$ and $(1,-1)$ the outside reads $(1,1)$ in both cases. Inside, the balanced outputs swap from $(2,0)$ to $(0,2)$. For $(1,i)$ and $(1,-i)$ the balanced outputs agree, but the quarter-turn setting distinguishes them. Uniformly averaging four relative phases gives $(1,1)$ in **every** setting: the contrast vanishes, not the power.

Each pair sums to $I=|a|^2+|b|^2$. Divide its power difference by $I>0$: the direct pair gives $z=(|a|^2-|b|^2)/I$, the balanced pair gives $x=2\Re(\bar a b)/I$, and the quarter-turn pair (minus port **minus** plus port) gives $y=2\Im(\bar a b)/I$. Thus $x^2+y^2+z^2=1$ for each coherent preparation. With $I$ and repeatable calibrated preparations the three readings recover both magnitudes and their relative phase wherever both are nonzero; the common phase remains unobservable. This is the same sphere algebra as a pure two-state Bloch vector, not evidence of quantum randomness or nonlocality: the model assigns both classical amplitudes throughout, and an outside observer with the same analyzer gets the same readings.

Replay `cargo run --locked --offline --features experimental --example frame_rulers -- --phase-ports`.

### What must cross a fold?

Packing $(a,b)$ into one two-coordinate object loses nothing. Replacing it by $(|a|^2,|b|^2)$ does: the unnormalized sum power is $|a|^2+|b|^2+2\Re(\bar a b)$. A common phase drops out, but two independent phases do not. If the two sides turn by known units $u,v$, the bridge $\bar a b$ turns by $\bar u v$. A turn of a whole child acts by the same rule as a turn of one leaf.

For an exact finite example, let each labeled input be zero or one of the four Gaussian units. A nonempty active group picks a unit leaf $p$ as its local frame and keeps the sum $L=\bar p\sum a_j$. To join it to a group with frame $q$ and sum $R$, keep frame $p$ and form **$L+(\bar p q)R$**. The balanced and quarter-shifted ports above supply the bridge; two child powers alone do not. Applying the same rule twice gives the same unnormalized power for $(a+b)+c$ and $a+(b+c)$ without choosing an external phase.

Three labeled unit inputs have 64 configurations, or **16** modulo common quarter-turn: two relative quarter-turns suffice to reopen every relative read. Each aggregate instead stores a frame label and two integer sum components. That suffices for its sum, not for later independent changes to its leaves without their residuals or fresh reads. A known all-zero child needs no frame. Opposed active leaves can sum to zero **with** a frame; missing input establishes neither case. This is a pure coherent preparation (its nonzero correlation matrix has rank one), not a statement about mixed states or an indefinite metric. Replay the [exact controls](../../../examples/frame_rulers/beam_fold.rs) with `cargo test --locked --offline --features experimental --example frame_rulers beam_fold`.

## Can two active partners sound like one on the port clock?

Let the port read $y(t)=u\cos(\pi t/(2T))+v\cos(5\pi t/(2T))$, with known phases and nonzero gains absorbed into the two unknown signed amplitudes. Neither partner is switched off. At every native tick $kT$ the phases differ by $2\pi k$: the entire tape is $(u+v)(1,0,-1,0,\ldots)$ with the four-tick pattern repeated. Thus $(2,-1)$ and $(-3,4)$ give identical tapes. Even $(2,-2)$ sounds silent at every tick although it reads $2\sqrt2$ halfway through the first tick. The port identifies **one sum**, not one of the partners.

Keep the same connections and take an extra sample at $T/2$. Its row is $(1,-1)/\sqrt2$, so it reads the difference as well as the first sample reading the sum. More generally, if the extra row is $(a,b)$, the determinant is $b-a$. Equal columns cannot be separated. Otherwise, with independent absolute errors at most $\epsilon$ on both readings, the worst component error in the recovered pair is $\epsilon(1+\max(|a|,|b|))/|b-a|$. Refuse a requested accuracy tighter than this bound: a tiny offset can break the exact alias without making the answer useful.

This is a calibrated sampling control, not evidence that a native clock spontaneously takes these frequencies. Fix the clock independently before comparing sources. In particular two known **positive growth factors** $\rho$ and $\phi$ do not alias this way: their columns on ticks zero and $k>0$ have nonzero determinant $\phi^k-\rho^k$. Unknown oscillator phases are a different inverse problem. No quantum uncertainty, measurement backaction, or instantaneous propagation is implied. Replay `cargo test --locked --offline --features experimental --example frame_rulers partner_clock`.

**What if no change of clock helps?** Put a grounded mass $M$ between two equal masses $m$. Give each side a grounding spring of stiffness $b>0$ and a bilateral spring of stiffness $k>0$ connecting it to the center. For center grounding stiffness $b_0>0$, the force balance is
$$M\ddot C=k(L+R-2C)-b_0 C,\qquad m\ddot L=k(C-L)-bL,\qquad m\ddot R=k(C-R)-bR.$$
Exchanging left and right preserves all three equations and the center read. For example, from rest, $(L,C,R)=(3,0,1)$ and $(1,0,3)$ give the **same moving center for all times**, not merely at selected ticks. A labeled left displacement reading separates these starts immediately if its absolute error is less than one displacement unit. At equality the two error intervals touch.

The difference motion $(A,0,-A)\cos(\sqrt{(b+k)/m}\,t)$ exerts opposite, nonzero forces on the center except at its zero crossings. Changing the common side mass or stiffness changes its frequency, not its invisibility. Change **only** the right grounding stiffness to $b+\delta>0$ instead: from the same opposed displacements at rest, $C(0)=\ddot C(0)=0$ but $C^{(4)}(0)=k\delta A/(Mm)$. A real asymmetry therefore leaks into the center; a sufficiently coarse instrument can still miss it. This is loss of a partner label under exchange symmetry, not loss of a force or quantum uncertainty. Replay `cargo test --locked --offline --features experimental --example pump_entry matched_spring_partners`.

## Can one voltage tap hear the plastic ratio?

**Yes, across two circuits.** In common time and impedance units, connect two grounded capacitors $1/u,1/v$ by a unit inductor. Put a conductance $b/v$ across the second capacitor. Start with zero voltages and unit current from first to second, then leave the circuit undriven. The [ideal component laws](https://eng.libretexts.org/@go/page/7650) give
$$\dot V_1=-uI,\qquad \dot V_2=vI-bV_2,\qquad \dot I=V_1-V_2.$$
Stored energy $(V_1^2/u+V_2^2/v+I^2)/2$ falls at rate $bV_2^2/v$. The first voltage alone has Laplace transform
$$\widehat V_1(s)=\frac{-u(s+b)}{s^3+bs^2+(u+v)s+ub}.$$

Set $b=2$. For $(u,v)=(17/54,1/54)$ the denominator is $(s+2/3)^3-(s+2/3)+1$; for $(1/2,1/2)$ it is $s^3+2s^2+s+1$. Thus each [plastic root](../../math/plastic/modes.md#the-step-as-a-screw-about-the-growth-pole) $z$ gives poles $-2/3-z$ and $-z^2$, respectively ($z^2(z^2-1)^2=1$). Neither numerator cancels a pole. The real pole dies fastest in each. Since the complex roots have real part $-\rho/2$, squaring multiplies their imaginary magnitude by $\rho$. **The second ring-down frequency is $\rho$ times the first.** Open both shunts instead: $b=0$ cancels the zero pole and gives frequencies $\sqrt{u+v}$ in ratio $\sqrt3$.

The replay evolves the component equations and reads only $V_1$ at times 16 through 19, after the fast transient has faded. For four samples $a,c,d,e$ of a single damped cosine, its second-order recurrence gives $\cos\omega=(cd-ae)/(2\sqrt{(c^2-ad)(d^2-ce)})$ at unit spacing. This needs $0<\omega<\pi$ and both factors resolved above noise and residual transient. A late, nearly silent trace need not suffice. This predicts frequencies, not handedness or a hardware measurement; check component tolerances, probe loading and the common clock before comparing. Replay `cargo test --locked --offline --features experimental --example frame_rulers passive_voltage`.

## What would turn hidden interference into evidence of entanglement?

Two classical fields can cancel at a common port while internal taps see both. Their relative phase controls the cancellation; that is not an entanglement witness. For a quantum comparison take two independently addressed ions in one trap. Initialize their qubits in $|00\rangle$, rotate the first into $(|0\rangle+|1\rangle)/\sqrt2$, and apply a controlled NOT mediated by shared motion to prepare $\Phi^+=(|00\rangle+|11\rangle)/\sqrt2$. Prepare anew for each trial. Read both ions individually in $Z$, or apply a local basis rotation to each before reading to measure $X$ on each. Calibrate the basis rotations and joint outcome errors. Changing one shared classical port’s setting does not establish two trusted local measurements.

In outcome order $++,+-,-+,--$, $\Phi^+$ and the incoherent half-$00$, half-$11$ mixture give the same $ZZ$ probabilities $(1,0,0,1)/2$. Both give fair single-site $X$ outcomes. But $\Phi^+$ gives $(1,0,0,1)/2$ in $XX$, the mixture gives $(1,1,1,1)/4$, and changing the relative sign to $\Phi^-$ gives $(0,1,1,0)/2$. It takes a **joint** reading in a second basis to see this phase; more $ZZ$ data cannot separate these preparations.

Any separable two-qubit state satisfies $|\langle XX\rangle|+|\langle ZZ\rangle|\le1$. For a product state, the left side is $|a_x b_x|+|a_z b_z|$, bounded by $\sqrt{a_x^2+a_z^2}\sqrt{b_x^2+b_z^2}\le1$ for the two Bloch vectors. A convex mixture preserves the bound by the triangle inequality. In the noise model $v|\Phi^+\rangle\langle\Phi^+|+(1-v)I/4$, both correlators equal $v$; this witness certifies entanglement exactly for $v>1/2$. Given error bounds on measured correlators instead, subtract each error from the corresponding absolute value, floor at zero, and certify only if the sum of those lower bounds exceeds one. Failure to exceed one is inconclusive, not a proof of separability.

Replay `cargo test --locked --offline --features experimental --example frame_rulers bell_witness` for the exact joint distributions, product and phase-sign controls, and the noise and resolution boundaries. This is a trusted two-qubit witness, not a loophole-free Bell test or a report of hardware measurement.

### Can the same correlation volume give opposite CHSH answers?

**Yes, even with the same four settings.** The volume uses all three widths of a two-qubit correlation ellipsoid. The best CHSH score uses only the two widest. A plastic stretch can trade one width for the other two without changing the volume.

For each preparation write $T_{ij}=\langle\sigma_i\otimes\sigma_j\rangle$ for the nine spin correlations in right-handed Pauli axes $X,Y,Z$. The image of the unit ball under $T$ has volume fraction $|\det T|$. Keep the sign as $D=-\det T$, positive for $\Phi^+$.

Start with $T=\operatorname{diag}(s,-s,r)$, $0\le s\le r\le1$, so $D=rs^2$. To prepare it, mix the Bell states $\Phi^\pm=(|00\rangle\pm|11\rangle)/\sqrt2$ with weights $(1+r\pm2s)/4$ and $\Psi^\pm=(|01\rangle\pm|10\rangle)/\sqrt2$ with weight $(1-r)/4$ apiece. All four weights are nonnegative.

Fix $A_0=Z,\ A_1=X$ on one side and $B_{0,1}=(Z\pm X)/\sqrt2$ on the other. In each setting pair measure the fraction of equal results minus the fraction of unequal results on [all trials](#does-a-threshold-improve-the-source-or-just-select-different-trials). In order $00,01,10,11$ the predictions are $(r,r,s,-s)/\sqrt2$. Adding with signs $+,+,+,-$ gives $S=\sqrt2(r+s)$. The local bound is $|S|\le2$.

Put $t=1/\rho$. The [plastic step](../../math/recurrences/rulers.md#plastics-cubic-cassini-identity) multiplies an axial coordinate by $\rho$ and a complex coordinate by $\beta$ with $|\beta|^2=t$. Take $r$ as the axis and $s$ as the complex magnitude, removing the phase in preparation. This gives three different mixtures with **the same $D=t^6$**:

| $r$ | $s$ | Best spin score squared, divided by four | Fixed settings |
|---:|---:|---:|---:|
| $t^2$ | $t^2$ | $2t^4<1$ | $S<2$ |
| $t$ | $t^{5/2}$ | $t^2+t^5<1$ | $S<2$ |
| $1$ | $t^3$ | $1+t^6>1$ | $S>2$ |

The first two inequalities follow from $t^2+t^3=1$. The last fixed score beats two since $1/t^3=1+\rho<1+\sqrt2$. **These are predictions for separate preparations**, not measurements or a quantum evolution: another step would demand $\langle ZZ\rangle=\rho>1$.

**If only the volume survives.** Let $S_{\max}$ maximize $|S|$ over local projective spin directions, [not constant outputs](https://arxiv.org/html/2109.09890v3#S3.SS1). For any physical two-qubit state, $D\le0$ rules out a violation. For $0\le D\le1$ the exact range is

$$2\sqrt2\,D^{1/3}\ \le S_{\max}\le\ 2\sqrt{1+D}.$$

Thus $D>1/(2\sqrt2)$ guarantees some settings beat two. For every $0<D\le1/(2\sqrt2)$ either answer is possible. At the threshold the lowest possible optimum is exactly two. If the full $T$ is available, its two largest singular values decide.

To see why, rotate the two local frames to put $T=\operatorname{diag}(x,-y,z)$ with $1\ge x\ge y\ge|z|$; proper rotations leave $D=xyz$ unchanged. The [Horodecki criterion](https://doi.org/10.1016/0375-9601(95)00214-N) gives $S_{\max}^2/4=x^2+y^2$. This is at least $2xy\ge2|D|^{2/3}$. For the other direction the probability of $\Phi^-$ in these frames is $(1-x-y+z)/4$, even with nonzero local means. Hence $z\ge x+y-1$ and

$$1+D-x^2-y^2\ \ge\ (1-x)(1-y)(1+x+y)\ \ge\ 0.$$

For attainability use the mixtures above. Increase $r$ from $D^{1/3}$ to $1$ with $s=\sqrt{D/r}$ (use $s=0$ for $D=0$). Then $r^2+s^2$ runs continuously from one bound on $S_{\max}^2/4$ to the other. At $D=1$ the bounds meet at $S_{\max}=2\sqrt2$: all three widths are one and the probability of $\Phi^+$ in the rotated frames is one.

Entanglement is a different decision. For a separable state $T$ is a mixture of outer products of two Bloch vectors of lengths at most one. By the triangle inequality for the sum of singular values, $x+y+|z|\le1$, so $|D|\le1/27$ by arithmetic–geometric mean. Equal mixing of products correlated along $X,Z$ and anticorrelated along $Y$ attains $D=1/27$. **All three plastic examples are entangled**; only the last can violate CHSH.

**Where is the peak?** In local Schmidt bases a pure pair $\sqrt{1-u}|00\rangle+\sqrt u|11\rangle$ has $r=1,\ s=2\sqrt{u(1-u)}$. Thus $D=4u(1-u)$ is squared concurrence and the [pure-state score](https://arxiv.org/abs/quant-ph/0112012) attains the upper bound. If we *choose* this probability $u$ as the [seven-tick chord parameter](../../math/recurrences/rulers.md#is-a-midpoint-a-tangent-contact), the normalized excess is $F=(1-2u)D$. Its derivative is $4-6D$. At both turning points $D=2/3$; maximal entanglement is at the **crossing** $u=1/2$, not the crest. The recurrence supplies neither qubits nor a preparation.

**What does the six-sphere projection tell us?** Take the [normalized pair](../recursive/dimension-dial.md#a-quadratic-three-ball-shadow-of-the-six-sphere) $a=(\tau,u)$, $b=(0,v)$ as two real amplitude rows. Express both in an orthonormal basis of a plane containing them, losing no power. This gives a pure two-qubit model. The two eigenvalues of the row Gram matrix $G$ are the Schmidt probabilities, so

$$D=4\det G=|2a\wedge b|^2=|2\tau v|^2+|Q|^2,\qquad Q=2u\times v.$$

**Every point of the projected ball can hide the maximum.** At fixed $Q$ of length $q$, the exact range is $q^2\le D\le1$. Choose orthonormal $e,f$ with $Q=q\,e\times f$. Move the part parallel to $f$ into the hidden coordinate:

$$ (\tau,u,v)=\frac{1}{\sqrt2}\big(\sqrt{1-q^2-k^2},\ q e+k f,\ f\big),\qquad 0\le k\le\sqrt{1-q^2}. $$

The cross product stays fixed while $D=1-k^2$ covers the interval. Even knowing $\tau$ need not settle it: $(1,e,0)/\sqrt2$ and $(1,0,e)/\sqrt2$ both give $Q=0$, but their best scores are $2$ and $2\sqrt2$.

On the equator $\tau=0$ the radius alone gives $S_{\max}=2\sqrt{1+q^2}$. Equal lengths and perpendicular rows reach $2\sqrt2$. The [stationary plastic pair](../../math/recurrences/steps.md#can-two-turning-triples-give-a-stationary-area) in its original coordinates falls short: $1+\beta^2+\beta^4\ne0$ means the two rows are not both perpendicular and equally long. The same radius today need not predict tomorrow's: the two equatorial examples at $4/5$ in the projection proof move to $4/9$ and $4/6$ after one normalized plastic step. The scores assume access to the row and plane analyzers. A classical pair of vectors alone is not a pair of quantum systems.

Replay the [Bell mixtures, exact plastic comparisons and chord](../../../examples/frame_rulers/three_ports.rs) with `cargo test --locked --offline --features experimental --example frame_rulers correlation_volume` and the [projected and full areas](../../../examples/dimension_dial/area.rs) with `cargo test --locked --offline --example dimension_dial quadratic_shadow`.

### Does a threshold improve the source or just select different trials?

Give two local readers the same uniform phase \(\lambda\), independent of their settings. At angle \(\theta\), a reader reports the sign of \(\cos(\lambda-\theta)\) when its magnitude exceeds a fixed \(c\in[0,1]\), otherwise no click. This is a **continuous** shared variable, not a single fair bit. For the all-trial score assign each no-click zero. For each phase, local scores in \([-1,1]\) obey \(|A_0(B_0+B_1)+A_1(B_0-B_1)|\le2\); averaging over one common source preserves the bound. Conditioning on both clicks separately for each setting pair changes that average.

Put \(a=\arcsin c\) and fold the angular separation to \(0\le\delta\le\pi\). Per half-turn, the same-sign and opposite-sign intervals have lengths \(\pi-\delta\) and \(\delta\). Each surviving interval loses \(a\) at both ends. Thus its accepted lengths are \(h=[\pi-\delta-2a]_+\) and \(j=[\delta-2a]_+\), where \([x]_+=\max(x,0)\). The joint retained fraction is \(f=(h+j)/\pi\). The all-emission correlation is \((h-j)/\pi\); the coincidence correlation is \((h-j)/(h+j)\), **undefined** when \(h+j=0\).

Use \(0,\pi/2\) against \(+\pi/4,-\pi/4\) with CHSH signs \(+,+,+,-\). Three pairs have \(\delta=\pi/4\); the fourth has \(3\pi/4\) and exchanges \(h,j\). They have the same retained *fraction*, not the same retained phases.

| Cut angle \(a\) | Joint fraction \(f\) | Coincidences only \(S_{\rm post}\) | Every emission \(S_{\rm all}\) |
|---|---|---|---|
| \(0\le a\le\pi/8\) | \(1-4a/\pi\) | \(2/f\) | \(2\) |
| \(\pi/8<a<3\pi/8\) | \(3/4-2a/\pi\) | \(4\) | \(4f\) |
| \(3\pi/8\le a\le\pi/2\) | \(0\) | undefined | \(0\) |

The conditional score exceeds 2 for any positive cut with coincidences. It first reaches \(2\sqrt2\) at \(c=\sin[\pi(1-1/\sqrt2)/4]\), first reaches 4 at \(c=\sin(\pi/8)\), and ceases to exist at \(c=\sin(3\pi/8)\). Each arm retains \(s=1-2a/\pi\) of **emissions**. On the first interval \(s=(1+f)/2\); the symmetric conditional efficiency is \(\eta=P(B\text{ clicks}\mid A\text{ clicks})=f/s\), also equal with the arms swapped. Then \(4/\eta-2=2/f\): the threshold model attains the [Garg–Mermin conditional-efficiency bound](https://doi.org/10.1103/PhysRevD.35.3831) in this interval, with \(\eta=2(\sqrt2-1)\) at \(2\sqrt2\) and \(\eta=2/3\) at 4. This does not make the two arms' losses independent. The [Larsson–Semitecolos](https://arxiv.org/abs/quant-ph/0006022) \(2/3\) threshold concerns two-site Clauser–Horne inequalities at perfect visibility under their detection model, not this setting-conditioned sample.

**Audit a record before computing a score.** Freeze the settings, threshold, exposure epochs and pairing rule before acquisition; retain timestamps, calibration and provenance. In each setting pair tally all nine outcomes in \(\{+,-,\varnothing\}^2\) against its independently recorded trial count \(N\). Use the four two-click cells to obtain same count \(H\) and opposite count \(J\); report each arm's clicks over \(N\), \((H+J)/N\), coincidences over each arm's clicks, \((H-J)/N\) and, only when defined, \((H-J)/(H+J)\). Combine the four setting correlations, not pooled counts.

Applied to the **published coincidence summary** of [Weihs et al. (1998)](https://arxiv.org/html/quant-ph/9810080v1): the authors report 14,700 coincidences in 10 seconds, a 6 ns coincidence window and \(S=2.73\pm0.02\). Their stations did record individual detections; the published coincidence summary is not a log of all emissions with settings and no-clicks. Verdict for an all-trial score: **insufficient record**. Neither elapsed time nor a quoted detection efficiency supplies the missing setting-specific denominators. This is not a rescore or a claim that the threshold model explains their data.

A shared fair bit returned as both \(X\) and \(Z\) on both sides scores \(XX+ZZ=2\) with no entanglement. The separable bound of one above relies on trusted incompatible qubit observables, not the names of the settings. Nor is the [single six-port field's \(2\sqrt2\) score](salem/ladders.md#can-two-motions-hidden-from-the-center-show-a-chsh-correlation) a two-party trial. Replay the local threshold model with `cargo test --locked --offline --features experimental --example frame_rulers threshold_audit`.

### Qualifying a physical pair

**Not measured.** No authorized device record with the required settings, calibration and raw counts accompanies this comparison. A simulator, a published Bell-state fidelity or a device access plan does not qualify the pair.

**Freeze before acquisition.** Record the approved backend, two physical qubit IDs, entangler, native schedules, measurement basis rotations, bit order and signed parity convention (equal bits = +1). Do not choose the best pair or change a sign after inspecting outcomes. Run eight interleaved blocks in one registered calibration window, with 4,096 fresh preparations per block for each combination of basis ($XX,ZZ$) and preparation:

- **Coherent:** prepare $\Phi^+$; keep the same delay to readout as the control.
- **Dephased:** use the same entangler, then apply $I$ or $Z$ on one qubit. Randomly permute a balanced list of 2,048 tags of each kind per block and basis, independently of the outcomes. Retain the tags for audit but pool *all* outcomes to score the control.
- **No entangler:** retain the first local rotation, idle for the entangler duration and measure. The intended product $|+0\rangle$ has zero $XX$ and $ZZ$; a witness lower bound above one here invalidates the qualification.

Randomize circuit order within blocks. Interleave independent calibration standards for both local bases before and after each block. Preserve job IDs, timestamps, layout and schedule hashes, calibration records and all shots (or native counts per circuit, block and tag). Check requested against returned trials; do not discard missing, leaked or invalid outcomes to make a two-bit distribution. If the binary measurement model cannot account for them, do not score that run.

**Freeze the pass rule too.** Require simultaneous 95% coverage, full four-cell $ZZ$ total variation below .10, coherent-minus-dephased $XX$ above .50, and coherent signed $XX+ZZ$ above 1. For independent shots of the same prepared ensembles across the randomized basis settings, bound the sampling error of each event frequency by $e=\sqrt{\log(2M/.025)/(2N)}$, with $N=32{,}768$ trials per preparation and basis. Take $M=36$: every one of the 16 outcome subsets for each of the two $ZZ$ distributions, plus the even-parity event for coherent and dephased $XX$ and both product-control bases. Coherent $ZZ$ parity is already covered. The union bound spends .025 on sampling; reserve .025 for simultaneous independent calibration bounds. If drift, serial dependence or basis-dependent preparation defeats these assumptions, do not use this interval.

Let $\hat C=2n_{\rm even}/N-1$. From independent calibration require a worst-case absolute expectation bias $b_X,b_Z$ for the **joint** parity observables on the admitted states throughout the window. For example, a validated state-independent joint parity-flip probability at most $q$ contributes at most $2q$; basis misalignment and cross-talk need their own bounds. Basis-eigenstate counts alone do not bound coherent rotation error. Do not fit the allowances to the witness or replace raw counts by mitigated estimates.

1. For the *observed exterior readout*, require $\max_A|\hat p_{\rm coh}(A)-\hat p_{\rm deph}(A)|+2e<.10$, over all outcome subsets. Equal parity alone misses exchanges between `00` and `11`.
2. Require $\hat C_{X,\rm coh}-\hat C_{X,\rm deph}-4e-2b_X>.50$.
3. Require $\hat C_{X,\rm coh}+\hat C_{Z,\rm coh}-4e-b_X-b_Z>1$, with no product-control violation. Use strict inequalities; touching a threshold does not pass.

Report *not measured* for absent access or records, *unqualified calibration* for unsupported bias or sampling assumptions, *failed control* for an invalidating control, and *inconclusive* for intervals crossing a threshold. If an interval lies wholly on the failing side, report which requirement failed. Only a joint pass qualifies this pair at these settings. It neither demonstrates transport through a junction nor attributes coherence to a plastic recurrence.

### Can three readers recover a phase that every pair misses?

**Keep one parity bit per trial, but choose the basis before measuring.** At three distinct sites compare

$$|\psi_\theta\rangle=(|000\rangle+e^{i\theta}|111\rangle)/\sqrt2$$

with an equal classical mixture of those strings. Discard any one site. The cross terms vanish because $\langle0|1\rangle=0$, leaving the same pair in every case: half `00`, half `11`, with no coherence. No measurement of that pair distinguishes the preparations. Measuring all three in the original basis and then taking XOR also gives a fair bit.

For each fresh preparation, multiply the first site’s $|1\rangle$ amplitude by $e^{i\delta}$, apply a Hadamard at each site and measure the three bits. A string with $k$ ones has amplitude $(1+(-1)^k e^{i(\theta+\delta)})/4$, hence probability $(1+(-1)^k\cos(\theta+\delta))/8$. The mixture gives $1/8$ per string. The four strings within each parity class are equally likely, so the parity and setting suffice for this comparison.

| Probability of even parity | $0$ | $\pi$ | $+\pi/2$ | $-\pi/2$ | Mixture |
|---|---:|---:|---:|---:|---:|
| No shift | 1 | 0 | ½ | ½ | ½ |
| Shift $+\pi/2$ | ½ | ½ | 0 | 1 | ½ |

One ideal unshifted trial separates the promised alternatives $0,\pi$. For an unknown fixed phase, estimate even minus odd at both settings: $(\cos\theta,-\sin\theta)$ versus $(0,0)$. One setting always has a blind phase. With two, at least one absolute contrast is $1/\sqrt2$ or greater, with equality at $\pi/4$. Use repeated preparations and aligned phase references: a finite run cannot exclude the mixture with certainty, and a uniformly wandering phase reproduces it exactly.

**Moving a reader changes a different quantity.** Each pure state has two equal Schmidt coefficients $1/\sqrt2$ across every one-versus-two cut, hence one bit of entanglement. The mixture is separable despite the same pair readings. [Arithmetic tensor geometry, Appendix A, p. 96](https://raw.githubusercontent.com/openai/math/0a7d702ba75db81ba09de7600adeefcd637588c1/preprints/Arithmetic-tensor-geometry-December-11-2026/paper.pdf) gives the equal coefficients for the normalized code tensor at phase zero; a local phase leaves them unchanged. By Theorem 4.2 the shared binary index at $0,1,1/2+ih$ has geometric value $1/2+\sqrt{1/4+h^2}$ in bits, rising from 1 to $3/2$ as $h$ goes from 0 to $\sqrt3/2$. That price implies neither a coherent preparation nor physical gates implementing arbitrary local linear maps.

What if the readers have to throw away part of the state before choosing
the measurement? [Try the two-bit prediction](after-discard.md).
