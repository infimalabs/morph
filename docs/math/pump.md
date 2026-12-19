# The pump: a rest, a tick, a boundary

Start with a current value $x$ and a signed parameter $q$. In the forward family, $q$ selects the polynomial $f_q(x)=x^3-qx-1$. A [root](https://dlmf.nist.gov/3.8.i) solves $f_q(x)=0$; it is a fixed point of the [Newton step](https://dlmf.nist.gov/3.8.ii) only where the update is defined. One step computes the next iterate $x-f_q(x)/f'_q(x)$ from the current value, which need not already be a root.

Repeat Newton steps with the parameter fixed to seek a root, or vary the parameter to study how the iterates respond. Neither operation supplies new measurements. A separate linear recurrence (the *carrier*) can use those iterates as inputs; it is not solving the cubic. Values are dimensionless and real unless a finite reading is specified.

## Which pump check do I run?

Choose the verdict first. A root, a state return, a carrier gain and a timely decision are different outputs.

| Need | What to check and what it buys | Where to stop |
|---|---|---|
| **Find a root or check one Newton step** | To make $r>0$ a root of the forward polynomial, use $q=r^2-1/r$. To take a step from the **current** $x$, check $3x^2-q$. From $x=1$ the next iterate is $3$ at $q=2$, undefined at $q=3$, and negative just above $3$. [Root chart](#set-the-rest-do-not-mistake-it-for-a-trajectory) · [entry proof](../proofs/pump/entry.md) · test `entry_distinguishes_the_pole_from_a_throw_and_from_invalid_input` (library). | A zero derivative makes the raw step undefined. A negative next iterate can be valid. Invalid input and unrepresentable arithmetic are separate numerical failures. Choosing a parameter that fixes $r$ does not guarantee a step from another $x$ or predict the next measurement of a plant. |
| **Prove a cycle of iterates** | Map each stage box into the next, including back into the first. Exclude poles, require disjoint boxes and bound the full-return derivative below one in magnitude. The [exact quintic certificate](../research/phase/pump/starts.md#does-a-rational-quintic-charge-still-trap-nearby-starts) traps a prime period-two orbit for $q\in[1.3199,1.3201]$. | It refuses a box containing the positive pole. Iterates that look close do not prove a return; the certificate only covers the stated boxes and parameter interval. |
| **Classify the driven linear recurrence** | For the ordered determinant-one product $M$, $\lvert\operatorname{tr}M\rvert<2$ is elliptic and $>2$ hyperbolic. At equality distinguish $\pm I$ from shear. `off_center_lock` checks [certified periodic returns](../research/phase/pump/starts.md#does-the-carrier-keep-its-type-off-center). | For one nonzero input $u$, measure $\lVert Mu\rVert/\lVert u\rVert$ instead. Even an [exactly repeating elliptic lap](#can-one-running-pump-choose-the-mode-of-a-carrier) can increase length. Check that both the Newton iterate and the position in the parameter sequence return before treating the lap as periodic. |
| **Check that a stretch is Salem** | A rational trace limits gains to degree at most two. The trace at the original period-three center fails algebraic integrality. At the negative root for the **reciprocal** family with parameter $+3$, the gain instead has a [degree-six Salem magnitude](../research/phase/pump/starts.md#what-does-a-signed-three-drive-do-with-a-two--or-three-tick-delay), about $2.4754121$; replay `signed_delay`. | The Salem claim applies to the gain's magnitude at that algebraic root, not to every hyperbolic product, nearby parameters or the whole alternating sequence. |
| **Undo a trajectory with known inputs** | Keep two states per delay phase and the parameter sequence. The [delayed pair](../research/phase/pump/starts.md#what-does-a-signed-three-drive-do-with-a-two--or-three-tick-delay) recovers its earlier sample with the same kick in reverse input order; replay `signed_delay` for both delays and pole refusal. | This reverses the extended state, not the scalar Newton map. Negating the parameter or choosing the reciprocal polynomial is not undo. |
| **Decide whether to switch on readings** | Equalize available readings, arrival times and action costs, then score in held-out trials. In the [matched replay](#do-two-resets-earn-a-timely-change-decision) the plain residual beat reset/carry, the shape rule and the other controls at the stated tariffs. Replay `matched_causal_pump_detectors`. | A late reply cannot settle a past action, and a near-zero fit need not identify the polynomial. This comparison buys no sensor access and does not authorize deployment. |

For a Rust replay, substitute the test name for `FILTER` in `cargo test --locked --offline --features experimental --example pump_entry FILTER`; for the library entry test use `--lib` instead of `--example pump_entry`.

## Set the rest; do not mistake it for a trajectory

In the [signed family](pump/unified.md) $L_{a,b}(x)=x^3+ax^2+bx-1$, a charge $q$ selects $F_q=L_{0,-q}$ forward and $R_q=L_{q,0}$ in the reciprocal orientation. Thus a positive command puts a negative coefficient on $x$ forward and a positive coefficient on $x^2$ in reverse. Write $f_q=F_q$ for the forward residual. A positive rest $r$ satisfies

$$q=Q(r)=r^2-1/r,\qquad Q'(r)=2r+1/r^2>0.$$

The end limits are $-\infty,+\infty$, so each charge has exactly one positive rest. At $q=0,1,2$ these are $1,\rho,\varphi$; at 2 the polynomial factors as $(x+1)(x^2-x-1)$. For a **reciprocal** reading $z=1/r$, the same charge is $Q(1/z)=z^{-2}-z$ and $z^3+qz^2-1=0$. This is how the two orientations are related. Negating $q$ is a different command. Reading $Q(x)$ from a moving state gives the charge that *would hold it*, not necessarily the charge that brought it there.

**One genuine inflection.** $Q''(r)=2-2/r^3$ changes sign at unity, so the inverse chart has $r''(q)=-Q''(r)/Q'(r)^3$ changing sign at $q=0$. This is an inflection of the **calibrated static response** on linear axes. In the coordinate $u=\log r$ even the forward second derivative changes to $4e^{2u}-e^{-u}$. Neither locates a bend in an unrelated time series. [Static chart](../proofs/dial.md).

## Drive the state; price entry before settling

The [implemented tick](../../src/experimental/pump.rs) is one [Newton–Raphson iteration](https://dlmf.nist.gov/3.8.ii) at unit gain. For current signed state $x$ and newly commanded $q$, put $m=3x^2-q$. Where $m\ne0$, the fixed-point equation $N_q(x)=x$ is equivalent to $f_q(x)=0$:

$$N_q(x)=x-f_q(x)/m=(2x^3+1)/m,\qquad m\ne0.$$

For $x>0$ the numerator is positive. Thus $q<3x^2$ gives a positive landing, equality a pole, $q>3x^2$ a throw to the negative side. This threshold depends on **the old state**. It is neither an inflection test nor a forecast that the state will stay negative. Keep the charge fixed and eliminate it via $Q(r)$:

$$m\,[N_q(x)-r]=(x-r)^2(2x+r).$$

A positive start with $m>0$ therefore lands at or above $r$. Above $r$ both $f_q$ and $m$ are nonnegative with $m>0$; hence $r\le N_q(x)\le x$ and subsequent ticks converge to $r$. With varying $q\in[a,b]$, the weaker guarantee $x\ge r(a)$ persists if $b<3r(a)^2$; apply the same identity once at each new charge. It does not imply convergence to one rest. [Entry and invariant](../proofs/pump/entry.md).

**Try a perturbation.** At $q=0$, start at $5/4$ rather than the rest $1$. One tick gives $157/150$: the error falls from $1/4$ to $7/150$, not to zero. Changing the command is not the same perturbation. From unity a $+2$ tick gives 3, $+3$ refuses, and $+\pi$ throws. A finite implementation can also refuse overflow or a represented zero denominator.

For a hypothetical damped update $F_{q,\lambda}=x-\lambda f_q(x)/m$ (the implemented tick has $\lambda=1$), its state/input Jacobian row is

$$\left(1-\lambda+\lambda\,6x f_q(x)/m^2,\quad \lambda(2x^3+1)/m^2\right).$$

At a simple rest it becomes $(1-\lambda,\lambda r/m)$. Holding the input fixed, $0<\lambda<2$ is locally contractive, $|1-\lambda|>1$ repels, and the linear test alone is inconclusive at magnitude one. At unit gain the linear state error vanishes: the exact identity above gives the quadratic remainder. Near a pole the input sensitivity can instead be large. This distinction is generic Newton theory; the particular entry ceiling and remainder are consequences of this cubic. Running two internal ticks is not acquiring two independent measurements.

## What can a measured value tell the pump?

1. **Decision.** Suppose a tank alarm fires above 500 L. The measured paths $100\to120$ L and $1000\to1200$ L in one minute both give the ratio $6/5$. That ratio and the same command give identical pump readings, yet only the second tank triggers the alarm. Keep the absolute sample for this decision.
2. **Measured or chosen?** For a growth comparison instead, take the two volumes in litres one minute apart and use their dimensionless ratio $x=6/5$ as the start. Treat the samples as exact in this replay; with an actual meter, carry its error bounds into the ratio. Here the start comes from a measurement, not a numerical guess for the solver. Choose the Forward family and command $q=1$ (the reference rest is plastic); this is a target, not a measured constraint or a valve setting. Growth is optional: the [dip supervisor](../research/phase/pump/supervisor.md) encodes level as charge, and the [channel](#which-water-depth-does-a-head-measurement-select) uses signed normalized depth as state and measured head as the charge constraint.
3. **Model only.** At $x=6/5,\ q=1$, the station $Q(x)=91/150$ is the holding-equivalent charge, not a read of the actual input. The cubic residual is $-59/125$, the margin is $83/25$, and the next numerical landing is $557/415$. None predicts the next tank level. A held Newton run forgets its starting error quadratically **near a simple rest**; near the [double root at the fold](#the-fold-is-not-the-pole) the error ratio tends to $1/2$ instead, and the raw tick is undefined at the root. A changing tape is order-sensitive but not a log: from $1$, Forward tapes $(0,0)$ and $(1,-1)$ both end at $1$. Include the family in the tape: at $q=2$ from $1$, Forward lands at $3$ and Reciprocal at $5/7$.

   **Optional comparison.** On a matched clock of one full Coxeter lap per measurement interval, [rung 11](ladder/star.md#balance-the-dual-pair-rotation-unity-salem) is the first strictly faster than $6/5$. Equality is a tie. If the input interval crosses a rung threshold, report the least rank as ambiguous. Per reflection no rung reaches $6/5$; the clock changes the comparison.

4. **Separating reading.** Under the same past samples and command tape, the first tank could next read 96, 144 or 180 L: without a plant law, every pump readout so far agrees across all three continuations. A fresh synchronized volume count with enough resolution separates them. In the channel case, a velocity reading separates the two depths at the same measured head and discharge. Rerunning the pump is not a fresh measurement.

Exact replay: `cargo test --locked --offline --features experimental --example pump_entry measured_value`.

To make the comparison with a rank budget, run `cargo run --locked --offline --features experimental --example pump_entry -- --rank-budget full-lap 117/100 6/5 1 10`. Supply lower and upper growth bounds on the same full-lap clock, the exact charge, and the rank cap. This input disagrees: the lower bound first qualifies at 10, the upper bound has no qualifying rank within the cap. Use integers or fractions for exact inputs; a tie does not qualify, and arithmetic outside the exact word range yields no decision.

## Drive supergolden and supersilver

Use command $p=1$ for supergolden and $p=2$ for supersilver. In both cases the growing rest $r$ solves $g_p(r)=L_{-p,0}(r)=0$: these are the [reciprocal stations](../../src/cubic.rs) at charge $q=-p$. There are two ways to get that same resting reading, with different consequences **before** settling.

The experimental pump now takes the same labelled command as the static dial: `tick_at(state, command)` advances once and `hold_at(start, command, limit)` repeats that native tick. Construct the command with `CubicStep::new(q, orientation)`. `Forward` drives $F_q$; `Reciprocal` drives $R_q$. Both move **forward in time**. On a family switch, pass the last signed state unchanged. Five named charges in each family give ten commands but nine distinct laws and positive rests: both at zero drive $x^3-1$. Fractional charges in $[-2,2]$ work too. The original `tick` and `hold` still take a forward-family charge directly, including charges outside the dial.

**Can a single tick tell the native laws apart?** Reset to $x=1$. In charge order $-2,-1,0,1,2$, the forward landings are $(3/5,3/4,1,3/2,3)$; the reciprocal-family landings are $(-1,2,1,4/5,5/7)$. The closest distinct readings, $5/7$ and $3/4$, differ by $1/28$. Thus one signed observation with absolute error strictly below $1/56$ identifies any of the nine named laws. At equality their error intervals touch. No state or extra ticks can distinguish the two zero labels by their dynamics: their polynomials are identical. This decoder assumes a known reset and the named charges, not an arbitrary continuous dial.

**Unknown family and fractional charge? Reset twice.** Hold one unknown command, either family with charge in $[-2,2]$, and read one fresh tick from $x=2$ and another from $x=3$. With $k=2x^3+1$ the laws land at $F_q(x)=k/(3x^2-q)$ and $R_p(x)=(k+px^2)/(3x^2+2px)$. At both resets every denominator on the dial is at least 4. Each reading is therefore finite and strictly monotone in its charge: forward rises, reciprocal falls. One reset cannot decide, since both laws pass through unity with nonzero charge slopes. At $x=2$ the images $[17/14,17/10]$ and $[5/4,9/4]$ overlap: $3/2$ comes from forward $2/3$ or reciprocal $-1/2$. Cross-multiplying, a collision at $x>0$ requires $p(x^4+2x+qx^2)=-qk$. At the two resets this means $p(20+4q)=-17q$ and $p(87+9q)=-55q$. Eliminating $p$ leaves $q(379-67q)=0$, and $379/67>2$. Only $q=p=0$ survives, where both labels drive $x^3-1$.

Decode without presupposing the family. Invert the first reading both ways, $q=12-17/y_2$ and $p=(17-12y_2)/(4y_2-4)$. Keep a candidate only if it lies on the dial and predicts $y_3$. Forward $1/2$ reads $(34/23,110/53)$ and reciprocal $-3/4$ reads $(14/9,193/90)$; each decodes alone, as do the four dial endpoints. Two fresh resets do not need inverse time, but a command changed between trials is outside this model.

**Which resets are safe?** For resets $x_1\ne x_2$ write $s=x^4+2x$. Eliminating $p$ gives $q(k_1x_2^2-k_2x_1^2)=k_2s_1-k_1s_2$: besides zero there is at most one collision charge $q^*$. The right side is $81x_1^4x_2^4$ times the outer product of the two families' charge tangents at unity, $(k_i/9x_i^4)$ and $(-s_i/9x_i^4)$. Nonzero means the two reading curves cross transversally, so zero is a simple root. Resets $(1,2)$ give $q^*=9/5$ with $p^*=-9/8$: both read $5/2$ at $x=1$ and $5/3$ at $x=2$, and only $x=3$ splits them ($275/126$ versus $359/162$). Reciprocal $-3/2$ is also a pole at $x=1$. Among whole resets 1 to 6, $(1,2)$ is the only pair that collides on the dial. A collision needs $p\,H_q(x)=-q$ at both resets, where $H_q=(s+qx^2)/k$ and $H_q'=2(x^3-1)F_q(x)/k^2$. For $q\le2$ both factors are nonnegative from $\varphi$ on, and no dial denominator vanishes there. Thus **any two distinct resets at or above $\varphi$ identify every command except the zero alias**. The bound is sharp: at $q=2$, $H$ has a strict minimum at $\varphi$, so resets straddling it can share $H$ and collide with forward $2$ against reciprocal $-2/H$.

The construction needs exact readings. Continuity at the shared zero command alone means no fixed allowance $e>0$ separates the labels nearby; transversality is a separate, first-order fact. At $(2,3)$ a small forward $q$ and reciprocal $p=-17q/(20+4q)$ agree at $x=2$ and differ at $x=3$ by about $379|q|/14580$. Treat the floating version as a hypothesis test that may refuse, not a decoder with guaranteed stability. As an experiment this is ordinary two-probe identification of an instrument law and one parameter. Run `cargo run --locked --offline --features experimental --example pump_entry -- --family` for the exact rational proof checks, the `tick_at` landings, the golden threshold and the refusal near zero. [Atlas card](../atlas/dial.md#dialfamily--two-resets-name-the-law-and-its-charge).

**Where should the two resets go?** Give each reading an error of at most $e$, either absolute or as a fraction of the reading. A small charge is named only if no charge of the other family brings both of its readings within $2e$ of the true ones. Near unity both families are lines through the unity reading pair. Per unit charge the forward readings move by $a=k/9x^4$ and the reciprocal readings by $-b$, with $b=s/9x^4$; for fractional error divide both by the unity reading $k/3x^2$. The worst-reading distance from $q\,(a_1,a_2)$ to the reciprocal line is $|q|\,|a_1b_2-a_2b_1|/(b_1+b_2)$. From a reciprocal charge to the forward line the divisor is $a_1+a_2$ instead. Since $s-k=(x-1)^3(x+1)$, $b>a$ for resets above 1, so the forward charge binds. The pair names every charge above $2e/D$, with
$$D_{\rm abs}=\frac{|k_1s_2-k_2s_1|}{9\,(s_1x_2^4+s_2x_1^4)},\qquad D_{\rm rel}=\frac{|k_1s_2-k_2s_1|}{3\,(s_1k_2x_2^2+s_2k_1x_1^2)}.$$
At $(2,3)$ these are $379/27108$ and $379/47448$: charges above $143.05e$ and $250.39e$.

Both models share the ratio $\rho=a/b=k/s$, which falls with $x$ since $(k/s)'=-2(x^3-1)^2/s^2$. For $x_1<x_2$, $D=(\rho_1-\rho_2)/(1/b_1+1/b_2)$, and $b$ also falls with $x$ in both models. A lower first reset therefore always helps, until some dial reading fails. Reciprocal $-2$ has its pole at $x=4/3$; above $4/3$ every dial denominator is positive. So no admissible pair attains the best value; first resets just above $4/3$ approach it.

- **Absolute error favours a far second reset.** With $u=1/x^3$, the inequality $D(x_1,x_2)<D(x_1,\infty)$ follows from $u_1^2<2$. The limit $D(x_1,\infty)=(2x_1^3+1)/(18x_1(x_1^3+1))$ falls with $x_1$, so the supremum is $155/2184\approx0.070971$. That names charges above $28.18e$, 5.08 times finer than $(2,3)$. A far reset gives $F_q(x)-2x/3\to0$ and $R_p(x)-2x/3\to-p/9$, so it meters the reciprocal charge alone. Rational stand-in: $(11/8,100)$, with $D=18425148537/270306861880\approx0.068164$ (charges above $29.34e$).
- **Relative error penalises a far second reset**, because the reciprocal weight $s/(3x^2k)$ shrinks like $1/6x$. With the first reset at $4/3$, the best second reset is the only root above 1 of $-1395x^8+5664x^7+2480x^6-9765x^5+5664x^4-4960x^3-1395x^2+1416x+2480$; after $x\mapsto x+1$ its coefficients change sign once. The root is $x_2\approx4.12482$. It is irrational: no candidate $\pm d/m$ with $d\mid2480$ and $m\mid1395$ is a root. There $D\approx0.017307$, naming charges above $115.56e$, 2.17 times finer than $(2,3)$. Rational stand-in: $(11/8,33/8)$, with $D=483929632/28528229169\approx0.016963$ (charges above $117.90e$).

Neither stand-in collides on the dial: $(11/8,33/8)$ would need $q^*=45368403/7712320\approx5.88$. Near $x_1=4/3$ only second resets up to about $1.9$ collide, forward near 2 against reciprocal near $-2$.

Exact sweeps confirm the threshold to first order. Take true charges $\pm1/100$ and $\pm1/1000$ of either family at each pair above. At $(1-|c|)$ times the predicted allowance, a rational witness charge of the other family puts the two mismatches on opposite sides of the band. Since each reading is monotone in its charge, that excludes every other-family charge. At $(1+|c|)$ times the prediction, the same charge fits both readings. In floating point, push each reading by $e=10^{-6}$ toward the other family. Each stand-in then names a forward charge of $1.1\times2e/D$ and refuses $0.9\times2e/D$. Resets $(2,3)$ refuse the stand-in's $1.1\times2e/D$. Replay: `cargo run --locked --offline --features experimental --example pump_entry -- --probes`.

**A finite-error choice can use a finite grid.** Fix the true charge
at magnitude at least $1/8$; allow a competing charge anywhere on
$[-2,2]$. Among the 1,431 distinct pairs of eighth-step resets from
$11/8$ to $8$, $(11/8,8)$ wins for absolute error and $(11/8,33/8)$
for error as a fraction of each reading. The respective limiting
allowances lie in $(0.00323090,0.00323100]$ and
$(0.00102951,0.00102954]$. Resets $(2,3)$ already lose separation by
$0.00086620$ and $0.00049060$, respectively.

At a positive reading $y$, a competing reading can overlap its error
interval only within $y\pm 2e$ or between
$y(1-e)/(1+e)$ and $y(1+e)/(1-e)$, respectively. These bounds include
touching: report ambiguity, not a family. Clip each band to the
competitor's dial image before inverting by cross-multiplication;
intersect the resulting charge intervals. To certify separation,
bisect the true charge intervals and rule out whole pieces using
the monotone endpoint readings of each piece. At the lower bound
every other grid pair permits a competing charge for forward
$1/8$; at the upper bound the winning pair does too. This is an
exact finite-error comparison, not a claim beyond the grid or a
change to the floating hypothesis test. The same `--probes` replay
checks both error models, the pole and collision at $(1,2)$, and the
inseparable zero command.

**One reading in hand: buy a second reset?** Each fresh reset costs one read. Invert the first reading both ways and keep the dial candidates. If only one family remains, decline: the read would be wasted. At $x=2$ that covers readings below $5/4$, which only forward reaches, and above $17/10$, which only reciprocal reaches; $17/14$ and $9/4$ come from forward $-2$ and reciprocal $-2$. Otherwise take a second reset only if it lies above $4/3$ and the pair's collision $(q^*,p^*)$ is off the dial; else refuse that placement. The same first reading can call for opposite actions. From $x=3/2$, forward $14799/8420$ and reciprocal $-4933/4352$ share their readings at $3/2$ and $8/5$ but not at $2$ ($8420/5073$ versus $13563/8123$). So $8/5$ is refused and $2$ is taken. A taken read still cannot split charge zero. Admissible eighths from $11/8$ to $4$ collide in only four pairs, each with a first reset below $\varphi$: $(11/8, 3/2)$, $(11/8, 13/8)$, $(11/8, 7/4)$ and $(3/2, 13/8)$. Nudging either reset of $(2,3)$, $(3/2,2)$ or $(3/2,8/5)$ by $1/50$ keeps every decision. With floating readings at $(2,3)$ pushed toward the other family, both error models name a forward charge of $1.1\times2e/D$ and refuse $0.9\times2e/D$. This is a placement rule for the existing identification, not a pricing model. The `--probes` replay checks it.
A read from a retained port instead of a fresh reset is priced in [Is another reading worth buying?](#is-another-reading-worth-buying).

| Operation | Next reading from $z$ | From unity: supergolden / supersilver |
|---|---|---|
| Convert to $x=1/z$, take a forward Newton step at $q=-p$, then report $z_{\rm next}=1/x_{\rm next}$ | $1/N_{-p}(1/z)=(3z+pz^3)/(2+z^3)$ where the conversions and forward step are defined | $4/3$ / $5/3$ |
| Take a Newton step directly on $g_p(z)=z^3-pz^2-1$ | $D_p(z)=(2z^3-pz^2+1)/(3z^2-2pz)$ for $z\ne0,\,2p/3$ | $2$ / $-1$ |

The first row expresses a forward Newton step in reciprocal coordinates. The second takes a Newton step on a different polynomial in $z$. Neither reverses time. The input conversion matters: at $z=2,p=1$, step from $x=1/2$ to $5/7$ and report $7/5$; stepping from $x=2$ and only then taking the reciprocal gives $13/17$, a different operation.

Parameter order matters too. Carrying the direct state from unity, supergolden then supersilver gives $9/4$; the reverse order gives $-2/5$. Giving the forward family the calibrated parameter $Q(r)=pr$ makes $r$ a root, but does not reproduce the path. Complementing a binary share $m/(1+m)$ reciprocates its odds $m$; it neither negates a parameter nor undoes a Newton step.

**Safe switching in the direct pump.** With $m=3z^2-2pz$ and $r$ the commanded positive rest,

$$m\,[D_p(z)-r]=(z-r)^2(2z+r-p).$$

Here $r=p+1/r^2>p$. Enter above $2p/3$ and the next state is at least $r$; with $p$ held, later steps decrease toward $r$ since $g_p(z)\ge0$ above it. Both rests exceed $4/3$ (for $p=1$, $g_1(4/3)=-11/27$). Thus $z>4/3$ suffices for **any** subsequent sequence of these two commands to stay there, not to settle. From unity one supergolden tick enters that region; one supersilver tick does not. These are real-arithmetic statements, not global convergence claims.

Run the [two-command comparison](../../examples/pump_entry/mirror.rs) with `cargo run --locked --offline --features experimental --example pump_entry -- --mirror`. It checks the two rests, both orders and the two direct poles. As a control, the substitution $z=p/3+h x$, $h^3=1+2p^3/27$, turns $g_p(z)/h^3$ into $x^3+bx-1$ with $b=-p^2/(3h^2)$. This makes the existing forward tick an independent check on the direct step; when $p$ changes, keep $z$ and recompute $x$.

### Can different initial conditions make the two paths agree?

**Yes for a held charge, after a shift and a scale.** For the reciprocal law at signed charge $q$ set

$$A_q(x)=-q/3+h x,\qquad h=\sqrt[3]{1-2q^3/27},\qquad Q=q^2/(3h^2).$$

Start the forward law at $x_0$ with charge $Q$, and the reciprocal law at $A_q(x_0)$ with charge $q$. Then $z_j=A_q(x_j)$ at **every accepted tick**, not just at rest: $R_q(A_q(x))=h^3F_Q(x)$ and the Newton step commutes with this affine change. The poles correspond too. For $q\ne0$, scaling about zero alone cannot work globally. The forward tick at large $x$ is $2x/3+O(1/x)$, while the reciprocal tick is $2z/3-q/9+O(1/z)$: matching constant terms forces the offset $-q/3$. With simple roots the affine map must carry all three fixed roots to fixed roots; comparing the two monic cubics then forces $h$ and $Q$ as above.

The reduced charge ranges from $0$ to $Q(2)=12/\sqrt[3]{11^2}>2$. At that upper end `tick` can supply the control but `CubicStep::new(Q, Forward)` refuses it. Keeping **the same charge** requires $Q=q$: inside the dial this holds only at zero and at the fold $3/\sqrt[3]4$. At the latter, cancelling a common polynomial factor does not make a zero-slope native tick legal. Changing $q$ changes the origin: on a switch, re-express the **carried physical state** in the new chart rather than carrying the old $x$ unchanged.

**Different charges in the reciprocal family can also describe the same path.** For $0<q\le6/\sqrt[3]{59}$ let $k=(1-4q^3/27)^{-1/3}$, $q'=-kq$ and $B(z)=k(z+2q/3)$. Then $R_{q'}(B(z))=k^3R_q(z)$. The two reduced forward charges are equal, the two derivative poles exchange places, and applying the partner rule twice restores the original charge. For instance, $q=1$ pairs with $-3/\sqrt[3]{23}$. At the stated endpoint the partner is $-2$; beyond it no opposite-sign partner lies on the dial. The `--mirror` replay checks nonstationary paired trajectories and a deliberately stale chart at a switch.

**Matching fractional perturbations is weaker.** At the same charge, let $r$ and $1/r$ be the positive rests. Start at $r(1+u)$ and $(1+u)/r$. The next fractional errors relative to their respective rests are $\alpha_F u^2+O(u^3)$ and $\alpha_R u^2+O(u^3)$. The Newton coefficient at a simple rest $a$ of $P$ is $aP''(a)/(2P'(a))$ in these fractional coordinates. Writing $t=r^3$ gives $\alpha_F=3t/(2t+1)$ and $\alpha_R=(t+2)/(2t+1)$: their sum is exactly **two**, although the two perturbed trajectories need not agree.

### When do the two pumps cancel?

Give two registers reciprocal inputs $(x,1/x)$. Tick the first with the forward law $F_q$ and the second with the reciprocal law $R_q$, at the **same** charge. Keep their ordered landings $(A,B)$ or read only their product $P$. The starting factors multiply to one. The moving factors need not: from unity, $q=2$ gives $(3,5/7)$ and $P=15/7$; $q=-2$ gives $(3/5,-1)$ and $P=-3/5$.

In exact arithmetic, multiplying the two native tick formulas and subtracting one gives

$$P-1=\frac{(2x^3+1)(2+qx+x^3)-x(3x^2-q)(3+2qx)}
{x(3x^2-q)(3+2qx)}
=\frac{2F_q(x)^2}{x(3x^2-q)(3+2qx)}.$$

For $x\ne0$ with both original slopes nonzero, **the exact product is one precisely at a rest**, including a negative one. For positive inputs with both slopes positive, it exceeds one off rest. At the positive rest $r$, write $x=r e^u$. Since $3+2qr=r(3r^2-q)$ there, the product is $1+2u^2+O(u^3)$: the first-order signed error disappears at every charge.

The rounded product is not a rest certificate. At charge zero, take the binary64 inputs $x=1+2^{-50}$ and the rounded $1/x$. Neither is at rest, but [`tick_at`](../../src/experimental/pump.rs) returns one for both. After a general tick the registers are no longer reciprocal; re-establish the input relation before using the identity again. [Averaging two residuals](#can-two-simple-laws-balance-at-a-repeated-root) or applying both commands to one state is a different experiment.

**What survives in any degree?** Let $f$ have degree $d\ge2$ and $f(0)\ne0$, and reverse its coefficients: $g(y)=y^d f(1/y)$. Take $y=1/x$ with $x\ne0$ and $f'(x),g'(y)\ne0$. For a common step multiplier $a$, write $N_{f,a}(x)=x-a f(x)/f'(x)$ and $s=f(x)/(x f'(x))$. Then

$$N_{f,a}(x)N_{g,a}(1/x)-1=\frac{a(d-a)s^2}{1-ds}.$$

Indeed, $y g'(y)=y^d[d f(x)-x f'(x)]$, so $g(y)/(y g'(y))=-s/(1-ds)$. The reverse slope condition is exactly $1-ds\ne0$ on this domain. The two ticks multiply their starting values by $1-as$ and $1+as/(1-ds)$; their product gives the identity, even at a simple root ($s=0$). At $a=1$ the numerator is $(d-1)s^2$. For $F_q=L_{0,-q}$, $xF'_q-3F_q=2qx+3$, recovering the cubic formula above (multiplying the reversed polynomial by $-1$ does not change its tick).

**Alignment is not convergence.** At $a=d$ the product stays one wherever both ticks exist. [Doyle and McMullen, §5](https://math.dartmouth.edu/~doyle/docs/icos/icos.pdf) call this *radically modified Newton*. At a simple root, $(f/f')'=1$, so the tick has derivative $1-d$: the plastic root repels nearby states (derivative $-2$), even though the two ticks from unity land at $5/2$ and $2/5$, exact reciprocals. Degree two is different: for $f=x^2-1$, the scaled tick is $1/x$ and the second tick returns to the start. No priority is claimed for the defect formula.

The [residual $f(x)$](#drive-the-state-price-entry-before-settling) tests the root equation at the **current** state. The [mirror defect](../../examples/pump_entry/defect.rs) tests reciprocity of **one pair of landings**. Neither is the [positive-slope bracket](#can-the-two-running-states-certify-how-far-they-are-from-rest), which bounds distance to a particular cubic rest under a held charge and ordinary Newton steps. Run `cargo test --locked --offline --features experimental --example pump_entry defect::` for the exact rational comparisons.

In the [balanced response example](../research/response.md#when-does-one-unit-give-the-same-response-in-pieces) the reciprocal quantities are exponents, and a different mean update preserves their product at every step. That distinction matters when a reader wants to split an input and add the reset readings.

**What information was lost?** Three controls distinguish a neutral product from an erased state:

- **Signed rest, known charge.** $F_2=(x+1)(x^2-x-1)$ has three simple roots: $\varphi,-1,-1/\varphi$. Each gives a different stationary ordered pair $(x,1/x)$, yet all three products stay at one forever. On a uniform choice of those three inputs, the product loses all $\log_2 3$ bits of the label; the signed first register retains it.
- **Positive input, zero charge.** $P=[2x^3+5+2x^{-3}]/9$ determines $|\log x|$, since $x^3+x^{-3}=2\cosh(3\log x)$. Only $x$ and $1/x$ tie. For $x=2$ and $1/2$ the outputs $(17/12,5/3)$ swap, leaving $P=85/36$. Off unity, the sign of $A-B=(x-1/x)(2-x-1/x)/3$ distinguishes the two; the difference vanishes cubically near unity, so an exact sign is not a noise guarantee. The two outputs are exactly a third of the [finite-strain invariants](readouts.md#stretch-invariants-at-zero-charge) $(I_2,I_1)$ of an incompressible uniaxial stretch $x$; there, a signed stress keeps the direction that stored energy can forget.
- **Known reset, unknown charge.** From unity, $q=1$ and $q=-3/4$ give $(3/2,4/5)$ and $(4/5,3/2)$. Every symmetric reading agrees, including $P=6/5$. Carry both registers: a neutral tick on each preserves the swap, but a further family-labelled $q=1$ tick on each separates their products. Overwrite both registers with just $6/5$ and no deterministic common continuation can recover which charge was used.

Run the [two-register checks](../../examples/pump_entry/mirror.rs) with `cargo run --locked --offline --features experimental --example pump_entry -- --encounter`. The atlas card [DIAL.BACK](../atlas/dial.md#dialback--the-way-back-from-a-landing-or-a-product) carries this encounter as a projection that forgets the label.

### Is another reading worth buying?

Route one slot to the port that was higher **at collection**. In the two swapped histories above those are opposite actions, but the product is $6/5$ in both. Give the histories equal probability and charge four units for a mistake. Always choosing the forward port costs two units on average. If the host can compare the labelled ports at collection, **one saved bit** answers this question without another read. It does not restore either state.

Otherwise, suppose the instrument carried both ports and permits one on-time $q=1$ probe. Its exact product is $10323/10120$ or $88/39$. A meter rounding to the nearest thousandth reports **1020 or 2256 counts**. Allow an unknown integer error of at most $e$ counts *after* rounding. For $2e<2256-1020$, a threshold between the intervals always routes correctly: buy only for a fee **below two**. At $e=618$ both worlds can report 1638. Without a noise law, buying then guarantees no improvement over the ordinary fixed route; an informative *average* case would require more assumptions. A neutral probe also ties, and a device that stored only the product has no labelled ports left to probe.

Run the [priced-read battery](../../examples/pump_entry/battery.rs): `cargo run --locked --offline --features experimental --example pump_entry -- --battery`. It prices the possible receipts [before buying](../proofs/acquisition.md), issues only the selected reads, and scores both histories. The fee and mistake loss are fixture units, not measurements of operating cost.

### Can the two running states certify how far they are from rest?

Yes, without knowing the rest in advance. Hold one charge and start both registers positive, with positive Newton slopes $3x^2-q$ and $z(3z+2q)$. The starts need **not** be reciprocals. After the first tick, and every tick thereafter, the forward rest $r$ lies in $[1/z_k,x_k]$. Both registers decrease or stay fixed, so the lower bound rises and the upper bound falls. The ratio $B_k=x_kz_k$ is the bracket width measured as a factor: $\log B_k$ bounds the log error of **each** register. In exact arithmetic the width tends quadratically to one, and equals one only when both are at rest.

| Held charge, start $(1,1)$ | After one tick | After two ticks |
|---|---|---|
| $2$ (golden) | $[7/5,\,3]$, ratio $15/7$ | $[1505/943,\,11/5]$ |
| $1$ (plastic) | $[5/4,\,3/2]$, ratio $6/5$ | $[440/333,\,31/23]$ |

The [one-tick product formula](#when-do-the-two-pumps-cancel) required reciprocal inputs. The [bracket proof](../proofs/pump/entry.md#bracketing-the-held-positive-rest) applies even after those inputs have moved apart. It says nothing about negative rests or nonpositive starting slopes. Binary64 can round either endpoint across the root: a product rounded to one is not a certificate. The eight-tick replay uses a relative allowance of $16$ machine epsilons on its four fixtures, not a universal rounding bound.

### How far may the charge swing if the family can also change?

Start at unity, keep the same signed state, and allow **either** native Newton tick after every command, at any charge $|q|\le a\le2$. Write the two residuals as $F_q(x)$ and $R_q(x)$ (so the growing super stations use $q=-p$ above). The sharp width for **every finite command sequence to stay positive** is

$$8a_*^3+18a_*^2=27,\qquad a_*=1.016476048\ldots.$$

**Which two commands set the limit?** The smallest positive rest is $t$, where $t^3+at=1$, attained by $F_{-a}$. For $a>0$, $t<1$: even $R_{+a}(t)=a(t^2-t)<0$, so the smallest reciprocal-family rest is higher. The largest positive poles of the two families are respectively $\sqrt{a/3}$ and $2a/3$. As $a$ grows, $t$ decreases. It first touches the *reciprocal* pole, at $t_*=2a_*/3$: substituting in the rest equation gives the cubic above. Indeed $a_*>1$, so at contact $2a_*/3>\sqrt{a_*/3}$. This is a rest of **one command** meeting a pole of **another**, not two roots of one polynomial merging.

**Why equality is safe from unity.** Above both poles the slope is positive. For positive $x$ the two Newton remainder identities above put the next state at or above the commanded rest, with equality only at that rest (for $R_q$, $r+q=1/r^2>0$). Thus a state strictly above $t$ stays strictly above $t$: even a tick at the lowest rest cannot reach it in one step. Unity starts there for $0<a\le a_*$; at $a=0$ it simply stays at one. This proves safety, **not** convergence under switching. At equality there is no uniform clearance from the pole: a long hold can approach it arbitrarily closely. The real-arithmetic guarantee does not certify the sign of a rounded denominator there.

**Why no wider interval works.** Hold $F_{-a}$ from unity. Its states decrease to $t$, so if $a>a_*$ a finite hold lands strictly below $2a/3$. Now apply $R_{-a}$: its denominator $x(3x-2a)$ is negative, while its numerator $2x^3-ax^2+1$ is at least $1-a^3/27>0$ for $x\ge0$. The same counterexample can be prepared from *any* positive start: the first $F_{-a}$ tick lands at or above $t$. There is no positive starting state safe for every sequence of all ten named commands.

Try **two forward-family ticks, then one reciprocal-family tick, all at the same negative charge**. At $a=65/64$ the second state is $1992343616/2922365761>65/96$ and the third stays positive. At $a=33/32$ it is $4641376/6850803<11/16$ and the third is negative. On the named menu, one $F_{-2}$ tick followed by $R_{-2}$ already sends $1\to3/5\to-89/165$. [Run these drives](../../examples/pump_entry.rs) with `cargo run --locked --offline --features experimental --example pump_entry -- --switching`.

## Do two resets earn a timely change decision?

The exact two-reset result names a held law, not a forecast. In this
synthetic replay a service starts with the forward calibration. It can
switch once before tick 32. The same pinned command is probed at 2 and 3
each tick, with pseudorandom bounded errors uniform on \([-0.003,0.003]\).
Every pair arrives two ticks after capture. All detectors buy the same
64 scalar readings per trial and can act only on delivered pairs. A
limit of one switch makes an early false commitment consequential.

Stable and slowly drifting charges stay in the forward family. At charge
zero a change of family label does not change the law. A genuine switch
from forward charge \(q\) to reciprocal charge \(-17q/(20+4q)\) preserves
the first reset exactly; the second reset can distinguish it. The
ordinary changes use \(0.12\le q<0.95\); a near-zero control uses
\(q=0.008\). A final switch at tick 30 cannot deliver any changed reading
before the deadline. The early switch times vary from tick 8 to 14.

- **Reset/carry:** Intersect the charge intervals from both readings
  for each family. Refuse when neither or both families fit, and carry a
  reciprocal-only decision across two consecutive pairs before acting.
- **Shape:** Test the difference of the two inferred forward charges
  relative to their absolute sum. In a noiseless old-family pair they
  agree at every charge. Refuse a pair within four noise allowances of
  the unity pair before taking the ratio.
- **Ordinary controls:** Fit the old charge to the first reset and
  measure the second reset's residual. Threshold it directly, threshold
  its four-pair moving mean, or accumulate its excess absolute residual
  over one noise allowance with [Page's CUSUM](https://doi.org/10.1093/biomet/41.1-2.100).

Thresholds are fixed on 24 seeds per case before scoring 40 different
seeds per case. A missed change costs 1,000, a false switch 1,400, and
each tick from onset to a supported switch 25. An early switch on a
change trial incurs both a false switch and a miss. The read tariff is
2 per scalar. The CPU tariff per processed pair is 8 for reset/carry,
3 for shape, window and CUSUM, and 2 for the residual. These are declared
prices, not measured CPU time. Each method still pays for the entire
capture schedule, including replies delivered too late.

| Rule | Timely switches: ordinary / near-zero / late | Delay sum, ordinary | False switches | Refused pairs | Decision loss | CPU bill | Total with reads |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Reset/carry | 40 / 0 / 0 | 152 | 0 | 2,873 | 83,800 | 52,312 | 166,832 |
| Shape | 0 / 0 / 0 | 0 | 0 | 2,400 | 120,000 | 21,600 | 172,320 |
| Residual | 40 / 0 / 0 | 97 | 0 | — | 82,425 | 12,968 | 126,113 |
| Four-pair window | 40 / 2 / 0 | 109 | 8 | — | 92,150 | 18,963 | 141,833 |
| CUSUM | 40 / 1 / 0 | 95 | 4 | — | 87,050 | 19,146 | 136,916 |

The plain residual wins here, even before charging CPU. Reset/carry
changes calibration reliably on the ordinary switches but averages
3.8 ticks to act, against 2.425 for the residual. Near-zero triggers
from the window and CUSUM do not certify the law; the interval read
refuses 1,198 of the 1,200 delivered pairs in that case. The shape
rule's fitted threshold trades away all 40 ordinary switches on this
fixture. On all 40 late trials every method is ineligible: those misses
are end-to-end decision loss, not failures to process an available
reading. Neither the simulated losses nor this probe schedule establish
sensor access or justify deploying a controller.

Run `cargo test --locked --offline --features experimental --example pump_entry matched_causal_pump_detectors -- --show-output`
for each threshold, per-case refusal, delay, false switches and costs.

## The fold is not the pole

**Which roots merge?** The two negative roots of $f_q(x)=x^3-qx-1$ meet as $q$ decreases to the fold. A double root $a$ must satisfy $f'_q(a)=0$, so $q=3a^2$. Substitution gives $-2a^3-1=0$, hence $a=-2^{-1/3}$ and $q_*=3/\sqrt[3]{4}$. At that parameter

$$f_{q_*}(x)=(x-a)^2(x+2a),\qquad f'_{q_*}(x)=3(x-a)(x+a).$$

The positive root $-2a$ has slope $9a^2>0$ and stays simple across the fold. Below $q_*$ only the positive root is real; above it all three roots are real and distinct.

**Can Newton take a step from here?** At $(a,q_*)$ the correction $f/f'$ is $0/0$. Hold $q=q_*$ and approach $a$: cancellation gives the correction $(x-a)(x+2a)/(3(x+a))$, so the landing tends to $a$. Hold $x=a$ and approach $q_*$ instead: $f_q(a)=a(q_*-q)$ and $f'_q(a)=q_*-q$, so the landing is zero. The two limits differ. The real root curve folds, but the Newton update has no continuous extension there.

At $x=-a$ and $q=q_*$ the derivative vanishes with residual $-2$: this is a pole. Start instead at $x=1$ and the derivative $3-q$ vanishes at $q=3$, where $f_3(1)=-3$. The discriminant detects the repeated root. It tells you neither whether a given step is defined nor whether successive samples change sign.

Two decompositions explain the other scales. At rest, $f_q(X)=(X-r)(X^2+rX+1/r)$; when the other roots are nonreal their modulus is $r^{-1/2}$. In the *linear recurrence* this gives a contracting conjugate pair for $r>1$, expanding for its reversed step. Separately put $r=u+v$, $uv=q/3$: cubing gives $u^3+v^3=1$, so the two cubes are $1/2\pm\sqrt{1/4-(q/3)^3}$. Their switch from real to complex marks the same discriminant $4q^3-27=0$. These auxiliary factors are **not** the other modal roots or two measured signals. For distinct roots and an oriented $d=\sqrt{4q^3-27}$, the other rests from $x$ are $(-x\pm d/f'_q(x))/2$: their sum is $-x$, their difference follows from the Vandermonde product. At $q=3$ one orientation is the polynomial $2-x^2$ on the roots. Cycling labeled rests does not step Newton time. [Root swap](../proofs/pump/swap.md) · [paired powers](../research/phase/pump/pair.md).

### Which starts trade places?

**At birth there is one distinct real exchange. At the exact fold there is none.** Clearing a denominator can leave a pair that the tick cannot exchange.

If one tick sends $x$ to $y\ne x$ and $y$ back to $x$, subtract the two cleared tick equations and divide by $x-y$, then add them. For $s=x+y$ and $p=xy$ this leaves

$$4s^3-7qs-5=0,\qquad p=\frac{2s^2-q}{5}.$$

Require both $W(s)=s^2-4p=(4q-3s^2)/5>0$ and nonzero denominators at both states. The monic sum cubic has discriminant $(343q^3-675)/16$. Its positive root $h$ always gives $W(h)<0$ since $4h^2=7q+5/h$. Below $b=3\sqrt[3]{25}/7$ there are no other real sums. At $b$ the double sum $s_b=-\sqrt[3]5/2$ has $q=12s_b^2/7$ and $W(s_b)=27s_b^2/35$: two distinct states, one pair counted twice.

A state with vanishing derivative satisfies the cleared equation only if $3x^2=q$ and $2x^3+1=0$, possible only at the [fold](#the-fold-is-not-the-pole). Write $a^3=1/2$, $q_*=3a^2$. The sums $-2a,-a/2,5a/2$ give respectively a repeated state with an undefined update, the pair $\{-a,a/2\}$ and a nonreal pair. Indeed $N(a/2)=-a$, but $N(-a)$ is $0/0$. The middle sum gives a real exchange on either side of the fold. The lowest sum gives a second exchange only for $b<q<q_*$: by the cubic, $\prod_s W(s)=(4q^3-27)/80$, and only the lowest branch has zero width at the fold.

Where defined, the tick's slope is $N_q'(x)=6x\,f_q(x)/f_q'(x)^2$: zero at a rest or at $x=0$, and approaching $2/3$ far out. At $q=\sqrt[3]2$ the cycle $\{-1/q,0\}$ is flat; [`hold`](../../src/experimental/pump.rs) from $0$ never settles. The other cycle repels. In general the two denominators multiply to $-W(s)D(s)/5$ for $D(s)=12s^2-q$, so the two-tick stretch $N_q'(x)N_q'(y)=180p/D(s)$.

[`pump::two_cycles`](../../src/experimental/pump.rs) compares the represented charge to the two irrational boundaries **before** estimating the states. Near birth the negative sums differ by $\sqrt{343q^3-675}/(12h^2-7q)$ from the discriminant. Near the fold the products of $W$ and $\prod_s D(s)=-100(4q^3-27)$ recover the vanishing factors without subtracting nearly equal estimates. The returned states are rounded: near a pole the next [`tick`](../../src/experimental/pump.rs) can miss its partner or refuse.

`cargo test --locked --offline --features experimental --lib two_cycles` factors the cleared second iterate independently at both landmarks and checks the denominators. Neither landmark is binary64. Integer cubes bracket each between adjacent charges. The replay checks both states there against local expansions: at birth $(s-s_b)^2\sim7(q-b)/12$ by expanding the sum cubic at its double root; at the fold $W(s_{\rm low})\sim4(q_*-q)/9$ by implicit differentiation. The tick error multiplied by the absolute denominator checks the cleared equation, not bitwise recurrence.

### Does the same pattern of landings repeat?

**Nearly, not exactly.** At $q=2$ the positive member $a$ of the [Newton exchange](pump/unified.md#a-tick-that-is-its-own-mirror) returns in two ticks. Write $F_q=N_q\circ N_q$ and $\lambda=F'_2(a)\approx182$. This factor comes from the two slopes above, not a fit to the landings. One tick is not a return: it goes to the negative member.

Vary the charge too. Since $\lambda\ne1$, the equation $F_q(a(q))=a(q)$ defines a smooth local branch with $a(2)=a$. For a start $x=a+h$ and charge $q=2+k$, the displacement from that branch is $h-a'(2)k$ to first order. Divide **both** offsets by $\lambda$, then take two ticks at the new charge $r=2+k/\lambda$:

$$F_r(a+h/\lambda)-a(r)=h-a'(2)k+O(h^2+k^2).$$

This restores the displacement to first order, not the charge. It cannot guarantee the same eventual root.

The [finite comparison](../../src/experimental/pump.rs) takes the centers of a chosen $64\times64$ grid about $(a,2)$ with half-widths $(3,2.5)/1024$. It allows 64 ticks per start and checks the cubic residual before comparing roots by order. All three roots occur. Dividing by $\lambda$ changes some labels but fewer than one in fifty. Dividing by $\sqrt{\lambda}$, the geometric mean stretch per tick, changes more. Run `cargo test --locked --offline --features experimental --lib two_cycles_predict -- --nocapture` for the counts.

### Which water depth does a head measurement select?

Consider steady flow in a rectangular open channel with hydrostatic pressure, known discharge per unit width $d>0$ (area/time), gravitational acceleration $g$, and uniform velocity $v=d/h$ at positive depth $h$. Measured above the local bed, the specific energy $E=h+v^2/(2g)$ has units of **length**. See the US Bureau of Reclamation's *Water Measurement Manual* on [specific energy](https://www.usbr.gov/tsc/techreferences/mands/wmm/chap02_10.html) and [critical flow](https://www.usbr.gov/tsc/techreferences/mands/wmm/chap02_12.html).

Set $\ell=(d^2/(2g))^{1/3}$, $t=h/\ell$ and $q=E/\ell$. Then $q=t+t^{-2}$, so **$z=-t$** solves $R_q(z)=z^3+qz^2-1=0$. It is the *negative* station that represents water; the positive station would require negative depth. The slope $dq/dt=1-2/t^3=1-\mathrm{Fr}^2$, with Froude number $\mathrm{Fr}=v/\sqrt{gh}$. The head diverges at both ends of $0<t<\infty$. Its unique minimum is $q_c=3/\sqrt[3]{4}$ at $t_c=\sqrt[3]{2}$, where $\mathrm{Fr}=1$. There are **no** physical depths below that head, **one** at it, and **two** above. Heads with $q>2$ are ordinary hydraulic states even though they are outside the named dial.

At $q=2$, the cleared depth polynomial is $(t-1)(t^2-t-1)$. Depths $\ell$ and $\phi\ell$ have the same head and discharge, but the shallower flow is supercritical and the deeper flow subcritical. The root $t=-1/\phi$ is inadmissible. One independent velocity measurement selects the depth $h=d/v$; another evaluation of the head does not. Near criticality the exact gap

$$q-q_c=(t-t_c)^2(t+t_c/2)/t^2$$

makes depth inversion poorly conditioned on either branch. At the critical depth the physical state exists, even though the Newton quotient at its double root is $0/0$. The Newton denominator is a derivative of the *cleared polynomial* at fixed charge, not the Froude criterion at every trial depth. Newton iterations are not the evolution of a channel.

**Equal head is not equal momentum.** Put $h_c=(d^2/g)^{1/3}$ and $Y=h/h_c$. The hydrostatic momentum function per unit width is $M=h^2/2+d^2/(gh)$ (area). For the neutral tick $N_0(x)=(2x+x^{-2})/3$ the two labelled readings are

$$N_0(Y)=\frac{2E}{3h_c},\qquad N_0(1/Y)=\frac{2M}{3h_c^2}.$$

Start at $Y=1/2$. The other positive depth with the same energy reading $5/3$ is $1+\sqrt2$, since $2Y^3-5Y^2+1=(2Y-1)(Y^2-2Y-1)$. The other depth with the same momentum reading $17/12$ is instead $(\sqrt{65}-1)/4$, since $4Y^3-17Y+8=(2Y-1)(2Y^2+Y-8)$. This second pair describes the upstream and downstream states of an ideal rectangular hydraulic jump over a level bed with negligible external drag: momentum balances and head **decreases** toward the deeper downstream state. The same two mathematical functions can read normalized stretch invariants in elasticity; there the input is stretch, not water depth, and neither invariant is a hydraulic head.

Replay the [depth, velocity and jump controls](../../examples/pump_entry/channel.rs): `cargo test --locked --offline --features experimental --example pump_entry channel::`.

## Hold the frame at the fold

### What changes sides?

Factor out the positive rest $r$. In the remaining plane put $u=X+r/2$. Then $u^2=D=r^2/4-1/r$. The same two real coefficients describe $v+wu$ on either side. What changes is how multiplication acts on them:

| Dial | Negative-side modes of the linear companion | What the second coordinate does |
|---|---|---|
| $q<q_*$, $D<0$ | One complex conjugate pair | Multiplication scales and rotates a plane; near the fold its turn approaches a half-turn. |
| $q=q_*$, $D=0$ | One repeated negative root | $u\ne0$ but $u^2=0$. A sign flip survives; a shear replaces the independent rotation. |
| $q>q_*$, $D>0$ | Two distinct negative real roots | Two independent amplitudes alternate at different rates. |

The plane has dimension **two throughout**. Its trace pairing in the basis $(1,u)$ is $\operatorname{diag}(2,2D)$: one direction changes from negative square to positive square **through zero**. That is a precise exchange to use as a reference. On the *static Cardano chart* the sides appear reversed: for the positive rest near the fold the two summands are real below and conjugate above. At equality let $a=2^{-1/3}$. The positive rest is $a+a=2a$; the double negative root also has the static representation $a e^{2\pi i/3}+a e^{-2\pi i/3}=-a$. These arrows do not rotate in time. The [Newton tick](#the-fold-is-not-the-pole) at $-a$ still refuses.

### What survives the collision?

The characteristic polynomial is $(X-2a)(X+a)^2$. A difference of two nearby modes has a finite limit after dividing by their separation: $(\lambda_1^n-\lambda_2^n)/(\lambda_1-\lambda_2)\to n(-a)^{n-1}$. Thus a scalar history of the held companion, divided by $a^n$, has form $y_n=A\,2^n+(B+Cn)(-1)^n$. Demodulating its negative part leaves a straight line, not just a constant. For example, $0,1,-2,3,-4,\ldots$ becomes $0,-1,-2,-3,-4,\ldots$ after undoing the alternating sign. An eigenline alone has $C=0$; a true two-mode sum at the *same* rate cannot produce the slope. On the full mixture $(E+1)^2y_n=9A\,2^n$ isolates the simple mode. This calibration changes the units each tick; the normalized step has determinant 2, not the physical companion's 1.

### Can the frame read the slope?

In the normalized coefficient register, $z=X/a$ satisfies $(z-2)(z+1)^2=0$. A quadratic entry $p(z)$ has three real coordinates: $U=p(2)$, $V=p(-1)$, $J=p'(-1)$. The derivative here is of the **coefficient polynomial**, not a second sensor obtained by differentiating its measured trace. The exact inverse is

$$p(z)=V+J(z+1)+\frac{U-V-3J}{9}(z+1)^2.$$

Integer readings come from integer coefficients iff $U-V-3J$ is divisible by 9. Any ordinary trace after a polynomial probe $h$ reads only $h(2)U+2h(-1)V$. Compare $p=1$ with $p=1+(z-2)(z+1)$: **every** such read agrees, at every tick, yet their slopes are 0 and $-3$. Multiplication by $z$ sends $(U,V,J)$ to $(2U,-V,V-J)$. An actual coefficient port can therefore see the shear: the first four slope reads are $0,1,-2,3$ versus $-3,4,-5,6$, while the traces are $3,0,6,6$ for both. Unlike the [ordinary mixed frame](frames.md#read-only-the-traces-what-a-second-look-can-buy), no extra multiplier followed by the same trace can fix this blindness. [Exact integer replay](../../examples/frame_rulers.rs): `cargo run --locked --offline --features experimental --example frame_rulers`.

### Can the nine laws do this?

For the [five charges in either orientation](recurrences/steps.md#one-step-its-reverse-and-its-stride), the discriminants in increasing charge order are $-59,-31,-27,-23,5$; reversing the roots preserves the discriminant here. Unity occurs in both lists, so **none** of the nine has a repeated root. A combination depends on the wiring. The golden and reciprocal-golden cubics $F_2,R_2$ share the mode $(-1)^n$. Adding two independent histories still gives only a constant amplitude at that rate. But **drive** the forward law with that signed mode: $F_2(E)[n(-1)^n]=-(-1)^n$, which $R_2(E)$ annihilates. The cascaded law thus admits a shear on the ordinary integer clock. It uses a repeated factor in the product, not the irrational value of the fold charge.

### Can two simple laws balance at a repeated root?

Yes, if the host combines **residuals** before taking a tick. Use the same state $x$ and the monic polynomials $F_q$ and $R_q$. Give $R_q$ weight $t$ and $F_q$ weight $1-t$. At equal weights the resulting law factors:

$$H_{q,1/2}(x)=\tfrac12(F_q+R_q)=(x-1)\big[x^2+(1+q/2)x+1\big].$$

Unity is now a rest at **every** charge. For $q=-2,-1,0,1$ the quadratic has negative discriminant and product one: its two modes are conjugates on the unit circle. At $q=2$ they meet at $-1$, while $+1$ remains simple. Each input law has a simple root at $-1$; their slopes there are $+1$ and $-1$, so the balanced slope vanishes. Newton at $-1$ refuses ($0/0$). From $+1$ the balanced tick stays at $1$; taking a forward-family tick and then a reciprocal-family tick at the same charge instead gives $1\to3\to73/39$. Even averaging their separate first ticks gives $(3+5/7)/2=13/7$, not $1$.

**Which knob moved?** At equal weights, raising $q$ past 2 splits the double root into two distinct negative real roots (a continuation outside the named stations). Keeping $q=2$ and changing the weight instead gives $H_{2,t}=(x+1)[x^2+(2t-1)x-1]$: one root stays at $-1$, another passes through it, and all three are real on **both** sides. Extending the balanced line the other way to $q=-6$ gives $(x-1)^3$. That triple balance is not a tenth station; the blend is a different operation from selecting either native family. [Exact collision and tick checks](../../examples/pump_swap.rs).

## Retain history or give up undo

Even a known constant negative charge can hide very different pasts. At the exact positive rest after $n$ ticks, the forward family has $n+1$ possible signed starts; the reciprocal family has exponentially many. [What the command log does not tell you](../research/phase/pump/inverse-forms.md#how-many-starts-can-the-same-held-rest-hide).

From $x=1$, applying charges $(1,2)$ ends at $31/19$; applying $(2,1)$ ends at $55/26$. **Scale factors commute; driven pump maps generally do not.** A reciprocal coordinate $w=1/x$ advances as $(3w-qw^3)/(2+w^3)$ when both readings exist. This re-expresses the same forward motion. A backward tick from landing $y$ instead solves $2x^3-3yx^2+1+qy=0$, excluding poles. At $q=0,y=1$ both $x=1$ and $-1/2$ land there. A branch label can distinguish exact predecessors; saving the previous represented state gives bitwise undo. A private trial on a copy is cheaper than reversing a published write, but grants no access to a second physical reading. [Inverse forms](../research/phase/pump/inverse-forms.md).

**Backward under the other family.** `earlier_at(y, command)` lists approximate predecessors on the same signed coordinate; forward and zero-charge commands return `earlier`. A reciprocal predecessor $x$ of $y$ solves $2x^3+(q-3y)x^2-2qyx+1=0$, which is $N-yR_q'$ for the Newton numerator $N=xR_q'-R_q$. The cubic's turning points are $-q/3$ and $y$, with values $1+q^2y/3+q^3/27$ and $-R_q(y)$. The forward cubic has the same shape about $0$, so one solver serves both families.

At either pole $0$ or $-2q/3$ the cleared cubic equals $-R_q$, regardless of $y$. At the fold $q=3/\sqrt[3]4$ the pole $x=-\sqrt[3]2$ is also a double root of $R_q$, the reciprocal of the forward fold point $-2^{-1/3}$. Clearing the denominator would list this state for every target, although its native tick is undefined. No `f64` charge equals the fold. Nearby, moving a candidate by one ulp can move its landing by order one.

**Read a returned candidate as a checked landing, not a recovered history.** Both functions replay each candidate and keep it only if the native tick succeeds and lands within $2^{-26}(1+|y|)$ of $y$. This tolerance applies near zero as well as at large targets; it does not bound error in the starting state. An empty list need not mean there is no real predecessor. Nor is a passing candidate necessarily unique: supergolden sends $1$ and $(5\pm\sqrt{33})/4$ to $2$. Reversing a recorded mixed drive needs its commands and branch notes; save the represented states for bitwise undo. Replaying the other family in reverse order, or reading $1/x$, goes elsewhere: from $761/422$ these give about $0.68$ and $422/761$.

**GA card · which versor carries the backward tick.** On the conformal line, translators and dilators are versors, and so is inversion in the unit point pair $\pm1$. Newton's step commutes with every affine change $z=A(x)$, because $(P\circ A)'=hP'\circ A$. The translator–dilator $A(x)=-q/3+hx$ with $h^3=1-2q^3/27>0$ gives $R_q\circ A=h^3F_Q$, $Q=q^2/(3h^2)$. It therefore conjugates the forward tick at $Q$ to the reciprocal tick at $q$, maps the forward poles $\pm|q|/(3h)$ to $0$ and $-2q/3$, and maps **exact** predecessor sets to one another. Rounded lists need not correspond: each is checked in its own coordinate. At $q=3/\sqrt[3]4$ it gives $Q=q$: fold to fold. Inversion also carries rests to rests, since $x^3F_q(1/x)=-R_q(x)$, but Newton's step does not commute with it. Reading $1/x$ changes what you see, not what the pump does. [Exact branch counts, affine check and fold behaviour](../../src/experimental/pump.rs).

### Can opposite families return a moving state to unity?

**Yes, at a specific charge for each order.** Carry one state through both native ticks at the same held charge $q\in[-2,2]$. Do not multiply two readings, blend residuals, or invert either tick. Start at $1$:

| Repeated pair | Charge | First landing | Second landing |
|---|---|---|---|
| Either order, neutral | $0$ | $1$ | $1$ |
| Forward then reciprocal | $3-3/a$ | $a=(\sqrt{15}-1)/2$ | $1$ |
| Reciprocal then forward | $3(1-b)/(2b-1)$ | $b$, the real root of $4b^3-4b^2-b-2=0$ | $1$ |

For the first order, $a=3/(3-q)>0$. Substitute $q=3-3/a$ into the reciprocal tick at $a$. Its numerator minus its denominator is $(a-1)(2a^2+2a-7)$. Only the displayed nonneutral root is positive; $1.43<a<1.44$ puts the charge in $(0.90,0.92)$ and both slopes above zero. In the reverse order, $b=(3+q)/(3+2q)$ excludes the pole $q=-3/2$ and never equals $1/2$. Substitute $q=3(1-b)/(2b-1)$ into the forward return equation. Clearing $2b-1$ leaves $(b-1)(4b^3-4b^2-b-2)=0$. The cubic is negative for $b\le0$ and has just one positive root by its single sign change. It lies in $(1.40,1.43)$, gives $-0.70<q<-0.66$, and neither tick is at a pole.

**What disappears?** Sample only at pair boundaries: all three drives give $1,1,1,\ldots$ in exact arithmetic. Sample once halfway through a pair and the three distinct readings $1,a,b$ identify the drive. Under equal odds on these three choices the boundary trace gives zero information about the choice; the midpoint supplies $\log_2 3$ bits. This is loss of the intermediate motion from the readout, not erasure of the state.

Nor are the two ticks inverse maps. At either nonneutral return the pair's derivative is **negative**, unlike the identity's $+1$. For a Newton tick on $f$ that takes $x$ to $y$, the derivative is $(x-y)f''(x)/f'(x)$. The two displacements have opposite signs here, while both ratios $f''/f'$ are positive at the tabulated states. A small change to the starting value therefore survives with its sign reversed. The [mirror replay](../../examples/pump_entry/mirror.rs) (`cargo run --locked --offline --features experimental --example pump_entry -- --mirror`) checks the midpoint and return to unity to absolute error below $10^{-12}$ for eight pairs; the exact returns follow from the factorizations.

Two competing pulse histories read with quantized centers $z_0,z_1$ and integer error at most $e$ are distinguishable in one read exactly when $|z_0-z_1|>2e$. Overlapping readouts can later separate under a common drive; identical states cannot. Replaying a known reset and pulse, or retaining the write in a latch, is a different access model from inferring it passively. [Pulse and control](../../examples/pump_entry/memory.rs).

### Can the next reading recover a missing family label?

Suppose the charge $q\in[-2,2]$ is **known and held**, but the log omitted which cubic the pump drives. Observe the starting state $x$ and its exact landing. At any positive start, **one accepted tick distinguishes the families if $q\ne0$**. On the signed state space the worst case is two accepted ticks for the named nonzero charges, or three for a fractional charge, apart from a permanent tie. These are counts of transitions, not counts of independent sensors.

To see where the test fails, compare the native Newton steps for $F_q$ and $R_q$. First exclude zero denominators. With $u=x+1/x$, their difference is

$$N_F(x)-N_R(x)=\frac{q x^2[(u+1)^2+q-3]}{(3x^2-q)(3x^2+2qx)}.$$

For $x>0$, $u\ge2$ makes the bracket positive. For $x<0$ and $q\ne0$, equality requires $u=-1-\sqrt{3-q}$: the only candidates are a reciprocal pair. Substituting $q=3-(u+1)^2$ into either valid step gives the common landing $y=x^2/(2x+1)$. A second tick can agree only if $y$ is still in that pair:

- $y=x$ gives $x=-1$, $q=2$. Both families stay there forever. Near this root their difference has numerator $2(x^2+1)(x+1)^2$: even the first-order response fails to separate them.
- $y=1/x$ requires $(x+1)(x^2-x-1)=0$. The only other negative start is $-1/\varphi$ at $q=2\sqrt5-3$. The first shared tick reaches $-\varphi$; the second lands outside the pair, so the **third** distinguishes. For a named-charge example needing two ticks, $q=-1$ takes $-\varphi^2$ to $-\varphi$ under both laws, then their landings differ.

At zero charge the laws coincide everywhere. A refusal is not a landing: $x=-1/2$, $q=3/4$ zeros both slopes, whereas from $x=0$ at nonzero charge only $R_q$ refuses in exact arithmetic. The read counts assume accepted moves, not repeated retries at a pole. If a finite meter cannot resolve the difference, log the family bit rather than infer it from rounded states.

## Change the degree, not just the charge

For integer $n\ge2$, $x^n-qx-1=0$ gives positive chart $Q_n(r)=r^{n-1}-1/r$ and tick $((n-1)x^n+1)/(nx^{n-1}-q)$. The chart is strictly increasing. Put $x=-v$, $v>0$: for even $n$ the negative-root charge $1/v-v^{n-1}$ decreases onto all reals; for odd $n$ it is $1/v+v^{n-1}$ with minimum $n/(n-1)^{(n-1)/n}$. That minimum is the odd-degree fold. At $q=1$ we recover golden in degree two and plastic in degree three. The higher rungs are not all radical formulas. For $n\ge5$ the charge-one trinomial has splitting group $S_n$. Factoring modulo three primes shows the same group at every irreducible whole-charge station from degree three to nine with $1\le|q|\le3$, except the cyclic cubic at $q=3$. The sextic left by $x^7-2x-1$ and the octic left by $x^9-2x-1$ also have groups $S_6$ and $S_8$. [Degree ladder and hypotheses](../proofs/pump/degree.md).

Choosing $q=\pi$ leaves the degree **three**; it gives a real pump and a smooth rest, not another integral station. The companion sends $(a,b,c)\mapsto(c,a+qc,b)$ with determinant 1, but its characteristic coefficient $-q$ prevents preservation of any full-rank integer lattice for noninteger $q$. Unit volume and an integer update are different advantages. [π versus 3](../proofs/pump/pi.md).

## The Coxeter ladder

The forward and reciprocal laws, combined with one delay, give the Coxeter polynomials of the $E_n$ diagrams: $x^{n-2}(x^3-x-1)+(x^3+x^2-1)=(x-1)E_n$. The rotating, unity and Salem rungs, the lattice determinant $9-n$, the rank returns, plastic's quintic, other stars and the rungs on the compact chart all live on [the ladder sheet](ladder/star.md#balance-the-dual-pair-rotation-unity-salem).

## Close the dual pair: one chart, one trace

Read each state on the stereographic chart $c=(x-1)/(x+1)$; [the ladder sheet](ladder/star.md#one-compact-chart-unity-and-the-flip-as-poles) reads its rungs on $u=c^2$.

**Newton's square-root tick squares this chart.** For $x^2-1$ Newton's tick is $x'=(x+1/x)/2$. Substituting into $c'=(x'-1)/(x'+1)$ and multiplying through by $2x$ gives

$$c'=\frac{x^2-2x+1}{x^2+2x+1}=\frac{(x-1)^2}{(x+1)^2}=c^2,$$

so after $k$ ticks $c_k=c_0^{2^k}$. If $x_0=\coth t$ then $c_0=e^{-2t}$, and $x_k=\coth(2^kt)$: each tick doubles the rapidity. A start $x_0=\tanh t$ in $(0,1)$ has $c_0=-e^{-2t}$ and lands on $\coth2t$ after one tick. For $x^2-a$ with $a>0$, writing $x=\sqrt a\,X$ turns the tick into the same tick on $X$, so $(x-\sqrt a)/(x+\sqrt a)$ squares.

The readings follow:
- **Fixed points.** $c=0$ (unity, $x=1$) and $c=\infty$ (the flip, $x=-1$) are the two superattracting fixed points: the right half-plane flows to unity and the left half-plane to the flip.
- **Julia set.** The unit circle $\lvert c\rvert=1$ is the imaginary $x$ axis. The tick keeps it and doubles the chart angle there, which is chaotic. $x=0$ and $x=\infty$ lie on it.
- **Dual pair.** Inversion $I(x)=1/x$ exchanges $c$ and $-c$. Squaring **merges** these inputs: $N(2)=N(1/2)=5/4$, whereas $I(N(2))=4/5$. Thus $N\circ I=N$, not $N\circ I=I\circ N$. On the quotient $u=c^2$ the update is well defined: both inputs have $u=1/9$ and their common landing has $u'=1/81=u^2$. The input label is lost after one tick.

The conjugacy is classical: Schröder (1870) and Cayley (1879, "The Newton–Fourier imaginary problem"). Ours is only its alignment with the pump's chart, where unity and the flip are the poles.

**Obstruction for a cubic with three distinct roots.** Each root is a superattracting fixed point of its Newton map. A power map $c\mapsto c^d$ for integer $d\ge2$ has only two such fixed points ($0,\infty$), and Möbius conjugacy preserves their count. No Möbius chart can therefore turn this cubic Newton map into a power map. Convergence is a separate issue: for $x^3-2x+2$, Newton cycles $0\to1\to0$ instead of reaching a root. Neither observation rules out other algorithms. See [the implemented cubic tick](#drive-the-state-price-entry-before-settling). Test: `cargo test --locked --offline --features experimental --example pump_entry newton_square`.

**GA card · What is squared?** On the imaginary $x$ axis the unit chart value $c=e^{i\theta}$ can be represented by the even element $\cos\theta+B\sin\theta$ with $B^2=-1$; squaring doubles its parameter $\theta$. On $x=\coth t>1$ the positive scalar $c=e^{-2t}$ encodes a boost parameter: $c^2=e^{-4t}$ corresponds to $t\mapsto2t$. It is the chart parameter that squares, not the input vector $x$. The fixed states $x=1,-1$ map to the sphere points $c=0,\infty$, neither an invertible finite versor. The scalar units $c=1,-1$ instead both square to $1$.

### When do two fair tapes reveal a shared start?

**Save the pairing and the tick number.** Two tapes can each look
exactly like independent fair tosses. Even the first pair can look like
two independent tosses, yet the next pair is certain to disagree and
every later pair certain to agree. Predict which offset does that.

On the [square-root chart](#close-the-dual-pair-one-chart-one-trace)
write $c=e^{2\pi i\theta}$ with angles in **turns**. Draw $\theta$
uniformly on $[0,1)$, set the second angle to $\theta+\delta$ modulo
one, and double both modulo one at each tick. Start reading at tick
zero, **before** the first doubling: report zero below $1/2$, one at
or above it. This uses the circle map, including at the chart poles,
not a floating-point Newton division there.

Each read takes the next binary digit, using terminating expansions at
dyadic boundaries. This is the [symbolic dynamics of the doubling
map](https://webspace.maths.qmul.ac.uk/s.r.bullett/cf_chapter4.pdf).
Each length-$h$ word specifies one half-open interval of length $2^{-h}$.
Both starting angles are marginally uniform, so **each tape alone** has
the fair independent law. All randomness here came from preparation.

Withhold the chance $p_t$ of a mismatch at tick $t$ across fresh starts.
The two half-circles differ on two arcs, each the shorter distance between
their starting points. Writing $d_t$ for $2^t\delta$ modulo one gives
$$
p_t=2\min(d_t,1-d_t),\qquad p_{t+1}=2\min(p_t,1-p_t).
$$

| Offset | Mismatch from tick zero | What survives? |
| --- | --- | --- |
| $0$ | $0,0,\ldots$ | Identical from the start |
| $1/4$ | $1/2,1,0,0,\ldots$ | Separation doubles to a half-turn, then the angles merge |
| $1/3$ | $2/3,2/3,\ldots$ | The offset alternates between $1/3$ and $2/3$ |
| $\sqrt2-1$ | $2\sqrt2-2,6-4\sqrt2,\ldots$ | No repeat and no merger |
| Two independent starts | $1/2,1/2,\ldots$ | No shared offset fixed across trials |

At a quarter turn even conditioning on a first `00` leaves the next
answers opposite; at zero offset the same `00` leads to agreement.
Independent starts keep the next mismatch at $1/2$. Mismatch alone
loses the sign of the offset. A repeated folded distance would imply
$(2^s\pm2^t)\delta$ integral for some $s>t$, impossible for an irrational.
This says nothing about normal digits or how often a particular range
is visited.

**Could a finite machine fake both tapes forever?** Allow a finite
Markov chain, arbitrary initial law, fixed transitions and fixed
paired readout, possibly randomized, but no external clock or changing
parameters. It can match the whole joint law **exactly for rational
offsets and only those**.

* For $\delta=a/q$, store a cell $i$ among $2q$ equal intervals and
  an offset numerator $j$ modulo $q$. Start with uniform $i$ and
  $j=a$. Read the halves containing cells $i$ and $(i+2j)\bmod 2q$,
  then update
  $i\gets(2i+B)\bmod 2q$, $j\gets2j\bmod q$ with a fresh fair bit $B$.
  A point uniform inside its cell doubles onto the two successor
  cells with equal weight, uniform inside each. Neither read subdivides
  the cell. Thus even conditional on the entire cell history this
  transition works, proving equality for every word, not just $p_t$.
  This uses at most $2q^2$ states and continuing randomness.
* For any finite chain take a common multiple $L$ of its recurrent
  periods. The $L$-step chain has only aperiodic recurrent classes;
  transient mass vanishes and each class converges. Thus along each
  residue modulo $L$ the mismatch probability converges, even from a
  nonstationary start ([Gallager, lecture 7, slides 15–18](https://ocw.mit.edu/courses/6-262-discrete-stochastic-processes-spring-2011/2fdbd4633466ba1429e7cc24bce37514_MIT6_262S11_lec07.pdf)).
  But $p_{kL}$ iterates the $L$-fold tent map above. Any limit must be
  a fixed point by continuity. Near that point the distance to it
  multiplies by $2^L$ on either incident linear piece, even at a corner.
  Convergence therefore requires hitting it exactly. Repetition forces
  rationality as above.

**A recording has a last tick.** For $h$ reads let $W=2^h$ and
$W\delta=d+f$ with integer $d$ and $0\le f<1$. Draw one uniform
word $u$ and independently a bit $B$ of probability $f$ for one.
Preload $u$ and $(u+d+B)\bmod W$ and shift them out. This matches the
whole prefix law: the fractional position of $W\theta$ within word $u$
is uniform, and addition carries precisely on the last fraction $f$.
It needs only finite storage for fixed $h$, though the initial weight
$f$ may require exact real precision. It can output zeros afterwards.

Even with rational weights, shifting the calibrated offset by at most
$\epsilon$ changes the word pair with probability at most
$\min(1,W\epsilon)$ under the same start: only crossings of the $W$
boundaries matter. Truncating the irrational example to six bits gives
$26/64$, predicting merger at tick six where the exact mismatch still
exceeds $9/10$. The inference costs a common seed, aligned boundaries,
synchronized ticks and enough offset precision for the requested horizon.
Finite samples alone neither prove that preparation nor rule out every
finite-state rival.

The [bounded replay](../../tests/research_witnesses/paired_tapes.rs)
intersects word intervals directly, counts all short paths of the cell
chain and checks the preloaded words, including a bracket around the
irrational offset. Run `cargo test --locked --offline --test research_witnesses paired_tapes`.

### Close the dual pair on the sphere

Write $x=X/Z$. Swapping $X$ and $Z$ turns the forward law into the reciprocal law at the same charge: $R_q(x)=-x^3F_q(1/x)$. On the stereographic sphere this swap is a half-turn about the axis through $\pm1$. It fixes $\pm1$, exchanges $0$ with $\infty$, and keeps the unit circle. The quotient by the swap is $y=x+1/x$. There the palindromic sextic $F_qR_q$ becomes one cubic,

$$T_q(y)=y^3+qy^2-(q+3)y-(q^2+2q+2),$$

whose roots are $r+1/r$ over the roots of $F_q$. Each forward rest and its reciprocal rest become one point. Zero charge gives $(y-2)(y+1)^2$, from the cube roots of unity. The golden charge $q=2$ gives $(y+2)(y^2-5)$. Plastic $q=1$ puts $\rho+1/\rho\approx2.0796$ in $(2.079,2.080)$.

The closure has a price. A Möbius map carries any three distinct points to any three others, so under full projective symmetry every cubic with distinct roots looks like $x^3-1$ and the dial disappears. The dial survives because the tick marks a point. On $[X:Z]$ the forward tick is $[2X^3+Z^3:3X^2Z-qZ^3]$. It fixes $\infty=[1:0]$ with multiplier $3/2$, so $\infty$ is a repeller. The tick also does not commute with inversion: at $q=1$, the forward tick read through $x\mapsto1/x$ sends $3/2$ to $9/43$, while the reciprocal tick sends it to $40/39$. The maps that keep the pair $\{0,\infty\}$ and a root product of 1 are $x\mapsto\omega^kx$ and $x\mapsto\omega^k/x$. They form the dihedral group of the cube roots of unity, which acts on the sphere as a 120° turn about the poles and three half-turns about equatorial axes. This closes the laws, not the dynamics: it gives no Newton conjugacy and stabilizes nothing.

On either axis of the [signed family](pump/unified.md), the trace cubic is $T_q$. Reversal $(a,b)\mapsto(-b,-a)$ leaves the trace unchanged: at $y=2$ its value is $-(a+b)^2$. Unlike Newton's, [Laguerre's tick](pump/unified.md#a-tick-that-is-its-own-mirror) commutes with inversion.

### Can one running pump choose the mode of a carrier?

Let the forward pump state $y_k$ be the trace of a carrier with determinant one: $v_{k+1}=y_kv_k-v_{k-1}$, the companion of $x^2-y_kx+1$, followed by one tick $y_{k+1}=N_q(y_k)$. The carrier never feeds back into the pump. Its long-run mode is fixed by the rest $y^*$ the pump reaches, with the same walls as the [reciprocal trace](../research/phase/pump/pair.md):

| Rest | Carrier at the held trace | Example |
|---|---|---|
| $\lvert y^*\rvert<2$ | turns by $\arccos(y^*/2)$, bounded | $-0.254102$ (97.3°), $-1.860806$ (158.5°) |
| $y^*=\pm2$ | constant or linear drift; the negative wall also alternates sign | $y^*=2$ at $q=7/2$, $y^*=-2$ at $q=9/2$ |
| $\lvert y^*\rvert>2$ | one growing mode with magnitude $\lambda=(\lvert y^*\rvert+\sqrt{y^{*2}-4})/2$ and one decaying mode with magnitude $1/\lambda$ | at $q=4$, the rest $2.114908$ gives Salem $\lambda\approx1.401268$ |

At $q=4$ the three rests unfold to the roots of $w^6-w^4-w^3-w^2+1$. The pump's basin selects the limiting matrix, not the amplitudes of its two modes. These charges use the real Newton formula, not the command dial limited to $[-2,2]$.

**A larger reading is not a growing mode.** Start the forward pump at $a=5/4$ and alternate the charges $-185/128,188/625$. The Newton ticks give $a\to b=4/5\to a$, so the pump state and command phase both return. Reading each trace before its tick gives the lap $M=S(b)S(a)=\left(\begin{smallmatrix}0&-b\\a&-1\end{smallmatrix}\right)$. The unit input $(1,0)$ becomes $(0,5/4)$: its Euclidean length increases by 25%. Yet $M^2+M+I=0$, so **every** input returns after three laps. This is a prepared, commanded cycle, not a claim about attraction. Replay `carrier_length_can_grow`.

**What changes if the coefficient is real?** The charge chart $q=r^2-1/r$ already ranges over all reals as the positive rest $r$ increases from zero to infinity. A different knob is to hold the carrier trace $y$ directly. Its roots $(y\pm\sqrt{y^2-4})/2$ are a conjugate unit pair when $|y|<2$, a repeated sign at $|y|=2$ (the companion has a shear, not two independent fixed directions), and two real reciprocal gains when $|y|>2$. This classification does not need integrality.

What integrality adds is a return guarantee in the elliptic **quadratic**. The only integer traces inside the walls are $-1,0,1$; their polynomials are $\Phi_3,\Phi_4,\Phi_6$, giving exact periods $3,4,6$. This illustrates Kronecker's theorem (*Zwei Sätze über Gleichungen mit ganzzahligen Coefficienten*, 1857): a nonzero algebraic integer **all of whose conjugates** lie in the closed unit disk is a root of unity. It does not say the unit-circle conjugates of a Salem number repeat. Over the reals take $y=2\cos(2\pi(\sqrt5-1)/2)$: an exact return would make an integer multiple of an irrational turn integral. The Rust check separately finds no return of $(1,0)$ within $10^{-8}$ in either-coordinate maximum distance through 4096 ticks; that finite check is not the proof.

For the same integral quadratic, the smallest strictly expanding magnitude occurs at $|y|=3$: $(3+\sqrt5)/2$. This floor is proved, not conjectured. Across unbounded degree, [Lehmer's 1933 question](https://doi.org/10.2307/1968172) asks for a gap above one in **Mahler measure** (the product of all outside-root magnitudes for a monic polynomial), not in every individual root. With a real trace neither floor is needed: choose any $t>1$ and $y=t+1/t$ to get gains $t,1/t$; send $t$ down to one.

For a fixed trace $y$, the step preserves $Q_y(v,o)=v^2-yvo+o^2$ exactly. Its discriminant $y^2-4$ is the wall. **Bounded settling.** If $|y^*|<2$, then $Q_{y^*}\ge(1-|y^*|/2)(v^2+o^2)$, and the driven step differs from the fixed one by $(y_k-y^*)v_k$ in one slot. With $E_k=Q_{y^*}(v_k,v_{k-1})$,

$$\sqrt{E_{k+1}}\le\Big(1+\frac{|y_k-y^*|}{\sqrt{1-|y^*|/2}}\Big)\sqrt{E_k},\qquad \sqrt{E_K}\le\exp\Big(\frac{\sum_k|y_k-y^*|}{\sqrt{1-|y^*|/2}}\Big)\sqrt{E_0}.$$

A Newton orbit that converges to a simple root has a summable error: a finite head, then a quadratic tail. So every elliptic rest gives a bounded carrier, and the transient is one finite gain. The gain can be large: from $y_0=50$ at $q=2$ the carrier peaks near $1.5\times10^9$ before it turns at constant $Q$. This is a dynamical reading of the trace cubic, not evidence of a physical exchange or of operational value. Test: `cargo test --locked --offline --features experimental --example pump_entry carrier`.

**A pump that never rests.** At the center of a forward [lock window](../research/phase/pump/starts.md), the pump started at zero follows an exact $n$-cycle. A start in a different basin need not lock. The carrier on the cycle is governed by the product of its $n$ step matrices (the monodromy). Changing the starting phase cyclically permutes the factors, preserving the trace.

The numerical center traces for $n=3$ through $10$ are $2.0993$, $-1.8989$, $4.3987$, $-22.73$, $183.4$, $-2212$, $39713$ and $-1.062\times10^6$. Among the twelve centers through $n=14$ only period four is elliptic, with a turn of magnitude $161.7°$ per cycle. The others have a growing mode and a reciprocal decaying mode.

These are binary64 measurements: the return to zero must miss by less than $10^{-9}$, and the first two tabulated traces must agree within $10^{-3}$; the return tolerance is not an error bound on the trace.

The [off-center certificate](../research/phase/pump/starts.md#does-the-carrier-keep-its-type-off-center) instead encloses charges, the periodic branch, its pump multiplier, and the carrier trace. It proves rotation on a nonzero interval around period four and reciprocal growth and decay around period three, not throughout either lock window.

**Why the sign alternates.** The cycle leaves zero for $-1/q$ and climbs back along the negative half-line. Write its states as $y_k=-a_k$ with depths $a_0=0$, $a_1=1/q$, $a_2>\dots>a_{n-1}=2^{-1/3}$. The step $S(y)=\begin{pmatrix}y&-1\\1&0\end{pmatrix}$ obeys $S(-a)=-D\,S(a)\,D$ with $D=\operatorname{diag}(1,-1)$, so negating all $n$ traces multiplies the cycle trace by $(-1)^n$. The zero step is a quarter turn; expanding the product around it gives

$$\operatorname{tr}=(-1)^{n+1}\big[K(a_1,\dots,a_{n-2})+K(a_2,\dots,a_{n-1})\big],$$

where $K$ is the top-left entry of the step product: the continuant of $v\mapsto av-o$. At $n=3$ the trace is exactly $1/q_3+2^{-1/3}$. The bracket is positive for every period. The [far-field telescope](../research/phase/pump/starts.md) has a positive defect along the whole branch, so each depth exceeds $3/2$ times the next. Counting $j$ steps up from the bottom gives the floors $a_{n-1-j}\ge\ell_j=(3/2)^j2^{-1/3}$. At $n=4$ the bracket is $a_2(a_1+a_3)-2\ge\ell_1(\ell_2+\ell_0)-2>1$. For $n\ge5$ put $C=K(a_2,\dots,a_{n-2})$ and expand both continuants at their outer ends:

$$K(a_1,\dots,a_{n-2})+K(a_2,\dots,a_{n-1})=(a_1+a_{n-1})\,C-K(a_3,\dots,a_{n-2})-K(a_2,\dots,a_{n-3}).$$

The successive ratios of a continuant obey $r\mapsto a-1/r$. Each ratio grows with its depth and with the ratio before it, so the floors bound every ratio below. Read from the top, the ratios stay above $\ell_j-1$ while $\ell_j>2$, and end above $0.45$. Read from the bottom, they are never below $0.94$. All are positive, so $C>0$, and the two subtracted continuants are at most $C/0.45$ and $C/0.94$. The bracket is therefore at least $C\,(a_1+\ell_0-1/0.45-1/0.94)$, which is positive because $a_1\ge\ell_3\approx2.68$. Hence the sign is $(-1)^{n+1}$ at every period. `carrier.rs` checks the continuant form for $n\le14$, the floors, and this arithmetic.

**How fast it grows.** Put $L=3/2$, $h=2^{-1/3}$ and $B_j(q)=|b_j(q)|$, counting backwards from $B_0=h$. At a window center $q=q_n$, the depth $a_{n-1-j}$ equals $B_j(q)$ exactly. To sum over a *growing* cycle we need to compare these depths with $B_j(0)$, not just pass to the limit at each fixed $j$.

On $B>h$ the return map is $G_q(B)=(2B^3-1)/(3B^2-q)$. The logarithmic derivative $d\log G_0/d\log B=1+3/(2B^3-1)>1$: its inverse cannot enlarge a log-distance. Apply this to $B=B_{j+1}(q)$ and $B_{j+1}(0)$. Since $G_0(B)=(1-q/(3B^2))B_j(q)$, induction from equal starting depths gives
$$0\le d_{j+1}\le d_j-\log(1-q/(3B^2)),\qquad d_j=\log(B_j(0)/B_j(q)).$$
Along the center itinerary $B_{j+1}(q)\ge h L^{j+1}$ by the floors above. For small $q$ the increments are bounded by a geometric series of sum $O(q)$; hence $\sum_{j=1}^{n-2}d_j=O(nq_n)=o(1)$ since $q_nL^n$ has a finite limit. The [uncharged telescope](../research/phase/pump/starts.md) gives $B_j(0)/L^j=K+O(L^{-3j})$ with $K>0$. The log corrections to $\log K+j\log L$ are therefore summable.

The central continuant $C$ can be read from the bottom (a continuant is unchanged by reversing its arguments). Its ratios are $r_1=B_1(q)$ and $r_j=B_j(q)-1/r_{j-1}$ through $j=n-3$. Thus $\log C-\sum_{j=1}^{n-3}\log B_j(q)$ is a sum of $\log(1-1/(B_j(q)r_{j-1}))$ starting at $j=2$. Each summand has a finite limit as $q_n\to0$; $r_{j-1}>0.94$ and the geometric depth floor give an absolutely summable bound on the tail, independent of $n$. The sum converges to a finite constant. Finally the bracket in the trace formula is $C(a_1+O(1))$, with $a_1=B_{n-2}(q)\to\infty$. Combining the factors and summing $j=1,\ldots,n-2$ gives

$$\ln|\operatorname{tr}_n|=\tfrac{n^2}{2}\ln\tfrac32+\alpha n+\beta+o(1).$$

Here $\alpha=\log K-\tfrac32\log(3/2)$; the constant $\beta$ is not needed for the rate. The second difference of $\ln|\operatorname{tr}_n|$ tends to $\ln(3/2)\approx0.4055$; the Rust table checks differences centered at $n=8,\dots,13$ using traces through $n=14$. The ratio of consecutive per-tick growing factors tends to $\sqrt{3/2}$. This covers the centers on this return itinerary, not whole windows away from them.

**GA card · which motion the rest selects.** In the elliptic case $Q_y$ is positive definite and the step acts as a rotation in that metric. At $y=2$ the form is $(v-o)^2$: the difference is fixed and accumulates as a shear. At $y=-2$ removing the alternating sign gives the same drift law. For $|y|>2$ the form is Lorentzian: the null lines are $v=w_\pm o$ with $w_\pm=(y\pm\sqrt{y^2-4})/2$. Both slopes are negative for $y<-2$. The boost has rapidity of magnitude $\ln\lambda$ and a negative trace adds an overall sign reversal.

### Can one reading follow both turns and the stretch?

**Yes, over time.** At charge four we can keep both rotations and the growing and shrinking pair in one history instead of selecting one rest. Read one integer per tick. Six consecutive readings and just the two middle charges recover the middle state, even if the charge changes at every tick.

Use the forward cubic itself as the trace law $y^3=qy+1$, **not** the product of a cubic and its reversal. Keep two consecutive rows $s_n=a_n+b_ny+c_ny^2$. At tick $n$ read $c_n$, then use the host's integer $q_n$ in

$$s_{n+1}=(c_n,\ a_n+q_nc_n,\ b_n)-s_{n-1}.$$

At fixed charge this is the quadratic carrier above, evaluated at all three roots at once. At four the cubic changes sign in each of $(-2,-1),(-1,0),(2,3)$. The three preserved forms $Q_y$ are therefore two positive definite forms and one indefinite form. The trace law is cubic, the history has six coordinates and the sensor is linear. The [golden–plastic register](frames.md) also has six coordinates but a different operation: multiplying by $\varphi\rho$ does not give this reciprocal spectrum.

A switch keeps the coefficients, not three evaluations at moving roots. As in the [folded history](pump/unified.md#which-reader-keeps-a-folded-history), eliminate the lower coefficients:

$$b_n=c_{n-1}+c_{n+1},\qquad a_n=c_{n-2}+(2-q_n)c_n+c_{n+2}.$$

Apply this at the two centers. Five zeros still allow **any** sixth reading: these formulas give the two rows, and the step runs backwards by swapping them. Even the six readings $(0,0,1,0,0,0)$ leave the seventh undecided if the third charge is missing and the others are three. Put $u_n=(q_n-3)c_n$. Adding the two neighboring $a$'s gives

$$c_{n+3}=c_n-c_{n-3}+u_{n-1}+u_{n+1}.$$

So the seventh reading is zero or one as the third charge is three or four.

**One open tick can cause drift; two can prevent it.** In each nine-tick block the host may hold three throughout or use four at ticks 0 and 2 only. Even a choice based on the entering reading keeps every trajectory bounded in exact arithmetic. Dropping just the second pulse from every paired block can give linear drift.

At three, $w^6-w^3+1$ divides $w^9+1$, so the plain block negates all six coordinates. Write $(x,z)$ for the readings at 0 and 2 *without* pulses. A unit input $u_0$ adds one at lags 2, 4, 5 and 7 and zero at the other lags through 10, then $-1$ at 11, by the scalar recurrence. Thus the first pulse adds $x$ at tick 2; the second sends $x+z$. At the next boundary the new plain readings are

| Pulses | Next $(x,z)$ |
|---|---|
| First only | $(-x,-z-x)$ |
| Both | $(z,-x-z)$ |

The first map shears on repetition. The second returns these readings after three blocks. When $x=z=0$ the pulses do nothing, so the paired block $B$ negates every state invisible to these two readings. Hence $(B+I)(B^3-I)=0$ and $B^6=I$. Plain blocks commute with $B$; only finitely many boundary maps and within-block prefixes occur. This does not bound arbitrary switching or guarantee that the chosen integer words fit.

[`cubic_next` and `from_cubic_reads`](../../src/experimental/joining/port.rs) check final `i64` coefficients. [Replay](../../examples/pump_entry/carrier.rs): `cargo test --locked --offline --features experimental --example pump_entry carrier::`.
