# Sensing: what a short stretch of readings certifies

Unless stated otherwise, $x_t$ is an integer count once per tick, within $e$ of the latent value. For totals or energies, check [what the readout preserves](readouts.md). The [sheet tags G, U, M and I](#which-advantage-comes-from-where) distinguish what readings alone certify from what a law, gain or detector adds.

## When does a second reading change the answer?

You need $B$ this tick. An exact meter ($e=0$) reports $A+B=7$. Both $(2,5)$ and $(5,2)$ fit, even with a synchronized copy or rescaling of that total. A meter reporting $A=2$ for the same tick, units and population gives a second independent equation: $B=5$. The previous tick's $A$ leaves both splits possible without a law connecting ticks. A correct reading delivered too late settles the past, not the decision.

This is measurement rank at one tick, not the [order of a law across ticks](#when-does-a-reading-demand-a-higher-rank). Over a window, [identical separate energies](../proofs/acquisition.md#sensealignm-and-sensealigng) can give combined energy $8$ or $0$ depending on which samples coincide.

### Does the smallest error ellipse protect its worst direction?

[Joshi and Boyd, §§II–III, eqs. (7)–(9)](https://web.stanford.edu/~boyd/papers/pdf/sensor_selection.pdf)
choose $k$ distinct scalar measurements of the same unknown vector,
with independent zero-mean Gaussian errors of equal variance. Maximizing
$\det F$ for $F=\sum_i w_i a_i a_i^\top$ minimizes error ellipsoid volume.
Allowing $0\le w_i\le1$ and $\sum_i w_i=k$ gives an upper bound; taking
the $k$ largest weights gives a feasible set, not a guarantee of
optimality. The worst directional variance is instead
$1/\lambda_{\min}(F)$ at unit noise variance.

Buy two of these eight rows, each at the same price, to estimate the
same $(x,y)$:
$$
(3,0),\quad(9/5,4/5),\quad(-9/5,4/5),\quad(0,49/50),
\quad(19/20)(9/5,-4/5),\quad(1,0),\quad(0,1/2),\quad(0,-1/2).
$$
Divide the first coordinate of each row by three. Every new row has
norm at most one, so the normalized information has trace at most two
and determinant at most one. Weights $(7/16,25/32,25/32)$ on rows 1–3
give the identity there, attaining the original determinant bound of
$9$. No other weights attain it: only those three rows have unit norm,
and zero off-diagonal and unit diagonal fix their weights.

**Rounding and maximizing determinant make different choices.** For all
$\binom{8}{2}=28$ pairs, square the row determinant for $\det F$; discard
singular pairs. For directional error, compare the largest eigenvalue
of the covariance. With independent unit errors, rows 1 and 4 maximize
the determinant at $(147/50)^2=8.6436$, but their worst variance is
$(50/49)^2$. The rounded pair 2 and 3 has determinant
$(72/25)^2=8.2944$ and the smallest worst variance, $25/32$.

**A shared drift changes which pair protects the worst direction.**
Add the same independent zero-mean, unit-variance drift to both errors.
For each nonsingular pair with row matrix $X$, the estimator is still
$X^{-1}$ applied to the readings. Its covariance is now
$X^{-1}(I+\mathbf1\mathbf1^\top)X^{-\top}$. Since both designs use
exactly two readings, the covariance determinant is tripled for every
pair: its ranking stays fixed. But in pair 2 and 3, the drift enters
the weak direction, raising the worst variance to $75/32$. Pair 2 and
5 puts most of the drift in the strong direction and is the only pair
with worst variance below one. This is a different noise model, not
the paper's independent-error guarantee. For this menu, enumerate the
28 pairs and score the covariance the caller cares about; the relaxation
buys no decision that enumeration cannot check directly.

### Which spectrum do impulse ports identify?

The fixture is a time-invariant linear center of dimension at most five.
Each run resets to zero, applies one named unit impulse at tick zero,
and reads its first response *before* the next tick. The measured response
at lag $k$ is $M_k=CA^k B$. No entry is supplied for an unpurchased port.

Stack the exact response blocks $M_{i+j}$ for $0\le i,j<5$. In any
linear time-invariant realization this matrix factors into block rows
$CA^i$ times block columns $A^jB$. Its rank is a **lower bound on state
dimension**: fewer coordinates cannot produce those readings.

Compare [Kalman and Englar's variant of Ho's construction, ch. XV,
§2, pp. 374–376](https://ntrs.nasa.gov/api/citations/19660021237/downloads/19660021237.pdf#page=380).
Here the unshifted and shifted arrays satisfy $H_0=OR$ and $H_1=OAR$
because $M_{i+j+1}=(CA^i)A(A^jB)$. When $O$ has full column rank and
$R$ full row rank, multiplying on the left and right gives
$A=O^\dagger H_1 R^\dagger$. Any other rank factorization has the same
column space, so it replaces $O,R$ by $OS,S^{-1}R$ for some invertible
$S$ and recovers $S^{-1}AS$. The first block row and column give the
output and input maps in that same basis.
An invertible state-coordinate change leaves every $M_k$ unchanged.

In this fixture, Cayley–Hamilton and the five-state bound make the five
block columns span the reachable states and the five block rows detect
every observable direction. Restrict to the reachable states and quotient
out the unobservable ones. This gives a matching realization for **these**
ports, so the lower bound is their exact minimum, not the actual size of
the full system.

The first linear dependence among complete response shifts gives the
monic annihilator; its degree is a recurrence order, not a count of
states or sources. Five consecutive zero residual blocks propagate by
the same dimension bound. Without that bound, a late response can leave
the finite rank lower bound intact but invalidate the claimed minimum
or the annihilator. Time invariance is needed for the factorization.

The center has a golden pair $(s,t)\mapsto(s+t,s)$, a pair
$(c,d)\mapsto(c+j d,d)$, and an unmeasured coordinate $h\mapsto p h$.
In the mixed chart $w=s+c$, the first meter reads $w-c+d=s+d$.
The first impulse excites $s,c,h$: its constant $c$ residue cancels at
this meter, leaving only $G(x)=x^2-x-1$. A second impulse excites $d$.
The optional second meter reads $c$ at the same tick, not a rescaling
of the first. Each entry gives the minimal state dimension, then the annihilator.

| Granted impulses and meters | Independent unit modes ($j=0$) | Unit Jordan chain ($j=1$) |
|---|---|---|
| First impulse, first meter | 2; $G$ | 2; $G$ |
| Both impulses, first meter | 3; $G(x)(x-1)$ | 3; $G(x)(x-1)$ |
| Both impulses, both meters | 4; $G(x)(x-1)$ | 4; $G(x)(x-1)^2$ |

With both impulses and meters the block is
$$M_k=\begin{pmatrix}F_{k+1}&1\\1&jk\end{pmatrix},\qquad F_0=0,\ F_1=1.$$
For $j=0$ the constant part has rank two, but one difference kills
both constants. The extra meter raises the dimension from three to
four without increasing the recurrence degree. For $j=1$ the ramp
needs two differences. To tell these cases apart, read $c$ **one tick
after the second impulse**: zero versus one. No number of first-meter
readings can substitute. Changing $p=3$ to $p=4$ changes no response
at any lag: the driven coordinate $h$ never reaches a meter.

**How late can the first disagreement come?** Fit lags
0 through 9, then commit all four rows 10 through 13 before scoring. Remove
the dimension bound: **13 states suffice and are necessary** to match
all fourteen blocks for $j=0$ and disagree at lag 14.

More generally, suppose a real linear time-invariant system of
dimension $d$ first differs at lag $n$. Pick one entry that differs
there. Its reference sequence needs at most two states. Running the
two systems side by side and subtracting that output takes at most
$d+2$ states. By Cayley–Hamilton, $d+2$ initial zeros would force
zeros forever, so $d\ge n-1$.

For $j=0$ and $n\ge4$, shift a register of $n-1$ values $y_0,\ldots,y_{n-2}$.
Load $F_1,\ldots,F_{n-1}$ on the first impulse and all ones on the
second. Write $\Delta y_i=y_{i+1}-y_i$. Choose the new last value
so that the following linear reading stays fixed:
$$L=\Delta y_{n-3}-F_{n-4}\Delta y_0.$$
Read $y_0$ and $L/F_{n-3}$. The ones stay fixed with $L=0$. On the
first input $L=F_{n-3}$, and the next two increments are both
$F_{n-3}+F_{n-4}=F_{n-2}$ since $\Delta y_1=\Delta y_2=1$
on the continued Fibonacci sequence. The first increment is right;
the second falls short by $F_{n-3}$. At $n=14$ the register gives
377 then **521 instead of 610**.

[Exact tests](../../examples/stream_closure/ports.rs):
`cargo test --locked --offline --features experimental --example stream_closure ports::tests`.

#### When does a weak impulse hide a mode?

Take a two-mode system with $A=\operatorname{diag}(1/2,1/4)$, $B=C=I$.
Reset for each impulse and read both outputs. Make the second input
$\epsilon$ times the unit impulse, without rescaling the noise. The
measured blocks are $H_k=\operatorname{diag}(2^{-k},\epsilon 4^{-k})$.
For $\epsilon>0$, the simplest exact realization takes $C'=I$, $B'=H_0$
and $A'=H_1 H_0^{-1}$. It predicts every later block; that agreement
does not identify the original coordinates. With no kick at the second
port, the same system gives a rank-one tape and the second pole is
entirely unconstrained by it.

Now allow error $\delta$ in spectral norm per block and add it to the
second diagonal at lag one only. The fitted pole becomes
$1/4+\delta/\epsilon$ and the error in the first withheld block $H_2$
is $\delta/2+\delta^2/\epsilon$. At $\delta=1/64$, the exact fit's second
pole is $17/64$, $3/8$ or $5/4$ as $\epsilon$ drops from $1$ to $1/8$ to
$1/64$. The true pole is $1/4$ in all three cases. This exact arithmetic
control gives an unstable estimate of a stable mode.

**Keep the excitation and noise bounds with the estimate.** Here
$\sigma_{\min}(H_0)=\epsilon$ for $0<\epsilon\le1$. If the observed
second singular value exceeds the error bound, rank one cannot fit even
that block. At equality, the rank-one model that drops the weak channel
fits the **whole unperturbed tape** within the bound. Conversely, adding
$\delta$ to the missing channel at lag zero makes a rank-one tape look
rank two under an exact-rank rule. Losing the rank certificate does not
certify absence. Require support at the recorded input and noise levels
and check predictions on withheld responses before using a fitted pole.

[Oymak and Ozay, §5, Algorithm 1 and Theorem 5.3](https://arxiv.org/html/1806.05722#S5.Thmtheorem3)
bound the realization error after aligning balanced coordinates. For
a controllable, observable system of known order $n$, the unshifted
Hankel matrix $L$ must have rank $n$. The perturbation condition is
$\|L-\widehat L\|_2\le\sigma_n(L)/2$, with $\widehat L$ the rank-$n$
approximation to the measured matrix. The bound also uses the shifted
block error.

**Count down to the retained mode, not the bottom of the array.**
Stack two block rows and columns $(H_{i+j})_{0\le i,j<2}$ in the
example above. Grouping by channel gives two outer products with
vectors $(1,1/2)$ and $(1,1/4)$, the second product scaled by $\epsilon$.
For $0<\epsilon\le1$ the singular values are $5/4,17\epsilon/16,0,0$.
The two zeros cost nothing in the order-two test. Removing the second
kick makes $\sigma_2=0$ and breaks its hypothesis.

The paper's single-trajectory estimation bound (§§2–3) uses
recorded Gaussian excitation and independent noise on a stable system.
Neither result supplies the missing excitation in a passive log. The
two-port calculation above varies excitation and error directly; it does
not estimate a sample count or claim identification from passive data.

## When does a saved bit buy one less observation?

The price depends on the rows the caller can obtain and the angle that
counts as success. Consider four equally likely unit signals
$(\pm10,\pm10,49)/51$ with independent signs. Read $x$ before a restart;
after it, read $y$. With a saved sign of $x$ (one bit across the
restart), one more read recovers the signal exactly. With no saved bit,
the same $y$ leaves two candidates separated by $2\arcsin(10/51)$.
Two independent posterior draws given $y$ disagree half the time.
Below the half-angle $\arcsin(10/51)$, no estimate can cover both
candidates, so success is at most $1/2$. At equality their normalized
midpoint covers both. If the deadline permits rereading $x$, that is
two reads after restart instead of one, with the sign of $y$ carried
between them. The zero-bit price applies to the restart, not every gap.

**Fresh Gaussian rows give a different experiment.** In dimension
three with a uniform unit signal, retain two complete independent
Gaussian rows and their exact labels. Almost surely the rows span a
plane; the two consistent unit signals are reflections across it and
are equally likely conditional on the rows and labels. If $u$ is the
absolute signal coordinate normal to the plane, the separation is
$2\arcsin u$. Here $u$ is uniform on $[0,1]$ by spherical area, so the
best success probability with two rows is $(1+\sin\varepsilon)/2$ for
$0\le\varepsilon\le\pi/2$. A third independent row recovers the signal
almost surely. This counts observations with exact retained data, not
bits. With the four-point prior instead, one exact Gaussian row almost
surely separates every pair: each forbidden row is in one of finitely
many null planes. A sample bound cannot ignore the prior.

[Memory and precision in noiseless Gaussian regression](https://raw.githubusercontent.com/openai/math/d8a83e95f2784780115951f4e26343f0de305676/preprints/Memory-and-precision-in-noiseless-Gaussian-regression-September-27-2026/paper.pdf),
Definition 1.1 and Theorem 1.2, instead bound a one-pass learner in
sufficiently large dimension $d$. For a uniform unit signal, fresh
independent Gaussian rows, at most $Ad^2$ persistent bits for fixed $A$,
and success at least $2/3$ within angle $0<\varepsilon\le1/10$, the fixed
horizon must be at least $c_A d\log(1/\varepsilon)$. No rereading or
row choice is allowed; even the final output sees a row only through
the state. [Posterior replicas and conditional information in Gaussian regression](https://raw.githubusercontent.com/openai/math/d8a83e95f2784780115951f4e26343f0de305676/preprints/Posterior-replicas-and-conditional-information-in-Gaussian-regression-September-27-2026/paper.pdf),
Theorems 1.1–1.2, compare independent draws from a shared exact-data
posterior and bound the information left in a finite message given an
independent projection. That projection is for the analyst, not
an extra row for the learner. The streaming bound uses $o(d^2)$
bits and an absolute constant for sufficiently large $d$.
[Formal scope 140](https://raw.githubusercontent.com/openai/math/d8a83e95f2784780115951f4e26343f0de305676/lean/docs/140.md)
specifies the checked $2/3$ statements. Use the local comparison when
you know the possible signals, rows, restart and deadline. Neither
Gaussian asymptotic bound prices a sample of a fixed integer recurrence.

## What shape do the samples establish?

[Peaks, bends and cuts](sensing/shape.md) starts with differences you can compute without assuming a law. It separates those observations from predictions that require a calibrated model.

- <a name="differences-and-their-error-weights"></a>[How large must a difference be to trust its sign?](sensing/shape.md#differences-and-their-error-weights)
- <a name="peaks-and-troughs-observed-or-predicted"></a>[Did I observe the peak or predict it?](sensing/shape.md#peaks-and-troughs-observed-or-predicted)
- <a name="what-peaks-in-a-complex-history"></a>[Does the projection peak, or the radius?](sensing/shape.md#what-peaks-in-a-complex-history)
- <a name="a-held-frame-on-either-side-of-the-pump-fold"></a>[What does a held frame reveal on either side of the pump fold?](sensing/shape.md#a-held-frame-on-either-side-of-the-pump-fold)
- <a name="a-four-word-bend-certificate"></a>[Do four counts certify a bend? Can they locate it?](sensing/shape.md#a-four-word-bend-certificate)
- <a name="a-cut-between-grid-sites"></a>[Does an irrational cut choose different samples?](sensing/shape.md#a-cut-between-grid-sites)
- <a name="which-side-of-a-unit-boundary-a-power-lands-on"></a>[On which side of the integer does a power land?](sensing/shape.md#which-side-of-a-unit-boundary-a-power-lands-on)
- <a name="three-inflections-that-are-not-sample-curvature"></a>[Does a dial inflection, stability boundary or price turn imply a waveform bend?](sensing/shape.md#three-inflections-that-are-not-sample-curvature)

## Which histories could have produced the counts?

[History fits](sensing/fits.md) keeps all trajectories consistent with the readings. A unique prediction need not mean a unique history.

- <a name="positive-gain-bands"></a>[Which positive gains fit the error bands?](sensing/fits.md#positive-gain-bands)
- <a name="joint-seed-feasibility-and-the-next-change"></a>[Can different seeds still agree on the next direction?](sensing/fits.md#joint-seed-feasibility-and-the-next-change)
- <a name="does-one-common-history-change-a-decision"></a>[Does checking one common history change a decision to commit or fall back?](sensing/fits.md#does-one-common-history-change-a-decision)
- <a name="three-bounded-seeds-from-one-late-count"></a>[When can one late count recover three seeds, signed or wrapping?](sensing/fits.md#three-bounded-seeds-from-one-late-count)
- <a name="trace-plane-and-an-unknown-zero"></a>[What changes when the zero is unknown?](sensing/fits.md#trace-plane-and-an-unknown-zero)
- <a name="cadence-stride-aliasing-and-skipped-ticks"></a>[Was that a skipped tick or a bad reading?](sensing/fits.md#cadence-stride-aliasing-and-skipped-ticks)
- <a name="withheld-ticks-and-forecasts"></a>[Can the other readings recover a missing tick or predict a new one?](sensing/fits.md#withheld-ticks-and-forecasts)

## When does a reading demand a higher rank?

Rank here is the order of the law a sensor fits, not a physical dimension or an extra sensor. Each outcome below has one home; this page proves none of them.

- <a name="step-up-without-a-named-law"></a>**Step up, no law named.** [How many coordinates must one channel carry?](sensing/fits.md#how-many-coordinates-must-one-channel-carry) A Hankel certificate rules out orders below $k$. It neither identifies a law nor justifies stepping down.
- <a name="step-up-on-the-marked-ladder"></a>**Step up or down, marked basis.** [Rank admission](ladder/star.md#one-rung-up-or-down-which-way-does-a-state-point) reads the new node's coordinate each tick: zero means the state still lies on the lower rung.
- <a name="step-down-exactly"></a>**Step down, scalar.** [When can a sensor shorten its forecast?](sensing/fits.md#when-can-a-sensor-shorten-its-forecast) Test the law you **keep**: on exact readings its residual must vanish on every window. If several candidates fit, the shorter law must divide every other survivor. A tolerance can reject a law; it cannot certify a drop.
- <a name="abstain-between-neighbouring-rungs"></a>**Abstain.** [Does an unused word favour the neighbouring rung?](recurrences/separation.md#does-an-unused-word-favour-the-neighbouring-rung) The trial forecasts only when exactly one law survives, and abstains on too few reads, on both, or on neither.

**Bound the order of a recorded window.** Give [`rank::certify`](../../src/experimental/rank/certificate.rs) $2k-1$ consecutive counts and a hard error in counts. With a fixed linear meter on a homogeneous autonomous linear system, `AtLeast` rules out orders below $k$. `Inconclusive` rules out nothing. The [Hankel proof](sensing/fits.md#how-many-coordinates-must-one-channel-carry) shows why the determinant must exceed the error bound and what changes if the meter has an offset.

**Forecast from named laws.** Give [`rank::Reader`](../../src/experimental/rank.rs) the candidate laws, a window capacity and a hard error. Push each observed count once; don't push predictions back as measurements. It may forecast under a surviving law, step down to a shorter exact law, certify a higher order without naming a law, abstain, or refuse on overflow. After a missed point forecast it either keeps sliding or restarts from the refuting count, as the caller chooses.

```sh
cargo test --locked --offline --features experimental --doc experimental::rank
```

The examples include a five-count pulse that certifies order three at an error of one count but not two. They also show why a forecast isn't proof of one history: [counts $0,2,4$](sensing/fits.md#joint-seed-feasibility-and-the-next-change) pass every constant-law window test at $\pm1$, yet no single constant fits all three. A replay of the retained readings answers that question separately; [whether it changes the decision to commit or fall back](sensing/fits.md#does-one-common-history-change-a-decision) depends on the fallback price and the replay's cost.

**Cost.** A rung-$n$ residual reads $n+1$ consecutive words, so each rung up adds one word to every check. A Hankel certificate of order $k$ reads $2k-1$ words. A held-out word must be one the fit never used. The [value at unity](ladder/star.md#readout-card-rotate-lock-or-grow) says what a marked step adds before it is taken. No finite run separates a genuine higher-order mode from read error or an unknown start without an assumption the sensor states. A mode the meter never reads stays invisible to every test here.

**Decide whether to take another reading.** A lower bound or a forecast doesn't say whether a fresh observation is worth its price. The [paid-reading proof and runnable example](../proofs/acquisition.md) distinguish a reply that could settle the action from one worth buying under calibrated losses, including when the reply might arrive late. The caller still controls whether to read or act.

## Was a shape detected, or did the gain change?

[Noise and pilots](sensing/noise.md) compares two experiments with different access requirements:

- <a name="matched-read-and-the-cost-of-noise"></a>[Recorded signal: how does a matched read compare with an alternating control?](sensing/noise.md#matched-read-and-the-cost-of-noise)
- <a name="inject-a-background-to-read-a-change"></a>[Driven input: which pilot separates a gain change from an offset?](sensing/noise.md#inject-a-background-to-read-a-change)

## Which advantage comes from where

In the [index's guarantee classes](README.md#what-changes-if-the-constants-are-replaced), G is Generic, U and I are Conditional, and M is Specific.

- **Generic (G):** differences and hard-error bounds need only ordered samples. Gain fits, seed enumeration, erasure equations and matched reads are general *methods*; their particular rows, blind spots and thresholds depend on the model.
- **Unit (U):** an integer inverse for *every* observation needs a unit determinant: $L(1)=\pm1$ for differenced cubic seeds, $|q|=1$ for stride-3 lifts, a unit resultant for exact splits. A nonzero determinant of larger magnitude still recovers compatible inputs uniquely, but a congruence restricts its image. At determinant zero different seeds can coincide.
- **Morphic (M):** $\phi-1=\phi^{-1}$ and $\rho-1=\rho^{-4}$ hold modulo the respective minimal polynomials. One difference therefore delays the full golden quadratic and plastic cubic histories by one and four ticks. After $k$ differences, advancing those components by $k$ and $4k$ ticks restores them. A generic recurrence does not make differencing a pure delay.
- **Independence (I):** not needed to witness a bend, and not enough to infer its cause. It makes exponent pairs unique and scales dense; it localizes nothing in a waveform.

The experimental integer bridge certificate (`experimental::bridge::smith`,
or `smith_polynomial` for multiplication modulo a monic law) prices a read
already selected by the caller. It does not choose or reconstruct the read.
For a map from $n$ source directions to $m$ target directions, rank $r$ leaves
$n-r$ source directions unread and $m-r$ target directions outside the
rational image. The positive Smith factors $d_1\mid\cdots\mid d_r$ distinguish
a free read on the saturated image (all units) from a finite class cost:
their product is the index and $d_r$ is the least universal gain there
(both 1 for rank zero). A finite index is not a missing direction, and no
gain reaches directions outside the rational image. In the rank 8→38 return,
a promised source history can be read at gain 1; an all-start commuting
return costs gain 1711. The domain is part of the read being priced.

### Can twelve volumes predict a switch?

Yes, without recovering the cell. Carry four independent edges in the left or right image of a nonzero split-null marker $z=(a,u,f,b)$, so $ab=u\cdot f$. Measure their **Euclidean four-volume** relative to its starting value, not the squared volume. For a word with primal matrix $W$, the paired action sends $u,f$ to $Wu,W^{-\mathsf T}f$ and fixes $a,b$. By the [cell volume law](../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes), with $G=W^\mathsf TW$,
$$
r(W)-1=\operatorname{tr}((G-I)P)+\operatorname{tr}((G^{-1}-I)Q),\qquad
(P,Q)=\frac{(uu^\mathsf T,ff^\mathsf T)}{\|z\|^2}.
$$
The subtraction removes the two fixed slots. Count each off-diagonal entry of $P,Q$ twice and each diagonal once. These are twelve linear features, **not** twelve independent parameters.

For plastic $T(x,y,z)=(y,z,x+y)$ stack the rows for $W=T^n$, $n=1,\ldots,12$, in a matrix $R$. Here is an exact determinant certificate: start with the six coordinate columns and repeatedly send their upper triples by $T$ and lower triples by $(x,y,z)\mapsto(y-x,z,x)$. At each step list the six squared column lengths minus one, then the three distinct pairwise dots within each triple of columns in order $12,13,23$. Integer elimination gives $|\det R|=15\,680$. So the twelve ratios recover both matrices over the reals, by rational operations. For any supplied continuation, form the row $c$ for the **full word** including the prefix. The prediction is $1+cR^{-1}(r-\mathbf1)$; it does not guess the next clock. Entrywise ratio errors of at most $\epsilon$ can cost up to $\epsilon\|cR^{-1}\|_1$.

Conversely two labels with the same $P,Q$ agree under **every** paired word. Even swapping $a,b$ is invisible. Normalize $\|z\|=1$. Let $k$ count the nonzero triples, $h=1-\operatorname{tr}(P+Q)=a^2+b^2$ and $d=\sqrt{\operatorname{tr}(PQ)}=|ab|$. For data from a null marker the number of possible lines on one hand is
$$
\begin{cases}
2^{k-1}&h=0,\\
2^k&h=2d>0,\\
2^{k+1}&h>2d.
\end{cases}
$$
Indeed each nonzero triple is determined up to sign. For each of the $2^k$ choices the squares $(a\pm b)^2=h\pm2u\cdot f$ give one, two or four pairs respectively. Divide by two for simultaneous negation of the whole marker. Thus **eight** lines survive generically, but just $E,F$ when both triples vanish. Even when the line is unique, the readings do not identify the edges.

The [replay](../../examples/atlas/volume_tape.rs) reads actual edge Gram determinants on both hands for $(1,(1,2,-1),(1,1,1),2)$ and its scalar swap. After twelve plastic ticks it predicts padded golden then plastic, distinguishes continuing plastic twice, and checks the withheld volume against transported edges. Run `cargo run --locked --offline --features experimental --example atlas -- FRAME.EXT`.

**An area can predict a four-volume without predicting itself.** The [six signed areas on the sphere](../research/recursive/dimension-dial.md#a-quadratic-three-ball-shadow-of-the-six-sphere) give $B=(w,q)$ with $w\cdot q=0$. For $B\ne0$ take the null marker $(0,w,q,0)$. The cell gain for any supplied determinant-one word $W$ is
$$\frac{|Ww|^2+|W^{-\mathsf T}q|^2}{|w|^2+|q|^2}.$$
No round normalization enters. The two sphere states there with $B=(2e_2,2e_3)/3$ need different divisors for their next normalized area. Yet the same edge replay gives both a gain of $3/2$ after either plastic or padded golden alone. Order matters after that: plastic then padded golden gives $3/2$ relative to the start, padded golden then plastic gives $3$.

### How many fixed gains suffice?

**Ten for nonlinear decoding, twelve for linear.** Measure exact cumulative gains at the first ten plastic ticks to predict every specified paired continuation, not the hand or the edges. Fix the commands and reading times in advance.

The feasible $P,Q$ are positive semidefinite of rank at most one with $h\ge2d$, by the scalar squares above. Any two outer products become feasible after sufficiently small common scaling. They span the twelve coordinates, so a linear decoder of all paired gains needs twelve rows. Distinct pairs really do differ on some future gain: undo the prefix and use the twelve plastic rows. Either letter can be undone by finishing a cyclic shift of the [return circuit](recurrences/steps.md#what-can-forward-switches-undo).

**Why nine fail.** Up to scale, feasible differences are exactly the pairs $(X,Y)$ with both middle eigenvalues zero. A difference of two outer products has at most one positive and one negative eigenvalue; conversely split each block into positive and negative parts and scale down together. At rank at most nine, take a three-dimensional kernel subspace. The two middle eigenvalues give a continuous odd map from its unit sphere to $\mathbb R^2$. [Borsuk–Ulam](https://mathworld.wolfram.com/Borsuk-UlamTheorem.html) gives a simultaneous zero, hence two feasible pairs with identical readings.

**Why ten work.** Solve the ten linear equations, then require both blocks to have rank at most one. Two answers would differ by a kernel pair $X(s,t),Y(s,t)$ with both determinants zero. The [replay](../../examples/atlas/volume_tape/fixed.rs) finds ten pivots modulo 101 and multiplies each determinant by $s^2,st,t^2$. The six resulting quintics evaluated at $(1,0),\ldots,(1,5)$ give an invertible matrix modulo 101. The same pivot minor and evaluation determinant are therefore nonzero over the rationals. The quintics span all binary quintics, forcing $s=t=0$.

**How stable is recovery?** Let $M$ be any fixed linear measurement distinguishing feasible pairs. The unit difference directions above form a closed subset of the sphere, so $\|M(X,Y)\|$ attains a positive minimum there. Its reciprocal bounds the Lipschitz constant of the inverse on feasible readings. The bound depends on the schedule; for a specified forecast multiply it by the norm of the gain row.

**What do two fewer readings cost in precision?** For the gain after twelve plastic ticks, padded golden, then plastic, **twelve plastic readings beat ten**, and ten plastic readings beat the loop below. Compare worst cases: divide the forecast gap between two feasible tapes by their largest observed gain gap $\epsilon>0$. The bounds separate the three schedules without claiming sharp constants.

| Observations | Worst-case forecast error factor |
|---|---:|
| First twelve plastic | at most $68$ |
| First ten plastic | above $100$, at most $50\,000$ |
| `TTGTGGTTGTG`, skipping reading 7 | above $60\,000$, at most $62\,000\,000$ |

For each lower bound the [replay](../../examples/atlas/volume_tape/fixed.rs) gives two integer pairs of triples. Scale both pairs down together until the scalar slots can complete each to a unit null marker. Every gap scales by the same square, so the ratio holds even for arbitrarily small errors. If both tapes fit arbitrary data within $\eta$, use $\epsilon\le2\eta$; the data need not themselves be feasible.

**Why twelve beat ten.** The linear weight sum $4563/35$ allows arbitrary errors, including differences no two cells can realize. Divide the twelve gain differences by $\epsilon$. From these data $e$ recover the signed forecast difference $c$ and first block $X=(P_1-P_2)/\epsilon$, both linear in $e$. The replay checks at every corner of $[-1,1]^{12}$ that
$$c\,|v|^2+4v^tXv\le68\,|v|^2\qquad(v=(a,b,-a))$$
by the two diagonal entries and determinant of the resulting binary quadratic form. Linearity extends it to the whole cube. In this plane choose a nonzero $v$ perpendicular to the second marker’s $u$. Then $v^tXv\ge0$, so $c\le68$. Swap the markers for the other sign.

**Upper bounds for ten.** Append two coordinate rows to the ten to form $M$: use $P_{11},Q_{33}$ for plastic and $P_{33},Q_{11}$ for the loop. Use actual entries, doubling off-diagonal weights in each gain row. Write $\operatorname{adj}M=[B\ U]$ with two columns in $U$. For a feasible difference $z$ write $Mz=(e,h)$, now with $e$ the ten unscaled gain differences. Then $(\det M)z=Be+Uh$. Bound both symmetric blocks of $Be$ in maximum absolute row sum by $\beta\epsilon$: first sum absolute coefficients per entry, then take the larger block norm.

At $\|h\|_\infty=1$, some block of $Uh$ is at distance at least $m$ from singular matrices in this norm. Up to sign the blocks have form $A+tL$, $|t|\le1$, on the two sides $(1,t),(t,1)$. Check every $Z=NA+kL$, $-N\le k\le N$: at least one block satisfies
$$2|\det Z|\ge(2Nm+\|L\|)\|\operatorname{adj} Z\|>0.$$
Use $(N,m)=(2048,4200)$ and $(8192,150)$ respectively. A perturbation making $Z$ singular has norm at least $1/\|Z^{-1}\|$ by applying it to a unit null vector. Divide by $N$ and allow $\|L\|/(2N)$ to reach the nearest grid point. Since both blocks of $z$ are singular, $m\|h\|_\infty\le\beta\epsilon$. The full forecast row $c$ therefore costs at most $(\|cB\|_1+\|cU\|_1\beta/m)/|\det M|$ per unit error. The row changes with the forecast; there is no uniform extrapolation guarantee.

**Decode a compatible tape.** Write the twelve entries as affine functions of two free entries $s,t$. Set the six distinct two-by-two minors of each symmetric block to zero. Their quadratic parts span $s^2,st,t^2$ (the [decoder replay](../../examples/atlas/volume_tape/decoder.rs) checks three pivots modulo 101 on every schedule below and on plastic). Thus only $1,s,t$ can remain.

Reduce the minors and their multiples by $s,t$ together, highest degree first. If a linear relation remains, include its two multiples too. This gives the full quotient: with three surviving monomials, multiplication by $s,t$ commutes because both reductions of each mixed cubic agree. With two, substitution leaves one variable satisfying a monic quadratic, or a linear equation if the quadratic terms cancel. With one, the entries are already known. In each case the original minors vanish in this algebra.

Read each free entry as the trace of its multiplication matrix divided by the number of surviving monomials. Indeed the determinant argument gives just one solution even over $\mathbb C$, so every eigenvalue is that entry, even for a repeated solution. No division by a marker coordinate is needed. At the zero pair the algebra still has dimension three.

**When to read in a loop.** For each [shortest return circuit](recurrences/steps.md#what-can-forward-switches-undo) the table gives the first tick when all paired continuations can be forecast: **nonlinear / linear**. Read the six letters in time order, rotate left by the indicated number of places and repeat four times. `T` is plastic and `G` is padded golden $(x,y,z)\mapsto(y,x+y,-z)$.

| Start | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---:|---:|---:|---:|---:|---:|
| `TTGTGG` | 11/14 | 11/14 | 13/14 | 12/15 | 12/14 | 11/13 |
| `GGTGTT` | 12/14 | 11/13 | 11/15 | 11/14 | 12/14 | 13/14 |

**Skip the tick immediately after `GG`.** Count only commands since the start. Indeed $T$ and $G$ differ by a signed permutation of the output, so either gives the same next gain. After `GG` the third gain therefore equals that for `GGG`. On the first two coordinates the symmetric golden block has eigenvalues $\phi,-1/\phi$, so squared lengths under its powers and the dual powers use only $1,\phi^2,\phi^{-2}$. Their polynomial is $x^3-4x^2+4x-1$: the four cumulative gains across this segment satisfy $r_3=4r_2-4r_1+r_0$.

Take the first ten remaining readings for nonlinear decoding or twelve for linear, **except** on deadlines 13 nonlinear or 15 linear, where the last reading moves one tick later. The replay checks the quintics or the nonzero integer determinant respectively. Earlier prefixes have too few independent rows, with these exceptions:

- For a linear deadline of 15 the first twelve retained rows already arrive at 14, but their integer determinant vanishes.
- For a nonlinear deadline of 13 the first twelve ticks hide these differences, in entry order $11,22,33,12,13,23$:

| Start | $X$ | $Y$ | Gap at 13 before scaling |
|---|---|---|---:|
| `GTGGTT` | $(22,10,-2,-15,-1,0)$ | $(-10,-22,2,-15,5,9)$ | 40 |
| `TGGTGT` | $(-18,-10,-2,15,-9,5)$ | $(-2,22,10,9,15,20)$ | 36 |

Each block is singular with negative leading two-by-two minor, hence a realizable difference after scaling. The replay compares all starts: `cargo test --locked --offline --features experimental --example atlas fixed_gains`.

### Can ten derivatives replace ten ticks?

**Yes: five slopes and five curvatures, not a tenth derivative.** Allow continuous paired stretches, each measured from the same starting cell. In fact two opposite stretches per direction give those derivatives exactly, without taking a small difference. These are different commands from the ten consecutive plastic ticks [above](#how-many-fixed-gains-suffice).

Take $W(t)=\exp(tH)$ for a symmetric matrix $H$ with eigenvalues $1,-1,0$. Along the first eigenvector the paired coordinates $(u_1,f_1)$ scale by $(e^t,e^{-t})$. In sum and difference coordinates this is a Lorentz boost with entries $\cosh t,\sinh t$; the second axis gets the opposite boost. The invariant is $u\cdot f$ of [signature $(3,3)$](../atlas/frame.md#frameext--what-a-step-does-to-areas-and-volumes), not a spacetime metric. The measured four-volume is Euclidean and can change.

Since $H^3=H$, the [gain formula](#can-twelve-volumes-predict-a-switch) becomes
$$
r(t)-1=\sinh(2t)\operatorname{tr}(H(P-Q))
+(\cosh(2t)-1)\operatorname{tr}(H^2(P+Q)).
$$
At zero the first derivative is twice the first trace and the second derivative four times the second. For any $t\ne0$ the difference and sum of the two changes at $\pm t$ recover both traces. Undo each stretch by its inverse before the next probe.

**Which five directions?** Choose any five distinct points on $x^2+y^2=2$. Set
$$
a=(x,y,-2)/\sqrt6,\quad b=(-y,x,0)/\sqrt2,\quad n=(x,y,1)/\sqrt3,
\qquad H=aa^\mathsf T-bb^\mathsf T,\quad H^2=I-nn^\mathsf T.
$$
Each matrix family spans five dimensions: its entries span $1,x,y,x^2-y^2,xy$ on the circle. A nonzero combination has at most four zeros (multiply by $e^{2i\theta}$ to get a polynomial of degree at most four in $e^{i\theta}$). The $H$ are perpendicular to $I$ under the trace pairing, the $H^2$ to $D=\operatorname{diag}(1,1,-2)$. Thus invisible differences satisfy
$$\Delta P-\Delta Q=sI,\qquad \Delta P+\Delta Q=tD.$$
Both differences must be singular. For $t\ne0$ that would require $D$ to have opposite eigenvalues $s/t,-s/t$, which it does not. Hence $t=s=0$. The [nine-reading obstruction](#how-many-fixed-gains-suffice) still applies because these derivatives are linear in the two matrices.

**Repeating a direction cannot replace the fifth.** At the four points $(\pm1,\pm1)$ the primal markers $u=e_1,e_2$ with all other slots zero agree at every strength, but their next plastic gains are 1 and 2. The [exact replay](../../examples/atlas/volume_tape/fixed.rs) adds $(7/5,1/5)$ and checks both Gram matrices at $e^t=2$ and its reciprocal. Run `cargo test --locked --offline --features experimental --example atlas fixed_gains`.

### Can one continuous run replace the five directions?

**Yes, if the stretch axes need not be orthogonal.** Keep one generator and read either derivatives of orders **1 through 10** at zero or ten gains at times $k\log 2$, $k=1,\ldots,10$. Either exact record forecasts every paired continuation. No reset or change of generator is needed. With orthogonal axes even the entire curve can fail: under a diagonal stretch the pure primal markers $(1,\pm1,0)$ always have equal gains, but one plastic tick from the start gives $5/2$ and $1/2$.

Choose $V$ with columns $(1,1,1),(1,0,1),(1,1,0)$ and run
$$W(t)=V\operatorname{diag}(e^t,e^{3t},e^{-4t})V^{-1}.$$
The rates sum to zero, so $\det W=1$. Keep the Euclidean measurement fixed: changing the axes of the stretch is a physical change to the probe, not a relabelling. In eigenvector coordinates use $V^{-1}u,V^\mathsf T f$ to form the two outer products, still divided by the **original** $\|z\|^2$. The two Gram matrices are $V^\mathsf TV$ and its inverse. Neither loses a cross term.

For each entry $i\le j$ let $w$ be its Gram coefficient, doubled off the diagonal, and put $m=\pm(\lambda_i+\lambda_j)$ for $\lambda=(1,3,-4)$, positive sign on the primal block. Its weight in $r(t)-1$ is $w(e^{mt}-1)$. Thus derivative $k$ uses $wm^k$, and sample $k$ uses $w(2^{mk}-1)$. For each record the [exact replay](../../examples/atlas/volume_tape/fixed.rs) checks the [ten-row quintic test](#how-many-fixed-gains-suffice) modulo 101, clearing sample denominators by $2^{8k}$. Congruence by an invertible frame preserves rank, so the same uniqueness proof applies. Nine fixed readings still fail.

The ten-sample certificate works for all but finitely many positive spacings $h$: replace 2 by $e^h$. The chosen pivot minor and the quintic determinant are rational functions of $e^h$ and nonzero at 2. A zero or pole of this test alone would not prove a collision.

Twelve of either kind suffice for **linear** recovery: the exponents are $\pm1,\pm2,\pm3,\pm4,\pm6,\pm8$. For derivatives factor out $wm$ from each column to get a Vandermonde matrix. For samples subtract the preceding row, working backwards, and factor out $w(2^m-1)$ to get one on the distinct nodes $2^m$. Neither claim gives a precision guarantee for estimating high derivatives from noisy data.

### Does this work between actual plastic ticks?

**Yes, for every known real constant generator $A$ with $e^A=T$.** The first ten derivatives of the gain along $e^{tA}$ at zero suffice for a nonlinear forecast; twelve suffice linearly. Whole ticks alone cannot tell which generator ran.

Since $A$ commutes with $T$, it preserves the three distinct eigenlines with columns $(1,x,x^2)$ for $x=\rho,w,\bar w$, the roots of $x^3-x-1$. Its rate on the real line must be $\log\rho$ and the other rates are conjugate. Divide the derivative of order $k$ by $(\log\rho)^k$. The normalized rates are now $(1,b,-1-b)$ with $\rho^b=w$. On **every** branch $b$ is nonreal, hence irrational, and [Gelfond–Schneider](https://mathworld.wolfram.com/GelfondsTheorem.html) forces it to be transcendental since $w$ is algebraic.

Use the preceding derivative rows in this complex frame, extending the real dot product **bilinearly**, not by conjugate transpose. The dual column at $x$ is $(x^2-1,x,1)/(3x^2-1)$. Rank and the quintic test now involve rational functions of $b$ with algebraic coefficients. It suffices to show their required determinants are not identically zero.

The [replay](../../examples/atlas/volume_tape/fixed.rs) substitutes $(20,89,93)$ for the roots modulo 101 and **formally** sets $b=3$, reusing the rates $(1,3,-4)$. This reduction respects the root relations: the cubic is irreducible by the rational root test and has nonsquare discriminant $-23$, so adjoining its ordered roots has degree six. Equivalently, adjoin the first root by the monic cubic, the next by the remaining monic quadratic, then obtain the third by negating their sum. These same relations hold modulo 101. The dual denominators and the chosen ten-row pivot minor stay nonzero there. So do the quintic determinant in that pivot chart and the twelve-row determinant. Their numerators and denominators therefore cannot vanish at a transcendental $b$. No logarithm was taken modulo a prime.

**Why specify the winding?** Adding $2\pi i$ to the rate at $w$ and subtracting it at $\bar w$ changes no integer tick. Yet for the pure primal marker $e_1$ the initial slope is $2A_{11}$. It changes because the two spectral projectors have distinct first diagonal entries $(x^2-1)/(3x^2-1)$, already distinct in the reduction. The threshold is independent of winding; the derivative rows are not.

### How much more does it cost to identify the plane?

**One more gain in the worst case, given $P,Q$.** Choose a probe that separates the [remaining lines and hands](#can-twelve-volumes-predict-a-switch). The [seven-gain route](#can-seven-gains-identify-a-moving-plane) works even when several pairs $P,Q$ remain.

Reset or advance each candidate by the known prefix. Move the edges by $X\mapsto(pX)p$ with $N(p)\ne0$. Divide the local gain by $|N(p)|^3$. The [projection formula](recurrences/steps.md#can-seven-volume-readings-recover-the-marked-plane) gives $\|pz\|^2/\|z\|^2$ on the left and $\|zp\|^2/\|z\|^2$ on the right. Their kernels in $p$ are $O\bar z$ and $\bar zO$. Each kernel determines the line; opposite hands never give equal kernels. Thus every pair of candidates differs by a nonzero quadratic in $p$.

Avoid the zeros of these differences and of $N$. With eight candidates there are at most 29 quadratics. Fix the coordinates of $p$ one at a time, leaving each polynomial nonzero in the remaining variables. For each polynomial some nonzero coefficient in those variables rules out at most two choices of the current coordinate. Trying $0,\ldots,58$ therefore suffices at each stage. Even with the hand unknown there are at most sixteen candidates, so $0,\ldots,242$ suffices. This is an exact separation argument, not a noise margin. Zero extra readings cannot work: $E,F$ give unit gain forever under paired steps, but $p=2E+F/2$ scales their left volumes by $4,1/4$.

For the [replay marker](#can-twelve-volumes-predict-a-switch), fix $u=(1,2,-1)$ and take $f=\epsilon(1,1,1)$, $a=\pm1,\pm2$, $b=2\epsilon/a$ for $\epsilon=\pm1$. Counting both hands gives identical paired tapes but **sixteen distinct gains** on reset with $p=(1,(1,2,0),0,4)$. For $p=(1,(1,2,0),0,-3)$ all sixteen gains are $|N(p)|^3=27$ times the marker ratio. The signed cube $-27$ fails: Euclidean volumes are unsigned.

**A reversible probe for a moving list.** Either family below can separate any finite list with a single integral choice. Write $C_p(X)=(pX)p$ and require $g^tv=-1$:

| Split unit $p$ | Undo |
|---|---|
| $(1,v,g,0)$ | Repeat twice: $p^2-p+1=0$, so $p^3=-1$ and $C_p^3=I$. |
| $(0,v,g,2)$ | Use $C_{\bar p}$ once: $(p-1)^2=0$, $\bar p=2-p$. |

Left and right multiplication by $p$ commute by flexibility, and alternativity takes their powers to multiplication by the corresponding powers of $p$. For separation, use the [distance formula](recurrences/steps.md#can-seven-volume-readings-recover-the-marked-plane) with $x=(s,X),y=(t,Y)$, where $s,t$ are the half-sum and half-difference of the scalar slots and $X=(v-g)/2,Y=(v+g)/2$. Two different orthogonal graphs $O,O'$ tie exactly when $y^t(O-O')x=0$. For each real $Y$, $X$ ranges over the sphere $|X|^2=1+|Y|^2$. An affine function vanishing there vanishes everywhere. Varying $Y$ then forces $O=O'$ since $s,t\ne0$.

Start at any integral pair with $g^tv=-1$. The action $(Wv,W^{-t}g)$ for $W\in SL_3(\mathbb R)$ reaches every such real pair: complete each $v$ by two columns in $\ker g^t$ to determinant one. For each pair of candidates choose a separating matrix and factor it into elementary shears by row reduction. Concatenate the words with independent parameters. Each comparison has a separating assignment: set all other words to identity.

**Choose one parameter at a time.** Keep each comparison's own unchosen suffix. Its score difference is nonzero at the current witness and at most quadratic in the next parameter: a shear and its inverse transpose are both affine, and the score is quadratic. For $m$ comparisons, try any $2m+1$ distinct multiples of four. At most $2m$ fail, so fix a common value and continue. This search selects a probe, not a series of measurements. It keeps the starting residue modulo four; to preserve *every* moved marking use the [uniform Wilson family](leech/shell.md#when-does-a-stretch-return-the-additive-lattice).

**Why the list matters.** After `TTGTGG` in time order, $p=(1,-e_2,e_2,0)$ separates all sixteen alternatives above. Yet the two left markers
$$ (2,(1,2,-1),(-1,-1,-1),-1),\qquad (4,(3,4,-3),(1,3,1),3) $$
give the same local gain $42/36$. Without the probe, repeating the block gives identical cumulative gains times 14 through tick eight ($21,18,20,36,34,36,44,78$), then **86 versus 102**. The second marker has different $P,Q$ and was missing from the sixteen. The [edge replay](../../examples/atlas/null_planes.rs) checks the tie, both undo rules and the return of each original edge after three more blocks.

### Can seven gains identify a moving plane?

**Yes, including its hand, without resetting.** Measure cumulative gains through `TTTTTT` or `TTGTGG`. Keep all compatible candidates, advance them by the same six ticks, then choose [one reversible probe](#how-much-more-does-it-cost-to-identify-the-plane) separating the list. Read its gain relative to tick six. This requires exact data; there is no uniform noise guarantee.

**Why the list is finite.** The six rows leave six free coordinates in $P,Q$. Each symmetric block contributes six distinct two-by-two minors that must vanish. Their quadratic parts depend only on the kernel, not on the readings. For both schedules the [rank replay](../../examples/atlas/volume_tape/adaptive.rs) checks six row pivots modulo 101, then rank 12 for the quadratic parts on the 21 quadratic monomials. Multiplying each by each free variable gives rank 56, spanning **all homogeneous cubics**. Invert the same pivot minor over the rationals: these modular ranks certify full ranks there too.

Thus on the solution set every cubic equals a polynomial of degree at most two. Repeated substitution reduces higher degrees as well. At most $1+6+21-12=16$ independent polynomial functions remain. Any finite set of distinct points admits interpolation (choose a linear form distinct on them), so even over $\mathbb C$ there are at most **sixteen pairs**, including for exceptional readings. Keep the real feasible pairs and solve the [scalar squares](#can-twelve-volumes-predict-a-switch): at most eight lines per pair on each hand, hence at most 256 candidates.

**Which probe works on the whole list?** For these two records, either the indicated order-three sandwich or the same $p_*=(0,(4,3,2),(4,-3,-4),2)$ separates **every** survivor. The [Wilson condition](leech/shell.md#when-does-a-stretch-return-the-additive-lattice) for $p_*$ is at the starting lattice, not a promise about the moved one.

| Prefix | Cumulative gains times 14 | Order-three choice $(1,v,g,0)$ |
|---|---|---|
| `TTTTTT` | $21,18,20,27,35,68$ | $v=-e_1,\ g=e_1$ |
| `TTGTGG` | $21,18,20,36,34,36$ | $v=(1,1,0),\ g=(-1,0,-1)$ |

Repeating the sixth command cannot identify the hand. Start with the same
null marker $(1,(1,2,-1),(1,1,1),2)$ on opposite hands. After the two
prefixes, repeating the last tick gives local gain $102/68$ or $44/36$,
respectively, on **both** hands. Check the two transported edge bases with
`cargo test --locked --offline --features experimental --example atlas moving_plane_probe`.
For each record the finite menu consists of that repeated tick and the
three sandwiches below. Choose a sandwich that separates the whole
transported list, not just the two hands of the example marker.

The [certificate](../../examples/atlas/volume_tape/survivors.rs) works directly on markers $z=(s+t,u,f,s-t)$ of squared length 14, so no coordinate has to be nonzero. Start with eight quadratic equations: $s^2-t^2=u\cdot f$, the length and the six readings. Keep separate lists of even and odd monomials, starting with $1$ and the eight variables. At degree $d$ multiply each term kept at degree $d-1$ by each variable. Eliminate products using $x_i(x_jm)=x_j(x_im)$ for every term kept at degree $d-2$, substituting reductions already known. At degree two include the eight equations. Keep the uneliminated products. Through degree nine the new counts starting at degree zero are
$$1,8,28,56,70,56,28,8,1,0.$$
With no new products left, multiplication by each variable is known on both lists.

For the transported marker $z'$ the score $r$ is $|pz'|^2$ or $|z'p|^2$ according to hand: multiply the local gain by the last entry in the table. On the two copies of the 128 even terms together, powers zero through 255 of this score give a square coefficient matrix $A$ of rank **256** modulo $1\,000\,000\,007$ for each record and each of the three probes below. Every elimination uses a minor invertible at this prime, so the same substitutions work over the rationals and the last determinant is nonzero there.

**Read the hand and line without finding the other roots.** Solve $Av=(1,r,\ldots,r^{255})^t$. The constant terms of the two lists must read $(1,0)$ or $(0,1)$. On the indicated hand evaluate the reduced products $x_ix_j$ to get $Y=xx^t$, where $x=(s,u,f,t)$. If $Lx=(s+t,u,f,s-t)$ and $L'x=z'$ includes the six ticks, the initial and current line projectors are
$$LYL^t/14,\qquad L'Y(L')^t/(14\,r_6),$$
where $r_6$ is the sixth cumulative gain. Thus equal scores force equal hands and lines. No independence of the retained functions or simple roots is assumed.

The solve always returns a vector, even for impossible data. Require a real symmetric rank-one initial projector of trace one. Take a nonzero column, scale it to length $\sqrt{14}$ and check the split-null equation, all six gains and the probe score on that hand. Reject on any mismatch.

For example, after six plastic ticks the order-three probe reads $122/68$ on the left or $81/68$ on the right for the same line. Either score recovers the projectors onto $(1,(1,2,-1),(1,1,1),2)$ initially and $(1,(4,3,6),(-1,0,1),2)$ now. For every probe and record the replay checks both projector numerators on each hand and rejects local gain one. It works modulo the same prime: failure there rules out this rational score, since the solve has good reduction. Passing modulo a prime alone cannot certify real membership.

**How far apart are the answers?** The same probe $p_4=(5,(4,4,0),(0,-4,0),-3)$ keeps [every moved Wilson lattice](leech/shell.md#when-does-a-stretch-return-the-additive-lattice) and separates both lists. Allow each of the six true cumulative gains to differ from its tabulated value (entry divided by 14) by at most $10^{-12}$, all at once. For each probe the intervals of possible **local seventh gains** on different handed branches remain farther apart than the gap below. With absolute measurement error at most half that gap, a compatible seventh reading selects one branch. Exact prefixes fix the plane on that branch; uncertain ones need not.

| Prefix | Real dyad pairs | Feasible pairs | Lines counting both hands | Order three | $p_*$ | $p_4$ |
|---|---:|---:|---:|---:|---:|---:|
| `TTTTTT` | 8 | 1 | 16 | 0.014 | 0.117 | 0.117 |
| `TTGTGG` | 12 | 3 | 48 | 0.005 | 0.003 | 0.034 |

The [census](../../examples/atlas/volume_tape/census.rs) factors the dyads as $uu^t,ff^t$ over $\mathbb C$. Write the six reading equations in real and imaginary parts as $F(x)=0$. For each proposed centre $c$ and approximate inverse $B$, integer bounds on the cube of radius $r$ verify
$$|(BF(c))_i|+r\sup_{\rm cube}\sum_j|(I-BF'(x))_{ij}|<r\qquad\text{for each row }i.$$
Changing the six gains moves only the six real constants, each by at most $14\cdot10^{-12}$. The replay adds that bound times the absolute row sum of the corresponding six columns of $B$ to the left side. Thus $x\mapsto x-BF(x)$ still contracts each cube into itself and $B$ is invertible. The unique zeros and their conjugates give sixteen distinct values of $u_1^2$, exhausting the bound. Where conjugation preserves the cube up to independent signs of the two triples, uniqueness makes each triple real or purely imaginary. An imaginary triple gives a negative diagonal; for real triples test $4s^2=14-|u-f|^2$ and $4t^2=14-|u+f|^2$. Both are strictly positive on the feasible pairs. Fix the overall sign by $u_1>0$; vary the signs of $f,s,t$ independently.

Each branch keeps its cube, signs and hand throughout this box of readings. Divide the transported squared length by $68$ or $36$ **with** uncertainty $\pm14\cdot10^{-12}$ in the divisor. Even with $0.001$ error in the last gain, a reading midway between the first two score intervals misses every branch: reject it. Conversely, on `TTGTGG` the [failed probe](../../examples/atlas/null_planes.rs) $(1,-e_2,e_2,0)$ ties two branches at $210/180$ even without error. These are local bounds for two records, not a uniform noise tolerance.

**How small can a common probe be?** To separate both records with an integral norm-one probe preserving every moved Wilson marking, the least squared Euclidean length is **82**, attained by $p_4$. This prices the coefficients, not execution time. Up to sign $p=(a,v,g,b)\equiv1\bmod4$, so $ab=1+v\cdot g\equiv1\bmod16$. With $a^2+b^2+2|ab-1|\le82$ this leaves $(1,1),(5,-3),(-3,5)$. Each vector entry is $0,\pm4$ or $\pm8$.

The [same census](../../examples/atlas/volume_tape/census.rs) finds 173 cheaper choices and 288 at cost 82. The mixed record alone rules out every cheaper one. Start with the two left markers
$$ (2,(1,2,-1),(1,1,1),1),\qquad (4,(3,4,-3),(1,3,1),3). $$
Writing each as $(a,u,f,b)$, add $(b,u,-f,-a)$ for the first and $(a,u,-f,-b)$ for the second. After `TTGTGG` every cheaper probe ties the first left score with either its variant on the right or one of the second pair on the left. The squared lengths are 36 and 180, so compare exactly over denominator 180.

At cost 82 every probe puts two of the 48 mixed score intervals inside a span shorter than $0.035$. Thus the best minimum gap at this cost across **these two records** lies between $0.034$ and $0.035$.

**What the seventh gain buys.** Six cannot always identify the plane: for a fixed past every invertible move and volume ratio is smooth in the original plane, so the [same lower bound](recurrences/steps.md#can-seven-volume-readings-recover-the-marked-plane) applies in motion. After `TTGTGG`, undo the probe and play three more blocks unmeasured. The [return circuit](recurrences/steps.md#what-can-forward-switches-undo) restores each edge without learning its coordinates. That costs 24 ordinary ticks plus two sandwich commands, or three if undoing by repetition.

**Forecasting alone needs no sandwich.** Take twelve steps $S_{31}(t_i)C$, where $C(x,y,z)=(y,z,x)$ and $S_{31}(t)$ adds $t$ times the first coordinate to the third. Setting the first $j$ parameters to one and the rest to zero gives $C^{12-j}T^j$, with exactly the gain of $j$ plastic ticks on the current cell. Thus the [twelve rows](#can-twelve-volumes-predict-a-switch) supply a separating assignment for each two distinct dyad pairs, not necessarily the same assignment for all.

Choose the parameters from left to right. For each pair keep a suffix that separates it after the choices so far. With that suffix fixed, the two moved triples are affine in the next parameter, so the gain difference is at most quadratic and is nonzero at the pair's current witness. Each pair rules out at most two values. For sixteen candidates **any** $2\binom{16}{2}+1=241$ distinct trials per parameter suffice. Evaluate the trials on the list; move the cell only for the chosen values and read once at the end. The seven-reading lower bound is for identification only.

**What movement budget buys 241 choices?** The paired Lucas walk below needs **425 ticks per parameter**, or **469** if the trials must be consecutive and centered at one. These are thresholds for this construction, not lower bounds on arbitrary words or on the number of trials needed for a particular list.

Write $t_i=1-k$. After $T$ we need $S_{31}(-k)$. Use the [direct unit shears](recurrences/steps.md#what-can-forward-switches-undo): adding costs 33 ticks, subtracting 35. Write $B=G^2$. A step by $B$ costs two ticks; $B^{-1}$ costs 22 because the 24-tick return circuit ends with `GG`.

Conjugating the chosen shear by $B^j$ and $B^{-j}$ and composing adds the two shear rows. On the first two axes $B$ has eigenvalues $\phi^2,\phi^{-2}$, so $B^j+B^{-j}=(\phi^{2j}+\phi^{-2j})I=L_{2j}I$. Since $B$ fixes the third axis, the two insertions together apply the signed shear $L_{2j}$ times.

Write $k=d_0+\sum_{j=1}^m d_jL_{2j}$ with signed integer digits and $m$ the highest occupied index (zero for $k=0$). Walk the exponent of $B$ from zero to $-m$, across to $m$ and back to zero. Insert $|d_j|$ shears at both signed indices, only once at zero; subtract for a positive digit, add for a negative one. Pay one tick for $T$, $48m$ for the walk and the price of the insertions. For example, $111=2\cdot47+18-1$ costs 436 ticks instead of the 543 for greedy subtraction $2\cdot47+2\cdot7+3$.

The [replay](../../examples/atlas/null_planes.rs) adds digit units in nondecreasing index order until the price exceeds the cap, keeping the cheapest word for each **distinct** $k$. Opposite units at the same index only waste ticks. Even at 469 ticks no index above eight fits: a nonzero top pair costs at least 66 in addition to the walk. At 424 ticks only 238 values fit; at 425 there are 250. Keeping just $|k|\le323$ leaves exactly 241, including the witness settings. If instead we insist on all $-120\le k\le120$, the last four to fit are $70,81,99,110$ at 469 ticks. The cheaper grid trades a wider range of coefficients for a shorter deadline.

Replay the list bound, probes, census, missed tie and tuned endpoint: `cargo test --locked --offline --features experimental --example atlas moving_plane`.

### Can more ticks buy an integer decoder?

**Proved for a fixed bank.** The state is an integer column of length $d$, advancing by the same integer matrix $T$ each tick. Read the same rows $B$ now and at every tick. Let $L_H$ be the integer row span of $B,BT,\ldots,BT^{H-1}$, starting with $L_0=0$. Right multiplication by $T$ gives a surjection

$$L_H/L_{H-1}\longrightarrow L_{H+1}/L_H.$$

It sends the denominator into $L_H$ and the newest rows onto all new generators modulo $L_H$. Thus a pause in rational rank growth ends **rank** growth. It need not end integer gains. At equal rank the nested lattices have the same saturation (integer points in their rational span). If $I_H$ is the product of the positive Smith factors, then $I_H/I_{H+1}=[L_{H+1}:L_H]$. Each such finite drop divides the preceding finite drop by the surjection. A drop of one means permanent closure. In any case $L_d=L_{d+1}$ by the integer characteristic equation of $T$.

Full rank first gives a unique rational decoder on compatible readings. An integer **linear** decoder needs every coordinate row, hence full rank and index one. To certify closure directly, give [`IntegerImage`](../../src/experimental/integer_lift.rs) the **transpose** of the stack and lift each row of $BT^H$. The witnesses express the next readings as whole combinations of earlier ones. Try the coordinate rows instead for a decoder. Overflow proves neither membership nor exclusion.

**Checked.** [Replay](../../src/experimental/bridge/wait.rs): `cargo test --features experimental --lib bridge::wait`.

- For a companion history of length $2m$, use primitive rows $e_0,e_0+2e_m$ (positions from zero). Subtraction supplies $2e_{m+i}$ alongside $e_i$ for $0\le i<m$. Rank first reaches $2m$ at $H=m$. Later second rows add nothing beyond the new first rows: twice any integer row is already available. Thus $I_H=2^{2m-H}$ from $m$ through $2m$. Only the last snapshot buys an integer decoder. The replay takes $m=3$.
- For $T=\mathrm{diag}(1,-1)$ and rows $(1,2),(1,10)$ the factors go from $(1,8)$ to $(1,4)$ and stop. Over every field the rank stays put: one in characteristic two, two otherwise. The second tick adds a row, but even forever the second coordinate alone is unavailable. Append an unread third coordinate and the same closure leaves a rational direction missing too.
- Read that pair at ticks 0 and 2 and nothing changes, yet tick 3 halves the index. The equality at 2 certifies closure for the **stride-two** schedule only. Changing the bank can likewise add a coordinate after closure.

### Which reading replaces one that loses integer information?

**Proved: divide out its defect at once.** Read rationally independent integer rows $a_1,a_2,\ldots$ one at a time, without knowing later rows. Let $S_{i-1}$ be the saturation of the rows read so far, kept as an ordered basis $b_1,\ldots,b_{i-1}$ of rows actually read. The quotient of all integer rows by $S_{i-1}$ is free. Let $d_i$ be the gcd of the coordinates of the image of $a_i$ there. If $d_i=1$, read $a_i$. Otherwise, since $b_1,\ldots,b_{i-1}$ extend to a basis of all integer rows, there are unique residues $c_j$ modulo $d_i$ making

$$b_i=\Bigl(a_i+\sum_{j<i}c_jb_j\Bigr)\Big/d_i$$

integral. Read $b_i$ instead, with each $c_j$ centered. Its image is primitive, so $b_1,\ldots,b_i$ is a basis of $S_i$.

**Each divisor is the index its original prefix gains.** Let $P_i$ be the integer span of $a_1,\ldots,a_i$ and $g_i=[S_i:P_i]$, the product of its positive Smith factors, with $g_0=1$. A combination of $a_1,\ldots,a_i$ lies in $S_{i-1}$ only if the coefficient of $a_i$ vanishes, so $P_i\cap S_{i-1}=P_{i-1}$. With $S_i/S_{i-1}\cong\mathbb Z$ this gives

$$0\to S_{i-1}/P_{i-1}\to S_i/P_i\to\mathbb Z/d_i\to0,\qquad d_i=g_i/g_{i-1}.$$

The readings actually taken have index one after every prefix. A full-rank square stream therefore ends with $|\det|=1$, whereas the original rows have $|\det|=\prod_i d_i$.

**It is a new reading, not post-processing.** Exact values could be divided afterwards by the same formula, but residues cannot. Modulo a prime $p\mid d_i$ the proposed residue $a_i\equiv-\sum_jc_jb_j$ repeats earlier ones. Take a vector on which $b_1,\ldots,b_{i-1}$ vanish modulo $p$ and $b_i$ does not. Two starts differing by it give the same residues through $a_i$ but different $b_i$. A restricted probe bank need not contain the probe behind $b_i$.

**Keeping every prefix is not the fewest changes.** Read the [closed Wilson walk](leech/shell.md#can-a-closed-walk-reveal-the-entire-starting-state) with row $3t+s$ reading slot $s$ at instant $t$, from zero. The original prefixes of 19 through 24 rows have indices $1,3,9,63,189,3969$. So the rule changes rows 19–23 (the last two readings at instant 6 and all three at instant 7), with divisors $3,3,7,3,21$. The new probes have squared lengths $4,4,10,4,8$. That is five changes, whereas rank 20 modulo 3 forces at least four and four shortest replacements suffice. On the [modified triple](leech/shell.md#which-readings-can-a-replacement-probe-repair) the rule replaces only the middle readings at instants 6 and 7, each with divisor 3.

**Checked.** [`integer_lift::saturate`](../../src/experimental/integer_lift.rs) applies the rule with checked column reduction. Its test covers all $4^9$ integer $3\times3$ matrices with entries in $\{-1,0,1,2\}$: divisors against ratios of gcds of maximal minors, dependent rows dropped, unchanged rows when $d_i=1$, and kept prefixes with the same rational span and index one: `cargo test --features experimental --lib integer_lift`. The [walk replay](../../examples/pump_entry/hermitian_corner/prefix.rs) certifies the prefix indices by Cramer's rule: each reading is a whole combination of the kept rows up to its own. Run `cargo test --features experimental --example pump_entry three_shortest_probes`.

### When does one orbit stop helping?

**Proved.** For one row followed at every tick, the first rational dependence already closes its **integer** span. The first monic relation on the row divides the integer characteristic polynomial over the rationals (divide and use minimality). Gauss's lemma makes its coefficients integers. Shift that relation to get every later row. This argument does not apply to a bank of several starting rows.

**Example: two cycles in $A_{24}$.** Use a variable state and signed pairing probes, not just the return of a single fixed input. In the zero-sum space on 25 coordinates let $A$ be the integer vectors. Adjoin

$$w=e_0+\cdots+e_4-\tfrac15\mathbf1,\qquad L=A+\mathbb Z w.$$

Here $w$ pairs integrally with every root $e_i-e_j$, has square four and has order five modulo $A$. The basis $e_i-e_{24}$ for $0\le i<24$ has Gram matrix $I+\mathbf1\mathbf1^t$ of determinant 25. Thus $L$ is even and unimodular, the $A_{24}$ Niemeier lattice: in the four other cosets the coordinates are all congruent modulo one to $\pm1/5$ or $\pm2/5$. At fixed sum, transferring a unit between coordinates more than one apart lowers the square, so their minimum squares are four and six. No new roots appear. Replace the last basis vector by $w$ to get a basis of $L$: the coefficient of the omitted vector in $5w$ is $-1$.

Rotate two blocks of sizes $q,r=25-q$. Probe $e_{i\bmod q}-e_{q+(i\bmod r)}$ at tick $i$ starting at zero. With $d=\gcd(q,r)$, an edge occurs exactly when the two local labels agree modulo $d$, by the Chinese remainder theorem. This gives $d$ connected complete bipartite graphs. Path sums supply all differences within each component, so the rank is $25-d$. The first $25-d$ probes already generate the lot by the one-row result.

**Checked.** For $q=10$ rank stops at 20. For $q=11,12$ the rows generate all of $A$, but the pairing map on $L$ still has index five by unimodularity. Every compatible tuple determines **one** state. For an impossible tuple, report one whenever the left label is zero and zero otherwise. The unique rational answer is $e_0-\mathbf1/25$, whose pairing with $w$ is $4/5$. Five times that tuple is possible. No extra root can complete the decoder. If available, one measurement against $w$ does: the probes now generate $L=L^*$, including every coordinate functional. [Replay the integer certificates](../../src/experimental/bridge/wait/glue.rs): `cargo test --features experimental --lib bridge::wait::glue`.

### Can one new rotating probe recover the four missing directions?

**Proved.** For the $10+15$ split, assume we may add signed pairings against any vectors of $L$, not just roots. Besides the original orbit we need **five scalar readings**, obtainable from **two rotating probes**. Four scalars can restore uniqueness for compatible data, but not recovery by integer combinations. Even unlimited readings of one new rotating probe cannot do that.

Let $B$ be the old probe span. Number the five components $0,\ldots,4$ by common residue. Map $x=a+kw$ to its five component sums $s_j$ and its class $k\bmod5$. Each component contains five labels and exactly one of $0,\ldots,4$, so $w$ contributes zero to every sum. Thus

$$L/B\ \cong\ \{s\in\mathbb Z^5:\textstyle\sum_j s_j=0\}\ \oplus\ \mathbb Z/5.$$

Indeed zero class puts $x$ in $A$, where zero component sums mean exactly a sum of within-component differences. The four bridges $e_j-e_{j+1}$ for $0\le j<4$ give the successive differences generating the first summand; $w$ gives the second. Modulo five the quotient has dimension five, so four extra vectors cannot generate it. With just the bridges the probes generate $A$ at index five in $L=L^*$.

The bridges are the first four rotations starting with $e_0-e_1$. Why not choose a single probe that mixes a bridge with glue? Rotation cycles the sums and fixes the glue class, since the rotated $w$ differs from $w$ by a root-lattice vector. Both $k$ and $\sum_j j s_j$ modulo five are invariant: shifting the indices adds $\sum_j s_j=0$ modulo five. They are independent, as seen on $w$ and the first bridge. Every rotation of one probe therefore has the same pair of values and together they span at most a line in this two-dimensional image. The [integer replay](../../src/experimental/bridge/wait/glue.rs) checks the bridge index and recovers every coordinate after adding $w$ once.

### How many contacts must each end supply in three ticks?

Take [three affine $E_8$ ends on one shared wall](ladder/lattice.md#what-crosses-when-a-reflection-chain-actually-joins-the-ends), `Cartan::affine_e8_ends(3)`: end $b$ has nodes $9b$ to $9b+8$, the shared wall is node 27. The state is an integer column of root coordinates moved by the lap. Its form has rank 26, with the two differences of null roots as radical, so readings act on a 26-dimensional quotient. Contact $i$ at tick $t$ reads the signed pairing $(AT^tw)_i$. Contacts on different ends are always perpendicular, and contacts on one end are perpendicular when not adjacent. Each end has 36 perpendicular triples.

**Proved.** A full-rank reading by contacts on the ends at ticks 0, 1 and 2 needs at least three contacts on **every** end, whatever the others read. Vary the state on one end's nine coordinates only. A reflection changes just its own coordinate, reading its neighbours. Through tick two the other ends' coordinates, and every pairing of their contacts, see the variation only through the shared coordinate after laps one and two: two scalars. Two contacts on the varied end add six readings. Eight functionals leave a nonzero integer variation of nine coordinates unread. It is not in the radical: on one end only multiples of its null root pair to zero with that end, and the null root pairs to $-1$ with the shared wall. So nine perpendicular contacts on the ends reach rank 26 in three ticks only three to an end.

**Checked.** Every pair on one end stays below rank 26, even beside all eighteen contacts of the other ends. Of the $36^3=46{,}656$ ways to give each end one perpendicular triple, 4,092 reach rank 26 and 297 decode integrally, with index one on the quotient. Relabelling the ends commutes with the lap, so each multiset is computed once. Local labels $(0,5,8)$, $(2,4,7)$ and $(2,4,8)$ decode integrally from their first 26 readings, taken by tick, then end, then label. The one relation among all 27 readings is

$$\begin{array}{rrrrrrrrr}
0&6&3&4&-4&-1&-1&1&-6\\
6&6&6&2&-5&-2&1&2&-2\\
0&6&6&3&-6&-3&0&3&-1
\end{array}$$

one row per tick. At a nonzero coefficient the relation restores a lost reading by one exact division and detects a single error, but cannot locate it. At the first, nineteenth and twenty-fifth readings the coefficient is zero, so even a single error there goes undetected.

**Which bank protects the most marked losses?** The displayed bank already attains the maximum: **24 recoverable positions, five of index one**. There are 24 labelled banks tied at that optimum. If avoiding division matters more than coverage, 15 banks protect 14 positions, all with unit coefficients.

| Recoverable out of 27 | 2 | 4 | 5 | 14 | 16 | 18 | 19 | 23 | 24 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Of those, index one | 2 | 4 | 5 | 14 | 8 | 2 | 1 | 5 | 5 |
| Labelled banks | 126 | 60 | 24 | 15 | 12 | 6 | 6 | 24 | 24 |

Choose a lattice basis of the quotient. The 27 signed row-deletion determinants of the resulting $27\times26$ matrix give a relation by cofactor expansion. Their gcd is one for an integral bank, so this is the primitive relation up to sign. A zero drops rank. A nonzero coefficient of magnitude $m$ leaves index $m$: compatible readings determine one state, but only $m=1$ accepts every integer tuple. The replay takes the relation from the last left Smith row, weights each multiset by its distinct end permutations and checks all 27 deletions directly for the displayed bank.

**One wrong integer, location unknown.** Keep those same nine contacts. **Five complete ticks are necessary and sufficient**, counting tick zero. In four ticks the state $e_3-e_1$ on the first end (zero-based node labels) gives ones at readings 1 and 28 and zeros everywhere else. A report with just the first one could come from zero with reading 1 changed, or this state with reading 28 changed. This also explains why the first three ticks alone cannot even detect the first error.

For five ticks express the final 19 rows as integer combinations $D$ of the first 26. Subtract their predictions: the check matrix is $[-D\mid I_{19}]$. An error of size $a$ in slot $i$ gives $a$ times column $i$, including when the bad value is itself a check. The [exact replay](../../src/experimental/bridge/wait/ends.rs) finds all 45 columns nonzero with distinct directions over the rationals by cross multiplication. A zero residual means no change under the one-error promise. Otherwise match the direction, divide one nonzero component to recover the signed error, and subtract it. The test exercises both signs at every slot and the unchanged report.

Distinct directions are necessary too. Proportional columns give two different single-slot errors with the same residual after clearing denominators. The difference of the **errors** is then a valid history because every integer choice of the first 26 readings lifts. Adding the second error to that history gives the same report as adding the first error to zero.

**Perpendicular is not complete.** The three centres, label 0, are pairwise perpendicular, yet their rank is 19, 20 and 20 after nine, ten and eleven ticks. By the fixed-bank closure above, that pause ends growth for good. Their sum reads all ten diagonal directions. Each difference of two centres repeats every five laps, so it reads only the $(x-1)\Phi_5$ part of a block difference, whose [law](ladder/lattice.md#what-crosses-when-a-reflection-chain-actually-joins-the-ends) on the positive quotient is $(x^2-1)\Phi_3\Phi_5$. The $\Phi_2\Phi_3$ modes stay dark: three directions in each of two independent differences, the missing six. [Replay](../../src/experimental/bridge/wait/ends.rs): `cargo test --features experimental --lib bridge::wait::ends`.

**Repairing the centres.** Keep all three. No number of extra contacts on just one end suffices. Put $h=(0,-1,0,0,1,0,1,0,1)$ on one untouched end, $-h$ on the other and zero elsewhere. Descending reflections negate this state: the two tips cancel at the shared wall, and on each arm the already negated outer neighbour cancels the inner one. At the centre the three changed neighbours sum to zero. Thus the centres and the equipped end read zero forever, although label 1 on the first untouched end reads $-2$ initially.

Add one contact on each of **two distinct ends**. Labels 1, 2 and 4 touch the centre and are excluded. Up to exchanging ends, these are the first full-rank snapshot counts from tick zero. **Every success already has index one** then.

| Local labels | 3 | 5 | 6 | 7 | 8 |
|---|---:|---:|---:|---:|---:|
| 3 | never | never | never | never | never |
| 5 | | 8 | 7 | 6 | 6 |
| 6 | | | 7 | 6 | 6 |
| 7 | | | | 7 | 6 |
| 8 | | | | | 7 |

Five contacts give at most 25 readings in five snapshots. Labels 5 and 7 reach rank 25 there and 26 at six, so six is fastest. The [replay](../../src/experimental/bridge/wait/ends.rs) stops each failed pair at a repeated rank: 24 for two 3s, 25 for exactly one. This rules out rational recovery, not merely a change of integer index.

### Which three contacts work with or without the shared poles?

Now install just **three contacts in total**, not three on each end. Choose any three mutually perpendicular end walls, even if an end goes unread. Keep the contacts fixed and read from tick zero. If the initial [pole coordinates](ladder/tips.md#two-equations-for-the-readings) $u,v$ are supplied, subtract their known contribution at every tick. That leaves 24 finite-root coordinates. Otherwise all 26 coordinates must be recovered from the contacts alone.

**Checked.** Of the 2,349 labelled choices (453 up to permuting ends):

| Readings | Full rank | Of those, index one |
|---|---:|---:|
| Eight snapshots, poles supplied | 260 | 76 |
| Nine snapshots, poles unknown | 330 | 210 |
| Unlimited snapshots, poles unknown | 1,295 | 990 |

Full rank fixes a compatible state uniquely. Index one means integer combinations of the readings suffice. **63 choices** give index one in both short experiments. For example, put a medium leaf (label 3) on the first end and long tips (label 8) on the other two. With the poles supplied, eight snapshots suffice. Without them, keep those same readings and add just the leaf and the first tip at tick eight.

**Why waiting has a limit.** The 24 finite roots, the first tip $w-\theta_1$ and the shared wall $f-w$ form an integer basis: the last two recover $w$ and then $f$. The lap on this lattice is integral. Its monic degree-26 characteristic polynomial expresses every later row in the integer span of the first 26 snapshots. So 780 more choices reach index one by waiting beyond nine snapshots, but **305** full-rank choices stop at index eleven.

**One repair for all 305.** These are exactly the triples on at least two ends using only labels 4 through 8. One contact per end gives $5^3$ choices. A pair and a single give $6\cdot6\cdot5$: choose the two ends in order, a nonadjacent pair on the five-node path, and the single label. Putting all three on one end misses a difference of the two unread ends even over the rationals. The replay checks the criterion in both directions against every class above.

Take the [silent tip state](ladder/tips.md#eight-readings-per-tip-and-two-more-numbers): $(u,v)=(1,2)$ and $(-5,1,-2,6,-4,-3,-2,-1)$ in each block. Its signed readings on labels 0 through 8 are $(-5,7,-5,14,0,0,0,0,0)$ on every end, and $-1$ on the shared wall. Each lap doubles them modulo eleven. All 305 row lattices therefore lie in the same index-eleven kernel: the integer rows pairing to zero with this state modulo eleven. Their measured index forces equality. Equivalently, the state spans the whole missing line modulo eleven.

Thus each complete history can reproduce every other one by integer combinations. To recover the state integrally, add **one reading at any tick** of label 0, 1, 2 or 3 on any end, or of the shared wall. It generates the missing quotient since two is invertible modulo eleven. No reading of labels 4 through 8 can do so. This is a test for the complete history, not for nine snapshots. Replay both the [census](../../src/experimental/bridge/wait/ends.rs) and the [state](../../src/experimental/cartan/tips.rs) with `cargo test --features experimental --lib -- bridge::wait::ends cartan::tips`.

### Can nine snapshots survive two losses?

**Yes, with three extra readings of the shared wall.** Fix one contact per end and read all three at ticks 0 through 8. Also read the wall at the first $h$ ticks. Of the $9^3$ labelled choices, these counts recover every state over the rationals:

| $h$ | Intact | Any one reading lost | Any two lost |
|---:|---:|---:|---:|
| 0 | 330 | 0 | 0 |
| 1 | 458 | 96 | 0 |
| 2 | 485 | 349 | 0 |
| 3 | 485 | 430 | 24 |

The 24 are the permutations of $(1,5,6),(2,4,6),(2,5,6),(4,5,6)$. Thirty readings are necessary **in this family**. For $(1,5,6)$ a tenth snapshot instead of the three wall readings fails. So do five snapshots of labels 1 and 5 on every end.

At rank 26 take a basis of row relations as checks. Two missing readings are recoverable exactly when their check columns are independent. Thus protection against any two losses also [corrects one unknown error](#how-many-contacts-must-each-end-supply-in-three-ticks): its residual points along the faulty column.

For $(1,5,6)$ the [replay](../../src/experimental/bridge/wait/ends.rs) finds index one after only 401 of 435 pair deletions. The rest leave indices 2 through 5, so division can be necessary. Number the readings from zero in time order, appending the wall readings last. Losing 1, 6 and 13 together drops rank to 25. Run `cargo test --locked --offline --features experimental --lib three_shared_wall`.

### Does a redundant port add whole-number states?

The [joint reading](../../src/experimental/ports/joint.rs) takes whole windows of a shared least law, not a supplied source or filters. For order $d$ and stride $h$, stack the windows at starts $0,h,\ldots,(d-1)h$ of every port. The windows use the original coordinates; the available shift between them is $T^h$. Cayley–Hamilton for that integer matrix puts every later scheduled window in the same integer span. Taking every sixth **scalar** and then fitting a law would change the coordinates as well.

**Checked example.** Start plastic $P=T^3-T-1$ at $(1,0,0)$. Its first three windows form an integer basis. Give the reader only the outputs of $f=T-2$ and $g=T^2+2T+3$. Each port can be recovered from the other by a rational filter since $fg=-5$ modulo $P$. On consecutive starts their Smith factors are $(1,1,5)$ and $(1,5,5)$. The second index is **25**, but a gain of **five** suffices. Together the factors are $(1,1,1)$: modulo $T-2$ the remaining relations are $P(2)=5$ and $g(2)=11$, coprime. Each port contributes something the other lacks.

At starts 0, 6 and 12 the joint factors become $(1,1,5)$. In local window coordinates $(a,b,c)$ every scheduled row satisfies $-2a-b+c=0\bmod 5$. The first port one tick later breaks this congruence. Waiting for more scheduled readings cannot. There is no way to generate the finer lattice by integer combinations of the scheduled rows.

To exhibit a common reading, try a seed in the joint lattice. Its scheduled orbit lies inside by closure, so matching rank and index prove equality. Matching Smith factors **without** containment would not. A search refusal leaves the measured index intact. A generator is not an identified cause: advancing the source by one tick and multiplying both filters by $T^{-1}=T^2-1$ leaves the tapes unchanged. Tripling both outputs on consecutive ticks gives $(3,3,3)$, index 27. The same counts would come from tripling the source. [Replay](../../src/experimental/ports/joint/tests.rs): `cargo test --features experimental --lib ports::joint`.

### Which extra reading repairs stride six?

Now fix the **scalar probes** rather than inferring ports. On the uninterrupted plastic clock $T(a,b,c)=(b,c,a+b)$ let $x_t$ read the first coordinate at age $t$, and $f_t=x_{t+1}-2x_t$, $g_t=x_{t+2}+2x_{t+1}+3x_t$. The phase and law are known; there are no intervening inputs.

**Proved.** The raw stack $(x_0,x_6,x_{12})$ has rows $(1,0,0),(1,2,1),(5,9,7)$, determinant 5. In the paired stack $(f_0,g_0,f_6,g_6)$ the first three rows $(-2,1,0),(3,2,1),(-1,-2,0)$ have determinant $-5$ and $g_6=7f_0+9g_0+6f_6$. Both determine the state uniquely over the rationals. Five is the **index**, not the number of possible states.

**Unique on the image does not mean decodable by an integer matrix.**
For each stack let $(p,q,r)$ be its first three readings. The raw inverse
needs $5b=7q-2p-r$; the paired inverse needs $5a=-2p-r$. Once that
division is exact the first two rows give the remaining coordinates
without division. For every $p,q\bmod 5$ exactly one $r\bmod 5$ works:
25 of 125 triples in either case. The paired fourth reading must still
agree **exactly**; adding five leaves every residue modulo five
unchanged but breaks the row relation.

An integer left inverse on the whole reading space would remain a left
inverse modulo five, impossible by the lost directions below. This is
the distinction in [Sontag, p. 24, Remark 1.3 and Definition 1.8](https://sontaglab.org/FTPDIR/sontag_minimal_split_realizations_systems_over_rings_information_control1978.pdf):
even $x\mapsto2x$ is injective on the integers without an integer
linear left inverse. His split system requires a projective state
module and reachability of both the system and its dual. Here we test
only the observation map, not reachability. Keep the divisibility
check for exact records; for a division-free decoder, change the schedule.

**An interval can settle a sign without settling the count.** Fix $x_0=3,x_6=1$. Then $c=-2-2b$ and $x_{12}=1-5b$. Keep only integers of that form in the reported interval. `[2,4]` is impossible. `[0,4]` leaves only $(3,0,-2)$. `[-4,1]` also admits $(3,1,-4)$: either way $c<0$. Widen to `[-4,6]` and $(3,-1,0)$ makes even that decision uncertain.

For the sign alone in `[-4,1]`, spend nothing more. For the exact count, one extra reading $x_1=b$ suffices. Take it at tick 1 and keep it until tick 6 to decide six ticks earlier. Waiting for the interval at tick 12 does not bring back an unrecorded $x_1$.

Modulo five the raw rows kill $u=(0,1,-2)$, the paired rows kill $v=T^2u=(-2,1,-1)$. Each stack therefore generates the entire lattice of rows killing its direction: both that lattice and the stack have index five. A single row outside it generates the missing quotient of prime order. Since $T^6u=3u\bmod5$, likewise for $v$, advancing six ticks never changes which rows work.

| Existing stack | Ages modulo six where one more reading gives an integer decoder |
|---|---|
| Raw | $x$: all except 0; $f$: all except 2; $g$: none |
| Paired | $x$: all except 4; $f$: all except 0; $g$: none |

Indeed $x_0,\ldots,x_5$ on $u$ give $(0,1,-2,1,-1,-1)$. Take differences as above for $f$, and shift by two ticks for $v$. The first $g$ vanishes modulo five and $g_{t+1}-2g_t=-5x_t$, so no number of extra $g$ readings helps.

**Checked.** Add $x_1$ to the raw schedule: $a=x_0,b=x_1,c=x_6-a-2b$. Add $f_1$ to the paired schedule: $a=g_0-f_1+2f_6,b=f_0+2a,c=f_1+2b$. These integer identities do not authenticate receipts. Before extension, raw readings must satisfy $x_{12}+2x_0-7x_6=-5b$. Thus $(0,0,1)$ is impossible, but changing the last zero to five passes and decodes to $(0,-1,2)$. Paired readings $(0,0,1,6)$ satisfy the row relation but violate $f_6=3f_0\bmod5$. [Replay all phases and both decoders](../../src/experimental/bridge/wait/stride.rs): `cargo test --features experimental --lib bridge::wait::stride`.
