# When does the number matter?

The golden turn keeps a circular spacing promise for 24,157,817 points. Put the **same turn** through a tree of 64 equal tasks and it is not even the best of the five stations. Conversely, binary search with answer costs 1 and 2 actually specifies the golden fraction. That still does not distinguish it from 5/8 on a million-candidate worst-case bill.

From the checkout root, run `sh examples/stations/sweep.sh`. For one row use, for example, `cargo run --offline --release --example forget -- --stations`. The runner calls the original Rust examples, not a fitted model. No downloads, new kernel operations or random seeds. The comparison is a **substitution at a fixed workload**, not a competition between unrelated units.

## Measurements

Each row below changes one number, $x\in(0,1]$. G, P, SG and SS are the reciprocals of the positive growth factors golden, plastic, supergolden and supersilver; unity is the fifth station. For the rotations the input is the actual 64-bit step: an exact dyadic when representable, otherwise the nearest odd grid point. Unity is a full turn (zero modulo one), **not** `u64::MAX`. The other probes use the corresponding binary64 fraction. The [grid](../../../examples/stations/grid.rs) gives the words so the experiment does not depend on evaluating a root in the last bit.

| $x$ | Gap horizon ↑ | Retry gap ↑ | Tree lag ↓ | Forget factor ↓ | Binary: file; million ↓ | Ternary excess ↓ | Spawn tick ↓ | Stake growth ↑ | Pace halfway | Throttle settle ↓ | Shell error ↓ |
|---|---:|---:|---:|---:|---|---|---:|---:|---|---:|---:|
| G | 24157817 | 2 | 3.609 | 1.3713 | 13/15;30/84/45 | 0/1;1/2 | 12 | .091632 | 38/59 | 45 | 22.989 |
| P | 1 | 1 | 3.141 | 1.8800 | 13/24;49/51/50 | 2/1;3/3 | 13 | .130748 | 42/54 | 84 | 9.305 |
| SG | 3 | 3 | 6.125 | 1.5000 | 14/17;36/66/38 | 2/1;3/2 | 11 | .119780 | 40/57 | 57 | 16.560 |
| SS | 2 | 1 | 2.859 | 1.5049 | 16/22;46/174/69 | 1/1;0/1 | 18 | −.051101 | 33/66 | 30 | 39.453 |
| 1 | 1 | 0 | 1562.500 | tie | 222/846;1000000/1999999/1000001 | 3/2;7/5 | 33 | −∞ | 48/48 | never | 15.208 |
| 1/2 | 2 | 0 | 1562.500 | tie | 16/19;39/138/58 | 1/1;1/1 | 15 | 0 | 35/64 | 33 | 34.792 |
| 3/5 | 5 | 0 | 1562.500 | 15.0588 | 14/16;31/93/46 | 0/1;1/2 | 12 | .080955 | 38/60 | 42 | 24.792 |
| 8/13 | 5 | 0 | 1562.500 | 8.3252 | 15/15;30/84/45 | 0/1;1/2 | 12 | .090138 | 38/59 | 45 | 23.254 |
| 5/8 | 3 | 0 | 1562.500 | tie | 13/15;30/81/43 | 0/1;1/2 | 12 | .095437 | 39/59 | 45 | 22.292 |
| 3/4 | 1 | 0 | 1562.500 | tie | 14/22;47/51/48 | 2/1;3/3 | 12 | .130812 | 42/55 | 81 | 9.792 |
| $1/\sqrt{2}$ | 7 | 3 | 3.297 | 1.3600 | 15/19;40/59/41 | 2/1;3/2 | 11 | .126230 | 41/56 | 69 | 14.082 |
| $1/\sqrt{3}$ | 2 | 2 | 3.141 | 1.4112 | 13/16;33/99/49 | 1/1;1/2 | 13 | .065865 | 37/61 | 39 | 27.057 |
| 1/Lehmer | 1 | 3 | 6.062 | 2.1203 | 18/37;81/85/82 | 2/2;6/3 | 18 | .096870 | 44/52 | 141 | .221 |

**How to read the columns:**

