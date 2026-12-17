# Harmonic cards

Readings of a turn, a number that stretches and turns at once, readings taken every few steps, and reflections among neighbors. Charts are defined on the [front page][charts].

[charts]: README.md#charts

## HARM.READ — A reading that cannot tell a turn from its mirror image

- **Arrow**: turn + reading; forgets.
- **Information**: Forgets the direction of the turn. A turn and its mirror image give the same reading.
- **Status**: proved.
- **Plain**: A turn z of size one is read as x = z + 1/z = 2·cos θ. The same reading of the n-th power is a polynomial in x; for n = 3 it is x³ − 3x. At 20 degrees x³ − 3x = 1, so x = 1.8794 is the rest of the dial at charge 3. The long joining rule contains a clock: the window 1, 0, −1, −1, 0 is negated after three backward steps and returns after six, and the backward step T satisfies T⁵ + T − 1 = 0 on every window.
- **GA**: Chart P. The turn is the rotor cos θ + e₁e₂·sin θ and its mirror image is the reverse. The reading is twice the grade-0 part, which the two share; the grade-2 parts are opposite and are not read.
- **Compose**: After LOCAL.JOIN for the clock and beside DIAL.CYCLE for the three rests. Readings of several powers can narrow the angle and never give the direction, which needs a second reading a quarter turn apart (SENSE.ALIGN). [Changing one feedback sign](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/joining.md#what-can-rotate-with-the-six-step-clock) sends the clock's discrepancy through golden instead; it cannot excite golden from pure plastic. [Delayed closure](https://github.com/infimalabs/morph/blob/HEAD/docs/math/ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics) joins the laws directly. The [four Pisot lag laws](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/rauzy-tiles.md#which-lag-laws-give-a-tile) reach the clock only at the plastic end.
- **Witness**: `examples/atlas/harm.rs` (`read`) calls `joining::{long_next, long_prev}` and `pump::hold`. Retaining the oriented powers [recovers either turn](https://github.com/infimalabs/morph/blob/HEAD/docs/math/readouts.md#oriented-harmonic-versus-summed-moments) by $g_5^3/g_7^2$.
- **Evidence**: [HARM.READ.M, HARM.READ.G, HARM.UNITY](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/harmonics.md); `examples/harmonic_read.rs`.

**Forward window: a sixth turn plus plastic growth.** The five-slot law $x^5-x^4-1=(x^2-x+1)(x^3-x-1)$ has a real two-plane on which the tick is a 60° rotation in an adapted metric (a plane rotor with half-angle 30°). The complementary three-space is a plastic recurrence: lift $(a,b,c)$ to $(a,b,c,a+b,b+c)$. `HARM.READ` checks this lift intertwines the two ticks, the six-tick return, and the [unit-law reader's](https://github.com/infimalabs/morph/blob/HEAD/src/experimental/unit_law.rs) spectral split. A pure cubic start never exhibits the sixth turn; not every quintic history is six-periodic.

`joining::long_active_order` distinguishes which of these two invariant spaces is visible from five signed integer samples. Its output 2 means a pure turn, 3 pure plastic, 5 both, and 0 silence. These are minimal orders of the [observed scalar history](https://github.com/infimalabs/morph/blob/HEAD/docs/math/recurrences/separation.md#what-order-is-visible-inside-one-five-slot-clock), not changes of basis or dimension caused by advancing the clock.

**From reading to exchange:** the [rotating-port GA card](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/harmonics.md#one-port-to-admit-and-return-a-signed-signal) adds an outgoing sample to the rotating memory. Keeping both makes the exchange reversible; a magnitude-only read still discards phase.

### Keep one frequency, lose the slope

**Local replacement and frequency read.** In an [ideal lossless shunt](https://github.com/infimalabs/morph/blob/HEAD/docs/math/readouts.md#what-does-a-shunt-split-preserve), parallel susceptances add. Replace $b$ by $\rho^{-2}b$ and $\rho^{-3}b$ at one plane to keep the reference-frequency transfer exactly unchanged while reducing the slope on the principal branch. Keep the intervening line fixed if replacing either of two shunts independently.

**GA.** In a degenerate plane with $e_1^2=1,\ e_0^2=0,\ e_1\cdot e_0=0$, let $B=e_0e_1$, so $B^2=0$. The even element $U_b=1+bB/2$ has reverse $1-bB/2$ and sandwiches $e_1\mapsto e_1+b e_0$, $e_0\mapsto e_0$. Hence $U_aU_b=U_{a+b}$ and $U_{-b}=\widetilde U_b$. This realizes the local shear in coordinates $(V,I/(iY_0))$; the intervening transmission line need not preserve this degenerate metric. `HARM.READ` checks the split sandwich and its inverse on the same coordinates as `experimental::shunt`. The four-mask circuit, inverse shear, and local slope are separate checks; the bench test has not been run.

### Rotate a qubit, keep the binary contrast

**GA.** In Euclidean $\mathrm{Cl}_{3,0}$ the unit pseudoscalar
$I_3=e_1e_2e_3$ squares to $-1$. The Pauli representation takes $e_i$ to
$\sigma_i$ and $I_3$ to $iI$. Write the effect as $(s+d)/2$ and the state
as $(1+r)/2$. Twice the scalar part of their product is the
[fixed-port probability](https://github.com/infimalabs/morph/blob/HEAD/docs/math/readouts.md#how-much-can-one-binary-port-distinguish),
$(s+d\cdot r)/2$. A unit rotor $R$ sends $d$ to $Rd\widetilde R$:
the midpoint and contrast $\|d\|$ stay fixed, while the extremizing
directions rotate. If the apparatus stays fixed and only the state
rotates, the probabilities of individual preparations can change.
Exchanging the click labels flips $d$ and sends $s$ to $2-s$.
The scalar contrast keeps neither that orientation nor the offset.

The [integer certificate](https://github.com/infimalabs/morph/blob/HEAD/src/experimental/binary_port.rs) checks
this contrast from six antipodal reads; it is not a witness for the
whole channel. The [dark junction](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/dark-junction.md)
compresses an eight-site evolution to this one effect for the hub.
Its full evolution is not the rotor of the logical three-vector.

### Add a pickup without changing the path

**GA.** A signed pickup at site $i$ reads $\langle e_i v\rangle_0$ in the Euclidean site basis (read the two quadratures separately for complex $v$). Its zero at one instant puts $v$ in a hyperplane. Staying silent requires the *entire orbit* to stay there. On a uniform open path with nonzero hopping, that leaves exactly the span of the [standing modes with nodes at every pickup](https://github.com/infimalabs/morph/blob/HEAD/docs/math/ladder/observation.md#standing-modes-on-a-uniform-open-path). For eight sites, adding site 4 to site 3 removes both silent directions; adding site 6 instead leaves them untouched. Neither operation changes the adjacency generator or applies a Coxeter reflection.

## HARM.SALEM — A number that stretches and turns at once

- **Arrow**: ratio + turn; keeps.
- **Information**: The integer step runs both ways. Keeping only the quartic motion drops the alternating component of the five-sample rule.
- **Status**: proved: F(x) = x⁴ − x³ − x² − x + 1 has roots σ > 1, 1/σ and a conjugate pair on the unit circle. Open: using the turn to schedule work is untested.
- **Plain**: Divide F by x² and set y = x + 1/x. Then y² − y − 3 = 0, so σ + 1/σ = (1 + √13)/2 and 2 cos θ = (1 − √13)/2 with 0 < θ < π. Thus σ ≈ 1.7221 and θ ≈ 130.6°. The five-sample rule s(t) = 2s(t−2) + 2s(t−3) − s(t−5) has polynomial (x + 1)F(x). Only the expanding mode grows by σ per tick. The extra solution s(t) = (−1)ᵗ never grows.
- **GA**: In signature (3,1) a boost of rapidity ln σ and a turn by θ in the orthogonal plane commute. Their product acts on vectors with characteristic polynomial F and trace 1.
- **Compose**: The stretch composes as CORE.SCALE and the turn as CORE.TURN, independently. Give `dial::charge` the same σ in both orientations. Only the reciprocal CORE.CUBIC step matches the stretch, and it leaves the transverse plane fixed where the quartic turns it. The number is not two-sided in the sense of FRAME.TURN.
- **Witness**: `examples/atlas/harm.rs` (`salem`) checks the integer residuals and reversal exactly, the boost and turn numerically. Since F(φ) = 1 − φ < 0 < F(2), φ < σ < 2. Thus 1/σ < σ − 1 < 1 and σ < σ + 1 < σ². As a forward station σ needs Q(σ) > Q(φ) = 2, which `CubicStep::new` refuses. But −2 < 1/σ² − σ = Q(1/σ) < 0, so `Reciprocal` at that charge gives the real factor σ.
- **Evidence**: `src/experimental/dial.rs`; [CORE.CUBIC](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/cubic.md).

**The quartic step preserves a Lorentzian form.** Multiplication by $x$ modulo $F$ preserves the integer form with entries $p_{|i-j|}$, where the first four root power sums are 4, 1, 3, 7. In that form of signature $(3,1)$ the step is a boost and turn, with spin trace of modulus one and square $e^{i\pi/3}=1+\omega$ in one orientation. A fixed null ray gives the same *projected point* at every tick, even as the vector scales. From any other null ray, four consecutive ticks give a regular tetrahedron of directions in the rest frame of their sum. See [the Lorentz screw](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/salem/ladders.md#which-lorentz-screw-does-the-integer-rule-itself-carry).

**Clock in the plastic parent.** On the oldest-first five-sample chart, the covector $(1,-1,-1,-1,1)$ reads the signed [parent residual](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/salem/ladders.md#does-the-parent-supply-its-own-alternating-clock). Pulling this covector back by one tick negates it. Its kernel is the moving quartic sector; the extra direction $(1,-1,1,-1,1)$ pairs with it to give 3, not 1. This is a readout on the recurrence, not a fifth axis of the four-dimensional boost and turn.

**Which sign belongs to the boundary?** The [double-edge realization](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/salem/ladders.md#which-end-flips-the-sign) has an equivalent simply laced picture for $m\ge2$: split the terminal site into two identical leaves, reflecting both in one color round. Equal leaf coordinates contribute twice to their parent, reproducing the double edge. Their difference instead changes sign and never reaches the parent. Thus the larger sweep has one extra $x+1$ factor; this line is orthogonal to the equal-leaf subspace in the invariant Cartan form. Folding drops that line, not the quartic's boost or turn. `joining::plastic_return_next` reads the folded recurrence.

**Six-step phase in the golden parent.** In the [degree-seven reading](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/salem/ladders.md#what-does-degree-seven-add-to-the-sign-clock), the pair $(u,v)$ advances to $(v,v-u)$. This preserves $u^2-uv+v^2$: in that metric the determinant-one step is a 60° turn (trace 1). Its cube negates both coordinates; its sixth power restores them. This periodic plane belongs to the added factor, not to the irrational turn in the Salem quartic.

**A coupled reading: shares of one circle.** The commuting boost and turn above do not by themselves move any budget. Instead label adjacent arcs and *define* each allocation to be its angular width after one common circle map. In Chart P lift boundary angle $t$ to the half-angle vector $h(t)=(\cos(t/2),\sin(t/2))$. With $a=(\sigma-1)/(\sigma+1)$ let $S=\operatorname{diag}(1+a,1-a)$. This is a projective stretch, not a Euclidean rotor. The tick on labelled boundaries is $S R_{\theta/2} S^{-1}$ in these coordinates. For consistently lifted endpoints of a proper positive arc, the geometric product of their stretched vectors has scalar part $d$ (dot) and bivector coefficient $w>0$ (oriented area). Its budget fraction is $\operatorname{atan2}(w,d)/\pi$; reading the scalar alone loses the arc angle's scale information. The complete partition and phase preserve the labels; the sum of the fractions reveals none of their individual sizes. `examples/atlas/harm.rs` (`share_arc`) checks both grades against `experimental::arc::warped_fraction`, including an arc crossing the seam and refusal of the singular stretch. [Bounds, mean and controls](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/salem/exchange.md#one-clock-for-a-whole-budget).

For the same arc read at constant Salem phase advance, the [finite-block identity](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/salem/exchange.md#how-far-from-baseline-can-an-arc-get-before-the-mean-settles) bounds cumulative deviation, not just the mean. A periodic frame can return without cancelling its readings. If adding the arc width permutes the sampled phases, their displacement terms cancel exactly.

For an arc with known warp and width, the oriented area is constant but the dot product varies with the cosine of its midpoint. One share therefore forgets the side of the midpoint. [A second share after a calibrated turn](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/salem/exchange.md#what-can-two-consecutive-shares-tell-us) resolves that side unless the turn is zero or a half-turn modulo a full turn; overlapping measurement intervals can still leave both sides possible.

**Surface-feedback realization.** In the [one-port exchange](https://github.com/infimalabs/morph/blob/HEAD/docs/math/salem/port.md), two probe histories span a bivector in chart E(4), ordered previous skin, previous bulk, current skin, current bulk. Pair it with $e_1\wedge e_3+e_2\wedge e_4$: this reads the sum of the oriented areas projected onto the two ports' time planes. The common tick keeps the **sum**, not each area or the length. `salem` checks all six basis blades through `joining::port::next`, including an unbounded gain. At unit feedback the fourth tick negates the full history and the eighth restores it. This is another realization of the quartic at zero feedback, not the independent boost and turn applied at every feedback setting.

On a **single** history the symmetric quadratic $H_g$ is a different reading from the exterior-product area on two histories. Changing gain changes the value assigned to the same history by $(h-g)p_s s$; advancing with the gain held changes it by zero. The [five-tick work ledger](https://github.com/infimalabs/morph/blob/HEAD/docs/math/salem/port.md#what-does-a-change-of-gain-cost) prices the ramp in one fixed metric at each block boundary.

During the pause, five [surface residuals](https://github.com/infimalabs/morph/blob/HEAD/docs/math/salem/port.md#can-the-surface-tell-where-a-kick-landed) give a second exterior-product check, in E(5). A meter error, a surface kick and a bulk kick at the nominated tick span three independent directions. Reusing the faulty meter for feedback produces the meter direction **minus** the surface direction. Its wedge with either is nonzero, but its wedge with all three is zero: isolated pulses can be distinguished without identifying four independent causes. The `--reply` replay exercises `joining::port::impulse` on actual readings.

Without a timestamp, each shifted signature spans a line of possible residual vectors. Cropping the tape projects those lines onto observed coordinates. Full meter and reused-meter signatures span a nonzero bivector; when only their common endpoint is visible the projection has rank one and their wedge vanishes. [All compatible times and sources](https://github.com/infimalabs/morph/blob/HEAD/docs/math/salem/port.md#what-if-the-tick-is-unknown) survive the integer test, not just the first match.

## HARM.STRIDE — Reading every few steps

- **Arrow**: reading; forgets.
- **Information**: Forgets nothing at strides 1 to 5, where three readings return the window. At stride 6 the possible readings are one fifth of all whole triples, which catches some wrong readings and lets others through.
- **Status**: proved for strides 1 to 6 of the short rule.
- **Plain**: Reading the newest value of the short rule every k-th step three times gives three readers of the first window. At stride 6 the readers are (0, 0, 1), (2, 3, 2) and (9, 16, 12), with determinant 5. The window 1, 1, 1 reads 1, 7, 37. Decoding divides by 5 twice, so 1, 7, 38 is caught as impossible, while 1, 7, 42 passes and decodes to the wrong window −2, 3, 1. At strides 1 to 5 the determinant is 1: every triple is possible and nothing is caught.
- **GA**: Chart E(3). The outer product of the three readers has a single coefficient, and its size is the index of the possible readings among all whole triples.
- **Compose**: After LOCAL.JOIN; LOCAL.TAPS is the same reading at stride 1. A check by index catches only errors that leave the set of possible readings.
- **Witness**: `examples/atlas/harm.rs` (`stride`) calls `joining::short_next`. Refusal: the decoder returns `None` for 1, 7, 38.
- **Evidence**: `src/experimental/joining.rs`; [FRAME.CLOCK](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/unity.md) (which differences six readings at one stride separate); `examples/atlas/harm.rs`.

## HARM.REFLECT — Reflections among neighbors

- **Arrow**: step; keeps.
- **Information**: Keeps. Each marked step undoes itself and leaves one quadratic form unchanged.
- **Status**: proved.
- **Plain**: Values sit on the labelled corners of a graph. A marked step at one label replaces that corner's value by the sum of its neighbors minus itself. A word applies labels first to last, and the reversed word undoes it. A lap applies every label once. Each step keeps the sum of squares minus the sum of products along edges. Around a star with three leaves a lap returns every value after six laps. For five leaves, the hub-first lap takes the hub $h$ and a common leaf value $\ell$ to $(5\ell-h,4\ell-h)$. This map has trace three and determinant one, so its growing direction stretches by $\phi^2$ per lap. But if the hub is zero and the leaf values sum to zero, a lap just negates the leaves and two laps restore them.
- **GA**: Chart P for two corners joined by an edge: with unit vectors a and b at 120 degrees a step is the reflection v ↦ −a·v·a, and a lap is the product of two reflections, a third of a turn. On a hyperbolic star the lap is the sandwich by the product of its root vectors in the star's own form, of signature (7, 1) for arms 2, 2 and 3, and it stretches a direction of square zero. Along the E-series the same sandwich is a rotation at rank eight, a shear along the null root at rank nine, and a boost at rank ten; the [readout card](https://github.com/infimalabs/morph/blob/HEAD/docs/math/ladder/star.md#readout-card-rotate-lock-or-grow) reads which from the value at unity, and what that value cannot tell. Its left/right counterpart in [DIAL.UNIFY](https://github.com/infimalabs/morph/blob/HEAD/docs/atlas/dial.md#dialunify--one-law-two-coefficients) is a + b: for a > −3 and b < 3 this is negative for a rest above unity, positive below, and zero exactly at the unity rest. Unlike that stationary rest, the rank-nine lock still permits drift.
- **Compose**: Updates at corners that are not neighbors commute; at neighbors they do not. Laps compose by counting. Counting the regions that laps reach is a curiosity and not a library operation.
- **Witness**: `examples/atlas/harm.rs` (`reflect`) checks the form along the hub-seeded orbit, compares its late hub ratio with the square of `CubicStep::scale` at charge 2, and checks a nonzero leaf contrast that returns in two laps. Its `star_sandwich` builds the hyperbolic star's lap as one versor and reads its stretch against `StarLadder::stretch`. Its `signature_passage` builds the rank-8, 9 and 10 laps the same way.
- **Evidence**: `examples/atlas/harm.rs`; [CORE.CUBIC](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/cubic.md); `src/experimental/star.rs`.

**Marked words.** `experimental::reflections::reflect` applies one simple-root reflection to integer root coordinates. `word` reads labels first to last; reversing the list gives the inverse. An invalid label or an unrepresentable step leaves the whole input unchanged. The rank-eight witness applies labels 0 through 7 to an unequal state and compares it with the ascending lap matrix. This is the matrix product $s_7\cdots s_0$ on columns; the convention $s_0\cdots s_7$ applies the labels in descending order. The companion below has the lap's polynomial, not the same coordinate labels. Each marked step is a root reflection, not a claim that every isometry comes from a word.

**Two marked planes, one transported metric.** The [coupled clock witness](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/salem/ladders.md#what-do-two-twisted-clocks-conserve) transports both $A_2$ packets to one chart P with $Q(a,b)=a^2-ab+b^2$. An orthogonal exchange mixes the packets, preserving $Q\oplus Q$ but not each $Q$. Distinguish this rotation from the third-turn inside each plane and from its clock rate. At ties both packets turn before exchange; reordering can change the state without changing the metric. Local samples need not reveal remote phase, the next local value or attraction after a phase kick.

**Four plane rotors at rank eight.** On the E8 tree (a chain of seven with a leaf on its third vertex) a lap is a Coxeter element with the [ladder's](https://github.com/infimalabs/morph/blob/HEAD/docs/math/ladder/star.md#balance-the-dual-pair-rotation-unity-salem) law $E_8=\Phi_{30}$. Over the reals the eight coordinates split into four planes invariant under the lap, turned by $2\pi m/30$ for the exponents $m=1,7,11,13$. In chart E(8) the lap is one versor, the product of four commuting plane rotors $\cos(\theta_m/2)-e_{2k}e_{2k+1}\sin(\theta_m/2)$. After 15 laps each rotor is $\pm e_{2k}e_{2k+1}$, an odd half-turn, so the lap is $-I$; no smaller power is, and 30 laps restore every value. On the E7 tree the lap is $-I$ after 9 laps and returns after 18. How the planes pair by the golden field, and how that pairing folds $E_8$ into two 600-cells, is derived on [the golden fold](https://github.com/infimalabs/morph/blob/HEAD/docs/math/golden/fold.md#which-part-of-the-rank-eight-tick-sees-a-600-cell).

`reflect` builds the integer companion and the lap from marked steps, and checks that the traces of their first eight powers agree. It finds each plane as the image of $e_0$ under the other three quadratic factors $C^2-tC+I$ together with its image under $C$, and reproduces every column of the companion as the sandwich of the four rotors in plane coordinates. It checks that only the 15th rotor power acts as $-I$ and that each plane rotor's 15th power has zero scalar part. It compares the quartic coefficients of planes $\{1,11\}$ and $\{7,13\}$ with the dial's golden rest at charge 2. In the planes ordered $1,7,11,13$ and oriented by their positive one-lap angles, ten laps give four commuting third-turn rotors with sine signs $+,+,-,+$. The $-I$ tick reciprocates logarithmic gains all at once; it swaps no two independent ports and inverts no Newton step.

Other readings of the same lap: [left fifth-turn and right sixth-turn](https://github.com/infimalabs/morph/blob/HEAD/docs/math/golden/icosian.md#run-the-marked-tick-without-a-matrix), [a third-turn power acting by $\omega$](https://github.com/infimalabs/morph/blob/HEAD/docs/math/ladder/lattice.md#one-third-turn-gives-four-complex-coordinates), [the golden fold on a Witting ray](https://github.com/infimalabs/morph/blob/HEAD/docs/math/golden/fold.md#what-does-a-witting-ray-keep-of-the-golden-fold) and [two-port coherence with Möbius–Kantor analysers](https://github.com/infimalabs/morph/blob/HEAD/docs/math/golden/fold.md#how-much-coherence-survives-a-two-port-power-reading).

**A hyperbolic star as one versor.** The star with arms 2, 2 and 3 is the smallest hyperbolic star, at rank eight; its form has determinant $-3$. Elimination factors the Cartan form as $U^{\mathsf T}\operatorname{diag}(d)U$. The nodes are ordered so that every leading block is a finite diagram: the arm of three from its tip, the hub, then the two arms of two. Seven pivots are then positive and the last is negative. Take the algebra with squares $\operatorname{sign}d_k$. Simple root $i$ is the vector with coordinates $\sqrt{\lvert d_k\rvert}\,U_{ki}$, so $\alpha_i\cdot\alpha_j$ is the Cartan entry. A reflection is $v\mapsto-\alpha v\alpha/2$, so the lap is the sandwich by the eight-fold product $V=\alpha_0\alpha_1\cdots\alpha_7$ divided by $2^8$, and $V\tilde V=2^8$. `star_sandwich` checks seven things:

- every image of a basis vector is a vector again;
- the lap has determinant $1$;
- the star's Coxeter polynomial $x^8+x^7-2x^5-3x^4-2x^3+x+1$, from `StarLadder::rung`, annihilates it;
- power iteration gives the stretch $1.401268$, equal to `StarLadder::stretch` to $10^{-12}$;
- the stretched direction has square zero, since the stretch lives on a light ray;
- the stretch stays below the ladder's limit, golden $1.618034$;
- each of those values agrees between the sandwich and the integer side.

**From rotation through shear to boost.** Lengthen the long arm of the E8 tree by one node at a time, to ranks 9 and 10. Order the chain first, from the tip of its short end, and put the branch leaf last. In that order the elimination pivots are $(k+2)/(k+1)$, followed by $(9-n)/n$ at the branch leaf. They are positive while the leading minors $2,3,\dots,n$ grow, and the last pivot carries the [determinant $9-n$](https://github.com/infimalabs/morph/blob/HEAD/docs/math/ladder/star.md#unity-reads-the-lattice-determinant). The frame above therefore has $n-1$ squares $+1$ and a last square of $+1$, $0$ or $-1$. At rank nine that square is zero; the root coordinates on it are $U$ itself, since no scale can be read from a zero pivot. The roots still span, so the radical, the null root, is that basis vector. `signature_passage` checks the pivots and then reads the same sandwich three ways:

- at rank eight, every basis vector returns after 30 laps but not after 15;
- at rank nine, the lap fixes the null vector, and after 30 laps every basis vector returns modulo it: the quotient returns, while some full states have gained a nonzero multiple of the radical. That is a shear, so the growth is linear;
- at rank ten, power iteration gives a stretch by Lehmer's number $1.176281$ on a direction of square zero, equal to `StarLadder::stretch` for the arms 1, 2 with third arm 6.

This is the classical passage from finite through affine to hyperbolic Coxeter groups, drawn in one algebra chart per rank.

**A signed pulse before a turn.** In the rank-ten [exterior impulse replay](https://github.com/infimalabs/morph/blob/HEAD/docs/math/ladder/growth.md#can-the-exterior-reach-the-interior-before-a-marked-turn), the first two marked interior coordinates receive $(-1,-3)$ one tick before their first nonzero signed area. The blade coefficient of that read wedged with the next is $-1$. Cutting the two lattice couplings leaves the receiver zero; transporting the input and covectors to another basis preserves the readings. This is a turn in a projection, not a transfer between invariant boost and rotation planes.

The arms (2, 2) ladder climbs toward golden times a third turn; see [the star ladder's cubic reading](https://github.com/infimalabs/morph/blob/HEAD/docs/math/ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics).

### Tune the transition at fixed rank

Keep the three arm lengths $a_i\ge1$ fixed. Give each hub edge real weight $g>0$, leaving all other edges at weight one. For the weighted adjacency $B(g)$, use the form $A(g)=2I-B(g)$. Each arm block is positive, with near-end inverse entry $a_i/(a_i+1)$. Elimination therefore leaves the hub pivot

$$s(g)=2-g^2\sum_i\frac{a_i}{a_i+1},\qquad
g_*=\sqrt{\frac{2}{\sum_i a_i/(a_i+1)}}.$$

At $g=g_*$ the radical is spanned by the positive profile $h$ with hub value one and arm value $h_{i,j}=g_*(1-j/(a_i+1))$ at distance $1\le j\le a_i$. This is the linear solution between a virtual boundary value $g_*$ at depth zero and zero at depth $a_i+1$; the hub equation is $s(g_*)=0$. Each root still has square $2$, so its twisted sandwich is defined even when the full form has a radical.

Write $\mu$ for the largest eigenvalue of $B(g)$ and restrict its positive eigenvector to the two colors. On their amplitudes $(x,y)$, applying the hub color first and the opposite color second gives

$$C=\begin{pmatrix}-1&\mu\\-\mu&\mu^2-1\end{pmatrix},\qquad
\det C=1,\qquad \operatorname{tr}C=\mu^2-2.$$

At $g_*$, $\mu=2$ and $(C-I)(x,y)=2(y-x)(1,1)$. Thus $C^k=I+k(C-I)$ on this plane: equal color amplitudes are fixed, but an imbalance adds $2(y-x)h$ every lap. The lap is invertible even at this singular form. This differs from a [path pickup missing standing modes](https://github.com/infimalabs/morph/blob/HEAD/docs/math/ladder/observation.md#standing-modes-on-a-uniform-open-path), where the observation has a permanent kernel.

Below $g_*$ the plane has multipliers $e^{\pm i\theta}$, and above it $e^{\pm\eta}$, with $\cos\theta=\mu^2/2-1$ and $\cosh\eta=\mu^2/2-1$ on the respective sides. The simple Perron eigenvalue has derivative $\mu'(g_*)=h^\mathsf{T}B'(g_*)h/(h^\mathsf{T}h)=4/(g_*\,h^\mathsf{T}h)$. Consequently $\theta\sim 2\sqrt{\mu'(g_*)(g_*-g)}$ and $\eta\sim 2\sqrt{\mu'(g_*)(g-g_*)}$. The special point is a coupling in a real reflection model, not a location or a claim about a generic integer lattice.

The plane uses only that $B$ maps each color to the other, so it holds for every eigenvalue of every tree: each adjacency eigenvalue $\mu>2$ is a negative direction of $2I-B$ and an expanding plane of the lap, with $\lambda+1/\lambda+2=\mu^2$. The [level trees](https://github.com/infimalabs/morph/blob/HEAD/docs/math/ladder/higher-degree.md#which-cubic-units-are-stretches) place the top root of a prescribed hub law at $\mu^2$.

Replay `cargo test --locked --offline --features experimental --example pump_entry common_hub_weight_tunes_a_parabolic_star` for fixed profiles and four-lap drift, and for the onset coefficient against shifted power iteration on the weighted adjacency.

**Tangent is not on the boundary.** With independent positive hub weights $g_i$, set $r_i=a_i/(a_i+1)$ and $s(g)=2-\sum_i r_i g_i^2$. Start at $s(g)=0$ with a nonzero direction $d$ satisfying $\sum_i r_i g_i d_i=0$. For $D=\sum_i r_i d_i^2$ the straight edit has $s(g+td)=-Dt^2$, hence one negative form direction on **both** sides. The curve $(g+td)/\sqrt{1+Dt^2/2}$ has the same velocity but stays on the ellipsoid.

For the $i$th arm adjacency $B_i$, write $m_i(\mu)=e_1^\mathsf{T}(\mu I-B_i)^{-1}e_1$. The Perron equation is $\mu-\sum_i g_i^2m_i(\mu)=0$. At $\mu=2$, $m_i(2)=r_i$ and $m_i'(2)=-\|(2I-B_i)^{-1}e_1\|^2$. The derivative of the whole equation in $\mu$ is therefore $\|h\|^2$, with $h$ the hub-one null profile above using $g_i$ on arm $i$. Along the straight edit,
$$\mu(t)=2+\frac{D}{\|h\|^2}t^2+O(t^3),\qquad
\log\lambda(t)=2\operatorname{arcosh}(\mu(t)/2)\sim 2\,\frac{\sqrt D}{\|h\|}|t|.$$
Along the normalized curve the profile moves with the weights, but the lap stays parabolic and fixes the **current** profile. Neither the old profile nor a fixed pickup tracks it automatically. This compares individual real laps, not a switched product or an integer-lattice realization.

On arms $(1,2,5)$ use $g=(1,1,1)$ and $d=(4,-3,0)$: the carrier is still rank nine, but $\mu-2\sim(21/5)t^2$ on the line and vanishes on the curve. Replay `cargo test --locked --offline --features experimental --example pump_entry straight_star_tangent_stretches_but_boundary_curve_shears` for both signs, two step sizes, the moving fixed profile and four-lap shear.

## HARM.NULL — How many directions can expand?

- **Arrow**: reading; forgets.
- **Information**: Forgets. Signature bounds the number of expanding dimensions; it identifies neither the directions nor their rates. The identity preserves the same form and need not expand at all.
- **Status**: proved for real linear isometries of a nondegenerate symmetric form of signature $(p,q)$.
- **Plain**: Count eigenvalues of modulus greater than one with algebraic multiplicity; a nonreal conjugate pair counts twice. On their real generalized eigenspace $U$, backward iterates tend to zero, even with Jordan blocks. For $u,v\in U$, invariance gives $B(u,v)=B(C^{-k}u,C^{-k}v)\to0$. Thus every pairing in $U$ vanishes. Projection onto either the positive or the negative coordinate space is injective there, so $\dim U\le\min(p,q)$. In Lorentzian signature there can be one expanding real eigenvalue, never an expanding complex pair. Lehmer’s Salem law uses that one direction; the bound alone does not classify its polynomial. The bound needs a nondegenerate form: the affine rank-nine shear in [HARM.REFLECT](#harmreflect--reflections-among-neighbors) is a reflection example with a radical, not an application of it.
- **GA**: Independent expanding rays have a **nonzero** exterior product, but its squared length is the determinant of their zero Gram matrix. In three orthogonal $(1,1)$ planes write $e_i^2=1$, $f_i^2=-1$. Take one reflection pair per plane with normals $-e_i$ and $(5e_i+3f_i)/4$. Their lap stretches each $e_i+f_i$ by four: three independent expanding rays, the most signature $(3,3)$ allows. Their trivector grows by $4^3$ while its square remains zero. This is a real reflection representation, not a six-node integral Cartan example for plastic.
- **Compose**: Any product preserving the same form obeys the same bound. A rational reciprocal law containing plastic must also contain its reciprocal cubic: $\rho,1/\beta,1/\bar\beta$ give **three** expanding dimensions, so signature alone requires rank at least six. Forests are excluded by a separate result with its own reason, not by this bound: [two-colouring makes $\lambda+\lambda^{-1}$ real](https://github.com/infimalabs/morph/blob/HEAD/docs/math/plastic/reflections.md#can-a-diagram-carry-plastics-sixth-turn), which no plastic conjugate satisfies. Diagrams with cycles are treated in [the cycle proofs](https://github.com/infimalabs/morph/blob/HEAD/docs/math/plastic/reflections.md#does-a-diagram-with-a-cycle-carry-plastic).
- **Witness**: `examples/atlas/harm_null.rs` checks the marked rank-ten lap on all basis pairings. The $A_9$ chain is positive and the full determinant is $-1$; opposite signs of its Coxeter polynomial at 1 and 2 certify a growing root. In signature $(3,3)$ the witness evaluates the rotor sandwiches, every ray pairing, a nonzero blade coefficient and its zero square using exactly representable dyadic numbers.
- **Evidence**: `examples/atlas/harm_null.rs`; `docs/math/plastic/reflections.md`.

Without a symmetrizing form, use a different observation: [read the ordered lap at \(-1\) and compare it with its reverse](https://github.com/infimalabs/morph/blob/HEAD/docs/math/plastic/reflections.md#what-can-be-ruled-out-before-bounding-the-six-edge-labels). At six nodes a positive plastic factor forces a perfect matching. Even a perfect matching and unequal directional products around a cycle do not guarantee the factor.
