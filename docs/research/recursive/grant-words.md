# What a grant accumulator writes

The same bit can be an issued unit, a drum hit or a pixel rising one row. At golden slope it can also be a letter of the Fibonacci word. The four interpretations stop agreeing if their start phases or represented slopes differ. The three-letter plastic case gives a stronger warning: even matching the limiting proportions does not specify a word.

```sh
cargo run --offline --release --example grant_words -- 32951280097
```

Change the argument to any zero-based `u64` letter index. The [Rust example](../../../examples/grant_words.rs) jumps there without materializing the preceding letters. The three-recipient check uses a separate, explicitly bounded [substitution and window scan](../../../examples/grant_words/plastic.rs).

## Two letters: one accumulator, three readings

Let $Q=2^{64}$, let $P/Q$ be the share, and let $a$ be the raw phase of `Credit`. After $n$ offered units the number granted is $\lfloor(a+nP)/Q\rfloor$. Consecutive differences are bits. Two windows of length $k$ differ in hit count by at most one: subtract the floor at each window's start and only its fractional part remains. On a $3/8$ share, `Credit::EVEN` starts at $Q/2$. One period is `.x.x..x.` (cyclic gaps 2, 3, 3) and its prefix sums trace pixel heights `0,0,1,1,2,2,2,3,3`. These are nearest heights of a line of slope $3/8$, halves up. This is the [existing phase-accumulator proof](../../proofs/credit/grant.md), not three new scheduling rules.

