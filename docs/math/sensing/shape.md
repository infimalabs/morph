# Peaks, bends and cuts between samples

[Sensing](../sensing.md) · [Math index](../README.md) · [Tags G, U, M, I](../sensing.md#which-advantage-comes-from-where)

Three samples can establish a sampled peak; four can establish opposite signs in two successive second differences. Neither pins a continuous feature to an exact time.

## Differences and their error weights

**G.** $\Delta x_t=x_{t+1}-x_t$ has weights $(-1,1)$; $\Delta^2x_t=x_{t+2}-2x_{t+1}+x_t$ has weights $(1,-2,1)$. Any stencil $w$ moves by at most $e\sum|w_i|$, attained by perturbing along the signs of $w$: $2e$ for a slope, $4e$ for a curvature. A sign is certified exactly when $|wx|>e\sum|w_i|$.
**Why it matters.** This certificate needs no recurrence and assumes no noise cancellation: each sample error may vary independently within its bound.

## Peaks and troughs: observed or predicted?

**G — three readings.** For consecutive counts $(a,b,c)$, the middle tick is a certified strict local maximum exactly when $\min(b-a,b-c)>2e$. For a minimum use $\min(a-b,c-b)>2e$. Each gap can lose $2e$ by moving the middle and one neighbor toward each other; equality permits a tie. Thus $[2,5,2]$ certifies a peak for $e<3/2$. This compares **first** differences, not curvature, and needs one tick after the candidate. A continuous source through a strict sampled peak attains a maximum somewhere inside the three-tick window, not necessarily at the middle tick. In the [returning-pulse study](../../research/recursive/queue-boundary.md#price-sets-the-boundary-not-geometry) the known target peaked at tick 1201; the least-cost switch was 913. Those were different observables, not a blind peak-detection test.

**M — an earlier, conditional read.** On an exact forward golden quadratic or plastic cubic history, $\Delta x_t=x_{t-d}$ with $d=1$ or $4$ respectively ([why subtraction is a delay](../recurrences/steps.md#when-addition-or-subtraction-is-a-shift)). Thus a positive $x_0$ followed by a negative $x_1$ predicts a strict peak at tick $d+1$: the incoming slope there is $x_0$, the outgoing slope is $x_1$. Reverse both signs for a trough. With seeds $(2,-3)$ golden gives $(-3,-1,-4)$ around tick 2. Plastic with seeds $(2,-3,u)$ gives $(u-3,u-1,u-4)$ around tick 5, whatever the third seed. Knowing the **law and its zero** lets you name the peak before knowing its height; directly advancing the same recurrence agrees. Two readings alone do not establish either law.

### What peaks in a complex history?

Complex numbers have no intrinsic maximum or minimum. Choose the readout first. A fixed real projection $p_t=\operatorname{Re}(e^{-i\theta}z_t)$ inherits the same real-coefficient recurrence and delay. Radius does not: writing $h=z_{t-d}$, the change in squared radius is $|z_t+h|^2-|z_t|^2=2\operatorname{Re}(\bar z_t h)+|h|^2$. Its sign depends on the direction of the step relative to the current point, not just its length.

Take the upper complex root $\beta$ of the plastic cubic and $z_t=\beta^t$. The conjugate roots sum to $-\rho$ and have product $1/\rho$. At ticks $-1,0,1$ the **real parts** are therefore $(-\rho^2/2,1,-\rho/2)$: a strict peak. The **radii** are $(\sqrt{\rho},1,1/\sqrt{\rho})$: strictly falling. Conjugating the entire history reverses its rotation but preserves both lists. An oriented second channel can distinguish the directions; computing powers of the same real reading cannot. Golden's other root is real, so its single conjugate does not supply this rotating mode. [Oriented harmonic read and its real-only control](../../proofs/harmonics.md).

### A held frame on either side of the pump fold

Fix the charge $q$ and independently calibrate its positive forward rest $r$ ($r^3=qr+1$). The following is a **linear history at that charge**, not a succession of Newton updates. Read a reciprocal-law window in reverse tick order first. In either case put $y_n=(2/r)^n x_n$, starting the window at $n=0$. The rescaled positive mode doubles every tick. Substituting $x=rz/2$ in the characteristic polynomial gives

$$ (z-2)\big[(z+1)^2-\eta\big],\qquad \eta=1-4/r^3. $$

Subtract twice the current normalized reading from the next to cancel that doubling mode. Undo the common alternating sign: $v_n=(-1)^n(y_{n+1}-2y_n)$. The remaining quadratic law is **$\Delta^2v_n=\eta v_n$**. Below the fold ($\eta<0$) the two de-alternated multipliers $1\pm i\sqrt{-\eta}$ turn in a real plane. Above it ($0<\eta<1$) they are two distinct positive rates $1\pm\sqrt\eta$; before de-alternation both modes flip sign. At equality $v_n=A+Bn$: the two coordinates are a level and a slope, not two separately rotating sources. A scalar sequence need not show either mode if its seed does not excite it.

**Same three inputs on both sides.** Take $(y_0,y_1,y_2)=(0,1,0)$. The expanded cubic gives $y_3=3+\eta$; consequently $(v_0,v_1,v_2)=(1,2,3+\eta)$. At $\eta=-1/4,0,+1/4$ the first two readings of $v$ are identical; only the third reveals curvature $-1/4,0,+1/4$. These are exact calibrations ($r^3=4/(1-\eta)$), not rounded floating-point charges declared equal to the fold. A pure doubling input instead gives $v=0$ on **all three**.

**What one read costs.** Direct subtraction gives exactly the same curvature, $\Delta^2 v_0=y_3-3y_1-2y_0$. If the normalized inputs each have independent hard error at most $e$, its error is at most $6e$, attained by choosing the error signs. Thus the two nonzero examples certify their curvature signs only at $e<1/24$; equality permits zero. For raw count error $\epsilon$ and exact gain $g=2/r$, the corresponding bound is $(g^3+3g+2)\epsilon$, not $6\epsilon$ in general. A zero curvature does not identify the fold when $v_0=0$. Even with nonzero $v_0$ this is a **check of a calibrated response**, not independent evidence of the charge used for calibration. It says nothing about curvature of the unfiltered source.

**All nine dial laws.** The map $q=r^2-1/r$ is increasing. Of $q=-2,-1,0,1,2$, the first four fall below $q_*=3/\sqrt[3]4$; only $+2$ lies above. Taking reciprocals of nonzero roots preserves the real-pair versus conjugate-pair distinction; the unity laws coincide. This gives seven distinct cubic laws below and two above, none at the fold. A sum from different laws need not pass any one four-word test. [Static fold and Newton pole](../pump.md#the-fold-is-not-the-pole) · [nine stationary laws and their shared modes](../recurrences/steps.md#one-step-its-reverse-and-its-stride).

## A four-word bend certificate

Take four counts one tick apart. Here $e$ is a hard bound on the error of each count, not an RMS estimate.

**G.** The four samples give two **signed second differences**, $\Delta^2x_0$ centred at tick 1 and $\Delta^2x_1$ centred at tick 2. A sign change in those differences is certified exactly when their signs are opposite and $e<\min(|\Delta^2x_0|,|\Delta^2x_1|)/4$. At equality one difference can be driven to zero. The certificate needs $x_3$, one tick after the later centre.

| Samples | Signed second differences | Sign change certified at $e=1$ (margin) | Plastic residual $x_3-x_1-x_0$ (bound $3e$) |
|---|---|---|---|
| $0,0,5,0$ | $5,-10$ | yes (1) | 0: exact plastic |
| $-20,-22,-35,-42$ | $-11,6$ | yes (2); first differences $-2,-13,-7$, no sampled turn | 0: exact plastic |
| $1,2,4,8$ | $1,2$ | no | 5: alarm |

The sign change is not a turning point or a recurrence mismatch. It says the successive secant slopes rise then fall, or fall then rise. No curve through the true samples can be convex throughout or concave throughout. If the source is twice continuously differentiable, each secant slope equals $f'$ somewhere inside its sampling interval. The mean value theorem between these three ordered points shows that $f''$ takes both signs within the window. It does not identify the interval containing an inflection.

**How closely does that locate the change?** At ticks $0,1,2,3$, both $f(t)=-t^2+\tfrac12t(t-1)(t-2)$ and $g(t)=-t^2+3\max(0,t-2)^3$ give $[0,-1,-4,-6]$. The second differences are $-2,+1$, so both signs survive $e<1/4$. Yet $f''=3t-5$ changes sign at $5/3$, **inside** the central cell, while $g''=-2+18\max(0,t-2)$ changes sign at $19/9$, **outside** it. Even exact readings do not identify the cell or the number of curvature changes.

## A cut between grid sites

**G.** Put an exact irrational cut at $s=4/\phi\approx2.472$ on unit sites. $\lfloor s\rfloor=2$ and $\lceil s\rceil=3$ bracket it one site apart. A prefix difference $S(k)-S(k-1)=x(k)$ reads one site, not a curvature and not a position inside $(2,3)$.

| Trace at $j=1..4$ | Readings | $\Delta^2$ at sites 2, 3 | Bend certified while |
|---|---|---|---|
| $(2j-5)^3$ | $-27,-1,1,27$ | $-24,+24$ | $e<6$ |
| $2j-5$ | $-3,-1,1,3$ | $0,0$ | never |

The two sites have opposite discrete curvatures on the cubic, but any cut in $(2,3)$, rational or not, selects the same sites. The cubic's known continuous inflection is at $2.5$, **not** at $4/\phi$. The cut is computable from its formula; locating an *unknown feature* inside that cell requires more observations or a source model. Rereading the same counts does not help.

**Candidate use, not a result.** Choose two neighboring samples around an ideal irrational cut to seek a bend. Any rational cut inside that same cell chooses the same samples. A claim of better placement needs a rule fixed before viewing the signal, held-out bends and an equal-read ordinary grid control; count misses and false alarms. [Same addresses, cubic versus affine signal](#a-cut-between-grid-sites).

## Which side of a unit boundary a power lands on

**G with contracting conjugates.** For positive integer $n$, neither $\phi^n$ nor $\rho^n$ is rational, but summing over the conjugates gives an integer trace. The discrepancy from that integer is signed, not the usual fractional part in $[0,1)$.
- **Golden:** $\phi^n-L_n=-(-1/\phi)^n$ for the Lucas integer $L_n$. The deviation alternates and has magnitude below $1/2$ for $n\ge2$.
- **Plastic:** $\rho^n-P_n=-2\operatorname{Re}\sigma^n$ for the Perrin integer $P_n$, where $|\sigma|=\rho^{-1/2}$ and $\arg\sigma\approx139.67^\circ$. Its magnitude is below $1/2$ from $n=10$ on ([power-sum bound](../recurrences/steps.md#one-step-its-reverse-and-its-stride)). Unlike golden the side does not alternate: for $n=1,\ldots,8$ the signs are `+--+-++-`.

Once that bound holds, rounding gives the trace exactly; **which side** the real power occupies can still be hidden by meter error. An integer trace need not be the nearest integer before that bound. This shrinking gap concerns successive *powers*, not successive integer budgets times a fixed irrational share. [Trace identities](../../research/phase/morphic-numbers.md).

## Three inflections that are not sample curvature

- **Dial.** The charge of a forward scale is $q=r^2-1/r$; $q''=2-2/r^3$ vanishes at $r=1$. That is a property of the coordinate: absolute and proportional sensitivity differ there. It is not an event in a waveform. [dial chart](../../proofs/dial.md)
- **Pump stability.** The unit-gain Newton step has denominator $3x^2-q$. From a positive state the next update stays positive when $q<3x^2$, with a pole at $q=3x^2$. This is a boundary in the current state, not in curvature. [pump stack](../../research/phase/pump/stack.md#safety-and-limits)
- **Economic marginal.** With $B(t)$ the bill for switching at tick $t$, the timing marginal $B(t+1)-B(t)$ compares waiting one tick with switching now; a one-time fee cancels from it. Seed 101: on the ramp the marginal turns positive at 693, the best switch, where the target has no inflection. On the S it turns positive at 1064 (best switch 1074), and the target inflection comes later, at 1201. An inflection seeker billed 13,136,905 against 1,166,981 for a queue threshold and fired at 922 on the inflection-free ramp. Price sets the boundary, not geometry. [queue boundary](../../research/recursive/queue-boundary.md#price-sets-the-boundary-not-geometry)

## Can a pitch read choose how to replace a lost speech frame?

The [`conceal` replay](../../../examples/conceal/main.rs) reads John Kominek and Alan Black's [CMU ARCTIC recordings and phone alignments](http://www.festvox.org/cmuarctic) from a local cache. It uses utterances `arctic_a0001`–`a0008` at 16 kHz, with `bdl,slt` for tuning and disjoint `jmk,awb` for scoring. No recordings are stored in the repository. Before scoring, the replay checks the SHA-256 of the ordered WAV and label digests against `f1809cca4c2de3791959563020189d207d0644ccd763f3478bc6dfc91c4cfaeb`.

At each erased onset, read the previous 40 ms of **received** speech and hold the choice until the next received frame. Both actions repeat the same phase-aligned pitch tail; **fade** also ramps that tail to zero over 20 ms. For each utterance number \(u\), the MT19937 mask reproduces `Random(8603 + u)`: start at frame `3 + randrange(4)`, advance five frames, and draw one or three missing frames with `randrange(2)` at each eligible start. This leaves two received frames even after a 60 ms loss. Four-frame spacing would leak the final erased frame of that burst into the next read. The scorer alone sees the clean target and alignments: a continuation stays in one vowel or sonorant from 5 ms before loss through its end; a consonant onset starts a stop, affricate or fricative from a nonpause phone during loss. All other losses count as other. These are alignment categories, not listening judgments.

The standard pitch gate uses centered normalized lag correlation on the latest 10 ms. The dyadic and plastic gates use the worst lag agreement over three trailing windows of width \(20/r^i\) ms, \(i=0,1,2\), with \(r=2\) or \(r=\rho\). Each correlation uses 40 sample pairs and the same lag is used across all windows. Fit one threshold per gate on the tuning speakers using squared reconstruction error, then freeze it. The matched replay computes the common score bank, both candidates and five decisions at each onset so all arms have one compute budget and no lookahead. It reports shared 95th-percentile latency, 20 ms deadline misses, and mean squared PCM error per missing sample in \(10^{-3}\) of squared full scale for every held-out length and category. Its timing is not a comparison of separately optimized decoders.

Two clean continuations can share an identical prefix: one sustains the cycle and the other fades. A causal predictor must give the same answer to both. The midpoint of the two targets attains the minimum worst-case error (one quarter of their mean squared distance), \(0.01017720\) on the synthetic pair. This shows a limit even for predictors outside the tested score bank. The held-out replay does not measure intelligibility or deploy a decoder.

Use `cargo run --locked --offline --release --example conceal -- --cache DIR` with the original WAV/LAB files or a directory printed by `corpus path`. An incomplete offline directory produces the exact `curl` commands for the missing pairs and stops. To fetch into the shared cache, run `cargo run --locked --offline --example corpus -- sync /tmp/morph-corpora arctic` ahead of time, or explicitly pass `--fetch /tmp/morph-corpora` instead of `--cache DIR` at first use. Both use the [manifest](../../../examples/support/corpus/manifest.rs) and verify the 3,324,596-byte pin. `corpus path ROOT NAME` checks locally and never fetches. A failed or interrupted sync never admits a partial corpus; an OS-killed run may leave a hidden staging directory, outside the resolved cache path.

On this corpus the mask gives 430 tuning losses and 570 held-out losses. All three fitted gates choose fade on every held-out loss: the extra pitch readings do not improve squared error over fixed fade here. The replay prints the six length-by-category rows and measures latency on the machine running it. Append `--untimed` to compare just the deterministic report across fetch paths.
