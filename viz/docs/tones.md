# Tones without a short law

[Stream replays](stream.md) · [Stream controls](views.md#stream) · [Mean-square returns of one and two tones](../../docs/research/phase/two-tones.md)

For 60 Hz sampled at 1 kHz, the tone advances $t=3/50$ cycles per sample. Its least whole-number law before rounding is the 50th cyclotomic polynomial, of order 20. Stream asks `rank::infer` for laws of order at most eight. When it finds none, Stream tries delays: $x^q-1$ forecasts each sample as the one $q$ before it. Run the commands from the project root.

**Why the rate alone can mislead.** A rational turn gives a root of unity, but even an irrational turn can obey a short whole-number law. Divide $x^4-x^3-x^2-x+1$ by $x^2$ and put $u=x+x^{-1}$. The result is $u^2-u-3$. Its smaller root lies between −2 and 2, giving a pair $x=e^{\pm 2\pi it}$ on the unit circle. The other root exceeds 2. Thus $t$ is irrational: for a root of unity every conjugate of $x+x^{-1}$ would lie in $[-2,2]$. The two exponentials, and hence their unrounded sine, obey the quartic.

## How far off is a delay forecast?

**Proved.** Write the tone as $x(n)=\operatorname{round}(A\sin 2\pi(nt+c))$ and let $d=\lVert qt\rVert$ be the distance from $qt$ to the nearest whole number. Since $\sin(u+2\pi qt)-\sin u=2\sin(\pi qt)\cos(u+\pi qt)$ and $|\sin\pi qt|=\sin\pi d$, unrounded samples $q$ apart differ by at most $2A\sin\pi d$. Rounding moves each sample by at most half a count, so

$$|x(n+q)-x(n)|\le 2A\sin\pi d+1.$$

At allowance $e$, the delay **fits** a pair if its absolute residual is at most $2e$, the allowance times the law's absolute coefficient sum. Residuals are integers, so $A\sin\pi d<e$ suffices: every absolute residual is then below $2e+1$. The least such $q$ is the least delay **the bound allows**. Stream counts a forecast as **kept** only when the next sample matches it exactly. A one-count miss fits at allowance one but still restarts the reader.

**Cited.** For irrational $t$, the delays at which $\lVert qt\rVert$ reaches a new minimum are the convergent denominators $q_k$ of $t$'s continued fraction, and $\lVert qt\rVert\ge\lVert q_kt\rVert$ for every $0<q<q_{k+1}$. These are the best approximations of the second kind (A. Ya. Khinchin, *Continued Fractions*, §6). They are the one-turn case of the [closest-gap lists](../../docs/research/phase/flat/turns.md).

**Proved.** For irrational $t$, the phases $nt$ come arbitrarily close to every point of the circle, so the cosine above comes arbitrarily close to ±1. Over the whole tone, delay $q$ therefore has residuals above $2A\sin(\pi\lVert qt\rVert)-1-\varepsilon$ for every $\varepsilon>0$. No delay below the next record does better than the current record by more than the rounding. Its worst residual is near or above $2A\sin(\pi\lVert q_kt\rVert)-1$, while the record's never exceeds $2A\sin(\pi\lVert q_kt\rVert)+1$.

**Proved.** For $t=2-\varphi=\varphi^{-2}$ the convergent denominators are the Fibonacci numbers. Binet's formula gives $F_kt-F_{k-2}=(-1)^k\varphi^{-k}$, so $\lVert F_kt\rVert=\varphi^{-k}$ for $k\ge2$, and the bound allows $F_k$ exactly when $A\sin(\pi\varphi^{-k})<e$. For $t=3/50$ the rounded tone repeats every 50 samples, so $x^{50}-1$ leaves no residual. The shorter records 16 and 17 lie $1/25$ and $1/50$ from whole numbers, and $100\sin(\pi/50)>6$.

**Check.** `a_tone_returns_at_the_delay_its_bound_allows` decides $A\sin\pi d<e$ in whole numbers:

- π lies between 333/106 and 355/113. The rate lies between two fractions: 3/50 on both sides for 60 Hz, $F_{28}/F_{30}<2-\varphi<F_{29}/F_{31}$ for the golden rate. Together these bracket $d$ between two fractions.
- From above, $\sin x\le x$.
- From below, $\sin y\ge y-y^3/6\ge\tfrac{599}{600}y$ for $0\le y\le 1/10$. Since sine rises up to π/2, this applies at $y=\min(\pi d,1/10)$.
- Every shorter delay must be decided against. Brackets too wide to decide stop the check.

## Which delays fit every pair?

**Measured.**

```sh
cargo test -p morph-viz --lib tones -- --nocapture
```

The tone is 10,000 samples of a binary64 sine, starting 1/37 turn in, rounded once to counts. On these same words the replay first looks for **exact** equality at every pair, then allows errors 1 and 2. Unlike Stream's rolling test, it tries every positive delay shorter than the feed. An exact comparison stays on the same phase: interleaved delays are multiples of three. A delay $q$ tests $10{,}000-q$ pairs, not 10,000 independent forecasts.

| Rate | Exact delay (pairs), both amplitudes | Amplitude 100, allowance 1 / 2 | Amplitude 1,000, allowance 1 / 2 |
|---|---|---|---|
| 60 Hz at 1 kHz | 50 (9,950) | 50 / 50 | 50 / 50 |
| 2 − φ cycles per sample | none | 144 / 89 | 1,597 / 987 |
| 60 Hz, three phases interleaved | 150 (9,850) | 150 / 150 | 150 / 150 |
| 2 − φ, three phases interleaved | none | 432 / 267 | 4,791 / 2,961 |

At both positive allowances the first delay fitting every pair equals the least the bound allows. Even scanning intervening cross-phase delays finds no earlier fit. The golden entries in those columns are **not** exact repeats. Absence of an exact match describes this record, not every rounded sample length.

**Proved** for the golden entries, $A\sin(\pi\varphi^{-k})$ is 0.98, 1.58, 0.88 and 1.42, against allowances 1, 2, 1 and 2. The Fibonacci number before each entry fails the bound. **Inferred:** the binary64 samples could differ from exactly rounded ones only where a sample lies within binary64 error of half a count.

## Three phases interleaved

**Proved.** Send A, B and C of one frame as consecutive words, with B and C a third and two thirds of a turn ahead of A.

- A delay of $3m$ compares each phase with itself $m$ frames on, so the bound above holds with $\lVert mt\rVert$.
- A delay of $3m+r$, with $r$ equal to 1 or 2, compares phases $r$ thirds of a turn apart. Depending on the phase, that is $m$ or $m+1$ frames on, at turn offsets $mt+r/3$ and $(m+1)t+r/3$. Both offsets occur. Their distances to whole numbers sum to at least $\lVert t\rVert$, so one of them is at least $\lVert t\rVert/2$.
- For irrational $t$, such a delay therefore has residuals near or above $2A\sin(\pi\lVert t\rVert/2)-1$. For the golden rate at amplitude 10 that is above 10, beyond the residual of 4 allowed at allowance 2.

So interleaving restricts the delays to multiples of three, and the least one triples. **Measured:** the table confirms this for both rates. For 60 Hz the argument above needs the phases to fill the circle, which a rational rate's phases do not, so there it is measured only.

## What Stream learns

When no candidate fits and `rank::infer` finds no law on the newest 20 samples, Stream tries the shortest new delay supported by the uninterrupted run. Let $w$ be the widest candidate's coefficient count. Adding $x^q-1$ would hold $2\max(w,q+1)+2$ samples. Stream requires every pair $q$ apart in that suffix **plus 20 earlier samples** to agree within twice the allowance. That takes at least $2q+24$ samples. A marked gap starts the count again.

One failed pair rules out its delay until the older endpoint has left the required suffix. Stream schedules that retry rather than testing each possible delay at each sample. Adding a law can lengthen the suffix, never shorten it, so this cannot skip an earlier fit. When several retries are due, the shortest goes first, before any untried delay.

**Measured.**

```sh
cargo test -p morph-viz --lib the_stream_adds_the_delay -- --nocapture
```

Each run is 2,000 samples with the default laws:

- **60 Hz, amplitude 100, allowance 0, 1 or 2.** Stream adds $x^{50}-1$ on sample 124 and immediately forecasts sample 125. It issues 1,877 forecasts, 1,876 kept and one awaiting a sample. Given the same law with learning off, it first issues a forecast after 51 samples, 73 samples sooner.
- **The same feed with index 1,000 removed (from zero) and no gap marker.** The forecast at the drop misses. The next 50 observations, starting with the miss, match only shift +1. Stream forecasts the next word from the old cycle, one sample before the reader is ready. All resumed forecasts with a receipt are right: 1,827 issued overall, 1,825 kept, one miss and one pending. Nothing fills in the missing word.
- **60 Hz interleaved, amplitude 100, allowance 0.** Stream adds $x^{150}-1$ on sample 324. Of 1,677 forecasts, all 1,676 with a later sample are kept. Mark a gap after 323 samples and it needs another 324 to learn.
- **Golden rate, amplitude 100.** Stream adds $x^{144}-1$ at allowance 1 and $x^{89}-1$ at allowance 2. These are near returns, not exact repeats.
- **Golden rate, amplitude 10, allowance 1.** Stream adds $x^{21}-1$ and keeps 19 of 106 forecasts. No complete cycle returns exactly after a miss. Matching shifts within twice the allowance instead would issue 33 more forecasts, all wrong.

**How the phase returns.** When a forecast by $x^q-1$ misses ($q>1$), keep the previous $q$ observations. Starting with the miss, compare the next $q$ words with every rotation of that cycle. Only one **exact** match permits a forecast. The allowance admits laws, not phase shifts. Read the old cycle at that offset until the reader finishes warming up or a forecast misses. The shift counts samples forward modulo $q$; it cannot establish the cause of a slip. The reader still learns and marks the same words, even when its “too few” verdict accompanies a forecast from the old cycle.

**Can the next word be known before the shift?** For the cycle `1 3 1 3`, shifts 1 and 3 give the same continuation forever. On `4 2 3 5 2 3`, seeing `2` forces `3` if a rotation is returning, then leaves `5` and `4` possible. The replay `can_agreement_predict_before_the_shift_is_known` tries a forecast whenever all exact rotations agree and Stream is silent. These extra calls never reach the reader. Run with `--nocapture` for the first forecast, first unique shift, first subsequent Stream call and extra hits and misses (indices from zero).

After the 60 Hz deletion at 1,000, one word already identifies the shift. The extra forecasts start at 1,001, **49 samples earlier**, and all 49 hold. Replacing sample 1,000 with the following word gives the same prefix. Both call 80 at 1,001; the replacement tape gives 52, so the sole extra call misses. Stream next calls at 1,105. On the quiet golden tone all **38** extra calls miss. Even the first has a unique shift: it calls 0 at 87, gets 10, and Stream next calls at 108. Agreement answers a conditional question, not whether the old cycle really returned.

**Keep a replacement in play.** The [shadow replay](../src/scene/stream/phase/early.rs) adds one alternative on every missed call where Stream starts an exact rotation search: only the missed sample changed, so resume the old cycle unshifted. It is captured before Stream filters rotations, so it survives a missed word that matches no rotation, when Stream drops its search at once. On the settled cycle `1 2 3 4`, a 9 in place of 1 followed by 2 lets it call 3. Each new receipt removes offsets that disagree exactly. Issue only on unanimity, including when several phases give the same word. After disagreement, wait for an actual matching receipt before reconsidering. Stop on exhaustion, a marked gap, a live call or leaving reader warmup. Neither shadow teaches Stream.

`cargo test -p morph-viz --lib can_agreement_predict -- --nocapture` compares **extra right / wrong / withheld** on Stream's silent slots from the first search's next sample to tape end. After the semicolon: first index starting a full period of consecutive exact calls, including live ones.

| Control | Stream | Rotations | With replacement |
|---|---|---|---|
| Deletion | 0/0/49; 1050 | 49/0/0; 1001 | 48/0/1; 1002 |
| Replacement | 0/0/104; 1105 | 0/1/103; 1105 | 49/0/55; 1105 |
| Gap after deletion miss | 0/0/51; 1052 | 0/0/51; 1052 | 0/0/51; 1052 |
| Quiet golden | 0/0/1808; none | 0/38/1770; none | 8/52/1748; none |

The guarded calls start at 1,002 on both faults. After replacement the 49 hits stop one short of a full period. The quiet tone breaks even this rule: at 88 it calls −7 and gets −8. Keeping the substitution past off-cycle misses raises its calls there from 9 to 60, of which only 8 hold. Agreement assumes a returning cycle.

## Checking an admitted law

The reader tests only the newest residual for each law. Omitting zero coefficients preserves the order of the checked sums. A residual stays in the window until its oldest sample leaves. Of the failures still present, the oldest decides rejection or overflow, just as in a full scan. Consecutive failures of the same kind need only their last expiry. A point forecast also skips zero terms. Thus a delay checks two terms and forecasts from one, regardless of $q$.

Replay the complete-window comparison for both slide and restart, including missed samples and overflow: `cargo test --locked --offline --features experimental --lib rank::stencil`.

## Beyond the scalar forecast

Start a sine at 1/37 turn, with B and C leading A by 1/3 and 2/3 turn. Round once after choosing a scalar feed or round each simultaneous channel before computing frame contrasts.

### Can a backward reading place the damage?

**Measured, synthetic.** Run `cargo test --release -p morph-viz --lib a_backward_reading -- --nocapture`. The setup is twelve frames per cycle, amplitude 10 and allowance 0, with damage in the cycle from word 48. The same reader reads one completed tape forwards, then backwards from its far end. Each reader scores only words it has not yet pushed. An alarm is the first miss after one law has held a full period. The forward alarm is online. The backward boundary needs later receipts, counted from the forward alarm until every longer tape gives the same boundary. A alone and half A in the sum give the same figures in the first three cases below.

- **One word +1 at 54:** both alarm at 54, so the word is placed exactly. The backward boundary holds after **32** more receipts.
- **A zeroed (missing leg):** the forward alarm is at 48 and the backward one at 59. That is exactly the damaged cycle, after **43** more receipts.
- **Last scalar dropped:** the forward alarm is at 59 and the backward one at 58, so the gap lies just before 59. A drop is a timing slip: both sides keep the same law, and only the seam departs. That takes **31** more receipts.
- **Half A in the sum, one of two equal neighbours dropped:** the equal words are 50 and 51, and dropping either leaves the same tape. The forward alarm is at 51 and the backward one at 49. The gap may precede 50 or 51, and the replay reports both. Only here does the backward reading move the start before the forward alarm; in every other case it bounds the end and keeps the start.
- **Controls:** clean tapes raise no alarm. The balanced sum is silence and holds no law, so damaged or not it raises no alarm in either direction.

**Proved.** Reversing a period permutes its residue classes, so every band and the least order are unchanged. Order alone cannot tell direction; the backward reader fits the reversed law.

### How much does a synchronized frame save?

**Proved for a pure rotation.** Put $z=(A-C)+(B-C)\omega$, $\omega=e^{2\pi i/3}$. At $c$ cycles in $m$ rows the tick has order $N=m/\gcd(m,c)$. Adjoining it to $\mathbb Q(\omega)$ gives the cyclotomic field of order $\operatorname{lcm}(N,3)$, since the two roots generate that group. By the tower law the least degree is $\varphi(\operatorname{lcm}(N,3))/2$: half the scalar $\varphi(N)$ if three divides $N$, otherwise unchanged.

**Measured after rounding** at amplitudes 10, 100, 1,000 and 10,000. Run `cargo test -p morph-viz --lib sampled::frames -- --nocapture`. Single entries hold at all four scales. The contrast repeats after exactly $N$ rows; 50/3 means three cycles in 50 rows.

| Rows/cycle | Ideal frame | Rounded A | Rounded ABC | Rounded frame |
|---|---:|---|---|---|
| 6 | 1 | 3,2,2,2 | 9,6,6,6 | 1 |
| 9 | 3 | 9,6,6,6 | 25,18,18,18 | 3 |
| 12 | 2 | 6,4,6,4 | 18,12,18,12 | 2 |
| 18 | 3 | 9,6,6,6 | 27,18,18,18 | 3 |
| 20 | 8 | 8,10,10,10 | 28,30,30,30 | 10 |
| 36 | 6 | 18,16,18,12 | 54,48,54,36 | 6 |
| 42 | 6 | 21,12,21,21 | 63,36,63,63 | 7,6,7,7 |
| 48 | 8 | 24 | 72 | 8 |
| 50/3 | 20 | 25,24,25,25 | 75,72,75,75 | 25,24,25,25 |
| 60 | 8 | 30 | 90 | 10 |

Only 20, 50/3 and 60 miss order eight in frames. At 20 even A fits at amplitude 10. This measures the contrast, not the sum or a law Stream already infers.

**Exact count.** Each nonzero Fourier mode needs its own root. For a divisor $d$ of the period, sum the words by index modulo $d$. By Parseval, $d$ times the sum of squared residue sums gives the energy at orders dividing $d$. Subtract the energies of the proper divisors to isolate order $d$. For a contrast tape $U+\omega V$, if three does not divide $d$, the primitive roots of order $d$ form one orbit over $\mathbb Q(\omega)$; count it if either coordinate is present. Otherwise there are two orbits, with $x^{d/3}=\omega$ or $x^{2d/3}=\omega$. Apply the same energy count after each substitution; each present orbit adds $\varphi(d)/2$. Conjugation exchanges the halves. A six-tick wave and its mirror together need both; a common level alone needs neither.

**Shift identities bound it without fitting.** The test checks two identities on each rounded tape of $N$ rows and applies only those that hold. If $z_{t+N/3}=\omega^c z_t$ for every $t$, a mode $\hat z_k e^{2\pi ikt/N}$ survives only if $k\equiv c\pmod 3$. If $z_{t+N/2}=-z_t$, only odd $k$ survive. Conjugation over $\mathbb Q(\omega)$ keeps $k$ mod 3 and mod 2, so the survivors are whole bands and their count is a ceiling: $N/6$ with both identities, $N/2$ with the half-turn alone. At 36, 42, 48 and 60 both hold with $c=2$, and the possible bands of order $d$ (roots) are 36 (6); 6 (1) and 42 (6); 48 (8); 12 (2) and 60 (8).

- **Guaranteed fits.** At 36 and 48 the ceiling equals the ideal order, so every compatible rounding fits.
- **Counterexample.** At 60 the 12-tick band is needed at all four amplitudes, so assuming the ideal order 8 after rounding is wrong.
- **Incidental cancellation.** At 42 the 6-tick band is needed at every amplitude except 100. The same happens to the 2-tick band at 50/3 and to the level at 25.

Only the half-turn holds at 20 and 50/3, giving ceilings 10 and 25, and neither holds at 25. Exchanging B and C moves $c$ to 1, and negation keeps both identities. One damaged count breaks both, and that tape needs all 42 roots, not 7. Zero obeys every shift and needs none.

## Limits

- Searching for a law and admitting it are separate from checking it. A search can inspect a whole suffix, and admission replays the held words. Once Stream learns a delay above 64, it still checks all candidates but no longer attempts a dense Hankel proof of higher order when none fits. The library reader retains this proof by default.
- A marked gap cancels phase matching. If no shift fits or several tie, Stream waits for the regular reader. No earlier miss is rescored.
- **Inferred.** Reading the same samples backwards finds the same delays, since $x^q-1$ is its own reverse up to sign, but that is the same evidence again. Only a copy with its own reading noise is a second witness; see [why transformed copies are not independent measurements](../../docs/research/recursive/coupling.md#can-two-averages-replace-the-contrast).
