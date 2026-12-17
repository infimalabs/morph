# Kernel cards

The stable kernel. Each card states one guarantee proved under `docs/proofs/`, its reading in geometric algebra, the kind of arrow it is and what it does to information. The charts H, L, P and E(n) are defined on the [front page][charts].

[charts]: README.md#charts

## CORE.SCALE — A ratio is a step on the log line

- **Arrow**: ratio; keeps; multi-scale.
- **Information**: Keeps. Every step has an exact real inverse. A binary64 sum of logs can lose its lowest bits.
- **Status**: proved over the real numbers; float bound for binary64, where a sum can lose an increment and an exponential can round to zero or infinity.
- **Plain**: Scalars are real. A ratio is a positive factor m with no unit; its coordinate is x = ln m, any finite real. The map m ↦ ln m from the positive reals to the reals turns multiplication into addition: composing two ratios adds their coordinates, the reciprocal negates the coordinate, and a fraction t between 0 and 1 of a step multiplies the coordinate by t. Applying a ratio multiplies a quantity and leaves its unit unchanged. The same step means the same thing at every size, which is the multi-scale mark.
- **GA**: Chart H. The coordinate x embeds as the even versor boost(x) = cosh(x/2) + B sinh(x/2), grades 0 and 2. Because B² = 1, boost(x) boost(y) = boost(x + y). The readout is the factor on the null vector n₋: boost(x) n₋ boost(−x) = eˣ n₋. The square from (ratios, product) through (logs, sum) to (boosts, geometric product) commutes.
- **Compose**: With any other ratio, in either order. With a shift it does not commute (LOCAL.AFFINE). The inverse is `inverse`. The factor must be positive and finite and its log finite. The midpoint of two ratios on this line is their geometric mean (CORE.MEAN).
- **Witness**: `examples/atlas/kernel.rs` (`scale`) calls `LogScale::{from_factor, compose, inverse, fraction, apply}`: 2 then 8 is 16 by adding logs and by multiplying boosts. Refusals: `from_factor(0.0)`, `from_factor(-2.0)` and `from_ln(f64::INFINITY)` return `None`.
- **Evidence**: [CORE.SCALE](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/ratio.md); `src/lib.rs`.

## CORE.CUBIC — Five stations chosen by a charge

- **Arrow**: ratio; forgets.
- **Information**: `CubicStep` keeps the charge and orientation. The factor alone forgets which step produced it. For a real factor s > 0, recover the charge as Q(s) for `Forward` or Q(1/s) for `Reciprocal`, where Q(r) = r² − 1/r.
- **Status**: proved over the reals. The replay checks a float bound of 10⁻¹² on both charge readbacks at the five whole stations. The Newton error estimate is not a uniform binary64 bound.
- **Plain**: For any dimensionless charge q in [−2, 2], the forward station r is the unique positive root of r³ = 1 + q·r. At q = −2, −1, 0, 1, 2 the roots are approximately 0.4534, 0.6823, 1, 1.3247 (plastic ρ) and 1.6180 (golden φ). The reciprocal orientation selects 1/r at the **same** q. Allow fractional charges and even φ has two labels: Q(φ) = 2 and Q(1/φ) = −2/φ, both admitted. Thus (2, Forward) and (−2/φ, Reciprocal) give the same real factor, not necessarily identical floating-point readings.
- **GA**: Chart E(3). The step with images e₁ ↦ e₃, e₂ ↦ e₁ + q e₃, e₃ ↦ e₂ sends (1, r, r²) to r times itself. The outer product of the three images is the unit volume (grade 3) for every charge. In chart H the selected scale is boost(ln r) or its inverse.
- **Compose**: Compose scales as CORE.SCALE. To undo, flip orientation, not the sign of q: r(2)·r(−2) ≈ 0.7336. To resume with the original labels, keep the step. DIAL.ENTRY and DIAL.CHART describe charges beyond this range.
- **Witness**: `examples/atlas/kernel.rs` (`cubic`) passes each `CubicStep::scale` factor and its orientation to `experimental::dial::charge`. The same φ reading gives two charges, checked independently in `ring::Golden`. At unity both give zero. Refusal: `CubicStep::new(2.5, Orientation::Forward)` is `None`.
- **Evidence**: [CORE.CUBIC](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/cubic.md); `src/cubic.rs`; `src/experimental/dial.rs`.

