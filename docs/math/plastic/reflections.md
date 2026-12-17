# Where does plastic occur in a reflection group?

A Coxeter lap is a product of the diagram's simple reflections, each used once in a specified order. Distinguish the following questions about the plastic number $\rho>1$, the real root of $F=x^3-x-1$:

| Question | Answer in the models below |
|---|---|
| Does the exceptional ladder use the plastic law? | Yes, as a delayed polynomial. Its expanding roots approach $\rho$, but every rung takes the value $\rho^8$ at $\rho$. |
| Does joining two ends square the stretch? | No. Join [two $E_8$ long tips](../ladder/lattice.md#what-crosses-when-a-reflection-chain-actually-joins-the-ends) through $k$ new nodes. Between the [marked $A_4$ hubs](../../research/phase/salem/ladders.md#which-law-does-a-marked-end-repeat) count $k+8$ nodes: each long arm contributes four. The end product is $F^2$; the stretch still tends to $\rho$. |
| Can two-way links reproduce plastic's trace sequence? | Not with one fixed real matrix of equal weights in opposite directions. Such a matrix is symmetric: its eigenvalues $\mu$ are real, so its shifted power-sum matrix $[p_{i+j+2m}]=\sum\mu^{2m}vv^{\mathsf T}$, $v=(1,\mu,\mu^2)^{\mathsf T}$, is positive semidefinite. Plastic's determinant is $-23$ and supergolden's is $-31$ at every even shift. Thus no symmetric matrix of any size can match even the tail of either trace sequence. Golden's two-by-two determinant is $5$, and its traces are realized by $\left(\begin{smallmatrix}1&1\\1&0\end{smallmatrix}\right)$. One-way links or an ordered lap can break the symmetry; matching only the leading growth rate is a different question. Replay `cargo test --locked --offline --features experimental --example pump_entry two_way_links`. |
| Can a lap have $+\rho$ as an eigenvalue? | Yes. A [closed symmetric diagram](#how-can-a-closed-lap-carry-both-signs) on 12 nodes carries the whole plastic step and its area action. No forest works. |
| Can a lap have $-\rho$ as an eigenvalue? | Yes, on five nonsymmetrizable nodes or 16 symmetric ones. [Either sign forces a faster positive mode above golden](#how-few-nodes-can-carry-each-sign). |

**Words and coordinates.** *Up/down* means changing the rank of the ladder, not moving one step in time. *Left/right* means a sense of turning in a chosen oriented plane; conjugation reverses that choice without adding a dimension. An *oriented surface element* is a bivector: three points supply two edge differences. An *oriented volume element* is a trivector, requiring three edge vectors. Under the plastic companion the faces run the reciprocal cubic while the signed volume stays fixed ([grade check](../../../examples/pump_entry/volume_grades.rs)); that does not make the companion a Coxeter element.

The [star ladder](../ladder/star.md) is the home for the rank recurrence, the returning golden clock ($\Phi_5$ at ranks $4\bmod5$, $\Phi_{30}$ at $8\bmod30$), the quintic's sixth turn and the stereographic chart. The [golden fold](../golden/fold.md) concerns the marked rank-eight state, not a tick between ranks.

## Can an oriented blade travel across a switch?

**An area coordinate can vanish while a third of the area still projects onto the old plane.** In the $A_2$ simple-root basis take the labelled edges $(2,1),(1,2)$. Their blade is $3A$ with $A=\alpha_0\wedge\alpha_1$. The Cartan metric gives each root square 2 and adjacent roots pairing $-1$, so the area is $3\sqrt3$.

Embed the plane in $A_3$ by appending a zero coordinate. One lap $s_0s_1s_2$ (rightmost first) sends $\alpha_0,\alpha_1$ to $\alpha_1,\alpha_2$. The blade becomes $3B$, where $B=\alpha_1\wedge\alpha_2$. Dropping the new coordinate gives zero. Orthogonal projection gives

$$\operatorname{proj}_A(3B)=3\frac{\langle A,B\rangle}{\langle A,A\rangle}A=A,\qquad
\langle A,B\rangle=\det\begin{pmatrix}-1&0\\2&-1\end{pmatrix}=1,\quad \langle A,A\rangle=3.$$

One continuous path between the blades is to rescale
$$D_t=(1-t)A+tB=((1-t)\alpha_0-t\alpha_2)\wedge\alpha_1,\qquad 0\le t\le1,$$
to area $3\sqrt3$. This works because $\|D_t\|^2=3-4t(1-t)\ge2$. The lap fixes the endpoints, not the path.

The two edges still give only a **bivector**. Completing the initial pair with $\pm\alpha_2$ gives opposite signed volumes. Nor does a [ball-mass exponent of three](../../research/recursive/gamma-and-places.md#a-root-system-with-a-continuously-adjustable-dimension) supply a third edge: on $A_2$ the three positive roots at multiplicity $1/6$ already give $2+2(3/6)=3$.

**Changing coordinates is not changing the step.** Within $A_2$, a chart $H$ sends the edges to their $H$ images, the metric to $H^{-\mathsf T}GH^{-1}$ and the lap $C$ to $HCH^{-1}$. Decode signed area coefficients by multiplying by $\det H^{-1}$. A shear and a reversed chart both recover the old edges and areas at each of the next three ticks. With the chart fixed, substituting the first reflection for $C$ gives $-3$ instead of $+3$ after one tick. Reversing the two reflections keeps $+3$ but changes the edges. Even signed area cannot identify the step.

Replay `cargo test --locked --offline --features experimental --example pump_entry switched_root_words`.

## Every catalogued plastic identity, read on the ladder

**Plastic is a limit of the ladder, never a root of a rung.** Write $R=x^3+x^2-1=-F^*$, with $F^*(x)=x^3F(1/x)$. On every rung $n\ge3$, $(x-1)E_n=x^{n-2}F+R$. At $\rho$ the delayed term vanishes, $R(\rho)=\rho^4$ and $(\rho-1)\rho^4=1$. Hence

$$E_n(\rho)=\rho^8,\qquad \operatorname{Res}(F,E_n)=N(\rho)^8=1.$$

So $F$ and $E_n$ share no root even modulo a prime. The [exact replay](../../../examples/pump_entry/plastic/dictionary.rs) checks ranks 3–60. Unqualified test names below are filters for the `pump_entry` example.

| Identity | Source | Ladder or lattice reading | Verdict |
|---|---|---|---|
| $(x-1)E_n=x^{n-2}F+R$; $x^8F-F^*=(x-1)L$ | [star ladder](../ladder/star.md#balance-the-dual-pair-rotation-unity-salem), [exchange](../../research/phase/salem/exchange.md#a-family-approaching-plastic), [ladder note](../../research/phase/salem/ladders.md#two-ladders-for-each-landmark) | Coxeter polynomial of $T_{2,3,n-3}$, Lehmer at $n=10$ | **Proved** (cited GHM): `the_blend_is_the_weyl_coxeter_element_on_a_lattice_whose_signature_decides` |
| $1=\rho^{-2}+\rho^{-3}=\rho^{-1}+\rho^{-5}$, the only two carries | [arithmetic](../../research/handbook/arithmetic.md#how-many-ways-can-two-powers-make-one), [pair selection](../../research/handbook/arithmetic.md#which-one-selects-the-pair), [star ladder](../ladder/star.md#plastics-quintic-adds-only-a-sixth-turn) | The first gives $\rho^3=\rho+1$, the second $(\rho-1)\rho^4=1$ in the unit calculation above. | **Proved**: `dictionary::every_rung_takes_the_value_rho_to_the_eighth_at_plastic`, `plastic_reaches_the_quintic_and_its_blend_adds_only_the_sixth_turn` |
| $x^kF\pm R=0$ near $\rho$ | [gap proof](../ladder/growth.md) | $x-\rho\sim\mp\rho^{4-k}/(3\rho^2-1)$. The ladder uses $+R$ with $k=n-2$; the opposite comparison uses $-R$ with $k=n$. | **Asymptotic**: `both_delayed_filters_approach_plastic_at_the_cubic_rate` checks $10\le n\le30$, both leading terms within 1% at 30. |
| $E_n(1)=9-n$, $E_n(-1)=(1+(-1)^n)/2$ | [star ladder](../ladder/star.md#unity-reads-the-lattice-determinant) | $\det A$ of the Cartan matrix; $\pm\det(I+C)$, so a half-turn occurs exactly on odd rungs | **Proved**: `the_cartan_determinant_is_the_ladder_at_unity` |
| $\Phi_{30}=(u+(1-\phi)v)(u+\phi v)$ | [golden fold](../golden/fold.md#which-part-of-the-rank-eight-tick-sees-a-600-cell) | The rank-eight law is the norm of the $H_4$ quartic. | **Proved:** `the_golden_rungs_split_into_the_h2_and_h4_coxeter_polynomials` multiplies the two quartics in $\mathbb Z[\phi][x]$. |
| $(\rho-1)/(\rho+1)=\rho^{-7}$, $u_\rho=\rho^{-14}$ | [star ladder](../ladder/star.md#one-compact-chart-unity-and-the-flip-as-poles) | The chart ceiling: rung points $u_n$ rise to it; $(x-1)x^7\equiv x+1$ | **Proved**: `dictionary::every_rung_…`, `the_stereographic_chart_puts_unity_and_the_flip_at_poles_and_one_stretch_between` |
| $y^3+y^2-4y-5$, with $\rho+1/\rho\in(2.079,2.080)$ | [star ladder](../ladder/star.md#balance-the-dual-pair-rotation-unity-salem) | Real root: limit of rung traces $\lambda_n+1/\lambda_n$. Nonreal pair: the [obstruction below](#can-a-diagram-carry-plastics-sixth-turn); discriminant $-23$ | **Proved**: `forward_and_reciprocal_laws_close_into_one_trace_cubic`, `dictionary::no_tree_carries_plastic_and_only_a5_joins_the_sixth_turn_to_a_rung` |
| $\lvert\beta\rvert=\rho^{-1/2}$; $T_n-\rho^n=2\rho^{-n/2}\cos(n\arg\beta)$ | [exchange](../../research/phase/salem/exchange.md#what-the-integer-trace-sees) | The conjugate pair no tree tick carries; Salem rungs put their conjugates on the circle instead | **Proved**: the obstruction test |
| Perrin $P_k=\operatorname{tr}M^k$, $P_p\equiv0\pmod p$ for prime $p$ | [arithmetic](../../research/handbook/arithmetic.md#which-one-selects-the-pair) | For any integer matrix $C$, nonconstant closed walks in $\operatorname{tr}C^p$ rotate in equal-weight packets of $p$. Fermat on constant walks leaves $\operatorname{tr}C\bmod p$: zero for plastic, $-1$ on connected rungs and $-2$ at rank three. | **Not an eigenvalue test**: `dictionary::rung_traces_keep_perrins_congruence` |
| $x^5-x^4-1=F\Phi_6$, the long rule | [atlas](../../atlas/local.md#localjoin--two-whole-number-rules-that-run-both-ways), [star ladder](../ladder/star.md#plastics-quintic-adds-only-a-sixth-turn), [exchange](../../research/phase/salem/exchange.md#how-far-from-baseline-can-an-arc-get-before-the-mean-settles) | No forest carries the quintic itself. Its **delayed blend** gives the different law $E_n\Phi_6$, realized by $E_n\sqcup G_2$. | **Proved**: the only connected simply laced tree with that whole decorated law is $A_5$ at $n=3$ ([coefficient test](#can-a-diagram-carry-plastics-sixth-turn)). |
| $x^2F+F^*=(x+1)(x^4-x^3-x^2-x+1)$ | [ladder note](../../research/phase/salem/ladders.md#a-shared-quartic-that-spins-and-scales-a-point) | Opposite-sign rung at delay two (rank five); the quartic divides $C(Y_{3,4,8})$ | **Proved**: the obstruction test |
| $x^mF-R$ | [ladder note](../../research/phase/salem/ladders.md#which-end-flips-the-sign) | Far end $B_2$ | **Proved**: `salem::upper` |
| $T_{2,3,k}$ and $Y(2,3,r)$ limits | [ladder note](../../research/phase/salem/ladders.md#which-law-does-a-marked-end-repeat) | Already diagrams | **Proved**: `every_three_armed_star_blends_its_short_arm_law_with_the_reversal` |
| $\rho$ lies in no real Salem field | [ladder note](../../research/phase/salem/ladders.md#can-one-salem-coefficient-contain-golden-and-plastic-exactly) | Same discriminant $-23$ as the trace cubic | **Proved** by the argument; discriminant in the obstruction test |
| Regulator $\ln\rho$ | [arithmetic](../../research/handbook/arithmetic.md#the-logarithmic-step-as-a-field-invariant) | Limit of rung entropies $\ln\lambda_n$ | **Proved** as a limit: `salem_rungs_have_one_expanding_pair_rising_below_plastic` |
| Residue $2\pi\ln\rho/\sqrt{23}$ | same | none | **No reading**: $\mathbb Q(\rho)$ is no rung's field (row above), so its zeta function belongs to no rung |
| $1=r_n^{-(n-1)}+r_n^{-n}$, $n\ge4$ | [arithmetic](../../research/handbook/arithmetic.md#which-one-selects-the-pair) | none | **No reading**: $r_n<\rho$, since $\rho^n-\rho-1=\rho^n-\rho^3>0$. Below $\rho$, McMullen's Theorem 7.6 and Corollary 7.7 leave only Salem stretches. $r_n$ is not reciprocal, and no Pisot number lies below $\rho$ |
| $z^3-z^2+1=-R(-z)$, $z^6-z^2+1=-F(-z^2)$ | [morphic](../../research/phase/morphic-numbers.md#do-complex-numbers-add-new-morphic-scales) | none | **No reading**: their largest roots are nonreal, of modulus $\rho^{1/2}$; a forest's Coxeter roots off the circle are real (below) |
| $X^6-3X^4-4X^3+X^2+X-1$, for $\phi\rho$ | [arithmetic](../../research/handbook/arithmetic.md#combining-the-two-scales) | none | **No reading**: disjoint union multiplies characteristic polynomials and takes the maximum of the component radii, not their product. Adding a connecting edge is a different operation. The conjugate $\phi\beta$ is nonreal with modulus $\phi\rho^{-1/2}>1$. |
| Shares $\rho^{-(2n+k)}$ and the common refinement $A,B,C$ | [arithmetic](../../research/handbook/arithmetic.md#how-many-ways-can-two-powers-make-one) | none | **No reading**: lengths of a self-similar subdivision; no reflection acts on them |
| Gap-length poles at the zeros of $F_n(B^s)$ | [morphic](../../research/phase/morphic-numbers.md#why-do-the-poles-repeat) | none | **No reading**: the poles depend on a chosen base $B$, which no diagram fixes |
| $b=1/(1+\rho)=\rho^{-3}$; widths $t^3,t^4,t^5$ with $t/(1+t)=t^3$ | [exchange](../../research/phase/salem/exchange.md#after-nine-scale-changes-does-a-phase-remain), [exchange](../../research/phase/salem/exchange.md#three-pieces-do-the-cuts-follow-the-material) | The morphic pair again | **No further reading**: interval exchanges, not reflection groups |
| The two-piece first return has a quadratic ratio | [exchange](../../research/phase/salem/exchange.md#when-the-mark-decides-the-next-contact) | none | **No reading**: a statement about $2\times2$ integer matrices |

The same plastic polynomial also occurs in causal filters, split budgets and labelled histories. The identity can be exact without the operation being a reflection. Equivalent forms in the six source sheets are grouped below.

| Identity and source | Reading and verdict |
|---|---|
| [Impulse and ordered delays](../../research/phase/morphic-numbers.md#what-happens-to-a-single-unexpected-jump) · [fillings](../../atlas/local.md#localcount--counting-the-fillings-of-a-length): $H(z)=1/(1-z^2-z^3)$, $h_n=\sum_{2a+3b=n}\binom{a+b}{b}$. | **Proved algebraic reading:** the denominator is $F^*(z)=-R(z)$, one input to the blend, **not** the rung law. Expand $\sum_{m\ge0}(z^2+z^3)^m$ to count the words. `dictionary::impulse_counts_invert_the_reversed_plastic_law` multiplies the counted series by $F^*$ and recovers the unit impulse. Its modal weights $r^2/F'(r)$ assume zero prehistory and that particular launch; the diagram does not specify them. |
| [Companion volume](../../research/phase/salem/exchange.md#what-is-exact): for a monic law of degree $d$, $\det T=(-1)^d a_0$. [Faces and the return term](modes.md#why-does-the-returning-cubic-describe-oriented-faces). | **Proved:** the plastic companion has determinant $+1$, and its action on oriented faces has law $R$. These are distinct from preserving the positive Euclidean length of each face. A rank-$n$ Coxeter lap multiplies oriented volume by $(-1)^n$, one sign per reflection. Lehmer's rank-ten lap therefore agrees on the sign without being the plastic step. Exact matrices: `volume_grades_swap_the_two_charges_and_close_the_delay`. |
| [Histogram and two-tap forms](../../research/handbook/arithmetic.md#what-stays-fixed-while-a-branch-actually-grows) · [local taps](../../atlas/local.md#localtaps--two-routes-to-one-neighboring-value): $1-z-z^5=(1-z^2-z^3)\Phi_6(z)$; $\rho^5=\rho^4+1=\rho^3+\rho^2$. | **Proved:** these are the reversed quintic factorization and the two carries above (`plastic_reaches_the_quintic_and_its_blend_adds_only_the_sixth_turn`). Modulo the short law the two tap routes agree; with only the long rule a sixth-turn remainder can survive. A checksum gives neither the last legal edit nor a capacity bound. |
| [Mixed scales](../../research/handbook/arithmetic.md#combining-the-two-scales): $\phi^a\ne\rho^b$ for positive integers $a,b$; the four shares $\phi^{-i}\rho^{-j}$ for $i=1,2$ and $j=2,3$ sum to one. | **No clock identification:** the fields of degrees two and three intersect in $\mathbb Q$; the conjugate of $\phi^a$ has modulus below one, excluding a rational common power. Thus the two positive scale increments have no common logarithmic grid. The sum factors as $(\phi^{-1}+\phi^{-2})(\rho^{-2}+\rho^{-3})$; `dictionary::four_mixed_shares_restore_one_in_the_six_coefficient_basis` verifies conservation, not a rung transition. |
| [Two measurements on one address](../../research/handbook/arithmetic.md#what-the-two-measurements-remember): $A=\phi^{-(n+k)},\ V=\rho^{-(2n+k)}$; the exponent difference recovers depth $n$. [Cut comparisons](../../research/handbook/arithmetic.md#can-a-unit-distinguish-positions-by-interfering-with-its-own-readings). | **No reading:** the exponents count turns in a subdivision. Neither label order nor a Cartan metric follows from the two totals; projecting positions onto cut signatures loses still more. The binomial sampling peaks require a choice of weighting. |
| [Sign and inverse changes](../../research/phase/morphic-numbers.md#do-complex-numbers-add-new-morphic-scales): $w=1/z$ sends $z+1=z^a$ to $w+1=w^{1-a}$ and $z-1=z^b$ to $w-1=-w^{1-b}$. | **No additional rung:** these are changes of variable in the two morphic equations, not extra commuting time steps. The finite search for fourth-root-of-unity twists is not an all-exponents exclusion. |
| [Shared Salem factors](../../research/phase/salem/ladders.md#rungs-shared-by-plastic-and-golden): five plastic upper rungs have the listed factors in common with golden rungs. | **Proved for the five pairs:** `dictionary::five_shared_factors_divide_both_named_ladders` divides both signed blends by each factor exactly. The source's gcd survey addresses completeness only through delay 40. A shared factor gives common modes, not equality of the two growth constants. |
| [Alternating residual](../../research/phase/salem/ladders.md#does-the-parent-supply-its-own-alternating-clock) · [degree-seven extension](../../research/phase/salem/ladders.md#what-does-degree-seven-add-to-the-sign-clock): for the shared quartic $Q$, $(S+1)Q(S)s=0$ or $(S^3+1)Q(S)s=0$. | **Proved:** $h=Q(S)s$ negates after one or three ticks respectively; in the second case $\Phi_6$ is the extra factor. $Q(-1)=3$, so the alternating part in the first case is $h/3$, not $h$. The integer checks `salem_clock_keeps_the_sign_across_the_full_sample_range` and `salem_clock_split_replays_the_seventh_degree_parent` use the residual, not an assumed phase. |
| [Rank return](../ladder/star.md#which-higher-rank-can-carry-the-rank-eight-clock-unchanged) · [signed neighbor exchange](../../research/phase/salem/exchange.md#can-a-local-exchange-generate-a-salem-phase-without-supplying-the-phase): $E_{n+1}-E_n=x^{n-2}F$. | **Proved:** lower ranks 4 through 8 carry their entire one-tick clock to higher ranks at intervals of 5, 8, 12, 18 and 30, respectively. From rank 9 onward no whole clock returns, even when individual modes do. Test: `native_whole_clock_returns`. |
| [Reciprocal contacts](../../research/phase/salem/exchange.md#after-nine-scale-changes-does-a-phase-remain): $b(m)+b(1/m)=1$; at plastic $b=\rho^{-3}$. [Mixed gaps and Mellin poles](../../research/handbook/arithmetic.md#combining-the-two-scales): $Z(s)=g^s/(1-\phi^{-2s}-\rho^{-3s})$. | **No reading:** the first rule adds displacements of a marked interval; the second counts gaps after geometric subdivision. Neither specifies a Coxeter operator. An irrational displacement in turns is not itself a Salem eigenvalue. |

### Can a diagram carry plastic's sixth turn?

**Proved: no forest carries $F$, so none carries $F\Phi_6$.** On a forest every Coxeter element is conjugate to the bicolored one (Bourbaki, *Lie Groups and Lie Algebras*, Ch. V §6.1). [The bicolored determinant](../../research/phase/salem/ladders.md#star-trees-and-their-limits) reduces $\det(xI-C)$ to $\det((x+1)^2I-xBB^\mathsf T)$, up to factors $x+1$. Every eigenvalue $\lambda\ne-1$ therefore satisfies $\lambda+\lambda^{-1}=\mu^2-2$ for some eigenvalue $\mu^2\ge0$ of $BB^\mathsf T$, so $\lambda+\lambda^{-1}$ is real. The same holds with the $B_2$ and $G_2$ labels, where $UV$ is similar to a positive semidefinite matrix. A plastic conjugate $\beta$ is nonreal with $\lvert\beta\rvert=\rho^{-1/2}\ne1$, so $\operatorname{Im}(\beta+\beta^{-1})=\operatorname{Im}\beta\,(1-\lvert\beta\rvert^{-2})\ne0$. Equivalently, the trace cubic $y^3+y^2-4y-5$ has discriminant $-23<0$. Since $F$ is irreducible, it divides no forest's Coxeter polynomial. As an independent check, the test enumerates every rooted tree on 3 to 12 nodes, 7,811 level sequences, with the counts per size checked against the known sequence; it finds $F$ dividing none.

The obstruction applies to any two-colour lap on a symmetrizable diagram, at every signature. A forest guarantees it for **every** order. With a cycle, orders need not be conjugate and the diagram need not even admit two colours. See [the cycle case](#does-a-diagram-with-a-cycle-carry-plastic).

**What carries the sixth turn.** $\Phi_6$ alone is the Coxeter polynomial of $G_2$, and $D_4$ gives $\Phi_2^2\Phi_6$. A disjoint union multiplies polynomials, so $E_n\sqcup G_2$ has $\Phi_6E_n$, and

$$(x-1)\Phi_6E_n=x^{n-2}(x^5-x^4-1)+(x^5+x-1)$$

is the [quintic ladder](../ladder/star.md#plastics-quintic-adds-only-a-sixth-turn). Here $G_2$ is one two-node component disjoint from the rung. This realizes the product polynomial; it need not split every integer scalar history into two integral histories.

- **Proved:** the [LOCAL.PARK](../../atlas/local.md#localpark--parking-what-the-short-rule-does-not-carry) dormant pair $(d_1,d_2)$ ticks on its own by $(d_1,d_2)\mapsto(d_2,d_2-d_1)$. The golden matrix $\left(\begin{smallmatrix}0&1\\1&1\end{smallmatrix}\right)$ conjugates this tick into $G_2$'s Coxeter element over the integers. The parked clock *is* the $G_2$ tick in another integer basis, not merely a tick with the same polynomial.
- **Connected simply laced trees, all ranks:** let a forest have $N$ vertices, $m$ edges and $M_j$ matchings of size $j$. In its [matching formula](../../research/phase/salem/ladders.md#star-trees-and-their-limits) $\sum_j M_j(-x)^j(x+1)^{N-2j}$, the coefficient of $x^{N-1}$ is $N-m$: the empty matching contributes $N$, the one-edge matchings contribute $-m$, and larger ones cannot reach that degree. For a connected tree this coefficient is **1**, so its Coxeter trace is $-1$.
- For $n\ge4$ the $E_n$ diagram is a connected simply laced tree, also of trace $-1$. The sixth turn has trace $+1$. Thus the coefficient just below the leading term of the monic product $E_n\Phi_6$ is **0**, not 1: no connected simply laced tree has that whole law. At $n=3$, $E_3=\Phi_2\Phi_3$ comes from $A_1\sqcup A_2$ and has trace $-2$. Now $E_3\Phi_6=(x^6-1)/(x-1)$ is exactly the five-node path's law; the five-node enumeration verifies that only the path does it. This exception realizes the **decorated rung**, not $x^5-x^4-1$.
- The coefficient argument concerns a **whole polynomial**, not a proper factor. On a weighted tree the one-edge term uses the sum of the edge weights (products of opposite Cartan entries), not the number of edges. The coefficient need not be 1, so this argument does not exclude connected weighted realizations.

Test: `dictionary::no_tree_carries_plastic_and_only_a5_joins_the_sixth_turn_to_a_rung`.

### Does a diagram with a cycle carry plastic?

Write $C=s_0s_1\cdots s_{n-1}$ on column vectors: the **last** reflection acts first. Split the Cartan matrix $A=U+L$ into upper and lower unitriangular halves. Then $C=-U^{-1}L$ gives $\det(xI-C)=\det(xU+L)$. Applying the reflections in the opposite order gives $C^{-1}$ and reverses the polynomial; these polynomials need not agree for a nonsymmetrizable cycle. The [matrix test](../../../examples/pump_entry/cycle_plastic.rs) cross-checks the determinant at two residues on labelled families of three to five nodes.

A determinant term picks disjoint directed cycles and leaves the other nodes fixed. A fixed node contributes $x+1$. A cycle of length $\ell\ge2$ contributes $-\lvert\Pi\rvert x^u$, where $\Pi$ is the product of its Cartan entries and $u$ counts its steps to a higher index. The permutation sign and the $\ell$ negative entries combine to $-1$. An edge of product $m$ therefore contributes $-mx$, as on a tree. Both triangular halves have determinant one, so **every Coxeter polynomial begins and ends with 1**: $F=x^3-x-1$ cannot be the whole law. The search also tests the sign reflection $-F(-x)=x^3-x+1$. This is distinct from the monic reciprocal $R=x^3+x^2-1$: an $R$ factor in one order is an $F$ factor in the reverse order.

#### How can a closed lap carry both signs?

**Run the clock on differences, not on equal copies.** Connected symmetric diagrams carry $+\rho$ and $-\rho$ on 12 and 16 nodes respectively, or 48 and 32 with only simple edges. Each lap uses every node once. There is no reset or [outgoing arm](../ladder/star.md#what-happens-if-one-arm-never-sends-the-tip-back). The states are signed.

Start with an upper unitriangular integer matrix $U$ allowing either sign and write $C_U=-U^{-1}U^t$. Replace each node by two consecutive, unlinked nodes. For each strict upper entry $u$, put bonds of weight $|u|$ between like copies if $u<0$ and opposite copies if $u>0$, with no bonds for zero. This is the [signed graph 2-lift](https://arxiv.org/abs/math/0312022). The new upper half $V$ has only nonpositive off-diagonal entries, so $V+V^t$ is a legal Cartan matrix. On $Jz=(z_i,-z_i)_i$ **both** $VJ=JU$ and $V^tJ=JU^t$ hold. Hence $C_VJ=JC_U$: the ordered lap works, not just the adjacency matrix. Equal copies see $U$ with every strict upper entry replaced by $-|u|$. The two spaces span over $\mathbb Q$; their integer lattices together have index $2^{\dim U}$ since each pair must agree modulo two.

For upper unitriangular $A,B$ of size $n$, take

$$U=\begin{pmatrix}A&-A-B\\0&B\end{pmatrix},\qquad Kv=(v,v),\qquad C_UK=KB^{-1}A^t.$$

Indeed $UK=\binom{-B}{B}$ and $U^tK=\binom{A^t}{-A^t}$. Adding the right block column of $xU+U^t$ to the left, then the bottom block row to the top, gives a zero top left block. The determinant is $\det(xB-A^t)\det(xA-B^t)$.

**Choose a law.** For any monic integer $p$ of degree $n$ with $p(0)=(-1)^n$, put ones on the first superdiagonal of $A=I$ and put $b_1,\ldots,b_{n-1}$ above the diagonal in the last column of $B=I$. Expansion in that column gives
$$\det(xB-A^t)=(x-1)^n+x\sum_{i=1}^{n-1}b_i(x-1)^{i-1}.$$
So read the $b_i$ directly from $(p-(x-1)^n)/x$ in powers of $x-1$. For the other unit constant sign, first multiply $p$ by $x+1$. Thus every algebraic unit occurs on a closed diagram, and only units can occur since each integral reflection has determinant $-1$. Occurrence alone neither singles out plastic nor makes it dominant.

**Positive sign: keep the triple through a charge change.** Use

$$A=\begin{pmatrix}1&1&0\\0&1&1\\0&0&1\end{pmatrix},\qquad
B=\begin{pmatrix}1&0&-q\\0&1&3\\0&0&1\end{pmatrix},\qquad
E(a,b,c)=K(a+b+c,b-a,a).$$

For $v=(a+b+c,b-a,a)$, $B^{-1}A^tv=(a+(q+1)b+c,c-b,b)$. Thus the same integer encoding gives
$$C_VJE(a,b,c)=JE(b,c,a+qb).$$
Read back $(v_3,v_2+v_3,v_1-v_2-2v_3)$ from the first member of each of the first three pairs. The host changes the bonds between laps, not the stored state. Charge one gives the plastic step $T$; at two the plane $c=a+b$ runs Fibonacci. The tick is $(b,c,a+2b)$, not the padded golden step $(b,a+b,-c)$ despite their common law.

At $q=1$ the other three coordinates in the difference space are the [moving faces](../recurrences/rulers.md#the-doubled-state-and-reader). With $P=[E\ D]$ take

$$D^t=\begin{pmatrix}-1&-4&-1&-2&-4&-1\\-2&-5&4&-3&-5&3\\-7&10&-8&-8&9&-7\end{pmatrix}.$$

Multiplication gives $\det P=-1$, $C_UP=P\operatorname{diag}(T,T^{-t})$ and $P^t(U+U^t)P=\left(\begin{smallmatrix}0&I\\I&0\end{smallmatrix}\right)$. The lift doubles this pairing. An edge alone has zero Cartan square even as it grows.

**What survives a change of charge?** The edge runs in a subspace. The face runs in a **quotient**: adding any edge leaves its reading unchanged. This works even at $q=0$, where the symmetric pairing loses a direction.

Write $E=KS$, $S(a,b,c)=(a+b+c,b-a,a)$ and $z=(v,v+w)$ before the sign lift. For $w=(x,y,z_3)$ read
$$h=E^tUz=-S^tAw=(-x,-x-2y-z_3,-x-y).$$
This is an integral change of coordinates on $w$, independent of $q$. Since $UC_U=-U^t$, we have $C_U^t U C_U=U$. Together with $C_UE=ET_q$ this gives $h'=T_q^{-t}h$ at every lap, where $T_q(a,b,c)=(b,c,a+qb)$. The **symmetric** reading instead is
$$E^t(U+U^t)z=(I-T_q^{-t})h=S^t(B^t-A)w.$$
The last matrix has determinant $q$. A face basis pairing to $I$ over the integers therefore requires $q=\pm1$.

**Building the paired basis.** For $q\ne0$ seek the face in a graph $v=Zw$. Making the triangular form vanish there gives $BZ-Z^tA=-B$, solved by
$$qZ=\begin{pmatrix}3-q-q^2&4q+3&1\\4q&-13&q\\1&q+1&-q-4\end{pmatrix}.$$
Indeed, with $G=\binom Z{Z+I}$, $G^tUG=0$ makes the graph exactly $\ker(G^tU)$ by dimension. Then $G^tUC_UG=-G^tU^tG=0$ proves invariance. Thus $D_q=G[S^t(B^t-A)]^{-1}$ pairs to $I$ and runs by $T_q^{-t}$. This gives the displayed $D$ at one and is integral at minus one too. At zero even a rational invariant complement fails: $C_U-I$ has nullity one, since solving $(U+U^t)z=0$ forces $w=0$ (the top block in $(v,w)$ coordinates forces $w\in\mathbb Q e_1$, and the first bottom equation then gives $2x=0$). Both the edge and the quotient have a fixed line.

**Why no one complement works for two charges.** Any complement would be a graph $v=Zw$. Put $n=(1,-1,1)^t$. The lap gives
$$w'=Nw,\qquad v'=B^{-1}A^tv-(B^{-1}B^t+N)w,\qquad N=A^{-1}B^t.$$
For $w=e_3$, $w'=n$ and $v'_1=v_1+q(v_2+v_3-1)-1$. Agreement at two charges forces $v_2+v_3=1$, hence $(Zn)_3=v'_3=v_2+v_3-2=-1$. But for $w=e_1$, $w'=e_1-qn$ and $v'_3=v_2+v_3+2q$, forcing $(Zn)_3=-2$.

For example, start at $De_2$. The first plastic lap gives $De_1$. Switch to charge two: the first coordinate becomes $-15$, not the $-5$ in $DT_2^{-t}e_1$. The quotient reading still advances exactly.

**Two independent triples on 24 connected nodes.** Keep the twelve-node edge diagram and add a second with $A,B$ exchanged. The second now carries $Kw$ to $KNw$ with $N=A^{-1}B^t$. Read the face by the same $h=-S^tAw$ as above. This is a fixed unimodular encoding: for $h=(a,b,c)$ store $w=(-a,a-c,2c-a-b)$. Thus the second diagram advances the face by $T_q^{-t}$ even through zero, without borrowing coordinates from the edge.

Join the first signed pair of one diagram to the first pair of the other by all four unit bonds. Each half is connected: the superdiagonal chain and the three diagonal bonds between blocks reach every base node, and the triangle through the first superdiagonal and its matching diagonal bond exchanges sheets. Sweep one whole diagram before the other. At each cross-link the opposite pair is either untouched or finished, hence sums to zero. Keeping only the like-sign links breaks the update.

Read the invariant contraction $h^tv$ from the decoded face and edge $v$. It is **not** their Cartan pairing: each diagonal copy $K$ is isotropic and the cross-links cancel, so the joint encoded space has zero form. The 24 nodes are an upper bound; the general three-layer construction below would use 36 for $\operatorname{diag}(T_q,T_q^{-t})$ before adding a connector.

**Negative sign.** Take

$$A=\begin{pmatrix}1&-1&-1&-1\\0&1&0&0\\0&0&1&-1\\0&0&0&1\end{pmatrix},\qquad
B=\begin{pmatrix}1&-1&0&-1\\0&1&-1&0\\0&0&1&-1\\0&0&0&1\end{pmatrix}.$$

Now $\det(xB-A^t)=(x+1)(x^3-x+1)$, so the difference space carries $-\rho$ and its reciprocal. In **both** examples the monic law on equal copies is negative at 10, so there is a faster positive root. Looking only at the largest stretch misses the clock.

**Simple edges.** Replace each lifted node by $d$ consecutive independent copies. For a bond of weight $w\le d$, join each earlier copy $j$ to later copies $j,\ldots,j+w-1$ modulo $d$. Both ends have degree $w$ across the bond. Equal values within each group therefore reproduce each weighted reflection when the group finishes. The pairing now has factor $2d$. Use $d=4$ for the positive example and $d=2$ for the negative one.

**Choose the update, not just its law.** Any $M\in GL_n(\mathbb Z)$ runs on $6n$ nodes with the same encoding, even with Jordan blocks. Put $N=M^{-1}$ and use three layers before the sign lift:
$$U=\begin{pmatrix}I&M^t-2I&I-N-M^t\\0&I&N-2I\\0&0&I\end{pmatrix},\qquad Kz=(z,z,z).$$
The block rows of $UK$ are $-N,N-I,I$ and those of $U^tK$ are $I,M-I,-M$. Thus $UKM=-U^tK$ and $C_VJK=JKM$. A switch replaces the diagram between laps, never the encoded state. One fixed ordered lap would not supply independent commands.

For connectivity add one last node at zero, joined to every original node with weight $d$. It reflects first and stays zero because the signed pairs cancel. Take $d=1$ for weighted bonds, or choose a common $d$ covering all weights of a finite command set and make simple copies as above. Each connector copy then meets every original copy, giving a connected diagram on $(6n+1)d$ nodes.

Replay `cargo test --locked --offline --features experimental --example pump_entry cycle_plastic::closed`. The [witnesses](../../../examples/pump_entry/plastic/closed.rs) check both polynomial constructions, both sectors, the full weighted laws, the paired form and every state through charges $1,2,0,-1,-2,1$. A shear and a swap test the same encoding with and without the connector and on simple copies.

#### How few nodes can carry each sign?

**Neither sign can lead.** In any integral Cartan lap carrying $+\rho$ or $-\rho$, some positive eigenvalue exceeds $\phi$. A symmetrizable diagram therefore needs **at least four** expanding directions, not just the three from the reciprocal pair of cubics. With simple edges either sign needs **at least eleven nodes**.

Work on a connected component carrying the factor. It is not a forest. Write $W_{ij}=\sqrt{a_{ij}a_{ji}}$ off the diagonal and $W_{ii}=0$. A unit cycle alone has positive semidefinite form $2I-W$ (its square is the sum of squared neighbour differences). The reflections fix the radical and act orthogonally on the quotient, so there is no expansion.

Otherwise the largest eigenvalue of $W$ exceeds $b=r+1/r$, where $r=1/\sqrt\phi$ and $1/b=1/r-r$. To see this, take a shortest cycle.

- If there is a neighbour outside it, give the attachment vertex value 1, the cycle vertices at distance $j$ along the cycle value $r^j$, that neighbour $1/b$, and all remaining vertices zero. Then $Wv\ge bv$: at the attachment $2r+1/b=b$, and the farthest vertices give strict inequality.
- Otherwise the component is the cycle, with some edge of weight at least $\sqrt2$. Give both its ends value 1 and decay by $r$ with distance from the nearer end on the remaining path. At either end $\sqrt2+r>b$, and the same comparison holds elsewhere.

Thus $v^tWv>b\,v^tv$. To pass to **any lap order**, put $H(x)=I-(xU+L)/(1+x)$ for $x>0$. This nonnegative matrix has opposite entries of geometric mean $W_{ij}\sqrt x/(1+x)$. Pair each closed walk with its reverse in $\operatorname{tr}(H(x)^{2k})$. Arithmetic mean dominates geometric mean, so the trace is at least $\operatorname{tr}((W\sqrt x/(1+x))^{2k})$. Taking $2k$-th roots (the left trace is at most $n$ times the spectral radius to that power) gives spectral radius greater than one at $x=\phi$. It tends to zero as $x\to\infty$ since the limit is strictly upper triangular. At a crossing above $\phi$, Perron–Frobenius gives eigenvalue 1, hence $\det(xU+L)=0$. No symmetrizer was used in the walk comparison.

**How close can a branched cycle come to golden?** Arbitrarily close from above. Attach one leaf to a unit cycle of length $2m$, $m\ge2$, and reflect one colour then the other. Its stretch $x>1$ solves
$$x-1/x=1+\frac{2}{x^m-1}.$$
Indeed put $t=1/\sqrt x$, $\mu=t+1/t$. Give cycle vertex $j$ value $(t^j+t^{2m-j})/(1+t^{2m})$ starting at the attachment $j=0$, and the leaf $1/\mu$. Neighbour sums equal $\mu$ times the value except at the attachment, where the condition is
$$(1/t-t)\frac{1-t^{2m}}{1+t^{2m}}=1/\mu,$$
exactly the displayed equation. Positivity makes $\mu$ the top adjacency eigenvalue, so the [two-colour identity](#can-a-diagram-carry-plastics-sixth-turn) gives the largest lap stretch $x$.

As $x$ grows from one, $x-1/x$ increases from zero to infinity while $1+2/(x^m-1)$ decreases from infinity to one. At $x=2$ the comparison flips from $3/2<5/3$ on the square to $3/2>9/7$ on the hexagon. Increasing $m$ lowers the right side, so the unique roots decrease to $\phi$: since $\phi-1/\phi=1$, $0<x-\phi<2/(\phi^m-1)$. Thus no fixed margin above golden follows from branching alone. These two-colour laps carry **neither** sign of plastic.

- **Proved, three nodes, every entry size, symmetrizable or not.** With $M$ the sum of the edge products and $t_\uparrow,t_\downarrow$ the triangle products read each way, the law is $x^3+(3-M-t_\uparrow)x^2+(3-M-t_\downarrow)x+1$. Matching $x^3-x+1$ needs $M+t_\uparrow=3$ and $M+t_\downarrow=4$. A triangle has $M\ge3$ and $t_\uparrow\ge1$, so $M+t_\uparrow\ge4$; without a triangle $t_\uparrow=t_\downarrow=0$, which contradicts the two equations.
- **Proved, symmetrizable diagrams of every size.** Let $B=DA$ be symmetric with $D$ positive diagonal, of signature $(p,q)$ off the radical. Each reflection fixes the radical, so the lap acts there as identity and on the quotient as a $B$-isometry. Its law is reciprocal: inversion on the quotient gives a conjugate of the transpose. Thus $F$ brings $R$ with it. The pair alone contributes three expanding roots $\rho,1/\beta,1/\bar\beta$ with moduli $\rho,\sqrt\rho,\sqrt\rho$; the sign reflection gives their negatives. With the root above golden this needs $\min(p,q)\ge4$ by [isotropy of the expanding space](../../atlas/harm.md#harmnull--how-many-directions-can-expand). This signature test does not apply to nonsymmetrizable diagrams.
- **End coefficients.** Let $S$ be the sum of the edge products. Let $T_\uparrow$ sum $\lvert\Pi\rvert$ over directed cycles of length at least three that step up at all but one step, and $T_\downarrow$ over those that step up at exactly one. Then the law has $x^{n-1}$ coefficient $n-S-T_\uparrow$ and $x$ coefficient $n-S-T_\downarrow$: no other cover reaches those degrees. A triangle always adds at least 1 to both sums, because one direction steps up once and the other twice. A longer cycle either adds at least 1 to both or, stepping up neither once nor all but once, to neither.
- **Proved, four nodes, every entry size.** The whole law would be $(x-1)F(x)=x^4-x^3-x^2+1$ or $(x^3-x+1)(x+1)=x^4+x^3-x^2+1$. Either way the $x$ coefficient is 0, so $S+T_\downarrow=4$, and the $x^3$ coefficient is $\mp1$, so $S+T_\uparrow\in\{3,5\}$.
  - A forest has $T_\uparrow=T_\downarrow=0$, so the two sums would have to match.
  - A triangle forces $S\ge3$ and $T_\downarrow\ge1$, hence exactly the triangle with unit products, which gives $T_\uparrow=1$ and the $x^3$ coefficient 0.
  - Otherwise the only cycle is a square: $S\ge4$ forces $T_\downarrow=0$ and $S=4$, so $T_\uparrow=0$, and again the $x^3$ coefficient is 0.
- **Proved, five nodes, every entry size: $x^3-x-1$ never divides.** The law would be $F\cdot(x^2+gx-1)$, with $x^4$ coefficient $g$ and $x$ coefficient $1-g$. Summing them gives $2S+T_\uparrow+T_\downarrow=9$.
  - A forest fails by parity.
  - A cycle needs $S\ge3$, so $S\le4$. $S=3$ is the unit triangle, with total $6+2=8$.
  - $S=4$ needs $T_\uparrow+T_\downarrow=1$. Every cycle adds 0 or at least 2, so no cycle may count. That rules out triangles and leaves one square with unit products and total 8.
- **Exhibited: five nodes carry $x^3-x+1$.** For the nonsymmetrizable Cartan matrix below, take $C=s_0s_1\cdots s_4$ as above. The reverse order gives $C^{-1}$, which carries the reversed factor $x^3-x^2+1$.

  $$A=\begin{pmatrix}2&-1&-3&0&-3\\-1&2&0&-1&-2\\-1&0&2&-3&0\\0&-1&-3&2&0\\-1&-1&0&0&2\end{pmatrix}$$

  has Coxeter polynomial exactly $(x^3-x+1)(x^2-16x+1)$. Its Coxeter element has the eigenvalues $-\rho,-\beta,-\bar\beta$ and $8\pm3\sqrt7$; the eigenvalue of largest modulus is $8+3\sqrt7$, not plastic. Its negative, which is not a Coxeter element, carries $F$ itself.
  - **Why the Cartan matrix is not symmetrizable.** A diagonal symmetrizer would require equal products in both directions around every cycle. The triangle on nodes 0, 1, 4 reads $-2$ one way and $-3$ the other. This rules out the common symmetrized Cartan form for the reflections; it does not rule out forms preserved by their product alone.
  - **The Weyl group.** Its edge products $1,3,3,1,2,9$ give the Coxeter group with $m=3,6,6,3,4,\infty$ on those edges. The polynomial belongs to this Cartan matrix's integral reflection representation, not to the abstract group.
- **Searched, every product order.** Relabelling the nodes runs every order. The suite finds no divisor $x^3-x-1$ or $x^3-x+1$ among:
  - every Cartan matrix on four nodes with nonzero entries in $\{-1,-2,-3\}$;
  - every simply laced graph on five or six nodes;
  - every six-node Cartan matrix with at most four edges and entries in $\{-1,-2\}$.
  
  Each matrix is first screened by evaluating its law modulo the prime 1000033, where $F$ splits, at one root of $F$ and at its negative. Only a vanishing value calls for the exact characteristic polynomial, which then decides.

  A one-off release run of the same screen, not part of the suite, covered:
  - all 9,765,625 five-node matrices with entries in $\{-1,-2\}$: no plastic;
  - all 127,951,984 five-node matrices with entries in $\{-1,-2,-3\}$ and at most six edges: plastic only in the laws $(x^3-x+1)(x^2+gx+1)$ for $g=-16,-34,-46$, each on six edges.
  
  Among five-node diagrams within those entry bounds, six edges are therefore minimal for the sign-reflected cubic, and at least one entry must be $-3$. The four-node exclusion does not depend on an entry bound.
- **Six-node coefficient test.** Write the law as $x^6+c_5x^5+\cdots+c_1x+1$. If $F=x^3-x-1$ divides it, the two end coefficients force the cofactor to be $x^3+c_5x^2+(1-c_1)x-1$. Multiplication gives an exact test on the remaining coefficients: $c_4=-c_1$, $c_3=-c_5-2$ and $c_2=c_1-c_5-1$.
- **Proved, six or seven symmetrizable nodes, either sign, all labels and orders.** Reciprocity forces the six-degree pair $FR=x^6+x^5-x^4-3x^3-x^2+x+1$ or its sign reflection $F(-x)R(-x)$, times $x+1$ at seven nodes. The next-to-leading coefficient is at least $-1$ at six and at least zero at seven, so $S\le7$ either way.

  Write $D^{1/2}AD^{-1/2}=2I-W$, with $W_{ii}=0$ and $W_{ij}=\sqrt{a_{ij}a_{ji}}$ off the diagonal. The isotropy bound forces three eigenvalues of $W$ above 2. Their sum $m>6$ leaves the others summing to $-m$ by zero trace. Cauchy–Schwarz gives $2S=\operatorname{tr}(W^2)\ge m^2/3+m^2/(n-3)>21$, impossible.
- **Proved, eight symmetrizable nodes, negative sign.** A smallest carrier is connected and not a forest, so $S\ge8$. The remaining factor is $x^2-ax+1$ and the next-to-leading coefficient $-1-a\le0$ forces $a\ge-1$. The law at $-1$ is then $-(2+a)<0$. But after diagonal symmetrization, the matrix $L-U$ in that determinant is real skew-symmetric, with nonnegative determinant.
- **Searched, six nodes, for $x^3-x-1$ only.** A one-off release run, not part of the suite, screened every graph with at least three edges at the root of $F$, symmetrizable or not:
  - all 551,109,312 matrices with entries in $\{-1,-2\}$ and at most eight edges: 132 screen hits, none exact;
  - all 2,846,473,812 matrices with entries in $\{-1,-2,-3\}$ and at most six edges: no screen hit.

  The counts include three edges through the stated maximum; diagrams with fewer than three edges are forests and are excluded by the forest proof. The second search uses the same entry and edge bounds as the five-node example, but tests $F$, not its sign reflection.

**Pruning symmetrizable supports.** The faster positive mode is outside both reciprocal cubic pairs. By isotropy $p,q\ge4$, so every independent set has size at most $p\le n-4$: its coordinate space is positive definite. For instance a triangle joined to five mutually nonadjacent vertices fails on eight nodes, even with arbitrarily heavy bonds. The same argument excludes any positive definite principal submatrix larger than $n-4$.

With $q$ eigenvalues of $W$ above 2, their sum exceeds $2q$. The zero-trace argument now gives $S>2qn/(n-q)$. On eight or nine nodes even $q\ge3$ forces $S\ge10$. The reciprocal cofactor after removing the two cubics is $x^2-ax+1$ on eight nodes, with an extra $x+1$ on nine. For the positive sign the end coefficient gives $S\le7+a$, already forcing $a\ge3$. For either sign the faster positive root forces $a>2$. At nine nodes $\det A$ is the law at one, $2(a-2)$ for positive plastic and $-2(a-2)$ for negative. Thus the parity of $q$ fixes the signature there.

| Nodes and sign | $(p,q)$ | Edge products | Required $a$ |
|---|---|---|---:|
| 8, positive | $(4,4)$ | $17\le S\le7+a$ | $\ge10$ |
| 9, positive | $(5,4)$ | $15\le S\le7+a$ | $\ge8$ |
| 9, negative | $(4,5)$ | $23\le S\le9+a$ | $\ge14$ |

For example, an eight-cycle with a single double bond of product four has $S=11$: it passes the three-direction moment bound but fails the four-direction one.

**Simple edges.** The largest adjacency eigenvalue is at least the average degree $x=2S/n$ by the constant vector. The top four therefore sum to more than $x+6$. Cauchy–Schwarz on those four and the rest gives
$$nx=2S>(x+6)^2\left(\frac14+\frac1{n-4}\right),\qquad 4(n-4)x>(x+6)^2\ge24x.$$
Thus $n\ge11$. At eleven even the first eigenvalue's square costs at least $x^2$, so $11x>x^2+12+(x+6)^2/7$. Substituting $x=2S/11$ leaves only 16 through 29 edges.

#### What can be ruled out before bounding the six edge labels?

Suppose \(P=\det(xU+L)\) has the **positive** plastic factor \(F=x^3-x-1\) at rank six. The support must be connected (a factor of a disconnected law comes from a smaller component) and cyclic, so its edge-product sum \(S\ge6\). Write \(c_j=[x^j]P\). Both \(c_1,c_5\le0\) by the end formulas above. Evaluating the forced cubic cofactor at \(-1\) gives
\[
P(-1)=3-c_1-c_5=2S+T_\uparrow+T_\downarrow-9\ge3.
\]
In particular the support must admit **three disjoint edges covering all six nodes**. Indeed \(L-U\) has zero diagonal, so a nonzero determinant needs a spanning directed cycle cover. Even cycles supply alternate matched edges. The only other partition of six into cycle lengths of at least two is two triangles; connectivity then gives a cross edge, which together with one remaining edge in each triangle is a perfect matching. Thus, for example, even arbitrary unequal labels and every order on \(K_{2,4}\) cannot work. A perfect matching is necessary, not sufficient.

**One-cycle supports, all orders and entry sizes.** Let the sole simple cycle have length \(\ell\). Of its two orientations let the smaller number of ascending steps be \(h\); when unequal, call the products of absolute entries on the low- and high-ascent orientations \(b,a\), respectively. Put \(K=\sum |A_{ij}A_{ji}|\) over undirected edges **with both ends outside the cycle**. Reversing the lap reverses \(P\), so use
\[
d=c_5-c_1,\qquad e=c_4-c_2,\qquad
P(x)-x^6P(1/x)=x(x^2-1)[d(x^2+1)+ex].
\]
The coefficient test for \(F\) requires \(e=c_5-2c_1+1\). On the other hand, matchings contribute only reciprocal terms. The entire difference above is \((b-a)(x^{\ell-h}-x^h)P_{\rm out}(x)\), where \(P_{\rm out}\) is the forest law after removing the cycle vertices. For \(\ell=3,4\) it is \((x+1)^{4-\ell}((x+1)^2-Kx)\); for \(\ell=5,6\) it is \((x+1)^{6-\ell}\). This accounts for every determinant term, regardless of the weights on edges attaching the forest.

| Cycle and order | \((d,e)\) | Necessary condition for \(+\rho\) |
|---|---|---|
| Balanced ascents, or equal directional products | \((0,0)\) | Impossible: the required \(e\) would force \(c_1=c_5=1\). |
| \(\ell=3,4;\ h=1\) | \((b-a,(2-K)(b-a))\) | \(K(a-b)=S+a-5\); hence \(a>b\) and \(K\ge2\). |
| \(\ell=5;\ h=1\) | \((b-a,b-a)\) | Impossible: \(c_1=1\). |
| \(\ell=6;\ h=1\) | \((b-a,0)\) | \(a=S+2b-5\). |
| \(\ell=5,6;\ h=2\) | \((0,b-a)\) | \(b-a=S-5\). |

For \(h=1\), \(c_5=6-S-a,\ c_1=6-S-b\); for \(h>1\) both are \(6-S\). In particular a triangle with one pendant leaf at each corner admits a perfect matching but has \(K=0\), so it fails in **every** order for arbitrary edge labels.

**Why this is not a finite entry bound.** Take the six-cycle in cyclic order \((0,1,3,2,4,5)\) and index its edges from zero. In the reverse direction give edges 0 and 2 weights \(2,2k\); in the forward direction give edge 1 weight \(k\); all other absolute entries are one. For every positive integer \(k\) this gives \(h=2,\ a=k,\ b=4k,\ S=5+3k\). It meets the last row with unbounded labels. But its two alternating matching products are \(4k,k\), and at \(-1\) its two directed cycles subtract \(4k+k\), giving \(P(-1)=0\). Thus the all-order table and the \(-1\) test discard different candidates. Passing either is not divisibility; for survivors use all three middle-coefficient equalities above. This does not settle every connected six-node support, or assert that a factor is the dominant mode.

Replay `cargo test --locked --offline --features experimental --example pump_entry six_node_reversal` and the five-node `a_five_node_nonsymmetrizable_diagram_carries_minus_plastic` sign control.

#### Does checking the support first save exact work?

In the [matched six-node replay](../../../examples/pump_entry/plastic_screen.rs), the mixed corpus needs **72 rather than 128 exact factor checks**. Both searches receive the same four supports: \(K_{2,4}\), a five-cycle with a leaf, a six-cycle, and that six-cycle with chord \(0\!-\!2\). Each has four vertex labellings. Three marked **directed** entries independently have magnitude one or two, giving eight weight assignments; every other edge entry has magnitude one. The fixture lists the edges and permutations. This is a comparison of two pipelines, not a random sample of diagrams.

The screened arm finds a perfect matching once per support. On a surviving one-cycle support it peels the leaves, walks the cycle, then counts ascents for each labelling. It drops balanced ascents and the five-cycle's \(h=1\) orders **before** generating weights; it does not apply the weight-dependent equations in the table. Every remaining assignment passes through the same exact Coxeter polynomial and evaluation at \(+\rho\) as the unscreened arm. The separate five-node sign control has \(-\rho\), not \(+\rho\).

| Corpus | Supports rejected | Further orders rejected | Weight assignments skipped | Exact calls, plain → screened | Positive hits, both |
|---|---:|---:|---:|---:|---:|
| Mixed | 1 | 3 | 56 | 128 → 72 | 0 |
| Chorded cycle only | 0 | 0 | 0 | 32 → 32 | 0 |

Rejecting \(K_{2,4}\) skips 32 weights. The two excluded five-cycle orders and one balanced six-cycle order skip another 24. The chorded control pays for adjacency and matching without removing any calls. Test with `cargo test --release --locked --offline --features experimental --example pump_entry plastic_screen_compares -- --nocapture`, which also times both arms, alternating which goes first. This is not a comparison against the separate modular prefilter, and zero hits in these assignments says nothing about existence on untested ones.

#### When can different lap orders share one exact check?

Keep the directed weights and node labels fixed. Cycling \(s_i B\) to \(B s_i=s_i^{-1}(s_i B)s_i\) preserves the characteristic law by conjugacy. Exchanging neighbors \(s_i,s_j\) with both \(a_{ij}=a_{ji}=0\) leaves the product unchanged: the two row updates do not read one another's changed coordinate. These two operations compose, so one exact factor check suffices per reachable class. Normalize the first vertex to label zero to remove rotations; then take connected components of allowable adjacent swaps on the **circle**, including across its seam. Every such exchange is adjacent in some linear rotation, so the components identify exactly the orders reachable by these moves. No equality of weights or graph automorphisms is assumed.

The [matched replay](../../../examples/pump_entry/plastic_order.rs) uses the six-cycle and the same cycle with chord \(0\!-\!2\), each with the same three directed weights of magnitude two as the prior screen. The 720 linear orders become 120 normalized circles and then respectively **5** and **8** classes. It checks the full polynomial and positive-plastic verdict at every original order, not just whether the positive hit count agrees. Each fixture has an explicit inequivalent reversal: the forward and reversed words give reciprocal, unequal polynomials. Reversal, or commuting across an edge with nonzero entries, is not a class move. Equal laws in different classes would not justify collapsing those classes on a different weighting.

Run `cargo test --release --locked --offline --features experimental --example pump_entry cyclic_order_classes -- --nocapture` for seven alternating paired timings, including class construction, exact checks and mapping each verdict back to all 720 orders. This is a fixed-weight lap-order comparison, not a factorial-time cure at unbounded rank or a comparison with the support or modular screens.

**Open:** the minimum symmetrizable ranks lie in $[8,12]$ for $+\rho$ and $[9,16]$ for $-\rho$; with simple edges the intervals are $[11,48]$ and $[11,32]$ respectively. Does a nonsymmetrizable six-node lap carry $+\rho$? It must be connected, have a perfect matching, meet the $-1$ and middle-coefficient tests and, if unicyclic, survive the order-specific restrictions above. The finite boxes alone do not settle this.

The [ordered-diagram witnesses](../../../examples/pump_entry/cycle_plastic.rs) check the split determinant, signs, cycle coefficients, five-node example and bounded search. To replay the three families separately, use `cargo test --locked --offline --features experimental --example pump_entry` with filter `plastic_dictionary`, `cycle_plastic` or `joined_path_spectrum`.

## Can the Salem roots specify plastic’s turn without supplying a root?

**Yes, at rank 32.** The splitting fields of $E_{32}$ and $x^3-x-1$ share exactly $\mathbb Q(\sqrt{-23})$. To obtain the square root by rational arithmetic on the Salem roots takes **all sixteen reciprocal pairs**, even if every pair sum is free. This counts algebraic inputs, not sensor readings.

At rank nine the [null direction and shear](../ladder/growth.md#what-do-the-first-shear-and-boost-move) do not supply that field. The roots have orders $1,2,3,5$, so lie in $\mathbb Q(\zeta_{30})$. Its Galois group $C_2\times C_4$ has just three index-two subgroups; the quadratic fields are the ones from the third and fifth roots of unity and their product, with square roots of $-3,5,-15$.

On each even rung $n=2m$ choose one $z_j$ from each reciprocal pair of the full law $E_n$. Put $t_j=z_j+z_j^{-1}$ and $D=\prod_j(z_j-z_j^{-1})$. Each quadratic factor $X^2-t_jX+1$ contributes $(2-t_j)(2+t_j)$ to the [two endpoint readings](../ladder/star.md#unity-reads-the-lattice-determinant), so

$$D^2=\prod_j(t_j^2-4)=(-1)^m E_n(1)E_n(-1)=(-1)^m(9-n).$$

Thus $D^2=-23$ at $n=32$. Here [the whole law is irreducible](../ladder/star.md#the-unity-rung-steps-the-first-salem-rung-trades-with-a-boost-plane). Choose the expanding real root and the fifteen upper-half-plane roots. One positive difference and fifteen positive imaginary differences give $D=-i\sqrt{23}$, precisely [plastic’s ordered volume](../pump/unified.md#why-plastics-turn-is-not-rational). Taking $s=-D$ for the square root in that turn cycles $\rho$ to the upper root, then the lower root, then back. Replacing one representative by its reciprocal gives the inverse cycle. Replacing **all sixteen** leaves it unchanged: this mark does not detect time reversal.

Over $\mathbb Q(s)$ adjoining $\rho$ gives all three cubic roots, an extension of prime degree three. The [degree obstruction for Salem splitting fields](../../research/phase/salem/ladders.md#can-one-salem-coefficient-contain-golden-and-plastic-exactly) therefore rules out any larger intersection.

**Withhold one pair.** Complex conjugation fixes the real pair pointwise and swaps the other fifteen. By irreducibility we can conjugate this permutation in the Galois group to spare any specified pair instead: field automorphisms respect reciprocals. Compose the fifteen permutations sparing pairs other than the withheld one. They swap that pair fifteen times, each other pair fourteen times. This fixes every supplied root and trace but negates $D$. Neither square root can be built from the supplied data. Providing a square-root operation would change the question.

There is a test that needs **no choice of sign**. At an odd prime where both laws are squarefree, $X^3-X-1$ has exactly one root in the prime field iff $E_{32}$ has an odd number of irreducible factors there. Frobenius acts on $D$ by the sign of its permutation on the 32 roots: moving whole pairs is even, swapping within one is odd. It acts on the cubic volume by the same sign since the squares agree and are nonzero. An odd permutation of three roots fixes exactly one; on 32 roots the sign is $(-1)^{32-\#\text{factors}}$. Even parity does not distinguish zero roots from three.

### Can two ideals of the same index give different contacts?

Use $w=(1+s)/2$, $\mathcal O=\mathbb Z[w]$ and $P=(2,w)$. The [two primes over two](../pump/unified.md#which-way-does-frobenius-turn-the-three-roots) represent opposite nonprincipal classes and act on the cubic by opposite cycles. These are **conjugate** ideals, not left and right ideals: $\mathcal O$ is commutative. Since $w^2=w-6$, two choices give

| Product | Integer basis | Shortest nonzero steps | Squared length |
|---|---|---|---:|
| $P\bar P=2\mathcal O$ | $2,2w$ | $\pm2$ | 4 |
| $P^2$ | $4,w-2$ | $\pm(w-2)$ | 8 |

Both have index four in $\mathcal O$. Use the complex norm $|x+yw|^2=(x+y/2)^2+23y^2/4$, so $|1|=1$. In the second row only $y=0,\pm1$ can reach eight or less, and $x\equiv-2y\bmod4$. Conjugating the chart reflects the shortest direction, not its length.

These two sets of centers fit **one** $E_8$ chart. Send $2,w-2$ to $(1,1,1,1,0,0,0,0)$ and $(-2,-1,0,0,1,1,1,0)$. Both have even coordinate sum and their Gram matrix is $\left(\begin{smallmatrix}4&-3\\-3&8\end{smallmatrix}\right)$, as in $P$. This embeds $P$, not $\mathcal O$: the latter contains a length-one vector. Nor can we add $\bar P^2$ in the same linear chart, since $(w-2)+(\bar w-2)=-3$ and we already have $2$.

In the [lattice sphere chart](../ladder/star.md#when-do-two-lattice-spheres-touch), the normals $r_0,r_d$ at nearest centers $0,d$ pair to $2-|d|^2/2$. In the first row the reflections commute and their product has order two. In the second the spheres touch. Their mirror plane has radical generated by

$$r_0+r_d=2Z(d/2)=2m+d+2\delta.$$

This vector is primitive since $d/2\notin E_8$ (mixed whole and half coordinates). Both reflections fix it, yet reflecting first in $r_d$ then in $r_0$ adds twice this vector to $r_0$ on every lap. A fixed contact allows drift, not an attracting equilibrium.

**Which mixtures actually return?** Start at $\mathcal O$. After $a$ factors $P$ and $b$ factors $\bar P$, compare $2^{-(a+b)/2}P^a\bar P^b$ in the original complex plane. This normalization keeps the cell area fixed. Up to rotation the lattice returns iff $3\mid a-b$: a rotated copy of $\mathcal O$ after normalization means the original ideal is generated by the image of $1$ before normalization, so its class is trivial. In fixed axes the lattice returns exactly iff $a=b$.

Indeed the tangent step $d=w-2$ generates $P^3$: $d=-8-w(w-2)$ lies in $P^3$, and both ideals have index eight. Cancel opposite choices using $P\bar P=2\mathcal O$. When $a-b=3k$ the normalized lattice is $u^k\mathcal O$ for $u=d/\sqrt8$. Its rotation never repeats:

$$u^2+u^{-2}=\frac{(d+\bar d)^2}{8}-2=-\frac78.$$

For a root of unity this rational number would be an algebraic integer, hence an integer. Only $\pm1$ are shortest in $\mathcal O$, so no nonzero $k$ returns the lattice. Repeating one choice gives three shapes up to rotation, with no exact return. Allow reflection too and the two nonprincipal shapes coincide. Following a choice by its conjugate returns in two steps even in fixed axes.

Replay `cargo test --locked --offline --features experimental --example pump_entry salem_orientation`. The [exact checks](../../../examples/pump_entry/salem/norms.rs) compare the folded law with the lattice tick, count factors against cubic roots, and distinguish a two-lap return from drift.

### How long to reach a class and point its shortest line?

**Fourteen ticks at a fixed deadline, six with early stopping.** This guarantees any requested class and any target line to within $30^\circ$, an example tolerance. The controller sees the target first, starts at $\mathcal O$ and chooses $P$ or $\bar P$ at each tick. Measure the line through the shortest nonzero vectors, without orientation, in fixed axes.

Write the excess $j=a-b=3k+r$ with $r=-1,0,1$. The class is $r$. Its normalized lattice is $u^k$ times $\bar P/\sqrt2,\mathcal O,P/\sqrt2$, respectively. All three representatives have the real axis as their unique shortest line: in $P$ the shortest vectors are $\pm2$ since a nonzero $w$ coordinate costs at least $23/4$ in squared length. Thus the line angle is $-k\theta\bmod\pi$, where $\theta=\arccos(3/\sqrt{32})$.

At exactly $N$ ticks try $j=-N,-N+2,\ldots,N$ in class $r$. Pick the nearest line and take $(N+j)/2$ copies of $P$, the rest $\bar P$. With early stopping try **every** integer in $[-N,N]$ in that class and take $|j|$ copies of the prime indicated by its sign. Order cannot be recovered from the result.

| Budget | Step in $j$ within one class | Angle step modulo $\pi$ | Fewest distinct lines in any class |
|---|---:|---:|---:|
| Exactly $N$ | 6 | $\alpha=\pi-2\theta=\arccos(7/16)$ | $\lfloor(N+1)/3\rfloor$ |
| At most $N$ | 3 | $-\theta$ | $\lfloor(2N+1)/3\rfloor$ |

For either step, let $m$ be the first number of consecutive positions whose largest circular gap is at most twice the tolerance. Half the largest gap is the sharp worst miss, attained at its midpoint. All blocks of the same size are translates, so the least budgets are $3m-1$ and $\lceil(3m-1)/2\rceil$, respectively, using the corresponding $m$.

For any positive tolerance this search terminates: the step is irrational in half turns. The [gap splitting rule](../../proofs/turn.md#exact-circular-spacing-for-every-prefix) uses only comparisons and subtractions, so it works on a circle of length $\pi$ too. Start with the two arcs from zero to the step and back. Split each longest gap into a copy of the shorter gap and the remainder. Only when all longest gaps have split does the maximum fall. The Euclidean remainders tend to zero.

**Fixed deadline.** Here $60^\circ<\alpha<72^\circ$. Put $\beta=\pi-2\alpha$, $\gamma=3\alpha-\pi$. Starting at zero, the first five positions in circular order are $0,\gamma,\alpha,\alpha+\gamma,2\alpha$. The widest gap is $\beta<60^\circ$; removing **any** position merges gaps to at least $\beta+\gamma=\alpha$. Hence five per class are necessary and sufficient. At tick 13 the principal class has only four. At tick 14 all five are needed. Decoding the excess from a noisy line with known class instead requires error **strictly below** half the smallest gap $\gamma$. At equality two readings can meet.

**Early stopping.** Three positions leave a gap $\pi-2\theta=\alpha$; four have largest gap $\theta<60^\circ$. At five ticks the principal class has just three excesses $-3,0,3$. By six ticks every class has at least four.

### Can a shortest line tell which class to resume?

Not by itself. Even at tick 14, excesses 2 and 4 give the same line but different classes. In calibrated axes and at known $N$, the line determines $k$ exactly since $u$ has infinite order modulo sign. Parity of $N-k$ separates $r=0$ from $r=\pm1$. One more $P$ step moves the line only for $r=1$.

**No clock or angular reference?** Read only the line, not its length, in one fixed but uncalibrated chart. Read it again after each of two labelled $P$ steps. It moves first for class $1$, second for class $0$, and neither time for class $-1$. One step cannot suffice: $P$ leaves two classes stationary, and $\bar P$ does too. To restore the state, follow the two probes by two $\bar P$ steps.

With angular errors bounded by $\eta$ on each read, this works exactly for $\eta<\theta/4$: compare each measured change to $\theta/2$, since the true distances are $0,\theta$ and the error is at most $2\eta$. **No longer adaptive schedule improves that limit.** Start at excess 0 or 1. After any common net command $t$, the difference of their exponents is

$$\left\lfloor(t+2)/3\right\rfloor-\left\lfloor(t+1)/3\right\rfloor\in\{0,1\}.$$

Offset the second chart by $+\theta/2$. The two true lines now stay $\theta/2$ apart. At the threshold their midpoint can be reported every time, forcing identical future commands. This allows a different error on each reading, not just one constant bias.

Replay `cargo test --locked --offline --features experimental --example pump_entry salem_orientation_shortest` for the integer shortest-vector search, both deadline boundaries and the class probes.
