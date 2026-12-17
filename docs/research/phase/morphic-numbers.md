# What survives when golden and plastic acquire phase?

The golden and plastic ratios are the only real scales $r>1$ for which **both $r+1$ and $r-1$ are integer powers of $r$**. The sum and the positive difference of two consecutive lengths $r^j,r^{j+1}$ therefore lie in the same geometric progression. Keeping the integer exponents and allowing complex values of $r$ gives exactly five solutions. Combining the two positive scales introduces a distinct form of phase. Their logarithmic periods are incommensurate. [Aarts, Fokkink and Kruijtzer, *Morphic numbers*, pp. 57–58](https://www.nieuwarchief.nl/serie5/pdf/naw5-2001-02-1-056.pdf)

## The five solutions

Writing the two identities as $z+1=z^n$ and $z-1=z^{-\ell}$ with integer exponents, the complex solutions are exactly $\phi$ and $-1/\phi$ at $(n,\ell)=(2,1)$, and $\rho$ with its complex pair $\beta,\bar\beta$ of modulus $\rho^{-1/2}$ at $(3,4)$. [Classification, proof and exact check](../handbook/arithmetic.md#the-five-solutions)

### Do complex numbers add new morphic scales?

The same two equations give exactly the five roots above, even if both exponents can have either sign. To see why, take $z\ne0$ and integers $a,b$ with $z+1=z^a$ and $z-1=z^b$. The cases $a=0,1$ would give $z=0$ or $1=0$. For the other cases, use Selmer's irreducibility theorem from the proof above: every root of $F_k$ ($k\ge2$) has a real conjugate $r$ strictly between 1 and 2, since $F_k(1)<0<F_k(2)$. Both power identities hold at every conjugate, including for negative exponents.

- If $a<0$, then $w=1/z$ satisfies $w^{1-a}=w+1$. Sending $w$ to its conjugate $r$ sends $z$ to $1/r$. The second equation is impossible there: $1/r-1$ is negative, but $(1/r)^b$ is positive.
- If $a\ge2$, send $z$ itself to $r$. Now $0<r-1<1$, so $r-1=r^b$ forces $b<0$. These are precisely the exponent signs covered by the classification above.

What about shifting by $\pm i$ instead of $\pm1$? Put $z=iw$. Then $z+i=z^a$ and $z-i=z^b$ become $w+1=i^{a-1}w^a$ and $w-1=i^{b-1}w^b$. The exponents now **determine** the two twists; we cannot pick their signs freely. This is a different problem from the untwisted classification.

A pure turn is ruled out for both shifts. If $|z|=1$, every power of $z$ has length one. Away from $z=\pm1$, where one side vanishes, $z$ lies on the circle whose diameter runs from $-1$ to $1$, so by Thales the triangle $-1,z,1$ has a right angle at $z$. Its legs are $|z+1|$ and $|z-1|$ and its hypotenuse is the diameter, so $|z+1|^2+|z-1|^2=4$. Two legs of length one would give a hypotenuse of $\sqrt2$, not $2$. The diameter from $-i$ to $i$ gives the same contradiction for $z\pm i$. In algebraic form this is the parallelogram law, $|z+1|^2+|z-1|^2=2|z|^2+2$.

A different question has a different answer: how close to the unit circle can a complex algebraic integer lie **outside** it if its other conjugates shrink? Unlike the [real Pisot bounds](../handbook/scales.md#pisot), the complex case allows a conjugate pair outside. A **complex Pisot number** is a non-real algebraic integer outside the unit circle; apart from the number itself and its complex conjugate, all its conjugates lie strictly inside. Chamfy showed that the smallest modulus is $\sqrt\rho$, attained by roots of $z^3-z^2+1$ and $z^6-z^2+1$. Garth proved there is no limit point below modulus $1.17$. The smallest limit-point modulus **his search found** was about $1.2720$, attained by roots of $z^4+z^2-1$. [Garth, *Complex Pisot numbers of small modulus*, Theorem 1.1 and Table 1](https://doi.org/10.1016/S1631-073X%2803%2900236-X)

The [Salem construction](salem/ladders.md) gives a different sense of approach: rungs converge to plastic or golden while retaining undamped conjugates.

All three polynomials are the morphic ones after a change of variable. Substitution gives $z^3-z^2+1=-z^3F_3(-1/z)$, $z^6-z^2+1=-F_3(-z^2)$ and $z^4+z^2-1=F_2(-z^2)$. Garth takes the real part to be nonnegative: negating a complex Pisot number preserves its modulus and negates all its conjugates. With that convention the minimizers are $-1/\beta$, $-1/\bar\beta$ and $\pm i\sqrt\rho$. On the full plane include $1/\beta$ and $1/\bar\beta$ as well. All six have modulus $\sqrt\rho\approx1.150963925$. The limit point $i\sqrt\phi$, of modulus $\sqrt\phi\approx1.272019650$, is Garth's candidate for the smallest limit-point modulus, not a proved minimum in that paper.

Why does the spiraling plastic partner appear? The roots of $X^3-X-1$ are $\rho\approx1.324717957$ outside the unit circle and a conjugate pair $\beta,\bar\beta$ inside, with $|\beta|=|\bar\beta|\approx0.868836962$. Their product with $\rho$ is one, so $1/|\beta|=\sqrt\rho$. Taking reciprocals puts $1/\rho$ inside and $1/\beta,1/\bar\beta$ outside: exactly the arrangement the complex Pisot definition asks for. The reciprocal polynomial $X^3+X^2-1$ is still monic with integer coefficients because the original constant term was $-1$. Negating $1/\beta$ gives a root of $z^3-z^2+1$, which the sweep lists as a sign twist: $z+1=-z^5$ and $z-1=-z^{-2}$.

The imaginary-axis pair comes from a different construction. Squaring either $i\sqrt\rho$ or $-i\sqrt\rho$ gives $-\rho$; the other four roots of $z^6-z^2+1$ square to $-\beta$ or $-\bar\beta$ and have modulus $0.932114243\ldots<1$. A quarter-turned square root gives a complex Pisot number from any real Pisot number in this way. It does not require the number's powers to contain its shifts by $\pm i$.

### Do complex Pisot readings find useful returns in a workload?

**No consistent advantage on these weeks.** On changing minutes, exchanging two nearby candidate lags for two more distant ones made the complex Pisot forecast more expensive on three Google classes and cheaper on the fourth. On Helios the difference was less than 0.002 mistakes’ worth per changing minute. None of the comparisons qualified for a one-percentage-point performance claim.

**GA card — same image, different history.** In an oriented Euclidean plane let $I^2=-1$ and $z=a+Ib$ be the positive-imaginary root of $P=x^3+x^2-1$. This expanding reciprocal of a plastic conjugate has $a=-\rho^2/2$, $b=\sqrt{\rho-a^2}$, $|z|=\sqrt\rho$. Multiplication rotates and dilates: $(u,v)\mapsto(au-bv,bu+av)$. The workload reader projects a chronological window to $\sum_j\log(1+c_j)z^j/\sum_j|z|^j$. The fixed-width denominator cannot separate equal numerators. The real matrix and complex chart select the same neighbors.

**What gets lost?** Run `cargo run --release --locked --offline --example pisot_neighbors -- --collisions`. Counts $(0,1,3)$ encode exact digits $(0,1,2)$ after dividing $\log(1+c)$ by $\log 2$. At fixed width $w$ let $H(x)=\sum_{j=0}^{w-1}d_jx^j$, oldest digit first. Two histories agree at $z$ iff $P$ divides their difference; at the **real golden ratio** the divisor is $G=x^2-x-1$ (not the golden-angle workload reader). The cubic has no rational root and the quadratic is irreducible. They are coprime, so agreement at both requires the product $PG=x^5-2x^3-2x^2+x+1$. The first possible widths are therefore 4, 3 and 6. All are attained: each divisor's coefficients are differences of allowed digits. In particular at width six, `(1,1,0,0,0,1)` and `(0,0,2,2,0,0)` agree at **both** stations. This proves a coincidence of readings, not a loop in the input.

The command enumerates every ternary history through width eight and checks both residues by independent long division. It prints unique images, unordered colliding pairs and per-coordinate offset-packed bits (known width, no header or codebook); raw base-three packing needs $\lceil w\log_2 3\rceil$ bits. Unpacked, plastic stores three integer coefficients, golden two, both five, raw $w$. Saving a second literal copy doubles storage but not rank or image count. Over rational coefficients the joint map has rank $\min(w,5)$: adding a different evaluation can recover a distinction but does not acquire a new sample. This exact finite alphabet is not the rounded $10^{-9}$ feature grid, and making fewer collisions is not proof of a better forecast.

**When does sliding the window pay?** Add `--features experimental` and pass
`-- --sliding` to the neighbor command. For a fixed turn, save the complex sum
$S$ and shift it as $(S-x_{\rm old})/z+x_{\rm new}z^{w-1}$. Alternating which
view to consult on a paid lookup does **not** alternate the weights within a
window. The replay keeps the original cached dot product as the reference;
ordinary real-coordinate Horner evaluation is an independent control.

The guarded slide rebuilds every eighth window. For finite inputs of magnitude
at most 32, let $N=\sum |z|^j$, $e$ be binary64 machine epsilon, and $D$ the sum
of measured componentwise maximum residuals between consecutive cached weights
after multiplying the later weight by the rounded inverse. Start the component
error envelope at $E_0=8we\,32N$ for the dot product. Iterate
$E_{j+1}=1.5E_j+32(D+64eN)$ seven times: 1.5 bounds the inverse's
infinity norm; the additive term allows for the actual weight mismatch and
floating-point operations. Scale $E_7+E_0$ onto the quantization grid and
allow $16e\cdot32\cdot10^9$ more for both final scalings. If that radius reaches
a half integer, use the original dot product. Out-of-range samples force
direct rebuilding through the first window after eviction. This bound is for
these finite binary64 kernels and widths, not arbitrary filters or NaNs.

Across both time orders of five recorded series, three turns and widths
4/8/16, all 906,450 quantized keys and all resulting lag/forecast choices
matched: 113,370 scheduled rebuilds, 793,080 attempted slides, 63,014 of
those rebuilt near a rounding boundary, zero outside range. Flat, wide-range
and half-grid fixtures exercise the controls separately. The cached dot uses
$2w$ real multiplies and $2w$ additions per window; a slide uses six and five,
plus another dot on fallback. These are sum-kernel counts: both normalize and
round two components, the slide tests two boundary distances, and fallback
pays for a second quantization. Both cache $2w$ weight words and one norm.
The slide adds two inverse components, a guard radius, two sum components
and an outlier-expiry index. Charge $w$ sample words and a position in a live
ring unless the caller already retains the input window.

On the first 512 ordered Google class-0 samples, one arm64 release run at
the reciprocal-plastic turn took 1.16/1.95/2.01 ns per window at width 4
(cached dot / guarded slide / real Horner), 2.59/2.18/4.05 at 8, and
4.82/2.79/9.68 at 16. These medians exclude kernel setup, use the same
output consumer and are not a one-point timing guarantee. The slide is a
measured alternative for longer windows; the cached dot stays the default
because width four is the paid reader's actual window and it is faster there.

**Changing basis without rereading the window.** Run `cargo run --release --locked --offline --example pisot_neighbors -- --handoff` (`--handoff-fibers` lists each source). Fix the width, alphabet and direction. For source residue $s$, sort the **distinct target residues** of all histories that give $s$. If there are $T_s$ targets, keep the target’s rank. Exactly $\lceil\log_2 T_s\rceil$ side bits suffice when $s$ is known: fewer bits have fewer than $T_s$ possible messages. A uniform reserve must cover the largest such set. More histories than targets do not increase this bill. The rank must be encoded while the target is still known or computable; it cannot be inferred later from an ambiguous source.

| At width eight | Most targets for one source | Worst side bits | Source + side bits | Shared decoder bytes |
| --- | ---: | ---: | ---: | ---: |
| Reciprocal plastic → real golden | 47 | 6 | 18 | 26,576 |
| Real golden → reciprocal plastic | 43 | 6 | 19 | 35,272 |

For example, golden `[17,26]` can lead to 43 plastic readings. Five bits have only 32 codes. Ranks 0 and 32 would coincide if truncated, but their targets are `[-2,1,6]` and `[3,4,0]`. Conversely, 32 golden source residues need **no** side bits at this width. This is exact recovery of a reading, not recovery of the original digits or evidence of better prediction.

The [index](../../../examples/pisot_neighbors/handoff.rs) is built once per width and direction from the finite census. Its byte count includes signed 16-bit keys and targets, a 16-bit source count, and 16-bit start and end offsets (no serialized pointers or padding). With $N$ source rows, encoding uses $O(\log N+\log T_s)$ tuple comparisons. Handoff uses $O(\log N)$ comparisons, two offsets and one target, **zero** original samples. An ordinary lookup using the same sorted index gets exactly the same result. Construction enumerates $3^w$ words and sorts the distinct pairs; scratch storage is not per-window state.

At width eight, keeping both coordinate tuples costs 25 packed bits and needs no index at handoff. Keeping just the raw ternary word costs 13 bits and supports either reading, but evaluation then processes eight digits. Reacquiring them instead costs eight source reads **if** replay is legal and still available. For $M$ resident windows and a table of $I$ bytes, rank storage beats keeping both tuples only when $M(b_{\rm joint}-b_{\rm source}-b_{\rm side})>8I$, assuming bit-packed state and ignoring allocator overhead. The table is not the smallest archive here. A caller that already keeps the source and cannot revisit old samples has a different question: six extra bits suffice. Bits are not latency; these figures establish neither a fastest implementation nor a hardware power advantage.

**Test.** Without arguments, `cargo run --release --locked --offline --example pisot_neighbors` uses generated counts. Prepare `trace` and `helios` under `target/replay` with [corpus](../../README.md#replay-recordings) and append `-- --recorded target/replay/trace/submits.tsv target/replay/helios/helios-earth.tsv` to replay the four Google classes and Helios Earth. After minute $t$, find the closest earlier window and forecast the direction of the next change (up, down or flat) by copying the sign that followed that neighbor. Near lags are 16, 24, 32 and 40 minutes; mixed lags are 16, 32, 64 and 128. A tie selects the shorter lag. No neighbor’s response extends past $t$. The first two days choose the width (4, 8 or 16) by modeled bill, shortest on a tie. The last five days score it unchanged. The ordinary reference is chosen on the same training minutes from unchanged, last direction, raw log-count windows and a spiral with the same radial weights but a one-radian turn. Both matchers get the same choice of lag sets. The price is one per mistake, 0.001 per candidate comparison and 0.01 per changed lag, not measured CPU or energy. Distance arithmetic, storage and fitting are unpriced.

| Ordered series | Training-selected reference | Mixed Pisot minus near Pisot on changes | Mixed Pisot minus reference on changes |
|---|---|---:|---:|
| Google 0 | raw, near | +0.02808 ± 0.01229 | +0.03089 ± 0.01419 |
| Google 1 | raw, near | +0.01029 ± 0.01562 | +0.00534 ± 0.01877 |
| Google 2 | raw, mixed | +0.00157 ± 0.01206 | −0.01174 ± 0.01336 |
| Google 3 | unchanged | −0.01523 ± 0.02892 | −0.16802 ± 0.04142 |
| Helios | raw, mixed | −0.00116 ± 0.01786 | +0.00147 ± 0.01901 |

**Read the bill.** On Google 0’s 6,518 changing minutes, mixed Pisot made 3,207 mistakes, examined 26,072 candidates and switched lags 3,298 times: $3207+26.072+32.98=3266.052$. Near Pisot made 3,024 mistakes at the same lookup count and 3,293 switches. On 682 steady minutes the mistake counts were 634 and 604. The mixed arm lost on both strata, not merely on a pooled average. On Google 3 the unchanged reference necessarily misses every change and gets every steady minute right; its large conditional margin is **not** convincing evidence for a recurrence. After shuffling minutes within each day and refitting on the shuffled training days, mixed Pisot still beat unchanged on changing minutes there (−0.15717), while costing more on steady minutes (+0.08092).

The command prints both strata and both orderings for every arm. Margins are bill per target minute ± two paired block standard errors, using 20 chronological six-hour test blocks and the stratum’s actual count in each block. The frozen comparison required at least 100 cases, both arms wrong on 20–80% of that stratum, and a two-standard-error half-width at most 0.01. Minute counts are not independent replicates; one within-day shuffle is a control, not a null distribution. These previously studied recordings do not establish a population gain or justify a library neighbor selector.

### How many neighbors are worth opening?

`cargo run --release --locked --offline --features experimental --example pisot_neighbors -- --links --recorded target/replay/trace/submits.tsv target/replay/helios/helios-earth.tsv` prices **zero through four** links on the same recordings, split and within-day shuffle. Without `--recorded`, this mode uses generated counts. After seeing the latest direction, open earlier four-minute windows in the fixed lag order 16, 32, 64, 128. A paid reply gives its historical next direction if the window distance is at or below that offer’s lower training median; otherwise it says “far.” Before opening, the policy knows neither distance nor direction. The target direction is scored only after the forecast. Counts are of acquired windows, not coefficients: recharting one window buys nothing.

**Stop or buy.** Fit a tree on the first two days, recording the counts of flat, down and up after each reply prefix. Stop with the most frequent direction (ties in that order; an empty prefix cell inherits its parent’s guess). Adaptive buying requires at least 32 training cases at that prefix. If $m$ was the last tick’s number of links and $k$ is the current prefix length, stopping costs the estimated mistake probability plus $0.010[k\ne m]$. Continuing costs $0.001$ plus the training-frequency-weighted optimal loss after the reply. Take the cheaper branch; stop on equality. Previous link count starts at zero and carries through the train/test boundary. This prices **this forecast** and its change of link set, not its influence on every future bill.

**Why one link need not help on its own.** Train on the four equally frequent binary pairs, with target their XOR. Both singletons leave mistake risk $1/2$. Starting with no links, stop costs $0.500$; buying one then guessing costs $0.511$. Committing to two costs $0.012$ and determines the target exactly. Sequential lookahead also buys both; one-step greedy stops. Conversely, if both links repeat the target, the first earns its fee and buying the second cannot change the answer. These are controls for conditional value, not observed rates of complementarity in a workload.

**When does the greedy guarantee apply?** [Golovin and Krause, §3.2 and Theorem 5](https://arxiv.org/html/1003.3967) require nonnegative conditional expected gains that do not increase after more answers. Under these hypotheses, with equal read costs and a fixed read budget, exact greedy earns at least $1-1/e$ of the optimal expected reward. Here take reward as the reduction in mistake risk before fees. Of the two sensor gains at the empty prefix, both are zero for parity; at each of the four one-answer prefixes, the remaining sensor gains $1/2$. Two copies of the target reverse that pattern: both gains start at $1/2$, and the remaining gain at each one-answer prefix is zero. Full prefixes have no choice left. Thus parity is monotone but fails diminishing returns. Greedy forced to read twice still gets parity; it is the priced one-step decision to **stop** that loses. Keep the full stop-or-buy comparison rather than using the fixed-budget guarantee for that decision.

**Read the report.** Rules 0–4 always buy that many links; 5 prices all remaining offers; 6 prices only the next offer. All use the same lag order and peak budget. Views are raw log-count windows, one-radian turns, reciprocal-plastic turns, golden-angle turns, and alternating plastic/golden-angle turns. The last three share width and radial weights; alternation does not double exposure. Each change/steady row gives its count histogram and bill: `1000 × mistakes + links + 10 × changed link sets` in modeled milli-units. The stratum comparisons retain each arm’s training-end count. Their `hindsight fixed` reference picks one view and one count for the whole test; it cannot follow variation. The training-selected fixed and ordinary adaptive references remain causal. Differences use the paired six-hour blocks and stress/resolution rule above.

**What did changing counts cost?** Each `path` row fixes the view and starts every alternative at the adaptive reader’s last training count. A different first choice pays 10, just like any later change. For target minute $t$, let $b_t(k)$ be the cost of $k$ reads plus the mistake bill of the training-frozen guess at that prefix. The scorer, **not the reader**, can see all five counterfactual bills. The cheapest path ending at $k$ costs $F_t(k)=b_t(k)+\min(F_{t-1}(k),\,10+\min_j F_{t-1}(j))$. Five running totals span the full five days without a reset at a block, a change, or a quiet minute.

`free` sums the cheapest prefix on each minute without a switching fee; `paid` is the cheapest path at the posted fee; `fixed` is the cheapest constant count from the same entry. `paid − free` is the cost the tariff adds even after reoptimizing, **not** the adaptive reader’s switch charges. `causal − paid` is the remaining gap to a scorer that knows future outcomes. Neither difference is a saving available to a live reader.

On ordered Google class 0, the alternating view entered with three links. Over all 7,200 held-out minutes the free path cost 2,156,301 milli-units, the paid path 2,164,202, the best fixed count 2,627,010 and the causal reader 2,773,980. The tariff raised the floor by **7,901**; the causal reader finished **609,778** above it and **146,970** above keeping the best fixed count. On class 3 all four bills tied at 530,000. The first comparison leaves room for better choices but does not tell a reader when to make them; the second offers no evidence for switching.

**Ordered results.** On Google 0's 6,518 changing minutes the alternating reader opened 1/2/3/4 links on 696/1,884/3,077/861 minutes. Its bill was $2055+17.139+16.080=2088.219$. Relative to the training-selected ordinary adaptive reader, the difference per changing minute was **−0.01061 ± 0.00959** on class 0 but **+0.01218 ± 0.00819** on class 1. Class 2 was dearer (+0.01885 ± 0.01019) with insufficient one-point precision. On class 3 it opened **zero** links on all 908 changes, tying the ordinary policy: that clump does not test selection skill. On Helios the difference was −0.00621 ± 0.00785, including zero. These are conditional bills, not pooled service margins. Selecting how much history to buy is feasible; mandatory alternation or a universal optimal neighbor count does not follow.

## A split survives without subtraction closure

The split $1=r_n^{-(n-1)}+r_n^{-n}$ holds at every degree $n\ge2$ for the positive root of $r_n^n=r_n+1$. Only the quadratic and cubic roots also put $r_n-1$ on the same integer power grid. Separately, the Lucas and Perrin traces satisfy $L_p\equiv1$ and $P_p\equiv0\pmod p$ at prime $p$; Perrin's test alone also passes composites such as $521^2$. [Derivation and replay](../handbook/arithmetic.md#which-one-selects-the-pair)

[A phase that does not decay](salem/exchange.md) contrasts these traces with Lehmer's Salem polynomial. Exact reversal of a signed state does not imply conservation of physical inventory; a separate port-swap experiment tests what can travel between two neighbors.

### What happens to a single unexpected jump?

Start with $h_n=0$ for $n<0$, $h_0=1$, then $h_n=q h_{n-2}+h_{n-3}$ for $n>0$. The input is **not held at one**. This host filter takes its characteristic polynomial from the dial; the scalar kernel does not maintain this history. Unlike the [signed tree](salem/exchange.md#when-does-an-unexpected-local-jump-reach-the-hub), its delays are ticks, not distances between sites.

The generating function is $H(z)=1/(1-qz^2-z^3)$. For each root $r$ of $F(r)=r^3-qr-1$, partial fractions give the contribution $[r^2/F'(r)]\,r^n$. All three coefficients are nonzero: no root is zero and $4q^3-27$ is nonzero at each charge $q=-2,-1,0,1,2$. For $q=-2,-1,0,1$ the discriminant is negative; the two nonreal roots have modulus $1/\sqrt r$ where $r$ is the positive root. This gives an oscillation with a growing, constant, or shrinking **envelope**; individual signed samples need not follow it monotonically. For $q=2$ the exact response is $F_n^{\rm Fib}+(-1)^n$, with Fibonacci initial values 0 and 1. Removing the growing golden mode alone therefore leaves a persistent alternation.

#### When is the ring small enough, and for which observer?

Write $L_n=r^{n+2}/(3r^2-q)$ for the positive-root contribution and $R_n=h_n-L_n$ for the rest. A small *relative* residual and a small absolute residual answer different questions.

At golden, **relative** settling does not remove the alternating unit term. At negative charge the conjugate pair grows relative to the positive root. Two consecutive samples of its nonreal oscillation cannot both stay near zero relative to its envelope: their phases differ by a fixed angle not divisible by $\pi$. At zero charge `1,0,0` repeats. The backward map $(a,b,c)\mapsto(c-qa,a,b)$ recovers the three exact launch values at every charge; backward mode gains are the reciprocals of the forward gains. Continuing the homogeneous rule backwards from launch is **not** observing a causal signal before it was injected.

**Whose surprise?** Suppose a watcher scores one binary draw per consecutive pair. For nonnegative counts with positive total, its actual probability of “next” is $p_n=h_{n+1}/(h_n+h_{n+1})$; the watcher always predicts $s=r/(1+r)$. The price versus predicting the true split is the Bernoulli KL divergence $D_2(p_n\Vert s)$, in bits per draw.

## Combining the two scales

The golden and plastic steps never realign after positive integer numbers of ticks, a two-level golden-then-plastic split still sums to one, and the mixed interval string has a single leading pole at $D\approx0.768749995$. [Proofs](../handbook/arithmetic.md#combining-the-two-scales)

## Why do the poles repeat?

For order $n\ge2$, choose a base $B>r_n$, where $r_n$ is the positive root of $F_n(X)=X^n-X-1$. Keep intervals at the ends with length ratios $B^{-(n-1)}$ and $B^{-n}$, leaving a gap of length $g=1-B^{-(n-1)}-B^{-n}>0$. Repeat in both intervals. Summing $x^s$ over gap lengths $x$ with multiplicity gives a geometric series with numerator $g^s$ and denominator $1-B^{-(n-1)s}-B^{-ns}$. The poles satisfy

$$
1=B^{-(n-1)s}+B^{-ns}
\quad\Longleftrightarrow\quad F_n(B^s)=0.
$$

Each root $z$ of $F_n$ gives poles $s=(\log|z|+i(\arg z+2\pi k))/\log B$, $k\in\mathbb Z$. No root has larger modulus than $r_n$: $|z|^n=|z+1|\le |z|+1$, with equality only at the positive root. The base sets both the leading real part $\log r_n/\log B$ and the spacing $2\pi/\log B$.

With $B=2$, the golden construction is the published Fibonacci string up to overall length; its leading real part is $0.694241914$. The plastic construction gives $0.405685231$, with two more rows offset by the conjugates’ arguments. The [mixed string](../handbook/arithmetic.md#combining-the-two-scales) has just one pole on its leading line because its two log increments are incommensurate. [Lapidus and van Frankenhuijsen, Example 3.5 and §4](https://arxiv.org/pdf/math/0401156)
