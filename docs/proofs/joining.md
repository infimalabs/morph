# Switching an integer forecast is not rolling back a publication

## LOCAL.JOIN.M

**Contract.** Fix one stream, generation and tick. The signed samples use the same unit and arrive oldest first. The unrestricted integer windows have dimensions 3 and 5; [checked joining](../../src/experimental/joining.rs) returns `None` if an output field exceeds `i64`. The [two-tap reader](../../src/experimental/joining/tap.rs) takes availability and direction, not permission to rewrite. Run `cargo run --locked --offline --features experimental --example joining_return` for the detour and all 32 availability masks. These exhaust one interface, not its input errors.

**Matrices and domain.** The following are integer matrices specified by their rows acting on a column (each expression is one row). `P` changes coordinates into a live triple and two discrepancies; `R` changes back, at the **same tick**. The embedding `E` supplies zero discrepancies. For every vector of the appropriate length:

```
S (a,b,c)     = (b,c,a+b)                  Si(a,b,c)     = (c-a,a,b)
L (u,v,a,b,c) = (v,a,b,c,u+c)              Li(u,v,a,b,c) = (c-b,u,v,a,b)
P (u,v,a,b,c) = (a,b,c,b-v-u,c-a-v)
R (a,b,c,h,k) = (a+b-c-h+k,c-a-k,a,b,c)
E (a,b,c)     = R(a,b,c,0,0)
```

Substitution gives `S Si=Si S=I₃`, `L Li=Li L=P R=R P=I₅`. For example, after parking, `v=c-a-k` and `u=b-v-h`; those two equations prove both directions of the chart change without dividing. `L E=E S` has rows `c-a,a,b,c,a+b`, hence `Li E=E Si`. This is an intertwining on the embedded short histories, **not** an equality of the two forward rules on every five-word history. Dropping the discrepancies projects onto the triple: the oldest two basis vectors disappear. The zero long window and `(1,0,0,0,0)` therefore have the same visible triple but next long samples 0 and 1. No function of that triple distinguishes them. The checked maps realize these identities only along paths where all intermediate *returned fields* fit `i64`. A temporary expression need not fit: for `(-1,1,0,MIN,0)`, `b-v` underflows before `b-v-u=MIN` fits; the parked pair is `(MIN,-1)`. The public replay also exercises a fitting window near `MAX` and refuses both a genuine upper overflow and a lower underflow.

**Which return?** The chart after a short detour of length `k` is `R diag(Sᵏ,I₂) P`, whose inverse uses `Siᵏ` in reverse order. An uninterrupted long continuation is instead `Lᵏ` on the original window. On `(2,1,2,2,3)` after 12 ticks the next short, retargeted-long and uninterrupted-long samples are **114, 115, 129**. A private copy can simply be discarded. To undo committed *local state*, retain the parked words and generation/tick, rewind the triple, then restore. A caller with a tagged mismatch must refuse; a falsely matching label or hidden innovation is not authenticated. A consumer who already saw 114 cannot be made not to have seen it. The example appends a compensating 129; after two detours both pairs remain visible. This is not a compensating inverse in the integer lattice.

### What can rotate with the six-step clock?