- **Gap horizon** counts all points starting at zero up to (but not including) the first prefix with widest/narrowest circular gap ≥ 2.6181, or a repeated point. Doubling back to earlier good ratios does not extend that prefix. **Retry** counts whole empty distance in slot coordinates (difference of neighbouring slot indices, zero on collision), not circular distance: same tickets `0..16`, 64 slots. **Tree** counts the most turns any leaf is behind its entitlement after any of 100,000 grants; six equal binary forks, first turn indexed 1. A skipped leaf is owed 100000/64 = 1562.5. A full-period odd word can still miss that leaf over this horizon.
- **Forget** retains 32 checkpoints at tick 1024. Minimize the largest ratio of the age returned to the age requested, with requests for ages 1 through 1024 and the origin pinned. `tie` means no threshold on `age × position` can return exactly 32; the code does not break a tie by silently giving the arm another policy. It is a snapshot calibration, not an online memory bound.
- **Binary** uses nearest whole ends with the cheap share $x^a$, clipped to a proper cut. Before the semicolon: cost finding the boundary at line 221 of 846 (the retained `quaternion` case, replayed by index), then worst cost over all 846 placements, costs 1:2. After it: worst cost at one million candidates for 1:2, 2:3 and 1:3 respectively. Here *every* arm, including 1/2, uses the same represented-product ties-to-even rule. The original file comparison's separate `halving` rule uses ceiling on odd sizes and pays 17 on the planted line; the matched half pays 16. Both have worst cost 19 there.
- **Ternary** uses cumulative ends of weights $x^{c_i}$, normalized for every trial, and the exact capacity recurrence as reference. Each pair is the maximum extra worst-case cost over sizes through 81, first allowing empty answers, then requiring three nonempty answers (only odd sizes are feasible). The pairs use costs 2:2:3 and 1:1:3. **Spawn** gives $1-x$ of the quota to the child (rounded and clamped) and runs the actual local pool until all 32 are ready: parent busy one tick, child warm three.
- **Stake** is expected log growth per reinvestment at actual success probability 3/4 and stake $x$. **Pace** reports sizes at tick 6 of the 12-tick 16→80 ramp with survival powers $x$ and $1/x$; every run checks it lands at 80. **Throttle** changes the log step to $-\log(x)/16$ while keeping the physical bounds 16 and 128, 240 ticks, the same noisy positive plant, delay two and the same wait-for-effect policy. Settling counts ticks after the disturbance until the final stay within 5% (at least 20 ticks). Unity cannot move. **Shell** is the absolute error in percentage points between the asymptotic prediction $1-x$ and the measured fraction $905/5951$ at radius 30 of the *same* mirror tiling. Changing the prediction does not change the tiling.

### A tuning choice, or a different question?

The same substitution has two meanings. On a fixed set of tickets, changing the rotation gives another policy for the **same** job. Changing the size of a sensor disturbance, or the dimension in an angular probability law, changes the **question**. A larger detection probability in the latter experiment does not make a better detector.

| $x$ | Unused ticket pairs ↓ | Router failures ↓ | Angle alarm probability | Rounded-mean mismatches: base / cut | Cap probability |
|---|---:|---:|---:|---|---:|
| G | 295 | 13379.8 | .9969 | 53 / 44 | .38027 |
| P | 59 | 13415.6 | .6502 | 44 / 31 | .42740 |
| SG | 182 | 13349.4 | .9397 | 48 / 34 | .40320 |
| SS | 47 | 13381.0 | 1.0000 | 52 / 41 | .31251 |
| 1 | 511 | 36013.0 | .0091 | 49 / empty | .50000 |
| 1/2 | 510 | 34146.6 | 1.0000 | 43 / 49 | .33333 |
| 3/5 | 471 | 24949.8 | .9990 | 51 / 44 | .37355 |
| 8/13 | 407 | 17017.0 | .9973 | 53 / 44 | .37930 |
| 5/8 | 504 | 19623.8 | .9953 | 53 / 44 | .38284 |
| 3/4 | 508 | 30216.4 | .6771 | 44 / 31 | .42582 |
| $1/\sqrt2$ | 79 | 13392.0 | .8721 | 50 / 34 | .41165 |
| $1/\sqrt3$ | 230 | 13437.6 | .9998 | 46 / 44 | .36489 |
| 1/Lehmer | 307 | 13552.0 | .1742 | 37 / 60 | .45703 |

- [Tickets](ticket.md): 512 consecutive tickets starting at zero, 64 high-bit slots and 8 low-bit shards. Count unvisited **pairs**, not missing shards. Any odd word balances shard counts in every eight-ticket window; that proof does not bound empty pairs. SS misses 47, versus the native G's 295. The striped grid misses none.
- [Router](../coordination/learned-router.md): mean failures per 60,000 jobs over seeds 1 through 5, with the same per-job shock, availability and failure rates. The new choice feeds back into subsequent weights; the shares are not held fixed. The G mean rounds to the original 13,380. SG has the fewest on this grid, 30.4 fewer than G on average; this paired sample does not establish a population ordering.
- [Drift](../handbook/readings.md): multiply the **true** odds by $1/x$, leave the claimed share at 1%, and apply the unchanged angle alarm to one look of 10,000 draws. The plastic step reproduces .6502; unity leaves the null unchanged at .0091. These are rounded binomial probabilities from the original truncated sum: `1.0000` does not certify certainty.
- [Recoupling](integer-recoupling.md): vary the base $t$ of the three weights $(t^3,t^4,t^5)$ with the last cut fixed at G; then vary the last cut with the base fixed at P. Normalize at 64 bytes every time. Out of 134 complete text frames, count those whose two **rounded** means disagree. Both native settings give 39. All positive-width trials also check the **exact** local rotations against direct sums in every tree. A final cut of one empties the fourth cell; the four-positive-mass theorem no longer applies.
- [Dimension](dimension-dial.md): one oriented cap of half-angle 60° at $d=1/x$. G and P reproduce the original scalar cap probabilities to displayed precision; at $d=2$ the covered arc gives exactly $120/360=1/3$. At $d=1$ there are two equally likely directions and the cap contains one: the discrete answer is $1/2$, not an evaluation of the singular density. A noninteger $d$ names a continued probability law, not observed points in a physical fractional dimension.