## CORE.SPLIT — A ratio as two shares

- **Arrow**: ratio; keeps.
- **Information**: Keeps the ratio in both directions. The common size of two weights was never part of the ratio.
- **Status**: proved over the real numbers; float bound: a share that rounds to 0 or 1 cannot be inverted.
- **Plain**: A ratio m > 0 with log x gives the two shares m/(1 + m) and 1/(1 + m), unit-free numbers that sum to one. Their difference, the margin, is tanh(x/2), and x = 2·artanh(margin) for a margin strictly between −1 and 1. Two positive weights a and b of one common unit give x = ln(a/b). Reversing the ratio swaps the shares.
- **GA**: Chart H. Start from n₊ + n₋ and apply boost(x/2): the coefficient on n₋ becomes e^(x/2) and the one on n₊ becomes e^(−x/2). The first share is the n₋ coefficient divided by the sum of the two. The product of the two coefficients stays 1 because a boost keeps the quadratic form, which is why only the ratio is carried.
- **Compose**: After any ratio (CORE.SCALE). More than two shares come from CORE.WEIGHTS. Inverses are `from_margin` and `from_weights`. A margin of exactly 1 or −1 has no finite ratio. Shares from different totals are pooled by adding counts, not by averaging shares (CORE.MEAN, SENSE.ODDS). Used as a gate inside a small learning network the split is exactly the ordinary sigmoid, and the recorded trial showed no difference beyond rounding.
- **Witness**: `examples/atlas/kernel.rs` (`split_card`) calls `split::{from_weights, shares, margin, from_margin}`: weights 3 and 1 give 0.75 and 0.25 and margin 0.5. Refusals: `from_margin(1.0)` and `from_weights(0.0, 0.0)` are `None`.
- **Evidence**: [CORE.SPLIT](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/split.md); `src/split.rs`.

## CORE.CUT — Moving a cut by a power

- **Arrow**: ratio; keeps.
- **Information**: Keeps over the real numbers. A binary64 result that rounds to 0 or 1 has lost the cut.
- **Status**: proved over the real numbers; float bound: saturation is exhibited.
- **Plain**: A cut c is a share of one whole, from 0 to 1 inclusive. A positive power p moves it to 1 − (1 − c)^p. In the depth u = −ln(1 − c), which is zero or more, the move is u ↦ p·u. It is an increasing one-to-one map of the unit interval that fixes both ends; the reciprocal power undoes it. A cut at 0.75 has depth ln 4 and power 1/2 takes it to depth ln 2, a cut at 0.5.
- **GA**: Chart H. The remaining share 1 − c is the factor boost(u) puts on n₊. A whole power p replaces the versor by its p-th power: boost(u)·boost(u) = boost(2u) takes the cut 0.5 to 0.75.
- **Compose**: Moves compose by multiplying powers, in either order, with `LogScale::compose` on the powers. FRAME.BALL reads one cut under three fixed powers. Limit: `transport(0.5, power 64)` is exactly 1 in binary64 and the reciprocal power returns 1, not 0.5. Rescaling an optical depth for a new sample spacing is this same map, so no separate opacity operation is provided.
- **Witness**: `examples/atlas/kernel.rs` (`cut_card`) calls `cut::transport`. Refusal: a cut of 1.5 returns `None`.
- **Evidence**: [CORE.CUT](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/cut.md); `src/cut.rs`.

## CORE.WEIGHTS — Weights to whole-unit ends

