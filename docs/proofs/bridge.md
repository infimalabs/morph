# Separate a change in the reading from a change of reader

`experimental::bridge::separate` answers a bookkeeping question, not a causal one: **how much would the reading have changed had I held one ruler fixed?** The ordinary implementation uses two subtractions. Its inputs have to refer to the right state and reader versions, in the same units. It neither moves an instrument nor grants authority to act.

## BRIDGE.SPLIT — one extra corner, two possible conventions

Write `a=f₀(x₀)` and `b=f₁(x₁)` for the measured endpoints. For **reader first**, keep `c=f₁(x₀)`, what the *new* ruler reads on the *old* state. For **state first**, keep `d=f₀(x₁)`. Either sufficient triple determines two signed contributions in the original output unit:

| Convention | Change attributed to state | Change attributed to reader |
|---|---:|---:|
| Reader first | b−c | c−a |
| State first | d−a | b−d |

Both rows telescope to b−a. Conversely, from a,b and either contribution one recovers the requested corner, e.g. c=b−state. So this is precisely the missing scalar, not recovery of the old state vector. For linear covectors r₀,r₁ on a common vector space, the difference between the two state allocations is `(r₁−r₀)(x₁−x₀)`. It appears with the opposite sign in the reader allocations. For nonlinear readers the same subtraction of four evaluations holds; the bilinear expression on the raw state generally does not.