For the [Fibonacci word](https://oeis.org/A003849) use **a different phase**. Set $\alpha=1/\phi^2$ and take letters

$$w_n=\lfloor(n+2)\alpha\rfloor-\lfloor(n+1)\alpha\rfloor,\quad n=0,1,\ldots.$$

The $k$-th one ($k\ge1$) is at $\lfloor k\phi^2\rfloor-1$; the $k$-th zero is at $j=\lfloor k\phi\rfloor-1$, by the same floor difference for $1-\alpha$. Apply `0→01, 1→0`: that zero emits a one at index $j+(k-1)+1=\lfloor k\phi^2\rfloor-1$. These are exactly the old one positions. The word starts with 0 and is fixed by the substitution; iterating from 0 gives `0100101001001010…`. The integer implementation starts at raw phase **$P$**, not `Credit::EVEN`, to reproduce the same intercept convention on its own grid.

### First false letter, not just a discrepancy estimate

Consecutive continued-fraction convergents $F_{60}/F_{62}$ and $F_{61}/F_{63}$ bracket $\alpha$; both have the same floor on multiplication by $Q$. Thus $P=7046029254386353130$ is the exact **floor** of $Q\alpha$. Here it also happens to be the nearest integer: both scaled convergents are strictly below $P+1/2$. The public `Share::of` uses floor, not a nearest-integer rule.

Two cumulative floors at multiplier $k$ differ exactly when an integer divided by $k$ lies **strictly above the smaller slope and at or below the larger**. Start with neighboring fractions $l/b,r/d$ bracketing both slopes. Test their mediant $(l+r)/(b+d)$; discard the half containing neither slope or stop when the mediant separates them. To compare $m/k$ to $\alpha$ on $[0,1]$, test $m^2+k^2>3mk$; equality is impossible. Compare to $P/Q$ by cross multiplication, retaining equality on the upper side. The mediant step preserves $br-ld=1$. Every fraction strictly between such neighbors has denominator at least $b+d$: its numerator/denominator vector is a positive integer combination of those of the neighbors, since they form a unimodular basis. No discarded interval could contain a separator. Here neither parent equals a slope at the final step. This proves **minimality** without searching billions of outputs.

| Share path | First separating fraction | First different letter, zero-based | Grid / ideal |
| --- | --- | ---: | --- |
| Direct 64-bit floor of the irrational | $12586269025/32951280099$ | **32,951,280,097** | 0 / 1 |
| Smaller binary64 share from `shares(CubicStep::new(2.0, Forward)…scale())`, then `Share::from_fraction` on the tested build | $433494437/1134903170$ | **1,134,903,168** | 1 / 0 |

For the first row the final parent denominators are consecutive Fibonacci numbers 12,586,269,025 and 20,365,011,074. Their sum is the least separating denominator $k$. The first letter affected is $k-2$. In the second row the observed numerator is 7046029254386353152, **22 grid counts higher**; the computation uses that actual numerator rather than promising a transcendental function gives identical final bits on all platforms. The independent check descends Fibonacci blocks $W_j=W_{j-1}W_{j-2}$ to the letters immediately before and at the witness; `Credit::grant(n,…)` skips there in one multiplication. Equality up to there follows from the denominator proof, not prefix sampling. A finite-grid word is periodic, so no grid realizes the infinite irrational word.

### Which clock could have written `001`?

Reset to phase **zero**, not `Credit::EVEN`. If the first $k$ ticks contain $s_k$ hits, their slope satisfies $s_k/k\le\alpha<(s_k+1)/k$. Intersect these bounds with $[0,1)$ for every delivered tick. The result is exact: every slope left in it reproduces every cumulative count, hence every bit. Its lower endpoint is the shortest-period candidate. In lowest terms it has denominator at most the prefix length (or is $0/1$); no rational of that denominator or smaller lies strictly inside, since its own denominator tick would split the interval. A reduced slope $p/q$ has least period $q$: it repeats after $q$ ticks, and any period must contain an integer number of hits at mean $p/q$.

For `001`, the surviving interval is $[1/3,1/2)$. The shortest rhythm uses $1/3$ and starts `00100100`. The earliest-born [surreal](https://en.wikipedia.org/wiki/Surreal_number) in the interval is $3/8$: it is the first dyadic grid point inside, born on day four. Its rhythm starts `00100101`. The first disagreement is tick eight. The *number* $1/3$ is born on day $\omega$, though its *rhythm* repeats in three ticks. Sign-prefix ancestry orders increasingly specific descriptions; a clock state that returns after three ticks cannot strictly extend its sign prefix on every tick.

Tick four is forced to be zero: a second hit would require $\alpha\ge1/2$, the excluded endpoint. Tick five is **not** forced, even though both labels say zero. The slope $2/5$ also gives `0010` and hits on tick five. The [replay](../../../examples/grant_words/prefix.rs) uses the entire interval to make that distinction, not either preferred label.

## Three letters: same proportions, different strings

Write $t=1/\rho$. The original [three plastic rings](ring/refinements.md) have proportions $(t^3,t^4,t^5)$. One substitution with that Perron vector is `A→B, B→CA, C→A`: it maps letter counts $(a,b,c)$ to $(b+c,a,b)$, hence scales that vector by $\rho$ using $\rho^3=\rho+1$. The matrix is primitive (its graph is strongly connected with cycles of lengths 2 and 3); iterating its third power `A→AB, B→BCA, C→CA` from A fixes the initial phase and yields the stated frequencies. This is a specific plastic substitution, not a unique word defined by the constant.

Compare the substitution prefix with `serve` from zero debt on the **represented** proportions: one fixed total $2^{32}$, exclusive ends `[1847521882,3242174889,4294967296]`, ties to the first index. For each letter and width take the largest count minus the smallest over **all** overlapping windows of that width. Compare all widths 1–256 in the first 8,192 letters:

| Source | First 16 letters | Largest measured count gap | Aligned expanding substitution rules consistent with this prefix |
| --- | --- | --- | ---: |
| Largest-debt service | `ABCABACBACABABCA` | 2 (first seen at width 2, A) | 0 |
| Plastic substitution | `ABBCABCACAABBCAC` | 5 (first seen at width 100, B) | 1 |

For the last column each letter maps to a nonempty string of length 1–6, and at least one image expands. Fix the three lengths: the first appearance of each letter forces its image from the corresponding output span. Test every subsequent occurrence against those same strings, including a partial final image. This exhausts the 215 permitted length triples at offset zero. The substitution control recovers its own third power. The service control rejects every such candidate; it does **not** exclude longer rules, shifted starts, or codings over other alphabets. Both tables describe faithful software observations under declared conventions, not a claim that musical usefulness, quasiperiodicity, or general signal detection follows from a cubic.
