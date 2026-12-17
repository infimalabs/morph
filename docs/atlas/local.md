# Local mechanism cards

Whole-number mechanisms that act on a few neighboring values: nesting, the two joining rules, parking, taps, rewrites, the rim, lifting, indexing, counting, refining and moving ends. Charts are defined on the [front page][charts].

[charts]: README.md#charts

## Find a predictor by what is still unknown

| Question before acting | Executable route and what the control showed |
|---|---|
| **What class will the next job have?** | [`blind --recommend`](https://github.com/infimalabs/morph/blob/HEAD/docs/research/recursive/recommend.md) freezes a class and four probabilities before a minute’s arrivals. Plastic memory made **2,926 fewer mistakes** than commonest-so-far on 150,331 jobs; ordinary doubling made just **38 more** than plastic, with 14 rather than 31 model updates per minute and slightly better probability scores. One recorded week, not 150,331 independent deployments. For arrival *time* rather than class, [price a readiness hint](https://github.com/infimalabs/morph/blob/HEAD/docs/research/coordination/task-arrivals.md#what-is-a-readiness-hint-worth): one start before four jobs saves three waiting job-minutes; an expired hint buys none. |
| **Does an alert mean a regime has returned?** | `0010` and `0100` end in the same bit and contain the same transitions (`00`, `01`, `10` once each). If the next bit repeats the penultimate one, the forecasts must differ. A bend in the count can trigger an alert without identifying its cause. In the [joint alert](https://github.com/infimalabs/morph/blob/HEAD/docs/research/recursive/joint-alert.md), an ordinary joint table recovers the planted lagged XOR just as well as the reversible encoding, but loses to the target alone on the recorded high-churn slice. |
| **Where will known commands take the plant?** | [Pull back the final flag](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/pump/clearing.md#forecast-the-end-of-a-clearing-sequence). Read the current state once. The nominal twelve commands predicted 29/29 final flags with no false alarms; with unannounced chatter they predicted 25/94 with five false alarms. Each row: 200 synthetic tapes, twelve episodes per tape. The known-input function is a different candidate from an arrival predictor. |
| **Which continuation should I publish?** | [Look ahead with joining](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/joining.md#try-a-rule-undo-it-then-publish-one-forecast). Replay only settled observations under competing laws, undo the private steps, publish once. Direct sums made identical decisions at lower cost. Compare [forecasting known pump commands](https://github.com/infimalabs/morph/blob/HEAD/docs/research/phase/pump/clearing.md#forecast-the-end-of-a-clearing-sequence) with [previewing a paid sensor reply](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/acquisition.md#preview-two-possible-answers-fork-the-belief-not-the-instrument). Neither makes a hypothetical reply an observation. |

## LOCAL.NEST — An address inside an address

- **Arrow**: shift; keeps; multi-scale.
- **Information**: Keeps. A unit and its (cell, child cell, offset) triple determine each other while the child view has exactly the width of its parent cell.
- **Status**: proved: the composition of two exact addresses.
- **Plain**: A parent partition divides N whole units. A child partition whose total equals the width of parent cell k divides that cell. The unit of a child rank is E₍k−1₎ plus the child rank; the way back locates the unit in the parent and then locates its offset in the child. The same step repeats at any depth, which is the multi-scale mark. An interval or range coder is this nesting with widths as code space: its state is an address refined one symbol at a time.
- **GA**: Chart L. A nested address is a product of translators, one for the start of each level and one for the last offset. Associativity of the product is the nesting.
- **Compose**: With CORE.PARTITION at every level. With CORE.CREDIT.GRANT for nested budgets, where a nested split is fair only to what it received. The child total must equal the parent cell width.
- **Witness**: `examples/atlas/local.rs` (`nest`) calls `Partition::{rank, locate, range}`. Refusal: a child of four units placed in a two-unit cell spills, and the parent `rank` returns `None`.
- **Evidence**: [CORE.PARTITION](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/partition.md); `src/partition.rs`.

## LOCAL.JOIN — Two whole-number rules that run both ways

- **Arrow**: step; keeps.
- **Information**: Keeps. Each step is a whole-number map with a whole-number inverse; nothing is rounded.
- **Status**: proved: both steps have determinant 1, exact inverses, and refuse a sum past the word size.
- **Plain**: Values are whole counts and a step is one tick. The short rule acts on three values: (a, b, c) ↦ (b, c, a + b); its growth per tick is ρ, the root of x³ = x + 1. The long rule acts on five: (a, b, c, d, e) ↦ (b, c, d, e, a + e), with x⁵ = x⁴ + 1. Each is undone by subtracting. The long polynomial factors as x⁵ − x⁴ − 1 = (x³ − x − 1)(x² − x + 1), so the long rule is the short rule together with a clock that returns after six ticks (HARM.READ). Among the fifteen rules of this kind that were compared, only these two share a growth rate.
- **GA**: Charts E(3) and E(5). The images of the basis vectors wedge to the unit volume, so each step and its inverse are whole-number maps of determinant 1. A step is not a rotor: it keeps volume, not length (FRAME.EXT).
- **A total-only read**: Three successive sums of the short clock are its state five ticks later, so the labelled starting slots are recovered over the integers. The observation map has determinant $+1$; the instantaneous sum itself need not stay fixed. [Inverse, two-read collision and fourth-read check](https://github.com/infimalabs/morph/blob/HEAD/docs/math/recurrences/totals.md#which-labelled-slots-are-visible-in-three-totals).
- **Compose**: Steps of one rule compose by counting ticks and are undone in reverse order. The two rules agree only on windows that LOCAL.PARK calls compatible. Switching from the short rule to the long one and back changed nothing in the recorded trial; starting on the long rule and switching to the short changed every seed.
- **Witness**: `examples/atlas/local.rs` (`join`) calls `joining::{short_next, short_prev, long_next, long_prev}`. Refusal: `short_next` with a sum past the word size returns `None`.
- **Evidence**: [LOCAL.JOIN.M, LOCAL.JOIN.G and the LOCAL route](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/joining.md); `src/experimental/joining.rs`; [Harmonic readings](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/harmonics.md).

## LOCAL.PARK — Parking what the short rule does not carry

- **Arrow**: step; keeps; aligns.
- **Information**: Keeps. The live triple and the dormant pair together are the five-value window. The live triple alone has forgotten the pair.
- **Status**: proved: a whole-number change of coordinates of determinant 1 or −1.
- **Plain**: `park` sends a long window (w₁, …, w₅) to the live triple (w₃, w₄, w₅) and the dormant pair (w₄ − w₁ − w₂, w₅ − w₂ − w₃), the two amounts by which the window departs from the short rule. `restore` is the inverse. The window 2, 2, 3, 5, 6 parks as live 3, 5, 6 and dormant 1, 1; the same live values with dormant 0, 0 restore to 2, 3, 3, 5, 6. The card lines the short-rule reading and the long-rule reading of one history up on one tick, which is the aligns mark.
- **GA**: Chart E(5). The five images of the basis vectors wedge to plus or minus the unit volume, so parking is a change of basis with a whole-number inverse. Live and dormant parts are complementary coordinate subspaces of grades 3 and 2.
- **Compose**: Park, step both parts on the same tick, restore. Stepping the live part alone and restoring with the stale pair is not the long step. A record that keeps only what one named later reader needs is a projection, not this inverse.
- **Witness**: `examples/atlas/local.rs` (`park_card`) calls `joining::{park, restore}`. Refusal: a window whose differences leave the word size returns `None`.
- **Evidence**: [Joining and return](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/joining.md) (a detour undone from the parked pair, and why a published sample cannot be unpublished); `src/experimental/joining.rs`; [Harmonic readings](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/harmonics.md).

## LOCAL.TAPS — Two routes to one neighboring value

- **Arrow**: reading; forgets.
- **Information**: Forgets all of the window except one neighboring value, read from two ports. Two routes that disagree show that a port is damaged and do not say which.
- **Status**: proved: on every history of the short rule the two routes are the same reader.
- **Plain**: On a history of the short rule the value just after a five-value window is a sum of two values inside it in two ways, s₍n−1₎ + s₍n−2₎ and s₍n₎ + s₍n−4₎; the value just before is a difference of two in two ways. A mask says which ports are usable and `route` picks a pair of usable ports. From the later values 2, 3, 3, 5, 6 both routes read the earlier value 1, as 3 − 2 and as 6 − 5.
- **GA**: Chart E(5). Each route is a grade-1 reader of the window. The difference of the two readers, (−1, 0, 1, 1, −1), has zero scalar product with every history, so it lies in the annihilator of the three-dimensional space of histories. A damaged window leaves that space and the difference reads how far.
- **Compose**: After LOCAL.JOIN; with LOCAL.PARK for long windows. The values must come from one short-rule history and two usable ports must form a route. The fiber of a route is every window that agrees on its two ports.
- **Witness**: `examples/atlas/local.rs` (`taps`) calls `joining::tap::Direction::{Next, Previous}` with `route`, `ports` and `read`. Refusal: a mask with one usable port returns `None`; with one port damaged the routes read 1 and 2.
- **Evidence**: [Joining and return](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/joining.md) (the only two-port rows in either direction, and the masks they answer); `src/experimental/joining/tap.rs`; `src/experimental/joining.rs`.

## LOCAL.REWRITE — Two legal ways to cut the same whole

- **Arrow**: step; keeps; multi-scale.
- **Information**: Keeps the total and its register vector. Which of the two cuts was made is extra information that the value does not carry.
- **Status**: proved: the identities ρ³ = ρ + 1, ρ⁵ = ρ⁴ + 1 and φ² = φ + 1.
- **Plain**: The whole-number ladder 1, 1, 1, 2, 2, 3, 4, 5, 7, 9, 12 obeys both s₍n+3₎ = s₍n+1₎ + s₍n₎ and s₍n+5₎ = s₍n+4₎ + s₍n₎. A block of 12 therefore cuts as 9 + 3 or as 7 + 5, and in powers ρ⁵ = ρ⁴ + 1 = ρ³ + ρ². A rewrite replaces one block by the two blocks of one of these rules, or merges them back, in a table that counts blocks by exponent; it leaves the total unchanged and touches three exponents and no others. The golden ladder has the one rule φ² = φ + 1.
- **GA**: Chart E(3) with basis 1, ρ, ρ². Multiplying by ρ is (a, b, c) ↦ (c, a + c, b). The vectors of ρ⁵ and of ρ⁴ + 1 are equal, so the two cuts are one register vector reached by two paths. When the read also keeps the first \(m-1\) derivatives at \(t=1/\rho\), use chart E(\(3m\)) on the remainder modulo \(D^m\), \(D=1-z^2-z^3\). Multiplication by the delay \(z\) acts by a determinant-one shift; projecting to fewer derivatives is the quotient to a smaller power, not an inverse shift. For \(m=2\) the wedge of the six value/slope images has absolute volume 23, so those six coordinates span rationally but miss integral combinations.
- **Compose**: Rewrites on disjoint exponents commute and each is undone by its opposite. A rewrite needs the count it removes, so some targets are out of reach with the headroom at hand. A reader during a rewrite must be given either the old table or the new one. Equal vectors do not make equal cost or equal fragmentation; the two-rule allocator stays a research candidate.
- **Witness**: `examples/atlas/local.rs` (`rewrite`) calls `joining::short_next` and checks both rules on twenty steps. `rewrite_derivative_state` checks the factor order, integer image, exterior volume, and reversible shift with the square of the law. The [joint-read witness](https://github.com/infimalabs/morph/blob/HEAD/examples/atlas/local_joint.rs) checks the volume of the integer image for two different laws: 4 for golden/supersilver values, versus 1 for golden/plastic. It also tests which named value and slope tuples lift, in the original reader coordinates.
- **Evidence**: `src/experimental/joining.rs`; `src/experimental/frame.rs`; `src/polynomial.rs`; `docs/math/recurrences/separation.md`.

[Finite split histories](https://github.com/infimalabs/morph/blob/HEAD/docs/research/recursive/rewrite-cost-controls.md#does-exact-charge-imply-a-legal-history) separate equality of register vectors from the existence of a forward path. In the golden control, \(4t^3+t^6=1\) but none of the pieces can be the siblings of a last split. One further split takes the multiset back into the root's forward-reachable component.

## LOCAL.RIM — Exchanging three arcs of a rim

- **Arrow**: step; keeps.
- **Information**: Keeps. The step permutes the units and the reversed rim undoes it exactly.
- **Status**: proved: a one-to-one map with an exact inverse. finite outcome: the return times of particular rims.
- **Plain**: Ends (a, b, N) cut N whole units into three arcs. One step lays the arcs down in the opposite order. On ends 1, 2, 5 the ranks 0, 1, 2, 3, 4 go to 4, 3, 0, 1, 2: two cycles of lengths 3 and 2, so every unit returns after six steps. On ends 1, 2, 4 the return takes four. The return time is the least common multiple of the cycle lengths.
- **GA**: Chart E(N). The step sends every basis vector to a basis vector: an orthogonal map of determinant 1 or −1 (here −1).
- **Compose**: Steps of one rim compose by counting, and `Rim::inverse` undoes one. A rim whose ends move is a different exchange at every step, and two of those do not commute. Renaming units and moving material obey the same formula and are different operations; a caller says which.
- **Witness**: `examples/atlas/local.rs` (`rim`) calls `rim::Rim::{from_ends, step, inverse}`. Refusals: a rank at the total and out-of-order ends return `None`.
- **Evidence**: `src/experimental/rim.rs`; `examples/rim_return.rs`.

## LOCAL.LIFT — An average and a difference that return the pair

- **Arrow**: step; keeps; multi-scale.
- **Information**: Keeps the pair exactly in whole numbers. The sum alone forgets it: ten pairs of numbers from 0 to 9 share the sum 9.
- **Status**: proved: each lifting step is a shear with an exact whole-number inverse.
- **Plain**: A pair (a, b) of whole numbers goes to the difference d = a − b and the average b + ⌊d/2⌋. The way back is b = average − ⌊d/2⌋ and a = d + b. The pair (7, 2) becomes average 4 and difference 5. Repeating the step on the averages gives a tree of averages with a detail at every level; any top part of the tree is a preview and the details restore the rest. The averages are arithmetic because the values add.
- **GA**: Chart E(2). The step is two shears, each of determinant 1. Rounding inside a shear does not harm the inverse because the coordinate being rounded against is left untouched. Keeping only the sum is a projection onto one line.
- **Compose**: Lifts nest and are undone level by level in reverse order. Choosing the next reading from the signed details, and detecting a change of resolution from them, were measured and did not beat ordinary variance or ordinary change detectors.
- **Witness**: `examples/atlas/local.rs` (`lift`) checks the pair of maps on every pair from −8 to 7 and calls `joining::{short_next, short_prev}` for a step that keeps its pair.
- **Evidence**: `src/experimental/joining.rs`; `examples/atlas/local.rs`.

## LOCAL.INDEX — A weave and its index

- **Arrow**: step; keeps.
- **Information**: Keeps, given the weave. Without the weave the grouped result forgets the order: sixty weaves of class sizes 3, 2, 1 give the same groups.
- **Status**: proved: stable grouping together with its selector is one-to-one.
- **Plain**: Items arrive in order and each has a class; the list of classes is the weave, for example 0, 1, 0, 2, 1, 0. Stable grouping sends the j-th item of class k to place `rank((k, j))` on the partition whose widths are the class counts. The way back locates a place as (class, j) and takes the j-th occurrence of that class in the weave. The number of weaves with given class counts is N!/(n₁!·…·n_k!).
- **GA**: Chart E(N). With the weave the map permutes the basis vectors, determinant 1 or −1. Without it the result is constant on a whole family of permutations.
- **Compose**: After CORE.PARTITION. A fork keeps addresses when both branches keep the weave. A packed key that joins class and offset is this address. A summary of bytes is not the bytes: an index over summaries cannot answer a question that depends on order.
- **Witness**: `examples/atlas/local.rs` (`index`) calls `Partition::{rank, locate}`.
- **Evidence**: [CORE.PARTITION](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/partition.md); `src/partition.rs`.

## LOCAL.COUNT — Counting the fillings of a length

- **Arrow**: reading; forgets.
- **Information**: Forgets the order of the pieces. A length and a piece count fix how many pieces of each size there are and leave their order open: ten orders for length 12 in 5 pieces.
- **Status**: proved: the recurrence counts ordered fillings, and two readers recover the two counts.
- **Plain**: The number of ordered fillings of an exact length n with pieces of length 2 and 3 obeys c(n) = c(n − 2) + c(n − 3), with c(0) = 1 and c(n) = 0 below zero. Its growth factor tends to ρ. Pieces of length 1 and 2 give the Fibonacci ladder and a limiting factor φ. For length L in P pieces, the counts are 3P − L twos and L − 2P threes; both must be zero or more. Search with answers costing 2 and 3 uses the same recurrence with a different start: one case fits any budget below 3, without asking. The capacity at budget n is c(n + 2). At budget 3 one question settles two cases, even though there is only one filling of length 3.
- **GA**: Chart E(2). The count vector (twos, threes) is read by the two readers (2, 3) for length and (1, 1) for pieces. The readers are independent with determinant −1, so the counts come back as whole numbers. The order of the pieces is not in this space.
- **Compose**: With LOCAL.JOIN, whose history is the ladder. The fiber of a reading is every order of the same pieces. One lost label can be repaired only when the counts leave a single possibility (SENSE.FIBER).
- **Witness**: `examples/atlas/local.rs` (`count`) calls `joining::short_next` and compares it with a direct count. Refusal: seven pieces cannot make length 12, and the count is zero.
- **Evidence**: `src/experimental/joining.rs`; `examples/atlas/local.rs`; [search capacity and its proof](https://github.com/infimalabs/morph/blob/HEAD/docs/research/recursive/cost-cut.md#the-optimum-without-searching).

## LOCAL.REFINE — Refining without moving an owner

- **Arrow**: shift; keeps; multi-scale.
- **Information**: Keeps every coarser owner, because a finer view only adds ends. Dropping ends forgets which part of a merged cell a unit was in.
- **Status**: proved: when the fine ends contain the coarse ends, each fine cell lies inside one coarse cell.
- **Plain**: Two partitions of the same total are comparable when every end of the coarse one is an end of the fine one. The coarse owner of a fine cell is then found from the first unit of the cell. Adding ends never moves an existing end, so a stored prefix stays valid as a record grows. On a ladder whose rungs grow by a ratio, the tie between two rungs is their geometric mean: between rungs 2 and 4 it is 2.828, where the ratio to either rung is the same. Counts in merged buckets add, so pooled counts use the arithmetic sum.
- **GA**: Chart L. A coarse translator factors into fine ones, translator(3) = translator(1)·translator(2). Refining is factoring; coarsening multiplies the factors out and forgets them.
- **Compose**: Refinements chain. Two partitions need not be comparable: ends 2, 4, 6 and ends 3, 6 have a cell that straddles an end, and no arrow runs either way; the union of their ends refines both. An append-only palette built this way gained on clustered colors and not on every family of images.
- **Witness**: `examples/atlas/local.rs` (`refine`) calls `Partition::{locate, range}` and `geometric_mean`.
- **Evidence**: [CORE.PARTITION](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/partition.md); [ALIGNED.SPLITS](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/rulers.md) (the common refinement of two rulers); `src/partition.rs`.

## LOCAL.MOVE — Moving ends and who changes owner

- **Arrow**: shift; forgets.
- **Information**: Forgets the previous owner of every unit an end passed over, unless the old ends are kept. With both lists of ends the move is undone exactly.
- **Status**: proved: the units that change owner are exactly the units some end passed over, and their number is at most the total distance the ends moved. Holding minimizes total boundary travel, not changed owners. No comparison with a consistent-hash ring is recorded and no advantage over one is claimed.
- **Plain**: The owner of a unit is the number of ends at or below it. Ends stay in order, so every end that passes over a unit passes in the same direction and the owner changes by the number of passes. Moving ends 1, 2, 6 to 4, 5, 6 is six units of travel and changes the owner of units 1 to 4. Keys hashed onto units by `turn::rank` move only when they sit on those units. Splitting one cell moves no other owner. Leave each end in place while its band allows it, then move it to the nearest admissible position. With the same bands and starting ends, no schedule has less total travel. On eight slots, an end starting at 2 with slack 2 and successive exact places 2, 5, 6 moves to 3 and then 4. That costs two units of travel instead of four when placing it afresh, with no reversal.
- **GA**: Chart L. Moving an end is a translator applied to its point. The units passed over are the segment between the point and its image.
- **Compose**: After CORE.WEIGHTS for new ends and LOCAL.REFINE for splits. A move that must also meet whole-unit quotas may not be the least move. Endpoint, labels changed and movement along the way are reported as separate numbers.
- **Witness**: `examples/atlas/local.rs` (`moving`) calls `Partition::locate` with `turn::{golden, rank}` for 32 hashed keys.
- **Evidence**: [Moving-ends proof and control](https://github.com/infimalabs/morph/blob/HEAD/docs/research/recursive/ends.md#what-is-proved); [CORE.PARTITION](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/partition.md); [CORE.TURN](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/turn.md).

## LOCAL.AFFINE — A ratio and a shift do not commute

- **Arrow**: ratio + shift; keeps.
- **Information**: Keeps, provided the order of the two is recorded. The pair of amounts without the order is not enough.
- **Status**: proved.
- **Plain**: On a line, scaling by s and shifting by a combine as x ↦ s·x + a or x ↦ s·(x + a), which differ by (s − 1)·a. Doubling then adding 3 takes 1 to 5; adding 3 then doubling takes 1 to 8. Two ratios alone commute and two shifts alone commute.
- **GA**: The line with a point at infinity, basis e₁, e₊, e₋ with squares 1, 1, −1. A shift is the versor 1 − (a/2)·e₁n with n = e₊ + e₋, and a stretch is a boost in the e₊e₋ plane. The two versors do not commute, and their products in the two orders give the two results above.
- **Compose**: Ratios with ratios and shifts with shifts in any order. A mixed word is kept as an ordered word and undone in reverse order. Rounding does not commute with scaling either: twice 1.3 rounds to 3 and twice the rounded 1.3 is 2.
- **Witness**: `examples/atlas/local.rs` (`affine`) calls `LogScale::{from_factor, compose, apply}` and evaluates both orders in the algebra.
- **Evidence**: [CORE.SCALE](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/ratio.md); `examples/atlas/local.rs`.

## LOCAL.REACH — What a few edits can reach

- **Arrow**: ratio; keeps; multi-scale.
- **Information**: Keeps: the product is the sum of the slots' logs. It gives a proof that more slots must change when a target is out of reach.
- **Status**: proved: with at most two edits from all ones there are at most six products; the bound is attained for the displayed factors.
- **Plain**: A stack of slots each holds a factor of 1, ρ or φ, and the total is their product. With k edits from all ones the largest product is φᵏ: 1.618, 2.618, 4.236, 6.854 for one to four edits. Up to two edits of four slots give six products: 1, ρ, φ, ρ², ρφ and φ². Other factors can give fewer: with 2 and 4, two 2s give the same product as one 4. To reach at least 4 with ρ and φ, a third slot must change.
- **GA**: Chart E(4) on logs. The stack is a vector of logs and the total is read by the all-ones reader. The edited slots span a coordinate blade whose grade is the number of edits.
- **Compose**: Slots compose as CORE.SCALE. A slot at 1 is a place where a factor can be attached without touching the others. Among states that meet a target, fewest edited slots and least total change are different choices.
- **Witness**: `examples/atlas/local.rs` (`reach`) calls `LogScale::{compose, factor}` over all 81 settings of four slots.
- **Evidence**: [CORE.CUBIC](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/cubic.md); [CORE.SCALE](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/ratio.md).

## LOCAL.DIGITS — Digits in a base below two

- **Arrow**: projection; forgets; multi-scale.
- **Information**: Forgets the remainder below the last digit. Before that point a base below two lets a later digit repair an earlier wrong decision.
- **Status**: proved for the golden base: any threshold in the band [1, φ] keeps the remainder in [0, φ]. float bound: forty digits recover 0.7 to seven places.
- **Plain**: To write a number x from 0 to 1 in base φ, multiply the remainder by φ, then take digit 1 and subtract 1 if the result reaches the threshold. Below the threshold, the new remainder is less than φ; above it or at it, subtracting 1 brings it between 0 and φ² − 1 = φ. After k digits the omitted tail is at most φ·φ⁻ᵏ, so the infinite sum still gives x. In base 2 the band has no width: a threshold of 1.1 loses 0.52 for good. The smaller base buys tolerance at the price of more digits.
- **GA**: Chart E(2). On a golden pair the reader (1/φ, 1) is multiplied by φ at every golden step of the register (FRAME.REG): one step of the converter is that linear step followed by a projection onto the digit.
- **Compose**: Digit stages chain from the most significant down. A shared finite prefix need not give the same number. A complete expansion has one value, but one value can have several expansions in base φ.
- **Witness**: `examples/atlas/local.rs` (`digits`) calls `frame::SixRegister::golden_step` and `LogScale::apply`.
- **Evidence**: `src/experimental/frame.rs`; [Register and clock proofs](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/frame/README.md).

## LOCAL.FLOW — What a loop of gains must satisfy

- **Arrow**: reading; forgets; aligns.
- **Information**: Forgets a common shift of every level: only differences are read. It lines readings up around a loop, and their disagreement is the reading.
- **Status**: proved.
- **Plain**: Accounts are the corners of a graph and each edge reads the difference of two levels, or in ratio form the gain between them. Around any closed loop the differences sum to zero and the gains multiply to one. Gains 2, 3 and 1/6 close a triangle; gains 2, 3 and 1/5 conflict by a factor 1.2. A flow sent round a loop changes no account, so net inflows determine a flow only up to such loops.
- **GA**: Chart E(n) for n accounts. An edge from i to j is the vector e_j − e_i. The oriented edges of a loop sum to zero and their outer product vanishes. The edges of a spanning tree are independent and their outer product has grade n − 1: differences cannot see the common shift. Gains live in chart H, and a loop closes when the product of its boosts is 1.
- **Compose**: Loop readings compose by adding logs (CORE.SCALE). A split followed by a later rejoin is a loop with a delay on one side and must carry what is in flight. A loop that does not close says that some reading is wrong and does not say which.
- **Witness**: `examples/atlas/local.rs` (`flow`) calls `LogScale::{from_factor, compose, ln}`.
- **Evidence**: [CORE.SCALE](https://github.com/infimalabs/morph/blob/HEAD/docs/proofs/ratio.md); `examples/atlas/local.rs`.
