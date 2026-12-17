# Golden modes of the rank-eight clock

Why does golden appear in a period-30 clock on the [plastic ladder](../ladder/star.md#balance-the-dual-pair-rotation-unity-salem)? Put $u=x^4+1$, $v=x^3+x^2+x$. Substitute $t=v/u$ into golden's law $t^2-t-1$ and multiply by $-u^2$ to clear the denominator and make the result monic:
$$\Phi_{30}(x)=u^2+uv-v^2=\big(u+(1-\phi)v\big)(u+\phi v),\qquad \phi=(1+\sqrt5)/2.$$
The substitution has degree four. Its two quartics describe four modes each **within the same eight-dimensional state**. For other ways to group these modes see the [split table](#which-other-rungs-are-norms-from-a-quadratic-field); for the third-turn marking see the [Witting coordinates](../ladder/lattice.md#one-third-turn-gives-four-complex-coordinates).

### Which part of the rank-eight tick sees a 600-cell?

The delay-six plastic blend gives $(x-1)\Phi_{30}$. The first quartic above is the $H_4$ Coxeter polynomial: its 5–3–3 diagram has Cartan entry $-\phi$ on the 5-edge. Its speeds are $k=1,11,19,29$ out of 30 (Humphreys, *Reflection Groups and Coxeter Groups*, Table 3.1); the conjugate quartic takes $7,13,17,23$. Indeed $\sqrt5$ lies in the 30th-root field, and $\zeta\mapsto\zeta^k$ fixes it exactly when $k\equiv\pm1\pmod5$. In the first quartic the two reciprocal pairs have traces $t_j=2\cos(2\pi j/30)$ for $j=1,11$; their sum is $\phi-1$ and their product $-1-\phi$. The [factor witness](../../../examples/pump_entry/salem/norms.rs) `the_golden_rungs_split_into_the_h2_and_h4_coxeter_polynomials` checks the integer identity, quartic product and $H_4$ polynomial exactly; the root-angle comparison is numerical.

For each candidate angle $2\pi k/h$, the numerical test accepts a polynomial residual $|P(e^{2\pi i k/h})|<10^{-12}$, not an angular error of $10^{-12}$ radians.

Let $C$ be the marked $E_8$ Coxeter tick and use its positive Cartan inner product. Then $U=C^6$ has order five with no fixed direction. From $I+U+\cdots+U^4=0$, the integral self-adjoint operator $K=U+U^{-1}$ satisfies $K^2+K=I$. Its two eigenvalues $\phi-1,-\phi$ each have multiplicity four (they are irrational conjugates of a rational matrix). Thus $P=(K+\phi I)/\sqrt5$ and $I-P$ are orthogonal four-dimensional projectors.

For a root $r$ of squared length 2, $d=\langle r,Kr\rangle=2\langle r,Ur\rangle$ is even and lies between $-2\phi$ and $2(\phi-1)$. Only $-2$ and $0$ fit. In **one** output the squared radius is $(d+2\phi)/\sqrt5$, hence there are two shells with radii in ratio $\phi$. The other output receives the complementary squared length. Across all roots $\sum rr^\top=60I$ in orthonormal coordinates (reflection invariance, irreducibility, and trace $240\cdot2$); consequently the mean squared projected radius is one and the counts are 120 each. There is also a pointwise pairing: for an outer root $d=0$, $Kr$ is integral of norm squared $2-d=2$, with $PKr=Pr/\phi$. The inverse $K+I$ maps inner roots to outer ones. Field conjugation exchanges **projectors**; $K$ gives the homothety **within one projector's output**.

Each shell is a 600-cell vertex set in the classical $E_8/H_4$ fold: see Elser–Sloane, *A Highly Symmetric Four-Dimensional Quasicrystal*; Moody–Patera, *Quasicrystals and icosians*; Fring–Korff, *Affine Toda field theories related to Coxeter groups of non-crystallographic type*; [Baez, *From the Icosahedron to E8*](https://math.ucr.edu/home/baez/icosahedron.pdf); and [Dechant's folding construction](https://doi.org/10.1007/s00006-016-0675-9). Radius alone is not a shape test. The exact test [`e8_folds_into_two_paired_600_cell_shells`](../../../examples/pump_entry/salem/fold.rs) generates the roots by reflection and checks the full within-shell angular histogram at **every vertex**, including twelve nearest neighbours at cosine $\phi/2$.

**Which steps change the shell?** Write $\ell(x)=\langle x,Kx\rangle$. The marked Coxeter step preserves this integer because it is an isometry commuting with $K$: four 30-cycles stay in each shell. In contrast, every root reflection moves **24 roots each way** and keeps 192 in their original shells. This is a count of root labels under a specified operation, not a change of polynomial order or a measurement of beam phase.

For the reflection with normal root $r$, let $m=Kr-\ell(r)r/2$ be its orthogonal root mate from the pairing above. Expanding the label after $s_rx=x-\langle x,r\rangle r$ gives
$$\ell(s_rx)-\ell(x)=-2\langle x,r\rangle\langle x,m\rangle.$$
Where both factors are nonzero they are $\pm1$: an inner product of magnitude two forces $x=\pm r$ or $\pm m$, making the other factor zero. Hence the number of changes is $\sum_x\langle x,r\rangle^2\langle x,m\rangle^2$. In standard orthonormal coordinates the roots are $\pm e_i\pm e_j$ and the 128 even-parity half-sign vectors. They give $\sum_x x_i^4=28+8=36$ and $\sum_x x_i^2x_j^2=4+8=12$ for $i\ne j$. Odd terms vanish by paired sign changes. Thus $\sum_x\langle x,v\rangle^4=36\|v\|^4$. Compare coefficients of $t^2$ at $v=r+tm$, with $\|r\|^2=\|m\|^2=2$ and $r\perp m$: six times the count is $288$. The 48 changed roots occur in transposed pairs, proving the directional counts. The [exact enumeration](../../../examples/pump_entry/salem/fold.rs) checks all 120 mirrors.

More generally, a root-system isometry $S$ keeps every shell label **if and only if** it commutes with $K$. If labels agree, the symmetric form $S^{-1}KS-K$ has zero quadratic value on all roots. Evaluating on $e_i+e_j$ and $e_i-e_j$ kills every off-diagonal entry and gives $d_i+d_j=0$ for each pair of diagonal entries, hence all entries vanish. The converse follows by isometry. None of the 120 root reflections commute.

**GA readout · which label was forgotten?** In [DIAL.UNIFY](../../atlas/dial.md#dialunify--one-law-two-coefficients), $x+1/x$ loses the reciprocal label; the sign of $a+b$ selects the side off balance. Here the squared norm is two on both shells; the calibrated scalar $\ell(x)$ restores the shell bit, since $\|Px\|^2=(\ell(x)+2\phi)/\sqrt5$. Neither scalar supplies the full vector.

**GA card · two projections, not two beams of identical copies.** The even algebra of Euclidean 3-space is quaternionic. Its 120 binary icosahedral rotors, read as unit vectors in four dimensions rather than as rotations modulo sign, are the $H_4$ roots. The fold produces that shape twice at different radii. Keeping both signed projectors is lossless; measuring only their squared lengths gives just two possible readings on the roots. Keeping even one *vector* projector separates all exact lattice labels: a nonzero rational difference in its kernel would satisfy $Kw=-\phi w$, impossible for rational $Kw$. This does not invert a projection on arbitrary real inputs or guarantee separation of arbitrary noisy lattice readings.

**Sorting two independent paths.** Give each path its own eight-component amplitude in the *same marked basis*. Put $Q=I-P$ and $J=P-Q=(2K+I)/\sqrt5$. For inputs $a,b$ the two outputs are
$$y=Pa+Qb,\qquad z=Qa+Pb.$$
The $P$ modes stay on their path and the $Q$ modes cross. This is not the two shells within a single projection, nor the relative-phase operation below. Equal inputs $(a,a)$ pass unchanged; a single occupied path $(a,0)$ splits into $(Pa,Qa)$.

The sum and difference give the implementation: $y+z=a+b$, $y-z=J(a-b)$. Equivalently the gate is $H\,\mathrm{diag}(I,J)\,H$, where $H(a,b)=(a+b,a-b)/\sqrt2$. Since $J$ is self-adjoint in the Cartan metric and $J^2=I$, routing twice recovers **both signed inputs**, and $\|y\|^2+\|z\|^2=\|a\|^2+\|b\|^2$. It commutes with applying $C$ to both paths because $P,Q$ commute with $C$. These are amplitude identities, not a hardware claim.

**Can one saved output recover both paths?** For exact rational inputs, yes: field conjugation fixes $a,b$ and swaps $P,Q$, so conjugating $y$ gives $z$. For unrestricted inputs over $\mathbb Q(\sqrt5)$, no: $(Qe,Pe)$ and $(0,0)$ both give $y=0$, but their second outputs are $e$ and $0$ for a basis vector $e$. Neither promise turns a power or a rounded vector into an exact amplitude.

The gate needs only $\mathbb Z[\phi,1/\sqrt5]$ for its coefficients, not plain integer slots. If $Pe$ were integral, the $\phi$ coefficients of $\sqrt5 Pe=(2\phi-1)Pe$ would all be even; in $Ke+\phi e$ the coefficient at $e$ is one. The [two-path witness](../../../examples/pump_entry/two_paths.rs) clears one factor of $\sqrt5$ per pass and checks signed recovery and conserved energy in the original Cartan metric.

**What survives recombination?** Choose any outer root $r$. Its mate $Kr$ has the same length and is orthogonal to it. On this ordered pair $K^2r=r-Kr$, so $J=2P-I=(2K+I)/\sqrt5$ has matrix $\frac1{\sqrt5}\left(\begin{smallmatrix}1&2\\2&-1\end{smallmatrix}\right)$. Its square is exactly the identity; its normalization is not an integer lattice symmetry.

Keep both amplitudes, allow a complex relative phase $z=e^{i\delta}$ on $Q=I-P$, and add the arms. The operation $B=P+zQ=((1+z)I+(1-z)J)/2$ is unitary because $PQ=0$ and $|z|=1$. For a pulse on either root the amplitude on the same root is $(1+z)/2\ \pm(1-z)/(2\sqrt5)$ (plus for $r$); on its mate it is $(1-z)/\sqrt5$. Thus the transfer fraction is $\frac45\sin^2(\delta/2)$ and the retained fraction is its complement. The **spectral split** is about 72/28, but the **recombined root ports** transfer 0%, 40%, or 80% at relative phases $0,\pi/2,\pi$. A common phase changes neither fraction. At $\delta=0$ the original vector returns; at $\pi$ two passes return it, including its sign. Two energy readings alone cannot do this: they discarded the relative phase. This is a mathematical phase experiment, not an optical implementation.

### Which clock reads negative inverse golden?

Two powers of the same rank-eight tick give golden readings of opposite sign. The ten-beat $T=C^3$ satisfies $T^5=C^{15}=-I$, so $T^{-1}=-T^4$. Its symmetric part $L=T+T^{-1}$ satisfies $L^2=L+I$, with eigenvalues $\phi$ and $1-\phi=-1/\phi$, four each. The five-beat $U=T^2$ above gives $K=U+U^{-1}=L^2-2I$, and since $L^2=L+I$ the doubling relation is $K=L-I$. Each eigenvalue moves down by one: $\phi\mapsto1/\phi$ on the $H_4$ modes ($k=1,11,19,29$), and $-1/\phi\mapsto-\phi$ on $k=7,13,17,23$. So **negative inverse golden is the ten-beat reading** of the second quartic's modes, and positive inverse golden is the five-beat reading of the $H_4$ modes. The same projector reads $P=(L+\phi^{-1}I)/\sqrt5$. The traces are integers: $\operatorname{tr}T=2$, $\operatorname{tr}L=4\phi+4(-1/\phi)=4$, $\operatorname{tr}U=-2$, $\operatorname{tr}K=4/\phi+4(-\phi)=-4$.

What these readings are not:

- **Not decay or expansion.** Every eigenvalue of $T$ and $U$ has modulus one. $-1/\phi=2\cos108^\circ$ is the cosine reading of a ten-beat turn, not a contraction rate. Nothing on $E_8$ shrinks or grows; growth starts at rank ten as a Salem stretch, which is not golden.
- **Not a projection.** A trace adds four modes on each side and forgets which state sits where. Only the operator projector $P$ separates the two four-dimensional subspaces.
- **Not transport between ranks.** $E_8=\Phi_{30}$ has no fifth- or tenth-root mode; $U$ has order five only as a power within the rung. A primitive fifth root is a one-tick mode of $C_n$ exactly when $n\equiv4\pmod5$ ([the golden clock](../ladder/star.md#which-higher-rank-can-carry-the-rank-eight-clock-unchanged)). A primitive tenth root never is: $\Phi_{10}$ divides no $x^{n-2}F+R$. Those $\Phi_5$ rungs share a factor with $E_4$; that is not a map carrying rank-eight states to ranks $9,14,\ldots$. [Rank nine](#where-does-the-golden-reading-go-at-rank-nine) has a genuine fifth-root factor and [pays to observe its phase](../ladder/star.md#can-the-fifth-root-sector-earn-a-separate-clock); its projection is not the trace above.

**Proved.** The [Rust test](../../../examples/pump_entry/salem/fold.rs) `ten_beats_read_negative_inverse_golden_and_five_beats_its_square` checks $T^5=-I$, $L^2=L+I$, $K=L-I$, $K^2+K=I$ and the four traces exactly on the marked $E_8$ tick. Modulo $\Phi_5$ or $\Phi_{10}$, $x^{10}\equiv1$, so ten consecutive ranks decide both divisibility classes for every rank; the test divides all ten exactly.

### Where does the golden reading go at rank nine?

Take the same reading $L=C^3+C^{-3}$ on the lap of rank nine, whose law is $(x-1)^2(x+1)(x^2+x+1)(x^4+x^3+x^2+x+1)$. On a turn of angle $\theta$ it reads $2\cos3\theta$.

| Factor of rank nine | Turn | $L$ reads | Times |
|---|---:|---:|---:|
| $(x-1)^2$, the drift | $0^\circ$ | $2$ | 2 |
| $x^2+x+1$, the third turn | $120^\circ$ | $2$ | 2 |
| the five-beat | $72^\circ$ | $-\phi$ | 2 |
| | $144^\circ$ | $1/\phi$ | 2 |
| $x+1$, the half turn | $180^\circ$ | $-2$ | 1 |

Exactly, $(L-2I)(L+2I)(L^2+L-I)=0$ with no factor to spare, $\operatorname{tr}L=4$ and $\operatorname{tr}L^2=26$. With $a$ values $2$, $b$ values $-2$ and $c$ each of $-\phi$ and $1/\phi$, the traces give $2a-2b-c=4$ and $4a+4b+3c=26$ beside $a+b+2c=9$, so $(a,b,c)=(4,1,2)$. The three factors are distinct, so $L$ is $2I$ on the whole drift block, shear included. Root five no longer divides the rung. It survives only on the five-beat, where $C^{-3}=C^2$ makes $L$ the $Z=C^2+C^3$ of the [fifth-root sector](../ladder/star.md#can-the-fifth-root-sector-earn-a-separate-clock), with $L^2+L=I$ in place of rank eight's $L^2=L+I$.

**Which half becomes the drift.** Weight the edge to the ninth node by $s$, from $0$ (rank eight and a loose node) to $1$ (rank nine). The adjacency matrix has law $\mu P_8(\mu)-s^2P_7(\mu)$, with $P_8$ and $P_7$ the adjacency laws of ranks eight and seven. They share no root, so $P_7/P_8=\sum_i a_i/(\mu-\mu_i)$ over the eight values $\mu_i$ of rank eight with every $a_i>0$, and the weighted values solve $\mu=s^2\sum_i a_i/(\mu-\mu_i)$. The $\mu_i$ cut the line into nine intervals. On each the difference of the two sides increases from $-\infty$ to $+\infty$, so for $s>0$ each interval holds one value, and no value crosses a $\mu_i$ or another value. Differentiating, a positive value moves up as $s$ grows, and as $s\to0$ it falls to the $\mu_i$ at the bottom of its interval. A value $\mu$ is the turn $2\arccos(\mu/2)$, so the four turns of rank eight arrive in order:

| Rank eight | $L$ reads | Rank nine | which is |
|---|---:|---:|---|
| $12^\circ$, speeds $1,29$ | $\phi$ | $0^\circ$ | the drift |
| $132^\circ$, speeds $11,19$ | $\phi$ | $120^\circ$ | the third turn |
| $84^\circ$, speeds $7,23$ | $-1/\phi$ | $72^\circ$ | the five-beat |
| $156^\circ$, speeds $13,17$ | $-1/\phi$ | $144^\circ$ | the five-beat |
| the loose node | | $180^\circ$ | the half turn |

The half that reads $\phi$ becomes rational: one pair is the third turn and the slowest is the drift. The half that reads $-1/\phi$ becomes the five-beat and keeps $\sqrt5$. The drift is the pair that turns real one rank on: ranks eight, nine and ten have $0$, $0$ and $1$ adjacency values above $2$, with one equal to $2$ at rank nine, and the value above $2$ at rank ten gives Lehmer's number and its inverse. This follows the speeds along one family of matrices. It is not a map of rank-eight states into rank nine.

**Proved** as above; **checked** by `cargo test --locked --offline --features experimental --test fold_label`: the identities and traces in whole numbers on both laps, the law $\mu P_8-P_7$ of rank nine coefficient by coefficient, the four values at eight weights from $1/8$ to $1$, the counts above $2$ by sign changes of each law's coefficients about $2$, and the value of rank ten against the lap's stretch.

### Which other rungs are norms from a quadratic field?

Which fields divide the eight speeds of the period-30 clock into two sets of four? Read the three $E_8$ rows below across: each writes the **same whole law** as a norm $E_8=f\bar f$, but the field determines which speeds stay together. A speed $k$ stands for the eigenvalue $e^{2\pi ik/h}$ of a period-$h$ tick. The rank-four and rank-six rows use the same convention. Write $F=x^3-x-1$ and $R=x^3+x^2-1$; the Eisenstein rows use the [marked third-turn coordinates](../ladder/lattice.md#one-third-turn-gives-four-complex-coordinates) with $\omega=e^{2\pi i/3}$.

| Rung | Norm form | Field | Halves, by exponent | Classical geometry with that half |
|---|---|---|---|---|
| $E_4=\Phi_5$ | $u^2+uv-v^2$, $u=x^2+1$, $v=x$ | $\mathbb Q(\sqrt5)$ | $x^2+(1-\phi)x+1$: 1, 4 of 5; twin 2, 3 | $H_2$, the pentagon: the fold $A_4\to H_2$ |
| $E_6=\Phi_3\Phi_{12}$ | $F^2-FR+R^2$ | $\mathbb Q(\sqrt{-3})$ only | $F+\omega(F-R)$: 1, 4, 7 of 12; conjugate 5, 8, 11 | the Hessian group $3[3]3[3]3$ ($G_{25}$), symmetry of the Hessian polyhedron |
| $E_8=\Phi_{30}$ | [$u^2+uv-v^2$](#golden-modes-of-the-rank-eight-clock) | $\mathbb Q(\sqrt5)$ | $H_4$: 1, 11, 19, 29 of 30; twin 7, 13, 17, 23 | $E_8\to H_4$, the 600-cell |
| | $x^2F^2+xFR+R^2$ | $\mathbb Q(\sqrt{-3})$ | $xF-\omega R$: 1, 7, 13, 19; conjugate 11, 17, 23, 29 | the Witting group $3[3]3[3]3[3]3$ ($G_{32}$), symmetry of the Witting polytope |
| | $a^2+ab+4b^2$, $a=x^4-2x^2+x+1$, $b=x^3-x$ | $\mathbb Q(\sqrt{-15})$ | 1, 17, 19, 23; conjugate 7, 11, 13, 29 | no reflection group or polytope claimed |
| even $E_n$, $10\le n\le60$ | [whole-law exclusion](#how-the-finite-exclusion-works) | none | — | — |

The $\sqrt{-15}$ half keeps the exponents where the first two markings **agree**: 1 and 19 belong to both named halves; 17 and 23 belong to neither. This identifies a set of speeds, not a new geometry. The three fields exhaust the quadratic subfields of $\mathbb Q(\zeta_{30})=\mathbb Q(\zeta_{15})$. At rank four the fifth-root field has just one quadratic subfield. At rank six $\Phi_3$ must split, forcing $\mathbb Q(\sqrt{-3})$, which also splits $\Phi_{12}$.

The [polynomial checks](../../../examples/pump_entry/salem/norms.rs) multiply the displayed norms exactly, compute the golden halves from the $H_2$ and $H_4$ Cartan data, and compare their root angles numerically. With $C^{h/3}$ acting as $\omega$, the same plastic pair gives $E_6\mid F+x^4(F-R)$ and $E_8\mid xF-x^{10}R$: the marked clocks satisfy the named Eisenstein halves. [Complex exponent witness](../../../examples/pump_entry/salem/fold.rs).

**Can a factor split when the whole law cannot?** Rank five is the first refusal in $4\le n\le60$: a polynomial norm $f\bar f$ has even degree. Yet $\Phi_8$ inside $E_5$ has halves $x^2\mp\sqrt2x+1$. Likewise $\Phi_{12}$ inside $E_6$ has halves $x^2\mp\sqrt3x+1$, but the **whole** $E_6$ is not a norm over $\mathbb Q(\sqrt3)$. These factors give the dihedral $I_2(8)$ and $I_2(12)$ turns, with exponent pairs $(1,7)$ and $(1,11)$ and their twins. The rational factors have the $B_4$ and $F_4$ exponents respectively (Humphreys, Table 3.1); the classical folds are $D_5\to B_4$ and $E_6\to F_4$. In $E_7$, $\Phi_{18}$ has no real quadratic split: the only quadratic subfield of the 18th-root field is imaginary. At rank fourteen, $\Phi_5$ splits over $\mathbb Q(\sqrt5)$ although the whole law is excluded below.

#### Which of the three signs can a state read?

The three fields are three whole matrices in the lap $C$ of rank eight:
$$S_5=2(C^3+C^{-3})-I,\qquad S_3=C^{10}-C^{-10},\qquad S_{15}=S_5S_3,$$
with $S_5^2=5I$, $S_3^2=-3I$ and $S_{15}^2=-15I$. Each halves the eight speeds by its two eigenvalues, and the halves are those of the table: $S_5=2L-I$ for the [golden reading](#which-clock-reads-negative-inverse-golden) $L$, $S_3=\omega-\bar\omega$ for the third turn $C^{10}$, and one of $(2a+b)(C)\pm b(C)S_{15}$ vanishes for the table's $a$ and $b$. The three signs are two choices: fixing two fixes the third.

**The real sign is a size.** The lap keeps the form, so the adjoint of a polynomial in $C$ is the same polynomial in $C^{-1}$: the lap run backward. That leaves $S_5$ unchanged, so $S_5$ is self-adjoint and $\langle x,S_5x\rangle$ is a number a state reads from itself. Each half is a real four-dimensional space, and $x$ has squared length $\tfrac12\langle x,x\rangle\pm\tfrac1{2\sqrt5}\langle x,S_5x\rangle$ in the two. On a root the reading is $+2$ or $-2$, 120 roots each: squared lengths $1\pm1/\sqrt5$, the two [600-cells](#which-part-of-the-rank-eight-tick-sees-a-600-cell) with radii in ratio $\phi$. It is the shell label there, since $S_5=2K+I$. Changing the sign of $\sqrt5$ exchanges the halves, and with them which 600-cell is the larger.

**An imaginary sign is a hand.** Running the lap backward negates $S_3$ and $S_{15}$, so they are skew and $\langle x,S_3x\rangle=\langle x,S_{15}x\rangle=0$ for every state. The two halves are complex conjugates and a real state has the same length in both: all 240 roots lie on one sphere in each. No reading of one state tells the halves apart. The direction of the lap does.

**The same three signs turn golden.** On the forward line the [matrix of the turn](../pump/unified.md#what-does-a-fold-do-to-the-label-of-a-pair) is $\sqrt\Delta\,I+N$ with $N$ whole and $N^2=-3\Delta I$. At golden $\Delta=5$ and $N^2=-15I$, so its signs are $\sqrt5$, $\sqrt{-15}$ and their ratio $\sqrt{-3}$, those of this clock. The clock holds a whole copy of that turn: $S_5+S_{15}=-2S_5C^{20}$, with cube $-40S_5$ as golden's has cube $-40\sqrt5$. At plastic the signs are $\sqrt{-23}$, $\sqrt{69}$ and $\sqrt{-3}$, and the one that separates its spiral rests is imaginary: a hand, not a size.

**Checked** in whole numbers by `cargo test --locked --offline --features experimental --test fold_label`: the three squares, the product, self-adjointness and skewness, the reading on all 240 roots, the norm form and its half, and the cube. Equal lengths in an imaginary split follow from the skewness.

**Classical, cited.** None of this is new mathematics. The lap's law $\Phi_{30}$ is irreducible, so the rational span of the roots is a line over $\mathbb Q[C]\cong\mathbb Q(\zeta_{30})$, which is the 15th cyclotomic field. The lap is multiplication by $\zeta_{30}$, and the root lattice is an ideal carrying a trace form $\operatorname{Tr}(a\,x\bar y)$ with $a$ real. That $E_8$ is such an ideal lattice over the 15th cyclotomic field, and over the 20th and 24th, is in the introduction of [Popov–Zarhin, *Root lattices in number fields*](https://arxiv.org/abs/2002.04641), which cites the classification of Bayer-Fluckiger and Martinet. In it $S_5$, $S_3$ and $S_{15}$ are multiplication by $\sqrt5$, $\sqrt{-3}$ and $\sqrt{-15}$, the quadratic Gauss sums; $\sqrt5=2\phi-1$ with $\phi=2\cos36^\circ$. The adjoint of multiplication by $s$ is multiplication by $\bar s$: real elements are self-adjoint and imaginary ones skew. Multiplication by $\phi$ on $E_8$ is the icosian picture of the [$E_8/H_4$ references](#which-part-of-the-rank-eight-tick-sees-a-600-cell). Ours is only the reading of which sign a state can read from itself, the whole-number replay, and setting golden's turn beside this clock. That last is a shared field, $\mathbb Q(\sqrt5,\sqrt{-3})$, which every law with discriminant five times a square has. It is not a theorem about $E_8$.

#### How the finite exclusion works

Suppose the whole law $E_n=f\bar f$ is a norm. Its leading coefficient is one, so dividing $f$ by its own leading coefficient does not change the product. The resulting monic halves have algebraic-integer coefficients, being products of linear factors with algebraic-integer roots. Choose a prime $p$ where $E_n$ is squarefree. Reducing the halves at a prime of the quadratic field above $p$ preserves their degrees; their root sets must be disjoint.

Since $E_n$ is monic, reduction preserves its degree: a squarefree reduction certifies squarefreeness over $\mathbb Q$, whereas a repeated factor at a single prime need not lift.

- **Ramified:** conjugation acts trivially on the residue field. The two halves reduce to the same polynomial, making their product a square, contrary to squarefreeness.
- **Split:** both reductions lie in $\mathbb F_p[x]$, so the degrees of the irreducible factors modulo $p$ must partition into two groups of sum $n/2$.
- **Inert:** in $\mathbb F_{p^2}$ conjugation is Frobenius, which exchanges the two root sets. Every Frobenius orbit must have even length to return to its starting root; these lengths are the irreducible factor degrees over $\mathbb F_p$.

An odd factor degree **and** no half-degree partition exclude every quadratic field for that whole law. For $E_{10}$ modulo 47 the degrees are $1,1,2,6$; no subset sums to five. The [integer certificate](../../../examples/pump_entry/salem/norms.rs) `no_even_salem_rung_through_sixty_is_a_norm_from_a_quadratic_field` finds such a prime below 100 at every even rank 10–60. It tests neither the residual Salem factor of $E_{14}$ nor an even rank beyond 60. Failure to find a prime would not prove a decomposition.

**Classical, cited.** The folds $A_4\to H_2$ and $E_8\to H_4$: Shcherbak, *Wavefronts and reflection groups* (Russian Math. Surveys 43, 1988), and the $E_8/H_4$ references above. $E_6$ and $E_8$ as lattices over the Eisenstein integers, with reflection group $3^{1+2}{:}\mathrm{SL}_2(3)$ of order 648 and automorphism group $3\times\mathrm{Sp}_4(3)$ of order 155,520, respectively: [Allcock, *On the $Y_{555}$ complex reflection group*](https://arxiv.org/abs/0802.1082), Theorem 3 and Table 1. The groups and polytopes: Shephard–Todd, *Finite unitary reflection groups* (1954); Coxeter, *Regular Complex Polytopes*. Eigenvalues of Coxeter elements: Springer, *Regular elements of finite reflection groups* (1974). The test builds the order-3 reflections from each diagram with $\langle a_i,a_{i+1}\rangle=1/\sqrt3$ and checks their relations. It generates groups of orders 648 and 155,520 and finds each Coxeter element's characteristic polynomial equal to the Eisenstein half to $10^{-12}$.

No operational claim follows from these factorizations.

### Which labelled folds produce \(G_2\) and \(F_4\)?

These are [standard finite Dynkin folds](https://doc.sagemath.org/html/en/reference/combinat/sage/combinat/root_system/type_folded.html), not the \(E_8\) spectral projection above. Use the existing simply laced three-arm stars, with arm lengths counted **after** the hub. For \(D_4=T(1,1,1)\), cycle the three leaves around the hub. For \(E_6=T(2,2,1)\), swap the two length-two arms. Keep the original Cartan form as a metric. If \(v_I\) is the sum of the simple roots in orbit \(I\), the product of the commuting reflections in that orbit acts on invariant vectors exactly as reflection in \(v_I\): all the pairings within \(I\) are equal, and \(\|v_I\|^2=2|I|\).

In the order (hub, leaf sum) for \(D_4\), and (hub, nearer pair, farther pair, single leaf) for \(E_6\), the coroot-row Cartan matrices \(2\langle v_I,v_J\rangle/\langle v_I,v_I\rangle\) are
$$
\begin{pmatrix}2&-3\\-1&2\end{pmatrix}
\quad\text{and}\quad
\begin{pmatrix}2&-2&0&-1\\-1&2&-1&0\\0&-1&2&0\\-1&0&0&2\end{pmatrix}.
$$
The squared long-to-short ratios are 3 and 2. Closing the simple roots under the folded reflections gives six short and six long roots for \(G_2\), and 24 of each for \(F_4\). The folded Coxeter products have orders 6 and 12. The order-six product shares the sixth-turn law of [LOCAL.PARK](../plastic/reflections.md#can-a-diagram-carry-plastics-sixth-turn); the two generators give the full dihedral Weyl group, not just that rotation. Neither construction realizes a Lie group or a physical device. The [affine three-arm fold](../ladder/star.md#what-does-a-third-turn-of-the-affine-three-arm-star-fold-to) is a separate construction.

**Projection is not preparation.** The fixed integer lattice is freely generated by the orbit sums. Orthogonal projection averages each orbit's coefficients because the arm permutation is an isometry; projecting a nonsymmetric integral state can therefore give fractional coefficients in the orbit-sum basis. The projected lattice modulo the fixed integer lattice is \(\mathbb Z/3\) for \(D_4\) and \((\mathbb Z/2)^2\), not \(\mathbb Z/4\), for \(E_6\). A sum modulo the size of each orbit gives its class. A projected read forgets the within-orbit differences, but preserves the metric on the fixed subspace and intertwines the orbit products. Adding a tip on one of the moved arms invalidates the prescribed permutation, so that fold no longer applies.

Replay `cargo test --locked --offline --features experimental --example pump_entry exceptional_folds` for the two exact restrictions, root counts and lengths, Coxeter orders, all projected residue classes, and both broken-arm controls.

### How much coherence survives a two-port power reading?

Use **one calibrated pair** of unit root ports $(r,Kr)/\|r\|$ with complex amplitudes $(u,d)$. Write $S_0=|u|^2+|d|^2$, $Z=|u|^2-|d|^2$ and $X+iY=2\bar u d$. At zero total power no normalized direction exists. Otherwise the two raw powers give $S_0,Z$ but not the relative phase. For a single pure state they fix $|X+iY|$; without a purity assumption they do not even fix the magnitude of the mean coherence. For example $(1,1),(1,-1),(1,i),(1,-i)$ and an equal incoherent mixture of the first two all give powers $(1,1)$.

Let $Z_\delta$ be the output power difference (first **minus** second) after applying the preceding $B_\delta$. Removing the common phase leaves $\cos(\delta/2)I-i\sin(\delta/2)J$, where $J=2P-I$. Expanding the two squared moduli gives
$$Z_\delta=\big[(1+4\cos\delta)Z+2(1-\cos\delta)X\big]/5
                  +(2/\sqrt5)\sin\delta\,Y.$$
Thus $Z=Z_0$, $X=(5Z_\pi+3Z_0)/4$ and $Y=(\sqrt5/2)[Z_{+\pi/2}-(Z_0+Z_\pi)/2]$. For $(1,i)$ and $(1,-i)$ the raw powers tie at $(1,1)$, yet the signed differences at $+\pi/2$ are $+4/\sqrt5$ and $-4/\sqrt5$. The unused setting tests a prediction: $Z_{-\pi/2}=Z_0+Z_\pi-Z_{+\pi/2}$. It is not a fourth fitted parameter. All four totals must agree.

Global phase changes none of these readings. Randomizing the *relative* phase can erase the mean $X,Y$ while leaving $Z$ untouched. For an ensemble, average powers before inversion; dividing by the total then gives $(X,Y,Z)/S_0$ for the mean intensity matrix. This needs repeated preparations with the same statistics or parallel measurements. Four successive samples of a fluctuating unknown input are not four settings on one state; even a passing redundancy check is not proof of repeatability. Switching between two lattices also requires a specified isometry of the **marked** port pairs with a common phase reference. A drifting relative reference rotates $(X,Y)$ and can mimic a change of state. These readings do not identify dimension or absolute phase.

**A comparison with the Möbius–Kantor polygon.** The [regular complex polygon](https://doi.org/10.1112/plms/s3-2.1.82) $3\{3\}3$ has eight vertices and eight three-point edges in $\mathbb C^2$, not eight rays or an ordinary real octagon. In a unitary frame take the eight signed lifts of these four unit vectors ($\omega=e^{2\pi i/3}$):
$$q_0=(1,0),\qquad q_{k+1}=(i,\sqrt2\,\omega^k)/\sqrt3,\quad k=0,1,2.$$
They are four orthogonal **real** axes. For instance, the three positive lifts with first coordinate $i/\sqrt3$ lie on one *affine complex line* and form an equilateral triangle about $(i/\sqrt3,0)$. For each of the four omitted axes $q_j$, the two complex lines with $\langle q_j,v\rangle=\pm i/\sqrt3$ likewise contain three vertices apiece. This distinguishes a polygon edge from a complex ray through the origin. Projectivizing loses the sign and leaves four rays with $|\langle q_i,q_j\rangle|^2=1/3$ for $i\ne j$. Their unit Bloch vectors $n_i=(X,Y,Z)(q_i)$ form a tetrahedron: $n_i\cdot n_j=-1/3$. This is a chosen two-complex-dimensional frame; deleting two coordinates from arbitrary Witting vertices is not the construction.

Now align those four rays with the **same** two-port amplitudes. Four analyser powers $t_i=|\langle q_i,(u,d)\rangle|^2=(S_0+n_i\cdot(X,Y,Z))/2$ measure all three signed components without stepping the golden recombiner. Since $\sum n_i=0$ and $\sum n_i n_i^\mathsf T=(4/3)I$, the inverse is $S_0=\sum t_i/2$ and $(X,Y,Z)=(3/2)\sum t_i n_i$. These are four separately calibrated powers, not four exclusive probabilities (divide by $2S_0$ for the latter). The tetrahedron and the phase scan agree **after alignment**; neither the polygon's incidence graph nor a golden ratio specifies that alignment. The [Rust witness](../../../examples/pump_entry/coherence.rs) computes both sets of powers from amplitudes before inverting them; replay `cargo test --features experimental --example pump_entry phase_scan_and_four_polygon_rays`.

#### When do four daughters pay for a third direction?

Place four labeled daughters at distance $R>0$ from their center. Maximize the **smallest squared distance** between any two. In a plane, the four consecutive angular gaps sum to $2\pi$, so one gap is at most $\pi/2$. Its chord has square at most $2R^2$. The square attains that bound.

In any dimension, the sum of all six squared separations is $4\sum_i\|v_i\|^2-\|\sum_i v_i\|^2\le16R^2$. Hence the smallest is at most $8R^2/3$. Equality requires a zero centroid and equal pair distances. At radius one the Gram is then $(4/3)I-(1/3)\mathbf1\mathbf1^\mathsf T$: exactly the Gram of the tetrahedral readout above. It has rank three and is realized by the four normalized centered coordinate weights $(e_i-\mathbf1/4)/\sqrt{3/4}$ in the sum-zero subspace of $\mathbb R^4$. Four coordinates in that construction do not buy a fourth direction or improve the bound.

**Lift the square continuously.** On the unit sphere, put opposite pairs at heights $\pm\sqrt t$ with horizontal radius $\sqrt{1-t}$, $0\le t\le1$. The old adjacent pairs now have squared separation $2+2t$; the old diagonals have $4-4t$. The smaller rises up to $t=1/3$, then falls. The maximizing lift is the tetrahedron, not the highest possible lift.

**Buy the axis only if it pays.** At radius $R$, the first extra axis buys $8R^2/3-2R^2=2R^2/3$. If the axis costs $c$ in squared-distance units, rank three wins below this price, rank two wins above it, and they tie at it. Doubling $R$ quadruples the break-even price. Change the objective to **mean** squared separation and the square already attains the same upper bound $8R^2/3$ as the tetrahedron because both have zero centroid. A positive extra-axis price then favors the plane. Neither objective specifies how a point splits dynamically or distinguishes a prime.

For a [weighted split measured by a Gaussian probe](../../research/recursive/gamma-and-places.md#when-does-a-four-way-split-earn-another-direction), only the **mean squared radius** is fixed. Its axis price is in variance units (length to the fourth). Halving $R$ divides that break-even price by sixteen, versus four for closest-pair separation here.

[Coordinate replay](../../../examples/pump_entry/daughter_split.rs): `cargo test --locked --offline --features experimental --example pump_entry daughter_split`.

### Does a state still agree with the marked rotation?

Fix the $E_8$ metric and tick $C$. For a nonzero state let $N=\langle x,x\rangle$ and $\ell=\langle x,Kx\rangle$. The golden power fraction is
$$s=\|Px\|^2/N=\tfrac12+(2\ell+N)/(2\sqrt5\,N).$$
It takes two values **on roots**, not on arbitrary real inputs. Conjugating the projector coefficients exchanges $P,Q$ and sends $s$ to $1-s$ with the input held fixed. For sense, orient each real plane $m=1,7,11,13$ so $C$ turns through $\theta_m=2\pi m/30$. For its component $x_m$, the signed area $A_m=x_m\wedge(Cx)_m$ in that oriented frame is $\|x_m\|^2\sin\theta_m$. Reversing the reference tick negates all four areas, but preserves $K$ and $s$. A zero component has no sense. For the forward reference the sign of a nonzero $A_m$ is fixed by the tick, **not** a second freely variable state bit.

Both readings are constant as the input advances under $C$: it preserves each plane and its metric. The two *readout conventions* (exchange golden ports; reverse the reference step) commute and give $(s,A),(1-s,A),(s,-A),(1-s,-A)$, a Klein four action, not four distinct measurements at every input. The exchange here conjugates only the golden splitter, not the coordinates of every cyclotomic plane. An exact check needs no trigonometric rounding: for $y=C^{\pm1}x$, use the thirty signed lags $L_t=\langle x,(C^t-C^{-t})y\rangle=-2\sum_m\sin(t\theta_m)(x_m\wedge y_m)$. Discrete sine orthogonality recovers each area as $-\sum_t L_t\sin(t\theta_m)/30$. Advancing both vectors preserves every integer lag on a lattice input; reversing the step negates them since $\langle x,C^j x\rangle$ is even in $j$.

**One-step drift, not a universal detector.** Use two orthonormal copies of the four oriented planes in the stated order. In that real frame (axes numbered from zero), prepare $x=e_0+e_3$ and continue reading $s,A_m,N$ with the same reference, summing the plane energies over copies. Perturb the first block by $C+\epsilon E$: fill $E$ row-major with signs from the high bit of the 32-bit recurrence $z\gets1664525z+1013904223$ modulo $2^{32}$, seed 2026 (zero bit means minus). For $y=Cx$, $v=Ex$, plane energies have derivative $2\langle y_m,v_m\rangle$; the shell fraction uses the quotient rule. The test [`calibrated_drift_against_energy`](../../../examples/pump_entry/shell_drift.rs) compares central differences at $\epsilon=10^{-4},10^{-6}$ to these first-order changes:

| Readout | Shell fraction | Signed areas $(1,7,11,13)$ | Plain energy |
|---|---:|---|---:|
| Perturbation slope | $-0.312440$ | $(-0.172909,0.415823,0,0)$ | $-0.413533$ |
| One $D_{16}$ step minus baseline | $1/2$ | $(0,-\sin\theta_7,\sin\theta_{11},0)$ | $0$ |

The second row uses the [signed 15-cycle and negative last axis](../../../examples/pump_entry/rank_sixteen.rs) on those same 16 real coordinates. It sends this seed to $e_1+e_4$. This is a calibrated comparison, not an identification of the two integer lattices. Energy detects the chosen perturbation but is blind to *every* orthogonal replacement. A zero first-order slope does not imply no change. For a basis-independent operator check on these orthogonal ticks put $U=C^6$ and $K=U+U^{-1}$: $K^2+K-I=I+U+U^2+U^3+U^4$ is five times the projector onto the fixed space of $U$. Its Frobenius norm is zero on $E_8$ and $E_8\oplus E_8$, but $10$ on $D_{16}$ (four fixed modes). This requires access to the operator, not just one state's history.

The drift replay checks the six central-difference slopes to absolute error below $2\times10^{-7}$ and the signed-cycle changes to below $10^{-14}$ on this seed.

**GA card.** The shell fraction is the relative squared norm of a projected vector; sense is the signed coefficient of a plane bivector. Both forget the starting angle in each plane. Here “coherence” means agreement with a calibrated split and rotation; neither measurement supplies an optical phase or an unknown ambient rank.

### What does a Witting ray keep of the golden fold?

Use the [marked Witting rays of the lattice sheet](../ladder/lattice.md#one-third-turn-gives-four-complex-coordinates), with $A=C^5$ advancing one hexagon vertex. The question here is which rays the golden projection identifies, not how to construct them.

**The two readings commute.** $A$ and $K$ commute, so the shell label $\langle r,Kr\rangle$ is constant around each hexagon. The outer and inner shells contribute 20 rays each. The root map $r\mapsto Kr$ descends to a bijection between the two sets (inverse $K+I$); $P(Kr)=Pr/\phi$. Thus the two rays are distinct in $\mathbb{CP}^3$, but have the **same** ray in the complex two-space $P\mathbb R^8$. Their radii are distinguishable before normalization.

**Shape, not just count.** Normalize $z=Pr/\|Pr\|$. The Hopf map sends its complex line to the traceless Hermitian matrix $zz^*-I/2$, on a two-sphere. With the sphere scaled to unit radius the dot product is $2|z^*w|^2-1$, independent of the phase representatives. The 20 images form a regular dodecahedron. The [integer witness](../../../examples/pump_entry/witting_fold.rs) computes three times each dot, using $\sqrt5\langle Pr,s\rangle=\langle Kr,s\rangle+\phi\langle r,s\rangle$ and the imaginary unit $I_c=(2A-I)/\sqrt3$. In the basis $1,\phi$ it compares all 20 points with the reference vertices $(\pm1,\pm1,\pm1)$ and the cyclic permutations of $(0,\pm1/\phi,\pm\phi)$. Three reference cube corners with pairwise dot $-1$ have nonsingular Gram matrix, so three dots against them specify a point uniquely. Matching the entire set of dot triples proves congruence up to an orthogonal frame, not merely agreement of distance histograms. This two-sphere image in $\mathbb{CP}^1$ is not the spin-$3/2$ configuration in $\mathbb{CP}^3$. Replay: `cargo test --features experimental --example pump_entry e8_folds_into_two_paired_600_cell_shells`.