**Sharp ambiguity.** Read x then y on a two-coordinate state. The old state can be (1,0) or (1,1); the new one is (1,1) in either history. Both endpoint readings are 1. Reader-first contributions `(state, reader)` are (+1,−1) and (0,0) respectively. A stored label on the endpoints does not create the missing old y. If either version was held fixed, the intermediate corner is an endpoint and no extra reading is needed. If the old state itself was versioned and retained, evaluate the new reader on it. By the [attainable-reading criterion](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/acquisition.md#sensefiberm), a summary of the old state suffices only if it fixes what the new reader would read there. Otherwise acquire and retain the cross-reading while the old state is available, or abstain. A guessed value, a current reading after history changed, or a reading from a different unit cannot stand in.

## BRIDGE.PAIR — why a passive frame change contributes nothing

Use grade-one states and readers in the Euclidean Clifford algebra Cl(2,0) over Q with basis e₁,e₂, eᵢ²=1, e₁e₂=−e₂e₁. States have state units; reciprocal reader coefficients have output units per state unit. The full product of a reader (u,v) and a state (x,y) has scalar and bivector parts `(xu+yv, xv−yu)`. The scalar part is the covector reading, **not** the bivector. For new frame columns b₁=(a,b), b₂=(c,d), their oriented area is J=ad−bc; take reciprocal columns b¹=(d,−c)/J, b²=(−b,a)/J. The four scalar products give bⁱ·bⱼ=δⁱⱼ. Thus embedding coefficients as X′=Σxʲbⱼ and R′=Σrᵢbⁱ gives ⟨R′X′⟩₀=Σrᵢxⁱ. This proves that simultaneous state and reader transport preserves **each** corner, hence also its differences. In matrix language it is `(B⁻ᵀr)ᵀ(Bx)=rᵀx`. Transporting just one side need not preserve it. At J=0 the columns coincide in a line, so a nonzero coordinate difference is invisible and a reciprocal frame cannot exist. `chart` returns `None`; this proof does not invert a degenerate PGA metric.

For arbitrary nonlinear f₀,f₁ there is also a literal comparison space: lift x to the grade-one vector `(f₀(x),f₁(x))` and use the two coordinate readers. The scalar products recover the nonlinear observations by definition, so the difference diagram commutes. This embedding requires the very evaluations being priced; it is not a trick for acquiring them. On FRAME.BALL's two dyadic cuts at disk fractions 3/4 and 15/16, switch from skin to bulk. Of the same +31/64 total, the state contributes +7/64 holding bulk fixed but +16/64 holding skin fixed. Neither attribution is a physical displacement or flux.

## BRIDGE.TAGS — representability, evidence and cost

`Reading` supplies `(state version, reader version, unit, signed i64 ticks)` within a caller-owned namespace. A reader tag identifies the calibrated map; a state tag identifies its inputs. A wrong state or reader gives `WrongCorner`, a wrong unit gives `DifferentUnits`, and contradictory values at the same tagged corner give `Inconsistent`. None of these checks authenticates the reading or supplies a missing corner.

`from_f64_ticks` checks the number it receives: it must be finite and whole, with magnitude strictly below $2^{53}$. Both signs of $2^{53}-1$ are accepted. Both signs of $2^{53}$ are refused as `Precision`: rounding an integer of magnitude $2^{53}+1$ to binary64 can give that same number. Valid tags cannot recover a rounded bit. Supply exact integer ticks when available; even then the caller owns calibration and provenance. `separate` widens before subtracting, so the two contributions sum exactly to the observed delta even between `i64::MIN` and `i64::MAX`.

**A switching reader.** Fix the question as “did the newly selected series increase?” and let the reader switch between two series. The raw endpoint difference mixes the switch into the answer; the corrected state term is identical to directly differencing the newly selected series. That equality is algebraic, not evidence that scheduling improved. Under scalar-only access each switch needs one extra old-version observation (or a refusal); a retained pair costs one extra count per snapshot and needs no live probe. No host writes, performance gain, or optimal switching schedule follow.

Run `cargo run --locked --offline --features experimental --example moving_reader` for both histories, a held reader, integer extremes, wrong or missing corners, mixed units, precision refusal, and the changed nonlinear ball reading. BRIDGE is not a new stable GA engine.

## Can both sides keep moving from three readings?

**Yes, if they keep the same plastic law.** Start with state `x = (1,2,5)` and
read its first coordinate. After one state tick and one reader tick the score
is back at 1. Which way did the state move the score?

| Order | Score along the path | State contribution | Reader contribution |
|---|---|---:|---:|
| Reader first | 1 → 4 → 1 | −3 | +3 |
| State first | 1 → 2 → 1 | +1 | −1 |

The endpoints alone cannot even tell us the sign. These are two schedules,
not two estimates of the same intermediate reading.

The caller chooses the [plastic step](https://github.com/infimalabs/morph/blob/HEAD/src/experimental/frame.rs)
`T(a,b,c) = (b,c,a+b)` for the state and carries the reader `f` by the inverse
transpose. After `n` state ticks and `m` reader ticks the score is
`fᵀ T^(n−m) x`. Only the difference counts. Keep the two cross-readings
around the current score, **(reader first, now, state first)**. Here that is
`(4,1,2)`. It is itself a plastic state:

- State tick: move the window by `Plastic.vector`, reading the middle slot.
- Reader tick: move it by `Plastic.undo_vector`, again reading the middle.
- Both together: leave it alone, unless the intermediate reading matters.

Indeed `T³ = I + T`, so every three consecutive scores `(a,b,c)` shift to
`(b,c,a+b)` or back to `(c−a,a,b)`. This works at every signed lag. The
endpoints do not supply the two cross-readings: evaluate them before dropping
the pair or acquire them separately. No slot is redundant for arbitrary
inputs: reading the middle coordinate of any `x` gives precisely `x` as its
window. For example `(1,2,0)` under the original first-coordinate reader
still scores 1 then 2 on a state tick, but a reader tick gives −1 instead of 4.

**Can we change the state step?** A linear step `B` gives a predictable next
score for every pair from that window exactly when `BT = TB`. Necessity:
`(x,f)` and `(Tx,T⁻ᵀf)` have identical windows, so `fᵀBx` must equal
`fᵀT⁻¹BTx` for all pairs. Sufficiency: if `B` commutes, the window of
`(Bx,f)` is `B` applied to the saved window. To see this, write the window
as `(f₀T⁻¹ + f₁I + f₂T)x`, using zero-based coordinates. Padded golden
`(a,b,c) → (b,a+b,−c)` fails: the original pair scores **2**, but taking
`(4,1,2)` itself with the middle reader scores **5**.

If those are the only two candidate histories, the attainable scores are
`{2,5}`. Both meet `score ≥ 2`; only one meets `score ≥ 5`. Their closed
bound `[2,5]` overlaps `[3,4]`, yet neither score lies there. This is not a
half-open ownership cell: **both** extremes are possible. For other candidate
histories the two examples prove ambiguity, not bounds.

This saves scores, not the underlying coordinates or their overflow status.
The identity is over the integers; `FrameStep` checks its own `i64` outputs.
For example, `(MAX,1,0)` with the first reader has window `(−MAX,MAX,1)`.
The window can advance but the state would need `MAX+1`. Move both back
one tick: the window is unchanged and now the state can advance.
The [moving reader example](https://github.com/infimalabs/morph/blob/HEAD/examples/moving_reader.rs) above prints
both paths and the switch. Replay the independent clocks with
`cargo test --locked --offline --features experimental --example moving_reader plastic_window`.

### When can two checked ticks become one endpoint calculation?

For a word of integer linear steps $A_1,\ldots,A_n$, let
$P_j=A_j\cdots A_1$, with $P_0=I$. If each native step accepts exactly
when its outputs fit the native coordinate box $B$, the word can run
from precisely $D=\bigcap_{j=0}^n P_j^{-1}(B)$. Here the superscript
means inverse image: at each successful tick the native result equals
the exact prefix, so the first prefix outside the box is the first
refusal. If word $U$ is followed by word $V$, the combined domain is
$D_U\cap P_U^{-1}(D_V)$, where $P_U$ is the endpoint map of $U$.

For two padded golden ticks the exact vector endpoint is
$(a+b,a+2b,c)$; its paired reader ends at $(2x-y,y-x,z)$.
The first planar updates $a+b$ and $y-x$ already occur at the
endpoint, but the first negations $-c,-z$ do not. Thus a fitting
endpoint certifies two native ticks exactly when the vector spare, and the
reader spare when present, are not `i64::MIN`. Either minimum fits at
the endpoint yet refuses on the first tick. The adjacent `MIN+1`
fits at both prefixes when the planar coordinates fit too.

A caller asking only for the exact terminal value can use the powered
map, with enough arithmetic width. A caller asking whether the native
word completed needs the prefix checks; a caller reading marked slots
also needs the corresponding successful prefix. For example, the spare
pair $(3,6)$ reads $(-3,-6)$ on the first tick and $(3,6)$ again
on the second. A refusal is a native observation, not a failure of the
integer identity. Replay the vector and pair controls with
`cargo test --locked --offline -p morph --features experimental padded_golden_two_ticks`.

**Can one run measure both corners?** Not in the same first tick. If the
only operation is to advance one side, take state, reader, reader, state.
The relative lags are `0, 1, 0, −1, 0` and the scores `1, 2, 1, 4, 1`.
Four moves are shortest to visit both neighbours and return to lag zero.
Each side advanced twice. The later 4 is the same **value** under the
declared law, not a measurement with the original version tags.

**Can two scores suffice?** For the turning part, yes. In consecutive
relative ticks let `sⱼ` be the score and keep `dⱼ = sⱼ₊₁ − ρsⱼ`. Factoring
the [plastic cubic](https://github.com/infimalabs/morph/blob/HEAD/docs/math/plastic/modes.md#the-step-as-a-screw-about-the-growth-pole)
gives `dⱼ₊₂ = −ρdⱼ₊₁ − dⱼ/ρ`. Adding any `hρʲ` to the real score history
leaves every residual unchanged. Keep one original score too to recover
that growth component. This is not a two-integer shortcut: exact residuals
of integer scores use irrational coefficients.

### Does a returning display mean the clocks met?

**After seven one-sided ticks, no.** The plastic window `(4,1,2)` becomes
`(10,15,18)` after seven state ticks. Both display `010` at one bit per
word. Yet a meeting at event seven is impossible if only one side moves:
after `N` events the possible lags `n−m = 2n−N` are precisely
`−N, −N+2, …, N`. The alternating bit belongs to the schedule, not the
score. If the lag is known, the cheapest repair in unit ticks is to advance
the trailing side by its magnitude. Count a joint tick as one event and
the bit need not flip.

This holds for **all nine [dial clocks](https://github.com/infimalabs/morph/blob/HEAD/src/experimental/rank/clock.rs)**
and their inverses. Install `A` on the state and `A⁻ᵀ` on the reader:
`fᵀ A^(n−m) x` still depends only on lag. The three scores follow the
chosen cubic, not necessarily the plastic cubic. Use `undo` for a tick
back in the same word order. With different laws `A,B` the score becomes
`fᵀ B^(−m) Aⁿ x`; even `n=m=1` preserves it for **every** pair only if
`A=B`. For instance, step `(0,1,0)` at forward charge 1 and carry the
first-coordinate reader for forward charge 2. It now reads `−1`, not 0.

**Can the display itself tell odd from even without an event count?**
One exact score can already tie: the first-coordinate reader on `(1,1,0)`
reads 1 both before and after a state tick. Compare the full window
with a known starting window. Parity is recoverable from phase exactly
when the period is even (or the orbit never repeats). At one bit every
period is odd: 7 for odd charge on a nonzero window, 1 or 3 for even
charge by cyclic permutation. At two bits with at least one odd word:

- Charges `±1` have [period 14](https://github.com/infimalabs/morph/blob/HEAD/docs/math/plastic/counters.md#reading-gain-and-lag-on-a-wrapping-clock).
  That restores parity, not synchrony: at event 14 lags 0 and 14 still agree.
- At `±2`, `A³ = I + 2U` modulo 4 with `U` invertible (up to sign, `A`
  or `A²`). Three steps therefore change the window and six restore it.
  Every period is even. Inverting a permutation leaves its periods alone.
- Unity still rotates three slots. A zero window never reveals a lag
  under any law. For common factors of two, count only the bits left
  after dividing them out.

Replay `cargo test --locked --offline --features experimental --example moving_reader wrapped_window`
and `cargo test --locked --offline --features experimental --example frame_rulers relative_lag`.

### Which clock should move now?

**To get within seven ticks, move the reader once. For an exact meeting,
measure first.** Start together at `(4,1,2)`. After eight one-sided
events the two low bits of each word show `(3,2,1)`. There are two
possibilities. The last column shows the same window divided by its last
word modulo 8, so an unknown odd multiplier cancels.

| State ticks | Reader ticks | Lag | Exact window | Three bits, normalized |
|---:|---:|---:|---|---|
| 1 | 7 | −6 | `(−5,6,−3)` | `(7,6,1)` |
| 8 | 0 | +8 | `(15,18,25)` | `(7,2,1)` |

One reader tick leaves `−7` or `+7`. It costs the least to guarantee
absolute lag at most 7, **even though it makes the first case worse**.
No common command gets both closer than 7. Further two-bit reports cannot
help: identical windows stay identical under either tick modulo 4. Instead
buy one bit. In the original first word the bit of weight 4 is clear for
`−6` and set for `+8`. Advance the state six times or the reader eight.
With normalized readings the first word still ties. Ask for that bit of
the **second** word instead; set now means `−6`.
Either correct move returns the score to 1 and the next state tick reads
2. The wrong move leaves the clocks **14 ticks apart**, yet the two-bit
display matches the start. Check the decision, not just that display.
Run `cargo run --locked --offline --features experimental --example moving_reader`
to see both choices.

**Which word should a whole batch sample?** Suppose each clock has two
candidate lags one period apart at `h ≥ 2` bits and its last word is odd.
Look only at the low bits `(a,b,1)`. In the raw view always ask for the
next bit of word one. After normalizing by word three, ask for word one
if `a=b`, word two otherwise. One forecast labels the two answers;
the pattern alone chooses the probe, not the action.

Why this works: with `P = 7·2^(h−1)`, the [period calculation](https://github.com/infimalabs/morph/blob/HEAD/docs/math/plastic/counters.md#reading-gain-and-lag-on-a-wrapping-clock)
gives `T^P = I + 2^h T²` modulo `2^(h+1)`. Thus the next bits that flip
are `T²(a,b,1) = (1,a+b,b+1)` over the binary field. Dividing by the
last word adds `(b+1)(a,b,1)` to this difference. Its second bit is
`a+b`; when that vanishes its first bit is 1.

**The same data is a reading, a clock and a rule for taking the next
reading.** Pack the low bits of 64 clocks into three columns `A,B,C`.
One state tick sends them to `B,C,A XOR B`. So `C` says where the chart
is open now and `A XOR B` says where it will be open next tick. If it
stays open, read word two. If it is about to close, read word one.

```text
second = C & (A ^ B)
first  = C ^ second
later  = (first & X) | (second & Y)
```

Here `X,Y` mark where the finer bit of each normalized word differs
from its forecast at the smaller lag. The masks select one bit per open
clock. A 1 in `later` picks the larger lag; a 0 picks the smaller **only
where `C` is set**. Otherwise no answer. This selection is linear in
`X,Y` for fixed masks; forming the masks from the data is not.

Three word operations select the probes and three combine the differences.
This excludes packing, calibration and acquisition. For one pair of
already known windows just compare them. At one bit the period is odd:
the event count forces candidate lags **two** periods apart. Lags `−7`
and `+7` after seven events still tie at two bits. No word fixes that.

**What if only one normalized word is wired?** Let the state alone
advance while waiting. The low bits cycle through
`001 → 010 → 101 → 011 → 111 → 110 → 100 → 001`.
Using the same difference formula, word one separates the two histories
at `001,011,111`; word two at `101,011`. Count from now to the next
usable pattern. Word one costs at most **two** ticks of waiting, word two
up to **five**. At `011` either works. At `000` this chart never opens.

The example starts at `101`, so word two works now. If only word one is
wired, a state tick brings `011` and lags `−5,+9`. Including that tick,
an exact meeting now costs 6 or 10 ticks instead of 6 or 8. A measurement
that comes in time to distinguish the histories can still come too late
to act.

The [replay](https://github.com/infimalabs/morph/blob/HEAD/examples/moving_reader/repair.rs) uses the existing
[byte phase fit](https://github.com/infimalabs/morph/blob/HEAD/docs/math/plastic/counters.md#reading-gain-and-lag-on-a-wrapping-clock),
packing two-bit words by multiplying by 64. For fixed scale require gain 1
modulo the reported modulus. Intersect the fitted lag class with the
possible lags after `N` events above. Start at the first match at or above
`−N`. If its parity is wrong, advance one period if odd, otherwise reject.
From there take every period if even, every second period if odd, up to
`N`. An empty set contradicts the history. Otherwise only the least and
greatest lags `a,b` matter. To guarantee tolerance `r` in **at most** `B`
ticks choose the integer nearest zero in

```text
[−r−a, r−b] ∩ [−B, B].
```

Positive advances the state; negative advances the reader. Every net move
`k` costs at least `|k|`, attained by moving just one side. An empty
intersection means no guaranteed repair at that price.

**Why can the line keep moving without its scale?** For any invertible
linear step, `T(gw) = g T(w)`. Normalize by any nonzero coordinate over
the reals; when it vanishes switch coordinates, not trajectories. To lift
an arbitrary representative `v` back to the original scale, one conserved
number can suffice. For the plastic clock let `F(w) = det[w,Tw,T²w]`.
Since `det T = 1`, this signed volume is constant along the orbit, but
`F(gv) = g³ F(v)`. Thus `g` is the real cube root of `F(start)/F(v)` when
both volumes are nonzero. On an eigenline both vanish: keep a scale or
lose it. Volume alone does not certify that two points share an orbit.

**The same volume tells us which area survives the change of view.**
Write `w = (u,v,1)`. One plastic tick gives `(v,1,u+v)`. Dividing by
`p = u+v` produces `(v/p,1/p,1)` with absolute area multiplier `1/|p|³`.
At `(1,1)` a patch shrinks locally by a factor of eight. The normalized
volume changes by the same factor. So it is

$$
\frac{du\,dv}{|F(u,v,1)|}
$$

that stays invariant, not ordinary area. At `u+v=0` use the middle
coordinate, already 1. More generally take the determinant of the point
and its two tangent vectors. Any determinant-one step preserves it;
normalizing the point and differentiating divides it by `p³` since extra
terms parallel to the point drop out. The rule thus follows chart changes
and inverse ticks, for each fixed determinant-one cubic with its own `F`.
It holds off `F=0`, not as a universal probability. In particular the
plastic turning plane contains a whole projective line where the density
is singular: three iterates in one plane have zero determinant. The
points still move; the scale calibration fails. For an exact example
on the dial, forward charge 2 negates `(1,−1,1)` and also twice that
vector. Both have volume zero and always show the same projective point.

Modulo a power of two, work at the remaining precision after removing
common factors of two. Only **odd** gains are invertible, so only an odd
coordinate can serve as pivot. The zero window has no line. For a primitive
window the volume is odd and cubing odd residues is bijective. The same
phase fit therefore accepts any odd gain in the projective view without
losing lag information. Fitting the original base **from** the current
representative supplies the multiplier to restore its scale, without
replaying the ticks. Run `cargo test --locked --offline --features experimental --example moving_reader wrapped_correction`.

### Is that the cheapest way to carry the reading?

**Three scores to continue; four, five or six products to start.** Those
numbers answer different questions. A checkpoint whose future scores must
be linear in its slots needs at least three slots: the current, reader-first
and state-first queries can give any triple. The window attains that bound.
It is not a basis for [arbitrary clock switches](https://github.com/infimalabs/morph/blob/HEAD/docs/research/recursive/dimension-dial.md#can-a-moving-reader-restart-from-its-last-reading).

To build the window from the two triples, use the [plastic ring](https://github.com/infimalabs/morph/blob/HEAD/src/ring.rs).
Write `x = (a,b,c)` and use coefficients in ascending powers of `ρ`, where
`ρ³ = 1 + ρ`. One product gives all three scores, in a different order:

```text
(c−a, b, a) × (f₀, f₁, f₂) = (reader first, state first, now).
```

Expand and reduce `ρ³` and `ρ⁴` to check it. The input subtraction and
output permutation are invertible even over the integers. So the cost is
exactly that of cubic multiplication **if** we count products of a linear
form on each input, allowing fixed linear maps before and after. The allowed
coefficients matter:

- **Integers, no divisions: six.** Multiply the three matching coefficients
  and the three matching pair sums. Subtract the diagonal terms from each
  sum product to recover the cross terms. For necessity reduce modulo two.
  The cubic has no root there, hence gives a field. Each of seven nonzero
  left inputs must leave at least three active products to give an invertible
  map on the right. Each left linear form is active at most four times.
  Five forms cover at most 20 of the required 21.
- **Rationals: five.** Recover the degree-four product from its leading
  coefficient and its values at 0, 1, −1 and 2, then reduce. This needs
  divisions even when they come out exact. Four products cannot suffice:
  kill two left forms with one nonzero input. Two remaining products have
  rank at most two, but the cubic has no rational root, so nonzero
  multiplication has rank three.
- **Reals: four.** Evaluation at the real root and one complex root is
  invertible: a real quadratic vanishing at both also vanishes at the
  conjugate. One real product and three for complex multiplication suffice.
  Three would require three independent left forms. On each of their three
  dual basis vectors only one product would survive, yet multiplication has
  rank at most one only on the single real axis of `ℝ × ℂ`.

**Price the trip.** For both possible first moves, three direct dot products
cost nine multiplies and eight additions, counting the two clock steps.
The six-product recipe above uses 18 additions including entry and reduction:
one for `c−a`, twelve for the three cross terms and five to combine them.
It wins on that bill only if a multiply costs more than `10/3` additions.
Either way, each later shift costs one addition or subtraction; reading the
middle costs no arithmetic. If the only route is state then reader, the
last score repeats the first. Two direct dots and one state tick suffice:
six multiplies and five additions. Do not buy an unused third answer.

These are operation counts, not timings or energy measurements. Intermediate
overflow and floating-point cancellation can change which recipe is usable.
The [small replay](https://github.com/infimalabs/morph/blob/HEAD/examples/moving_reader/products.rs) compares all
three with the checked ring and the original readings using the same
`plastic_window` filter.

### What if both legs split again?

Use a directed edge `x = Q − P`. Moving both ends by the same offset
changes nothing. Its reader is a linear rule on displacements, not a
position. Write `W(x,f)` for the three scores and `D = T⁻¹`. Choose
either pair of delays `(2,3)` or `(1,5)` independently on each side.
In both cases `Dᵃ + Dᵇ = I` by the cubic. Split the edge into `Dᵃx`
and `Dᵇx`, joined head to tail, and the reader by the transposed powers.
For every pair of child delays `i,j`:

```text
W(Dⁱx, (Dʲ)ᵀf) = Dⁱ⁺ʲ W(x,f).
```

Thus at any finite depth only the **sum of delays** matters for a
particular meeting. To get the parent back count every meeting, including
repetitions. With `(2,3)` on each side the four delays are `4,5,5,6`.
For `(4,1,2)` above the matching legs alone score `1 + 6 = 7`. The two
crossed legs each score `−3`, bringing the score back to **1**. One can
share the calculation at delay 5, not discard its multiplicity.

This is an exact addition rule, not a shrinking physical mesh. On the
turning plane the eigenvalues of `D` have magnitude `√ρ > 1`. Refining
forever need not produce a limiting location.

## What should a metric cutover retain?

Freeze the old snapshot and window definition (stream, bounds, filter, lateness). Keep the endpoint tags and the new metric's reading on that snapshot: one signed count plus reader, unit, provenance and expiry. Keep the raw old window instead if future readers are unknown. Recompute if the matching raw window still exists; otherwise a missing, stale or mismatched receipt leaves the change unknown.

Old terminal failures and new retries-plus-failures use the same unit but not the same reader. With three old retries, no old failures and two new retries, the dashboard rises \(0\to2\) while the same-metric count falls \(3\to2\).

In a recorded comparison of 727 transitions with 24 imposed switches, raw endpoints signaled nine erroneous increases; cross-readings removed all nine, matching direct same-metric comparison. That is a replay, not a live migration. The [synthetic rehearsal](https://github.com/infimalabs/morph/blob/HEAD/examples/moving_reader/cutover.rs) separately checks comparisons and refusal paths: `cargo test --locked --offline --features experimental --example moving_reader metric_cutover`.
