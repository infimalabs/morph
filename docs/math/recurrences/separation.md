# Separating sums of recurrence histories

Separate what reached the recorder. A missing mode in the scalar tape need not be absent at the source.

| Exact evidence | Decision | Proof and replay |
| --- | --- | --- |
| Known pairwise coprime laws, common tick | For total order $n$, fit $n$ consecutive words. Bézout filters give unique rational streams; check integer seeds separately unless the filters are integral. Test on an unused word. | [Five words fit, the sixth checks](#when-one-law-can-read-through-another) |
| Unknown laws, known bank and order ceiling | Infer the tape's least recurrence. Refuse a short-window tie, an unsupported factor or a failed held-out prediction. Passing does not guarantee the next tick. | [Admission and refusals](#can-a-mixed-beam-identify-its-own-recurrence) |
| Shared factors, coarser ticks or wrapped words | Check common modes, cadence and phase before assigning labels. A persistent alias requires a different tap, tick or precision. | [Shared modes](#can-the-golden-ladder-also-separate-a-two-cycle) · [Marked strides](#can-two-different-sampling-strides-collide) · [Timed repairs](#can-rank-nine-hide-plastic) · [Wrapped alias](#can-sampling-hide-the-coupling-between-two-plastic-clocks) |
| Algebraic reads of one signed integer tape | Test monic remainders against the joint integer image. Refuse a residue that needs fractions, even at full rational rank. Return a representative modulo the joint kernel. | [Integer compatibility](register.md#can-two-individually-legal-reads-describe-one-integer-tape) |

With per-word error at most \(\epsilon\), a finite stencil \(f\) can incur error up to \(\epsilon\sum_i|f_i|\). Compare against [that bound](#did-the-observed-motion-come-from-the-lower-or-higher-delay), not zero.

## When one law can read through another

**Which laws have a parent under delay and closure?** Take a monic integral law \(P\) with nonzero constant term and \(P(1)=-1\). Close a delayed copy by \((x-1)Q=x^dP+1\). The numerator vanishes at unity and the quotient is monic and integral. At unity, \(Q(1)=P'(1)-d\), so \(d=P'(1)+1\) is the only delay keeping \(Q(1)=-1\); take the step only if \(d>0\). The inverse on a monic integral \(Q\) with \(Q(0)=Q(1)=-1\) forms \((x-1)Q-1\) and removes exactly its leading power of \(x\) at zero. The constant of the recovered \(P\) is nonzero, fixing the delay uniquely. Evaluation and differentiation at unity recover \(P(1)=-1\) and \(P'(1)=d-1\). Thus every such \(Q\) has a parent, not necessarily in the same chain. For example, \(x^2+x-3\) has the right value at unity but the wrong constant and is refused.

Starting at \(x-2\), the first four steps use delays \(1,2,3,7\). They give \(x^2-x-1\), \(x^3-x-1\), \(x^5+x^4-x^2-x-1\), and \(x^{11}+2x^{10}+2x^9+x^8-\sum_{j=0}^6 x^j\). Positive roots are unique in these examples by Descartes' rule. The degree-five successor's positive root is in \((11/10,6/5)\), below plastic, supergolden, and supersilver. It is not Pisot: [Siegel's smallest-Pisot theorem](https://doi.org/10.1215/S0012-7094-44-01152-X) puts the smallest Pisot number at the plastic root. Supergolden instead has parent \(x^3-2x^2+x-1\) at delay 1; supersilver fails \(Q(1)=-1\). This finite chain is not a claim of indefinite continuation.

Adjacent laws in the chain are comaximal over \(\mathbb Z[x]\): the defining equation already writes 1 as their integer combination. On a sum of streams annihilated by \(P(E)\) and \(Q(E)\), \((E-1)Q(E)\) recovers the \(P\)-stream and \(-E^dP(E)\) recovers the \(Q\)-stream. One law generates the next, but the two share no mode. Replay `cargo test --locked --offline --features experimental --example frame_rulers golden_delay_and_close_has_an_exact_parent` for exact inverses, Bézout resultant, and rational root brackets.

**Five readings fit the seeds.** For consecutive signed sums $s=g+p$, let $E$ advance one tick, $G=E^2-E-1$ annihilate golden $g$ and $F_1=E^3-E-1$ annihilate plastic $p$. The [two-tick closure of golden](../ladder/star.md#other-stars-other-laws-goldens-ladder-holds-plastics) gives $(E-1)F_1-E^2G=1$. Its first term extracts $g$, the second $p$. Thus $g_0=s_0-s_2-s_3+s_4$, $g_1=s_3-s_1-s_0$, and subtraction supplies the three plastic seeds. Every five-integer window fits uniquely.

**Five readings also suffice to compare two declared streams.** If both obey the same monic recurrence of degree $d$ on the same ticks, subtract their readings. The difference obeys the same law. Each block of $d$ zeros forces its next value to be zero, so equality on the first $d$ ticks propagates by induction. For $GF_1$ the bound is sharp: golden seeded by $(1,0)$ and plastic seeded by $(1,0,1)$ each obey the product law. They agree on $(1,0,1,1)$ and give $2$ and $1$ at tick 4. If the law is already known for both streams, stop after five equal readings; if it is only a fit, keep a later reading to test it.

**The sixth reading tests a prediction.** The prefix $(0,0,0,0,1)$ gives golden seeds $(1,0)$ and plastic seeds $(-1,0,-1)$, hence $s_5=g_5+p_5=3-2=1$. An independent reading of **2** rules out the pair of laws; **1** confirms only this prediction. [Five-word proof and error bounds](../../proofs/frame/histories.md#can-five-samples-separate-two-added-histories) · [`--demix` replay](../../../examples/frame_rulers/demix.rs) · [the 19-reading fit and 20th-reading check](#did-the-observed-motion-come-from-the-lower-or-higher-delay).

**Read both channels as the stream arrives.** Pass signed samples to `cargo run --features experimental --example frame_rulers -- --demix 0 0 0 0 1 2`. One five-word delay line feeds both ports. For arrival $k\ge4$ they emit the plastic part $p=s_{k-2}+s_{k-1}-s_k$ and golden part $g=s_{k-4}-p$, both marked at $k-4$; there are no outputs before then. Their sum is the four-tick-delayed input even if the source breaks its law. In this example the sixth arrival still yields two outputs but has prediction residual $+1$. A clock slip also leaks between ports: on the pure golden window $(1,1,2,3,5)$, feeding the newest tap a stale $3$ instead of $5$ sends $2$ into the nominally dark plastic port. This is signal separation on a shared tick, not a physical diffraction measurement.

**What failed?** A [shared mode](../../../examples/frame_rulers/orientations.rs) can move between sources without changing *any* sum. A [known missing tick](repair.md#restore-one-reading) removes an equation. Measurement error leaves five numbers to fit but changes the seeds.

**One wrong word can sound golden. Proved.** Add one at tick $j$ and leave the other four readings alone. Substitute that unit vector in the Bézout formulas above and subtract $(g_0,g_1,g_0+g_1)$ from the first three readings to get the plastic shift. The last column gives actual minus predicted on the next clean word, from the coefficients of $GF_1$.

| $j$ | Golden seed shift | Plastic seed shift | Sixth residual |
|---:|---:|---:|---:|
| 0 | $(1,-1)$ | $(0,1,0)$ | 1 |
| 1 | $(0,-1)$ | $(0,2,1)$ | 2 |
| 2 | $(-1,0)$ | $(1,0,2)$ | 0 |
| 3 | $(-1,1)$ | $(1,-1,0)$ | −2 |
| 4 | $(1,0)$ | $(-1,0,-1)$ | −1 |

For signed error $e$, multiply the row by $e$. Continuing the fit adds $e$ times two fixed histories, one Fibonacci and one plastic, launched by these seeds. This is a revision of the **fit**, not a new physical signal. For a fault at tick 2 the sixth word always agrees because the check skips that tick; the seventh gives residual $2e$. With [eight words and at most one fault](repair.md#restore-one-reading), the location and size are unique.

The [streaming check](../../../examples/frame_rulers/demix_stream.rs) adds just the golden history to a clean sum. It produces the same golden seeds as the fault but different raw readings. Add the plastic history too and even the first five sums match the fault. Both genuine changes keep predicting correctly in every later window; the fault does not.

**A clean count can suggest a unique wrong repair.** Mark both ends of a path of length $n$. Select sites at least two steps apart. Count selections with exactly one more site available, or with at least one. A gap of length $l$ admits $\max(0,l-3)$ individual insertions. Put $P=1-z^2-z^3$ and $B=1-z-z^2$. No insertion means only gaps of two or three, giving series $1/P$ including the empty path. Exactly one means one gap of four between two such paths, giving $z^4/P^2$. Allow all gaps of at least two and subtract the nonextendible paths to get $(1-z)/B-1/P=z^4/(BP)$ for at least one. Capping every gap at $L$ instead gives series $1/(1-z^2-\dots-z^L)$, and $(1-z)(1-z^2-\dots-z^L)=B+z^{L+1}$, whose reversal is $x^{L-1}(x^2-x-1)+1=(x-1)P_{1,L-1}$. So the capped count grows at the [one-node ceiling $\beta_{L-1}$](../ladder/trees.md#which-ceilings-lie-below-golden): plastic at $L=3$, rising to golden. It first falls short of the uncapped count at $n=L+1$, by one.

| Count, starting at tick zero | First six | Next three |
|---|---|---|
| Zero with one spurious unit at tick four | 000010 | 0, 0, 0 |
| Exactly one available site | 000010 | 2, 2, 3 |
| At least one available site | 000011 | 3, 5, 9 |

Seven words separate these three sources. But give the [one-fault locator](../../../examples/frame_rulers/erasure.rs) the first eight **clean** exact-one counts with unknown seeds. The three product-law residuals are $(-1,0,0)$, so it uniquely replaces the initial zero by one. The new seeds reproduce all eight revised words and predict **4** instead of **3**. No single repair fits all nine original words. A trusted empty-path count rules out the rewrite immediately. The locator tests a fault **under a supplied law**, not whether that law describes the counter. [Direct enumeration](../../../examples/frame_rulers/demix_stream.rs): `cargo test --features experimental --example frame_rulers demix::stream`.

**The capped rate is Pisot and trails golden by a fading unit** (proved). Write $Q_L=x^{L-1}(x^2-x-1)+1=(x-1)P_{1,L-1}$. At $x=e^{i\alpha}$ on the unit circle $|x^2-x-1|^2=1+4\sin^2\alpha\ge1$, with equality only at $x=\pm1$. So for $0\le s<1$ Rouché keeps the $L$ zeros of $x^{L-1}(x^2-x-1)+s$ inside the disc, as for $s=0$: $L-1$ at zero and $-1/\phi$. As $s\to1$ they stay in the closed disc, and the remaining zero is $\beta_{L-1}>1$. On the circle $Q_L$ vanishes only at $1$ and, for even $L$, at $-1$, both simple. Thus $\beta_{L-1}$ is Pisot for every $L\ge3$. For even $L$ its law is $P_{1,L-1}/(x+1)$, for example $x^3-x^2-1$ at $L=4$.

Since $x^2-x-1=(x-\phi)(x+1/\phi)$, putting $\beta_{L-1}=\phi-\epsilon$ gives $\epsilon(\sqrt5-\epsilon)\beta_{L-1}^{L-1}=1$. With $t=\phi^{-L}/\sqrt5$ and $\epsilon=\phi t(1+\theta)$, this reads $(1+\theta)(1-\epsilon/\sqrt5)(1-\epsilon/\phi)^{L-1}=1$.

- **Lower bound.** Bernoulli's inequality gives $1+\theta\ge(1-\epsilon/\phi)^{1-L}>1+(L-1)t$ for every $L\ge3$.
- **Upper bound.** For $\theta=\delta=L\phi^{-L}$ the same inequality leaves $(1+\delta)\bigl(1-(1+\delta)\delta/\sqrt5\bigr)$, which exceeds one while $(1+\delta)^2<\sqrt5$. That holds from $L=5$, because $L\phi^{-L}$ falls.
- **Small caps.** $L=4$ still holds, with $\theta=0.444<0.584$ (measured; the bracket is certified). $L=3$ fails: plastic trails with $\theta=0.717>0.708$.

Hence
$$\phi-\beta_{L-1}=\frac{\phi^{1-L}}{\sqrt5}\Bigl(1+\frac{(L-1)\,\phi^{-L}}{\sqrt5}\,(1+o(1))\Bigr).$$
The correction carries a factor $L$, so it is not $O(\phi^{-L})$. The test `capped_gap_growth_is_pisot_and_trails_golden_by_a_fading_unit` runs in the same replay. It reads each $P_{1,L-1}$ with `unit_law::read` for $3\le L\le40$: Pisot residual, half turn exactly for even $L$. It certifies both brackets for $4\le L\le40$, and the failure at $L=3$, in outward-rounded integer arithmetic.

**Changing the partner.** The unit identity also holds for each short-arm law with a one-node arm: $(x-1)P_{1,b}-x^bG=1$, so golden splits integrally from every such law ([ladder reading](../identities/ladders.md#where-each-identity-sits-on-the-ladder)). Replace $F_1$ by $E^3-E+1$ and elimination gives $(u,v)=(2g_0+g_1,g_0+3g_1)$. Determinant 5 still gives a unique rational inverse; integer seeds require $v\equiv3u\pmod5$. The same prefix now gives $(u,v)=(0,1)$ and golden seeds $(-1/5,2/5)$.

### Which quadratic partner splits every plastic window?

**Golden is the only exponentially growing one** among reversible integer quadratics. The [long joining rule](../../proofs/joining.md#what-can-rotate-with-the-six-step-clock) instead keeps nonnegative counts but splits only one residue class in seven.

On five words $(u,v,a,b,c)$ the plastic discrepancies $(b-u-v,c-v-a)$ range over $\mathbb Z^2$ with kernel exactly the plastic windows. On seeds of $Q=x^2-mx-b_0$ with $m\in\mathbb Z,\ b_0=\pm1$, their matrix is $F_1(J)=dI+eJ$, where $J(r,s)=(s,b_0r+ms)$, $d=mb_0-1$ and $e=m^2+b_0-1$. Subtracting the recovered quadratic history leaves plastic. Thus the integer split has index $|D|$ for $D=d^2+mde-b_0e^2$; we need $D=\pm1$.

- For $b_0=1$, $D-1=-m(m^2-m+2)$ and $D+1=-(m-1)(m^2+2)$, leaving $m=0,1$.
- For $b_0=-1$, $D-1=-(m-2)(m+1)(m+2)$ and $D+1=-m^3-m^2+4m+6$ has no root among the signed divisors of 6. This leaves $m=-2,-1,2$.

Only $G$ has spectral radius above one. The repeated roots at $m=\pm2,\ b_0=-1$ permit linear drift.

[Replay](../../../examples/frame_rulers/six_beat.rs): `cargo test --locked --offline --features experimental --example frame_rulers six_beat`.

### Can one stream yield a golden history and a Salem remainder?

Yes, if the **sum** follows the declared product law at the marked cadence. For the Salem quartic $Q=x^4-x^3-x^2-x+1$ and $G=x^2-x-1$, the identity $-xQ+(x^3-1)G=1$ gives two integer filters. On $y=g+s$ with $G(E)g=Q(E)s=0$, the first filter kills $s$ and acts as the identity on $g$; the second does the reverse. Both use $y_t,\ldots,y_{t+5}$ to report the components **at $t$**, five ticks later. This does not put a golden mode inside $Q$.

For an unstripped parent $H_m=x^mG\pm G^*$, where $G^*=1-x-x^2$, reduction modulo $G$ gives $H_m\equiv\mp2x$. Since $x(x-1)\equiv1$, the golden filter is $\mp(x-1)H_m/2$; subtract its output from the measured word for the rung remainder. This works algebraically for each declared finite $m$. The executable takes the plus parent $H_5=(x^3+1)Q$: its remainder includes any period-six contribution killed by $E^3+1$, not just the Salem component. Nine consecutive words fit both histories, with eight ticks of delay. Writing $h_t=H_5(E)y_t$, the golden seeds are $((h_t-h_{t+1})/2,-h_t/2)$. **Both** contrasts must be even for an integer fit. For `0 0 0 0 0 0 0 1 2` they are both 1: the first golden word is 0 but the next is $-1/2$.

Run the [two-port replay](../../../examples/frame_rulers/demix/ladder.rs) with `cargo run --locked --offline --features experimental --example frame_rulers -- --demix salem` or replace `salem` with `parent`. With no samples it checks independently seeded sources against every emitted pair. Supply consecutive signed `i64` words instead to read your own sum. Each reader retains five or eight sample words respectively, the last contrast, and its next predicted value; all linear forms widen to `i128` before arithmetic. The filters recombine even on an off-law tape. The independent check is the **next arrival**: the contrasts themselves must follow $G$, so predict $h_{t+2}=h_t+h_{t+1}$ before reading it. A mismatch refuses the declared continuation; a missing tick (`?`) leaves it untested and stops the run. A match checks this arrival only.

### Can two different sampling strides collide?

Observe \(s_k=g_{ak+c}+p_{bk+d}\), with positive integral strides \(a,b\) and known launch phases \(c,d\). The coarse roots are the \(a\)-th powers of the golden conjugates and the \(b\)-th powers of the plastic conjugates. For golden, one conjugate has modulus greater than one and one less than one; they cannot coincide under a positive power. For plastic, the positive root \(\rho>1\) likewise cannot collide with either complex root, both of modulus \(\rho^{-1/2}\). The complex pair cannot collide either: \(x^3-x-1\) is irreducible and has nonsquare discriminant \(-23\), so its splitting field permutes the three roots as \(S_3\). The ratio of the two complex roots has a conjugate of modulus \(\rho^{3/2}>1\); no root of unity can have such a conjugate. Thus this ratio is never killed by taking a positive power.

The powered golden and plastic roots each retain the full degree of their field, 2 and 3 respectively, since their original embeddings now have distinct values. The powered factors therefore cannot share a root: its rational minimal polynomial would have to have both degrees. Moduli alone do not prove this last separation. Each phased mode multiplies its amplitude by a nonzero scalar. Consequently five consecutive exact coarse samples give a unique solution over the rationals for any such declared clock pair, by the Vandermonde determinant on five distinct roots and the reversible seed charts. A particular tape can still have smaller measured order if a component vanishes. This is a statement about noiseless identifiability, not conditioning or clock discovery.

**At stride \((2,1)\)** the two coarse laws are \(E^2-3E+1\) and \(F_1\), where here \(E\) advances one **read**. On the even golden stream put \(u=g_c,\ v=g_{c+2}\). Reducing \(F_1\) modulo its coarse quadratic gives \(7E-4\). Thus the first two plastic residuals of the sum read \(r=7v-4u,\ t=17v-7u\), of determinant \(-19\) as a map from \((u,v)\). Invert with \(u=(7t-17r)/19,\ v=(4t-7r)/19\). For integers the two numerators vanish together modulo 19, so it suffices to check \(t\equiv16r\bmod19\). Then the native golden pair is \((u,v-u)\); subtract its even samples from the first three sums to read the native plastic triple. The residual replacement leaves the first three raw sums and is triangular with determinant one, so the integral image has index 19. In particular the five-word prefix \((0,0,0,0,1)\), integral at stride \((1,1)\), has no integral lift at \((2,1)\). When it has a lift, multiplication of the coarse laws gives the next-read rule \(s_{k+5}=3s_{k+4}-2s_{k+2}-2s_{k+1}+s_k\).

Without phase marks, re-anchor each native state by one advance and drop one phase tick from that clock: this gives the same tape on every read with different launch seeds. The integer clocks are invertible, so marking phase does not fix a missing equation by itself, but it does name the recovered epoch. Run `cargo test --locked --offline --features experimental --example frame_rulers mixed_stride` for the exact window determinants, rejected lifts, independent continuations and phase collision. This is the mixed-clock counterpart to the [single-clock stride reader](../sensing/fits.md#cadence-stride-aliasing-and-skipped-ticks).

### When should the reader keep the oldest word instead?

Fix the clock, signed sample units and tick spacing. The terminal register contains \(d\) consecutive words in oldest-first order. Both native companion ticks \(A\) have integer inverses: the predecessor prepends last minus first and drops the last word. An intact terminal register therefore restores the original exactly, assuming no overflow or law change. That algebraic fact gives no noise margin.

For \(h\) reverse ticks let \(w_h=e_0^\top A^{-h}\). A terminal error vector \(b\) contributes exactly \(w_h b\) to the recovered oldest word; with \(\|b\|_\infty\le\epsilon\) the sharp worst-case bound is \(\epsilon\|w_h\|_1\). For one count on **only the newest** terminal word, the signed response is
\[
 (w_h)_{d-1}=\sum_{P(r)=0}\frac{r^{-h}}{P'(r)} .
\]
Indeed the modes \((1,r,\ldots,r^{d-1})\) advance by \(r\), and their weighted sum with weights \(1/P'(r)\) is the last unit vector (compare the leading coefficients in Lagrange interpolation of \(1,x,\ldots,x^{d-1}\)).

For golden this is \((\phi^{-h}-(-\phi)^h)/\sqrt5\): the growing reverse contribution alternates. For plastic, write \(z=\rho^{-1/2}e^{i\theta}\) for one conjugate. The response is \(\rho^{-h}/(3\rho^2-1)+2\rho^{h/2}\operatorname{Re}(e^{-ih\theta}/(3z^2-1))\). The rotating pair can cancel at individual horizons; its envelope is not a monotone error. In contrast, an error aligned with the positive mode, \(b=(1,r,\ldots,r^{d-1})\), contributes just \(r^{-h}\). That is a real-valued calibration, not an integer perturbation.

**Matched storage, one query.** Give both readers \(d\) signed words: one saves the terminal register, the forward reader reserves a slot for the oldest measurement with at most one count of error. The latter has no need to recover the whole trajectory. With a single signed newest-word error, reverse error magnitude first exceeds that retained-word bound at **three ticks for golden and six for plastic** (two counts in each case). This is the first crossing, not a promise that every later horizon is worse. If every terminal word can err independently by one, the worst-case error already reaches two after one tick for either law.

**Repeated quantization is a different experiment.** With fresh rounding error \(q_j\) on the prepended word at reverse step \(j\), the additional error at step \(h\) is \(\sum_{j=1}^h(w_{h-j})_0 q_j\). Bound it by the sum of absolute coefficients times the per-step bound; no independence is required. On an ordinary integer grid the exact inverse subtraction introduces **no** new quantization. As a nontrivial control the replay uses unit-spaced codes \(k+1/2\): subtracting two coded words always lands halfway between codes. Nearest-even selects the even code index; a lower-code tie always selects the lower index; both have half-count error **on those ties** but different signed histories. A decoder that refuses ties produces no value there, and the strict integral port above refuses the observed residue \((0,1)\) modulo 5 even with exact input. Neither refusal is half a count of noise.

Run `cargo test --locked --offline --features experimental --example frame_rulers reverse_error` for the two signed impulses, exact round trips, positive-mode calibration, quantization convolution and strict residue control. These are deterministic finite-horizon bounds, not a stochastic noise model.

**Switching one stream is not adding two streams.** A scalar golden addition overwrites $(a,u,v)$ with $J(u,v)=(u,v,u+v)$. At that marked tick the pair $(u,v)$ suffices for restart. Plastic instead sends $(a,b,c)$ to $P(a,b,c)=(b,c,a+b)$; before a golden overwrite the first word still matters. After $k$ plastic ticks the pair for the next golden tick is the last two entries of $P^kJ(u,v)$. For $k=0,1,2$ these are $(v,u+v)$, $(u+v,u+v)$, and $(u+v,u+2v)$. The middle case loses the difference: in strict alternation the equal entries then double per pair of ticks. The last map has determinant one.

Run `cargo run --locked --offline --features experimental --example frame_rulers -- --checkpoint -3 8 PPGPG`. The pair marks the golden tick just completed; the schedule starts **after** it. The command emits each new word and prints a restart pair only at golden ticks. Restart also requires the schedule position. Checked signed 64-bit additions stop on overflow; this does not reconstruct the discarded prefix.

## Can a mixed beam identify its own recurrence?

Use 22 intact training words for an order ceiling of 11, the total degree of quadratic golden, plastic, supergolden and supersilver. Experimental [`rank::infer`](../../../src/experimental/rank/infer.rs) uses fraction-free Berlekamp–Massey: it extends the shortest connection law on each prefix, rescaling integer coefficients without changing the law. It checks the final residual over the entire input and reports that covered length. It returns the coefficients oldest first for [`rank::Reader`](../../../src/experimental/rank.rs); the zero tape has order zero and is not a positive-order forecast. Inference takes no law names and makes no allowance for noise.

Factor the inferred polynomial against the declared bank only after this check. Distinct irreducible factors make the rational seed map invertible; integer-mode callers must separately check its denominators. Even an integer sum can require fractional seeds: golden with seed \((1,0)\) and supersilver with seed \((1,0,1)\) agree modulo two, so their half-sum is integral. An unsupported factor, a missing tick and an observed zero are different cases. A factor absent from the fit does not distinguish a source that was off from contributions that cancelled in the measured sum.

The five-word prefix \((0,1,1,1,2)\) admits plastic and supergolden as single-law explanations. Their predictions for word six are 2 and 3 respectively. More generally there may be other explanations outside a declared bank. Reject a change on held-out data without claiming that a successful finite prediction identifies every future tick.

Run `cargo test --locked --offline --features experimental --example frame_rulers recurrence_admission -- --show-output`. The replay prints the orders, monic laws (constant coefficient first) and exact seeds for an unknown two-law mix and the full bank. Independently generated continuations agree on both; the golden-only bank refuses both despite having a component of each. The replay also checks a changed held-out word, explicitly erased ticks, and the fractional-seed control.

Refusals distinguish too few words, incompatibility through the order ceiling, a nonmonic least law, and checked arithmetic exhaustion. An overflow does not establish incompatibility. A clean suffix after a golden-to-plastic switch can support plastic while the straddling window supports neither short law.

For the matched work comparison, run `cargo test --locked --offline --features experimental --lib exact_recurrence_inference_cost -- --nocapture`. Both solvers return identical laws on the same 22 words. Berlekamp–Massey versus leading-Hankel solves takes **273 vs 150** wide operations for golden, **339 vs 248** for plastic and **1,056 vs 7,644** for the order-11 sum. Counts cover products, additions, subtractions and divisions in solving and checking, not GCD remainders, pivot search, allocation or output encoding. Fresh Hankel solves can cost \(O(D^4)\) for ceiling \(D\), plus residual checks; the recurrence update takes \(O(nD)\) wide operations plus normalization.

The same windows give the same next word under a predeclared Reader bank. If the law is already known, a Reader keeping one residual window checks and forecasts at cost proportional to the order per tick, with no inference. The small-order Hankel wins and the mixed-law Berlekamp–Massey win are operation counts, not timings or a general ranking of streaming policies.

**Follow a stream whose law changes.** The [`realign`](../../../examples/realign.rs) example composes `infer`, [`rank::next_word`](../../../src/experimental/rank.rs) and [`unit_law::read`](../../../src/experimental/unit_law.rs) with no bank. `next_word` uses the newest words under a declared law; it does not check a fit. Without a law the replay infers from the newest $2L+1$ words at ceiling $L$. An order-$L$ candidate then has $L+1$ residual equations for $L$ unknown coefficients. A fit need not exist, and passing this in-window check does not establish a future law. With a law the replay forecasts before reading; the first refused word is the break, and inference restarts from it. Each tick reports the law with its class, the `infer` refusal, or the break. No report reads a later word.

On Lucas words followed by the nine whole-charge stations of [`morph::cubic`](../../../src/cubic.rs) from seeds $(1,2,4)$, every break lands on a station's first word and every law returns after reading 7 words, including the break word. The growing orientations read as Pisot (plastic, the golden cubic after its factor $x+1$, supergolden, supersilver), their inverses as Other, and unity as Cyclotomic. The class describes what remains after removing cyclotomic factors. Contracting Pisot conjugates do not correct an error in the growing mode. A Reader holding all ten laws realigns after 4 words, or 5 where forward $q$ and reciprocal $q'=-q/2$ share the fourth; one holding only the first law never realigns.

Doubling is forecast but unclassified, being no unit law; cubes need order 4 and abstain at ceiling 3. A law prints as a bare comma list, oldest coefficient first, such as `-1,-1,0,1`. `--law` accepts it back as written, and tracking its continuation returns the same law. A single wrong word in a Fibonacci tape reads back as $x(x^2-x-1)$, a switch to plastic on the same history as $x^3-x-1$. The factor $x$ separates those two planted causes only; a sensor reset or startup transient gives it too.

**Past charge two.** `--charges A..B` replays every whole charge in a range through the same companions, forward $L_{0,-q}$ and reciprocal $L_{q,0}$ at [drive](../pump.md#set-the-rest-do-not-mistake-it-for-a-trajectory) $q$. `unit_law` reads a non-palindromic residual as Pisot when it is negative at $1$ and exactly one root lies outside the unit circle; that root then exceeds $1$. On the whole-charge dial this holds only at forward $q=1,2$ and along the reciprocal ray $q=-k$, $k\ge1$. Reciprocal $x^3-kx^2-1$ changes sign on $(k,k+1)$. For $k\ge3$, Rouché against $kx^2$ on the unit circle ($k>2\ge|x^3-1|$) keeps the other two roots inside; $k=1,2$ are supergolden and supersilver. Forward $q\ge3$ is negative at $1$ and has $f(-1)=q-2>0$, so a second real root lies below $-1$. Forward $q\le-1$ is increasing with its only real root in $(0,1)$; the product of the roots is $1$, so its complex pair lies outside. Reciprocal $q\ge1$ is positive at $1$. For $q\ge3$ it still has exactly one root outside the circle, but that root lies in $(-q,-2q/3)$: the growing mode alternates sign and reads Other. A station whose 13 words pass `i64` refuses the range.

**A break is not a cause.** After a Fibonacci history ending `2,3,5`, the tracker forecasts `8` but the log reports `5`. Resetting the tracker takes no new observation: it can stop using the old forecast immediately but cannot label the cause. The [`realign` attribution replay](../../../examples/realign/dispute.rs) compares just two explanations: one bad log word while Fibonacci continues, or a switch to the plastic update on the same prior history, with correct logging thereafter.

| Evidence after that shared break | Later ordinary words | Independent requests | What distinguishes the two explanations? |
| --- | ---: | ---: | --- |
| Reset, or reread the same log | 0 | 0 | Nothing. Both logs say `5`. |
| Read an authorized, independently retained copy of the disputed tick before the next tick | 0 | 1 | `8` selects the logging error; `5` selects the switch. A missing value leaves both open. |
| Wait for the next ordinary word | 1 | 0 | `13` selects the logging error; `8` selects the switch. Any other value rejects both specified continuations. |

These are alternative uses of recorded observations, not live acquisitions. Later evidence does not rewrite the break verdict. On an all-zero history, both laws continue with zeros: neither waiting nor independently measuring another zero reveals a switch. Other faults or arbitrary external forcing need not match either explanation.

Run `cargo run --locked --offline --features experimental --example realign`. Pass `--charges A..B` to replay more of the dial, or words, `--order N`, or `--law L --seeds S` to track your own stream.

### When is another exact fit worth attempting?

Run `cargo run --locked --offline --features experimental --example realign -- --adaptive`
to compare three readers on the same delivered words. Add words after
`--adaptive` to see each issued and tested forecast, the evidence interval
and order limit, why a fit did or did not run, and its next eligible tick.
Intervals are zero-based and end-exclusive.

The adaptive reader starts at the smallest nonzero order after its first
nonzero observation. A window of $2L+1$ consecutive words gives one more
equation than the $L$ coefficients at order $L$. A rejected fit lifts the
order by one, so the next fit waits for two fresh words instead of testing an
unchanged evidence window. At the grant ceiling only a shifted suffix can
be tried. An arithmetic failure does not justify lifting the order. When a
held forecast is wrong, clear its history and start again with the refused
word (or wait for a signal if it is zero). A new fit issues a forecast only
for the next reading; it does not get credit for explaining its own data.
Every delivered word tests an outstanding forecast, even between fits.

All three readers have the same grant: at most eleven receipt words and
66 fit credits per delivery. A fit on $S$ words at order $L$ is charged
$S(L+1)$ credits; this measures requested problem size, not CPU or exact
arithmetic operations. One control always uses the greatest permitted order
and fits on every eligible tick without a law; the other uses that same
window and order with a four-tick retry interval after an unsuccessful fit.
The default `realign` command is unchanged.

The cases are doubling, cubes, a switch between them, Fibonacci with one
wrong receipt, a zero prefix before Fibonacci, and fifth powers (outside the
grant, not evidence against all possible laws). Report correct and wrong
forecasts and abstentions on the same ticks, latency from the known fixture
edge, fit work, peak receipt words, and peak live state words. Live state
counts the receipts, stored law coefficients and outstanding forecast held
together after each delivery; it excludes fitting temporaries and bookkeeping.
For fixed-grid doubling, an eleven-word evidence window and the two
coefficients plus one outstanding forecast give fourteen live state words.
An observed disagreement dates a failed forecast, not the source change.
A zero prefix supplies no evidence for a nonzero order; treating its zero
continuation as unknown trades coverage for not committing to a law before
the first informative word.

On these fixtures the adaptive arm issued its first doubling forecast at tick
2 rather than 10, with 6 versus 66 fitting credits. Cubes took 94 versus 66
credits, despite issuing two ticks earlier. Both controls and the adaptive
arm caught the first mismatch at tick 16 in the switch and corruption cases.
After that tick the first correct forecast arrived in 9 versus 11 ticks
for the switch and 7 versus 11 for corruption. On fifth powers all abstained;
the four-tick retry did less work (396 credits, versus 1,546 adaptive and
1,452 every tick). There is no uniform winner.

### What if the host changes the receipt or fitting grant?

Run `cargo run --locked --offline --features experimental --example realign -- --adaptive-grants`
to replay changing grants. Every arm sees the same receipts and has the
same grant at a given tick. At ticks 7–9 a single retained receipt and
no fit credits still suffice to continue the already validated doubling
law. At ticks 14–18, the old law fails and the smaller grant prevents
identification of the new law. Restoring the grant allows future
receipts to accumulate; it cannot recover discarded ones.

The two runs differ only at tick 21: one delivers a word and one marks
it missing. A missing tick expires its forecast unverified and breaks
the consecutive fit window. It is neither a wrong forecast nor a
delivered tick with no prediction. The report separates grant refusals
and arithmetic failures from those coverage counts and does not change
the default reader.

With continuous receipts the adaptive reader checked 32 exact predictions
versus 19 for either fixed rule, at 100 versus 66 fit credits and one
wrong forecast versus none. With the missing tick it checked 26 versus
13, spending 121 versus 66 credits. The missing receipt delayed the first
checked correct forecast after the switch by six ticks for all three
readers. Earlier coverage cost more fitting work; abstaining avoided
the miss for the fixed rules but did not detect the switch.

### Does the evaluator need a type for each order?

`cargo run --locked --offline --release --features experimental --example realign -- --specialized`
compares the generic forecast with a table of evaluators compiled for orders
zero through 24. Above that range it still uses the generic forecast. Both
paths check the same coefficients and add signed products in the same order,
refusing at the first arithmetic overflow. Fitting, the choice of order,
and the receipt grant do not change.

The comparison checks every receipt on the six adaptive fixtures and a switch
from golden ($x^2-x-1$) to plastic ($x^3-x-1$). The latter moves from order
two to three; the polynomials generate the test words, but neither is an
assumption of the evaluator. Alternating matched pairs measure the cost of
evaluating captured laws on their real evidence and of replaying the whole
reader including its fits. The report also includes peak live words.
Separate boundary fixtures check rank zero, the end of the table, falling
back above it, and overflow. Those boundary fixtures continue declared laws;
they do not show that the adaptive reader can infer those orders within its
grant. The dispatch table size excludes the specialized function bodies;
the executable size includes both arms. Timings are machine-specific. The
default reader still uses the generic evaluator.

## Can the golden ladder also separate a two-cycle?

Keep quadratic golden $G=x^2-x-1$, a short-arm law $P=P_{1,b}$, and an additive two-cycle $H=x^2-1$ on one clock. The phase is anchored at the first reading. The same closure gives $P=x^{b+1}-\sum_{j=0}^{b-1}x^j$, so $P(1)=1-b$ and $P(-1)$ is $0$ for odd $b$, $-1$ for even $b$. On odd rungs an alternating word can move from the rung to the two-cycle without changing any sum. At $b=1$ the constant is shared too.

For even $b$, the $b+5$-word seed-to-window map is invertible over $\mathbb Q$, but its integer image has index **$b-1$**. To see the determinant rule, keep the first law's initial words and replace the remaining words by its successive monic residuals. This is an integer triangular change with diagonal ones. The residual kills that component and acts on each remaining law by its polynomial evaluated on that law's companion matrix. Iterating gives the product of pairwise resultants. Here $G$ contributes two units: closure makes it comaximal with $P$, and $G\equiv-x\bmod H$. The remaining magnitude is $|P(1)P(-1)|$. Thus **plastic ($b=2$) is the only rung that accepts every integer window**. At $b=4$, for example, $(1+x)GP\equiv3(1+x)\bmod H$ forces the sum of two consecutive $GP$ contrasts to be divisible by three; a nine-word window with only its last word equal to one fails.

At $b=2$, write the sum $s=g+p+h$. Since $GF\equiv x\bmod H$, the first two $GF$ contrasts read $h_1$ and $h_0$ in that order. Subtract these phases from the first five words and use the five-word split. There is no division: the [replay](../../../examples/frame_rulers/demix.rs) recovers golden seeds $(2,3)$, plastic seeds $(1,4,-2)$ and phase words $(4,-1)$ from $(7,6,7,12,19,23,45)$. The last pair cannot be written as **integer** constant and alternating amplitudes: these would be $(h_0+h_1)/2$ and $(h_0-h_1)/2$. Store the two phase words instead. Every seven-word prefix fits these declared laws; an independently observed eighth word can reject the fit. None of this turns a golden history into a plastic history.

## Other recurrence pairs

For $L_{a,b}=x^3+ax^2+bx-1$, take a partner at $(a-Y,b+X)$. The difference is $x(X-Yx)$, so on the first clock the absolute determinant is

$$|X^3+aX^2Y+bXY^2-Y^3|.$$

At 1 **every six-integer window** splits. Above 1 this is the index of the compatible windows, not a noise bound or necessarily the smallest denominator. At 0 the laws share a mode. For example, neighboring forward charges differ by one shift; two charges apart the determinant is 8 but division by two suffices.

For plastic, $(1,0),(0,-1),(1,-1),(-1,-1),(4,3)$ give $+1$. Their negatives give $-1$. [Why these ten partners exhaust the list](../../proofs/frame/laws.md#what-changes-when-both-super-ratios-face-forward) uses the discriminant, not a search cutoff. A unit determinant need not give a delay: [the quadratic drift law reads plastic twelve ticks back](../../proofs/frame/laws.md#when-does-an-integer-split-act-as-a-shift), but the reverse filter changes curvature's contribution to the constant term.

## Which side state does a signed closure leave?

Write $G=x^2-x-1$, $F_q=L_{0,-q}$. Both signed closures can be expressed using golden's law:

$$
(x-1)F_q=x^2G+1-(q-1)x(x-1),\qquad
(x+1)F_q=(x+1)^2G+(2-q)x(x+1).
$$

Given four integer seeds on the declared law $(S-s)F_q$, $s=\pm1$, read $c=a_3-qa_1-a_0$. The cubic residual at tick $t$ is $cs^t$. To remove it with a constant or alternating side state $bs^t$, solve $F_q(s)b=c$. For $d=F_q(s)\ne0$ this is a unique integer split exactly when $d\mid c$. At plastic ($q=1$) both signs give $d=-1$, so no division is needed. Otherwise keep $q,s,c$ and the first three words of $p_t=d a_t-cs^t$: this numerator obeys the cubic, and $(p_t+cs^t)/d$ recovers $a_t$ exactly. Valid numerator seeds satisfy $p_t\equiv-cs^t\bmod |d|$; the cubic preserves that congruence. The numerator by itself is not the original moving signal.

Try `cargo run --locked --offline --features experimental --example pump_entry -- --closure 2 1 0 0 0 1`: the constant side would be $-1/2$, not a whole count. The reader returns cubic numerator seeds $(-1,-1,-1)$, side numerator $1$, and divisor $-2$. Four words specify a seed, not evidence that the next measured word follows the law.

At **resonance** ($d=0$) division would lose a drift. Two cases exhaust integer $q$:

- For $q=2,s=-1$, the law is $(S+1)^2G$. Compute $g_t=a_{t+2}-a_{t+1}-a_t$ for $t=0,1$ and set $A=g_0,\ B=-g_1-A$. Then $g_t=(A+Bt)(-1)^t$. Applying $G$ to $(h+Bt)(-1)^t$ adds $3B$ to its intercept, so subtract $(A-3B+Bt)(-1)^t$ from $a_t$ to get a Fibonacci history. Keep its first two words **and** the intercept and slope of the alternating term. This split is integral and unique: $G$ on those two side coordinates sends $(h,B)$ to $(h+3B,B)$, with determinant one.
- For $q=0,s=1$, keep the three phase seeds and $c=a_3-a_0$. The exact restart is $a_{3k+j}=a_j+kc$ for $j=0,1,2$. A change of one per lap is a mean slope of $1/3$ per tick, not a uniform integer increment.

## Did the observed motion come from the lower or higher delay?

Specify two adjacent [plastic Coxeter rungs](../ladder/star.md#why-three-regimes-the-lattice-the-blend-keeps), of orders $n$ and $n+1$, $n\ge3$. The meter records their **sum on the same scalar channel**, one reading per tick. Write $A=E_n(x)$, $B=E_{n+1}(x)$, $F=x^3-x-1$ and $R=x^3+x^2-1$. Subtracting the delayed laws $(x-1)A=x^{n-2}F+R$ and $(x-1)B=x^{n-1}F+R$ gives

$$B-xA=-R.$$

Any common root would kill $R$ and $F$, but $R-F=x(x+1)$ and neither $0$ nor $-1$ kills $F$. More is true: **the separation works over the integers without division of samples**, even at the double unity root of $E_9$. Modulo $R$ we have $x^{-1}=x^2+x$ and $F=-x^{-1}$. Thus $h=(1-x)x^{3-n}\bmod R$ is an integer polynomial of degree at most two and $hA=1\bmod R$. Put $d=(hA-1)/R$. The identity

$$1=dB+(h-xd)A$$

gives the two filters. With $x$ acting as a one-tick advance, $dB$ extracts the **lower** history (kills the upper); subtracting it from the measured sum gives the **upper**. These are complementary projections on histories killed by $AB$, not orthogonal projections in a specified energy metric.

**How long to listen.** The product law is monic of order $2n+1$. That many consecutive integers determine the entire predicted tape; apply the filters to recover both sets of seeds. Every such window fits, so it cannot validate the stationary model. The next independent reading can falsify it; one agreement does not rule out a later switch. For orders 9 and 10 that means **19 reads to split, the 20th to challenge the split**. A zero result names an absent *observed* component, not a missing internal dimension: a difference meter drops every constant rank-nine signal. Nor does a nonzero result require all modes of its labelled rung to be active. For noisy data a finite filter $f$ can amplify a per-read error $\epsilon$ by as much as $\epsilon\sum_i|f_i|$; extrapolated samples require a separate propagation bound. There is no noise-independent order verdict.

The [exact witness](../../../examples/pump_entry/adjacent.rs) uses every coordinate seed of the adjacent 8/9 and 9/10 pairs, a signed mixture, and a projected-out stationary signal. Run `cargo test --locked --offline --features experimental --example pump_entry adjacent`.

**When should I switch the meter?** Ranks 13 and 20 split on **33 consecutive sums**, even with wrapping counters. Replace 13 by 9 and count modulo 11. No number of sums will do. Instead record **27 sums, then rank nine alone for two ticks**. One word per tick still buys both histories, provided the meter can switch without disturbing either clock.

Write $[d]=1+x+\cdots+x^{d-1}$ for a gap of $d>0$ ranks. Iterating the subtraction above gives
$$E_{n+d}=x^d E_n-[d]R.$$
On an $E_n$ history, $R$ is invertible by the same integer identity. So the signals that can move from one source to the other unnoticed are **exactly the $E_n$ histories with every $d$ consecutive words summing to zero**. Subtract neighbouring sums: these histories repeat after $d$ ticks. This also lets us replace $n$ by any rank at least three congruent to it modulo $d$.

For a seven-rank gap reduce the lower rank to 3 through 9. [Ranks 3 through 8](../ladder/star.md#which-higher-rank-can-carry-the-rank-eight-clock-unchanged) have periods $6,5,8,12,18,30$ respectively (at three the law is $\Phi_2\Phi_3$). Each is coprime to seven, so a shared history is constant. Its value is killed by both 7 and $E_n(1)=9-n$, hence is zero. This holds modulo every prime. The square map from the two seeds to their first $2n+7$ sums therefore has determinant $\pm1$: zero sums over this window force zero forever by the product law. Rank 13 reduces to 6.

At nine the first differences repeat after 30 ticks since $E_9=(x-1)^2\Phi_2\Phi_3\Phi_5$. For **any** $d$ coprime to 30 the differences of a shared signal must therefore be constant. The signal is exactly $u_t=a+bt$ with $da=db=0$: periodicity forces $db=0$, and the sum forces $da=0$ since $d$ is odd. Modulo $M$ each compatible tape has $\gcd(d,M)^2$ splits. If $d=4$ instead, even **integer** sums of ranks 9 and 13 hide $(-1)^t$ since four consecutive signs cancel.

**Spend the last two reads on level and slope.** For prime $d>5$ count modulo $d$. Both $E_9$ and $E_{9+d}$ contain $(x-1)^2$ since $[d]=(x-1)^{d-1}$. Their product divided by $(x-1)^2$ still predicts every sum. Record its order in sums, $9+(9+d)-2$, then switch. Only $a+bt$ can move between fits. Two consecutive readings fix it; two a period apart miss the slope. At 9 and 32 modulo 23 that means 39 sums and two solo readings. No schedule can use fewer words: all $d^{18+d}$ seed pairs need different records.

**If the meter cannot switch**, stop at 27 sums for 9 and 20 modulo 11. They determine every later sum but leave $11^2=121$ splits. Can we still read one source's $\sum_j c_j u_j$? Exactly when $\sum c_j=\sum j c_j=0$ modulo 11: those are the weights of the unknown level and slope. Second differences survive. First differences do not.

The `adjacent` replay builds the reading matrix one seed at a time. Invert it once for two known clocks and the switching schedule. Every record fits, so keep the next sum to challenge the prediction. The inverse separates exact words; it need not be stable under noise.

**A neighbour test, not a fit.** Apply each of $E_{n-1},E_n,E_{n+1}$ to every available window (omit the lower neighbour at $n=3$). A nonzero residual rejects that law. The exact gcd list for every adjacent pair starting at $n=3,\ldots,60$ is **1 throughout**: the integer identity above certifies it, independently of how many cyclotomic factors either rung has. Only the zero scalar history obeys both forever. A short silent prefix is different. Even a full-order seed $(0,\ldots,0,1)$ delays the contrast: its first $n$ shifted windows form an invertible matrix with ones on the anti-diagonal and zeros before it.

**Measured resolution.** For that impulse, add deterministic absolute noise $10^{-6}(((37t+11)\bmod101)-50)/50$, starting at $t=0$. Accept each residual up to $10^{-6}\sum|c_i|$ plus $10^{-13}$ roundoff. A rival fits all $n$ real lag coefficients to the first $2n$ noisy samples by pivoted elimination, then forecasts one unused sample.

| True rank | First prefix rejecting both neighbours | Free fit: first forecast sample | Absolute forecast error |
|---:|---:|---:|---:|
| 10 | 18 | 21 | $9.54·10^{-6}$ |
| 14 | 26 | 29 | $1.14·10^{-6}$ |
| 18 | 34 | 37 | $1.70·10^{-6}$ |

The catalogue test buys earlier rejection by knowing the three candidate laws. Forecast error measures prediction, not identification of a lattice. On a pure growing mode even an order-one free predictor is exact without noise. The [gap to plastic](../pump.md) gives $\lambda_{n+1}-\lambda_n\sim(\rho-1)\rho^{5-n}/F'(\rho)$ for the expanding roots; it does **not** give a sample count without a signal amplitude, excitation and noise model.

**GA reading.** The update $E_{n+1}=xE_n-R$ shifts the stencil one slot and subtracts the same cubic correction. This is not a rotor moving a state between two lattices. The marked lattice has rank $n$ on *every* rung; its Gram determinant $9-n$ measures a different property: the form is unimodular at 8 and 10 and degenerate at 9. None of those signatures can be inferred from an unlabelled silent channel.

### Does an unused word favour the neighbouring rung?

Fix $E_n$ and $E_{n+1}$ before reading, and treat every tick $t$ as a forecast origin. Train on the $2n+1$ words before $t$, or fewer at the start. This rolling rule never sees where a source changes.

A law needs at least one complete training window, and its residual must vanish on every such window. Word $t$ is then tested with that law's own stencil: its $k$ newest training words plus word $t$. Word $t$ never helps form the forecast it tests.

Each law ends an origin in one of four states: too few reads (no complete window), failed on training, failed on the unused word, or survived. The trial forecasts only when exactly one law was admitted. When both or neither are admitted, or reads are too few, it abstains rather than choosing the smaller residual.

**Why $2n+1$ words.** Inside one nonzero segment, a full window admits exactly that segment's law.

- On an $E_n$ history $s$ the upper residual is $-R(E)s$, itself a nonzero $E_n$ history because $R$ and $E_n$ share no root (above). It cannot vanish on the $n$ upper windows that a full window holds.
- On an $E_{n+1}$ history the lower residual $E_n(E)s$ is a nonzero $E_{n+1}$ history, since adjacent rungs share no root. It cannot vanish on the $n+1$ lower windows.

Both laws pass training on a full window only on silence.

**Replay.** Take ranks nine and ten and three independently seeded segments of 60 words: lower, upper, lower. No state is padded or carried across a boundary. Over the 180 origins:

| Origins | Before the word | The unused word |
|---|---|---|
| 0–10 | too few reads: $E_{10}$ has no complete window before 11 words | — |
| 11–59 | forecast with $E_9$ | confirms $E_9$; $E_{10}$ already failed on training |
| 60 | forecast with $E_9$ | refutes $E_9$, which had passed training |
| 61–78 | neither law admitted | — |
| 79–119 | forecast with $E_{10}$ | confirms $E_{10}$; $E_9$ failed on training |
| 120 | forecast with $E_{10}$ | refutes $E_{10}$ |
| 121–138 | neither law admitted | — |
| 139–179 | forecast with $E_9$ | confirms $E_9$ |

Words the forecasts never used thus identify a lower-only interval (11–59), an upper-only interval (79–119) and a lower-only interval (139–179). Each change lies between two opposite intervals. The trial does not date it: a new seed is free, so a new source can match the old law for a few words.

At the same 180 origins:

| Policy | Forecasts | Abstentions | Misses | Switches |
|---|---:|---:|---:|---:|
| Trial | 133 | 47 | 2 (reads 60, 120) | 2 |
| Always $E_9$ | 171 | 9 | 64 | — |
| Always $E_{10}$ | 170 | 10 | 108 | — |

The trial skips 47 forecasts: 11 during warm-up and 18 after each change.

- A refutation at read $t$ bars the old law from origin $t+1$: the window that just failed is now a complete training window.
- The new law forecasts once it alone survives a window: here 19 reads after the change, at origins 79 and 139.

Short segments need not cause abstention. Consider a tape of ones. $E_9$ predicts another one. An $E_{10}$ source started with ten ones would predict **two** next, but if it switches back after emitting the ten seeds, that two is never observed. Alternating the sources every ten words gives exactly the tape of a single $E_9$ source. The trial keeps forecasting one: it distinguishes the predictions it sees tested, not the hidden restarts.

**Edges beyond the replay.**

- Silence: after ten zeros only $E_9$ has a complete training window. After eleven, both laws fit: the reason to abstain is ambiguity, not missing data. Another zero passes both held-out tests; the first nonzero word after continued silence refutes both.
- The rank-nine quadratic $j(j-1)/2$: the sparse rank-nine update continues it exactly at every word. The full residual of $E_9$, however, is the constant 30 on every window, and that of $E_{10}$ is nonzero. Both fail on training, and the trial abstains from origin 11. A trial that checked only the sparse update would admit rank nine ([admission](../ladder/observation.md#run-one-plastic-delay-tick-without-adding-a-state)).

**What survival and bounded error certify.** A law that survives every window and unused word of a finite run is admitted for this channel and this run only; the next word can still refute it.

If each read errs by at most $b$, a generating law's residual is at most $b\lVert E_k\rVert_1$: $8b$ at rank nine and $9b$ at rank ten. Error signs that match the coefficients attain this. A residual above the bound rejects the law; a residual within it certifies nothing.

With $b=1$, pure read error passes both laws at every full window. On the replay with $\pm1$ read error, the small third segment never gets a lower-only verdict, because its upper residual stays inside the tolerance. A tolerance can reject a rung; it cannot certify a step down.

No trial on this channel can see a mode that the observation projects out. The difference meter above drops every constant rank-nine signal, so no residual ever asks for it.

The trial is the [streaming rank reader](../sensing.md#when-does-a-reading-demand-a-higher-rank) with $E_n,E_{n+1}$ as candidates, a $2n+1$-word window, and sliding after a miss. Without named laws, [certify a lower bound on autonomous order](../sensing/fits.md#how-many-coordinates-must-one-channel-carry). The marked step between rung states is [one rung up or down](../ladder/star.md#one-rung-up-or-down-which-way-does-a-state-point). [Exact replay](../../../examples/pump_entry/adjacent.rs): run `cargo test --locked --offline --features experimental --example pump_entry neighbour_trial`.

## Can rank nine hide plastic?

**Yes, if the recorder skips the distinguishing ticks.** Record only
$y_t=p_t+r_t$ modulo 23, with a known common tick zero. Allow any scalar
plastic history $p$ and any [rank-nine history](../ladder/growth.md#what-do-the-first-shear-and-boost-move)
$r$. The goal is their three and nine initial words, not a state hidden
upstream of the meter.

| Stride from zero | Independent readings even if kept forever | Extra native ticks to record |
| ---: | ---: | --- |
| 1 | 12 | none |
| 11 | 10 | 1, 12 |
| 22 | 8 | 1, 2, 3, 23 |

Take the indicated number of consecutive stride readings plus the extras.
Each schedule uses twelve words, the minimum for twelve free coordinates.
At stride one the [ladder identity](../plastic/reflections.md#every-catalogued-plastic-identity-read-on-the-ladder)
$E_9(x)\equiv x^8\bmod (x^3-x-1)$ makes $E_9$ on the sum return
$p_8,p_9,p_{10}$. Run plastic backwards and subtract. In contrast, if both
sources obey plastic, adding any plastic history to one and subtracting it
from the other defeats **every** schedule on this port.

Here the [discriminant](../plastic/counters.md#how-long-a-wrapping-counter-takes-to-repeat)
$-23$ matters through a repeated root, not through [nonunique factorization](../plastic/two-and-three.md#is-broken-factoring-special-to-2-and-3).
Over $\mathbb F_{23}$ the plastic law is $(x-3)(x-10)^2$ and
$E_9=(x-1)^2(x+1)\Phi_3\Phi_5$. The orders of $3,10$ are $11,22$.
Until the stride is a multiple of 11 both powered roots retain a factor
11 in their orders, absent on rank nine. At strides 11 and 22 the six
third- and fifth-root modes simply permute. Separate their coprime factor
$\Phi_3\Phi_5$ from the remaining modes below and undo the stride modulo
15 to subtract their contribution at any native tick.

What remains of the two histories is
$$p_t=C3^t+(D+Vt)10^t,\qquad r_t^{\pm}=A+B(-1)^t+Ut.$$

* **Stride 11.** At $t=11n$ the sum gives $A+C,B+D$ and two distinct slopes:
  $11U$ on $n$ and $11V$ on $n(-1)^n$. These four modes plus the six above
  give order ten. Remove the slopes at ticks 1 and 12. Half the sum and
  half the difference now give $A+3C$ and $-B+10D$, splitting both pairs.
* **Stride 22.** Even $a3^t+(b+ct)10^t$ and $a(-1)^t+b+ct$ agree on every
  sampled tick. Each side gives just an intercept and a slope, so the
  pooled order is eight. On the remainder of the sum, difference ticks
  22 and 0, then 23 and 1, and divide each difference by 22. This gives
  $U+V,U+10V$. Remove the slopes. Ticks 0 through 3 now give the invertible
  Vandermonde system on $1,-1,3,10$.

The orders bound what waiting can reveal; each extra word recovers at most
one missing coordinate. The [replay](../../../examples/pump_entry/adjacent.rs)
checks closure of the stride readings and invertibility after repair on
every native seed direction:
`cargo test --locked --offline --features experimental --example pump_entry rank_nine_hides_plastic`.

### What if we keep every 23rd word?

If you can read every tick, take $n+3$ consecutive words and finish sooner.
But suppose the recorder already kept only ticks $0,23,46,\ldots$ of the
sum modulo 23. **Keep it running.** At rank nine buy two consecutive
words just after any regular reading. At ranks 13 and 20 buy one; at
rank 32 buy two again. Five always suffice and rank 139 needs all five.
This recovers the two scalar histories, assuming a known rung, uninterrupted
clocks and exact residues. The minimum schedule has no spare check word.

Write $F=x^3-x-1$, $R=x^3+x^2-1$ and $L=F E_n$. The blend
$(x-1)E_n=x^{n-2}F+R$ keeps $E_n$ coprime to $F$, so every history
obeying $L$ splits uniquely. Put $D=\gcd(L,L')$ and $r=\deg D$.
The exact ambiguity left by **all** the stride readings is

$$y_t=t\,w_t,\qquad D(S)w=0,\qquad (Sw)_t=w_{t+1}.$$

Indeed $L(S)(tw)=tL(S)w+SL'(S)w=0$, and $23j\,w_{23j}=0$.
After any regular tick $T$, divide by $t$ at $T+1,\ldots,T+r$:
all divisors are units since $r\le5$ below. These $r$ consecutive words
of $w$ are free and determine it both ways. Even adaptive choices need
$r$ extra readings to distinguish $23^r$ histories. Yet **each** skipped
sum can still be any of the 23 residues: add $c\,t\,10^t$ to plastic.

There is nothing else hidden. A relation $B$ among the stride readings
on every seed means $L$ divides $B(x^{23})=B(x)^{23}$. No root of $L$
has multiplicity above $r+1$, so the least monic such $B$ is the product
of the distinct factors, $L/D$. Thus the first $n+3-r$ stride readings
are independent. Fit any history to those readings and apply the formula
to the difference from the observed words at ticks $T+1,\ldots,T+r$.

For example, every regular reading through tick 230 at rank nine says zero. Zero fits,
but so does $t(a+b\,10^t)$ since $D=(x-1)(x-10)$. After tick 230 the two
divided readings are $u=a-b$ and $v=a-10b$. The missed sum at tick 1
was $a+10b=u+11(u-v)/9$. With $a=b=1$ even tick 231 says zero.
Tick 232 tells us the first word after the start was 11.

**Need only tick 1?** Starting after tick 230, one extra reading first
works at 243. Once divided, a reading at $t$ gives $a+b\,10^t$. It
determines $a+10b$ exactly when $t\equiv1\bmod22$ and $23\nmid t$.
Until then, each single reading leaves all 23 answers possible. So pay
for two by tick 232 or wait eleven ticks and pay for one.

**Why five?** The [rate of turn](../ladder/trees.md#where-do-the-stretch-and-the-spiral-of-plastic-go-on-a-rung)
on the circle is $W/(FR)$, the logarithmic derivative of $x^{n-2}F/R$
times $x$, where

$$W=(n-2)FR+x(F'R-FR').$$

The same numerator bounds the missing readings. For $N=(x-1)E_n$,
$xFN'\equiv-W\bmod N$, so $\gcd(E_n,E_n')$ divides $W$. Modulo 23,
$W$ has degree at most six and is nonzero at the simple root 3 of $F$.
Two places are already taken: 10 and its inverse 7 are double roots
of $F$ and $R$ respectively, hence zeros of $W$ but not of $N$.
That leaves at most four for the rung and one more for plastic itself.
At rank 139 the monic gcd is
$D=(x-10)(x+1)^2(x^2-8x+1)$. The [replay](../../../examples/pump_entry/adjacent.rs)
checks the gcd count against native steps, including replacing the last
extra reading with another stride reading:
`cargo test --locked --offline --features experimental --example pump_entry stride_23`.

## Add a six-beat rotation

Add a third integer history with law $H=E^2-E+1$. From seeds $(a,b)$ its six phases are $(a,b,b-a,-a,-b,a-b)$, then repeat. Which seven counts split into golden, plastic and this rotation? Apply the [golden–plastic check](repair.md#restore-one-reading) to the first six counts and the last six; call the results $u,v$. The check kills golden and plastic. On the rotation $G=-2$ and $F_1=-E-2$ because $E^2=E-1$ and $E^3=-1$. Thus

$$\begin{pmatrix}u\\v\end{pmatrix}=
\begin{pmatrix}4&2\\-2&6\end{pmatrix}\begin{pmatrix}a\\b\end{pmatrix},
\qquad (a,b)=\frac1{14}(3u-v,\ u+2v).$$

Both residuals must be even, and $v/2\equiv3(u/2)\pmod7$. These conditions also suffice: subtract the rotation from all seven counts and both remaining checks vanish. The first five remaining counts determine the golden and plastic seeds; the checks enforce the next two. The determinant is 28, not the denominator of either seed. Both residuals can vary independently (change the first or last count), so exactly one of 28 integer residue classes splits. For $(3,1,-3,1,4,7,10)$ the checks give $(6,-10)$: rotation $(2,-1)$, golden $(1,0)$ and plastic $(0,2,-1)$. In contrast, residuals $(0,1)$ fail parity and $(0,2)$ pass parity but fail modulo seven.

**What rounding costs.** On the seven raw readings the numerator weights are $(3,5,-2,-6,-1,4,-1)$ for $a$ and $(1,4,4,-2,-5,-1,2)$ for $b$. If each reading can err by $e$, the rational seed errors are at most $22e/14$ and $19e/14$ respectively; choosing error signs to match a row attains that row's bound. Even half-count rounding can move either estimate by more than half a count. An integral split is compatibility with three specified laws, not denoising or proof of the physical sources. [Independent forward replay and residue checks](../../../examples/frame_rulers/six_beat.rs).

### Separate the sixth turn from a Coxeter rung

The [quintic blend](../ladder/star.md#plastics-quintic-adds-only-a-sixth-turn) has law $E_n H$ for $n\ge3$. Write $\zeta^2=\zeta-1$, so $\zeta^3=-1$ and $(\zeta-1)^{-1}=-\zeta$. At $\zeta$, the plastic cubics reduce to $F=-2-\zeta$ and $R=\zeta-3$. The delayed identity gives
$$E_n(\zeta)=\zeta^{n-1}(2+\zeta)+1+2\zeta=a+b\zeta.$$

| $n\bmod6$ | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---:|---:|---:|---:|---:|---:|
| $a+b\zeta$ | $4$ | $3+3\zeta$ | $5\zeta$ | $-2+4\zeta$ | $-1+\zeta$ | $2-\zeta$ |
| $d=a^2+ab+b^2$ | 16 | 27 | 25 | 12 | 1 | 3 |

On $n+2$ samples of a sum $s$, read $u=(E_n(E)s)_0$ and $v=(E_n(E)s)_1$. On clock seeds $(h_0,h_1)$ these residuals are $(ah_0+bh_1,-bh_0+(a+b)h_1)$. Thus the unique seeds are
$$h_0=((a+b)u-bv)/d,\qquad h_1=(bu+av)/d.$$
Every real window splits over the reals, and every rational window over the rationals. For an integer window **both numerators must be divisible by $d$**. This also suffices: subtract the six-periodic sequence from the tape; the two zero residuals enforce the last two entries from the first $n$ rung seeds. Both laws are monic with unit constant, so forward and backward extension preserve integrality. The residual map is onto $\mathbb Z^2$: choose the last two samples successively using the leading coefficient one. Hence $d$ is exactly the index of the compatible integer windows, not the order of a Coxeter group or necessarily the denominator of a seed.

For a window of zeros ending in one, $(u,v)=(0,1)$. At rank six the clock seeds are $(0,1/4)$, so this integer tape has no integer split. At rank four the same pattern gives clock $(-1,-1,0,1,1,0)$ and rung $(1,1,0,-1,-1,1)$: their sum is the observed window. See the [Coxeter replay](../../../examples/pump_entry/salem/spectrum.rs) (`six_beat_integer_indices`). The split fits the window; it does not verify that the source continues obeying the product law.

## Separate four added histories

Take the nine dial laws, the two repeated-root stations and $G$. Of the 66 pairs, 21 have resultant $\pm1$:

- eight neighbouring rungs of the two charge ladders, since $F_p-F_q=(q-p)x$, $R_p-R_q=(p-q)x^2$ and $R_0=F_0$;
- the mixed pairs $F_{-1}R_1$, $F_1R_{-1}$ and $F_1R_1$;
- the six unit entries of the station table above;
- $G$ with both stations, with $F_1$ and with $R_{-1}$.

Plastic lies on seven of them, more than any other law. Checking all 4095 sets shows that the only largest set whose pairs are all exact is $\{F_1,G,R_{-1},(-3,3)\}$. Unit resultants make the four ideals pairwise comaximal, so $\mathbb Z[x]/\prod P_i\cong\prod\mathbb Z[x]/P_i$: every 11-integer window splits into four integer histories. The product of the other three stencils kills those three and reads the target as a unit:

- On golden it is $F_1(\phi)R_{-1}(\phi)(\phi-1)^3=\phi\cdot\phi^{-1}\cdot\phi^{-3}$, so $E^{-3}$.
- On plastic, $G(\rho)=-\rho^{-2}$, $R_{-1}(\rho)=-\rho^{-3}$ and $(\rho-1)^3=\rho^{-12}$ give $E^{-17}$.
- Supergolden reads as $-E^{-10}$.
- The station reads as $-E^{-4}(1-11\Delta^2)$, so its $t^2$ comes out as $22-(t-4)^2$.

Swap $R_{-1}$ for $R_1$ and golden meets $R_1$ at resultant $|(3\phi+1)(3\bar\phi+1)|=5$: the window then splits only on an index-5 sublattice.

## What order is visible inside one five-slot clock?

Assume the scalar observations obey $L(E)s=0$ for $L=x^5-x^4-1=F\Phi_6$, $F=x^3-x-1$, $\Phi_6=x^2-x+1$. On five consecutive samples $(a,b,c,d,e)$, the cubic residual is $(d-a-b,e-b-c)$, the first two samples of a $\Phi_6$ history. Its being nonzero detects order 2. The sixth-turn residual is $(c-b+a,d-c+b,e-d+c)$, the first three samples of an $F$ history. Its being nonzero detects order 3. Each residual is long enough to determine its own history. Since the two factors are distinct and irreducible over the rationals, the minimal order is the sum of the detected orders: **0, 2, 3 or 5**. The [Rust readout](../../../src/experimental/joining.rs) widens before adding.

Four leading zeros fit both silence and $(0,0,0,0,1)$, which needs order 5. Five samples classify **under the stated law**, not the physical environment. A sixth sample other than $e+a$ falsifies the promise; one agreement cannot confirm it forever. Forward and inverse shifts commute with every polynomial filter and are invertible, so neither can change the minimal order. Different observed orders in separate recordings can reflect different preparations or sensors. A change inside one exact held run contradicts the model; it does not, by itself, date a switch or reveal a hidden coordinate.

**Compare the two identities without assigning the cause.** Run
`cargo test --locked --offline --features experimental --example stream_closure plastic_identities -- --nocapture`.
Both fixed stencils, an ordinary fit through order five, and a quotient
reader see the same paid, physically stamped samples. The quotient
reader checks the prior quintic forecast at the sixth stamped sample,
then uses its five-word read to propose an order for the *next* target.
If the cubic rejects while the quintic predicts the fresh word, a
nonzero cubic residual is consistent with the sixth-turn sector.
If both reject, neither held identity explains that receipt; the
observed residual does not identify a physical cause. Passing the
quintic is not a second independent confirmation of the cubic:
it contains the cubic as a factor.

The cubic and quintic share the same discount \(1/\rho\), where
\(\rho^3=\rho+1\). The added factor is
\(\Phi_6(E)=E^2-E+1\), with \(E^3=-1\) on that sector. Its
nonzero sequence \(0,1,1,0,-1,-1,\ldots\) is invisible when
the reader pays only for every third tick. The two coarsened tapes
have equal paid words and different off-grid targets. A hole
also breaks the native window; no reader treats adjacent paid
words as consecutive ticks across that hole.

The report shows forecast misses and abstentions, false order-five
proposals, and delays from the planted edge (used only in scoring).
An eleven-word receipt window and at most 72 work credits per receipt
are shared limits. Credits count declared stencil slots and
window length times the trial order plus one for ordinary fitting;
they are a comparison of requested work, not timings or precise
arithmetic operation counts.

With a real turn, the quotient reader proposes order five one tick
after the edge. It issues 31 correct forecasts and two misses, versus
21 correct and one miss for the ordinary fit. The fixed quintic issues
34 correct and misses three at much lower cost. An offset change also
briefly gives an order-five proposal despite having no sixth-turn
mode; both identities fail once the window stops straddling the
edge. The ordinary fit eventually predicts the offset tape, where the
identity reader largely abstains. The stencil is a fast specialized
test, not a certificate of a new component.

### Does rejoining a split move a promised reading?

Run `cargo test --locked --offline --features experimental --example stream_closure rank_nine_rejoin -- --nocapture`.
This is a planted rank-nine quotient over $\mathbb Q$, not a native
plastic-ladder rung. Its law is
$P=(x+1)(x^2-x-1)(x^2+x+1)(x^4-x^2+1)$. The independent update is
multiplication by $x$ modulo $P$. The split divides the signed state by
each cofactor in the associated quotient; lifting multiplies by the
cofactors and sums modulo $P$. Targets are constant coefficients in
the joint coordinates at named physical ticks, not coefficients in
whichever block chart happens to be active.

The coupled update adds $[s\bmod(x+1)]_0\,P/(x^4-x^2+1)$ after the
independent update. Only the last block sees the new term. Two states
that agree in that block can now predict different next values there;
the split and the lift remain inverses on both states. At rejoin the
replay uses the new full receipt to install the coupled update. Earlier
forecasts keep their original issue times, targets and predicted units.
A source-only read at another tick admits both $s$ and $s+(x+1)$,
which differ by one in the due port. That read settles neither value;
it also does not authorize a fresh forecast based on a full receipt.

The never-split and split/rejoin arms have the same read, state and work
limits. The report bills scalar receipts, model step calls, exact
transport calls, target and round-trip checks, coupled action calls,
and retained model and obligation words separately. These counts are
not arithmetic-operation counts or timings.

**The split settles the same promises at a higher cost.** On both
seeds the two arms record the same settlement history: exact hits
across birth, the refusals at the source-only tick, misses on
forecasts that were issued before rejoin and fall after it, and an
exact first fresh forecast after rejoin. Each arm pays for 100
receipt words and holds at most 12 obligation words. The split arm
uses 53 step calls, 16 transports and 24 checks, and holds at most 25
live model and obligation words. The joint arm uses 26 step calls, no
transports and 18 checks, and holds at most 21 words. Under this
planted law, splitting buys block-local updates but no settled reading,
so the joint state is the cheaper representation.

## Split integer tones below their common period

**Bounded means periodic for these laws.** A reversible integer law moves its state of $n$ integer words one tick forward or back. A bounded trajectory visits finitely many states, so a state recurs, and reversibility makes the whole trajectory periodic, say with period $N$. Its minimal recurrence divides both the law and $x^N-1=\prod_{d\mid N}\Phi_d$, so it is a product of distinct cyclotomic polynomials. The quartet's product is $(x-1)^3$ times a degree-8 factor that no $\Phi_n$ divides; since $\varphi(n)\ge\sqrt{n/2}$, orders $n\le128$ cover every candidate. Its only bounded integer trajectories are therefore the constants. The [wrapping digital pilot](repair.md#bound-the-split-and-count-its-repairs) repeats because it uses different arithmetic. Bounded counts without a recurrence need not repeat.

**Which tones split exactly.** By Apostol and Diederichsen, for $m>n>1$ the resultant of $\Phi_m$ and $\Phi_n$ is $p^{\varphi(n)}$ when $m/n$ is a power of a prime $p$, and 1 otherwise; and $\Phi_m(1)$ is $p$ for $m=p^k$, else 1 ([short proof by Louboutin](https://publi.math.unideb.hu/paper/348/download/10_5486_PMD_1997_1721.pdf)). Hence the tones of periods 1, 6, 10 and 15 are pairwise exact: $\Phi_1=x-1$, $\Phi_6=x^2-x+1$, $\Phi_{10}=x^4-x^3+x^2-x+1$ and $\Phi_{15}=x^8-x^7+x^5-x^4+x^3-x+1$. Here 6, 10 and 15 are not prime powers and none divides another. A pure period-6 tone is $1,1,0,-1,-1,0$; on $\Phi_{10}$, $s_{t+5}=-s_t$. As for the quartet, the 15-word window is unimodular: **any 15 integers split into four integer tones**, although their common period is 30. The controls fail as predicted: $\Phi_3$ meets $\Phi_6$ at $2^{\varphi(3)}=4$, and $\Phi_2$ meets $\Phi_6$ at 3. These are the integer, exactly splitting form of the [Ramanujan subspaces](https://authors.library.caltech.edu/records/3c8eh-xc275) used to detect periods in signal processing.

**What the tone check removes, and what a comb removes.** The four factors give a check $C(E)$ with coefficients $1,-4,8,-10,8,-2,-6,12,-12,6,2,-8,10,-8,4,-1$, highest power first. Applied at every tick it vanishes on exactly their 15-dimensional span; the 16th reading is the first check on a fitted window. The comb $E^{30}-1$ spans 31 readings but uses only its two endpoints. It also removes the $\Phi_2,\Phi_3,\Phi_5,\Phi_{30}$ tones that $C$ does not. On the alternating input $s_t=(-1)^t$ the comb gives zero, while $C(E)s_t=C(-1)s_t=-30s_t$: the four factors at $-1$ are $-2,3,5,1$. If every word errs by at most $b$, the raw output error is at most $102b$ for $C$ and $2b$ for the comb. In alternating-amplitude units the first bound is $102b/30$; the comb has zero gain and cannot estimate that amplitude. Neither bound is a signal-to-noise verdict. [Tone split witness](../../../examples/frame_rulers/symmetry.rs)

## Can sampling hide the coupling between two plastic clocks?

Give each copy the same plastic tick $B(a,b,c)=(b,c,a+b)$. Independent copies advance to $(Bu,Bv)$. Now let the lower copy also feed the upper: $A(u,v)=(B(u+v),Bv)$. After $k$ ticks the two states differ by $(kB^kv,0)$: each tick adds another copy of the lower trajectory. Thus a repeated cubic alone does not give the extra motion; the connection does. To undo one coupled tick, undo $B$ on both outputs, then subtract the recovered lower word from the upper.

Since $B$ has an integer inverse, the possible differences at stride $k>0$ fill $k\mathbb Z^3$ in the upper copy, an index of $k^3$ in $\mathbb Z^3$. The two update matrices agree **for every start** modulo $m\ge2$ exactly when $m$ divides $k$. Agreement for just one start or one tap is weaker: the lower tap never sees the connection. Changing when the instrument samples does not change the clock.

Run `cargo run --locked --offline --features experimental --example frame_rulers -- --coupling` for the [checked witness](../../../examples/frame_rulers/stride.rs). From $u=(1,2,3)$ and $v=(1,0,0)$, the upper oldest word read every two ticks begins `1,3,5,14` when coupled and `1,3,5,8` when independent. Eleven **exact** stride-two readings certify order at least six for the coupled tap. The control instead follows the cubic with the squared plastic roots, $x^3-2x^2+x-1$. Taking only parity after each two-tick stride erases the distinction forever; at tick three the original tap reads 6 versus 3. The order certificate uses the unwrapped readings, not parity; an inconclusive minor would not establish a lower-order law.

### What if the upper seed is unknown, but we read every tick?

Let $s_t$ be the oldest upper word, $E$ advance the tape by one tick, and $P(E)=E^3-E-1$. A free upper clock contributes nothing to $P(E)s$. For a drive $v$, the added reading at tick $t$ is the oldest word of $tB^tv$. Applying $P(E)$ leaves the oldest word of $B^t(3B^3-B)v$. Since $B^3=B+I$, six consecutive readings give three residuals:

$$r_i=s_{i+3}-s_{i+1}-s_i,\quad i=0,1,2;\qquad r=Dv,\quad D=2B+3I=\begin{pmatrix}3&2&0\\0&3&2\\2&2&3\end{pmatrix}.$$

This is a polynomial derivative inside a clock: the upper-right block of $A^k$ is $kB^k$, so the upper-right block of **any** $f(A)$ for a polynomial $f$ is $Bf'(B)$. In particular $D=BP'(B)$. No numerical differentiation or nearby clocks are involved.

The connection to the [plastic trace lattice](../plastic/modes.md#growth-and-spiral-in-plastic-number-coordinates) is exact. Its Hankel matrix has rows $(3,0,2),(0,2,3),(2,3,2)$ from the traces of successive powers of $\rho$. Swapping its last two columns **gives $D$**: the drive and trace maps have the same integer image, not just the same index. Here $\det D=23$. At any word modulus coprime to 23, multiplying $r$ by $\operatorname{adj}(D)$ and the modular inverse of 23 recovers $v$.

**More time or more precision?** Start with upper seed zero and drive $(1,10,8)$. A *free* upper clock seeded $(0,10,16)$ matches its first three readings. The driven residual starts $(23,46,46)$ and itself follows the plastic law, so it vanishes modulo 23 forever. Both tapes therefore follow the same free law from the same three residues, although their exact tick-three readings are **33 and 10**. Scaling both starts by $m/23$ gives a nonzero blind drive at every modulus $m$ divisible by 23. No stride or missed tick is involved.

One extra base-23 digit on each of the six readings suffices: compute $\operatorname{adj}(D)r$ **modulo 529**, then divide its least nonnegative entries by 23. They are multiples of 23 for a compatible tape, and the quotients are $v\bmod 23$, not the unwrapped drive. The same `--coupling` example replays the collision, this recovery, and a coprime modulus. The [extra digit on an uninterrupted counter](../plastic/counters.md#two-readings-tell-whether-the-split-needs-fractions) instead resolves a gap between two endpoints of one clock; here the obstruction is separating a drive from an unknown upper seed.

**Does the instrument need to transmit six wider words?** No. Before wrapping, form one carry $h=(7r_0+10r_1+r_2)/23$. Division is exact: the row $(7,10,1)D=23(1,2,1)$. Replace the last residual by $h$ and the map from drive to $(r_0,r_1,h)$ has rows $(3,2,0),(0,3,2),(1,2,1)$, with determinant **one**. Those three values modulo 23 recover the whole drive modulo 23. This is a different instrument: it can accumulate the numerator modulo 529 at the source; a receiver cannot manufacture the carry from already wrapped readings.

With the oldest tap fixed, one extra digit is necessary in the worst
case. Take $v=t(1,10,8)$ and upper seed $(0,-10t,-16t)$ for
$t=0,\ldots,22$. The first three readings vanish modulo 23 and the
residual law keeps the entire tape zero modulo 23. Yet
$h=29t\equiv6t\pmod{23}$ takes all 23 values. A side reading with fewer
than 23 possible answers must confuse two of these drives.

**Move the sixth reading instead.** If the source can switch taps, read
the oldest word five times, then the middle word $y$ at tick five. Read
before each tick. This takes six ordinary words **at the original
precision**, even modulo 23. In fact

$$y-s_0-2s_1-s_2=(5,8,3)v=2r_0+2r_1-h.$$

The first equality follows from $B^6=(I+B)^2$ acting on $u+5v$.
Thus the same inverse recovers $v$, then
$u=(s_0,s_1-v_1,s_2-2v_2)$. The six-row determinant is $-1$;
staying on **any** one upper word gives 23, since changing the fixed
tap applies the same determinant-one power of $B$ to both seeds.

If only the oldest word is accessible, the source needs all six readings
for the carry but can **send** $h$ in place of any one of them modulo 23.
Expanding $23h$ on the six readings gives coefficients
$(-7,-17,-11,6,10,1)$. These are also the respective determinants after
replacement, by linearity in that row. Each coefficient is invertible
modulo 23, so the receiver can first solve for the missing residue.

The receiver must know which word changed. Even a known alternation can
fail without its starting phase. Modulo 23, start $(u,v)$ at
$((1,10,8),0)$ reading oldest first, or at $((10,1,9),(3,7,1))$
reading middle first. Both states multiply by 10 each tick and the two
observed positions are swapped. Alternating forever cannot tell which
clock has a nonzero drive. The `--coupling` replay checks the step on
both starts and builds the measurement matrices from the six unit seeds.

### Can one outage reader work at every modulus?

**Repeat `0012` and save one bit from the lower triple and selector phase. Thirteen readings suffice at every known modulus $m\ge2$.** Read the indicated upper word (oldest is 0) before each coupled tick. Both clocks and selector run through an arbitrary gap, possibly zero. Mark the first word back and take consecutive exact readings. Recover both triples and phase there, except that silence gives zero with no phase. The [nine-reading instrument below](#what-should-survive-an-outage-if-the-tap-keeps-changing) is specialized to 23.

**Only a small set can tie.** Let $M_i$ take six starting words at phase $i$ to thirteen readings. For each pair form $H=[M_i,-M_j]$. The [integer check](../../../examples/frame_rulers/universal.rs) deletes row zero or the other row listed, inverts the remaining square over the rationals, and multiplies by the indicated scale. Each scaled inverse is integral. Restore the omitted column as zero and combine the two matrices by Bézout to obtain $LH=gI$.

| Phases | Other row (from zero) | Scales | Gcd $g$ |
|---|---:|---:|---:|
| 0,1 | 1 | 5425, 58920 | 5 |
| 0,2 | 1 | 1137351, 280960 | 1 |
| 0,3 | 2 | 22475, 112080 | 5 |
| 1,2 | 1 | 11375, 17780 | 35 |
| 1,3 | 1 | 592837, 113272 | 1 |
| 2,3 | 3 | 1085, 7700 | 35 |

Opposite phases give integer left inverses for each $M_i$ separately. Try all four, replay the readings and keep the candidate matching the bit. No division modulo $m$ is needed. In any tie, $35x=0\bmod m$ for every word of both candidates. On this subgroup the map $x\mapsto35x/m\bmod35$ is additive and injective, so it preserves ticks, observations and distinctions.

**Write the bit.** If any lower word fails that subgroup test, save zero. Otherwise map the lower words to $(d,e,f)$ modulo 35 and find a hand $k$ with four positions:

1. Modulo 5 form $(a,b)=(e-2d,f-2e)$. For a nonzero pair, values $3,4,2,1$ of $3a^2+2ab+b^2$ mean $k=0,1,2,3$ respectively.
2. If the pair was zero, form $(a,b)=(e-5d,f-5e)$ modulo 7. For a nonzero pair the slopes $b/a$ in $\{0,3\},\{1,\infty\},\{2,6\},\{4,5\}$ mean $k=0,1,2,3$ respectively. If both pairs vanish, save zero.
3. Save whether $(k-i)\bmod4$ is 2 or 3.

The lower step is invertible, so it preserves subgroup membership in both directions. On the subgroup the bit never changes: the [replay](../../../examples/frame_rulers/universal.rs) checks the step for every lower triple modulo 35 and every phase. It solves $Hz=0$ separately modulo 5 and 7, combining each pair of solutions as $21z_5+15z_7\bmod35$. All **356** nonzero ties across phase pairs give opposite bits. This finite check covers every modulus by the injection.

**Both requirements matter.** Modulo 5, shut down with $(1,3,3;4,0,1)$ at phase 1 or 3 and miss zero or 95 ticks respectively. Even saving all six words without phase leaves eighteen identical readings, then 0 versus 2. Modulo 29 start from the **same** shutdown $(15,14,1;28,1,17)$ at phase 0. Gaps zero and 26,129 agree for twelve words, then give 2 versus 1. No memory can shorten this instrument's uniform deadline. Run `cargo test --locked --offline --features experimental --example frame_rulers outage::universal`.

### Can I leave the writer alone if readings can be wrong?

**Yes. With one wrong word, the same bit buys a deadline of 24 slots
instead of 27. Even the whole past cannot do better.** Keep `0012`,
the marker and the saved bit reliable. A missing word leaves a marked
hole and still costs a slot. A wrong word is an unmarked substitution.
These are worst cases over known moduli, not minima at each modulus.

Try the two starts $(0,2,2;3,1,4)$ at phase 1 and $(2,0,2;1,3,1)$ at
phase 2 modulo 5. Through slot 31 they differ only at **11, 16, 27,
31**. Take word 11 from the first and 16 from the second. At slot 24
either start fits with one mistake. Both have spent their allowance.
Fetch the bit if it costs less than waiting for word 27.

In fact only **56** received strings of length 24 need that choice
when one substitution is allowed and no words are missing. They occur
only if $5\mid m$. The next difference comes one slot later for 24
strings, two later for 16 and three later for 16. Otherwise the readings
alone settle the answer. As before, all phases of zero count as one.

For a budget of $b$ substitutions and $h$ holes, put $e=2b+h$.
Two answers can still fit precisely when their clean strings disagree
at most $e$ times and their available checkpoints agree: hide up to
$h$ disputes and divide the rest between the two error allowances.
So the deadline is the latest possible **$(e+1)$st disagreement**.

| Checkpoint | $e=0$ | 1 | 2 | 3 |
|---|---:|---:|---:|---:|
| None | 19 | 23 | 27 | 31 |
| Lower bit or entire past | 13 | 23 | 24 | 28 |

From $e=4$ on, even the bit saves no worst-case time. For $e=4q+r$,
$0\le r<4$, all three deadlines are

$$28q+(12,20,24,28)_r.$$

**Why waiting is sometimes unavoidable.** Even the same shutdown
$(0,0,0;1,0,0)$ at phase 1 modulo 3, with gaps zero and 129, gives
only disputes 12 and 23 through slot 23. Modulo 2 shut down at
$(0,0,0;1,1,1)$ in phase 0. Gaps zero and 26 disagree at 12, 20,
24 and 28, then repeat every 28 ticks, state and phase included.
This forces every deadline from $e=2$ with memory. The pair modulo 5
above supplies the longer waits without it for $e=2,3$.

**Why no other modulus takes longer.** The [same replay](../../../examples/frame_rulers/universal.rs)
builds the reading rows from unit starts. For every phase pair omit
each possible set of $e$ rows from $n$. Use $[M_i,-M_j]$ on distinct
phases and $M_i$ on the difference at equal phase. Integer row swaps,
signs and Euclidean subtraction preserve the equations. Reduce to a
triangular basis. Stop a branch when the diagonal is all ones: even
before adding the remaining rows, only zero can fit.

All completed bases have full rank. Here are the counts with diagonal
product greater than one, by product:

| $(n,e)$ | 2 | 3 | 5 | 7 |
|---|---:|---:|---:|---:|
| 19,0 | 0 | 0 | 0 | 0 |
| 24,2 | 0 | 0 | 7 | 0 |
| 28,4 | 168 | 9 | 171 | 6 |

Every exception has distinct phases and prime product $p$. The
adjugate kills every solution after multiplication by $p$, so a nonzero
tie needs $p\mid m$. It is a solution modulo $p$ scaled by $m/p$.
Exactly one pivot vanishes modulo $p$: one generator and its nonzero
multiples exhaust the ties and have the same dispute positions.

For 24 slots each of the seven generators disagrees twice by slot 23
and next at 25, 26 or 27. That rules out just one dispute through 23:
even adding slot 24 would have left at most two. The replay checks
opposite bits at all four gains. Scaling to $m$ preserves the bit since
$35x/m$ is unchanged. Each pair admits two ways to split the errors,
giving $7\cdot4\cdot2$ strings, checked distinct.

For 28 slots, take the latest position of each dispute across generators:

| Disputes through 28 | First eight positions, columnwise maxima |
|---:|---|
| 3 | 11, 16, 27, 31, 35, 36, 39, 40 |
| 4 | 15, 23, 27, 28, 40, 48, 52, 56 |

The three-dispute pairs again have product five and opposite bits at
every gain. This gives the deadlines through $e=3$; pairs outside the
table have at least five disputes by 28, hence at least four by 27.

For larger budgets let $H(e)$ denote the claimed deadline **without**
memory. With three disputes through 28, eight have occurred by 40.
With four, the table suffices through $e=7$. Otherwise at least five
have occurred by 28, enough for $e=4$. For any budget not yet covered,
discard the prefix just used and start again: the step is invertible,
so the answers remain distinct. The three cases cost at most
$40+H(e-8)$, $28+H(e-4)$ and $28+H(e-5)$ respectively, each at most
$H(e)$ where used. This proves the formula by induction.

### What should survive an outage if the tap keeps changing?

**One saved bit buys three ticks, but a different instrument rewards a larger
checkpoint.** Read an upper word before each coupled tick modulo 23. Repeat
`01022`, numbering the words from oldest (0) to newest (2). Both clocks
and the selector keep running through an unknown gap, possibly zero.
The first word back is marked; subsequent words arrive in order without
loss or error. Recover both triples and the selector phase at that first
word, not the length of the gap. Silence identifies the zero state but
cannot identify its phase.

| What the receiver knows | Readings needed in the worst case |
|---|---:|
| Current phase | 6 |
| Nothing about the run | 12 |
| One bit computed while both triples were known | 9 |
| Entire pre-gap history, no elapsed time | 9 |

For example, start in phase 3 (counting from zero). Both runs below send
`14 9 22 14 18` before the gap and `10 18 7 11 2 19 6 18 14` after it.
Even saving those five old words **with** their tap labels loses the next
decision.

| Upper and lower before the five words | Words skipped | Next word after the nine |
|---|---:|---:|
| $(15,11,14)$ and $(6,0,4)$ | 20 | 3 |
| $(0,11,14)$ and $(21,0,4)$ | 23 | 14 |

**How to choose the bit.** Name a state by its orbit under $A$. Checking
$A^{506}=I$ on six basis vectors bounds the search. For phase $i$ let
$M_i(n)$ map the state to its next $n$ readings. For each phase pair
$i<j$ solve $M_i(9)x=M_j(9)y$. Join the orbits of $x,y$ for every
nonzero solution. The ten systems each have three free coordinates.
The [replay](../../../examples/frame_rulers/outage.rs) enumerates all
$10(23^3-1)$ pairs and verifies that every edge can have opposite bits
at its ends. Save the orbit's bit, using zero for unlisted orbits. It
cannot change during the gap.

Each $M_i(6)$ is invertible. Try the five phases, solving for the state
from the first six words. Check the next three and the saved bit. Two
different nonzero answers would give a same-bit edge. Without the bit,
every joined matrix $[M_i(12),-M_j(12)]$ is invertible. Eleven cannot
suffice: two six-dimensional images in eleven dimensions intersect, and
the replay exhibits different twelfth words. Six with a known phase
is necessary simply to fit six independent unknowns.

**Share the selector instead of saving a bit.** Suppose several runs
return on one unknown phase. Put their first six words in columns, of
rank $r$ modulo 23. With no checkpoint the sharp worst case is **$13-r$
ticks** for $1\le r\le6$. Six independent runs need seven ticks; a
million copies of one nonzero run can still need twelve. At rank zero
all states vanish and the selector remains unknown.

For $6\le n\le12$ two phases share a space of records of dimension
$12-n$: their joined matrix has $n$ independent rows and either state
is determined by its first six words given its phase. Truncation to six
therefore preserves rank. At $n=12-r$ take a basis of this intersection
as the batch. Both phases fit. One tick later no pair can fit rank $r$.
Only a basis of runs needs to continue; solve the rest from their six.

For $r>0$, **one mixed word per tick** after the sixth preserves the
first disagreement of every pair of phases. Choose the weights once
from the six-word prefixes. For each pair, predict the first tick at
which their readings differ and take the vector of differences across
runs at that tick. The mixture need only be nonzero on these ten
vectors: earlier predictions already agree. Thus the same candidate
phases survive at every tick as with all readings.

At most $\min(r,4)$ inputs need a weight. Each difference lies in the
row space of the six-word records by linearity. Also group phases by
equal predicted histories. When a group splits into $k$ children, all
its first differences are generated by subtracting one child's readings
from the other $k-1$. Going from one group to five gives
$\sum(k-1)=4$. Now mark the last nonzero position in each difference.
Distinct marked positions give independent vectors by triangularity.
Set weights in order, zero at unmarked positions. Each vector forbids
just one weight at its mark, the one that would cancel the sum so far.
Take the first allowed value from 0 through 10 modulo 23.

Charge for predicting and programming the mixture. Only mixing **before**
the meter saves paid readings; otherwise read the marked inputs directly.
Four can be necessary even adaptively. At full rank let $Gy$ be the four
seventh-word predictions for six-word prefix $y$ at phases 1–4 minus
the prediction at phase 0. Its first four columns are independent.
The replay uses two independent prefixes in the kernel of $G$ and
four mapping to the four unit vectors. Under phase
zero each rival needs its own input. The mixed prefix maps to $(1,2,3,4)$:
subtract the predicted phase-zero mixture to read the phase directly.
Replace the first of those four runs by the mixture and one ordinary
channel suffices. Conversely, let only that first unit-vector run slip
from phase 0 to 1. Even all seventh words now match common phase 1,
which predicts a wrong continuation on another run.

**Why not eight?** Even with a common past, resume at phase 2 with
$(14,12,3)$ and $(11,4,1)$, or wait another 792 ticks. The first eight
words agree; the ninth is 13 or 8. More generally, with one bit and at
least three possible phases, either some eight-word map loses a dimension
(at least 23 candidates), or three images of codimension two have a common
intersection of dimension at least two. A nonzero record then admits three
phases. Each is reachable from some past by reversibility; one bit cannot
separate them.

**Which writer made the record?** Opposite ends must differ, but flipping
every bit in a connected component still works. The replay minimizes the
lower triple first, breaking ties by the upper, then writes that key
upper first. Give the least such key in each component bit zero.
Reversing that last choice can silently change the answer. Start
$(1,1,0;19,16,1)$ in phase 0 or $(15,1,22;0,0,1)$ in phase 1.
Both send `1 1 2 18 4 21 22 6 9`. The wrong convention selects the other
start and predicts 12 instead of 0 or vice versa. Agree on the convention
before discarding the state. With no restriction on the writer, ignore
the bit and read until the start is unique (at most twelve words for a
nonzero record).

**Can we drop the index without changing the bit?** Yes. Both lookups
still use the same coloring of **161,279** incident orbits. One indexes
the $23^3$ lower triples and checks upper words only at returns to the
least lower triple. The other checks at most 22 candidates without that
index. This trades storage for arithmetic, not necessarily for time.

Write the oldest word of a freely ticking triple as
$(a+nb)10^n+c3^n$ modulo 23. These three sequences satisfy the plastic
recurrence and their first three readings form an invertible matrix.
Use $(d,e,f)$ for the lower triple. After $n$ coupled ticks the upper
is the free upper plus $n$ times the free lower. Thus with $t=n\bmod23$
and $z=10^n$, the new coefficients, grouped by root, are

$$
z(a+t(b+d)+t^2e,\ b+te,\ d+te,\ e),\qquad z^{-2}(c+tf,\ f).
$$

Here $3=10^{-2}$ and 10 has order 22. Each of the 22 scales occurs
with every $t$. For each scale, absorb the two factors into the original
coefficients. If $e\ne0$, choose the unique $t$ making the oldest lower
word $d+f+te$ zero. Otherwise the entire lower triple is fixed. The
oldest upper word has slope $b+d+f$ in $t$, the next $10(b+d)+3f$.
Zero the first with nonzero slope. If both slopes vanish, $b+d=f=0$,
so even the last word is fixed. Take the least candidate in the writer's
order. The replay compares both keys on every nine-word tie.

**Can the bit ignore common gain?** On all but **three** of the 7,349
shapes involved in a nine-word tie, yes. This is a different writer and
reader, not a replacement for just the lookup above. It still saves one
bit per run and still needs nine words.

Call two states the same shape if a tick shift and a common nonzero
multiplier take one to the other. In the two blocks above, zero $b+te$
if $e\ne0$, else zero $a+t(b+d)$ if $b+d\ne0$, else zero $c+tf$ if
$f\ne0$. Otherwise the shift does nothing. Divide each shifted block by
its first nonzero entry, leaving a zero block alone. This removes the
shift and both scales. Conversely any two nonzero block scales $p,q$
are possible: solve $gz=p, gz^{-2}=q$ by $z=(p/q)^{15}$ since
$3\cdot15\equiv1\pmod{22}$. An absent block imposes no constraint.
All incident shapes have the first block; 19 lack the second and each
represents one orbit. Each of the other 7,330 represents 22 orbits:
matching the normalized shift fixes the shifted blocks up to scale,
and $g^3=p^2q$ fixes the gain uniquely.

Merge duplicate edges by shape. Two distinct loops remain. Here are states
in phase zero and their tied partners, with the gain applied to **both**
triples. Each pair agrees for nine words.

| State $x$ | Other state | Other phase | Tenth words |
|---|---|---:|---|
| $(7,4,20;13,9,10)$ | $17A^{459}x$ | 3 | 8 vs 18 |
| $(20,13,18;4,9,11)$ | $-A^{108}x$ | 2 | 18 vs 10 |

Even a writer that knows the phase cannot escape this constraint.
Additional waits of 506 ticks realize every phase at the same state.
If a tied orbit could supply either bit, its neighbor would have none
left. Scale the first pair by every nonzero $g$. The bit must alternate
under multiplication by 17, which has order 22. Its shape
$(0,0,1,17;1,14)$ has a single other neighbor, $(1,0,1,10;1,4)$.
Scaling their edge forces the same alternation there. The second loop,
$(1,0,4,8;1,17)$, is isolated and only forces opposite bits at opposite gains.

On those three shapes use the first nonzero entry $r$ of the shifted
second block **before** division: save one if $r^{11}=-1$. Ticks scale
$r$ by a square. The replay checks opposite bits on every tie. Removing
the two loops leaves 5,287 edges and 2,062 components on 7,349 vertices,
so no cycles remain. On ordinary components give the least shape zero
and alternate along tree edges. Unlisted shapes get zero. The shared
setup now colors 7,346 ordinary shapes and handles the three exceptions
by arithmetic. That changes neither the per-run storage nor the deadline.
Mixing this reader with an old bit can select the wrong tenth word;
the replay decodes both ways on the same record.

**One missing writer label for a batch.** Suppose one of these two
conventions wrote every saved bit. Both tables are available. After nine
words per run, pay one per extra word, in order on each stream. The
replay finds two runs where **one extra word instead of four** suffices.
This counts purchases, not elapsed time on parallel streams or the cost
of keeping both tables.

Try both writers on each record. Drop a writer for the whole batch if
it has no compatible start on any one run. If both survive, each gives
one answer per nonzero run. If all answers agree, stop without learning
the label. Silence still leaves phase unknown. Otherwise predict the
first differing word on each disputed run and buy the shortest such
prefix. This identifies the writer for every run. Fewer purchases cannot
reach a difference anywhere, so both histories would still fit. Save
the shape bit from each recovered state before the next outage.

For example, the two writers exchange the starts on one tie that lasts
through word 11 and another that lasts through word 9. Buy word 10 on
the latter. With independent writer choices that purchase says nothing
about the first run: it still needs words 10–12. Ignoring the bits and
stopping at the first unique start also costs four here. On other ties
the writers already agree and the bit alone breaks the tie. Add
`-- --nocapture` to the replay to count both stopping rules over all
nine-word ties. These are counts of possible records, not frequencies.

**What if the writer changed halfway through?** Take 22 copies of the
second tie above, the one that breaks at word ten. The old writer on
one start and the shape writer on the other give the same saved bit and
nine readings. Buy word ten on any run to learn which start to use there.
How many purchases recover *all* the starts?

* If the old writer supplied a prefix (possibly empty or the entire
  batch) and the new writer the rest, five suffice by binary search.
  With two rounds it takes eight. With one round it takes all 22.
* If at most one run used the new writer, it takes 22 even with feedback.
  On the all-old path, any unread run could be the exception.

Both promises leave 23 possible answers. The difference is what a
question can rule out. For a rollout, $k$ simultaneous probes cut the
possible prefix lengths into at most $k+1$ intervals. Equally spaced
cuts attain that bound up to rounding. With $ar+s$ probes over $r$
rounds, $0\le s<r$, the most lengths we can distinguish in the worst
case is

$$ (a+1)^{r-s}(a+2)^s. $$

Indeed each branch must fit the remaining rounds' capacity, so maximize
the product of the interval counts. Moving one probe from a larger round
to a smaller one increases the product whenever their sizes differ by
two or more. Seven probes in two rounds cover only $4\cdot5$ lengths;
four then four cover 25. Feedback requires the unbought tenth words to
remain available.

**One metered output can still suffice.** Suppose instead the instrument
can mix all tenth words before billing. Subtract the old prediction and
divide by the nonzero difference (new minus old) modulo 23. Each new
writer now contributes exactly one. Sum to get the suffix length, or
weight by position $1,\ldots,22$ to locate one exception, with zero for
none. At 23 runs neither answer fits in one residue. If each output
can use at most $f$ inputs, $1\le f\le22$, mix blocks of at most $f$.
This takes exactly $\lceil N/f\rceil$ simultaneous outputs for $N$ runs:
every position must be covered, even for two adjacent rollout boundaries.

Two exceptions at 1 and 2 would look like one at 3. On 22 runs, measure
both the sum $s$ of exceptional positions and the sum $q$ of their
squares. For at most two exceptions the positions, padded with zeros,
are the roots of $X^2-sX+(s^2-q)/2$. Two outputs are necessary: there
are $1+22+\binom{22}{2}=254$ answers. Position zero must stay unused.

One output still touches 22 inputs. At one unit per metered word, the
rollout saves money over binary search only if synchronization, extra
input costs and programming together cost less than four units. If
each input is billed first, the mixture saves no reads. If the writer
can record the boundary or lone exception, five bits per batch suffice.

If 30 bits per run are cheap, save both triples and the old phase instead
($5\cdot23^6<2^{30}$). Try the 2,530 offsets in
one joint cycle without a table. With this larger record, switching the
pattern to `0012` buys an **eight**-word deadline. For each phase $i$
and shift $d$ in its 1,012-tick joint cycle, compare two returns from the
same past using $M_i(8)-M_{i+d}(8)A^d$ for that pattern. Its kernel is
zero for different phases; at equal phases every kernel vector is fixed
by $A^d$. A pair 18 ticks apart still agrees through seven words.

**Two bits match the entire past on `0012` modulo 23.** Use a known
writer with the phase available at shutdown. Each phase gives one
candidate from six words. Check words seven and eight before fetching
the checkpoint. If one nonzero start remains, read neither bit. For two,
read a position where their codes differ. For three, read the second bit
only if the first still leaves a pair. This helps only when the positions
can be bought separately.

Even with the best such writer, **44 distinct nine-word records** must
be ambiguous after losing one bit or the other, counting the union.
The [replay](../../../examples/frame_rulers/outage_bits.rs) attains this
with all 44 exposed when the high bit is lost and none when the low bit
is lost. Word ten resolves all 44. The receiver knows which position
was lost. This does not protect against a silent flip.

Here are two sets of three possible returns. In each row the three
starts share the middle eight readings. Read the side columns in
order A, B, C.

| Previous word | Eight readings | Next word |
|---|---|---|
| 16, 9, 9 | `10 13 17 15 1 21 16 9` | 16, 16, 18 |
| 8, 10, 10 | `16 5 18 3 20 0 21 9` | 9, 9, 22 |

Shut down just before the previous word. Skipping one tick requires
three distinct codes for eight readings, so one bit cannot suffice.
A and B still tie on the ninth. Skip **zero** ticks instead: B and C
tie through nine. If either bit alone always broke both ties, A and C
would both be the complement of B. This uses the very same shutdowns,
even if a writer changes its code over time. Scale each triple by all
22 nonzero gains. The two windows apiece give 88 distinct records, so
at least 44 fail somewhere and at least 22 fail at the worse position.

To build the writer, use the shifted blocks above. With both blocks
present, keep the phase parity plus the nonsquare indicator of the
product of their normalizers $p,q$, modulo two. Both terms flip each
tick. On ten exceptional shapes also distinguish $p^2q$ or just its
square class. These keys survive any gap since $10^2\cdot3=1$ modulo
23. Join keys tied for eight words. Demand complementary codes on
nine-word ties except the B–C pairs above, where only the high bit must
differ. These demands fix offsets within each connected group by XOR.
Choose one code per group to separate the remaining edges. The replay
checks the result against every nonzero pair, not a general guarantee
for greedy coloring.

The shared lookup takes 27,281 two-bit slots, or 6,821 bytes packed.
Counting one table and saving 28 bits per run versus the full record
covers it from 1,949 runs. This excludes setup work, scratch space and
code. For a single run the full record avoids the graph altogether.

Replay: `cargo test --locked --offline --release --features experimental --example frame_rulers stride::outage`.

## What does a later native rank return cost?

On the [native rank-return ladder](../ladder/star.md#which-higher-rank-can-carry-the-rank-eight-clock-unchanged),
write $F=x^3-x-1$ and let $L$ be the return period in rank. A tick
multiplies by $x$. On the return to $E_m$, every commuting additive read
is multiplication by its value on $1$ followed by reduction modulo $E_m$.
The read must divide out the upper-to-lower cofactor on a clean packet,
even though the packet sits in an arbitrary upper state.

**Price a later return without building a larger clock.** Let
$C=x^{m-2}F(1+x+\cdots+x^{L-1})/E_m$; the geometric sum is divisible
by $E_m$, since its factors have orders dividing $L$ and none is $\Phi_1$.
Use multiplication by $1+kC$ modulo $E_m$ for the $k$th return. If its
Smith factors are $d_1\mid\cdots\mid d_m$, the least gain is $d_m$,
not the component index $\prod_i d_i$. Indeed the quotient by $(1+kC)$
is a finite abelian group, and the order of $1$ in its additive group is
the whole exponent: any integer killing $1$ also kills every ring element.
For example a gain of four fails on the $4\to9$ return; the cokernel has
two factors of five, so the least gain is five and the index is 25.

For a prime $p$, the exact obstruction at return $k$ is
$\gcd_{\mathbb F_p[x]}(E_m,1+kC)\ne1$. This includes primes at which
$E_m$ has repeated roots, and depends only on $k\bmod p$; $p\mid k$
can never obstruct. At rank four, $E_4=(x-1)^4\bmod5$ and
$C(1)=-1\bmod5$, so five obstructs exactly when $k\equiv1\bmod5$.
The test detects *which* primes divide the gain; their powers come from
the Smith factors. A singular multiplication has no finite positive
gain on arbitrary inputs, even if the Smith index in its saturated
image is finite. None of these positive native returns is singular:
the first returns have full rank in the table below, and for $k>1$
a zero at a root of $E_m$ would make the algebraic integer $C(x)$ equal
to the noninteger rational $-1/k$.

| Lower rank | Upper ranks, returns 1 and 2 | Least gains, returns 1 and 2 | Indices, returns 1 and 2 |
|---:|:---|:---|:---|
| 4 | 9, 14 | 5, 11 | 25, 121 |
| 5 | 13, 21 | 21, 85 | 147, 1,445 |
| 6 | 18, 30 | 39, 185 | 1,521, 34,225 |
| 7 | 25, 43 | 292, 2,527 | 21,316, 912,247 |
| 8 | 38, 68 | 1,711, 18,301 | 2,927,521, 334,926,601 |

The example accepts a lower rank and positive return number:
`cargo run --locked --offline --features experimental --example pump_entry -- --return-gain 8 2`.
It reports arithmetic limits rather than using a rounded index or gain.
`native_rank_return_affine_prices_match_direct_division` checks the ten
residues and Smith factors against direct division of the upper laws.
These are all-input integer prices. A promised clean history still needs
only its lower-rank prefix.

[All recurrence and plastic-number proofs](../algebra.md).