- **Arrow**: projection; forgets.
- **Information**: Forgets the weights. Every weight list whose running shares round to the same whole units gives the same ends: 3:2:1 and 3.2:1.9:0.9 both give 3, 5, 6 on six units.
- **Status**: proved: every end is within half a unit of its boundary, and the widths sum to the budget. For `Weights` the boundary uses the represented binary64 cut; for `IntegerWeights` it uses the original rational cut.
- **Plain**: Nonnegative weights in a common unit have running share c_k = (w₁ + … + w_k)/W, where W is their positive total. `Weights` computes these cuts in binary64 and requires a finite computed total. Both paths round the boundary c_k·N once to the nearest whole unit, ties to even. The ends are nondecreasing and the last is N.
- **GA**: Chart L. Each weight is a translator and their ordered product moves the origin to the total; the running point divided by the total and multiplied by the budget N is the exact position of an end. The algebra carries the card that far. Sending that position to the nearest whole unit is done outside it: rounding is not additive (half a unit goes to 0 and two halves go to 1), so it is not a linear map, it has no versor, and no determinant is defined for it. Its fiber over a whole unit E is every position from E − 1/2 to E + 1/2, with both ends of that interval when E is even and neither when E is odd, cut off at 0 and at N. These fibers are not shifted copies of one another, as the fibers of a linear projector would be. The arrow from ends back to weights does not exist.
- **Compose**: Use the ends with CORE.PARTITION and their differences with CORE.CREDIT.SERVE. Multiplying integer weights by the same positive integer preserves every end if the weights still fit. Binary64 normalization need not: at budget N = 2⁵³, weights (N, 1) give first end N, but (3N, 3) give N − 1. The last unit changes owner even though neither input weight was rounded.
- **Witness**: `examples/atlas/kernel.rs` (`weights`) calls `split::Weights::{of, ends}` and lists the fiber of every end: a two-part split of four units, cut on each sixty-fourth, sends 9, 15, 17, 15 and 9 of the 65 cuts to the ends 0 to 4. Refusals: all-zero, negative and not-a-number weights return `None`.
- **Evidence**: [CORE.WEIGHTS](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/weights.md); `src/split.rs`.

## CORE.PARTITION — The exact address of a unit

