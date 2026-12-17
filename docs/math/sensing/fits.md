# Which histories fit the readings?

[Sensing](../sensing.md) · [Math index](../README.md) · [Tags G, U, M, I](../sensing.md#which-advantage-comes-from-where)

Start with the measurement you have: a positive amplitude band, signed counts, a wrapping word, or readings taken at a different cadence. The same number can mean different things on those ports.

## Can bounded marker readings rule out every line?

Suppose the calibrated horizontal coordinate $x_i$ is exact and the vertical
coordinate lies in a closed interval $[L_i,U_i]$. For a nonvertical line
$y=mx+b$ and a pair with $x_i<x_j$, every admissible slope satisfies

$$
\frac{L_j-U_i}{x_j-x_i}\le m\le\frac{U_j-L_i}{x_j-x_i}.
$$

Intersect those bounds over **all** pairs. At equal $x$, the vertical
intervals must overlap for a graph to fit. For a surviving slope, the
intercept intervals $[L_i-mx_i,U_i-mx_i]$ then overlap pairwise, so their
largest lower endpoint is a common intercept. Equality counts. If all $x$
are equal, the vertical line itself fits even disjoint vertical intervals.
If distinct $x$ occur and no slope survives, every compatible point set has
affine dimension two. This is a statement about these readings, not a new
motion law or an estimate of source count. No named algebraic root enters it.

If one band is an exact point, every surviving graph passes through it.
Intersect only the slope intervals from that point to the other bands,
and check that the same-column bands contain the point, in linear time.
Once vertical is ruled out, two conflicting slope intervals
and the point itself form the exclusion triple.

**Portable exclusion.** Each band is a strip in the $(m,b)$ plane, and by
Helly's theorem three of them already have empty intersection whenever all
do. `line::excluding_triple` returns those three original slice indices.
The two crossing slope bounds come from at most four bands, and one triple
of them suffices. A disjoint pair at one $x$ rules out only graphs, so the
certificate adds a band at another $x$ to exclude the vertical line too. A
recipient checks the triple alone: at the middle abscissa, compare the
middle band with the interval that lines through the outer two bands can
reach there; at a repeated $x$, compare the two bands directly. The indices
refer to that slice in that order, and the check needs integer products
below $2^{66}$.

**Resolution fork.** At $x=0,2$, read $y$ within $[-1,1]$. Any line between
those endpoints has $y$ within $[-1,1]$ at $x=1$. A third band $[1,3]$ thus
still admits the horizontal line $y=1$, although its midpoint misses the line
through the first two midpoints. The band $[2,4]$ rules out every line.
Two tapes with true middle heights 1 and 2 can give the *same* coarse band
$[1,3]$. A finer same-tick read of 2 excludes every line; a read of 1 does
not. A repeat of the coarse band changes neither answer. A stale stamp,
changed calibration or disjoint second reading of the *same point* invalidates
the combination rather than proving rank. Run `cargo run --locked --offline
--example stream_closure -- --signals` for the read costs, false alarms and
first decisive tick, including the tilted-line control.

## How many coordinates must one channel carry?

At fixed cadence, read $2k-1$ consecutive samples from one fixed linear meter on a homogeneous autonomous linear system, $y_t=cA^tv$. Stack consecutive $k$-word delay vectors as columns of the measured Hankel matrix $H$. The exact Hankel matrix $H_0=[cA^i]\,[A^jv]$ has a unit null vector $u$ if the state dimension $d<k$. Then $\|Hu\|_2=\|(H-H_0)u\|_2\le\|H-H_0\|_F\le k\varepsilon$ for per-reading error at most $\varepsilon$. This bounds the smallest singular value. Because $H$ is real symmetric, the other singular values are absolute eigenvalues. Each is at most the largest absolute row sum $B$, by the eigenvector equation at a component of greatest magnitude. Multiplying gives:
$$\lvert\det H\rvert>k\,\varepsilon\,B^{k-1}\implies d\ge k.$$
The five readings $(0,0,6,0,0)$ give $H=6$ times the reversal, determinant $-216$ and $B=6$. At $\varepsilon=1$ the bound is $108$, so the channel needs at least three coordinates. At $\varepsilon=2$ the bound is $216$ and the reading abstains, correctly: the third-turn tape $(-2,-2,4,-2,-2)$, which obeys $x^2+x+1$, lies within two of every reading.

The equality case extends to every $k\ge2$. Measure one pulse of height $k\varepsilon$ at the middle of $2k-1$ slots, with zero elsewhere. Subtract $\varepsilon$ from every slot and continue this corrected sequence periodically with period $k$. Each $k$ consecutive slots sum to zero, so the last $k-1$ slots determine the next with a linear recurrence of order $k-1$. The measured matrix is $k\varepsilon$ times the reversal; its determinant magnitude equals the bound. Replacing `>` by `≥` would claim an extra coordinate for this whole family. Replay the five-slot boundary with `cargo test --locked --offline --features experimental --lib a_pulse_certifies_three_coordinates_until_an_order_two_tape_fits`.

**Check the meter's zero before adding a moving coordinate.** One doubling coordinate reads $(1,2,4)$. The delay vectors $(1,2)$ and $(2,4)$ are parallel: signed area zero. Add a meter offset of one count and the readings become $(2,3,5)$: the area is now $2\cdot5-3^2=1$. At zero error this correctly certifies order at least two for the **recorded channel**, $2^t+1$. The second mode is constant; the source still has one moving coordinate. Subtract a calibrated offset, or include its possible size in the error budget: at $\varepsilon=1$ the same area no longer certifies two. Before switching models, test the candidate's prediction against a later reading that did not enter the fit.

A certificate costs $2k-1$ readings for order $k$. It names no law or rung: the first $k-1$ rows of an invertible $H$ give $k-1$ independent equations in the $k$ recurrence coefficients, leaving a line of solutions. Nor does it give an upper bound. A minor at or below the bound refutes nothing, so it does not license a step down. Perrin's seven counts certify three coordinates from their first five and abstain at four; appending a mode the meter never reads changes neither outcome. To test a *named* law instead, use its [residual on held-out readings](../recurrences/separation.md#what-order-is-visible-inside-one-five-slot-clock).

[`rank::certify`](../../../src/experimental/rank/certificate.rs) returns the signed determinant when it can compute it. An empty or even window is refused. An arithmetic refusal means either elimination ran outside `i128` or the determinant did not fit `i64`; even a true zero determinant can overflow during elimination. A comparison bound beyond `u128` is instead inconclusive: no representable determinant can exceed it.

**When a corner costs less than a trace.** Let $G=H^\mathsf TH$ and
let $P$ project onto the row space of a fitting $H_0$, of rank at most
$d$. Then $H_0(I-P)=0$, so
$\operatorname{tr}G-\operatorname{tr}(PG)=\|H(I-P)\|_F^2\le k^2\varepsilon^2$.
By Cauchy–Schwarz for the Frobenius inner product,
$\operatorname{tr}(PG)\le\sqrt{d\,\operatorname{tr}(G^2)}$. Thus, if
$\operatorname{tr}(G^2)>0$, the dimension is at least
$$\left\lceil\frac{\max(0,\operatorname{tr}G-k^2\varepsilon^2)^2}
{\operatorname{tr}(G^2)}\right\rceil.$$
The zero matrix gives no positive bound. If singular values are already
available, projecting off the top $d$ right singular vectors minimizes
the discarded squared norm, so a tail larger than $k^2\varepsilon^2$
also rules out $d$ and is at least as strong as the trace test.

This bounds the rank needed to fit the readings, not the rank of the
measured Gram matrix $G$. The noise allowance is the squared norm that
may lie outside the fitting row space.

Use the five samples $(4,0,0,0,4)$ with $\varepsilon=1$. Every
consecutive two-by-two minor and the full determinant vanish, but
$G=\operatorname{diag}(16,0,16)$ gives $\lceil529/512\rceil=2$.
The singular values $4,4,0$ also reject dimension one: the squared
tail is $16>9$. The corner needs neither a Gram matrix nor a
decomposition: any fitting two-by-two corner has diagonal entries at
least 3 and off-diagonal entries of magnitude at most 1, making its
determinant at least 8. The order-two law $y_{t+2}=4y_{t+1}-y_t$ starts
at $(7/2,1)$ and produces $(7/2,1,1/2,1,7/2)$, so two suffice.
At $(1,0,0,0,1)$ with the same error, the zero tape fits. Use the
corner here: all three methods can use the same readings, and the
extra arithmetic changes no decision.

**Which certificate wins under one multiplication cap?** Keep the same
five integer readings and allow error one per reading. With a budget of
50 integer multiplications, compare the trace test with every distinct
minor of orders one, two and three. This meter does not charge additions,
comparisons or indexing; it is not a wall-time measurement.

- Trace uses 18 products for the six upper-triangle entries of $G$,
  six squares for $\operatorname{tr}(G^2)$ (double the off-diagonal
  squares by addition), and one square for $U=\max(0,\operatorname{tr}G-9)$.
  Test $U^2>r\operatorname{tr}(G^2)$ for $r=0,1,2$ by repeated addition.
- A singleton passes if its magnitude exceeds one. For the six
  two-by-two minors, take the interval of the diagonal product minus
  the interval of the other product. For two different readings use
  the extrema of the four endpoint products; for a repeated reading
  take the square interval, including zero if the input contains it.
  The two products of a minor use disjoint readings, so their interval
  difference is exact. Cache the 11 product intervals: eight cost
  four products and three cost two, for 38. The full determinant
  costs nine more products by cofactor expansion, and $3B^2$ costs
  two. A two-by-two interval containing zero or a full determinant with
  $|\det H|\le3B^2$ does not certify its order.

Enumerate $[-4,4]^5$ in increasing maximum absolute entry, then
lexicographically within each shell. For each tape, fill $H_{ij}=y_{i+j}$
and compare the largest certified lower bounds, taking zero if no test
passes. Of 59,049 tapes, trace wins on 3,440, minors on 8,286, and
47,323 tie. The first wins in each direction are:

| Readings | $U^2$ | $\operatorname{tr}(G^2)$ | $\lvert\det H\rvert$ vs. $3B^2$ | Trace / minors |
|---|---:|---:|---:|---:|
| $(-3,-3,-3,3,-1)$ | 4096 | 2017 | $108<243$ | 3 / 2 |
| $(-2,-2,-2,-2,1)$ | 576 | 801 | $0<108$ | 1 / 2 |

For the second tape the nonconsecutive corner has determinant interval
$[-15,-1]$; adjoining rows and columns alone also suffice there.
Reject equality in either certificate: for instance $(0,0,3,0,0)$
gives $|\det H|=3B^2=27$, and the order-two tape $(-1,-1,2,-1,-1)$
fits. The first win rules out size two where this determinant bound
does not, not where every possible method for bounding the determinant
would fail. Neither test replaces the other on this search; use the
cheaper targeted minor when it already answers the dimension question.

## Did an impulse excite a mode or change the operator?

One marked impulse gives the same first reading, $+1$, in all six registered
plants below. They start with the same update. The fixed meter adds the first
four of five coordinates. In basis order $(x,y,z,w,v)$ the unforced step is
$(x,ay+cx,0,z,hv)$. Initially $(a,c,h)=(-1,0,3)$. A calibration pulse on
$e_x$ reaches only $e_x$; the observable row space is the span of the first
four coordinate rows. No input reaches $e_v$, and the meter cannot see it.

| Response to the marked event | What falsifies the explanation? |
|---|---|
| One corrupt word, no state kick | A second nonzero word without another input |
| Two-step transient on $e_z$ | Anything except $1,1,0,0,\ldots$ |
| Dormant sign mode kicked on $e_y$ | Not alternating while unforced, or a nonconstant response to a fresh $e_x$ kick |
| Same sign kick, permanent coupling $c=1$ | The unforced alternator looks **identical**; an independent positive $e_x$ kick must instead contribute $1,2,1,2,\ldots$ |
| Coupling and shifted pole $a=2$ | The sign kick now grows as $1,2,4,\ldots$ rather than alternating |
| Dormant sign kick and hidden change $h=4$ | Nothing on the granted ports can distinguish this from the unchanged sign law |

The independent probe is predeclared at tick 8. Its first word still agrees;
tick 9 distinguishes coupling. Negative probes reverse the signed difference,
sham and no probe do not separate the two laws. Both the constant and the
alternating response pass the two-tick identity $K_{j+2}=K_j$; sampling only
even lags from either positive probe gives ones. The odd-lag read is essential.

For the registered five-state plant the characteristic polynomial is
$(E-1)(E-a)E^2(E-h)$. On the challenge port the signed response is
$K_j=HA^j e_x$: it has minimal law $E-1$ before coupling, $E^2-1$ after
coupling, and $E-2$ on the shifted fixture. In the last case the constant
mode cancels **on this port**, not in the plant. No new pole appears in the
coupling-only case. The sign mode also occurs in the
[golden split receiver](../plastic/modes.md), but none of these plants
has Fibonacci growth. Its role here is exactly the factor $E+1$.

Run `cargo run --locked --offline --features experimental --example stream_closure -- --signals`.
Each reader sees only its own measured words. The separately labeled kernel
diagnostic subtracts a matched sham run, fits the first four differences,
checks a nonzero Hankel minor and forecasts the next four. Minimality here
uses both the measured lower bound and the registered two-coordinate response
as an upper bound; a finite matching window alone cannot prove permanence.

## Positive gain bands

**G, positive scale only.** If $x_t=Ar^t$ with $A,r>0$ and each reading lies in $[L_t,U_t]\subset(0,\infty)$, then $L_j/U_i\le r^{j-i}\le U_j/L_i$ for every pair $i<j$. For any surviving $r$ the amplitude intervals $[L_i/r^i,U_i/r^i]$ meet pairwise, so they share a point. An empty intersection rules out every constant gain, named or not.
**Check.** At $\pm1$: $[10,13]$ gives $12/11\le r\le14/9$, admitting plastic and supergolden. $[10,13,18,23]$ leaves only plastic among the nine. $[4,8,16,32]$ at zero error is gain 2 exactly, and none of the nine. [`gain.rs`](../../../examples/frame_rulers/interval/gain.rs)
**Limit.** A continuum of unnamed gains still fits. Compounding one positive scale cannot represent the signed, oscillating modes a recurrence carries; a gain fit names no law.

## Joint seed feasibility and the next change

**G, bounded integers.** For each law, try every starting triple within $\pm e$ ($(2e+1)^3$ triples) and keep those whose trajectory passes every later reading. The union of their next values is the set of possible next counts. Directions are taken against each trajectory's own latent last value. At most $9(2e+1)^3$ pairs, one pass each.
**Check.** $[10,1,1,9]$ exactly. Forward charge $-1$ ($x_{t+3}=x_t-x_{t+1}$) predicts 0; reciprocal charge 1 ($x_{t+3}=x_t-x_{t+2}$) predicts $-8$. Two laws survive, yet the direction is certainly down. Repeat-last (9) and slope (17) both miss it.
**Limit.** Possibilities, not probabilities. An empty set rejects the stated models, not a cause. Unity can pass every local window and fail globally: readings 0, 2, 4 at ticks 0, 3, 6 at $\pm1$. [frame](../../proofs/frame/intervals.md#what-does-a-stretch-of-readings-say-before-the-next-tick), [`interval.rs`](../../../examples/frame_rulers/interval.rs)

**If the display needs only an arrow**, compare the sign shared by all feasible histories with the sign of a point forecast, repeating the last count (flat), and leaving the display blank. Run `cargo run --features experimental --example frame_rulers -- --interval direction`. The [example](../../../examples/frame_rulers/interval/direction.rs) bills reads and candidate visits, scores the next *latent* change rather than a change in noisy readings, and prints the prices at which the cheapest action changes. It is a fixture for a sign-only caller, not a new reader API.

### Does one common history change a decision?

**A local rejection test.** Suppose the exact trajectory $x$ satisfies
$\sum_i c_i x_i=0$ on a window and each recorded $w_i$ is within $e$ of
$x_i$. Then
$|\sum_i c_i w_i|=|\sum_i c_i(w_i-x_i)|\le e\sum_i|c_i|$.
Errors with the signs of the coefficients attain the bound on one window.
The [streaming reader](../sensing.md#when-does-a-reading-demand-a-higher-rank)
rejects a residual above the bound. Passing does not join the local fits
into one trajectory, and a point forecast continues the recorded words,
not a particular exact trajectory.

**Check at one count of error.** For a constant, adjacent differences of
$0,2,4$ both reach the bound of 2, but the bands $[-1,1]$ and $[3,5]$
are disjoint. Changing the last count to 1 leaves exactly one compatible
level, 1. That last count misses the forecast 2 made from the first two
readings, but it does not disprove the level. A whole-prefix replay
intersects the bands and allows a next measurement of 0, 1 or 2.
For the period-three law $x_{t+3}=x_t$, the same screen passes
$0,0,0,2,0,0,4$ but no seed fits. Ending in 1 instead admits histories
whose next measurement is $-2$ through 2. Stopping at 9 of the 27
candidate seeds means the search ran out of work, not that the model
failed. Neither an empty set nor an unfinished search permits a commitment.
**Decision.** Commit four places when the rule says the next measured count fits; otherwise fall back at price $c$. A false commitment costs 1 and a correct commitment costs 0. Fix the action before revealing the count: $0,2,1$ then 2, and $3,5,4$ then 3 and, separately, then 5. The point forecasts 1 and 4 always commit and fail once. After $3,5,4$ the replay allows 3 through 5, so it falls back twice. With screen cost $s$ and replay cost $r$ per decision, the three totals are $1+3s$, $2c+3r$ and $3c$.

The replay beats the screen when $r-s<(1-2c)/3$, and beats unconditional fallback when $r<c/3$; equality in either comparison is a tie. The prices $r,s$ are nonnegative, but their difference need not be. At $c=1/2$, $r=0$, $s=1/10$, replay costs 1 against $13/10$ for the screen and $3/2$ for fallback. At $c=1$ replay must save more than $1/3$ per decision against the screen. These are constructed opportunities, not workload frequencies. Run `cargo run --features experimental --example frame_rulers -- --interval commit`; [`commit.rs`](../../../examples/frame_rulers/interval/commit.rs).

### Three bounded seeds from one late count

**One peek.** Ask a friend to write three secret digits, each 0 or 1. On each move add the first two numbers, append the sum, then cross out the first number. You may ask for the leftmost number once. Can you name all three starting digits?

Try starting with a single 1, first on the left, then in the middle, then on the right. After eight moves the three answers are $2,3,2$: left and right tie. After nine they are $2,4,3$. With several ones the answers add. All eight sums $0,2,3,4,5,6,7,9$ are distinct, so a peek of 5 means $2+3$: the start was $(1,0,1)$.

**Restart a running counter.** Keep that same plastic rule $x_{t+3}=x_t+x_{t+1}$ but allow any three integers in $[-3,3]$. You missed the start. At tick 20 you read **32**, signed and unwrapped. What comes next?

Round $49\cdot32/86$ and $37\cdot32/49$ to recover the previous two counts, **18 and 24**. The next count is $18+24=42$. To recover the start, apply the reverse step $(a,b,c)\mapsto(c-a,a,b)$ 18 times to $(18,24,32)$. It gives $(-2,0,2)$.

At the same tick, 33 instead gives $(2,0,-1)$ and predicts 44. Both starts lie inside the solid ball of radius 3, at squared distances 8 and 5. This recovers a **lattice point**, not an arbitrary real triple. Even inside that ball, reading 14 at tick 17 leaves both starts possible.

**Why waiting works.** For integer seeds $s=(x_0,x_1,x_2)$ in a known box $[-B,B]^3$, one signed, unwrapped count $m=x_n$ at a known, sufficiently late tick $n$ determines all three. The difference $x_{n-k}-\rho^{-k}m$ cancels the [growing mode](../plastic/modes.md#the-step-as-a-screw-about-the-growth-pole). For $k=1,2$ only a decaying conjugate pair remains, of size $O(B\rho^{-n/2})$. Once both errors are below half a count, rounding gives both predecessors exactly.

**Certify the rounding without a floating root.** Write $x_j=r_j\cdot s$, with $r_0=(1,0,0)$ and $r_{j+1}=(c,a+c,b)$ when $r_j=(a,b,c)$. To predict the count with row $t=r_{n-k}$, try a ratio $p/q=t_i/(r_n)_i$ at each positive denominator. The largest error of $(p/q)m$ on the box is exactly $B\lVert qt-pr_n\rVert_1/q$: choose the seed signs to attain it. Require it to be strictly below $1/2$ for both predictors. The three ratios suffice to find a best scalar predictor: $\lVert t-\alpha r_n\rVert_1$ is piecewise linear with bends at those ratios. This certifies rounding, **not** the first tick at which an exhaustive lookup is unique. Reject a decoded seed outside the box. Inside it, reversing the clock was exact, so the seed necessarily reproduces the word.

| For $B=3$ (343 possible seeds), first tick that… | What one measurement buys |
|---|---|
| **18:** separates every seed | Enumerating the codebook works. |
| **20:** certifies both rounds | $m=49x_0+86x_1+65x_2$. The worst errors of $49m/86$ for $x_{18}$ and $37m/49$ for $x_{19}$ are $15/43$ and $3/7$. A reading of 1 is impossible, but a one-count error can silently exchange 32 and 33. |
| **23:** corrects any single error of size at most one | The minimum spacing is 3; the two seeds read 74 and 77. Try the received integer and its two neighbours. Exactly one decodes inside the box under the stated error bound. |

This trades time and dynamic range for access, not for fewer bits. Tick 20 needs the range $[-600,600]$ (11 signed bits), tick 23 needs $[-1395,1395]$ (12). If the encoder already owns the seeds, three base-7 digits need only 9 bits with no wait. Without the seed bound, one linear integer reading has an infinite kernel. [Independent signed codebooks, exact decoder and error controls](../../../examples/frame_rulers/late_word.rs).

**When the sensor wraps.** Don't unwrap the word or round its predecessors. At a scheduled tick, reduce $r_n$ modulo $M=2^b$ and assign each possible seed's residue $r_n\cdot s\bmod M$ to that seed. For an error of at most one count, assign both neighbours **on the circle** too. A collision rules out that schedule; an unassigned received word rules out the model. With 343 seeds, exact recovery needs at least 343 residues (9 bits); correction needs $3\cdot343=1029$ (11 bits, five residues more than a 10-bit word has).

The plastic clock attains both minimum widths, but not at its first useful unwrapped ticks. At tick 18 the seeds $\pm(3,2,2)$ give $\pm256$: distinct integers, the **same** nine-bit word. Tick **43** is the first collision-free nine-bit read, with row $(340,109,352)\bmod512$. Tick **90** is the first one-error-correcting eleven-bit read, with row $(689,1898,1537)\bmod2048$. Here 2047 decodes to the zero seed (0 read one count low); residue 2 has no admissible seed. The [finite replay](../../../examples/frame_rulers/late_word.rs) checks every earlier row for a collision and independently advances all 343 seeds at each successful tick. This is a scheduled lookup, not a guarantee that waiting longer always helps. If all three seeds are accessible at the encoder, the ordinary base-7 label $j=0,\ldots,342$ fits directly in nine bits, or $3j$ in eleven bits with the same one-error protection and no clock delay.

## When can a sensor shorten its forecast?

Suppose the sensor reads one signed integer per tick, without noise or gaps. The proposed five-word law is $s_{t+5}=s_t+s_{t+4}$; the cheaper three-word law is $s_{t+3}=s_t+s_{t+1}$. The cubic is a factor of the quintic. Fit five readings and compare the forecast to a **sixth measured word**. On disagreement, neither trust the fitted continuation nor infer an extra dimension. On agreement, [the two factor residuals](../recurrences/separation.md#what-order-is-visible-inside-one-five-slot-clock) say which parts of the proposed parent are visible: zero, a two-word turn, the cubic, or both (order five). A pure turn needs two words, not five.

**Step down without changing the prediction.** For a cubic history, keep only its latest triple $(a,b,c)$. The two omitted words are $a+b-c,c-a$: this is `restore([a,b,c], [0,0])`, the lift with zero parked residuals. The quintic then predicts $(a+b-c)+c=a+b$, exactly the cubic prediction. Lifting after one short step gives the same five words as stepping after lifting. This holds as long as the cubic continues and the words fit. Silence also needs no extra mode. It need not mean the unobserved system is quiet.

**Step up from evidence, not padding.** The five-word windows $(0,0,0,0,0)$ and $(1,0,0,0,0)$ have the same latest triple but predict 0 and 1. Zero-padding cannot find which history occurred. The [causal replay](../../../examples/joining_return/order.rs) drives the [streaming rank reader](../sensing.md#when-does-a-reading-demand-a-higher-rank) over the turn, the cubic and the quintic, restarting after a miss. Each forecast is scored before its word is read. A miss restarts the window at the refuting word, so five more words must arrive before the quintic can be fitted and challenged again. Exact silence fits all three laws, and since neither the turn nor the cubic divides the other, the reader abstains. Arithmetic overflow is reported as its own verdict, not as a miss.

Run `cargo run --features experimental --example joining_return -- --order`. The fixture adds a six-beat component at tick 12 and removes it at tick 24. Without switch labels, the reader misses at both changes. It steps down at ticks 5 and 29, forecasting from three active words, and qualifies the quintic at tick 17 with five. These are forecast lengths, not memory or speed savings.

**Is a withheld forecast cheaper than a wrong one?** Price a correct forecast at zero, a wrong one at one, and a withheld one at $c\ge0$. If the caller may withhold on every tick, four policies are available on this 36-tick replay, including startup:

| Policy | Wrong | Withheld | Total loss |
|---|---:|---:|---:|
| Always withhold | 0 | 36 | $36c$ |
| Adaptive reader | 2 | 16 | $2+16c$ |
| Always quintic | 8 | 5 | $8+5c$ |
| Always cubic | 14 | 3 | $14+3c$ |

Always withholding is cheapest for $c<1/10$. The adaptive reader wins only for $1/10<c<6/11$: compared with silence it buys 20 forecasts at the cost of two misses; compared with the quintic it avoids six misses at the cost of eleven extra silences. The quintic wins for $6/11<c<3$, and the cubic for $c>3$. Neighboring policies in the table tie at each boundary: the adaptive reader ties silence at $1/10$ and the quintic at $6/11$; the quintic ties the cubic at $3$.

These thresholds describe this replay, not a deployment. To test a sensor policy, set the cost from the caller's actual fallback before collecting fresh streams; score each policy's next prediction or abstention on every tick, including acquisition. A held-out match tests a forecast. It does not certify stationarity, date a physical change or distinguish a new mode from measurement error.

## Trace plane and an unknown zero

**G.** Five words fix the coefficients $(a,b)$ of $x^3+ax^2+bx-1$ when $x_1x_3\ne x_2^2$ ([two equations for the two traces](../../proofs/frame/intervals.md#where-does-an-interval-sit-among-all-nine-laws)). The traces are $(-a,b)$. On the em calibration minute the fitted coefficients are $(-2.21730,2.21726)$; of 21,596 scored five-word intervals, 21,196 read a unique point. A point summarizes lag products; it is not evidence for a law.
**Offset.** Adding a constant $c$ moves each residual of a law $L$ by $L(1)c$. When $L(1)\ne0$, one row can always be fitted by choosing the offset; several rows must agree on it. On $[-7,-6,-3,-6,-2,-2,-1]$ eight laws fit the first row; only forward plastic fits all four, at offset $-7$. For **five words** and a free real offset there is one constraint $Hy=0$, $H=(E-1)L$. The least peak correction to a real compatible tape is $|Hy|/\sum|H_i|$, attained along the signs of $H$. Plastic has $H=(1,0,-1,-1,1)$; $(0,0,0,0,5)$ needs $5/4$ count. For longer tapes the row bounds are necessary, not sufficient for one jointly corrected history.
**Refusal.** At $a+b=0$ the traces agree and $L(1)=0$: no reading of this kind locates the zero. [`level.rs`](../../../examples/frame_rulers/interval/level.rs)

## Cadence: stride, aliasing and skipped ticks

**G.** Stride 2 gives $(2b-a^2,\,b^2+2a)$ and stride 3 gives $(a^3-3ab-3,\,b^3+3ab+3)$. Forward plastic at stride 2 is $(-2,1)$: on $[3,1,-1,0]$ the one-tick rule misses by 4, while the stride rule $y_3=2y_2-y_1+y_0$ fits exactly. That residual's weights $(-1,1,-2,1)$ give a sensitivity of $5e$, not $e$.
**U.** The integer map from dense seeds to $(s_0,s_3,s_6)$ has determinant of magnitude $|q|^3$. All coarse integer triples lift uniquely only at $q=\pm1$; $[0,1,2]$ fails for forward $q=2$.
**Aliasing.** At $q=0$ every third read sees one phase: $(3,0,0)$ and $(3,1,-1)$ both show only threes.
Even order-one modes do this. In the real multiplier bank
$\{-2,-1,0,1,2\}$ with unit initial amplitude, grouping by exact
square leaves two distinct pairs: $\{-2,2\}$ and $\{-1,1\}$.
Equal squares give equal readings at every even tick; one tick
later the signs are opposite. A trusted move of either phase or
one acquisition to an odd source tick separates them. An
**unmarked** one-tick phase error flips the sign of the $(-1)^t$
reading. A negative receipt at a nominally even tick rejects both
unit modes on that grid, but is compatible with an odd source tick.

Near equality is different. Compare $1^t$ and $(1001/1000)^t$ on
the even grid with error $1/500$ per reading. Their error bands still
overlap at tick 2 (gap $2001/10^6$), but are disjoint at tick 4 (gap
greater than $1/250$). The exact squared multipliers were never
equal. A count in the overlap cannot distinguish the candidates.
For an exact alias on a trusted grid, buy a marked off-grid
reading rather than another reading on the same grid.

**Spike or skip.** Assume three clean ticks, then precisely one fault at the fourth acquisition: its count is off by one, or one source tick is skipped. All later counts are exact and on cadence. Under forward plastic, $[0,0,1,1,1,1]$ fits both explanations; their next counts differ (1 versus 2). Three later reads distinguish those fault types for a known law; four suffice over all 81 ordered law pairs. A trusted **source** tick difference of 1 versus 2 distinguishes them immediately; an arrival timestamp need not. [Clock proof](../../proofs/frame/laws.md#what-changes-if-the-clock-skips-ticks) · [stride](../../../examples/frame_rulers/interval/stride.rs) · [timing](../../../examples/frame_rulers/interval/timing.rs).

### What survives another block cut?

For \(x_t=A\lambda^t\), a marked block of size \(m\) with coefficients \(w_j\) reads \(A W(\lambda)(\lambda^m)^k\) in block \(k\), where \(W(X)=\sum_{j=0}^{m-1}w_jX^j\). A second stencil \(V\) at stride \(n\) gives multiplier \(W(\lambda)V(\lambda^m)\) and clock \(\lambda^{mn}\). A zero multiplier **erases** that mode from the port. Equal coarse clocks **alias** distinct surviving modes. With fixed ports \(W_i\), put their responses to the fine modes with one coarse clock into columns \((W_i(\lambda))_i\). Given enough coarse readings to separate distinct clocks, full column rank within each collision is exactly the condition for unique amplitudes. Repeating the same insufficient read cannot distinguish a vector in its nullspace.

**Two, then three.** On aligned six-word blocks add a Fibonacci history to \(c+a(-1)^t+z_t\), with the sixth-turn rule \(z_{t+2}=z_{t+1}-z_t\) and seeds \(u,v\). Three pair sums erase the alternating contribution already at stride two. Summing those three erases the sixth-turn pair as well. All four periodic fine modes have coarse clock 1; even a single retained phase does not separate them. The two golden clocks survive the sum and are distinct from each other and from 1. The first three totals remove \(6c\) by differencing, leaving two equations for the golden seeds with determinant \(-2048\).

After subtracting the golden readings, the ordinary sum gives \(6c\). Keep three fixed contrasts between opposing phases \(j\) and \(j+3\), \(j=0,1,2\). Their halves are \(x=a+u,\ y=-a+v,\ z=a+v-u\), hence \(a=(x+z-y)/3,\ u=x-a,\ v=y+a\). **Three extra rational-linear readings are necessary** for unrestricted integer seeds: fewer rows on \((a,u,v)\) leave a nonzero rational null vector, and clearing denominators gives two indistinguishable integer inputs. This counts linear measurements, not arbitrary encodings. With just the first two contrasts above, \((1,-1,1)\) reads like zero, but the third separates them. Refuse unique identification when the tags are unavailable; do not fill them with zeros.

**Keep the marks during merging.** Sum the four channels separately over two six-word blocks, then over three such parents. A parent with \(b\) aligned children multiplies all four periodic responses by \(b\), preserving their rank. The replay fits golden from the first three six-word blocks and recovers the periodic seeds on withheld blocks of widths 6, 12 and 36. It retains four signed scalars per block instead of every fine sample (6, 12 or 36 words, respectively). Those are channel counts, not a bit bound: sums can need wider words, and the sparse channels do not retain arbitrary histories or compensate for an unknown phase origin.

Run `cargo test --locked --offline --features experimental --example frame_rulers block_modes` for the exact aliases, rank-deficient refusal, and held-out merged blocks.

### Can a cross-scale residual detect a change?

Buy two fine words through tick 1, then commit the next block total before
reading the coarse meter. For the golden step $(a,b)\mapsto(b,a+b)$ let
$(a,b)$ be the first two predicted words of the block. Six words sum to
$8a+12b$; the third minus the sixth is $-2a-4b$. For a wider target, advance
the pair by six steps and add the next block's rows. The independent meter
integrates the *actual* words, not the forecast.

For the paid prefix $(2,3)$ the next six lawful words total 136. A one-tick
meter delay instead reads 84. Holding the physical update for one tick at
the boundary gives exactly the same measurements, even with the marked
contrast. A residual of $-52$ rejects the joint law and calibration but
does not identify which one failed. Changing the update to $a+b+1$ gives
a different nonzero residual. Conversely, adding $(0,0,3,0,0,-3)$ in
every block changes the motion but not its sum. One independently purchased
contrast gives a residual of $+6$ per six-word block. A zero residual means
agreement on that port, not an unchanged system.

Run `cargo run --locked --offline --features experimental --example frame_rulers -- --block-identity`
for widths 6, 12 and 36. The ordinary comparison costs two fine words and
one integrated scalar. The marked comparison buys one more scalar at the
same target. These counts are observation rights, not the meter's runtime.

## Withheld ticks and forecasts

**G.** A golden-plus-plastic sum [restores one known missing tick](../recurrences/repair.md#restore-one-reading) other than tick 2 from $s_0+2s_1-2s_3-s_4+s_5=0$; a seventh word covers tick 2, and two holes can hide a real difference.
**Forecast.** On em, removing drift by differencing still forecasts the sixth tick worse than repeating the last reading ([errors](../../proofs/frame/histories.md#can-five-samples-separate-two-added-histories)).