**The discrepancy class can rotate; no choice of raw windows can represent it through every tick.** Compare the long rule with [the unique exponentially growing quadratic partner that splits every integer window](../math/recurrences/separation.md#which-quadratic-partner-splits-every-plastic-window). Write $F_1=x^3-x-1$ for plastic and $D$ for the determinant of $F_1$ on partner seeds.

Keep $w=(u,v,a,b,c)$, oldest first. Its two plastic discrepancies are $h=b-u-v,\ k=c-v-a$. For a partner $Q=x^2-mx-b_0$ with integer $m$ and $b_0=\pm1$, the sum law $F_1Q$ makes these discrepancies follow $Q$. Thus $(h,k)$ advances to $(k,mk+b_0h)$ and the next word is $a+b+mk+b_0h$.

| Partner | Next word | Partner seeds |
|---|---|---|
| Sixth turn $H=x^2-x+1$ | $u+c$ | $((k-3h)/7,(-h-2k)/7)$ |
| Golden $G=x^2-x-1$ | $u+c+2h$ | $(k-h,h)$ |

Switching from the turn to golden changes the next word by $2h$. If that vanishes, the next difference is $2k$. Modulo any positive integer the futures agree exactly when $2h=2k=0$, since both updates agree on and preserve pairs killed by two. For $(0,0,0,0,1)$ both predict 1, then the turn predicts 1 and golden predicts 3. Over the integers any nonzero discrepancy excites golden growth (the contracting line has irrational slope). **A pure plastic history stays plastic** under either rule. Switching feedback changes the law; no change of coordinates alone can turn a periodic orbit into a growing one.

**What if every nonnegative window must stay nonnegative?** The next word has coefficients
$$(-b_0,\,-m-b_0,\,1-m,\,1+b_0,\,m).$$
Testing the five unit windows is necessary and sufficient. The first coefficient forces $b_0=-1$; the last and middle leave $m=0,1$. Both work: $u+v+a$ and $u+c$ have split indices 5 and 7 respectively by $|D|$. Neither splits every integer window. Conversely golden splits them all but sends $(1,0,0,0,0)$ to a next word of $-1$.

**Can we steer the discrepancies?** With signed words and a fresh choice of feedback at each tick, one pair can reach another exactly when their coordinate gcds agree (take $\gcd(0,0)=0$). So **any given pair can be swapped, but no one word swaps every pair**. For instance, in time order `HGHG` takes $(9,3)$ to $(3,0)$ and `GGGHG` takes that to $(3,9)$.

Use $H,G$ also for the pair updates $(k,k-h),(k,k+h)$, with matrix products acting rightmost first. Every word is unimodular and reduces modulo two to a power of $H$, which cycles the three nonzero pairs. A swap fixes $(1,1)$ and exchanges the other two, so is excluded.

These are the only matrix restrictions. We have $H^{-1}=H^5$, $H^{-1}G$ flips the first sign and $H^3$ flips both. Thus even the inverse of $G$ is a forward word. The product $GHG$ adds twice the first coordinate to the second; $H^{-1}(GHG)H$ subtracts twice the second from the first. Sign changes and repetition give all even row additions.

Rotate any allowed matrix on the left by a power of $H$ to get the identity modulo two. Its first column is primitive with opposite parities. Reduce the larger absolute entry by the nearest even multiple of the other until one vanishes. The remainder is strictly smaller than the divisor: equality would give equal parities. This leaves $(\pm1,0)$; fix the signs and clear the even upper entry. Reversing the reduction realizes the matrix. For a single nonzero pair, divide by its gcd and first rotate to $(1,0)$ modulo two, even if both entries were odd. The same reduction then works; undo the target's reduction to reach it.

This controls the pair, **not** the raw samples. No nonempty word resets every five-word window: on pure plastic both choices advance the same growing law.

**Can the counts stay nonnegative?** From any nonnegative integer window the same gcd test works if we can wait. Before any fixed finite plan, run enough whole turns of six `H` ticks. Each turn preserves the pair and adds a pure plastic window:
$$L^6-I=L^4+L\qquad\text{since }L^5=L^4+I.$$
The addition is nonnegative. Unless the start is zero, some positive word reaches the newest slot under $L$ and persists there, so eventually every slot is positive. Further turns then add at least one everywhere. Every prefix of the plan advances this accumulated addition by plastic alone, so its minimum cannot decrease. Make that minimum large enough to cover the worst deficit in the original signed plan. Zero stays zero.

From $(1,0,0,0,0)$, `GGGGGH` fails immediately. After one turn the fifth `G` still gives $-2$. After two turns the plan appends $13,18,22,28,35,48$ and reaches $(-5,-2)$ without a negative count. This buys safety with time and growth, not a reset, a deadline or a guarantee of fitting `i64`.

**Can one word swap every wrapped pair?** Exactly for odd modulus $M>0$. Play `G` then $(M-1)/2$ copies of `GHG`: the result is $(k,h+Mk)$. At even modulus the obstruction modulo two survives.

For a **chosen** pair the complete invariant is $\gcd(h,k,M)$. Each tick and its inverse preserve the common divisors with $M$. Reduce integer representatives to $(g,0)$ as above, read that pair as $(g,M)$ and reduce again to $(\gcd(g,M),0)$. The zero pair has invariant $M$; modulo one it is the only pair. Unlike the integer case, even the raw tick permutes a finite set, so some positive power resets all wrapped windows.

**What the seven classes remember.** For the long tick $L$, the turn seeds are integral exactly when the class $\sigma=(k-3h)\bmod7$ vanishes. A tick multiplies $\sigma$ by $-2$, cycling all six nonzero classes. The [product register](../research/recursive/six/parts.md#switching-to-one-product-step) gives the same class and multiplier: $(k-h)\phi+h\phi^2\rho$ has class $(k-h)-2h$. This identifies the classes, not the states. Even class zero can have a turn: $(h,k)=(-2,1)$ comes from seeds $(1,0)$.

**When the samples wrap.** Modulo $M>0$ solve for turn seeds by
$$7r=k-3h,\qquad s=-h-2r.$$
Subtract the turn to get the plastic triple. If $7\nmid M$ the split is unique, even for a window that does not split over the integers: $(0,0,0,0,2)$ looks like zero modulo two. If $7\mid M$ there is no split for $\sigma\ne0$ and exactly seven for $\sigma=0$.

No later wrapped sum breaks that tie. With $d=M/7$, the turn seeded by $(d,-2d)$ has discrepancies $(0,7d)$, both zero modulo $M$ and hence zero forever. Transfer any of its seven multiples from one source to the other without changing the tape.

In this seven-way case, for separately integral sources record $z=(k-3h)\bmod 7M$ **before** wrapping the samples. Its residue modulo $M$ is already known, so this costs one seven-valued digit, necessary by the tie above. Now $r=z/7\bmod M$. No further wide reading is needed: $(h,k)\mapsto(k,k-h)$ sends $z$ to $-2z-7h\bmod 7M$, using only $h\bmod M$.

**Does the raw window return when the two sources do?** Run only the long tick $L$ modulo $7^a$, $a\ge1$. The first common return for all separately integral sources is $\tau=48\cdot7^{a-1}$. Compare just the oldest word then and now: its change recovers the entire class $\sigma$, since
$$
L^\tau w-w\equiv 4\cdot7^{a-1}\sigma(1,-2,4,-8,16)\pmod{7^a}.
$$
Thus exactly the windows admitting a split return at $\tau$. The first return for **all** windows takes seven times as long: 336 ticks modulo seven. These are deadlines for the whole sets, not the period of every member.

Modulo seven, $F_1=(x+2)(x^2-2x+3)$ and $H=(x+2)(x-3)$. A root of the irreducible quadratic has eighth power 3 (its norm), of order six, so the root has order 48. Hence plastic has order 48 and the turn has order six. The shared root matters on the full tape. Put $v(z)=(1,z,z^2,z^3,z^4)$. Only the last entry of $Lv(z)-zv(z)$ can be nonzero: it is $-F_1(z)H(z)$. Differentiate at the double root $z=-2$ to get $Lv'=zv'+v$. Now $\sigma(v')=1$, so every window differs from a split one by $\sigma v'$. Thus $N=L^{48}-I$ kills the split windows but sends $v'$ to $48z^{47}v=4v$. This proves the formula modulo seven and gives $N^2=0$ there.

For the lift, $(I+N)^7\equiv I+7N\bmod49$ since $7\mid N^2$. Each further seventh power gains one digit with the same leading matrix, by the binomial expansion. For the plastic tick $T$ alone, $T^{48}-I$ is divisible by seven but not by 49: modulo 49 the root 12 of $F_1$ has $12^2=-3$ and $12^{48}=22$. The same expansion therefore gives exact order $\tau$ on plastic. Any universal return must be a multiple of $\tau$; the displayed increment adds on each repetition since $N^2\equiv0\bmod7$, so seven repetitions are necessary and sufficient.

**When can we switch to an integral turn?** Waiting on the long rule never clears a nonzero class. Waiting on golden takes **at most seven ticks**. Work modulo seven. If both discrepancies vanish, every tick works. Otherwise the slope $k/h$ (infinity for $h=0$) advances by $z\mapsto1+1/z$:
$$
3\to6\to0\to\infty\to1\to2\to5\to4\to3.
$$
Only slope 3 admits the split. Thus $(1,-1)$ waits seven ticks, while $(-2,1)$ works now and misses the next seven. The opportunity repeats every eight ticks, not the pair: eight golden ticks act by $\left(\begin{smallmatrix}13&21\\21&34\end{smallmatrix}\right)\equiv-I\pmod7$. Switching then changes the feedback on the current window; it does not recover a past turn.

If we can choose either feedback on each tick at equal cost, **five ticks suffice and four need not**. Work backwards from slope 3. Apply both predecessor maps $z\mapsto\pm1/(z-1)$ at each round, keeping only new slopes. The sets at distances zero through five are
$$
\{3\},\quad\{4\},\quad\{2,5\},\quad\{1,6\},\quad\{\infty\},\quad\{0\}.
$$
Choose a tick that moves one set to the left. For $(1,0)$, for example, `GGGHG` in time order takes $0\to\infty\to1\to2\to4\to3$. This minimizes time to an integral split, not the number of feedback changes.

**Keep the correction to recover the measured pair.** Each class has a unique shortest representative $e_\sigma$ for the [invariant square](frame/README.md#frameclock--three-ways-to-read-one-beat) $N(h,k)=h^2-hk+k^2$. Indeed $4N=(2h-k)^2+3k^2$ leaves only zero and $\pm(1,0),\pm(0,1),\pm(1,1)$ at $N\le1$, one per class. Apply the turn-seed formula above to $(h,k)-e_\sigma$. This gives the unique integer pair $(r,s)$ with
$$
(h,k)=(-2r-s,r-3s)+e_\sigma,\qquad N(-2r-s,r-3s)=7N(r,s).
$$
The square identity follows by expansion. Advance $(r,s)$ to $(s,s-r)$ and $\sigma$ to $-2\sigma\bmod7$, then reconstruct by the same formula. This gives exactly $(k,k-h)$: the linear part commutes with the turn, and the turn preserves $N$, so it takes the shortest representative to the next shortest one.

This does **not** tell us which raw sample to rewrite. Starting at zero, increasing $u$ by one or decreasing $b$ by one gives the same pair $(-1,0)$, yet the next long words are 1 and 0 respectively.

**No choice of raw representatives commutes with the tick.** Six shifts give
$$
(L^6-I)w=(A,B,C,A+B,B+C),\qquad
(A,B,C)=(c+v,a+u+c,b+v+u+c).
$$
Every plastic increment occurs: take $(0,A,B,C-A,0)$. But from a plastic start alone the increment on triples is $T^6-I=T(T+2I)$ for $T(a,b,c)=(b,c,a+b)$. Its determinant is 7, so its image is exactly the index-seven kernel of $A+4B+5C\bmod7$ (the row $(1,4,5)$ is a left eigenvector of $T$ with eigenvalue 5 modulo seven). Substitution gives $A+4B+5C\equiv3\sigma\pmod7$. Thus the same class decides whether a plastic start explains the displacement. A commuting choice would make every representative six-periodic, hence its displacement zero and its class zero.

**Can we reconstruct the window from the displacement and the two discrepancies?** Yes, exactly when the congruence above holds. Start with $(0,A,B,C-A,0)$, whose discrepancies are $(C-2A,-A-B)$. Subtract this pair from $(h,k)$. The congruence says precisely that the remainder has class zero, so the turn-seed formula gives integers $(r,s)$. Add $(r,s,s-r,-r,-s)$ to the starting window. This is the only answer: setting $A=B=C=0$ in the displacement equations leaves exactly these turns, and their discrepancies determine their seeds.

Advance the two pieces independently: $(A,B,C)\mapsto(B,C,A+B)$ since $L$ commutes with $L^6-I$ and acts as plastic on the increment, and $(h,k)\mapsto(k,k-h)$. Decoding now gives the next long window. Agreement is not authentication: at zero displacement $(0,1)$ is rejected, but replacing $(0,0)$ by $(-2,1)$ passes and changes the next word from 0 to 1.

[Replay](../../examples/frame_rulers/six_beat.rs): `cargo test --locked --offline --features experimental --example frame_rulers six_beat`.

## LOCAL.JOIN.G

**Encoding, action and readback.** In `Cl(d,0;ℚ)`, `d=3,5`, fix orthonormal grade-one vectors `eᵢ`. Store `v=Σ vᵢeᵢ` on the integer lattice; extract coordinate `i` by scalar part of `eᵢv`. Each matrix above sends `eⱼ` to its column, extending to grade `k` by `v₁∧…∧vₖ ↦ Mv₁∧…∧Mvₖ`. This does not in general preserve the geometric product: `S e₂=e₁+e₃` doubles squared length. It is not a rotor sandwich. Bilinearity gives `read(f,Mv)=(fM)v` for a row covector `f`; when the state coordinates change by an invertible `M`, the *same question* uses `fM⁻¹`, hence `(fM⁻¹)(Mv)=fv`. In particular `R P=I` preserves every old read if the pair is retained; no covector of the triple can be pulled back to the missing oldest-coordinate read. On compatible histories `f L E = f E S`; the explicit row identities in LOCAL.JOIN.M prove this for all covectors, not just for the fixtures.

**Two signed tap rows.** Let five available ports be in order of increasing distance from the target (1 through 5), `tᵢ` their unit dual rows. For a short-rule history `sⱼ=sⱼ₋₂+sⱼ₋₃`, the forward rows are `t₂+t₃` and `t₁+t₅`. The reverse rows on **later** ports are `t₃−t₁` and `t₅−t₄`. To check without a fit, write a consecutive six-tuple as `(a,b,c,a+b,b+c,a+b+c)`: the forward rows both read its last entry and both reverse rows its first. The example's `two_ports` test solves *all ten* two-row systems exactly against the three basis histories; these are the only two-port solutions in either direction. A reader with only the nearest port sees 0 on both the all-zero history and the history from `(1,0,0)` but needs 0 versus 1 in either direction. On such a mask decline, do not wait and pretend a later acquisition was free. Mask declaration, epoch validation, overflow, externally published facts and choice of forecast model are not Clifford operations.

**What the measurements bought.** The Rust source tape is generated independently of the policies; scoring truth is not one of the five ports. Both the public and ordinary decoder see the same bytes under the same reads and no write rights. Among 32 steady masks either direction answers 14 exactly, none incorrectly. Including startup with no frame, the forward and backward abstention counts are 22 and 23. With one unannounced source innovation and one visibly stale frame the forward outcome is 12 correct / 23 refused / 1 wrong; backward is 13 / 24 / 0 on this tape (not immunity to corruption). The first full frame is at tick 5/6 respectively; the first answer is at tick 11 for both under this mask order. A backward reconstruction uses later samples and is not a prediction at the original tick. Each arm publishes 32 × 49 = 1,568 source bytes, retains one 49-byte frame, reads 288 header and 224 payload bytes steady, or 287 and 208 on the disturbed tape. No same-frame rereads, reader-side record writes or unrelated mutations; header is 8-byte epoch + one mask byte, payload five `i64`s. These are wire bytes, not CPU traffic or physical acquisition timings. A parked window uses 24 live bytes and 16 discrepancy bytes plus the example's 16-byte entry tag; the external correction log receives two eight-byte words per detour.

The example's ordinary two-tap decoder ties the public route count on both tapes. One innovation already produces a wrong forward answer: the algebra does not validate truth. Keep the existing checked joining and tap operations as opt-in compositions. For the distinct coarse-band consumer use the address/fiber contract **LOCAL.ADDRESS.M/G**, [stable prefix replay](../../examples/extensible_sensor.rs) and [retained-evidence comparison](../research/recursive/extensible-sensor.md); an address inverse is not temporal undo. Neither consumer establishes a new stable runtime abstraction. For the complementary reciprocal-plastic trace, see [HARM.READ.G](harmonics.md#harmreadg), not a sixth-tick rule added to this reader.

## Try a rule, undo it, then publish one forecast

**A miss is a reason to reconsider the rule. It is not evidence that a longer lookback will pay.** In the switching, noisy cell, the one-transition reader got 4,756 of 6,144 next values right. Looking farther back on ties got five more right. Direct arithmetic and reversible peeks made the *same* forecast at every tick, but cost 34,457 and 40,642 units respectively, against 32,432 for the one-transition reader.

Replay: `cargo run --locked --offline --release --features experimental --example joining_return -- --peek`. The [scorer](../../examples/joining_return/peek.rs) implements the following protocol, fixed before the run. Six cells each use 128 separately seeded synthetic streams of 48 predictions. The five starting words range from −8 to 8. Given `(u,v,a,b,c)`, the hidden source appends `b+c` (golden), `a+b` (short plastic), or `u+c` (long plastic). It holds a randomly chosen rule, changes to another with probability 1/8 per tick, or draws independently each tick. In the shock cells a separate draw adds ±1 with probability 1/8. These rates define the fixtures, not a fitted policy.

Start on short plastic. After a miss, run all three rules on the last **completed** transition and retain those with the smallest absolute error. The one-transition reference stops there. The deeper reader breaks ties with progressively older completed transitions, taking the incumbent if it survives, then golden, short, long in order. Private steps return to their input (the scorer checks both plastic inverses and the golden pair). The direct control reads the same sums without advancing. Only after all policies have committed one value does the source draw the new label. An independent shock cannot be rewound; the paid peek has no special access to it. In particular, if two laws have agreed on every available transition, reading farther into that same record cannot distinguish them.

The bill charges one unit per predicted sum or speculative step, one per inverse, and 16 per wrong publication. Reading the common passive log, comparing errors and retaining it are not priced; this is a tariff for integer steps, not memory cost or measured runtime. Fixed-rule arms pay for their published sums. Last-value pays no sums. The command prints all seven arms’ exact hits, charged work, paired cheaper/tied/dearer counts versus the reference, switches and deepest lookback.

Of the 128 switching tapes with shocks, the reference got at least 75% of forecasts right on **92**; its bill was within 5% of the cheapest runnable policy on **119**. Held and clean-switching tapes were too easy on the accuracy target (at least 124/128); only one independent tape met it. Per-tape hindsight pricing can select different policies after seeing their results; it is not a deployable chooser.

Worst excess over the cheapest **cell total**: one-transition **18.28%**, deep direct **18.85%**, explicit undo **36.52%**; none earns inclusion. With independently redrawn rules and shocks, undo used 30,434 work units for 2,180 hits; fixed long used 6,144 for 2,231 hits. The next independent draw is not in the past. Retain rollback for restoring the state, not for reading a scalar the direct sums already give.

## Forecasting a source that can run backwards: frozen trial

An inverse can be a **candidate next law**, rather than a way to undo a trial. Let `(u,v,a,b,c)` be the last five received words, oldest first. Forward golden, short plastic and long plastic predict `b+c`, `a+b` and `u+c`. For reverse traversal, read the suffix in reverse order and take the first component of the ordinary inverse: `(c,b) → (b−c,c)`; `short_prev([c,b,a])[0] = a−c`; `long_prev([c,b,a,v,u])[0] = u−v`. No future sample or direction tag enters these differences. A reciprocal characteristic root describes reversal of a **fixed** recurrence, not the chance its driver is about to switch. Pulling a predicate back through a known command schedule is a third use of “inverse.”

The protocol, fixed before scoring, uses 128 independently seeded streams per cell, five uniform initial words in −8..8, and 48 one-word decisions. Four hidden sources: forward only; reverse only; both directions with a direction flip probability of 1/8 per tick; independently redrawn family and direction each tick. In the first three, the initial family is uniform and changes to a different family with probability 1/8 per tick. The flipping source starts in a uniformly drawn direction. Cross all four sources with no shocks and independent ±1 shocks at probability 1/8. Generate the next word only after commitments. No source ID, innovation label or direction bit is published.

- Six fixed laws; forward-only, reverse-only, and full banks. All adaptive arms initially choose short forward (short reverse if forward is unavailable). After a miss, select the smallest absolute error on the last *completed* transition; ties keep the incumbent, then forward golden/short/long before reverse golden/short/long. Compare evaluating the real forward/inverse map with evaluating its scalar sum/difference: forecasts must match before every reveal.
- A staged bank first tries the three laws in the incumbent direction, opening the other three only if none explains the last word exactly. A two-miss bank requires two consecutive prediction failures before consulting all six. Both use the same prices; report the number of consultations of the opposite direction for the staged arm.
- Bill one per candidate map application or sum/difference (including the committed prediction), one per policy switch, and 16 per wrong word. No external probe or charge for looking up already published words. Report switches that turn a would-be correct prediction into a wrong one separately from beneficial switches; no arm can know those labels when choosing.
- The predeclared reference is the ordinary full-bank scalar chooser. Per tape, score ≥75% exact predictions; separately score ≤5% above the cheapest runnable bill on the same tape. Aim for 50–75% reference success; flag >90% and reject a ceiling as evidence for inclusion. Print every cell, cheapest eligible mean and each arm’s worst cell gap. Apply ≤5 / ≤10 / ≤20 / >20% bands only to the modeled bill. No deployed trigger, extra library API or biological or physical direction inferred.

### What the opposite direction bought

Replay `cargo run --locked --offline --release --features experimental --example joining_return -- --inverse`. The [implementation](../../examples/joining_return/inverse.rs) tests forecasts before revealing the source's step. In the clean direction-flipping cell the staged bank got **4,594/6,144** right against **2,674** for forward-only, and cut the total bill from **73,623 to 39,423**. Ordinary signed lags got six more right by considering all six laws after every miss, but billed 41,439. The staged bank opened the opposite direction 801 times; of 1,519 switches, 1,040 corrected an otherwise wrong forecast and 118 spoiled an otherwise correct one. The other switches did not change exact-hit status. None of these counterfactual labels was available at the switch.

In that cell, **74/128** full-bank tapes met the 75% accuracy target and **65/128** billed within 5% of the cheapest runnable policy. Clean single-direction tapes were too easy (at least 124/128 on accuracy); neither target was met on any independent tape. The cheapest independent/shock bill was 86,096 (fixed reverse golden), versus 115,117 for staging.

Across all cells, staged, full and two-miss worst excesses were **33.71%, 40.98%, 52.14%**: research only. Each fixed preset and single-direction bank also exceeded 20% in its worst cell. Full maps and direct signed lags matched every decision and bill, not necessarily elapsed time.

Why stage the inverse? A miss that **none of the current direction's laws can explain** is evidence worth checking on a persistent, switching source. In clean forward-only streams the staged arm never opened the reverse bank. In forward streams with shocks, it opened 715 times although the source never reversed. In independent streams even perfect knowledge of yesterday's direction does not predict tomorrow's independent draw. The experiment supports making the inverse *available under these conditions*, not always paying for it or inferring a physical reversal from a residual.

## A delayed pulse does not identify the update

The shift $u_i(t)=f(t-i)$ also satisfies $u_i(t+1)=u_{i-1}(t)+u_{i+1}(t)-u_i(t-1)$: the last two terms cancel. With matching initial data and no returning reflection, both deliver $f(t-8)$ at hop eight.
