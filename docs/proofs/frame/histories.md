# Separating added histories and rejecting noise

## Can five samples separate two added histories?

Yes, **if the two histories obey the declared recurrences**. Write $E$ for a shift forward one tick, $F=E^2-E-1$ for the golden rule and $P=E^3-E-1$ for plastic. Observe only $s=g+p$, with $Fg=Pp=0$. The identity $(E-1)P-E^2F=1$ gives two integer filters: $(E-1)P$ preserves $g$ and kills $p$; $-E^2F$ does the reverse. Unlike the [product register](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/frame/README.md#framereg--what-a-known-move-can-reveal), this is a direct sum of two histories with **five** independent integer seeds, not six product coefficients. The plastic part includes every solution of its cubic, not just a multiple of its positive real root.

On receiving $s_4$, the caller can recover the state at tick **0**. The golden seeds are $a=s_0-s_2-s_3+s_4$ and $b=s_3-s_1-s_0$; subtract $a,b,a+b$ from the first three samples to get the plastic seeds. This works for **any** five signed integers. That is both the capability and its limit: a perfect fit of the window is no evidence about the physical source. The sixth sample can disagree. With an error of at most $\epsilon$ per sample, the errors in the oldest golden and plastic outputs are at most $4\epsilon$ and $3\epsilon$. Both bounds are attained by the same input perturbation $(+1,0,-1,-1,+1)\epsilon$. The [Rust replay](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/demix.rs) takes `i64` samples, widens to `i128` for the inverse, and checks subsequent steps and sums. Run `cargo run --locked --offline --features experimental --example frame_rulers -- --demix`.

**Change just the plastic sign:** for $Q=E^3-E+1$, the first two $Qs$ values are $u=s_3-s_1+s_0=2a+b$ and $v=s_4-s_2+s_1=a+3b$. This is the [determinant-five reader](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/frame/README.md#one-unit-of-error-across-two-reads) from a different measurement. An integral split now requires $v\equiv3u\pmod5$; the window $(0,0,0,0,1)$ still has the rational solution $a=-1/5$, $b=2/5$. The original pair's unit resultant removes that denominator for **every** integer window. Ordinary elimination gives the same answer. This is an exact compatibility property of the two equations, not unique to their roots or a claim about speed.

**Let the baseline drift.** Add an unknown integer-valued polynomial of degree below $k$ to the summed history. Taking $k$ differences removes it. On the quadratic golden and cubic plastic components, one difference is a delay: $\phi-1=\phi^{-1}$ and $\rho-1=\rho^{-4}$ give $(E-1)g=E^{-1}g$ and $(E-1)p=E^{-4}p$. Split five differenced readings, then advance the components by $k$ and $4k$ ticks respectively to recover the original seeds. This takes $5+k$ words and no division. Subtract the recovered histories to read the drift. The [Rust replay](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/drift.rs) checks all five seeds in $\{-1,0,1\}$ and drift coefficients from −2 to 2 for $k=0,1,2,3$.

**Does every integer window admit this separation?** For a full cubic with companion step $C$, differencing the seed triple has determinant $\det(C-I)=-P(1)=-(a+b)$ in the [trace plane](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/frame/intervals.md#where-does-an-interval-sit-among-all-nine-laws). Only a unit determinant gives an integer inverse on **every** integer triple. Among the nine cubics, those at charge $\pm1$ qualify. At charge $\pm2$ the $k$-difference map still recovers compatible integer seeds uniquely, but its image has index $2^k$. For example, with the *full* forward $q=2$ cubic (not the quadratic golden component above), let $u,v,w$ be the first three differences. The middle seed is $b=(u+v+w)/2$, and the others are $b-u$ and $b+v$. Differences $(1,-1,2)$ recover $(0,1,0)$; $(1,0,0)$ have no integer solution. At unity a constant is itself a valid history and cannot be distinguished from a constant baseline. The [unknown-zero check](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/frame/intervals.md#what-does-a-stretch-of-readings-say-before-the-next-tick) tests the $k=1$ constraint.

On the [electrode-motion minute](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/frame/waveform.md), the mean absolute forecast errors were 99.59 counts without differencing and 13.92, 14.15 and 17.14 counts with one, two and three differences. Repeating the last reading still did better (4.37 counts). Removing drift is not evidence that the recording contains a golden or plastic source.

## Can one switch reject drift without losing a phase bit?

**Switch only on the last tick.** Read a fixed [spiral mark](https://github.com/infimalabs/morph/blob/HEAD/docs/research/recursive/six/parts.md#when-should-the-observer-spend-its-second-reading) at $A$ then $B$, plus common integer-valued polynomial drift of degree below $k$ modulo $2^b$. The host fixes the bound, order and switch. Without switching the offset can absorb the signal; $B-A$ gives all $b-1$ phase bits.

Take the $k$th difference on $k+1$ words, or, for one add/subtract per tick, double `+` $k$ times by appending opposite signs. Each doubling differences shifted copies, lowering degree once ([equal sums of powers](https://en.wikipedia.org/wiki/Prouhet%E2%80%93Tarry%E2%80%93Escott_problem)). Multiply the total by the last sign to recover $B-A$; keep word zero for the offset.

For quadratics the [reader](https://github.com/infimalabs/morph/blob/HEAD/examples/six_parts/observe.rs) uses `+--+-++-` instead of `−1,3,−3,1`. Equal counts and tick sums force a multiple of four ticks; at four only the ends balance the middle and their squares disagree. So eight is shortest for exact signed cancellation. `--spiral-open` takes power-of-two lengths ≥2; here drift is $250-9t+5\binom t2$:

```sh
cargo run --quiet --example six_parts -- --spiral-open 8 6,253,249,250,0,11,27,56
# phase=1 mod 128 offset=250
cargo test --example six_parts spiral
```

For $b\ge2$ a block of $B$ retains every phase iff its signed sum is odd (invertible), i.e. its length is odd. A suffix costs one switch, an interior block two. Adjacent pairs starting at even ticks cancel in the doubling rule, leaving gain $\pm1$ on odd blocks.

**Tying $B$ to every plus loses precision.** Exact cancellation on $N$ ticks gives gain $N/2$, losing one bit per factor of two up to $b-1$. For each $j<k$, both sides must split $\sum_{t<N}\binom tj=\binom N{j+1}$ equally. Modulo two, repeated squaring puts the first nonconstant term of $(1+x)^N$ at degree $2^{\nu_2(N)}$, necessarily above $k$. This is only a lower bound. For quadratic byte drift eight ticks leave 32 phases. Twelve attain the bound of 64: plus at $0,2,6,7,8,10$ gives each side sum 33 and square sum 253, at seven changes instead of five.

### What if one raw word can be wrong?

**Keep `AAABBBB`, not one signed sum:** one replacement can force any total. Seven ticks are minimal with one switch, arbitrary drift $a+dt+c\binom t2$ and width $b\ge2$. Here 134 replaces 6:

```sh
cargo run --quiet --example six_parts -- --spiral-repair 8 134,253,249,2,8,19,35
# phase=1 mod 128 offset=250
```

For contrast $D=B-A$ the second differences $(u,v,w,x,y)$ should be $(c,c+D,c-D,c,c)$. Thus $(u-x,u-y,x+y-v-w)$ vanishes. Conversely these checks force that form with $D=v-u$; subtracting the step leaves quadratic drift. Require even $D$ for a phase.

A unit fault at ticks 0 through 6 gives columns modulo two
$$110,\quad001,\quad111,\quad100,\quad010,\quad101,\quad011.$$
The lowest set bit across checks is the error's lowest set bit: there only coefficient parity matters. This [Hamming check](https://en.wikipedia.org/wiki/Hamming%287,4%29) locates the tick. An odd coefficient is always $\pm1$, giving the entire error from that signed check. Subtract, recheck and recover the offset from corrected word zero. Two faults can escape.

**Why not six?** If either setting occurs at most twice, adjust the offset to match the other setting across two phases. For `AAABBB` shift phase half a period, align $A$ and add the top bit times $1+t+\binom t2$ to the drift. Its parity `100110` cancels the top-bit step `000111` except at both ends. Taking one end from each tape ties two one-fault explanations.

### Can the same meter separate two phases?

**Yes, with pauses.** At each tick supply a common quadratic baseline plus at most one of two fixed contrasts $X,Y$ (arbitrary even words, width ≥2). Summing two sensors and switching just one costs two reads per tick; alternating unrelated readings does not work. In eight ticks with two changes, `.` selects baseline and `0` skips an accumulator:

```text
channel    X......Y
first      +--0++-0    X
second     0-++0--+    Y
optional   +--+-++-    X-Y
```

Ticks $0,4,5$ and $1,2,6$ both sum to 9 with squares totaling 41. The second row negates and delays the first. Twelve signed additions therefore give both contrasts; decode each against zero. Substituting the dense row costs two more updates and one decode operation. All three withstand one lost total, not a lost endpoint tick: only it saw that contrast.

Sum each row's signs separately on $X,Y$. The columns must be independent modulo two: an odd minor inverts modulo $2^b$, while a binary dependence hides toggles by $2^{b-1}$. Dense rows all reduce to the same channel counts; without baseline ticks the columns sum to zero.

**Why eight?** Exact cancellation needs at least three ticks per sign since sum and square sum determine a singleton or pair. Pad to seven with pauses. The omitted tick is odd (total 21); split the remaining odds by squares modulo four. The two even pairs sum to 12 together, so their sums differ by a multiple of four. Thus the odds must be 1 and 5, forcing even pairs $2,6$ and $0,4$. Only one row up to sign remains.

`cargo test --locked --offline --example six_parts spiral` checks the repair and tie, shorter rows and byte phase pairs.

## Does an opposite tone reject noise?

There is an exact sense in which the opposite equation is a detector: $Pg=Eg$ on golden streams, and $Fp=-E^{-2}p$ on plastic streams. Thus applying $P$ to the sum kills **every** plastic component and returns golden one tick ahead; $F$ kills golden and returns plastic two ticks back with reversed sign. This works on the full recurrence spaces, not just on their growing real modes. It rejects structured interference, not arbitrary measurement error.

The `--demix` [detector comparison](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/detector.rs) uses five samples: ticks 0 through 4, or 0 through −4 from the same origin, using the inverse recurrences rather than reciprocal sample values. Let $g$ name the desired template and $p$ the nuisance. The matched detector uses $w=g$; the constrained detector uses $w=(p\cdot p)g-(g\cdot p)p$. The latter nulls **one** specified shape, refuses collinear nonzero tones, and agrees with ordinary two-template least squares. The third detector reads the desired initial component with the full-family filter above. The comparison gives every template unit energy and every detector unit target response; the result is independent of arbitrary template amplitude.

For forward golden seeds $(1,1)$ against plastic $(1,0,1)$, the matched detector passes $121/160$ of a unit-energy plastic tone’s **squared** amplitude. Nulling this one template removes that leakage but raises white-noise output variance from $1$ to $160/39$. **The $160$ row asks for more:** it must return the oldest golden value for *every* golden seed pair while rejecting *every* plastic history. Its weights $(1,0,-1,-1,1)$ have squared length 4 and response 1 to the raw golden shape $(1,1,2,3,5)$, whose squared length is 40. At equal response to the unit-energy shape its variance is therefore $4\times40=160$, not 160 times the noise amplitude. The weights sum to zero: a common offset cancels instead of growing.

**Keep full plastic rejection but ask only for that one golden shape.** In five samples every plastic-null row is a combination of the two shifted plastic equations. Projecting the wanted shape onto that plane gives weights proportional to $(-1,-6,-5,1,5)$: unit-response white variance $40\times88/11^2=320/11$, about **29.1**, the minimum under these constraints. It still rejects all three independent plastic seeds but no longer returns the oldest value for arbitrary golden seeds. The same construction on the backward tape costs **7**, versus **133** for exact recovery there. These are five-sample results for specified signals and independent equal-variance errors, not a noise penalty for the nine ladder factors. The replay also changes nuisance alignment and time direction.

Halfway between the matched read and the one-template null, **after** normalizing both to unit wanted response, the nuisance amplitude is halved. Its squared leakage is now $121/640$; white-noise variance is $1+(160/39-1)/4$, about 1.78. The variance penalty grows quadratically with the fraction of cancellation because the change in the read weights is perpendicular to the wanted template. The 160 figure is for a different job: recovering the initial golden value for *every* pair of seeds while nulling all plastic histories. It is a variance ratio (about 12.65 times the noise standard deviation), not a denoising factor or a price attached to nine stations.

## Where in a window is the golden part quietest?

The five-sample figures above read one edge of the window. Instead, fit all five seeds of a golden + plastic sum by least squares over a longer window and ask for the golden part at a chosen word. Least squares keeps unit response to the golden part and none to plastic, so only the noise differs. The [balance witness](https://github.com/infimalabs/morph/blob/HEAD/examples/frame_rulers/balance.rs), under `--demix`, computes each variance exactly as a ratio of two Gram determinants, for unit white noise per word:

| Words | Newest (no delay) | Middle | Oldest | Golden alone, either edge |
|---:|---:|---:|---:|---:|
| 5 | 19 | 3 | 4 | 5/8 |
| 9 | 10.29 | 0.275 | 1.547 | 34/55 |
| 13 | 9.566 | 0.0345 | 1.390 | 0.6180 |
| 17 | 9.413 | 0.0049 | 1.358 | 0.6180 |
| 21 | 9.401 | 0.0007 | 1.350 | 0.6180 |

These columns estimate different ticks in the same window. At 21 words, the newest estimate has variance 9.401 and no delay; the middle estimate has variance 0.0007 and needs 10 later words. Reversing the window makes its oldest word the newest in the reciprocal laws. The five window lengths show a falling middle variance, not a proof that its limit is zero or that 9.40 and 1.35 are limiting edge variances. The golden-only edge ratios match $F_N/F_{N+1}$ at the tested lengths. The five-word oldest variance of 4 is in raw sample units; the earlier 160 used unit response to a unit-energy golden template. Neither table measures an electrode noise floor: the calculation assumes exact recurrence laws and uncorrelated unit-variance errors.