## What to keep

| Verdict | Experiment and reason |
|---|---|
| **Proved unique for a stated objective** | **Binary and ternary search, real information per cost.** The discount solves $\sum_i x^{c_i}=1$; equal per-cost gains force $p_i=x^{c_i}$. The [binary information bound](cost-cut.md#the-limiting-share) has equality only at that share. The [ternary rounding proof](three-answers.md#does-the-binary-half-unit-argument-survive) gives the stronger all-size integer result for the two named cost triples *with empty answers allowed*, not uniqueness on each finite input. **Shell growth, asymptotic law:** the [growth series](../phase/shell/growth.md#what-remains-after-the-leading-power) fixes the pole at reciprocal Lehmer. No cubic station is an alternative rate for that tiling. **Stake:** [log-growth gap](stake.md) is the relative entropy of the true probabilities against the stakes: only 3/4 maximizes this objective, not P (.130748 vs .130812). |
| **Best on this grid, not proved unique** | **Turn gaps:** G wins the 2.6181 horizon. Reflection gives the same gaps, and changing the score to the worst ratio over the entire period favours the golden word minus 144 over the golden word; see the [exact prefix proof](../../proofs/turn.md#exact-circular-spacing-for-every-prefix). **Throttle:** SS settles in 30 vs the native half's 33 and G's 45. This is one plant and one settling criterion, not a universal gain. **Shell at radius 30:** reciprocal Lehmer has .221 points of error vs 9.305 for P. The exact asymptotic law need not fit a finite layer best: choosing $x=1-905/5951$ *after seeing this radius* gives zero error there. |
| **One of several equally good on this grid** | **Binary finite bill:** at 1:2, G, 8/13 and 5/8 all cost 30 at a million; at 2:3 P and 3/4 both cost 51. At 1:3 SG alone reaches 38 on this grid. **Ternary:** 3/5, 8/13 and 5/8 match G's 0/1 peak excess at 2:2:3. Requiring three answers costs G an extra unit at size 17. **Spawn:** SG and $1/\sqrt2$ both attain the [capacity lower bound](spawn.md) of 11 ticks; half needs 15. Integer widths erase distinctions between nearby fractions on some sizes. |
| **Irrelevant to the guarantee** | **Pace:** the endpoint comes from [transport at time one](pace.md), not a station. G and 8/13 even produce the same observed halfway pair 38/59; unity gives 48/48. **Conservation** in the throttle and spawn examples is checked independently of which notch settles first or which worker finishes last. |
| **Worse on this grid** | **Retry:** G's gap of 2 loses to SG and $1/\sqrt2$ at 3; with advance knowledge of the count, [even spacing](retry-slots.md) gives 4. **Tree:** G's lag 3.609 loses to SS at 2.859. The [service guarantees](turns.md) are for accounting policies, not a consequence of using a rotation. **Forgetting:** G's 1.3713 loses to $1/\sqrt2$ at 1.3600. Its [fixed-dial coverage proof](forget.md) is not a claim of minimum storage or best snapshot coverage. |
| **Worse on this grid** | G leaves 295 ticket pairs empty versus SS's 47, and yields 13,379.8 router failures versus SG's 13,349.4. These are different objectives: SS does not win the routing comparison. |
| **Irrelevant to the guarantee** | Integer recoupling is reversible for every positive set of masses, even though the rounded control changes. Replacing G's last cut with 3/5, 8/13 or 5/8 gives the same 39 mismatches here. Drift magnitude and dimension specify input laws, not optimal controls; their probabilities change, but neither calculation needs a station. |

A named number in a workload is not always an interchangeable tuning knob. The [packet](clock/packet.md) and the size ladders count recursively specified integer words or classes; their growth factors are *outputs* of the integer costs. Substituting a floating constant while holding the alphabet or ladder fixed changes no count. The [Fibonacci-word comparison](grant-words.md) and the [modular station traces](../phase/station-primes.md) are identity checks against named integer sequences or polynomials, not optimizations over scalar dials. Likewise a Salem conjugate's [port address](../phase/salem/exchange.md) is an angle, not the real reciprocal Lehmer used in the shell column. Do not transfer the shell result to that scheduler: cyclic order reaches 16 ports in 16 contacts, the measured conjugate takes 38.

The menu's relay and grant-address recipes reuse the packet alphabet; they do not set another real-valued growth rate. The closing night shift composes the spawn rule, the 1:2 search and the packet. Its child share is $x^3=1-x$ **at the supergolden root only**; the spawn sweep substitutes in $1-x$, not in the entire night shift. Its golden ticket hash provides fixed job outcomes, just as the SplitMix increment in seeded examples provides a fixed sequence of draws. Substituting those too would change the workload and confound a policy comparison.
