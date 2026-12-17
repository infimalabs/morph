# Ladders and folded laws

[exact interpolation]: clocks.md#exact-interpolation

## [Read stretch invariants with the neutral tick](../readouts.md#stretch-invariants-at-zero-charge)

$$\begin{aligned}
I_1&=\lambda^2+2/\lambda,\quad I_2=2\lambda+\lambda^{-2}, &N_0(\lambda)&=I_2/3,\quad N_0(1/\lambda)=I_1/3,\\
\sigma/\mu&=\frac{C_1(\lambda^2-\lambda^{-1})+C_2(\lambda-\lambda^{-2})}{C_1+C_2}, &W(\lambda)-W(1/\lambda)&=(C_1-C_2)(\lambda-\lambda^{-1})(\lambda+\lambda^{-1}-2).
\end{aligned}$$

Status: proved for incompressible uniaxial stretch $\lambda>0$ in the [Mooney](https://doi.org/10.1063/1.1712836) model with $C_1+C_2>0$; the replay checks the neutral tick, pure endpoints and equal coefficients.

```sh
cargo test --locked --offline --features experimental --example harmonic_read strain::
```

## [Balance the dual plastic laws into the E_n ladder](../ladder/star.md#balance-the-dual-pair-rotation-unity-salem)

$$\begin{aligned}
x^{n-2}(x^3-x-1)+(x^3+x^2-1)&=(x-1)E_n(x), &E_n(x)&=x^nE_n(1/x),\\
C_{E_7}^{9}=C_{E_8}^{15}&=-I, &E_{10}&=x^{10}+x^9-x^7-x^6-x^5-x^4-x^3+x+1,\\
u=\Big(\frac{x-1}{x+1}\Big)^2&=\frac{y-2}{y+2}, &E_n(1)&=9-n.
\end{aligned}$$

Status: cited for the [Gross–Hironaka–McMullen](https://people.math.harvard.edu/~ctm/papers/home/text/papers/en/en.pdf) blend at $n\ge3$; the replay checks reciprocity through rank 15, the finite half-turns and the coefficients at rank 10.

```sh
cargo test --locked --offline --features experimental --example pump_entry -- the_blend_of_the_dual finite_rungs_rotate the_cartan_determinant
```

## [Step a law one rung up or down](../recurrences/separation.md#did-the-observed-motion-come-from-the-lower-or-higher-delay)

$$\begin{aligned}
E_{n+1}&=xE_n-R, &R-F&=x(x+1),\quad \operatorname{Res}(R,E_n)=\operatorname{Res}(E_n,E_{n+1})=\pm1,\\
E_{n+1}(E)s&=-R(E)s\ \text{when}\ E_n(E)s=0, &E_{n+1}(E)s=0&\iff E\,E_n(E)s=R(E)s,\ \text{a new rung when}\ E_n(E)s\ne0,\\
\big|E_k(E)(s+\epsilon)-E_k(E)s\big|&\le b\lVert E_k\rVert_1\ \ (\lvert\epsilon_t\rvert\le b), &\lVert E_9\rVert_1&=8,\quad\lVert E_{10}\rVert_1=9,\\
x^5-x^4-1&=F\,\Phi_6, &\det\big(s_{i+j}\big)_{i,j<k}\ne0&\Rightarrow\ \text{every law fitting the window has order}\ge k.
\end{aligned}$$

Use the [marked-state test](../ladder/star.md#one-rung-up-or-down-which-way-does-a-state-point) for admission. A [residual within tolerance](../recurrences/separation.md#does-an-unused-word-favour-the-neighbouring-rung) certifies nothing; a vanishing [Hankel minor](../recurrences/rulers.md#the-hankel-volume) never licenses [shortening a forecast](../sensing/fits.md#when-can-a-sensor-shorten-its-forecast).

Status: proved for adjacent ranks $n,n+1$ with $n\ge3$; the replay checks the recurrence and coprimality for $3\le n\le60$ and both residual bounds at ranks 9 and 10.

```sh
cargo test --locked --offline --features experimental --example pump_entry -- adjacent_rank_gcd neighbour_trial_tolerance
```

## [Read the regime from the lattice the blend keeps](../ladder/star.md#why-three-regimes-the-lattice-the-blend-keeps)

$$\begin{aligned}
C^nv&=-\textstyle\sum_{i<n}e_iC^iv, &\det[v,Cv,\dots,C^{n-1}v]&=\pm1,\\
\langle x^i,x^j\rangle&=(C^iv,C^jv)_A=c_{|i-j|}, &\det\big(c_{|i-j|}\big)&=\det A=E_n(1)=9-n,\\
\Lambda_{E_n}&\cong\mathrm{II}_{9,1}\oplus A_{n-10}\ (n\ge10), &9-n&=-\det A_{n-10}.
\end{aligned}$$

Status: proved for the form split at every $n\ge10$, not a split of the tick; the replay checks the tails at ranks 11–24 and the unimodular orbit basis only at ranks 3–15.

```sh
cargo test --locked --offline --features experimental --example pump_entry -- the_blend_is_the_weyl every_salem_rung_splits_off
```

## [Close the dual pump laws into one trace cubic](../pump.md#close-the-dual-pair-on-the-sphere)

$$\begin{aligned}
R_q(x)&=-x^3F_q(1/x), &F_q(x)R_q(x)&=x^3\,T_q(x+1/x),\\
T_q(y)&=y^3+qy^2-(q+3)y-(q^2+2q+2), &[X:Z]&\mapsto[2X^3+Z^3:3X^2Z-qZ^3]\ \text{fixes}\ [1:0].
\end{aligned}$$

Status: proved for all charges and $x\ne0$ in the trace substitution; [exact interpolation] decides the product and the fixed point in $q$ and $x$; the replay checks integer charges $-6$ through $6$ for the cubic and $-3$ through $3$ for the fixed point at infinity.

```sh
cargo test --locked --offline --features experimental --example pump_entry -- forward_and_reciprocal_laws_close the_tick_marks_infinity
```

## [Fold a cubic with its reversal](../pump/unified.md#fold-a-law-and-its-reversal-into-a-trace-cubic)

$$\begin{aligned}
L_{a,b}(x)&=x^3+ax^2+bx-1, &x^3L_{a,b}(1/x)&=-L_{-b,-a}(x),\\
L_{a,b}(x)L_{-b,-a}(x)&=x^3\,T(x+1/x), &T(y)&=y^3+(a-b)y^2+(-ab-a+b-3)y-\big((a+1)^2+(1-b)^2\big),\\
T(2)&=-(a+b)^2, &T'(2)&=(a+3)(3-b),\quad T(-2)=-(a-b-2)^2,\\
L_{a,-a}(x)&=(x-1)\big(x^2+(a+1)x+1\big), &T&=(y-2)(y+a+1)^2\ \text{at}\ b=-a.
\end{aligned}$$

Status: proved for all real $a,b$ and $x\ne0$; [exact interpolation] decides every line in $a$, $b$ and $x$ or $y$; the replay checks reversal, both endpoint values and the slope at 2 for integers $-6\le a,b\le6$.

```sh
cargo test --locked --offline --features experimental --lib identities_hold_exactly_at_whole_coefficients
```

## [Read a folded history from six top coefficients](../pump/unified.md#which-reader-keeps-a-folded-history)

$$\begin{aligned}
&s_{n+1}=ys_n-s_{n-1}\ \text{over}\ \mathbb Z[y]/T, &T&=y^3+Ay^2+By+C,\\
&A=a-b,\quad B=-ab-a+b-3, &C&=-(a+1)^2-(1-b)^2,\\
&s_n=s_{n,0}+s_{n,1}\,y+s_{n,2}\,y^2, &c_n&=s_{n,2},\\
&m_0=c_n,\quad m_1=c_{n-1}+c_{n+1}, &m_2&=c_{n-2}+2c_n+c_{n+2},\\
&m=(m_0,m_1,m_2), &s_n&=(m_2+Am_1+Bm_0)+(m_1+Am_0)\,y+m_0\,y^2,\\
&G_{ij}=\operatorname{tr}(y^{i+j}),\quad 0\le i,j\le2, &\det G&=\operatorname{disc}T=(a+b)^2\operatorname{disc}L_{a,b},\\
&\operatorname{disc}T=-23\ \text{at}\ (0,-1), &y(3-5y+y^2)&\equiv-6(3-5y+y^2)\pmod{23}.
\end{aligned}$$

The measurement $c_n$ is the top coefficient of the slot $s_n$ on the power basis $(1,y,y^2)$. The six reads $c_{n-2},\dots,c_{n+3}$ give $m$ at the two centers $n$ and $n+1$, hence both slots $s_n$ and $s_{n+1}$. $G$ is the Gram matrix of the trace pairing $(u,v)\mapsto\operatorname{tr}_{\mathbb Z[y]/T}(uv)$ on that basis: the same centered sums of the reads $\operatorname{tr}(s_k)$ give $G\,(s_{n,0},s_{n,1},s_{n,2})^{\mathsf T}$ at each center.

Status: proved for all whole $a,b$; the replay checks recovery of both slots from six top-coefficient reads, the sextic, and the trace Gram determinant for integers $-6\le a,b\le6$, including the 13 laws whose $T$ has a repeated root, an exactly invisible state at $(-4,4)$ and two invisible directions modulo 23 at plastic.

```sh
cargo test --locked --offline --features experimental --lib folded_history
```

## [Read the cubic through its Hessian](../pump/unified.md#the-hessian-one-hidden-turn-of-the-rests)

$$\begin{aligned}
H_{a,b}(x)&=(a^2-3b)x^2+(9+ab)x+(b^2+3a), &4L'^2-6LL''&=4H,\quad x^2H_{a,b}(1/x)=H_{-b,-a}(x),\\
H(r)&=L'(r)^2\ \text{at}\ L(r)=0, &H(1)&=P^2-PQ+Q^2,\quad P=a+3,\ Q=3-b,\\
(1+x)^3L_{a,b}\!\left(\tfrac{-1}{1+x}\right)&=-L_{a,b}(x)\iff a-b=3, &H&=(a^2-3a+9)(x^2+x+1)\ \text{at}\ a-b=3,\\
\Lambda_{a,b}(x)&=x-\frac{3L}{L'+2\sqrt H}, &\Lambda_{-b,-a}(1/x)&=1/\Lambda_{a,b}(x)\ \text{for}\ x>0,\\
\Lambda(1)&=\left(\frac{2Q-P+2r}{P+Q+r}\right)^2,\quad r=\sqrt{P^2-PQ+Q^2}, &H(1)&=T'(2)-T(2).
\end{aligned}$$

The mirror requires both ticks to be defined and the landing nonzero. The displayed unity square requires $P+Q+r\ne0$; its finite boost uses $\ln|s|$ for the signed square root $s$. The integer-triangle criterion applies to positive rational $P,Q$ after clearing denominators.

Status: proved wherever the displayed real expressions are defined; [exact interpolation] checks every line. For $x>0$ the nonnegative root $w=\sqrt H$ becomes $w/x$ under reversal, swapping the tick numerator and denominator up to scale. The unity square follows modulo $r^2-P^2+PQ-Q^2$; the replay checks the radicand for integers $|a|,|b|\le6$, $|x|\le4$.

```sh
cargo test --locked --offline --features experimental --lib -- hessian_is_the_ laguerre_tick_is_its_own_mirror unity_square_is_scale_invariant
```

## [Grow golden into plastic and plastic into the Coxeter rungs](../ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics)

$$\begin{aligned}
(x-1)\,C_{a,b,r}(x)&=x^{r+2}P_{a,b}(x)-x^{a+b}P_{a,b}(1/x), &(x-1)P_{a,b}(x)&=x^bM_{a+1}(x)+1+x+\dots+x^{a-1},\\
(x-1)^2P_{a,b}(x)&=x^{a+b+2}-2x^{a+b+1}+x^a+x^b-1, &(x-1)(x^3-x-1)&=x^2(x^2-x-1)+1.
\end{aligned}$$

For $F=x^3-x-1$, $F(\rho)=0$ and $R=x^3+x^2-1$, the identity $x^4-R=(x-1)F$ gives $R(\rho)=\rho^4$. This fixes both the [exact value on every rung](../plastic/reflections.md#every-catalogued-plastic-identity-read-on-the-ladder), $E_n(\rho)=\rho^8$, and the [asymptotic gap](../ladder/growth.md), $\rho-\lambda_n\sim\rho^{6-n}/(3\rho^2-1)$.

Status: proved for all positive integer arm lengths; [exact interpolation] decides $(x-1)(x^3-x-1)=x^2(x^2-x-1)+1$ and $x^4-R=(x-1)F$, and decides both short-arm lines and the reversal $(x-1)^2x^{a+b}P_{a,b}(1/x)=1-2x+x^2(x^a+x^b-x^{a+b})$ with $x^a,x^b$ free. Both sides of the blend times $(x-1)^2$ are then affine in each of $x^a$, $x^b$, $x^r$: the right side by these lines, $C$ by the leaf recursion with modes $1$ and $x^n$ on each arm. Two consecutive lengths per arm fix both sides, so the corners $a,b,r\in\{1,2\}$ decide every star. Swapping the two short arms relabels the star and $P_{a,b}=P_{b,a}$, so the $(2,1)$ corners follow from $(1,2)$; the replay checks the rest among the star blend for seven arm pairs through $r=20$.

```sh
cargo test --locked --offline --features experimental --example pump_entry every_three_armed_star_blends
```

## [Recover repeated launches from a second run at doubled transit](../plastic/modes.md#the-step-as-a-screw-about-the-growth-pole)

$$\begin{aligned}
S&=z^2+z^3,\quad L=z+z^5, &U&=SA+LB,\quad W=S(z^2)A+L(z^2)B,\\
\Delta A&=L(z^2)\,U-L\,W,\quad \Delta B=S\,W-S(z^2)\,U, &\Delta&=S\,L(z^2)-L\,S(z^2)=z^4(1-z^3-z^5-z^7+z^8+z^9).
\end{aligned}$$

This is Cramer's rule for a $2\times2$ convolution matrix over $\mathbb Z[z]$. GA reading: the rows $r_1=Se_1+Le_2$ and $r_2=S(z^2)e_1+L(z^2)e_2$ satisfy $r_1\wedge r_2=\Delta\,e_1\wedge e_2$. Since $\Delta\ne0$, a realizable record pair has a unique pair of finite launch trains. Not every input is realizable: for example, $U=0$ forces both nonnegative trains to be empty, so $W\ne0$ is impossible. In general, divide both numerators by $\Delta$ and require exact polynomial quotients with nonnegative coefficients. The unit constant of $\Delta/z^4$ gives integral causal division after removing the delay; it does not guarantee finite quotients. A fit does not establish that the launches repeated. Equal transit speeds give proportional rows, as does delaying an otherwise identical receiver.

Status: proved for every record pair; the tests check $\Delta$, a fit, a refusal and the routed box.

```sh
cargo test --locked --offline --features experimental --example frame_rulers two_speed
```

## Where each identity sits on the ladder

The [star ladder](../ladder/star.md) has three levels. Level 1 is the $k$-nacci laws $M_k=x^k-x^{k-1}-\dots-1$, with golden at $k=2$. Level 2 is the short-arm laws $P_{a,b}$, with plastic at $(1,2)$. Level 3 is the Coxeter rungs $C_{a,b,c}$, among them $E_n$. A **rung** is a law at one of these levels. A **closure** is one of three things: the reversal $x\mapsto1/x$, the unit factor $x-1$, or a cyclotomic turn. A **ceiling** is a Pisot root that a level climbs toward. "None" means the entry is not a polynomial law, or no level holds it; nothing below is forced to fit.

| Entry | Level | Role | Reading |
|---|---|---|---|
| [Turn addition and subtraction into powers](../recurrences/steps.md#when-addition-or-subtraction-is-a-shift) | 1 (golden $M_2$), 2 (plastic $P_{1,2}$) | ceiling; rung; closure | $\phi$ caps every $P_{1,b}$ and $\rho$ caps the $E_n$ rungs. $\rho-1=\rho^{-4}$ adds a sixth turn: $x^5-x^4-1=(x^3-x-1)\Phi_6$, read on a history as the shift $p_{j+1}-p_j=p_{j-4}$. |
| [Cut a whole into powers](../partitions.md#what-golden-and-plastic-contribute) | 1, 2 | ceiling; closure | $t^2+t^3=1$ is plastic's law. $t+t^5=1$ carries $\Phi_6$, and $t^3+t^4+t^5=1$ carries a quarter turn: $x^5-x^2-x-1=(x^3-x-1)\Phi_4$. |
| [Match a pulse read and its derivatives](../recurrences/register.md#the-least-linear-state-for-those-reads) | 2 (plastic reciprocal factor) | closure | A repeated factor \(D^m\) records \(m\) weighting reads; it is not another short-arm rung. |
| [Read a reciprocal station](../recurrences/steps.md#one-step-its-reverse-and-its-stride) | 2 (charge 1; supergolden); none (supersilver) | closure; ceiling | $R_q$ is the reversal of $F_q$. Supergolden's $x^3-x^2-1$ is the growing core of $P_{1,3}$, the ceiling of the Coxeter rungs with arms $(1,3,c)$. Supersilver does not fit: its law is $-1$ at $2$, while every $M_k$ is $1$ there and $(x-1)^2P_{a,b}=x^{a+b+1}(x-2)+x^a+x^b-1>0$ for $x\ge2$. So no level reaches its root. |
| [Newton step](../pump.md#drive-the-state-price-entry-before-settling), [mirror tick](../pump.md#drive-supergolden-and-supersilver), [two resets](../pump.md#drive-supergolden-and-supersilver), [shared landing](../pump.md#can-the-next-reading-recover-a-missing-family-label), [multiply landings](../pump.md#when-do-the-two-pumps-cancel), [two moving ticks](../pump.md#can-opposite-families-return-a-moving-state-to-unity), [possible starts](../pump.md#retain-history-or-give-up-undo), [change of origin](../pump.md#can-different-initial-conditions-make-the-two-paths-agree), [lock windows](../../research/phase/pump/starts.md#where-do-the-windows-go-near-zero-charge) | none | none | Nonlinear held maps and their preimages. A rest can be a ceiling at charge 1, but the maps are not ladder laws. |
| [Balance two residuals](../pump.md#can-two-simple-laws-balance-at-a-repeated-root) | none (the Coxeter blend at $n=2$) | closure | At charge 1, $F+R=(x-1)(2x^2+3x+2)$ is the $E_n$ blend at delay zero, $n=2$. It is not monic, so it is not a Coxeter law. At $q=2$ the closures are $x-1$ and $\Phi_2^2$. |
| [Advance, undo or double a cubic clock](../recurrences/steps.md#one-step-its-reverse-and-its-stride) | 2 at the short-arm points | closure | The companion of $x^3+ax^2+bx-1$ has traces $-a,b$; plastic is $(a,b)=(0,-1)$. Undoing reverses the law and swaps the traces. Generic $(a,b)$ is on no level. |
| [Forward switches](clocks.md#undo-either-tick-using-only-forward-switches) and [stationary area](frames.md#read-the-open-tree-from-a-stationary-area) | 1 (golden), 2 (plastic) | closure; rung | The switched block has law $(x-1)\Phi_4$. The stationary area reads the shares of $P_{1,2}$ without a golden tick. |
| [Separate a golden history from a plastic one](../recurrences/separation.md#when-one-law-can-read-through-another) | 1 and 2 together | ceiling | $(E-1)F-E^2G=1$ is the ceiling identity $(x-1)P_{1,2}=x^2M_2+1$. For every $b$, $(x-1)P_{1,b}-x^bM_2=1$, so golden splits integrally from every short-arm law with a one-node arm. |
| [Sum a plastic history from its boundaries](../recurrences/totals.md#sum-a-history-from-two-boundary-states) | 2 | rung; closure | The plain sum telescopes by $(E-1)E^4=I$ on plastic histories, the $\Phi_6$ quintic. The alternating sum uses $E+1=E^3$, plastic's own law. |
| [Compose odds or swap the two shares](../../research/identities/numbers.md#compose-odds-or-swap-the-two-shares) | none | closure | The reversal $x\mapsto1/x$ acts as $P\mapsto1-P$ and $M\mapsto-M$. $M=(x-1)/(x+1)$ is the chart the $E_n$ entry squares into $u$; it carries no law. |
| [Conserve whole units at rounded boundaries](../partitions.md#divide-once-round-the-boundaries) | none | none | Rounding and allocation; no law. |
| [Read skin or bulk from the same disk cut](../readouts.md#shell-projected-disk-skin-and-bulk) | none | none | Geometry of a cut; no law. |
| [Change a curved cut without changing the inherited shares](../../research/recursive/conditioning.md#change-the-shape-without-changing-the-shares) | none | none | Golden and plastic set two independent shares; the local operator reconditions the parent CDF. |
| [Recover an oriented phase](../readouts.md#oriented-harmonic-versus-summed-moments) | none | closure | $D_n(z)=z^n+z^{-n}$ is the reversal fold the Salem certificates use. Traces $-1,0,1$ give the third, quarter and sixth turns. |
| [Find the modes missed by path pickups](../ladder/observation.md#standing-modes-on-a-uniform-open-path) | none | none | The gcd determines which adjacency modes vanish at every pickup; it is not a Coxeter return period. |
| [Read one fixed binary qubit port](../readouts.md#how-much-can-one-binary-port-distinguish) | none | none | Pauli conjugation preserves contrast; the hub observation is not a Coxeter lap. |
| [Read stretch invariants with the neutral tick](../readouts.md#stretch-invariants-at-zero-charge) | none | none | Invariants of a strain, read with the nonlinear tick. |
| [Balance the dual plastic laws into the $E_n$ ladder](../ladder/star.md#balance-the-dual-pair-rotation-unity-salem) | 3 ($C_{1,2,n-4}$) | rung; closure; ceiling | At rank 7, $C^9=-I$; at rank 8, $C^{15}=-I$. These are laps at fixed rank. Adding a node changes the law by $E_{n+1}=xE_n-R$, with $R=x^3+x^2-1$. The [readout card](../ladder/star.md#readout-card-rotate-lock-or-grow) reads each rung from $E_n(1)=9-n$; the expanding roots at higher ranks approach plastic. |
| [Step a law one rung up or down](../recurrences/separation.md#did-the-observed-motion-come-from-the-lower-or-higher-delay) | 3 ($E_n$, $E_{n+1}$) | rung; closure | GA reading: the update shifts the stencil one slot and subtracts the same cubic. It is not a rotor carrying a state between two lattices; the marked lattice changes rank. The step down is the $\Phi_6$ closure of the first row of this table. |
| [Read the regime from the lattice the blend keeps](../ladder/star.md#why-three-regimes-the-lattice-the-blend-keeps) | 3 | closure | The value at the unit is $\det A$; the [readout card](../ladder/star.md#readout-card-rotate-lock-or-grow) reads its sign. |
| [Close the dual pump laws into one trace cubic](../pump.md#close-the-dual-pair-on-the-sphere) | 1 or 2 for the indicated factors, not for the fold | closure | $F_qR_q=x^3T_q(x+1/x)$ folds a law and its reversal; it does not assign $T_q$ a ladder level. At $q=1$, $F_1=P_{1,2}$ is plastic. At $q=2$, $F_2=(x+1)M_2$ contains golden. At $q=-1$, $R_{-1}=x^3-x^2-1$ is supergolden's law and $P_{1,3}=(x+1)R_{-1}$. These [coefficient identities](../../../src/experimental/star.rs) classify factors at those charges, not all charges. |
| [Fold a cubic with its reversal](../pump/unified.md#fold-a-law-and-its-reversal-into-a-trace-cubic) | 1, 2 at the short-arm points | closure | The short-arm cores sit at $(0,-1)$ plastic, $(-1,0)$ supergolden, $(0,-2)$ golden times $x+1$, and $(-1,-1)$ tribonacci, which is also $M_3$. Reversal sends $(a,b)$ to $(-b,-a)$, and $L_{a,-a}$ carries the unit. |
| [Read the cubic through its Hessian](../pump/unified.md#the-hessian-one-hidden-turn-of-the-rests) | none | closure | At $a-b=3$ the third turn $x\mapsto-1/(1+x)$ permutes the rests. The Hessian is a covariant, not a ladder law. |
| [Grow golden into plastic and plastic into the Coxeter rungs](../ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics) | 1, 2, 3 | all three | The defining identities. $x^4-R=(x-1)F$ is reversal and unit at once. |
| [Recover repeated launches at doubled transit](../plastic/modes.md#the-step-as-a-screw-about-the-growth-pole) | 2 (plastic pulse words) | none | $S$ and $L$ are the two words that sum to one at $t=1/\rho$, by $t^2+t^3=t+t^5=1$. $\Delta$ is the determinant of a measurement pair, not a ladder law. |
| [Find where a star first stretches](../ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics) | 3 | rung; ceiling | The floor $1/p+1/q+1/s=1$ marks the three affine rungs. Past it each family is Salem and climbs toward the root of $P_{a,b}$. A shared growing factor at ranks 9 and 13 is one stretch on two lattices. Every finite star stays below the ceiling 2. |
| [Tune a weighted star to its parabolic threshold](../../atlas/harm.md#tune-the-transition-at-fixed-rank) | 3 at the native $g=1$ | closure | Common real hub coupling tunes the unit pair at fixed rank; it is not a new integer rung. |
| [Bound the count error of a refined word](../../proofs/frame/patterns.md#which-count-survives-a-local-refinement) | 1 (golden), 2 (plastic, supergolden); none (supersilver, quartic, sextic) | ceiling; closure | All non-Perron modes contract in the listed golden, plastic, supergolden, supersilver and quartic substitutions. The quintic has the same Pisot growth as plastic but an additional $\Phi_6$ factor: its noncancelling prefix cycle gives logarithmic drift. |
| [Read a star's determinant as its triangle's area](../ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics) | 3 | rung; ceiling | The signed angle excess distinguishes the regimes: positive for the finite stars, zero at the three Euclidean triangles, negative above. For hyperbolic $(2,3,r)$ triangles, $r\ge7$, the unreduced growth denominator is $E_{r+3}$; the growth rates approach plastic. |
| [Read a refined point set's diffraction](../../proofs/frame/patterns.md#which-fourier-probes-distinguish-golden-and-plastic-point-sets) | 1 (golden), 2 (plastic, supergolden); none (supersilver) | none | The windows and modules come from Pisot laws, but a Fourier transform is not a ladder law. Any two of these rulers share the module $\mathbb Z$. |
| [Refine a plastic pulse without changing its total](../recurrences/register.md) | 2 (plastic) | closure | The cofactors $\Phi_6$ and $\Phi_4$ are the closures in the first two rows; the $(1,6,10)$ law adds $\Phi_2\Phi_{10}$. The register keeps one reduction per closure. |
| [Refine a super-ratio pulse without changing its total](../recurrences/steps.md#refine-a-super-ratio-pulse-without-changing-its-total) | 2 (supergolden); none (supersilver) | closure | Each refined renewal law adds $\Phi_2$, and lag 3 adds $\Phi_6$; neither divides the bare cubic. |
| [Build a tree on a prescribed hub law](../ladder/higher-degree.md#which-cubic-units-are-stretches) | none | closure | The degree-$d$ law lifts to $x^dg(x+2+1/x)$; its roots come in reciprocal pairs, not necessarily in distinct irreducible factors. A level tree need not be a three-arm star. |
| [Separate the tree certificate from the level-tree obstruction](../ladder/higher-degree.md#which-nonreciprocal-quartic-units-are-stretches) | none | closure | $(17,49,15)$ has a 638-node tree but no level tree. The separate census at traces 17 and 18 certifies 283 of 286 quartics (281 direct, two by branch menus); $(17,24,10)$, $(18,46,17)$ and $(18,52,17)$ remain open. |
| [Tell a finite tree from its class matrix](../ladder/quartic-obstructions.md#the-class-matrix-determinant) | none | none | A class matrix on all nodes belongs to a finite tree exactly when $\det(I-uB+u^2(D_B-I))$ is $1-u^2$ or $1-u$. Hub classes alone are within its reach only when the connectors fall into classes too. |
| [Multiply the moving frame as split octonions](../../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes) | 2 (plastic as a paired step), 1 (padded golden) | none | The steps act through $\mathrm{SL}_3$ inside split $G_2$; the product carries no ladder law. A cell's volume gain is a reading of the step, not a new rung. |

Status: proved; `the_identity_catalog_reads_on_the_ladder` checks the $\Phi_4$ and $\Phi_6$ factorizations, the delay-zero blend, the values at $2$ that keep supersilver off the ladder for arms up to $20$, and $(x-1)P_{1,b}-x^bM_2=1$ for $b\le30$ with a window determinant $\pm1$ for $b\le12$. The quartic count is cited from the linked census, not checked here.

```sh
cargo test --locked --offline --features experimental --lib the_identity_catalog_reads_on_the_ladder
```

[All mathematical identities](README.md)
