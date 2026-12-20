# Spacing and refinement

## [Bound the count error of a refined word](../../proofs/frame/patterns.md#which-count-survives-a-local-refinement)

$$\begin{aligned}
\#\big(w[0:n]\big)&=\textstyle\sum_{j<J}M^jp_j,\quad J=O(\log n), &P&=I-f\mathbf1^{\mathsf T},\quad Mf=\lambda f,\ \mathbf1^{\mathsf T}f=1,\\
\#\big(w[0:n]\big)-nf&=\textstyle\sum_{j<J}PM^jp_j, &\lVert PM^jp_j\rVert&\le c\,\max_{\theta\ne\lambda}\lvert\theta\rvert^j\ \ \text{(simple modes)},\\
x^5-x^4-1&=(x^2-x+1)(x^3-x-1):\ D(N)=\Theta(\log N), &x^6-x^5-1&:\ D(N)=\Theta(N^\gamma),\ \gamma=\frac{\log s}{\log\lambda}\approx0.129.
\end{aligned}$$

The digits $p_j$ count fragments from a fixed finite set of substitution prefixes. Each of the stated primitive, expanding substitutions needs only $O(\log n)$ levels; $P$ removes the Perron component. For a fixed ordered word, let $D(N)$ be the maximum absolute letter-count error over its first $N$ prefixes. Contraction of every non-Perron mode gives a uniform bound by summability. It is sufficient, not necessary: `a→aba, b→bab` has incidence eigenvalues 3 and 1, but the fixed word alternates, so the error is at most $1/2$. For the quintic word the neutral mode instead accumulates: a six-edge prefix cycle adds $\zeta^5\ell(e)\ne0$ each lap. For the sextic word a complete prefix block has nonzero projection onto the expanding pair of modulus $s\approx1.032825$ against $\lambda\approx1.285199$. These word-specific witnesses supply the lower bounds that the spectrum alone does not. See [Adamczewski (2003)](https://doi.org/10.1016/S0304-3975(03)00092-6) on balance in substitution fixed points. GA reading: $P$ is the oblique projection along $f$ onto the vector hyperplane $\mathbf1^{\mathsf T}v=0$, not a rotor.

**When is boundedness also necessary?** [Adamczewski, *Balances for fixed points of primitive substitutions* (2003), Theorem 13 and Corollary 15, pp. 57–58](https://doi.org/10.1016/S0304-3975(03)00092-6) classifies bounded **balance**. Proposition 7 equates bounded balance with bounded prefix discrepancy. Apart from strict contraction, the bounded case requires a peripheral non-Perron root of unity, no polynomial growth from its Jordan blocks, and vanishing of the paper's word-dependent prefix-cycle obstruction (Appendix B). Here “peripheral” refers to the largest non-Perron modulus, **one**, not the Perron spectral circle. The eigenvalues alone do not settle this case.

For two letters the second eigenvalue is real. At $\theta=\pm1$, pass to the squared rule and assign each occurrence edge `parent → child` the left eigenrow's weight of the letters **before** that child. All prefix errors stay bounded iff every directed cycle has total weight zero. Weights then telescope to the difference of two vertex potentials. Otherwise a repeated nonzero cycle adds its weight each lap. In `a→aba, b→bab`, the signed row $(1,-1)$ gives potential 0 at `a` and 1 at `b` already for the unsquared rule. Every prefix from `a` has excess `#a−#b` equal to 0 or 1; dividing by two gives a maximum individual letter error **exactly $1/2$**, attained at the first letter. Reordering `aba` to `aab` preserves the matrix but gives a nonzero `a→a` loop.

The [binary replay](../../../examples/frame_rulers/binary_balance.rs) checks every ordered pair of nonempty binary images of lengths 1–4. Of 900 pairs, 660 are primitive (both cross edges and at least one loop). The signs of the integer characteristic polynomial at $1,-1$ decide contraction or expansion; integer cycle sums decide the neutral case. The origin is a prolongable letter (`a` preferred), or `a` under the square if both first letters swap. In the latter case it is a fixed word of the **power**, not of the original substitution. Independently, the block replay measures the largest discrepancy over the first $10^5$ letters of each word. It checks the contraction bound, telescoping peak, repeated-cycle lower bound or expanding complete-block witness as appropriate. A finite scan cannot prove unboundedness.

Status: proved for the listed words; the 900-pair binary scan is a finite measurement.

```sh
cargo test --locked --offline --features experimental --example frame_rulers prefix_counts -- --nocapture
```

## [Bound the spacing of whole numbers by their norm](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers)

$$\begin{aligned}
\prod_{\sigma:K\hookrightarrow\mathbb C}\sigma(x)&=N_{K/\mathbb Q}(x)\in\mathbb Z\setminus\{0\}, &&0\ne x\in\mathcal O_K,\\
\frac{\delta_{\rm full}}{|D|^{1/(2d)}}&\ge\sqrt d\,|D|^{-1/(2d)}, &&d=[K:\mathbb Q],\\
\frac{\delta_{\rm window}}{(\sqrt{|D|}/w)^{1/3}}&\ge\sqrt3\,|D|^{-1/6}, &&d=4 .
\end{aligned}$$

Here $D$ is the field discriminant and each closest-pair distance $\delta$ is divided by the ideal spacing at its density. The [full-rank bound](../../proofs/turn.md#three-shares-in-a-curved-chart-two-whole-numbers) uses all $d$ real embeddings and a positive diagonal squeeze of determinant one. The [window bound](../../research/phase/cover-readings.md#does-hiding-one-reading-of-a-law-remove-a-lattices-sheets) uses four real embeddings, keeps the fourth in an interval of width $w>0$, and applies the squeeze to the three visible coordinates. For [plastic](../../research/phase/salem/plastic/counts.md), the norm is by definition the real reading times the squared modulus of a complex reading.

Status: proved for the norm in every number field and for spacing in totally real fields (degree four for the window). The test checks the floors $0.905$ for the heptagon ($D=49$) and $0.578$ for the window ($D=725$).

```sh
cargo test --locked --offline --features experimental --test gate_rows one_hidden_reading_keeps_the_sheets_and_costs_spacing
```

## [Read a refined point set's diffraction from its window](../../proofs/frame/patterns.md#which-fourier-probes-distinguish-golden-and-plastic-point-sets)

$$\begin{aligned}
A_N(k)&=\frac1N\sum_{x}e^{-2\pi ikx}, &\lim_{N\to\infty}\lvert A_N(k)\rvert&=\Big\lvert\frac{\sin(\pi\phi k^*)}{\pi\phi k^*}\Big\rvert\quad(\text{Fibonacci},\ k\in\mathbb Z[\phi]^\vee),\\
kx+y\cdot x^*&=\operatorname{Tr}(kx), &\mathbb Z[\phi]^\vee\cap\mathbb Z[\rho]^\vee&=\mathbb Z,\\
A_{\rm ref}(k)&=e^{-2\pi ikL}\,\overline{A(k)},\quad A_{\rm con}(k)=A(k/w), &\mathbb Z[w]^\vee&=\mathbb Z[w]/P_w'(w),\quad\operatorname{Tr}\big(w^j/P_w'(w)\big)=0,0,1\ (j=0,1,2),\\
\lvert A_N(k+\delta)-A_N(k)\rvert&\le2\pi\lvert\delta\rvert L, &\operatorname{Diff}\{0,1,4,10,12,17\}&=\operatorname{Diff}\{0,1,8,11,13,17\}.
\end{aligned}$$

$A_N$ averages unit weights over the first $N$ left endpoints, with span $L$; $k^*$ is the field conjugate of $k$. The window of the Fibonacci cut has width $\phi$. At $k=\phi$, $\phi\phi^*=-1$ gives an exact extinction although $\phi$ lies in the module. For plastic, $y=(2\Re\sigma k,-2\Im\sigma k)$ pairs $k$ with the internal coordinates $x^*$, and the three window transforms follow [Baake and Grimm](https://arxiv.org/html/1904.08285). The modules are trace duals. A rational trace-dual element is an integer in either field, so any two of these rulers share exactly $\mathbb Z$ at unit shortest length. For the [supergolden and supersilver rulers](../../proofs/frame/patterns.md#what-survives-reversing-a-supergolden-or-supersilver-specimen) $P_w=X^3+aX^2-1$ with $a=-p$. Euler's lemma gives their trace duals, and [Solomyak's criterion](https://arxiv.org/abs/math/0512602) makes those duals the eligible frequencies. Eligible is not bright.

For regular model sets, [Hof](https://doi.org/10.1007/BF02101595) gives the Euclidean Bragg peak intensities; [Richard and Strungaru, Theorem 5.4](https://arxiv.org/html/1512.00912v3#S5.Thmtheorem4) rules out a continuous component. For the Pisot beta substitutions, use [Barge's pure discrete spectrum](https://arxiv.org/abs/1505.04408) and the [diffraction–dynamics equivalence](https://arxiv.org/abs/0910.4809). Finite rows cannot establish either conclusion. A peak within $1/L$ does not establish module membership.

The two six-point sets are [Bloom's](https://doi.org/10.1016/0097-3165(77)90013-9) pair with one difference multiset, hence one intensity ([Patterson's](https://doi.org/10.1103/PhysRev.65.195) homometric sets), yet neither is a translate or reflection of the other. GA reading: in chart P each point contributes the rotor through $2\pi kx$, and $A_N$ is their mean. $\lvert A\rvert^2$ is the scalar part of $A\tilde A$. Reflection is reversal followed by a turn through $2\pi kL$, so intensity cannot see it (HARM.READ), and the homometric pair shows that intensity forgets more than orientation. Contracting the marked coordinates by $x\mapsto x/w$ changes the specimen; its amplitude at $k$ equals the original amplitude at $k/w$. Neither coordinate contraction nor evaluating an amplitude at a rescaled frequency recovers substitution parents.

A [traffic update](../../research/recursive/ring/traffic-shift.md#can-one-traffic-tick-reveal-what-every-pair-missed)
lets the same pair of sensors distinguish these rows without knowing their origin.

Status: proved for the displayed identities; pure-point diffraction is cited above; the replay asserts each finite-$N$ comparison.

```sh
cargo run --locked --offline --release --features experimental --example frame_rulers -- --diffraction
```

## [Refine a plastic pulse without changing its discounted total](../recurrences/register.md)

$$\begin{aligned}
D(z)&=1-z^2-z^3,\quad D(1/\rho)=0, &1-A&=DC\ \Rightarrow\ z^t\big(A-z^2-z^3\big)=z^tD(1-C),\\
1-z-z^5&=D\,\Phi_6, &1-z^3-z^4-z^5&=D\,\Phi_4,\qquad 1-z-z^6-z^{10}=D\,\Phi_2\Phi_6\Phi_{10},\\
z^t(z^2+z^3)-z^t&=-z^tD, &\#\{\text{reachable after }k\}&\le(2k+1)^r,\quad r=\varphi(m).
\end{aligned}$$

The short pair $z^2+z^3$ and a native alternative $A$ both have discounted total 1 at $z=1/\rho$ exactly when $D$ divides $1-A$. Every split adds a multiple of $D$, so the total survives any finite set of independent edits, even when arrivals overlap. The total is a projection: it keeps no edit history, opposite edits at one tick cancel, and equal totals do not give equal tapes. Reducing each change in a cyclotomic factor $\Phi_m$ of $C$ leaves a signed step $\pm z^t$ in a register of rank $\varphi(m)$. The ten-turn reachable counts are $10,51,180,501$. A uniform full-orbit walk has mean zero and spans its register, so it returns surely in ranks 1 and 2 and with probability below one in rank 4 ([Pólya](https://doi.org/10.1007/BF01458701) for the square lattice of $\Phi_4$; [Chung and Fuchs](https://doi.org/10.1090/memo/0006) for every such walk); the finite fractions in the replay cannot show this. GA reading: on the register, $z$ acts as $-1$ for $\Phi_2$, a quarter-turn rotor for $\Phi_4$ and a sixth-turn rotor for $\Phi_6$. For $\Phi_{10}$, in the real embedding, it acts as commuting turns through $36^\circ$ and $108^\circ$ in two orthogonal planes. The register is a reader of the tape, so its fibers are the tapes with equal read.

Status: proved for every finite edit set; the replay asserts the divisions and the ten-turn counts; return probabilities are cited (Pólya; Chung and Fuchs).

```sh
cargo run --locked --offline --release --features experimental --example joining_return -- --register-walk
```

## [Refine a super-ratio pulse without changing its total](../recurrences/steps.md#refine-a-super-ratio-pulse-without-changing-its-total)

$$\begin{aligned}
w^3&=pw^2+1, &C(z)&=pz+z^3,\quad C(1/w)=1,\\
T_a&=C+z^a(C-1), &1-T_a&=(1-C)(1+z^a),\quad 1+z=\Phi_2,\ 1+z^3=\Phi_2\Phi_6,\\
(a,b,c)&\mapsto(b,c,a+pc), &(a,b,c)&\mapsto(c-pb,a,b).
\end{aligned}$$

Here $p=1$ is supergolden and $p=2$ supersilver; $T_a$ refines one child at lag $a\in\{1,3\}$. The total stays 1 and the tape changes. Summing all generations gives $R=1+T_aR$, so the [renewal denominator](https://www.wiley-vch.de/en/areas-interest/mathematics-statistics/statistics-16st/probability-mathematical-statistics-16st1/introduction-to-probability-theory-and-its-applications-978-0-471-25708-0) is $1-T_a=(1-C)(1+z^a)$. A root of the cubic on the unit circle would satisfy $\lvert x-p\rvert=1$, which no root does, so $\Phi_2$ and $\Phi_6$ belong to the refined renewal laws, not to the bare cubic. Equal total and equal pulse count do not fix the alternating read: after a common lag-1 refinement, refining lag 2 or lag 3 gives sign reads $-p-1$ and $p+3$, that is $(-2,4)$ for $p=1$ and $(-3,5)$ for $p=2$. The last line is the integer step and its undo. A reciprocal launch at $z=w>1$ cannot reach unit total with a nonempty train of strictly delayed positive pulses. GA reading: the sign read $T(-1)$ and the sixth-turn read $T(\zeta_6)$ are readers in chart P. Delaying a whole tape negates the first and turns the second by $60^\circ$; that is a rotor on the read, not on the tape.

Status: proved for $p=1,2$; the tests check both sign reads and the step's undo.

```sh
cargo test --locked --offline --features experimental --example joining_return super_ratio
```

[All mathematical identities](README.md)
