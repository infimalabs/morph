# A starting value is not a convergence promise

At fixed charge $q=\sqrt[3]{2}$, starting the pump at zero never reaches a rest. It moves to $-1/q$ and then **exactly back to zero**. This is not a timeout or a floating-point artifact. In the scaled coordinate $t=qx$, the tick is $(t^3+1)/(3t^2/2-1)$. Its two steps from zero are rational: $0\to-1\to0$.

**Inverse check.** To land at zero one must solve $t^3+1=0$, giving just −1 over the reals. To land at −1 one must solve $t^2(t+3/2)=0$. The two distinct predecessors are zero and −3/2, neither a pole. Thus the extra start $x=-3/(2q)$ joins the loop in one tick. This enumerates all *one-step* real preimages of the loop and verifies them forward. It is not an enumeration of its whole basin and does not select a unique prior state without a branch label.

## Where do the windows go near zero charge?

**Toward zero, each about 3/2 times closer than the last, and ever thinner.** Write $F_q(x)=x^3+bx-1$ at [drive](../../../math/pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q=-b$ and $N_q(x)=(2x^3+1)/(3x^2-q)$. The tick's derivative $6xF_q/F_q'^2$ vanishes only at the three rests and at the inflection zero. Every attracting cycle captures one of these points, so a cycle that is not a rest needs the orbit of zero. That one orbit decides whether a charge has a window in which an open set of starts never approaches a rest.

- **None at or below zero.** For $q<0$, zero lands at $-1/q>0$. There the cubic is increasing and convex, so the pump falls monotonically to the positive rest. At $q=0$, zero is a pole. These charges have no attracting cycle other than the rests, for complex starts too.
- **A cascade toward zero.** Take $0<q<3/\sqrt[3]4$, where the only real rest is positive. Left of the pole $-\sqrt{q/3}$ the tick is an increasing bijection onto the line with $N_q(x)>x$, so each reading has one predecessor there. Let $b_m(q)$ be the $m$-th such predecessor of $-2^{-1/3}$, the only real point that lands on zero. Zero returns after $n$ ticks along this branch exactly when $-1/q=b_{n-2}(q)$. Call that charge $q_n$; $q_2=\sqrt[3]2$. Since $N_q(x)=\tfrac23x\,(1+1/(2x^3))/(1-q/(3x^2))$, each backward step multiplies by $3/2$ times a factor within $O(q/b^2+1/|b|^3)$ of 1. Because $|b_k|$ grows geometrically, $(2/3)^m|b_m(q)|$ converges uniformly near zero to a continuous $K(q)$. Hence $q_n\to0$, $q_{n-1}/q_n\to3/2$ and $q_n(3/2)^n\to9/(4K)=2.2107500$, with $K=K(0)=1.0177541735$. The ratio $3/2$ undoes the far-field contraction: far out the tick is $2x/3+O(1/x)$.

| $n$ | $q_n$ | $q_{n-1}/q_n$ | $q_n(3/2)^n$ |
|---|---|---|---|
| 2 | 1.259921050 | | 2.834822 |
| 3 | 0.765955195 | 1.644902 | 2.585099 |
| 4 | 0.481413938 | 1.591053 | 2.437158 |
| 6 | 0.201928044 | 1.533486 | 2.300087 |
| 9 | 0.058148308 | 1.508653 | 2.235416 |
| 12 | 0.017094154 | 1.502452 | 2.217904 |

At $q_n$ the cycle through zero is superattracting, so an attracting cycle persists on an open interval of charges. Its multiplier contains the derivative near zero, about $-6x/q^2$; the far field contributes about $q$. A charge offset $\Delta q$ moves the return by about $\Delta q/q$. So the multiplier is of order $\Delta q/q^2$, and the windows shrink like $q_n^2$. Scanning outward from $q_n$ in binary64 with 6000 ticks, zero first rests at $-0.00619q_n^2$ and $+0.04009q_n^2$ for $n=3$, and at $-0.00862q_n^2$ and $+0.06823q_n^2$ for $n=9$.

Rational interval arithmetic certifies one charge per window for $n=3$ to $12$: 383/500, 481/1000, 31/100, 101/500, 133/1000, 11/125, 1163/20000, 1931/50000, 321/12500 and 8547/500000. Endpoints lie on a grid of $2^{-20}$ and are rounded outward. In each, $n$ ticks carry the interval of half-width $1/100$ around zero ($1/1000$ from $n=9$) strictly inside itself. The intermediate intervals contain no pole and no rest. Between poles the cubic is monotone, and the tick's derivative changes sign only at the inflection, so ends and inflection bound each image. Starts in these intervals never approach a rest. At 31/100 this agrees with the binary64 period 10 above: the interval returns every 5 ticks without fixing a point.

**Every odd degree.** The same cascade holds for $f=x^n-qx-1$ at every odd $n\ge3$, with tick $N(x)=((n-1)x^n+1)/(nx^{n-1}-q)$. For nonnegative charge below the fold, zero's only real preimage is $-h$, where $h=(n-1)^{-1/n}$: the numerator vanishes at $-h$ and the denominator does not. At even $n$ the numerator has no real root. Left of the negative pole $-(q/n)^{1/(n-1)}$, $f<0$, $f'>0$ and $f''<0$. So the tick there is an increasing bijection onto the line with $N(x)>x$, and each reading has one predecessor on that branch. Write $B_0=h$ and $G_q(B_{j+1})=B_j$, where $G_q(B)=-N(-B)=((n-1)B^n-1)/(nB^{n-1}-q)$. With $L=n/(n-1)$ the backward factor is $B_{j+1}/B_j=L(1+O(q/B_{j+1}^{n-1}+B_{j+1}^{-n}))$ far from zero. The defect $D_q(B)=B/L-G_q(B)=(1-qB/L)/(nB^{n-1}-q)$ gives the exact telescope:

$$L^{-j-1}B_{j+1}-L^{-j}B_j=L^{-j}D_q(B_{j+1}),\qquad K_n(q)=\lim_{m\to\infty}L^{-m}B_m=h+\sum_{j\ge0}L^{-j}D_q(B_{j+1}).$$

For $0\le q\le(n-1)^{1/n}$ the denominator is at least $nh^{n-1}-q>0$ on $B\ge h$, and $D_q\to0$ uniformly as $B\to\infty$. The geometric series therefore converges uniformly, and $K_n$ is continuous. At $q=0$, $B_j\ge L^jh$ bounds the tail after $M$ steps by $L^{-nM}/\big(nh^{n-1}L^{n-1}(1-L^{-n})\big)$. Zero returns after $k$ ticks when $s_{k-2}=1$, where $s_j=qB_j$. In these coordinates $G_{u}(s_{j+1})=s_j$ with $u=q^n$ and $G_u(s)=((n-1)s^n-u)/(ns^{n-1}-u)$, which decreases in $u$ for $s\le1$. Every crossing is therefore upward, and each $q_k$ is unique on $0<q\le(n-1)^{1/n}$. Hence $q_{k-1}/q_k\to n/(n-1)$ and $q_kL^k\to L^2/K_n(0)$; at $n=3$ this is the cascade above. The argument spaces the window **centers** along this one itinerary. It does not census other windows, and it does not prove that widths scale like $q_k^2$ for $n\ge5$.

| $n$ | $K_n(0)$ | $L^2/K_n$ | $k$ | $q_k$ | $q_{k-1}/q_k$ | $q_kL^k$ |
|---|---|---|---|---|---|---|
| 5 | 0.9424590925 | 1.6578969 | 6 | 0.4625694821 | 1.276070 | 1.7645625 |
| | | | 9 | 0.2289679831 | 1.260216 | 1.7059444 |
| | | | 13 | 0.0921533174 | 1.253621 | 1.6762591 |
| 7 | 0.9357345370 | 1.4545911 | 6 | 0.6178657574 | 1.187067 | 1.5580266 |
| | | | 9 | 0.3772651529 | 1.175895 | 1.5106637 |
| | | | 13 | 0.1997858084 | 1.170722 | 1.4820843 |

The table uses binary64 bisection. Rounding 32 inverse steps outward on a $2^{-100}$ grid and adding the tail bound encloses each limit in an interval narrower than $10^{-15}$. Rounded to twelve decimal places, the limits are $K_3\approx1.017754173538$, $K_5\approx0.942459092508$ and $K_7\approx0.935734537004$. `cargo run --locked --features experimental --example pump_entry -- --locks` prints the full rows, and `odd_degree_window_centers_approach_zero_by_n_over_n_minus_one` checks $K_5$, $K_7$ and the falling ratios.

### Does a rational quintic charge still trap nearby starts?

Yes. This strengthens the exact center \(q=4^{1/5}\), known from \(0\mapsto-1/q\mapsto0\) for the quintic, to an interval away from that single charge. For \(f(x)=x^5-qx-1\) use the Newton step
\[
N_q(x)=\frac{4x^5+1}{5x^4-q},\qquad N_q'(x)=\frac{20x^3 f(x)}{(5x^4-q)^2}.
\]
For every \(q\in[1.3199,1.3201]\), take \(I=[-0.05,0.05]\) and \(J=[-0.758,-0.757]\). The following decimals are exact rationals. Write \(d=5x^4-q\) and \(a=4x^5+1\).

| Starting box | Bounds on \(d\) | Bounds on \(a\) | Bound on \(a/d\) |
|---|---|---|---|
| \(I\) | \([-1.3202,-1.3198]\) | \([0.999998,1.000002]\) | strictly inside \(J\) |
| \(J\) | \([0.3199,0.3351]\) | \([-0.004,0.008]\) | strictly inside \((-0.026,0.026)\subset I\) |

For \(I\), use \(0\le x^4\le0.05^4\) and \(|x^5|\le0.05^5\); the ratios are strict because \(1.000002<0.758\cdot1.3198\) and \(0.999998>0.757\cdot1.3202\). For \(J\), evaluating the endpoint powers gives \(0.328<x^4<0.331\) and \(-0.251<x^5<-0.248\). The quotient bound follows from \(0.008<0.026\cdot0.3199\).

On \(I\), \(|f|\le1+1.3201\cdot0.05+0.05^5<1.067\). On \(J\), \(0.999<-qx<1.001\) gives \(|f|<0.253\), and \(|x^3|<0.44\). Thus the two derivative magnitudes are bounded by \(20\cdot0.05^3\cdot1.067/1.3198^2<0.002\) and \(20\cdot0.44\cdot0.253/0.3199^2<22\). Their product is less than \(0.044<1/10\). The return \(N_q^2:I\to I\) is a contraction. Its fixed point in \(I\) yields an attracting **prime period two** orbit because \(I\) and \(J\) are disjoint.

**Pole refusal.** On \([0.7,0.75]\), \(5\cdot0.7^4=1.2005<1.3199\) and \(5\cdot0.75^4=1.58203125>1.3201\). For every allowed charge the denominator changes sign on this box, so the box cannot certify a Newton step.

**Point check.** At \(q=33/25\), the first step from zero is \(x_1=-25/33\in J\). Since \(qx_1=-1\), \(f(x_1)=x_1^5\). The next step is exactly
\[
x_2=x_1-\frac{x_1^5}{5x_1^4-33/25}=\frac{1822325}{319860156}\in(0,0.05)\subset I.
\]
The point need not return exactly to zero; the two boxes and derivative bound certify the cycle.

In even degree, the real polynomial \(x^n-qx-1\) is strictly convex with exactly one root on each side of zero. A tangent with positive slope meets the axis at or beyond the positive root, and one with negative slope at or below the negative root. On either exterior the following steps converge monotonically to that root. Thus an even-degree real start with a defined first step cannot give a non-root attracting orbit; the quintic is the first higher degree admitting this real two-cycle after the cubic. Neither result classifies complex basins.

**Reciprocal dial.** Under the [affine chart](../../../math/pump.md#can-different-initial-conditions-make-the-two-paths-agree) of the [GA card](../../../math/pump.md#retain-history-or-give-up-undo), checked by `reciprocal_predecessors_agree_with_the_affine_forward_reduction`, reciprocal charge $p$ sees forward charge $p^2/(3h^2)$ with $h^3=1-2p^3/27$. Its inflection $-p/3$ corresponds to zero. On each side the seen charge grows with $|p|$, up to $12/43^{2/3}\approx0.97769$ at $p=-2$ and $12/11^{2/3}\approx2.4262$ at $p=2$. So every forward window below 0.97769, including the whole cascade from $n=3$, appears twice, at opposite signs. Windows between 0.97769 and 2.4262, including $\sqrt[3]2$, appear once. Near zero the seen charge is about $p^2/3$, so on both sides the reciprocal windows shrink by $\sqrt{3/2}\approx1.2247$ per step; at $n=12$ they sit at $-0.226521$ and $+0.226391$. The image of $\sqrt[3]2$ is $p^3=(81\sqrt6-108)/19$, $p\approx1.681972$: there the inflection $-0.560657$ and $-1.247320$ exchange exactly. The same certificate holds at 351/250 and −837/500 (period 3), 577/500 and −63/50 (4), 943/1000 and −493/500 (5), 77/100 and −197/250 (6), 627/1000 and −127/200 (7), and 5113/10000 and −103/200 (8).

**Complex charges.** With $\omega^3=1$, $F_q(\omega y)=F_{\omega q}(y)$, so the tick at $\omega q$ is the tick at $q$ rotated by $\omega$. Every window repeats on the rays at 120° and 240°.

**Deciding before holding a charge.** One orbit settles whether a charge can trap starts: the inflection's. A host can follow it in the same interval arithmetic before committing any start, and gets one of three answers.

- **Admit.** The interval reaches a region where the tick provably converges to an extreme rest. The first such region lies right of the inflection, where $P'>0$, with $P$ negative at the inflection. There the cubic is increasing and convex, and a tick from any point lands at or beyond the largest rest and then decreases to it. The mirror region lies left of the inflection, where $P'>0$ and $P>0$. When the inflection is itself the pole, at charge 0, it goes to infinity, a repelling fixed point. Either way no attracting cycle besides the rests exists, so no open set of starts is trapped.
- **Refuse.** A period read from binary64 is certified by an interval around the cycle point nearest the inflection, which returns strictly inside itself.
- **Undecided.** Neither certificate is found within the budget. This happens when an interval passes a pole too closely or would overflow, or when the inflection converges to the middle rest above the fold.

Admission is a statement about open sets only. It does not cover every start, since poles and their predecessors remain, and it says nothing about cost.

| Charge | Answer |
| --- | --- |
| Forward $3/8$ | Admit after 5 ticks |
| Forward $31/100$ | Refuse, period 5 |
| Reciprocal $9/10$ | Admit after 14 ticks |
| Reciprocal $943/1000$ | Refuse, period 5 |
| Forward $2$ and reciprocal $2$ | Undecided |

These answers survive the checks:

- Every forward charge from $-2$ to $0$ in steps of $1/10$ is admitted.
- Charges a tenth of the stated precision away keep each answer.
- Each reciprocal answer matches the forward answer at the charge its chart sees.
- Forward $3/10$, admitted after 11 ticks, is undecided under a five-tick budget rather than locked. The late return at $9/5$ stays undecided even with the full budget of 200 ticks.

Windows are thin, so robustness to charge noise holds only well inside one: window 3 spans $-0.0062$ to $+0.040\,q_3^2$ around its center.

Run `cargo run --locked --offline --features experimental --example pump_entry -- --locks` for the centers, $K$, the reciprocal images, the scanned edges, the certified intervals and the admissions.

## Does the carrier keep its type off center?

On each charge interval below, start from the same return box \([-2^{-9},2^{-9}]\) around the critical point. Using outward grid bounds at spacing \(2^{-20}\), propagate the box around the pump for a full period. First bound \(3y^2-q\) away from zero. At fixed \(y\), the tick \(N_q(y)=(2y^3+1)/(3y^2-q)\) is then monotone or constant in \(q\), so taking the hull of the two endpoint-charge images covers all intermediate charges. Each endpoint image includes its state extrema.

The return maps this box strictly inside itself, and its derivative—the product of \(6y(y^3-qy-1)/(3y^2-q)^2\) over the stages—has magnitude less than \(1/4\). This proves a unique attracting return in the box at every charge in the band. The stage boxes are pairwise disjoint, proving the stated minimum period; the fixed return depends continuously on charge by the contraction bound. At the two charge endpoints the \(n\)-step return of zero has opposite signs, bracketing the corresponding center on the continuous itinerary.

| Period | Certified charge band | Pump return derivative | Trace of the separate carrier return |
|---:|---|---|---|
| 4 | \([0.48140,0.48143]\) | within \((-1/4,1/4)\) | within \((-2,2)\): elliptic |
| 3 | \([0.76594,0.76597]\) | within \((-1/4,1/4)\) | strictly above \(2\): hyperbolic |

To bound the carrier trace, multiply the wrapped-stage matrices \(S(y)=\begin{pmatrix}y&-1\\1&0\end{pmatrix}\) on the same state boxes. They have determinant one, so crossing a trace wall of magnitude two would change the type. Neither band meets such a wall. These are exact periodic-carrier classifications, not transient amplification bounds or results for other basins. The same return box does not certify the larger band \([0.47,0.49]\); the complement of the certified bands is undecided here. No off-center threshold is inferred.

Run `cargo test --locked --offline --features experimental --example pump_entry off_center_lock -- --nocapture` to see the separate multiplier and trace bounds, the pole margin and the center and wide-band controls.

## What does a signed-three drive do with a two- or three-tick delay?

One reversible experiment uses the native Newton tick \(N_q\) and carries the previous change as well: \(x_{n+d}=N_{q_n}(x_n)+(x_n-x_{n-d})\). For each residue class modulo \(d\), keep two samples. Given the later pair, the **same** kick recovers \(x_{n-d}=N_{q_n}(x_n)+(x_n-x_{n+d})\). Thus \(+d\) and \(-d\) are forward and reverse replay with the known command, not a live tap on future samples. This is a new delayed system; neither the reciprocal polynomial nor changing the sign of \(q\) undoes a scalar Newton tick. Poles refuse in either direction. Each pair update has Jacobian determinant one wherever defined; an attracting Newton cycle does not transfer automatically to this lift.

The labeled `CubicStep` menu stops at \(\pm2\). This experiment evaluates the same cubic formulas at \(\pm3\) in rational arithmetic; it does not extend the public dial. The free-charge forward `tick` supplies an independent control there.

Start all phase pairs at \((-3,0)\), apply four forward-family commands, and feed each emitted sample \(y=x_{n+d}\) to the same carrier \(S(y)\) used above, in command order. The finite product has determinant one; its traces (rounded here, rational in the replay) are:

| Four commands | Delay 2 | Delay 3 |
|---|---:|---:|
| \(+3,-3,+3,-3\) | 166.78016 | 62.59688 |
| \(+3,+3,+3,+3\) | 109.55079 | 53.06233 |
| \(-3,-3,-3,-3\) | 249.68708 | 143.76539 |

Both delays give finite hyperbolic products, not certified periodic returns. Delay two separates the alternating drive into an always-positive and an always-negative **command** lane. With delay three each lane sees alternating signs on successive visits. No state is exchanged between lanes by this rule. The test reverses every tape exactly, compares against undelayed native ticks, and refuses a forward \(+3\) kick at \(x=\pm1\) rather than crossing its pole.

**Which stretch is actually Salem?** From rational history and rational commands, any finite, defined carrier product has rational trace \(T\). Its gains satisfy \(z^2-Tz+1=0\): neither can be a Salem number of degree four or more. This argument does **not** apply to a limiting orbit with algebraic coordinates or classify the earlier period-three band.

**The original period-three window has a sharper answer at its center.** There the three states are \(0,-u,-h\), with \(u=1/q,\ h=2^{-1/3}\), so the carrier trace is \(T=u+h\) (three stages have trace \(abc-a-b-c\)). Substituting \(N_q(-u)=-h\) gives \(2v^4-3v^3-2v+2=0\) for \(v=u/h\). The quartic is irreducible: modulo 5 it has neither a linear nor a monic quadratic divisor. Its value at \(-1\) divided by its leading coefficient gives \(\operatorname{Norm}(1+v)=9/2\). Since \(T^3=(1+v)^3/2\), its norm in the quartic field is \(729/128\), not an integer. Thus \(T\) is not an algebraic integer. A Salem unit and its inverse are both algebraic integers, so their sum **cannot** be this trace. That excludes Salem at the exact center despite the certified hyperbolicity; it is not an exclusion for every neighboring charge.

There is an exact positive control at the **same charge magnitude**. Hold the *reciprocal* \(+3\) law at its negative rest \(x=-t<-2\), with \(P(t)=t^3-3t^2+1=0\). This also fixes a delayed pair initialized at \((x,x)\). The carrier reverses sign each tick; its expanding **magnitude** \(s>1\) has \(s+s^{-1}=t\). The cubic has no rational root and has one root in each of \((-1,0),(0,1),(2,3)\). The first two traces give two pairs on the unit circle; the third gives \(s,1/s\). Moreover \(t^2-4\) is not a square in the real cubic field: under either of the first two embeddings it is negative. The lift is therefore irreducible of degree six and
\[
z^3P(z+z^{-1})=z^6-3z^5+3z^4-5z^3+3z^2-3z+1.
\]
Thus \(s\approx2.4754121\) **is** a Salem number. One real two-register carrier sees the negative stretch pair, not all six conjugates at once. On delay two the even phase of an alternating reciprocal drive can realize this held-charge control when prepared at that rest; that is a phase-selected read, not the product on all emitted samples. Compare the [forward-family held traces](pair.md), which are cyclotomic at \(+3\).

Run `cargo test --locked --offline --features experimental --example pump_entry signed_delay -- --nocapture`.

In this exact replay, a zero Newton derivative is a pole; a rational intermediate outside `i128` is word exhaustion. Either refusal leaves the two samples unchanged, forward or backward. Exhaustion says nothing about whether the corresponding unbounded rational step exists.

## Can one reading recover a pulse after the dial has moved on?

Run `cargo run --locked --offline --features experimental --example pump_entry -- --memory`. Both possible histories start in the same public state. One hidden pulse writes a bit; every later charge and the time of the reading are public and identical between the two histories. The question is whether **one** later amplitude reading suffices, not whether an observer watching the write could store a bit.

- **Basin:** from $x=1/2$, the write is charge 2 or 0. It lands at $-1$ or $5/3$. Hold charge 2: the first is fixed, while the positive input above the positive root stays positive. Even the sign retains the bit.
- **Transient magnitude:** from $x=1$, charges 0 and 2 land at 1 and 3. Hold unity: both tend to 1. Once both round to 1024 meter ticks, the same reply 1024 is possible for either write. This is ambiguity at the meter, not necessarily equality of the two machine states.
- **Phase:** from 0, write $q=\sqrt[3]2$ or $2q/3$, then hold $q$. In the scaled coordinate above the writes land at $-1$ and $-3/2$. After one common tick they reach **0 and −1**, respectively. Further ticks exchange the phases. Knowing the tick parity alone tells you neither initial phase. The command prints the separate binary64 trajectories; the exact cycle proof does not rely on rounded equality.

**Meter and controls.** Round $1024x$ to the nearest integer (ties even), then allow any integer error up to ±1 or ±128 ticks. Outside the supported count range the read is unavailable; a refused pump tick ends that trajectory. For readable centers $a,b$ and error $e$, all allowed replies distinguish the two writes exactly when $|a-b|>2e$. Equality leaves a shared reply. The ordinary decoder simulates both public hypotheses to the read and tests membership for every permitted reply. It buys the same amplitude reading, not another input. A current-charge-only reader and a clock that advances on each tick see the same suffix regardless of the write. A sender that actually observes the write and retains one bit can bypass the pump entirely; delivering that bit is a different channel.

**Changing drive.** For the measured rows, prepare `trace` under `target/replay` with [corpus](../../../README.md#replay-recordings), then append `target/replay/trace/submits.tsv` to `--memory`. The Google minute counts supply commands, not observations of a physical pump. Skip the first two days; nothing is fitted. In each of the last five days take 90 disjoint 16-minute windows. Start at 1; write 0 or 2. The class-0 count modulo four supplies each common charge. Read at delays 1, 4, 8 and 16. The order control reverses only the prefix available at that read and replays the same commands in both worlds; it is not a prediction or an online drive using future minutes.

Each row separates guaranteed reads, overlapping replies, refused trajectories and out-of-range readings. It also counts bit-identical finite states and reads that became distinguishable again after earlier overlap **along that same command path**. Identical states under the same deterministic drive cannot separate again; merely overlapping noisy readings can. The daily rows expose clumping: these are five adjacent days of one trace, not 450 independent plants, nor is each simulated reading an independent trial. The error guarantee covers the meter on the two represented trajectories; it does not cover unmodeled process noise.

On the first held-out day, at 16 chronological ticks and ±128 meter ticks, 3 of 90 writes were distinguishable, 57 had overlapping replies and 30 encountered a refused tick in at least one history. All three distinguishable pairs had overlapped earlier. The receiver did not recover a bit from identical states: the underlying amplitudes still differed while the earlier noisy replies could not distinguish them.

## If the caller wants only the positive root

Use a sign-preserving bracket. On this charge range the cubic is negative at zero, positive at 3 and has exactly one positive root. Try the caller's first guess if inside that bracket; otherwise bisect it. Keep the subinterval with opposite endpoint signs and return its midpoint once its half-width is at most the requested error. The guarantee is the real-arithmetic sign/width argument. Use the bracket to select the positive root, or the signed tick to study which basin a carried state enters.
