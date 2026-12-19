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

### Can four readers discard a digit before choosing a basis?

**At \(4\to2\), preserve interference by mixing the tags before discarding
them. At \(6\to2\), relabeling is already enough.** In both cases positional
discard gives the correct printed parities. It need not preserve the outcome
of a later measurement.

Prepare the normalized equal-amplitude sum of the four-site words
\(x\in(\mathbb Z/m)^4\) with \(\sum_i x_i=0\bmod m\), as in the subgroup
construction in [Arithmetic tensor geometry, Appendix A](../../math/ladder/reader-shares.md#what-does-the-cut-rank-see).
Coherent preparation and calibrated local measurements are extra assumptions,
not consequences of the subgroup rank. Each site keeps \(r=x\bmod2\)
on **every basis input**, with tag \(y=\lfloor x/2\rfloor\). Sites may
change their own tag conditional on \(r\) before discarding it, with no
communication, shared auxiliary systems or postselection. On identically
prepared outputs, choose only after discard: read the full four-bit \(Z\)
word, or measure all four sites in \(X\) and count unanimous trials.

| Modulus | Positional tags | Best tag permutations | Coherent processing |
| --- | ---: | ---: | ---: |
| \(4\) | \(5/8\) | \(5/8\) | \(1\) |
| \(6\) | \(19/32\) | \(1\) | \(1\) (no mixing needed) |

The entries are probabilities of X unanimity, not device data. Every method
gives probability \(1/8\) on each even \(Z\) word and zero on every odd word.
Write \(\lvert E\rangle\) for the uniform coherent even word. On even support
the two unanimous \(X\) product states project to the same vector,
\(\lvert E\rangle/\sqrt2\), so their summed probability is
\(\langle E|\sigma|E\rangle\) for the reduced state \(\sigma\).

For positional tags the sum of the four tags is \(-|r|/2\bmod (m/2)\), where
\(|r|\) counts ones. For each allowed \(r\) there are \((m/2)^3\) fine words.
Two residue words have identical normalized tag states when their tag sums
agree and orthogonal states otherwise. Tracing out tags thus gives X unanimity
\(\sum_c n_c^2/8^2\), where \(n_c\) counts the residue words in sector \(c\).
The sector sizes are \(2,6\) at four and \(1,6,1\) at six.

- **At four:** Any bit-conditioned tag permutation adds an affine binary
  function of \(r\) to the carry parity. If its linear part changes on the
  all-ones word, each complement pair splits, giving \(4,4\). Otherwise
  it descends to a linear function on the four complement pairs. On those
  pairs the carry is zero at the zero pair and one at each of the other
  three; adding a nonzero linear character swaps the counts \(1,3\) to
  \(3,1\) (up to labels). Thus no permutation beats \(2,6\).
  Instead apply a Hadamard to each tag, then multiply the local
  \((r,\text{tag})=(1,1)\) component by \(i\). The Hadamards send the two
  tag parity sectors to \((|0000\rangle+(-1)^{|r|/2}|1111\rangle)/\sqrt2\).
  The local phases contribute \(i^{|r|}=(-1)^{|r|/2}\) on \(|1111\rangle\);
  the tag state now factors out independently of \(r\).
- **At six:** Use \(x\bmod3\) as the tag instead of \(\lfloor x/2\rfloor\).
  At each fixed \(r\) this is a permutation. The Chinese remainder
  decomposition makes the parity and tag-sum constraints independent,
  so the state factors without a basis rotation.

**Controls and limits.** A fully dephased source gives the same \(Z\) table
but only \(1/8\) X unanimity. At four, discarding first and trying the same
gate with fresh zero tags gives \(21/64\), not \(1\). At six, a late relabel
with fresh zero tags records the residue in those tags and drops back to
\(1/8\). More generally, a local
repair that fixes the two residue basis states can only multiply existing
off-diagonal entries by overlaps of its ancillary states. It cannot fill
an off-diagonal zero left by discard. This is preservation on the promised
state, not an inverse: the basis labels 0 and 2 already collide.

With trusted \(Z,X\) observables, perfect even support and X unanimity
certify \(\lvert E\rangle\). Without that trust, prearrange an even word
for \(Z\) and a shared fair sign for \(X\); the two reported tables are
then identical without a coherent preparation. No device was tested.

Replay with `cargo test --locked --offline --test research_witnesses digit_discard`.
The [integer replay](../../../tests/research_witnesses/digit_discard.rs)
enumerates the fine words, contracts equal output tags and applies separate
local Hadamards for the X tally. It checks all \(2^4\) and \(6^4\) relative
permutations: a common output renaming fixes each even arm to the identity
without changing the trace.

### Can a calibration bit still help after the digit is gone?

**Yes, if the reader kept a phase.** At \(4\to2\), guessing a correction
and making a quarter turn both give \(3/4\) unanimous X. If calibration
arrives after discard but before measurement, only the quarter turn of
these two can improve. No printed parity probability changes.

At one known site \(a\), multiply each fine amplitude by
\((-1)^{s r_a y_a}\). The host knows the setting \(s\in\{0,1\}\);
the reader wants the **same** unsigned target \(\lvert E\rangle\) for
either setting. Score one use, not learning from repeated trials:
average over private coins independent of the source, then take the
worse of the two X unanimity probabilities.

| When the host tells \(a\) the setting | Best guaranteed probability | What to do |
| --- | ---: | --- |
| Before discard | \(1\) | Undo the sign, then use the gate above. |
| After discard, before the read | \((1+1/\sqrt2)/2\) | Keep a phase, then turn the retained bit. |
| After the read or never | \(3/4\) | A fair guess already ties the optimum. |

Each local quantum channel must preserve the residue on every basis
input. Use independent ancillas, no communication, shared systems or
postselection. Only the residues and pre-drawn coins survive discard.
The only late adjustment is a diagonal phase on \(r_a\) before the same
calibrated read. The host supplies the bit, not a new copy of the tag.

**What survives?** Write \(G=(|0000\rangle+|1111\rangle)/\sqrt2\) for
the common discarded state after the original repair. On the \(r_a=1\)
arm the gate conjugates the extra tag sign \(Z\) to \(Y\): the Hadamard
sends \(Z\) to \(X\), then the phase \(\operatorname{diag}(1,i)\) sends
\(X\) to \(Y\). Thus the two possible tag states on this arm are \(G\)
and \(Y_aG\), which are orthogonal. On the \(r_a=0\) arm both give \(G\).

Let \(\lambda\) multiply the \(1,0\) block of the target density matrix
across these arms. The reverse block gets its conjugate. Within each arm
nothing changes. Tracing out the tags replaces \(\lambda\) by the overlap
of their two conditional states. By the X projection above, the score is
\((1+\operatorname{Re}\lambda)/2\).

- Guess the inverse sign by a fair coin before the gate. Right gives
  \(\lambda=1\); wrong gives \(0\), exactly dephasing the first residue.
  Even knowing the guess later cannot improve either branch by a phase.
- Instead apply \(i^{r_a y_a}\) before the gate. On the one arm the
  combined factor on \(y_a=1\) is \(z=(-1)^s i\). Decomposing
  \(\operatorname{diag}(1,z)\) into \(I,Z\) gives tag state
  \(((1+z)G+(1-z)Y_aG)/2\). Hence \(\lambda=(1+z)/2\).
  Once told \(s\), rotate the retained one by \((1-z)/\sqrt2\).
  This makes \(\lambda=1/\sqrt2\).

Both policies have the same real density entries after averaging over
the coin, hence the same entire Z and X distributions by the Born rule.
They differ in the imaginary entries. As a control, applying \(i^{r_a}\)
alone to the unsigned target gives \(\lambda=i\), the same immediate
score as dephasing but reversible by a local phase. These comparisons
require aligned phase references, not just matching word counts.

**Why no channel does better.** Fix the coins. Dilate each local
trace-preserving quantum channel to an isometry, keeping all discarded
systems in its environment. A basis input has a certain, pure residue
output, so its image factors as
\(|r\rangle V_r|y\rangle\). For fixed \(r\) the tag images are orthonormal
because the dilation preserves inner products. Thus the conditional
environment of each even word is a product of local isometries applied
to the normalized sum of its eight legal tag words, with the source sign.

Across site \(a\) versus the other three, the unsigned tag state has two
equal Schmidt coefficients \(1/\sqrt2\): fixing \(y_a\) leaves four words
of one parity on the other sites, orthogonal to the other parity. Local
isometries preserve these coefficients. For any ordered pair of residue
words differing at \(a\), split their environment overlap as
\(u+(-1)^s v\) according to \(y_a=0,1\) on the one arm. Each summand
overlaps a product vector of norm \(1/\sqrt2\) with the opposite state,
whose largest overlap with a unit product vector is \(1/\sqrt2\).
Therefore \(|u|,|v|\le1/2\).

The X score averages all 64 ordered overlaps. Half are within arms,
bounded in real part by one. For each cross pair, average over the two
settings to bound the worse score. Without calibration the real part
averages to at most \(|u|\le1/2\). Even with a late choice of phase it
averages to at most
\[
\frac{|u+v|+|u-v|}{2}
\le\sqrt{|u|^2+|v|^2}\le1/\sqrt2 .
\]
These bounds survive averaging over the coins before taking the worse
setting. The constructions attain both bounds; no probability exceeds one.

**Why a saved outcome costs extra.** Measure the transformed tag at \(a\)
in Y before discard using the original gate. Either eigenvalue \(e=\pm1\)
is fair, but its projection turns \(Y_aG\) into \(e\) times the projected
\(G\). Saving that one outcome lets a late reader multiply the retained
one by \(e^s\), restoring the target perfectly. Its distribution matches
a coin; its correlation with the residue does not.

The same `digit_discard` replay enumerates both settings, sums complex
amplitudes before tracing equal tags and checks the X read with separate
rational and \(1/\sqrt2\) coefficients. It checks the examples, not the
universal bound, which follows from the argument above. As before,
untrusted reports cannot establish coherent preparation or these operations.

### How much interference survives dropping one of two binary labels?

**Change a sign at every second site. This makes adjacent partners
agree in X. No local processing can make all sites agree more often
than one independent fair coin per pair would.** Two sites look
perfectly repaired, four succeed half the time, six only a quarter.

Here the label is a pair of bits, not a digit modulo four. Number
\(N=2L\) sites from 1, with \(L\ge1\). Write \(M=2^{N-1}\) for the
number of even words (an even number of ones). Assume the pure state
\[
  \frac1M\sum_{r,y\ \mathrm{both\ even}}
       (-1)^{\sum_{i<j}r_i y_j}|r\rangle|y\rangle .
\]
Each retained one changes the sign for every **later** tag one. Compare
the same source without the signs. This specifies the amplitudes, not
how a source makes them.

Keep \(r_i\) exactly on every basis input. Use any deterministic local
quantum channels with independent environments, no communication,
shared auxiliaries, retries, postselection or saved outcomes. Discard
everything else **before** choosing the calibrated Z or X read on
identically prepared trials. Every Z read is uniform on the even words.
The joint X predictions for the following policies are:

| Source and operation | Equally likely X words | Probability all agree |
| --- | --- | ---: |
| Unsigned, drop tags | All plus or all minus | \(1\) |
| Signed, drop tags | Every word | \(2^{1-N}\) |
| Signed, flip the sign on \((r_i,y_i)=(1,1)\) at even sites, then drop tags | Each pair \(1,2;\ 3,4;\ldots\) agrees | \(2^{1-L}\) |

**What did the discarded tags learn?** For fixed \(r\), let
\(p_j=\sum_{i<j} r_i\bmod2\). In the tag X basis the normalized tag state is
\[
            (|p\rangle_X+|\bar p\rangle_X)/\sqrt2 ,
\]
where a bar flips every bit. Indeed, the two X words add on even
\(y\) and cancel on odd \(y\), leaving the sign \((-1)^{p\cdot y}\).
Since \(p_1=0\), two different prefixes give orthogonal tag states.
Successive differences recover all of \(r\), using even parity for
the last bit. Tracing the tags therefore removes every off-diagonal
entry. Without signs the tag state would instead be independent of \(r\).

The local sign changes add \(r_{2j}\) to \(p_{2j}\) modulo two. Now
positions \(2j\) and \(2j+1\), when both present, record the same
prefix through \(2j\); the first and last positions are zero. The tags
distinguish precisely the **pair parities**
\(r_{2j-1}+r_{2j}\bmod2\), whose sum is even. Within each class the
residues are still a coherent product of uniform pairs of the given
parities. Either pair parity gives the same X probabilities: \(++\)
and \(--\) each with probability \(1/2\). This gives the last row.

**Why even arbitrary local channels cannot do better.** Use a local
[Stinespring dilation](https://www.jstor.org/stable/2032342). Exact
residue output forces \(|b,y_i\rangle\mapsto |b\rangle V_{i,b}|y_i\rangle\)
with each \(V_{i,b}\) an isometry: the output bit is pure and the two
inputs at fixed \(b\) must stay orthogonal. Let \(e_r\) be the normalized
joint environment vector after these maps act on the original tag state.
As in the [four-reader projection](#can-four-readers-discard-a-digit-before-choosing-a-basis),
X unanimity on even support has probability
\[
                    \left\|\frac1M\sum_r e_r\right\|^2 .
\]

Fix the \(L\) even-position residues. On those sites the original tags
have support on just the two X strings \((p_2,p_4,\ldots,p_N)\) and
its complement. This unordered pair determines the odd residues too:
choose the string ending in \(p_N=r_N\) by even parity, read
\(r_1=p_2\), then use
\(r_{2j+1}=p_{2j+2}+p_{2j}+r_{2j}\bmod2\).
Thus the \(2^{L-1}\) possible odd-position words give **disjoint**
supports on the fixed sites. The same local isometries there preserve
orthogonality; operations on the other sites cannot change it.

Each fixed group's vector sum therefore has norm \(\sqrt{2^{L-1}}\).
The triangle inequality across the \(2^L\) groups bounds the probability
by \((2^L\sqrt{2^{L-1}}/M)^2=2^{1-L}\), attained by the signs alone.
One cannot multiply four-site bounds: both parity constraints and the
prefix signs run across group boundaries. Unlike the cyclic carry above,
the remaining record cannot be erased locally. Using a
[saved tag outcome](#can-a-calibration-bit-still-help-after-the-digit-is-gone)
would change the rules.

Replay `cargo test --locked --offline --test research_witnesses ordered_binary_tags`.
The [integer replay](../../../tests/research_witnesses/digit_discard.rs)
sums the squared amplitudes separately for each discarded tag word,
checking every Z and X outcome at two, four and six sites without
grouping by prefixes. These are model predictions, not device tests.

### What does a saved bit buy before or after pooling?

**One pooled bit can double X unanimity; one raw bit cannot.** In the
[ordered binary chain above](#how-much-interference-survives-dropping-one-of-two-binary-labels),
keep the same \(N=2L\), residue rule, source, and trusted X and Z
meters. Allow the local discard instruments to send classical
outcomes. The only saved data are a \(B\)-bit record, broadcast before
local diagonal corrections. With pooling an encoder can see all the
outcomes before choosing those bits. With raw storage at most \(B\)
predetermined sites send one bit each; no other outcomes leave a
site. Neither has communication during discard, shared auxiliary
systems, retries, postselection, or joint quantum access to tags.

| Record | Best probability all X results agree |
| --- | ---: |
| None, or independent coins only | \(2^{1-L}\) |
| \(B\) pooled bits | \(\min(1,2^{B+1-L})\) |
| \(B\) raw bits | \(\min(1,2^{\lfloor B/2\rfloor+1-L})\) |

**What the encoder actually saves.** Apply the sign at every even
site from the no-record rule, then read the tags in Z. The sign
remaining on residue word \(r\) in a trial is
\[
(-1)^{\sum_{j=1}^{L-1} t_j(r_1+\cdots+r_{2j})},\qquad
t_j=y_{2j}\mathbin{\oplus} y_{2j+1}.
\]
For each parity \(t_j\) saved, the reader cancels its sign by applying
Z through site \(2j\) if that parity is one. The parities are independent
fair bits: the pairs are disjoint and the last tag can absorb the
even-total constraint. On every fixed tag word the corrected residue
state is the uniform even state with a product of Z signs. Its X
distribution is supported on one word and its complement. It is
unanimous precisely when all uncanceled parities vanish: a nonzero
parity puts a sign boundary between two adjacent pairs. No trial is
discarded. Each added correction leaves the entire Z law unchanged.

To keep \(k=\min(B,L-1)\) pooled bits in this policy, the encoder
collects \(2k\) raw outcomes at the selected pairs, stores \(k\) XORs,
then broadcasts that record for correction. The collection and its
deadline are separate costs from storage. Raw storage instead needs
two sites' bits to obtain each XOR, so keep
\(k=\min(\lfloor B/2\rfloor,L-1)\) parities using \(2k\) raw bits.
An independent coin guessed in place of the first parity has the
same no-record success rate. It carries no information about the
discarded tags.

**Why the storage bounds hold for other instruments too.** For
pooled storage, fix one of the at most \(2^B\) record values and apply
its correction on every attempt while ignoring the outputs. This
is a no-record product channel. The probability of both that record
and success under the prescribed correction cannot exceed its
no-record success probability \(2^{1-L}\). Sum the bound over record
values and cap it at one. This reasoning does not assume Z tag reads.

For raw storage, join the sites into a cycle for the counting
argument only. If the bound is below one, select \(s\ge
L-\lfloor B/2\rfloor\) silent sites with no neighbors in the selection.
With no reported sites choose every other site. Otherwise the silent
runs are paths and alternating within each run selects at least half the
silent sites, rounded up. Fix the residues on those \(s\) sites.
The tag X strings on them lie in the span of the restricted prefix
word \(p\) and its complement. The class of \(p\) modulo complement
is specified by the \(s\) parity differences between successive
selected sites around the cycle. They sum to zero. Every gap contains
at least one free residue, so each parity can be chosen independently
except for that constraint, with equally many \(r\)'s per class.
There are \(h=2^{s-1}\) classes, with disjoint tag supports on the
selected sites.

Dilate each exact-residue instrument to a residue-controlled isometry.
For fixed selected residues the isometries on those sites are the
same, so the class supports stay orthogonal there. No report
projector acts on those sites. Conditioning a report elsewhere,
discarding its other outcomes, and applying record-dependent phases
cannot connect those supports. More explicitly, for each residue
word \(r\), combine its environment vectors across record values in a
direct sum, with the prescribed phase in each summand. Call the
result \(v_r\). Its squared norm is one when all attempts are kept.
Within a fixed selected-residue group, \(v_r\)'s from distinct
classes are orthogonal. If a class has \(m\) words, its vector sum
has norm at most \(m\). Thus the norm for this group is at most
\(m\sqrt h\), compared with \(mh\) words. The triangle inequality
across groups gives \(\|\sum_r v_r\|/2^{N-1}\le1/\sqrt h\).
As in the no-record case, its square is X unanimity: both unanimous
X words add the same amplitudes on even residue support. The bound
\(2^{1-s}\) holds even after using every available report.

Run `cargo test --locked --offline --test research_witnesses saved_tag_bits`.
The [literal replay](../../../tests/research_witnesses/digit_discard.rs)
applies the record corrections to fine amplitudes at two, four
and six sites, adds squared norms over all tag words, and compares
both X unanimity and the full Z law across budgets and the coin
control. These bounds price operations in a trusted model, not
readout timing or loss on a device.

### Can one pair rule prepare the state at both resolutions?

**Yes, in a rooted outward schedule that records only differences.**
Start with four \(m\)-level registers, \(m=2\) or \(4\), in any state
supported on computational words of total \(q\bmod m\), including a
single ordinary word. The rule prepares the pure uniform superposition
\(\lvert E_m(q)\rangle\) of that sector. It is an entangling interaction,
not a local read or a deduction from the word counts.

Use Fourier labels \(\lvert\tilde u\rangle=m^{-1/2}\sum_x\omega^{ux}
\lvert x\rangle\), with \(\omega=e^{2\pi i/m}\). On each ordered pair the
parent keeps \(u\), the child changes from \(v\) to \(u\), and a fresh
environment takes \(d=v-u\bmod m\). This is the \(m=2\) difference
measurement and conditional flip of [Ryu, López and Toral,
*Quantum Consensus Dynamics by Entangling Maxwell Demon*, §2.1](https://arxiv.org/html/2102.00777v3)
in Fourier coordinates. They study randomly selected qubit pairs;
here the same interaction is scheduled on a tree and extended to four
levels by using a modular difference and correction. It copies a basis
label, not an arbitrary state.

For a computational input \(\lvert a,b\rangle\), change Fourier summation
variables to \(u,d\). The coefficient \(\omega^{-u(a+b)-db}\)
factors: the retained pair becomes \(\lvert E_m(a+b)\rangle\) and
the environment becomes \(m^{-1/2}\sum_d\omega^{-db}\lvert d\rangle\).
Thus the traced rule preserves the pair total and discards coherences
between distinct computational child inputs. Across a tree, visit each
parent before using its children as parents. Each child still has its
original label when it receives the root label \(u\). For an original
computational word \(x\), the phase is
\(\omega^{-u\sum_j x_j-\sum_{j\ne\mathrm{root}}d_jx_j}\).
Every word of total \(q\) gives the same live vector and a possibly
different environment vector. The live vector therefore factors out
of any superposition in that sector, and linearity gives the same
preparation for mixed inputs there. Different totals cannot all be
drawn into the same sector: each interaction preserves total.

**Two controls.** On the chain \(0\to1\to2\to3\), use \(1\to2\) before
\(0\to1\). A computational word still gives the same table of
computational outcomes, but Fourier unanimity drops from \(1\) to
\(1/m\): the last two sites retain the old label of site 1. Even on a
legal schedule, exposing the root's absolute Fourier label in addition
to the differences removes the coherence between root labels. Fourier
unanimity still reads \(1\), but the computational total is now uniform
instead of certainly \(q\). After
just the first legal edge, sites 2 and 3 still read their original
computational digits. End-state agreement alone would not check that
intermediate reading.

**Only the coherent digit reduction can move across an edge.**
For the \(4\to2\) gate above, let \(t=u\bmod2\) and
\(U=(u+t)/2\bmod2\). Expanding the tag Hadamard and its conditional
phase sends the fine Fourier ket \(\lvert\tilde u\rangle\) to the
retained Fourier ket \(\lvert\tilde U\rangle\) and the tag \(\lvert t\rangle\).
For two input labels write \((U,t),(V,s)\). Their fine difference is
\(d=2(V-U)+t-s\bmod4\). Both routes emit the retained label \(U\) at
both sites. Stepping first traces the record \((d,t)\), since both
output tags equal \(t\). Reducing first traces \((V-U\bmod2,t,s)\).
These records determine each other: \(s=t-d\bmod2\), then remove
\(t-s\) before halving \(d\). The two routes therefore retain exactly
the same matrix units, with the same coefficients. This is equality of
channels, including on sites entangled with untouched registers, not
merely equality on the final uniform state. It does not give either
route access to the other's discarded systems.

For positional discard, start with \(\lvert00\rangle\). Reducing before
the edge gives the pure even pair of bits. Reducing after the fine edge
gives the equal mixture of \(00\) and \(11\): their tag sets are disjoint.
The computational distributions agree, but unanimous X reads \(1\)
before versus \(1/2\) after.

Run `cargo test --locked --offline --test research_witnesses pair_consensus`.
The [exact replay](../../../tests/research_witnesses/pair_consensus.rs)
expands Fourier paths, groups equal environment records before taking
squared amplitudes, and compares all two-site matrix units. The model
supplies the coherent pair operation, fresh records and Born measurement
rule; it does not derive any of them or report a device experiment.

### What can an exchange reveal about a repeated split?

Two paths put \(u=(1,0)\) and \(v=(0,1)\) in opposite output slots. A
word read sees the same probabilities whether the two amplitudes agree
or have opposite signs. A joint meter projects onto
\((|u,v\rangle+|v,u\rangle)/\sqrt2\): it adds the amplitudes before
squaring, so equal signs contribute to this outcome and opposite signs
cancel. A four-level cyclic clock cannot produce this order effect by
repeating one regrouping-invariant split. Two independent bits can, with
the same four labels per slot.

Use the blank-child interaction above as an ordered isometry, now
allowing a complex coefficient \(f(x,y)\) on each legal pair:
\(W|s\rangle=\sum_{x+y=s} f(x,y)|x,y\rangle\), for a finite abelian
group \(G\). The same complex-linear \(W\) acts at every fork, keeps no
other record, and measurements use the Born rule. Exact regrouping
\((W\otimes I)W=(I\otimes W)W\) on every input says
\[
f(x,y) f(x+y,z)=f(y,z) f(x,y+z).
\]

**Full support forces equal weights.** Put \(p(x,y)=|f(x,y)|^2>0\)
and let \(h(x)\) be the uniform mean of \(\log p(x,z)\) over \(z\).
Take logs of the squared-magnitude identity and average over \(z\).
Translation preserves the mean, so
\(\log p(x,y)=h(x)+h(y)-h(x+y)\). With \(q=e^h\), column
normalization gives \(q*q=q\). Summing gives \(\sum_x q(x)=1\);
at a point \(s\) of maximum mass, \(q(s)=\sum_x q(x)q(s-x)\)
is an average with every weight positive, so every mass equals the
maximum. Thus \(p(x,y)=1/|G|\). Allow zeros and the conclusion fails:
on the four-level clock, split uniformly over even left labels and
let the right label take the remainder. In either three-output
bracketing the first two labels must be even, and the two allowed
forks have the same product. This is still an isometry.

**Regrouping constrains the phases, not just the word law.** The unit
phase \(\alpha=\sqrt{|G|}\,f\) obeys the ordinary 2-cocycle identity.
Rephasing \(|x\rangle\) by \(\beta(x)\) changes its coordinates by
\(\beta(x+y)/(\beta(x)\beta(y))\), which is symmetric in \(x,y\).
This is the change by a coboundary in standard projective
representation theory; see [Kobayashi and Watanabe, §II.1 and
Example 1](https://arxiv.org/html/2507.12515v1#S2.SS1).
For a cyclic group, first remove the common phase
\(\alpha(0,x)=\alpha(x,0)=\alpha(0,0)\), which follows from the identity.
In the associative formal product \(e_x e_y=\alpha(x,y)e_{x+y}\)
with unit \(e_0\), a generator \(e_g\) has
\(e_g^{|G|}=\lambda e_0\) with \(|\lambda|=1\). Multiply it by
an \(|G|\)-th root of \(\lambda^{-1}\). The powers of this rescaled
generator give a consistently rephased basis whose multiplication
has no phases. In the original basis the repeated split differs
from uniform amplitudes by identical one-slot phases and a root
phase, so the four-output vector is permutation symmetric at every
fixed total. Reordering leaves it unchanged: it cannot prepare the
[\((-1)^{bc}\) source below](#which-emission-order-fits-the-same-coherent-memory).
For the four-bit source, swapping \(a,b\) in \((0,1,1,0)\)
changes the sign; the same obstruction holds on cyclic four-level
labels, for \((0,1,1,2)\).

On two bits, \(\alpha((r,y),(r',y'))=(-1)^{r y'}\) obeys the
identity by bilinearity over the bits. The ratio of amplitudes when
two neighbors \(x,x'\) are swapped is
\((-1)^{r y'+r' y}\), since contributions from all other slots cancel.
In particular the two opening paths have ratio \(-1\), unchanged
by the allowed common rephasing. At total zero the original two
neighbor labels are independently uniform: choosing them and one
other slot fixes the last. Six of the sixteen ordered neighbor
pairs are distinct nonzero labels, and exactly these have ratio
\(-1\). The same symmetric-subspace meter \((I+\mathrm{SWAP})/2\)
therefore reports symmetric with probability \(5/8\), instead of
\(1\) for the unsigned two-bit split or any regrouping-invariant
cyclic split. This uses coherent access to both slots and a fixed
identification of their bases, not two separate word reads. The
signed and unsigned two-bit splits agree on every word probability;
the cyclic and two-bit groups themselves have different legal words.

Run `cargo test --locked --offline --test research_witnesses coherent_split`.
The [literal replay](../../../tests/research_witnesses/coherent_split.rs)
checks all five bracketings, including a sign change that preserves
isometry but breaks regrouping, and applies the same swap projector to
the total-zero amplitudes. This is a model comparison, not a device
experiment or a derivation of complex linearity or the Born rule.

### Can we recover the split order without seeing the tree?

**Yes, around a ring.** With calibrated bits we can even tell which way
round. With unknown local bases we can still find both neighbors, but
neither is marked as next. No read can recover the starting point or
the bracketing. Without the signs, every permutation ties.

Suppose someone hides the order of \(N\ge4\) named sites in the
[two-bit split](#what-can-an-exchange-reveal-about-a-repeated-split)
at total zero. Use fresh independent copies of that same pure state.
In secret order, its amplitude is
\(2^{1-N}(-1)^{\sum_{i<j}r_i y_j}\) on two even words \(r,y\),
zero elsewhere. Bracketing already dropped out by regrouping.

**Decode before discarding.** As in the
[tag calculation](#how-much-interference-survives-dropping-one-of-two-binary-labels),
Fourier transform each \(y_j\) to a bit \(p_j\). All bit sums are modulo
two. The amplitude is now
\[
  2^{1-N}2^{-N/2}\sum_{y\ \mathrm{even}}
       (-1)^{\sum_j y_j(p_j+\sum_{i<j}r_i)} .
\]
If two coefficients of \(y\) differ, flipping those two bits cancels
the sum. Otherwise all \(2^{N-1}\) terms agree:
\(p_j=c+\sum_{i<j}r_i\), **either** common offset \(c\) allowed.
At each site relabel the two bits reversibly as
\((L_j,R_j)=(p_j,p_j+r_j)\). Then \(R_j=L_{j+1}\), including
\(R_N=L_1\) by even parity. Conversely *any* \(N\) left bits give one
legal word \(r\) by successive differences and fix \(c=L_1\).
All \(2^N\) amplitudes are \(2^{-N/2}\), not just equal in magnitude.
This is exactly one independent Bell pair
\((|00\rangle+|11\rangle)/\sqrt2\) per link \(R_j,L_{j+1}\).

This neighboring-pair form is familiar from
[Cirac et al., §II.5.1, Eq. (34)](https://arxiv.org/abs/2011.12127)
on fixed points of matrix product states. Here the split itself gives
the decoder. For **any** subset with \(k\) crossing links, internal
pairs stay pure and each crossing leaves a fair bit. The nonzero
spectrum is \(2^k\) copies of \(2^{-k}\): entropy \(k\) bits.
Unsigned, the state factors into two uniform even words. Each word
ties the two sides only by parity, with two equally weighted orthogonal
parity sectors on both sides. Every nonempty proper cut thus has four
equal weights and entropy two bits, regardless of order.

**Which reader?** [Chen et al.](https://doi.org/10.1103/PRXQuantum.4.040347)
study network inference using local measurements, including measured
mutual information and covariance. Here we know the source family and
only have to identify a permutation.

* **Aligned axes, one copy per trial.** Read \(Z_r,X_y\) locally,
  computing \(L,R\) from the two results; no joint gate needed. Match
  each right bit's history to the identical left history. A wrong match
  survives \(t\) trials with probability \(2^{-t}\). The \(N\) left
  histories are independent uniform strings, so the chance of any
  collision is \(1-\prod_{j=0}^{N-1}(1-j/2^t)\) for \(N\le2^t\),
  otherwise one. This bounds ambiguity before enforcing one cycle;
  if multiple cycles still fit, don't pick one. With the exact law the
  successor is unique, hence only rotations tie.
* **Unknown fixed local unitaries, two copies per trial.** At each
  site jointly measure exchange of its two four-level systems, not an
  exchange between neighbors. The same two-copy basis change commutes
  with exchange. One simultaneous sign record supplies all pair products.
  By the [purity identity](../../math/ladder/reader-shares.md#does-the-source-use-least-memory-or-leave-greatest-uncertainty),
  their means are \(1/4\) for neighbors (two crossings), \(1/16\)
  otherwise (four). Errors strictly below \(3/32\) suffice to separate
  them. These edges determine a cycle up to rotation and reversal.
  Reversal really is invisible: forward and reversed exponents add to
  \((\sum r_i)(\sum y_i)+\sum r_i y_i=\sum r_i y_i\).
  The local sign \((-1)^{r_i y_i}\) swaps the decoded left and right
  bits. Unknown bases can absorb it, even for a reader with more copies.

Dephase in the decoded basis and the **whole first read** is unchanged:
one shared classical coin per link suffices. A neighboring pair now has
three independent bits and purity \(1/8\), not \(1/4\). Seeing matching
bits alone does not certify entanglement. Neither reconstruction
establishes physical geometry.

**Withhold the even-numbered names** (names start at zero) and their
complement. At four sites omit both pair means too: each vertex has
one unknown candidate, settled by degree two. At six the pair reader
never needs a triple. Count crossings from recovered edges, then check
the original amplitude matrix across the withheld cut. For orders
\((2,1,0,3)\) and \((2,3,0,5,4,1)\) the disconnected cuts give four
and six bits respectively; regrouping the names into contiguous sides
gives two in both cases. The [exact replay](../../../tests/research_witnesses/hidden_order.rs)
checks the full spectra, the directed matches and the dephased rival:
`cargo test --locked --offline --test research_witnesses hidden_order`.

### Which emission order fits the same coherent memory?

With a carrier of dimension \(m\), emit \(a,d,b,c\), not \(a,b,c,d\),
when the phase is nontrivial. The target is the unit vector
\[
m^{-3/2}\!\!\sum_{a+b+c+d=0\bmod m} \omega^{kbc}|a,b,c,d\rangle,
\qquad \omega=e^{2\pi i/m}.
\]
Use one carrier to couple to each fresh blank register in order by a fixed
isometry; no other system carries information across a cut, no output is
revisited, and the carrier ends in a fixed blank state. The dimension
counts coherent basis states, not classical support or sampled outcomes.
This is the sequential generation model of
[Schön et al.](https://arxiv.org/abs/quant-ph/0501096).

Let \(g=\gcd(k,m)\), \(L=m/g\), including \(L=1\) for a trivial phase.
The smallest peak is \(m\) if \(b,c\) lie on the same side of the middle
cut and \(mL\) if they lie on opposite sides. For \(m=4,k=2\), the two
orders above need **four** and **eight** carrier states, respectively.

**Lower bound.** Any carrier of dimension \(D\) gives at most \(D\)
product terms across a cut: insert its basis before the remaining
isometries. A singleton cut has \(m\) squared Schmidt coefficients
\(1/m\), since each opened value admits disjoint suffixes of equal size.
At a middle cut, group rows by their pair sum and columns by its negative.
There are \(m\) blocks of size \(m\times m\). At \(ad|bc\) the phase is
column-only, so each block has one squared singular value \(1/m\).
At \(ab|cd\) or \(ac|bd\), index each block by the two separated phase
coordinates. Opposite sides then have entries \(\omega^{kbc}\) before
normalization. Summing the geometric progression over \(c\) gives row
inner product \(m\) if \(b=b'\bmod L\) and zero otherwise. Each group
of \(g\) equal rows contributes one squared singular value
\(mg/m^3=1/(mL)\), giving \(mL\) in all. This is a cyclic character
calculation; [Hein, Eisert and Briegel](https://arxiv.org/abs/quant-ph/0307130)
use the binary cross-cut adjacency rank for qubit graph states, not a
formula for these composite moduli.

**Attaining the bound.** Start with \(m^{-1/2}\sum_a |a\rangle|a\rangle\),
emitting the first factor. All sums and emitted values below are modulo
\(m\), and each transition summed over \(m\) outputs has factor
\(1/\sqrt m\).

- For \(abcd\), map \(|a\rangle\) to
  \(\sum_b |b\rangle|a+b,b\bmod L\rangle/\sqrt m\). Then map
  \(|s,j\rangle\) to \(\sum_c \omega^{kjc}|c\rangle|-s-c\rangle/\sqrt m\).
  The first of these maps has disjoint output supports for distinct \(a\).
  The second has disjoint supports for distinct \(s\), and orthogonal
  characters for distinct \(j\) at fixed \(s\).
- For \(adbc\), map \(|a\rangle\) to
  \(\sum_d |d\rangle|a+d\rangle/\sqrt m\). Then map \(|s\rangle\) to
  \(\sum_b \omega^{kb(-s-b)}|b\rangle|-s-b\rangle/\sqrt m\).
  Both maps have disjoint output supports for distinct input labels.

Release the last held value into the last output and reset the carrier.
For any order the second step knows both prefix values; the third
knows both suffix values from the pair sum and the third emission.
With the phase coordinates together, apply their phase at whichever
of those steps knows both. With them split, carry the earlier phase
coordinate modulo \(L\); if the later one is the fourth value, its
dependence on the third is bijective, so the same character
orthogonality holds.

The [viable suffix count](../recursive/port-meter.md#when-is-a-viable-prefix-enough)
and the [unsigned indicator cut](../../math/ladder/reader-shares.md#what-does-the-cut-rank-see)
both group prefixes by their sum here. Neither can see the phase.
At \(m=4,k=2\), \((-1)^{bc}\) depends only on the retained bits of \(b,c\),
so it passes through the local digit reduction above. The all-X
unanimity probability on the four retained bits is \(1/4\): six of the
eight even words have positive amplitude, two negative. It is \(1\)
for the unsigned pure state and \(1/8\) after complete dephasing, with
the same printed parity table in all three cases. No number of samples
from the original word law certifies the coherent carrier dimension.

Replay `cargo test --locked --offline --test research_witnesses emission_order`.
The [integer cut check](../../../tests/research_witnesses/emission_order.rs)
compares emitted amplitudes with literal words for all 24 orders at
\(m=2,4\) and \(k=0,1,2\), and obtains the squared spectra by multiplying
their exact Gram matrices. The same filter checks the sign through the
actual tag gates and trace. These are finite checks of the model, not
measurements of a carrier or proofs for larger moduli.

### Can a network predict the missing cut?

**For the unsigned four-level source, every network that fits the visible
cuts predicts four bits. The missing cut has only two.** With a sign on
the very same printed words, two networks can fit everything visible
and disagree on the answer.

Label four terminals \(a,b,c,d\). A network assigns a subset the least
total edge capacity one must cut to separate it from the other terminals.
Use **one** finite undirected graph with nonnegative real capacities in
bits. Hidden vertices can fall on either side of each cut. The complement
gives the same number, so withhold **both** \(ab\) and \(cd\).

**Predict before revealing the source.** Give the fitter only the four
singleton values \(s\) and the cuts \(p_{ad}=s,\ p_{ac}=s+t\), with
\(0\le t\le s\). No phase, preparation family or meter tables. Then
\[
                     2s-t\ \le\ p_{ab}\ \le\ 2s .
\]
The upper bound uses the union of two minimum singleton cuts. The lower
bound is the known **monogamy of mutual information** inequality for
graph cuts, \(p_{ab}+p_{ac}+p_{ad}\ge 4s\). Here is the
[contraction argument of Bao et al.](https://arxiv.org/abs/1505.07839)
in these labels. Mark each vertex by its three membership bits in minimum
cuts for \(ab,ac,ad\), choosing the sides containing \(a\). The terminals
have distinct odd strings \(111,100,010,001\). Use each string's entire
class as a candidate cut for its singleton. Two strings differing in one
bit change exactly one of these four class indicators: one string is odd,
the other even. Along a shortest bit path the indicators therefore change
in at most as many positions as the input strings differ. Each edge costs
no more across the four candidates than across the three original cuts.
Sum with nonnegative weights and minimize the singletons.

**Which assumption buys uniqueness?** With terminals alone, every edge
crosses two of the three pair cuts and contributes to two singleton
degrees. The lower bound is then equality. With even one hidden vertex
every value in the interval is possible. Use the direct edges and star
of the [graph model](https://arxiv.org/abs/2102.07535): for any proposed
\(p_{ab}\) in the interval, put capacity \(s-p_{ij}/2\) on each edge
\(ij\), using equal values for complementary pairs. Join each terminal
to the hub with capacity
\[
            u=(p_{ab}+p_{ac}+p_{ad}-4s)/2 .
\]
All capacities are nonnegative. Each terminal has direct degree \(s-u\);
the hub adds \(u\) to its cut. A pair pays two direct degrees minus twice
its internal edge, plus \(2u\) on either placement of the hub, exactly
\(p_{ij}\). At the lower endpoint the hub disappears.

**Now score the prediction.** Use the [pure emission states](#which-emission-order-fits-the-same-coherent-memory)
with phase \(\exp(2\pi i kbc/m)\). Their reduced spectra are flat on
their support, so their von Neumann entropies are log ranks. Write
\(r=m/\gcd(k,m)\), \(s=\log_2 m\), \(t=\log_2 r\). The hidden split
has entropy \(s+t\). Thus a graph fits all cuts exactly when
\(2t\ge s\), or **\(r^2\ge m\)**. Without a hub or other hidden
vertices it takes equality.

| \(m=4\) | Visible \(ac,ad\) (bits) | Terminals alone | Hidden vertices allowed | Withheld \(ab\) |
| --- | --- | ---: | ---: | ---: |
| \(k=0\) | 2, 2 | 4 | 4 | 2 |
| \(k=2\) | 3, 2 | 3 | 3 to 4 | 3 |
| \(k=1\) | 4, 2 | 2 | 2 to 4 | 4 |

At \(k=1\) revealing the last cut rejects the terminal-only model,
not all networks. At \(k=2\) the correct point forecast relied on
forbidding hidden vertices. A fit does not turn capacities into spatial
distances. These entropies assume the specified pure preparations.
They are not measured data. A rank bound or a [swap mean](../../math/ladder/reader-shares.md#does-the-source-use-least-memory-or-leave-greatest-uncertainty)
alone does not supply the spectrum in general. With uncertain entropies,
reject by monogamy only if the upper bounds on the three pairs sum to
less than the lower bounds on the four singles. Overlap leaves this
test inconclusive.

Replay `cargo test --locked --offline --test research_witnesses withheld_cut`.
The [integer check](../../../tests/research_witnesses/emission_order.rs)
infers the spectra from amplitudes, tries both hub placements in half-bit
networks and scores the hidden pair last. The construction, not that
finite sample, covers the full interval.

### When does a parity reduction need to know the tick?

**Wait one full turn of the parity clock. If the fine clock has also
returned, use one fixed reduction. Otherwise alternate two reductions.**
This test is exact for an invertible linear tick \(F\) on
\((\mathbb Z/4)^n\) whose parity action \(B=F\bmod 2\) has **odd**
order \(\ell\). The return test is \(F^\ell=I\) on the whole register,
not on one starting value.

For example, identity and negation have the same effect on a bit. Try
\((|0\rangle+|1\rangle)/\sqrt2\) on a four-level register. With the
[four-to-two gate](#can-four-readers-discard-a-digit-before-choosing-a-basis),
the discarded vectors for \(x=0,1,3\) are respectively
\((1,1),(1,i),(1,-i)\), each divided by \(\sqrt2\). Thus the retained
\(Y\) mean \(2\operatorname{Im}\rho_{1,0}\) is \(+1/2\) before negation
but \(-1/2\) after it. Every basis input still prints the right parity.
On odd ticks, negate once before applying the gate: the mean stays
\(+1/2\). Identity needs no such adjustment.

**What the caller requires.** At each of four sites keep the parity
vector exactly on every basis input. Together the reductions must send
the normalized uniform superposition of words with vector sum zero to
the corresponding pure parity superposition, at every phase. Allow local
trace-preserving quantum channels with independent environments, no
communication, shared resources, retries or postselection. The schedule
is the only persistent control. For each site and phase \(s\), require
\[
R_{s+1}\circ\operatorname{Ad}(F)
=\operatorname{Ad}(B)\circ R_s
\]
on **all** local inputs, where \(\operatorname{Ad}(F)\) permutes both
indices of a density matrix by \(F\), and \(s\) wraps at the schedule
period. This compares reducing once before or after a tick. Testing only
the four-site preparation misses the question: either tick permutes its
zero-sum words and leaves it unchanged.

**Why a fixed channel can fail.** As in the calibration argument, use
the finite-dimensional [Stinespring dilation](https://www.jstor.org/stable/2032342)
at each site. Exact parity forces
\(|x\rangle\mapsto|x\bmod2\rangle|e_x\rangle\). Within one parity class
the \(d=2^n\) environment vectors are orthonormal.

They span the **same space across classes** at that site. To see this,
condition on any legal four-site parity word. Fixing one fine label at
the chosen site leaves equally many completions on the other three for
each lift. Distinct lifts require distinct remaining sums, hence
orthogonal environment states there, since the other parities are fixed.
So the local environment density matrix is \(1/d\) times the projector
onto that class's span. But the joint retained output is pure: it factors
from the whole environment. The projector cannot depend on the parity
word, and every local parity occurs.

Write \(K=F^\ell=I+2M\), so \(K^2=I\) modulo four. A stationary reduction
after \(\ell\) ticks must give the same channel as before. On
\(|x\rangle\langle y|\) its coefficient is \(\langle e_y|e_x\rangle\),
so all these overlaps are invariant under \(K\). Every even vector
\(y\) is fixed by \(K\). Its class supplies a whole basis of the common
span, hence \(e_{Kx}=e_x\) for all \(x\). Distinct labels of the same
parity have orthogonal images in that span, forcing \(Kx=x\).

**How to construct the schedule.** The tick \(H=FK\) has the same
parity action as \(F\), and \(H^\ell=K^{\ell+1}=I\) by oddness. Choose
one lift \(q(j)\) modulo four of each binary vector \(j\) so that
\(H^\mathsf{T}q(j)=q(B^\mathsf{T}j)\). For instance, start with any
lifts \(u\) and take
\[
q(j)=\sum_{a=0}^{\ell-1}(H^\mathsf{T})^{-a}u((B^\mathsf{T})^a j).
\]
Reindexing the cycle gives the required identity. Modulo two every term
is \(j\), so the odd sum still lifts \(j\). Use the local map
\[
|x\rangle\longmapsto |x\bmod2\rangle
  \frac{1}{\sqrt d}\sum_j i^{q(j)\cdot x}|j\rangle,
\]
then discard \(j\). This is an isometry before discard: changing \(x\)
by \(2z\ne0\) multiplies the terms by \((-1)^{j\cdot z}\), whose sum
is zero. On the four-site input, summing over the three independent
fine lifts at fixed parities cancels every term except equal tags:
varying lift \(a\) by \(2z\) and compensating at site four contributes
\((-1)^{(j_a-j_4)\cdot z}\). Equal tags have phase one by the zero
sum. The same uniform equal-tag state therefore factors out of every
legal parity word.

Call this reduction \(R_0\). Applying \(H\) first just permutes the
discarded labels and advances parity by \(B\). Use
\(R_s=R_0\circ\operatorname{Ad}(K^s)\): preapplying \(K\) preserves
both parity and the promised preparation. Since \(K^{s+1}F=HK^s\),
the two paths agree, and \(K^2=I\) closes the schedule. The obstruction
above makes two phases minimal when \(K\ne I\). If the host already
publishes tick parity, no extra stored bit is needed. Otherwise a
synchronized toggle suffices. This is not a memory bound for other
protocols or a criterion for even \(\ell\).

For the [wrapping counter](../../math/plastic/counters.md#how-long-a-wrapping-counter-takes-to-repeat)
\(T(x,y,z)=(y,z,x+y)\), the orders modulo two and four are 7 and 14.
So \(T\) needs two phases, but \(T^8\), with the same parity tick,
needs only one. The distinction already appeared for negation.

Replay `cargo test --locked --offline --test research_witnesses parity_tick`.
The [integer check](../../../tests/research_witnesses/parity_tick.rs)
builds the triple lifts by following one nonzero character around its
orbit, compares every local matrix unit in both phases and projects the
four-site amplitudes onto the pure target times the equal-tag state.
It checks the four examples, not physical clocks or the general lower bound.

## Which separate meters rule out a smaller mixed-state rival?

**Keep `ZZZZ`, `XXZX` and `XZXX`.** At the ideal tables, together they
rule out Schmidt number at most \(m\) across \(ab|cd\): the target has
rank 4 for \(m=2\), rank 8 for \(m=4\). Omit **any** of these three
settings and a state of Schmidt number \(m\) gives both surviving tables,
cell for cell. This is a minimum within this menu, not over all product bases.

Use fresh independent copies of one fixed, possibly mixed state on
four \(m\)-level sites, with trusted local basis measurements and
calibrated Fourier phases. The target has amplitude
\(m^{-3/2}\omega^{kbc}\) on \(a+b+c+d=0\bmod m\) and zero elsewhere,
where \(\omega=e^{2\pi i/m}\) and \(k=m/2\). Let \(X|x\rangle=|x+1\rangle\)
and \(Z|x\rangle=\omega^x|x\rangle\). Report the eigenlabel \(x\) of
\(\omega^{-x}\) for \(X\), and that of \(\omega^x\) for \(Z\).
Each shot gives four labels \(u_a,u_b,u_c,u_d\), all arithmetic modulo \(m\).

| Setting | Pass if | Target joint probability per passing word |
|---|---|---:|
| `ZZZZ` | \(u_a+u_b+u_c+u_d=0\) | \(1/m^3\) |
| `XXZX` | \(u_a=u_d,\quad u_b=u_a+k u_c\) | \(1/m^2\) |
| `XZXX` | \(u_a=u_d,\quad u_c=u_d+k u_b\) | \(1/m^2\) |

All other words have probability zero on the target. Add the missing
setting if you have the other two: `ZZZZ` tests the sum sector, and each
mixed setting reads a shift conditioned on the residue at its Z site.
Neither a second analysis of the same shots nor the [first-outcome
instrument comparison](../../math/readouts.md#does-the-outcome-tell-what-the-measurement-did)
supplies those missing measurements. Unlike the digit-discard experiment
above, certification here does not assume the source is promised.

### Why the settings suffice

Let \(P_0,P_1,P_2\) be the pass projectors, obtained by summing outcome
projectors in the table. The first tests \(Z_a Z_b Z_c Z_d=1\) in
eigenvalues. The other two each test \(X_a X_d^{-1}\) and respectively
\(X_b X_d^{-1}Z_c^k\) or \(X_c X_d^{-1}Z_b^k\), all for eigenvalue 1.
Conjugating the three bare shifts by the diagonal phase
\(D|abcd\rangle=\omega^{kbc}|abcd\rangle\) gives exactly these dressed
shifts; each bare shift preserves the sum. Thus the pass projectors commute.
In the sum-zero sector the three bare shifts connect every word, so their
common fixed space is the uniform vector there. Dressing yields the target
\(\psi\), hence \(P_0P_1P_2=|\psi\rangle\langle\psi|\). In a joint
eigenbasis, a vector outside that line fails at least one test. If
\(e_j=1-\operatorname{Tr}(\rho P_j)\) are the failure probabilities,
the target fidelity obeys \(F=\langle\psi|\rho|\psi\rangle\ge1-\sum_j e_j\).

Across \(ab|cd\), block the coefficient matrix by \(a+b=s,\ c+d=-s\).
Each block, with coordinates \(b,c\), is \((-1)^{bc}/m^{3/2}\).
The block Gram has entries \(1/m^2\) for equal row parity and zero
otherwise. Each of the two parity classes has \(m/2\) rows, so the
squared Schmidt coefficients are \(1/(2m)\), repeated \(2m\) times.
For a rank-\(r\) pure rival, project the target on the rival's left
support of dimension \(r\); its squared norm there is at most \(r/(2m)\),
which bounds the squared overlap by Cauchy–Schwarz. A state of Schmidt
number at most \(m\) is a mixture of pure states of rank at most \(m\).
By linearity such a state has \(F\le1/2\), even without any preparation
promise. **Certify only when an upper bound on \(\sum_j e_j\) is strictly
below \(1/2\).** Equality gives no certificate.

The commuting-projector step follows the witness construction of
[Tóth and Gühne](https://arxiv.org/abs/quant-ph/0405165).
[Szczepaniak, Makuta and Augusiak](https://arxiv.org/html/2508.13734v1)
develop stabilizer-subspace witnesses for genuine multipartite entanglement
using prime local dimension in their stabilizer construction. Neither
source gives this fixed-cut Schmidt-number threshold; the block and
shift arguments above apply directly also at composite \(m=4\).

### Why neither two-table record is enough

Mix \(\psi\) and \(U\psi\) with equal probabilities. For the omitted
setting below, \(U\) is diagonal in **both** surviving product bases,
so the mixture retains their full tables. On the missing table
the two branches have disjoint supports: the sum shifts by \(k\), or
one Fourier label shifts by \(k\).

| Omit | \(U\) | What the unrecorded sign projection selects |
|---|---|---|
| `ZZZZ` | \(X_a^k\) | One sign in each pair of left sum sectors \(s,s+k\) |
| `XXZX` | \(Z_b^k\) | One parity of \(b\) on the left |
| `XZXX` | \(Z_c^k\) | One parity of \(c\) on the right |

Equivalently the mixture is the sum of the two unnormalized pure
projections \((I\pm U)\psi/2\). On the relevant side the target support
has one uniform vector for each sum and each parity. The first involution
pairs sums without changing the parity of \(b\); the other two split by
parity. Either sign leaves exactly \(m\) support dimensions with nonzero
Schmidt coefficients. These are valid fixed mixed sources; each fails its
missing setting with probability \(1/2\), attaining the certificate cutoff.

### What to charge, and what the claim buys

For example, assign 1,024 preparation attempts to each setting
independently of the source, using one fresh copy per attempt (3,072
attempts total). Charge any incomplete word as a failure in the same
denominator; never normalize by coincidences. Under independent shots
within each setting, the one-sided Hoeffding bound and a union bound
cover all three failure frequencies with probability at least 95% using
\(\sqrt{\log(60)/(2\cdot1024)}<0.045\) per setting. Suppose independent
calibration supplies an additional upper bias allowance of 0.010 per
setting for the ideal failure probability minus the actual all-attempt
one. Missing-as-failure cannot by itself undercount failures, but wrong
labels can. Without a valid bias allowance or a common fixed source, do
not use this certificate.

In two synthetic tables of counts, spread complete words uniformly over
the target support in each setting and record 64 or 128 incomplete words
per setting. With 64, the upper bound is
\(3(64/1024+0.045+0.010)=0.3525\), which certifies. With 128 it is
\(0.54\): **inconclusive**, not evidence of small Schmidt number.
These counts price preparations, including losses, not hardware time or
calibration labor. No lab data were taken.

A grouped device on \(ab\) or \(cd\) can instead measure joint Schmidt
bases, which may require gates between sites and do not count as these
separate meters. The rank bound is about the state across a cut, not a
preparation device's memory. It gives a sequential carrier lower bound
only in a specified architecture: emit \(a,b\) first and leave them
untouched, with a single carrier as the only quantum link to later
emissions and no other shared entanglement across the cut. Each pure
branch then has Schmidt rank at most the carrier dimension; local
discards and classical mixing preserve that bound on Schmidt number.
The product tables alone do not verify this architecture or the meters.

Run `cargo test --locked --offline --test research_witnesses meter_witness`
for exact Fourier-amplitude tables, all three omitted-setting controls
in both dimensions, and the synthetic count decision. The replay takes
the squared norms of amplitude sums independently of the projector proof
and checks the branch spectra from the actual coefficient matrices.