- **Arrow**: shift; keeps.
- **Information**: Keeps. A rank and its (cell, offset) pair determine each other on the same ends.
- **Status**: proved: an exact whole-number correspondence, including above 2⁵³.
- **Plain**: Ends E₁ ≤ … ≤ Eₙ = N are whole units, with E₀ = 0 and N = 0 for empty ends. Cell k holds the ranks from E₍k−1₎ up to but not including E_k. `locate` sends a rank r below N to (k, r − E₍k−1₎); `rank` sends (k, o) with o below the cell width to E₍k−1₎ + o. The two are inverse to each other. An empty cell has no address and there is no address at N.
- **GA**: Chart L. An address is the product translator(E₍k−1₎)·translator(o) applied to the origin point. Locating a rank factors its translator into a cell start and a remainder smaller than the cell width, and that factoring is unique.
- **Compose**: With CORE.WEIGHTS for the ends, CORE.TURN for a rank from a counter, LOCAL.NEST for an address inside a cell, LOCAL.REFINE for two partitions of one total. Both sides must use the same ordered ends and unit: an address from another partition is not an address here.
- **Witness**: [Atlas replay](https://github.com/infimalabs/morph/blob/HEAD/examples/atlas/kernel.rs#L315) calls `Partition::{from_ends, total, locate, rank, range}` on ends 3, 5, 6. Refusals: `locate(6)`, `rank((1, 2))` and unsorted ends return `None`.
- **Evidence**: [Both inverse directions](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/partition.md#address-bijection-locate-rank); [CORE.RECIPE.NAVIGATE](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/recipes.md#corerecipenavigate--read-a-byte-without-admitting-a-partial-title) (a saved byte address through two views of one log); `src/partition.rs`.

An audit needs the statement as well as the proof link. [Hassanat, §§4.1–4.4](https://arxiv.org/html/2612.08225) extracts dependencies from compiled declarations and reviews the meaning of the statement separately. Here the [whole-cell admission proof](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/partition.md#ranges-and-whole-cell-admission-from_ends-total-range-prefix_len) is on the same page, but would be the wrong evidence: with ends `[2,2,7]`, two whole cells fit in three units, while unit 3 has address `(2,1)` and ranks back to 3. The direct proof link is enough to find the right argument; a file dependency graph would not distinguish the two headings.

## CORE.TURN — Even coverage from a counter

- **Arrow**: turn; keeps.
- **Information**: Keeps. The step is one-to-one on the 2⁶⁴ counter positions. Reading a position as a unit or as an owning cell is a separate projection that forgets the turn.
- **Status**: proved: the step permutes the positions and `rank` gives every unit either the floor or the ceiling of 2⁶⁴/N positions. finite outcome: the ratio of the widest to the narrowest golden gap stays below 2.6181 through 24,157,817 points.
- **Plain**: A counter n goes to the position n·g modulo 2⁶⁴, where g is the odd whole number nearest 2⁶⁴/φ. The step g/2⁶⁴ approximates the irrational turn 1/φ. `plastic` gives a pair of positions with steps near 0.7549 and 0.5698. `rank(position, N)` is the high word of position·N, the unit of N that owns the position. To lay `count` dots on a chart, `cover::golden` gives dot i a golden turn and its order (i + ½)/count for a chart that reads two shares, and `cover::plastic` gives it the plastic pair and its order for one that reads three.
- **GA**: Chart P. One step is the rotor by g/2⁶⁴ of a circle and n steps are its n-th power; the position is the angle of the turned e₁. Rotors in one plane commute and their angles add. Eight points leave two gap sizes, about 0.0902 and 0.1459.
- **Compose**: `rank` then `Partition::locate` names the cell that owns a turn. The step is undone by multiplying with the inverse of g modulo 2⁶⁴; the owning cell does not return the turn, since turns 2 and 4 share a cell. Even spacing does not bound grants when cuts move in step with the positions, and the plastic pair does not reach every point of the plane. Without an order share the plastic pair is not an even covering of a flat sheet: a fixed pair of steps repeats short offsets, so its dots line up in rows. A golden turn read twice gives one line, so golden reaches only charts of two shares. As a two-coordinate selector the plastic pair left more dark cells than Halton, Sobol or whole-number lattices in the recorded trials, and as a layout that spreads erasures an ordinary modular lattice did as well.
- **Witness**: `examples/atlas/kernel.rs` (`turn_card`) calls `turn::{golden, plastic, rank}`; the `cover` unit test `the_covers_keep_dots_apart_on_the_square_and_in_the_cube` calls `cover::golden` and `cover::plastic`. Limit: a total of zero has no units and `rank` returns 0.
- **Evidence**: [CORE.TURN](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/turn.md); `src/turn.rs`.

## CORE.CREDIT.GRANT — Whole grants with a carried remainder

- **Arrow**: projection; carries.
- **Information**: Carries. What is not granted now is kept exactly in the credit word and joins the next offer. A grant read without its credit has forgotten the fraction.
- **Status**: proved: starting from `Credit::EVEN`, the first recipient's represented entitlement minus its grants stays in [−1/2, 1/2) unit. Restoring the credit continues that bound from the original start, not from the checkpoint. Every grant conserves the offer; given the offer and share, the new credit word recovers the old one.
- **Plain**: Let D = 2⁶⁴. A share is P/D for a whole number P from 0 to D. An offer is n whole units. The credit is a stored word b from 0 to D − 1 and stands for b/D − 1/2 units. One grant forms the numerator T = b + n·P and divides it once, T = g·D + b′ with b′ from 0 to D − 1: g units are granted, the other recipient gets n − g, and b′ is the word to carry. In units, the new credit is the old one plus the share of the offer minus the grant. Over any run of offers from an even start the total granted is within half a unit of the represented share of the total offered.
- **GA**: Chart L on those whole numbers. The weighted point n·e₁ + b·e₀ holds the offer as its e₁ coefficient and the word as its e₀ coefficient, and the translator by P moves it to n·e₁ + (b + n·P)·e₀. On the plane of e₁ and e₀ that is the shear e₁ ↦ e₁ + P·e₀, e₀ ↦ e₀: the outer product of the two images is the unit area again, so its determinant is 1, and the translator by −P undoes it. The division T = g·D + b′ is done outside the algebra. It names each whole number by one quotient and one remainder; it is not a linear map of that plane, and no determinant is defined for it. Shear and division together lose nothing: b = g·D + b′ − n·P. Dropping the carry is a different map, (n, b) ↦ (n, g). Because g is the whole part of a division it is not linear, and no determinant is defined for it; its fiber over a grant g is every word b with g·D ≤ b + n·P < (g + 1)·D. At a share of 3/4 one unit offered sends a quarter of the words to 0 and three quarters to 1.
- **Compose**: Grants chain only through the carried word, in offer order; at one share, two offers in a row give the same total grant and final word as their sum offered once. To undo a grant, keep the offer and the share: the new word then returns the old one, b = (b′ − n·P) mod D, and the grant with it. The stored word without the offers returns no history, and the grant alone has no inverse. A nested split is fair only to what it received (HOST.TREE). The long-run grant per unit offered is an arithmetic mean, because units add.
- **Witness**: `examples/atlas/kernel.rs` (`grant`) calls `credit::Share::of` and `Credit::{EVEN, from_bits, bits, grant, owed}`: three tenths of ten single units grants exactly 3; six grants, up to the largest offer and word, equal the shear and the division on the stored numbers and are undone; the words D/4 and D/2 receive the same grant at a share of 3/4 and differ on the next. Refusals: `Share::of(0, 0)` and `Share::from_fraction(1.5)` are `None`.
- **Evidence**: [CORE.CREDIT.GRANT](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/credit/grant.md); `src/credit.rs`.

## CORE.CREDIT.SERVE — Many recipients, one unit a turn

- **Arrow**: projection; carries.
- **Information**: Carries. Each successful turn preserves the sum of the supplied balances; it does not reset them to zero.
- **Status**: proved: starting with zero balances for the same n recipients on one fixed total W, nobody is owed more than 1/2 + … + 1/n units or ahead by more than 1 − 1/n. When 2 through n divide W, no rule that never takes a unit back can improve the worst-case amount owed.
- **Plain**: The cell widths w_i sum to W. Balances are integer numerators in units of 1/W of a turn. Add each width to its balance, serve the largest resulting balance (lowest index on a tie), then subtract W from the winner. What was added in total is exactly what was subtracted.
- **GA**: Chart E(n). The **change** in the balance vector is orthogonal to the all-ones vector. Dotting the balances with the all-ones vector reads the same sum before and after the turn, zero only if the starting sum was zero.
- **Compose**: Shares come from CORE.WEIGHTS or CORE.PARTITION. Costs other than one unit are corrected by CORE.CREDIT.SETTLE. The list of balances must have one entry per cell.
- **Witness**: `examples/atlas/kernel.rs` (`serve_card`) calls `credit::serve`: shares 3:2:1 serve members 0, 1, 0, 2, 1, 0 and all balances return to zero. Refusal: a list of the wrong length returns `None` and is left untouched.
- **Evidence**: [CORE.CREDIT.SERVE](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/credit/serve.md); `src/credit.rs`.

## CORE.CREDIT.SETTLE — Correcting a turn to its true cost

- **Arrow**: shift; carries.
- **Information**: Carries. Charge the actual cost to the recipient already picked. A fresh pick using the actual cost could have chosen someone else.
- **Status**: proved: the correction is exact and a refusal changes nothing.
- **Plain**: A turn was reserved for member j at cost C and its actual cost was c, both whole numbers. Settling adds (c − C)·(w − W·e_j) to the balances, where w is the share vector and e_j picks member j. With shares 1 and 3 of 4, a turn for member 1 reserved at 5 and settled at 2 moves the balances from (5, −5) to (2, −2).
- **GA**: Chart E(n). The correction is perpendicular to the all-ones vector: it preserves the balance sum. Corrections for fixed recorded picks add as vectors; reordering the picks themselves need not give the same result.
- **Compose**: `reserve` returns the index for `settle`; use the same partition and reservation for both. Swapping the costs undoes the translation only if the reverse call is admissible: a cost of zero can cancel a turn, but zero is not a valid reservation.
- **Witness**: `examples/atlas/kernel.rs` (`settle_card`) calls `credit::{reserve, serve, settle}`. Refusal: a member that does not exist returns `None` and leaves the balances untouched.
- **Evidence**: [CORE.CREDIT.SETTLE](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/credit/settle.md); [CORE.RECIPE.ENTITLE](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/recipes.md#corerecipeentitle--resume-an-account-after-demand-changes) (an account resumed after demand changes); `src/credit.rs`.

## CORE.MEAN — What a midpoint preserves

- **Arrow**: ratio; forgets.
- **Information**: Forgets. A mean replaces two numbers by one, and every pair with the same product has the same geometric mean.
- **Status**: proved.
- **Plain**: Two equal positive factors preserve the product a·b when each is the geometric mean √(a·b). The same number minimizes the worse of two equally weighted absolute log errors: for a ≤ m ≤ b it balances m/a and b/m. Two equal amounts preserve a sum at the arithmetic mean. Over equal amounts of work at two positive rates, the combined rate is the harmonic mean: divide total work by total time. To pool shares from different totals, add the counts and add the totals: 1 of 2 and 30 of 100 pool to 31 of 102, about 0.304, not to the unweighted average 0.4. For 2 and 8 the three means are 4, 5 and 3.2.
- **GA**: Chart H. boost((x + y)/2) is the versor whose square is boost(x)·boost(y): the geometric mean is the square root inside the boost group. If A is the coefficient-by-coefficient average of the two boosts, A·Ã = cosh²((x − y)/4), greater than 1 unless x = y, so arithmetic averaging leaves the group.
- **Compose**: Applied by LOCAL.REFINE (the tie between two rungs of a ratio ladder), HOST.STANDBY (the least cost is twice the geometric mean of the two costs), HOST.STAKE (the equivalent per-round growth factor), SENSE.ODDS (pooling odds) and DIAL.CHART (the fold is where the two means meet). The fiber over a geometric mean is every positive pair with that product.
- **Witness**: `examples/atlas/kernel.rs` (`mean`) calls `geometric_mean` from `examples/atlas/main.rs`, which is `LogScale::compose` followed by `LogScale::fraction(0.5)`.
- **Evidence**: [CORE.SCALE](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/ratio.md); [CORE.WEIGHTS](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/weights.md) (when two estimates of one odds take the geometric mean and two demands in one unit add); `src/lib.rs`.

## CORE.PROMISE — Four kinds of promise and the rule for keeping a mechanism

- **Arrow**: ratio + shift + projection; keeps + forgets + carries.
- **Information**: This card sorts the others. A real inverse move keeps; an exact address keeps; a rounding forgets; a grant carries.
- **Status**: proved for each kind on its own card. A finite outcome: on the six-rank partition below, the cell and offset recover every rank; the cell alone leaves three, two or one possibilities.
- **Plain**: (1) Invert a real ratio, split or cut. (2) Recover a rank from a cell and offset. (3) Project a share to a whole-unit end or a position to its owner: the answer can be exact without recovering the input. (4) Grant according to history, carrying what the next offer needs. Undoing coordinates, restoring stored bits and reversing a physical commitment are different; the last may be impossible. For API decisions use the [promotion rule in the source guide][promotion-rule].
- **GA**: (1) Reverse the versor: boost(x)·boost(−x) = 1 in chart H. (2) On cell i, translator(−Eᵢ) in chart L moves the origin to the cell start; translator(Eᵢ) undoes it. (3) Compare three losses. Rounding is not additive and its interval fibers need not be translates (CORE.WEIGHTS). Dropping the offset gives a rectangular read whose fibers are cells. Neither has a determinant. The linear projector (quotient, remainder) ↦ (quotient, 0) on the CORE.CREDIT.GRANT plane has determinant zero and equal-sized fibers. (4) The grant shears stored integers with determinant one, then divides exactly. Given the offer and share, keep the carry to invert it; dropping the carry gives a nonlinear many-to-one map.
- **Compose**: Kinds (1) and (2) may be undone and reordered as their cards say. After kind (3) only questions that are constant on its fiber can be answered. Kind (4) composes only with its carried state.
- **Witness**: `examples/atlas/kernel.rs` (`promise`) exercises one of each through `cut::transport`, `Partition::{locate, rank}`, `Weights::ends` and `Credit::grant`, and counts the fibers of the rounding (9, 15, 17, 15 and 9 cuts) and of the read of a cell (3, 2 and 1 ranks).
- **Evidence**: [CORE.TABLE](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/README.md) (the kernel table and its refused mixture); [CORE.RECIPE.NAVIGATE and CORE.RECIPE.ENTITLE](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/recipes.md) (what a promotion would need); `src/experimental/mod.rs`.

[promotion-rule]: https://github.com/infimalabs/morph/blob/HEAD/docs/math/README.md#what-should-move-into-the-normal-library-surface
